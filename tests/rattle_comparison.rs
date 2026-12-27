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
];

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const GENERATED_PROGRAM_SEED: u64 = 0x6a09_e667_f3bc_c909;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const GENERATED_OPERATION_COUNT: usize = 64;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
struct FuzzRng(u64);

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl FuzzRng {
    fn next(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.0 = value;
        value
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn generated_arithmetic_program(seed: u64, operation_count: usize) -> (String, String, u8) {
    let mut random = FuzzRng(seed);
    let mut source = String::from("fn main() {\n");
    let mut expected_output = String::new();
    let mut operation_mask = 0u8;

    for index in 0..operation_count {
        let operation = (random.next() % 5) as usize;
        let mut left = (random.next() % 1000) as u32;
        let mut right = (random.next() % 1000) as u32;
        let operator = match operation {
            0 => "+",
            1 => {
                if left < right {
                    std::mem::swap(&mut left, &mut right);
                }
                "-"
            }
            2 => "*",
            3 => {
                right = right.max(1);
                "/"
            }
            _ => {
                right = right.max(1);
                "%"
            }
        };
        let expected = match operation {
            0 => left + right,
            1 => left - right,
            2 => left * right,
            3 => left / right,
            _ => left % right,
        };

        operation_mask |= 1 << operation;
        source.push_str(&format!(
            "    let left_{index}: u32 = {left};\n    let right_{index}: u32 = {right};\n    let value_{index}: u32 = left_{index} {operator} right_{index};\n    println!(\"{{}}\", value_{index});\n"
        ));
        expected_output.push_str(&format!("{expected}\n"));
    }

    source.push_str("}\n");
    (source, expected_output, operation_mask)
}

#[cfg(target_os = "linux")]
struct ProgramResult {
    program: usize,
    name: String,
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
    source: &Path,
    executable: &Path,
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
fn compile_and_run_rustc(compiler: &str, source: &Path, executable: &Path, name: &str) -> Output {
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
fn compile_anu(compiler: &Path, source: &[u8], executable: &Path, description: &str) {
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
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("wait for {description}: {error}"));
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
        "{compiler_source}\nmod __anu_default_fraction {{\n{fraction_source}\n}}\nuse __anu_default_fraction::Fraction;\n"
    );
    let mut compilers = vec![("seed".to_owned(), seed)];
    let mut previous = compilers[0].1.clone();
    let mut first_generation = None;

    for generation in 1..=4 {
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
fn cargo_cli_embeds_the_fourth_self_hosted_generation() {
    let directory = temporary_directory("cargo-self-hosted-generation");
    let compilers = self_hosted_compilers(&directory);
    assert_eq!(
        option_env!("ANU_SELF_HOSTED_GENERATION"),
        Some("4"),
        "native Cargo build must verify four self-hosted compiler generations"
    );
    let embedded = fs::read(env!("ANU_SELF_HOSTED_COMPILER"))
        .expect("read compiler embedded by the native Cargo build");
    let fourth_generation = fs::read(&compilers.last().expect("fourth generation").1)
        .expect("read fourth self-hosted compiler generation");

    assert_eq!(
        embedded, fourth_generation,
        "native Cargo CLI must embed the fourth self-hosted compiler generation"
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

    let (generated_source, expected_output, operator_mask) =
        generated_arithmetic_program(GENERATED_PROGRAM_SEED, GENERATED_OPERATION_COUNT);
    let (repeat_source, repeat_output, repeat_operator_mask) =
        generated_arithmetic_program(GENERATED_PROGRAM_SEED, GENERATED_OPERATION_COUNT);
    assert_eq!(
        generated_source, repeat_source,
        "fuzz seed must be reproducible"
    );
    assert_eq!(
        expected_output, repeat_output,
        "fuzz oracle must be reproducible"
    );
    assert_eq!(operator_mask, repeat_operator_mask);
    assert_eq!(
        operator_mask, 0b1_1111,
        "generated program must cover +, -, *, /, and %"
    );

    let generated_name = "generated_arithmetic";
    let rustc_source = directory.join(format!("{generated_name}.rs"));
    let rattle_source = directory.join(format!("{generated_name}.rt"));
    fs::write(&rustc_source, &generated_source).expect("write generated rustc source");
    fs::write(
        &rattle_source,
        format!("#![dialect(Rust)]\n{generated_source}"),
    )
    .expect("write generated Rattle source");

    for (compiler_name, anu_compiler) in &anu_compilers {
        let executable = directory.join(format!("{generated_name}-{compiler_name}"));
        let output = compile_and_run_anu(
            anu_compiler,
            &generated_source,
            &executable,
            &format!("{generated_name} with {compiler_name}"),
        );
        assert_generated_program_output(
            compiler_name,
            &output,
            &expected_output,
            &generated_source,
        );
    }

    let rustc_executable = directory.join(format!("{generated_name}-rustc"));
    let rustc_output =
        compile_and_run_rustc(&compiler, &rustc_source, &rustc_executable, generated_name);
    assert_generated_program_output("rustc", &rustc_output, &expected_output, &generated_source);

    let rattle_executable = directory.join(format!("{generated_name}-rattle"));
    let rattle_output = compile_and_run_rattle(
        &rattle_compiler,
        &rattle_library,
        &rattle_source,
        &rattle_executable,
        generated_name,
    );
    assert_generated_program_output(
        "Rattle",
        &rattle_output,
        &expected_output,
        &generated_source,
    );

    println!(
        "  PASS generated differential program: seed={GENERATED_PROGRAM_SEED:#018x}, operations={GENERATED_OPERATION_COUNT}, compilers={}, operators=+ - * / %",
        anu_compilers.len() + 2
    );

    run_result_checker(&results, &directory);
    report_comparison_results(&results);

    fs::remove_dir_all(directory).expect("remove shared compiler corpus directory");
}
