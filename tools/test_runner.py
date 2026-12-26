#!/usr/bin/env python3
"""Tests for the small language core.

    run_tests.py --check-only      run the checker only (no compiler): examples, expected refusals, and language help
    run_tests.py          do the same and run programs: semantic assertions, examples, and checker comparison
                          CORE_COMPILER selects the compiler (rustc by default, or Rattle).

Expected results are stored in source comments:
`// output:`, `// panic:`, `// does not compile:`, `// input:`, and `// refusal:`.
"""
import glob
import os
import re
import subprocess
import shutil
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
failed = []
sys.path.insert(0, HERE)
import compiler_fuzz  # noqa: E402
import core  # noqa: E402
import prove  # noqa: E402
import counterexample as counterexample_module  # noqa: E402
from core_check import HINTS, Outside, Parser, advise, assemble, t  # noqa: E402

# Some expected program output is Ukrainian test data; dedicated subprocess checks verify the English default.
os.environ["CORE_LANG"] = "uk"


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def read(path):
    with open(path, encoding="utf-8") as source:
        return source.read()


def marks(text, key):
    return re.findall(rf"^// {key}: (.*)$", text, re.M)


def run(args, stdin=""):
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    env["PYTHONIOENCODING"] = "utf-8"
    return subprocess.run(args, input=stdin.encode(), capture_output=True, timeout=1800, env=env)


def run_in_locale(args, locale, stdin=""):
    """Run a subprocess with the requested diagnostic locale, or with the English default."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    env["PYTHONIOENCODING"] = "utf-8"
    if locale is None:
        env.pop("CORE_LANG", None)
    else:
        env["CORE_LANG"] = locale
    return subprocess.run(args, input=stdin.encode(), capture_output=True, timeout=1800, env=env)


_LABEL_REPLACEMENTS = [["compiler_fuzz: межа bool та імена індексів","compiler_fuzz: bool boundary and index names"],["свідок для полів запису","Witness for struct fields"],["вирок показує доведений контракт","Verdict shows the proven contract"],["контрприклад одним рядком","Counterexample uses one line"],["звіти українською й англійською збігаються","English and Ukrainian reports match"],["відмови на звички з Rust кажуть, що писати","Rust-style rejections explain what to write"],["проба на кожну підказку","Probe for every hint"],["перевірник, зібраний поколінням 1, збігається з еталоном","Stage 1 checker matches the reference"],["процедура без return зупиняється, а не повертає сміття","Function without return stops instead of returning invalid data"],["машинний код поводиться як зібране rustc чи Rattle","Native output matches rustc or Rattle"],["генератор охоплює нові конструкції","Generator covers the new constructs"],["компілятор ядром підтримує переміщення масиву без Copy","Core compiler supports moving arrays without Copy"],["компілятор ядром відмовляє, а не збирає інакше","Core compiler rejects instead of miscompiling"],["compiler покоління 1 узгоджується з rustc на випадкових програмах","Stage 1 compiler agrees with rustc on random programs"],["compiler покоління 1 збирає tests/core/09-checker.anu","Stage 1 compiler builds tests/core/09-checker.anu"],["compiler покоління 1 збирає й запускає програму","Stage 1 compiler builds and runs a program"],["compiler покоління 1","Stage 1 compiler"],["compiler.anu збирає себе","compiler.anu builds itself"],["anu build пише програму власним компілятором","anu build compiles a program with its own compiler"],["ану build","anu build"],["задокументований результат","documented result"],["друкує","prints"],["збирає core/04-structs.anu","builds core/04-structs.anu"],["збирає core/07-fn-parameter.ану","builds core/07-fn-parameter.anu"],["збирає програму","builds a program"],["завеликий ввід зупиняє програму","Oversized input traps the program"],["завеликий ввід","oversized input"],["завелике значення зупиняє","oversized value traps"],["вихід за межі зупиняє","out-of-range value traps"],["усі 120 вузьких ширин","All 120 narrow integer widths"],["щільний масив","Packed array"],["дії ","Operations: "],["результатів","results"],["зупинка показує причину й рядок","Runtime panic reports its cause and source line"],["зупиняє","traps"],["приймає й не запускає","accepts without running"],["відмова компілятора","compiler rejection"],["поза ядром","outside core"],["стовпець у першому рядку","column in the first line"],["нема файла","missing file"],["не UTF-8","invalid UTF-8"],["позначка BOM","BOM marker"],["порожній файл","empty file"],["рядок-значення","string value"],["';' перед '}'","missing ';' before '}'"],["';' після return","missing ';' after return"],["';' між рядками","missing ';' between statements"],["значення ім'ям","bare identifier as a value"],["значення дією","expression used as a value"],["значення без return, ім'я","value without return (identifier)"],["значення без return","value without return"],["вкладений коментар","nested comment"],["рядок з переносом","string with line continuation"],["use у блоці","use inside a block"],["звичка: шістнадцяткове","Rust pattern: hexadecimal literal"],["звичка: кортеж","Rust pattern: tuple"],["звичка: дріб","Rust pattern: fraction"],["звичка: зсув ліворуч","Rust pattern: left shift"],["звичка: зсув праворуч","Rust pattern: right shift"],["звичка: побітове і","Rust pattern: bitwise AND"],["звичка: let без значення","Rust pattern: uninitialized let"],["звичка: зріз","Rust pattern: slice"],["звичка: if як значення","Rust pattern: if expression"],["звичка: println! без рядка","Rust pattern: println! without a string"],["звичка: поле без значення, одне","Rust pattern: shorthand struct field (single field)"],["звичка: поле без значення","Rust pattern: shorthand struct field"],["звичка: const у процедурі","Rust pattern: const inside a function"],["звичка: вкладений блок","Rust pattern: nested block"],["звичка: узагальнення","Rust pattern: generic function"],["оголошення в процедурі","declaration inside a function"],["else без if","else without if"],["assert без !","assert without !"],["println без !","println without !"],["інструкція на верхньому рівні","statement at the top level"],["літерал запису в умові","struct literal in a condition"],["параметр mut","mutable parameter"],["! перед числом","! before a number"],["/// не на місці","misplaced /// comment"],["';'","';'"],["рядок ","Line "],["стовпець ","Column "],["значення ","Value: "],["свідок ","Witness: "],["форма ","Form: "],["відмова ","Refusal: "],["english ","English: "],["порада ","Hint: "],["підказка ","Hint: "],["повідомлення ","Diagnostic: "],["компілятор ядром ","Core compiler: "],["перевірник ядром","Core checker"],["компілятор ядром","Core compiler"],["завеликий","oversized"],["чекали","expected"],["маємо","got"],["нема свідка","no witness"],["нема свідка для","no witness for"],["нема проб","missing probes"],["нема Linux","Linux is unavailable"],["не компілюється","does not compile"],["еталон","reference"],["ядро","core"],["вивід","output"],["помилка","error"],["код ","exit code "],["прийнято","accepted"],["зерна","seeds"],["зерно","seed"],["перевірено","checked"],["покоління","stage"],["згенерований","generated"],["друге покоління відрізняється від першого","second generation differs from the first"],["перше покоління не є ELF","first generation is not an ELF executable"],["згенерований compiler.ану не зібрав власний файл","generated compiler did not rebuild its own source"],["пропущено самозбірку","Skipped self-hosting"],["пропущено запуск","Skipped execution"],["пропущено випадкові програми","Skipped random compiler programs"],["компілятор: ","Compiler: "],["невдач: ","Failures: "],["паніки","panics"],["а не","instead of"],["--describe містить звіт, граматику й","--describe includes the report, grammar, and"],["examples","examples"],["english поради","English hints"],["збігається з","matches the"],["збігаються","match"],["метод","method"],["без use","call without use"],["пропущене поле запису","missing struct field"],["повторене поле запису","duplicate struct field"],["запис як число в полі","struct value used as a number field"],["інший запис у return","wrong struct type in return"],["запис аргументом значенням","struct passed by value"],["assert від числа","assert with an integer"],["закрита процедура модуля","private module function"],["закрите поле","private struct field"],["верхній рівень із модуля","root-level item referenced from a module"],["use того, чого нема","import of a missing item"],["чужий модуль перед імʼям","item referenced through the wrong module"],["use іншого модуля з модуля","import from another module"],["та сама стала двічі","duplicate constant"],["число замість &mut","integer instead of an &mut reference"],["& замість &mut","shared reference instead of &mut"],["інший тип за &mut","wrong type behind &mut"],["посилання замість числа","reference instead of an integer"],["u32 замість u8","u32 instead of u8"],["літерал замість bool","integer literal instead of bool"],["масив без &","array without a reference"],["масив іншої довжини під час переміщення","moved array with the wrong length"],["масив іншої довжини","array with the wrong length"],["інший запис","wrong struct type"],["малий буфер читання","undersized input buffer"],["посилання як число","reference used as an integer"],["запис у посилання без *","assignment through a reference without dereferencing"],["* не на посиланні","dereference of a non-reference"],["u64::from від посилання","u64::from applied to a reference"],["return посилання","return a reference"],["порівняння посилань","reference comparison"],["список не тієї довжини","array with the wrong length"],["список різних типів","array with mixed element types"],["повтор не тієї довжини","repeated array with the wrong length"],["присвоєння без mut","assignment to an immutable variable"],["+= без mut","compound assignment to an immutable variable"],["елемент масиву без mut","array element assignment without mut"],["поле запису без mut","struct field assignment without mut"],["запис через &","mutation through a shared reference"],["&mut від змінної без mut","mutable borrow of an immutable variable"],["&mut від параметра-посилання","mutable reborrow of a reference parameter"],["присвоєння сталій","assignment to a constant"],["! на числі","! applied to an integer"],["shum","arithmetic hint"],["panika","panic location"],["compiler покоління 1 збирає core/09-checker.anu","Stage 1 compiler builds core/09-checker.anu"],["прикладів","examples"],["compiler покоління 1 узгоджується з rustc на ","Stage 1 compiler agrees with rustc on "],["випадкових програмах","random programs"],["compiler.anu написаний у межах ядра","compiler.anu is written within the core"],["anu build збирає core/07-fn-parameter.anu","anu build compiles core/07-fn-parameter.anu"],["compiler.anu і еталон однаково на ","compiler.anu and the reference compiler agree on "],["перевірник ядром збігається з еталоном","Core checker matches the reference checker"],["посилання в змінній","reference stored in a variable"],["друк посилання","print a reference"],["порівняння масивів","array comparison"],["порівняння текстів","string comparison"],["запис крізь &","write through a shared reference"],["& у &mut","shared reference passed to &mut"],["u32 у u8","u32 converted to u8"],["літерал не вміщується","literal is out of range"],["bool у дії","bool used in an arithmetic operation"],["if від числа","integer used as an if condition"],["індекс u32","u32 array index"],["інший тип у присвоєнні","type mismatch in assignment"],["return не того типу","return type mismatch"],["мало аргументів","too few arguments"],["дві процедури з іменем","duplicate function name"],["мінус на беззнаковому","negative value for an unsigned integer"],["вужче перетворення","narrowing conversion"],["знакове в беззнакове","signed to unsigned conversion"],["літерал понад i8","literal exceeds i8"],["запис значенням без derive","struct passed by value without derive"],["посилання замість запису","reference instead of struct"],["друк запису","print a struct"],["тип числа нізвідки взяти","integer type cannot be inferred"],["число не влазить у виведений тип","integer does not fit the inferred type"],["виведений тип не сходиться","inferred type mismatch"],["копія запису без derive","copy struct without derive"],["чуже поле запису","access to a private struct field"],["покажчик на функцію хибного типу","function pointer with the wrong type"],["число замість покажчика на функцію","integer instead of a function pointer"],["закрита процедура значенням","private function used as a value"],["виклик числа як функції","call to an integer as a function"]] 
_CYRILLIC = re.compile(r"[\u0400-\u04FF]")
_WORD = re.compile(r"[a-z0-9]+")
_TRANSLITERATED = {
    "audyt", "bekend", "biblioteka", "chytach", "chytaty", "chysla", "chyslo",
    "dilyty", "dovidnyk", "dokaz", "dodavannia", "hramatyka", "ispyt",
    "kontrpryklad", "konveier", "korin", "mezhi", "mnozhennia", "opys",
    "perebir", "perevirka", "perevirnyk", "pomylkamy", "porivniannia",
    "pryklad", "pryntsyp", "proba", "prohrama", "pysaty", "rezultaty",
    "samozbirannia", "slabkyi", "slovnyk", "suddia", "svidok", "uchytel",
    "uchen", "vymir", "vypravleni", "zavdannia", "znannia", "zvirka", "zvit",
}


def _localized_tokens(value):
    return sorted(set(_WORD.findall(str(value).lower())) & _TRANSLITERATED)


def _has_non_english(value):
    text = str(value)
    return bool(_CYRILLIC.search(text) or _localized_tokens(text))



def _english_text(value):
    text = str(value)
    for source, target in sorted(_LABEL_REPLACEMENTS, key=lambda pair: len(pair[0]), reverse=True):
        text = text.replace(source, target)
    return text


_reported = 0


def _english_label(value):
    translated = _english_text(value)
    if _has_non_english(translated):
        return f"Check {_reported:04d}"
    return translated


def _english_detail(value):
    translated = _english_text(value)
    if _has_non_english(translated):
        escaped = translated.encode("unicode_escape").decode("ascii")
        for token in _localized_tokens(translated):
            escaped = re.sub(rf"(?i)\b{re.escape(token)}\b", "[localized token]", escaped)
        return "Unexpected output (localized text escaped): " + escaped
    return translated


def report(name, problem):
    global _reported
    _reported += 1
    label = _english_label(name)
    if problem:
        failed.append(label)
        print(f"FAIL {label}: {_english_detail(problem)}")
    else:
        print(f"PASS {label}")


def check(path):
    return run([sys.executable, os.path.join(HERE, "core_check.py"), path])


def witnesses():
    """Find a witness for requirements so contradictory requirements cannot count as a proof (ADR-008)."""
    u = {"x": "u32", "y": "u32", "a": "[u32;4]"}
    cases = [(["x < 1", "1 < x"], None), (["x < 1"], {"x": 0}), (["x > 98 && x < 100"], {"x": 99}),
             (["x < y", "y < 2"], {"x": 0, "y": 1}), (["x + 10 < 5"], None), (["x > 4294967295"], None),
             (["x != 0"], {"x": 1}), (["a[0] < 1"], None), (["x == 12345"], {"x": 12345})]
    for conditions, expected in cases:
        got = prove.witness(conditions, u)
        report("свідок " + " ; ".join(conditions), "" if got == expected else f"чекали {expected}, маємо {got}")
    types, plain = prove.parameters("struct V { a: u32, b: u32 }", "(v: &mut V)", ["v.a <= v.b"])
    report("свідок для полів запису", "" if prove.witness(plain, types) else "нема свідка для v.a <= v.b")
    said = []
    prove.translate("fn f(b: u32) -> u32 {\n    assert!(b != 0);\n    return 10u32 / b;\n}\n"
                    "fn g() {\n}\nfn main() {\n}\n", proved=said)
    report("вирок показує доведений контракт",
           "" if said == ["f: requires 0 < b", "g: does not panic and terminates"] else repr(said))


def counterexample():
    """A counterexample from the Rattle log must be parsed as one line (ADR-008)."""
    log = "\n".join([
        "error: `dilyty` has goals that its tactic doesn't prove",
        " --> nema/lib.rt:4:1",
        "    goal nonzero_div-result, line 5 : 0 < args.b",
        "      -- fails, at `known.args.b` = `0`, `Prim.div known.args.x 2` = `7`",
        "      -- at `known.args.a` = `3`",
        "    if a goal is false, fix the code",
        "      -- `known.args.z` = `9`",
    ])
    expected = ["dilyty, lib.rt:5 (nonzero_div-result): хибно, коли b = 0, a = 3"]
    got = list(counterexample_module.lines(log))
    report("контрприклад одним рядком", "" if got == expected else f"маємо {got}")


def compiler_fuzz_generator():
    """A fixed fuzz seed must not generate an inferred bool initializer or the obsolete i1 name."""
    generated = "\n".join(compiler_fuzz.Program(seed).text() for seed in range(2026, 2086))
    untyped_bool = re.findall(r"(?m)^\s*let mut v\d+ = ", generated)
    typed_bool = re.findall(r"(?m)^\s*let mut v\d+: bool = ", generated)
    old_indices = re.findall(r"(?m)^\s*let mut i\d+ = 0usize;$", generated)
    new_indices = re.findall(r"(?m)^\s*let mut idx\d+ = 0usize;$", generated)

    problems = []
    if untyped_bool:
        problems.append(f"неявні bool-ініціалізатори: {untyped_bool[:3]}")
    if old_indices:
        problems.append(f"старі імена індексів iN: {old_indices[:3]}")
    if not typed_bool:
        problems.append("у фіксованому діапазоні немає bool-свідка")
    if not new_indices:
        problems.append("у фіксованому діапазоні немає індексу idxN")
    report("compiler_fuzz: межа bool та імена індексів (зерна 2026–2085)", "; ".join(problems))


def check_form():
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "*.anu")) + glob.glob(os.path.join(ROOT, "tests", "semantics", "*.anu"))
                       + glob.glob(os.path.join(ROOT, "tests", "core", "errors", "*.anu"))):
        result = check(path)
        report("форма " + rel(path), result.stderr.decode().strip() if result.returncode else "")
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "forbidden", "*.anu"))):
        result, why = check(path), marks(read(path), "refusal")
        said = result.stderr.decode().strip()
        problem = "" if result.returncode == 1 and why and why[0] in said else f"чекали відмову «{why}», а маємо: {said!r}"
        report("відмова " + rel(path), problem)
    described = run([sys.executable, os.path.join(HERE, "core_check.py"), "--describe"]).stdout.decode().replace("\r\n", "\n")
    grammar = read(os.path.join(ROOT, "language", "grammar.ebnf")).rstrip()
    grammar = re.sub(r"\A\(\*.*?\*\)\s*", "", grammar, flags=re.S).strip()
    # Use the same examples as the language description: 01-08 and all 1x files, plus newer examples.
    examples = glob.glob(os.path.join(ROOT, "tests", "core", "0[1-8]-*.anu")) + glob.glob(os.path.join(ROOT, "tests", "core", "1*.anu"))
    report_titles = [
        read(os.path.join(ROOT, "docs", "reference", name)).splitlines()[0]
        for name in ("language.md", "language.uk.md")
    ]
    grammar_ok = grammar in described
    heading_count = described.count("\n### ")
    title_ok = any(title in described for title in report_titles)
    ok = grammar_ok and heading_count == len(examples) and title_ok
    detail = "" if ok else f"grammar={grammar_ok}; examples={heading_count}/{len(examples)}; report_title={title_ok}"
    report(f"--describe містить звіт, граматику й {len(examples)} прикладів", detail)
    compiler_fuzz_generator()


def command():
    """The anu check command must not run the program; a rejection must show the source line and caret."""
    anu = os.path.join(ROOT, "anu.py")
    with tempfile.TemporaryDirectory() as folder:
        help_result = run_in_locale([sys.executable, anu, "help"], None)
        help_text = (help_result.stdout + help_result.stderr).decode("utf-8", "replace")
        help_ok = help_result.returncode == 0 and "## Grammar" in help_text and "## Граматика" not in help_text
        report("default help language is English", "" if help_ok else help_text[:300])

        locale_path = os.path.join(folder, "locale.anu")
        with open(locale_path, "w", encoding="utf-8", newline="\n") as target:
            target.write("fn main() {\n    for index in 0..3 { }\n}\n")
        english_result = run_in_locale([sys.executable, anu, "check", locale_path], None)
        english_text = (english_result.stdout + english_result.stderr).decode("utf-8", "replace")
        english_ok = english_result.returncode == 1 and "outside core" in english_text and "поза ядром" not in english_text
        report("default diagnostic language is English", "" if english_ok else english_text[:300])

        ukrainian_result = run_in_locale([sys.executable, anu, "check", locale_path], "uk")
        ukrainian_text = (ukrainian_result.stdout + ukrainian_result.stderr).decode("utf-8", "replace")
        ukrainian_ok = ukrainian_result.returncode == 1 and "поза ядром" in ukrainian_text
        report("Ukrainian diagnostics require an explicit locale", "" if ukrainian_ok else ukrainian_text[:300])

        for name, program, code, part in (
                ("check приймає й не запускає", 'fn main() {\n    println!("run");\n}\n', 0, "ok"),
                ("check: поза ядром", "fn main() {\n    for i in 0..3 { }\n}\n", 1, "\n        for i in 0..3 { }\n        ^"),
                ("check: відмова компілятора", "fn main() {\n    let x: u32 = true;\n}\n", 2,
                 "компілятор, p.anu, рядок 2: стовпець 18: mismatched types: expected `u32`, found `bool`\n"
                 "        let x: u32 = true;\n" + " " * 21 + "^"),
                ("check: стовпець у першому рядку", "fn main() { let x: u32 = true; }\n", 2, "рядок 1: стовпець 26:")):
            path = os.path.join(folder, "p.anu")
            with open(path, "w", encoding="utf-8", newline="\n") as target:
                target.write(program)
            done = run([sys.executable, anu, "check", path])
            said = (done.stdout + done.stderr).decode("utf-8", "replace").replace("\r\n", "\n")
            if code == 2 and core.COMPILER != "rustc":
                part = "u32"  # Rattle formats errors differently; the compact format is available only with rustc.
            good = done.returncode == code and part in said and "run\n" not in said
            report("anu " + name, "" if good else f"код {done.returncode}: {said[:300]!r}")
        with open(path, "w", encoding="utf-8", newline="\n") as target:
            target.write("fn main() {\n    let x = 1u32;\n    assert!(x > 1);\n}\n")
        done = run([sys.executable, anu, path])
        said = done.stderr.decode("utf-8", "replace").replace("\r\n", "\n")
        good = (done.returncode != 0 and said.startswith("panicked at p.anu, ") and said.endswith("\n    assert!(x > 1);\n")
                and "thread" not in said)
        if core.COMPILER != "rustc":  # Rattle stops on assert! without a message or source location.
            good = done.returncode != 0 and said == "panicked: assertion failed\n"
        report("anu зупинка показує причину й рядок", "" if good else repr(said[:300]))
        # Errors before compilation must be one line, with no Python traceback.
        for name, content, code, part in (
                ("нема файла", None, 1, "нема такого файла"),
                ("не UTF-8", b"fn main() { } // \xef\xf0\n", 1, "не в UTF-8"),
                ("позначка BOM", b"\xef\xbb\xbffn main() { }\n", 0, "ok"),
                ("порожній файл", b"", 1, "поза ядром")):
            bad = os.path.join(folder, "bad.anu")
            if os.path.exists(bad):
                os.remove(bad)
            if content is not None:
                with open(bad, "wb") as target:
                    target.write(content)
            done = run([sys.executable, anu, "check", bad])
            said = (done.stdout + done.stderr).decode("utf-8", "replace")
            good = done.returncode == code and part in said and "Traceback" not in said and "^" not in said
            report("anu " + name, "" if good else f"код {done.returncode}: {said[-300:]!r}")


def stopped(done):
    """The program stopped at runtime. Compilers use different exit codes for this case."""
    return done.returncode > 2 and b"panicked" in done.stderr


def widths():
    """Every narrow width must compile, and boundary values and out-of-range values must behave correctly."""
    from core_check import narrow
    names = [f"bits_{s}{n}" for s in "ui" for n in range(1, 64) if narrow(f"bits_{s}{n}")]
    body, uses = [], []
    for name in names:
        kind = name[5:]
        uses.append(f"mod {name};\n" + "".join(f"use {name}::{kind}_{w};\n" for w in ("new", "get"))
                    + f"use {name}::{kind.upper()}_MAX;\n")
        body.append(f"    assert!({kind}_get({kind}_new({kind.upper()}_MAX)) == {kind.upper()}_MAX);\n")
    program = "".join(uses) + "fn main() {\n" + "".join(body) + '    println!("ok");\n}\n'
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "w.anu")
        with open(path, "w", encoding="utf-8", newline="\n") as target:
            target.write(program)
        done = run([sys.executable, os.path.join(ROOT, "anu.py"), path])
        good = len(names) == 120 and done.stdout.strip() == b"ok"
        report("усі 120 вузьких ширин", "" if good else f"{len(names)}: {done.stderr.decode('utf-8', 'replace')[:300]}")
        for kind, line in (("u1", "u1_add(u1_new(1u8), u1_new(1u8))"), ("u12", "u12_sub(u12_new(0u16), u12_new(1u16))"),
                           ("i1", "i1_mul(i1_new(-1i8), i1_new(-1i8))"), ("i12", "i12_div(i12_new(-2048i16), i12_new(-1i16))"),
                           ("u63", "u63_mul(u63_new(U63_MAX), u63_new(U63_MAX))")):
            program = f"mod bits_{kind};\n" + "".join(f"use bits_{kind}::{kind}_{w};\n" for w in ("new", "add", "sub", "mul", "div"))
            if "MAX" in line:
                program += f"use bits_{kind}::{kind.upper()}_MAX;\n"
            with open(path, "w", encoding="utf-8", newline="\n") as target:
                target.write(program + f"fn main() {{\n    let x = {line};\n}}\n")
            done = run([sys.executable, os.path.join(ROOT, "anu.py"), path])
            report(f"{kind}: вихід за межі зупиняє", "" if stopped(done) else f"код {done.returncode}: {done.stderr[-300:]!r}")


def arithmetic():
    """Operations on narrow integers within range must match Python integer results."""
    import random
    pick = random.Random(1)
    for name in ("u1", "u7", "u12", "u31", "u63", "i1", "i7", "i12", "i33", "i63"):
        sign, bits = name[0], int(name[1:])
        base = sign + str(next(w for w in (8, 16, 32, 64) if bits < w))
        top = 2 ** (bits - (sign == "i")) - 1
        low = -top - 1 if sign == "i" else 0
        values = sorted({v for v in (low, low + 1, -1, 0, 1, 2, top - 1, top) if low <= v <= top}
                        | {pick.randint(low, top) for _ in range(6)} | {pick.randint(max(low, -9), min(top, 9)) for _ in range(6)})
        body = []
        for a in values:
            for b in values:
                results = {"add": a + b, "sub": a - b, "mul": a * b}
                if b != 0:  # Division truncates toward zero, and the remainder has the sign of the dividend.
                    quotient = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)
                    results["div"] = quotient
                    if low <= quotient <= top:
                        results["rem"] = a - b * quotient
                for word, result in results.items():
                    if low <= result <= top:
                        body.append(f"    assert!({name}_get({name}_{word}({name}_new({a}{base}), {name}_new({b}{base}))) == {result}{base});\n")
        head = f"mod bits_{name};\n" + "".join(f"use bits_{name}::{name}_{w};\n" for w in ("new", "get", "add", "sub", "mul", "div", "rem"))
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "a.anu")
            with open(path, "w", encoding="utf-8", newline="\n") as target:
                target.write(head + "fn main() {\n" + "".join(body) + '    println!("ok");\n}\n')
            done = run([sys.executable, os.path.join(ROOT, "anu.py"), path])
            report(f"дії {name}: {len(body)} результатів", "" if done.stdout.strip() == b"ok" else done.stderr.decode("utf-8", "replace")[-300:])


def dense():
    """A packed array must behave like a normal array: write values in mixed order and check every slot."""
    for bits, count in ((1, 9), (7, 13), (8, 5), (12, 8), (31, 6), (33, 7), (57, 11)):
        kind, base = f"u{bits}x{count}", "u" + str(next(w for w in (8, 16, 32, 64) if bits <= w))
        top = 2 ** bits - 1
        plain, body = [0] * count, []
        for step in range(3 * count):
            at, value = (step * 5 + 1) % count, (step * 0x9E3779B97F4A7C15 + 11) % (top + 1)
            if step % 7 == 0:
                value = top
            plain[at] = value
            body.append(f"    {kind}_set(&mut p, {at}usize, {value}{base});\n")
            body += [f"    assert!({kind}_get(&p, {j}usize) == {v}{base});\n" for j, v in enumerate(plain)]
        head = f"mod packed_{kind};\n" + "".join(f"use packed_{kind}::{kind}_{w};\n" for w in ("new", "get", "set"))
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "d.anu")
            with open(path, "w", encoding="utf-8", newline="\n") as target:
                target.write(head + f"fn main() {{\n    let mut p = {kind}_new();\n" + "".join(body) + '    println!("ok");\n}\n')
            done = run([sys.executable, os.path.join(ROOT, "anu.py"), path])
            report(f"щільний масив {kind}", "" if done.stdout.strip() == b"ok" else done.stderr.decode("utf-8", "replace")[:300])
            if bits not in (8, 16, 32):
                with open(path, "w", encoding="utf-8", newline="\n") as target:
                    target.write(head + f"fn main() {{\n    let mut p = {kind}_new();\n    {kind}_set(&mut p, 0usize, {top + 1}{base});\n}}\n")
                done = run([sys.executable, os.path.join(ROOT, "anu.py"), path])
                report(f"{kind}: завелике значення зупиняє", "" if stopped(done) else f"код {done.returncode}")


def behaviour():
    paths = sorted(glob.glob(os.path.join(ROOT, "tests", "semantics", "*.anu")) + glob.glob(os.path.join(ROOT, "tests", "core", "[01]*.anu")))
    for path in paths:
        name = rel(path)
        if name.endswith("09-checker.anu"):
            continue
        text = read(path)
        stdin = "".join(marks(text, "input"))
        output, panic, refusal = marks(text, "output"), marks(text, "panic"), marks(text, "does not compile")
        if name.endswith("08-reader.anu"):
            stdin = text  # The program reads its own output.
        with tempfile.TemporaryDirectory() as folder:
            binary, message = core.build(assemble(path)[0], folder)
            if refusal:
                good = not binary and any(part in message for part in refusal[0].split(" | "))
                report("значення " + name, "" if good else f"чекали відмову {refusal[0]!r}, а маємо {message.strip()[:200]!r}")
                continue
            if not binary:
                report("значення " + name, "не компілюється: " + message.strip()[:200])
                continue
            code, out, err = core.run(binary, stdin.encode(), timeout=120)
            lines = out.decode("utf-8", "replace").splitlines()
            if output:
                good = code == 0 and lines == output
            elif panic:
                good = code != 0 and "panicked" in err and panic[0] in err
            else:
                good = code == 0 and lines[:1] != [] and lines[0].startswith("brackets are balanced")
            report("значення " + name, "" if good else f"код {code}, вивід {lines[:3]}, {err.strip()[-200:]!r}")
            if name.endswith("08-reader.anu"):
                code, out, err = core.run(binary, bytes(262145), timeout=60)
                report("завеликий ввід зупиняє програму", "" if code != 0 else "прийнято")


def advice():
    """Each common compiler error must produce the same hint for both compilers."""
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "errors", "*.anu"))):
        wanted = marks(read(path), "hint")
        source = assemble(path)[0]
        with tempfile.TemporaryDirectory() as folder:
            binary, message = core.build(source, folder)
        said = advise(message, source)
        good = not binary and wanted and wanted[0] == said
        report("порада " + rel(path), "" if good else f"чекали {wanted}, а маємо {said!r}: {message.strip()[:150]!r}")


# Small programs for suggestions not covered by tests/core/forbidden.
PROBY = {
    "*=": "x *= 2;", "/=": "x /= 2;", "%=": "x %= 2;", "!": "x = vec![1];", "|": "x = |y| y;",
    "'": "x = 'a';", "as": "x = x as u64;", "for": "for i in 0..3 { }", "loop": "loop { }",
    "break": "break;", "continue": "continue;", "match": "match x { }", "enum": "enum E { }",
    "impl": "impl S { }", "trait": "trait T { }", "unsafe": "unsafe { }", "async": "async fn f() { }",
    "static": "static N: u32 = 1;", "type": "type T = u32;", "Drop": "#[derive(Drop)] struct S { }",
    "macro_rules": "macro_rules! m { }", "ensures": "} fn f() ensures x {", "requires": "} fn f() requires x {",
}
# The self-hosted checker speaks English, so ask the reference checker in English too.
FRAZY = ["there are no methods: write a function and call f(x); the length of [T; N] is known from its type - it is N",
         "there are no string values; take bytes from a *b literal and print text with system::write_stdout from a [u8; 262144] buffer",
         "return a value with return", "';' is missing before this",
         "';' is missing at the end of the block",
         "a statement is an assignment or a call",
         # Rust-specific patterns: the self-hosted checker must use the same wording.
         "there are no tuples: declare a struct", "numbers are decimal only",
         "there are no bit operations", "instead of << 3 write * 8", "instead of >> 2 write / 4",
         "there are no slices: pass &[T; N] and the length n",
         "if gives no value: write let mut x = ...; and assign inside if",
         "let always has a value: let mut x = 0u32;",
         "there are no generics: write the function for one type",
         'println! always takes a string: println!("")',
         "write a struct field with its value: S { a: a }",
         "const is allowed only at the top level of the file or in mod",
         "there are no nested blocks: declare variables in the procedure body",
         "declarations go only at the top level of the file, outside functions",
         "else is allowed only after if",
         "statements go inside a function, for example fn main",
         "assert is a macro: write assert!(condition);",
         'println is a macro: write println!("text", ...);',
         "a struct literal cannot be written in a condition: bind it to a variable first",
         "a parameter is immutable: copy it with let mut x = x; or pass &mut T",
         "a /// comment goes before an item and //! only at the top of a file: write // here",
         "! on a number flips bits and there are no bit operations; use ! only on a condition",
         "use is allowed only at the top level of the file, outside functions"]
# A missing ';' and a value without return must each produce the relevant hint.
BRAKUIE = [
    ("рядок-значення", "fn main() {\n    let s = \"abc\";\n}\n", "there are no string values"),
    ("';' перед '}'", "fn main() {\n    let x = 1u32\n}\n", "';' is missing at the end of the block"),
    ("';' після return", "fn f(x: u32) -> u32 {\n    return x\n}\nfn main() { }\n", "';' is missing at the end of the block"),
    ("';' між рядками", "fn main() {\n    let x = 1u32\n    let y = 2u32;\n}\n", "';' is missing before this"),
    ("значення ім'ям", "fn f(x: u32) -> u32 {\n    x\n}\nfn main() { }\n", "return a value with return"),
    ("значення дією", "fn f(x: u32) -> u32 {\n    x + 1\n}\nfn main() { }\n", "return a value with return"),
]

def said_by_reference(text):
    try:
        Parser(text).program()
    except Outside as error:
        return str(error)
    return ""


def english():
    """Without CORE_LANG=uk, diagnostics must contain no Ukrainian characters."""
    os.environ.pop("CORE_LANG", None)
    paths = sorted(glob.glob(os.path.join(ROOT, "tests", "core", "forbidden", "*.anu")))
    for path in paths:
        said = check(path).stderr.decode()
        report("english " + rel(path), "" if said and not re.search("[а-яіїєґА-ЯІЇЄҐ]", said) else repr(said))
    description = run([sys.executable, os.path.join(HERE, "core_check.py"), "--describe"]).stdout.decode("utf-8")
    cyrillic = [line for line in description.splitlines() if re.search("[а-яіїєґА-ЯІЇЄҐ]", line)]
    report("english --describe", "" if "## 8. Input and output" in description and not cyrillic else repr(cyrillic[:5]))
    # Both reports must describe the same code, sections, and code examples.
    both = [read(os.path.join(ROOT, "docs", "reference", name)) for name in ("language.uk.md", "language.md")]
    spans = [{s for s in re.findall(r"`([^`\n]+)`", text) if not re.search("[а-яіїєґ]|text|name|cond", s)} for text in both]
    heads = [re.findall(r"(?m)^## (\d+)", text) for text in both]
    report("звіти українською й англійською збігаються",
           "" if spans[0] == spans[1] and heads[0] == heads[1] else f"різниця: {sorted(spans[0] ^ spans[1])}")
    said = [t(*hint) for hint in HINTS.values()]
    said += [advise(m) for m in ("twice to immutable", "cannot be indexed by", "mismatched types")]
    report("english поради", "" if not re.search("[а-яіїєґ]", " ".join(said)) else repr(said))
    label = _english_label("свідок для полів запису")
    detail = _english_detail("чекали 1, маємо 2")
    escaped = _english_detail("неочікуваний результат")
    transliterated_label = _english_label("svidok")
    transliterated_detail = _english_detail("dilyty")
    good = label == "Witness for struct fields" and detail == "expected 1, got 2"
    good = good and not _has_non_english(escaped) and "\\u" in escaped
    good = good and not _has_non_english(transliterated_label)
    good = good and "[localized token]" in transliterated_detail
    good = good and not _has_non_english(transliterated_detail)
    report("test runner output is English-first", "" if good else f"label={label!r}; detail={detail!r}; escaped={escaped!r}")

    untranslated_labels = [
        source for source, _ in _LABEL_REPLACEMENTS
        if _has_non_english(_english_text(source))
    ]
    # core.py and core_check.py intentionally retain opt-in Ukrainian diagnostics.
    # Their default locale is English; all other maintained tools below use English output.
    output_markers = {
        ".github/scripts/check-english-policy.py": ("print(", "sys.exit(", "RuntimeError("),
        "tools/test_runner.py": ("print(", "sys.exit(", "RuntimeError("),
        "tools/verify.py": ("print(", "sys.exit(", "RuntimeError("),
        "tools/counterexample.py": ("print(", "sys.exit(", "RuntimeError("),
        "tools/empty_program_size.py": ("print(", "sys.exit(", "RuntimeError(", "write_summary("),
        "tools/tokens.py": ("print(", "row("),
        "tools/fuzz.py": ("print(", "sys.exit(", "return seed,"),
        "tools/compiler_fuzz.py": ("print(", "sys.exit(", "raise SystemExit(", "found.append(("),
        "tools/prove.py": ("print(", "proved.append("),
        "experiments/exhaustive-checking/run_checks.py": ("print(", "sys.exit("),
        "experiments/sens-d3-placement/verify.py": ("print(", "sys.exit("),
        "experiments/sens-function-placement/verify.py": ("print(", "sys.exit("),
        "experiments/weak-reader/teacher.py": ("print(",),
        "experiments/weak-reader/student.py": ("print(",),
        "experiments/weak-reader/evaluate.py": ("print(",),
        "experiments/weak-reader/vocabulary.py": ("print(", "sys.exit("),
        "experiments/small-model/evaluate.py": ("print(", "return ", "rows.append("),
        "experiments/agent-evaluation/3/judge.py": ("print(", "sys.exit("),
        "language/system.anu": ("expect(", "assert!("),
        ".githooks/commit-msg": ("printf ",),
        "scripts/clean-commit-message.sh": ("printf ", "fail("),
        "scripts/install-hooks.sh": ("printf ", "fail("),
        "scripts/test-clean-commit-message.sh": ("printf ",),
        "scripts/checked.sh": ("echo ", "printf "),
        "scripts/rattle.sh": ("echo ", "printf "),
        "scripts/verify-rattle.sh": ("echo ", "printf "),
    }
    direct_output_lines = []
    for relative_path, markers in output_markers.items():
        source = read(os.path.join(ROOT, relative_path))
        for number, line in enumerate(source.splitlines(), 1):
            # Keep source programs and expected output literals in this runtime test unchanged.
            if relative_path == "scripts/verify-rattle.sh" and (
                line.lstrip().startswith("printf ") or "fn main()" in line or "println!" in line
            ):
                continue
            if any(marker in line for marker in markers) and _has_non_english(line):
                direct_output_lines.append(f"{relative_path}:{number}: {line.strip()}")
    source_output_ok = not untranslated_labels and not direct_output_lines
    source_output_detail = (
        f"untranslated labels={untranslated_labels[:5]}; "
        f"non-English print lines={direct_output_lines[:5]}"
    )
    report(
        "maintained tool output stays English",
        "" if source_output_ok else source_output_detail,
    )
    os.environ["CORE_LANG"] = "uk"


def hints(binary):
    """The self-hosted checker must identify the same line and provide the same hint as the reference checker."""
    os.environ.pop("CORE_LANG", None)
    cases = [(key, "fn main() {\n    let mut x = 1u32;\n    " + body + "\n}\n") for key, body in PROBY.items()]
    cases += [("метод", "fn main() {\n    let x = a.len();\n}\n"),
              ("значення без return", "fn f() -> u32 {\n    1\n}\nfn main() { }\n"),
              ("значення без return, ім'я", "fn f(x: u32) -> u32 {\n    x\n}\nfn main() { }\n"),
              ("вкладений коментар", "fn main() {\n    /* /* */ b\" */\n}\n"),
              ("рядок з переносом", "fn main() {\n    println!(\"a\\\n b\");\n}\n"),
              ("system", "use system::u32_from_usize;\nfn main() {\n    let a = u32_from_usize(3usize);\n}\n"),
              ("use у блоці", "fn main() {\n    use system::read_stdin;\n}\n"),
              # Rust-specific patterns and two new checker refusals must match the reference output.
              ("звичка: кортеж", "fn main() {\n    let x = (1u32, 2u32);\n}\n"),
              ("звичка: шістнадцяткове", "fn main() {\n    let x = 0x10u32;\n}\n"),
              ("звичка: зсув ліворуч", "fn main() {\n    let x = 1u32 << 3;\n}\n"),
              ("звичка: зсув праворуч", "fn main() {\n    let x = 64u32 >> 2;\n}\n"),
              ("звичка: побітове і", "fn main() {\n    let x = 1u32 & 2u32;\n}\n"),
              ("звичка: let без значення", "fn main() {\n    let x: u32;\n}\n"),
              ("звичка: зріз", "fn main() {\n    let a = [1u8; 4];\n    let s = &a[0..2];\n}\n"),
              ("звичка: if як значення", "fn main() {\n    let x = if true { 1u32 };\n}\n"),
              ("звичка: println! без рядка", "fn main() {\n    println!();\n}\n"),
              ("звичка: поле без значення", "fn main() {\n    let s = S { a, b: 1u32 };\n}\n"),
              ("звичка: поле без значення, одне", "fn main() {\n    let s = S { a };\n}\n"),
              ("звичка: const у процедурі", "fn main() {\n    const K: u32 = 1;\n}\n"),
              ("звичка: вкладений блок", "fn main() {\n    { let y = 1u32; }\n}\n"),
              ("оголошення в процедурі", "fn main() {\n    struct S { a: u32 }\n}\n"),
              ("else без if", "fn main() {\n    else { }\n}\n"),
              ("assert без !", "fn main() {\n    assert(true);\n}\n"),
              ("println без !", "fn main() {\n    println();\n}\n"),
              ("інструкція на верхньому рівні", "let x = 1u32;\nfn main() { }\n"),
              ("літерал запису в умові", "struct S { a: u32 }\nfn main() {\n    let s = S { a: 1u32 };\n    if S { a: 1u32 } == s { }\n}\n"),
              ("параметр mut", "fn f(mut x: u32) { }\nfn main() { }\n"),
              ("звичка: узагальнення", "fn f<T>(a: u32) { }\nfn main() { }\n"),
              ("! перед числом", "fn main() {\n    let x = !5u32;\n}\n"),
              ("/// не на місці", "fn main() {\n    let x = 1u32;\n    /// хвіст\n}\n")]
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "forbidden", "*.anu"))):
        text = read(path)
        if not re.search(r"(?m)^mod \w+;", text):  # core.py appends modules loaded from files.
            cases.append((rel(path), text))
    missing = [key for key in HINTS if key not in PROBY]
    report("проба на кожну підказку", "" if not missing else f"нема проб: {missing}")
    for name, text, phrase in BRAKUIE:
        reference = said_by_reference(text)
        report("порада " + name, "" if phrase in reference else f"чекали «{phrase}», а маємо {reference!r}")
        cases.append((name, text))
    for name, text in cases:
        reference = said_by_reference(text)
        said = run([binary], text).stdout.decode("utf-8", "replace")
        line = reference.split(":")[0]
        wanted = [phrase for phrase in [t(*hint) for hint in HINTS.values()] + FRAZY if phrase in reference]
        undeclared = re.search(r"name '(\w+)' (is not declared|belongs)", reference)
        if undeclared:
            wanted += [undeclared[2], "\n" + undeclared[1]]
        if reference:
            good = said.startswith(f"outside core, line {line}: ") and all(part in said for part in wanted)
        else:
            good = said.strip() == "accepted"
        report("підказка " + name, "" if good else f"еталон {reference!r}, а ядро {said.strip()!r}")
    os.environ["CORE_LANG"] = "uk"


# Rust-specific patterns and the word that the English rejection must contain.
HABITS = [
    ("let x = (1u32, 2u32);", "no tuples"), ("let x = 0x10u32;", "decimal only"),
    ("let x = 1u32 << 3;", "write * 8"), ("let x = 64u32 >> 2;", "write / 4"), ("let x = 1u32 & 2u32;", "no bit operations"),
    ("let x: f64 = 1;", "floating-point types are not supported"), ("let x = u32::MAX;", "no u32::MAX"), ("let x: u32;", "always has a value"),
    ("let a = [1u8; 4]; let s = &a[0..2];", "no slices"), ("let x = if true { 1u32 };", "if gives no value"),
    ("println!();", "always takes a string"), ("let x = !5u32;", "no bit operations"),
    ("const K: u32 = 1;", "const is allowed only at the top level"),
    ("{ let y = 1u32; }", "no nested blocks"),
    ("struct S { a: u32 }", "declarations go only at the top level"),
    ("else { }", "else is allowed only after if"),
    ("assert(true);", "assert is a macro"),
    ('println();', "println is a macro"),
    ("if S { a: 1u32 } == s { }", "struct literal cannot be written in a condition"),
    ("let x = 1u32;\n    /// хвіст", "a /// comment goes before an item"), ("let yield = 1u32;", "reserved Rust word"),
    ("let gen = 1u32;", "reserved Rust word"),
]


def habits():
    with tempfile.TemporaryDirectory() as folder:
        wrong = []
        cases = [("fn main() {\n    " + body + "\n}\n", phrase) for body, phrase in HABITS]
        cases += [("fn f(a: &[u8]) { }\nfn main() { }\n", "no slices"), ("fn f<T>(a: u32) { }\nfn main() { }\n", "no generics"),
                  ("fn f(mut x: u32) { }\nfn main() { }\n", "a parameter is immutable")]
        for text, phrase in cases:
            path = os.path.join(folder, "p.anu")
            with open(path, "w", encoding="utf-8") as target:
                target.write(text)
            env = dict(os.environ, CORE_LANG="en")
            done = subprocess.run([sys.executable, os.path.join(ROOT, "anu.py"), "check", path], capture_output=True, env=env)
            said = done.stderr.decode("utf-8", "replace")
            if phrase not in said:
                wrong.append(f"{text.splitlines()[-2 if text.startswith('fn main') else 0]!r}: {said.splitlines()[0] if said else 'прийнято'}")
        report("відмови на звички з Rust кажуть, що писати", "; ".join(wrong))


def messages():
    """Show the agent-facing compiler output without compiler-library details, and report panics with the source file name."""
    for name, text, phrase in (
            ("значення без return: названо, перед чим писати",
             "fn f() -> u32 {\n    let r = 1u32;\n    r\n}\nfn main() { }\n", "'r': "),
            ("вираз у фігурних дужках", "fn main() {\n    println!(\"{f(1u32)}\");\n}\n", "println!(\"{}\", f(x));")):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "p.anu")
            with open(path, "w", encoding="utf-8") as target:
                target.write(text)
            said = run([sys.executable, os.path.join(ROOT, "anu.py"), "check", path]).stderr.decode("utf-8", "replace")
            report(name, "" if phrase in said else said)
    body = {"shum": "let mut s = 0u64;\n    let i = 1u32;\n    s += i;",
            "panika": "let a = [1u8; 2];\n    let mut i = 2usize;\n    println!(\"{}\", a[i]);"}
    with tempfile.TemporaryDirectory() as folder:
        for name, text in body.items():
            path = os.path.join(folder, name + ".anu")
            with open(path, "w", encoding="utf-8") as target:
                target.write("fn main() {\n    " + text + "\n}\n")
            said = run([sys.executable, os.path.join(HERE, "core.py"), path]).stderr.decode("utf-8", "replace")
            good = "rustlib" not in said and "main.r" + "s:" not in said and "RUST_BACKTRACE" not in said
            good = good and ("порада: " in said if name == "shum" else "panicked at panika.anu, рядок 4:" in said)
            report("повідомлення " + name, "" if good else repr(said[:600]))


# Self-hosted compiler probe: every supported feature, followed by an overflow case.
FOR_COMPILER = """const TOP: u32 = 30;
fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u32;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    return true;
}
fn difference(a: u32, b: u32) -> u32 {
    if a > b {
        return a - b;
    } else if a == b {
        return 0;
    } else {
        return b - a;
    }
}
fn factorial(n: u32) -> u32 {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}
fn three(a: u32, b: u32, c: u32) {
    println!("{}", a * 100 + b * 10 + c);
}
fn main() {
    let mut i = 0u32;
    while i < TOP {
        if is_prime(i) && !(i == 7) || i == 1 {
            let i = i + LATER;
            println!("{}", i);
        }
        i += 1;
    }
    three(1, 2, 3);
    println!("{}", factorial(12));
    println!("{}", difference(3, 10) * 100 / 7);
    println!("{}", 0u32);
    println!("{}", 4294967295u32);
    let big = 4294967290u32;
    println!("{}", big + difference(10, 1));
}
const LATER: u32 = 1000;
"""

# u8, usize, byte literals, and arrays with bounds checks.
FOR_ARRAYS = """const SIZE: usize = 100;
fn count(limit: usize) -> u32 {
    let mut composite = [false; SIZE];
    let mut found = 0u32;
    let mut i = 2usize;
    while i < limit {
        if !composite[i] {
            found += 1;
            let mut j = i * i;
            while j < limit {
                composite[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    return found;
}
fn letter(x: u8) -> u8 {
    return x + 1;
}
fn main() {
    println!("{}", count(SIZE));
    let mut text: [u8; 5] = [b'a'; 5];
    let mut k = 1usize;
    while k < 5 {
        text[k] = letter(text[k - 1]);
        k += 1;
    }
    text[0] += 25;
    println!("{}", text[0]);
    println!("{}", text[4]);
    println!("{}", u32::from(text[1]) * 1000);
    println!("{}", u32::from(b'\\n') + u32::from(b'\\x41'));
    let mut sums = [0u32; 3];
    sums[2] += 3000000000u32;
    sums[1] = sums[2] / 7;
    sums[2] -= 5;
    println!("{}", sums[0] + sums[1] + sums[2]);
    let mut wide = [1usize; 4];
    wide[3] = 4000000000usize * 3000000000usize;
    println!("{}", wide[3] + wide[0]);
    println!("{}", wide[3] % 1000000007usize);
    let small = 200u8;
    let mut n = 0u8;
    n = small / 3;
    println!("{}", n);
    let end = usize::from(small);
    println!("{}", sums[end]);
}
"""

# Structs, references, static text, input, and text output.
FOR_STRUCTS = """use system::read_stdin;
use system::write_stdout;
const HELLO: [u8; 6] = *b"hello\\n";
const WIDE: u64 = 5000000000;
struct Stack {
    data: [u32; 8],
    height: usize,
    text: [u8; 262144],
    full: bool,
}
fn put(s: &mut Stack, x: u32) {
    s.data[s.height] = x;
    s.height += 1;
    s.full = s.height == 8;
}
fn take(s: &mut Stack) -> u32 {
    s.height -= 1;
    return s.data[s.height];
}
fn first(word: &[u8; 6]) -> u8 {
    return word[0];
}
fn main() {
    let mut s = Stack { data: [0u32; 8], height: 0, text: [0u8; 262144], full: false };
    let n = read_stdin(&mut s.text);
    let mut i = 0usize;
    while i < 8 {
        put(&mut s, system::u32_from_usize(i) * 3);
        i += 1;
    }
    assert!(s.full);
    while s.height > 5 {
        println!("{}", take(&mut s));
    }
    let h = s.height;
    println!("height {h} {{ok}} first {}", first(&HELLO));
    println!("same {}", first(b"world\\n"));
    println!("plain text");
    println!("{WIDE} {}", s.height == 5);
    println!("{} {h} {} {}", s.height, WIDE, s.full,);
    s.text[n] = b'!';
    write_stdout(&s.text, n + 1);
    assert!(s.height == 0);
}
"""

COPY_STRUCT = """#[derive(Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}
fn main() {
    let mut original = Point { x: 1, y: 2 };
    let copy = original;
    original.x += 5;
    println!("{} {} {}", original.x, copy.x, copy.y);
}
"""

# Nested structs: struct fields, chained access b.a.x, and nested literals.
NESTED_STRUCT = """struct Inner {
    x: u32,
    tag: u8,
}
struct Outer {
    a: Inner,
    y: u32,
}
fn main() {
    let i = Inner { x: 7u32, tag: 3u8 };
    let b = Outer { a: i, y: 100u32 };
    println!("{} {} {}", b.a.x, b.a.tag, b.y);
    let c = Outer { a: Inner { x: 9u32, tag: 4u8 }, y: 5u32 };
    println!("{} {} {}", c.a.x, c.a.tag, c.y);
}
"""

# Array of structs: literals, variables, calls, a[i].field, and a loop.
LIST_STRUCTS = """struct S {
    x: u32,
    y: u8,
}
fn made(v: u32) -> S {
    return S { x: v, y: 9u8 };
}
fn main() {
    let a = [S { x: 1u32, y: 2u8 }, S { x: 2u32, y: 3u8 }];
    println!("{} {}", a[0usize].x, a[1usize].y);
    let b: [S; 2] = [S { x: 7u32, y: 8u8 }, S { x: 9u32, y: 10u8 }];
    println!("{} {}", b[0usize].x, b[1usize].x);
    let s = S { x: 5u32, y: 6u8 };
    let c = [s, made(4u32)];
    println!("{} {}", c[0usize].y, c[1usize].x);
    let mut i = 0usize;
    let mut total = 0u32;
    while i < 2 {
        total += a[i].x;
        i += 1;
    }
    println!("{}", total);
}
"""

# Nested arrays: repeat syntax, array literals, declared types, three levels, parameters, and bounds.
NESTED_ARRAYS = """fn total(m: &[[u32; 2]; 3]) -> u32 {
    let mut s = 0u32;
    let mut i = 0usize;
    while i < 3 {
        s += m[i][0usize] + m[i][1usize];
        i += 1;
    }
    return s;
}
fn grid() -> [[u32; 2]; 2] {
    let g = [[4u32, 5], [6u32, 7]];
    return g;
}
fn main() {
    let a = [[1u32; 2]; 2];
    println!("{} {}", a[0usize][0usize], a[1usize][1usize]);
    let b: [[u32; 2]; 3] = [[1u32, 2], [3u32, 4], [5u32, 6]];
    println!("{}", total(&b));
    let mut c = [[0u8; 2]; 2];
    c[1usize][1usize] = 7u8;
    println!("{} {}", c[0usize][0usize], c[1usize][1usize]);
    let g = grid();
    println!("{} {}", g[0usize][1usize], g[1usize][0usize]);
    let deep = [[[1u32; 2]; 2]; 2];
    println!("{} {}", deep[1usize][0usize][1usize], deep[0usize][1usize][0usize]);
}
"""


ARRAY_COPY = """#[derive(Clone, Copy)]
struct Point {
    x: u32,
}
fn main() {
    let a = [1u32, 2u32];
    let mut b = a;
    b[0usize] = 9u32;
    let flags = [true, false];
    let flags_copy = flags;
    let grid = [[3u32, 4], [5u32, 6]];
    let mut grid_copy = grid;
    grid_copy[1usize][0usize] = 7u32;
    let points: [Point; 2] = [Point { x: 11u32 }, Point { x: 12u32 }];
    let mut points_copy = points;
    points_copy[1usize].x = 13u32;
    println!("{} {} {} {} {} {} {} {}", a[0usize], b[0usize], flags[0usize], flags_copy[1usize],
             grid[1usize][0usize], grid_copy[1usize][0usize], points[1usize].x, points_copy[1usize].x);
}
"""

ARRAY_MOVE = """struct Cell {
    value: u32,
}
fn main() {
    let source = [Cell { value: 7u32 }, Cell { value: 9u32 }];
    let mut moved = source;
    moved[0usize].value = 11u32;
    println!("{} {}", moved[0usize].value, moved[1usize].value);
}
"""

SIGNED_I64 = """fn main() {
    let value = 0i64 - 1i64;
    if value < 0i64 {
        println!("negative");
    }
    println!("{}", value);
}
"""

# Unsuffixed integer: the first use determines its type.
INFERRED = """fn total(a: &[u32; 3]) -> u32 {
    let mut s = 0;
    let mut i = 0usize;
    while i < 3 {
        s += a[i];
        i += 1;
    }
    return s;
}
fn main() {
    let parts = [1u32, 2, 39];
    let mut big = 0;
    big = 5000000000u64;
    let mut small = 200;
    small += 55u8;
    let mut same = 7;
    same = small;
    println!("{} {} {} {}", total(&parts), big, small, same);
}
"""

# Unsuffixed integer: a procedure call determines the type, as in s = f().
INFERRED_CALL = """fn two() -> u32 {
    return 2u32;
}
fn twice(x: u32) -> u32 {
    return x * 2u32;
}
fn main() {
    let mut s = 0;
    s = two();
    println!("{}", s);
    let mut t = 0;
    t = twice(21);
    t += 1u32;
    println!("{}", t);
}
"""

# Narrow integers: signedness, bounds, negation, From, and struct values returned in arguments.
NARROW = """#[derive(Clone, Copy)]
struct P {
    a: i8,
    b: u16,
}
fn made(x: u16) -> P {
    return P { a: -128i8, b: x };
}
fn sum(p: P, q: P) -> u16 {
    return p.b + q.b;
}
fn low(x: i16) -> i16 {
    return x;
}
fn main() {
    let mut a = -1i8;
    println!("{a}");
    a = 5i8;
    let mut w = 65000u16;
    w += 535u16;
    let big = -2147483648i32;
    let p = made(7);
    println!("{a} {w} {big} {} {}", p.a, sum(made(1), made(2)));
    println!("{} {} {}", low(-32768i16), -a / 2i8, -7i32 % 3i32);
    println!("{} {} {}", i64::from(p.a), u32::from(w), i32::from(w) - 70000i32);
    println!("{} {}", a < -1i8, p.a < a);
}
"""

# Division and remainder for negative values: use the same sign rules as rustc.
SIGNED_DIVISION = """fn main() {
    let a = 0i64 - 7i64;
    let b = 2i64;
    let m = 0i64 - 1i64;
    println!("{} {} {} {} {}", a / b, a % b, a * b, a / m, a % m);
    println!("{} {} {}", a < b, a >= b, a + 100);
}
"""

ARRAY_ASSIGN = """fn main() {
    let mut grid = [[0u32; 2]; 2];
    grid[1] = [7u32, 8u32];
    let replacement = [9u32, 10u32];
    grid[0] = replacement;
    println!("{} {} {} {}", grid[0][0], grid[0][1], grid[1][0], grid[1][1]);
    let mut whole = [1u32, 2u32];
    whole = [3u32, 4u32];
    println!("{} {}", whole[0], whole[1]);
}
"""

STRUCT_ASSIGN = """struct Pair {
    left: u32,
    right: u32,
}
fn main() {
    let mut pairs = [Pair { left: 1u32, right: 2u32 }, Pair { left: 3u32, right: 4u32 }];
    pairs[1] = Pair { left: 5u32, right: 6u32 };
    let replacement_pair = Pair { left: 9u32, right: 10u32 };
    pairs[0] = replacement_pair;
    println!("{} {} {} {}", pairs[0].left, pairs[0].right, pairs[1].left, pairs[1].right);
}
"""

DIRECT_STRUCT_ASSIGN = """#[derive(Clone, Copy)]
struct Pair {
    left: u32,
    right: u32,
}
fn main() {
    let mut pair = Pair { left: 1u32, right: 2u32 };
    pair = Pair { left: 5u32, right: 6u32 };
    println!("{} {}", pair.left, pair.right);
}
"""

# Programs accepted by rustc but miscompiled silently by compiler.anu must be rejected.
MUST_REFUSE = [
    ("пропущене поле запису", "struct S { x: u32, y: u32 } fn main() { let s = S { x: 1u32 }; }"),
    ("повторене поле запису", "struct S { x: u32 } fn main() { let s = S { x: 1u32, x: 2u32 }; }"),
    ("запис як число в полі", "struct S { a: u32 } fn f() -> S { return S { a: 1u32 }; } fn main() { let t = S { a: f() }; }"),
    ("інший запис у return", "struct A { x: u32 } struct B { x: u32 } fn f() -> A { return B { x: 1u32 }; } fn main() {}"),
    ("запис аргументом значенням", "struct S { a: u32 } fn f() -> S { return S { a: 1u32 }; } fn g(x: u32) {} fn main() { g(f()); }"),
    ("assert від числа", "fn main() { assert!(1u32); }"),
    ("закрита процедура модуля", "mod m { fn f() {} } use m::f; fn main() { f(); }"),
    ("без use", "mod m { pub fn f() {} } fn main() { f(); }"),
    ("закрите поле", "mod m { pub struct S { a: u32 } } use m::S; fn main() { let s = S { a: 1u32 }; }"),
    ("верхній рівень із модуля", "fn g() {} mod m { pub fn f() { g(); } } use m::f; fn main() { f(); }"),
    ("use того, чого нема", "mod m { pub fn f() {} } use m::g; fn main() {}"),
    ("чужий модуль перед імʼям", "mod m { pub fn f() {} } mod n {} fn main() { n::f(); }"),
    ("use іншого модуля з модуля", "mod a { pub fn f() {} } mod b { use a::f; pub fn g() { f(); } } fn main() {}"),
    ("та сама стала двічі", "const N: u32 = 1; const N: u32 = 2; fn main() {}"),
    ("число замість &mut", "fn f(x: &mut u64) {} fn main() { f(5u64); }"),
    ("& замість &mut", "fn f(x: &mut u64) {} fn main() { let mut n = 1u64; f(&n); }"),
    ("інший тип за &mut", "fn f(x: &mut u64) {} fn main() { let mut n = 1u32; f(&mut n); }"),
    ("посилання замість числа", "fn f(x: u64) {} fn g(x: &mut u64) { f(x); } fn main() {}"),
    ("u32 замість u8", "fn f(x: u8) {} fn main() { f(5u32); }"),
    ("літерал замість bool", "fn f(x: bool) {} fn main() { f(1); }"),
    ("масив без &", "fn f(a: &[u32; 3]) {} fn main() { let a = [1u32; 3]; f(a); }"),
    ("масив іншої довжини", "fn f(a: &[u32; 3]) {} fn main() { let a = [1u32; 4]; f(&a); }"),
    ("інший запис", "struct A { x: u32 } struct B { x: u32 } fn f(a: &A) {} fn main() { let b = B { x: 1u32 }; f(&b); }"),
    ("малий буфер читання", "use system::read_stdin; fn main() { let mut a = [0u8; 16]; let n = read_stdin(&mut a); }"),
    ("посилання як число", "fn f(x: &mut u64) -> u64 { return x + 1; } fn main() {}"),
    ("запис у посилання без *", "fn f(x: &mut u64) { x = 5u64; } fn main() {}"),
    ("* не на посиланні", "fn main() { let mut x = 1u32; *x = 2u32; }"),
    ("u64::from від посилання", "fn f(x: &mut u32) -> u64 { return u64::from(x); } fn main() {}"),
    ("return посилання", "fn f(x: &mut u64) -> u64 { return x; } fn main() {}"),
    ("порівняння посилань", "fn f(x: &mut u64, y: &mut u64) -> bool { return x == y; } fn main() {}"),
    ("список не тієї довжини", "fn main() { let a: [u32; 3] = [1u32, 2u32]; }"),
    ("список різних типів", "fn main() { let a = [1u32, 2u8]; }"),
    ("повтор не тієї довжини", "fn main() { let a: [u32; 3] = [0u32; 2]; }"),
    ("масив іншої довжини під час переміщення", "struct S { x: u32 } fn main() { let a = [S { x: 1u32 }]; let b: [S; 2] = a; }"),
    ("присвоєння без mut", "fn main() { let x = 1u32; x = 2u32; }"),
    ("+= без mut", "fn main() { let x = 1u32; x += 2u32; }"),
    ("елемент масиву без mut", "fn main() { let a = [1u32; 3]; a[0usize] = 2u32; }"),
    ("поле запису без mut", "struct S { a: u32 } fn main() { let s = S { a: 1u32 }; s.a = 2u32; }"),
    ("запис через &", "struct S { a: u32 } fn f(s: &S) { s.a = 2u32; } fn main() {}"),
    ("&mut від змінної без mut", "struct S { a: u32 } fn f(s: &mut S) { } fn main() { let s = S { a: 1u32 }; f(&mut s); }"),
    ("&mut від параметра-посилання", "struct S { a: u32 } fn f(s: &mut S) { } fn g(s: &mut S) { f(&mut s); } fn main() {}"),
    ("присвоєння сталій", "const N: u32 = 1; fn main() { N = 2u32; }"),
    ("! на числі", "fn main() { let x = 5u32; let y = !x; }"),
    ("посилання в змінній", "fn main() { let x = 5u32; let r = &x; }"),
    ("друк посилання", 'fn main() { let x = 5u32; println!("{}", &x); }'),
    ("порівняння масивів", "fn main() { let a = [1u32; 3]; let b = [1u32; 3]; let s = a == b; }"),
    ("порівняння текстів", 'fn main() { let s = b"ab" == b"ab"; }'),
    ("запис крізь &", "fn f(x: &u32) { *x = 5u32; } fn main() {}"),
    ("& у &mut", "fn f(x: &mut u32) {} fn g(y: &u32) { f(y); } fn main() {}"),
    ("u32 у u8", "fn main() { let x: u8 = 300u32; }"),
    ("літерал не вміщується", "fn main() { let x = 300u8; }"),
    ("u8 + u32", "fn main() { let a = 1u8; let b = 2u32; let s = a + b; }"),
    ("bool у дії", "fn main() { let s = true + 1u32; }"),
    ("if від числа", "fn main() { if 5u32 { return; } }"),
    ("індекс u32", "fn main() { let a = [1u32; 2]; let s = a[1u32]; }"),
    ("інший тип у присвоєнні", "fn main() { let mut x = 1u32; x = true; }"),
    ("array element assignment with wrong length", "fn main() { let mut a = [[0u32; 2]; 1]; a[0] = [1u32; 3]; }"),
    ("array element assignment with a different struct type", "struct A { x: u32 } struct B { x: u32 } fn main() { let mut a = [A { x: 1u32 }]; let b = B { x: 2u32 }; a[0] = b; }"),
    ("return не того типу", "fn f(x: u32) -> bool { return x; } fn main() {}"),
    ("мало аргументів", "fn f(x: u32, y: u32) -> u32 { return x; } fn main() { let s = f(1u32); }"),
    ("дві процедури з іменем", "fn f() {} fn f() {} fn main() {}"),
    ("мінус на беззнаковому", "fn main() { let a = -1u32; }"),
    ("вужче перетворення", "fn main() { let a = 1u32; let b = u16::from(a); }"),
    ("знакове в беззнакове", "fn main() { let a = 1i8; let b = u64::from(a); }"),
    ("літерал понад i8", "fn main() { let a = 128i8; }"),
    ("запис значенням без derive", "struct S { a: u32 } fn f(s: S) {} fn main() { let s = S { a: 1u32 }; f(s); }"),
    ("посилання замість запису", "#[derive(Clone, Copy)] struct S { a: u32 } fn f(s: S) {} fn main() { let s = S { a: 1u32 }; f(&s); }"),
    ("друк запису", "struct S { a: u32 } fn main() { let s = S { a: 1u32 }; println!(\"{s}\"); }"),
    ("тип числа нізвідки взяти", "fn main() { let mut s = 0; s += 1; println!(\"{}\", s); }"),
    ("число не влазить у виведений тип", "fn main() { let mut s = 300; s += 1u8; }"),
    ("виведений тип не сходиться", "fn main() { let a = 1u32; let b = 1u8; let mut s = 0; s += a; s += b; }"),
    ("копія запису без derive", "struct S { x: u32 } fn main() { let a = S { x: 1u32 }; let b = a; println!(\"{}\", a.x); }"),
    ("чуже поле запису", "struct S { x: u32 } fn main() { let a = S { y: 1u32 }; }"),
    ("покажчик на функцію хибного типу", "fn apply(f: fn(u32) -> u32, x: u32) -> u32 { return f(x); } fn narrow(x: u8) -> u8 { return x; } fn main() { let n = apply(narrow, 21u32); }"),
    ("число замість покажчика на функцію", "fn apply(f: fn(u32) -> u32, x: u32) -> u32 { return f(x); } fn main() { let n = apply(1u32, 21u32); }"),
    ("закрита процедура значенням", "mod m { fn f(x: u32) -> u32 { return x; } } fn g(h: fn(u32) -> u32) {} fn main() { g(m::f); }"),
    ("виклик числа як функції", "fn main() { let f = 5u32; f(); }"),
]

# Evaluation order: the right-hand side runs before the index (found by testing).
ORDER = """struct State {
    n: u32,
}
fn slot(s: &mut State) -> usize {
    s.n += 1;
    return 0usize;
}
fn rhs(s: &mut State) -> u32 {
    s.n += 10;
    return s.n;
}
fn main() {
    let mut s = State { n: 0 };
    let mut a = [0u32; 1];
    a[slot(&mut s)] = rhs(&mut s);
    println!("{} {}", a[0], s.n);
    a[slot(&mut s)] += rhs(&mut s);
    println!("{} {}", a[0], s.n);
    s.n += rhs(&mut s);
    println!("{}", s.n);
}
"""

LONG_WRITE = """use system::write_stdout;
fn main() {
    let buffer = [65u8; 262144];
    write_stdout(&buffer, 262145);
}
"""

# Every program in this group must stop.
STOPS = [("sub", "1u32 - 2"), ("mul", "65536u32 * 65536"), ("divide", "1u32 / 0"), ("divide", "1u32 % 0"),
         ("add", "200u8 + 100"), ("mul", "20u8 * 20"), ("sub", "1usize - 2")]


def linux_runner(folder):
    """Return the command prefix for running a program: [] on Linux, wsl on Windows, or None when unavailable."""
    if sys.platform.startswith("linux"):
        return []
    if shutil.which("wsl") and not subprocess.run(["wsl", "--exec", "true"], capture_output=True).returncode:
        return ["wsl", "--exec"]
    return None


def self_hosting(compiler, source, folder):
    """The built compiler.anu must compile its own source file again."""
    runner = linux_runner(folder)
    if runner is None:
        print("Skipped self-hosting: Linux is unavailable (use WSL on Windows).")
        return

    code, first, err = core.run(compiler, source.encode(), timeout=60)
    if code or not first.startswith(b"\x7fELF"):
        detail = err or first[:200].decode("utf-8", "replace")
        report("compiler.anu збирає себе", "перше покоління не є ELF: " + detail)
        return

    stage1 = os.path.join(folder, "compiler.anu-stage1")
    with open(stage1, "wb") as target:
        target.write(first)
    os.chmod(stage1, 0o755)
    if runner:
        stage1 = "/mnt/" + stage1[0].lower() + stage1[2:].replace("\\", "/")
    done = subprocess.run(runner + [stage1], input=source.encode(), capture_output=True, timeout=60)
    if done.returncode or not done.stdout.startswith(b"\x7fELF"):
        detail = done.stderr.decode("utf-8", "replace") or repr(done.stdout[:200])
        report("compiler.anu збирає себе", "згенерований compiler.anu не зібрав власний файл: " + detail[:300])
        return
    # The second generation must be byte-for-byte identical.
    # Generation 1 must also compile and run an independent program.
    if done.stdout != first:
        report("compiler.anu збирає себе", "друге покоління відрізняється від першого")
        return
    report("compiler.anu збирає себе", "")

    probe = ("fn double(x: u32) -> u32 {\n"
             "    return x * 2u32;\n"
             "}\n"
             "fn main() {\n"
             '    println!("self {}", double(21u32));\n'
             "}\n")
    built = subprocess.run(runner + [stage1], input=probe.encode(), capture_output=True, timeout=60)
    if built.returncode or not built.stdout.startswith(b"\x7fELF"):
        detail = built.stderr.decode("utf-8", "replace") or repr(built.stdout[:200])
        report("compiler покоління 1 збирає й запускає програму", detail[:300])
        return

    target = os.path.join(folder, "stage1-probe")
    with open(target, "wb") as output:
        output.write(built.stdout)
    os.chmod(target, 0o755)
    if runner:
        target = "/mnt/" + target[0].lower() + target[2:].replace("\\", "/")
    executed = subprocess.run(runner + [target], capture_output=True, timeout=60)
    report("compiler покоління 1 збирає й запускає програму",
           "" if executed.returncode == 0 and executed.stdout == b"self 42\n" and not executed.stderr
           else f"код {executed.returncode}, вивід {executed.stdout!r}, помилка {executed.stderr[:200]!r}")
    fuzz = compiler_fuzz.compare(20, int(os.environ.get("SEED", "2026")),
                                  compiler_command=runner + [stage1])
    if fuzz is None:
        report("compiler покоління 1 узгоджується з rustc на випадкових програмах", "нема Linux")
        return
    checked, skipped, found = fuzz
    detail = "; ".join(f"зерно {seed}: {what}" for seed, what, _ in found[:3])
    if not checked and not detail:
        detail = f"не перевірено жодної програми (rustc відхилив {skipped})"
    report(f"compiler покоління 1 узгоджується з rustc на {checked} випадкових програмах", detail)

    checker_source = read(glob.glob(os.path.join(ROOT, "tests", "core", "09-checker.*"))[0])
    checker_built = subprocess.run(runner + [stage1], input=checker_source.encode(),
                                   capture_output=True, timeout=60)
    if checker_built.returncode or not checker_built.stdout.startswith(b"\x7fELF"):
        detail = checker_built.stderr.decode("utf-8", "replace") or repr(checker_built.stdout[:200])
        report("compiler покоління 1 збирає tests/core/09-checker.anu", detail[:300])
        return
    report("compiler покоління 1 збирає core/09-checker.anu", "")

    checker = os.path.join(folder, "stage1-checker")
    with open(checker, "wb") as output:
        output.write(checker_built.stdout)
    os.chmod(checker, 0o755)
    checker_script = os.path.join(HERE, "verify.py")
    if runner:
        checker = "/mnt/" + checker[0].lower() + checker[2:].replace("\\", "/")
        checker_script = "/mnt/" + checker_script[0].lower() + checker_script[2:].replace("\\", "/")
    checked = subprocess.run(runner + ["python3", checker_script, checker, "100",
                                       os.environ.get("SEED", "2026")],
                             capture_output=True, timeout=180)
    print(checked.stdout.decode("utf-8", "replace").rstrip())
    detail = ""
    if checked.returncode:
        detail = (checked.stderr or checked.stdout).decode("utf-8", "replace")[-300:]
        detail = detail or f"код завершення {checked.returncode}"
    report("перевірник, зібраний поколінням 1, збігається з еталоном", detail)


# Array lists: types from the first value or declaration, trailing commas, and old names used as values.
LIST = """fn main() {
    let a = [5u32, 1, 4, 2, 8];
    let b: [u8; 3] = [7, 8, 9,];
    let c = [1, 2usize, 3];
    let a = [a[4], a[0], a[1], a[2], a[3]];
    println!("{} {} {} {} {}", a[0], a[1], a[2], a[3], a[4]);
    println!("{} {} {}", b[0], b[1], b[2]);
    println!("{} {} {}", c[0], c[1], c[2]);
}
"""


# &mut references to integers: read, write, pass through, access fields and elements, and neighbor u8 values.
REFERENCES = """struct S {
    a: u32,
    b: [u8; 3],
}
fn add(x: &mut u64, by: u64) {
    *x += by;
}
fn twice(x: &mut u64) {
    add(x, *x);
    *x = *x * *x;
}
fn bump(x: &mut u32) {
    *x += 1;
    *x -= 3;
}
fn set(x: &mut u8, flag: &mut bool) {
    *x = 200;
    *flag = !*flag;
}
fn main() {
    let mut n = 3u64;
    twice(&mut n);
    let mut s = S { a: 10, b: [1u8; 3] };
    bump(&mut s.a);
    let mut flag = false;
    set(&mut s.b[1], &mut flag);
    println!("{} {} {} {} {} {}", n, s.a, s.b[0], s.b[1], s.b[2], flag);
}
"""


# & references to integers: read and pass through; combine with &mut but do not write through &.
READ_REFERENCES = """fn value(x: &u32) -> u32 {
    return *x;
}
fn value_small(x: &u8) -> u8 {
    return *x;
}
fn sum(a: &u32, b: &u32) -> u32 {
    return *a + *b;
}
fn both(x: &u32) -> u32 {
    return sum(x, x) + value(x);
}
fn main() {
    let n = 5u32;
    let mut m = 7u32;
    println!("{} {}", value(&n), both(&n));
    println!("{} {}", value(&mut m), sum(&n, &mut m));
    let small = 200u8;
    println!("{}", value_small(&small));
}
"""


# Modules: use declarations, full paths, constants, public struct fields, and calls inside a module.
MODULES = """mod shapes {
    pub const SIDE: usize = 3;
    pub struct Box {
        pub w: u32,
        pub h: u32,
    }
    fn twice(x: u32) -> u32 {
        return x * 2;
    }
    pub fn grow(b: &mut Box) {
        b.h = twice(b.h) + 1;
        b.w = twice(b.w);
    }
    pub fn height(b: &Box) -> u32 {
        return b.h;
    }
}
mod sums {
    pub fn total(a: &[u32; 3]) -> u32 {
        return a[0] + a[1] + a[2];
    }
}
use shapes::SIDE;
use shapes::Box;
use shapes::grow;
use sums::total;
fn main() {
    let a: [u32; SIDE] = [1, 2, 3];
    let mut s = 0u32;
    s += total(&a);
    println!("{} {}", s, shapes::SIDE);
    let w = s;
    let mut b = Box { w: w, h: 0u32 };
    grow(&mut b);
    println!("{} {}", b.w, shapes::height(&b));
}
"""


# Struct return values: literal, local variable, and nested calls.
RESULTS = """struct S {
    a: [u8; 20],
    b: u64,
    c: u32,
}
fn made(x: u32) -> S {
    return S { a: [7u8; 20], b: 5000000000u64, c: x };
}
fn changed(x: u32) -> S {
    let mut s = made(x);
    s.a[19] = 9;
    s.c += 1;
    return s;
}
fn passed(x: u32) -> S {
    return changed(x);
}
fn main() {
    let first = passed(10);
    let second: S = made(20);
    println!("{} {} {} {}", first.a[0], first.a[19], first.b, first.c);
    println!("{} {} {}", second.a[19], second.b, second.c);
}
"""


# Array return values: literal, local variable, and nested calls.
ARRAY_RESULT = """fn pair(x: u32) -> [u32; 2] {
    return [x, x + 1u32];
}
fn four() -> [u32; 4] {
    return [7u32; 4];
}
fn same(x: u32) -> [u32; 2] {
    let a: [u32; 2] = [x; 2];
    return a;
}
fn through(x: u32) -> [u32; 2] {
    return same(x);
}
fn main() {
    let a = pair(3);
    let b: [u32; 2] = through(9);
    let c = four();
    println!("{} {} {} {}", a[0], a[1], b[0], b[1]);
    println!("{} {} {}", c[0], c[3], c[1] + c[2]);
}
"""


def own_compiler():
    """compiler.anu emits x86-64 code. It must behave like the program built by the Rust compiler."""
    with tempfile.TemporaryDirectory() as folder:
        source = read(os.path.join(ROOT, "language", "compiler.anu"))
        try:
            Parser(source).program()
            report("compiler.anu написаний у межах ядра", "")
        except Outside as error:
            report("compiler.anu написаний у межах ядра", str(error))
        compiler, message = core.build(source, folder)
        if not compiler:
            report("компілятор ядром", "не компілюється: " + message.strip()[:300])
            return
        code, out, err = core.run(compiler, ARRAY_MOVE.encode(), timeout=60)
        report("компілятор ядром підтримує переміщення масиву без Copy",
               "" if code == 0 and out.startswith(b"\x7fELF") else repr((code, out[:100], err[:100])))
        wrong = []
        for name, program in MUST_REFUSE:
            code, out, err = core.run(compiler, program.encode(), timeout=60)
            if not out.startswith(b"not yet supported"):
                wrong.append(name)
        report("компілятор ядром відмовляє, а не збирає інакше", ", ".join(wrong))
        self_hosting(compiler, source, folder)
        target = os.path.join(folder, "built")
        done = run([sys.executable, os.path.join(ROOT, "anu.py"), "build",
                    os.path.join(ROOT, "tests", "core", "03-control.anu"), target])
        report("anu build пише програму власним компілятором",
               "" if done.returncode == 0 and os.path.exists(target) and open(target, "rb").read(4) == b"\x7fELF"
               else done.stderr.decode("utf-8", "replace")[-300:])
        rational_target = os.path.join(folder, "built-rational")
        rational_source = os.path.join(ROOT, "tests", "core", "17-rational-default.anu")
        done = run([sys.executable, os.path.join(ROOT, "anu.py"), "build", rational_source, rational_target])
        detail = done.stderr.decode("utf-8", "replace")
        report("anu build clearly refuses default rationals",
               "" if done.returncode == 1 and "not yet supported" in detail and not os.path.exists(rational_target)
               else f"код {done.returncode}, stderr {detail[-200:]!r}, target exists={os.path.exists(rational_target)}")
        runner = linux_runner(folder)

        structs_source = glob.glob(os.path.join(ROOT, "tests", "core", "04-structs.*"))[0]
        structs_target = os.path.join(folder, "built-structs")
        done = run([sys.executable, os.path.join(ROOT, "anu.py"), "build", structs_source, structs_target])
        report("anu build збирає core/04-structs.anu",
               "" if done.returncode == 0 and os.path.exists(structs_target)
               and open(structs_target, "rb").read(4) == b"\x7fELF"
               else done.stderr.decode("utf-8", "replace")[-300:])
        if runner is None:
            print("Skipped execution of 04-structs: Linux is unavailable (use WSL on Windows).")
        elif done.returncode == 0 and os.path.exists(structs_target):
            executable = structs_target
            if runner:
                executable = "/mnt/" + executable[0].lower() + executable[2:].replace("\\", "/")
            executed = subprocess.run(runner + [executable], capture_output=True, timeout=60)
            report("anu build 04-structs друкує задокументований результат",
                   "" if executed.returncode == 0 and executed.stdout == b"6 2\n" and not executed.stderr
                   else f"код {executed.returncode}, вивід {executed.stdout!r}, помилка {executed.stderr[:200]!r}")

        fn_source = os.path.join(ROOT, "tests", "core", "07-fn-parameter.anu")
        fn_target = os.path.join(folder, "built-fn-parameter")
        done = run([sys.executable, os.path.join(ROOT, "anu.py"), "build", fn_source, fn_target])
        report("anu build збирає core/07-fn-parameter.anu",
               "" if done.returncode == 0 and os.path.exists(fn_target)
               and open(fn_target, "rb").read(4) == b"\x7fELF"
               else done.stderr.decode("utf-8", "replace")[-300:])
        if runner is None:
            print("Skipped execution of 07-fn-parameter: Linux is unavailable (use WSL on Windows).")
        elif done.returncode == 0 and os.path.exists(fn_target):
            executable = fn_target
            if runner:
                executable = "/mnt/" + executable[0].lower() + executable[2:].replace("\\", "/")
            executed = subprocess.run(runner + [executable], capture_output=True, timeout=60)
            report("anu build 07-fn-parameter друкує 42",
                   "" if executed.returncode == 0 and executed.stdout == b"42\n" and not executed.stderr
                   else f"код {executed.returncode}, вивід {executed.stdout!r}, помилка {executed.stderr[:200]!r}")

        def both(name, source):
            """Return (exit code, output lines, stderr) for the self-hosted and reference compilers, or None."""
            place = os.path.join(folder, "case-" + name)  # "main" is already present here: it is the compiler itself.
            os.mkdir(place)
            reference, message = core.build(source, place)
            code, out, err = core.run(compiler, source.encode(), timeout=60)
            if code or not out.startswith(b"\x7fELF") or not reference:
                report("компілятор ядром " + name, (message or err or out[:100].decode("utf-8", "replace"))[:300])
                return None
            program = os.path.join(place, "translated")
            with open(program, "wb") as target:
                target.write(out)
            os.chmod(program, 0o755)
            if runner is None:
                return None
            if runner:
                program = "/mnt/" + program[0].lower() + program[2:].replace("\\", "/")
            if runner and os.name == "nt":
                status = os.path.join(place, "exit-code")
                status_path = "/mnt/" + status[0].lower() + status[2:].replace("\\", "/")
                script = '"$1"; code=$?; printf "%s" "$code" > "$2"; exit 0'
                done = subprocess.run(runner + ["sh", "-c", script, "cml", program, status_path],
                                      input=b"abc\n", capture_output=True, timeout=60)
                with open(status, encoding="ascii") as source:
                    code = int(source.read())
            else:
                done = subprocess.run(runner + [program], input=b"abc\n", capture_output=True, timeout=60)
                code = done.returncode
            want = core.run(reference, b"abc\n", timeout=60)
            return ((code, done.stdout.split(), done.stderr.decode("utf-8", "replace")),
                    (want[0], want[1].split(), want[2]))

        programs = [("main", "add", FOR_COMPILER), ("arrays", "bounds", FOR_ARRAYS),
                    ("structs", "assert", FOR_STRUCTS)]
        programs += [(f"stop{n}", word, f"fn main() {{\n    println!(\"{{}}\", {what});\n}}\n")
                     for n, (word, what) in enumerate(STOPS)]
        programs.append(("long-write", "bounds", LONG_WRITE))
        programs.append(("order", "", ORDER))
        programs.append(("list", "", LIST))
        programs.append(("references", "", REFERENCES))
        programs.append(("read-references", "", READ_REFERENCES))
        programs.append(("modules", "", MODULES))
        programs.append(("results", "", RESULTS))
        programs.append(("array-result", "", ARRAY_RESULT))
        programs.append(("core-structs", "", read(structs_source)))
        programs.append(("fn-parameter", "", read(fn_source)))
        programs.append(("derived-copy", "", COPY_STRUCT))
        programs.append(("nested-struct", "", NESTED_STRUCT))
        programs.append(("list-structs", "", LIST_STRUCTS))
        programs.append(("nested-arrays", "", NESTED_ARRAYS))
        programs.append(("array-copy", "", ARRAY_COPY))
        programs.append(("array-move", "", ARRAY_MOVE))
        programs.append(("array-assignment", "", ARRAY_ASSIGN))
        programs.append(("direct-struct-assignment", "", DIRECT_STRUCT_ASSIGN))
        programs.append(("struct-assignment", "", STRUCT_ASSIGN))
        programs.append(("signed-i64", "", SIGNED_I64))
        programs.append(("signed-division", "", SIGNED_DIVISION))
        programs.append(("narrow", "", NARROW))
        for n, module in enumerate(("13-narrow-types", "14-packed-array")):
            path = os.path.join(ROOT, "tests", "core", module + ".anu")
            programs.append((f"narrow-module{n}", "", assemble(path)[0]))
        for name, word, body in (
                ("i8-add", "overflow", "let a = 127i8; println!(\"{}\", a + 1i8);"),
                ("u16-mul", "overflow", "let a = 256u16; println!(\"{}\", a * a);"),
                ("i8-remainder", "overflow", "let a = -128i8; println!(\"{}\", a % -1i8);"),
                ("i8-negate", "overflow", "let a = -128i8; println!(\"{}\", -a);"),
                ("u16-sub", "overflow", "let a = 1u16; println!(\"{}\", a - 2u16);")):
            programs.append((name, word, "fn main() {\n    " + body + "\n}\n"))
        programs.append(("inferred", "", INFERRED))
        programs.append(("inferred-call", "", INFERRED_CALL))
        for name, sign in (("min-divide", "/"), ("min-remainder", "%")):
            programs.append((name, "overflow", "fn main() {\n    let min = 0i64 - 9223372036854775807i64 - 1i64;\n"
                             f"    let m = 0i64 - 1i64;\n    println!(\"{{}}\", min {sign} m);\n}}\n"))
        wrong = []
        for name, word, source in programs:
            said = both(name, source)
            if said:
                (code, lines, err), (want_code, want_lines, _) = said
                # rustc exits with code 101 and Rattle uses a signal; our compiler always uses 101 when the reference exits nonzero.
                if (code, lines) != (101 if want_code else 0, want_lines) or word not in err:
                    wrong.append(f"{name}: коди {code} і {want_code}, вивід {lines[-3:]} і {want_lines[-3:]}, {err[:80]!r}")
        if runner is None:
            print("Skipped execution of the core-built compiler: Linux is unavailable (use WSL on Windows).")
        else:
            report("машинний код поводиться як зібране rustc чи Rattle", "; ".join(wrong))
            # rustc rejects this input; our compiler must stop rather than invent a value.
            _, out, _ = core.run(compiler, b"fn f() -> u32 { } fn main() { println!(\"{}\", f()); }", timeout=60)
            program = os.path.join(folder, "no-return")
            with open(program, "wb") as target:
                target.write(out)
            os.chmod(program, 0o755)
            if runner:
                program = "/mnt/" + program[0].lower() + program[2:].replace("\\", "/")
            done = subprocess.run(runner + [program], capture_output=True, timeout=60)
            report("процедура без return зупиняється, а не повертає сміття",
                   "" if done.returncode == 101 and b"no return" in done.stderr and not done.stdout
                   else f"{done.returncode} {done.stdout[:40]!r} {done.stderr[:60]!r}")


def random_compiled():
    """Random programs: compare machine code emitted by compiler.anu with the reference compiler."""
    seed = int(os.environ.get("SEED", "2026"))
    missing = compiler_fuzz.missing_features(compiler_fuzz.Program(seed).text())
    report("генератор охоплює нові конструкції", ", ".join(missing))
    result = compiler_fuzz.compare(60, seed)
    if result is None:
        print("Skipped random compiler.anu programs: Linux is unavailable (use WSL on Windows).")
        return
    checked, _, found = result
    report(f"compiler.anu і еталон однаково на {checked} випадкових програмах",
           "; ".join(f"зерно {seed}: {what}" for seed, what, _ in found[:3]))


def self_checker():
    with tempfile.TemporaryDirectory() as folder:
        binary, message = core.build(read(os.path.join(ROOT, "tests", "core", "09-checker.anu")), folder)
        if not binary:
            report("перевірник ядром", "не компілюється: " + message.strip()[:300])
            return
        hints(binary)
        done = run([sys.executable, os.path.join(HERE, "verify.py"), binary, "3000", os.environ.get("SEED", "2026")])
        print(done.stdout.decode("utf-8", "replace").rstrip())
        report("перевірник ядром збігається з еталоном", "" if done.returncode == 0 else done.stderr.decode()[-300:])



def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    check_form()
    english()
    witnesses()
    counterexample()
    if sys.argv[1:] != ["--check-only"]:
        print(f"Compiler: {core.COMPILER}")
        behaviour()
        command()
        widths()
        arithmetic()
        dense()
        advice()
        habits()
        if core.COMPILER == "rustc":
            messages()
        self_checker()
        own_compiler()
        random_compiled()
    print(f"Failures: {len(failed)}")
    sys.exit(1 if failed else 0)



if __name__ == "__main__":
    main()
