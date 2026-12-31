use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FIXTURES: &[(&str, &str, bool, &str)] = &[
    (
        "integer_loop",
        include_str!("fixtures/integer_loop.anu"),
        true,
        "660\n",
    ),
    (
        "power_of_two_remainder",
        include_str!("fixtures/power_of_two_remainder.anu"),
        true,
        "32\n",
    ),
    (
        "runtime_remainder",
        include_str!("fixtures/runtime_remainder.anu"),
        true,
        "32\n",
    ),
    (
        "power_of_two_multiply",
        include_str!("fixtures/power_of_two_multiply.anu"),
        true,
        "7936\n",
    ),
    (
        "runtime_multiply",
        include_str!("fixtures/runtime_multiply.anu"),
        true,
        "7936\n",
    ),
    (
        "wide_power_of_two_remainder",
        include_str!("fixtures/wide_power_of_two_remainder.anu"),
        true,
        "32\n",
    ),
    (
        "wide_runtime_remainder",
        include_str!("fixtures/wide_runtime_remainder.anu"),
        true,
        "32\n",
    ),
    (
        "array_walk",
        include_str!("fixtures/array_walk.anu"),
        true,
        "809\n",
    ),
    (
        "function_calls",
        include_str!("fixtures/function_calls.anu"),
        true,
        "227\n",
    ),
    (
        "nested_loop",
        include_str!("fixtures/nested_loop.anu"),
        true,
        "160000\n",
    ),
    (
        "queens_11",
        include_str!("fixtures/queens_11.anu"),
        true,
        "2680\n",
    ),
    (
        "collatz_to_2000000",
        include_str!("fixtures/collatz_to_2000000.anu"),
        true,
        "1723519 556\n",
    ),
    (
        "sieve_200000_100",
        include_str!("fixtures/sieve_200000_100.anu"),
        true,
        "1798400\n",
    ),
    (
        "integer_square_root_d24",
        include_str!("../experiments/exhaustive-checking/integer-square-root-d24.anu"),
        true,
        "16777216\n",
    ),
    (
        "struct_array_walk",
        include_str!("fixtures/struct_array_walk.anu"),
        true,
        "858\n",
    ),
];

#[derive(Clone)]
struct Workload {
    name: String,
    source: String,
    measure_runtime: bool,
    expected_stdout: String,
}

struct Sources {
    anu: PathBuf,
    rustc: PathBuf,
    rattle: PathBuf,
}

enum CompilerKind {
    AnuCli(PathBuf),
    AnuCompiler(PathBuf),
    Rustc { path: PathBuf, optimization: u8 },
    Rattle { path: PathBuf, library: PathBuf },
}

struct Compiler {
    name: &'static str,
    kind: CompilerKind,
}

struct Measurements {
    compile: Vec<Duration>,
    run: Vec<Duration>,
    executable_bytes: u64,
}

struct Options {
    samples: usize,
    warmups: usize,
    output: Option<PathBuf>,
}

struct TemporaryDirectory(PathBuf);

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn main() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        eprintln!("compiler comparison benchmarks require Linux x86-64");
        std::process::exit(2);
    }

    if let Err(error) = run_benchmarks() {
        eprintln!("compiler benchmark failed: {error}");
        std::process::exit(1);
    }
}

fn run_benchmarks() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_options()?;
    let compilers = compilers()?;
    let workloads = workloads();
    let workload_count = workloads.len();
    let directory = temporary_directory();
    let _temporary_directory = TemporaryDirectory(directory.clone());
    fs::create_dir_all(&directory)?;

    print_metadata(&compilers, options.samples, options.warmups);
    eprintln!(
        "benchmark report: medians and min/max ranges in milliseconds; compiler order rotates; all compiler outputs are validated"
    );
    let mut csv = String::from(
        "workload,compiler,samples,warmups,source_bytes,compile_min_ms,compile_median_ms,compile_max_ms,run_min_ms,run_median_ms,run_max_ms,executable_bytes,compile_speedup_vs_rustc_o0,compile_speedup_vs_rustc_o3,compile_speedup_vs_rattle,runtime_speedup_vs_rustc_o0,runtime_speedup_vs_rustc_o3,runtime_speedup_vs_rattle,binary_size_ratio_vs_rustc_o3,binary_size_ratio_vs_rattle\n",
    );

    for workload in workloads {
        let sources = write_sources(&workload, &directory)?;
        let mut measurements = Vec::with_capacity(compilers.len());
        let expected_stdout = workload.expected_stdout.as_bytes().to_vec();
        let source_bytes = fs::metadata(&sources.anu)?.len();

        for compiler in &compilers {
            let executable =
                directory.join(format!("{}-{}-validation", workload.name, compiler.name));
            let output = compile(compiler, &sources, &executable, &workload.name);
            report_diagnostics(compiler.name, &output);
            ensure_success(
                &output,
                &format!("{} compile for {}", compiler.name, workload.name),
            );
            let executable_bytes = fs::metadata(&executable)?.len();
            let run_output = execute(&executable, compiler.name, &workload.name);
            ensure_success(
                &run_output,
                &format!("{} program {}", compiler.name, workload.name),
            );
            if !run_output.stderr.is_empty() {
                return Err(format!(
                    "{} program {} wrote stderr: {}",
                    compiler.name,
                    workload.name,
                    String::from_utf8_lossy(&run_output.stderr)
                )
                .into());
            }
            if expected_stdout != run_output.stdout {
                return Err(format!(
                    "{} output mismatch for {}: expected {:?}, got {:?}",
                    compiler.name,
                    workload.name,
                    String::from_utf8_lossy(&expected_stdout),
                    String::from_utf8_lossy(&run_output.stdout)
                )
                .into());
            }
            measurements.push(Measurements {
                compile: Vec::with_capacity(options.samples),
                run: Vec::with_capacity(options.samples),
                executable_bytes,
            });
        }

        for warmup in 0..options.warmups {
            for offset in 0..compilers.len() {
                let index = (warmup + offset) % compilers.len();
                let compiler = &compilers[index];
                let executable = directory.join(format!(
                    "{}-{}-compile-warmup-{warmup}",
                    workload.name, compiler.name
                ));
                let output = compile(compiler, &sources, &executable, &workload.name);
                ensure_success(
                    &output,
                    &format!("{} compile warmup for {}", compiler.name, workload.name),
                );
                let executable_bytes = fs::metadata(&executable)?.len();
                if executable_bytes == 0 {
                    return Err(format!("{} emitted an empty executable", compiler.name).into());
                }
                let run_output = execute(&executable, compiler.name, &workload.name);
                ensure_success(
                    &run_output,
                    &format!("{} compile-warmup program {}", compiler.name, workload.name),
                );
                if run_output.stdout != expected_stdout || !run_output.stderr.is_empty() {
                    return Err(format!(
                        "{} output mismatch after compile warmup for {}",
                        compiler.name, workload.name
                    )
                    .into());
                }
            }
        }

        for sample in 0..options.samples {
            for offset in 0..compilers.len() {
                let index = (sample + offset) % compilers.len();
                let compiler = &compilers[index];
                let executable =
                    directory.join(format!("{}-{}-{sample}", workload.name, compiler.name));
                let start = Instant::now();
                let output = compile(compiler, &sources, &executable, &workload.name);
                let elapsed = start.elapsed();
                ensure_success(
                    &output,
                    &format!(
                        "{} compile for {} sample {sample}",
                        compiler.name, workload.name
                    ),
                );
                let executable_bytes = fs::metadata(&executable)?.len();
                if executable_bytes == 0 {
                    return Err(format!("{} emitted an empty executable", compiler.name).into());
                }
                let run_output = execute(&executable, compiler.name, &workload.name);
                ensure_success(
                    &run_output,
                    &format!("{} compile-sample program {}", compiler.name, workload.name),
                );
                if run_output.stdout != expected_stdout || !run_output.stderr.is_empty() {
                    return Err(format!(
                        "{} output mismatch after compile sample {sample} for {}",
                        compiler.name, workload.name
                    )
                    .into());
                }
                measurements[index].compile.push(elapsed);
                measurements[index].executable_bytes = executable_bytes;
            }
        }

        if workload.measure_runtime {
            for warmup in 0..options.warmups {
                for offset in 0..compilers.len() {
                    let index = (warmup + offset) % compilers.len();
                    let compiler = &compilers[index];
                    let executable =
                        directory.join(format!("{}-{}-validation", workload.name, compiler.name));
                    let output = execute(&executable, compiler.name, &workload.name);
                    ensure_success(
                        &output,
                        &format!("{} runtime warmup for {}", compiler.name, workload.name),
                    );
                    if output.stdout != expected_stdout || !output.stderr.is_empty() {
                        return Err(format!(
                            "{} output mismatch during runtime warmup for {}",
                            compiler.name, workload.name
                        )
                        .into());
                    }
                }
            }
            for sample in 0..options.samples {
                for offset in 0..compilers.len() {
                    let index = (sample + offset) % compilers.len();
                    let compiler = &compilers[index];
                    let executable =
                        directory.join(format!("{}-{}-validation", workload.name, compiler.name));
                    let start = Instant::now();
                    let output = execute(&executable, compiler.name, &workload.name);
                    let elapsed = start.elapsed();
                    ensure_success(
                        &output,
                        &format!(
                            "{} program {} sample {sample}",
                            compiler.name, workload.name
                        ),
                    );
                    if output.stdout != expected_stdout || !output.stderr.is_empty() {
                        return Err(format!(
                            "{} output changed during runtime samples for {}",
                            compiler.name, workload.name
                        )
                        .into());
                    }
                    measurements[index].run.push(elapsed);
                }
            }
        }

        let compile_medians = measurements
            .iter()
            .map(|measurement| {
                summarize(&measurement.compile)
                    .expect("compile samples exist")
                    .1
            })
            .collect::<Vec<_>>();
        let run_medians = measurements
            .iter()
            .map(|measurement| summarize(&measurement.run).map(|stats| stats.1))
            .collect::<Vec<_>>();
        let executable_sizes = measurements
            .iter()
            .map(|measurement| measurement.executable_bytes)
            .collect::<Vec<_>>();
        let rustc_o0 = compiler_index(&compilers, "rustc-o0");
        let rustc_o3 = compiler_index(&compilers, "rustc-o3");
        let rattle = compiler_index(&compilers, "rattle");

        for (index, (compiler, measurement)) in compilers.iter().zip(measurements).enumerate() {
            let compile_stats = summarize(&measurement.compile).expect("compile samples exist");
            let run_stats = summarize(&measurement.run);
            let run_report = run_stats
                .map(|stats| {
                    format!(
                        "{:.3} ms (min {:.3}, max {:.3})",
                        millis(stats.1),
                        millis(stats.0),
                        millis(stats.2)
                    )
                })
                .unwrap_or_else(|| "not measured".to_owned());
            let compile_speedups = [rustc_o0, rustc_o3, rattle]
                .map(|baseline| speedup(compile_medians[baseline], compile_medians[index]));
            let runtime_speedups = [rustc_o0, rustc_o3, rattle]
                .map(|baseline| optional_speedup(run_medians[baseline], run_medians[index]));
            let size_ratios = [rustc_o3, rattle].map(|baseline| {
                speedup(
                    executable_sizes[baseline] as f64,
                    executable_sizes[index] as f64,
                )
            });
            let compile_speedup_report = compile_speedups
                .map(|ratio| format!("{ratio:.2}x"))
                .join("/");
            let runtime_speedup_report = runtime_speedups
                .map(|ratio| {
                    ratio
                        .map(|ratio| format!("{ratio:.2}x"))
                        .unwrap_or_else(|| "n/a".to_owned())
                })
                .join("/");
            let size_ratio_report = size_ratios.map(|ratio| format!("{ratio:.2}x")).join("/");
            eprintln!(
                "[PASS] {} / {}: compile {:.3} ms (min {:.3}, max {:.3}); runtime {}; executable {} bytes; compile speedup vs rustc-O0/O3/Rattle {}; runtime speedup vs rustc-O0/O3/Rattle {}; size ratio vs rustc-O3/Rattle {}; stdout verified",
                workload.name,
                compiler.name,
                millis(compile_stats.1),
                millis(compile_stats.0),
                millis(compile_stats.2),
                run_report,
                measurement.executable_bytes,
                compile_speedup_report,
                runtime_speedup_report,
                size_ratio_report
            );
            csv.push_str(&format!(
                "{},{},{},{},{},{:.3},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                workload.name,
                compiler.name,
                options.samples,
                options.warmups,
                source_bytes,
                millis(compile_stats.0),
                millis(compile_stats.1),
                millis(compile_stats.2),
                optional_millis(run_stats.map(|stats| stats.0)),
                optional_millis(run_stats.map(|stats| stats.1)),
                optional_millis(run_stats.map(|stats| stats.2)),
                measurement.executable_bytes,
                optional_ratio(Some(compile_speedups[0])),
                optional_ratio(Some(compile_speedups[1])),
                optional_ratio(Some(compile_speedups[2])),
                optional_ratio(runtime_speedups[0]),
                optional_ratio(runtime_speedups[1]),
                optional_ratio(runtime_speedups[2]),
                optional_ratio(Some(size_ratios[0])),
                optional_ratio(Some(size_ratios[1]))
            ));
        }
    }

    print!("{csv}");
    if let Some(path) = options.output {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, csv)?;
        eprintln!("CSV written to {}", path.display());
    }
    eprintln!(
        "benchmark complete: {workload_count} workloads x {} compiler configurations; CSV is on stdout",
        compilers.len()
    );
    Ok(())
}

fn parse_options() -> Result<Options, Box<dyn std::error::Error>> {
    let mut samples = 5usize;
    let mut warmups = 1usize;
    let mut output = None;
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--bench" => {}
            "--samples" => {
                samples = arguments
                    .next()
                    .ok_or("--samples requires a positive integer")?
                    .parse()?;
                if !(1..=100).contains(&samples) {
                    return Err("--samples must be between 1 and 100".into());
                }
            }
            "--warmups" => {
                warmups = arguments
                    .next()
                    .ok_or("--warmups requires a non-negative integer")?
                    .parse()?;
                if warmups > 20 {
                    return Err("--warmups must be between 0 and 20".into());
                }
            }
            "--output" => {
                output = Some(PathBuf::from(
                    arguments.next().ok_or("--output requires a file path")?,
                ));
            }
            _ => return Err(format!("unknown argument: {argument}").into()),
        }
    }
    Ok(Options {
        samples,
        warmups,
        output,
    })
}

fn compilers() -> Result<Vec<Compiler>, Box<dyn std::error::Error>> {
    let anu = env::var_os("ANU_BENCH_COMPILER")
        .map(PathBuf::from)
        .unwrap_or_else(default_anu_compiler);
    let rustc = env::var_os("RUSTC")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("rustc"));
    let rattle = PathBuf::from(env::var("RATTLE_COMPILER")?);
    let library = PathBuf::from(env::var("RATTLE_LIBRARY")?);
    let seed = build_compiler_path(
        "ANU_BENCH_SEED_COMPILER",
        option_env!("ANU_BENCH_SEED_COMPILER"),
    )?;
    let stage1 = build_compiler_path(
        "ANU_BENCH_STAGE1_COMPILER",
        option_env!("ANU_BENCH_STAGE1_COMPILER"),
    )?;
    let stage2 = build_compiler_path(
        "ANU_BENCH_STAGE2_COMPILER",
        option_env!("ANU_BENCH_STAGE2_COMPILER"),
    )?;
    let stage3 = build_compiler_path(
        "ANU_BENCH_STAGE3_COMPILER",
        option_env!("ANU_BENCH_STAGE3_COMPILER"),
    )?;
    let stage4 = build_compiler_path(
        "ANU_BENCH_STAGE4_COMPILER",
        option_env!("ANU_BENCH_STAGE4_COMPILER"),
    )?;
    let stage5 = build_compiler_path(
        "ANU_BENCH_STAGE5_COMPILER",
        option_env!("ANU_BENCH_STAGE5_COMPILER"),
    )?;
    let stage6 = build_compiler_path(
        "ANU_BENCH_STAGE6_COMPILER",
        option_env!("ANU_BENCH_STAGE6_COMPILER"),
    )?;
    let stage7 = build_compiler_path(
        "ANU_BENCH_STAGE7_COMPILER",
        option_env!("ANU_BENCH_STAGE7_COMPILER"),
    )?;

    Ok(vec![
        Compiler {
            name: "anu-cli",
            kind: CompilerKind::AnuCli(anu),
        },
        Compiler {
            name: "anu-seed",
            kind: CompilerKind::AnuCompiler(seed),
        },
        Compiler {
            name: "anu-stage1",
            kind: CompilerKind::AnuCompiler(stage1),
        },
        Compiler {
            name: "anu-stage2",
            kind: CompilerKind::AnuCompiler(stage2),
        },
        Compiler {
            name: "anu-stage3",
            kind: CompilerKind::AnuCompiler(stage3),
        },
        Compiler {
            name: "anu-stage4",
            kind: CompilerKind::AnuCompiler(stage4),
        },
        Compiler {
            name: "anu-stage5",
            kind: CompilerKind::AnuCompiler(stage5),
        },
        Compiler {
            name: "anu-stage6",
            kind: CompilerKind::AnuCompiler(stage6),
        },
        Compiler {
            name: "anu-stage7",
            kind: CompilerKind::AnuCompiler(stage7),
        },
        Compiler {
            name: "rustc-o0",
            kind: CompilerKind::Rustc {
                path: rustc.clone(),
                optimization: 0,
            },
        },
        Compiler {
            name: "rustc-o3",
            kind: CompilerKind::Rustc {
                path: rustc,
                optimization: 3,
            },
        },
        Compiler {
            name: "rattle",
            kind: CompilerKind::Rattle {
                path: rattle,
                library,
            },
        },
    ])
}

fn build_compiler_path(
    name: &str,
    value: Option<&str>,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    value.map(PathBuf::from).ok_or_else(|| {
        format!("{name} is unavailable; build the native Linux x86-64 target").into()
    })
}

fn default_anu_compiler() -> PathBuf {
    let target_directory = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
    target_directory.join("release").join("anu")
}

fn workloads() -> Vec<Workload> {
    let mut workloads = FIXTURES
        .iter()
        .map(
            |(name, source, measure_runtime, expected_stdout)| Workload {
                name: (*name).to_owned(),
                source: (*source).to_owned(),
                measure_runtime: *measure_runtime,
                expected_stdout: (*expected_stdout).to_owned(),
            },
        )
        .collect::<Vec<_>>();

    for function_count in [32usize, 64, 128] {
        let mut source = String::new();
        for index in 0..function_count {
            source.push_str(&format!(
                "fn operation_{index}(value: u32) -> u32 {{ return value + {}; }}\n",
                index + 1
            ));
        }
        source.push_str("fn main() { let mut value: u32 = 0;\n");
        for index in 0..function_count {
            source.push_str(&format!("    value = operation_{index}(value);\n"));
        }
        source.push_str("    println!(\"{}\", value);\n}\n");
        workloads.push(Workload {
            name: format!("many_functions_{function_count}"),
            source,
            measure_runtime: false,
            expected_stdout: format!("{}\n", function_count * (function_count + 1) / 2),
        });
    }
    workloads
}

fn temporary_directory() -> PathBuf {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos();
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("compiler-bench-{}-{ticks}", std::process::id()))
}

fn write_sources(
    workload: &Workload,
    directory: &Path,
) -> Result<Sources, Box<dyn std::error::Error>> {
    let anu = directory.join(format!("{}.anu", workload.name));
    let rustc = directory.join(format!("{}.rs", workload.name));
    let rattle = directory.join(format!("{}.rt", workload.name));
    fs::write(&anu, &workload.source)?;
    fs::write(&rustc, &workload.source)?;
    fs::write(&rattle, format!("#![dialect(Rust)]\n{}", workload.source))?;
    Ok(Sources { anu, rustc, rattle })
}

fn compile(compiler: &Compiler, sources: &Sources, executable: &Path, name: &str) -> Output {
    let mut command = match &compiler.kind {
        CompilerKind::AnuCli(path) => {
            let mut command = Command::new(path);
            command.arg("build").arg(&sources.anu).arg(executable);
            command
        }
        CompilerKind::AnuCompiler(path) => {
            return compile_self_hosted(path, sources, executable, compiler.name, name);
        }
        CompilerKind::Rustc { path, optimization } => {
            let mut command = Command::new(path);
            command
                .arg("--edition=2021")
                .arg("--crate-name")
                .arg(name)
                .arg("-C")
                .arg(format!("opt-level={optimization}"))
                .arg(&sources.rustc)
                .arg("-o")
                .arg(executable);
            command
        }
        CompilerKind::Rattle { path, library } => {
            let mut command = Command::new(path);
            command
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
                .arg(format!("{name}={},core,std", sources.rattle.display()));
            command
        }
    };
    command.output().unwrap_or_else(|error| {
        panic!("cannot start {} for {name}: {error}", compiler.name);
    })
}

fn compile_self_hosted(
    compiler: &Path,
    sources: &Sources,
    executable: &Path,
    compiler_name: &str,
    workload_name: &str,
) -> Output {
    let mut child = Command::new(compiler)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| {
            panic!("cannot start {compiler_name} for {workload_name}: {error}")
        });
    let source = fs::read(&sources.anu).expect("read Anu benchmark source");
    child
        .stdin
        .take()
        .expect("self-hosted compiler stdin is piped")
        .write_all(&source)
        .expect("send source to self-hosted compiler");
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("cannot wait for {compiler_name}: {error}"));
    if output.status.success() {
        assert!(
            output.stdout.starts_with(b"\x7fELF"),
            "{compiler_name} emitted a non-ELF output for {workload_name}"
        );
        write_executable(executable, &output.stdout)
            .unwrap_or_else(|error| panic!("cannot write {}: {error}", executable.display()));
    }
    output
}

fn write_executable(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::write(path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn execute(executable: &Path, compiler: &str, name: &str) -> Output {
    Command::new(executable).output().unwrap_or_else(|error| {
        panic!("cannot start {compiler} program {name}: {error}");
    })
}

fn ensure_success(output: &Output, description: &str) {
    assert!(
        output.status.success(),
        "{description} failed with {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn report_diagnostics(compiler: &str, output: &Output) {
    if !output.stderr.is_empty() {
        eprintln!(
            "[{compiler} compile diagnostics]\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn print_metadata(compilers: &[Compiler], samples: usize, warmups: usize) {
    eprintln!(
        "host: {}-{}; samples: {samples}; warmups: {warmups}; runtime includes process startup",
        env::consts::OS,
        env::consts::ARCH
    );
    for compiler in compilers {
        match &compiler.kind {
            CompilerKind::AnuCli(path) | CompilerKind::AnuCompiler(path) => {
                eprintln!("{}: {}", compiler.name, path.display())
            }
            CompilerKind::Rustc { path, optimization } => {
                let version = Command::new(path)
                    .arg("--version")
                    .output()
                    .expect("run rustc --version");
                ensure_success(&version, "rustc --version");
                eprintln!(
                    "{}: {} (opt-level={optimization}; {})",
                    compiler.name,
                    path.display(),
                    String::from_utf8_lossy(&version.stdout).trim()
                );
            }
            CompilerKind::Rattle { path, library } => {
                eprintln!("rattle: {}; library: {}", path.display(), library.display())
            }
        }
    }
}

fn compiler_index(compilers: &[Compiler], name: &str) -> usize {
    compilers
        .iter()
        .position(|compiler| compiler.name == name)
        .unwrap_or_else(|| panic!("missing baseline compiler {name}"))
}

fn speedup(baseline: f64, measured: f64) -> f64 {
    if measured == 0.0 {
        0.0
    } else {
        baseline / measured
    }
}

fn optional_speedup(baseline: Option<f64>, measured: Option<f64>) -> Option<f64> {
    baseline
        .zip(measured)
        .map(|(baseline, measured)| speedup(baseline, measured))
}

fn optional_ratio(value: Option<f64>) -> String {
    value.map(|ratio| format!("{ratio:.2}")).unwrap_or_default()
}

fn summarize(samples: &[Duration]) -> Option<(f64, f64, f64)> {
    if samples.is_empty() {
        return None;
    }
    let mut nanos = samples.iter().map(Duration::as_nanos).collect::<Vec<_>>();
    nanos.sort_unstable();
    let middle = nanos.len() / 2;
    let median = if nanos.len() % 2 == 0 {
        (nanos[middle - 1] + nanos[middle]) as f64 / 2.0
    } else {
        nanos[middle] as f64
    };
    Some((nanos[0] as f64, median, nanos[nanos.len() - 1] as f64))
}

fn millis(nanoseconds: f64) -> f64 {
    nanoseconds / 1_000_000.0
}

fn optional_millis(value: Option<f64>) -> String {
    value
        .map(|nanoseconds| format!("{:.3}", millis(nanoseconds)))
        .unwrap_or_default()
}
