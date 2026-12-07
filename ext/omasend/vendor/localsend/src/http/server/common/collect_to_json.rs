use crate::http::server::common::error::AppError;
use crate::http::server::{BODY_READ_TIMEOUT, MAX_JSON_BODY_BYTES};
use http_body_util::{BodyExt, Limited};
use hyper::body::{Body, Incoming};
use hyper::StatusCode;
use serde::de::DeserializeOwned;

pub(crate) trait CollectToJson {
    async fn collect_to_json<T: DeserializeOwned>(self) -> Result<T, AppError>;
}

impl CollectToJson for Incoming {
    /// Reads the whole body, at most [MAX_JSON_BODY_BYTES] within
    /// [BODY_READ_TIMEOUT]: these bodies arrive before the user approved the
    /// peer, so their size and duration must not be up to it.
    async fn collect_to_json<T: DeserializeOwned>(self) -> Result<T, AppError> {
        // A declared length over the limit is refused without waiting for it.
        if self.size_hint().lower() > MAX_JSON_BODY_BYTES as u64 {
            return Err(AppError::Status(StatusCode::PAYLOAD_TOO_LARGE));
        }
        let collected = tokio::time::timeout(
            BODY_READ_TIMEOUT,
            Limited::new(self, MAX_JSON_BODY_BYTES).collect(),
        )
        .await
        .map_err(|_| AppError::Status(StatusCode::REQUEST_TIMEOUT))?;
        let bytes = match collected {
            Ok(collected) => collected.to_bytes(),
            Err(err) => {
                return Err(match err.downcast::<hyper::Error>() {
                    Ok(err) => AppError::Hyper(*err),
                    Err(_) => AppError::Status(StatusCode::PAYLOAD_TOO_LARGE),
                })
            }
        };
        serde_json::from_slice::<T>(&bytes).map_err(|err| {
            tracing::warn!("Failed to parse JSON body: {err:#}");
            AppError::BadRequest("Invalid JSON body".to_string())
        })
    }
}
