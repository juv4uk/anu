//! Prepare the Anu compiler and system module for Cargo.
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn main() {
    let source = fs::read_to_string("language/compiler.anu").expect("language/compiler.anu");
    let cli = fs::read_to_string("language/cli.anu").expect("language/cli.anu");
    let cli_system =
        fs::read_to_string("language/cli-system.anu").expect("language/cli-system.anu");
    let system = fs::read_to_string("language/system.anu").expect("language/system.anu");
    let cli_system = cli_system.replace("    #![dialect(Rust)]", "");
    let system_rust = system.replace("    #![dialect(Rust)]", "").replace(
        "    pub fn write_stdout_byte(byte: u8) {",
        "    #[allow(dead_code)]\n    pub fn write_stdout_byte(byte: u8) {",
    );
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out = out_dir.join("compiler.rs");
    let generated = format!("{source}\npub mod cli {{\n{cli}\n{cli_system}\n}}\n{system_rust}");
    fs::write(out, generated).expect("compiler.rs");

    println!("cargo:rustc-check-cfg=cfg(anu_native_selfhosted)");
    if is_native_linux_x86_64() {
        let self_hosted = build_self_hosted_compiler(&source, &out_dir);
        println!(
            "cargo:rustc-env=ANU_SELF_HOSTED_COMPILER={}",
            self_hosted.display()
        );
        println!("cargo:rustc-env=ANU_SELF_HOSTED_GENERATION=4");
        println!("cargo:rustc-cfg=anu_native_selfhosted");
    }

    // Compiler tables use the stack; the default Windows stack is too small.
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }

    println!("cargo:rerun-if-changed=language/compiler.anu");
    println!("cargo:rerun-if-changed=lib/fraction.anu");
    println!("cargo:rerun-if-changed=language/cli.anu");
    println!("cargo:rerun-if-changed=language/cli-system.anu");
    println!("cargo:rerun-if-changed=language/system.anu");
    println!("cargo:rerun-if-changed=tests/core/03-control.anu");
    println!("cargo:rerun-if-changed=tests/self-hosting/rational.anu");
    println!("cargo:rerun-if-changed=generated/anu-seed-linux-x86_64");
}

fn is_native_linux_x86_64() -> bool {
    env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
        && env::var("HOST").ok() == env::var("TARGET").ok()
}

fn build_self_hosted_compiler(source: &str, out_dir: &Path) -> PathBuf {
    let fraction = fs::read_to_string("lib/fraction.anu").expect("lib/fraction.anu");
    let source = with_default_fraction(source, &fraction);
    let seed_source = Path::new("generated/anu-seed-linux-x86_64");
    let seed_bytes = fs::read(seed_source).expect("generated/anu-seed-linux-x86_64");
    assert!(
        seed_bytes.starts_with(b"\x7fELF"),
        "Anu compiler seed is not a Linux ELF executable"
    );

    let seed = out_dir.join("anu-seed");
    write_executable(&seed, &seed_bytes);
    println!("cargo:rustc-env=ANU_BENCH_SEED_COMPILER={}", seed.display());

    let generation_one = compile_generation(&seed, source.as_bytes(), "seed");
    if seed_bytes != generation_one {
        let first_difference = seed_bytes
            .iter()
            .zip(&generation_one)
            .position(|(seed, output)| seed != output)
            .unwrap_or(seed_bytes.len().min(generation_one.len()));
        panic!(
            "Anu self-hosting failed: checked-in seed and stage 1 differ (seed: {} bytes, stage 1: {} bytes, first difference: byte {first_difference})",
            seed_bytes.len(),
            generation_one.len()
        );
    }
    let generation_one_path = out_dir.join("anu-generation-one");
    write_executable(&generation_one_path, &generation_one);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE1_COMPILER={}",
        generation_one_path.display()
    );

    let generation_two = compile_generation(&generation_one_path, source.as_bytes(), "stage 1");
    assert_eq!(
        generation_one, generation_two,
        "Anu self-hosting failed: stage 1 and stage 2 outputs differ"
    );

    let generation_two_path = out_dir.join("anu-generation-two");
    write_executable(&generation_two_path, &generation_two);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE2_COMPILER={}",
        generation_two_path.display()
    );
    let generation_three = compile_generation(&generation_two_path, source.as_bytes(), "stage 2");
    assert_eq!(
        generation_two, generation_three,
        "Anu self-hosting failed: stage 2 and stage 3 outputs differ"
    );

    let generation_three_path = out_dir.join("anu-generation-three");
    write_executable(&generation_three_path, &generation_three);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE3_COMPILER={}",
        generation_three_path.display()
    );

    let generation_four = compile_generation(&generation_three_path, source.as_bytes(), "stage 3");
    assert_eq!(
        generation_three, generation_four,
        "Anu self-hosting failed: stage 3 and stage 4 outputs differ"
    );

    let generation_four_path = out_dir.join("anu-generation-four");
    write_executable(&generation_four_path, &generation_four);
    let generation_five = compile_generation(&generation_four_path, source.as_bytes(), "stage 5");
    assert_eq!(
        generation_four, generation_five,
        "Anu self-hosting failed: stage 4 and stage 5 outputs differ"
    );

    let self_hosted = out_dir.join("anu-self-hosted");
    write_executable(&self_hosted, &generation_four);
    let smoke_source = fs::read("tests/core/03-control.anu").expect("tests/core/03-control.anu");
    let smoke_program =
        compile_generation(&self_hosted, &smoke_source, "generation 4 smoke program");
    let smoke_executable = out_dir.join("anu-self-hosted-smoke");
    write_executable(&smoke_executable, &smoke_program);
    let smoke_output = Command::new(&smoke_executable)
        .output()
        .expect("run generation 4 smoke program");
    assert!(
        smoke_output.status.success(),
        "Anu self-hosting failed: generation 4 smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&smoke_output.stderr)
    );
    assert!(
        smoke_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 4 smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&smoke_output.stderr)
    );
    assert_eq!(
        smoke_output.stdout, b"120 5\n",
        "Anu self-hosting failed: generation 4 smoke program returned unexpected output"
    );
    fs::remove_file(smoke_executable).expect("remove self-hosted smoke executable");

    let rational_source = fs::read_to_string("tests/self-hosting/rational.anu")
        .expect("read self-hosting rational smoke fixture");
    let rational_source = with_default_fraction(&rational_source, &fraction);
    let rational_program = compile_generation(
        &self_hosted,
        rational_source.as_bytes(),
        "generation 4 rational smoke program",
    );
    let rational_executable = out_dir.join("anu-self-hosted-rational-smoke");
    write_executable(&rational_executable, &rational_program);
    let rational_output = Command::new(&rational_executable)
        .output()
        .expect("run generation 4 rational smoke program");
    assert!(
        rational_output.status.success(),
        "Anu self-hosting failed: generation 4 rational smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&rational_output.stderr)
    );
    assert!(
        rational_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 4 rational smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&rational_output.stderr)
    );
    assert_eq!(
        rational_output.stdout, b"3/10 1/2\n18446744073709551616\n",
        "Anu self-hosting failed: generation 4 rational smoke program returned unexpected output"
    );
    fs::remove_file(rational_executable).expect("remove self-hosted rational smoke executable");
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE4_COMPILER={}",
        self_hosted.display()
    );
    self_hosted
}

fn with_default_fraction(source: &str, fraction: &str) -> String {
    format!(
        "{source}\nmod __anu_default_fraction {{\n{fraction}\n}}\nuse __anu_default_fraction::Fraction;\n"
    )
}

fn compile_generation(compiler: &Path, source: &[u8], stage: &str) -> Vec<u8> {
    let mut child = Command::new(compiler)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("start Anu compiler at {stage}: {error}"));
    child
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(source)
        .unwrap_or_else(|error| panic!("send compiler source to {stage}: {error}"));
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("wait for Anu compiler at {stage}: {error}"));
    assert!(
        output.status.success(),
        "Anu compiler at {stage} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.starts_with(b"\x7fELF"),
        "Anu compiler at {stage} did not emit a Linux ELF executable"
    );
    output.stdout
}

fn write_executable(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|error| panic!("make {} executable: {error}", path.display()));
    }
}
