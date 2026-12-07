#![cfg(feature = "http")]

//! The server bounds the work an unapproved peer can make it do: request body
//! size and duration, the number of open connections, and stalled handshakes.

use localsend::http::server::v2::{PrepareUploadDecisionV2, ServerEventV2};
use localsend::http::server::web::WebConfig;
use localsend::http::server::{
    start_with_port, ServerConfigV2, HANDSHAKE_TIMEOUT, MAX_CONNECTIONS, MAX_JSON_BODY_BYTES,
};
use localsend::http::state::ClientInfo;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};

const REGISTER: &str = "/api/localsend/v2/register";

async fn start() -> (u16, oneshot::Sender<()>) {
    let (event_tx, mut event_rx) = mpsc::channel::<ServerEventV2>(16);
    tokio::spawn(async move {
        while let Some(event) = event_rx.recv().await {
            if let ServerEventV2::PrepareUpload { decision_tx, .. } = event {
                let _ = decision_tx.send(PrepareUploadDecisionV2::Decline);
            }
        }
    });
    let (stop_tx, stop_rx) = oneshot::channel();
    let handle = start_with_port(
        0,
        None,
        ClientInfo {
            alias: "Test Server".to_string(),
            version: "2.2".to_string(),
            device_model: None,
            device_type: None,
            token: "server-fingerprint".to_string(),
        },
        None,
        Some(ServerConfigV2 {
            pin: None,
            verify_checksums: true,
            event_tx,
        }),
        WebConfig::default(),
        stop_rx,
    )
    .await
    .unwrap();
    (handle.port(), stop_tx)
}

fn register_body() -> String {
    r#"{"alias":"Peer","version":"2.2","deviceModel":null,"deviceType":"desktop","fingerprint":"peer","port":53317,"protocol":"http","download":false}"#.to_string()
}

/// Reads the status line of the response, or `None` when the server closed
/// the connection without one.
async fn read_status(stream: &mut TcpStream) -> Option<u16> {
    let mut buf = vec![0u8; 1024];
    let n = tokio::time::timeout(Duration::from_secs(20), stream.read(&mut buf))
        .await
        .expect("server neither answered nor closed")
        .ok()?;
    let head = String::from_utf8_lossy(&buf[..n]);
    head.split_whitespace().nth(1)?.parse().ok()
}

async fn register_ok(port: u16) -> bool {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let body = register_body();
    let req = format!(
        "POST {REGISTER} HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(req.as_bytes()).await.unwrap();
    read_status(&mut stream).await == Some(200)
}

#[tokio::test]
async fn normal_register_still_works() {
    let (port, _stop) = start().await;
    assert!(register_ok(port).await);
}

#[tokio::test]
async fn oversized_declared_body_is_rejected_before_reading_it() {
    let (port, _stop) = start().await;
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let req = format!(
        "POST {REGISTER} HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n",
        10 * 1024 * 1024 * 1024u64
    );
    stream.write_all(req.as_bytes()).await.unwrap();
    // Nothing of the declared 10 GiB is sent: the answer must not wait for it.
    assert_eq!(read_status(&mut stream).await, Some(413));
}

#[tokio::test]
async fn oversized_chunked_body_is_cut_off() {
    let (port, _stop) = start().await;
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream
        .write_all(
            format!("POST {REGISTER} HTTP/1.1\r\nhost: x\r\ntransfer-encoding: chunked\r\n\r\n")
                .as_bytes(),
        )
        .await
        .unwrap();
    let chunk = vec![b'a'; 64 * 1024];
    let mut sent = 0;
    // Send up to four times the limit; the server must answer before the end.
    let status = loop {
        let header = format!("{:x}\r\n", chunk.len());
        let write = async {
            stream.write_all(header.as_bytes()).await?;
            stream.write_all(&chunk).await?;
            stream.write_all(b"\r\n").await
        };
        if write.await.is_err() {
            break None;
        }
        sent += chunk.len();
        if sent > 4 * MAX_JSON_BODY_BYTES {
            break Some(read_status(&mut stream).await);
        }
    };
    // Either the 413 was read, or the server closed the socket mid-upload
    // after answering; both mean it stopped collecting.
    if let Some(status) = status {
        assert_eq!(status, Some(413));
    }
    assert!(register_ok(port).await);
}

#[tokio::test]
async fn slow_body_times_out() {
    let (port, _stop) = start().await;
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream
        .write_all(
            format!("POST {REGISTER} HTTP/1.1\r\nhost: x\r\ncontent-length: 100\r\n\r\n{{")
                .as_bytes(),
        )
        .await
        .unwrap();
    let start = Instant::now();
    assert_eq!(read_status(&mut stream).await, Some(408));
    assert!(start.elapsed() < HANDSHAKE_TIMEOUT * 2);
}

#[tokio::test]
async fn stalled_connections_are_bounded_and_expire() {
    let (port, _stop) = start().await;
    let mut idle = Vec::new();
    for _ in 0..MAX_CONNECTIONS {
        idle.push(TcpStream::connect(("127.0.0.1", port)).await.unwrap());
    }
    // Let the server accept all of them.
    tokio::time::sleep(Duration::from_millis(300)).await;
    // One more is refused right away instead of taking another task.
    let mut extra = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut buf = [0u8; 1];
    let read = tokio::time::timeout(Duration::from_secs(2), extra.read(&mut buf))
        .await
        .expect("connection over the limit was kept open");
    assert!(matches!(read, Ok(0) | Err(_)));

    // The stalled ones are closed by the server after the handshake timeout,
    // which frees their slots.
    let start = Instant::now();
    let read = tokio::time::timeout(HANDSHAKE_TIMEOUT * 2, idle[0].read(&mut buf))
        .await
        .expect("stalled connection was never closed");
    assert!(matches!(read, Ok(0) | Err(_)));
    assert!(start.elapsed() <= HANDSHAKE_TIMEOUT + Duration::from_secs(2));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(register_ok(port).await);
}
