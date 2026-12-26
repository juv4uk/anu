#!/usr/bin/env python3
"""Anu: перевірити, зібрати й запустити програму.

    anu.py help | anu.py check програма.anu | anu.py програма.anu [аргументи...]
    anu.py build програма.anu [файл]   - власним компілятором, для Linux x86-64

Коди виходу: 0 - гаразд, 1 - поза ядром, 2 - відмова компілятора,
інше - програму зупинено під час роботи.

Мова не залежить від компілятора. Типовий - rustc; CORE_KOMPILIATOR=rattle
збирає компілятором Rattle (лише Linux x86-64).
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from core_check import Outside, Parser, advise, assemble, describe, lex, refusal, t  # noqa: E402

COMPILER = os.environ.get("CORE_KOMPILIATOR", "rustc")


def read(path):
    with open(path, encoding="utf-8") as source:
        return source.read()


def for_rattle(source):
    """Rattle вимагає derive(Drop) у кожного запису; у мові цього нема, тож дописуємо тут."""
    starts = [0] + [m.end() for m in re.finditer("\n", source)]
    tokens = [(text, starts[line - 1] + column - 1) for _, text, line, column in lex(source)[:-1]]
    edits = []
    for i, (text, at) in enumerate(tokens):
        if text != "struct":
            continue
        if i and tokens[i - 1][0] == "pub":
            i, at = i - 1, tokens[i - 1][1]
        if i and tokens[i - 1][0] == "]":
            edits.append((tokens[i - 2][1], ", Drop"))  # перед ")" у derive(...)
        else:
            edits.append((at, "#[derive(Drop)] "))
    for at, text in reversed(edits):
        source = source[:at] + text + source[at:]
    return source


def adapt(source, compiler=COMPILER):
    """Текст для компілятора. Дописане стоїть у першому рядку й у кінці: номери рядків не зсуваються."""
    door = read(os.path.join(ROOT, "language", "system.anu"))
    if compiler == "rattle":
        return "#![dialect(Checked)] " + for_rattle(source) + "\n" + door
    door = door.replace("    #![dialect(Rust)]\n", "")
    # переповнення, яке rustc бачить заздалегідь, теж має зупиняти програму під час роботи
    return "#![allow(warnings, arithmetic_overflow, unconditional_panic)] " + source + "\n" + door


def build(source, folder, found=None):
    """Повертає (шлях до програми, "") або (None, повідомлення компілятора).

    Розібрані помилки rustc дописуються в found, коли його дано."""
    path = os.path.join(folder, "main.rs" if COMPILER == "rustc" else "main.rt")
    binary = os.path.join(folder, "main.exe" if os.name == "nt" else "main")
    with open(path, "w", encoding="utf-8", newline="\n") as target:
        target.write(adapt(source))
    if COMPILER == "rustc":
        command = ["rustc", "--edition", "2021", "--crate-name", "prohrama", "-C", "overflow-checks=on", "-C", "opt-level=2", "--error-format=json", "-o", binary, path]
        if os.name == "nt":
            command[1:1] = ["-C", "link-arg=/STACK:8388608"]  # як типовий стек Linux
        env = None
    else:
        command = ["bash", os.path.join(ROOT, "scripts", "checked.sh"), path]
        env = dict(os.environ, CHECKED_OUT=binary)
    done = subprocess.run(command, capture_output=True, env=env, timeout=900)
    if done.returncode:
        said = done.stderr.decode("utf-8", "replace")
        if COMPILER == "rustc":
            records = [json.loads(line) for line in said.splitlines() if line.startswith("{")]
            if found is not None:
                found.extend(records)
            said = "".join(r["rendered"] or "" for r in records) or said
        return None, said.replace(folder + os.sep, "")
    return binary, ""


def short(message):
    """Без розділів help/note про бібліотеки самого компілятора: агентові вони лише шум."""
    kept, part = [], []

    def close():
        if not any("rustlib" in line for line in part):
            kept.extend(part)
        part.clear()

    for line in message.splitlines():
        if re.match(r"(error|warning|help|note)\b", line):
            close()
        if not line.startswith("For more information about"):
            part.append(line)
    close()
    return "\n".join(kept).rstrip()


# Помилки, на які rustc радить те, чого в ядрі нема (Box, from_fn, <'a>, PartialEq):
# його help агент послухав би й дістав другу відмову, тож замість них - своя порада.
AWAY = [
    (r"has infinite size", "рекурсивних записів нема: тримай елементи в масиві й посилайся номером usize",
     "there are no recursive records: keep the items in an array and refer to them by a usize index"),
    (r"binary operation `[=!<>]+` cannot be applied", "записи не порівнюють і не складають: працюй з полями по одному",
     "records are not compared or added: work with the fields one by one"),
    (r"missing lifetime specifier", "посилань у результаті нема: поверни число, номер елемента або сам запис",
     "a function cannot return a reference: return a number, an index or the record itself"),
    (r"Copy` is not (satisfied|implemented)", "щоб повторити запис у [x; N], додай #[derive(Clone, Copy)] перед struct",
     "to repeat a record in [x; N], add #[derive(Clone, Copy)] before the struct"),
]


def compact(records, name, source, place):
    """Помилки компілятора тим самим виглядом, що й відмова перевірника: місце, причина, рядок, стрілка."""
    lines = source.split("\n")
    prefix = len(adapt("", "rustc").split("\n")[0])  # дописане в перший рядок перед програмою

    def spot(line):
        if line > len(lines):
            return t("модуль system", "module system")
        where = place(line)
        return f"{name}, {where}" if where.startswith(t("рядок", "line")) else where

    out = []
    for record in records:
        spans = sorted(record["spans"], key=lambda s: not s["is_primary"])
        if record["level"] != "error" or not spans:
            continue
        first = spans[0]
        line, column = first["line_start"], first["column_start"] - (prefix if first["line_start"] == 1 else 0)
        said = record["message"]
        words = set(said.replace("`", "").split())
        if first["label"] and not set(first["label"].replace("`", "").split()) <= words:  # не повторюй те саме
            said += f": {first['label']}"
        out.append(t("компілятор", "compiler") + f", {spot(line)}: " + t("стовпець", "column") + f" {column}: {said}")
        if line <= len(lines):
            out += [f"    {lines[line - 1]}", "    " + " " * (column - 1) + "^"]
        out += [f"    {spot(s['line_start'])}: {s['label']}" for s in spans[1:]
                if s["label"] and not s["label"].startswith("expected")]
        away = next((t(uk, en) for pattern, uk, en in AWAY if re.search(pattern, record["message"])), "")
        if away:
            out.append("    " + t("порада: ", "advice: ") + away)
        for child in record["children"]:
            if not away and child["level"] == "help" and not any("rustlib" in s["file_name"] for s in child["spans"]):
                fix = [s["suggested_replacement"] for s in child["spans"] if s.get("suggested_replacement")]
                out.append(f"    help: {child['message']}" + (f": `{fix[0].strip()}`" if fix and fix[0].strip() else ""))
    return "\n".join(out)


def located(err, name, source, place):
    """Зупинку називаємо файлом і рядком програми, а не тимчасовим main.rs, і показуємо рядок."""
    last = source.count("\n") + 1
    shown = []

    def where(found):
        line = int(found[1])
        spot = t("модуль system", "module system") if line > last else place(line)
        if line <= last:
            shown.append(source.split("\n")[line - 1].strip())
        return f"panicked at {name}, {spot}:" if spot.startswith(t("рядок", "line")) else f"panicked at {spot}:"

    err = re.sub(r"panicked at .*?main\.r[st]:(\d+):\d+:", where, err)
    err = re.sub(r"(?m)^thread '.*?' (?:\(\d+\) )?(?=panicked at )", "", err)  # ім'я й номер нитки - шум
    err = re.sub(r"(?m)^note: run with `RUST_BACKTRACE.*\n?", "", err).lstrip("\n")
    return err.rstrip("\n") + f"\n    {shown[0]}\n" if shown else err


def explain(code, err):
    """Вичерпаний стек і хибне твердження компілятори називають по-різному чи мовчать - тут однаково."""
    if "has overflowed its stack" in err or code in (-5, -11, 0xC00000FD):
        err += "panicked: " + t("стек вичерпано (надто глибока рекурсія або завеликий масив)",
                              "stack exhausted (recursion too deep or array too big)") + "\n"
    elif COMPILER == "rattle" and code == -4 and "panicked" not in err:
        err += "panicked: assertion failed\n"  # SIGILL без слів: так Rattle зупиняє на assert!
    return err


def run(binary, stdin=None, arguments=(), timeout=None):
    """(код, stdout, stderr)."""
    done = subprocess.run([binary, *arguments], input=stdin, capture_output=True, timeout=timeout)
    return done.returncode, done.stdout, explain(done.returncode, done.stderr.decode("utf-8", "replace"))


def pointed(error, source):
    """Рядок програми й стрілка під стовпцем: агентові не треба перечитувати файл."""
    found = re.match(r"(\d+): \D*?(\d+):", str(error))
    if not found:
        return ""
    line = source.split("\n")[int(found[1]) - 1]
    if not line.strip():  # порожній файл: показувати нічого
        return ""
    before = "".join(c if c == "\t" else " " for c in line[: int(found[2]) - 1])
    return f"\n    {line}\n    {before}^"


def build_own(source, folder, target):
    """Зібрати compiler.anu (компілятором Rust) і ним - програму в файл target."""
    compiler, message = build(read(os.path.join(ROOT, "language", "compiler.anu")), folder)
    if not compiler:
        return message
    code, out, err = run(compiler, source.encode(), timeout=120)
    if code or not out.startswith(b"\x7fELF"):
        return (err or out.decode("utf-8", "replace")).strip()
    with open(target, "wb") as written:
        written.write(out)
    os.chmod(target, 0o755)
    return ""


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    sys.setrecursionlimit(20000)
    arguments = sys.argv[1:]
    only_check = arguments[:1] == ["check"]
    own = arguments[:1] == ["build"]
    if only_check or own:
        del arguments[0]
    if arguments[:1] in (["help"], ["--help"], ["-h"], ["--opys"]) and not only_check:
        print(describe())
        return
    if not arguments:
        sys.exit(t("виклик: anu.py help (опис мови) | anu.py check програма.anu | anu.py програма.anu [аргументи...]",
                   "usage: anu.py help (the language) | anu.py check program.anu | anu.py program.anu [arguments...]"))
    program, place, source = arguments[0], str, ""
    try:
        source, place = assemble(program)
        Parser(source).program()
    except Outside as error:
        sys.exit(refusal(error, place) + pointed(error, source))
    except UnicodeDecodeError:
        sys.exit(t(f"не читається {program}: файл не в UTF-8", f"cannot read {program}: the file is not UTF-8"))
    except OSError:
        sys.exit(t(f"не читається {program}: нема такого файла", f"cannot read {program}: no such file"))
    if not shutil.which("rustc" if COMPILER == "rustc" else "bash"):
        print(t(f"не знайдено {COMPILER}: постав Rust (rustup) і додай у PATH",
                f"{COMPILER} not found: install Rust (rustup) and put it on PATH"), file=sys.stderr)
        sys.exit(2)
    with tempfile.TemporaryDirectory() as folder:
        found = []
        binary, message = build(source, folder, found)
        if not binary:
            # рядки модулів називаємо їхнім файлом
            print(compact(found, os.path.basename(program), source, place) or re.sub(r"main\.r[st]:(\d+)", lambda m: place(int(m[1])).replace(t(", рядок ", ", line "), ":").replace(t("рядок ", "line "), t("рядок:", "line:")), short(message)), file=sys.stderr)
            if advise(message, source):
                print(t("порада: ", "advice: ") + advise(message, source), file=sys.stderr)
            sys.exit(2)
        if only_check:
            print("ok")
            return
        if own:
            # типи щойно перевірив rustc чи Rattle: compiler.anu їх не перевіряє
            target = arguments[1] if len(arguments) > 1 else os.path.splitext(program)[0]
            own_folder = os.path.join(folder, "own")
            os.mkdir(own_folder)
            said = build_own(source, own_folder, target)
            if said:
                print(said, file=sys.stderr)
                sys.exit(2)
            print(t(f"зібрано для Linux x86-64: {target}", f"built for Linux x86-64: {target}"))
            return
        done = subprocess.run([binary, *arguments[1:]], stderr=subprocess.PIPE)
        err = explain(done.returncode, done.stderr.decode("utf-8", "replace"))
        sys.stderr.write(located(err, os.path.basename(program), source, place))
        sys.exit(done.returncode if done.returncode >= 0 else 128 - done.returncode)


if __name__ == "__main__":
    main()
