use std::process::Command;

#[test]
fn language_suite() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let status = Command::new(python)
        .args(["-X", "utf8", "tools/test_runner.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("failed to start Python");

    assert!(status.success(), "Anu test suite failed with status {status}");
}
