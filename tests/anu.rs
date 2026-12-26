use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn test_directory(name: &str) -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let path = root()
        .join("target")
        .join(format!("anu-test-{}-{name}-{ticks}", std::process::id()));
    fs::create_dir_all(&path).expect("create test output directory");
    path
}

fn anu(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anu"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("start Rust Anu executable")
}

#[test]
fn help_is_available_without_python() {
    let output = anu(&["help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("anu check <source.anu>"));
    assert!(text.contains("anu build <source.anu> <output>"));
}

#[test]
fn cli_errors_are_rendered_by_anu_to_stderr() {
    let invalid = anu(&["check"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&invalid.stderr),
        "invalid arguments; run `anu help` for usage\n"
    );

    let unknown = anu(&["not-a-command", "extra"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&unknown.stderr),
        "unknown command; run `anu help` for usage\n"
    );
}

#[test]
fn cli_rejects_paths_longer_than_4096_bytes_in_anu() {
    let too_long = "x".repeat(4097);

    let source = anu(&["check", &too_long]);
    assert_eq!(source.status.code(), Some(1));
    assert!(source.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&source.stderr),
        "argument path exceeds 4096 bytes\n"
    );

    let output = anu(&["build", "tests/core/03-control.anu", &too_long]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "argument path exceeds 4096 bytes\n"
    );
}

#[test]
fn cli_rejects_source_files_larger_than_262144_bytes_in_anu() {
    let directory = test_directory("source-limit");
    let source = directory.join("oversized.anu");
    fs::write(&source, vec![b'x'; 262145]).expect("write oversized source");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "source exceeds 262144 bytes\n"
    );

    fs::remove_dir_all(directory).expect("remove source size test directory");
}

#[test]
fn check_accepts_a_supported_integer_program() {
    let output = anu(&["check", "tests/core/03-control.anu"]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ok");
}

#[test]
fn cli_module_is_accepted_by_the_self_hosted_compiler() {
    let directory = test_directory("cli-source");
    let module =
        fs::read_to_string(root().join("language").join("cli.anu")).expect("read Anu CLI module");
    let source_path = directory.join("cli.anu");
    let source =
        format!("{module}\nfn main() {{ let name = [0u8; 16]; cli_action(&name, 0, 0); }}\n");
    fs::write(&source_path, source).expect("write CLI compiler fixture");
    let output = anu(&["check", source_path.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ok");
    fs::remove_dir_all(directory).expect("remove CLI compiler fixture");
}

#[test]
fn build_emits_a_linux_executable() {
    let directory = test_directory("build");
    let executable = directory.join("program");
    let output = anu(&[
        "build",
        "tests/core/03-control.anu",
        executable.to_str().expect("UTF-8 test path"),
    ]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = fs::read(&executable).expect("read compiled executable");
    assert!(bytes.starts_with(b"\x7fELF"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::metadata(&executable)
            .expect("read compiled executable metadata")
            .permissions();
        assert_ne!(
            permissions.mode() & 0o111,
            0,
            "compiled output is not executable"
        );
    }
    fs::remove_dir_all(directory).expect("remove test output directory");
}

#[test]
fn self_hosted_compiler_builds_its_source() {
    let directory = test_directory("self-host");
    let executable = directory.join("compiler");
    let output = anu(&[
        "build",
        "language/compiler.anu",
        executable.to_str().expect("UTF-8 test path"),
    ]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = fs::read(executable).expect("read self-built compiler");
    assert!(bytes.starts_with(b"\x7fELF"));
    fs::remove_dir_all(directory).expect("remove test output directory");
}

#[cfg(target_os = "linux")]
#[test]
fn run_executes_a_compiled_program() {
    let directory = test_directory("run");
    let source = directory.join("program.anu");
    fs::write(&source, "fn main() { println!(\"native\"); }\n").expect("write program");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "native\n");
    fs::remove_dir_all(directory).expect("remove test output directory");
}

#[test]
fn default_rational_programs_are_rejected_by_the_current_compiler() {
    let directory = test_directory("rational");
    let source = directory.join("rational.anu");
    fs::write(&source, "fn main() { let third = 1 / 3; }\n").expect("write rational fixture");
    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not yet supported"));
    fs::remove_dir_all(directory).expect("remove test output directory");
}
