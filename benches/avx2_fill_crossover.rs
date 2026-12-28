use std::env;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::io::Write;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::process::Stdio;

const ARRAY_LENGTHS: &[usize] = &[
    8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096,
    6144, 8192, 12288, 16384,
];
const ELEMENT_WRITES_PER_SAMPLE: usize = 2_000_000;
const MIN_FILLS_PER_SAMPLE: usize = 512;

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

struct Measurements {
    length: usize,
    fills: usize,
    scalar_ns: Vec<f64>,
    avx2_ns: Vec<f64>,
}

struct CpuPin {
    logical_cpu: usize,
}

fn main() {
    if !cfg!(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )) {
        eprintln!("AVX2 fill crossover benchmark requires Linux or Windows x86-64");
        std::process::exit(2);
    }
    if let Err(error) = run() {
        eprintln!("AVX2 fill crossover benchmark failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_options()?;
    let cpu_pin = pin_to_one_cpu()?;
    if !std::is_x86_feature_detected!("avx2") {
        return Err("this CPU or virtual CPU does not expose AVX2".into());
    }
    let (cpu, hypervisor, kernel, allowed_cpus) = host_details();
    eprintln!(
        "host: {cpu}; AVX2: yes; hypervisor: {hypervisor}; OS: {kernel}; CPU availability: {allowed_cpus}; pinned process to logical CPU {}",
        cpu_pin.logical_cpu
    );
    eprintln!(
        "samples: {}; warmups: {}; each sample runs at least {ELEMENT_WRITES_PER_SAMPLE} element writes (or {MIN_FILLS_PER_SAMPLE} fills); runtime includes process start and is normalized per fill",
        options.samples, options.warmups
    );
    #[cfg(target_os = "linux")]
    if allowed_cpus.contains(',') || allowed_cpus.contains('-') {
        eprintln!("note: pin this process to one allowed CPU for lower scheduling noise");
    }

    let compiler = compiler_path()?;
    let directory = temporary_directory()?;
    let _temporary_directory = TemporaryDirectory(directory.clone());
    fs::create_dir_all(&directory)?;
    let mut measurements = Vec::with_capacity(ARRAY_LENGTHS.len());

    for &length in ARRAY_LENGTHS {
        let fills = (ELEMENT_WRITES_PER_SAMPLE / length).max(MIN_FILLS_PER_SAMPLE);
        let expected_output = format!("{fills}\n").into_bytes();
        let extension = if cfg!(windows) { ".exe" } else { "" };
        let scalar_path = directory.join(format!("scalar-u32-{length}{extension}"));
        let avx2_path = directory.join(format!("avx2-i32-{length}{extension}"));
        compile_program(
            &compiler,
            &source(length, fills, "u32"),
            &scalar_path,
            "scalar u32 control",
        )?;
        compile_program(
            &compiler,
            &source(length, fills, "i32"),
            &avx2_path,
            "AVX2 i32 candidate",
        )?;
        verify_kernel(&scalar_path, false)?;
        verify_kernel(&avx2_path, true)?;
        validate_output(&scalar_path, "scalar u32 control", &expected_output)?;
        validate_output(&avx2_path, "AVX2 i32 candidate", &expected_output)?;

        let mut scalar_ns = Vec::with_capacity(options.samples);
        let mut avx2_ns = Vec::with_capacity(options.samples);
        for warmup in 0..options.warmups {
            if warmup % 2 == 0 {
                validate_output(&scalar_path, "scalar warmup", &expected_output)?;
                validate_output(&avx2_path, "AVX2 warmup", &expected_output)?;
            } else {
                validate_output(&avx2_path, "AVX2 warmup", &expected_output)?;
                validate_output(&scalar_path, "scalar warmup", &expected_output)?;
            }
        }
        for sample in 0..options.samples {
            if sample % 2 == 0 {
                scalar_ns.push(measure_fill(
                    &scalar_path,
                    fills,
                    "scalar",
                    &expected_output,
                )?);
                avx2_ns.push(measure_fill(&avx2_path, fills, "AVX2", &expected_output)?);
            } else {
                avx2_ns.push(measure_fill(&avx2_path, fills, "AVX2", &expected_output)?);
                scalar_ns.push(measure_fill(
                    &scalar_path,
                    fills,
                    "scalar",
                    &expected_output,
                )?);
            }
        }
        measurements.push(Measurements {
            length,
            fills,
            scalar_ns,
            avx2_ns,
        });
    }

    let mut csv = String::from(
        "array_length,fills_per_sample,samples,warmups,pinned_logical_cpu,scalar_min_ns_per_fill,scalar_median_ns_per_fill,scalar_max_ns_per_fill,avx2_min_ns_per_fill,avx2_median_ns_per_fill,avx2_max_ns_per_fill,scalar_over_avx2\n",
    );
    let mut ratios = Vec::with_capacity(measurements.len());
    for row in &measurements {
        let scalar = summarize(&row.scalar_ns);
        let avx2 = summarize(&row.avx2_ns);
        let ratio = scalar.1 / avx2.1;
        ratios.push((row.length, ratio));
        eprintln!(
            "[RESULT] n={:>5}, fills={:>7}: scalar {:>8.2} ns/fill [{:.2}, {:.2}], AVX2+dispatch {:>8.2} ns/fill [{:.2}, {:.2}], scalar/AVX2 {:.3}x",
            row.length, row.fills, scalar.1, scalar.0, scalar.2, avx2.1, avx2.0, avx2.2, ratio
        );
        csv.push_str(&format!(
            "{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.5}\n",
            row.length,
            row.fills,
            options.samples,
            options.warmups,
            cpu_pin.logical_cpu,
            scalar.0,
            scalar.1,
            scalar.2,
            avx2.0,
            avx2.1,
            avx2.2,
            ratio
        ));
    }
    let avx2_wins = ratios.iter().filter(|(_, ratio)| *ratio > 1.0).count();
    let median_order_changes = ratios
        .windows(2)
        .filter(|pair| (pair[0].1 > 1.0) != (pair[1].1 > 1.0))
        .count();
    eprintln!(
        "AVX2+dispatch had lower medians at {avx2_wins}/{} sizes; median ordering changed {median_order_changes} times. This run does not establish a stable crossover threshold.",
        ratios.len()
    );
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
    Ok(())
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn pin_to_one_cpu() -> Result<CpuPin, Box<dyn std::error::Error>> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessAffinityMask(
            process: *mut c_void,
            process_mask: *mut usize,
            system_mask: *mut usize,
        ) -> i32;
        fn SetProcessAffinityMask(process: *mut c_void, process_mask: usize) -> i32;
    }

    let process = unsafe { GetCurrentProcess() };
    let mut process_mask = 0usize;
    let mut system_mask = 0usize;
    if unsafe { GetProcessAffinityMask(process, &mut process_mask, &mut system_mask) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    if process_mask == 0 {
        return Err("Windows reported an empty process affinity mask".into());
    }
    let logical_cpu = process_mask.trailing_zeros() as usize;
    let selected = 1usize << logical_cpu;
    if unsafe { SetProcessAffinityMask(process, selected) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(CpuPin { logical_cpu })
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn pin_to_one_cpu() -> Result<CpuPin, Box<dyn std::error::Error>> {
    const CPU_SET_BYTES: usize = 128;
    unsafe extern "C" {
        fn sched_getaffinity(pid: i32, cpusetsize: usize, mask: *mut u8) -> i32;
        fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u8) -> i32;
    }

    let mut allowed = [0u8; CPU_SET_BYTES];
    if unsafe { sched_getaffinity(0, CPU_SET_BYTES, allowed.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let logical_cpu = allowed
        .iter()
        .enumerate()
        .find_map(|(byte_index, byte)| {
            (*byte != 0).then(|| byte_index * 8 + byte.trailing_zeros() as usize)
        })
        .ok_or("Linux reported an empty CPU affinity mask")?;
    let mut selected = [0u8; CPU_SET_BYTES];
    selected[logical_cpu / 8] = 1 << (logical_cpu % 8);
    if unsafe { sched_setaffinity(0, CPU_SET_BYTES, selected.as_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(CpuPin { logical_cpu })
}

fn parse_options() -> Result<Options, Box<dyn std::error::Error>> {
    let mut samples = 15usize;
    let mut warmups = 3usize;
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
                if !(3..=101).contains(&samples) {
                    return Err("--samples must be between 3 and 101".into());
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

fn source(length: usize, fills: usize, element_type: &str) -> String {
    format!(
        "fn main() {{\n    let mut round: u32 = 0;\n    while round < {fills} {{\n        let values = [12345{element_type}; {length}];\n        round += 1;\n    }}\n    println!(\"{{}}\", round);\n}}\n"
    )
}

fn compile_program(
    compiler: &Path,
    source: &str,
    executable: &Path,
    description: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let output = {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            let mut child = Command::new(compiler)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            child
                .stdin
                .take()
                .expect("compiler stdin is piped")
                .write_all(source.as_bytes())?;
            child.wait_with_output()?
        }
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        {
            let source_path = executable.with_extension("anu");
            fs::write(&source_path, source)?;
            Command::new(compiler)
                .arg("build")
                .arg(&source_path)
                .arg(executable)
                .output()?
        }
        #[cfg(not(any(
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "x86_64")
        )))]
        {
            let _ = (compiler, source, executable, description);
            return Err("AVX2 fill benchmark requires Linux or Windows x86-64".into());
        }
    };
    if !output.status.success() {
        return Err(format!(
            "{description} compilation failed\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    if !output.stderr.is_empty() {
        return Err(format!(
            "{description} compiler wrote stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        if !output.stdout.starts_with(b"\x7fELF") {
            return Err(format!("{description} compiler did not emit an ELF executable").into());
        }
        fs::write(executable, output.stdout)?;
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(executable, fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        let image = fs::read(executable)?;
        if !has_pe_signature(&image) {
            return Err(format!("{description} compiler did not emit a PE executable").into());
        }
    }
    Ok(())
}

fn compiler_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        return Ok(PathBuf::from(
            option_env!("ANU_BENCH_STAGE7_COMPILER").ok_or(
                "generation-7 compiler is available only in a native Linux x86-64 Cargo build",
            )?,
        ));
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        return env::var_os("ANU_BENCH_COMPILER")
            .map(PathBuf::from)
            .ok_or_else(|| "set ANU_BENCH_COMPILER to the release anu.exe path".into());
    }
    #[allow(unreachable_code)]
    Err("AVX2 fill benchmark requires Linux or Windows x86-64".into())
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn has_pe_signature(bytes: &[u8]) -> bool {
    let Some(offset_bytes) = bytes.get(0x3c..0x40) else {
        return false;
    };
    let offset = u32::from_le_bytes(offset_bytes.try_into().expect("four-byte PE offset")) as usize;
    bytes.get(offset..offset.saturating_add(4)) == Some(&b"PE\0\0"[..])
}

fn verify_kernel(executable: &Path, expect_avx2: bool) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(executable)?;
    if !contains(&bytes, &[0xf3, 0xab]) {
        return Err(format!("{} has no scalar REP STOSD fill", executable.display()).into());
    }
    if expect_avx2
        && (!contains(&bytes, &[0x0f, 0xa2])
            || !contains(&bytes, &[0x0f, 0x01, 0xd0])
            || !contains(&bytes, &[0xc4, 0xe2, 0x7d, 0x58, 0xc0])
            || !contains(&bytes, &[0xc5, 0xfe, 0x7f, 0x87]))
    {
        return Err(format!(
            "{} does not contain the expected guarded AVX2 fill sequence",
            executable.display()
        )
        .into());
    }
    Ok(())
}

fn contains(bytes: &[u8], sequence: &[u8]) -> bool {
    bytes
        .windows(sequence.len())
        .any(|window| window == sequence)
}

fn validate_output(
    executable: &Path,
    description: &str,
    expected_output: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(executable).output()?;
    if !output.status.success() || !output.stderr.is_empty() || output.stdout != expected_output {
        return Err(format!(
            "{description} validation failed: status {}, stdout {:?}, stderr {:?}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

fn measure_fill(
    executable: &Path,
    fills: usize,
    description: &str,
    expected_output: &[u8],
) -> Result<f64, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let output = Command::new(executable).output()?;
    let elapsed = start.elapsed();
    if !output.status.success() || !output.stderr.is_empty() || output.stdout != expected_output {
        return Err(format!(
            "{description} timed run failed: status {}, stdout {:?}, stderr {:?}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(elapsed.as_nanos() as f64 / fills as f64)
}

fn summarize(values: &[f64]) -> (f64, f64, f64) {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    let median = if sorted.len().is_multiple_of(2) {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    };
    (sorted[0], median, sorted[sorted.len() - 1])
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn host_details() -> (String, String, String, String) {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let first_cpu = cpuinfo.split("\n\n").next().unwrap_or_default();
    let cpu = first_cpu
        .lines()
        .find_map(|line| line.strip_prefix("model name\t: "))
        .unwrap_or("unknown CPU")
        .to_owned();
    let flags = first_cpu
        .lines()
        .find_map(|line| line.strip_prefix("flags\t\t: "))
        .unwrap_or_default();
    let hypervisor = if flags.split_whitespace().any(|flag| flag == "hypervisor") {
        "detected"
    } else {
        "not detected"
    }
    .to_owned();
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
        .unwrap_or_else(|_| "unknown kernel".to_owned())
        .trim()
        .to_owned();
    let allowed_cpus = fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find_map(|line| line.strip_prefix("Cpus_allowed_list:\t"))
        .unwrap_or("unknown")
        .to_owned();
    (cpu, hypervisor, kernel, allowed_cpus)
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn host_details() -> (String, String, String, String) {
    let cpu = env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown CPU".to_owned());
    let logical_cpus = std::thread::available_parallelism()
        .map(|count| count.get().to_string())
        .unwrap_or_else(|_| "unknown".to_owned());
    (
        cpu,
        "not queried by the benchmark; record Windows HypervisorPresent separately".to_owned(),
        "Windows".to_owned(),
        format!("{logical_cpus} logical CPUs available; benchmark pins one CPU"),
    )
}

#[cfg(not(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
)))]
fn host_details() -> (String, String, String, String) {
    (
        "unsupported host".to_owned(),
        "unknown".to_owned(),
        "unsupported OS".to_owned(),
        "unknown".to_owned(),
    )
}

fn temporary_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    Ok(env::temp_dir().join(format!("anu-avx2-fill-{}-{time}", std::process::id())))
}
