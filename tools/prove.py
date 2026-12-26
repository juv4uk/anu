#!/usr/bin/env python3
"""Translate a core program into a crate that Rattle can verify.

    prove.py            generate crates for all tests/verification/*/core.anu

Contradictory requirements describe an empty input domain. For each function
with requirements, the tool searches for a witness: parameter values that
satisfy every requirement. If no witness exists, it writes no_witness, and CI
does not claim that the function was proved.

Translation rules:
  * Every function becomes #[total] (it cannot panic and must terminate).
  * Leading assert! statements become requires clauses.
  * Consecutive assert! statements before the only final `return name;` become
    ensures clauses. They are proved here and used by callers.
  * fn main is not proved because it performs output. The result applies only
    to functions; calls from main are not checked, but runtime assert! calls
    still guard the functions.
  * For a counting loop `while i < LIMIT { ...; i += 1; }`, generate the
    measure LIMIT - i and an invariant: the first assert! in the loop body,
    or i <= LIMIT when there is no such assertion.
    There is one invariant because the Prelude does not provide a usable
    `i` symbol here. Rattle verifies the generated invariant too.
"""
import ast
import glob
import itertools
import operator
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from core import for_rattle  # noqa: E402
from core_check import Parser, assemble, lex  # noqa: E402

LEMMAS = "mod proofs {𝓁} where\npub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic\n"
CLOSE = {"(": ")", "[": "]", "{": "}"}


def matching(tokens, i):
    """Return the index of the closing bracket for tokens[i]."""
    depth, opening = 0, tokens[i][0]
    while True:
        depth += {opening: 1, CLOSE[opening]: -1}.get(tokens[i][0], 0)
        if not depth:
            return i
        i += 1


def clauses(condition, unsigned):
    """Translate a Rust condition into contract conditions. The contract language has no !=, <=, >=, >, or ==; && becomes two conditions."""
    for part in (p.strip() for p in condition.split("&&")):
        compare = re.fullmatch(r"([^<>=!|]+?)\s*(==|<=|>=|!=|<|>)\s*([^<>=!|]+)", part)
        if not compare:
            yield part  # Rattle rejects unsupported expressions and explains why.
            continue
        left, sign, right = compare.groups()
        if sign == "!=" and right == "0" and left in unsigned:
            yield f"0 < {left}"
        elif sign == "!=":
            yield part
        elif sign == "==":
            yield f"{left} ≡ {right}"
        elif sign == "<=":
            yield f"{left} ≤ {right}"
        elif sign == ">=":
            yield f"{right} ≤ {left}"
        elif sign == ">":
            yield f"{right} < {left}"
        else:
            yield part


def contract(clause, borrowed, constants):
    """Translate a loop-body condition into a contract condition."""
    for name in borrowed:
        clause = re.sub(rf"(?<![\w.]){name}\.", f"{name}.old.", clause)
    for name in constants:
        clause = re.sub(rf"(?<![\w.]){name}\b", f"types.{name}", clause)
    return clause


def condition_of(source, tokens, i):
    """Return the condition of the assert! starting at tokens[i] and the first token after it."""
    close = matching(tokens, i + 2)
    return source[tokens[i + 2][1] + 1:tokens[close][1]].strip(), close + 2  # Closing parenthesis and semicolon.


def promises(source, tokens, start, end, unsigned):
    """Return the ensures clauses: consecutive assert! statements before the only final `return name;` in tokens[start:end]."""
    words = [t[0] for t in tokens[start:end]]
    if words.count("return") != 1 or words[-3:-2] != ["return"] or "result" in words:
        return []
    name, at = words[-2], end - 3
    if not re.fullmatch(r"[A-Za-z_]\w*", name):
        return []
    ends = {}  # Map each assert! end to its condition and start position.
    for i in range(start, end - 3):
        if [t[0] for t in tokens[i:i + 3]] == ["assert", "!", "("]:
            condition, after = condition_of(source, tokens, i)
            ends[after] = (i, condition)
    found = []
    while at in ends:
        at, condition = ends[at]
        found = list(clauses(re.sub(rf"\b{name}\b", "result", condition), unsigned)) + found
    return found


def invariant_of(source, tokens, start, end):
    """Return (counter, invariant, measure) for the only counting loop in the body, or None."""
    loops = [i for i in range(start, end) if tokens[i][0] == "while"]
    if len(loops) != 1:
        return None
    i = loops[0]
    counter, sign, bound, brace = (tokens[i + k][0] for k in (1, 2, 3, 4))
    if sign != "<" or brace != "{":
        return None
    close = matching(tokens, i + 4)
    step = [t[0] for t in tokens[close - 4:close]]
    if step[:2] != [counter, "+="] or not re.fullmatch(r"1(u\w+)?", step[2]):
        return None

    def term(word):
        number = re.fullmatch(r"(\d+)(u\w+|i\w+)?", word)
        return number[1] if number else f"now.{word}" if re.fullmatch(r"[A-Za-z_]\w*", word) else None

    low, high = term(counter), term(bound)
    if not low or not high:
        return None
    invariant, j = f"{low} ≤ {high}", i + 5
    if [t[0] for t in tokens[j:j + 3]] == ["assert", "!", "("]:
        condition, _ = condition_of(source, tokens, j)
        simple = re.fullmatch(r"(\w+)\s*(<=|<)\s*(\w+)", condition)
        if simple and term(simple[1]) and term(simple[3]):
            invariant = f"{term(simple[1])} {'≤' if simple[2] == '<=' else '<'} {term(simple[3])}"
    return counter, invariant, f"{high} - {low}"


def invariants(name, found):
    """Return the proofs/Invariants.antt file for crate name: {function: (counter, invariant, measure)}."""
    text = ("from RattleGenerated.Prelude use ThisTarget\n"
            "mod invariants ⦃this_target : ThisTarget⦄ where\n\n"
            f"from Rattle.{name}.crate.given use " + ", ".join(f"{f}-given" for f in found) + "\n"
            "from RattleGenerated.Prelude use ℕ, ◌≤◌, ◌<◌, ◌-◌\n")
    for function, (counter, invariant, measure) in found.items():
        text += (f"\nabbrev pub {function} {{𝓁}} : {function}-given {{𝓁, _}}\n{function} = record {{\n"
                 f"  loop-{counter} = λ now. {invariant};\n"
                 f"  loop-{counter}-measure = λ now. {measure};\n}}\n")
    return text


OPERATORS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul,
             ast.Lt: operator.lt, ast.LtE: operator.le, ast.Gt: operator.gt, ast.GtE: operator.ge,
             ast.Eq: operator.eq, ast.NotEq: operator.ne}


def witness(conditions, types, constants=None):
    """Find parameter values that satisfy all conditions, or return None when no witness is found.

    types maps parameter names to types. Returning None is safe: the proof is
    not accepted. Supported expressions are numbers, parameters, constants,
    comparisons, +, -, *, &&, and ||. Other expressions are not supported.
    """
    constants = constants or {}
    trees, names, numbers = [], set(), {0, 1, 2, 3}
    for condition in conditions:
        text = re.sub(r"\b(\d+)(?:[ui](?:8|16|32|64|size))\b", r"\1", condition)
        if re.search(r"!(?!=)|[^\w\s()<>=!&|+*-]", text):
            return None
        try:
            tree = ast.parse(" ".join(text.replace("&&", " and ").replace("||", " or ").split()), mode="eval").body
        except SyntaxError:
            return None
        for node in ast.walk(tree):
            if isinstance(node, ast.Name) and node.id not in constants:
                names.add(node.id)
            if isinstance(node, ast.Constant):
                numbers.add(node.value)
        trees.append(tree)
    numbers |= set(constants.values())
    ranges = {}
    for name in names:
        kind = re.fullmatch(r"([ui])(8|16|32|64|size)|bool", types.get(name, ""))
        if not kind:
            return None
        if types[name] == "bool":
            ranges[name] = (False, True)
            continue
        width = 64 if kind[2] == "size" else int(kind[2])
        ranges[name] = (0, 2 ** width - 1) if kind[1] == "u" else (-2 ** (width - 1), 2 ** (width - 1) - 1)
    # Intermediate results must fit the narrowest type; otherwise this is overflow, not a valid witness.
    low = max((r[0] for r in ranges.values() if r[1] is not True), default=-2 ** 63)
    high = min((r[1] for r in ranges.values() if r[1] is not True), default=2 ** 64 - 1)

    def value(node, env):
        if isinstance(node, ast.Constant):
            return node.value
        if isinstance(node, ast.Name):
            return env[node.id] if node.id in env else constants[node.id]
        if isinstance(node, ast.BoolOp):
            combine = all if isinstance(node.op, ast.And) else any
            return combine(value(v, env) for v in node.values)
        if isinstance(node, ast.BinOp):
            result = OPERATORS[type(node.op)](value(node.left, env), value(node.right, env))
            if not low <= result <= high:
                raise OverflowError
            return result
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -value(node.operand, env)
        if isinstance(node, ast.Compare) and len(node.ops) == 1:
            return OPERATORS[type(node.ops[0])](value(node.left, env), value(node.comparators[0], env))
        raise KeyError(node)

    order = sorted(names)
    candidates = []
    for name in order:
        least, most = ranges[name]
        if most is True:
            candidates.append([False, True])
            continue
        near = {n + d for n in numbers for d in (-1, 0, 1)} | {least, least + 1, most - 1, most}
        candidates.append(sorted((v for v in near if least <= v <= most), key=abs))
    for values in itertools.islice(itertools.product(*candidates), 200000):
        env = dict(zip(order, values))
        try:
            if all(value(tree, env) is True for tree in trees):
                return env
        except OverflowError:
            continue
        except KeyError:
            return None
    return None


def parameters(source, signature, conditions):
    """Return parameter types and conditions with struct field v.a mapped to variable v__a."""
    structs = {name: dict(re.findall(r"(\w+)\s*:\s*(\w+)", body))
               for name, body in re.findall(r"\bstruct\s+(\w+)\s*\{([^}]*)\}", source)}
    types = {}
    for name, kind in re.findall(r"(\w+)\s*:\s*(?:&\s*(?:mut\s+)?)?(\w+)", signature):
        types[name] = kind
        for field, inner in structs.get(kind, {}).items():
            types[f"{name}__{field}"] = inner
            conditions = [re.sub(rf"\b{name}\.{field}\b", f"{name}__{field}", c) for c in conditions]
    return types, conditions


def translate(source, found=None, unwitnessed=None, proved=None):
    Parser(source).program()  # Translate only syntax supported by the core.
    source = for_rattle(source)  # Apply this first; later stages may introduce symbols unknown to the core.
    starts = [0] + [m.end() for m in re.finditer("\n", source)]
    tokens = [(text, starts[line - 1] + column - 1) for _, text, line, column in lex(source)[:-1]]
    edits = []  # (start, end, replacement)
    constants = {n: int(v) for n, v in re.findall(r"\bconst (\w+)\s*:\s*\w+\s*=\s*(\d+)", source)}
    for i, (text, at) in enumerate(tokens):
        if text != "fn" or tokens[i + 1][0] == "(":
            continue
        first = i - 1 if i and tokens[i - 1][0] == "pub" else i
        body = matching(tokens, i + 2)  # Parameter list parentheses.
        while tokens[body][0] != "{":
            body = matching(tokens, body) + 1 if tokens[body][0] == "[" else body + 1
        end = matching(tokens, body)
        if tokens[i + 1][0] == "main":
            edits.append((tokens[first][1], tokens[end][1] + 1, ""))
            continue
        unsigned = {tokens[k][0] for k in range(i + 3, body - 2)
                    if tokens[k + 1][0] == ":" and re.fullmatch(r"u(8|16|32|64|size)", tokens[k + 2][0])}
        requires, j, conditions = "", body + 1, []
        # In a contract, an &mut parameter has its pre-call value (q.old); constants are in types.
        signature = source[tokens[i + 2][1]:tokens[body][1]]
        borrowed = re.findall(r"(\w+)\s*:\s*&\s*mut\b", signature)
        while [t[0] for t in tokens[j:j + 3]] == ["assert", "!", "("]:
            condition, j = condition_of(source, tokens, j)
            conditions.append(condition)
            requires += "".join(f"    requires {{ {contract(clause, borrowed, constants)} }}\n"
                                for clause in clauses(condition, unsigned))
        if tokens[body - 2][0] == "->" and re.fullmatch(r"u(8|16|32|64|size)", tokens[body - 1][0]):
            unsigned |= {"result"}
        requires += "".join(f"    ensures {{ {clause} }}\n" for clause in promises(source, tokens, j, end, unsigned))
        if proved is not None:  # This is what the prover receives; the translator itself is trusted.
            said = "; ".join(f"{kind} {what}" for kind, what in re.findall(r"(requires|ensures) \{ (.*) \}", requires))
            proved.append(f"{tokens[i + 1][0]}: {said or 'лише без паніки й завершується'}")
        if conditions and unwitnessed is not None:
            types, plain = parameters(source, source[tokens[i + 2][1]:tokens[body][1]], conditions)
            if witness(plain, types, constants) is None:
                unwitnessed.append(tokens[i + 1][0])
        loop = invariant_of(source, tokens, body, end)
        if loop and found is not None:
            found[tokens[i + 1][0]] = loop
        edits.append((tokens[first][1], tokens[first][1], "#[total]\n"))
        if requires:
            edits.append((tokens[body][1], tokens[body][1], "\n" + requires))
    for start, end, new in sorted(edits, reverse=True):
        source = source[:start] + new + source[end:]
    return source


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as target:
        target.write(text)


def main():
    sys.stdout.reconfigure(encoding="utf-8")  # Contracts contain ≤, which cp1251 cannot encode.
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "verification", "*", "core.anu"))):
        folder = os.path.dirname(path)
        name = os.path.basename(folder)
        found, unwitnessed, proved = {}, [], []
        write(os.path.join(folder, "src", "lib.rt"), translate(assemble(path)[0], found, unwitnessed, proved))
        # The result applies only to these functions; fn main is not included in the crate.
        write(os.path.join(folder, "procedures"), "<br>".join(p.replace("|", "\\|") for p in proved) + "\n")
        mark = os.path.join(folder, "no_witness")
        if unwitnessed:
            write(mark, "".join(f"{f}\n" for f in unwitnessed))
            print(f"НЕ ПЕРЕВІРЕНО {name}: нема значень, на яких вимоги істинні: {', '.join(unwitnessed)}")
        elif os.path.exists(mark):
            os.remove(mark)
        written = os.path.join(folder, "proofs", "Invariants.antt")
        if found:
            write(written, invariants(name, found))
        elif os.path.exists(written):
            os.remove(written)
        write(os.path.join(folder, "BUILD.bazel"),
              f'load("//bazel:rules.bzl", "rattle_library")\n\nrattle_library(\n    name = "{name}",\n)\n')
        write(os.path.join(folder, "proofs", "Lib.antt"), LEMMAS)
        print(f"перекладено {name} (main не доводиться)" + "".join(f"\n    {p}" for p in proved))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    main()
