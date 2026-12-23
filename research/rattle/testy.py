#!/usr/bin/env python3
"""Тести малого ядра.

    testy.py --forma      лише перевірник (без компілятора): приклади, відмови з причиною, --opys
    testy.py              те саме і запуск: кожне твердження ZVIT.md (semantika/), приклади ядра

Очікуване записане в самих програмах рядками `// вивід:`, `// паніка:`,
`// не компілюється:`, `// ввід:`, `// відмова:`.
"""
import glob
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
failed = []


def rel(path):
    return os.path.relpath(path, HERE).replace(os.sep, "/")


def read(path):
    with open(path, encoding="utf-8") as source:
        return source.read()


def marks(text, key):
    return re.findall(rf"^// {key}: (.*)$", text, re.M)


def run(args, stdin=""):
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run(args, input=stdin.encode(), capture_output=True, timeout=900, env=env)


def report(name, problem):
    if problem:
        failed.append(name)
        print(f"НІ   {name}: {problem}")
    else:
        print(f"так  {name}")


def check(path):
    return run([sys.executable, os.path.join(HERE, "core_check.py"), path])


def forma():
    for path in sorted(glob.glob(os.path.join(HERE, "core", "*.rt")) + glob.glob(os.path.join(HERE, "semantika", "*.rt"))):
        result = check(path)
        report("форма " + rel(path), result.stderr.decode().strip() if result.returncode else "")
    for path in sorted(glob.glob(os.path.join(HERE, "core", "zaboroneno", "*.rt"))):
        result, why = check(path), marks(read(path), "відмова")
        said = result.stderr.decode().strip()
        problem = "" if result.returncode == 1 and why and why[0] in said else f"чекали відмову «{why}», а маємо: {said!r}"
        report("відмова " + rel(path), problem)
    described = run([sys.executable, os.path.join(HERE, "core_check.py"), "--opys"]).stdout.decode().replace("\r\n", "\n")
    grammar = read(os.path.join(HERE, "hramatyka.ebnf")).rstrip()
    ok = grammar in described and described.count("\n### 0") == 8 and "# Звіт малого ядра" in described
    report("--opys містить звіт, граматику й 8 прикладів", "" if ok else "чогось бракує")


def behaviour():
    for path in sorted(glob.glob(os.path.join(HERE, "semantika", "*.rt"))):
        text = read(path)
        stdin = "".join(marks(text, "ввід"))
        output, panic, refusal = marks(text, "вивід"), marks(text, "паніка"), marks(text, "не компілюється")
        result = run(["bash", os.path.join(HERE, "core.sh"), path], stdin)
        out, err = result.stdout.decode(), result.stderr.decode()
        if output:
            good = result.returncode == 0 and out.splitlines() == output
        elif panic:
            good = result.returncode != 0 and "panicked" in err and panic[0] in err
        else:
            good = bool(refusal) and result.returncode != 0 and "panicked" not in err and refusal[0] in err
        report("значення " + rel(path), "" if good else f"код {result.returncode}, вивід {out[:80]!r}, {err.strip()[-200:]!r}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    forma()
    if sys.argv[1:] != ["--forma"]:
        behaviour()
    print(f"невдач: {len(failed)}")
    sys.exit(1 if failed else 0)
