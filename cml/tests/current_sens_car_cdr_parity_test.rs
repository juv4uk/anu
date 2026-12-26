use cml::c_backend::CBackend;
use cml::sens_current_lowering::lower_current_sens_source;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const CASES: [(&str, &str, &str); 2] = [
    (
        "car",
        "(перше (сполучити (як-є head-value) (як-є tail-value)))",
        "symbol:head-value",
    ),
    (
        "cdr",
        "(решта (сполучити (як-є head-value) (як-є tail-value)))",
        "symbol:tail-value",
    ),
];

fn current_sens_compiler_export() -> &'static str {
    static EXPORT: OnceLock<String> = OnceLock::new();
    EXPORT
        .get_or_init(|| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let sens_root = root.join("external/sens");
            let manifest = sens_root.join("Cargo.toml");
            let target = unique_path(root.join("target"), "current-sens-car-cdr-export");
            fs::create_dir(&target).expect("create isolated SENS export target directory");

            let output = Command::new("cargo")
                .current_dir(&sens_root)
                .env("CARGO_TARGET_DIR", &target)
                .args([
                    "--locked",
                    "run",
                    "--quiet",
                    "--manifest-path",
                    manifest.to_str().expect("UTF-8 SENS manifest path"),
                    "-p",
                    "xtask",
                    "--",
                    "compiler-export",
                ])
                .output()
                .expect("run compiler-export from the pinned SENS checkout");

            let _ = fs::remove_dir_all(&target);
            assert!(
                output.status.success(),
                "current SENS compiler-export failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).expect("current SENS compiler export is UTF-8")
        })
        .as_str()
}

fn current_sens_interpreter_result(source: &str) -> String {
    let expressions = sens::parse_exact_domain_source(source)
        .expect("parse exact-domain source with current SENS");
    let mut session = sens::Session::default();
    let result = sens::eval_parsed_expressions(&expressions, &mut session)
        .expect("evaluate source with current SENS");
    match &result.value {
        sens::Value::Symbol(value) => format!("symbol:{value}"),
        other => panic!("expected a quoted symbol from the SENS oracle, got {other:?}"),
    }
}

fn run_native_c(source: &str, stem: &str) -> String {
    let folder = TemporaryDirectory::create(stem);
    let source_path = folder.path.join("program.c");
    let binary_path = folder.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    fs::write(&source_path, source).expect("write generated C program");

    let compile = gcc_command()
        .arg(&source_path)
        .arg("-o")
        .arg(&binary_path)
        .output()
        .expect("launch gcc for generated C program");
    assert!(
        compile.status.success(),
        "gcc failed: {}\n--- generated C ---\n{source}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let run = Command::new(&binary_path)
        .output()
        .expect("run generated native C program");
    assert!(
        run.status.success(),
        "native C program failed with {:?}: {}",
        run.status.code(),
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout)
        .expect("native C output is UTF-8")
        .trim()
        .to_string()
}

fn gcc_command() -> Command {
    let mut command = Command::new("gcc");
    if std::env::var("C_INCLUDE_PATH").is_err()
        && Path::new("/var/guix/profiles/shared/guix-profile/include").exists()
    {
        command.env(
            "C_INCLUDE_PATH",
            "/var/guix/profiles/shared/guix-profile/include",
        );
    }
    command
}

fn unique_path(parent: PathBuf, stem: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after UNIX epoch")
        .as_nanos();
    parent.join(format!("{stem}-{}-{nonce}", std::process::id()))
}

struct TemporaryDirectory {
    path: PathBuf,
}

impl TemporaryDirectory {
    fn create(stem: &str) -> Self {
        let path = unique_path(std::env::temp_dir(), stem);
        fs::create_dir(&path).expect("create isolated native-test directory");
        Self { path }
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn current_sens_car_and_cdr_match_native_cml_results() {
    let compiler_export = current_sens_compiler_export();

    for (selector, source, expected) in CASES {
        let sens_result = current_sens_interpreter_result(source);
        assert_eq!(sens_result, expected, "current SENS {selector} oracle");

        let lowered = lower_current_sens_source(source, compiler_export)
            .unwrap_or_else(|error| panic!("current SENS {selector} lowering failed: {error}"));
        let c_source = CBackend::new()
            .compile_program(&lowered.ir)
            .unwrap_or_else(|error| panic!("CML {selector} backend failed: {error}"));
        let typed_c_source = c_source.replace(
            "print_value(result); printf(\"\\n\");",
            "if (result->tag != TAG_SYM) return 70; printf(\"symbol:%s\\n\", result->u.sym);",
        );
        assert_ne!(
            typed_c_source, c_source,
            "generated C must expose its result for a type-checked parity assertion"
        );
        let native_result = run_native_c(&typed_c_source, selector);

        assert_eq!(
            native_result, sens_result,
            "native CML {selector} result must match current SENS"
        );
    }
}
