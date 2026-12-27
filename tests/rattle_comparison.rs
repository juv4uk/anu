use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "linux")]
const COMPARISON_OUTPUT_CAPACITY: usize = 256;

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
];

#[cfg(target_os = "linux")]
struct ProgramResult {
    name: &'static str,
    anu: Output,
    reference: Output,
}

fn temporary_directory(prefix: &str) -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("{prefix}-{}-{ticks}", std::process::id()));
    fs::create_dir_all(&path).expect("create Rattle comparison directory");
    path
}

fn run_output(command: &mut Command, description: &str) -> Output {
    command.output().unwrap_or_else(|error| {
        panic!("cannot start {description}: {error}");
    })
}

fn run(command: &mut Command, description: &str) -> Output {
    let output = run_output(command, description);
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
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
    run_output(&mut program, &format!("Rattle program {name}"))
}

#[cfg(target_os = "linux")]
fn compile_and_run_rustc(
    compiler: &str,
    source: &PathBuf,
    executable: &PathBuf,
    name: &str,
) -> Output {
    let mut build = Command::new(compiler);
    build
        .arg("--edition=2021")
        .arg("--crate-name")
        .arg(name)
        .arg(source)
        .arg("-o")
        .arg(executable);
    run(&mut build, &format!("rustc build for {name}"));

    let mut program = Command::new(executable);
    run_output(&mut program, &format!("rustc program {name}"))
}

#[cfg(target_os = "linux")]
fn exit_code(output: &Output) -> i32 {
    output.status.code().unwrap_or(-1)
}

#[cfg(target_os = "linux")]
fn byte_array(output: &[u8]) -> String {
    let values = (0..COMPARISON_OUTPUT_CAPACITY)
        .map(|index| output.get(index).copied().unwrap_or(0))
        .map(|byte| format!("{byte}u8"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{values}]")
}

#[cfg(target_os = "linux")]
fn result_check_call(
    case_index: usize,
    program: usize,
    result: &ProgramResult,
    reference_output: &str,
    reference_status: i32,
    reference_stderr_length: usize,
) -> String {
    format!(
        "comparison_results_match({program}, &anu_output_{case_index}, {}, {}, {}, &{reference_output}, {}, {reference_status}, {reference_stderr_length})",
        result.anu.stdout.len(),
        exit_code(&result.anu),
        result.anu.stderr.len(),
        result.reference.stdout.len(),
    )
}

#[cfg(target_os = "linux")]
fn result_checker_source(results: &[ProgramResult]) -> String {
    let mut source = include_str!("../language/rattle-check.anu").to_owned();
    source.push_str("\nfn main() {\n");

    for (program, result) in results.iter().enumerate() {
        source.push_str(&format!(
            "    let anu_output_{program} = {};\n",
            byte_array(&result.anu.stdout)
        ));
        source.push_str(&format!(
            "    let reference_output_{program} = {};\n",
            byte_array(&result.reference.stdout)
        ));
        let call = result_check_call(
            program,
            program,
            result,
            &format!("reference_output_{program}"),
            exit_code(&result.reference),
            result.reference.stderr.len(),
        );
        source.push_str(&format!(
            "    if !{call} {{ println!(\"Anu/reference result mismatch: {}\"); return; }}\n",
            result.name
        ));
    }

    if let Some(result) = results.first() {
        source.push_str("    let mut different_output = reference_output_0;\n");
        source.push_str("    different_output[0] = 0;\n");
        let output_mismatch = result_check_call(
            0,
            0,
            result,
            "different_output",
            exit_code(&result.reference),
            result.reference.stderr.len(),
        );
        source.push_str(&format!(
            "    if {output_mismatch} {{ println!(\"Anu result checker accepted different stdout\"); return; }}\n"
        ));

        let status_mismatch = result_check_call(
            0,
            0,
            result,
            "reference_output_0",
            exit_code(&result.reference) + 1,
            result.reference.stderr.len(),
        );
        source.push_str(&format!(
            "    if {status_mismatch} {{ println!(\"Anu result checker accepted a failed status\"); return; }}\n"
        ));

        let stderr_mismatch = result_check_call(
            0,
            0,
            result,
            "reference_output_0",
            exit_code(&result.reference),
            1,
        );
        source.push_str(&format!(
            "    if {stderr_mismatch} {{ println!(\"Anu result checker accepted stderr\"); return; }}\n"
        ));

        let unknown_program = result_check_call(
            0,
            99,
            result,
            "reference_output_0",
            exit_code(&result.reference),
            result.reference.stderr.len(),
        );
        source.push_str(&format!(
            "    if {unknown_program} {{ println!(\"Anu result checker accepted an unknown program\"); return; }}\n"
        ));
    }

    source.push_str("    println!(\"Anu shared-core result checks passed\");\n}\n");
    source
}

#[cfg(target_os = "linux")]
fn run_result_checker(results: &[ProgramResult], directory: &PathBuf) {
    let checker_path = directory.join("comparison-checker.anu");
    fs::write(&checker_path, result_checker_source(results)).expect("write Anu result checker");
    let mut checker = Command::new(env!("CARGO_BIN_EXE_anu"));
    checker.arg("run").arg(&checker_path);
    let output = run(&mut checker, "Anu shared-core result checker");
    assert_eq!(
        output.stdout,
        b"Anu shared-core result checks passed\n",
        "unexpected Anu checker output: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        output.stderr.is_empty(),
        "Anu result checker wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[cfg(target_os = "linux")]
fn shared_core_result_checker_contract_runs_without_reference_compiler() {
    let directory = temporary_directory("comparison-checker-contract");
    let source_path = directory.join("arithmetic.anu");
    fs::write(&source_path, PROGRAMS[0].1).expect("write Anu checker input");

    let mut anu = Command::new(env!("CARGO_BIN_EXE_anu"));
    anu.arg("run").arg(&source_path);
    let output = run(&mut anu, "Anu checker input");
    let result = ProgramResult {
        name: "arithmetic",
        anu: output.clone(),
        reference: output,
    };

    run_result_checker(&[result], &directory);

    fs::remove_dir_all(directory).expect("remove Anu checker contract directory");
}

#[test]
fn shared_core_programs_are_accepted_by_anu() {
    let directory = temporary_directory("comparison-anu-check");

    for (name, source) in PROGRAMS {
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
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn shared_core_programs_match_rattle() {
    assert!(
        cfg!(target_os = "linux"),
        "Rattle comparison tests require Linux x86-64"
    );
    let compiler = std::env::var("RATTLE_COMPILER").expect("set RATTLE_COMPILER");
    let library = std::env::var("RATTLE_LIBRARY").expect("set RATTLE_LIBRARY");
    let directory = temporary_directory("comparison-rattle");

    let mut results = Vec::new();
    for (name, source) in PROGRAMS {
        let anu_source = directory.join(format!("{name}.anu"));
        let rattle_source = directory.join(format!("{name}.rt"));
        let rattle_executable = directory.join(name);
        fs::write(&anu_source, source).expect("write Anu comparison source");
        fs::write(&rattle_source, format!("#![dialect(Rust)]\n{source}"))
            .expect("write Rattle comparison source");

        let mut anu = Command::new(env!("CARGO_BIN_EXE_anu"));
        anu.arg("run").arg(&anu_source);
        let anu_output = run_output(&mut anu, &format!("Anu program {name}"));

        let rattle_output = compile_and_run_rattle(
            &compiler,
            &library,
            &rattle_source,
            &rattle_executable,
            name,
        );

        results.push(ProgramResult {
            name: *name,
            anu: anu_output,
            reference: rattle_output,
        });
    }

    run_result_checker(&results, &directory);

    fs::remove_dir_all(directory).expect("remove Rattle comparison directory");
}

#[test]
#[cfg(target_os = "linux")]
fn shared_core_programs_match_rustc() {
    let compiler = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let directory = temporary_directory("comparison-rustc");

    let mut results = Vec::new();
    for (name, source) in PROGRAMS {
        let anu_source = directory.join(format!("{name}.anu"));
        let rustc_source = directory.join(format!("{name}.rs"));
        let rustc_executable = directory.join(name);
        fs::write(&anu_source, source).expect("write Anu comparison source");
        fs::write(&rustc_source, source).expect("write rustc comparison source");

        let mut anu = Command::new(env!("CARGO_BIN_EXE_anu"));
        anu.arg("run").arg(&anu_source);
        let anu_output = run_output(&mut anu, &format!("Anu program {name}"));
        let rustc_output = compile_and_run_rustc(&compiler, &rustc_source, &rustc_executable, name);

        results.push(ProgramResult {
            name: *name,
            anu: anu_output,
            reference: rustc_output,
        });
    }

    run_result_checker(&results, &directory);

    fs::remove_dir_all(directory).expect("remove rustc comparison directory");
}
