# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Випадкові програми: те, що зібрав compiler.anu, мусить поводитися, як зібране rustc.

python compiler_fuzz.py [скільки] [зерно]; потрібні rustc і Linux або WSL.
Програми складаються лише з того, що compiler.anu обіцяє вміти, тож будь-яка відмова
чи розбіжність - знахідка.
"""
import os
import random
import shutil
import subprocess
import sys
import tempfile

import core

HERE = os.path.dirname(os.path.abspath(__file__))
SIGNED = ("i8", "i16", "i32", "i64")
NUMBERS = ("u8", "u16", "u32", "usize", "u64") + SIGNED
# T::from з яких типів має rustc
WIDER = {"u16": ("u8",), "u32": ("u8", "u16"), "usize": ("u8", "u16"), "u64": ("u8", "u16", "u32"),
         "i16": ("u8", "i8"), "i32": ("u8", "u16", "i8", "i16"), "i64": ("u8", "u16", "u32", "i8", "i16", "i32")}
EDGES = {"u8": (0, 1, 2, 7, 127, 128, 254, 255),
         "u32": (0, 1, 2, 7, 255, 256, 65535, 65536, 2147483648, 4294967295),
         "usize": (0, 1, 2, 7, 255, 65536, 4294967295),
         "u64": (0, 1, 7, 4294967295, 4294967296, 9223372036854775808, 18446744073709551615),
         "i64": (0, 1, 2, 7, 255, 4294967295, 4294967296, 9223372036854775807),
         "u16": (0, 1, 255, 256, 32767, 32768, 65535),
         "i8": (0, 1, 2, 7, 64, 126, 127),
         "i16": (0, 1, 127, 128, 255, 32766, 32767),
         "i32": (0, 1, 255, 65536, 2147483646, 2147483647)}


class Program:
    def __init__(self, seed):
        self.r = random.Random(seed)
        self.count = 0

    def literal(self, kind):
        value = self.r.choice(EDGES[kind]) if self.r.random() < 0.3 else self.r.randrange(10)
        # за процедурою: rustc не рахує наперед і не відкидає програму
        if kind in SIGNED and self.r.random() < 0.4:
            return f"(-same_{kind}({value}{kind}))"
        return f"same_{kind}({value}{kind})"

    def leaf(self, scope, kind):
        names = [name for name, found, _ in scope["vars"] if found == kind]
        choice = self.r.random()
        if names and choice < 0.6:
            return self.r.choice(names)
        arrays = [a for a in scope["arrays"] if a[1] == kind]
        if arrays and choice < 0.75:
            name, _, length = self.r.choice(arrays)
            return f"{name}[{self.index(scope, length)}]"
        constants = [name for name, found in scope.get("constants", []) if found == kind]
        if constants and choice < 0.9:
            return self.r.choice(constants)
        if kind == "u32" and scope["state"] and choice < 0.85:
            return self.r.choice(("s.total", f"s.cells[{self.index(scope, 4)}]"))
        return self.literal(kind)

    def index(self, scope, length):
        # зрідка - за межу: обидві програми мусять зупинитися однаково
        if self.r.random() < 0.02:
            return f"same_usize({length}usize)"
        names = [name for name, found, _ in scope["vars"] if found == "usize"]
        names += [name for name, found in scope.get("constants", []) if found == "usize"]
        if names and self.r.random() < 0.6:
            return f"{self.r.choice(names)} % {length}usize"
        return f"{self.r.randrange(length)}usize"

    def number(self, scope, kind, depth=0):
        choice = self.r.random()
        if depth > 2 or choice < 0.4:
            return self.leaf(scope, kind)
        if choice < 0.5 and kind != "u8":
            other = self.r.choice(WIDER.get(kind, (kind,)))
            if kind != other:
                return f"{kind}::from({self.number(scope, other, depth + 1)})"
        if choice < 0.55 and scope["functions"]:
            fitting = [f for f in scope["functions"] if f[1] == kind]
            if fitting:
                name, _, parameters = self.r.choice(fitting)
                values = ", ".join(self.number(scope, p, depth + 1) for p in parameters)
                return f"{name}({values})"
        op = self.r.choice("+-*/%")
        left = self.number(scope, kind, depth + 1)
        right = self.number(scope, kind, depth + 1)
        if op in "/%" and self.r.random() < 0.9:
            right = f"({right} % 7{kind} + 1{kind})"
        elif op in "+*" and self.r.random() < 0.7:
            left = f"{left} % 13{kind}"
            right = f"{right} % 13{kind}"
        elif op == "-" and self.r.random() < 0.8:
            return f"({left} % 100{kind} + 100{kind} - {right} % 100{kind})"
        return f"({left} {op} {right})"

    def truth(self, scope, depth=0):
        choice = self.r.random()
        names = [name for name, found, _ in scope["vars"] if found == "bool"]
        if names and choice < 0.15:
            return self.r.choice(names)
        if depth < 2 and choice < 0.3:
            op = self.r.choice(("&&", "||"))
            return f"({self.truth(scope, depth + 1)} {op} {self.truth(scope, depth + 1)})"
        if depth < 2 and choice < 0.37:
            return f"!({self.truth(scope, depth + 1)})"
        kind = self.r.choice(NUMBERS)
        op = self.r.choice(("==", "!=", "<", ">", "<=", ">="))
        return f"{self.number(scope, kind, 1)} {op} {self.number(scope, kind, 1)}"

    def fresh(self, prefix):
        self.count += 1
        return f"{prefix}{self.count}"

    def block(self, scope, depth, indent):
        inner = {key: list(value) if isinstance(value, list) else value for key, value in scope.items()}
        lines = []
        for _ in range(self.r.randint(1, 5 - depth)):
            lines += self.statement(inner, depth, indent)
        return lines

    def statement(self, scope, depth, indent):
        pad = "    " * indent
        choice = self.r.random()
        kind = self.r.choice(NUMBERS)
        if choice < 0.2:
            name = self.fresh("v")
            if self.r.random() < 0.2:
                line = f"{pad}let mut {name}: bool = {self.truth(scope)};"
                scope["vars"].append((name, "bool", True))
            else:
                line = f"{pad}let mut {name}: {kind} = {self.number(scope, kind)};"
                scope["vars"].append((name, kind, True))
            return [line]
        if choice < 0.27:
            name, length = self.fresh("a"), self.r.randint(1, 5)
            line = f"{pad}let mut {name} = [{self.number(scope, kind)}; {length}];"
            scope["arrays"].append((name, kind, length))
            return [line]
        if choice < 0.45:
            mutable = [v for v in scope["vars"] if v[2]]
            if mutable:
                name, found, _ = self.r.choice(mutable)
                if found == "bool":
                    return [f"{pad}{name} = {self.truth(scope)};"]
                op = self.r.choice(("=", "=", "+=", "-="))
                return [f"{pad}{name} {op} {self.number(scope, found)};"]
        if choice < 0.52 and scope["arrays"]:
            name, found, length = self.r.choice(scope["arrays"])
            op = self.r.choice(("=", "+=", "-="))
            return [f"{pad}{name}[{self.index(scope, length)}] {op} {self.number(scope, found)};"]
        if choice < 0.56 and self.r.random() < 0.5:
            return self.newer(scope, pad, kind)
        pairs = [a for a in scope["arrays"] if a[1] == "u32" and a[2] >= 2]
        if pairs and scope["state"] and choice < 0.56:
            # побічна дія і в індексі, і в правій частині: видно порядок обчислення
            name = self.r.choice(pairs)[0]
            op = self.r.choice(("=", "+=", "-="))
            return [f"{pad}{name}[step(&mut s)] {op} tock(&mut s);"]
        if choice < 0.6 and scope["state"]:
            if self.r.random() < 0.4:
                # поки s позичено, аргументи його читати не можуть
                free = dict(scope, state=False)
                return [f"{pad}bump(&mut s, {self.index(free, 4)}, {self.number(free, 'u32')});"]
            target = self.r.choice(("s.total", f"s.cells[{self.index(scope, 4)}]"))
            return [f"{pad}{target} {self.r.choice(('=', '+=', '-='))} {self.number(scope, 'u32')};"]
        if choice < 0.72 and depth < 2:
            lines = [f"{pad}if {self.truth(scope)} {{"] + self.block(scope, depth + 1, indent + 1)
            if self.r.random() < 0.35:
                lines += [f"{pad}}} else if {self.truth(scope)} {{"] + self.block(scope, depth + 1, indent + 1)
                if self.r.random() < 0.5:
                    lines += [f"{pad}}} else {{"] + self.block(scope, depth + 1, indent + 1)
            elif self.r.random() < 0.5:
                lines += [f"{pad}}} else {{"] + self.block(scope, depth + 1, indent + 1)
            return lines + [f"{pad}}}"]
        if choice < 0.8 and depth < 2:
            name = self.fresh("idx")
            body = self.block(scope, depth + 1, indent + 1)
            scope["vars"].append((name, "usize", False))
            return ([f"{pad}let mut {name} = 0usize;", f"{pad}while {name} < {self.r.randint(1, 4)}usize {{"]
                    + body + [f"{pad}    {name} += 1;", f"{pad}}}"])
        if choice < 0.83:
            return [f"{pad}assert!({self.truth(scope)} || {self.number(scope, 'u32')} < 4000000000u32);"]
        if self.r.random() < 0.15:
            return [f'{pad}println!("{self.fresh("b")} {{}}", {self.truth(scope)});']
        names = [v[0] for v in scope["vars"]]
        if names and self.r.random() < 0.4:
            return [f'{pad}println!("{{{self.r.choice(names)}}} {{{{}}}}");']
        values = [self.number(scope, self.r.choice(NUMBERS)) for _ in range(self.r.randint(1, 3))]
        return [f'{pad}println!("{self.fresh("p")}{" {}" * len(values)}", {", ".join(values)});']

    def newer(self, scope, pad, kind):
        """Молодші частини мови: список, &mut на число, копія й повернення запису, модуль, тип із вживання."""
        which = self.r.randrange(6)
        mutable = [v for v in scope["vars"] if v[2] and v[1] != "bool"]
        if which == 0:
            name, length = self.fresh("a"), self.r.randint(1, 4)
            items = ", ".join(self.number(scope, kind, 1) for _ in range(length))
            scope["arrays"].append((name, kind, length))
            return [f"{pad}let mut {name}: [{kind}; {length}] = [{items}];"]
        if which == 1 and mutable:
            name, found, _ = self.r.choice(mutable)
            return [f"{pad}put_{found}(&mut {name}, {self.literal(found)});",
                    f'{pad}println!("{{{name}}}");']
        if which == 2 and scope["state"]:
            name = self.fresh("c")
            return [f"{pad}let mut {name} = s;", f"{pad}{name}.total += 1u32;",
                    f"{pad}{name}.cells[{self.index(scope, 4)}] = {self.number(scope, 'u32')};",
                    f'{pad}println!("{name} {{}} {{}} {{}} {{}}", {name}.total, s.total, {name}.cells[0], s.cells[0]);']
        if which == 3:
            name = self.fresh("m")
            return [f"{pad}let {name} = made({self.number(scope, 'u32', 1)});",
                    f'{pad}println!("{name} {{}} {{}}", {name}.total, {name}.cells[3]);']
        if which == 4:
            return [f'{pad}println!("{self.fresh("k")} {{}}", tools::half({self.number(scope, "u32", 1)}));']
        # тип compiler.anu бачить лише зі сталої чи змінної, не з виклику
        name = self.fresh("t")
        scope["vars"].append((name, kind, True))
        return [f"{pad}let mut {name} = 0;", f"{pad}{name} = {self.r.randrange(100)}{kind};",
                f"{pad}{name} += {self.literal(kind)} % 3{kind};"]

    def text(self):
        offset = self.r.randrange(1, 10)
        width = self.r.randrange(1, 1000)
        index = self.r.randrange(4)
        negative = self.r.randrange(1, 128)
        constants = [("FUZZ_OFFSET", "u32"), ("FUZZ_WIDTH", "u16"),
                     ("FUZZ_INDEX", "usize"), ("FUZZ_NEGATIVE", "i8")]
        functions, lines = [], [
            "mod bits_u12;",
            "mod bits_i1;",
            "mod packed_u12x8;",
            "use bits_u12::u12;",
            "use bits_u12::u12_new;",
            "use bits_u12::u12_add;",
            "use bits_u12::u12_get;",
            "use bits_i1::i1_new;",
            "use bits_i1::i1_get;",
            "use packed_u12x8::u12x8;",
            "use packed_u12x8::u12x8_new;",
            "use packed_u12x8::u12x8_get;",
            "use packed_u12x8::u12x8_set;",
            f"const FUZZ_OFFSET: u32 = {offset}u32;",
            f"const FUZZ_WIDTH: u16 = {width}u16;",
            f"const FUZZ_INDEX: usize = {index}usize;",
            f"const FUZZ_NEGATIVE: i8 = -{negative}i8;",
            "#[derive(Clone, Copy)]",
            "struct State {",
            "    cells: [u32; 4],",
            "    total: u32,",
            "}",
            "fn same_u8(x: u8) -> u8 {",
            "    return x;",
            "}",
            "fn same_u32(x: u32) -> u32 {",
            "    return x;",
            "}",
            "fn same_usize(x: usize) -> usize {",
            "    return x;",
            "}",
            "fn same_u64(x: u64) -> u64 {",
            "    return x;",
            "}",
            "fn array_add(a: &mut [u32; 4], at: usize, by: u32) {",
            "    a[at] += by;",
            "}",
            "fn twice(x: u32) -> u32 {",
            "    return x * 2u32;",
            "}",
            "fn apply(f: fn(u32) -> u32, x: u32) -> u32 {",
            "    return f(x);",
            "}",
            "fn step(s: &mut State) -> usize {",
            "    s.total = s.total % 100u32 + 1u32;",
            "    if s.total % 2u32 == 0u32 {",
            "        return 0usize;",
            "    }",
            "    return 1usize;",
            "}",
            "fn tock(s: &mut State) -> u32 {",
            "    s.total = s.total % 100u32 + 7u32;",
            "    return s.total;",
            "}",
            "fn bump(s: &mut State, at: usize, by: u32) {",
            "    s.cells[at] += by % 100u32;",
            "    s.total += s.cells[at] % 100u32;",
            "}",
            "fn made(n: u32) -> State {",
            "    return State { cells: [n; 4], total: n % 100u32 };",
            "}",
            "fn nested_grid() -> [[u32; 2]; 2] {",
            "    return [[1u32, 2u32], [3u32, 4u32]];",
            "}",
            "mod tools {",
            "    pub fn half(x: u32) -> u32 {",
            "        return x / 2u32;",
            "    }",
            "}",
        ]
        functions.append(("twice", "u32", ("u32",)))
        for kind in (("u16",) + SIGNED):
            lines += [f"fn same_{kind}(x: {kind}) -> {kind} {{", "    return x;", "}"]
        for kind in NUMBERS:
            lines += [f"fn put_{kind}(x: &mut {kind}, by: {kind}) {{", f"    *x = *x % 100{kind} + by % 100{kind};", "}"]
        for _ in range(self.r.randint(0, 2)):
            name, result = self.fresh("f"), self.r.choice(NUMBERS)
            parameters = [self.r.choice(NUMBERS) for _ in range(self.r.randint(1, 3))]
            names = [self.fresh("x") for _ in parameters]
            scope = {"vars": [(n, p, False) for n, p in zip(names, parameters)],
                     "arrays": [], "functions": list(functions), "state": False,
                     "constants": list(constants)}
            lines.append(f"fn {name}({', '.join(f'{n}: {p}' for n, p in zip(names, parameters))}) -> {result} {{")
            lines += self.block(scope, 1, 1)
            lines += [f"    return {self.number(scope, result)};", "}"]
            functions.append((name, result, parameters))
        scope = {"vars": [("indirect", "u32", False), ("signed_const", "i8", False)],
                 "arrays": [("borrowed", "u32", 4)], "functions": functions,
                 "state": True, "constants": list(constants)}
        lines += [
            "fn main() {",
            "    let mut s = State { cells: [1u32; 4], total: 0 };",
            "    let mut borrowed = [1u32; 4];",
            "    array_add(&mut borrowed, FUZZ_INDEX, FUZZ_OFFSET);",
            "    let indirect = apply(twice, FUZZ_OFFSET);",
            "    let nested = nested_grid();",
            '    println!("nested {} {}", nested[0usize][1usize], nested[1usize][0usize]);',
            "    let narrow = u12_add(u12_new(FUZZ_WIDTH), u12_new(7u16));",
            "    let mut packed = u12x8_new();",
            "    u12x8_set(&mut packed, FUZZ_INDEX, u12_get(narrow));",
            "    let packed_value = u12x8_get(&packed, FUZZ_INDEX);",
            "    let signed_small = i1_get(i1_new(-1i8));",
            "    let signed_const = FUZZ_NEGATIVE;",
            "    println!(\"features {} {} {} {}\", indirect, borrowed[FUZZ_INDEX], packed_value, signed_small);",
            "    println!(\"constants {} {}\", FUZZ_OFFSET, signed_const);",
            "    if FUZZ_OFFSET == 0u32 {",
            "        s.total = 1u32;",
            "    } else if FUZZ_OFFSET < 5u32 {",
            "        s.total = FUZZ_OFFSET;",
            "    } else {",
            "        s.total = FUZZ_OFFSET + 1u32;",
            "    }",
        ]
        for _ in range(self.r.randint(5, 14)):
            lines += self.statement(scope, 0, 1)
        for name, kind, _ in scope["vars"]:
            if kind != "bool":
                lines.append(f'    println!("{name} {{}}", {name});')
        lines.append('    println!("end {}", s.total);')
        lines.append("}")
        return "\n".join(lines) + "\n"

def linux_path(path):
    return "/mnt/" + path[0].lower() + path[2:].replace("\\", "/") if os.name == "nt" else path


def untyped_comparison_lets(source):
    """Виявити let без явного типу, ініціалізований порівнянням."""
    found = []
    for number, line in enumerate(source.splitlines(), 1):
        line = line.strip()
        if not line.startswith("let "):
            continue
        declaration, separator, expression = line.partition("=")
        if not separator or ":" in declaration:
            continue
        if any(operator in expression for operator in ("==", "!=", "<=", ">=", "<", ">")):
            found.append(f"{number}: {line}")
    return found


def missing_features(source):
    """Покриття конструкцій, заради яких розширено генератор."""
    required = (
        ("масив у параметрі &mut", "a: &mut [u32; 4]"),
        ("процедурний параметр", "f: fn(u32) -> u32"),
        ("гілка else if", "else if "),
        ("модуль вузького числа", "mod bits_u12;"),
        ("модуль знакового вузького числа", "mod bits_i1;"),
        ("щільний масив", "mod packed_u12x8;"),
        ("стала", "const FUZZ_OFFSET: u32 ="),
        ("від'ємна стала", "const FUZZ_NEGATIVE: i8 = -"),
        ("вкладений масив у результаті", "fn nested_grid() -> [[u32; 2]; 2]"),
    )
    return [name for name, marker in required if marker not in source]

def compare(count, seed, compiler_command=None):
    """Звірити компілятор або задану команду; повернути перевірені й пропущені програми та знахідки."""
    shell = ["wsl", "--exec", "sh"] if os.name == "nt" else ["sh"]
    # на Windows програма wsl буває й без самого Linux: пробуємо
    if os.name == "nt" and (not shutil.which("wsl")
                            or subprocess.run(shell + ["-c", "exit 0"], capture_output=True, timeout=120).returncode):
        return None
    with tempfile.TemporaryDirectory() as folder:
        compiler = None
        if compiler_command is None:
            with open(os.path.join(HERE, "compiler.anu"), encoding="utf-8") as source:
                compiler, message = core.build(source.read(), folder)
            if not compiler:
                raise SystemExit("compiler.anu не компілюється: " + message[:500])
        found, ready, skipped = [], [], 0
        invalid_place = os.path.join(folder, "nested-invalid")
        os.mkdir(invalid_place)
        invalid_nested = (
            "fn grid() -> [[u32; 2]; 2] { return [[1u32, 2u32], [3u32, 4u32, 5u32]]; } fn main() {}",
            "fn grid() -> [[u32; 2]; 2] { return [[1u32, 2u32], [3u8, 4u8]]; } fn main() {}",
        )
        for text in invalid_nested:
            reference, _ = core.build(text, invalid_place)
            if reference:
                found.append((seed, "rustc прийняв некоректний вкладений масив", text))
                continue
            if compiler_command is None:
                code, out, _ = core.run(compiler, text.encode(), timeout=60)
            else:
                done = subprocess.run(compiler_command, input=text.encode(), capture_output=True, timeout=60)
                code, out = done.returncode, done.stdout
            if code or not out.startswith(b"not yet supported"):
                found.append((seed, "не відхилив хибний тип чи розмір вкладеного масиву", text))
        for number in range(seed, seed + count):
            text = Program(number).text()
            place = os.path.join(folder, f"case{number}")
            os.mkdir(place)
            source_path = os.path.join(place, "input.anu")
            with open(source_path, "w", encoding="utf-8", newline="\n") as target:
                target.write(text)
            try:
                assembled, _ = core.assemble(source_path)
            except core.Outside as error:
                found.append((number, "не розгорнув згенеровані модулі: " + str(error)[:80], text))
                continue
            reference, message = core.build(assembled, place)
            if not reference:
                skipped += 1  # rustc сам бачить переповнення чи вихід за межу
                continue
            if compiler_command is None:
                code, out, err = core.run(compiler, assembled.encode(), timeout=60)
            else:
                done = subprocess.run(compiler_command, input=assembled.encode(), capture_output=True, timeout=60)
                code, out, err = done.returncode, done.stdout, done.stderr
            if code or not out.startswith(b"\x7fELF"):
                detail = err or out
                found.append((number, "не зібрав: " + detail[:80].decode("utf-8", "replace"), text))
                continue
            with open(os.path.join(place, "ours"), "wb") as target:
                target.write(out)
            os.chmod(os.path.join(place, "ours"), 0o755)
            ready.append((number, place, reference, text))
        script = os.path.join(folder, "all.sh")
        with open(script, "w", newline="\n") as target:
            for _, place, _, _ in ready:
                at = linux_path(place)
                target.write(f"timeout 10 {at}/ours >{at}/out 2>/dev/null; echo $? >{at}/code\n")
        subprocess.run(shell + [linux_path(script)], timeout=600)
        for number, place, reference, text in ready:
            with open(os.path.join(place, "code")) as source:
                code = int(source.read())
            with open(os.path.join(place, "out"), "rb") as source:
                out = source.read()
            want = core.run(reference, b"", timeout=30)
            if (code, out.split()) != (101 if want[0] else 0, want[1].split()):
                found.append((number, f"коди {code} і {want[0]}, вивід {out[-60:]!r} і {want[1][-60:]!r}", text))
        return len(ready), skipped, found


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    result = compare(count, seed)
    if result is None:
        raise SystemExit("нема Linux (на Windows - WSL)")
    checked, skipped, found = result
    print(f"порівняно {checked}, пропущено {skipped} (rustc не прийняв), знахідок {len(found)}")
    for number, what, text in found[:5]:
        print(f"--- зерно {number}: {what}")
    if found:
        print(min((f[2] for f in found), key=len))
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
