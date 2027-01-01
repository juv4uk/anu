use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

include!("../src/expand.rs");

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

fn source_fixtures(directory: &str) -> Vec<PathBuf> {
    let path = root().join(directory);
    let mut fixtures: Vec<PathBuf> = fs::read_dir(&path)
        .expect("read compiler fixture directory")
        .map(|entry| entry.expect("read compiler fixture entry").path())
        .filter(|entry| entry.extension().and_then(|extension| extension.to_str()) == Some("anu"))
        .collect();
    fixtures.sort();
    assert!(
        !fixtures.is_empty(),
        "no Anu fixtures in {}",
        path.display()
    );
    fixtures
}

fn extension_is_allowed(path: &Path, allowed: &[&str]) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| allowed.contains(&extension))
}

fn assert_directory_extensions(directory: &str, allowed: &[&str]) {
    let is_language_directory = directory == "language";
    let root = root().join(directory);
    let known_gpu_ptx = root.join("gpu_xor_sm61.ptx");
    let mut pending = vec![root.clone()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).expect("read source directory") {
            let entry = entry.expect("read source directory entry");
            let path = entry.path();
            let file_type = entry.file_type().expect("read source entry type");
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file() {
                assert!(
                    extension_is_allowed(&path, allowed)
                        || (is_language_directory && path == known_gpu_ptx),
                    "unexpected extension for language source file {} (allowed: {})",
                    path.display(),
                    allowed.join(", ")
                );
            }
        }
    }
}

#[test]
fn anu_source_files_use_only_the_anu_extension() {
    assert!(extension_is_allowed(Path::new("program.anu"), &["anu"]));
    assert!(!extension_is_allowed(Path::new("program.ANU"), &["anu"]));
    assert!(!extension_is_allowed(Path::new("program.rs"), &["anu"]));
    assert!(!extension_is_allowed(Path::new("program.ану"), &["anu"]));

    for (directory, allowed) in [
        ("language", &["anu", "ebnf", "md"][..]),
        ("lib", &["anu"][..]),
        ("tests/core", &["anu"][..]),
        ("tests/semantics", &["anu"][..]),
        ("tests/rattle", &["anu"][..]),
        ("benches/fixtures", &["anu"][..]),
    ] {
        assert_directory_extensions(directory, allowed);
    }

    let mut pending = vec![root().join("tests")];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).expect("read test directory") {
            let entry = entry.expect("read test directory entry");
            let path = entry.path();
            let file_type = entry.file_type().expect("read test entry type");
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file()
                && path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("anu"))
            {
                assert_eq!(
                    path.extension().and_then(|extension| extension.to_str()),
                    Some("anu"),
                    "Anu source files must use the exact .anu extension: {}",
                    path.display()
                );
            }
        }
    }
}

fn assert_accepted(source: &Path) {
    let path = source.to_str().expect("UTF-8 invalid fixture path");
    let output = anu(&["check", path]);
    assert!(
        output.status.success(),
        "compiler rejected accepted fixture {}\nstdout: {}\nstderr: {}",
        source.display(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "ok\n",
        "unexpected check result for {}",
        source.display()
    );
    assert!(
        output.stderr.is_empty(),
        "unexpected compiler stderr for {}: {}",
        source.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_rejected_with_source_line(source: &Path) {
    let path = source.to_str().expect("UTF-8 invalid fixture path");
    let output = anu(&["check", path]);
    assert!(
        !output.status.success(),
        "compiler accepted rejected fixture {}",
        source.display()
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let diagnostic = if stdout.starts_with("not yet supported, line ")
        || stdout.starts_with("type mismatch, line ")
        || stdout.starts_with("borrowed twice in one call, line ")
    {
        &stdout
    } else {
        &stderr
    };
    let (line, column) = diagnostic
        .lines()
        .next()
        .and_then(|line| {
            let line = line
                .strip_prefix("not yet supported, line ")
                .or_else(|| line.strip_prefix("type mismatch, line "))
                .or_else(|| line.strip_prefix("borrowed twice in one call, line "))?;
            let (line, column) = line.split_once(", byte column ")?;
            Some((line.parse::<usize>().ok()?, column.parse::<usize>().ok()?))
        })
        .unwrap_or_else(|| {
            panic!(
                "compiler did not report a source line and byte column for {}\nstdout: {}\nstderr: {}",
                source.display(),
                stdout,
                stderr
            )
        });
    let source_text = fs::read_to_string(source).expect("read invalid fixture source");
    assert!(
        line > 0 && line <= source_text.split('\n').count(),
        "compiler reported invalid line {line} for {}",
        source.display()
    );
    let source_line = source_text
        .split('\n')
        .nth(line - 1)
        .expect("diagnostic line exists")
        .trim_end_matches('\r');
    assert!(
        column > 0 && column <= source_line.len() + 1,
        "compiler reported invalid byte column {column} on line {line} for {}",
        source.display()
    );
    assert!(
        (diagnostic == &stdout && stderr.is_empty())
            || (diagnostic == &stderr && stdout.is_empty()),
        "expected one source-line diagnostic for {}\nstdout: {}\nstderr: {}",
        source.display(),
        stdout,
        stderr
    );
}

fn anu(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anu"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("start Rust Anu executable")
}

fn anu_with_stdin(args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_anu"))
        .args(args)
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start Rust Anu executable with stdin");
    child
        .stdin
        .take()
        .expect("Anu stdin is piped")
        .write_all(input)
        .expect("write Anu source to stdin");
    child.wait_with_output().expect("wait for Anu executable")
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn compiler_with_stdin(executable: &Path, args: &[&str], source: &[u8]) -> std::process::Output {
    let mut child = Command::new(executable)
        .args(args)
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start compiler with source on stdin");
    child
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(source)
        .expect("write compiler source to stdin");
    child.wait_with_output().expect("wait for compiler output")
}

fn compiler_backend() -> &'static str {
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "Anu self-hosted compiler"
    } else {
        "Rust compiler fallback"
    }
}

fn assert_fixture_matrix(directory: &str, expected: &[(&str, bool)]) {
    let fixtures = source_fixtures(directory);
    let (mut accepted_count, mut rejected_count) = (0, 0);
    println!(
        "Compiler capability matrix ({}) for {directory}:",
        compiler_backend()
    );
    assert_eq!(
        fixtures.len(),
        expected.len(),
        "update the expected compiler outcomes for {directory}"
    );
    for source in fixtures {
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 compiler fixture name");
        let accepted = expected
            .iter()
            .find_map(|(expected_name, accepted)| (*expected_name == name).then_some(*accepted))
            .unwrap_or_else(|| panic!("missing expected compiler outcome for {directory}/{name}"));
        if accepted {
            assert_accepted(&source);
            accepted_count += 1;
            println!("  ACCEPT  {directory}/{name}");
        } else {
            assert_rejected_with_source_line(&source);
            rejected_count += 1;
            println!("  REJECT  {directory}/{name}");
        }
    }
    println!("  Summary: {accepted_count} accepted, {rejected_count} rejected");
}

#[test]
fn capability_matrix_core_fixtures() {
    const EXPECTED: &[(&str, bool)] = &[
        ("01-variables.anu", true),
        ("02-procedures.anu", true),
        ("03-control.anu", true),
        ("04-structs.anu", true),
        ("05-arrays.anu", false),
        ("06-modules.anu", true),
        ("07-fn-parameter.anu", true),
        ("08-reader.anu", true),
        ("09-checker.anu", true),
        ("10-stack-and-numbers.anu", true),
        ("11-counter.anu", true),
        ("12-module-state.anu", true),
        ("13-narrow-types.anu", false),
        ("14-packed-array.anu", false),
        ("15-fraction.anu", false),
        ("16-fraction-decimal.anu", false),
        ("17-rational-default.anu", false),
        ("18-fraction-type.anu", true),
        ("19-const-arrays.anu", true),
        ("20-array-of-any-length.anu", true),
    ];
    assert_fixture_matrix("tests/core", EXPECTED);
}

#[test]
fn capability_matrix_partial_type_checker_fixtures() {
    const EXPECTED: &[(&str, bool)] = &[
        ("borrow-and-read.anu", false),
        ("borrow-without-mut.anu", false),
        ("immutable-arg.anu", false),
        ("literal.anu", true),
        ("missing-field.anu", false),
        ("missing-mut.anu", false),
        ("missing-return.anu", true),
        ("mixed-types.anu", false),
        ("moved-value.anu", false),
        ("narrowing.anu", false),
        ("private.anu", false),
        ("private-field.anu", false),
        ("two-borrows.anu", false),
        ("unknown-field.anu", false),
        ("usize-from.anu", false),
        ("wrong-arguments.anu", false),
        ("wrong-index.anu", false),
        ("wrong-type.anu", false),
    ];
    assert_fixture_matrix("tests/core/errors", EXPECTED);
}

#[test]
fn capability_matrix_forbidden_fixtures() {
    let fixtures = source_fixtures("tests/core/forbidden");
    println!(
        "Compiler capability matrix ({}) for tests/core/forbidden:",
        compiler_backend()
    );
    for source in &fixtures {
        assert_rejected_with_source_line(source);
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 compiler fixture name");
        println!("  REJECT  tests/core/forbidden/{name}");
    }
    println!("  Summary: 0 accepted, {} rejected", fixtures.len());
}

#[test]
fn contract_annotations_are_rejected_with_specific_guidance() {
    for (source, token, hint) in [
        (
            "fn f(x: u32) requires x > 0 { x } fn main() {}\n",
            "`requires` is not Anu syntax",
            "hint: put `assert!(condition);` at the start of the function body",
        ),
        (
            "fn f(x: u32) -> u32 ensures { result = x } { x } fn main() {}\n",
            "`ensures` is not Anu syntax",
            "hint: put `assert!(condition);` before `return value;`",
        ),
    ] {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        assert!(!output.status.success());
        assert!(output.stdout.is_empty() || output.stderr.is_empty());
        let diagnostic = if output.stdout.is_empty() {
            String::from_utf8_lossy(&output.stderr)
        } else {
            String::from_utf8_lossy(&output.stdout)
        };
        assert!(diagnostic.contains("not yet supported, line 1, byte column "));
        assert!(
            diagnostic.contains(token),
            "source: {source}\ndiagnostic: {diagnostic}"
        );
        assert!(diagnostic.contains(hint), "diagnostic: {diagnostic}");
        assert!(!diagnostic.contains("tests/verification/"), "{diagnostic}");
        assert!(!diagnostic.contains("docs/reference"), "{diagnostic}");
    }
}

#[test]
fn syntax_errors_show_an_in_language_repair_instead_of_documentation_links() {
    let broken = "fn value() -> u32 { let result = ; return result; }\nfn main() {}\n";
    let output = anu_with_stdin(&["check", "-"], broken.as_bytes());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success(), "invalid source was accepted");
    assert!(
        diagnostic.contains("hint: use `let name = value;`, write branches as `if condition { ... }`, and return values with `return value;`"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains("anu help"), "{diagnostic}");
    assert!(!diagnostic.contains("docs/reference"), "{diagnostic}");

    let fixed = "fn value() -> u32 { let result = 1u32; return result; }\nfn main() { let n = value(); if n > 0u32 { println!(\"{}\", n); } }\n";
    let output = anu_with_stdin(&["check", "-"], fixed.as_bytes());
    assert!(
        output.status.success(),
        "suggested syntax failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn return_type_mismatch_reports_expected_and_found_types() {
    let source = root().join("tests/core/errors/wrong-type.anu");
    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty() || output.stderr.is_empty());
    let diagnostic = if output.stdout.is_empty() {
        &output.stderr
    } else {
        &output.stdout
    };
    assert_eq!(
        String::from_utf8_lossy(diagnostic),
        "type mismatch, line 2, byte column 12\nexpected type:\nu32\nfound type:\nbool\n\
         hint: give both sides the same type: a suffix like `5u32`, `u64::from(x)`, or `system::usize_from_u32(x)`\n\
         Wirth would say: types are the cheapest proofreader you will ever hire.\n"
    );
}

#[test]
fn help_is_available_without_python() {
    let output = anu(&["help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("anu check <source.anu|->"));
    assert!(text.contains("anu build <source.anu|-> <output>"));
    assert!(text.contains("anu run <source.anu|->"));
    assert!(text.contains("Linux x86-64 ELF (self-hosted) and Windows x86-64 PE"));
    assert!(text.contains(
        "system::argument_count is supported, and system::argument_byte returns UTF-8 bytes"
    ));
    assert!(text.contains("Use - as the source path to read Anu code from stdin."));
    assert!(text.contains("Language at a glance:"));
    assert!(text.contains("Unsuffixed numbers are exact rationals: 0.1 + 0.2 = 3/10."));
    assert!(text.contains("Use an explicit type such as u32 for fixed-width integer behavior."));
    assert!(text.contains("for, break, and continue are not supported."));
    assert!(text.contains("println!(\"{}\", value);"));
    assert!(text.contains("Output: 3/10"));
    assert!(text.contains("ANU_COMPILE_TIMEOUT_MS=<positive milliseconds>"));
    assert!(text.contains("ANU_COMPILE_MEMORY_LIMIT_BYTES=<positive bytes>"));
    assert!(text.contains("ANU_RUN_TIMEOUT_MS=<positive milliseconds>"));
    assert!(text.contains("ANU_RUN_MEMORY_LIMIT_BYTES=<positive bytes>"));
    assert!(text.contains("ANU_RUN_STACK_LIMIT_BYTES=<positive bytes>"));
    assert!(text.contains("Warning: anu run executes generated native code with the caller's operating-system permissions."));
    assert!(text.contains("It does not sandbox programs or isolate resources."));
    assert!(text.contains("Do not treat untrusted programs as isolated."));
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
fn cli_rejects_source_files_larger_than_393216_bytes_in_anu() {
    let directory = test_directory("source-limit");
    let source = directory.join("oversized.anu");
    fs::write(&source, vec![b'x'; 393217]).expect("write oversized source");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "source exceeds 393216 bytes\n"
    );

    fs::remove_dir_all(directory).expect("remove source size test directory");
}

#[test]
fn check_accepts_a_supported_integer_program() {
    let output = anu(&["check", "tests/core/03-control.anu"]);
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ok");
}

#[test]
fn const_arrays_support_signed_and_unsigned_integer_elements() {
    let output = anu(&["run", "tests/core/19-const-arrays.anu"]);
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 -2 -9223372036854775808 -3 4 5 6\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn const_arrays_reject_values_outside_the_declared_integer_type() {
    for source in [
        "const VALUES: [u32; 1] = [-1u32]; fn main() {}",
        "const VALUES: [i32; 1] = [2147483648i32]; fn main() {}",
        "const VALUES: [u32; 2] = [1u32]; fn main() {}",
        "const VALUES: [bool; 1] = [true]; fn main() {}",
    ] {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        assert!(
            !output.status.success(),
            "compiler accepted invalid constant array: {source}"
        );
    }
}

#[test]
fn run_loads_a_module_file_beside_the_program() {
    let directory = test_directory("file-module-sibling");
    let source = directory.join("main.anu");
    let module = directory.join("numbers.anu");
    fs::write(
        &source,
        "mod numbers;\nuse crate::numbers::value;\nfn main() { println!(\"{}\", value()); }\n",
    )
    .expect("write program with file module");
    fs::write(&module, "pub fn value() -> u32 { return 73u32; }\n")
        .expect("write sibling module that shadows lib/numbers.anu");

    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove file module test directory");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "73\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn check_loads_a_module_from_lib_when_no_sibling_exists() {
    let directory = test_directory("file-module-library");
    let source = directory.join("main.anu");
    fs::write(
        &source,
        "mod numbers;\nuse crate::numbers::number;\nfn main() {}\n",
    )
    .expect("write program with library module");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove library module test directory");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn semantics_fixture_runs_with_its_file_module_from_lib() {
    let output = anu_with_stdin(
        &["run", "tests/semantics/7-module-from-file.anu"],
        b"12 30\n",
    );
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn thirty_one_modules_in_a_chain_run_and_a_cycle_among_them_is_refused() {
    let mut source = String::from("mod m1 {\n    pub fn f1() -> u32 { return 1u32; }\n}\n");
    for n in 2..=31u32 {
        let p = n - 1;
        source += &format!(
            "mod m{n} {{\n    use crate::m{p}::f{p};\n    pub fn f{n}() -> u32 {{ return f{p}() + 1u32; }}\n}}\n"
        );
    }
    source += "use crate::m31::f31;\nfn main() {\n    println!(\"{}\", f31());\n}\n";
    let output = anu_with_stdin(&["run", "-"], source.as_bytes());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "31\n");
    let cycle = source.replace("mod m1 {\n", "mod m1 {\n    use crate::m31::f31;\n");
    let output = anu_with_stdin(&["run", "-"], cycle.as_bytes());
    assert!(!output.status.success());
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(said.contains("import cycle"), "{said}");
}

#[test]
fn an_array_of_any_length_keeps_its_length_and_its_bounds() {
    let source =
        std::fs::read(root().join("tests/core/20-array-of-any-length.anu")).expect("read fixture");
    let output = anu_with_stdin(&["run", "-"], &source);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "6 50\n101 55\n6 80\n4 3 55\n"
    );
    let outside = b"fn get(t: &[u8], i: usize) -> u8 {\n    return t[i];\n}\nfn main() {\n    println!(\"{}\", get(b\"abc\", 3usize));\n}\n";
    let output = anu_with_stdin(&["run", "-"], outside);
    assert!(!output.status.success());
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        said.contains("index out of bounds, line 2, index 3, length 3"),
        "{said}"
    );
}

#[test]
fn array_slice_parameters_cover_singleton_and_mixed_abi_cases() {
    let source = r#"
use system::len;
struct Pair { value: u32 }
fn sum(t: &[u32]) -> u32 {
    let mut total = 0u32;
    let mut i = 0usize;
    while i < len(t) { total += t[i]; i += 1usize; }
    return total;
}
fn bump(t: &mut [u32]) {
    let mut i = 0usize;
    while i < len(t) { t[i] += 1u32; i += 1usize; }
}
fn pass(t: &mut [u32]) -> u32 { bump(t); return sum(t); }
fn combine(a: &[u32], first: u32, b: &mut [u32], second: u32, c: &[u32], third: u32) -> u32 {
    assert!(len(a) == 2usize);
    assert!(len(b) == 3usize);
    assert!(len(c) == 1usize);
    b[2] += first + second + third;
    return a[1] + b[2] + c[0];
}
fn bool_count(t: &[bool]) -> usize {
    let mut total = 0usize;
    let mut i = 0usize;
    while i < len(t) {
        if t[i] { total += 1usize; }
        i += 1usize;
    }
    return total;
}
fn bump_pairs(t: &mut [Pair]) {
    let mut i = 0usize;
    while i < len(t) { t[i].value += 1u32; i += 1usize; }
}
fn pair_sum(t: &[Pair]) -> u32 {
    let mut total = 0u32;
    let mut i = 0usize;
    while i < len(t) { total += t[i].value; i += 1usize; }
    return total;
}
fn byte_count(t: &[u8]) -> usize { return len(t); }
fn main() {
    let mut one = [0u32; 1];
    bump(&mut one);
    println!("{} {}", len(&one), sum(&one));
    println!("{}", byte_count(b"a"));
    let mut data = [2u32, 5u32];
    println!("{}", pass(&mut data));
    println!("{} {}", data[0], len(&data));
    let a = [1u32, 2u32];
    let mut b = [10u32, 20u32, 30u32];
    let c = [100u32];
    let combined = combine(&a, 3u32, &mut b, 5u32, &c, 7u32);
    println!("{} {} {}", combined, b[2], len(&b));
    let flags = [true, false, true];
    println!("{}", bool_count(&flags));
    let mut pairs = [Pair { value: 4u32 }, Pair { value: 9u32 }];
    bump_pairs(&mut pairs);
    println!("{} {} {}", pair_sum(&pairs), pairs[0].value, pairs[1].value);
}
"#;
    let output = anu_with_stdin(&["run", "-"], source.as_bytes());
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 1\n1\n9\n3 2\n147 45 3\n2\n15 5 10\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn invalid_array_slice_borrows_and_types_are_rejected_without_crashing() {
    let cases = [
        (
            "element type mismatch",
            "fn take(t: &[u32]) {}\nfn main() { let a = [1u8]; take(&a); }\n",
        ),
        (
            "immutable array passed as mutable slice",
            "fn take(t: &mut [u32]) {}\nfn main() { let a = [1u32]; take(&a); }\n",
        ),
        (
            "same array borrowed mutably twice",
            "fn take(a: &mut [u32], b: &mut [u32]) {}\nfn main() { let mut a = [1u32]; take(&mut a, &mut a); }\n",
        ),
        (
            "same array borrowed shared and mutable",
            "fn take(a: &[u32], b: &mut [u32]) {}\nfn main() { let mut a = [1u32]; take(&a, &mut a); }\n",
        ),
        (
            "slice returned from a function",
            "fn identity(t: &[u32]) -> &[u32] { return t; }\nfn main() {}\n",
        ),
        (
            "slice stored in a local",
            "fn main() { let a = [1u32]; let t: &[u32] = &a; println!(\"{}\", system::len(t)); }\n",
        ),
        (
            "nested array used as slice element",
            "fn take(t: &[[u32; 2]]) {}\nfn main() {}\n",
        ),
        (
            "len called with a scalar",
            "use system::len;\nfn main() { println!(\"{}\", len(1u32)); }\n",
        ),
        (
            "zero-length array is outside the supported range",
            "fn main() { let empty = [0u32; 0]; }\n",
        ),
        (
            "array above the maximum length is rejected",
            "fn main() { let too_many = [0u32; 1048577]; }\n",
        ),
    ];
    for (name, source) in cases {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        assert_eq!(
            output.status.code(),
            Some(1),
            "{name}: expected an ordinary compiler rejection, got status {:?}\nstdout: {}\nstderr: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let outside = "fn get(t: &[u32], i: usize) -> u32 { return t[i]; }\nfn main() { let one = [0u32; 1]; println!(\"{}\", get(&one, usize::MAX)); }\n";
    let output = anu_with_stdin(&["run", "-"], outside.as_bytes());
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(101), "{said}");
    assert!(said.contains("index out of bounds"), "{said}");
}

#[test]
fn modules_can_import_public_items_through_the_crate_root() {
    let source = b"mod types {\n    pub struct Pair { pub value: u32 }\n}\nmod updater {\n    use crate::types::Pair;\n    pub fn twice(pair: &mut Pair) { pair.value = pair.value * 2u32; }\n}\nuse crate::types::Pair;\nuse crate::updater::twice;\nfn main() {\n    let mut pair: Pair = Pair { value: 21u32 };\n    twice(&mut pair);\n    println!(\"{}\", pair.value);\n}\n";
    let output = anu_with_stdin(&["run", "-"], source);
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn grouped_module_imports_name_the_unsupported_syntax_and_alternative() {
    let source = b"mod time { pub struct Time { pub value: u32 } pub struct Utc { pub value: u32 } }\nuse crate::time::{Time, Utc};\nfn main() {}\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        diagnostic.contains("unsupported syntax: grouped `use` imports are not supported"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("hint: write a separate `use` statement for each imported name"),
        "{diagnostic}"
    );
}

#[test]
fn unqualified_module_imports_are_rejected() {
    let source = b"mod helper { pub fn value() -> u32 { return 73u32; } }\nuse helper::value;\nfn main() { println!(\"{}\", value()); }\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        diagnostic.contains("not yet supported, line 2, byte column 1"),
        "{diagnostic}"
    );
}

#[test]
fn imports_inside_function_bodies_are_rejected() {
    let source = b"mod helper { pub fn value() -> u32 { return 73u32; } }\nfn main() { use crate::helper::value; }\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        diagnostic.contains("not yet supported, line 2, byte column 13"),
        "{diagnostic}"
    );
}

#[test]
fn modules_cannot_import_private_items() {
    let source = b"mod source {\n    fn hidden() {}\n}\nmod destination {\n    use crate::source::hidden;\n    pub fn call() { hidden(); }\n}\nfn main() {}\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert!(!output.status.success());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(diagnostic.contains("not yet supported"), "{diagnostic}");
}

#[test]
fn module_imports_are_scoped_to_the_importing_module() {
    let source = b"mod source { pub fn visible() {} }\nmod importer { use crate::source::visible; pub fn call() { visible(); } }\nmod other { pub fn call() { visible(); } }\nfn main() {}\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert!(!output.status.success());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(diagnostic.contains("not yet supported"), "{diagnostic}");
}

#[test]
fn module_import_cycles_are_rejected_with_a_clear_diagnostic() {
    let source = b"mod left { use crate::right::right; pub fn left() { right(); } }\nmod right { use crate::left::left; pub fn right() { left(); } }\nfn main() {}\n";
    let output = anu_with_stdin(&["check", "-"], source);
    assert!(!output.status.success());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(diagnostic.contains("import cycle"), "{diagnostic}");
}

#[test]
fn file_module_cycle_diagnostic_names_the_original_file_and_line() {
    let directory = test_directory("file-module-cycle");
    let source = directory.join("main.anu");
    let left = directory.join("left.anu");
    let right = directory.join("right.anu");
    fs::write(&source, "mod left;\nmod right;\nfn main() {}\n")
        .expect("write program with cyclic file modules");
    fs::write(
        &left,
        "use crate::right::right;\npub fn left() { right(); }\n",
    )
    .expect("write left module");
    fs::write(
        &right,
        "use crate::left::left;\npub fn right() { left(); }\n",
    )
    .expect("write right module");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove cyclic module test directory");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(diagnostic.contains("import cycle"), "{diagnostic}");
    assert!(
        diagnostic.contains(&format!("in {}, line 1, byte column 1", left.display()))
            || diagnostic.contains(&format!("in {}, line 1, byte column 1", right.display())),
        "{diagnostic}"
    );
}

#[test]
fn missing_file_module_reports_its_declaration() {
    let directory = test_directory("file-module-missing");
    let source = directory.join("main.anu");
    fs::write(&source, "mod absent_module;\nfn main() {}\n")
        .expect("write program with missing module");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove missing module test directory");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!(
            "not yet supported, line 1, byte column 1\n{}:1: module 'absent_module' not found (searched the program directory, then lib/)\n",
            source.display()
        )
    );
}

#[test]
fn duplicate_file_modules_are_rejected_at_the_second_declaration() {
    let directory = test_directory("file-module-duplicate");
    let source = directory.join("main.anu");
    fs::write(&source, "mod numbers;\nmod numbers;\nfn main() {}\n")
        .expect("write program with duplicate modules");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove duplicate module test directory");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("{}:2: duplicate module 'numbers'\n", source.display())
    );
}

#[test]
fn file_module_diagnostics_name_the_module_file_and_original_line() {
    let directory = test_directory("file-module-diagnostic");
    let source = directory.join("main.anu");
    let module = directory.join("helper.anu");
    fs::write(&source, "mod helper;\nfn main() {}\n")
        .expect("write program with invalid module source");
    fs::write(&module, "pub fn value() {\n    for index in 0..1 {}\n}\n")
        .expect("write module with unsupported syntax");

    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove module diagnostic test directory");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        diagnostic.contains("not yet supported, line 1, byte column 1"),
        "stdout: {:?}\nstderr: {:?}",
        output.stdout,
        output.stderr
    );
    assert!(
        diagnostic.contains(&format!("in {}, line 2, byte column 5", module.display())),
        "{diagnostic}"
    );
}

#[test]
fn runtime_assertion_in_file_module_names_the_module_file_and_original_line() {
    let directory = test_directory("file-module-runtime-position");
    let source = directory.join("main.anu");
    let module = directory.join("helper.anu");
    fs::write(
        &source,
        "mod helper;\nuse crate::helper::fail;\nfn main() { println!(\"before\"); fail(); }\n",
    )
    .expect("write program with a failing file-module assertion");
    fs::write(&module, "pub fn fail() {\n    assert!(false);\n}\n")
        .expect("write file module with a failing assertion");

    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    fs::remove_dir_all(directory).expect("remove file-module runtime-position directory");
    assert_eq!(output.status.code(), Some(101));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "before\n");
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(
        diagnostic.contains(&format!("in {}, line 2", module.display())),
        "{diagnostic}"
    );
}

#[test]
fn explicit_integer_array_context_types_unsuffixed_elements() {
    let output = anu(&["run", "tests/rattle/typed_array_context.anu"]);
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "17 3\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn check_accepts_source_from_stdin() {
    let output = anu_with_stdin(
        &["check", "-"],
        b"fn main() { let value = 1 + 2; println!(\"{}\", value); }\n",
    );
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn run_executes_source_from_stdin() {
    let output = anu_with_stdin(
        &["run", "-"],
        b"fn main() { let value = 0.1 + 0.2; println!(\"{}\", value); }\n",
    );
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "3/10\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn check_accepts_the_documented_stdin_buffer() {
    let output = anu(&["check", "tests/core/08-reader.anu"]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ok");
}

#[test]
fn seven_user_structs_fit_with_the_default_fraction_module() {
    let mut source = String::new();
    for index in 0..7 {
        source.push_str(&format!("struct Struct{index} {{ value: u32 }}\n"));
    }
    source.push_str("fn main() {}\n");

    let output = anu_with_stdin(&["check", "-"], source.as_bytes());
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
    assert!(output.stderr.is_empty());
}

#[test]
fn too_many_structs_report_a_diagnostic_instead_of_panicking() {
    let mut source = String::new();
    for index in 0..22 {
        source.push_str(&format!("struct Struct{index} {{ value: u32 }}\n"));
    }
    source.push_str("fn main() {}\n");

    let output = anu_with_stdin(&["check", "-"], source.as_bytes());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !output.status.success(),
        "unexpectedly accepted 22 more structs"
    );
    assert!(
        diagnostic.contains("too many struct declarations"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("supports at most 22 struct declarations after module expansion"),
        "{diagnostic}"
    );
    assert!(diagnostic.contains(", line "), "{diagnostic}");
    assert!(diagnostic.contains(", byte column "), "{diagnostic}");
    assert!(!diagnostic.contains("assertion failed"), "{diagnostic}");
}

#[test]
fn check_accepts_repeated_copy_struct_array() {
    let directory = test_directory("repeat-copy-struct");
    let source = directory.join("program.anu");
    fs::write(
        &source,
        r#"#[derive(Clone, Copy)]
struct Bit {
    value: u16,
}
fn main() {
    let bit = Bit { value: 7u16 };
    let values = [bit; 2];
}
"#,
    )
    .expect("write repeated struct array program");
    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
    fs::remove_dir_all(directory).expect("remove repeated struct array directory");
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
fn build_emits_a_native_executable() {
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
    #[cfg(target_os = "windows")]
    assert_pe_executable(&bytes);
    #[cfg(not(target_os = "windows"))]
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
fn build_accepts_source_from_stdin() {
    let directory = test_directory("build-stdin");
    let executable = directory.join("program");
    let output = anu_with_stdin(
        &["build", "-", executable.to_str().expect("UTF-8 test path")],
        b"fn main() {}\n",
    );
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = fs::read(&executable).expect("read compiled stdin executable");
    #[cfg(target_os = "windows")]
    assert_pe_executable(&bytes);
    #[cfg(not(target_os = "windows"))]
    assert!(bytes.starts_with(b"\x7fELF"));
    fs::remove_dir_all(directory).expect("remove stdin build directory");
}

#[cfg(target_os = "windows")]
fn assert_pe_executable(bytes: &[u8]) {
    assert!(bytes.starts_with(b"MZ"), "output is not a PE image");
    assert!(
        bytes.len() >= 0x40,
        "PE image is shorter than its DOS header"
    );
    let pe_offset = u32::from_le_bytes(bytes[0x3c..0x40].try_into().unwrap()) as usize;
    assert!(
        pe_offset + 4 <= bytes.len(),
        "PE header offset is out of range"
    );
    assert_eq!(&bytes[pe_offset..pe_offset + 4], b"PE\0\0");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_pe_program_runs_natively() {
    let directory = test_directory("windows-pe");
    let source = directory.join("program.anu");
    let executable = directory.join("program.exe");
    fs::write(
        &source,
        "fn main() { println!(\"native-pe-ok\"); let value = 0.1 + 0.2; println!(\"{}\", value); }\n",
    )
    .expect("write native PE fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let bytes = fs::read(&executable).expect("read native PE output");
    assert_pe_executable(&bytes);

    let output = Command::new(&executable)
        .output()
        .expect("run generated Windows PE executable");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"native-pe-ok\n3/10\n");
    assert!(output.stderr.is_empty());

    let run = anu(&["run", source.to_str().expect("UTF-8 source path")]);
    assert!(
        run.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        run.status.code(),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"native-pe-ok\n3/10\n");
    assert!(run.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove native PE test directory");
}

#[test]
fn xor_u32_intrinsic_is_checked_built_and_runs_gpu_and_cpu_fallback() {
    let source = root().join("tests/self-hosting/cuda-xor.anu");
    let check = anu(&["check", source.to_str().expect("UTF-8 source path")]);
    assert!(
        check.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );

    let directory = test_directory("xor-u32-intrinsic");
    let executable = directory.join(if cfg!(target_os = "windows") {
        "program.exe"
    } else {
        "program"
    });
    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let bytes = fs::read(&executable).expect("read generated XOR executable");
    #[cfg(target_os = "windows")]
    {
        assert_pe_executable(&bytes);
        let ptx = include_bytes!("../language/gpu_xor_sm61.ptx");
        assert!(
            bytes.windows(ptx.len()).any(|window| window == ptx),
            "generated PE does not contain the checked sm_61 PTX kernel"
        );
    }
    #[cfg(not(target_os = "windows"))]
    assert!(bytes.starts_with(b"\x7fELF"));

    let output = Command::new(&executable)
        .env_remove("ANU_FORCE_CPU")
        .output()
        .expect("run generated XOR executable with automatic device selection");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let expected_values = b"4294967295 4294967294 0 2147483647 4294967253\n";
    let gpu_was_used = output.stdout == [b"true ".as_slice(), expected_values].concat();
    let expected_cpu = [b"false ".as_slice(), expected_values].concat();
    if std::env::var_os("ANU_REQUIRE_CUDA_GPU").is_some() {
        assert!(
            gpu_was_used,
            "ANU_REQUIRE_CUDA_GPU is set but generated PE did not use the GPU; stdout: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    } else {
        assert!(
            gpu_was_used || output.stdout == expected_cpu,
            "unexpected generated XOR output: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    assert!(output.stderr.is_empty());

    let forced_cpu = Command::new(&executable)
        .env("ANU_FORCE_CPU", "1")
        .output()
        .expect("run generated XOR executable with forced CPU fallback");
    assert!(
        forced_cpu.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        forced_cpu.status.code(),
        String::from_utf8_lossy(&forced_cpu.stdout),
        String::from_utf8_lossy(&forced_cpu.stderr)
    );
    assert_eq!(forced_cpu.stdout, expected_cpu);
    assert!(forced_cpu.stderr.is_empty());

    let immutable = anu_with_stdin(
        &["check", "-"],
        b"fn main() { let values = [0u32]; system::xor_u32(&mut values, 1u32); }\n",
    );
    assert!(!immutable.status.success(), "immutable array was accepted");
    fs::remove_dir_all(directory).expect("remove XOR executable directory");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_pe_rational_heap_allocation_is_exact() {
    let directory = test_directory("windows-pe-rational-heap");
    let source = directory.join("rational.anu");
    let executable = directory.join("rational.exe");
    fs::write(
        &source,
        "fn main() { let value = 18446744073709551616; let tripled = value * 3; println!(\"{} {}\", value, tripled); }\n",
    )
    .expect("write Windows rational heap fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let output = Command::new(&executable)
        .output()
        .expect("run Windows PE rational heap fixture");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        b"18446744073709551616 55340232221128654848\n"
    );
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove Windows rational heap directory");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_program_reads_stdin_beyond_256_kib() {
    const INPUT_LENGTH: usize = 300_000;
    let directory = test_directory("windows-stdin-over-256-kib");
    let source = directory.join("stdin.anu");
    let executable = directory.join("stdin.exe");
    fs::write(
        &source,
        "fn main() { let mut buf: [u8; 524288] = [0u8; 524288]; let n = system::read_stdin(&mut buf); assert!(n == 300000usize); assert!(buf[0] == b'a'); assert!(buf[n - 1] == b'z'); println!(\"{}\", n); }\n",
    )
    .expect("write Windows stdin fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run PE program with piped stdin");
    let mut input = vec![b'a'; INPUT_LENGTH];
    input[INPUT_LENGTH - 1] = b'z';
    let write_result = child
        .stdin
        .take()
        .expect("open child stdin")
        .write_all(&input);
    let output = child.wait_with_output().expect("wait for PE program");
    assert!(
        write_result.is_ok(),
        "stdin write failed: {write_result:?}; child status: {:?}; stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"300000\n");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove Windows stdin test directory");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_program_enforces_stdin_limit() {
    const INPUT_LIMIT: usize = 524_288;
    let directory = test_directory("windows-stdin-limit");
    let source = directory.join("stdin.anu");
    let executable = directory.join("stdin.exe");
    fs::write(
        &source,
        "fn main() { let mut buf: [u8; 524288] = [0u8; 524288]; let n = system::read_stdin(&mut buf); println!(\"{}\", n); }\n",
    )
    .expect("write Windows stdin-limit fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let mut exact_child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run PE program at stdin limit");
    let mut exact_input = vec![b'a'; INPUT_LIMIT];
    exact_input[INPUT_LIMIT - 1] = b'z';
    let exact_write = exact_child
        .stdin
        .take()
        .expect("open exact-limit child stdin")
        .write_all(&exact_input);
    let exact_output = exact_child
        .wait_with_output()
        .expect("wait for exact-limit PE program");
    assert!(
        exact_write.is_ok(),
        "exact-limit stdin write failed: {exact_write:?}"
    );
    assert!(
        exact_output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        exact_output.status.code(),
        String::from_utf8_lossy(&exact_output.stdout),
        String::from_utf8_lossy(&exact_output.stderr)
    );
    assert_eq!(exact_output.stdout, b"524288\n");
    assert!(exact_output.stderr.is_empty());

    let mut oversized_child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run PE program beyond stdin limit");
    let oversized_input = vec![b'x'; INPUT_LIMIT + 1];
    let oversized_write = oversized_child
        .stdin
        .take()
        .expect("open oversized child stdin")
        .write_all(&oversized_input);
    let oversized_output = oversized_child
        .wait_with_output()
        .expect("wait for oversized PE program");
    assert!(
        oversized_write.is_ok(),
        "oversized stdin write failed: {oversized_write:?}; child status: {:?}; stderr: {}",
        oversized_output.status.code(),
        String::from_utf8_lossy(&oversized_output.stderr)
    );
    assert!(!oversized_output.status.success());
    assert!(oversized_output.stdout.is_empty());
    assert!(!oversized_output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove Windows stdin-limit test directory");
}

#[test]
fn read_some_accepts_mutable_reference_parameters() {
    let source = "use system::read_some;\
                  fn read_chunk(bytes: &mut [u8; 4]) -> usize { return read_some(bytes); }\
                  fn main() { let mut bytes = [0u8; 4]; let count = read_chunk(&mut bytes); println!(\"{} {} {}\", count, u32::from(bytes[0]), u32::from(bytes[3])); }\n";
    assert_read_some_program_runs("read-some-mutable-parameter", source);
}

#[test]
fn read_some_accepts_mutable_array_struct_fields() {
    let source = "use system::read_some;\
                  struct Input { bytes: [u8; 4] }\
                  fn main() { let mut input = Input { bytes: [0u8; 4] }; let count = read_some(&mut input.bytes); println!(\"{} {} {}\", count, u32::from(input.bytes[0]), u32::from(input.bytes[3])); }\n";
    assert_read_some_program_runs("read-some-mutable-struct-field", source);
}

#[test]
fn read_some_rejects_immutable_reference_parameters() {
    let source = "use system::read_some;\
                  fn read_chunk(bytes: &[u8; 4]) -> usize { return read_some(bytes); }\
                  fn main() { let bytes = [0u8; 4]; println!(\"{}\", read_chunk(&bytes)); }\n";
    let output = anu_with_stdin(&["check", "-"], source.as_bytes());
    assert!(!output.status.success());
}

fn assert_read_some_program_runs(name: &str, source: &str) {
    let directory = test_directory(name);
    let source_path = directory.join("main.anu");
    let executable = directory.join("main.exe");
    fs::write(&source_path, source).expect("write read_some regression program");
    let build = anu(&[
        "build",
        source_path.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "build failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run generated read_some program with input");
    let write_result = child
        .stdin
        .take()
        .expect("open generated-program stdin")
        .write_all(b"ABCD");
    let output = child
        .wait_with_output()
        .expect("wait for generated read_some program");
    assert!(write_result.is_ok(), "stdin write failed: {write_result:?}");
    assert!(
        output.status.success(),
        "generated program failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"4 65 68\n");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove read_some regression directory");
}

#[test]
fn read_some_repeats_until_eof_beyond_the_old_input_limit() {
    const INPUT_LENGTH: usize = 600_001;
    let directory = test_directory("read-some-over-old-limit");
    let source = root().join("tests/self-hosting/read-some.anu");
    let executable = directory.join(if cfg!(windows) {
        "read-some.exe"
    } else {
        "read-some"
    });
    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run read_some fixture");
    let input = vec![b'a'; INPUT_LENGTH];
    let write_result = child
        .stdin
        .take()
        .expect("open child stdin")
        .write_all(&input);
    let output = child
        .wait_with_output()
        .expect("wait for read_some fixture");
    assert!(
        write_result.is_ok(),
        "stdin write failed: {write_result:?}; child status: {:?}; stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let fields: Vec<&str> = stdout.split_whitespace().collect();
    assert_eq!(fields.len(), 3, "unexpected output: {stdout:?}");
    assert_eq!(fields[0], "600001");
    assert!(
        fields[1].parse::<usize>().expect("read call count") > 1,
        "read_some did not return multiple chunks: {stdout:?}"
    );
    assert_eq!(fields[2], "58200097");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove read_some test directory");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_program_reads_process_argument_count() {
    let directory = test_directory("windows-process-argument-count");
    let source = directory.join("arguments.anu");
    let executable = directory.join("arguments.exe");
    fs::write(
        &source,
        "fn main() { println!(\"{}\", system::argument_count()); }\n",
    )
    .expect("write Windows process-argument-count fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let output = Command::new(&executable)
        .args(["alpha", "beta gamma"])
        .output()
        .expect("run PE program with process arguments");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"2\n");
    assert!(output.stderr.is_empty());

    let output = Command::new(&executable)
        .output()
        .expect("run PE program without process arguments");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"0\n");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove Windows process-argument-count directory");
}

#[test]
fn system_benchmark_primitives_return_valid_values() {
    let directory = test_directory("system-benchmark-primitives");
    let source = directory.join("system.anu");
    fs::write(
        &source,
        r#"fn main() {
    let cpu: u32 = system::pin_cpu();
    let frequency: usize = system::tick_hz();
    let before: usize = system::ticks();
    let after: usize = system::ticks();
    assert!(frequency > 0usize);
    assert!(after >= before);
    println!("{}", cpu);
    println!("{}", frequency);
    println!("{}", system::avx2());
}
"#,
    )
    .expect("write system benchmark primitive fixture");

    let output = anu(&["run", source.to_str().expect("UTF-8 source path")]);
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("system API output is UTF-8");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3, "unexpected system API output: {stdout:?}");
    let cpu = lines[0]
        .parse::<u32>()
        .expect("CPU index is an unsigned integer");
    assert!(
        cpu == u32::MAX || cpu < 65536,
        "invalid CPU sentinel/index: {cpu}"
    );
    let frequency = lines[1]
        .parse::<u64>()
        .expect("timer frequency is an unsigned integer");
    assert!(frequency > 0, "timer frequency must be nonzero");
    assert!(matches!(lines[2], "true" | "false"));
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove system benchmark primitive directory");
}

#[cfg(target_os = "windows")]
#[test]
fn windows_program_reads_process_argument_bytes() {
    let directory = test_directory("windows-process-argument-bytes");
    let source = directory.join("arguments.anu");
    let executable = directory.join("arguments.exe");
    fs::write(
        &source,
        r#"fn write_argument(index: usize) {
    let mut offset = 0usize;
    let mut byte = system::argument_byte(index, offset);
    while byte != 0 {
        system::write_stdout_byte(byte);
        offset += 1;
        byte = system::argument_byte(index, offset);
    }
    system::write_stdout_byte(b'\n');
}

fn main() {
    println!("{}", system::argument_count());
    write_argument(0);
    write_argument(1);
    write_argument(2);
    assert!(system::argument_byte(3usize, 0usize) == 0u8);
    assert!(system::argument_byte(0usize, 5usize) == 0u8);
    assert!(system::argument_byte(1usize, 100usize) == 0u8);
}
"#,
    )
    .expect("write Windows process-argument-byte fixture");
    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let output = Command::new(&executable)
        .args(["alpha", "beta gamma", "é🧡"])
        .output()
        .expect("run PE program with process arguments");
    assert!(
        output.status.success(),
        "status: {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        b"3\nalpha\nbeta gamma\n\xc3\xa9\xf0\x9f\xa7\xa1\n"
    );
    assert!(output.stderr.is_empty());

    let output = Command::new(&executable)
        .output()
        .expect("run PE program without process arguments");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"0\n\n\n\n");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove Windows process-argument directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn recursion_with_a_bounded_linux_stack_does_not_succeed() {
    let directory = test_directory("stack-exhaustion");
    let source = directory.join("recursive.anu");
    let executable = directory.join("recursive");
    fs::write(
        &source,
        "fn recurse() { recurse(); }\nfn main() { recurse(); }\n",
    )
    .expect("write recursive stack fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let output = Command::new("bash")
        .arg("-c")
        .arg("ulimit -s 256 && ulimit -c 0 && exec \"$1\"")
        .arg("anu-stack-exhaustion")
        .arg(&executable)
        .output()
        .expect("start program with a bounded stack");
    assert!(
        !output.status.success(),
        "recursive program unexpectedly succeeded with a 256 KiB stack"
    );
    assert!(output.stdout.is_empty());
    assert!(
        output.stderr.is_empty(),
        "stack exhaustion diagnostic is controlled by the operating system: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::remove_dir_all(directory).expect("remove stack exhaustion directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn configured_run_stack_limit_bounds_the_child_stack() {
    let directory = test_directory("run-stack-limit");
    let quick_source = directory.join("quick.anu");
    let recursive_source = directory.join("recursive.anu");
    fs::write(&quick_source, "fn main() { println!(\"stack-ok\"); }\n")
        .expect("write quick stack-limit fixture");
    fs::write(
        &recursive_source,
        "fn recurse() { recurse(); }\nfn main() { recurse(); }\n",
    )
    .expect("write recursive stack-limit fixture");

    let invalid = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&quick_source)
        .env("ANU_RUN_STACK_LIMIT_BYTES", "0")
        .current_dir(root())
        .output()
        .expect("reject a zero run-stack limit");
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&invalid.stderr),
        "ANU_RUN_STACK_LIMIT_BYTES must be a positive integer number of bytes\n"
    );

    let quick = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&quick_source)
        .env("ANU_RUN_STACK_LIMIT_BYTES", "8388608")
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "16777216")
        .current_dir(root())
        .output()
        .expect("run a quick program with a bounded stack");
    assert!(
        quick.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&quick.stdout),
        String::from_utf8_lossy(&quick.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&quick.stdout), "stack-ok\n");
    assert!(quick.stderr.is_empty());

    let recursive = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&recursive_source)
        .env("ANU_RUN_STACK_LIMIT_BYTES", "65536")
        .env("ANU_RUN_TIMEOUT_MS", "5000")
        .current_dir(root())
        .output()
        .expect("run recursive program with a small stack and watchdog");
    assert_eq!(
        recursive.status.code(),
        Some(1),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&recursive.stdout),
        String::from_utf8_lossy(&recursive.stderr)
    );
    assert!(recursive.stdout.is_empty());
    fs::remove_dir_all(directory).expect("remove run-stack-limit directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn rational_heap_allocation_failure_has_a_stable_result() {
    let directory = test_directory("rational-heap-exhaustion");
    let source = directory.join("rational.anu");
    let executable = directory.join("rational");
    fs::write(
        &source,
        "fn main() { let value = 18446744073709551616; println!(\"{}\", value); }\n",
    )
    .expect("write rational heap fixture");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let invalid = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "0")
        .current_dir(root())
        .output()
        .expect("reject a zero run-memory limit");
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&invalid.stderr),
        "ANU_RUN_MEMORY_LIMIT_BYTES must be a positive integer number of bytes\n"
    );

    let normal = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "16777216")
        .current_dir(root())
        .output()
        .expect("run a rational program within its data-segment limit");
    assert!(
        normal.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&normal.stdout),
        String::from_utf8_lossy(&normal.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&normal.stdout),
        "18446744073709551616\n"
    );
    assert!(normal.stderr.is_empty());

    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "1")
        .current_dir(root())
        .output()
        .expect("run program with a bounded data segment");
    assert_eq!(output.status.code(), Some(101));
    assert!(output.stdout.is_empty());
    // The allocator is in lib/fraction.anu, so the line is one of that file.
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.starts_with("panicked: assertion failed, line "),
        "{message}"
    );

    let timed = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "16777216")
        .env("ANU_RUN_TIMEOUT_MS", "30000")
        .current_dir(root())
        .output()
        .expect("run a memory-limited rational program with a timeout");
    assert!(
        timed.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&timed.stdout),
        String::from_utf8_lossy(&timed.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&timed.stdout),
        "18446744073709551616\n"
    );
    assert!(timed.stderr.is_empty());

    let timed_failure = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "1")
        .env("ANU_RUN_TIMEOUT_MS", "30000")
        .current_dir(root())
        .output()
        .expect("enforce the memory limit when a timeout is configured");
    assert_eq!(timed_failure.status.code(), Some(101));
    assert!(timed_failure.stdout.is_empty());
    let message = String::from_utf8_lossy(&timed_failure.stderr);
    assert!(
        message.starts_with("panicked: assertion failed, line "),
        "{message}"
    );
    fs::remove_dir_all(directory).expect("remove rational heap directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn many_exact_rational_additions_fit_in_256_kib() {
    let directory = test_directory("rational-repeated-small-operations");
    let quick_source = directory.join("quick.anu");
    let source = directory.join("rational.anu");
    fs::write(
        &quick_source,
        "fn main() { let value = 0.1; println!(\"{}\", value); }\n",
    )
    .expect("write bounded-memory baseline fixture");
    fs::write(
        &source,
        "fn main() { let mut value = 0.1; let mut i: u32 = 0; while i < 200000u32 { value = value + 0.1; i += 1u32; } println!(\"{} {}\", value, i); }\n",
    )
    .expect("write repeated rational-operation fixture");

    let quick = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&quick_source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "262144")
        .env("ANU_RUN_TIMEOUT_MS", "25000")
        .current_dir(root())
        .output()
        .expect("run bounded-memory baseline program");
    assert!(
        quick.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&quick.stdout),
        String::from_utf8_lossy(&quick.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&quick.stdout), "1/10\n");
    assert!(quick.stderr.is_empty());

    let output = Command::new("timeout")
        .args(["--preserve-status", "--signal=KILL", "30s"])
        .arg(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&source)
        .env("ANU_RUN_MEMORY_LIMIT_BYTES", "262144")
        .env("ANU_RUN_TIMEOUT_MS", "25000")
        .current_dir(root())
        .output()
        .expect("run repeated rational operations under the memory limit");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "200001/10 200000\n"
    );
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove repeated rational-operation directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn compile_memory_limit_bounds_self_hosted_compiler() {
    let directory = test_directory("compile-memory-limit");
    let source = directory.join("program.anu");
    fs::write(&source, "fn main() { println!(\"ok\"); }\n")
        .expect("write compiler memory-limit program");

    let allowed = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("check")
        .arg(&source)
        .env("ANU_COMPILE_MEMORY_LIMIT_BYTES", "268435456")
        .current_dir(root())
        .output()
        .expect("start compiler within a data-segment limit");
    assert!(
        allowed.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&allowed.stdout),
        String::from_utf8_lossy(&allowed.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&allowed.stdout), "ok\n");
    assert!(allowed.stderr.is_empty());

    let invalid = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("check")
        .arg(&source)
        .env("ANU_COMPILE_MEMORY_LIMIT_BYTES", "0")
        .current_dir(root())
        .output()
        .expect("reject a zero compiler memory limit");
    assert_eq!(
        invalid.status.code(),
        Some(1),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&invalid.stdout),
        String::from_utf8_lossy(&invalid.stderr)
    );
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&invalid.stderr),
        "ANU_COMPILE_MEMORY_LIMIT_BYTES must be a positive integer number of bytes\n"
    );

    let denied = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("check")
        .arg(&source)
        .env("ANU_COMPILE_MEMORY_LIMIT_BYTES", "1")
        .current_dir(root())
        .output()
        .expect("start compiler with a bounded address space");
    assert_eq!(
        denied.status.code(),
        Some(1),
        "compiler unexpectedly succeeded under a 1-byte address-space limit; stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&denied.stdout),
        String::from_utf8_lossy(&denied.stderr)
    );
    assert!(denied.stdout.is_empty());
    assert!(!denied.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove compiler memory-limit directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn configured_run_timeout_allows_fast_programs_and_stops_long_programs() {
    let directory = test_directory("run-timeout");
    let quick_source = directory.join("quick.anu");
    let long_source = directory.join("long.anu");
    fs::write(&quick_source, "fn main() { println!(\"time-ok\"); }\n")
        .expect("write quick run-timeout fixture");
    fs::write(
        &long_source,
        "fn main() { let mut value: u64 = 0; while true { value = value + 1; } }\n",
    )
    .expect("write long run-timeout fixture");

    let quick = Command::new(env!("CARGO_BIN_EXE_anu"))
        .args([
            "run",
            quick_source.to_str().expect("UTF-8 quick source path"),
        ])
        .env("ANU_RUN_TIMEOUT_MS", "1000")
        .current_dir(root())
        .output()
        .expect("start quick program with a run timeout");
    assert!(
        quick.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&quick.stdout),
        String::from_utf8_lossy(&quick.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&quick.stdout), "time-ok\n");
    assert!(quick.stderr.is_empty());

    let long = Command::new("timeout")
        .args(["--preserve-status", "--signal=KILL", "5s"])
        .arg(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&long_source)
        .env("ANU_RUN_TIMEOUT_MS", "100")
        .current_dir(root())
        .output()
        .expect("start long program with an outer test watchdog");
    assert_eq!(
        long.status.code(),
        Some(124),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&long.stdout),
        String::from_utf8_lossy(&long.stderr)
    );
    assert!(long.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&long.stderr),
        "execution timed out after 100 ms\n\
         do: find the loop that does not end, or raise ANU_RUN_TIMEOUT_MS. \"Software gets slower faster than hardware gets faster.\" (Wirth, A Plea for Lean Software, 1995, after M. Reiser)\n"
    );
    fs::remove_dir_all(directory).expect("remove run-timeout directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn configured_compile_timeout_allows_fast_programs_and_stops_slow_compilations() {
    let directory = test_directory("compile-timeout");
    let quick_source = directory.join("quick.anu");
    let timed_source = directory.join("timed.anu");
    fs::write(&quick_source, "fn main() {}\n").expect("write quick compile-timeout fixture");
    fs::write(&timed_source, "fn main() {}\n").expect("write timed compile-timeout fixture");

    let quick = Command::new(env!("CARGO_BIN_EXE_anu"))
        .args([
            "check",
            quick_source.to_str().expect("UTF-8 quick source path"),
        ])
        .env("ANU_COMPILE_TIMEOUT_MS", "5000")
        .current_dir(root())
        .output()
        .expect("start quick compilation with a timeout");
    assert!(
        quick.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&quick.stdout),
        String::from_utf8_lossy(&quick.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&quick.stdout), "ok\n");
    assert!(quick.stderr.is_empty());

    let timed = Command::new("timeout")
        .args(["--preserve-status", "--signal=KILL", "5s"])
        .arg(env!("CARGO_BIN_EXE_anu"))
        .arg("check")
        .arg(&timed_source)
        .env("ANU_COMPILE_TIMEOUT_MS", "1")
        .current_dir(root())
        .output()
        .expect("start timed compilation with an outer test watchdog");
    assert_eq!(
        timed.status.code(),
        Some(1),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&timed.stdout),
        String::from_utf8_lossy(&timed.stderr)
    );
    assert!(timed.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&timed.stderr),
        "compilation timed out after 1 ms\n"
    );
    fs::remove_dir_all(directory).expect("remove compile-timeout directory");
}

#[test]
fn self_hosted_program_reads_process_arguments() {
    let directory = test_directory("process-arguments");
    let source = directory.join("arguments.anu");
    let executable = directory.join("arguments.exe");
    fs::write(
        &source,
        r#"fn write_argument(index: usize) {
    let mut offset = 0usize;
    let mut byte = system::argument_byte(index, offset);
    while byte != 0 {
        system::write_stdout_byte(byte);
        offset += 1;
        byte = system::argument_byte(index, offset);
    }
    system::write_stdout_byte(b'\n');
}

fn main() {
    println!("{}", system::argument_count());
    write_argument(0);
    write_argument(1);
    assert!(system::argument_byte(2usize, 0usize) == 0u8);
    assert!(system::argument_byte(1usize, 100usize) == 0u8);
}
"#,
    )
    .expect("write process argument fixture");
    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let output = Command::new(&executable)
        .args(["alpha", "beta gamma"])
        .output()
        .expect("run program with process arguments");
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2\nalpha\nbeta gamma\n"
    );

    let output = Command::new(&executable)
        .output()
        .expect("run program without process arguments");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "0\n\n\n");
    fs::remove_dir_all(directory).expect("remove process argument directory");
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
    #[cfg(target_os = "windows")]
    assert_pe_executable(&bytes);
    #[cfg(not(target_os = "windows"))]
    assert!(bytes.starts_with(b"\x7fELF"));
    fs::remove_dir_all(directory).expect("remove test output directory");
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
#[test]
fn windows_pe_seed_bootstraps_byte_identical_generations() {
    let directory = test_directory("windows-pe-self-host");
    let mut source = expanded_compiler(&root())
        .expect("read Anu compiler source")
        .0;
    let elf_target = "const TARGET_PE: u32 = 0;";
    assert_eq!(source.matches(elf_target).count(), 1);
    source = source.replacen(elf_target, "const TARGET_PE: u32 = 1;", 1);
    source.push_str("\nmod __anu_default_fraction {\n");
    source.push_str(include_str!("../lib/fraction.anu"));
    source.push_str("\n}\nuse crate::__anu_default_fraction::Fraction;\n");

    let mut compiler_path = root().join("generated/anu-seed-windows-x86_64.exe");
    let seed = fs::read(&compiler_path).expect("read checked-in Windows compiler seed");
    assert_pe_executable(&seed);
    let mut previous_generation = Some(seed);
    for generation in 1..=7 {
        let output = compiler_with_stdin(&compiler_path, &[], source.as_bytes());
        assert!(
            output.status.success(),
            "Windows PE bootstrap failed at generation {generation}\nstdout length: {}\nstderr: {}",
            output.stdout.len(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "Windows PE generation {generation} wrote to stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_pe_executable(&output.stdout);
        if let Some(previous) = &previous_generation {
            assert_eq!(
                &output.stdout, previous,
                "Windows PE compiler generations differ at generation {generation}"
            );
        }

        let generation_path = directory.join(format!("generation-{generation}.exe"));
        fs::write(&generation_path, &output.stdout).expect("write Windows PE compiler generation");
        previous_generation = Some(output.stdout);
        compiler_path = generation_path;
    }

    let generation_seven = compiler_path;
    let mut rational_source = include_bytes!("self-hosting/rational.anu").to_vec();
    rational_source.extend_from_slice(b"\nmod __anu_default_fraction {\n");
    rational_source.extend_from_slice(include_str!("../lib/fraction.anu").as_bytes());
    rational_source.extend_from_slice(b"\n}\nuse crate::__anu_default_fraction::Fraction;\n");
    let programs: [(&str, &[u8], &[u8]); 5] = [
        ("control", include_bytes!("core/03-control.anu"), b"120 5\n"),
        ("arrays", include_bytes!("core/05-arrays.anu"), b"42\n"),
        (
            "avx2-fill",
            include_bytes!("self-hosting/avx2-fill.anu"),
            b"12345 12345 12345 12345 12345\n",
        ),
        (
            "avx2-array-copy",
            include_bytes!("self-hosting/avx2-array-copy.anu"),
            b"209865\n",
        ),
        (
            "rational",
            rational_source.as_slice(),
            b"3/10 1/2\n18446744073709551616\n",
        ),
    ];
    for (name, program_source, expected_stdout) in programs {
        let compiled = compiler_with_stdin(&generation_seven, &[], program_source);
        assert!(
            compiled.status.success(),
            "Windows PE generation seven failed to compile {name}\nstdout length: {}\nstderr: {}",
            compiled.stdout.len(),
            String::from_utf8_lossy(&compiled.stderr)
        );
        assert!(
            compiled.stderr.is_empty(),
            "Windows PE generation seven wrote to stderr compiling {name}: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        assert_pe_executable(&compiled.stdout);
        let program_path = directory.join(format!("{name}.exe"));
        fs::write(&program_path, compiled.stdout).expect("write Windows PE smoke program");
        let output = Command::new(&program_path)
            .output()
            .unwrap_or_else(|error| {
                panic!("run Windows PE generation-seven {name} program: {error}")
            });
        assert!(
            output.status.success(),
            "Windows PE generation-seven {name} program failed\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "Windows PE generation-seven {name} program wrote to stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            output.stdout, expected_stdout,
            "unexpected output from {name}"
        );
    }
    fs::remove_dir_all(directory).expect("remove Windows PE self-hosting directory");
}

#[cfg(target_os = "linux")]
#[test]
fn self_hosted_compiler_generations_are_byte_identical() {
    use std::os::unix::fs::PermissionsExt;
    let directory = test_directory("self-host-parity");
    let mut source = expanded_compiler(&root())
        .expect("read self-hosted compiler source")
        .0
        .into_bytes();
    source.extend_from_slice(b"\nmod __anu_default_fraction {\n");
    source.extend_from_slice(include_str!("../lib/fraction.anu").as_bytes());
    source.extend_from_slice(b"\n}\nuse crate::__anu_default_fraction::Fraction;\n");
    let compiler_seed = root().join("generated").join("anu-seed-linux-x86_64");
    let seed_bytes = fs::read(&compiler_seed).expect("read checked-in compiler seed");
    assert!(seed_bytes.starts_with(b"\x7fELF"));

    let bootstrap_directory = directory.join("seed-bootstrap");
    let bootstrap = Command::new("bash")
        .arg(root().join("scripts").join("bootstrap-self-hosted.sh"))
        .arg(&bootstrap_directory)
        .output()
        .expect("run Rust-free seeded bootstrap");
    assert!(
        bootstrap.status.success(),
        "seeded bootstrap failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&bootstrap.stdout),
        String::from_utf8_lossy(&bootstrap.stderr)
    );
    assert!(
        String::from_utf8_lossy(&bootstrap.stdout).contains("self-hosted program output: 120 5"),
        "seeded bootstrap did not report its compiled program output\nstdout: {}",
        String::from_utf8_lossy(&bootstrap.stdout)
    );
    assert!(
        String::from_utf8_lossy(&bootstrap.stdout)
            .contains("self-hosted rational program output verified"),
        "seeded bootstrap did not report its rational program output\nstdout: {}",
        String::from_utf8_lossy(&bootstrap.stdout)
    );
    assert!(
        String::from_utf8_lossy(&bootstrap.stdout)
            .contains("avx2-fill scalar fallback output verified"),
        "seeded bootstrap did not verify the AVX2 scalar fallback\nstdout: {}",
        String::from_utf8_lossy(&bootstrap.stdout)
    );
    assert!(
        String::from_utf8_lossy(&bootstrap.stdout).contains("generation-seven SHA-256:"),
        "seeded bootstrap did not report the final compiler generation\nstdout: {}",
        String::from_utf8_lossy(&bootstrap.stdout)
    );
    let generation_one = bootstrap_directory.join("generation-one");
    let generation_one_bytes = fs::read(&generation_one).expect("read first compiler generation");
    assert_eq!(
        generation_one_bytes,
        seed_bytes,
        "checked-in compiler seed differs from generation one: seed is {} bytes, generation one is {} bytes",
        seed_bytes.len(),
        generation_one_bytes.len()
    );
    let generation_two_path = bootstrap_directory.join("generation-two");
    let generation_two_bytes =
        fs::read(&generation_two_path).expect("read second compiler generation");
    assert_eq!(
        generation_two_bytes,
        generation_one_bytes,
        "compiler generations differ: generation one is {} bytes, generation two is {} bytes",
        generation_one_bytes.len(),
        generation_two_bytes.len()
    );
    let bootstrap_generation_three_path = bootstrap_directory.join("generation-three");
    let bootstrap_generation_three_bytes =
        fs::read(&bootstrap_generation_three_path).expect("read third compiler generation");
    assert_eq!(
        bootstrap_generation_three_bytes,
        generation_two_bytes,
        "compiler generations differ: generation two is {} bytes, generation three is {} bytes",
        generation_two_bytes.len(),
        bootstrap_generation_three_bytes.len()
    );
    let bootstrap_generation_four_path = bootstrap_directory.join("generation-four");
    let bootstrap_generation_four_bytes =
        fs::read(&bootstrap_generation_four_path).expect("read fourth compiler generation");
    assert_eq!(
        bootstrap_generation_four_bytes,
        bootstrap_generation_three_bytes,
        "compiler generations differ: generation three is {} bytes, generation four is {} bytes",
        bootstrap_generation_three_bytes.len(),
        bootstrap_generation_four_bytes.len()
    );
    let bootstrap_generation_five_path = bootstrap_directory.join("generation-five");
    let bootstrap_generation_five_bytes =
        fs::read(&bootstrap_generation_five_path).expect("read fifth compiler generation");
    assert_eq!(
        bootstrap_generation_five_bytes,
        bootstrap_generation_four_bytes,
        "compiler generations differ: generation four is {} bytes, generation five is {} bytes",
        bootstrap_generation_four_bytes.len(),
        bootstrap_generation_five_bytes.len()
    );
    let bootstrap_generation_six_path = bootstrap_directory.join("generation-six");
    let bootstrap_generation_six_bytes =
        fs::read(&bootstrap_generation_six_path).expect("read sixth compiler generation");
    assert_eq!(
        bootstrap_generation_six_bytes,
        bootstrap_generation_five_bytes,
        "compiler generations differ: generation five is {} bytes, generation six is {} bytes",
        bootstrap_generation_five_bytes.len(),
        bootstrap_generation_six_bytes.len()
    );
    let bootstrap_generation_seven_path = bootstrap_directory.join("generation-seven");
    let bootstrap_generation_seven_bytes =
        fs::read(&bootstrap_generation_seven_path).expect("read seventh compiler generation");
    assert_eq!(
        bootstrap_generation_seven_bytes,
        bootstrap_generation_six_bytes,
        "compiler generations differ: generation six is {} bytes, generation seven is {} bytes",
        bootstrap_generation_six_bytes.len(),
        bootstrap_generation_seven_bytes.len()
    );
    let rerun = Command::new("bash")
        .arg(root().join("scripts").join("bootstrap-self-hosted.sh"))
        .arg(&bootstrap_directory)
        .output()
        .expect("rerun seeded bootstrap without overwriting output");
    assert!(!rerun.status.success());
    assert!(String::from_utf8_lossy(&rerun.stderr).contains("output directory already exists"));
    assert_eq!(
        fs::read(&generation_two_path).expect("re-read second compiler generation"),
        generation_two_bytes,
        "rejected bootstrap rerun changed the existing compiler"
    );
    assert_eq!(
        fs::read(&bootstrap_generation_three_path).expect("re-read third compiler generation"),
        bootstrap_generation_three_bytes,
        "rejected bootstrap rerun changed generation three"
    );
    assert_eq!(
        fs::read(&bootstrap_generation_four_path).expect("re-read fourth compiler generation"),
        bootstrap_generation_four_bytes,
        "rejected bootstrap rerun changed generation four"
    );
    assert_eq!(
        fs::read(&bootstrap_generation_five_path).expect("re-read fifth compiler generation"),
        bootstrap_generation_five_bytes,
        "rejected bootstrap rerun changed the final compiler"
    );
    assert_eq!(
        fs::read(&bootstrap_generation_six_path).expect("re-read sixth compiler generation"),
        bootstrap_generation_six_bytes,
        "rejected bootstrap rerun changed generation six"
    );
    assert_eq!(
        fs::read(&bootstrap_generation_seven_path).expect("re-read seventh compiler generation"),
        bootstrap_generation_seven_bytes,
        "rejected bootstrap rerun changed generation seven"
    );

    let mut compiler = Command::new(&bootstrap_generation_three_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start third compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to third compiler generation");
    let generation_four = compiler
        .wait_with_output()
        .expect("wait for fourth compiler generation");
    assert!(
        generation_four.status.success(),
        "generation four failed\nstdout length: {}\nstderr: {}",
        generation_four.stdout.len(),
        String::from_utf8_lossy(&generation_four.stderr)
    );
    assert!(generation_four.stdout.starts_with(b"\x7fELF"));
    assert_eq!(
        generation_four.stdout,
        bootstrap_generation_four_bytes,
        "compiler generations differ: bootstrap generation four is {} bytes, regenerated generation four is {} bytes",
        bootstrap_generation_four_bytes.len(),
        generation_four.stdout.len()
    );

    let generation_four_path = directory.join("compiler-generation-four");
    fs::write(&generation_four_path, &generation_four.stdout)
        .expect("write fourth compiler generation");
    let mut permissions = fs::metadata(&generation_four_path)
        .expect("read fourth compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_four_path, permissions)
        .expect("make fourth compiler generation executable");

    let mut compiler = Command::new(&generation_four_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fourth compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to fourth compiler generation");
    let generation_five = compiler
        .wait_with_output()
        .expect("wait for fifth compiler generation");
    assert!(
        generation_five.status.success(),
        "generation four failed\nstdout length: {}\nstderr: {}",
        generation_five.stdout.len(),
        String::from_utf8_lossy(&generation_five.stderr)
    );
    assert_eq!(
        generation_five.stdout,
        bootstrap_generation_five_bytes,
        "compiler generations differ: bootstrap generation five is {} bytes, regenerated generation five is {} bytes",
        bootstrap_generation_five_bytes.len(),
        generation_five.stdout.len()
    );

    let generation_five_path = directory.join("compiler-generation-five");
    fs::write(&generation_five_path, &generation_five.stdout)
        .expect("write fifth compiler generation");
    let mut permissions = fs::metadata(&generation_five_path)
        .expect("read fifth compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_five_path, permissions)
        .expect("make fifth compiler generation executable");

    let mut compiler = Command::new(&generation_five_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fifth compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to fifth compiler generation");
    let generation_six = compiler
        .wait_with_output()
        .expect("wait for sixth compiler generation");
    assert!(
        generation_six.status.success(),
        "generation five failed\nstdout length: {}\nstderr: {}",
        generation_six.stdout.len(),
        String::from_utf8_lossy(&generation_six.stderr)
    );
    assert_eq!(
        generation_six.stdout,
        bootstrap_generation_six_bytes,
        "compiler generations differ: bootstrap generation six is {} bytes, regenerated generation six is {} bytes",
        bootstrap_generation_six_bytes.len(),
        generation_six.stdout.len()
    );

    let generation_six_path = directory.join("compiler-generation-six");
    fs::write(&generation_six_path, &generation_six.stdout)
        .expect("write sixth compiler generation");
    let mut permissions = fs::metadata(&generation_six_path)
        .expect("read sixth compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_six_path, permissions)
        .expect("make sixth compiler generation executable");

    let mut compiler = Command::new(&generation_six_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start sixth compiler generation");
    compiler
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .expect("send source to sixth compiler generation");
    let generation_seven = compiler
        .wait_with_output()
        .expect("wait for seventh compiler generation");
    assert!(
        generation_seven.status.success(),
        "generation six failed\nstdout length: {}\nstderr: {}",
        generation_seven.stdout.len(),
        String::from_utf8_lossy(&generation_seven.stderr)
    );
    assert_eq!(
        generation_seven.stdout,
        bootstrap_generation_seven_bytes,
        "compiler generations differ: bootstrap generation seven is {} bytes, regenerated generation seven is {} bytes",
        bootstrap_generation_seven_bytes.len(),
        generation_seven.stdout.len()
    );

    let generation_seven_path = directory.join("compiler-generation-seven");
    fs::write(&generation_seven_path, &generation_seven.stdout)
        .expect("write seventh compiler generation");
    let mut permissions = fs::metadata(&generation_seven_path)
        .expect("read seventh compiler generation metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&generation_seven_path, permissions)
        .expect("make seventh compiler generation executable");

    let programs: [(&str, &str, &[u8], bool); 4] = [
        (
            "control",
            include_str!("core/03-control.anu"),
            b"120 5\n",
            false,
        ),
        ("arrays", include_str!("core/05-arrays.anu"), b"42\n", false),
        (
            "avx2-fill",
            include_str!(concat!("self-hosting/avx2-fill", ".", "anu")),
            b"12345 12345 12345 12345 12345\n",
            false,
        ),
        (
            "rational",
            r#"fn main() {
    let exact = 0.1 + 0.2;
    let halves = (1 / 3) + (1 / 6);
    println!("{} {}", exact, halves);
}
"#,
            b"3/10 1/2\n",
            true,
        ),
    ];
    for (name, program, expected_stdout, uses_default_fraction) in programs {
        let mut compiler = Command::new(&generation_seven_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start seventh compiler generation");
        let source = if uses_default_fraction {
            [
                program.as_bytes(),
                b"\nmod __anu_default_fraction {\n",
                include_str!("../lib/fraction.anu").as_bytes(),
                b"\n}\nuse crate::__anu_default_fraction::Fraction;\n",
            ]
            .concat()
        } else {
            program.as_bytes().to_vec()
        };
        compiler
            .stdin
            .take()
            .expect("compiler stdin is piped")
            .write_all(&source)
            .expect("send program to seventh compiler generation");
        let compiled_program = compiler
            .wait_with_output()
            .expect("wait for compiled program");
        assert!(
            compiled_program.status.success(),
            "generation seven failed to compile {name}\nstdout length: {}\nstderr: {}",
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

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn repeated_i32_array_fill_emits_guarded_avx2_and_keeps_scalar_fallback() {
    check_repeated_i32_array_fill_backend();
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
#[test]
fn windows_pe_repeated_i32_array_fill_emits_guarded_avx2_and_keeps_scalar_fallback() {
    check_repeated_i32_array_fill_backend();
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
fn check_repeated_i32_array_fill_backend() {
    let directory = test_directory("avx2-array-fill");
    let source = directory.join("program.anu");
    let executable = directory.join(if cfg!(target_os = "windows") {
        "program.exe"
    } else {
        "program"
    });
    fs::write(
        &source,
        r#"fn main() {
    let mut round: u32 = 0;
    while round < 2 {
        let first = [12345i32; 17];
        let second = [6789i32; 24];
        round += 1;
    }
    println!("{}", round);
}
"#,
    )
    .expect("write AVX2 array-fill program");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "build failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let bytes = fs::read(&executable).expect("read AVX2 array-fill executable");
    #[cfg(target_os = "windows")]
    assert_pe_executable(&bytes);
    for (name, instruction) in [
        ("CPUID", &[0x0f, 0xa2][..]),
        ("XGETBV", &[0x0f, 0x01, 0xd0][..]),
        ("AVX2 broadcast", &[0xc4, 0xe2, 0x7d, 0x58, 0xc0][..]),
        ("AVX2 store", &[0xc5, 0xfe, 0x7f, 0x87][..]),
        ("scalar REP STOSD", &[0xf3, 0xab][..]),
    ] {
        assert!(
            bytes
                .windows(instruction.len())
                .any(|window| window == instruction),
            "generated program does not contain {name}"
        );
    }
    let cpuid_count = bytes
        .windows(2)
        .filter(|window| window[0] == 0x0F && window[1] == 0xA2)
        .count();
    let xgetbv_count = bytes
        .windows(3)
        .filter(|window| window[0] == 0x0F && window[1] == 0x01 && window[2] == 0xD0)
        .count();
    assert_eq!(
        cpuid_count, 3,
        "AVX2 detection must be emitted once per program"
    );
    assert_eq!(xgetbv_count, 1, "XGETBV must be emitted once per program");
    assert!(
        bytes.windows(3).any(|window| window == [0x45, 0x85, 0xF6]),
        "each AVX2 fill must dispatch using the cached feature flag"
    );

    let output = Command::new(&executable)
        .output()
        .expect("run AVX2 array-fill program");
    assert!(
        output.status.success(),
        "program failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"2\n");
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove AVX2 array-fill directory");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn i32_array_copy_emits_guarded_avx2_and_keeps_scalar_fallback() {
    check_i32_array_copy_backend();
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
#[test]
fn windows_pe_i32_array_copy_emits_guarded_avx2_and_keeps_scalar_fallback() {
    check_i32_array_copy_backend();
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
fn check_i32_array_copy_backend() {
    let directory = test_directory("avx2-array-copy");
    let source = directory.join("program.anu");
    let executable = directory.join(if cfg!(target_os = "windows") {
        "program.exe"
    } else {
        "program"
    });
    fs::write(
        &source,
        r#"fn sum(values: [i32; 17]) -> i32 {
    let mut index: usize = 0;
    let mut total: i32 = 0;
    while index < 17 {
        total += values[index];
        index += 1;
    }
    return total;
}
fn main() {
    let values = [12345i32; 17];
    println!("{}", sum(values));
}
"#,
    )
    .expect("write AVX2 array-copy program");

    let build = anu(&[
        "build",
        source.to_str().expect("UTF-8 source path"),
        executable.to_str().expect("UTF-8 executable path"),
    ]);
    assert!(
        build.status.success(),
        "build failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );

    let bytes = fs::read(&executable).expect("read AVX2 array-copy executable");
    #[cfg(target_os = "windows")]
    assert_pe_executable(&bytes);
    for (name, instruction) in [
        ("CPUID", &[0x0f, 0xa2][..]),
        ("XGETBV", &[0x0f, 0x01, 0xd0][..]),
        ("AVX2 copy load", &[0xc5, 0xfe, 0x6f, 0x06][..]),
        ("AVX2 copy store", &[0xc5, 0xfe, 0x7f, 0x07][..]),
        ("VZEROUPPER", &[0xc5, 0xf8, 0x77][..]),
        ("scalar REP MOVSB", &[0xf3, 0xa4][..]),
    ] {
        assert!(
            bytes
                .windows(instruction.len())
                .any(|window| window == instruction),
            "generated program does not contain {name}"
        );
    }
    let cpuid_count = bytes
        .windows(2)
        .filter(|window| window[0] == 0x0F && window[1] == 0xA2)
        .count();
    let xgetbv_count = bytes
        .windows(3)
        .filter(|window| window[0] == 0x0F && window[1] == 0x01 && window[2] == 0xD0)
        .count();
    assert_eq!(
        cpuid_count, 3,
        "AVX2 detection must be emitted once per program"
    );
    assert_eq!(xgetbv_count, 1, "XGETBV must be emitted once per program");
    assert!(
        bytes.windows(3).any(|window| window == [0x45, 0x85, 0xF6]),
        "AVX2 copy must dispatch using the cached feature flag"
    );

    let output = Command::new(&executable)
        .output()
        .expect("run AVX2 array-copy program");
    assert!(
        output.status.success(),
        "program failed\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"209865\n");
    assert!(output.stderr.is_empty());

    #[cfg(target_os = "linux")]
    if let Some(qemu) = std::env::var_os("ANU_QEMU_X86_64") {
        let output = Command::new(qemu)
            .args(["-cpu", "max,-avx,-avx2"])
            .arg(&executable)
            .output()
            .expect("run AVX2 array-copy program without AVX2 under QEMU");
        assert!(
            output.status.success(),
            "QEMU scalar fallback failed\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"209865\n");
        assert!(output.stderr.is_empty());
    }

    fs::remove_dir_all(directory).expect("remove AVX2 array-copy directory");
}

#[test]
fn unsigned_power_of_two_division_and_remainder_keep_exact_results() {
    let directory = test_directory("power-of-two-arithmetic");
    let source = directory.join("program.anu");
    fs::write(
        &source,
        r#"fn main() {
    let value: u32 = 4294967295u32;
    let narrow: u16 = 65535u16;
    let wide: usize = 18446744073709551615usize;
    println!("{} {} {} {}", value / 256, value % 256, value / 8, value % 8);
    println!("{} {}", narrow / 16, narrow % 16);
    println!("{} {}", value / 1, value % 1);
    println!("{} {}", wide / 4294967296, wide % 4294967296);
    println!("{} {}", wide / 9223372036854775808, wide % 9223372036854775808);
    println!("{}", wide % 256);
}
"#,
    )
    .expect("write power-of-two arithmetic fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "16777215 255 536870911 7\n4095 15\n4294967295 0\n4294967295 4294967295\n1 9223372036854775807\n255\n"
    );
    fs::remove_dir_all(directory).expect("remove power-of-two arithmetic directory");
}

#[test]
fn plain_local_compound_assignments_preserve_order_and_overflow_checks() {
    let directory = test_directory("plain-local-compound-assignments");
    let source = directory.join("program.anu");
    fs::write(
        &source,
        r#"fn change(value: &mut u32) -> u32 {
    *value += 1u32;
    return 4u32;
}
fn main() {
    let mut local: u32 = 10u32;
    let increment: u32 = 3u32;
    local += increment;
    local -= 1u32;
    local += change(&mut local);
    let mut signed: i32 = -8i32;
    signed += 5i32;
    signed -= 2i32;
    let mut wide: i64 = 10000000000i64;
    wide += 2i64;
    wide -= 1i64;
    let mut count: usize = 8usize;
    count += 2usize;
    count -= 1usize;
    println!("{} {} {} {}", local, signed, wide, count);
}
"#,
    )
    .expect("write local compound-assignment fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "17 -5 10000000001 9\n"
    );

    for (name, body) in [
        (
            "u32 addition",
            "let mut value: u32 = u32::MAX; value += 1u32;",
        ),
        (
            "u32 subtraction",
            "let mut value: u32 = 0u32; value -= 1u32;",
        ),
        (
            "i32 addition",
            "let mut value: i32 = i32::MAX; value += 1i32;",
        ),
        (
            "i64 subtraction",
            "let mut value: i64 = i64::MIN; value -= 1i64;",
        ),
    ] {
        fs::write(&source, format!("fn main() {{ {body} }}\n"))
            .expect("write overflowing compound-assignment fixture");
        let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
        assert!(!output.status.success(), "{name} should stop on overflow");
    }
    fs::remove_dir_all(directory).expect("remove local compound-assignment directory");
}

#[test]
fn unsigned_power_of_two_multiplication_keeps_exact_results_and_overflow_checks() {
    let directory = test_directory("power-of-two-multiplication");
    let source = directory.join("program.anu");
    fs::write(
        &source,
        r#"fn main() {
    let small: u8 = 3;
    let narrow: u16 = 4095;
    let medium: u32 = 12345;
    let high: u32 = 1;
    let wide: u64 = 9223372036854775807u64;
    let wide_high: u64 = 1;
    println!("{} {} {} {} {} {}", small * 64, narrow * 16, medium * 256, high * 2147483648, wide * 2, wide_high * 9223372036854775808);
}
"#,
    )
    .expect("write power-of-two multiplication fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "192 65520 3160320 2147483648 18446744073709551614 9223372036854775808\n"
    );

    for (name, body) in [
        ("u8", "let value: u8 = 4; println!(\"{}\", value * 64);"),
        (
            "u16",
            "let value: u16 = 4096; println!(\"{}\", value * 16);",
        ),
        (
            "u32",
            "let value: u32 = 2; println!(\"{}\", value * 2147483648);",
        ),
        (
            "u64",
            "let value: u64 = 2; println!(\"{}\", value * 9223372036854775808);",
        ),
    ] {
        fs::write(&source, format!("fn main() {{ {body} }}\n"))
            .expect("write overflowing multiplication fixture");
        let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
        assert!(
            !output.status.success(),
            "{name} multiplication should have stopped on overflow"
        );
    }
    fs::remove_dir_all(directory).expect("remove power-of-two multiplication directory");
}

#[test]
fn default_rational_programs_are_accepted_by_the_compiler() {
    let directory = test_directory("rational");
    let source = directory.join("rational.anu");
    fs::write(
        &source,
        r#"fn integer_add(a: i32, b: i32) -> i32 { return a + b; }
fn main() {
    let third: Fraction = 1 / 3;
    let exact = 0.1 + 0.2;
    let negative = -0.5;
    let less = third < 0.4;
    let equal = exact == 0.3;
    println!("{} {} {} {} {}", third, exact, negative, less, integer_add(7, 5));
    if equal {
        println!("equal");
    }
}
"#,
    )
    .expect("write rational fixture");
    let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
    fs::remove_dir_all(directory).expect("remove test output directory");
}

#[test]
fn default_rational_programs_execute_exactly() {
    let directory = test_directory("rational-run");
    let source = directory.join("rational.anu");
    fs::write(
        &source,
        r#"fn integer_add(a: i32, b: i32) -> i32 { return a + b; }
fn fraction_identity(value: Fraction) -> Fraction { return value; }
fn main() {
    let third = 1 / 3;
    let exact = 0.1 + 0.2;
    let negative = -0.5;
    let large = 18446744073709551616 / 3;
    let negative_third = -third;
    let difference = 0.3 - 0.1;
    let product = (2 / 3) * (9 / 4);
    let quotient = (1 / 2) / (3 / 4);
    let forwarded = fraction_identity(third);
    let less = third < 0.4;
    let equal = exact == 0.3;
    let not_equal = third != 0.4;
    let less_equal = third <= 1 / 3;
    let greater = 1 / 2 > 1 / 3;
    let greater_equal = 2 / 3 >= 2 / 3;
    println!("{} {} {} {} {} {} {} {}", third, exact, negative, large, difference, product, quotient, integer_add(7, 5));
    println!("{} {}", forwarded, negative_third);
    if less && equal && not_equal && less_equal && greater && greater_equal {
        println!("comparisons-ok");
    }
}
"#,
    )
    .expect("write rational fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1/3 3/10 -1/2 18446744073709551616/3 1/5 3/2 2/3 12\n1/3 -1/3\ncomparisons-ok\n"
    );
    fs::remove_dir_all(directory).expect("remove rational run directory");
}

#[test]
fn zdohad_say_names_a_variable_star_without_calling_it_missing() {
    let mut input = include_str!("../examples/zdohad/say-uk.lines").to_owned();
    input.push_str("word h97629 χ Cygni\n");
    input.push_str("view focus 1000 ra 0 dec 0 roll 0 midx 960 midy 960\n");
    input.push_str("sight restless hip 97629 x 20 y 20\n");
    let output = anu_with_stdin(&["run", "examples/zdohad/say.anu"], input.as_bytes());
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Відома змінна зоря: χ Cygni, вгорі ліворуч."),
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("ЩО НЕ ТАК"));
    assert!(!stdout.contains("Бракує світила"));
    assert!(!stdout.contains("Інша яскравість"));
    assert!(output.stderr.is_empty());
}

#[test]
fn zdohad_variable_star_list_matches_vsx_hips() {
    let directory = test_directory("zdohad-variable-stars");
    let source = directory.join("main.anu");
    let module = directory.join("variable_stars.anu");
    fs::write(
        &module,
        include_str!("../examples/zdohad/variable_stars.anu"),
    )
    .expect("write variable-star module");
    fs::write(
        &source,
        r#"mod variable_stars;
fn main() {
    if variable_stars::is_variable(97629i64)
        && variable_stars::is_variable(65835i64)
        && !variable_stars::is_variable(97630i64)
        && !variable_stars::is_variable(0i64) {
        println!("known-variable-stars-ok");
    }
}
"#,
    )
    .expect("write variable-star test program");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "known-variable-stars-ok\n"
    );
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove variable-star test directory");
}

#[test]
fn rational_division_handles_large_quotients_and_small_divisors() {
    let directory = test_directory("rational-limb-division");
    let source = directory.join("rational.anu");
    fs::write(
        &source,
        r#"fn main() {
    let divisor = 1329227995784915872903807060280344577;
    let dividend = divisor * 4095 + 1;
    println!("{}", dividend / divisor);
    println!("{}", dividend / 4095);
    println!("{}", divisor / dividend);
}
"#,
    )
    .expect("write limb-division fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "5443188642739230499541089911848011042816/1329227995784915872903807060280344577\n5443188642739230499541089911848011042816/4095\n1329227995784915872903807060280344577/5443188642739230499541089911848011042816\n"
    );
    assert!(output.stderr.is_empty());
    fs::remove_dir_all(directory).expect("remove limb-division directory");
}

#[test]
fn default_rational_numbers_grow_beyond_the_old_capacity() {
    const LARGE: &str = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";
    let directory = test_directory("rational-unbounded");
    let source = directory.join("rational.anu");
    fs::write(
        &source,
        format!(
            "fn main() {{ let value = {LARGE}; let doubled = value + value; let recovered = doubled / 2; if recovered == value {{ println!(\"unbounded-ok\"); }} println!(\"{{}}\", value); }}\n"
        ),
    )
    .expect("write unbounded rational fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("unbounded-ok\n{LARGE}\n")
    );
    fs::remove_dir_all(directory).expect("remove unbounded rational directory");
}

#[test]
fn default_rational_division_by_zero_stops() {
    let directory = test_directory("rational-zero-denominator");
    let source = directory.join("rational.anu");
    fs::write(
        &source,
        "fn main() { let invalid = 1 / 0; println!(\"{}\", invalid); }\n",
    )
    .expect("write zero denominator fixture");
    let output = anu(&["run", source.to_str().expect("UTF-8 test path")]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    fs::remove_dir_all(directory).expect("remove zero denominator directory");
}

#[test]
fn stopped_programs_print_the_exact_panic_message() {
    let directory = test_directory("panic-messages");
    // Each body stops in a different stop routine of the compiler.
    let cases = [
        (
            "add overflow",
            "let a: u32 = 4294967295u32; println!(\"{}\", a + 1u32);",
        ),
        (
            "sub overflow",
            "let a: u32 = 0u32; println!(\"{}\", a - 1u32);",
        ),
        (
            "mul overflow",
            "let a: u32 = 65536u32; println!(\"{}\", a * a);",
        ),
        (
            "divide by zero",
            "let a: u32 = 0u32; println!(\"{}\", 1u32 / a);",
        ),
        (
            "index out of bounds, line 2, index 2, length 2",
            "let a = [0u32; 2]; let i: usize = 2usize; println!(\"{}\", a[i]);",
        ),
        ("assertion failed", "assert!(1u32 == 2u32);"),
        ("no return", "println!(\"{}\", pick(0u32));"),
        (
            "div overflow",
            "let a: i64 = -9223372036854775808i64; let b: i64 = -1i64; println!(\"{}\", a / b);",
        ),
    ];
    for (number, (message, body)) in cases.iter().enumerate() {
        let source = directory.join(format!("case-{number}.anu"));
        fs::write(
            &source,
            format!(
                "fn pick(x: u32) -> u32 {{ if x > 0u32 {{ return x; }} }}\nfn main() {{ {body} }}\n"
            ),
        )
        .expect("write panic fixture");
        let output = anu(&["run", source.to_str().expect("UTF-8 path")]);
        assert_eq!(output.status.code(), Some(101), "{message}: {output:?}");
        assert!(output.stdout.is_empty(), "{message}: {output:?}");
        // The stop says where, and on the next line what to do about it.
        let text = String::from_utf8_lossy(&output.stderr);
        let (first, advice) = text.split_once('\n').expect("two lines");
        assert_eq!(
            first,
            if message.starts_with("index") {
                format!("panicked: {message}")
            } else {
                let line = if *message == "no return" { 1 } else { 2 };
                format!("panicked: {message}, line {line}")
            },
        );
        assert!(
            advice.starts_with("do: ") && advice.contains("Wirth would say: "),
            "{text}"
        );
    }
    fs::remove_dir_all(directory).expect("remove panic fixtures");
}

#[test]
fn an_unclosed_bracket_is_reported_where_it_breaks() {
    let directory = test_directory("unclosed-bracket-position");
    let cases = [
        (
            "let values: [u32; 2 = [17, 3];",
            "not yet supported, line 2, byte column 25",
        ),
        (
            "let values = [17u32, 3u32;",
            "not yet supported, line 2, byte column 30",
        ),
        (
            "let a = 1u32; {",
            "not yet supported, line 3, byte column 1", // the last brace before the end
        ),
    ];
    for (number, (line, expected)) in cases.iter().enumerate() {
        let source = directory.join(format!("case-{number}.anu"));
        fs::write(&source, format!("fn main() {{\n    {line}\n}}\n"))
            .expect("write broken fixture");
        let output = anu(&["check", source.to_str().expect("UTF-8 path")]);
        assert!(!output.status.success(), "{line}: {output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.contains(expected), "{line}: {text}");
    }
    fs::remove_dir_all(directory).expect("remove broken fixtures");
}

#[test]
fn a_refusal_inside_a_file_module_names_that_file_and_line() {
    let directory = test_directory("file-module-position");
    let source = directory.join("main.anu");
    let module = directory.join("helper.anu");
    fs::write(
        &module,
        "pub fn value() -> u32 {\n    for i in 0..2 {}\n    return 1u32;\n}\n",
    )
    .expect("write broken module");
    for (program, expected) in [
        (
            "mod helper;\nfn main() {}\n",
            "not yet supported, line 1, byte column 1\nin ",
        ),
        (
            "mod helper;\nfn main() {\n    for i in 0..2 {}\n}\n",
            "helper.anu, line 2, byte column 5",
        ),
    ] {
        fs::write(&source, program).expect("write program");
        let output = anu(&["check", source.to_str().expect("UTF-8 test path")]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.contains(expected), "{text}");
    }
    fs::remove_dir_all(directory).expect("remove module position directory");
}

#[test]
fn an_array_that_is_too_long_names_the_limit() {
    for source in [
        "fn main() {\n    let a = [0u8; 1048577];\n}\n",
        "const N: usize = 2000000;\nfn main() {\n    let a = [0u8; N];\n}\n",
        "fn f(a: &[u8; 1048577]) {}\nfn main() {}\n",
    ] {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        let diagnostic = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{source}");
        assert!(
            diagnostic.contains("array length out of range, line "),
            "{source}: {diagnostic}"
        );
        assert!(
            diagnostic.contains("an array has 1 to 1048576 elements"),
            "{source}: {diagnostic}"
        );
    }
}

#[test]
fn a_strange_top_level_word_and_an_untyped_parameter_are_explained() {
    for (source, hint) in [
        (
            "func main() {}\n",
            "a program is made of `fn`, `const`, `struct` and `use`",
        ),
        (
            "fn nsd(a, b) {}\nfn main() {}\n",
            "a parameter needs a type",
        ),
    ] {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        let diagnostic = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{source}");
        assert!(diagnostic.contains("line 1"), "{diagnostic}");
        assert!(diagnostic.contains(hint), "{diagnostic}");
    }
}

#[test]
fn a_name_used_after_its_block_is_called_unknown() {
    let source = "fn main() {\n    if true {\n        let x: u32 = 5u32;\n    }\n    println!(\"{}\", x);\n}\n";
    let output = anu_with_stdin(&["check", "-"], source.as_bytes());
    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success());
    assert!(diagnostic.contains("unknown name, line 5"), "{diagnostic}");
    assert!(diagnostic.contains("ends at its `}`"), "{diagnostic}");
}

#[test]
fn common_invalid_programs_have_specific_diagnostics() {
    let cases = [
        (
            "duplicate function",
            "fn half(a: i64) -> i64 { return a / 2i64; }\nfn half(a: i64) -> i64 { return a / 2i64; }\nfn main() {}\n",
            "duplicate function, line 2, byte column 4\nname:\nhalf\nhint: rename one definition; a module can define each function name only once",
        ),
        (
            "function conflicts with import",
            "mod helper { pub fn half() {} }\nuse crate::helper::half;\nfn half() {}\nfn main() {}\n",
            "function conflicts with import, line 3, byte column 4\nname:\nhalf\nhint: rename the function or remove or rename the matching `use` import",
        ),
        (
            "for loop",
            "fn main() {\n    for i in 0..3 { println!(\"{}\", i); }\n}\n",
            "unsupported syntax: `for` loops are not supported\nhint: use `while` with an explicit index and condition",
        ),
        (
            "match expression",
            "fn main() {\n    let answer: u32 = match true { true => 1u32, false => 0u32 };\n}\n",
            "unsupported syntax: `match` expressions are not supported\nhint: use `if` and `else` with explicit comparisons",
        ),
        (
            "break statement",
            "fn main() {\n    while true { break; }\n}\n",
            "unsupported syntax: `break` and `continue` are not supported\nhint: use the `while` condition and a flag to stop early",
        ),
        (
            "continue statement",
            "fn main() {\n    while true { continue; }\n}\n",
            "unsupported syntax: `break` and `continue` are not supported\nhint: use the `while` condition and a flag to stop early",
        ),
        (
            "untyped parameter",
            "fn greet(name) {}\nfn main() {}\n",
            "a parameter needs a type",
        ),
        (
            "unknown variable",
            "fn main() { println!(\"{}\", missing); }\n",
            "unknown name",
        ),
        (
            "missing semicolon",
            "fn main() {\n    let count: u32 = 1u32\n}\n",
            "a statement ends with `;`",
        ),
        (
            "wrong type",
            "fn main() { let count: u32 = true; }\n",
            "type mismatch, line 1",
        ),
    ];

    for (name, source, expected) in cases {
        let output = anu_with_stdin(&["check", "-"], source.as_bytes());
        let diagnostic = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{name} was accepted");
        assert!(diagnostic.contains(expected), "{name}: {diagnostic}");
    }
}

// A 64-bit quotient of two numbers below 2^52 is computed in the floating-point block, any other one
// in the integer block. Rust, which divides in integers, must agree on both sides of that edge.
#[test]
fn a_long_division_is_the_same_on_both_sides_of_two_to_the_fifty_second() {
    let edges: [i64; 9] = [
        1,
        3,
        1_000_003,
        (1 << 51) - 1,
        (1 << 52) - 1,
        1 << 52,
        (1 << 52) + 1,
        (1 << 53) + 1,
        i64::MAX,
    ];
    let mut source = String::from("use system::gcd;\nfn show(a: i64, b: i64) {\n");
    source.push_str("    println!(\"{}\", a / b);\n    println!(\"{}\", a % b);\n");
    source.push_str("    println!(\"{}\", gcd(a, b));\n}\nfn main() {\n");
    let mut expected = String::new();
    let gcd = |mut a: u64, mut b: u64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    for &a in &edges {
        for &b in &edges {
            for (x, y) in [(a, b), (a - 1, b), (-a, b), (a, -b)] {
                source.push_str(&format!("    show({x}i64, {y}i64);\n"));
                let g = gcd(x.unsigned_abs(), y.unsigned_abs());
                expected.push_str(&format!("{}\n{}\n{g}\n", x / y, x % y));
            }
        }
    }
    source.push_str("}\n");
    let output = anu_with_stdin(&["run", "-"], source.as_bytes());
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

// Numbers of any size, little end first, in base 10^9: enough to check lib/constants.anu exactly.
const LIMB: u64 = 1_000_000_000;

fn big_times(a: &[u64], m: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut carry = 0u128;
    for &x in a {
        let v = x as u128 * m as u128 + carry;
        out.push((v % LIMB as u128) as u64);
        carry = v / LIMB as u128;
    }
    while carry > 0 {
        out.push((carry % LIMB as u128) as u64);
        carry /= LIMB as u128;
    }
    out
}

fn big_divide(a: &[u64], d: u64) -> Vec<u64> {
    let mut out = vec![0; a.len()];
    let mut rest = 0u64;
    for i in (0..a.len()).rev() {
        let v = rest * LIMB + a[i];
        out[i] = v / d;
        rest = v % d;
    }
    out
}

fn big_add(a: &[u64], b: &[u64], minus: bool) -> Vec<u64> {
    let mut out = Vec::new();
    let mut carry = 0i64;
    for i in 0..a.len().max(b.len()) {
        let x = *a.get(i).unwrap_or(&0) as i64;
        let y = *b.get(i).unwrap_or(&0) as i64;
        let v = x + if minus { -y } else { y } + carry;
        out.push(v.rem_euclid(LIMB as i64) as u64);
        carry = v.div_euclid(LIMB as i64);
    }
    if carry > 0 {
        out.push(carry as u64);
    }
    out
}

fn big_less(a: &[u64], b: &[u64]) -> bool {
    for i in (0..a.len().max(b.len())).rev() {
        let (x, y) = (*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0));
        if x != y {
            return x < y;
        }
    }
    false
}

// The constants times 10^90, each cut a few units short at most: pi by Machin, e as the sum of
// 1/k!, the logarithms by the series of atanh.
#[test]
fn irrational_constants_lie_between_their_neighbouring_ratios() {
    let mut one = vec![0u64; 10];
    one.push(1); // 10^90
    let zero = |a: &[u64]| a.iter().all(|&x| x == 0);
    let arctan = |x: u64| {
        let mut power = big_divide(&one, x);
        let mut sum = power.clone();
        let mut k = 1u64;
        while !zero(&power) {
            power = big_divide(&power, x * x);
            sum = big_add(&sum, &big_divide(&power, 2 * k + 1), k % 2 == 1);
            k += 1;
        }
        sum
    };
    let pi = big_add(
        &big_times(&arctan(5), 16),
        &big_times(&arctan(239), 4),
        true,
    );
    let mut e = one.clone();
    let mut term = one.clone();
    let mut k = 1u64;
    while !zero(&term) {
        term = big_divide(&term, k);
        e = big_add(&e, &term, false);
        k += 1;
    }

    let atanh = |x: u64| {
        let mut power = big_divide(&one, x);
        let mut sum = power.clone();
        let mut k = 1u64;
        while !zero(&power) {
            power = big_divide(&power, x * x);
            sum = big_add(&sum, &big_divide(&power, 2 * k + 1), false);
            k += 1;
        }
        sum
    };
    let ln2 = big_times(&atanh(3), 2);
    let ln10 = big_add(&big_times(&ln2, 3), &big_times(&atanh(9), 2), false);

    let mut source = String::from("mod constants;\nuse crate::constants::Ratio;\n");
    for name in ["pi", "e", "ln2", "ln10", "golden", "root"] {
        source.push_str(&format!("use crate::constants::{name};\n"));
    }
    source.push_str("fn say(name: u32, r: Ratio) {\n    println!(\"{} {} {}\", name, r.num, r.den);\n}\nfn main() {\n    let mut k = 0usize;\n");
    // golden has no table: 80 ratios are all below the limit of i64.
    for (tag, call, count) in [
        (0, "pi", 33),
        (1, "e", 38),
        (2, "ln2", 45),
        (3, "ln10", 35),
        (4, "golden", 80),
    ] {
        source.push_str(&format!("    k = 0usize;\n    while k < {count}usize {{\n        say({tag}u32, {call}(k));\n        k += 1usize;\n    }}\n"));
    }
    let roots: [(u64, usize); 8] = [
        (2, 40),
        (3, 55),
        (5, 25),
        (7, 40),
        (13, 30),
        (61, 20),
        (999_999, 10),
        (1_000_000_000_001, 2),
    ];
    for (i, (n, count)) in roots.iter().enumerate() {
        source.push_str(&format!("    k = 0usize;\n    while k < {count}usize {{\n        say({}u32, root({n}i64, k));\n        k += 1usize;\n    }}\n", i + 5));
    }
    source.push_str("}\n");
    let output = anu_with_stdin(&["run", "-"], source.as_bytes());
    let text = String::from_utf8_lossy(&output.stdout);
    let mut all = vec![
        ("pi", 33),
        ("e", 38),
        ("ln2", 45),
        ("ln10", 35),
        ("golden", 80),
    ];
    all.extend(roots.iter().map(|&(_, count)| ("root", count)));
    for (tag, (name, count)) in all.into_iter().enumerate() {
        // p/q < value is p * 10^90 < value * q; the few units cut off are far below the gaps. The
        // golden ratio and the roots are told by whole numbers, with nothing cut at all.
        let below = |p: u64, q: u64| {
            let square = |v: u64, w: u64| big_times(&big_times(&[1], v), w);
            match name {
                "golden" => big_less(&square(p, p), &big_add(&square(p, q), &square(q, q), false)),
                "root" => big_less(&square(p, p), &big_times(&square(q, q), roots[tag - 5].0)),
                _ => {
                    let value = match name {
                        "pi" => &pi,
                        "e" => &e,
                        "ln2" => &ln2,
                        _ => &ln10,
                    };
                    big_less(&big_times(&one, p), &big_times(value, q))
                }
            }
        };
        let (mut p1, mut q1) = (1u64, 0u64);
        let mut seen = 0;
        for line in text.lines().filter(|l| l.starts_with(&format!("{tag} "))) {
            let mut part = line.split(' ').skip(1).map(|v| v.parse::<u64>().unwrap());
            let (p, q) = (part.next().unwrap(), part.next().unwrap());
            assert_eq!(below(p, q), seen % 2 == 0, "{name} {seen}: wrong side");
            if seen > 0 {
                // The term is the largest that keeps the side: one step more crosses the number.
                assert_eq!(
                    below(p + p1, q + q1),
                    seen % 2 != 0,
                    "{name} {seen}: term too small"
                );
                let step = (p as i128 * q1 as i128 - p1 as i128 * q as i128).abs();
                assert_eq!(step, 1, "{name} {seen}: not neighbours");
            }
            (p1, q1) = (p, q);
            seen += 1;
        }
        assert_eq!(seen, count, "{name}: {text}");
    }
}

fn big_multiply(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = vec![0u64];
    for (i, &x) in b.iter().enumerate() {
        let mut part = vec![0u64; i];
        part.extend(big_times(a, x));
        out = big_add(&out, &part, false);
    }
    out
}

// The irrational SI constants of lib/si.anu, each between low and low + 1 units of its power of ten.
// Everything is compared by multiplying out, at 90 places, so that nothing is divided on the way.
#[test]
fn irrational_si_constants_lie_between_their_bounds() {
    const H: u64 = 662_607_015;
    const C: u64 = 299_792_458;
    const K: u64 = 1_380_649;
    let mut one = vec![0u64; 10];
    one.push(1); // 10^90
    let zero = |a: &[u64]| a.iter().all(|&x| x == 0);
    let arctan = |x: u64| {
        let mut power = big_divide(&one, x);
        let mut sum = power.clone();
        let mut k = 1u64;
        while !zero(&power) {
            power = big_divide(&power, x * x);
            sum = big_add(&sum, &big_divide(&power, 2 * k + 1), k % 2 == 1);
            k += 1;
        }
        sum
    };
    let pi = big_add(
        &big_times(&arctan(5), 16),
        &big_times(&arctan(239), 4),
        true,
    );
    // The root of x = n (1 - e^-x), that is of (n - x) e^x = n, by halving. 10^90 is ten limbs.
    let wien = |n: u64| {
        let exp = |x: &[u64]| {
            let (mut sum, mut term, mut k) = (one.clone(), one.clone(), 1u64);
            while !zero(&term) {
                term = big_divide(&big_multiply(&term, x)[10..], k);
                sum = big_add(&sum, &term, false);
                k += 1;
            }
            sum
        };
        let whole = big_times(&one, n);
        let target = big_multiply(&whole, &one);
        let (mut low, mut high) = (big_times(&one, n - 1), whole.clone());
        for _ in 0..280 {
            let middle = big_divide(&big_add(&low, &high, false), 2);
            let value = big_multiply(&big_add(&whole, &middle, true), &exp(&middle));
            if big_less(&target, &value) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    };
    let (x5, x3) = (wien(5), wien(3));
    let product = |first: &[u64], factors: &[u64]| {
        factors
            .iter()
            .fold(first.to_vec(), |all, &f| big_times(&all, f))
    };
    let tens = |count: usize| vec![10u64; count];
    let pi5 = (0..4).fold(pi.clone(), |all, _| big_multiply(&all, &pi));
    let scale5 = (0..4).fold(one.clone(), |all, _| big_multiply(&all, &one));

    let source = "mod si;\nuse crate::si::Bounds;\nuse crate::si::reduced_planck;\nuse crate::si::stefan_boltzmann;\nuse crate::si::first_radiation;\nuse crate::si::wien_wavelength;\nuse crate::si::wien_frequency;\nfn say(b: Bounds) {\n    println!(\"{} {}\", b.low, b.ten);\n}\nfn main() {\n    say(reduced_planck());\n    say(stefan_boltzmann());\n    say(first_radiation());\n    say(wien_wavelength());\n    say(wien_frequency());\n}\n";
    let output = anu_with_stdin(&["run", "-"], source.as_bytes());
    let text = String::from_utf8_lossy(&output.stdout);
    let given: Vec<(u64, i32)> = text
        .lines()
        .map(|line| {
            let (low, ten) = line.split_once(' ').unwrap();
            (low.parse().unwrap(), ten.parse().unwrap())
        })
        .collect();
    assert_eq!(given.len(), 5, "{text}");
    // Whether v * 10^ten is below the constant, for each of the five.
    let below = |which: usize, v: u64, ten: i32| match which {
        0 => {
            assert_eq!(ten, -52);
            big_less(
                &product(&pi, &[v, 2]),
                &product(&one, &[&[H][..], &tens(10)].concat()),
            )
        }
        1 => {
            assert_eq!(ten, -26);
            let left = product(&scale5, &[v, 15, H, H, H, C, C]);
            let right = product(&pi5, &[&[2, K, K, K, K][..], &tens(36)].concat());
            big_less(&left, &right)
        }
        2 => {
            assert_eq!(ten, -34);
            big_less(
                &product(&one, &[&[v][..], &tens(8)].concat()),
                &product(&pi, &[2, H, C, C]),
            )
        }
        3 => {
            assert_eq!(ten, -21);
            big_less(
                &product(&x5, &[v, K]),
                &product(&one, &[&[H, C][..], &tens(8)].concat()),
            )
        }
        _ => {
            assert_eq!(ten, -8);
            big_less(
                &product(&one, &[v, H]),
                &product(&x3, &[&[K][..], &tens(21)].concat()),
            )
        }
    };
    for (which, &(low, ten)) in given.iter().enumerate() {
        assert!(below(which, low, ten), "{which}: low is not below");
        assert!(!below(which, low + 1, ten), "{which}: low + 1 is not above");
    }
}

// lib/measured.anu keeps pi as a name while it can, warns at the first loss and at the serious one,
// and never states a bound that the truth is outside of.
#[test]
fn measured_numbers_warn_when_they_lose_and_their_bounds_hold() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/losses.anu"))
        .output()
        .expect("run anu");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "(pi + 1) - pi = 1\n(2/3) pi * 3 = 2 pi\n\
         warning: the first loss of precision, the error is at most 10^-34\n\
         pi * pi = 9869604401089 e-12\n\
         warning: the error is serious, more than one part in 10^9 of the value\n\
         difference = 1/1000000, error at most 10^-11\n",
        "{output:?}"
    );
    // pi^2 and pi * e to thirty-two places, cut: the computed value must be within its bound.
    let source = b"mod measured;\nuse crate::measured::pi;\nuse crate::measured::e;\nuse crate::measured::mul;\nuse crate::measured::div;\nuse crate::measured::value;\nfn holds(a: &[Fraction; 4], truth: Fraction) {\n    let v = value(a);\n    let mut off = v - truth;\n    if off < 0 {\n        off = 0 - off;\n    }\n    let slack: Fraction = 1/10000000000000000000000000000000;\n    let most = a[3] + slack;\n    println!(\"{}\", off <= most);\n}\nfn main() {\n    let mut journal = [false, false];\n    let p = pi();\n    let n = e();\n    let square = mul(&p, &p, &mut journal);\n    holds(&square, 986960440108935861883449099987615/100000000000000000000000000000000);\n    let both = mul(&p, &n, &mut journal);\n    holds(&both, 853973422267356706546355086954657/100000000000000000000000000000000);\n    let ratio = div(&square, &p, &mut journal);\n    holds(&ratio, 314159265358979323846264338327950/100000000000000000000000000000000);\n}\n";
    let output = anu_with_stdin(&["run", "-"], source);
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        text.lines().filter(|l| *l == "true").count(),
        3,
        "{output:?}"
    );
}

// Real is part of the language: no module to name. It warns once at the first loss and once at the
// serious error, with the line and what to change; a program's own names of the same kind stay its own.
#[test]
fn real_numbers_warn_with_the_line_and_the_way_out() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/real.anu"))
        .output()
        .expect("run anu");
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "{output:?}");
    assert_eq!(lines[0], "(pi + 1) - pi = 1");
    assert_eq!(lines[1], "(2/3) pi * 3 = 2 pi");
    assert_eq!(lines[2], "pi + e = 1 pi + 1 e");
    assert!(
        lines[3].starts_with("warning, line 10: precision lost"),
        "{text}"
    );
    assert!(lines[3].contains("at most 10^-34") && lines[3].contains("To stay exact"));
    assert!(lines[4].contains("serious error") && lines[4].contains("Nearly equal values"));
    assert_eq!(lines[5], "difference = 1/1000000 (within 10^-11)");

    // pi * pi against thirty-two places of pi^2, and a call as the left side of an operator.
    let source = b"fn main() {\n    let square = real_pi() * real_pi();\n    let near = real_of(986960440108935861883449099987615/100000000000000000000000000000000);\n    println!(\"{}\", square - near);\n}\n";
    let output = anu_with_stdin(&["run", "-"], source);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("(within 10^-34)"), "{output:?}");

    let own = b"struct Real { x: u32 }\nfn real_of(x: u32) -> Real { return Real { x: x }; }\nfn main() {\n    let r = real_of(7u32);\n    println!(\"{}\", r.x);\n}\n";
    let output = anu_with_stdin(&["run", "-"], own);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "7\n", "{output:?}");
}

#[test]
fn modules_may_name_their_constants_alike() {
    let source = b"mod m {\n    const MOST: u32 = 3u32;\n    pub fn top() -> u32 {\n        return MOST;\n    }\n}\nconst MOST: u32 = 5u32;\nfn main() {\n    println!(\"{} {}\", m::top(), MOST);\n}\n";
    let output = anu_with_stdin(&["run", "-"], source);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "3 5\n",
        "{output:?}"
    );

    let twice = b"const A: u32 = 1u32;\nconst A: u32 = 2u32;\nfn main() {}\n";
    assert!(!anu_with_stdin(&["run", "-"], twice).status.success());
}

// A typed integer beside a rational is that number over 1, on either side and at the ends of its type.
#[test]
fn a_typed_integer_beside_a_rational_becomes_a_rational() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/integers_and_rationals.anu"))
        .output()
        .expect("run anu");
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "7381/2520",
            "-255/2 -18446744073709551615/2 36893488147419103231/2",
            "5/2 3/4 7/3",
            "true false true",
            "4 3",
        ],
        "{output:?}"
    );
}

// A comparison of Real values answers only what is known; otherwise the program stops and says why.
#[test]
fn real_values_compare_only_when_the_answer_is_known() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/real_compare.anu"))
        .output()
        .expect("run anu");
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        [
            "true false true",
            "false true",
            "the two measurements cannot be told apart"
        ],
        "{output:?}"
    );
}

#[test]
fn function_arguments_allow_testable_service_injection() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/service_injection.anu"))
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"configured=50 fallback=25\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn seeded_property_checks_are_repeatable() {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_anu"))
            .arg("run")
            .arg(root().join("examples/seeded_property_check.anu"))
            .output()
            .expect("run anu")
    };
    let first = run();
    let second = run();
    assert!(first.status.success(), "{first:?}");
    assert!(second.status.success(), "{second:?}");
    assert_eq!(first.stdout, b"seed=20261231 cases=100\n");
    assert_eq!(second.stdout, first.stdout);
    assert!(first.stderr.is_empty(), "{first:?}");
    assert!(second.stderr.is_empty(), "{second:?}");
}

#[test]
fn counterexample_shrinking_keeps_the_failure() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/counterexample_shrinking.anu"))
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"input=535 counterexample=1 halvings=9\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn reachability_guards_require_all_case_categories() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/reachability_guard.anu"))
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"cases=6 empty=seen exact=seen partial=seen\n"
    );
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn finite_state_model_check_explores_reachable_states() {
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(root().join("examples/finite_state_model_check.anu"))
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"reachable=8 invariant=ok\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

// A const is one number: the refusal says so, instead of leaving the reader to guess.
#[test]
fn a_const_that_computes_is_refused_with_what_it_takes() {
    let directory = std::env::temp_dir().join(format!("anu-const-hint-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("make directory");
    let path = directory.join("const.anu");
    std::fs::write(&path, "const A: i64 = 2i64 * 3i64;\nfn main() {}\n").expect("write source");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run anu");
    std::fs::remove_dir_all(&directory).expect("remove directory");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{output:?}");
    assert!(text.contains("a `const` takes one number"), "{text}");
}

#[test]
fn system_stderr_byte_writes_raw_bytes_and_returns_success() {
    let source = br#"fn main() {
    assert!(system::write_stderr_byte(b'A') == 0i32);
    assert!(system::write_stderr_byte(b'\n') == 0i32);
}
"#;
    let output = anu_with_stdin(&["run", "-"], source);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, b"A\n", "{output:?}");
}

#[test]
fn system_stderr_writes_raw_bytes_and_returns_success() {
    let source = br#"fn main() {
    let mut buf = [0u8; 262144];
    buf[0] = b'A';
    buf[1] = b'\x00';
    buf[2] = b'\n';
    assert!(system::write_stderr(&buf, 3usize) == 0i32);
    assert!(system::write_stderr(&buf, 0usize) == 0i32);
}
"#;
    let output = anu_with_stdin(&["run", "-"], source);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, b"A\0\n", "{output:?}");
}

#[test]
fn assertions_accept_optional_diagnostic_messages() {
    let passed = anu_with_stdin(
        &["run", "-"],
        br#"fn main() {
    assert!(1u32 == 1u32, "must not appear");
}
"#,
    );
    assert!(passed.status.success(), "{passed:?}");
    assert!(passed.stdout.is_empty(), "{passed:?}");
    assert!(passed.stderr.is_empty(), "{passed:?}");

    let failed = anu_with_stdin(
        &["run", "-"],
        br#"fn main() {









    assert!(1u32 == 2u32, "expected mismatch, line 41");
}
"#,
    );
    assert_eq!(failed.status.code(), Some(101), "{failed:?}");
    assert!(failed.stdout.is_empty(), "{failed:?}");
    assert_eq!(
        failed.stderr,
        b"panicked: expected mismatch, line 41, line 11\n"
    );

    let empty = anu_with_stdin(
        &["run", "-"],
        br#"fn main() {
    assert!(1u32 == 2u32, "");
}
"#,
    );
    assert_eq!(empty.status.code(), Some(101), "{empty:?}");
    assert_eq!(empty.stderr, b"panicked: assertion failed, line 2\n");

    let legacy = anu_with_stdin(
        &["run", "-"],
        b"fn main() {\n    assert!(1u32 == 2u32);\n}\n",
    );
    assert_eq!(legacy.status.code(), Some(101), "{legacy:?}");
    assert!(legacy.stdout.is_empty(), "{legacy:?}");
    assert!(
        legacy
            .stderr
            .starts_with(b"panicked: assertion failed, line 2\n"),
        "{legacy:?}"
    );
}

#[test]
fn system_stderr_rejects_length_past_buffer() {
    let source = br#"fn main() {
    let buf = [0u8; 262144];
    system::write_stderr(&buf, 262145usize);
}
"#;
    let output = anu_with_stdin(&["run", "-"], source);
    assert!(
        !output.status.success(),
        "oversized write should stop, got status {} and {} stderr bytes",
        output.status,
        output.stderr.len()
    );
}

#[test]
fn system_stdout_write_rejects_length_past_buffer() {
    let source = br#"fn main() {
    let buf = [0u8; 262144];
    system::write_stdout(&buf, 262145usize);
}
"#;
    let output = anu_with_stdin(&["run", "-"], source);
    assert!(
        !output.status.success(),
        "oversized write should stop, got status {} and {} stdout bytes",
        output.status,
        output.stdout.len()
    );
}
