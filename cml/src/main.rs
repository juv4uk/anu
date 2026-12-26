use cml::build::{self, BuildOptions};
use cml::compiler::{CompiledAssembly, Compiler};
use cml::lower;
use cml::macros::MacroExpander;
use cml::parser;
use cml::wasi_backend::WasiBackend;
use cml::x86_freestanding::X86FreestandingBackend;
use std::env;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn usage() -> ! {
    eprintln!(
        "Usage:\n  cml <file.lisp>                  emit fpga-lisp assembly\n  cml build <file.lisp> [-o out] [--keep-c]\n                                   COMPILER-01: C backend \u{2192} native executable\n  cml wasi <file.lisp> <output.wasm> compile for wasm32-wasip1\n  cml wasi-sens <source.lisp> <compiler-export.lisp> <output.wasm>\n                                   compile admitted SENS source for wasm32-wasip1\n  cml x86-asm <file.lisp>          emit x86 freestanding assembly\n  cml repl-x86-asm <source.lisp> <compiler-export.lisp|-> <sens-bin> <sens-trit-bin>\n                                   mint SENS T5M, lower its binary view, emit x86 assembly\n  cml x86-elf <file.lisp> <output> link x86 freestanding ELF"
    );
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
    }

    // COMPILER-01: cml build <file.lisp> [-o out] [--keep-c]
    if args.get(1).map(|s| s.as_str()) == Some("build") {
        run_build(&args[2..]);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("wasi-sens") {
        match args.as_slice() {
            [_, _, source, compiler_export, output] => {
                run_wasi_sens(source, compiler_export, output);
                return;
            }
            _ => usage(),
        }
    }
    if args.get(1).map(|s| s.as_str()) == Some("repl-x86-asm") {
        run_repl_x86_asm(&args[2..]).unwrap_or_else(|err| fatal(&err));
        return;
    }

    let (x86_asm, x86_elf, wasi, filename, output) = match args.as_slice() {
        [_, command, filename, output] if command == "wasi" => {
            (false, false, true, filename, Some(output))
        }
        [_, command, filename, output] if command == "x86-elf" => {
            (false, true, false, filename, Some(output))
        }
        [_, command, filename] if command == "x86-asm" => (true, false, false, filename, None),
        [_, filename] => (false, false, false, filename, None),
        _ => usage(),
    };
    let contents = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file {}: {}", filename, err);
        std::process::exit(1);
    });

    let exprs = match parser::parse(&contents) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };
    let exprs = MacroExpander::new().process(&exprs).unwrap_or_else(|err| {
        eprintln!("Macro expansion error: {err}");
        std::process::exit(1);
    });
    let program = lower::lower_program(&exprs).unwrap_or_else(|err| {
        eprintln!("Lowering error: {}", err);
        std::process::exit(1);
    });
    if x86_asm || x86_elf {
        let assembly = X86FreestandingBackend::new()
            .compile_program(&program)
            .unwrap_or_else(|err| {
                eprintln!("x86 freestanding compile error: {err}");
                std::process::exit(1);
            });
        if let Some(output) = output {
            cml::x86_elf::link_x86_elf(&assembly, std::path::Path::new(output))
                .unwrap_or_else(|err| fatal(&err));
        } else {
            print!("{assembly}");
        }
        return;
    }
    if wasi {
        let output = output.expect("WASI target requires an output path");
        WasiBackend::new()
            .compile_program(&program, output)
            .unwrap_or_else(|err| {
                eprintln!("WASI compile error: {err}");
                std::process::exit(1);
            });
        return;
    }
    let mut compiler = Compiler::new();
    let compiled: CompiledAssembly =
        compiler
            .compile_with_symbols(&program)
            .unwrap_or_else(|err| {
                eprintln!("Compile error: {err}");
                std::process::exit(1);
            });

    println!("{}", compiled.assembly);
    if !compiled.symbols.is_empty() {
        println!("; SYMBOL TABLE (id name) — LOADSYM immediates above");
        for (id, name) in &compiled.symbols {
            println!("; SYM {id} {name}");
        }
    }
}

fn run_build(args: &[String]) {
    let mut file: Option<&str> = None;
    let mut output = PathBuf::from("a.out");
    let mut keep_c = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("build: -o requires a path");
                    std::process::exit(1);
                }
                output = PathBuf::from(&args[i]);
            }
            "--keep-c" => keep_c = true,
            "-h" | "--help" => usage(),
            flag if flag.starts_with('-') => {
                eprintln!("build: unknown flag {flag}");
                usage();
            }
            path => {
                if file.is_some() {
                    eprintln!("build: unexpected extra argument {path}");
                    usage();
                }
                file = Some(path);
            }
        }
        i += 1;
    }
    let file = file.unwrap_or_else(|| {
        eprintln!("build: missing <file.lisp>");
        usage();
    });
    let opts = BuildOptions {
        output: output.clone(),
        keep_c,
        c_path: None,
    };
    if let Err(err) = build::build_file(std::path::Path::new(file), &opts) {
        eprintln!("{err}");
        std::process::exit(1);
    }
    eprintln!("wrote {}", output.display());
}

fn run_wasi_sens(source_path: &str, compiler_export_path: &str, output_path: &str) {
    let source = fs::read_to_string(source_path).unwrap_or_else(|err| {
        eprintln!("Error reading SENS source {source_path}: {err}");
        std::process::exit(1);
    });
    let compiler_export = fs::read_to_string(compiler_export_path).unwrap_or_else(|err| {
        eprintln!("Error reading SENS compiler export {compiler_export_path}: {err}");
        std::process::exit(1);
    });
    let lowered = cml::sens_current_lowering::lower_current_sens_source(&source, &compiler_export)
        .unwrap_or_else(|err| {
            eprintln!("SENS source lowering error: {err}");
            std::process::exit(1);
        });

    WasiBackend::new()
        .compile_program(&lowered.ir, output_path)
        .unwrap_or_else(|err| {
            eprintln!("SENS WASI compile error: {err}");
            std::process::exit(1);
        });
}

fn run_repl_x86_asm(args: &[String]) -> Result<(), String> {
    let (source, compiler_export, sens_binary, sens_trit_binary) = parse_repl_x86_asm_args(args)?;
    let source_path = std::path::Path::new(source);
    let compiler_export = read_compiler_export(compiler_export)?;
    let temporary_directory = ReplCompileDirectory::create()?;
    let physical_path = temporary_directory.path.join("repl-program.sens");

    let mut mint = Command::new(sens_binary);
    mint.arg("--t5m-mint").arg(source_path).arg(&physical_path);
    run_checked_command(&mut mint, "sens --t5m-mint")?;

    let mut view = Command::new(sens_trit_binary);
    view.arg("view").arg(&physical_path);
    let binary_view = run_checked_command(&mut view, "sens-trit view")?;
    let binary_view = String::from_utf8(binary_view.stdout)
        .map_err(|err| format!("sens-trit view returned non-UTF-8 output: {err}"))?;

    let lowered = cml::sens_current_lowering::lower_current_sens_binary_projection(
        &binary_view,
        &compiler_export,
    )
    .map_err(|err| format!("SENS binary lowering error: {err}"))?;
    let assembly = X86FreestandingBackend::new()
        .compile_program(&lowered.ir)
        .map_err(|err| format!("x86 freestanding compile error: {err}"))?;

    print!("{assembly}");
    Ok(())
}

fn parse_repl_x86_asm_args(args: &[String]) -> Result<(&str, &str, &str, &str), String> {
    const USAGE: &str =
        "usage: cml repl-x86-asm <source.lisp> <compiler-export.lisp|-> <sens-bin> <sens-trit-bin>";
    if args.len() != 4 {
        return Err(USAGE.into());
    }
    if std::path::Path::new(&args[0])
        .extension()
        .and_then(|extension| extension.to_str())
        != Some("lisp")
    {
        return Err("repl-x86-asm source must use the .lisp extension".into());
    }
    Ok((&args[0], &args[1], &args[2], &args[3]))
}

fn read_compiler_export(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut export = String::new();
        std::io::stdin()
            .read_to_string(&mut export)
            .map_err(|err| format!("Error reading SENS compiler export from stdin: {err}"))?;
        Ok(export)
    } else {
        fs::read_to_string(path)
            .map_err(|err| format!("Error reading SENS compiler export {path}: {err}"))
    }
}

struct ReplCompileDirectory {
    path: PathBuf,
}

impl ReplCompileDirectory {
    fn create() -> Result<Self, String> {
        let temporary_root = env::temp_dir();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|err| format!("system clock is before UNIX epoch: {err}"))?
            .as_nanos();

        for attempt in 0..16 {
            let path = temporary_root.join(format!(
                "cml-repl-x86-{}-{nonce}-{attempt}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => {
                    return Err(format!(
                        "could not create temporary compile directory: {err}"
                    ));
                }
            }
        }

        Err("could not allocate a unique temporary compile directory".into())
    }
}

impl Drop for ReplCompileDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_checked_command(command: &mut Command, label: &str) -> Result<Output, String> {
    let output = command
        .output()
        .map_err(|err| format!("could not start {label}: {err}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        return Err(format!(
            "{label} failed with status {:?}: {detail}",
            output.status.code()
        ));
    }
    Ok(output)
}

fn fatal(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::{ReplCompileDirectory, parse_repl_x86_asm_args};

    #[test]
    fn repl_x86_asm_requires_four_paths() {
        assert!(parse_repl_x86_asm_args(&[]).is_err());
        assert!(
            parse_repl_x86_asm_args(&[
                "program.lisp".into(),
                "export.lisp".into(),
                "sens.exe".into(),
            ])
            .is_err()
        );
    }

    #[test]
    fn repl_x86_asm_requires_lisp_source() {
        let args = [
            "program.sens".into(),
            "export.lisp".into(),
            "sens.exe".into(),
            "sens-trit.exe".into(),
        ];
        assert!(parse_repl_x86_asm_args(&args).is_err());
    }

    #[test]
    fn repl_x86_asm_accepts_source_export_and_sens_binaries() {
        let args = [
            "program.lisp".into(),
            "export.lisp".into(),
            "sens.exe".into(),
            "sens-trit.exe".into(),
        ];
        let parsed = parse_repl_x86_asm_args(&args).expect("valid command arguments");
        assert_eq!(
            parsed,
            ("program.lisp", "export.lisp", "sens.exe", "sens-trit.exe")
        );
    }

    #[test]
    fn repl_temporary_directory_uses_os_temp_and_cleans_up() {
        let directory = ReplCompileDirectory::create().expect("temporary compile directory");
        let path = directory.path.clone();
        let temporary_root = std::env::temp_dir();
        assert_eq!(path.parent(), Some(temporary_root.as_path()));

        drop(directory);
        assert!(!path.exists());
    }
}
