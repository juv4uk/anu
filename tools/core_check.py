#!/usr/bin/env python3
"""Reference checker for the small Rattle core.

The grammar is read from language/grammar.ebnf rather than embedded in this
file. The checker adds only three rules: every used name must be declared in
the file, names in the system module are reserved, and the top level must
contain fn main().
"""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SYSTEM = {"system", "read_stdin", "write_stdout", "u32_from_usize", "usize_from_u32"}  # The system module is the only interface to the outside world.
INTEGER_TYPES = {"i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize"}
KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while",
}
TOKEN = re.compile(
    r"(?P<skip>\s+|//[^\n]*|/\*(?:(?!/\*).)*?\*/)"
    r"|(?P<BYTE>b'(?:\\(?:x[0-9a-fA-F]{2}|[ntr0\\'\"])|[ -&(-\[\]-~])')"
    r'|(?P<BYTES>b"(?:\\.|[^"\\])*")'
    r'|(?P<STRING>"(?:\\.|[^"\\])*")'
    r"|(?P<NUMBER>\d[\d_]*(?:\.\d[\d_]*)?(?:[iu](?:8|16|32|64|size))?)"
    r"|(?P<NAME>[^\W\d]\w*)"
    r"|(?P<sign><<=|>>=|\.\.|::|->|==|!=|<=|>=|&&|\|\||<<|>>|\+=|-=|\*=|/=|%=|&=|\|=|\^=|[-+*/%&|^!<>=.,;:(){}\[\]#])",
    re.S,
)
# Features outside the core and their replacements. These strings are used in diagnostics and the language description.
HINTS = {
    "*=": (
        "пиши x = x * y;",
        "write x = x * y;"),
    "/=": (
        "пиши x = x / y;",
        "write x = x / y;"),
    "%=": (
        "пиши x = x % y;",
        "write x = x % y;"),
    "'": (
        "один знак пиши b'x' (лише ASCII), рядків-значень нема",
        "a single character is b'x' (ASCII only); there are no string values"),
    "Drop": (
        "Drop не пиши; досить #[derive(Clone, Copy)] або нічого",
        "do not write Drop; #[derive(Clone, Copy)] or nothing is enough"),
    "as": (
        "пиши u64::from(x): лише в ширший тип, звуження нема",
        "write u64::from(x): widening only, no narrowing"),
    "for": (
        "пиши while з лічильником",
        "write while with a counter"),
    "loop": (
        "пиши while з умовою",
        "write while with a condition"),
    "break": (
        "заведи прапорець bool і перевіряй його в умові while",
        "use a bool flag and test it in the while condition"),
    "continue": (
        "обгорни решту тіла циклу в if",
        "wrap the rest of the loop body in if"),
    "match": (
        "пиши if / else if / else",
        "write if / else if / else"),
    "enum": (
        "заведи константи: const NAME: u8 = 1;",
        "use constants: const NAME: u8 = 1;"),
    "impl": (
        "пиши звичайні процедури: fn f(x: &mut T)",
        "write plain functions: fn f(x: &mut T)"),
    "trait": (
        "єдине узагальнення - процедурний параметр: f: fn(u32) -> u32",
        "the only generic form is a function parameter: f: fn(u32) -> u32"),
    "unsafe": (
        "unsafe у ядрі нема",
        "there is no unsafe in the core"),
    "async": (
        "async у ядрі нема",
        "there is no async in the core"),
    "static": (
        "пиши const",
        "write const"),
    "type": (
        "псевдонімів типів нема; пиши тип повністю",
        "there are no type aliases; write the full type"),
    "macro_rules": (
        "власних макросів нема; пиши процедуру",
        "there are no user macros; write a function"),
    "ensures": (
        "пиши assert!(умова); на початку процедури чи перед return",
        "write assert!(condition); at the start of the function or before return"),
    "requires": (
        "пиши assert!(умова); на початку процедури чи перед return",
        "write assert!(condition); at the start of the function or before return"),
    "!": (
        "з макросів є лише println! і assert!(умова);",
        "the only macros are println! and assert!(condition);"),
    "|": (
        "замикань і бітових дій нема; для процедури оголоси окрему fn",
        "there are no closures or bit operations; declare a separate fn"),
}


def t(uk, en):
    """Diagnostic language: English by default, Ukrainian when CORE_LANG=uk."""
    return uk if os.environ.get("CORE_LANG") == "uk" else en


METHODS = ("методів нема: напиши процедуру і виклич f(x); довжина масиву [T; N] відома з типу - це N",
           "there are no methods: write a function and call f(x); the length of [T; N] is known from its type - it is N")
STRINGS = ("рядків-значень нема; байти бери з *b-літерала, а текст друкуй system::write_stdout з буфера [u8; 262144]",
           "there are no string values; take bytes from a *b literal and print text with system::write_stdout from a [u8; 262144] buffer")

# Compiler errors: what they mean, how rustc or Rattle reports them, and how to fix them.
# The first matching rule wins. The same hints appear in the language description.
ADVICE = [
    ("зміна незмінної змінної", r"twice to immutable|isn't `mut` is assigned twice",
     "щоб змінювати, оголоси: let mut x = ...;",
     "changing an immutable variable",
     "to change it, declare: let mut x = ...;"),
    ("процедура не завжди вертає значення", r"missing an `else`|found `\(\)`",
     "кожен шлях мусить кінчатися return: допиши return після if чи while",
     "a function does not always return a value",
     "every path must end with return: add return after the if or while"),
    ("масив проіндексовано не usize", r"cannot be indexed by|slice indices are of type",
     "індекс масиву має тип usize: let i = 0usize;",
     "array indexed by something other than usize",
     "an array index has type usize: let i = 0usize;"),
    ("читання під час позики &mut", r"because it was mutably borrowed|read while it is mutably borrowed",
     "спершу збережи значення: let x = s.a; а тоді f(&mut s, x);",
     "reading while borrowed as &mut",
     "save the value first: let x = s.a; then f(&mut s, x);"),
    ("дві позики &mut разом", r"mutable more than once|already borrowed",
     "спершу поклади результат в окрему змінну: let x = g(&s); а тоді f(&mut s, x);",
     "two &mut borrows at once",
     "put the result in its own variable first: let x = g(&s); then f(&mut s, x);"),
    ("позика &mut від незмінної", r"as it is not declared as mutable|can't be borrowed as mutable",
     "щоб позичати як &mut, оголоси: let mut x = ...;",
     "&mut borrow of an immutable variable",
     "to borrow as &mut, declare: let mut x = ...;"),
    ("вживання переданого значення", r"moved value|may have been moved",
     "значення вже передане; передавай &x або додай перед struct #[derive(Clone, Copy)]",
     "use of a moved value",
     "the value was already passed on; pass &x or add #[derive(Clone, Copy)] before the struct"),
    ("звуження чи зміна знаку через from", r"From<",
     "from лише в ширший тип (таблиця в розділі 5); між u32 та usize: system::usize_from_u32 і system::u32_from_usize",
     "narrowing or sign change through from",
     "from only widens; between u32 and usize: system::usize_from_u32 and system::u32_from_usize"),
    ("число не вміщується в тип", r"literal out of range|number doesn't fit",
     "візьми ширший тип",
     "a number does not fit its type",
     "use a wider type"),
    ("не та кількість аргументів", r"takes \d+ argument",
     "передай стільки аргументів, скільки параметрів у fn",
     "wrong number of arguments",
     "pass as many arguments as fn has parameters"),
    ("бракує полів запису", r"missing field|fields are missing",
     "задай усі поля: S { a: 1, b: 2 }",
     "missing struct fields",
     "set every field: S { a: 1, b: 2 }"),
    ("невідоме поле", r"no field|has no visible field",
     "такого поля в struct нема: перевір ім'я",
     "unknown field",
     "the struct has no such field: check the name"),
    ("приховане поле", r"field `\w+` of struct `\w+` is private|private field|a field here is private",
     "поле приховане навмисне: створюй і читай значення функціями модуля, pub не дописуй",
     "a private field",
     "the field is private on purpose: create and read the value with the module's functions, do not add pub"),
    ("приватне ім'я з модуля", r"is private",
     "допиши pub перед тим, що береш із модуля",
     "private name from a module",
     "add pub to what you take from the module"),
    ("друк масиву чи запису", r"doesn't implement (`std::fmt::)?Display",
     "println! друкує лише числа й bool; текст друкуй system::write_stdout(&buf, n), де buf: [u8; 262144]",
     "printing an array or struct",
     "println! prints only numbers and bool; print text with system::write_stdout(&buf, n), where buf: [u8; 262144]"),
    ("u32 і usize через from", r"expected `usize`, found `u32`|expected `u32`, found `usize`",
     "між u32 та usize: system::usize_from_u32(x) і system::u32_from_usize(x); from їх не перетворює",
     "u32 and usize through from",
     "between u32 and usize use system::usize_from_u32(x) and system::u32_from_usize(x); from does not convert them"),
    ("параметр незмінний", r"cannot assign to immutable argument",
     "параметр не міняється: зроби let mut x = x; або прийми &mut T",
     "assigning to an immutable parameter",
     "a parameter is immutable: copy it with let mut x = x; or take &mut T"),
    ("типи не збігаються", r"mismatched types|expected `[^`]+`, found `",
     "типи різні, само нічого не перетворюється; між числами - лише в ширший: u64::from(x)",
     "types do not match",
     "the types differ and nothing converts by itself; between numbers only widen: u64::from(x)"),
]


ARROW = re.compile(r"-->\s*[^\s:]+:(\d+):(\d+)")


def _span(message, source):
    """Return the source line, column, and line number reported by the compiler, or ("", 0, 0) when none is found."""
    found = ARROW.search(message or "")
    if not found or not source:
        return "", 0, 0
    lines = source.splitlines()
    number = int(found.group(1))
    if not 1 <= number <= len(lines):
        return "", 0, 0
    line = lines[number - 1]
    column = min(max(int(found.group(2)), 1), len(line) + 1)
    return line, column, number


def _word(line, column):
    """Return the token under the caret."""
    if not line or column < 1:
        return ""
    start = column - 1
    while start < len(line) and line[start] in " \t":
        start += 1
    end = start
    while end < len(line) and (line[end].isalnum() or line[end] == "_"):
        end += 1
    return line[start:end]


def _sign_before(line, column):
    """Return the nearest non-space character before the token under the caret."""
    if not line or column < 1:
        return ""
    start = min(column - 1, len(line))
    while start > 0 and (line[start - 1].isalnum() or line[start - 1] == "_"):
        start -= 1
    while start > 0 and line[start - 1] in " \t":
        start -= 1
    return line[start - 1] if start > 0 else ""


def _advice_named(title):
    return next((t(uk, en) for name, _, uk, _, en in ADVICE if name == title), "")


def _parameter(name, source, number):
    """Check whether a name is a parameter of the function containing line number."""
    if not name or number < 1:
        return False
    head = ""
    for at, line in enumerate((source or "").splitlines(), 1):
        if at > number:
            break
        found = re.search(r"\bfn\s+\w+\s*\(([^)]*)\)", line)
        if found:
            head = found.group(1)
    return any(part.split(":")[0].strip() == name for part in head.split(","))


def advise(message, source=""):
    line, column, number = _span(message, source)
    # The same text can occur in different cases; use the source location to tell them apart.
    if re.search(r"expected `usize`, found `u32`|expected `u32`, found `usize`", message) and _sign_before(line, column) == "[":
        return _advice_named("масив проіндексовано не usize")
    if re.search(r"isn't `mut` is assigned twice", message) and _parameter(_word(line, column), source, number):
        return _advice_named("параметр незмінний")
    return next((t(uk, en) for _, pattern, uk, _, en in ADVICE if re.search(pattern, message)), "")


class Outside(Exception):
    pass


def placeholders(text, line, column):
    """In println!, only {} and {name} are supported. The core does not support rustc expressions or formatting."""
    seen = re.sub(r"\{\{|\}\}|\\u\{[0-9a-fA-F]*\}|\\.", lambda m: "  ".ljust(len(m[0])), text)
    for found in re.finditer(r"\{[^{}]*\}?", seen):
        if not re.fullmatch(r"\{([^\W\d]\w*)?\}", found[0]):
            at = column + found.start()
            raise Outside(f"{line}: " + t(
                f"стовпець {at}: у фігурних дужках лише ім'я змінної: пиши {{}} і передай вираз після рядка: println!(\"{{}}\", f(x));",
                f"column {at}: only a variable name goes inside braces: write {{}} and pass the expression after the string: println!(\"{{}}\", f(x));"))


# Rust reserves these words. rustc would reject them later and suggest r#, which the core does not support.
# rustc 2021 accepts gen, but Rattle does not. A program accepted here must compile with both compilers.
KEPT = {"try", "gen", "final", "yield"}


def habit(tokens, at, expected=()):
    """Return a Rust-specific replacement hint, or an empty string when the rejection is unrelated."""
    def word(i):
        return tokens[i][1] if 0 <= i < len(tokens) else ""

    kind, text = tokens[at][0], word(at)
    before = word(at - 1)
    value = tokens[at - 1][0] in ("NAME", "NUMBER") or before in (")", "]")
    if text in ("<<", ">>", "^", "<<=", ">>=", "^=", "&=", "|=") or (text == "&" and value):
        said = t("бітових дій нема", "there are no bit operations")
        step = word(at + 1).replace("_", "")
        if text in ("<<", ">>") and re.fullmatch(r"([0-9]|[12][0-9]|3[01])(u8|u32|usize)?", step):
            # An exact replacement is available only for a shift by a known amount.
            power = 2 ** int(re.match(r"[0-9]+", step)[0])
            sign = "*" if text == "<<" else "/"
            said += t(f"; замість {text} {step} пиши {sign} {power}", f"; instead of {text} {step} write {sign} {power}")
        return said
    if before == "0" and text[:1] in ("x", "o", "b") and kind == "NAME":
        return t("числа лише десяткові", "numbers are decimal only")
    if text == ".." or (text == "]" and word(at - 2) == "[" and word(at - 3) == "&"):
        return t("зрізів нема: передай &[T; N] і окремо довжину n", "there are no slices: pass &[T; N] and the length n")
    if text == "if" and before == "=":
        return t("if не дає значення: напиши let mut x = ...; а тоді присвой у if",
                 "if gives no value: write let mut x = ...; and assign inside if")
    if text == ";" and "let" in [word(i) for i in range(at - 5, at)] and "=" not in [word(i) for i in range(at - 5, at)]:
        return t("let завжди має значення: let mut x = 0u32;", "let always has a value: let mut x = 0u32;")
    if text == "<" and word(at - 2) == "fn":
        return t("узагальнень нема: напиши процедуру для одного типу", "there are no generics: write the function for one type")
    if text == ")" and before == "(" and word(at - 3) == "println":
        return t('println! завжди має рядок: println!("")', 'println! always takes a string: println!("")')
    if tokens[at - 1][0] == "NAME" and ((text == "," and word(at - 2) in ("{", ",")) or (text == "}" and (word(at - 2) == "," or (word(at - 2) == "{" and expected == {"':'"})))):
        return t("поле запису пиши з значенням: S { a: a }", "write a struct field with its value: S { a: a }")
    if text == "mut" and at and word(at - 1) in ("(", ",") and tokens[at + 1][0] == "NAME" and word(at + 2) == ":":
        return t("параметр незмінний: зроби копію let mut x = x; або передавай &mut T",
                 "a parameter is immutable: copy it with let mut x = x; or pass &mut T")
    if text == ":" and at >= 3 and tokens[at - 1][0] == "NAME" and word(at - 2) == "{":
        i = at - 3
        while i >= 0:
            if word(i) in ("if", "while"):
                return t("літерал запису не можна писати в умові: спершу поклади його в змінну",
                         "a struct literal cannot be written in a condition: bind it to a variable first")
            if word(i) in (";", "{", "}"):
                break
            i -= 1
    if text == ",":
        depth = 0
        for i in range(at - 1, -1, -1):
            depth += {")": 1, "]": 1, "(": -1, "[": -1}.get(word(i), 0)
            if depth < 0:
                if word(i) == "(" and tokens[i - 1][0] != "NAME":
                    return t("кортежів нема: заведи struct", "there are no tuples: declare a struct")
                break
    return ""


def lex(text):
    tokens, position, line, start = [], 0, 1, 0
    doc = 0  # A /// line that does not document a declaration.
    misplaced = lambda at: Outside(f"{at}: " + t("коментар /// пишуть перед оголошенням, а //! лише на початку файла: тут пиши //",
                                                 "a /// comment goes before an item and //! only at the top of a file: write // here"))
    while position < len(text):
        match = TOKEN.match(text, position)
        # rustc nests comments, so the checker and compiler would read different source.
        if text.startswith("/*", position) and (not match or match.lastgroup != "skip"):
            raise Outside(f"{line}: " + t("коментар не закрито або в ньому є ще один /*: коментарі не вкладаються",
                                          "a comment is not closed or has another /* inside: comments do not nest"))
        if match and match.lastgroup in ("STRING", "BYTES") and re.search(r"\\\r?\n", match.group()):
            raise Outside(f"{line}: " + t("рядок не переносять знаком \\ : пиши його одним рядком",
                                          "a string is not continued with \\ : write it on one line"))
        if not match:
            raise Outside(f"{line}: " + t(f"знак {text[position]!r} не входить у ядро",
                                              f"character {text[position]!r} is not part of the core")
                          + hint(text[position]))
        if match.group().startswith("//!") and tokens:
            raise misplaced(line)
        if match.group().startswith("///") and not match.group().startswith("////"):
            doc = line
        if match.lastgroup != "skip":
            if doc and match.group() == "}":
                raise misplaced(doc)
            doc = 0
            tokens.append((match.lastgroup, match.group(), line, position - start + 1))
        newlines = match.group().count("\n")
        if newlines:
            line += newlines
            start = position + match.group().rindex("\n") + 1
        position = match.end()
    if doc:
        raise misplaced(doc)
    tokens.append(("END", t("кінець файла", "end of file"), line, 1))
    return tokens


def narrow(name):
    """Generate a narrow-integer module such as `mod bits_u12;` or `mod bits_i1;` for widths from 1 to 63 bits.

    No file is stored on disk; the module text is generated here. Values use the
    smallest built-in integer type. The field is private, so invalid values
    cannot be constructed outside the module. Every operation checks its range.
    """
    found = re.fullmatch(r"bits_([ui])([1-9]\d?)", name)
    if not found:
        return ""
    sign, bits = found[1], int(found[2])
    if bits > 63 or bits in (8, 16, 32):  # These widths are built in.
        return ""
    kind, base = f"{sign}{bits}", sign + str(next(w for w in (8, 16, 32, 64) if bits < w))
    top = 2 ** (bits - (sign == "i")) - 1
    limits = {f"{kind.upper()}_MAX": top}
    guard = f"v <= {kind.upper()}_MAX"
    if sign == "i":
        limits[f"{kind.upper()}_MIN"] = -top - 1
        guard = f"v >= {kind.upper()}_MIN && " + guard
    text = f"#[derive(Clone, Copy)]\npub struct {kind} {{\n    v: {base},\n}}\n"
    text += "".join(f"pub const {n}: {base} = {v}{base};\n" for n, v in limits.items())
    text += f"pub fn {kind}_new(v: {base}) -> {kind} {{\n    assert!({guard});\n    return {kind} {{ v: v }};\n}}\n"
    text += f"pub fn {kind}_get(x: {kind}) -> {base} {{\n    return x.v;\n}}\n"
    for word, sign_of in (("add", "+"), ("sub", "-"), ("mul", "*"), ("div", "/"), ("rem", "%")):
        text += (f"pub fn {kind}_{word}(a: {kind}, b: {kind}) -> {kind} {{\n"
                 f"    return {kind}_new(a.v {sign_of} b.v);\n}}\n")
    return text


def packed(name):
    """Generate a packed array module such as `mod packed_u12x8;` for eight 12-bit values in twelve bytes.

    Widths range from 1 to 57 bits, length is at most 65536, and total storage
    is at most 64 KiB. The core has no narrowing casts, so bytes and values are
    assembled from bits using comparisons. No system operation is required.
    """
    found = re.fullmatch(r"packed_u([1-9]\d?)x([1-9]\d{0,4})", name)
    if not found:
        return ""
    bits, count = int(found[1]), int(found[2])
    size = (bits * count + 7) // 8
    if bits > 57 or count > 65536 or size > 65536:
        return ""
    kind, base = f"u{bits}x{count}", "u" + str(next(w for w in (8, 16, 32, 64) if bits <= w))
    span = (bits + 14) // 8  # Number of bytes touched by one value when its bit offset is up to seven.

    def split(into, width):  # Convert u64 to a narrower type, one bit at a time.
        return (f"fn {kind}_{into}(x: u64) -> {into} {{\n    let mut rest = x;\n    let mut out = 0{into};\n"
                f"    let mut weight = {2 ** (width - 1)}u64;\n    let mut digit = {2 ** (width - 1)}{into};\n"
                f"    let mut k = 0u32;\n    while k < {width}u32 {{\n        if rest >= weight {{\n"
                f"            rest -= weight;\n            out += digit;\n        }}\n"
                f"        weight = weight / 2u64;\n        digit = digit / 2{into};\n        k += 1u32;\n    }}\n"
                f"    return out;\n}}\n")

    # Shared setup for get and set: bounds check, value bytes packed into u64, and the weight of the first bit.
    load = (f"    assert!(i < {count}usize);\n    let at = i * {bits}usize / 8usize;\n"
            f"    let mut end = at + {span}usize;\n    if end > {size}usize {{\n        end = {size}usize;\n    }}\n"
            f"    let mut word = 0u64;\n    let mut k = end;\n    while k > at {{\n        k -= 1usize;\n"
            f"        word = word * 256u64 + u64::from(p.bytes[k]);\n    }}\n"
            f"    let mut place = 1u64;\n    let mut s = 0usize;\n    while s < i * {bits}usize % 8usize {{\n"
            f"        place = place * 2u64;\n        s += 1usize;\n    }}\n")
    text = f"#[derive(Clone, Copy)]\npub struct {kind} {{\n    bytes: [u8; {size}],\n}}\n"
    text += f"pub fn {kind}_new() -> {kind} {{\n    return {kind} {{ bytes: [0u8; {size}] }};\n}}\n"
    text += split("u8", 8)
    value = f"word / place % {2 ** bits}u64"
    if base not in ("u8", "u64"):
        text += split(base, bits)
    if base != "u64":
        value = f"{kind}_{base}({value})"
    text += f"pub fn {kind}_get(p: &{kind}, i: usize) -> {base} {{\n{load}    return {value};\n}}\n"
    text += (f"pub fn {kind}_set(p: &mut {kind}, i: usize, v: {base}) {{\n"
             f"    assert!(u64::from(v) <= {2 ** bits - 1}u64);\n{load}"
             f"    let old = word / place % {2 ** bits}u64;\n"
             f"    word = word - old * place + u64::from(v) * place;\n"
             f"    k = at;\n    while k < end {{\n        p.bytes[k] = {kind}_u8(word % 256u64);\n"
             f"        word = word / 256u64;\n        k += 1usize;\n    }}\n}}\n")
    return text


def lower_default_rationals(source):
    """Lower unsuffixed numeric literals to exact Fraction values for rustc."""
    tokens = lex(source)[:-1]
    words = [token[1] for token in tokens]
    line_starts = [0] + [match.end() for match in re.finditer("\n", source)]
    fraction_module = re.search(r"(?m)^mod fraction \{ // __ANU_FILE_MODULE__:fraction$", source)
    protected_from = fraction_module.start() if fraction_module else len(source) + 1

    def source_offset(index):
        _, _, line, column = tokens[index]
        return line_starts[line - 1] + column - 1

    pairs, stack = {}, []
    openings = {"(": ")", "[": "]", "{": "}"}
    for i, word in enumerate(words):
        if word in openings:
            stack.append(i)
        elif word in (")", "]", "}") and stack and openings[words[stack[-1]]] == word:
            pairs[stack.pop()] = i

    def split_ranges(start, end):
        ranges, first, at = [], start, start
        while at < end:
            if words[at] in openings and at in pairs:
                at = pairs[at] + 1
                continue
            if words[at] == ",":
                ranges.append((first, at))
                first = at + 1
            at += 1
        if first < end:
            ranges.append((first, end))
        return ranges

    signatures, returns, return_types, function_ranges = {}, {}, {}, []
    for i, word in enumerate(words):
        if source_offset(i) >= protected_from or word != "fn" or i + 2 >= len(words) or words[i + 2] != "(":
            continue
        close = pairs.get(i + 2)
        if close is None:
            continue
        params = []
        for start, end in split_ranges(i + 3, close):
            colon = next((j for j in range(start, end) if words[j] == ":"), end)
            params.append(any(words[j] in INTEGER_TYPES for j in range(colon + 1, end)))
        body = close + 1
        result_end = body
        result_integer, result_type = False, ""
        if body < len(words) and words[body] == "->":
            result_end = body + 1
            while result_end < len(words) and words[result_end] != "{":
                result_end += 1
            result_integer = any(words[j] in INTEGER_TYPES for j in range(body + 1, result_end))
            result_type = next((words[j] for j in range(body + 1, result_end)
                                if tokens[j][0] == "NAME" and words[j] not in ("mut",)), "")
            body = result_end
        else:
            while body < len(words) and words[body] != "{":
                body += 1
        if body < len(words) and words[body] == "{" and body in pairs:
            function_ranges.append((body, pairs[body], result_integer))
        signatures[words[i + 1]] = params
        returns[words[i + 1]] = True if result_integer else False if result_type == "Fraction" else None
        return_types[words[i + 1]] = result_type

    integer_names, rational_names = set(), set()
    struct_fields, struct_names = {}, set()
    for i, word in enumerate(words):
        if source_offset(i) >= protected_from or word != "struct" or i + 2 >= len(words):
            continue
        opening = next((j for j in range(i + 2, len(words)) if words[j] == "{"), None)
        if opening is None or opening not in pairs:
            continue
        name = words[i + 1]
        struct_names.add(name)
        struct_fields[name] = {}
        for first, last in split_ranges(opening + 1, pairs[opening]):
            colon = next((j for j in range(first, last) if words[j] == ":"), last)
            if first < colon:
                struct_fields[name][words[first]] = any(words[j] in INTEGER_TYPES for j in range(colon + 1, last))

    struct_variables = {}
    for i, word in enumerate(words):
        if source_offset(i) >= protected_from:
            continue
        if word == "fn" and i + 2 < len(words) and words[i + 2] == "(":
            close = pairs.get(i + 2, i + 2)
            for first, last in split_ranges(i + 3, close):
                if first < last:
                    colon = next((j for j in range(first, last) if words[j] == ":"), last)
                    if any(words[j] in INTEGER_TYPES for j in range(colon + 1, last)):
                        integer_names.add(words[first])
                    type_name = next((words[j] for j in range(colon + 1, last) if words[j] in struct_names), "")
                    if type_name:
                        struct_variables[words[first]] = type_name
                    elif colon < last and "Fraction" in words[colon + 1:last]:
                        rational_names.add(words[first])
        if word not in ("let", "const"):
            continue
        name_at = i + 1 + (words[i + 1] == "mut" if i + 1 < len(words) else 0)
        if name_at >= len(words) or tokens[name_at][0] != "NAME":
            continue
        end = name_at + 1
        while end < len(words) and words[end] not in ("=", ";", "{", "}"):
            end += 1
        colon = next((j for j in range(name_at + 1, end) if words[j] == ":"), end)
        if any(words[j] in INTEGER_TYPES for j in range(colon + 1, end)):
            integer_names.add(words[name_at])
            type_name = next((words[j] for j in range(colon + 1, end) if words[j] in struct_names), "")
            if type_name:
                struct_variables[words[name_at]] = type_name
            continue
        if colon < end and "Fraction" in words[colon + 1:end]:
            rational_names.add(words[name_at])
            continue
        type_name = next((words[j] for j in range(colon + 1, end) if words[j] in struct_names), "")
        if type_name:
            struct_variables[words[name_at]] = type_name
            continue
        if end < len(words) and words[end] == "=" and end + 1 < len(words):
            stop = end + 1
            while stop < len(words) and words[stop] not in (";", "}"):
                if words[stop] in openings and stop in pairs:
                    stop = pairs[stop] + 1
                else:
                    stop += 1
            expression = words[end + 1:stop]
            record_type = next((item for item in expression[:2] if item in struct_names), "")
            if record_type:
                struct_variables[words[name_at]] = record_type
                continue
            if any(re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|size)", item) for item in expression):
                typed = next((re.search(r"[iu](?:8|16|32|64|size)$", item)[0]
                              for item in expression if re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|size)", item)), "")
                if typed in INTEGER_TYPES:
                    integer_names.add(words[name_at])
            else:
                integer_source = any(item in integer_names or item in INTEGER_TYPES
                                     or returns.get(item) is True for item in expression)
                rational_source = any(item in rational_names or returns.get(item) is False for item in expression)
                typed_suffixes = [re.search(r"[iu](?:8|16|32|64|size)$", item)
                                  for item in expression if re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|size)", item)]
                if typed_suffixes:
                    integer_names.add(words[name_at])
                elif integer_source and not rational_source:
                    integer_names.add(words[name_at])
                elif rational_source or any("." in item and re.match(r"\d", item) for item in expression) \
                        or any(re.fullmatch(r"\d[\d_]*", item) for item in expression):
                    rational_names.add(words[name_at])
                else:
                    called = next((item for item in expression if item in return_types), "")
                    if called and return_types[called] in struct_names:
                        struct_variables[words[name_at]] = return_types[called]
                    else:
                        copied = next((item for item in expression if item in struct_variables), "")
                        if copied:
                            struct_variables[words[name_at]] = struct_variables[copied]

    for body, end, result_integer in function_ranges:
        if result_integer:
            for i in range(body + 1, end - 1):
                if words[i] == "return" and tokens[i + 1][0] == "NAME":
                    integer_names.add(words[i + 1])

    for _ in range(len(words)):
        changed = False
        for i, word in enumerate(words[:-1]):
            if tokens[i][0] != "NAME" or words[i + 1] not in ("=", "+=", "-=", "*=", "/="):
                continue
            stop = i + 2
            while stop < len(words) and words[stop] not in (";", "}"):
                if words[stop] in openings and stop in pairs:
                    stop = pairs[stop] + 1
                else:
                    stop += 1
            expression = words[i + 2:stop]
            integer_source = any(item in integer_names or item in INTEGER_TYPES
                                 or returns.get(item) is True
                                 or re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|size)", item) for item in expression)
            rational_source = any(item in rational_names or returns.get(item) is False for item in expression)
            if integer_source and not rational_source and word not in integer_names:
                integer_names.add(word)
                rational_names.discard(word)
                changed = True
            elif rational_source and word not in rational_names:
                rational_names.add(word)
                changed = True
        if not changed:
            break

    # An index expression is always a usize context, including an inferred loop counter.
    for opening, close in pairs.items():
        if source_offset(opening) >= protected_from or words[opening] != "[" or close <= opening + 1 or not (
                opening and (tokens[opening - 1][0] == "NAME" or words[opening - 1] in (")", "]", "."))):
            continue
        for i in range(opening + 1, close):
            if tokens[i][0] == "NAME" and words[i] not in KEYWORDS:
                integer_names.add(words[i])
                rational_names.discard(words[i])
    rational_names.difference_update(integer_names)

    def integer_context(at):
        # Array indexes and array lengths are discrete, not rational values.
        for opening, close in pairs.items():
            if opening >= at or close <= at or words[opening] != "[":
                continue
            if opening and (tokens[opening - 1][0] == "NAME" or words[opening - 1] in (")", "]", ".")):
                return True
            depth = 0
            for j in range(opening + 1, at):
                if words[j] in openings:
                    depth += 1
                elif words[j] in (")", "]", "}"):
                    depth -= 1
                elif words[j] == ";" and depth == 0:
                    return True

        # A record field's declared type determines the value in its initializer.
        for opening, close in pairs.items():
            if words[opening] != "{" or not opening or words[opening - 1] not in struct_fields \
                    or not opening < at < close:
                continue
            for first, last in split_ranges(opening + 1, at + 1):
                if first <= at < last:
                    colon = next((j for j in range(first, last) if words[j] == ":"), last)
                    if colon < last and struct_fields[words[opening - 1]].get(words[first], False):
                        return True

        # A field access keeps its declared integer type in assignments and arithmetic.
        statement_start = at - 1
        while statement_start > 0 and words[statement_start - 1] not in (";", "{", "}"):
            statement_start -= 1
        for j in range(statement_start, at - 2):
            if words[j + 1] == "." and words[j + 2] in struct_fields.get(struct_variables.get(words[j], ""), {}):
                if struct_fields[struct_variables[words[j]]][words[j + 2]]:
                    return True

        # An explicit integer annotation determines the literal type.
        boundary, nesting = at, 0
        while boundary > 0:
            previous = words[boundary - 1]
            if previous in (")", "]", "}"):
                nesting += 1
            elif previous in ("(", "[", "{") and nesting:
                nesting -= 1
            elif nesting == 0 and previous in (";", "{", "}"):
                break
            boundary -= 1
        declaration = next((j for j in range(at - 1, boundary - 1, -1) if words[j] in ("let", "const")), None)
        if declaration is not None:
            equal = next((j for j in range(declaration + 1, at) if words[j] == "="), None)
            if equal is not None:
                colon = next((j for j in range(declaration + 1, equal) if words[j] == ":"), None)
                if colon is not None and any(words[j] in INTEGER_TYPES for j in range(colon + 1, equal)):
                    return True

        # Use the declared parameter type at direct calls, and the result type at return.
        enclosing_calls = [opening for opening, close in pairs.items()
                           if words[opening] == "(" and opening < at < close and opening > 0
                           and tokens[opening - 1][0] == "NAME"]
        if enclosing_calls:
            opening = max(enclosing_calls)
            params = signatures.get(words[opening - 1], ())
            argument = 0
            j = opening + 1
            while j < at:
                if words[j] in openings and j in pairs and pairs[j] < at:
                    j = pairs[j] + 1
                    continue
                if words[j] == ",":
                    argument += 1
                j += 1
            if argument < len(params) and params[argument]:
                return True
        for body, end, result_integer in function_ranges:
            if body < at < end and result_integer:
                statement = at - 1
                while statement > body and words[statement] not in (";", "{", "}"):
                    statement -= 1
                if "return" in words[statement + 1:at]:
                    return True

        # A ratio of unsuffixed numeric literals is rational even beside an integer operand.
        if at > 1 and words[at - 1] == "/" and tokens[at - 2][0] == "NUMBER" \
                and not re.search(r"[iu](?:8|16|32|64|size)$", words[at - 2]) \
                and not re.search(r"[iu](?:8|16|32|64|size)$", words[at]):
            return False
        if at + 2 < len(words) and words[at + 1] == "/" and tokens[at + 2][0] == "NUMBER" \
                and not re.search(r"[iu](?:8|16|32|64|size)$", words[at]) \
                and not re.search(r"[iu](?:8|16|32|64|size)$", words[at + 2]):
            return False

        # A known integer operand keeps the neighboring unsuffixed literal integer.
        statement = at - 1
        while statement > 0 and words[statement] not in (";", "{", "}"):
            statement -= 1
        end = at + 1
        while end < len(words) and words[end] not in (";", "{", "}"):
            end += 1
        segment = words[statement + 1:end]
        has_integer = any(item in integer_names or item in INTEGER_TYPES or returns.get(item) is True
                          or re.fullmatch(r"\d[\d_]*[iu](?:8|16|32|64|size)", item) for item in segment)
        has_rational = any(item in rational_names or returns.get(item) is False for item in segment)
        return has_integer and not has_rational

    replacements = []
    has_fraction_type = False
    for i, (kind, raw, line, column) in enumerate(tokens):
        if kind == "NAME" and raw == "Fraction" and source_offset(i) < protected_from:
            has_fraction_type = True
        if kind != "NUMBER":
            continue
        at = line_starts[line - 1] + column - 1
        if at >= protected_from:
            continue
        suffix = re.search(r"[iu](?:8|16|32|64|size)$", raw)
        if suffix:
            if "." in raw:
                raise Outside(f"{line}: " + t("десятковий дріб не має цілочислового суфікса", "a decimal fraction cannot have an integer suffix"))
            continue
        if "." not in raw and integer_context(i):
            continue
        exact = raw.replace("_", "")
        replacements.append((at, at + len(raw), f'crate::anu_rational_literal("{exact}")'))

    for start, end, replacement in reversed(replacements):
        source = source[:start] + replacement + source[end:]
    return source, bool(replacements) or has_fraction_type


def assemble(path):
    """Return the program text with file-based modules and a function that maps each line to its file.

    A top-level `mod numbers;` loads numbers.anu from the program directory,
    or from lib/ when it is not there. Modules are appended, so original line
    numbers remain unchanged.
    """
    with open(path, encoding="utf-8-sig") as source:  # PowerShell 5.1 writes the BOM marker.
        text = source.read().rstrip("\n") + "\n"
    places = []  # (first source line, module file name)

    def take(match):
        name = match[1]
        found = [f for f in (os.path.join(os.path.dirname(os.path.abspath(path)), name + ".anu"),
                             os.path.join(ROOT, "lib", name + ".anu")) if os.path.isfile(f)]
        line = text.count("\n", 0, match.start()) + 1
        generated = "" if found else narrow(name) or packed(name)
        if generated:
            modules.append((name, generated))
            return ""
        if not found or name in SYSTEM:
            raise Outside(f"{line}: " + t(f"нема файла {name}.anu ні поруч, ні в lib/",
                                          f"no file {name}.anu next to the program or in lib/"))
        with open(found[0], encoding="utf-8-sig") as module:
            modules.append((name, module.read().rstrip("\n") + "\n"))
        return ""

    modules = []
    whole = re.sub(r"(?m)^mod (\w+);[ \t]*(?://.*)?$", take, text)

    def with_modules(root, loaded, record_places=False):
        result = root
        for name, module in loaded:
            result += f"mod {name} {{ // __ANU_FILE_MODULE__:{name}\n"
            if record_places:
                places.append((result.count("\n") + 1, name + ".anu"))
            result += module + "}\n"
        return result

    probe = with_modules(whole, modules)
    _, has_rational_literals = lower_default_rationals(probe)
    if has_rational_literals:
        if re.search(r"\bmod fraction\s*\{", whole):
            raise Outside("1: " + t("ім'я fraction зарезервоване для точних чисел", "the name fraction is reserved for exact numbers"))
        if not any(name == "fraction" for name, _ in modules):
            with open(os.path.join(ROOT, "lib", "fraction.anu"), encoding="utf-8-sig") as module:
                modules.append(("fraction", module.read().rstrip("\n") + "\n"))
        if not re.search(r"(?m)^use (?:crate::)?fraction::Fraction;", whole):
            whole += "use fraction::Fraction;\n"
        modules.sort(key=lambda item: item[0] == "fraction")

    whole = with_modules(whole, modules, True)

    def place(line):
        for start, name in reversed(places):
            if line >= start:
                return f"{name}, " + t("рядок", "line") + f" {line - start + 1}"
        return t("рядок", "line") + f" {line}"

    return whole, place


def refusal(error, place):
    """Return a checker diagnostic with the file name when the line belongs to a module."""
    line, _, rest = str(error).partition(":")
    return t("поза ядром", "outside core") + f", {place(int(line)) if line.isdigit() else line}:{rest}"


def hint(token):
    return f" ({t(*HINTS[token])})" if token in HINTS else ""


def load_grammar(path=os.path.join(ROOT, "language", "grammar.ebnf")):
    with open(path, encoding="utf-8") as source:
        text = re.sub(r"\(\*.*?\*\)", "", source.read(), flags=re.S)
    words = re.findall(r'"[^"]*"|\w+|[=.|\[\]{}()~+]', text)
    rules, at = {}, 0

    def choice():
        nonlocal at
        options = [sequence()]
        while words[at] == "|":
            at += 1
            options.append(sequence())
        return options[0] if len(options) == 1 else ("choice", options)

    def sequence():
        nonlocal at
        items = []
        while words[at] not in ("|", ".", ")", "]", "}"):
            items.append(element())
        return items[0] if len(items) == 1 else ("sequence", items)

    def element():
        nonlocal at
        word = words[at]
        at += 1
        if word.startswith('"'):
            return ("sign", word[1:-1])
        if word in ("~", "+"):
            return ("records", word == "+", element())
        if word in ("(", "[", "{"):
            inner = choice()
            at += 1
            return inner if word == "(" else ("option" if word == "[" else "repeat", inner)
        return ("kind", word) if word.isupper() else ("rule", word)

    while at < len(words):
        name = words[at]
        at += 2  # Name and "=".
        rules[name] = choice()
        at += 1  # "."
    return rules


class Parser:
    def __init__(self, text):
        self.rules = load_grammar()
        self.tokens = lex(text)
        self.memo = {}
        self.far, self.expected = 0, set()

    def missed(self, at, what):
        if at > self.far:
            self.far, self.expected = at, set()
        if at == self.far:
            self.expected.add(what)

    def match(self, node, at, records):
        """Return (next token, events), or None."""
        what = node[0]
        if what == "sign":
            if self.tokens[at][1] == node[1] and self.tokens[at][0] in ("sign", "NAME"):
                return at + 1, ()
            self.missed(at, repr(node[1]))
        elif what == "kind":
            kind, text = self.tokens[at][:2]
            if kind == node[1] and text not in KEYWORDS:
                return at + 1, ()
            self.missed(at, {"NAME": t("ім'я", "a name"), "STRING": t("рядок", "a string"), "NUMBER": t("число", "a number"),
                             "BYTE": "b'x'", "BYTES": 'b"..."'}[node[1]])
        elif what == "rule":
            return self.rule(node[1], at, records)
        elif what == "records":
            return self.match(node[2], at, node[1])
        elif what == "choice":
            for option in node[1]:
                found = self.match(option, at, records)
                if found:
                    return found
        elif what == "option":
            return self.match(node[1], at, records) or (at, ())
        elif what == "repeat":
            events = ()
            while True:
                found = self.match(node[1], at, records)
                if not found:
                    return at, events
                at, events = found[0], events + found[1]
        else:
            events = ()
            for item in node[1]:
                found = self.match(item, at, records)
                if not found:
                    return None
                at, events = found[0], events + found[1]
            return at, events
        return None

    def rule(self, name, at, records):
        if name == "record" and not records:
            return None
        key = name, at, records
        if key not in self.memo:
            found = self.match(self.rules[name], at, records)
            if found and name in ("def", "ref"):
                found = found[0], ((name, at),)
            self.memo[key] = found
        return self.memo[key]

    def refuse(self):
        _, text, line, column = self.tokens[self.far]
        refused_line = line
        advice = hint(text)
        before = [t[1] for t in self.tokens[max(0, self.far - 2):self.far]]
        if text == "(" and before[:1] == ["."]:
            advice = f" ({t(*METHODS)})"
        elif self.tokens[self.far][0] == "STRING":
            advice = f" ({t(*STRINGS)})"
        elif not advice and "';'" in self.expected and "','" not in self.expected:
            if text == "}":
                advice = t(" (наприкінці блоку бракує ';'; значення процедури повертай через return)",
                           " (';' is missing at the end of the block; return a function value with return)")
            else:
                advice = t(" (перед цим бракує ';')", " (';' is missing before this)")
        elif not advice and "'+='" in self.expected:
            advice = t(" (інструкція - це присвоєння або виклик; значення повертай через return)",
                       " (a statement is an assignment or a call; return a value with return)")
        elif not advice and text == "use":
            advice = t(" (use лише на верхньому рівні файлу, поза процедурами)",
                       " (use is allowed only at the top level of the file, outside functions)")
        elif not advice and text == "const":
            advice = t(" (const лише на верхньому рівні файлу чи в mod, не в процедурі)",
                       " (const is allowed only at the top level of the file or in mod, not inside functions)")
        elif not advice and "'let'" in self.expected and text in ("struct", "fn", "mod", "pub", "#"):
            advice = t(" (оголошення лише на верхньому рівні файлу, поза процедурами)",
                       " (declarations go only at the top level of the file, outside functions)")
        elif not advice and "'let'" in self.expected and text == "{":
            advice = t(" (вкладеного блоку нема: оголошуй змінні в тілі процедури)",
                       " (there are no nested blocks: declare variables in the procedure body)")
        elif not advice and "'let'" in self.expected and text == "else":
            advice = t(" (else лише після if)", " (else is allowed only after if)")
        elif not advice and "'fn'" in self.expected and "'const'" in self.expected \
                and text in ("let", "return", "println", "if", "while", "assert", "else"):
            advice = t(" (інструкції пишуть у тілі процедури, наприклад у fn main)",
                       " (statements go inside a function, for example fn main)")
        elif not advice and "'let'" in self.expected:
            advice = t(" (тут інструкція; значення повертай через return)",
                       " (a statement is expected here (return a value with return))")
        # An expression without return before "}": say what it must precede.
        start = self.far
        while start and self.tokens[start - 1][1] not in (";", "{", "}"):
            start -= 1
        if text == "}" and start < self.far and self.tokens[start][1] not in ("let", "return") \
                and not any(t_[1] in ("=", "+=", "-=", ":") for t_ in self.tokens[start:self.far]):
            _, first, line, column_ = self.tokens[start]
            advice += t(f" [напиши return перед {first!r}: рядок {line}, стовпець {column_}]",
                        f" [write return before {first!r}: line {line}, column {column_}]")
            line = refused_line
        known = habit(self.tokens, self.far, self.expected)
        if known:
            advice = f" ({known})"
        wanted = " ".join(sorted(self.expected)[:8])
        raise Outside(f"{line}: " + t(f"стовпець {column}: тут не можна {text!r}{advice}; чекали: {wanted}",
                                      f"column {column}: {text!r} is not allowed here{advice}; expected: {wanted}"))

    def program(self):
        found = self.rule("program", 0, True)
        if not found or self.tokens[found[0]][0] != "END":
            self.refuse()
        for at, (kind, text, line, column) in enumerate(self.tokens):
            if kind == "STRING":
                placeholders(text, line, column)
            # rustc would accept !5 and invert its bits, but the core has no bitwise operations.
            if text == "!" and self.tokens[at + 1][0] in ("NUMBER", "BYTE"):
                raise Outside(f"{line}: " + t(f"стовпець {column}: ! на числі перевертає біти, а бітових дій нема; ! пиши лише перед умовою",
                                              f"column {column}: ! on a number flips bits and there are no bit operations; use ! only on a condition"))
        names = {kind: [self.tokens[at] for k, at in found[1] if k == kind] for kind in ("def", "ref")}
        declared = {t[1] for t in names["def"]}
        for _, name, line, column in names["def"]:
            if name in KEPT:
                raise Outside(f"{line}: " + t(f"стовпець {column}: {name!r} - зарезервоване слово Rust: візьми інше ім'я",
                                              f"column {column}: {name!r} is a reserved Rust word: choose another name"))
            if name in SYSTEM:
                raise Outside(f"{line}: " + t(f"стовпець {column}: ім'я {name!r} належить модулю system",
                                              f"column {column}: name {name!r} belongs to module system"))
        for _, name, line, column in names["ref"]:
            if name not in declared | SYSTEM:
                if name == "assert":
                    raise Outside(f"{line}: " + t(f"стовпець {column}: assert - макрос: пиши assert!(condition);",
                                                  f"column {column}: assert is a macro: write assert!(condition);"))
                if name == "println":
                    raise Outside(f"{line}: " + t(f'стовпець {column}: println - макрос: пиши println!("текст", ...);',
                                                  f'column {column}: println is a macro: write println!("text", ...);'))
                if name in ("f32", "f64"):
                    raise Outside(f"{line}: " + t(f"стовпець {column}: типи з рухомою комою не підтримуються; числа за замовчуванням точні",
                                                  f"column {column}: floating-point types are not supported; numbers are exact by default"))
                if re.fullmatch(r"[ui](8|16|32|64|size)", name):
                    raise Outside(f"{line}: " + t(f"стовпець {column}: {name}::MAX та подібного нема: напиши число чи const",
                                                  f"column {column}: there is no {name}::MAX and the like: write the number or a const"))
                width = re.fullmatch(r"([ui]\d+)(_\w+)?", name)
                if width and narrow(f"bits_{width[1]}"):
                    kind = width[1]
                    how = f"mod bits_{kind}; use bits_{kind}::{name};"
                    raise Outside(f"{line}: " + t(f"стовпець {column}: ім'я {name!r} беруть з модуля: {how}",
                                                  f"column {column}: name {name!r} comes from a module: {how}"))
                raise Outside(f"{line}: " + t(
                    f"стовпець {column}: ім'я {name!r} не оголошене в цьому файлі "
                    "(std, Box, Vec у ядрі нема; оголоси своє або візьми масив фіксованої довжини)",
                    f"column {column}: name {name!r} is not declared in this file "
                    "(there is no std, Box or Vec; declare your own or use a fixed-length array)"))
        depth = 0
        for i, (_, text, _, _) in enumerate(self.tokens):
            depth += {"{": 1, "}": -1}.get(text, 0)
            if depth == 0 and text == "fn" and [t[1] for t in self.tokens[i + 1:i + 4]] == ["main", "(", ")"]:
                return
        raise Outside(t("1: стовпець 1: нема fn main()", "1: column 1: no fn main()"))


def describe():
    """Full language description built from the same sources as the checker."""
    def read(path):
        with open(path, encoding="utf-8") as source:
            return source.read().rstrip()

    english = t("", "en") == "en"
    grammar = read(os.path.join(ROOT, "language", "grammar.ebnf"))
    if english:
        grammar = ("(* \"x\" - a sign or word; NAME NUMBER STRING BYTE BYTES - kinds of token; [x] optional;\n"
                   "   {x} zero or more; | or (the first that fits); ~x no struct literal here; +x allowed again;\n"
                   "   def - declares a name; ref - uses a name that must be declared in the file. *)\n"
                   + re.sub(r"\A\(\*.*?\*\)\s*", "\n", grammar, flags=re.S))
    report = os.path.join(ROOT, "docs", "reference", "language.md" if english else "language.uk.md")
    out = [read(report), "", t("## Граматика", "## Grammar"), "", grammar, "",
           t("## Чого нема і як писати замість того", "## What is missing and what to write instead"), ""]
    out += [f"- {token}: {t(*advice)}" for token, advice in HINTS.items()]
    out += ["", t("## Як запускати", "## How to run"), "",
            t("python anu.py check програма.ану   - лише перевірити (друкує ok); стандартний ввід не читає.",
              "python anu.py check program.anu   - check only (prints ok); does not read standard input."),
            t("python anu.py програма.ану   - перевірити, зібрати, запустити; ввід - зі стандартного входу.",
              "python anu.py program.anu   - check, build, run; input comes from standard input."),
            t("python anu.py build програма.ану [файл]   - зібрати власним компілятором language/compiler.anu для Linux x86-64; уміє не всю мову.",
              "python anu.py build program.anu [file]   - build with our own compiler language/compiler.anu for Linux x86-64; not the whole language."),
            t("Коди виходу: 0 - гаразд, 1 - поза ядром, 2 - відмова компілятора, інше - зупинено під час роботи.",
              "Exit codes: 0 ok, 1 outside core, 2 compiler error, anything else - stopped while running."),
            t("Відмова «поза ядром, рядок N: стовпець M: ...» - від перевірника форми; "
              "інші помилки (типи, позики) - від компілятора.",
              "A refusal \"outside core, line N: column M: ...\" comes from the form checker; "
              "other errors (types, borrows) come from the compiler.")]
    out += ["", t("## Помилки компілятора й як написати правильно", "## Compiler errors and how to write it correctly"), ""]
    out += [f"- {t(what, en_what)}: {t(advice, en)}" for what, _, advice, en_what, en in ADVICE]
    out += ["", t("## Бібліотека (підключати: mod назва; use назва::ім'я;)", "## Library (use it: mod name; use name::item;)")]
    for path in sorted(glob.glob(os.path.join(ROOT, "lib", "*.anu"))):
        out += ["", "#### " + os.path.basename(path), "", read(path)]
    out += ["", t("## Приклади (кожен працює)", "## Examples (every one works)")]
    for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "0[1-8]-*.anu")) + glob.glob(os.path.join(ROOT, "tests", "core", "1*.anu"))):
        code = read(path)
        out += ["", "### " + os.path.basename(path), "", code]
    return "\n".join(out)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    sys.setrecursionlimit(20000)
    if len(sys.argv) != 2:
        sys.exit(t("виклик: core_check.py програма.anu   або   core_check.py --describe",
                   "usage: core_check.py program.anu   or   core_check.py --describe"))
    if sys.argv[1] == "--describe":
        print(describe())
        return
    place = str
    try:
        text, place = assemble(sys.argv[1])
        Parser(text).program()
    except Outside as error:
        print(refusal(error, place), file=sys.stderr)
        sys.exit(1)
    except RecursionError:
        print(t("поза ядром: надто глибока вкладеність", "outside core: nesting is too deep"), file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
