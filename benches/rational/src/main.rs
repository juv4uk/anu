use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::One;
use std::env;
use std::error::Error;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_SAMPLES: usize = 5;
const DEFAULT_WARMUPS: usize = 1;

#[derive(Clone, Copy)]
enum Operation {
    Add,
    Multiply,
    Divide,
    LessThan,
}

impl Operation {
    fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Multiply => "multiply",
            Self::Divide => "divide",
            Self::LessThan => "compare_lt",
        }
    }

    fn anu_expression(self) -> &'static str {
        match self {
            Self::Add => "a + b",
            Self::Multiply => "a * b",
            Self::Divide => "a / b",
            Self::LessThan => "a < b",
        }
    }
}

#[derive(Clone)]
struct RationalLiteral {
    numerator: String,
    denominator: String,
}

impl RationalLiteral {
    fn new(numerator: impl Into<String>, denominator: impl Into<String>) -> Self {
        Self {
            numerator: numerator.into(),
            denominator: denominator.into(),
        }
    }

    fn value(&self) -> BigRational {
        BigRational::new(
            BigInt::from_str(&self.numerator).expect("valid numerator"),
            BigInt::from_str(&self.denominator).expect("valid denominator"),
        )
    }

    fn anu_expression(&self) -> String {
        format!("({}) / ({})", self.numerator, self.denominator)
    }
}

#[derive(Clone)]
enum Workload {
    Binary {
        operation: Operation,
        left: RationalLiteral,
        right: RationalLiteral,
        iterations: usize,
    },
    Harmonic {
        terms: usize,
    },
    Wallis {
        terms: usize,
    },
    ContinuedFraction {
        terms: usize,
    },
}

struct Case {
    id: String,
    family: &'static str,
    size: String,
    workload: Workload,
    rational_operations: usize,
}

impl Case {
    fn anu_source(&self, exact_output: bool) -> String {
        let needs_fraction_bits = !exact_output
            && !matches!(
                &self.workload,
                Workload::Binary {
                    operation: Operation::LessThan,
                    ..
                }
            );
        let mut source = String::new();
        if !exact_output {
            source.push_str("use system::clock;\n");
        }
        if needs_fraction_bits {
            source.push_str("use crate::__anu_default_fraction::fraction_bits;\n");
        }
        if !exact_output {
            source.push('\n');
        }
        source.push_str("fn main() {\n");

        match &self.workload {
            Workload::Binary {
                operation,
                left,
                right,
                iterations,
            } => {
                source.push_str(&format!(
                    "    let a = {};\n    let b = {};\n",
                    left.anu_expression(),
                    right.anu_expression()
                ));
                if matches!(*operation, Operation::LessThan) {
                    source.push_str("    let mut result = false;\n");
                } else {
                    source.push_str("    let mut result = a;\n");
                }
                source.push_str("    let mut i: usize = 0usize;\n");
                if !exact_output {
                    source.push_str("    let started = clock();\n");
                }
                source.push_str(&format!(
                    "    while i < {iterations}usize {{\n        result = {};\n        i += 1usize;\n    }}\n",
                    operation.anu_expression()
                ));
                if exact_output {
                    source.push_str("    println!(\"{}\", result);\n");
                } else if matches!(*operation, Operation::LessThan) {
                    source.push_str("    println!(\"{} {}\", clock() - started, result);\n");
                } else {
                    source.push_str(
                        "    println!(\"{} {}\", clock() - started, fraction_bits(result));\n",
                    );
                }
            }
            Workload::Harmonic { terms } => {
                source.push_str("    let mut total = 0;\n    let mut i = 1;\n");
                if !exact_output {
                    source.push_str("    let started = clock();\n");
                }
                source.push_str(&format!(
                    "    while i <= {terms} {{\n        total = total + 1 / i;\n        i = i + 1;\n    }}\n"
                ));
                append_fraction_output(&mut source, "total", exact_output);
            }
            Workload::Wallis { terms } => {
                source.push_str("    let mut product = 1;\n    let mut i = 1;\n");
                if !exact_output {
                    source.push_str("    let started = clock();\n");
                }
                source.push_str(&format!(
                    "    while i <= {terms} {{\n        let twice = i * 2;\n        let numerator = twice * twice;\n        let denominator = (twice - 1) * (twice + 1);\n        product = product * numerator / denominator;\n        i = i + 1;\n    }}\n"
                ));
                append_fraction_output(&mut source, "product", exact_output);
            }
            Workload::ContinuedFraction { terms } => {
                source.push_str("    let mut value = 1;\n    let mut i: usize = 0usize;\n");
                if !exact_output {
                    source.push_str("    let started = clock();\n");
                }
                source.push_str(&format!(
                    "    while i < {terms}usize {{\n        value = 2 + 1 / value;\n        i += 1usize;\n    }}\n"
                ));
                append_fraction_output(&mut source, "value", exact_output);
            }
        }
        source.push_str("}\n");
        source
    }

    fn run_rust(&self) -> (ResultValue, usize, u128) {
        match &self.workload {
            Workload::Binary {
                operation,
                left,
                right,
                iterations,
            } => {
                let left = left.value();
                let right = right.value();
                let minimum_width = rational_width(&left, 12).max(rational_width(&right, 12));
                let start = Instant::now();
                let result = match operation {
                    Operation::LessThan => {
                        let mut result = None;
                        for _ in 0..*iterations {
                            result = Some(black_box(black_box(&left) < black_box(&right)));
                        }
                        ResultValue::Boolean(result.expect("positive iteration count"))
                    }
                    Operation::Add => {
                        let mut result = None;
                        for _ in 0..*iterations {
                            result = Some(black_box(black_box(&left) + black_box(&right)));
                        }
                        ResultValue::Rational(result.expect("positive iteration count"))
                    }
                    Operation::Multiply => {
                        let mut result = None;
                        for _ in 0..*iterations {
                            result = Some(black_box(black_box(&left) * black_box(&right)));
                        }
                        ResultValue::Rational(result.expect("positive iteration count"))
                    }
                    Operation::Divide => {
                        let mut result = None;
                        for _ in 0..*iterations {
                            result = Some(black_box(black_box(&left) / black_box(&right)));
                        }
                        ResultValue::Rational(result.expect("positive iteration count"))
                    }
                };
                (result, minimum_width, start.elapsed().as_nanos())
            }
            Workload::Harmonic { terms } => {
                let one = BigRational::one();
                let end = BigRational::from_integer(BigInt::from(*terms));
                let mut index = one.clone();
                let mut total = BigRational::from_integer(BigInt::from(0));
                let start = Instant::now();
                while black_box(&index <= &end) {
                    let term = black_box(black_box(&one) / black_box(&index));
                    total = black_box(black_box(&total) + black_box(&term));
                    index = black_box(black_box(&index) + black_box(&one));
                }
                (ResultValue::Rational(total), 12, start.elapsed().as_nanos())
            }
            Workload::Wallis { terms } => {
                let one = BigRational::one();
                let two = BigRational::from_integer(BigInt::from(2));
                let end = BigRational::from_integer(BigInt::from(*terms));
                let mut index = one.clone();
                let mut product = one.clone();
                let start = Instant::now();
                while black_box(&index <= &end) {
                    let twice = black_box(black_box(&index) * black_box(&two));
                    let numerator = black_box(black_box(&twice) * black_box(&twice));
                    let denominator = black_box(
                        black_box(black_box(&twice) - black_box(&one))
                            * black_box(black_box(&twice) + black_box(&one)),
                    );
                    product = black_box(black_box(&product) * black_box(&numerator));
                    product = black_box(black_box(&product) / black_box(&denominator));
                    index = black_box(black_box(&index) + black_box(&one));
                }
                (
                    ResultValue::Rational(product),
                    12,
                    start.elapsed().as_nanos(),
                )
            }
            Workload::ContinuedFraction { terms } => {
                let one = BigRational::one();
                let two = BigRational::from_integer(BigInt::from(2));
                let mut value = one.clone();
                let start = Instant::now();
                for _ in 0..*terms {
                    let reciprocal = black_box(black_box(&one) / black_box(&value));
                    value = black_box(black_box(&two) + black_box(&reciprocal));
                }
                (ResultValue::Rational(value), 12, start.elapsed().as_nanos())
            }
        }
    }
}

enum ResultValue {
    Rational(BigRational),
    Boolean(bool),
}

impl ResultValue {
    fn exact_text(&self) -> String {
        match self {
            Self::Rational(value) => rational_text(value),
            Self::Boolean(value) => value.to_string(),
        }
    }

    fn signature(&self, minimum_width: usize) -> String {
        match self {
            Self::Rational(value) => rational_width(value, minimum_width).to_string(),
            Self::Boolean(value) => value.to_string(),
        }
    }
}

fn append_fraction_output(source: &mut String, value: &str, exact_output: bool) {
    if exact_output {
        source.push_str(&format!("    println!(\"{{}}\", {value});\n"));
    } else {
        source.push_str(&format!(
            "    println!(\"{{}} {{}}\", clock() - started, fraction_bits({value}));\n"
        ));
    }
}

fn decimal_digits(length: usize, seed: u64) -> String {
    let mut state = seed;
    let mut result = String::with_capacity(length);
    for index in 0..length {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let mixed = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let digit = if index == 0 {
            1 + ((mixed >> 32) % 9) as u8
        } else {
            ((mixed >> 32) % 10) as u8
        };
        result.push(char::from(b'0' + digit));
    }
    result
}

fn fibonacci_pair(digits: usize) -> (String, String) {
    let mut previous = BigInt::from(0);
    let mut current = BigInt::from(1);
    loop {
        let next = &previous + &current;
        previous = current;
        current = next;
        if current.to_str_radix(10).len() >= digits {
            return (current.to_string(), previous.to_string());
        }
    }
}

fn zero_padded_power10_plus(exponent: usize, tail: char) -> String {
    format!("1{}{}", "0".repeat(exponent.saturating_sub(1)), tail)
}

fn size_definitions() -> [(&'static str, usize, usize); 3] {
    [("small", 6, 2_000), ("medium", 40, 10), ("large", 120, 1)]
}

fn comparison_iterations(iterations: usize) -> usize {
    if iterations < 1_000usize {
        return iterations * 10usize;
    }
    return iterations;
}

fn operations() -> [Operation; 4] {
    [
        Operation::Add,
        Operation::Multiply,
        Operation::Divide,
        Operation::LessThan,
    ]
}

fn base_case(size: &'static str, digits: usize, iterations: usize, operation: Operation) -> Case {
    let workload_iterations = if matches!(operation, Operation::LessThan) {
        comparison_iterations(iterations)
    } else {
        iterations
    };
    let left_numerator = decimal_digits(digits, 11);
    let left_denominator = decimal_digits(digits - 2, 13);
    let (left, right) = if matches!(operation, Operation::LessThan) {
        let (fibonacci, predecessor) = fibonacci_pair(digits);
        let next =
            BigInt::from_str(&fibonacci).expect("valid Fibonacci number") + BigInt::from(1u8);
        (
            RationalLiteral::new(fibonacci, predecessor.clone()),
            RationalLiteral::new(next.to_string(), predecessor),
        )
    } else {
        (
            RationalLiteral::new(left_numerator, left_denominator),
            RationalLiteral::new(decimal_digits(digits, 17), decimal_digits(digits - 2, 19)),
        )
    };
    Case {
        id: format!("{size}-{}", operation.name()),
        family: operation.name(),
        size: size.to_owned(),
        workload: Workload::Binary {
            operation,
            left,
            right,
            iterations: workload_iterations,
        },
        rational_operations: workload_iterations,
    }
}

fn cases() -> Vec<Case> {
    let mut result = Vec::new();
    for (size, digits, iterations) in size_definitions() {
        for operation in operations() {
            result.push(base_case(size, digits, iterations, operation));
        }
    }

    for (size, digits, iterations) in size_definitions() {
        let iterations = comparison_iterations(iterations);
        let (left_numerator, left_denominator) = fibonacci_pair(digits);
        let right_numerator = (BigInt::from_str(&left_numerator).expect("valid Fibonacci number")
            + BigInt::from_str(&left_denominator).expect("valid Fibonacci number"))
        .to_string();
        let right_denominator = left_numerator.clone();
        result.push(Case {
            id: format!("{size}-near-compare_lt"),
            family: "compare_lt_near",
            size: format!("{size}; adjacent Fibonacci convergents"),
            workload: Workload::Binary {
                operation: Operation::LessThan,
                left: RationalLiteral::new(left_numerator, left_denominator),
                right: RationalLiteral::new(right_numerator, right_denominator),
                iterations,
            },
            rational_operations: iterations,
        });
    }

    let shared_denominator = zero_padded_power10_plus(100, '1');
    let coprime_denominator = zero_padded_power10_plus(100, '3');
    for (id, right_denominator, size) in [
        (
            "add-shared-denominator",
            shared_denominator.clone(),
            "large; shared denominator",
        ),
        (
            "add-coprime-denominators",
            coprime_denominator,
            "large; coprime denominators",
        ),
    ] {
        result.push(Case {
            id: id.to_owned(),
            family: "add_gcd_control",
            size: size.to_owned(),
            workload: Workload::Binary {
                operation: Operation::Add,
                left: RationalLiteral::new("3", shared_denominator.clone()),
                right: RationalLiteral::new("5", right_denominator),
                iterations: 50,
            },
            rational_operations: 50,
        });
    }

    let shared = BigInt::from_str(&shared_denominator).expect("valid shared factor");
    result.push(Case {
        id: "multiply-cross-cancel".to_owned(),
        family: "multiply_gcd_control",
        size: "large; shared cross factors".to_owned(),
        workload: Workload::Binary {
            operation: Operation::Multiply,
            left: RationalLiteral::new((&shared * BigInt::from(3u8)).to_string(), "2"),
            right: RationalLiteral::new("2", (&shared * BigInt::from(5u8)).to_string()),
            iterations: 50,
        },
        rational_operations: 50,
    });

    for terms in [12usize, 48, 128] {
        result.push(Case {
            id: format!("harmonic-{terms}"),
            family: "harmonic_sum",
            size: format!("{terms} terms"),
            workload: Workload::Harmonic { terms },
            rational_operations: terms * 4,
        });
        result.push(Case {
            id: format!("wallis-{terms}"),
            family: "wallis_product",
            size: format!("{terms} terms"),
            workload: Workload::Wallis { terms },
            rational_operations: terms * 9,
        });
        result.push(Case {
            id: format!("continued-fraction-{terms}"),
            family: "continued_fraction",
            size: format!("{terms} terms"),
            workload: Workload::ContinuedFraction { terms },
            rational_operations: terms * 2,
        });
    }
    result
}

fn rational_text(value: &BigRational) -> String {
    if value.denom() == &BigInt::from(1) {
        value.numer().to_string()
    } else {
        format!("{}/{}", value.numer(), value.denom())
    }
}

fn rational_width(value: &BigRational, minimum_width: usize) -> usize {
    let numerator_bits = value.numer().bits() as usize;
    let denominator_bits = value.denom().bits() as usize;
    let required = numerator_bits.max(denominator_bits + 1);
    let mut width = minimum_width;
    while width < required {
        width *= 2;
    }
    width
}

fn build_anu_program(
    compiler: &Path,
    root: &Path,
    directory: &Path,
    case: &Case,
    exact_output: bool,
) -> Result<PathBuf, Box<dyn Error>> {
    let suffix = if exact_output { "verify" } else { "timed" };
    let source = directory.join(format!("{}-{suffix}.anu", case.id));
    let executable = directory.join(format!(
        "{}-{suffix}{}",
        case.id,
        if cfg!(windows) { ".exe" } else { "" }
    ));
    fs::write(&source, case.anu_source(exact_output))?;
    let output = Command::new(compiler)
        .arg("build")
        .arg(&source)
        .arg(&executable)
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "Anu build failed for {}: {}{}",
            case.id,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(executable)
}

fn run_anu_timed(
    program: &Path,
    cwd: &Path,
    expected_signature: &str,
) -> Result<u128, Box<dyn Error>> {
    let started = Instant::now();
    let output = Command::new(program).current_dir(cwd).output()?;
    let elapsed_host = started.elapsed().as_nanos();
    if !output.status.success() {
        return Err(format!(
            "{} failed ({}): {}",
            program.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let stdout = String::from_utf8(output.stdout)?;
    let mut fields = stdout.split_whitespace();
    let reported_elapsed = fields
        .next()
        .ok_or("Anu timed program omitted its clock value")?
        .parse::<i64>()?;
    let signature = fields
        .next()
        .ok_or("Anu timed program omitted its result signature")?;
    if reported_elapsed <= 0 || signature != expected_signature || fields.next().is_some() {
        return Err(format!(
            "invalid timed output from {}: {}",
            program.display(),
            stdout.trim()
        )
        .into());
    }
    Ok(elapsed_host)
}

fn median(values: &[u128]) -> u128 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

fn elapsed_rust(case: &Case) -> u128 {
    let (result, _, elapsed) = case.run_rust();
    black_box(result);
    elapsed
}

fn option_value(args: &[String], name: &str, default: &str) -> String {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
        .unwrap_or_else(|| default.to_owned())
}

fn run_benchmarks(args: &[String]) -> Result<(), Box<dyn Error>> {
    let samples = option_value(args, "--samples", &DEFAULT_SAMPLES.to_string()).parse::<usize>()?;
    let warmups = option_value(args, "--warmups", &DEFAULT_WARMUPS.to_string()).parse::<usize>()?;
    if !(3..=25).contains(&samples) || warmups > 10 {
        return Err("--samples must be 3..=25 and --warmups must be 0..=10".into());
    }

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest
        .parent()
        .and_then(Path::parent)
        .ok_or("cannot locate repository root")?;
    let compiler = env::var_os("ANU_BENCH_COMPILER")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            root.join("target")
                .join("release")
                .join(if cfg!(windows) { "anu.exe" } else { "anu" })
        });
    if !compiler.is_file() {
        return Err(format!(
            "Anu compiler not found at {}; build it with cargo build --release --locked --bin anu or set ANU_BENCH_COMPILER",
            compiler.display()
        )
        .into());
    }

    let output_path = PathBuf::from(option_value(
        args,
        "--output",
        "benches/results/rational-arithmetic-2026-12-31.csv",
    ));
    let output_path = if output_path.is_absolute() {
        output_path
    } else {
        root.join(output_path)
    };
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = env::temp_dir().join(format!(
        "anu-rational-bench-{}-{unique}",
        std::process::id()
    ));
    fs::create_dir_all(&temporary)?;
    let mut csv = String::from(
        "workload,family,size,operations_per_run,samples,anu_median_ns,rust_median_ns,anu_min_ns,anu_max_ns,rust_min_ns,rust_max_ns,anu_ns_per_operation,rust_ns_per_operation,anu_samples_ns,rust_samples_ns\n",
    );

    let run_result = (|| -> Result<(), Box<dyn Error>> {
        for case in cases() {
            let anu_timed = build_anu_program(&compiler, root, &temporary, &case, false)?;
            let anu_verify = build_anu_program(&compiler, root, &temporary, &case, true)?;
            let (expected_result, minimum_width, _) = case.run_rust();
            let expected = expected_result.exact_text();
            let anu_exact = Command::new(&anu_verify).current_dir(root).output()?;
            if !anu_exact.status.success() {
                return Err(format!(
                    "Anu verification run failed for {}: {}",
                    case.id,
                    String::from_utf8_lossy(&anu_exact.stderr)
                )
                .into());
            }
            let expected_bytes = format!("{expected}\n").into_bytes();
            if anu_exact.stdout != expected_bytes {
                return Err(format!(
                    "exact result mismatch for {}: Anu={}, Rust reference={}",
                    case.id,
                    String::from_utf8_lossy(&anu_exact.stdout).trim(),
                    expected
                )
                .into());
            }

            let expected_signature = expected_result.signature(minimum_width);
            let _ = run_anu_timed(&anu_timed, root, &expected_signature)?;

            for _ in 0..warmups {
                let _ = run_anu_timed(&anu_timed, root, &expected_signature)?;
                let _ = elapsed_rust(&case);
            }

            let mut anu_samples = Vec::with_capacity(samples);
            let mut rust_samples = Vec::with_capacity(samples);
            for sample in 0..samples {
                if sample % 2 == 0 {
                    anu_samples.push(run_anu_timed(&anu_timed, root, &expected_signature)?);
                    rust_samples.push(elapsed_rust(&case));
                } else {
                    rust_samples.push(elapsed_rust(&case));
                    anu_samples.push(run_anu_timed(&anu_timed, root, &expected_signature)?);
                }
            }

            let anu_median = median(&anu_samples);
            let rust_median = median(&rust_samples);
            let operations = case.rational_operations.max(1);
            println!(
                "{}: Anu {:.3} ms, Rust {:.3} ms, ratio {:.2}x",
                case.id,
                anu_median as f64 / 1_000_000.0,
                rust_median as f64 / 1_000_000.0,
                anu_median as f64 / rust_median as f64
            );
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{},{},{:.3},{:.3},{},{}\n",
                case.id,
                case.family,
                case.size,
                case.rational_operations,
                samples,
                anu_median,
                rust_median,
                anu_samples.iter().min().expect("samples present"),
                anu_samples.iter().max().expect("samples present"),
                rust_samples.iter().min().expect("samples present"),
                rust_samples.iter().max().expect("samples present"),
                anu_median as f64 / operations as f64,
                rust_median as f64 / operations as f64,
                anu_samples
                    .iter()
                    .map(u128::to_string)
                    .collect::<Vec<_>>()
                    .join(";"),
                rust_samples
                    .iter()
                    .map(u128::to_string)
                    .collect::<Vec<_>>()
                    .join(";"),
            ));
        }
        Ok(())
    })();

    let cleanup_result = fs::remove_dir_all(&temporary);
    run_result?;
    cleanup_result?;
    fs::write(&output_path, csv)?;
    println!("CSV: {}", output_path.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    run_benchmarks(&args)
}
