#![cfg(all(target_os = "windows", target_arch = "x86_64"))]

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

include!("../src/expand.rs");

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

const EVALUATOR_GENERATOR: &str = include_str!("generators/evaluator_fuzz.anu");
const GRAMMAR_MUTATION_GENERATOR: &str = include_str!("generators/grammar_mutation.anu");

struct EvaluatorFuzzCase {
    id: u32,
    seed: u32,
    operation_count: u32,
    output_count: u32,
    error: u32,
    expected_stdout: Vec<u8>,
    source: String,
}

struct GrammarMutationCase {
    id: u32,
    should_accept: bool,
    expected_line: u32,
    source: String,
}

const ARITHMETIC_GENERATOR: &str = include_str!(concat!("generators/arithmetic", ".", "anu"));

struct ArithmeticFuzzCase {
    seed: u32,
    operation_count: u32,
    expected_stdout: Vec<u8>,
    source: String,
}

struct RattleTool {
    script: PathBuf,
    direct_build: bool,
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rattle_tool() -> RattleTool {
    let path = env::var_os("PATH").unwrap_or_default();
    for directory in env::split_paths(&path) {
        let compiler = directory.join("rattle.exe");
        let builder = directory.join("build.ps1");
        if compiler.is_file() && builder.is_file() {
            return RattleTool {
                script: builder,
                direct_build: true,
            };
        }
    }
    let path = env::var_os("RATTLE_WINDOWS_RUNNER")
        .map(PathBuf::from)
        .expect("set RATTLE_WINDOWS_RUNNER to the pinned rattle-run.ps1 path");
    assert!(
        path.is_file(),
        "RATTLE_WINDOWS_RUNNER does not name a file: {}",
        path.display()
    );
    RattleTool {
        script: path,
        direct_build: false,
    }
}

fn rattle_windows_source(source: &str, direct_build: bool) -> String {
    let target = if direct_build {
        "#![targets(\"x86_64-windows\")]\n"
    } else {
        ""
    };
    format!("#![dialect(Rust)]\n{target}{source}")
}

fn invoke_rattle_builder(
    tool: &RattleTool,
    source: &Path,
    executable: &Path,
    work: &Path,
    description: &str,
) -> Output {
    let mut command = Command::new("powershell.exe");
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&tool.script);
    if tool.direct_build {
        command.arg(source).arg(executable.with_extension(""));
    } else {
        command
            .args(["--portable", "--unproved", "--build-only", "--work"])
            .arg(work)
            .args(["--output"])
            .arg(executable)
            .arg(source);
    }
    command
        .output()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"))
}

fn build_rattle_executable(
    tool: &RattleTool,
    source: &Path,
    executable: &Path,
    work: &Path,
    description: &str,
) -> Output {
    let output = invoke_rattle_builder(tool, source, executable, work, description);
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        render(&output.stdout),
        render(&output.stderr)
    );
    output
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

fn source_with_default_fraction(source: &str) -> Vec<u8> {
    let fraction = include_str!("../lib/fraction.anu");
    let mut expanded = Vec::with_capacity(source.len() + fraction.len() + 40);
    expanded.extend_from_slice(source.as_bytes());
    expanded.extend_from_slice(b"\nmod __anu_default_fraction {\n");
    expanded.extend_from_slice(fraction.as_bytes());
    expanded.extend_from_slice(b"\n}\nuse crate::__anu_default_fraction::Fraction;\n");
    expanded
}

fn diagnostic_location(diagnostic: &str, source: &str, description: &str) -> (usize, usize) {
    let first_line = diagnostic.lines().next().unwrap_or_default();
    let location = first_line
        .strip_prefix("not yet supported, line ")
        .or_else(|| first_line.strip_prefix("type mismatch, line "))
        .unwrap_or_else(|| panic!("{description} has no source diagnostic: {diagnostic}"));
    let (line, column) = location
        .split_once(", byte column ")
        .unwrap_or_else(|| panic!("{description} has no byte column: {diagnostic}"));
    let line = line
        .parse::<usize>()
        .unwrap_or_else(|_| panic!("{description} has invalid source line: {diagnostic}"));
    let column = column
        .parse::<usize>()
        .unwrap_or_else(|_| panic!("{description} has invalid byte column: {diagnostic}"));
    let source_line = source
        .lines()
        .nth(line.saturating_sub(1))
        .unwrap_or_else(|| panic!("{description} points past the source: {diagnostic}"));
    assert!(line > 0);
    assert!(column > 0 && column <= source_line.len() + 1);
    (line, column)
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

fn run_with_stdin(executable: &Path, input: &[u8], description: &str) -> Output {
    let mut child = Command::new(executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {description}: {error}"));
    let write_result = child
        .stdin
        .take()
        .expect("child stdin is piped")
        .write_all(input);
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("cannot collect {description} output: {error}"));
    assert!(
        write_result.is_ok(),
        "cannot send input to {description}: {write_result:?}; status: {}; stderr: {}",
        output.status,
        render(&output.stderr)
    );
    output
}

fn evaluator_report_number(lines: &mut std::str::Lines<'_>, description: &str) -> u32 {
    lines
        .next()
        .unwrap_or_else(|| panic!("Anu evaluator fuzzer omitted {description}"))
        .parse()
        .unwrap_or_else(|error| {
            panic!("Anu evaluator fuzzer returned invalid {description}: {error}")
        })
}

fn parse_evaluator_report(output: &[u8]) -> Vec<EvaluatorFuzzCase> {
    let report = String::from_utf8(output.to_vec()).expect("Anu evaluator report is UTF-8");
    let mut lines = report.lines();
    assert_eq!(lines.next(), Some("ANU-EVALUATOR-FUZZ-V1"));
    let case_count = evaluator_report_number(&mut lines, "case count");
    assert!((1..=16).contains(&case_count));
    let mut cases = Vec::with_capacity(case_count as usize);

    for expected_id in 0..case_count {
        assert_eq!(lines.next(), Some("--CASE--"));
        let id = evaluator_report_number(&mut lines, "case id");
        assert_eq!(id, expected_id, "evaluator cases are out of order");
        let seed = evaluator_report_number(&mut lines, "case seed");
        let operation_count = evaluator_report_number(&mut lines, "operation count");
        assert_eq!(operation_count, 48);
        let output_count = evaluator_report_number(&mut lines, "expected output count");
        let error = evaluator_report_number(&mut lines, "expected stop code");
        assert!(error <= 2, "unknown evaluator stop code {error}");
        assert!(output_count <= operation_count);
        assert_eq!(error == 0, output_count == operation_count);

        assert_eq!(lines.next(), Some("--EXPECTED--"));
        let expected_lines = (0..output_count)
            .map(|_| {
                lines
                    .next()
                    .expect("evaluator report omitted an expected value")
            })
            .collect::<Vec<_>>();
        let expected_stdout = if expected_lines.is_empty() {
            Vec::new()
        } else {
            format!("{}\n", expected_lines.join("\n")).into_bytes()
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
        assert!(found_end, "evaluator report omitted its end-case marker");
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
        "unexpected data after evaluator report"
    );
    cases
}

fn parse_grammar_mutation_report(
    output: &[u8],
    expected_seed: u32,
    expected_kind_count: u32,
) -> Vec<GrammarMutationCase> {
    let report = String::from_utf8(output.to_vec()).expect("Anu grammar report is UTF-8");
    let mut lines = report.lines();
    assert_eq!(lines.next(), Some("ANU-GRAMMAR-MUTATION-V1"));
    let seed = lines
        .next()
        .expect("Anu grammar report omitted its seed")
        .parse::<u32>()
        .expect("Anu grammar seed is an integer");
    assert_eq!(seed, expected_seed);
    let case_count = lines
        .next()
        .expect("Anu grammar report omitted its case count")
        .parse::<u32>()
        .expect("Anu grammar case count is an integer");
    assert_eq!(case_count, expected_kind_count * 2);

    let expected_lines = [3, 3, 4, 2, 1, 2, 2, 3, 4, 5, 2, 1];
    let mut cases = Vec::with_capacity(case_count as usize);
    for expected_id in 0..case_count {
        assert_eq!(lines.next(), Some("--CASE--"));
        let id = lines
            .next()
            .expect("Anu grammar report omitted a case id")
            .parse::<u32>()
            .expect("Anu grammar case id is an integer");
        assert_eq!(id, expected_id, "grammar cases are out of order");
        let should_accept = match lines.next() {
            Some("accept") => true,
            Some("reject") => false,
            disposition => panic!("unexpected grammar case disposition: {disposition:?}"),
        };
        assert_eq!(should_accept, id % 2 == 0);
        let expected_line = lines
            .next()
            .expect("Anu grammar report omitted the expected line")
            .parse::<u32>()
            .expect("Anu grammar expected line is an integer");
        let kind = (id / 2) as usize;
        assert_eq!(
            expected_line,
            if should_accept {
                0
            } else {
                expected_lines[kind]
            }
        );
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
        assert!(found_end, "Anu grammar report omitted its end-case marker");
        let source = format!("{}\n", source_lines.join("\n"));
        assert!(source.contains("fn main() {\n"));
        assert!(source.ends_with("}\n"));
        cases.push(GrammarMutationCase {
            id,
            should_accept,
            expected_line,
            source,
        });
    }
    assert!(
        lines.next().is_none(),
        "unexpected data after grammar cases"
    );
    cases
}

fn parse_arithmetic_report(
    output: &[u8],
    expected_seed: u32,
    expected_operation_count: u32,
) -> ArithmeticFuzzCase {
    let report = String::from_utf8(output.to_vec()).expect("Anu arithmetic report is UTF-8");
    let (metadata, generated) = report
        .split_once("--SOURCE--\n")
        .expect("Anu arithmetic report has a source marker");
    let mut metadata = metadata.lines();
    assert_eq!(metadata.next(), Some("ANU-DIFFERENTIAL-V1"));
    let seed = metadata
        .next()
        .expect("Anu arithmetic report omitted its seed")
        .parse::<u32>()
        .expect("Anu arithmetic seed is an integer");
    let operation_count = metadata
        .next()
        .expect("Anu arithmetic report omitted its operation count")
        .parse::<u32>()
        .expect("Anu arithmetic operation count is an integer");
    assert!(metadata.next().is_none());
    assert_eq!(seed, expected_seed);
    assert_eq!(operation_count, expected_operation_count);

    let (source, expected_values) = generated
        .split_once("--EXPECTED--\n")
        .expect("Anu arithmetic report has an expected-output marker");
    assert!(source.starts_with("fn main() {\n"));
    assert!(source.ends_with("}\n"));
    let values = expected_values.lines().collect::<Vec<_>>();
    assert_eq!(values.len(), operation_count as usize);
    for value in &values {
        value
            .parse::<u32>()
            .expect("Anu arithmetic expected value is a u32");
    }
    let expected_stdout = format!("{}\n", values.join("\n")).into_bytes();
    ArithmeticFuzzCase {
        seed,
        operation_count,
        expected_stdout,
        source: source.to_owned(),
    }
}

fn run_arithmetic_generator(executable: &Path, arguments: &[&str], label: &str) -> Output {
    run(
        Command::new(executable).args(arguments),
        &format!("{label} arithmetic generator"),
    )
}

fn assert_arithmetic_output(label: &str, case: &ArithmeticFuzzCase, output: &Output) {
    assert!(
        output.status.success(),
        "generated arithmetic program failed under {label}: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
        output.status,
        render(&output.stdout),
        render(&output.stderr),
        case.source
    );
    assert_eq!(
        output.stdout, case.expected_stdout,
        "generated arithmetic output differs under {label}\nsource:\n{}",
        case.source
    );
    assert!(
        output.stderr.is_empty(),
        "generated arithmetic program wrote stderr under {label}: {}",
        render(&output.stderr)
    );
}

fn arithmetic_fuzzer_matches_compilers(root: &Path, tool: &RattleTool, generation: &Path) {
    let generator_source = root.join("arithmetic-generator.anu");
    let cli_generator = root.join("arithmetic-generator-cli.exe");
    let generation_generator = root.join("arithmetic-generator-generation-seven.exe");
    fs::write(&generator_source, ARITHMETIC_GENERATOR)
        .expect("write Anu arithmetic generator source");
    run(
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("build")
            .arg(&generator_source)
            .arg(&cli_generator),
        "build Anu arithmetic generator",
    );
    build_self_hosted_program(
        generation,
        ARITHMETIC_GENERATOR,
        &generation_generator,
        "build self-hosted arithmetic generator",
    );

    let default_cli = run_arithmetic_generator(&cli_generator, &[], "Anu CLI default");
    let default_generation =
        run_arithmetic_generator(&generation_generator, &[], "generation seven default");
    let repeated_cli = run_arithmetic_generator(&cli_generator, &[], "Anu CLI repeated default");
    assert_eq!(default_cli.stdout, default_generation.stdout);
    assert_eq!(default_cli.stdout, repeated_cli.stdout);
    assert!(default_cli.stderr.is_empty());
    assert!(default_generation.stderr.is_empty());

    let short_cli = run_arithmetic_generator(&cli_generator, &["0", "5"], "Anu CLI short");
    let short_generation =
        run_arithmetic_generator(&generation_generator, &["0", "5"], "generation seven short");
    assert_eq!(short_cli.stdout, short_generation.stdout);

    let maximum_cli =
        run_arithmetic_generator(&cli_generator, &["1000000", "80"], "Anu CLI maximum");
    let maximum_generation = run_arithmetic_generator(
        &generation_generator,
        &["1000000", "80"],
        "generation seven maximum",
    );
    assert_eq!(maximum_cli.stdout, maximum_generation.stdout);

    for executable in [&cli_generator, &generation_generator] {
        for arguments in [
            &["44257"][..],
            &["1000001", "1"][..],
            &["44257", "0"][..],
            &["44257", "81"][..],
            &["invalid", "1"][..],
            &["44257", "1", "extra"][..],
        ] {
            let output = Command::new(executable)
                .args(arguments)
                .output()
                .expect("run arithmetic generator with invalid arguments");
            assert!(
                !output.status.success(),
                "arithmetic generator accepted invalid arguments {arguments:?}"
            );
        }
    }

    let cases = [
        parse_arithmetic_report(&default_cli.stdout, 44257, 64),
        parse_arithmetic_report(&short_cli.stdout, 0, 5),
        parse_arithmetic_report(&maximum_cli.stdout, 1_000_000, 80),
    ];
    for (case_index, case) in cases.iter().enumerate() {
        let name = format!("generated-arithmetic-{case_index}");
        let anu_source = root.join(format!("{name}.anu"));
        let rust_source = root.join(format!("{name}.rs"));
        let rattle_source = root.join(format!("{name}.rt"));
        let cli_executable = root.join(format!("{name}-cli.exe"));
        let generation_executable = root.join(format!("{name}-generation-seven.exe"));
        let rust_executable = root.join(format!("{name}-rustc.exe"));
        let rattle_executable = root.join(format!("{name}-rattle.exe"));
        let work = root.join(format!("{name}-rattle-work"));
        fs::create_dir(&work).expect("create generated arithmetic Rattle work directory");
        fs::write(&anu_source, &case.source).expect("write generated Anu arithmetic source");
        fs::write(&rust_source, &case.source).expect("write generated Rust arithmetic source");
        fs::write(
            &rattle_source,
            rattle_windows_source(&case.source, tool.direct_build),
        )
        .expect("write generated Rattle arithmetic source");

        run(
            Command::new(env!("CARGO_BIN_EXE_anu"))
                .arg("build")
                .arg(&anu_source)
                .arg(&cli_executable),
            &format!("build generated arithmetic with Anu CLI: {name}"),
        );
        let cli_output = run(
            &mut Command::new(&cli_executable),
            &format!("run generated arithmetic with Anu CLI: {name}"),
        );
        assert_arithmetic_output("anu-cli", case, &cli_output);

        let generation_output = compile_from_stdin(
            generation,
            &[],
            &source_with_default_fraction(&case.source),
            "compile generated arithmetic with generation seven",
        );
        assert!(
            generation_output.status.success(),
            "generation seven failed to compile {name}\nstderr: {}",
            render(&generation_output.stderr)
        );
        assert!(generation_output.stdout.starts_with(b"MZ"));
        assert!(generation_output.stderr.is_empty());
        fs::write(&generation_executable, generation_output.stdout)
            .expect("write generation seven arithmetic executable");
        let generation_output = run(
            &mut Command::new(&generation_executable),
            &format!("run generated arithmetic with generation seven: {name}"),
        );
        assert_arithmetic_output("anu-generation-7", case, &generation_output);

        let rustc = Command::new("rustc")
            .args(["--edition=2021", "--crate-name"])
            .arg(format!("generated_arithmetic_{case_index}"))
            .arg(&rust_source)
            .arg("-o")
            .arg(&rust_executable)
            .output()
            .expect("compile generated arithmetic with rustc");
        assert!(
            rustc.status.success(),
            "rustc failed to compile {name}\nstdout: {}\nstderr: {}",
            render(&rustc.stdout),
            render(&rustc.stderr)
        );
        let rustc_output = run(
            &mut Command::new(&rust_executable),
            &format!("run generated arithmetic with rustc: {name}"),
        );
        assert_arithmetic_output("rustc", case, &rustc_output);

        build_rattle_executable(
            tool,
            &rattle_source,
            &rattle_executable,
            &work,
            &format!("compile generated arithmetic with Rattle-Wins-11: {name}"),
        );
        let rattle_output = run(
            &mut Command::new(&rattle_executable),
            &format!("run generated arithmetic with Rattle-Wins-11: {name}"),
        );
        assert_arithmetic_output("rattle-windows", case, &rattle_output);

        println!(
            "WINDOWS-ARITHMETIC-FUZZ PASS seed={} operations={} compilers=anu-cli,anu-generation-7,rustc,rattle proof=not-run (--unproved)",
            case.seed, case.operation_count
        );
    }
    println!(
        "WINDOWS-ARITHMETIC-FUZZ SUMMARY corpora={} operation_bounds=1..80 seed_bounds=0..1000000 compilers=anu-cli,anu-generation-7,rustc,rattle",
        cases.len()
    );
}

fn assert_evaluator_result(compiler: &str, case: &EvaluatorFuzzCase, output: &Output) {
    assert_eq!(
        output.status.success(),
        case.error == 0,
        "case {} had unexpected termination under {compiler}: {}\nstdout: {}\nstderr: {}\nsource:\n{}",
        case.id,
        output.status,
        render(&output.stdout),
        render(&output.stderr),
        case.source
    );
    assert_eq!(
        output.stdout, case.expected_stdout,
        "case {} produced unexpected stdout under {compiler}\nsource:\n{}",
        case.id, case.source
    );
}

fn run_evaluator_fuzzer(executable: &Path, seed: &str, count: &str, label: &str) -> Output {
    run(
        Command::new(executable).args([seed, count]),
        &format!("{label} evaluator generator"),
    )
}

fn build_self_hosted_program(compiler: &Path, source: &str, executable: &Path, description: &str) {
    let output = compile_from_stdin(compiler, &[], source.as_bytes(), description);
    assert!(
        output.status.success(),
        "{description} failed\nstderr: {}",
        render(&output.stderr)
    );
    assert!(output.stdout.starts_with(b"MZ"));
    assert!(output.stderr.is_empty());
    fs::write(executable, output.stdout).expect("write self-hosted evaluator case");
}

fn evaluator_fuzzer_matches_compilers(root: &Path, tool: &RattleTool, generation: &Path) {
    let generator_source = root.join("evaluator-fuzzer.anu");
    let anu_generator = root.join("evaluator-anu.exe");
    let generation_generator = root.join("evaluator-generation-seven.exe");
    fs::write(&generator_source, EVALUATOR_GENERATOR).expect("write Anu evaluator source");
    run(
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("build")
            .arg(&generator_source)
            .arg(&anu_generator),
        "build Anu evaluator generator",
    );
    build_self_hosted_program(
        generation,
        EVALUATOR_GENERATOR,
        &generation_generator,
        "build self-hosted evaluator generator",
    );

    let anu_report = run_evaluator_fuzzer(&anu_generator, "73117", "5", "Anu CLI");
    let generation_report = run_evaluator_fuzzer(
        &generation_generator,
        "73117",
        "5",
        "self-hosted generation seven",
    );
    assert_eq!(anu_report.stdout, generation_report.stdout);
    assert!(anu_report.stderr.is_empty());
    assert!(generation_report.stderr.is_empty());
    let cases = parse_evaluator_report(&anu_report.stdout);

    let default_anu_report = run(
        &mut Command::new(&anu_generator),
        "Anu CLI default evaluator generator",
    );
    let default_generation_report = run(
        &mut Command::new(&generation_generator),
        "self-hosted generation seven default evaluator generator",
    );
    assert_eq!(default_anu_report.stdout, default_generation_report.stdout);
    let default_cases = parse_evaluator_report(&default_anu_report.stdout);
    assert_eq!(default_cases.len(), 5);
    assert_eq!(default_cases[0].seed, 44257);

    let short_anu_report = run_evaluator_fuzzer(&anu_generator, "0", "3", "Anu CLI");
    let short_generation_report = run_evaluator_fuzzer(
        &generation_generator,
        "0",
        "3",
        "self-hosted generation seven",
    );
    assert_eq!(short_anu_report.stdout, short_generation_report.stdout);
    assert_eq!(parse_evaluator_report(&short_anu_report.stdout).len(), 3);

    let maximum_anu_report = run_evaluator_fuzzer(&anu_generator, "1000000", "16", "Anu CLI");
    let maximum_generation_report = run_evaluator_fuzzer(
        &generation_generator,
        "1000000",
        "16",
        "self-hosted generation seven",
    );
    assert_eq!(maximum_anu_report.stdout, maximum_generation_report.stdout);
    let maximum_cases = parse_evaluator_report(&maximum_anu_report.stdout);
    assert_eq!(maximum_cases.len(), 16);
    assert_eq!(maximum_cases[15].seed, 1105015);

    for executable in [&anu_generator, &generation_generator] {
        for arguments in [
            &["73117"][..],
            &["1000001", "1"][..],
            &["73117", "0"][..],
            &["73117", "17"][..],
            &["invalid", "1"][..],
            &["00000000", "1"][..],
            &["73117", "1", "extra"][..],
        ] {
            let output = Command::new(executable)
                .args(arguments)
                .output()
                .expect("run evaluator with invalid arguments");
            assert!(
                !output.status.success(),
                "evaluator accepted invalid arguments {arguments:?}"
            );
        }
    }

    for case in &cases {
        let case_name = format!("evaluator-case-{}", case.id);
        let anu_source = root.join(format!("{case_name}.anu"));
        let rust_source = root.join(format!("{case_name}.rs"));
        let rattle_source = root.join(format!("{case_name}.rt"));
        let anu_executable = root.join(format!("{case_name}-anu.exe"));
        let generation_executable = root.join(format!("{case_name}-generation-seven.exe"));
        let rust_executable = root.join(format!("{case_name}-rustc.exe"));
        let rattle_executable = root.join(format!("{case_name}-rattle.exe"));
        let work = root.join(format!("{case_name}-work"));
        fs::create_dir(&work).expect("create evaluator Rattle work directory");
        fs::write(&anu_source, &case.source).expect("write generated Anu source");
        fs::write(&rust_source, &case.source).expect("write generated Rust source");
        fs::write(
            &rattle_source,
            rattle_windows_source(&case.source, tool.direct_build),
        )
        .expect("write generated Rattle source");

        run(
            Command::new(env!("CARGO_BIN_EXE_anu"))
                .arg("build")
                .arg(&anu_source)
                .arg(&anu_executable),
            &format!("build Anu evaluator case {}", case.id),
        );
        build_self_hosted_program(
            generation,
            &case.source,
            &generation_executable,
            &format!("build generation-seven evaluator case {}", case.id),
        );

        let rustc_build = run(
            Command::new("rustc")
                .args(["--edition=2021", "--crate-name"])
                .arg(format!("anu_evaluator_case_{}", case.id))
                .arg(&rust_source)
                .arg("-o")
                .arg(&rust_executable),
            &format!("build rustc evaluator case {}", case.id),
        );
        assert!(rust_executable.is_file());
        assert!(rustc_build.status.success());

        build_rattle_executable(
            tool,
            &rattle_source,
            &rattle_executable,
            &work,
            &format!("build Rattle evaluator case {} (--unproved)", case.id),
        );
        assert!(rattle_executable.is_file());

        let anu_output = Command::new(&anu_executable)
            .output()
            .expect("run Anu evaluator case");
        let generation_output = Command::new(&generation_executable)
            .output()
            .expect("run self-hosted evaluator case");
        let rustc_output = Command::new(&rust_executable)
            .output()
            .expect("run rustc evaluator case");
        let rattle_output = Command::new(&rattle_executable)
            .output()
            .expect("run Rattle evaluator case");
        assert_evaluator_result("Anu CLI", case, &anu_output);
        assert_evaluator_result("self-hosted generation seven", case, &generation_output);
        assert_evaluator_result("rustc", case, &rustc_output);
        assert_evaluator_result("Rattle-Wins-11", case, &rattle_output);
        assert_eq!(anu_output.stdout, generation_output.stdout);
        println!(
            "WINDOWS-EVALUATOR-FUZZ PASS case={} seed={} operations={} expected_outputs={} stop={} compilers=anu-cli,anu-generation-7,rustc,rattle",
            case.id, case.seed, case.operation_count, case.output_count, case.error
        );
    }
    println!(
        "WINDOWS-EVALUATOR-FUZZ SUMMARY cases={} seed=73117 operations_per_case=48 compilers=anu-cli,anu-generation-7,rustc,rattle",
        cases.len()
    );
}

fn grammar_mutation_generator(executable: &Path, seed: &str, count: &str) -> Output {
    Command::new(executable)
        .args([seed, count])
        .output()
        .expect("run Anu grammar mutation generator")
}

fn grammar_mutation_matches_checkers_and_compilers(
    root: &Path,
    tool: &RattleTool,
    generation: &Path,
) {
    let generator_source = root.join("grammar-mutation-generator.anu");
    let anu_generator = root.join("grammar-mutation-anu.exe");
    let generation_generator = root.join("grammar-mutation-generation-seven.exe");
    fs::write(&generator_source, GRAMMAR_MUTATION_GENERATOR)
        .expect("write Anu grammar mutation generator");
    run(
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("build")
            .arg(&generator_source)
            .arg(&anu_generator),
        "build Anu grammar mutation generator",
    );
    build_self_hosted_program(
        generation,
        GRAMMAR_MUTATION_GENERATOR,
        &generation_generator,
        "build self-hosted grammar mutation generator",
    );

    for executable in [&anu_generator, &generation_generator] {
        let default = run(
            &mut Command::new(executable),
            "run default Anu grammar mutation generator",
        );
        let repeated = run(
            &mut Command::new(executable),
            "repeat default Anu grammar mutation generator",
        );
        assert_eq!(default.stdout, repeated.stdout);
        assert!(default.stderr.is_empty());
    }

    let default_anu = run(
        &mut Command::new(&anu_generator),
        "run default Anu CLI grammar mutation generator",
    );
    let default_generation = run(
        &mut Command::new(&generation_generator),
        "run default self-hosted grammar mutation generator",
    );
    assert_eq!(default_anu.stdout, default_generation.stdout);
    assert_eq!(
        parse_grammar_mutation_report(&default_anu.stdout, 2026, 12).len(),
        24
    );

    let subset_anu = grammar_mutation_generator(&anu_generator, "0", "4");
    let subset_generation = grammar_mutation_generator(&generation_generator, "0", "4");
    assert!(subset_anu.status.success());
    assert!(subset_generation.status.success());
    assert_eq!(subset_anu.stdout, subset_generation.stdout);
    assert_eq!(
        parse_grammar_mutation_report(&subset_anu.stdout, 0, 4).len(),
        8
    );

    let full_anu = grammar_mutation_generator(&anu_generator, "1000000", "12");
    let full_generation = grammar_mutation_generator(&generation_generator, "1000000", "12");
    assert!(full_anu.status.success());
    assert!(full_generation.status.success());
    assert_eq!(full_anu.stdout, full_generation.stdout);
    assert_ne!(default_anu.stdout, full_anu.stdout);
    let cases = parse_grammar_mutation_report(&full_anu.stdout, 1_000_000, 12);
    assert_eq!(cases.len(), 24);

    for executable in [&anu_generator, &generation_generator] {
        for arguments in [
            &["2026"][..],
            &["1000001", "12"][..],
            &["2026", "0"][..],
            &["2026", "13"][..],
            &["invalid", "1"][..],
            &["2026", "1", "extra"][..],
        ] {
            let output = Command::new(executable)
                .args(arguments)
                .output()
                .expect("run grammar mutation generator with invalid arguments");
            assert!(
                !output.status.success(),
                "grammar mutation generator accepted invalid arguments {arguments:?}"
            );
        }
    }

    let checker = root.join("grammar-reference-checker.exe");
    build_self_hosted_program(
        generation,
        include_str!("core/09-checker.anu"),
        &checker,
        "build Anu core reference checker",
    );

    for case in &cases {
        let name = format!("grammar-mutation-{}", case.id);
        let anu_source = root.join(format!("{name}.anu"));
        let rust_source = root.join(format!("{name}.rs"));
        let rattle_source = root.join(format!("{name}.rt"));
        let rust_executable = root.join(format!("{name}-rustc.exe"));
        let rattle_executable = root.join(format!("{name}-rattle.exe"));
        let work = root.join(format!("{name}-work"));
        fs::create_dir(&work).expect("create grammar mutation Rattle work directory");
        fs::write(&anu_source, &case.source).expect("write grammar mutation Anu source");
        fs::write(&rust_source, &case.source).expect("write grammar mutation Rust source");
        fs::write(
            &rattle_source,
            rattle_windows_source(&case.source, tool.direct_build),
        )
        .expect("write grammar mutation Rattle source");

        let checker_output = run_with_stdin(
            &checker,
            case.source.as_bytes(),
            &format!("Anu core checker for grammar case {}", case.id),
        );
        let checker_accepts = checker_output.status.success()
            && checker_output.stdout == b"accepted\n"
            && checker_output.stderr.is_empty();
        assert_eq!(
            checker_accepts,
            case.should_accept,
            "Anu core checker misclassified grammar case {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            render(&checker_output.stdout),
            render(&checker_output.stderr),
            case.source
        );

        if !case.should_accept {
            let expected = format!("line {}", case.expected_line);
            assert!(
                render(&checker_output.stdout).contains(&expected),
                "Anu core checker omitted {expected} for grammar case {}: {}",
                case.id,
                render(&checker_output.stdout)
            );
        }

        let cli_check = Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("check")
            .arg(&anu_source)
            .output()
            .expect("check generated Anu grammar case");
        assert_eq!(
            cli_check.status.success(),
            case.should_accept,
            "Anu CLI misclassified grammar case {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            render(&cli_check.stdout),
            render(&cli_check.stderr),
            case.source
        );

        let generation_check = compile_from_stdin(
            generation,
            &[],
            &source_with_default_fraction(&case.source),
            "check grammar case",
        );
        let generation_accepts = generation_check.status.success()
            && generation_check.stdout.starts_with(b"MZ")
            && generation_check.stderr.is_empty();
        assert_eq!(
            generation_accepts,
            case.should_accept,
            "self-hosted generation seven misclassified grammar case {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            render(&generation_check.stdout),
            render(&generation_check.stderr),
            case.source
        );

        if !case.should_accept {
            let cli_diagnostic =
                format!("{}{}", render(&cli_check.stdout), render(&cli_check.stderr));
            let generation_diagnostic = format!(
                "{}{}",
                render(&generation_check.stdout),
                render(&generation_check.stderr)
            );
            let cli_location = diagnostic_location(
                &cli_diagnostic,
                &case.source,
                &format!("Anu CLI grammar case {}", case.id),
            );
            let generation_location = diagnostic_location(
                &generation_diagnostic,
                &case.source,
                &format!("generation seven grammar case {}", case.id),
            );
            assert_eq!(
                cli_location, generation_location,
                "Anu CLI and generation seven diagnostics differ for grammar case {}",
                case.id
            );
            if cli_location.0 != usize::try_from(case.expected_line).expect("line fits usize") {
                println!(
                    "WINDOWS-GRAMMAR-DIAGNOSTIC-DIVERGENCE case={} reference_line={} compiler_line={} byte_column={} source={:?}",
                    case.id, case.expected_line, cli_location.0, cli_location.1, case.source
                );
            }
        }

        let rustc = Command::new("rustc")
            .args(["--edition=2021", "--crate-name"])
            .arg(format!("grammar_mutation_{}", case.id))
            .arg(&rust_source)
            .arg("-o")
            .arg(&rust_executable)
            .output()
            .expect("compile Rust grammar mutation case");
        assert_eq!(
            rustc.status.success(),
            case.should_accept,
            "rustc misclassified grammar case {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            render(&rustc.stdout),
            render(&rustc.stderr),
            case.source
        );

        let rattle = invoke_rattle_builder(
            tool,
            &rattle_source,
            &rattle_executable,
            &work,
            "compile Rattle grammar mutation case",
        );
        assert_eq!(
            rattle.status.success(),
            case.should_accept,
            "Rattle misclassified grammar case {}\nstdout: {}\nstderr: {}\nsource:\n{}",
            case.id,
            render(&rattle.stdout),
            render(&rattle.stderr),
            case.source
        );
        println!(
            "WINDOWS-GRAMMAR-MUTATION PASS case={} expected={} compilers=anu-cli,anu-generation-7,anu-core-checker,rustc,rattle proof=not-run (--unproved)",
            case.id,
            if case.should_accept {
                "accept"
            } else {
                "reject"
            }
        );
    }

    println!(
        "WINDOWS-GRAMMAR-MUTATION SUMMARY seed=1000000 cases={} accepted={} rejected={} compilers=anu-cli,anu-generation-7,anu-core-checker,rustc,rattle",
        cases.len(),
        cases.iter().filter(|case| case.should_accept).count(),
        cases.iter().filter(|case| !case.should_accept).count()
    );
}

fn build_self_hosted_generation_seven(directory: &Path) -> PathBuf {
    let mut source = expanded_compiler(&project_root())
        .expect("read self-hosted compiler source")
        .0;
    let target_pe = "const TARGET_PE: u32 = 0;";
    assert_eq!(source.matches(target_pe).count(), 1);
    source = source.replacen(target_pe, "const TARGET_PE: u32 = 1;", 1);
    source.push_str("\nmod __anu_default_fraction {\n");
    source.push_str(include_str!("../lib/fraction.anu"));
    source.push_str("\n}\nuse crate::__anu_default_fraction::Fraction;\n");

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

fn compare_program(name: &str, source: &str, root: &Path, tool: &RattleTool, generation: &Path) {
    let anu_source = root.join(format!("{name}.anu"));
    let rust_source = root.join(format!("{name}.rs"));
    let rattle_source = root.join(format!("{name}.rt"));
    let rust_executable = root.join(format!("{name}-rustc.exe"));
    let executable = root.join(format!("{name}-rattle.exe"));
    let work = root.join(format!("{name}-work"));
    fs::create_dir(&work).expect("create empty Rattle work directory");
    fs::write(&anu_source, source).expect("write Anu comparison source");
    fs::write(&rust_source, source).expect("write Rust comparison source");
    fs::write(
        &rattle_source,
        rattle_windows_source(source, tool.direct_build),
    )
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

    let rattle_build = build_rattle_executable(
        tool,
        &rattle_source,
        &executable,
        &work,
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
    let tool = rattle_tool();
    let root = temporary_directory();
    let generation_seven = build_self_hosted_generation_seven(&root);
    for (name, source) in PROGRAMS {
        compare_program(name, source, &root, &tool, &generation_seven);
    }
    arithmetic_fuzzer_matches_compilers(&root, &tool, &generation_seven);
    evaluator_fuzzer_matches_compilers(&root, &tool, &generation_seven);
    grammar_mutation_matches_checkers_and_compilers(&root, &tool, &generation_seven);
    let mode = if tool.direct_build {
        "PATH-direct-unproved"
    } else {
        "pinned-portable-unproved"
    };
    println!(
        "WINDOWS-COMPARISON SUMMARY fixtures={} compilers=anu-cli,anu-generation-7,rustc,rattle mode={mode}",
        PROGRAMS.len(),
    );
    fs::remove_dir_all(root).expect("remove Windows Rattle comparison directory");
}
