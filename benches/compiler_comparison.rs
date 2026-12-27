use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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
];

#[derive(Clone)]
struct Workload {
    name: String,
    source: String,
    measure_runtime: bool,
    expected_stdout: Option<&'static str>,
}

struct Sources {
    anu: PathBuf,
    rustc: PathBuf,
    rattle: PathBuf,
}

enum CompilerKind {
    Anu(PathBuf),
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

    print_metadata(&compilers, options.samples);
    eprintln!(
        "benchmark report: medians and min/max ranges in milliseconds; every compiler output is validated"
    );
    let mut csv = String::from(
        "workload,compiler,samples,source_bytes,compile_min_ms,compile_median_ms,compile_max_ms,run_min_ms,run_median_ms,run_max_ms,executable_bytes\n",
    );

    for workload in workloads {
        let sources = write_sources(&workload, &directory)?;
        let mut measurements = Vec::with_capacity(compilers.len());
        let mut expected_stdout = workload
            .expected_stdout
            .map(|output| output.as_bytes().to_vec());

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
            if let Some(expected) = &expected_stdout {
                if expected != &run_output.stdout {
                    return Err(format!(
                        "{} output mismatch for {}: expected {:?}, got {:?}",
                        compiler.name,
                        workload.name,
                        String::from_utf8_lossy(expected),
                        String::from_utf8_lossy(&run_output.stdout)
                    )
                    .into());
                }
            } else {
                expected_stdout = Some(run_output.stdout);
            }
            measurements.push(Measurements {
                compile: Vec::with_capacity(options.samples),
                run: Vec::with_capacity(options.samples),
                executable_bytes,
            });
        }

        for sample in 0..options.samples {
            for (index, compiler) in compilers.iter().enumerate() {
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
                measurements[index].compile.push(elapsed);
            }
        }

        if workload.measure_runtime {
            for sample in 0..options.samples {
                for (index, compiler) in compilers.iter().enumerate() {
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
                    if Some(&output.stdout) != expected_stdout.as_ref() || !output.stderr.is_empty()
                    {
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

        for (compiler, measurement) in compilers.iter().zip(measurements) {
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
            eprintln!(
                "[PASS] {} / {}: compile {:.3} ms (min {:.3}, max {:.3}); runtime {}; executable {} bytes; stdout verified",
                workload.name,
                compiler.name,
                millis(compile_stats.1),
                millis(compile_stats.0),
                millis(compile_stats.2),
                run_report,
                measurement.executable_bytes
            );
            csv.push_str(&format!(
                "{},{},{},{},{:.3},{:.3},{:.3},{},{},{},{}\n",
                workload.name,
                compiler.name,
                options.samples,
                workload.source.len(),
                millis(compile_stats.0),
                millis(compile_stats.1),
                millis(compile_stats.2),
                optional_millis(run_stats.map(|stats| stats.0)),
                optional_millis(run_stats.map(|stats| stats.1)),
                optional_millis(run_stats.map(|stats| stats.2)),
                measurement.executable_bytes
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
            "--output" => {
                output = Some(PathBuf::from(
                    arguments.next().ok_or("--output requires a file path")?,
                ));
            }
            _ => return Err(format!("unknown argument: {argument}").into()),
        }
    }
    Ok(Options { samples, output })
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

    Ok(vec![
        Compiler {
            name: "anu",
            kind: CompilerKind::Anu(anu),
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
                expected_stdout: Some(expected_stdout),
            },
        )
        .collect::<Vec<_>>();

    let mut source = String::new();
    for index in 0..128 {
        source.push_str(&format!(
            "fn operation_{index}(value: u32) -> u32 {{ return value + {}; }}\n",
            index + 1
        ));
    }
    source.push_str("fn main() { let mut value: u32 = 0;\n");
    for index in 0..128 {
        source.push_str(&format!("    value = operation_{index}(value);\n"));
    }
    source.push_str("    println!(\"{}\", value);\n}\n");
    workloads.push(Workload {
        name: "many_functions".to_owned(),
        source,
        measure_runtime: false,
        expected_stdout: Some("8256\n"),
    });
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
        CompilerKind::Anu(path) => {
            let mut command = Command::new(path);
            command.arg("build").arg(&sources.anu).arg(executable);
            command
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

fn print_metadata(compilers: &[Compiler], samples: usize) {
    eprintln!(
        "host: {}-{}; samples: {samples}; runtime measurements include process startup",
        env::consts::OS,
        env::consts::ARCH
    );
    for compiler in compilers {
        match &compiler.kind {
            CompilerKind::Anu(path) => eprintln!("anu: {}", path.display()),
            CompilerKind::Rustc { path, optimization } => {
                if *optimization == 0 {
                    let version = Command::new(path)
                        .arg("--version")
                        .output()
                        .expect("run rustc --version");
                    ensure_success(&version, "rustc --version");
                    eprintln!(
                        "{}: {} ({})",
                        compiler.name,
                        path.display(),
                        String::from_utf8_lossy(&version.stdout).trim()
                    );
                } else {
                    eprintln!("{}: opt-level={optimization}", compiler.name);
                }
            }
            CompilerKind::Rattle { path, library } => {
                eprintln!("rattle: {}; library: {}", path.display(), library.display())
            }
        }
    }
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
