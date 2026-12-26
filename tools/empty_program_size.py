#!/usr/bin/env python3
"""Compare the sizes of empty executables on Linux x86-64."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
PROGRAM = "fn main() {}\n"


def run(command, timeout=600):
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=timeout)
    if done.returncode:
        detail = (done.stderr or done.stdout).strip()
        raise RuntimeError(f"command exited with status {done.returncode}: {' '.join(map(str, command))}\n{detail}")
    return done.stdout.strip()


def check_elf(path):
    data = path.read_bytes()
    if len(data) < 20 or data[:4] != b"\x7fELF" or data[4:6] != b"\x02\x01" or data[18:20] != b"\x3e\x00":
        raise RuntimeError(f"{path.name} is not an x86-64 ELF file")


def build_and_run(label, path):
    check_elf(path)
    done = subprocess.run([path], capture_output=True, timeout=15)
    if done.returncode or done.stdout or done.stderr:
        raise RuntimeError(f"{label}: exit code {done.returncode}, stdout={done.stdout!r}, stderr={done.stderr!r}")
    return path.stat().st_size


def write_summary(text):
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as output:
            output.write(text + "\n")
    else:
        print(text)


def main():
    rattle = os.environ.get("RATTLE_COMPILER")
    rattle_fork = os.environ.get("RATTLE_FORK")
    if not rattle or not rattle_fork:
        raise RuntimeError("RATTLE_COMPILER and RATTLE_FORK environment variables are required")

    with tempfile.TemporaryDirectory(prefix="anu-empty-size-") as temporary:
        folder = Path(temporary)
        source = folder / "empty.anu"
        rust_source = folder / "empty.rs"
        rattle_source = folder / "empty.rt"
        source.write_text(PROGRAM, encoding="utf-8")
        rust_source.write_text(PROGRAM, encoding="utf-8")
        rattle_source.write_text("#![dialect(Rust)]\n" + PROGRAM, encoding="utf-8")

        anu_binary = folder / "empty-anu"
        rust_binary = folder / "empty-rust"
        rattle_binary = folder / "empty-rattle"
        run([sys.executable, str(ROOT / "anu.py"), "build", str(source), str(anu_binary)])
        rust_version = run(["rustc", "--version"])
        run(["rustc", "--edition=2021", "--crate-name", "empty_rs", "-C", "opt-level=0",
             "-C", "debuginfo=0", "-o", str(rust_binary), str(rust_source)])

        library = Path(rattle_fork) / "rattle" / "library"
        command = [
            rattle, "build", "--unproved", "--crate-name", "main", "--output", str(rattle_binary),
            "--library-crates", "core,os,access,heap,global,alloc,std",
            f"core={library / 'core/src/lib.rt'}",
            f"os={library / 'os/src/lib.rt'},core",
            f"access={library / 'access/src/lib.rt'},core,os",
            f"heap={library / 'heap/src/lib.rt'},core,access,os",
            f"global={library / 'global/src/lib.rt'},core",
            f"alloc={library / 'alloc/src/lib.rt'},core,global",
            f"std={library / 'std/src/lib.rt'},core,access,alloc,global,heap,os",
            f"main={rattle_source},core,std",
        ]
        run(command)

        sizes = {
            "Anu": build_and_run("Anu", anu_binary),
            "Rust": build_and_run("Rust", rust_binary),
            "Rattle": build_and_run("Rattle", rattle_binary),
        }

    rattle_revision = os.environ.get("RATTLE_REV", "not specified")
    rattle_sha256 = os.environ.get("RATTLE_SHA256", "not specified")
    report = "\n".join([
        "### Empty executable sizes (Linux x86-64)",
        "",
        f"Commit: `{os.environ.get('GITHUB_SHA', 'local run')}`; runner: `{os.environ.get('RUNNER_NAME', 'local run')}`; Rust: `{rust_version}`.",
        f"Rattle revision: `{rattle_revision}`; SHA-256: `{rattle_sha256}`.",
        "",
        "| Compiler and mode | ELF size on disk | Execution check |",
        "|---|---:|---|",
        f"| Anu (`anu.py build`, `compiler.anu`) | {sizes['Anu']} bytes | exit 0, stdout/stderr are empty |",
        f"| Rust (`rustc`, without optimization or debug info) | {sizes['Rust']} bytes | exit 0, stdout/stderr are empty |",
        f"| Rattle (`--unproved`, `std`) | {sizes['Rattle']} bytes | exit 0, stdout/stderr are empty |",
        "",
        "The exact ELF file size is measured; this is not a measure of runtime memory use or speed. The files may differ in runtime and linked libraries.",
    ])
    write_summary(report)
    annotation = "; ".join(f"{name} {size} B" for name, size in sizes.items())
    print(f"::notice title=Empty executable sizes::{annotation} (ELF x86-64)")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        message = f"Empty executable size comparison failed: {error}"
        write_summary(f"### Empty executable sizes\n\n**Error:** `{message}`")
        print("::error title=Empty executable size comparison::build or execution check failed; see the step summary and log")
        print(message, file=sys.stderr)
        sys.exit(1)