use std::env;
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
const ELEMENT_COPIES_PER_SAMPLE: usize = 2_000_000;
const MIN_COPIES_PER_SAMPLE: usize = 512;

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

struct CpuPin {
    logical_cpu: usize,
}

struct Measurement {
    length: usize,
    copies: usize,
    scalar_ns: Vec<f64>,
    avx2_ns: Vec<f64>,
}

fn main() {
    if !cfg!(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )) {
        eprintln!("AVX2 array-copy benchmark requires Linux or Windows x86-64");
        std::process::exit(2);
    }
    if let Err(error) = run() {
        eprintln!("AVX2 array-copy benchmark failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = parse_options()?;
    let cpu_pin = pin_to_one_cpu()?;
    if !host_has_avx2() {
        return Err("this CPU or virtual CPU does not expose AVX2".into());
    }
    eprintln!(
        "host: {}; pinned to logical CPU {}; AVX2: yes",
        host_cpu(),
        cpu_pin.logical_cpu
    );
    eprintln!(
        "samples: {}; warmups: {}; each timed process performs at least {ELEMENT_COPIES_PER_SAMPLE} element copies (or {MIN_COPIES_PER_SAMPLE} whole-array copies); timing includes process startup and output validation",
        options.samples, options.warmups
    );

    let compiler = compiler_path()?;
    let directory = temporary_directory()?;
    fs::create_dir_all(&directory)?;
    let _temporary_directory = TemporaryDirectory(directory.clone());
    let extension = if cfg!(windows) { ".exe" } else { "" };
    let mut measurements = Vec::with_capacity(ARRAY_LENGTHS.len());

    for &length in ARRAY_LENGTHS {
        let copies = ELEMENT_COPIES_PER_SAMPLE
            .div_ceil(length)
            .max(MIN_COPIES_PER_SAMPLE);
        let expected_output = format!("{}\n", copies * 2).into_bytes();
        let scalar_path = directory.join(format!("scalar-u32-{length}{extension}"));
        let avx2_path = directory.join(format!("avx2-i32-{length}{extension}"));
        compile_program(
            &compiler,
            &source(length, copies, "u32"),
            &scalar_path,
            "scalar u32 array-copy control",
        )?;
        compile_program(
            &compiler,
            &source(length, copies, "i32"),
            &avx2_path,
            "AVX2 i32 array-copy candidate",
        )?;
        verify_kernel(&scalar_path, false)?;
        verify_kernel(&avx2_path, true)?;
        validate_output(&scalar_path, "scalar warmup validation", &expected_output)?;
        validate_output(&avx2_path, "AVX2 warmup validation", &expected_output)?;

        for _ in 0..options.warmups {
            validate_output(&scalar_path, "scalar warmup", &expected_output)?;
            validate_output(&avx2_path, "AVX2 warmup", &expected_output)?;
        }

        let mut scalar_ns = Vec::with_capacity(options.samples);
        let mut avx2_ns = Vec::with_capacity(options.samples);
        for sample in 0..options.samples {
            if sample % 2 == 0 {
                scalar_ns.push(measure_copy(&scalar_path, copies, &expected_output)?);
                avx2_ns.push(measure_copy(&avx2_path, copies, &expected_output)?);
            } else {
                avx2_ns.push(measure_copy(&avx2_path, copies, &expected_output)?);
                scalar_ns.push(measure_copy(&scalar_path, copies, &expected_output)?);
            }
        }
        measurements.push(Measurement {
            length,
            copies,
            scalar_ns,
            avx2_ns,
        });
    }

    let mut csv = String::from(
        "array_length,copies_per_sample,samples,warmups,pinned_logical_cpu,scalar_min_ns_per_copy,scalar_median_ns_per_copy,scalar_max_ns_per_copy,avx2_min_ns_per_copy,avx2_median_ns_per_copy,avx2_max_ns_per_copy,scalar_over_avx2\n",
    );
    let mut avx2_wins = 0usize;
    for row in &measurements {
        let scalar = summarize(&row.scalar_ns);
        let avx2 = summarize(&row.avx2_ns);
        let ratio = scalar.1 / avx2.1;
        avx2_wins += usize::from(ratio > 1.0);
        eprintln!(
            "[RESULT] n={:>5}, copies={:>7}: scalar {:>9.2} ns/copy [{:.2}, {:.2}], AVX2+dispatch {:>9.2} ns/copy [{:.2}, {:.2}], scalar/AVX2 {:.3}x",
            row.length, row.copies, scalar.1, scalar.0, scalar.2, avx2.1, avx2.0, avx2.2, ratio
        );
        csv.push_str(&format!(
            "{},{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.5}\n",
            row.length,
            row.copies,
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
    eprintln!(
        "AVX2 had lower median per-copy times at {avx2_wins}/{} sizes; results are diagnostic and do not establish a stable crossover threshold.",
        measurements.len()
    );
    print!("{csv}");
    if let Some(path) = options.output {
        let path = if path.is_absolute() {
            path
        } else {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
        };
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

fn source(length: usize, copies: usize, element_type: &str) -> String {
    let last = length - 1;
    format!(
        "fn sample(values: [{element_type}; {length}]) -> {element_type} {{\n    return values[0] + values[{last}];\n}}\nfn main() {{\n    let values = [1{element_type}; {length}];\n    let mut total: {element_type} = 0;\n    let mut round: u32 = 0;\n    while round < {copies} {{\n        total += sample(values);\n        round += 1;\n    }}\n    println!(\"{{}}\", total);\n}}\n"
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
            return Err("AVX2 array-copy benchmark requires Linux or Windows x86-64".into());
        }
    };
    if !output.status.success() {
        return Err(format!(
            "{description} compilation failed: status {}; stdout: {}; stderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

fn verify_kernel(executable: &Path, expect_avx2: bool) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(executable)?;
    if !contains(&bytes, &[0xf3, 0xa4]) {
        return Err(format!("{} has no scalar REP MOVSB copy", executable.display()).into());
    }
    let has_avx2_copy =
        contains(&bytes, &[0xc5, 0xfe, 0x6f, 0x06]) && contains(&bytes, &[0xc5, 0xfe, 0x7f, 0x07]);
    if !expect_avx2 && has_avx2_copy {
        return Err(format!(
            "{} unexpectedly uses AVX2 for the scalar control",
            executable.display()
        )
        .into());
    }
    if expect_avx2
        && (!contains(&bytes, &[0x0f, 0xa2])
            || !contains(&bytes, &[0x0f, 0x01, 0xd0])
            || !has_avx2_copy
            || !contains(&bytes, &[0xc5, 0xf8, 0x77]))
    {
        return Err(format!(
            "{} lacks the expected guarded AVX2 copy sequence",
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
            "{description} failed: status {}, stdout {:?}, stderr {:?}, expected {:?}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(expected_output)
        )
        .into());
    }
    Ok(())
}

fn measure_copy(
    executable: &Path,
    copies: usize,
    expected_output: &[u8],
) -> Result<f64, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let output = Command::new(executable).output()?;
    let elapsed = start.elapsed();
    if !output.status.success() || !output.stderr.is_empty() || output.stdout != expected_output {
        return Err(format!(
            "timed copy process failed: status {}, stdout {:?}, stderr {:?}, expected {:?}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(expected_output)
        )
        .into());
    }
    Ok(elapsed.as_nanos() as f64 / copies as f64)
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
                    .ok_or("--samples requires an integer from 3 to 101")?
                    .parse()?;
                if !(3..=101).contains(&samples) {
                    return Err("--samples must be between 3 and 101".into());
                }
            }
            "--warmups" => {
                warmups = arguments
                    .next()
                    .ok_or("--warmups requires an integer from 0 to 20")?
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

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn pin_to_one_cpu() -> Result<CpuPin, Box<dyn std::error::Error>> {
    use std::ffi::c_void;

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
    if unsafe { SetProcessAffinityMask(process, 1usize << logical_cpu) } == 0 {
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

#[cfg(not(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
)))]
fn pin_to_one_cpu() -> Result<CpuPin, Box<dyn std::error::Error>> {
    Err("AVX2 array-copy benchmark requires Linux or Windows x86-64".into())
}

#[cfg(target_arch = "x86_64")]
fn host_has_avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn host_has_avx2() -> bool {
    false
}

fn host_cpu() -> String {
    env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            fs::read_to_string("/proc/cpuinfo")
                .unwrap_or_default()
                .lines()
                .find_map(|line| line.strip_prefix("model name\t: "))
                .unwrap_or("unknown CPU")
                .to_owned()
        }
        #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
        {
            "unknown CPU".to_owned()
        }
    })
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
    Err("AVX2 array-copy benchmark requires Linux or Windows x86-64".into())
}

fn temporary_directory() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    Ok(env::temp_dir().join(format!("anu-avx2-copy-{}-{time}", std::process::id())))
}
