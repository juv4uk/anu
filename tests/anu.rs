use std::fs;
#[cfg(target_os = "linux")]
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
#[cfg(target_os = "linux")]
use std::process::Stdio;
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
fn self_hosted_compiler_generations_are_byte_identical() {
    let directory = test_directory("self-host-parity");
    let source_path = root().join("language").join("compiler.anu");
    let source = fs::read(&source_path).expect("read self-hosted compiler source");
    let generation_one = directory.join("compiler-generation-one");
    let output = anu(&[
        "build",
        source_path.to_str().expect("UTF-8 compiler source path"),
        generation_one.to_str().expect("UTF-8 compiler output path"),
    ]);
    assert!(
        output.status.success(),
        "generation one failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let generation_one_bytes = fs::read(&generation_one).expect("read first compiler generation");
    assert!(generation_one_bytes.starts_with(b"\x7fELF"));

    let mut compiler = Command::new(&generation_one)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start first compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to first compiler generation");
    let generation_two = compiler
        .wait_with_output()
        .expect("wait for second compiler generation");
    assert!(
        generation_two.status.success(),
        "generation two failed\nstdout length: {}\nstderr: {}",
        generation_two.stdout.len(),
        String::from_utf8_lossy(&generation_two.stderr)
    );
    assert!(generation_two.stdout.starts_with(b"\x7fELF"));
    assert_eq!(
        generation_two.stdout,
        generation_one_bytes,
        "compiler generations differ: generation one is {} bytes, generation two is {} bytes",
        generation_one_bytes.len(),
        generation_two.stdout.len()
    );

    let generation_two_path = directory.join("compiler-generation-two");
    fs::write(&generation_two_path, &generation_two.stdout)
        .expect("write second compiler generation");
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(&generation_two_path)
        .expect("read second compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_two_path, permissions)
        .expect("make second compiler generation executable");

    let mut compiler = Command::new(&generation_two_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start second compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to second compiler generation");
    let generation_three = compiler
        .wait_with_output()
        .expect("wait for third compiler generation");
    assert!(
        generation_three.status.success(),
        "generation three failed\nstdout length: {}\nstderr: {}",
        generation_three.stdout.len(),
        String::from_utf8_lossy(&generation_three.stderr)
    );
    assert!(generation_three.stdout.starts_with(b"\x7fELF"));
    assert_eq!(
        generation_three.stdout,
        generation_two.stdout,
        "compiler generations differ: generation two is {} bytes, generation three is {} bytes",
        generation_two.stdout.len(),
        generation_three.stdout.len()
    );

    let generation_three_path = directory.join("compiler-generation-three");
    fs::write(&generation_three_path, &generation_three.stdout)
        .expect("write third compiler generation");
    let mut permissions = fs::metadata(&generation_three_path)
        .expect("read third compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_three_path, permissions)
        .expect("make third compiler generation executable");

    let programs: [(&str, &str, &[u8]); 2] = [
        ("control", include_str!("core/03-control.anu"), b"120 5\n"),
        ("arrays", include_str!("core/05-arrays.anu"), b"42\n"),
    ];
    for (name, program, expected_stdout) in programs {
        let mut compiler = Command::new(&generation_three_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start third compiler generation");
        compiler
            .stdin
            .take()
            .expect("compiler stdin is piped")
            .write_all(program.as_bytes())
            .expect("send program to third compiler generation");
        let compiled_program = compiler
            .wait_with_output()
            .expect("wait for compiled program");
        assert!(
            compiled_program.status.success(),
            "generation three failed to compile {name}\nstdout length: {}\nstderr: {}",
            compiled_program.stdout.len(),
            String::from_utf8_lossy(&compiled_program.stderr)
        );
        assert!(compiled_program.stdout.starts_with(b"\x7fELF"));

        let executable = directory.join(format!("self-hosted-{name}"));
        fs::write(&executable, compiled_program.stdout).expect("write self-hosted program");
        let mut permissions = fs::metadata(&executable)
            .expect("read self-hosted program metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&executable, permissions).expect("make self-hosted program executable");

        let output = Command::new(&executable)
            .output()
            .expect("run self-hosted program");
        assert!(
            output.status.success(),
            "self-hosted {name} program failed\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected_stdout, "wrong output from {name}");
        assert!(output.stderr.is_empty());
    }

    fs::remove_dir_all(directory).expect("remove self-host parity directory");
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
