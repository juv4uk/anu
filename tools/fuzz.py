#!/usr/bin/env python3
# This utility lives under tools/ with the other Anu development helpers.
"""Generate random core programs and compare them with an independent Python evaluator.

    fuzz.py [count] [seed]

The generator builds a program and records its expected output and expected
runtime stop. A mismatch indicates a compiler bug or a bug in this test tool.
Manual tests cover known cases; fuzzing explores the remaining cases.
"""
import os
import random
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import core  # noqa: E402
from core_check import Outside, Parser  # noqa: E402
TYPES = {f"{s}{w}": (s == "i", w) for s in "ui" for w in (8, 16, 32, 64)}
# T::from(S): S is narrower and fits completely.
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
    quotient = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)  # Truncate toward zero, not toward negative infinity.
    fit(quotient, t, name)
    return quotient if op == "/" else a - b * quotient


class Gen:
    def __init__(self, seed):
        self.rng = random.Random(seed)
        self.vars = {f"v{i}": self.rng.choice(list(TYPES)) for i in range(self.rng.randint(4, 8))}
        self.array_type = self.rng.choice(list(TYPES))
        self.length = self.rng.randint(2, 5)
        self.fields = {f"f{i}": self.rng.choice(list(TYPES)) for i in range(self.rng.randint(2, 3))}
        self.pure, self.mutators = {}, {}  # Functions: f(x, y) -> T and m(&mut S, x).
        self.items = []
        for i in range(self.rng.randint(1, 3)):
            t = self.rng.choice(list(TYPES))
            source, node = self.body({"x": t, "y": t}, t)
            self.items += [f"fn h{i}(x: {t}, y: {t}) -> {t} {{", f"    return {source};", "}"]
            self.pure[f"h{i}"] = (t, node)
        for i in range(self.rng.randint(1, 2)):
            field = self.rng.choice(list(self.fields))
            t = self.fields[field]
            inner = {f"p.{f}": ft for f, ft in self.fields.items()} | {"x": t}
            source, node = self.body(inner, t)
            self.items += [f"fn m{i}(p: &mut S, x: {t}) {{", f"    p.{field} = {source};", "}"]
            self.mutators[f"m{i}"] = (field, t, node)
        self.vars.update({f"s.{f}": t for f, t in self.fields.items()})

    def body(self, inner, t):
        """Return an expression inside a function, where only its parameters are visible."""
        outer, self.vars, self.inside = self.vars, inner, True
        result = self.expr(t, 0)
        self.vars, self.inside = outer, False
        return result

    def literal(self, t):
        low, high = bounds(t)
        pick = self.rng.random()
        if pick < 0.95:
            value = self.rng.randint(max(low, -3), min(high, 9))
        elif pick < 0.99:
            value = self.rng.choice([low, high, high - 1, high // 2, low + 1])
        else:
            value = self.rng.randint(low, high)
        if value < 0:  # The unsigned magnitude itself must fit the type.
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
        inside = getattr(self, "inside", False)
        if not inside and 0.4 <= choice < 0.48:
            calls = [n for n, (rt, _) in self.pure.items() if rt == t]
            if calls:
                name = self.rng.choice(calls)
                left, l = self.expr(t, depth + 1)
                right, r = self.expr(t, depth + 1)
                return f"{name}({left}, {right})", ("call", self.pure[name][1], l, r)
        if not inside and choice < 0.52 and t == self.array_type:
            index = self.rng.randrange(self.length + (self.rng.random() < 0.03))
            return f"a[pick({index}usize)]", ("elem", index)
        if choice < 0.57 and TYPES[t][0] and same:
            name = self.rng.choice(same)
            return f"(-{name})", ("neg", ("var", name), t)
        # Subtraction on unsigned types and multiplication are common overflow cases.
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
            elif kind < 0.49:
                call = self.rng.choice(list(self.mutators))
                field, ft, body = self.mutators[call]
                source, node = self.expr(ft, 1)
                # Arguments are evaluated first; s cannot be read while it is borrowed.
                temp = f"t{self.rng.randrange(10**6)}"
                text += [f"let {temp} = {source};", f"{call}(&mut s, {temp});"]
                nodes.append(("mutate", field, list(self.fields), body, node))
            elif kind < 0.52:
                # A copied struct can change without affecting the original.
                field = self.rng.choice(list(self.fields))
                source, node = self.expr(self.fields[field], 1)
                copy = f"c{self.rng.randrange(10**6)}"
                text += [f"let mut {copy} = s;", f"{copy}.{field} = {source};",
                         f'println!("{{}} {{}}", {copy}.{field}, s.{field});']
                nodes.append(("copy", field, node))
            elif kind < 0.535:
                c, cn = self.cond(0)
                text.append(f"assert!({c});")
                nodes.append(("assert", cn))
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
        lines = ["#[derive(Clone, Copy)]", "struct S {"]
        lines += [f"    {f}: {t}," for f, t in self.fields.items()]
        lines += ["}", "fn pick(i: usize) -> usize {", "    return i;", "}"] + self.items + ["fn main() {"]
        lines += [f"    let mut {n}: {t} = {start[n][0]};" for n, t in self.vars.items() if "." not in n]
        lines.append("    let mut s = S { " + ", ".join(f"{f}: {start['s.' + f][0]}" for f in self.fields) + " };")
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
    if kind == "call":
        left = value(node[2], env, array)
        return value(node[1], {"x": left, "y": value(node[3], env, array)}, array)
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
        elif kind == "mutate":
            _, field, fields, body, argument = node
            inner = {f"p.{f}": env[f"s.{f}"] for f in fields}
            inner["x"] = value(argument, env, array)
            env[f"s.{field}"] = value(body, inner, array)
        elif kind == "copy":
            _, field, source = node
            copied = value(source, env, array)
            out += [str(copied), str(env[f"s.{field}"])]
        elif kind == "assert":
            if not value(node[1], env, array):
                raise Panic("assertion failed")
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
    """Return None when the result matches, or a description of the mismatch."""
    source, out, panic = Gen(seed).program()
    with tempfile.TemporaryDirectory() as folder:
        try:
            Parser(source).program()
        except Outside as error:
            return seed, f"generated program is outside the core: {error}", source, panic
        binary, message = core.build(source, folder)
        if not binary:
            return seed, "does not compile: " + message[:300], source, panic
        code, stdout, err = core.run(binary, timeout=60)
    got = stdout.decode().split()
    if got != out:
        return seed, f"output {got} instead of {out}", source, panic
    if panic is None and code != 0:
        return seed, f"unexpected stop: {err.strip()}", source, panic
    if panic is not None and (code == 0 or panic not in err):
        return seed, f"expected panic {panic!r}, got exit code {code}: {err.strip()}", source, panic
    return None, None, None, panic


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    first = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    seeds = range(first * 100000, first * 100000 + count)
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(one, seeds))
    bad = [r for r in results if r[0] is not None]
    kinds = {}
    for r in results:
        kinds[r[3] or "completed normally"] = kinds.get(r[3] or "completed normally", 0) + 1
    print(f"Seed {first}: {count} programs, {len(bad)} mismatches")
    for kind, number in sorted(kinds.items(), key=lambda x: -x[1]):
        print(f"  {number:4}  {kind}")
    for seed, why, source, _ in bad[:3]:
        print(f"--- Program {seed}: {why}\n{source}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
