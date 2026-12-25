//! `cargo test` запускає проби Anu.
use std::process::Command;

fn main() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let done = Command::new(python)
        .args(["-X", "utf8", "testy.py"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/anu"))
        .status()
        .expect("не запустився Python");
    std::process::exit(done.code().unwrap_or(1));
}
