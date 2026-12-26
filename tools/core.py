#!/usr/bin/env python3
"""Check, build, or run an Anu program.

    anu.py help | anu.py check program.anu | anu.py program.anu [args...]
    anu.py build program.anu [output]   - use the self-hosted compiler on Linux x86-64

Exit codes: 0 means success, 1 means outside the language core, and 2 means
a compiler rejection. Any other code means the program stopped at runtime.

The language does not depend on a compiler. The default is rustc.
Set CORE_COMPILER=rattle to use Rattle (Linux x86-64 only).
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
from core_check import Outside, Parser, advise, assemble, describe, lex, lower_default_rationals, refusal, t  # noqa: E402

COMPILER = os.environ.get("CORE_COMPILER", os.environ.get("CORE_KOMPILIATOR", "rustc"))
RATIONAL_SUPPORT = r'''
fn anu_rational_literal(value: &str) -> Fraction {
    let bytes = value.as_bytes();
    let mut at = 0usize;
    let mut negative = false;
    if bytes[at] == b'-' {
        negative = true;
        at += 1usize;
    } else if bytes[at] == b'+' {
        at += 1usize;
    }
    let one = fraction::fraction_one();
    let ten = fraction::fraction_new(fraction::i12_new(10i16), fraction::i12_new(1i16));
    let mut numerator = fraction::fraction_new(fraction::i12_new(0i16), fraction::i12_new(1i16));
    let mut denominator = one;
    let mut after_decimal = false;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == b'.' {
            after_decimal = true;
        } else {
            let digit = fraction::fraction_new(
                fraction::i12_new(i16::from(byte - b'0')),
                fraction::i12_new(1i16),
            );
            numerator = fraction::fraction_add(fraction::fraction_mul(numerator, ten), digit);
            if after_decimal {
                denominator = fraction::fraction_mul(denominator, ten);
            }
        }
        at += 1usize;
    }
    let mut result = fraction::fraction_div(numerator, denominator);
    if negative {
        result = fraction::fraction_neg(result);
    }
    return result;
}

fn anu_rational_magnitude(value: Fraction, denominator: bool) -> String {
    let mut digits = [0u16; 64];
    let mut length = 64usize;
    let mut i = 0usize;
    while i < 64usize {
        if denominator {
            digits[i] = fraction::u12_get(fraction::fraction_den_limb(value, i));
        } else {
            digits[i] = fraction::u12_get(fraction::fraction_num_limb(value, i));
        }
        i += 1usize;
    }
    while length > 0usize && digits[length - 1usize] == 0u16 {
        length -= 1usize;
    }
    if length == 0usize {
        return "0".to_string();
    }
    let mut reversed = [0u8; 256];
    let mut count = 0usize;
    while length > 0usize {
        let mut remainder = 0u32;
        i = length;
        while i > 0usize {
            i -= 1usize;
            let current = remainder * 4096u32 + u32::from(digits[i]);
            digits[i] = (current / 10u32) as u16;
            remainder = current % 10u32;
        }
        reversed[count] = b'0' + remainder as u8;
        count += 1usize;
        while length > 0usize && digits[length - 1usize] == 0u16 {
            length -= 1usize;
        }
    }
    let mut output = String::new();
    while count > 0usize {
        count -= 1usize;
        output.push(char::from(reversed[count]));
    }
    return output;
}

impl std::ops::Add for Fraction {
    type Output = Fraction;
    fn add(self, rhs: Fraction) -> Fraction { fraction::fraction_add(self, rhs) }
}
impl std::ops::Sub for Fraction {
    type Output = Fraction;
    fn sub(self, rhs: Fraction) -> Fraction { fraction::fraction_sub(self, rhs) }
}
impl std::ops::Mul for Fraction {
    type Output = Fraction;
    fn mul(self, rhs: Fraction) -> Fraction { fraction::fraction_mul(self, rhs) }
}
impl std::ops::Div for Fraction {
    type Output = Fraction;
    fn div(self, rhs: Fraction) -> Fraction { fraction::fraction_div(self, rhs) }
}
impl std::ops::Neg for Fraction {
    type Output = Fraction;
    fn neg(self) -> Fraction { fraction::fraction_neg(self) }
}
impl std::ops::AddAssign for Fraction {
    fn add_assign(&mut self, rhs: Fraction) { *self = fraction::fraction_add(*self, rhs); }
}
impl std::ops::SubAssign for Fraction {
    fn sub_assign(&mut self, rhs: Fraction) { *self = fraction::fraction_sub(*self, rhs); }
}
fn anu_rational_from_integer<T: std::fmt::Display>(value: T) -> Fraction {
    let text = value.to_string();
    return anu_rational_literal(&text);
}
macro_rules! anu_integer_rational_ops {
    ($kind:ty) => {
        impl std::ops::Add<Fraction> for $kind {
            type Output = Fraction;
            fn add(self, rhs: Fraction) -> Fraction { anu_rational_from_integer(self) + rhs }
        }
        impl std::ops::Sub<Fraction> for $kind {
            type Output = Fraction;
            fn sub(self, rhs: Fraction) -> Fraction { anu_rational_from_integer(self) - rhs }
        }
        impl std::ops::Mul<Fraction> for $kind {
            type Output = Fraction;
            fn mul(self, rhs: Fraction) -> Fraction { anu_rational_from_integer(self) * rhs }
        }
        impl std::ops::Div<Fraction> for $kind {
            type Output = Fraction;
            fn div(self, rhs: Fraction) -> Fraction { anu_rational_from_integer(self) / rhs }
        }
        impl std::ops::Add<$kind> for Fraction {
            type Output = Fraction;
            fn add(self, rhs: $kind) -> Fraction { self + anu_rational_from_integer(rhs) }
        }
        impl std::ops::Sub<$kind> for Fraction {
            type Output = Fraction;
            fn sub(self, rhs: $kind) -> Fraction { self - anu_rational_from_integer(rhs) }
        }
        impl std::ops::Mul<$kind> for Fraction {
            type Output = Fraction;
            fn mul(self, rhs: $kind) -> Fraction { self * anu_rational_from_integer(rhs) }
        }
        impl std::ops::Div<$kind> for Fraction {
            type Output = Fraction;
            fn div(self, rhs: $kind) -> Fraction { self / anu_rational_from_integer(rhs) }
        }
        impl std::cmp::PartialEq<Fraction> for $kind {
            fn eq(&self, rhs: &Fraction) -> bool { anu_rational_from_integer(*self) == *rhs }
        }
        impl std::cmp::PartialOrd<Fraction> for $kind {
            fn partial_cmp(&self, rhs: &Fraction) -> Option<std::cmp::Ordering> {
                anu_rational_from_integer(*self).partial_cmp(rhs)
            }
        }
        impl std::cmp::PartialEq<$kind> for Fraction {
            fn eq(&self, rhs: &$kind) -> bool { *self == anu_rational_from_integer(*rhs) }
        }
        impl std::cmp::PartialOrd<$kind> for Fraction {
            fn partial_cmp(&self, rhs: &$kind) -> Option<std::cmp::Ordering> {
                self.partial_cmp(&anu_rational_from_integer(*rhs))
            }
        }
    };
}
anu_integer_rational_ops!(i8);
anu_integer_rational_ops!(i16);
anu_integer_rational_ops!(i32);
anu_integer_rational_ops!(i64);
anu_integer_rational_ops!(isize);
anu_integer_rational_ops!(u8);
anu_integer_rational_ops!(u16);
anu_integer_rational_ops!(u32);
anu_integer_rational_ops!(u64);
anu_integer_rational_ops!(usize);
impl std::cmp::PartialEq for Fraction {
    fn eq(&self, rhs: &Fraction) -> bool { fraction::fraction_eq(*self, *rhs) }
}
impl std::cmp::Eq for Fraction {}
impl std::cmp::PartialOrd for Fraction {
    fn partial_cmp(&self, rhs: &Fraction) -> Option<std::cmp::Ordering> {
        match fraction::fraction_cmp(*self, *rhs) {
            -1 => Some(std::cmp::Ordering::Less),
            0 => Some(std::cmp::Ordering::Equal),
            1 => Some(std::cmp::Ordering::Greater),
            _ => None,
        }
    }
}
impl std::fmt::Display for Fraction {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if fraction::fraction_sign(*self) < 0 {
            std::fmt::Write::write_str(output, "-")?;
        }
        let numerator = anu_rational_magnitude(*self, false);
        std::fmt::Write::write_str(output, &numerator)?;
        if !fraction::fraction_is_int(*self) {
            std::fmt::Write::write_str(output, "/")?;
            let denominator = anu_rational_magnitude(*self, true);
            std::fmt::Write::write_str(output, &denominator)?;
        }
        Ok(())
    }
}
'''


def read(path):
    with open(path, encoding="utf-8") as source:
        return source.read()


def for_rattle(source):
    """Rattle requires derive(Drop) on every struct. The language does not support it, so add it here."""
    starts = [0] + [m.end() for m in re.finditer("\n", source)]
    tokens = [(text, starts[line - 1] + column - 1) for _, text, line, column in lex(source)[:-1]]
    edits = []
    for i, (text, at) in enumerate(tokens):
        if text != "struct":
            continue
        if i and tokens[i - 1][0] == "pub":
            i, at = i - 1, tokens[i - 1][1]
        if i and tokens[i - 1][0] == "]":
            edits.append((tokens[i - 2][1], ", Drop"))  # Insert before ")" in derive(...).
        else:
            edits.append((at, "#[derive(Drop)] "))
    for at, text in reversed(edits):
        source = source[:at] + text + source[at:]
    return source


def adapt(source, compiler=COMPILER, rational=False):
    """Prepare compiler input. Added text stays on the first line and at the end, so source line numbers do not move."""
    door = read(os.path.join(ROOT, "language", "system.anu"))
    if compiler == "rattle":
        return "#![dialect(Checked)] " + for_rattle(source) + "\n" + door
    door = door.replace("    #![dialect(Rust)]\n", "")
    # A compile-time overflow must also stop the program at runtime.
    support = RATIONAL_SUPPORT if rational else ""
    return "#![allow(warnings, arithmetic_overflow, unconditional_panic)] " + source + "\n" + door + support


def build(source, folder, found=None):
    """Return (program path, "") or (None, compiler error message).

    Parsed rustc errors are appended to found when that list is supplied."""
    source, rational = lower_default_rationals(source)
    if rational and COMPILER != "rustc":
        return None, "the Rattle compiler does not yet support default rational values"
    if rational and "__ANU_FILE_MODULE__:fraction" not in source:
        with open(os.path.join(ROOT, "lib", "fraction.anu"), encoding="utf-8-sig") as module:
            fraction_module = "mod fraction { // __ANU_FILE_MODULE__:fraction\n" + module.read().rstrip("\n") + "\n}\n"
        declaration = re.search(r"(?m)^mod fraction;[ \t]*(?://.*)?$", source)
        if declaration:
            source = source[:declaration.start()] + fraction_module.rstrip("\n") + source[declaration.end():]
            if not re.search(r"(?m)^use (?:crate::)?fraction::Fraction;", source):
                source += "\nuse fraction::Fraction;\n"
        elif not re.search(r"\bmod fraction\s*\{", source):
            if not re.search(r"(?m)^use (?:crate::)?fraction::Fraction;", source):
                source += "\nuse fraction::Fraction;\n"
            source += "\n" + fraction_module
    path = os.path.join(folder, "main.rs" if COMPILER == "rustc" else "main.rt")
    binary = os.path.join(folder, "main.exe" if os.name == "nt" else "main")
    with open(path, "w", encoding="utf-8", newline="\n") as target:
        target.write(adapt(source, rational=rational))
    if COMPILER == "rustc":
        command = ["rustc", "--edition", "2021", "--crate-name", "anu_program", "-C", "overflow-checks=on", "-C", "opt-level=2", "--error-format=json", "-o", binary, path]
        if os.name == "nt":
            command[1:1] = ["-C", "link-arg=/STACK:8388608"]  # Use the default Linux stack size.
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
    """Remove help and note sections about compiler internals because they add noise for agents."""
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


# rustc may suggest features that are outside the core (Box, from_fn, <'a>, PartialEq).
# An agent may follow that help and get a second rejection, so provide a core-specific hint instead.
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
    """Format compiler errors like checker diagnostics: location, reason, source line, and caret."""
    lines = source.split("\n")
    prefix = len(adapt("", "rustc").split("\n")[0])  # Added text on the first line before the program.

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
        if first["label"] and not set(first["label"].replace("`", "").split()) <= words:  # Do not repeat the same information.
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
    """Report a runtime stop with the program file and line, not the temporary main.rs path."""
    last = source.count("\n") + 1
    shown = []

    def where(found):
        line = int(found[1])
        spot = t("модуль system", "module system") if line > last else place(line)
        if line <= last:
            shown.append(source.split("\n")[line - 1].strip())
        return f"panicked at {name}, {spot}:" if spot.startswith(t("рядок", "line")) else f"panicked at {spot}:"

    err = re.sub(r"panicked at .*?main\.r[st]:(\d+):\d+:", where, err)
    err = re.sub(r"(?m)^thread '.*?' (?:\(\d+\) )?(?=panicked at )", "", err)  # The thread name and number are noise.
    err = re.sub(r"(?m)^note: run with `RUST_BACKTRACE.*\n?", "", err).lstrip("\n")
    return err.rstrip("\n") + f"\n    {shown[0]}\n" if shown else err


def explain(code, err):
    """Normalize stack exhaustion and failed assertions because compilers report them differently or stay silent."""
    if "has overflowed its stack" in err or code in (-5, -11, 0xC00000FD):
        err += "panicked: " + t("стек вичерпано (надто глибока рекурсія або завеликий масив)",
                              "stack exhausted (recursion too deep or array too big)") + "\n"
    elif COMPILER == "rattle" and code == -4 and "panicked" not in err:
        err += "panicked: assertion failed\n"  # Rattle uses SIGILL without a message when assert! fails.
    return err


def run(binary, stdin=None, arguments=(), timeout=None):
    """Return (exit code, stdout, stderr)."""
    done = subprocess.run([binary, *arguments], input=stdin, capture_output=True, timeout=timeout)
    return done.returncode, done.stdout, explain(done.returncode, done.stderr.decode("utf-8", "replace"))


def pointed(error, source):
    """Show the source line and a caret at the column so the agent does not need to reopen the file."""
    found = re.match(r"(\d+): \D*?(\d+):", str(error))
    if not found:
        return ""
    line = source.split("\n")[int(found[1]) - 1]
    if not line.strip():  # An empty file has no source line to show.
        return ""
    before = "".join(c if c == "\t" else " " for c in line[: int(found[2]) - 1])
    return f"\n    {line}\n    {before}^"


def build_own(source, folder, target):
    """Build compiler.anu with Rust, then use it to build the program at target."""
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
    if arguments[:1] in (["help"], ["--help"], ["-h"], ["--describe"]) and not only_check:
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
    if own and lower_default_rationals(source)[1]:
        print("not yet supported: default rational values in compiler.anu", file=sys.stderr)
        sys.exit(1)
    if not shutil.which("rustc" if COMPILER == "rustc" else "bash"):
        print(t(f"не знайдено {COMPILER}: постав Rust (rustup) і додай у PATH",
                f"{COMPILER} not found: install Rust (rustup) and put it on PATH"), file=sys.stderr)
        sys.exit(2)
    with tempfile.TemporaryDirectory() as folder:
        found = []
        binary, message = build(source, folder, found)
        if not binary:
            # Use the module file name in diagnostics.
            print(compact(found, os.path.basename(program), source, place) or re.sub(r"main\.r[st]:(\d+)", lambda m: place(int(m[1])).replace(t(", рядок ", ", line "), ":").replace(t("рядок ", "line "), t("рядок:", "line:")), short(message)), file=sys.stderr)
            if advise(message, source):
                print(t("порада: ", "advice: ") + advise(message, source), file=sys.stderr)
            sys.exit(2)
        if only_check:
            print("ok")
            return
        if own:
            # rustc or Rattle has just checked types; compiler.anu does not check them.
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
