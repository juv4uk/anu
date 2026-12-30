use std::env;
use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

include!("../src/expand.rs");

const GENERATION_COUNT: usize = 7;

const FIXTURES: &[(&str, &str, &str, bool)] = &[
    (
        "integer_loop",
        include_str!("fixtures/integer_loop.anu"),
        "660\n",
        true,
    ),
    (
        "array_walk",
        include_str!("fixtures/array_walk.anu"),
        "809\n",
        true,
    ),
    (
        "function_calls",
        include_str!("fixtures/function_calls.anu"),
        "227\n",
        true,
    ),
    (
        "nested_loop",
        include_str!("fixtures/nested_loop.anu"),
        "160000\n",
        true,
    ),
    (
        "struct_array_walk",
        include_str!("fixtures/struct_array_walk.anu"),
        "858\n",
        true,
    ),
    (
        "rational_arithmetic",
        include_str!("../tests/self-hosting/rational.anu"),
        "3/10 1/2\n18446744073709551616\n",
        true,
    ),
    ("many_functions_64", "", "2080\n", false),
];

struct Workload {
    name: String,
    source: String,
    expected_stdout: String,
    measure_runtime: bool,
}

struct Generation {
    number: usize,
    path: PathBuf,
    compiler_bytes: u64,
    bootstrap_samples: Vec<Duration>,
    identical_to_previous: Option<bool>,
}

struct Measurement {
    compile: Vec<Duration>,
    run: Vec<Duration>,
    program_bytes: u64,
}

struct Options {
    samples: usize,
    warmups: usize,
    output: Option<PathBuf>,
}

struct CsvRecord<'a> {
    cpu: &'a str,
    record_type: &'a str,
    generation: usize,
    predecessor: &'a str,
    workload: &'a str,
    samples: usize,
    warmups: usize,
    source_bytes: u64,
    compile: Option<(f64, f64, f64)>,
    run: Option<(f64, f64, f64)>,
    compiler_bytes: u64,
    program_bytes: u64,
    compile_speedup: Option<f64>,
    runtime_speedup: Option<f64>,
    size_ratio: Option<f64>,
    identical: Option<bool>,
}

struct TemporaryDirectory(PathBuf);

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn main() {
    if !cfg!(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )) {
        eprintln!("self-hosted generation benchmark requires Linux or Windows x86-64");
        std::process::exit(2);
    }
    if let Err(error) = run() {
        eprintln!("self-hosted generation benchmark failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_options()?;
    let directory = temporary_directory()?;
    fs::create_dir_all(&directory)?;
    let _temporary_directory = TemporaryDirectory(directory.clone());
    let (bootstrap, bootstrap_args) = bootstrap_compiler();
    let compiler_source = compiler_source()?;
    let workloads = workloads();
    let generations = build_generations(
        &bootstrap,
        &bootstrap_args,
        &compiler_source,
        &directory,
        &options,
    )?;
    let cpu = host_cpu();

    eprintln!(
        "host: {}-{}; CPU: {}; samples: {}; warmups: {}; runtime includes process startup and captured output",
        env::consts::OS,
        env::consts::ARCH,
        cpu,
        options.samples,
        options.warmups
    );
    eprintln!(
        "benchmark: {GENERATION_COUNT} self-hosted generations; {} workloads; compiler outputs and program results are validated",
        workloads.len()
    );

    let mut csv = String::from(
        "record_type,host_os,host_arch,host_cpu,generation,predecessor,workload,samples,warmups,source_bytes,compile_min_ms,compile_median_ms,compile_max_ms,run_min_ms,run_median_ms,run_max_ms,compiler_bytes,program_bytes,compile_speedup_vs_generation1,runtime_speedup_vs_generation1,program_size_ratio_vs_generation1,byte_identical_to_previous\n",
    );
    for generation in &generations {
        let stats = summarize(&generation.bootstrap_samples).expect("bootstrap samples exist");
        let predecessor = if generation.number == 1 {
            "bootstrap".to_owned()
        } else {
            format!("generation-{}", generation.number - 1)
        };
        let identity = generation
            .identical_to_previous
            .map(|value| value.to_string())
            .unwrap_or_else(|| "baseline".to_owned());
        eprintln!(
            "[BOOTSTRAP] {} from {}: {:.3} ms (min {:.3}, max {:.3}); compiler {} bytes; identical to previous: {}",
            generation_name(generation.number),
            predecessor,
            millis(stats.1),
            millis(stats.0),
            millis(stats.2),
            generation.compiler_bytes,
            identity
        );
        write_csv_record(
            &mut csv,
            CsvRecord {
                cpu: &cpu,
                record_type: "bootstrap",
                generation: generation.number,
                predecessor: &predecessor,
                workload: "compiler_source",
                samples: options.samples,
                warmups: options.warmups,
                source_bytes: compiler_source.len() as u64,
                compile: Some(stats),
                run: None,
                compiler_bytes: generation.compiler_bytes,
                program_bytes: generation.compiler_bytes,
                compile_speedup: None,
                runtime_speedup: None,
                size_ratio: None,
                identical: generation.identical_to_previous,
            },
        );
    }

    let mut results = Vec::with_capacity(workloads.len());
    for (workload_index, workload) in workloads.iter().enumerate() {
        let source = workload_source(workload);
        let mut workload_results = (0..generations.len())
            .map(|_| Measurement {
                compile: Vec::with_capacity(options.samples),
                run: Vec::with_capacity(options.samples),
                program_bytes: 0,
            })
            .collect::<Vec<_>>();
        for warmup in 0..options.warmups {
            for offset in 0..generations.len() {
                let index = (workload_index + warmup + offset) % generations.len();
                let generation = &generations[index];
                let executable = directory.join(format!(
                    "warmup-{workload_index}-{}-{warmup}{}",
                    generation.number,
                    executable_extension()
                ));
                let (_, bytes) = compile_program(&generation.path, &source, &executable)?;
                workload_results[index].program_bytes = bytes;
                let output = execute(&executable)?;
                validate_program(&output, workload, generation.number)?;
            }
        }
        for sample in 0..options.samples {
            for offset in 0..generations.len() {
                let index = (workload_index + sample + offset) % generations.len();
                let generation = &generations[index];
                let executable = directory.join(format!(
                    "sample-{workload_index}-{}-{sample}{}",
                    generation.number,
                    executable_extension()
                ));
                let (compile_time, bytes) =
                    compile_program(&generation.path, &source, &executable)?;
                workload_results[index].program_bytes = bytes;
                if workload.measure_runtime || sample == 0 {
                    let start = Instant::now();
                    let output = execute(&executable)?;
                    let elapsed = start.elapsed();
                    validate_program(&output, workload, generation.number)?;
                    if workload.measure_runtime {
                        workload_results[index].run.push(elapsed);
                    }
                }
                workload_results[index].compile.push(compile_time);
            }
        }
        results.push(workload_results);
    }

    for (workload, workload_results) in workloads.iter().zip(results) {
        let source_bytes = workload_source(workload).len() as u64;
        let baseline = &workload_results[0];
        let baseline_compile = summarize(&baseline.compile)
            .expect("compile samples exist")
            .1;
        let baseline_run = summarize(&baseline.run).map(|stats| stats.1);
        let baseline_program_bytes = baseline.program_bytes;
        for (generation, measurement) in generations.iter().zip(workload_results) {
            let compile = summarize(&measurement.compile).expect("compile samples exist");
            let run = summarize(&measurement.run);
            let compile_speedup = ratio(baseline_compile, compile.1);
            let runtime_speedup = baseline_run
                .zip(run.map(|stats| stats.1))
                .map(|(baseline, measured)| ratio(baseline, measured));
            let size_ratio = ratio(
                baseline_program_bytes as f64,
                measurement.program_bytes as f64,
            );
            let run_report = run
                .map(|stats| {
                    format!(
                        "{:.3} ms (min {:.3}, max {:.3})",
                        millis(stats.1),
                        millis(stats.0),
                        millis(stats.2)
                    )
                })
                .unwrap_or_else(|| "validation only".to_owned());
            eprintln!(
                "[PASS] {} / {}: compile {:.3} ms (min {:.3}, max {:.3}); runtime {}; compiler {} bytes; program {} bytes; speedup vs generation 1: compile {:.2}x, runtime {}; output verified",
                workload.name,
                generation_name(generation.number),
                millis(compile.1),
                millis(compile.0),
                millis(compile.2),
                run_report,
                generation.compiler_bytes,
                measurement.program_bytes,
                compile_speedup,
                runtime_speedup
                    .map(|value| format!("{value:.2}x"))
                    .unwrap_or_else(|| "n/a".to_owned())
            );
            write_csv_record(
                &mut csv,
                CsvRecord {
                    cpu: &cpu,
                    record_type: "workload",
                    generation: generation.number,
                    predecessor: "",
                    workload: &workload.name,
                    samples: options.samples,
                    warmups: options.warmups,
                    source_bytes,
                    compile: Some(compile),
                    run,
                    compiler_bytes: generation.compiler_bytes,
                    program_bytes: measurement.program_bytes,
                    compile_speedup: Some(compile_speedup),
                    runtime_speedup,
                    size_ratio: Some(size_ratio),
                    identical: generation.identical_to_previous,
                },
            );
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
    eprintln!("benchmark complete: {GENERATION_COUNT} generations; CSV is on stdout");
    Ok(())
}

fn build_generations(
    bootstrap: &Path,
    bootstrap_args: &[&str],
    source: &[u8],
    directory: &Path,
    options: &Options,
) -> Result<Vec<Generation>, Box<dyn std::error::Error>> {
    let mut generations = Vec::with_capacity(GENERATION_COUNT);
    let mut previous_path = bootstrap.to_owned();
    let mut previous_bytes: Option<Vec<u8>> = None;
    for number in 1..=GENERATION_COUNT {
        let args = if number == 1 { bootstrap_args } else { &[] };
        let (_, canonical_bytes) = compile_bytes(&previous_path, args, source)?;
        verify_executable(&canonical_bytes)?;
        let identical_to_previous = previous_bytes
            .as_ref()
            .map(|previous| previous == &canonical_bytes);
        if number > 1 && identical_to_previous != Some(true) {
            return Err(
                format!("generation {number} differs from generation {}", number - 1).into(),
            );
        }

        let mut bootstrap_samples = Vec::with_capacity(options.samples);
        for _ in 0..options.warmups {
            let (_, output) = compile_bytes(&previous_path, args, source)?;
            if output != canonical_bytes {
                return Err(format!("generation {number} changed during bootstrap warmup").into());
            }
        }
        for _ in 0..options.samples {
            let (elapsed, output) = compile_bytes(&previous_path, args, source)?;
            if output != canonical_bytes {
                return Err(format!("generation {number} changed during bootstrap samples").into());
            }
            bootstrap_samples.push(elapsed);
        }

        let path = directory.join(format!("generation-{number}{}", executable_extension()));
        write_executable(&path, &canonical_bytes)?;
        generations.push(Generation {
            number,
            path: path.clone(),
            compiler_bytes: canonical_bytes.len() as u64,
            bootstrap_samples,
            identical_to_previous,
        });
        previous_path = path;
        previous_bytes = Some(canonical_bytes);
    }
    Ok(generations)
}

fn compile_program(
    compiler: &Path,
    source: &[u8],
    executable: &Path,
) -> Result<(Duration, u64), Box<dyn std::error::Error>> {
    let (elapsed, bytes) = compile_bytes(compiler, &[], source)?;
    verify_executable(&bytes)?;
    write_executable(executable, &bytes)?;
    Ok((elapsed, bytes.len() as u64))
}

fn compile_bytes(
    compiler: &Path,
    args: &[&str],
    source: &[u8],
) -> Result<(Duration, Vec<u8>), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let mut child = Command::new(compiler)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(source)?;
    let output = child.wait_with_output()?;
    let elapsed = start.elapsed();
    ensure_success(&output, &format!("compiler {}", compiler.display()))?;
    if !output.stderr.is_empty() {
        return Err(format!(
            "compiler {} wrote stderr: {}",
            compiler.display(),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok((elapsed, output.stdout))
}

fn compiler_source() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut source = expanded_compiler(&root)?.0;
    if cfg!(target_os = "windows") {
        let target = "const TARGET_PE: u32 = 0;";
        if source.matches(target).count() != 1 {
            return Err("compiler source does not contain exactly one PE target selector".into());
        }
        source = source.replacen(target, "const TARGET_PE: u32 = 1;", 1);
    }
    source.push_str("\nmod __anu_default_fraction {\n");
    source.push_str(include_str!("../lib/fraction.anu"));
    source.push_str("\n}\nuse crate::__anu_default_fraction::Fraction;\n");
    Ok(source.into_bytes())
}

#[cfg(target_os = "windows")]
fn bootstrap_compiler() -> (PathBuf, Vec<&'static str>) {
    let path = env::var_os("ANU_BENCH_COMPILER")
        .map(PathBuf::from)
        .unwrap_or_else(default_anu_compiler);
    (path, vec!["--compile-stdin"])
}

#[cfg(target_os = "linux")]
fn bootstrap_compiler() -> (PathBuf, Vec<&'static str>) {
    (PathBuf::from(env!("ANU_BENCH_SEED_COMPILER")), Vec::new())
}

#[cfg(target_os = "windows")]
fn default_anu_compiler() -> PathBuf {
    let target_directory = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
    target_directory
        .join("release")
        .join(format!("anu{}", executable_extension()))
}

fn workloads() -> Vec<Workload> {
    let mut workloads = FIXTURES
        .iter()
        .map(
            |(name, source, expected_stdout, measure_runtime)| Workload {
                name: (*name).to_owned(),
                source: (*source).to_owned(),
                expected_stdout: (*expected_stdout).to_owned(),
                measure_runtime: *measure_runtime,
            },
        )
        .collect::<Vec<_>>();
    let mut source = String::new();
    for index in 0..64usize {
        source.push_str(&format!(
            "fn operation_{index}(value: u32) -> u32 {{ return value + {}; }}\n",
            index + 1
        ));
    }
    source.push_str("fn main() { let mut value: u32 = 0;\n");
    for index in 0..64usize {
        source.push_str(&format!("    value = operation_{index}(value);\n"));
    }
    source.push_str("    println!(\"{}\", value);\n}\n");
    workloads
        .last_mut()
        .expect("generated workload exists")
        .source = source;
    workloads
}

fn workload_source(workload: &Workload) -> Vec<u8> {
    if workload.name == "rational_arithmetic" {
        format!(
            "{}\nmod __anu_default_fraction {{\n{}\n}}\nuse crate::__anu_default_fraction::Fraction;\n",
            workload.source,
            include_str!("../lib/fraction.anu")
        )
        .into_bytes()
    } else {
        workload.source.as_bytes().to_vec()
    }
}

fn validate_program(
    output: &Output,
    workload: &Workload,
    generation: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    ensure_success(
        output,
        &format!("{} on {}", workload.name, generation_name(generation)),
    )?;
    if !output.stderr.is_empty() || output.stdout != workload.expected_stdout.as_bytes() {
        return Err(format!(
            "{} output mismatch on {}: expected stdout {:?} and empty stderr, got stdout {:?}, stderr {:?}",
            workload.name,
            generation_name(generation),
            workload.expected_stdout,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

fn ensure_success(output: &Output, description: &str) -> Result<(), Box<dyn std::error::Error>> {
    if !output.status.success() {
        return Err(format!(
            "{description} failed with {}\nstdout: {}\nstderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

fn execute(executable: &Path) -> Result<Output, Box<dyn std::error::Error>> {
    Ok(Command::new(executable).output()?)
}

fn verify_executable(bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let valid = if cfg!(target_os = "windows") {
        bytes.starts_with(b"MZ")
    } else {
        bytes.starts_with(b"\x7fELF")
    };
    if !valid {
        return Err("compiler emitted output with an unexpected executable format".into());
    }
    Ok(())
}

fn write_executable(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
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
                    .ok_or("--samples requires an integer")?
                    .parse()?;
                if !(1..=100).contains(&samples) {
                    return Err("--samples must be between 1 and 100".into());
                }
            }
            "--warmups" => {
                warmups = arguments
                    .next()
                    .ok_or("--warmups requires an integer")?
                    .parse()?;
                if warmups > 20 {
                    return Err("--warmups must be between 0 and 20".into());
                }
            }
            "--output" => {
                output = Some(PathBuf::from(
                    arguments.next().ok_or("--output requires a path")?,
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

fn write_csv_record(csv: &mut String, record: CsvRecord<'_>) {
    let mut row = vec![
        record.record_type.to_owned(),
        env::consts::OS.to_owned(),
        env::consts::ARCH.to_owned(),
        csv_escape(record.cpu),
        record.generation.to_string(),
        record.predecessor.to_owned(),
        record.workload.to_owned(),
        record.samples.to_string(),
        record.warmups.to_string(),
        record.source_bytes.to_string(),
    ];
    row.extend(time_columns(record.compile));
    row.extend(time_columns(record.run));
    row.extend([
        record.compiler_bytes.to_string(),
        record.program_bytes.to_string(),
        optional_ratio(record.compile_speedup),
        optional_ratio(record.runtime_speedup),
        optional_ratio(record.size_ratio),
        record
            .identical
            .map(|value| value.to_string())
            .unwrap_or_default(),
    ]);
    let _ = writeln!(csv, "{}", row.join(","));
}

fn time_columns(stats: Option<(f64, f64, f64)>) -> [String; 3] {
    stats.map_or_else(
        || [String::new(), String::new(), String::new()],
        |stats| {
            [
                format!("{:.3}", millis(stats.0)),
                format!("{:.3}", millis(stats.1)),
                format!("{:.3}", millis(stats.2)),
            ]
        },
    )
}

fn csv_escape(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn optional_ratio(value: Option<f64>) -> String {
    value.map(|ratio| format!("{ratio:.3}")).unwrap_or_default()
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

fn ratio(baseline: f64, measured: f64) -> f64 {
    if measured == 0.0 {
        0.0
    } else {
        baseline / measured
    }
}

fn millis(nanoseconds: f64) -> f64 {
    nanoseconds / 1_000_000.0
}

fn generation_name(number: usize) -> String {
    format!("generation-{number}")
}

fn executable_extension() -> &'static str {
    if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    }
}

fn temporary_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let ticks = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    Ok(env::temp_dir().join(format!(
        "anu-generation-bench-{}-{ticks}",
        std::process::id()
    )))
}

#[cfg(target_os = "windows")]
fn host_cpu() -> String {
    env::var("ANU_BENCH_CPU_NAME")
        .or_else(|_| env::var("PROCESSOR_IDENTIFIER"))
        .unwrap_or_else(|_| "unknown CPU".to_owned())
}

#[cfg(target_os = "linux")]
fn host_cpu() -> String {
    env::var("ANU_BENCH_CPU_NAME").unwrap_or_else(|_| {
        fs::read_to_string("/proc/cpuinfo")
            .unwrap_or_default()
            .lines()
            .find_map(|line| line.strip_prefix("model name\t: "))
            .unwrap_or("unknown CPU")
            .to_owned()
    })
}
