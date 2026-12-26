#!/usr/bin/env python3
"""Порівняти розміри порожніх виконуваних програм на Linux x86-64."""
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
        raise RuntimeError(f"команда завершилася з кодом {done.returncode}: {' '.join(map(str, command))}\n{detail}")
    return done.stdout.strip()


def check_elf(path):
    data = path.read_bytes()
    if len(data) < 20 or data[:4] != b"\x7fELF" or data[4:6] != b"\x02\x01" or data[18:20] != b"\x3e\x00":
        raise RuntimeError(f"{path.name} не є ELF x86-64")


def build_and_run(label, path):
    check_elf(path)
    done = subprocess.run([path], capture_output=True, timeout=15)
    if done.returncode or done.stdout or done.stderr:
        raise RuntimeError(f"{label}: код {done.returncode}, stdout={done.stdout!r}, stderr={done.stderr!r}")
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
        raise RuntimeError("потрібні змінні RATTLE_COMPILER і RATTLE_FORK")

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
        run([sys.executable, str(HERE / "anu.py"), "build", str(source), str(anu_binary)])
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

    rattle_revision = os.environ.get("RATTLE_REV", "не вказано")
    rattle_sha256 = os.environ.get("RATTLE_SHA256", "не вказано")
    report = "\n".join([
        "### Розміри порожніх програм (Linux x86-64)",
        "",
        f"Commit: `{os.environ.get('GITHUB_SHA', 'локальний запуск')}`; runner: `{os.environ.get('RUNNER_NAME', 'локальний запуск')}`; Rust: `{rust_version}`.",
        f"Rattle revision: `{rattle_revision}`; SHA-256: `{rattle_sha256}`.",
        "",
        "| Компілятор і режим | ELF на диску | Перевірка запуску |",
        "|---|---:|---|",
        f"| Anu (`anu.py build`, `compiler.anu`) | {sizes['Anu']} байт | exit 0, stdout/stderr порожні |",
        f"| Rust (`rustc`, без оптимізації та debug info) | {sizes['Rust']} байт | exit 0, stdout/stderr порожні |",
        f"| Rattle (`--unproved`, `std`) | {sizes['Rattle']} байт | exit 0, stdout/stderr порожні |",
        "",
        "Виміряно точну довжину ELF-файлу; це не оцінка пам'яті під час роботи чи швидкості. У файлах можуть відрізнятися runtime та склад бібліотек.",
    ])
    write_summary(report)
    annotation = "; ".join(f"{name} {size} B" for name, size in sizes.items())
    print(f"::notice title=Розміри порожніх програм::{annotation} (ELF x86-64)")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        message = f"Порівняння порожніх програм не завершилося: {error}"
        write_summary(f"### Розміри порожніх програм\n\n**Помилка:** `{message}`")
        print("::error title=Порівняння порожніх програм::збірка або перевірка не пройшла; подробиці у звіті та журналі")
        print(message, file=sys.stderr)
        sys.exit(1)