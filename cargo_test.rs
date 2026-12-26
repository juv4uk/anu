//! `cargo test` runs the Anu test suite.
use std::process::Command;

fn main() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let done = Command::new(python)
        .args(["-X", "utf8", "testy.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("failed to start Python");
    std::process::exit(done.code().unwrap_or(1));
}
