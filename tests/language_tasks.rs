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
