use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

const PROGRAMS: &[(&str, &str, &str)] = &[
    ("arithmetic", include_str!("rattle/arithmetic.anu"), "38\n"),
    ("loop", include_str!("rattle/loop.anu"), "15\n"),
    ("array", include_str!("rattle/array.anu"), "13\n"),
];

fn temporary_directory() -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("rattle-comparison-{}-{ticks}", std::process::id()));
    fs::create_dir_all(&path).expect("create Rattle comparison directory");
    path
}

fn run(command: &mut Command, description: &str) -> Output {
    let output = command.output().unwrap_or_else(|error| {
        panic!("cannot start {description}: {error}");
    });
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn compile_and_run_rattle(
    compiler: &str,
    library: &str,
    source: &PathBuf,
    executable: &PathBuf,
    name: &str,
) -> Output {
    let library = PathBuf::from(library);
    let mut build = Command::new(compiler);
    build
        .arg("build")
        .arg("--unproved")
        .arg("--crate-name")
        .arg(name)
        .arg("--output")
        .arg(executable)
        .arg("--library-crates")
        .arg("core,os,access,heap,global,alloc,std")
        .arg(format!(
            "core={}",
            library.join("core/src/lib.rt").display()
        ))
        .arg(format!(
            "os={},core",
            library.join("os/src/lib.rt").display()
        ))
        .arg(format!(
            "access={},core,os",
            library.join("access/src/lib.rt").display()
        ))
        .arg(format!(
            "heap={},core,access,os",
            library.join("heap/src/lib.rt").display()
        ))
        .arg(format!(
            "global={},core",
            library.join("global/src/lib.rt").display()
        ))
        .arg(format!(
            "alloc={},core,global",
            library.join("alloc/src/lib.rt").display()
        ))
        .arg(format!(
            "std={},core,access,alloc,global,heap,os",
            library.join("std/src/lib.rt").display()
        ))
        .arg(format!("{name}={},core,std", source.display()));
    run(&mut build, &format!("Rattle build for {name}"));

    let mut program = Command::new(executable);
    run(&mut program, &format!("Rattle program {name}"))
}

#[test]
fn shared_core_programs_are_accepted_by_anu() {
    let directory = temporary_directory();

    for (name, source, _) in PROGRAMS {
        let anu_source = directory.join(format!("{name}.anu"));
        fs::write(&anu_source, source).expect("write Anu comparison source");

        let mut check = Command::new(env!("CARGO_BIN_EXE_anu"));
        check.arg("check").arg(&anu_source);
        let output = run(&mut check, &format!("Anu check for {name}"));
        assert_eq!(output.stdout, b"ok\n", "unexpected check output for {name}");
        assert!(
            output.stderr.is_empty(),
            "Anu check wrote stderr for {name}"
        );
    }

    fs::remove_dir_all(directory).expect("remove Anu fixture check directory");
}

#[test]
#[ignore = "requires the pinned Rattle toolchain; run in the rattle-comparison CI job"]
fn shared_core_programs_match_rattle() {
    assert!(
        cfg!(target_os = "linux"),
        "Rattle comparison tests require Linux x86-64"
    );
    let compiler = std::env::var("RATTLE_COMPILER").expect("set RATTLE_COMPILER");
    let library = std::env::var("RATTLE_LIBRARY").expect("set RATTLE_LIBRARY");
    let directory = temporary_directory();

    for (name, source, expected) in PROGRAMS {
        let anu_source = directory.join(format!("{name}.anu"));
        let rattle_source = directory.join(format!("{name}.rt"));
        let rattle_executable = directory.join(name);
        fs::write(&anu_source, source).expect("write Anu comparison source");
        fs::write(&rattle_source, format!("#![dialect(Rust)]\n{source}"))
            .expect("write Rattle comparison source");

        let mut anu = Command::new(env!("CARGO_BIN_EXE_anu"));
        anu.arg("run").arg(&anu_source);
        let anu_output = run(&mut anu, &format!("Anu program {name}"));

        let rattle_output = compile_and_run_rattle(
            &compiler,
            &library,
            &rattle_source,
            &rattle_executable,
            name,
        );

        assert_eq!(
            anu_output.stdout, rattle_output.stdout,
            "Anu and Rattle stdout differ for {name}"
        );
        assert_eq!(
            anu_output.status.code(),
            rattle_output.status.code(),
            "Anu and Rattle exit codes differ for {name}"
        );
        assert_eq!(
            String::from_utf8_lossy(&anu_output.stdout),
            *expected,
            "unexpected shared result for {name}"
        );
        assert!(anu_output.stderr.is_empty(), "Anu wrote stderr for {name}");
        assert!(
            rattle_output.stderr.is_empty(),
            "Rattle program wrote stderr for {name}: {}",
            String::from_utf8_lossy(&rattle_output.stderr)
        );
    }

    fs::remove_dir_all(directory).expect("remove Rattle comparison directory");
}
