#![allow(warnings, arithmetic_overflow, unconditional_panic)]

mod compiler {
    include!(concat!(env!("OUT_DIR"), "/compiler.rs"));
}

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const ELF_MAGIC: &[u8; 4] = b"\x7fELF";
const MAX_SOURCE_BYTES: usize = 262_144;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let status = if args.first().is_some_and(|arg| arg == "--compile-stdin") {
        compiler::compile_stdin();
        0
    } else {
        cli(&args)
    };
    process::exit(status);
}

fn cli(args: &[String]) -> i32 {
    let mut name = [0u8; 8];
    let length = if let Some(first) = args.first() {
        for (slot, byte) in name.iter_mut().zip(first.as_bytes()) {
            *slot = *byte;
        }
        first.len()
    } else {
        0
    };
    match compiler::cli_action(&name, length, args.len()) {
        0 => {
            compiler::cli_usage();
            0
        }
        1 => check(Path::new(&args[1])),
        2 => build(Path::new(&args[1]), Path::new(&args[2])),
        3 => run(Path::new(&args[1])),
        4 => {
            eprintln!("invalid arguments; run `anu help` for usage");
            2
        }
        _ => {
            eprintln!("unknown command; run `anu help` for usage");
            2
        }
    }
}

fn compile_source(source_path: &Path) -> Result<Vec<u8>, String> {
    let source = fs::read(source_path)
        .map_err(|error| format!("cannot read {}: {error}", source_path.display()))?;
    if source.len() > MAX_SOURCE_BYTES {
        return Err(format!("source exceeds {MAX_SOURCE_BYTES} bytes"));
    }

    let executable = env::current_exe().map_err(|error| format!("cannot locate anu: {error}"))?;
    let mut child = Command::new(executable)
        .arg("--compile-stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start compiler: {error}"))?;
    child
        .stdin
        .take()
        .expect("compiler stdin is piped")
        .write_all(&source)
        .map_err(|error| format!("cannot send source to compiler: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot wait for compiler: {error}"))?;
    if !output.stderr.is_empty() {
        io::stderr()
            .write_all(&output.stderr)
            .map_err(|error| format!("cannot write compiler diagnostics: {error}"))?;
    }
    Ok(output.stdout)
}

fn compile_or_report(source_path: &Path) -> Result<Vec<u8>, i32> {
    match compile_source(source_path) {
        Ok(output) if output.starts_with(ELF_MAGIC) => Ok(output),
        Ok(output) => {
            let _ = io::stderr().write_all(&output);
            Err(1)
        }
        Err(message) => {
            eprintln!("{message}");
            Err(1)
        }
    }
}

fn check(source_path: &Path) -> i32 {
    match compile_or_report(source_path) {
        Ok(_) => {
            println!("ok");
            0
        }
        Err(status) => status,
    }
}

fn build(source_path: &Path, output_path: &Path) -> i32 {
    let output = match compile_or_report(source_path) {
        Ok(output) => output,
        Err(status) => return status,
    };
    match fs::write(output_path, output) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("cannot write {}: {error}", output_path.display());
            1
        }
    }
}

fn run(source_path: &Path) -> i32 {
    let output = match compile_or_report(source_path) {
        Ok(output) => output,
        Err(status) => return status,
    };
    let executable = match temporary_executable() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("cannot create temporary executable: {error}");
            return 1;
        }
    };
    if let Err(error) = fs::write(&executable, output) {
        eprintln!("cannot write temporary executable: {error}");
        let _ = fs::remove_file(&executable);
        return 1;
    }

    #[cfg(target_os = "linux")]
    let result = Command::new(&executable).status();
    #[cfg(target_os = "windows")]
    let result = run_with_wsl(&executable);
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let result: io::Result<process::ExitStatus> = Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "the self-hosted compiler emits Linux x86-64 executables; run requires Linux or WSL",
    ));

    let status = match result {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("cannot run Linux executable: {error}");
            1
        }
    };
    let _ = fs::remove_file(executable);
    status
}

#[cfg(target_os = "windows")]
fn run_with_wsl(executable: &Path) -> io::Result<process::ExitStatus> {
    let path = executable.to_string_lossy();
    let mut chars = path.chars();
    let drive = chars
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty executable path"))?;
    if chars.next() != Some(':') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "temporary executable path has no drive letter",
        ));
    }
    let wsl_path = format!(
        "/mnt/{}/{}",
        drive.to_ascii_lowercase(),
        chars
            .as_str()
            .trim_start_matches(['\\', '/'])
            .replace('\\', "/")
    );
    Command::new("wsl.exe").arg("--exec").arg(wsl_path).status()
}

fn temporary_executable() -> io::Result<PathBuf> {
    let ticks = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    Ok(env::temp_dir().join(format!("anu-{}-{ticks}", process::id())))
}

#[cfg(test)]
mod tests {
    use super::compiler;

    fn action(name: &[u8], argument_count: usize) -> u32 {
        let mut bytes = [0u8; 8];
        let mut i = 0usize;
        while i < name.len() && i < bytes.len() {
            bytes[i] = name[i];
            i += 1;
        }
        compiler::cli_action(&bytes, name.len(), argument_count)
    }

    #[test]
    fn anu_cli_router_classifies_commands_and_argument_errors() {
        assert_eq!(compiler::cli_action(&[0u8; 8], 0, 0), 0);
        assert_eq!(action(b"--help", 1), 0);
        assert_eq!(action(b"check", 2), 1);
        assert_eq!(action(b"build", 3), 2);
        assert_eq!(action(b"run", 2), 3);
        assert_eq!(action(b"program.anu", 1), 3);
        assert_eq!(action(b"check", 1), 4);
        assert_eq!(action(b"unknown", 2), 5);
    }
}
