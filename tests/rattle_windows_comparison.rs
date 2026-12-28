#![cfg(all(target_os = "windows", target_arch = "x86_64"))]

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const PROGRAMS: &[(&str, &str)] = &[
    ("arithmetic", include_str!("rattle/arithmetic.anu")),
    ("loop", include_str!("rattle/loop.anu")),
    ("array", include_str!("rattle/array.anu")),
    ("branch", include_str!("rattle/branch.anu")),
    ("branch_else", include_str!("rattle/branch_else.anu")),
    ("equality", include_str!("rattle/equality.anu")),
    ("ordering", include_str!("rattle/ordering.anu")),
    ("functions", include_str!("rattle/functions.anu")),
    (
        "division_remainder",
        include_str!("rattle/division_remainder.anu"),
    ),
    ("structs", include_str!("rattle/structs.anu")),
    ("power_of_two", include_str!("rattle/power_of_two.anu")),
    ("nested_loop", include_str!("rattle/nested_loop.anu")),
    (
        "array_of_structs",
        include_str!("rattle/array_of_structs.anu"),
    ),
    ("nested_arrays", include_str!("rattle/nested_arrays.anu")),
    ("short_circuit", include_str!("rattle/short_circuit.anu")),
    (
        "recursive_function",
        include_str!("rattle/recursive_function.anu"),
    ),
    (
        "avx2_fill",
        include_str!(concat!("self-hosting/avx2-fill", ".", "anu")),
    ),
];

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn runner_path() -> PathBuf {
    let path = env::var_os("RATTLE_WINDOWS_RUNNER")
        .map(PathBuf::from)
        .expect("set RATTLE_WINDOWS_RUNNER to the pinned rattle-run.ps1 path");
    assert!(
        path.is_file(),
        "RATTLE_WINDOWS_RUNNER does not name a file: {}",
        path.display()
    );
    path
}

fn temporary_directory() -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let path = env::temp_dir().join(format!("anu-rattle-windows-{}-{ticks}", std::process::id()));
    fs::create_dir(&path).expect("create Windows Rattle comparison directory");
    path
}

fn run(command: &mut Command, description: &str) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"));
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn render(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

fn compile_from_stdin(compiler: &Path, args: &[&str], source: &[u8], description: &str) -> Output {
    let mut child = Command::new(compiler)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"));
    child
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(source)
        .unwrap_or_else(|error| panic!("cannot send source to {description}: {error}"));
    child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("cannot collect {description} output: {error}"))
}

fn build_self_hosted_generation_seven(directory: &Path) -> PathBuf {
    let mut source = fs::read_to_string(project_root().join("language").join("compiler.anu"))
        .expect("read self-hosted compiler source");
    let target_pe = "const TARGET_PE: u32 = 0;";
    assert_eq!(source.matches(target_pe).count(), 1);
    source = source.replacen(target_pe, "const TARGET_PE: u32 = 1;", 1);
    source.push_str("\nmod __anu_default_fraction {\n");
    source.push_str(include_str!("../lib/fraction.anu"));
    source.push_str("\n}\nuse __anu_default_fraction::Fraction;\n");

    let mut compiler = PathBuf::from(env!("CARGO_BIN_EXE_anu"));
    let mut previous_generation: Option<Vec<u8>> = None;
    for generation in 1..=7 {
        let args: &[&str] = if generation == 1 {
            &["--compile-stdin"]
        } else {
            &[]
        };
        let output = compile_from_stdin(
            &compiler,
            args,
            source.as_bytes(),
            &format!("Windows self-hosted generation {generation}"),
        );
        assert!(
            output.status.success(),
            "self-hosted generation {generation} failed\nstdout length: {}\nstderr: {}",
            output.stdout.len(),
            render(&output.stderr)
        );
        assert!(output.stdout.starts_with(b"MZ"));
        assert!(output.stderr.is_empty());
        if let Some(previous) = &previous_generation {
            assert_eq!(
                &output.stdout, previous,
                "self-hosted Windows compiler generations differ at generation {generation}"
            );
        }

        compiler = directory.join(format!("anu-generation-{generation}.exe"));
        fs::write(&compiler, &output.stdout).expect("write self-hosted compiler generation");
        previous_generation = Some(output.stdout);
    }
    compiler
}

fn compare_program(name: &str, source: &str, root: &Path, runner: &Path, generation: &Path) {
    let anu_source = root.join(format!("{name}.anu"));
    let rust_source = root.join(format!("{name}.rs"));
    let rattle_source = root.join(format!("{name}.rt"));
    let rust_executable = root.join(format!("{name}-rustc.exe"));
    let executable = root.join(format!("{name}-rattle.exe"));
    let work = root.join(format!("{name}-work"));
    fs::create_dir(&work).expect("create empty Rattle work directory");
    fs::write(&anu_source, source).expect("write Anu comparison source");
    fs::write(&rust_source, source).expect("write Rust comparison source");
    fs::write(&rattle_source, format!("#![dialect(Rust)]\n{source}"))
        .expect("write Rattle comparison source");

    let anu = run(
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("run")
            .arg(&anu_source),
        &format!("Anu fixture {name}"),
    );

    let rustc_build = run(
        Command::new("rustc")
            .args(["--edition=2021", "--crate-name"])
            .arg(format!("anu_{name}"))
            .arg(&rust_source)
            .arg("-o")
            .arg(&rust_executable),
        &format!("rustc build for {name}"),
    );
    assert!(
        rust_executable.is_file(),
        "rustc did not create {}\nstdout: {}\nstderr: {}",
        rust_executable.display(),
        render(&rustc_build.stdout),
        render(&rustc_build.stderr)
    );
    let rustc = run(
        &mut Command::new(&rust_executable),
        &format!("rustc executable {name}"),
    );

    let rattle_build = run(
        Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(runner)
            .args(["--portable", "--unproved", "--build-only", "--work"])
            .arg(&work)
            .args(["--output"])
            .arg(&executable)
            .arg(&rattle_source),
        &format!("Rattle-Wins-11 build for {name} (--unproved)"),
    );
    assert!(
        executable.is_file(),
        "Rattle did not create {}\nstdout: {}\nstderr: {}",
        executable.display(),
        render(&rattle_build.stdout),
        render(&rattle_build.stderr)
    );

    let rattle = run(
        &mut Command::new(&executable),
        &format!("Rattle-Wins-11 executable {name}"),
    );
    let generation_output = compile_from_stdin(
        generation,
        &[],
        source.as_bytes(),
        &format!("self-hosted generation seven compile for {name}"),
    );
    assert!(
        generation_output.status.success(),
        "self-hosted generation seven rejected {name}\nstderr: {}",
        render(&generation_output.stderr)
    );
    assert!(generation_output.stdout.starts_with(b"MZ"));
    assert!(generation_output.stderr.is_empty());
    let generation_executable = root.join(format!("{name}-anu-generation-seven.exe"));
    fs::write(&generation_executable, generation_output.stdout)
        .expect("write self-hosted fixture executable");
    let generation_result = run(
        &mut Command::new(&generation_executable),
        &format!("self-hosted generation seven executable {name}"),
    );
    assert_eq!(
        anu.status.code(),
        rustc.status.code(),
        "exit status differs between Anu and rustc for {name}\nAnu stdout: {}\nRust stdout: {}",
        render(&anu.stdout),
        render(&rustc.stdout)
    );
    assert_eq!(
        anu.stdout,
        rustc.stdout,
        "stdout differs between Anu and rustc for {name}\nAnu: {}\nRust: {}",
        render(&anu.stdout),
        render(&rustc.stdout)
    );
    assert_eq!(
        anu.stderr,
        rustc.stderr,
        "stderr differs between Anu and rustc for {name}\nAnu: {}\nRust: {}",
        render(&anu.stderr),
        render(&rustc.stderr)
    );
    assert_eq!(
        anu.status.code(),
        rattle.status.code(),
        "exit status differs for {name}\nAnu stdout: {}\nRattle stdout: {}",
        render(&anu.stdout),
        render(&rattle.stdout)
    );
    assert_eq!(
        anu.stdout,
        rattle.stdout,
        "stdout differs for {name}\nAnu: {}\nRattle: {}",
        render(&anu.stdout),
        render(&rattle.stdout)
    );
    assert_eq!(
        anu.stderr,
        rattle.stderr,
        "stderr differs for {name}\nAnu: {}\nRattle: {}",
        render(&anu.stderr),
        render(&rattle.stderr)
    );
    assert_eq!(
        anu.status.code(),
        generation_result.status.code(),
        "exit status differs between Anu and self-hosted generation seven for {name}"
    );
    assert_eq!(
        anu.stdout,
        generation_result.stdout,
        "stdout differs between Anu and self-hosted generation seven for {name}\nAnu: {}\nGeneration seven: {}",
        render(&anu.stdout),
        render(&generation_result.stdout)
    );
    assert_eq!(
        anu.stderr, generation_result.stderr,
        "stderr differs between Anu and self-hosted generation seven for {name}"
    );
    println!(
        "WINDOWS-COMPARISON PASS fixture={name} status={} stdout={:?} compilers=anu-cli,anu-generation-7,rustc,rattle proof=not-run (--unproved)",
        anu.status.code().unwrap_or(-1),
        render(&anu.stdout)
    );
}

#[test]
fn shared_fixtures_match_rattle_windows() {
    let runner = runner_path();
    let root = temporary_directory();
    let generation_seven = build_self_hosted_generation_seven(&root);
    for (name, source) in PROGRAMS {
        compare_program(name, source, &root, &runner, &generation_seven);
    }
    println!(
        "WINDOWS-COMPARISON SUMMARY fixtures={} compilers=anu-cli,anu-generation-7,rustc,rattle mode=portable-unproved",
        PROGRAMS.len()
    );
    fs::remove_dir_all(root).expect("remove Windows Rattle comparison directory");
}
