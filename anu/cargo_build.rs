//! Готує для cargo те саме, що робить core.py: компілятор разом із модулем system.
use std::{env, fs, path::PathBuf};

fn main() {
    let source = fs::read_to_string("anu/compiler.anu").expect("anu/compiler.anu");
    let system = fs::read_to_string("anu/system.anu").expect("anu/system.anu");
    let system = system.replace("    #![dialect(Rust)]", "");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("compiler.rs");
    fs::write(out, source + "\n" + &system).expect("compiler.rs");
    // таблиці компілятора лежать на стеку: типового мегабайта Windows не досить
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }
    println!("cargo:rerun-if-changed=anu/compiler.anu");
    println!("cargo:rerun-if-changed=anu/system.anu");
}
