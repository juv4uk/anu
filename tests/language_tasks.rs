//! Regression tests for the language tasks #750 to #753.

use std::fs;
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
