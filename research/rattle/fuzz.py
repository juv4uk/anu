#!/usr/bin/env python3
"""Випадкові програми ядра проти незалежного обчислення в Python.

    fuzz.py [кількість] [зерно]

Генератор будує програму й водночас знає, що вона мусить надрукувати і на якій
дії зупинитися. Розбіжність означає помилку компілятора (або цього файла).
Ручні тести перевіряють те, про що ми здогадалися; цей - решту.
"""
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
TYPES = {f"{s}{w}": (s == "i", w) for s in "ui" for w in (8, 16, 32, 64)}
# T::from(S): S вужчий і вміщується цілком
WIDER = {t: [s for s, (ss, sw) in TYPES.items()
             if sw < w and (ss == signed or (signed and not ss))] for t, (signed, w) in TYPES.items()}


class Panic(Exception):
    pass


def bounds(t):
    signed, width = TYPES[t]
    return (-(1 << width - 1), (1 << width - 1) - 1) if signed else (0, (1 << width) - 1)


def fit(value, t, what):
    low, high = bounds(t)
    if not low <= value <= high:
        raise Panic(f"attempt to {what} with overflow")
    return value


def arith(op, a, b, t):
    if op == "+":
        return fit(a + b, t, "add")
    if op == "-":
        return fit(a - b, t, "subtract")
    if op == "*":
        return fit(a * b, t, "multiply")
    name = "divide" if op == "/" else "calculate the remainder"
    if b == 0:
        raise Panic("attempt to divide by zero" if op == "/" else
                    "attempt to calculate the remainder with a divisor of zero")
    quotient = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)  # до нуля, не вниз
    fit(quotient, t, name)
    return quotient if op == "/" else a - b * quotient


class Gen:
    def __init__(self, seed):
        self.rng = random.Random(seed)
        self.vars = {f"v{i}": self.rng.choice(list(TYPES)) for i in range(self.rng.randint(4, 8))}
        self.array_type = self.rng.choice(list(TYPES))
        self.length = self.rng.randint(2, 5)

    def literal(self, t):
        low, high = bounds(t)
        pick = self.rng.random()
        if pick < 0.95:
            value = self.rng.randint(max(low, -3), min(high, 9))
        elif pick < 0.99:
            value = self.rng.choice([low, high, high - 1, high // 2, low + 1])
        else:
            value = self.rng.randint(low, high)
        if value < 0:  # саме число без знаку мусить уміщатися в тип
            value = max(value, -high)
        return (f"{value}{t}" if value >= 0 else f"(0{t} - {-value}{t})"), ("lit", value)

    def expr(self, t, depth):
        choice = self.rng.random()
        same = [name for name, type_ in self.vars.items() if type_ == t]
        if depth > 1 or choice < 0.4:
            if same and self.rng.random() < 0.7:
                name = self.rng.choice(same)
                return name, ("var", name)
            return self.literal(t)
        if choice < 0.45 and WIDER[t]:
            source = self.rng.choice(WIDER[t])
            narrow = [name for name, type_ in self.vars.items() if type_ == source]
            if narrow:
                name = self.rng.choice(narrow)
                return f"{t}::from({name})", ("var", name)
        if choice < 0.52 and t == self.array_type:
            index = self.rng.randrange(self.length + (self.rng.random() < 0.03))
            return f"a[pick({index}usize)]", ("elem", index)
        if choice < 0.57 and TYPES[t][0] and same:
            name = self.rng.choice(same)
            return f"(-{name})", ("neg", ("var", name), t)
        # віднімання в типах без знаку й множення найчастіше переповнюють
        op = self.rng.choice("+++++---*//%%" if TYPES[t][0] else "++++++-*//%%")
        left, l = self.expr(t, depth + 1)
        right, r = self.expr(t, depth + 1)
        return f"({left} {op} {right})", ("op", op, l, r, t)

    def cond(self, depth):
        if depth < 2 and self.rng.random() < 0.25:
            op = self.rng.choice(["&&", "||"])
            left, l = self.cond(depth + 1)
            right, r = self.cond(depth + 1)
            return f"({left} {op} {right})", (op, l, r)
        name = self.rng.choice(list(self.vars))
        right, r = self.expr(self.vars[name], 2)
        op = self.rng.choice(["==", "!=", "<", ">", "<=", ">="])
        return f"{name} {op} {right}", ("cmp", op, ("var", name), r)

    def statements(self, depth, count):
        text, nodes = [], []
        for _ in range(count):
            kind = self.rng.random()
            name = self.rng.choice(list(self.vars))
            t = self.vars[name]
            if kind < 0.45:
                op = self.rng.choice(["=", "=", "+=", "-="])
                source, node = self.expr(t, 0)
                text.append(f"{name} {op} {source};")
                nodes.append(("assign", name, op, node, t))
            elif kind < 0.55:
                index = self.rng.randrange(self.length)
                source, node = self.expr(self.array_type, 0)
                text.append(f"a[pick({index}usize)] = {source};")
                nodes.append(("store", index, node))
            elif kind < 0.7 and depth < 2:
                c, cn = self.cond(0)
                yes, yn = self.statements(depth + 1, self.rng.randint(1, 3))
                no, nn = self.statements(depth + 1, self.rng.randint(1, 2))
                text += [f"if {c} {{"] + ["    " + x for x in yes] + ["} else {"] + ["    " + x for x in no] + ["}"]
                nodes.append(("if", cn, yn, nn))
            elif kind < 0.8 and depth < 2:
                times = self.rng.randint(0, 4)
                body, bn = self.statements(depth + 1, self.rng.randint(1, 3))
                counter = f"k{self.rng.randrange(10**6)}"
                text += [f"let mut {counter} = 0u32;", f"while {counter} < {times} {{"]
                text += ["    " + x for x in body] + [f"    {counter} += 1;", "}"]
                nodes.append(("repeat", times, bn))
            else:
                text.append(f'println!("{{}}", {name});')
                nodes.append(("print", name))
        return text, nodes

    def program(self):
        start = {name: self.literal(t) for name, t in self.vars.items()}
        items = [self.literal(self.array_type) for _ in range(self.length)]
        body, nodes = self.statements(0, self.rng.randint(6, 16))
        lines = ["#![dialect(Checked)]",
                 "fn pick(i: usize) -> usize {", "    return i;", "}",
                 "fn main() {"]
        lines += [f"    let mut {n}: {t} = {start[n][0]};" for n, t in self.vars.items()]
        lines.append(f"    let mut a: [{self.array_type}; {self.length}] = [{', '.join(x[0] for x in items)}];")
        lines += ["    " + x for x in body]
        for name in self.vars:
            lines.append(f'    println!("{{}}", {name});')
            nodes.append(("print", name))
        lines.append("}")

        env = {n: v[1][1] for n, v in start.items()}
        array = [x[1][1] for x in items]
        out, panic = [], None
        try:
            execute(nodes, env, array, out)
        except Panic as error:
            panic = str(error)
        return "\n".join(lines) + "\n", out, panic


def value(node, env, array):
    kind = node[0]
    if kind == "lit":
        return node[1]
    if kind == "var":
        return env[node[1]]
    if kind == "elem":
        if node[1] >= len(array):
            raise Panic("index out of bounds")
        return array[node[1]]
    if kind == "neg":
        return fit(-value(node[1], env, array), node[2], "negate")
    if kind == "op":
        left = value(node[2], env, array)
        return arith(node[1], left, value(node[3], env, array), node[4])
    if kind == "&&":
        return value(node[1], env, array) and value(node[2], env, array)
    if kind == "||":
        return value(node[1], env, array) or value(node[2], env, array)
    a, b = value(node[2], env, array), value(node[3], env, array)
    return {"==": a == b, "!=": a != b, "<": a < b, ">": a > b, "<=": a <= b, ">=": a >= b}[node[1]]


def execute(nodes, env, array, out):
    for node in nodes:
        kind = node[0]
        if kind == "assign":
            _, name, op, source, t = node
            result = value(source, env, array)
            env[name] = result if op == "=" else arith(op[0], env[name], result, t)
        elif kind == "store":
            array[node[1]] = value(node[2], env, array)
        elif kind == "if":
            execute(node[2] if value(node[1], env, array) else node[3], env, array, out)
        elif kind == "repeat":
            for _ in range(node[1]):
                execute(node[2], env, array, out)
        else:
            out.append(str(env[node[1]]))


def one(seed):
    """None, якщо все збіглося; інакше опис розбіжності."""
    source, out, panic = Gen(seed).program()
    with tempfile.TemporaryDirectory() as folder:
        path, binary = os.path.join(folder, "p.rt"), os.path.join(folder, "main")
        with open(path, "w", encoding="utf-8") as target:
            target.write(source)
        env = dict(os.environ, CHECKED_OUT=binary, PYTHONDONTWRITEBYTECODE="1")
        form = subprocess.run([sys.executable, os.path.join(HERE, "core_check.py"), path], capture_output=True, env=env)
        if form.returncode:
            return seed, "генератор вийшов за ядро: " + form.stderr.decode().strip(), source, panic
        built = subprocess.run(["bash", os.path.join(HERE, "checked.sh"), path], capture_output=True, env=env, timeout=900)
        if built.returncode:
            return seed, "не компілюється: " + built.stderr.decode()[:300], source, panic
        ran = subprocess.run([binary], capture_output=True, timeout=60)
    got, err = ran.stdout.decode().split(), ran.stderr.decode()
    if got != out:
        return seed, f"вивід {got} замість {out}", source, panic
    if panic is None and ran.returncode != 0:
        return seed, f"зупинка, якої не мало бути: {err.strip()}", source, panic
    if panic is not None and (ran.returncode == 0 or panic not in err):
        return seed, f"чекали «{panic}», а маємо код {ran.returncode}: {err.strip()}", source, panic
    return None, None, None, panic


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    first = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    seeds = range(first * 100000, first * 100000 + count)
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(one, seeds))
    bad = [r for r in results if r[0] is not None]
    kinds = {}
    for r in results:
        kinds[r[3] or "дійшла до кінця"] = kinds.get(r[3] or "дійшла до кінця", 0) + 1
    print(f"зерно {first}: програм {count}, розбіжностей {len(bad)}")
    for kind, number in sorted(kinds.items(), key=lambda x: -x[1]):
        print(f"  {number:4}  {kind}")
    for seed, why, source, _ in bad[:3]:
        print(f"--- програма {seed}: {why}\n{source}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
