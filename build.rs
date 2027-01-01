//! Prepare the Anu compiler and system module for Cargo.
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

include!("src/expand.rs");

fn main() {
    let (source, modules) = expanded_compiler(Path::new(".")).expect("language/compiler.anu");
    for name in &modules {
        println!("cargo:rerun-if-changed=language/{name}.anu");
    }
    let source = if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
    {
        source.replace("const TARGET_PE: u32 = 0;", "const TARGET_PE: u32 = 1;")
    } else {
        source
    };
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
    // The file is included inside a module, so `crate::` is not where it looks: a module of its
    // own is `self` at the top and `super` from a sibling.
    let mut rust = String::new();
    let mut inside = false;
    for line in source.lines() {
        inside = (inside || line.starts_with("mod ")) && line != "}";
        let near = if inside { "use super::" } else { "use self::" };
        match line.strip_prefix("use crate::") {
            Some(rest) => rust.push_str(&format!("{near}{rest}\n")),
            None => rust.push_str(&format!("{line}\n")),
        }
    }
    let generated = format!("{rust}\npub mod cli {{\n{cli}\n{cli_system}\n}}\n{system_rust}");
    println!(
        "cargo:rustc-env=ANU_COMPILER_CACHE_ID={}",
        compiler_cache_identity(&generated)
    );
    fs::write(out, generated).expect("compiler.rs");

    println!("cargo:rerun-if-changed=tests/self-hosting");
    println!("cargo:rustc-check-cfg=cfg(anu_native_selfhosted)");
    println!("cargo:rerun-if-env-changed=ANU_SKIP_NATIVE_SELFHOST");
    let skip_native_selfhost = match env::var("ANU_SKIP_NATIVE_SELFHOST") {
        Ok(value) => {
            assert_eq!(value, "1", "ANU_SKIP_NATIVE_SELFHOST must be exactly 1");
            true
        }
        Err(env::VarError::NotPresent) => false,
        Err(error) => panic!("read ANU_SKIP_NATIVE_SELFHOST: {error}"),
    };
    if is_native_linux_x86_64() && !skip_native_selfhost {
        let self_hosted = build_self_hosted_compiler(&source, &out_dir);
        println!(
            "cargo:rustc-env=ANU_SELF_HOSTED_COMPILER={}",
            self_hosted.display()
        );
        println!("cargo:rustc-env=ANU_SELF_HOSTED_GENERATION=7");
        println!("cargo:rustc-cfg=anu_native_selfhosted");
    } else if is_native_linux_x86_64() {
        println!(
            "cargo:warning=building Rust-hosted CLI only for an explicit compiler-seed refresh"
        );
    }

    // Compiler tables use the stack; the default Windows stack is too small.
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }

    println!("cargo:rerun-if-changed=language/compiler.anu");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=rust-toolchain.toml");
    println!("cargo:rerun-if-changed=src/expand.rs");
    println!("cargo:rerun-if-changed=src/main.rs");
    println!("cargo:rerun-if-changed=lib/fraction.anu");
    println!("cargo:rerun-if-changed=lib/real.anu");
    println!("cargo:rerun-if-changed=language/cli.anu");
    println!("cargo:rerun-if-changed=language/cli-system.anu");
    println!("cargo:rerun-if-changed=language/system.anu");
    println!("cargo:rerun-if-changed=tests/core/03-control.anu");
    println!("cargo:rerun-if-changed=tests/self-hosting/rational.anu");
    println!("cargo:rerun-if-changed=generated/anu-seed-linux-x86_64");
    for name in ["RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
}

fn is_native_linux_x86_64() -> bool {
    env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
        && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
        && env::var("HOST").ok() == env::var("TARGET").ok()
}

fn add_cache_identity_part(hash: &mut u64, bytes: &[u8]) {
    for byte in (bytes.len() as u64)
        .to_le_bytes()
        .into_iter()
        .chain(bytes.iter().copied())
    {
        *hash ^= byte as u64;
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

fn compiler_cache_identity(generated: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    add_cache_identity_part(&mut hash, generated.as_bytes());
    for path in [
        "build.rs",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "src/main.rs",
        "src/expand.rs",
        "lib/fraction.anu",
        "lib/real.anu",
    ] {
        add_cache_identity_part(
            &mut hash,
            &fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}")),
        );
    }
    for name in [
        "TARGET",
        "HOST",
        "PROFILE",
        "CARGO_PKG_VERSION",
        "CARGO_ENCODED_RUSTFLAGS",
        "ANU_SKIP_NATIVE_SELFHOST",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
    ] {
        add_cache_identity_part(&mut hash, env::var(name).unwrap_or_default().as_bytes());
    }
    let mut cargo_configuration = env::vars()
        .filter(|(name, _)| {
            name.starts_with("CARGO_CFG_")
                || name.starts_with("CARGO_FEATURE_")
                || name.starts_with("CARGO_PROFILE_")
        })
        .collect::<Vec<_>>();
    cargo_configuration.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    for (name, value) in cargo_configuration {
        add_cache_identity_part(&mut hash, name.as_bytes());
        add_cache_identity_part(&mut hash, value.as_bytes());
    }
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let rustc_output = Command::new(rustc)
        .arg("--version")
        .arg("--verbose")
        .output()
        .unwrap_or_else(|error| panic!("run rustc --version --verbose: {error}"));
    assert!(
        rustc_output.status.success(),
        "rustc --version --verbose failed: {}",
        String::from_utf8_lossy(&rustc_output.stderr)
    );
    add_cache_identity_part(&mut hash, &rustc_output.stdout);
    if let Ok(seed) = fs::read("generated/anu-seed-linux-x86_64") {
        add_cache_identity_part(&mut hash, &seed);
    }
    format!("{hash:016x}")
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
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE4_COMPILER={}",
        generation_four_path.display()
    );
    let generation_five = compile_generation(&generation_four_path, source.as_bytes(), "stage 4");
    assert_eq!(
        generation_four, generation_five,
        "Anu self-hosting failed: stage 4 and stage 5 outputs differ"
    );
    let generation_five_path = out_dir.join("anu-generation-five");
    write_executable(&generation_five_path, &generation_five);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE5_COMPILER={}",
        generation_five_path.display()
    );
    let generation_six = compile_generation(&generation_five_path, source.as_bytes(), "stage 5");
    assert_eq!(
        generation_five, generation_six,
        "Anu self-hosting failed: stage 5 and stage 6 outputs differ"
    );
    let generation_six_path = out_dir.join("anu-generation-six");
    write_executable(&generation_six_path, &generation_six);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE6_COMPILER={}",
        generation_six_path.display()
    );

    let generation_seven = compile_generation(&generation_six_path, source.as_bytes(), "stage 6");
    assert_eq!(
        generation_six, generation_seven,
        "Anu self-hosting failed: stage 6 and stage 7 outputs differ"
    );
    let generation_seven_path = out_dir.join("anu-generation-seven");
    write_executable(&generation_seven_path, &generation_seven);
    println!(
        "cargo:rustc-env=ANU_BENCH_STAGE7_COMPILER={}",
        generation_seven_path.display()
    );

    let self_hosted = out_dir.join("anu-self-hosted");
    write_executable(&self_hosted, &generation_seven);
    let smoke_source = fs::read("tests/core/03-control.anu").expect("tests/core/03-control.anu");
    let smoke_program =
        compile_generation(&self_hosted, &smoke_source, "generation 7 smoke program");
    let smoke_executable = out_dir.join("anu-self-hosted-smoke");
    write_executable(&smoke_executable, &smoke_program);
    let smoke_output = Command::new(&smoke_executable)
        .output()
        .expect("run generation 7 smoke program");
    assert!(
        smoke_output.status.success(),
        "Anu self-hosting failed: generation 7 smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&smoke_output.stderr)
    );
    assert!(
        smoke_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 7 smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&smoke_output.stderr)
    );
    assert_eq!(
        smoke_output.stdout, b"120 5\n",
        "Anu self-hosting failed: generation 7 smoke program returned unexpected output"
    );
    fs::remove_file(smoke_executable).expect("remove self-hosted smoke executable");

    let rational_source = fs::read_to_string("tests/self-hosting/rational.anu")
        .expect("read self-hosting rational smoke fixture");
    let rational_source = with_default_fraction(&rational_source, &fraction);
    let rational_program = compile_generation(
        &self_hosted,
        rational_source.as_bytes(),
        "generation 7 rational smoke program",
    );
    let rational_executable = out_dir.join("anu-self-hosted-rational-smoke");
    write_executable(&rational_executable, &rational_program);
    let rational_output = Command::new(&rational_executable)
        .output()
        .expect("run generation 7 rational smoke program");
    assert!(
        rational_output.status.success(),
        "Anu self-hosting failed: generation 7 rational smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&rational_output.stderr)
    );
    assert!(
        rational_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 7 rational smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&rational_output.stderr)
    );
    assert_eq!(
        rational_output.stdout, b"3/10 1/2\n18446744073709551616\n",
        "Anu self-hosting failed: generation 7 rational smoke program returned unexpected output"
    );
    fs::remove_file(rational_executable).expect("remove self-hosted rational smoke executable");
    let avx_fixture = format!("tests/self-hosting/avx2-fill.{}", "anu");
    let avx_source = fs::read(avx_fixture).expect("read AVX2 fill smoke fixture");
    let avx_program =
        compile_generation(&self_hosted, &avx_source, "generation 7 AVX2 smoke program");
    let avx_executable = out_dir.join("anu-self-hosted-avx2-smoke");
    write_executable(&avx_executable, &avx_program);
    let avx_output = Command::new(&avx_executable)
        .output()
        .expect("run generation 7 AVX2 smoke program");
    assert!(
        avx_output.status.success(),
        "Anu self-hosting failed: generation 7 AVX2 smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&avx_output.stderr)
    );
    assert!(
        avx_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 7 AVX2 smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&avx_output.stderr)
    );
    assert_eq!(
        avx_output.stdout, b"12345 12345 12345 12345 12345\n",
        "Anu self-hosting failed: generation 7 AVX2 smoke program returned unexpected output"
    );
    fs::remove_file(avx_executable).expect("remove self-hosted AVX2 smoke executable");

    let copy_source = fs::read("tests/self-hosting/avx2-array-copy.anu")
        .expect("read AVX2 array-copy smoke fixture");
    let copy_program = compile_generation(
        &self_hosted,
        &copy_source,
        "generation 7 AVX2 array-copy smoke program",
    );
    let copy_executable = out_dir.join("anu-self-hosted-avx2-array-copy-smoke");
    write_executable(&copy_executable, &copy_program);
    let copy_output = Command::new(&copy_executable)
        .output()
        .expect("run generation 7 AVX2 array-copy smoke program");
    assert!(
        copy_output.status.success(),
        "Anu self-hosting failed: generation 7 AVX2 array-copy smoke program exited unsuccessfully:\n{}",
        String::from_utf8_lossy(&copy_output.stderr)
    );
    assert!(
        copy_output.stderr.is_empty(),
        "Anu self-hosting failed: generation 7 AVX2 array-copy smoke program wrote to stderr:\n{}",
        String::from_utf8_lossy(&copy_output.stderr)
    );
    assert_eq!(
        copy_output.stdout, b"209865\n",
        "Anu self-hosting failed: generation 7 AVX2 array-copy smoke program returned unexpected output"
    );
    fs::remove_file(copy_executable).expect("remove self-hosted AVX2 array-copy executable");
    self_hosted
}

fn with_default_fraction(source: &str, fraction: &str) -> String {
    format!(
        "{source}\nmod __anu_default_fraction {{\n{fraction}\n}}\nuse crate::__anu_default_fraction::Fraction;\n"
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
        "Anu compiler at {stage} failed (status: {}, stdout: {} bytes, stdout prefix: {:?}):\n{}",
        output.status,
        output.stdout.len(),
        &output.stdout[..output.stdout.len().min(16)],
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.starts_with(b"\x7fELF"),
        "Anu compiler at {stage} did not emit a Linux ELF executable (status: {}, stdout: {} bytes, stdout prefix: {:?}, stderr: {})",
        output.status,
        output.stdout.len(),
        &output.stdout[..output.stdout.len().min(256)],
        String::from_utf8_lossy(&output.stderr)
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
