use std::fs;
#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::path::Path;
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
    (
        "typed_array_context",
        include_str!("rattle/typed_array_context.anu"),
    ),
    (
        "mutable_array_and_procedure",
        include_str!("rattle/mutable_array_and_procedure.anu"),
    ),
    ("crate_import", include_str!("rattle/crate_import.anu")),
];

#[cfg(target_os = "linux")]
struct ProgramResult {
    program: usize,
    name: String,
    anu: Output,
    reference: Output,
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
struct EvaluatorFuzzCase {
    id: u32,
    seed: u32,
    operation_count: u32,
    output_count: u32,
    error: u32,
    expected_stdout: String,
    source: String,
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
struct GrammarMutationCase {
    id: u32,
    should_accept: bool,
    expected_line: u32,
    source: String,
}

fn temporary_directory(prefix: &str) -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("{prefix}-{}-{ticks}", std::process::id()));
    fs::create_dir(&path).expect("create Rattle comparison directory");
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
fn rattle_build_command(
    compiler: &str,
    library: &str,
    source: &Path,
    executable: &Path,
    name: &str,
) -> Command {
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
    build
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn compile_and_run_rattle(
    compiler: &str,
    library: &str,
    source: &Path,
    executable: &Path,
    name: &str,
) -> Output {
    let mut build = rattle_build_command(compiler, library, source, executable, name);
    run(&mut build, &format!("Rattle build for {name}"));

    let mut program = Command::new(executable);
    run_output(&mut program, &format!("Rattle program {name}"))
}

#[cfg(target_os = "linux")]
fn rustc_build_command(compiler: &str, source: &Path, executable: &Path, name: &str) -> Command {
    let mut build = Command::new(compiler);
    build
        .arg("--edition=2021")
        .arg("--crate-name")
        .arg(name)
        .arg(source)
        .arg("-o")
        .arg(executable);
    build
}

#[cfg(target_os = "linux")]
fn compile_and_run_rustc(compiler: &str, source: &Path, executable: &Path, name: &str) -> Output {
    let mut build = rustc_build_command(compiler, source, executable, name);
    run(&mut build, &format!("rustc build for {name}"));

    let mut program = Command::new(executable);
    run_output(&mut program, &format!("rustc program {name}"))
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn write_executable(path: &Path, bytes: &[u8]) {
    let name = path
        .file_name()
        .expect("executable path has a file name")
        .to_string_lossy();
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    let temporary = path.with_file_name(format!(".{name}-{}-{ticks}.tmp", std::process::id()));
    fs::write(&temporary, bytes)
        .unwrap_or_else(|error| panic!("write {}: {error}", temporary.display()));
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&temporary, fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|error| panic!("make {} executable: {error}", temporary.display()));
    fs::rename(&temporary, path)
        .unwrap_or_else(|error| panic!("publish {}: {error}", path.display()));
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn run_anu_compiler(compiler: &Path, source: &[u8], description: &str) -> Output {
    let mut child = Command::new(compiler)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"));
    child
        .stdin
        .take()
        .expect("Anu compiler stdin is piped")
        .write_all(source)
        .unwrap_or_else(|error| panic!("send source to {description}: {error}"));
    child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("wait for {description}: {error}"))
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn run_program_with_stdin(program: &Path, input: &[u8], description: &str) -> Output {
    let mut child = Command::new(program)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"));
    child
        .stdin
        .take()
        .expect("Anu checker stdin is piped")
        .write_all(input)
        .unwrap_or_else(|error| panic!("send source to {description}: {error}"));
    child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("wait for {description}: {error}"))
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn compile_anu(compiler: &Path, source: &[u8], executable: &Path, description: &str) {
    let output = run_anu_compiler(compiler, source, description);
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.starts_with(b"\x7fELF"),
        "{description} did not emit a Linux ELF executable"
    );
    assert!(
        output.stderr.is_empty(),
        "{description} emitted diagnostics: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    write_executable(executable, &output.stdout);
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn self_hosted_compilers(directory: &Path) -> Vec<(String, PathBuf)> {
    let seed = directory.join("anu-seed");
    let seed_bytes = include_bytes!("../generated/anu-seed-linux-x86_64");
    assert!(
        seed_bytes.starts_with(b"\x7fELF"),
        "Anu seed is not Linux ELF"
    );
    write_executable(&seed, seed_bytes);

    let compiler_source =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("language/compiler.anu"))
            .expect("read Anu compiler source");
    let fraction_source =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lib/fraction.anu"))
            .expect("read Anu default fraction module");
    let compiler_source = format!(
        "{compiler_source}\nmod __anu_default_fraction {{\n{fraction_source}\n}}\nuse crate::__anu_default_fraction::Fraction;\n"
    );
    let mut compilers = vec![("seed".to_owned(), seed)];
    let mut previous = compilers[0].1.clone();
    let mut first_generation = None;

    for generation in 1..=7 {
        let name = format!("generation-{generation}");
        let executable = directory.join(&name);
        compile_anu(
            &previous,
            compiler_source.as_bytes(),
            &executable,
            &format!("Anu {name} compiler"),
        );
        let bytes = fs::read(&executable).expect("read generated Anu compiler");
        if let Some(first) = &first_generation {
            assert_eq!(
                &bytes, first,
                "self-hosted Anu generations differ at {name}"
            );
        } else {
            first_generation = Some(bytes);
        }
        compilers.push((name, executable.clone()));
        previous = executable;
    }

    compilers
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn cargo_cli_embeds_the_seventh_self_hosted_generation() {
    let directory = temporary_directory("cargo-self-hosted-generation");
    let compilers = self_hosted_compilers(&directory);
    assert_eq!(
        option_env!("ANU_SELF_HOSTED_GENERATION"),
        Some("7"),
        "native Cargo build must verify seven self-hosted compiler generations"
    );
    let embedded = fs::read(env!("ANU_SELF_HOSTED_COMPILER"))
        .expect("read compiler embedded by the native Cargo build");
    let seventh_generation = fs::read(&compilers.last().expect("seventh generation").1)
        .expect("read seventh self-hosted compiler generation");

    assert_eq!(
        embedded, seventh_generation,
        "native Cargo CLI must embed the seventh self-hosted compiler generation"
    );

    fs::remove_dir_all(directory).expect("remove Cargo self-hosting test directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn compile_and_run_anu(compiler: &Path, source: &str, executable: &Path, name: &str) -> Output {
    compile_anu(
        compiler,
        source.as_bytes(),
        executable,
        &format!("Anu {name}"),
    );
    let mut program = Command::new(executable);
    run_output(&mut program, &format!("Anu program {name}"))
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn assert_generated_program_output(
    compiler: &str,
    output: &Output,
    expected_output: &str,
    source: &str,
) {
    assert!(
        output.status.success(),
        "generated program failed under {compiler} with {}\nstdout: {}\nstderr: {}\nsource:\n{source}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        expected_output.as_bytes(),
        "generated program output differs under {compiler}\nsource:\n{source}"
    );
    assert!(
        output.stderr.is_empty(),
        "generated program wrote stderr under {compiler}: {}\nsource:\n{source}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn fuzz_number(lines: &mut std::str::Lines<'_>, description: &str) -> u32 {
    lines
        .next()
        .unwrap_or_else(|| panic!("Anu evaluator fuzzer omitted {description}"))
        .parse()
        .unwrap_or_else(|error| {
            panic!("Anu evaluator fuzzer returned invalid {description}: {error}")
        })
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn parse_evaluator_fuzz_report(output: &[u8]) -> Vec<EvaluatorFuzzCase> {
    let report = String::from_utf8(output.to_vec()).expect("Anu evaluator fuzzer output is UTF-8");
    let mut lines = report.lines();
    assert_eq!(lines.next(), Some("ANU-EVALUATOR-FUZZ-V1"));
    let case_count = fuzz_number(&mut lines, "case count") as usize;
    let mut cases = Vec::with_capacity(case_count);

    for expected_id in 0..case_count {
        assert_eq!(
            lines.next(),
            Some("--CASE--"),
            "missing evaluator case marker"
        );
        let id = fuzz_number(&mut lines, "case id");
        assert_eq!(id as usize, expected_id, "evaluator cases are out of order");
        let seed = fuzz_number(&mut lines, "case seed");
        let operation_count = fuzz_number(&mut lines, "operation count");
        let output_count = fuzz_number(&mut lines, "expected output count");
        let error = fuzz_number(&mut lines, "expected stop code");
        assert!(
            error <= 2,
            "Anu evaluator fuzzer returned unknown stop code {error}"
        );
        assert!(output_count <= operation_count);
        assert_eq!(error == 0, output_count == operation_count);

        assert_eq!(lines.next(), Some("--EXPECTED--"));
        let expected_lines = (0..output_count)
            .map(|_| {
                lines
                    .next()
                    .expect("Anu evaluator fuzzer omitted an expected value")
            })
            .collect::<Vec<_>>();
        let expected_stdout = if expected_lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", expected_lines.join("\n"))
        };

        assert_eq!(lines.next(), Some("--SOURCE--"));
        let mut source_lines = Vec::new();
        let mut found_end = false;
        for line in lines.by_ref() {
            if line == "--END-CASE--" {
                found_end = true;
                break;
            }
            source_lines.push(line);
        }
        assert!(
            found_end,
            "Anu evaluator fuzzer omitted the end-case marker"
        );
        let source = format!("{}\n", source_lines.join("\n"));
        assert!(source.contains("fn main() {\n"));
        assert!(source.ends_with("}\n"));

        cases.push(EvaluatorFuzzCase {
            id,
            seed,
            operation_count,
            output_count,
            error,
            expected_stdout,
            source,
        });
    }

    assert!(
        lines.next().is_none(),
        "unexpected data after evaluator cases"
    );
    cases
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn assert_evaluator_fuzz_result(compiler: &str, case: &EvaluatorFuzzCase, output: &Output) {
    assert_eq!(
        output.status.success(),
        case.error == 0,
        "evaluator case {} had unexpected termination under {compiler}: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
        case.id,
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        case.source
    );
    assert_eq!(
        output.stdout,
        case.expected_stdout.as_bytes(),
        "evaluator case {} had unexpected output under {compiler}\nsource:\n{}",
        case.id,
        case.source
    );
    if case.error == 0 {
        assert!(
            output.stderr.is_empty(),
            "successful evaluator case {} wrote stderr under {compiler}: {}",
            case.id,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn run_evaluator_fuzzer(
    anu_compilers: &[(String, PathBuf)],
    rustc: &str,
    rattle_compiler: &str,
    rattle_library: &str,
    directory: &Path,
) {
    let generator_source = include_str!("generators/evaluator_fuzz.anu");
    let mut reference_report = None;

    for (compiler_name, anu_compiler) in anu_compilers {
        let generator_executable = directory.join(format!("evaluator-fuzzer-{compiler_name}"));
        compile_anu(
            anu_compiler,
            generator_source.as_bytes(),
            &generator_executable,
            &format!("Anu evaluator fuzzer with {compiler_name}"),
        );
        let mut generator = Command::new(&generator_executable);
        let output = run_output(
            &mut generator,
            &format!("Anu evaluator fuzzer with {compiler_name}"),
        );
        assert!(
            output.status.success(),
            "Anu evaluator fuzzer failed with {} under {compiler_name}\nstdout: {}\nstderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "Anu evaluator fuzzer wrote stderr under {compiler_name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        if let Some(reference) = &reference_report {
            assert_eq!(
                &output.stdout, reference,
                "Anu evaluator output differs under {compiler_name}"
            );
        } else {
            reference_report = Some(output.stdout);
        }
    }

    let report = reference_report.expect("Anu evaluator fuzzer ran with a compiler");
    let cases = parse_evaluator_fuzz_report(&report);
    assert_eq!(cases.len(), 5, "unexpected evaluator case count");
    let expected_errors = [0, 1, 2, 1, 1];
    let expected_outputs = [48, 47, 47, 47, 47];
    for (case, (&expected_error, &expected_output_count)) in cases
        .iter()
        .zip(expected_errors.iter().zip(expected_outputs.iter()))
    {
        assert_eq!(case.operation_count, 48, "unexpected case operation count");
        assert_eq!(
            case.seed,
            44257 + case.id * 7001,
            "unexpected fixed seed for case {}",
            case.id
        );
        assert_eq!(
            case.error, expected_error,
            "unexpected oracle stop for case {}",
            case.id
        );
        assert_eq!(
            case.output_count, expected_output_count,
            "unexpected oracle output count for case {}",
            case.id
        );
    }

    let mut runtime_stops = 0;
    for case in &cases {
        let generated_name = format!("evaluator_case_{}", case.id);
        let rustc_source = directory.join(format!("{generated_name}.rs"));
        let rattle_source = directory.join(format!("{generated_name}.rt"));
        fs::write(&rustc_source, &case.source).expect("write evaluator case for rustc");
        fs::write(
            &rattle_source,
            format!("#![dialect(Rust)]\n{}", case.source),
        )
        .expect("write evaluator case for Rattle");

        for (compiler_name, anu_compiler) in anu_compilers {
            let executable = directory.join(format!("{generated_name}-{compiler_name}"));
            let output = compile_and_run_anu(
                anu_compiler,
                &case.source,
                &executable,
                &format!("{generated_name} with {compiler_name}"),
            );
            assert_evaluator_fuzz_result(compiler_name, case, &output);
        }

        let rustc_executable = directory.join(format!("{generated_name}-rustc"));
        let rustc_output =
            compile_and_run_rustc(rustc, &rustc_source, &rustc_executable, &generated_name);
        assert_evaluator_fuzz_result("rustc", case, &rustc_output);

        let rattle_executable = directory.join(format!("{generated_name}-rattle"));
        let rattle_output = compile_and_run_rattle(
            rattle_compiler,
            rattle_library,
            &rattle_source,
            &rattle_executable,
            &generated_name,
        );
        assert_evaluator_fuzz_result("Rattle", case, &rattle_output);

        if case.error != 0 {
            runtime_stops += 1;
        }
        println!(
            "  PASS Anu evaluator case {}: seed={}, operations={}, outputs={}, expected_stop={}",
            case.id, case.seed, case.operation_count, case.output_count, case.error
        );
    }

    println!(
        "Anu evaluator differential report: {} cases, {} operations, {} compiler builds, {} expected runtime stops",
        cases.len(),
        cases.iter().map(|case| case.operation_count).sum::<u32>(),
        anu_compilers.len() + 2,
        runtime_stops
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn add_comparison(
    results: &mut Vec<ProgramResult>,
    program: usize,
    program_name: &str,
    left_name: &str,
    left: Output,
    right_name: &str,
    right: Output,
) {
    results.push(ProgramResult {
        program,
        name: format!("{program_name}: {left_name} vs {right_name}"),
        anu: left,
        reference: right,
    });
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
    result: &ProgramResult,
    reference_output: &str,
    reference_status: i32,
    reference_stderr_length: usize,
) -> String {
    format!(
        "comparison_results_match({}, &anu_output_{case_index}, {}, {}, {}, &{reference_output}, {}, {reference_status}, {reference_stderr_length})",
        result.program,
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
            result,
            &format!("reference_output_{program}"),
            exit_code(&result.reference),
            result.reference.stderr.len(),
        );
        source.push_str(&format!(
            "    if !{call} {{ println!(\"Shared compiler result mismatch: {}\"); return; }}\n",
            result.name
        ));
    }

    if let Some(result) = results.first() {
        source.push_str("    let mut different_output = reference_output_0;\n");
        source.push_str("    different_output[0] = 0;\n");
        let output_mismatch = result_check_call(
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
            &ProgramResult {
                program: 99,
                name: result.name.clone(),
                anu: result.anu.clone(),
                reference: result.reference.clone(),
            },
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

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn parse_grammar_mutation_report(output: &[u8]) -> Vec<GrammarMutationCase> {
    let report = String::from_utf8(output.to_vec()).expect("Anu grammar mutation report is UTF-8");
    let mut lines = report.lines();
    assert_eq!(lines.next(), Some("ANU-GRAMMAR-MUTATION-V1"));
    assert_eq!(
        lines.next(),
        Some("2026"),
        "unexpected grammar mutation seed"
    );
    let case_count = lines
        .next()
        .expect("Anu grammar mutation report omits its case count")
        .parse::<usize>()
        .expect("Anu grammar mutation case count is an integer");
    let expected_lines: [u32; 24] = [
        0, 3, 0, 3, 0, 4, 0, 2, 0, 1, 0, 2, 0, 2, 0, 3, 0, 4, 0, 5, 0, 2, 0, 1,
    ];
    assert_eq!(case_count, expected_lines.len());
    let mut cases = Vec::with_capacity(case_count);

    for (expected_id, expected_line) in expected_lines.iter().enumerate() {
        assert_eq!(lines.next(), Some("--CASE--"));
        let id = lines
            .next()
            .expect("Anu grammar mutation report omits a case id")
            .parse::<usize>()
            .expect("Anu grammar mutation case id is an integer");
        assert_eq!(id, expected_id, "grammar mutation cases are out of order");
        let disposition = lines
            .next()
            .expect("Anu grammar mutation report omits a disposition");
        let should_accept = disposition == "accept";
        assert!(should_accept || disposition == "reject");
        assert_eq!(should_accept, expected_id % 2 == 0);
        let expected_line_from_report = lines
            .next()
            .expect("Anu grammar mutation report omits an expected line")
            .parse::<u32>()
            .expect("Anu grammar mutation expected line is an integer");
        assert_eq!(expected_line_from_report, *expected_line);
        assert_eq!(lines.next(), Some("--SOURCE--"));

        let mut source_lines = Vec::new();
        let mut found_end = false;
        for line in lines.by_ref() {
            if line == "--END-CASE--" {
                found_end = true;
                break;
            }
            source_lines.push(line);
        }
        assert!(
            found_end,
            "Anu grammar mutation report omitted its end marker"
        );
        let source = format!("{}\n", source_lines.join("\n"));
        assert!(source.contains("fn main() {\n"));
        assert!(source.ends_with("}\n"));
        cases.push(GrammarMutationCase {
            id: id as u32,
            should_accept,
            expected_line: expected_line_from_report,
            source,
        });
    }

    assert!(
        lines.next().is_none(),
        "unexpected data after grammar mutation cases"
    );
    cases
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn record_grammar_reference_result(
    discrepancies: &mut Vec<String>,
    compiler_name: &str,
    case: &GrammarMutationCase,
    output: &Output,
) {
    let accepted = output.status.success();
    if accepted != case.should_accept {
        discrepancies.push(format!(
            "case {} classified as {} under {compiler_name}, expected {}\nstatus: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            if accepted { "accept" } else { "reject" },
            if case.should_accept { "accept" } else { "reject" },
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
            case.source
        ));
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn run_grammar_mutation_checker(
    anu_compilers: &[(String, PathBuf)],
    rustc: &str,
    rattle_compiler: &str,
    rattle_library: &str,
    directory: &Path,
) {
    let generator_source = include_str!("generators/grammar_mutation.anu");
    let mut reference_report = None;

    for (compiler_name, compiler) in anu_compilers {
        let executable = directory.join(format!("grammar-mutation-generator-{compiler_name}"));
        compile_anu(
            compiler,
            generator_source.as_bytes(),
            &executable,
            &format!("Anu grammar mutation generator with {compiler_name}"),
        );
        let mut generator = Command::new(&executable);
        let output = run_output(
            &mut generator,
            &format!("Anu grammar mutation generator with {compiler_name}"),
        );
        assert!(
            output.status.success(),
            "Anu grammar mutation generator failed under {compiler_name}: {}\nstdout: {}\nstderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "Anu grammar mutation generator wrote stderr under {compiler_name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut repeated_generator = Command::new(&executable);
        let repeated_output = run_output(
            &mut repeated_generator,
            &format!("repeat Anu grammar mutation generator with {compiler_name}"),
        );
        assert!(repeated_output.status.success());
        assert_eq!(
            output.stdout, repeated_output.stdout,
            "Anu grammar mutation generator must reproduce its report under {compiler_name}"
        );
        if let Some(reference) = &reference_report {
            assert_eq!(
                &output.stdout, reference,
                "Anu grammar mutation reports differ under {compiler_name}"
            );
        } else {
            reference_report = Some(output.stdout);
        }
    }

    let report = reference_report.expect("Anu grammar mutation generator ran");
    let cases = parse_grammar_mutation_report(&report);
    let mut discrepancies = Vec::new();
    let reference_checker = directory.join("grammar-reference-checker");
    let (checker_compiler_name, checker_compiler) = anu_compilers
        .last()
        .expect("self-hosted Anu generations exist");
    compile_anu(
        checker_compiler,
        include_str!("core/09-checker.anu").as_bytes(),
        &reference_checker,
        &format!("Anu core reference checker with {checker_compiler_name}"),
    );

    for case in &cases {
        let checker_output = run_program_with_stdin(
            &reference_checker,
            case.source.as_bytes(),
            &format!("Anu core reference checker for case {}", case.id),
        );
        let checker_report = String::from_utf8_lossy(&checker_output.stdout);
        if !checker_output.status.success() || !checker_output.stderr.is_empty() {
            discrepancies.push(format!(
                "reference checker failed for case {}\nstatus: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
                case.id, checker_output.status, checker_report, String::from_utf8_lossy(&checker_output.stderr), case.source
            ));
        }
        let checker_accepts = checker_output.stdout == b"accepted\n";
        if checker_accepts != case.should_accept {
            discrepancies.push(format!(
                "reference checker classified case {} as {}, expected {}\nreport: {}\nsource:\n{}",
                case.id,
                if checker_accepts { "accept" } else { "reject" },
                if case.should_accept {
                    "accept"
                } else {
                    "reject"
                },
                checker_report,
                case.source
            ));
        }
        if !case.should_accept {
            let expected_prefix = format!("outside core, line {}:", case.expected_line);
            if !checker_report.starts_with(&expected_prefix) {
                discrepancies.push(format!(
                    "reference checker reported the wrong source line for case {}: {}\nsource:\n{}",
                    case.id, checker_report, case.source
                ));
            }
        }

        let mut reference_rejection = None;
        for (compiler_name, compiler) in anu_compilers {
            let output = run_anu_compiler(
                compiler,
                case.source.as_bytes(),
                &format!("grammar mutation case {} with {compiler_name}", case.id),
            );
            let emitted_elf = output.stdout.starts_with(b"\x7fELF");
            let accepted = output.status.success() && emitted_elf && output.stderr.is_empty();
            if accepted != case.should_accept {
                discrepancies.push(format!(
                    "case {} classified as {} under {compiler_name}, expected {}\nstatus: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
                    case.id,
                    if accepted { "accept" } else { "reject" },
                    if case.should_accept { "accept" } else { "reject" },
                    output.status,
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr),
                    case.source
                ));
            }

            if !case.should_accept {
                let diagnostic = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                if !diagnostic.contains(&format!("line {}", case.expected_line)) {
                    discrepancies.push(format!(
                        "case {} omitted expected source line {} under {compiler_name}: {}\nsource:\n{}",
                        case.id, case.expected_line, diagnostic, case.source
                    ));
                }
                let rejection = (output.status.code(), output.stdout, output.stderr);
                if let Some(reference) = &reference_rejection {
                    if &rejection != reference {
                        discrepancies.push(format!(
                            "case {} diagnostics differ under {compiler_name}\nsource:\n{}",
                            case.id, case.source
                        ));
                    }
                } else {
                    reference_rejection = Some(rejection);
                }
            }
        }

        let rustc_source = directory.join(format!("grammar-mutation-{}.rs", case.id));
        let rustc_executable = directory.join(format!("grammar-mutation-{}-rustc", case.id));
        fs::write(&rustc_source, &case.source).expect("write grammar mutation rustc source");
        let mut rustc_build = rustc_build_command(
            rustc,
            &rustc_source,
            &rustc_executable,
            &format!("grammar_mutation_{}", case.id),
        );
        let rustc_output = run_output(
            &mut rustc_build,
            &format!("rustc grammar mutation case {}", case.id),
        );
        record_grammar_reference_result(&mut discrepancies, "rustc", case, &rustc_output);

        let rattle_source = directory.join(format!("grammar-mutation-{}.rt", case.id));
        let rattle_executable = directory.join(format!("grammar-mutation-{}-rattle", case.id));
        fs::write(
            &rattle_source,
            format!("#![dialect(Rust)]\n{}", case.source),
        )
        .expect("write grammar mutation Rattle source");
        let mut rattle_build = rattle_build_command(
            rattle_compiler,
            rattle_library,
            &rattle_source,
            &rattle_executable,
            &format!("grammar_mutation_{}", case.id),
        );
        let rattle_output = run_output(
            &mut rattle_build,
            &format!("Rattle grammar mutation case {}", case.id),
        );
        record_grammar_reference_result(&mut discrepancies, "Rattle", case, &rattle_output);
    }
    assert!(
        discrepancies.is_empty(),
        "Anu grammar mutation mismatches:\n{}",
        discrepancies.join("\n")
    );

    let accepted = cases.iter().filter(|case| case.should_accept).count();
    println!(
        "  PASS Anu grammar mutation checker: seed=2026, {} cases ({} accepted, {} rejected), {} self-hosted compilers, Anu core reference checker",
        cases.len(),
        accepted,
        cases.len() - accepted,
        anu_compilers.len()
    );
}

#[cfg(target_os = "linux")]
fn run_result_checker(results: &[ProgramResult], directory: &Path) {
    let mut start = 0;
    while start < results.len() {
        let program = results[start].program;
        let end = results[start..]
            .iter()
            .position(|result| result.program != program)
            .map_or(results.len(), |offset| start + offset);
        let checker_path = directory.join(format!("comparison-checker-{program}.anu"));
        fs::write(&checker_path, result_checker_source(&results[start..end]))
            .expect("write Anu result checker");
        let description = format!("Anu shared-core result checker for program {program}");
        let mut checker = Command::new(env!("CARGO_BIN_EXE_anu"));
        checker.arg("run").arg(&checker_path);
        let output = run(&mut checker, &description);
        assert_eq!(
            output.stdout,
            b"Anu shared-core result checks passed\n",
            "unexpected {description} output: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(
            output.stderr.is_empty(),
            "{description} wrote stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        start = end;
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn report_comparison_results(results: &[ProgramResult]) {
    println!(
        "Shared compiler comparison report: {} fixed programs, {} fixed-corpus comparisons",
        PROGRAMS.len(),
        results.len()
    );
    for result in results {
        println!(
            "  PASS {}: seed exit={}, reference exit={}, stdout={:?}, stderr={} bytes",
            result.name,
            exit_code(&result.anu),
            exit_code(&result.reference),
            String::from_utf8_lossy(&result.reference.stdout),
            result.reference.stderr.len()
        );
    }
    println!(
        "Shared compiler comparison report: all fixed-corpus outputs and statuses match Anu expectations"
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
        program: 0,
        name: "arithmetic: CLI vs CLI".to_owned(),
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
        println!("  PASS Anu accepts {name}");
    }

    println!(
        "Anu acceptance report: all {} shared fixtures accepted",
        PROGRAMS.len()
    );
    fs::remove_dir_all(directory).expect("remove Anu fixture check directory");
}

#[test]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn shared_core_programs_match_all_compilers_and_generations() {
    let rattle_compiler = std::env::var("RATTLE_COMPILER").expect("set RATTLE_COMPILER");
    let rattle_library = std::env::var("RATTLE_LIBRARY").expect("set RATTLE_LIBRARY");
    let compiler = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let directory = temporary_directory("shared-compiler-corpus");
    let anu_compilers = self_hosted_compilers(&directory);

    let mut results = Vec::new();
    for (program_index, (name, source)) in PROGRAMS.iter().enumerate() {
        let anu_source = directory.join(format!("{name}.anu"));
        let rustc_source = directory.join(format!("{name}.rs"));
        let rattle_source = directory.join(format!("{name}.rt"));
        fs::write(&anu_source, source).expect("write Anu comparison source");
        fs::write(&rustc_source, source).expect("write rustc comparison source");
        fs::write(&rattle_source, format!("#![dialect(Rust)]\n{source}"))
            .expect("write Rattle comparison source");

        let seed_executable = directory.join(format!("{name}-seed"));
        let seed_output = compile_and_run_anu(
            &anu_compilers[0].1,
            source,
            &seed_executable,
            &format!("{name} with seed"),
        );

        for (compiler_name, anu_compiler) in anu_compilers.iter().skip(1) {
            let executable = directory.join(format!("{name}-{compiler_name}"));
            let output = compile_and_run_anu(
                anu_compiler,
                source,
                &executable,
                &format!("{name} with {compiler_name}"),
            );
            add_comparison(
                &mut results,
                program_index,
                name,
                "seed",
                seed_output.clone(),
                compiler_name,
                output,
            );
        }

        let rustc_executable = directory.join(format!("{name}-rustc"));
        let rustc_output = compile_and_run_rustc(&compiler, &rustc_source, &rustc_executable, name);
        add_comparison(
            &mut results,
            program_index,
            name,
            "seed",
            seed_output.clone(),
            "rustc",
            rustc_output,
        );

        let rattle_executable = directory.join(format!("{name}-rattle"));
        let rattle_output = compile_and_run_rattle(
            &rattle_compiler,
            &rattle_library,
            &rattle_source,
            &rattle_executable,
            name,
        );
        add_comparison(
            &mut results,
            program_index,
            name,
            "seed",
            seed_output,
            "Rattle",
            rattle_output,
        );
    }

    let generator_source = include_str!("generators/arithmetic.anu");
    let generator_executable = directory.join("arithmetic-generator");
    compile_anu(
        &anu_compilers[0].1,
        generator_source.as_bytes(),
        &generator_executable,
        "Anu differential arithmetic generator",
    );
    let mut generator = Command::new(&generator_executable);
    let generator_output = run_output(&mut generator, "Anu differential arithmetic generator");
    assert!(
        generator_output.status.success(),
        "Anu differential generator failed with {}\nstdout: {}\nstderr: {}",
        generator_output.status,
        String::from_utf8_lossy(&generator_output.stdout),
        String::from_utf8_lossy(&generator_output.stderr)
    );
    assert!(
        generator_output.stderr.is_empty(),
        "Anu differential generator wrote stderr: {}",
        String::from_utf8_lossy(&generator_output.stderr)
    );
    let mut repeated_generator = Command::new(&generator_executable);
    let repeated_output = run_output(
        &mut repeated_generator,
        "repeat Anu differential arithmetic generator",
    );
    assert!(repeated_output.status.success());
    assert_eq!(
        generator_output.stdout, repeated_output.stdout,
        "Anu differential generator must reproduce source and oracle exactly"
    );
    let generated = String::from_utf8(generator_output.stdout)
        .expect("Anu differential generator output is UTF-8");
    let (metadata, generated) = generated
        .split_once("--SOURCE--\n")
        .expect("Anu generator output has a source marker");
    let mut metadata = metadata.lines();
    assert_eq!(metadata.next(), Some("ANU-DIFFERENTIAL-V1"));
    let seed = metadata.next().expect("Anu generator reports its seed");
    let operation_count = metadata
        .next()
        .expect("Anu generator reports its operation count");
    assert!(
        metadata.next().is_none(),
        "unexpected Anu generator metadata"
    );
    let (generated_source, expected_output) = generated
        .split_once("--EXPECTED--\n")
        .expect("Anu generator output has an expected-output marker");

    let generated_name = "generated_arithmetic";
    let rustc_source = directory.join(format!("{generated_name}.rs"));
    let rattle_source = directory.join(format!("{generated_name}.rt"));
    fs::write(&rustc_source, generated_source).expect("write generated rustc source");
    fs::write(
        &rattle_source,
        format!("#![dialect(Rust)]\n{generated_source}"),
    )
    .expect("write generated Rattle source");

    for (compiler_name, anu_compiler) in &anu_compilers {
        let executable = directory.join(format!("{generated_name}-{compiler_name}"));
        let output = compile_and_run_anu(
            anu_compiler,
            generated_source,
            &executable,
            &format!("{generated_name} with {compiler_name}"),
        );
        assert_generated_program_output(compiler_name, &output, expected_output, generated_source);
    }

    let rustc_executable = directory.join(format!("{generated_name}-rustc"));
    let rustc_output =
        compile_and_run_rustc(&compiler, &rustc_source, &rustc_executable, generated_name);
    assert_generated_program_output("rustc", &rustc_output, expected_output, generated_source);

    let rattle_executable = directory.join(format!("{generated_name}-rattle"));
    let rattle_output = compile_and_run_rattle(
        &rattle_compiler,
        &rattle_library,
        &rattle_source,
        &rattle_executable,
        generated_name,
    );
    assert_generated_program_output("Rattle", &rattle_output, expected_output, generated_source);

    println!(
        "  PASS Anu-generated differential program: seed={seed}, operations={operation_count}, compilers={}, operators=+ - * / %",
        anu_compilers.len() + 2
    );

    run_evaluator_fuzzer(
        &anu_compilers,
        &compiler,
        &rattle_compiler,
        &rattle_library,
        &directory,
    );
    run_grammar_mutation_checker(
        &anu_compilers,
        &compiler,
        &rattle_compiler,
        &rattle_library,
        &directory,
    );

    run_result_checker(&results, &directory);
    report_comparison_results(&results);

    fs::remove_dir_all(directory).expect("remove shared compiler corpus directory");
}
