//! Prepare the Anu compiler and system module for Cargo.
use std::{env, fs, path::PathBuf};

fn main() {
    let source = fs::read_to_string("language/compiler.anu").expect("language/compiler.anu");
    let cli = fs::read_to_string("language/cli.anu").expect("language/cli.anu");
    let cli_system =
        fs::read_to_string("language/cli-system.anu").expect("language/cli-system.anu");
    let system = fs::read_to_string("language/system.anu").expect("language/system.anu");
    let cli_system = cli_system.replace("    #![dialect(Rust)]", "");
    let system = system.replace("    #![dialect(Rust)]", "");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("compiler.rs");
    let generated = format!("{source}\npub mod cli {{\n{cli}\n{cli_system}\n}}\n{system}");
    fs::write(out, generated).expect("compiler.rs");

    // Compiler tables use the stack; the default Windows stack is too small.
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }

    println!("cargo:rerun-if-changed=language/compiler.anu");
    println!("cargo:rerun-if-changed=language/cli.anu");
    println!("cargo:rerun-if-changed=language/cli-system.anu");
    println!("cargo:rerun-if-changed=language/system.anu");
}
