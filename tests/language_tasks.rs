//! Regression tests for the language tasks #750 to #753.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(name: &str, source: &str) -> Output {
    let path = std::env::temp_dir().join(format!("anu-task-{name}-{}.anu", std::process::id()));
    fs::write(&path, source).expect("write program");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run anu");
    fs::remove_file(path).expect("remove program");
    output
}

#[test]
fn struct_literals_name_every_field_exactly_once() {
    for (name, literal) in [
        ("missing", "S { x: 1u32 }"),
        ("duplicate", "S { x: 1u32, x: 2u32 }"),
    ] {
        let output = run(
            name,
            &format!(
                "struct S {{ x: u32, y: u32 }}\nfn main() {{ let s = {literal}; println!(\"{{}}\", s.y); }}\n"
            ),
        );
        assert!(!output.status.success(), "{name}: {output:?}");
        assert!(output.stdout.is_empty(), "{name}: {output:?}");
    }
}

#[test]
fn arrays_structs_and_shared_references_compose() {
    for (name, source, expected) in [
        (
            "array-result",
            "fn f() -> [u32; 2] { return [7u32; 2]; }\nfn main() { let a = f(); println!(\"{}\", a[1]); }\n",
            "7\n",
        ),
        (
            "nested-field",
            "struct A { x: u32 }\nstruct B { a: A }\nfn main() { let b = B { a: A { x: 5u32 } }; println!(\"{}\", b.a.x); }\n",
            "5\n",
        ),
        (
            "struct-array",
            "struct S { x: u32 }\nfn main() { let a = [S { x: 1u32 }, S { x: 2u32 }]; println!(\"{}\", a[1].x); }\n",
            "2\n",
        ),
        (
            "nested-array",
            "fn main() { let a = [[1u32; 2]; 2]; println!(\"{}\", a[1][1]); }\n",
            "1\n",
        ),
        (
            "shared-reference",
            "fn f(x: &u32) -> u32 { return *x; }\nfn main() { let v: u32 = 9u32; println!(\"{}\", f(&v)); }\n",
            "9\n",
        ),
    ] {
        let output = run(name, source);
        assert!(output.status.success(), "{name}: {output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{name}");
    }
}

#[test]
fn nested_arrays_keep_their_bounds_and_shared_references_stay_read_only() {
    let bounds = run(
        "nested-bounds",
        "fn main() { let a = [[1u32; 2]; 2]; let i: usize = 2usize; println!(\"{}\", a[0][i]); }\n",
    );
    assert_eq!(bounds.status.code(), Some(101), "{bounds:?}");
    let write = run(
        "shared-write",
        "fn f(x: &u32) { *x = 1u32; }\nfn main() { let mut v: u32 = 9u32; f(&v); println!(\"{}\", v); }\n",
    );
    assert!(!write.status.success(), "{write:?}");
    assert!(write.stdout.is_empty(), "{write:?}");
}

#[test]
fn a_program_that_runs_out_of_stack_says_so() {
    let output = run(
        "deep-recursion",
        "fn down(n: u64) -> u64 {\n    if n == 0u64 { return 0u64; }\n    return down(n - 1u64) + 1u64;\n}\nfn main() { println!(\"{}\", down(100000000u64)); }\n",
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let expected = if cfg!(target_os = "windows") {
        "program stopped: stack overflow"
    } else {
        "program stopped by the operating system"
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(expected), "{stderr}");
}

#[test]
fn constant_and_local_right_operands_keep_order_width_and_sign() {
    let output = run(
        "right-operands",
        "const K: i32 = 7i32;\nfn main() {\n    let a: i32 = 100i32;\n    let b: i8 = -3i8;\n    let c: i16 = -300i16;\n    let d: u8 = 200u8;\n    let e: u64 = 10000000000u64;\n    println!(\"{} {} {} {}\", a - K, a / K, a % K, K - a);\n    println!(\"{} {} {} {}\", b - 1i8, c / -7i16, d - 55u8, e - 1u64);\n    if a > K && b < 0i8 { println!(\"yes\"); }\n    let mut i: u32 = 0u32;\n    while i != 3u32 { i += 1u32; }\n    println!(\"{}\", i);\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "93 14 2 -93\n-4 42 145 9999999999\nyes\n3\n"
    );
}

#[test]
fn parallel_map_changes_every_element_once_and_keeps_stops() {
    let program = |step: &str, first: &str| {
        format!(
            "fn helper(x: u32) -> u32 {{\n    let block = [x; 64];\n    return block[63];\n}}\nfn step(x: u32) -> u32 {{\n    return {step};\n}}\nfn main() {{\n    let mut data = [{first}u32; 1003];\n    system::parallel_map(step, &mut data);\n    let mut i: usize = 0usize;\n    let mut total: u64 = 0u64;\n    while i < 1003usize {{\n        total += u64::from(data[i]);\n        i += 1usize;\n    }}\n    println!(\"{{}} {{}}\", total, data[1002]);\n}}\n"
        )
    };
    let output = run("parallel-map", &program("helper(x) * 3u32", "5"));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "15045 15\n");
    let stopped = run("parallel-map-stop", &program("x - 1u32", "0"));
    assert_eq!(stopped.status.code(), Some(101), "{stopped:?}");
    assert!(String::from_utf8_lossy(&stopped.stderr).contains("panicked: sub overflow"));
}

#[test]
fn parallel_map_refuses_a_function_that_reaches_outside() {
    let output = run(
        "parallel-map-print",
        "fn shout(x: u32) -> u32 {\n    println!(\"{}\", x);\n    return x;\n}\nfn step(x: u32) -> u32 {\n    return shout(x);\n}\nfn main() {\n    let mut data = [1u32; 8];\n    system::parallel_map(step, &mut data);\n}\n",
    );
    assert!(!output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("not yet supported, line 10"));
}

// The expected values were computed outside Anu with exact fractions.
#[test]
fn fixed_point_rounds_as_stated_and_the_generator_repeats() {
    let output = run(
        "fixed-and-random",
        "mod fixed;\nmod random;\nuse crate::fixed::mul;\nuse crate::fixed::saturate;\nuse crate::random::seeded;\nuse crate::random::next;\nuse crate::random::below;\nfn main() {\n    println!(\"{} {} {} {}\", mul(98304i32, 131072i32), mul(-98304i32, 131072i32), mul(1i32, 32768i32), mul(-1i32, 32768i32));\n    println!(\"{} {} {} {} {}\", mul(1i32, 32767i32), mul(-3i32, 32768i32), mul(11863296i32, 65536i32), mul(-2147483647i32 - 1i32, 65536i32), mul(123456i32, -654321i32));\n    let mut r = seeded(12345u32);\n    let a0: u32 = next(&mut r);\n    let a1: u32 = next(&mut r);\n    let a2: u32 = next(&mut r);\n    let a3: u32 = next(&mut r);\n    let a4: u32 = next(&mut r);\n    let b0: u32 = below(&mut r, 6u32);\n    let b1: u32 = below(&mut r, 6u32);\n    let b2: u32 = below(&mut r, 6u32);\n    let b3: u32 = below(&mut r, 6u32);\n    let b4: u32 = below(&mut r, 6u32);\n    let b5: u32 = below(&mut r, 6u32);\n    let b6: u32 = below(&mut r, 6u32);\n    let b7: u32 = below(&mut r, 6u32);\n    let c0: u32 = below(&mut r, 1500000000u32);\n    let c1: u32 = below(&mut r, 1500000000u32);\n    let c2: u32 = below(&mut r, 1500000000u32);\n    let c3: u32 = below(&mut r, 1500000000u32);\n    let c4: u32 = below(&mut r, 1500000000u32);\n    println!(\"{} {} {} {} {}\", a0, a1, a2, a3, a4);\n    println!(\"{} {} {} {} {} {} {} {}\", b0, b1, b2, b3, b4, b5, b6, b7);\n    println!(\"{} {} {} {} {}\", c0, c1, c2, c3, c4);\n    println!(\"{} {} {}\", saturate(5000000000i64), saturate(-5000000000i64), saturate(-5i64));\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "196608 -196608 1 -1\n0 -2 11863296 -2147483648 -1232603\n574152499 1225781293 222541928 780115652 1864079569\n0 1 2 5 3 0 2 4\n611187211 58044803 300086623 99530079 780699963\n2147483647 -2147483648 -5\n"
    );
    let stopped = run(
        "fixed-overflow",
        "mod fixed;\nuse crate::fixed::mul;\nfn main() { println!(\"{}\", mul(2000000000i32, 2000000000i32)); }\n",
    );
    assert_eq!(stopped.status.code(), Some(101), "{stopped:?}");
}

#[test]
fn the_synthetic_sky_repeats_byte_for_byte() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/sky.anu");
    // `anu run` passes no arguments on, so the program is built first.
    let program = std::env::temp_dir().join(format!("anu-sky-{}.exe", std::process::id()));
    let built = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("build")
        .arg(&path)
        .arg(&program)
        .output()
        .expect("build the sky example");
    assert!(built.status.success(), "{built:?}");
    let sky = |arguments: &[&str]| {
        let output = Command::new(&program)
            .args(arguments)
            .output()
            .expect("run the sky example");
        assert!(output.status.success(), "{output:?}");
        assert!(output.stdout.starts_with(b"P5\n64 64\n255\n"));
        assert_eq!(output.stdout.len(), 13 + 64 * 64);
        output.stdout
    };
    let usual = sky(&[]);
    assert_eq!(usual, sky(&["2026", "4", "1"]));
    assert_ne!(usual, sky(&["2027"]));
    // Without the object the stars and the noise stay where they were: a few pixels differ by
    // at most the brightness of the object, and only upwards with it.
    let empty = sky(&["2026", "4", "0"]);
    assert_eq!(empty, sky(&["2026", "0", "1"]));
    assert_ne!(usual, empty);
    assert!(usual.iter().zip(&empty).all(|(a, b)| a >= b && a - b <= 4));
    fs::remove_file(&program).expect("remove the built program");
}

// A built-in with two paths ends in a push that a jump skips to: it must not be folded away.
#[test]
fn the_argument_count_can_be_used_at_once_in_an_expression() {
    let output = run(
        "argument-count",
        "use system::argument_count;\nfn main() {\n    println!(\"{} {}\", argument_count() + 3usize, argument_count() == 0usize);\n    if argument_count() == 0usize { println!(\"none\"); }\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "3 true\nnone\n");
}

// Reference: JPL Horizons gives 10 47 36.07 +11 05 44.2 for 2026-12-29 00:00 UT. The elements
// are approximate, so the program is held to what it computes from them.
#[test]
fn mars_is_where_the_elements_put_it() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/ephemeris/mars.anu");
    // `anu run` passes no arguments on, so the program is built first.
    let program = std::env::temp_dir().join(format!("anu-mars-{}.exe", std::process::id()));
    let built = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("build")
        .arg(&path)
        .arg(&program)
        .output()
        .expect("build the Mars example");
    assert!(built.status.success(), "{built:?}");
    let output = Command::new(&program)
        .args(["2026", "12", "29"])
        .output()
        .expect("run the Mars example");
    fs::remove_file(&program).expect("remove the built program");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "right ascension: 10 h 47 min 35 s\ndeclination: +11 deg 5 min 47 s\ndistance: 9377 / 10000 au\n"
    );
}

#[test]
fn exact_fractions_find_the_calendar_cycles() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/ephemeris/periods.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run the periods example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "synodic months in a tropical year\n12 : 1\n25 : 2\n37 : 3\n99 : 8\n136 : 11\n235 : 19\n4131 : 334\n12628 : 1021\ndays of the year beyond 365\n0 : 1\n1 : 4\n7 : 29\n8 : 33\n31 : 128\n752 : 3105\n4543 : 18758\n9838 : 40621\nEuropa period to Io period\n2 : 1\n275 : 137\n3027 : 1508\n15410 : 7677\n80077 : 39893\n495872 : 247035\n3551181 : 1769138\nGanymede period to Europa period\n2 : 1\n137 : 68\n3153 : 1565\n3290 : 1633\n13023 : 6464\n16313 : 8097\n583978 : 289859\n600291 : 297956\nEarth year to Venus year\n1 : 1\n2 : 1\n3 : 2\n5 : 3\n13 : 8\n382 : 235\n395 : 243\n777 : 478\nSaturn year to Jupiter year\n2 : 1\n5 : 2\n67 : 27\n72 : 29\n283 : 114\n355 : 143\n2413 : 972\n2768 : 1115\nPluto year to Neptune year\n1 : 1\n2 : 1\n3 : 2\n161 : 107\n164 : 109\n2129 : 1415\n4422 : 2939\n37505 : 24927\n"
    );
}

fn run_source(name: &str, source: &str, force_cpu: bool) -> std::process::Output {
    let path = std::env::temp_dir().join(format!("anu-gpu-{}-{name}.anu", std::process::id()));
    std::fs::write(&path, source).expect("write the program");
    let mut command = Command::new(env!("CARGO_BIN_EXE_anu"));
    command.arg("run").arg(&path);
    if force_cpu {
        command.env("ANU_FORCE_CPU", "1");
    }
    let output = command.output().expect("run the program");
    let _ = std::fs::remove_file(&path);
    output
}

const GPU_AGAINST_CPU: &str = r#"use system::xor_u32;
const LIMIT: u32 = 50u32;
fn mix(x: u32) -> u32 {
    let mut sum: u32 = 0u32;
    let mut i = 0u32;
    while i < LIMIT && (sum < 100000u32 || x == 0u32) {
        if i % 3u32 == 0u32 {
            sum += x % 1000u32 + i;
        } else if i % 3u32 == 1u32 || x / (i + 1u32) > 7u32 {
            sum += i * 3u32;
        } else {
            sum -= sum / 7u32;
        }
        let odd: bool = sum % 2u32 != 0u32;
        if !odd && i >= 10u32 {
            sum += 1u32;
        }
        i += 1u32;
    }
    if x % 97u32 == 5u32 {
        return 4294967295u32;
    }
    return sum;
}
fn guard(x: u32) -> u32 {
    let mut r = 0u32;
    if x != 0u32 && 1000000u32 / x > 3u32 {
        r = 1u32;
    }
    if x == 0u32 || 7u32 % x == 0u32 {
        r += 2u32;
    }
    return r;
}
fn main() {
    let mut a = [0u32; 100000];
    let mut b = [0u32; 100000];
    let mut i = 0usize;
    let mut v = 0u32;
    while i < 100000usize {
        a[i] = v;
        b[i] = v;
        v += 1u32;
        i += 1usize;
    }
    let first: bool = system::gpu_map(mix, &mut a);
    let threads = system::parallel_map(mix, &mut b);
    let mut differ = 0u32;
    i = 0usize;
    while i < 100000usize {
        if a[i] != b[i] {
            differ += 1u32;
        }
        i += 1usize;
    }
    let second: bool = system::gpu_map(guard, &mut a);
    let t2 = system::parallel_map(guard, &mut b);
    i = 0usize;
    while i < 100000usize {
        if a[i] != b[i] {
            differ += 1u32;
        }
        i += 1usize;
    }
    let third: bool = xor_u32(&mut a, 5u32);
    println!("{} {} differ={} {} {} {}", first, second, differ, third, a[0], b[0]);
}
"#;

// With a card both runs check its translation; without one they check the fallback.
#[test]
fn gpu_map_gives_the_same_values_as_the_processor() {
    for force_cpu in [false, true] {
        let output = run_source("same", GPU_AGAINST_CPU, force_cpu);
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("differ=0"), "{text}");
        assert!(text.trim_end().ends_with("4 1"), "{text}");
    }
}

#[test]
fn gpu_map_stops_on_overflow_and_division_by_zero() {
    for (name, body, value, message) in [
        ("add", "return x + 4294967290u32;", "100u32", "add overflow"),
        ("sub", "return x - 6u32;", "100u32", "sub overflow"),
        ("mul", "return x * 100000u32;", "100000u32", "mul overflow"),
        ("div", "return 100u32 / x;", "0u32", "divide by zero"),
    ] {
        let source = format!(
            "fn f(x: u32) -> u32 {{\n    {body}\n}}\nfn main() {{\n    let mut a = [5u32; 1000];\n    a[700] = {value};\n    let card: bool = system::gpu_map(f, &mut a);\n    println!(\"{{}} {{}}\", card, a[0]);\n}}\n"
        );
        let output = run_source(name, &source, false);
        assert!(!output.status.success(), "{name}: {output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.contains(message), "{name}: {text}");
    }
}

#[test]
fn gpu_map_refuses_what_the_card_cannot_run() {
    for (name, body) in [
        ("fraction", "return x + 1;"),
        ("call", "return f(x);"),
        ("wide", "let y = 3i64; return x;"),
    ] {
        let source = format!(
            "fn f(x: u32) -> u32 {{\n    {body}\n}}\nfn main() {{\n    let mut a = [5u32; 10];\n    let card: bool = system::gpu_map(f, &mut a);\n    println!(\"{{}}\", card);\n}}\n"
        );
        let output = run_source(name, &source, false);
        assert!(!output.status.success(), "{name}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("not yet supported, line 2")
                || String::from_utf8_lossy(&output.stderr).contains("not yet supported, line 2"),
            "{name}: {output:?}"
        );
    }
}

#[test]
fn a_refusal_is_said_once_and_says_what_to_write_instead() {
    for (name, body, hint) in [
        ("tail", "let n = 4u32;\n    n", "return value;"),
        ("literal", "4u32", "return value;"),
        (
            "divide",
            "let mut n = 8u32;\n    n /= 2u32;\n    return n;",
            "x = x * y;",
        ),
    ] {
        let source = format!(
            "fn f() -> u32 {{\n    {body}\n}}\nfn main() {{\n    println!(\"{{}}\", f());\n}}\n"
        );
        let output = run_source(name, &source, false);
        assert!(!output.status.success(), "{name}: {output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            text.matches("not yet supported").count(),
            1,
            "{name}: {text}"
        );
        assert!(text.contains(hint), "{name}: {text}");
    }
}

#[test]
fn the_smallest_model_checks_its_gradients_and_repeats() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/model.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run the model example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "gradient check: 32 of 32 agree\nafter 0 steps: loss on unseen skies, thousandths: 1776\nspread of each component, thousandths: 134 156 145 126 274 216 223 51\nafter 1500 steps: loss on unseen skies, thousandths: 852\nspread of each component, thousandths: 23 52 59 27 41 34 9 11\n"
    );
}

#[test]
fn every_piece_of_the_sphere_returns_to_its_own_address() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/sphere.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run the sphere example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "pieces 49152 lost 0 sum of heights 0\nlost at the poles 0 at the corners 0\nface 0 pixel 1000 2000: height 24584192 / 50331648, turn 3096 / 32768\nsteps that do not lead back 0; straight ahead returns after 384 to 384 steps\nfrom face 4 piece 10 20, 100 steps ahead: face 0 piece 46 20\n"
    );
}

#[test]
fn the_piece_of_the_sky_is_named_by_the_angles_between_stars() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/stars.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run the star example");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "strangers false: right 98, wrong 0, do not know 2, of them too few stars 2\nstrangers true: right 0, wrong 0, do not know 100, of them too few stars 6\n"
    );
}

#[test]
fn a_fraction_is_added_to_and_subtracted_from_in_place() {
    let source = "fn main() {\n    let mut x = 0.0;\n    let mut i: u32 = 0u32;\n    while i < 4u32 {\n        x += 0.5;\n        i += 1u32;\n    }\n    x -= 0.25;\n    let mut y = 0.1;\n    y += y;\n    let mut many = [0.0; 3];\n    many[1usize] += 0.3;\n    many[1usize] += x;\n    println!(\"{} {} {}\", x, y, many[1usize]);\n}\n";
    let output = run_source("fraction-in-place", source, false);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "7/4 1/5 41/20\n");
}

#[test]
fn the_expert_part_computes_the_known_relations() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/expert.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(&path)
        .output()
        .expect("run the expert example");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    for line in [
        "Ganymede 4:2:1 and Io - 3 Europa + 2 Ganymede = 0, left 0 ppm",
        "Jupiter and Saturn 5:2, score 244848",
        "Inex 358 months, against 388.5 draconic 72",
        "planet 6: 59 years, 2 turns, 57 meetings, adds up true",
        "planet 7: I do not know",
    ] {
        assert!(text.contains(line), "missing {line}: {text}");
    }
}

// Every output element is computed from the whole input: its own place and the far end.
const GPU_READ: &str = r#"use system::usize_from_u32;
fn mix(i: u32, input: &[u32; 1000]) -> u32 {
    let near: u32 = input[usize_from_u32(i)];
    let far: u32 = input[usize_from_u32(999u32 - i)];
    return near * 1000u32 + far;
}
fn main() {
    let mut input = [0u32; 1000];
    let mut output = [0u32; 1000];
    let mut i = 0usize;
    let mut v = 1u32;
    while i < 1000usize {
        input[i] = v;
        v += 1u32;
        i += 1usize;
    }
    let card: bool = system::gpu_map_read(mix, &input, &mut output);
    println!("{} {} {} {}", output[0], output[999], input[0], input[999]);
}
"#;

#[test]
fn gpu_map_read_gives_each_element_the_whole_input() {
    for force_cpu in [false, true] {
        let output = run_source("read", GPU_READ, force_cpu);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "2000 1000001 1 1000\n"
        );
    }
}

#[test]
fn gpu_map_read_stops_on_an_index_outside_the_input() {
    let source = "use system::usize_from_u32;\nfn f(i: u32, input: &[u32; 100]) -> u32 {\n    return input[usize_from_u32(i + 1u32)];\n}\nfn main() {\n    let input = [1u32; 100];\n    let mut output = [0u32; 100];\n    let card: bool = system::gpu_map_read(f, &input, &mut output);\n    println!(\"{} {}\", card, output[0]);\n}\n";
    for force_cpu in [false, true] {
        let output = run_source("read-outside", source, force_cpu);
        assert!(!output.status.success(), "{output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.contains("index out of bounds"), "{text}");
    }
}

#[test]
fn gpu_map_read_computes_signed_numbers_as_the_processor_does() {
    let source = "use system::usize_from_u32;\nfn f(i: u32, input: &[i32; 8]) -> i32 {\n    let x: i32 = input[usize_from_u32(i)];\n    let y: i32 = x * 1000i32 - 7i32;\n    if y < 0i32 {\n        return -(y / 10i32) + y % 10i32;\n    }\n    return y / 10i32 + y % 10i32;\n}\nfn main() {\n    let input = [-3i32, -2i32, -1i32, 0i32, 1i32, 2i32, 3i32, 2000000i32];\n    let mut output = [0i32; 8];\n    let card: bool = system::gpu_map_read(f, &input, &mut output);\n    println!(\"{} {} {} {}\", output[0], output[3], output[6], output[7]);\n}\n";
    for force_cpu in [false, true] {
        let output = run_source("read-signed", source, force_cpu);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "293 -7 302 200000002\n"
        );
    }
    let overflow = source.replace("2000000i32", "3000000i32");
    for force_cpu in [false, true] {
        let output = run_source("read-signed-overflow", &overflow, force_cpu);
        assert!(!output.status.success(), "{output:?}");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(text.contains("mul overflow"), "{text}");
    }
}

// The card keeps its context between calls: many calls, two kernels and both kinds of map.
#[test]
fn gpu_calls_one_after_another_give_the_same_values_as_the_processor() {
    let source = "use system::usize_from_u32;\nfn step(x: u32) -> u32 {\n    return x + 1u32;\n}\nfn twice(i: u32, input: &[u32; 100]) -> u32 {\n    return input[usize_from_u32(i)] * 2u32;\n}\nfn main() {\n    let mut a = [0u32; 100];\n    let mut b = [0u32; 100];\n    let mut k = 0u32;\n    while k < 20u32 {\n        let first: bool = system::gpu_map(step, &mut a);\n        let second: bool = system::gpu_map_read(twice, &a, &mut b);\n        k += 1u32;\n    }\n    println!(\"{} {}\", a[99], b[99]);\n}\n";
    for force_cpu in [false, true] {
        let output = run_source("many-calls", source, force_cpu);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "20 40\n");
    }
}

// Only the pieces of the input that changed are sent again: change one element here and there,
// at piece borders and in the last piece, and every output must still follow the whole input.
#[test]
fn gpu_map_read_sees_every_change_of_its_input_between_calls() {
    let source = "use system::usize_from_u32;\nfn copy(i: u32, input: &[u32; 50000]) -> u32 {\n    return input[usize_from_u32(i)];\n}\nfn main() {\n    let mut input = [1u32; 50000];\n    let mut output = [0u32; 50000];\n    let places: [usize; 8] = [0usize, 16383usize, 16384usize, 32767usize, 32768usize, 49999usize, 7usize, 7usize];\n    let mut total = 0u32;\n    let mut round = 0usize;\n    while round < 8usize {\n        input[places[round]] += 3u32;\n        let card: bool = system::gpu_map_read(copy, &input, &mut output);\n        let again: bool = system::gpu_map_read(copy, &input, &mut output);\n        let mut i = 0usize;\n        while i < 50000usize {\n            total = (total + output[i] * (u32::from(1u8) + 1u32)) % 1000003u32;\n            i += 1usize;\n        }\n        round += 1usize;\n    }\n    println!(\"{} {} {} {}\", total, output[0], output[7], output[49999]);\n}\n";
    let mut seen = Vec::new();
    for force_cpu in [true, false] {
        let output = run_source("changes", source, force_cpu);
        assert!(output.status.success(), "{output:?}");
        seen.push(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    assert!(seen[0].ends_with(" 4 7 4\n"), "{}", seen[0]);
    assert_eq!(seen[0], seen[1]);
}

// x += y, x -= y and signed division by a power of two have short machine forms of their own:
// their results must be those of the long forms, and an overflow must still stop the program.
#[test]
fn short_forms_give_the_results_of_the_long_ones() {
    let source = "fn main() {\n    let mut bad = 0u32;\n    let mut x = -70000i64;\n    while x <= 70000i64 {\n        let sixteen: i64 = 8i64 + 8i64;\n        let k: i64 = 500i64 + 524i64 - 0i64;\n        let one: i64 = 2i64 - 1i64;\n        if x / 16i64 != x / sixteen { bad += 1u32; }\n        if x % 1024i64 != x % k { bad += 1u32; }\n        if x / 1i64 != x / one || x % 1i64 != 0i64 { bad += 1u32; }\n        x += 7i64;\n    }\n    let low: i32 = -2147483647i32 - 1i32;\n    let four: i32 = 2i32 + 2i32;\n    let n: i32 = -13i32;\n    if low / 4i32 != low / four || low % 4i32 != 0i32 || n / 4i32 != -3i32 || n % 4i32 != -1i32 { bad += 1u32; }\n    let mut a = [10u32; 2];\n    a[1] += 5u32;\n    a[0] -= 10u32;\n    let mut w: usize = 3usize;\n    w += 4usize;\n    println!(\"{} {} {} {}\", bad, a[0], a[1], w);\n}\n";
    let output = run_source("short_forms", source, true);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "0 0 15 7\n");
    for body in [
        "let mut a = 4294967295u32; a += 1u32; println!(\"{}\", a);",
        "let mut a = 0u32; a -= 1u32; println!(\"{}\", a);",
        "let mut a = 2147483647i32; a += 1i32; println!(\"{}\", a);",
        "let mut a = [0usize; 1]; a[0] -= 1usize; println!(\"{}\", a[0]);",
    ] {
        let output = run_source(
            "short_overflow",
            &format!("fn main() {{\n    {body}\n}}\n"),
            true,
        );
        assert!(!output.status.success(), "{body}: {output:?}");
        assert!(output.stdout.is_empty(), "{body}: {output:?}");
    }
}

// A shorter output asks only for the first results: f still sees the whole input, the rest of
// the input is not computed, and a second site with its own length keeps its own count.
#[test]
fn gpu_map_read_fills_a_shorter_output() {
    let source = "use system::usize_from_u32;\nfn ahead(i: u32, input: &[u32; 40000]) -> u32 {\n    return input[usize_from_u32(i + 30000u32)] + i;\n}\nfn main() {\n    let mut input = [1u32; 40000];\n    let mut short = [9u32; 700];\n    let mut long = [9u32; 10000];\n    let mut total = 0u32;\n    let mut round = 0u32;\n    while round < 3u32 {\n        input[30699] += 1u32;\n        input[39999] += 2u32;\n        let a: bool = system::gpu_map_read(ahead, &input, &mut short);\n        let b: bool = system::gpu_map_read(ahead, &input, &mut long);\n        total += short[699] + long[9999];\n        round += 1u32;\n    }\n    println!(\"{} {} {}\", total, short[0], long[699]);\n}\n";
    let mut seen = Vec::new();
    for force_cpu in [true, false] {
        let output = run_source("shorter", source, force_cpu);
        assert!(output.status.success(), "{output:?}");
        seen.push(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    assert_eq!(seen[0], "32118 1 703\n");
    assert_eq!(seen[0], seen[1]);
}

// An element is addressed with one instruction for sizes 1, 2, 4 and 8 and with a product for
// the others; the index may be a constant, a local or a sum. Past the end the program stops.
#[test]
fn every_element_size_is_indexed_right_and_the_end_is_guarded() {
    let source = "struct Three {\n    a: u32,\n    b: u32,\n    c: u32,\n}\nfn main() {\n    let mut x = [0u8; 5];\n    let mut y = [0u16; 5];\n    let mut z = [0u32; 5];\n    let mut w = [0i64; 5];\n    let one = Three { a: 1u32, b: 2u32, c: 3u32 };\n    let mut t = [one, one, one, one, one];\n    let mut i = 0usize;\n    while i < 4usize {\n        x[i + 1usize] = 10u8;\n        y[i + 1usize] = 20u16;\n        z[i + 1usize] = 30u32;\n        w[i + 1usize] = -40i64;\n        t[i + 1usize].c += 4u32;\n        i += 1usize;\n    }\n    i = 4usize;\n    println!(\"{} {} {} {} {} {} {}\", x[0], x[i], y[i], z[4usize], w[i], t[i].c, t[0].c + t[1].a);\n}\n";
    let output = run_source("element_sizes", source, true);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0 10 20 30 -40 7 4\n"
    );
    for kind in ["u8", "u16", "u32", "u64"] {
        let kind = if kind == "u64" { "i64" } else { kind };
        let source = format!(
            "fn main() {{\n    let a = [1{kind}; 5];\n    let mut i = 2usize;\n    i += 3usize;\n    println!(\"{{}}\", a[i]);\n}}\n"
        );
        let output = run_source("element_end", &source, true);
        assert!(!output.status.success(), "{kind}: {output:?}");
        assert!(output.stdout.is_empty(), "{kind}: {output:?}");
    }
}

// The learner names a place that surprised it: a bright point put on a dim, grainy sky is named
// where it was put, a second one too, the brighter first, and the same sky without them is not.
#[test]
fn the_learner_names_a_bright_point_put_on_a_dim_sky() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let program = std::env::temp_dir().join(format!("anu_places_{}.exe", std::process::id()));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/learn-gpu.anu");
    let built = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("build")
        .arg(&source)
        .arg(&program)
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let mut seed = 1u32;
    let mut sky: Vec<u8> = (0..10 * 36864)
        .map(|_| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            40 + ((seed >> 16) % 8) as u8
        })
        .collect();
    // Four lessons, four images for the limit, two for the exam; only the last has the points.
    sky[9 * 36864 + 50 * 192 + 100] = 250;
    sky[9 * 36864 + 170 * 192 + 20] = 200;
    let mut child = Command::new(&program)
        .args(["1", "16", "4", "8", "0", "40", "4"])
        .env("ANU_FORCE_CPU", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&sky).unwrap();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_file(&program);
    let text = String::from_utf8_lossy(&output.stdout);
    let named: Vec<&str> = text.lines().filter(|l| l.starts_with("at ")).collect();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(named.len(), 2, "{text}");
    assert!(named[0].starts_with("at 1 100 50 "), "{text}");
    assert!(named[1].starts_with("at 1 20 170 "), "{text}");
}

// crop.anu takes the middle of each picture of a stream and turns measured values into bytes.
#[test]
fn the_middle_of_each_camera_picture_becomes_bytes() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let program = std::env::temp_dir().join(format!("anu_crop_{}.exe", std::process::id()));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/zdohad/crop.anu");
    let built = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("build")
        .arg(&source)
        .arg(&program)
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    // Two pictures of 194 x 193 points; the middle starts in column 1 of row 0.
    let mut input = Vec::new();
    for picture in 0..2u32 {
        for y in 0..193u32 {
            for x in 0..194u32 {
                let measured: u32 = match (x, y) {
                    (1, 0) => 1000,
                    (2, 0) => 1008 + 8 * picture,
                    (3, 0) => 65535,
                    (4, 0) => 0,
                    _ => 1000,
                };
                input.extend_from_slice(&((measured as i32 - 32768) as i16).to_be_bytes());
            }
        }
    }
    let mut child = Command::new(&program)
        .args(["194", "193", "1000", "8"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(&input).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    let _ = std::fs::remove_file(&program);
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(output.stdout.len(), 2 * 36864);
    assert_eq!(output.stdout[..5], [40, 41, 255, 0, 40]);
    assert_eq!(output.stdout[36864..36866], [40, 42]);
}

#[test]
fn parallel_each_gives_every_part_what_one_core_would() {
    let program = |input: &str, step: &str| {
        format!(
            "struct Shared {{ base: i64 }}\n#[derive(Clone, Copy)]\nstruct Part {{ sum: i64, w: [i64; 100] }}\nfn work(i: u32, s: &Shared, p: &mut Part) {{\n    let mut n: usize = 0usize;\n    while n < 100usize {{ p.w[n] = s.base + i64::from(i) + p.sum; n += 1usize; }}\n    p.sum += {step};\n}}\nfn main() {{\n    let mut s = Shared {{ base: 0i64 }};\n    let mut parts: [Part; 9] = [Part {{ sum: 0i64, w: [0i64; 100] }}; 9];\n    let mut turn: i64 = 0i64;\n    while turn < 200i64 {{\n        s.base = turn % 5i64;\n        system::parallel_each(work, {input}, &mut parts);\n        let mut i: usize = 0usize;\n        while i < 9usize {{ parts[i].sum = parts[i].sum % 1000i64; i += 1usize; }}\n        turn += 1i64;\n    }}\n    println!(\"{{}} {{}} {{}}\", parts[0].sum, parts[5].w[99], parts[8].sum);\n}}\n"
        )
    };
    let output = run("parallel-each", &program("&s", "p.w[99]"));
    assert!(output.status.success(), "{output:?}");
    // The same sums worked out apart from Anu.
    let mut sum = [0i64; 9];
    let mut last = [0i64; 9];
    for turn in 0..200i64 {
        for (i, (sum, last)) in sum.iter_mut().zip(last.iter_mut()).enumerate() {
            *last = turn % 5 + i as i64 + *sum;
            *sum = (*sum + *last) % 1000;
        }
    }
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{} {} {}\n", sum[0], last[5], sum[8])
    );
    let stopped = run(
        "parallel-each-stop",
        &program("&s", "9223372036854775807i64"),
    );
    assert_eq!(stopped.status.code(), Some(101), "{stopped:?}");
    // What the threads read may not be what they write.
    let aliased = run(
        "parallel-each-alias",
        "struct Part { sum: i64 }\nstruct Shared { parts: [Part; 2] }\nfn work(i: u32, s: &Shared, p: &mut Part) {\n    p.sum += s.parts[0].sum + i64::from(i);\n}\nfn main() {\n    let mut s = Shared { parts: [Part { sum: 0i64 }, Part { sum: 0i64 }] };\n    system::parallel_each(work, &s, &mut s.parts);\n}\n",
    );
    assert!(!aliased.status.success(), "{aliased:?}");
}

#[test]
fn one_call_does_not_borrow_to_change_what_it_also_uses() {
    let program = |call: &str| {
        format!(
            "struct P {{ a: i64, b: i64 }}\nstruct S {{ p: P, q: P }}\nfn two(x: &mut P, y: &P) {{ x.a += y.a; }}\nfn one(x: &mut P, v: i64) {{ x.a += v; }}\nfn swapped(v: i64, x: &mut P) {{ x.a += v; }}\nfn get(x: &mut P) -> i64 {{ return x.a; }}\nfn main() {{\n    let mut s = S {{ p: P {{ a: 1i64, b: 2i64 }}, q: P {{ a: 3i64, b: 4i64 }} }};\n    {call}\n    println!(\"{{}} {{}}\", s.p.a, s.q.a);\n}}\n"
        )
    };
    // Rust accepts these: places side by side, a value read before the borrow, a borrow that has ended.
    let good = run(
        "borrow-apart",
        &program(
            "two(&mut s.p, &s.q);\n    swapped(s.p.a, &mut s.p);\n    one(&mut s.p, s.q.a);\n    one(&mut s.q, get(&mut s.p));",
        ),
    );
    assert!(good.status.success(), "{good:?}");
    assert_eq!(String::from_utf8_lossy(&good.stdout), "11 14\n");
    for (name, call) in [
        ("borrow-read", "one(&mut s.p, s.p.a);"),
        ("borrow-both", "two(&mut s.p, &s.p);"),
        ("borrow-nested", "one(&mut s.p, get(&mut s.p));"),
    ] {
        let output = run(name, &program(call));
        assert!(!output.status.success(), "{name}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("borrowed twice in one call, line 9"),
            "{name}: {output:?}"
        );
    }
}

#[test]
fn an_index_out_of_range_says_where_and_what() {
    for (index, shown) in [
        ("4usize", "4"),
        ("18446744073709551615usize", "18446744073709551615"),
    ] {
        let output = run(
            "index-stop",
            &format!(
                "fn pick(a: &[u32; 4], i: usize) -> u32 {{\n    return a[i];\n}}\nfn main() {{\n    let a = [5u32; 4];\n    println!(\"{{}}\", pick(&a, 3usize));\n    println!(\"{{}}\", pick(&a, {index}));\n}}\n"
            ),
        );
        assert_eq!(output.status.code(), Some(101), "{output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "5\n");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!(
                "panicked: index out of bounds, line 2, index {shown}, length 4\n\
                 do: check the index before use, as in `while i < n`. Wirth would say: count from zero and stop before the end.\n"
            )
        );
    }
}

#[test]
fn the_bounds_of_the_integer_types_have_their_names() {
    let output = run(
        "type-bounds",
        "const TOP: i64 = i64::MAX;\nconst LOW: i32 = i32::MIN;\nfn main() {\n    println!(\"{} {} {} {}\", u8::MAX, i8::MIN, u16::MAX, u32::MAX);\n    println!(\"{} {} {}\", u64::MAX, TOP, i64::MIN);\n    println!(\"{} {}\", LOW, i16::MAX - 1i16);\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "255 -128 65535 4294967295\n18446744073709551615 9223372036854775807 -9223372036854775808\n-2147483648 32766\n"
    );
}

#[test]
fn gravity_keeps_momentum_and_runs_back_to_the_start() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/physics/orbit.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(path)
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 11, "{text}");
    for momentum in lines.iter().take(10).skip(1).step_by(2) {
        assert_eq!(*momentum, "momentum 0 0", "{text}");
    }
    assert_eq!(lines[10], "back at the start: true", "{text}");
    assert_ne!(lines[0], lines[8], "the planets must have moved: {text}");
}

#[test]
fn gravity_takes_a_product_of_two_gm_wider_than_i64() {
    let program = |gm: &str, steps: &str| {
        format!(
            "mod gravity;\nuse crate::gravity::Sky;\nuse crate::gravity::empty;\nuse crate::gravity::add;\nuse crate::gravity::step;\nuse crate::gravity::x_of;\nuse crate::gravity::momentum_x;\nfn main() {{\n    let mut s = empty();\n    let a = add(&mut s, {gm}i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);\n    let b = add(&mut s, {gm}i64, 10000000000000i64, 0i64, 0i64, 0i64, 0i64, 0i64);\n    let mut i: u32 = 0u32;\n    while i < {steps}u32 {{ step(&mut s); i += 1u32; }}\n    println!(\"{{}} {{}} {{}}\", x_of(&s, 0usize), x_of(&s, 1usize), momentum_x(&s));\n}}\n"
        )
    };
    // Two bodies at rest fall together. By the law each moves 500 in the first run.
    let small = run("gravity-small", &program("1000000000", "10000"));
    assert!(small.status.success(), "{small:?}");
    assert_eq!(String::from_utf8_lossy(&small.stdout), "500 9999499 0\n");
    // Here the product of the two GM is 25 * 10^30. rustc gives the same numbers.
    let wide = run("gravity-wide", &program("5000000000000000", "20"));
    assert!(wide.status.success(), "{wide:?}");
    assert_eq!(String::from_utf8_lossy(&wide.stdout), "10006 9989993 0\n");
}

#[test]
fn gravity_turns_the_earth_round_the_sun_in_a_year() {
    // 52598 steps of 600 s are 365.264 days; the sidereal year is 365.256.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/physics/earth.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(path)
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "month 3898 steps, year 52598 steps of 600 seconds\n"
    );
}

#[test]
fn light_keeps_the_exact_speed_of_the_si() {
    let output = run(
        "light",
        "mod si;\nuse crate::si::SPEED_OF_LIGHT;\nuse crate::si::gigahertz;\nuse crate::si::picometres;\nuse crate::si::light_milliseconds;\nfn main() {\n    println!(\"{} {} {} {}\", SPEED_OF_LIGHT, gigahertz(500000i64), picometres(540000i64), light_milliseconds(149597870i64));\n    println!(\"{}\", 299792458 / 540000000000000);\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    // Green of 500 nm, the light of 540 THz, and the way from the Sun; then an exact fraction.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "299792458 599584 555171 499004\n149896229/270000000000000\n"
    );
}

#[test]
fn gravity_step_is_of_the_fourth_order_in_any_plane() {
    // The same stretch of an elongated orbit, cut into steps k times finer. The second body
    // starts either along y or along z: the numbers must be the same.
    let place = |k: u64, up: bool| -> (i64, i64) {
        let speed = 160000000000u64 / k;
        let (vy, vz, other) = if up {
            (0, speed, "z_of")
        } else {
            (speed, 0, "y_of")
        };
        let source = format!(
            "mod gravity;\nuse crate::gravity::Sky;\nuse crate::gravity::empty;\nuse crate::gravity::add;\nuse crate::gravity::step;\nuse crate::gravity::x_of;\nuse crate::gravity::{other};\nfn main() {{\n    let mut s = empty();\n    let sun = add(&mut s, {}i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);\n    let p = add(&mut s, {}i64, 1000000000000i64, 0i64, 0i64, 0i64, {vy}i64, {vz}i64);\n    let mut i: u32 = 0u32;\n    while i < {}u32 {{ step(&mut s); i += 1u32; }}\n    println!(\"{{}} {{}}\", x_of(&s, p) - x_of(&s, sun), {other}(&s, p) - {other}(&s, sun));\n}}\n",
            40960000000000000u64 / k / k,
            10240000u64 / k / k,
            100 * k
        );
        let output = run(&format!("gravity-order-{k}-{up}"), &source);
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        let mut numbers = text
            .split_whitespace()
            .map(|word| word.parse::<i64>().expect("number"));
        (numbers.next().expect("x"), numbers.next().expect("other"))
    };
    let truth = place(32, false);
    let off = |at: (i64, i64)| (at.0 - truth.0).abs() + (at.1 - truth.1).abs();
    let (coarse, fine) = (off(place(2, false)), off(place(4, false)));
    // Halving the step must cut the error far more than the four times of a second-order step.
    assert!(coarse > 8 * fine, "{coarse} {fine}");
    assert_eq!(place(4, true), place(4, false));
}

#[test]
fn gravity_sees_a_body_where_its_light_left_it() {
    // Light from the Sun takes 499 s, 0.83 of a 600 s step; the Earth goes 14862 km meanwhile.
    // Lyman-alpha, 121.567 nm, sent from z = 11 arrives at 1458.804 nm.
    let output = run(
        "gravity-light",
        "mod gravity;\nmod si;\nuse crate::gravity::Sky;\nuse crate::gravity::Way;\nuse crate::gravity::empty;\nuse crate::gravity::add;\nuse crate::gravity::seen;\nuse crate::si::redshifted;\nfn main() {\n    let mut s = empty();\n    let sun = add(&mut s, 47776478414860591i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);\n    let earth = add(&mut s, 143496156783i64, 149598023000000i64, 0i64, 0i64, 0i64, 17870845000i64, 0i64);\n    let way = seen(&s, sun, earth, 179875475i64);\n    println!(\"{} {} {}\", way.x, way.y, way.z);\n    println!(\"{} {}\", redshifted(121567i64, 11000000i64), redshifted(500000i64, 0i64));\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "149598023 -14862 0\n1458804 500000\n"
    );
}

#[test]
fn siddhanta_periods_and_epoch_against_modern_values() {
    // The synodic month of the Surya Siddhanta is 0.031 parts per million short of the modern one.
    let periods = run(
        "siddhanta-check",
        include_str!("../examples/siddhanta/check.anu"),
    );
    assert!(periods.status.success(), "{periods:?}");
    assert!(
        String::from_utf8_lossy(&periods.stdout)
            .contains("synodic month\n    period off, parts per million: -0.031\n")
    );
    let epoch = run(
        "siddhanta-epoch",
        include_str!("../examples/siddhanta/epoch.anu"),
    );
    assert!(epoch.status.success(), "{epoch:?}");
    assert_eq!(
        String::from_utf8_lossy(&epoch.stdout),
        "mean Sun, longitude from the equinox of 2000: 12\nMercury -32\nVenus 34\nMars -11\nJupiter 17\nSaturn -20\n"
    );
}

#[test]
fn system_gcd_divides_two_whole_numbers() {
    let output = run(
        "gcd",
        "use system::gcd;\nfn main() {\n    println!(\"{} {} {}\", gcd(1577917828i64, 57753336i64), gcd(-12i64, 18i64), gcd(7i64, 0i64));\n    println!(\"{} {} {}\", gcd(0i64, 0i64), gcd(i64::MIN, -1i64), gcd(i64::MIN, 6i64));\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "4 6 7\n0 1 2\n");
}

#[test]
fn gravity_flattened_earth_bends_the_path_of_the_moon_and_runs_back() {
    // The Moon on a tilted circle, in units of 1/15000000 au and steps of 1/16 day: with the
    // Earth flattened it ends elsewhere, the momentum stays, and back() returns to the start.
    let output = run(
        "gravity-oblate",
        "mod gravity;\nuse crate::gravity::Sky;\nuse crate::gravity::empty;\nuse crate::gravity::add;\nuse crate::gravity::oblate;\nuse crate::gravity::step;\nuse crate::gravity::back;\nuse crate::gravity::same;\nuse crate::gravity::y_of;\nuse crate::gravity::momentum_z;\nfn start(shape: i64) -> Sky {\n    let mut s = empty();\n    let earth = add(&mut s, 1569000000i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);\n    let moon = add(&mut s, 19300000i64, 38545000000i64, 0i64, 0i64, 0i64, 180000000i64, 90000000i64);\n    oblate(&mut s, earth, moon, shape);\n    return s;\n}\nfn main() {\n    let mut round = start(0i64);\n    let mut flat = start(664i64);\n    let first = start(664i64);\n    let mut n: u32 = 0u32;\n    while n < 20000u32 {\n        step(&mut round);\n        step(&mut flat);\n        n += 1u32;\n    }\n    println!(\"{} {} {}\", y_of(&round, 1usize), y_of(&flat, 1usize), momentum_z(&flat) == momentum_z(&first));\n    while n > 0u32 {\n        back(&mut flat);\n        n = n - 1u32;\n    }\n    println!(\"{}\", same(&flat, &first));\n}\n",
    );
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let first: Vec<&str> = text.lines().next().unwrap().split(' ').collect();
    assert_ne!(first[0], first[1], "{text}");
    assert_eq!(first[2], "true", "{text}");
    assert_eq!(text.lines().nth(1), Some("true"), "{text}");
}

#[test]
fn siddhanta_mean_planets_never_all_meet() {
    let output = run(
        "siddhanta-parade",
        include_str!("../examples/siddhanta/parade.anu"),
    );
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("year 2000, arc 33999 thousandths"), "{text}");
    assert!(
        text.ends_with(
            "narrowest of all: year 233, arc 22237\nat the start of the Kali yuga: arc 67516\n"
        ),
        "{text}"
    );
}

#[test]
fn siddhanta_epicycles_and_sines_against_modern_values() {
    let output = run(
        "siddhanta-ratios",
        include_str!("../examples/siddhanta/ratios.anu"),
    );
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("  Venus\n    text 0.725, measured 0.723\n      off +0.2 %\n"),
        "{text}"
    );
    assert!(
        text.contains("19 of 24 are the nearest whole number"),
        "{text}"
    );
}

#[test]
fn system_times_over_keeps_the_whole_product() {
    // The product is wider than i64; halves go away from zero; a quotient that does not fit stops.
    let output = run(
        "times-over",
        "use system::times_over;\nfn main() {\n    println!(\"{} {} {}\", times_over(i64::MAX, 1000000000i64, 2000000000i64), times_over(5i64, 1i64, 2i64), times_over(-5i64, 1i64, 2i64));\n    println!(\"{} {}\", times_over(i64::MIN, 1i64, 1i64), times_over(i64::MAX, 2i64, -2i64));\n    println!(\"{}\", times_over(i64::MIN, -1i64, 1i64));\n}\n",
    );
    assert!(!output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "4611686018427387904 3 -3\n-9223372036854775808 -9223372036854775807\n"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("mul overflow"),
        "{output:?}"
    );
}

#[test]
fn modules_may_have_functions_of_the_same_name() {
    // A private half in a module and a half in the program are two functions; a fraction_add of
    // the program does not take over the arithmetic of fractions.
    let module = "mod small {\n    fn half(a: i64) -> i64 { return a / 2i64; }\n    pub fn quarter(a: i64) -> i64 { return half(half(a)); }\n}\n";
    let output = run(
        "same-name",
        &format!(
            "{module}fn half(a: i64) -> i64 {{ return a / 2i64 + 100i64; }}\nfn fraction_add(a: i64) -> i64 {{ return a; }}\nfn main() {{\n    println!(\"{{}} {{}} {{}}\", half(8i64), small::quarter(8i64), 1 / 3 + 1 / 6);\n    println!(\"{{}}\", fraction_add(5i64));\n}}\n"
        ),
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "104 2 1/2\n5\n");
    // A function beside an import of the same name is refused, and a private one stays private.
    for (name, rest) in [
        (
            "beside-use",
            "use crate::small::quarter;\nfn quarter(a: i64) -> i64 { return a; }\nfn main() { println!(\"{}\", quarter(8i64)); }\n",
        ),
        (
            "private",
            "fn main() { println!(\"{}\", small::half(8i64)); }\n",
        ),
    ] {
        let output = run(name, &format!("{module}{rest}"));
        assert!(!output.status.success(), "{name}: {output:?}");
    }
}

#[test]
fn gravity_with_relativity_goes_back_to_the_bit_and_keeps_momentum() {
    // A heavy body, a planet around it and a moon around the planet, with a made-up slow light so
    // that the term is large: the pair pulls weaker, back() still undoes step() exactly.
    let engine =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("lib/gravity.anu"))
            .expect("gravity library");
    let source = format!(
        "mod gravity {{\n{engine}}}\nuse crate::gravity::Sky;\nuse crate::gravity::empty;\nuse crate::gravity::add;\nuse crate::gravity::step;\nuse crate::gravity::back;\nuse crate::gravity::same;\nuse crate::gravity::relativity;\nuse crate::gravity::x_of;\nuse crate::gravity::momentum_x;\nfn start(light: i64) -> Sky {{\n    let mut s = empty();\n    let sun = add(&mut s, 40000000000000i64, 0, 0, 0, 0, 0, 0);\n    let earth = add(&mut s, 100000000i64, 100000000000000, 0, 0, 0, 20000000000, 0);\n    let moon = add(&mut s, 1000000i64, 100010000000000, 0, 0, 0, 20100000000, 0);\n    if light > 0i64 {{ relativity(&mut s, sun, earth, moon, light); }}\n    return s;\n}}\nfn main() {{\n    let mut s = start(100000i64);\n    let mut plain = start(0i64);\n    let first = start(100000i64);\n    let momentum = momentum_x(&s);\n    let mut i = 0u32;\n    while i < 1000u32 {{ step(&mut s); step(&mut plain); i += 1u32; }}\n    println!(\"{{}} {{}}\", x_of(&s, 2usize) != x_of(&plain, 2usize), momentum_x(&s) == momentum);\n    while i > 0u32 {{ back(&mut s); i -= 1u32; }}\n    println!(\"{{}}\", same(&s, &first));\n}}\n"
    );
    let output = run("relativity", &source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "true true\ntrue\n");
}

#[test]
fn a_century_of_the_moon_stays_where_horizons_has_it() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/physics/century.anu");
    let output = Command::new(env!("CARGO_BIN_EXE_anu"))
        .arg("run")
        .arg(path)
        .output()
        .expect("run anu");
    assert!(output.status.success(), "{output:?}");
    // 1.14 minutes of arc from JPL Horizons on 1.1.2000, as examples/zdohad/wander-check.sh counts.
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("36524 4 -170689466 887256266 384934466\n"),
        "{output:?}"
    );
}

#[test]
fn exact_time_goes_to_utc_and_back_through_every_leap_second() {
    // Every day of 1972..2199 at its first and last second, three seconds around every leap second
    // there was, and the known moments: the GPS epoch and J2000.
    let source = r#"mod time;
use crate::time::Utc;
use crate::time::at;
use crate::time::after;
use crate::time::between;
use crate::time::from_utc;
use crate::time::to_utc;
use crate::time::gps;
use crate::time::terrestrial;
use crate::time::known;
use crate::time::posix;

fn main() {
    let noon = Utc { year: 2000i64, month: 1i64, day: 1i64, hour: 12i64, minute: 0i64, second: 0i64, atto: 0i64 };
    let j2000 = from_utc(&noon);
    assert!(posix(&j2000) == 946728000i64);
    let first_day = Utc { year: 1972i64, month: 1i64, day: 1i64, hour: 0i64, minute: 0i64, second: 0i64, atto: 0i64 };
    let mut t = from_utc(&first_day);
    let last_day = Utc { year: 2200i64, month: 1i64, day: 1i64, hour: 0i64, minute: 0i64, second: 0i64, atto: 0i64 };
    let end = from_utc(&last_day);
    let mut days = 0u32;
    let mut leaps = 0u32;
    let mut wrong = 0u32;
    while t.seconds < end.seconds {
        // The last second of this day is 23:59:59, or 23:59:60 and then the next day.
        let mut last = after(&t, 86399i64, 0i64);
        let mut u = to_utc(&last);
        let one = after(&last, 1i64, 0i64);
        let after_it = to_utc(&one);
        if after_it.second == 60i64 {
            last = after(&last, 1i64, 0i64);
            u = to_utc(&last);
            leaps += 1u32;
        }
        let first = to_utc(&t);
        let beyond = after(&last, 1i64, 0i64);
        let next = to_utc(&beyond);
        if first.hour != 0i64 || first.minute != 0i64 || first.second != 0i64 || u.day != first.day
            || u.hour != 23i64 || u.minute != 59i64 || next.hour != 0i64 || next.day == first.day {
            wrong += 1u32;
        }
        let again = from_utc(&first);
        let again_last = from_utc(&u);
        if again.seconds != t.seconds || again_last.seconds != last.seconds {
            wrong += 1u32;
        }
        t = after(&last, 1i64, 0i64);
        days += 1u32;
    }
    println!("{} days, {} leap seconds, {} wrong", days, leaps, wrong);
    let sixth = Utc { year: 1980i64, month: 1i64, day: 6i64, hour: 0i64, minute: 0i64, second: 0i64, atto: 0i64 };
    let start = from_utc(&sixth);
    let of_gps = gps(&start);
    println!("{} {}", start.seconds, of_gps.seconds);
    let noon = Utc { year: 2000i64, month: 1i64, day: 1i64, hour: 11i64, minute: 58i64, second: 55i64, atto: 816000000000000000i64 };
    let moment = from_utc(&noon);
    let j2000 = terrestrial(&moment);
    println!("{} {}", j2000.seconds, j2000.atto);
    let ten = at(10i64, 0i64);
    let nine = at(9i64, 500000000000000000i64);
    let back = between(&ten, &nine);
    println!("{} {}", back.seconds, back.atto);
    let before = known(&start);
    let beyond = known(&end);
    println!("{} {}", before, beyond);
}
"#;
    let output = run("exact-time", source);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "83276 days, 27 leap seconds, 0 wrong\n315964819 0\n946728000 0\n-1 500000000000000000\ntrue false\n"
    );
    // A leap second that never was stops the program.
    let never = "mod time;\nuse crate::time::Utc;\nuse crate::time::from_utc;\nfn main() {\n    let u = Utc { year: 2026i64, month: 12i64, day: 31i64, hour: 23i64, minute: 59i64, second: 60i64, atto: 0i64 };\n    let t = from_utc(&u);\n    println!(\"{}\", t.seconds);\n}\n";
    let output = run("no-leap", never);
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn the_built_in_clock_tells_the_time_of_the_computer() {
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after 1970")
            .as_nanos()
    };
    let before = now();
    let output = run(
        "clock",
        "mod time;\nuse crate::time::now;\nuse system::clock;\nfn main() { let a: i64 = clock(); let t = now(); let b: i64 = clock(); println!(\"{}\", a); println!(\"{}\", t.seconds - a / 1000000000i64); println!(\"{}\", b >= a); }\n",
    );
    let after = now();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let mut lines = text.lines();
    let told: u128 = lines.next().expect("the clock").parse().expect("a number");
    // The clock may be set between two readings, but not by a minute.
    let minute = 60_000_000_000_u128;
    assert!(told + minute > before && told < after + minute, "{told}");
    // TAI is 37 whole seconds ahead of UTC; the second may turn between the two readings.
    let ahead = lines.next().expect("TAI less UTC");
    assert!(ahead == "37" || ahead == "38", "{ahead}");
    assert_eq!(lines.next(), Some("true"));
}

#[test]
fn a_system_procedure_is_known_by_its_whole_name() {
    // Names as long as those of real procedures and with the same first letter.
    for name in [
        "randomness",
        "warp_speeds_",
        "heapbalanced",
        "hello_you",
        "i31_from_i64",
    ] {
        let output = run(
            name,
            &format!(
                "use system::read_stdin;\nfn main() {{ let mut buf = [0u8; 524288]; let n = system::{name}(&mut buf); println!(\"{{}}\", n); }}\n"
            ),
        );
        assert!(!output.status.success(), "{name}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("not yet supported"),
            "{name}: {output:?}"
        );
    }
}
