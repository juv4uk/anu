#!/usr/bin/env python3
"""Еталонний перевірник малого ядра Rattle.

Граматики в коді нема: її читано з hramatyka.ebnf. Понад граматику тут лише
три правила: кожне вжите ім'я оголошене у файлі; імена модуля systema зайняті;
на верхньому рівні є fn main().
"""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SYSTEM = {"systema", "read_stdin", "write_stdout", "u32_z_usize", "usize_z_u32"}  # єдині двері назовні: systema.rt
KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while",
}
TOKEN = re.compile(
    r"(?P<skip>\s+|//[^\n]*|/\*.*?\*/)"
    r"|(?P<BYTE>b'(?:\\(?:x[0-9a-fA-F]{2}|[ntr0\\'\"])|[ -&(-\[\]-~])')"
    r'|(?P<BYTES>b"(?:\\.|[^"\\])*")'
    r'|(?P<STRING>"(?:\\.|[^"\\])*")'
    r"|(?P<NUMBER>\d[\d_]*(?:[iu](?:8|16|32|64|size))?)"
    r"|(?P<NAME>[^\W\d]\w*)"
    r"|(?P<sign><<=|>>=|\.\.|::|->|==|!=|<=|>=|&&|\|\||<<|>>|\+=|-=|\*=|/=|%=|&=|\|=|\^=|[-+*/%&|^!<>=.,;:(){}\[\]#])",
    re.S,
)
# Чого нема в ядрі і як написати інакше. Ці самі рядки йдуть і у відмови, і в опис.
HINTS = {
    "*=": "пиши x = x * y;",
    "/=": "пиши x = x / y;",
    "%=": "пиши x = x % y;",
    "'": "один знак пиши b'x' (лише ASCII), рядків-значень нема",
    "Drop": "Drop не пиши; досить #[derive(Clone, Copy)] або нічого",
    "as": "пиши u64::from(x): лише в ширший тип, звуження нема",
    "for": "пиши while з лічильником",
    "loop": "пиши while з умовою",
    "break": "заведи прапорець bool і перевіряй його в умові while",
    "continue": "обгорни решту тіла циклу в if",
    "match": "пиши if / else if / else",
    "enum": "заведи константи: const NAZVA: u8 = 1;",
    "impl": "пиши звичайні процедури: fn f(x: &mut T)",
    "trait": "єдине узагальнення - процедурний параметр: f: fn(u32) -> u32",
    "unsafe": "unsafe у ядрі нема",
    "async": "async у ядрі нема",
    "static": "пиши const",
    "type": "псевдонімів типів нема; пиши тип повністю",
    "macro_rules": "власних макросів нема; пиши процедуру",
    "ensures": "пиши assert!(умова); на початку процедури чи перед return",
    "requires": "пиши assert!(умова); на початку процедури чи перед return",
    "!": "з макросів є лише println! і assert!(умова);",
    "|": "замикань і бітових дій нема; для процедури оголоси окрему fn",
}


METHODS = "методів нема: напиши процедуру і виклич f(x); довжина масиву [T; N] відома з типу - це N"
STRINGS = "рядків-значень нема; байти бери з *b-літерала, а текст друкуй systema::write_stdout з буфера [u8; 65536]"

# Помилки компіляторів: (про що це, що каже rustc або Rattle, як написати правильно).
# Перший збіг перемагає. Ті самі поради йдуть і в опис мови.
ADVICE = [
    ("зміна незмінної змінної", r"twice to immutable|isn't `mut` is assigned twice",
     "щоб змінювати, оголоси: let mut x = ...;"),
    ("процедура не завжди вертає значення", r"missing an `else`|found `\(\)`",
     "кожен шлях мусить кінчатися return: допиши return після if чи while"),
    ("масив проіндексовано не usize", r"cannot be indexed by|expected `usize`, found",
     "індекс масиву має тип usize: let i = 0usize;"),
    ("читання під час позики &mut", r"because it was mutably borrowed|read while it is mutably borrowed",
     "спершу збережи значення: let x = s.a; а тоді f(&mut s, x);"),
    ("дві позики &mut разом", r"mutable more than once|already borrowed",
     "спершу поклади результат в окрему змінну: let x = g(&s); а тоді f(&mut s, x);"),
    ("позика &mut від незмінної", r"as it is not declared as mutable|can't be borrowed as mutable",
     "щоб позичати як &mut, оголоси: let mut x = ...;"),
    ("вживання переданого значення", r"moved value|may have been moved",
     "значення вже передане; передавай &x або додай перед struct #[derive(Clone, Copy)]"),
    ("звуження чи зміна знаку через from", r"From<",
     "from лише в ширший тип (таблиця в розділі 5); між u32 та usize: systema::usize_z_u32 і systema::u32_z_usize"),
    ("число не вміщується в тип", r"literal out of range|number doesn't fit",
     "візьми ширший тип"),
    ("не та кількість аргументів", r"takes \d+ argument",
     "передай стільки аргументів, скільки параметрів у fn"),
    ("бракує полів запису", r"missing field|fields are missing",
     "задай усі поля: S { a: 1, b: 2 }"),
    ("невідоме поле", r"no field|has no visible field",
     "такого поля в struct нема: перевір ім'я"),
    ("приватне ім'я з модуля", r"is private",
     "допиши pub перед тим, що береш із модуля"),
    ("друк масиву чи запису", r"doesn't implement (`std::fmt::)?Display",
     "println! друкує лише числа й bool; текст друкуй systema::write_stdout(&buf, n), де buf: [u8; 65536]"),
    ("типи не збігаються", r"mismatched types|expected `[^`]+`, found `",
     "числові типи не змішуються: перетвори в ширший, наприклад u64::from(x)"),
]


def advise(message):
    return next((advice for _, pattern, advice in ADVICE if re.search(pattern, message)), "")


class Outside(Exception):
    pass


def lex(text):
    tokens, position, line, start = [], 0, 1, 0
    while position < len(text):
        match = TOKEN.match(text, position)
        if not match:
            raise Outside(f"{line}: знак {text[position]!r} не входить у ядро{hint(text[position])}")
        if match.lastgroup != "skip":
            tokens.append((match.lastgroup, match.group(), line, position - start + 1))
        newlines = match.group().count("\n")
        if newlines:
            line += newlines
            start = position + match.group().rindex("\n") + 1
        position = match.end()
    tokens.append(("END", "кінець файла", line, 1))
    return tokens


def assemble(path):
    """Текст програми разом із модулями з файлів і функція, що називає рядок його файлом.

    `mod chysla;` на початку рядка бере chysla.rt з теки програми, а коли там
    нема - з biblioteka/. Модуль дописується в кінець, тож рядки програми на місці.
    """
    with open(path, encoding="utf-8") as source:
        text = source.read().rstrip("\n") + "\n"
    places = []  # (рядок тексту, з якого починається файл модуля, назва файла)

    def take(match):
        name = match[1]
        found = [f for f in (os.path.join(os.path.dirname(os.path.abspath(path)), name + ".rt"),
                             os.path.join(HERE, "biblioteka", name + ".rt")) if os.path.isfile(f)]
        line = text.count("\n", 0, match.start()) + 1
        if not found or name in SYSTEM:
            raise Outside(f"{line}: нема файла {name}.rt ні поруч, ні в biblioteka/")
        with open(found[0], encoding="utf-8") as module:
            modules.append((name, module.read().rstrip("\n") + "\n"))
        return ""

    modules = []
    whole = re.sub(r"(?m)^mod (\w+);[ \t]*(?://.*)?$", take, text)
    for name, module in modules:
        whole += f"mod {name} {{\n"
        places.append((whole.count("\n") + 1, name + ".rt"))
        whole += module + "}\n"

    def place(line):
        for start, name in reversed(places):
            if line >= start:
                return f"{name}, рядок {line - start + 1}"
        return f"рядок {line}"

    return whole, place


def refusal(error, place):
    """Повідомлення перевірника з назвою файла, якщо рядок із модуля."""
    line, _, rest = str(error).partition(":")
    return f"поза ядром, {place(int(line)) if line.isdigit() else line}:{rest}"


def hint(token):
    return f" ({HINTS[token]})" if token in HINTS else ""


def load_grammar(path=os.path.join(HERE, "hramatyka.ebnf")):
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
        at += 2  # ім'я та "="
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
        """Повертає (наступна лексема, події) або None."""
        what = node[0]
        if what == "sign":
            if self.tokens[at][1] == node[1] and self.tokens[at][0] in ("sign", "NAME"):
                return at + 1, ()
            self.missed(at, repr(node[1]))
        elif what == "kind":
            kind, text = self.tokens[at][:2]
            if kind == node[1] and text not in KEYWORDS:
                return at + 1, ()
            self.missed(at, {"NAME": "ім'я", "STRING": "рядок", "NUMBER": "число", "BYTE": "b'x'", "BYTES": 'b"..."'}[node[1]])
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
        advice = hint(text)
        before = [t[1] for t in self.tokens[max(0, self.far - 2):self.far]]
        if text == "(" and before[:1] == ["."]:
            advice = f" ({METHODS})"
        elif self.tokens[self.far][0] == "STRING":
            advice = f" ({STRINGS})"
        elif not advice and "';'" in self.expected and "','" not in self.expected:
            if text == "}":
                advice = " (наприкінці блоку бракує ';'; значення процедури повертай через return)"
            else:
                advice = " (перед цим бракує ';')"
        elif not advice and "'+='" in self.expected:
            advice = " (інструкція - це присвоєння або виклик; значення повертай через return)"
        elif not advice and "'let'" in self.expected:
            advice = " (тут інструкція; значення повертай через return)"
        wanted = " ".join(sorted(self.expected)[:8])
        raise Outside(f"{line}: стовпець {column}: тут не можна {text!r}{advice}; чекали: {wanted}")

    def program(self):
        found = self.rule("program", 0, True)
        if not found or self.tokens[found[0]][0] != "END":
            self.refuse()
        names = {kind: [self.tokens[at] for k, at in found[1] if k == kind] for kind in ("def", "ref")}
        declared = {t[1] for t in names["def"]}
        for _, name, line, column in names["def"]:
            if name in SYSTEM:
                raise Outside(f"{line}: стовпець {column}: ім'я {name!r} належить модулю systema")
        for _, name, line, column in names["ref"]:
            if name not in declared | SYSTEM:
                raise Outside(f"{line}: стовпець {column}: ім'я {name!r} не оголошене в цьому файлі "
                              "(std, Box, Vec у ядрі нема; оголоси своє або візьми масив фіксованої довжини)")
        depth = 0
        for i, (_, text, _, _) in enumerate(self.tokens):
            depth += {"{": 1, "}": -1}.get(text, 0)
            if depth == 0 and text == "fn" and [t[1] for t in self.tokens[i + 1:i + 4]] == ["main", "(", ")"]:
                return
        raise Outside("1: стовпець 1: нема fn main()")


def describe():
    """Повний опис мови з тих самих даних, якими вона перевіряється."""
    def read(*parts):
        with open(os.path.join(HERE, *parts), encoding="utf-8") as source:
            return source.read().rstrip()

    out = [read("ZVIT.md"), "", "## Граматика", "", read("hramatyka.ebnf"), "",
           "## Чого нема і як писати замість того", ""]
    out += [f"- {token}: {advice}" for token, advice in HINTS.items()]
    out += ["", "## Як запускати", "",
            "python core.py програма.rt   - перевірити, зібрати, запустити; ввід - зі стандартного входу.",
            "Відмова «поза ядром, рядок N: стовпець M: ...» - від перевірника форми; "
            "інші помилки (типи, позики) - від компілятора."]
    out += ["", "## Помилки компілятора й як написати правильно", ""]
    out += [f"- {what}: {advice}" for what, _, advice in ADVICE]
    out += ["", "## Бібліотека (підключати: mod назва; use назва::ім'я;)"]
    for path in sorted(glob.glob(os.path.join(HERE, "biblioteka", "*.rt"))):
        out += ["", "#### " + os.path.basename(path), "", read(path)]
    out += ["", "## Приклади (кожен працює)"]
    for path in sorted(glob.glob(os.path.join(HERE, "core", "0[1-8]-*.rt")) + glob.glob(os.path.join(HERE, "core", "1*.rt"))):
        out += ["", "### " + os.path.basename(path), "", read(path)]
    return "\n".join(out)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    sys.setrecursionlimit(20000)
    if len(sys.argv) != 2:
        sys.exit("виклик: core_check.py програма.rt   або   core_check.py --opys")
    if sys.argv[1] == "--opys":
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
        print("поза ядром: надто глибока вкладеність", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
