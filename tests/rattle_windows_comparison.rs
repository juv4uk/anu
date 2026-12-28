#![cfg(all(target_os = "windows", target_arch = "x86_64"))]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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

fn compare_program(name: &str, source: &str, root: &Path, runner: &Path) {
    let anu_source = root.join(format!("{name}.anu"));
    let rattle_source = root.join(format!("{name}.rt"));
    let executable = root.join(format!("{name}-rattle.exe"));
    let work = root.join(format!("{name}-work"));
    fs::create_dir(&work).expect("create empty Rattle work directory");
    fs::write(&anu_source, source).expect("write Anu comparison source");
    fs::write(&rattle_source, format!("#![dialect(Rust)]\n{source}"))
        .expect("write Rattle comparison source");

    let anu = run(
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("run")
            .arg(&anu_source),
        &format!("Anu fixture {name}"),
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
    println!(
        "RATTLE-WINDOWS PASS fixture={name} status={} stdout={:?} proof=not-run (--unproved)",
        anu.status.code().unwrap_or(-1),
        render(&anu.stdout)
    );
}

#[test]
fn shared_fixtures_match_rattle_windows() {
    let runner = runner_path();
    let root = temporary_directory();
    for (name, source) in PROGRAMS {
        compare_program(name, source, &root, &runner);
    }
    println!(
        "RATTLE-WINDOWS SUMMARY fixtures={} mode=portable-unproved",
        PROGRAMS.len()
    );
    fs::remove_dir_all(root).expect("remove Windows Rattle comparison directory");
}
