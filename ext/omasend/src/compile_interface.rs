//! Compiles the TSX interface with nshs for the binaries to embed: run by
//! `scripts/build-interface.py`.

fn main() -> std::process::ExitCode {
    nsh_nshs::package_main(&omasend::ui_sets())
}
