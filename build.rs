//! Prepare the Anu compiler and system module for Cargo.
use std::{env, fs, path::PathBuf};

fn main() {
    let source = fs::read_to_string("language/compiler.anu").expect("language/compiler.anu");
    let system = fs::read_to_string("language/system.anu").expect("language/system.anu");
    let system = system.replace("    #![dialect(Rust)]", "");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("compiler.rs");
    fs::write(out, source + "\n" + &system).expect("compiler.rs");

    // Compiler tables use the stack; the default Windows stack is too small.
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }

    println!("cargo:rerun-if-changed=language/compiler.anu");
    println!("cargo:rerun-if-changed=language/system.anu");
}
