use std::path::Path;
use std::process::Command;

fn check(name: &str) -> std::process::Output {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/verification/month_range")
        .join(name);
    Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("check")
        .arg(path)
        .output()
        .expect("run anu check")
}

fn assert_outside_asserted_range(name: &str) {
    let output = check(name);
    assert!(
        !output.status.success(),
        "check accepted an out-of-range literal in {name}: {output:?}"
    );
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(diagnostic.contains("asserted range"), "{diagnostic}");
}

#[test]
fn rejects_literal_outside_asserted_range() {
    assert_outside_asserted_range("core.anu");
}

#[test]
fn rejects_literal_below_asserted_range() {
    assert_outside_asserted_range("below.anu");
}

#[test]
fn accepts_literal_range_boundaries() {
    let output = check("valid.anu");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn leaves_dynamic_arguments_to_runtime_assertions() {
    let output = check("dynamic.anu");
    assert!(output.status.success(), "{output:?}");
}
