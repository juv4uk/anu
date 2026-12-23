#!/usr/bin/env python3
"""Перевірник малого ядра Rattle: приймає лише те, що є в граматиці нижче.

    program = "#![dialect(Checked)]" {item}
    item    = [derive] ["pub"] (const | struct | fn | mod) | use
    derive  = "#[derive(" ("Clone"|"Copy"|"Drop") {"," ...} ")]"      (лише перед struct)
    const   = "const" name ":" type "=" expr ";"
    struct  = "struct" name "{" {["pub"] name ":" type ","} "}"
    fn      = "fn" name "(" [name ":" type {"," name ":" type}] ")" ["->" type] block
    mod     = "mod" name "{" {item} "}"
    use     = "use" name {"::" name} ";"
    type    = int | "bool" | name | "&" ["mut"] type | "[" type ";" expr "]"
            | "fn" "(" [type {"," type}] ")" ["->" type]
    block   = "{" {stmt} [expr] "}"
    stmt    = "let" ["mut"] name [":" type] "=" expr ";"
            | "while" expr block | "for" name "in" expr ".." expr block | if
            | "return" [expr] ";" | print | expr [assign expr] ";"
    if      = "if" expr block ["else" (if | block)]
    print   = "println!" "(" string {"," expr} ")" ";"
    expr    = двомісні дії над unary;  unary = ["-"|"!"|"*"|"&" ["mut"]] postfix
    postfix = primary {"(" args ")" | "." name | "[" expr "]"}
    primary = число | b"байти" | "true" | "false" | name {"::" name} [літерал запису]
            | "(" expr ")" | "[" expr (";" expr | {"," expr}) "]"

    int     = "i8" "i16" "i32" "i64" "isize" "u8" "u16" "u32" "u64" "usize"
    assign  = "=" "+=" "-=" "*=" "/=" "%=" "&=" "|=" "^=" "<<=" ">>="
    двомісні дії, від найслабших: "||"; "&&"; "==" "!=" "<" ">" "<=" ">=";
              "|"; "^"; "&"; "<<" ">>"; "+" "-"; "*" "/" "%"
    літерал запису = "{" [name [":" expr] {"," name [":" expr]} [","]] "}"
              (не в умові if, while, for)

Програма починається з fn main() без параметрів. У println! місце для значення
позначає {} або {ім'я}. Запис (struct) потребує #[derive(Drop)] чи
#[derive(Clone, Copy, Drop)], інакше не компілюється. Перетворення між типами
(as) немає. Переповнення, вихід за межі масиву й ділення на нуль зупиняють
програму з поясненням. Рекурсія дозволена.

Кожне ім'я мусить бути оголошене в цьому ж файлі, тож Box, Vec і std::
недосяжні. Типи тут не перевіряються: це робить компілятор.
"""
import glob
import os
import re
import sys

INTS = {s + w for s in "iu" for w in ("8", "16", "32", "64", "size")}
SYSTEM = {"systema", "chytaty"}  # єдині двері назовні: systema.rt
KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while",
}
BINARY = [["||"], ["&&"], ["==", "!=", "<", ">", "<=", ">="], ["|"], ["^"], ["&"], ["<<", ">>"],
          ["+", "-"], ["*", "/", "%"]]
ASSIGN = {"=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>="}
TOKEN = re.compile(
    r"(?P<skip>\s+|//[^\n]*|/\*.*?\*/)"
    r'|(?P<bytes>b"(?:\\.|[^"\\])*")'
    r'|(?P<string>"(?:\\.|[^"\\])*")'
    r"|(?P<number>\d[\d_]*(?:[iu](?:8|16|32|64|size))?)"
    r"|(?P<name>[^\W\d]\w*)"
    r"|(?P<sign><<=|>>=|\.\.|::|->|==|!=|<=|>=|&&|\|\||<<|>>|\+=|-=|\*=|/=|%=|&=|\|=|\^=|[-+*/%&|^!<>=.,;:(){}\[\]#])",
    re.S,
)


# Чого нема в ядрі і як написати інакше. Ці самі рядки йдуть і у відмови, і в опис.
HINTS = {
    "as": "перетворення типів нема; потрібне значення рахуй циклом у потрібному типі",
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
    "ensures": "контракти в ядрі нема: без доказів вони не перевіряються",
    "requires": "контракти в ядрі нема: перевір умову звичайним if",
    "!": "з макросів є лише println!",
    "|": "замикань нема; оголоси окрему fn і передай її ім'я",
}


class Outside(Exception):
    pass


def hint(token):
    return f" ({HINTS[token]})" if token in HINTS else ""


def describe():
    """Повний опис мови з тих самих даних, якими вона перевіряється."""
    here = os.path.dirname(os.path.abspath(__file__))
    out = ["# Мале ядро Rattle: мова про себе", "", "Підмножина мови Rattle. Перший рядок кожної програми:",
           "#![dialect(Checked)]", "", "## Граматика", "", __doc__.rstrip(), "",
           "## Чого нема і як писати замість того", ""]
    out += [f"- {token}: {advice}" for token, advice in HINTS.items()]
    out += ["- методи x.f(): напиши процедуру і виклич f(x)",
            "- std, Box, Vec та будь-які імена, не оголошені у файлі: є масиви фіксованої довжини", "",
            "## Читання вводу", "",
            "use systema::chytaty;",
            "fn chytaty(buf: &mut [u8; 65536]) -> usize  - читає весь ввід, повертає кількість байтів;",
            "ввід більший за буфер зупиняє програму. Модуль дописується сам, оголошувати його не треба.",
            "", "## Приклади (кожен працює)"]
    for path in sorted(glob.glob(os.path.join(here, "core", "0[1-8]-*.rt"))):
        with open(path, encoding="utf-8") as example:
            out += ["", "### " + os.path.basename(path), "", example.read().rstrip()]
    out += ["", "## Запуск", "",
            "core.sh програма.rt   - перевірити, зібрати й запустити",
            "core.sh --opys        - цей опис"]
    return "\n".join(out)


class Parser:
    def __init__(self, text):
        self.tokens = []
        position, line = 0, 1
        while position < len(text):
            match = TOKEN.match(text, position)
            if not match:
                raise Outside(f"{line}: знак {text[position]!r} не входить у ядро" + hint(text[position]))
            if match.lastgroup != "skip":
                self.tokens.append((match.lastgroup, match.group(), line))
            line += match.group().count("\n")
            position = match.end()
        self.tokens.append(("end", "кінець файла", line))
        self.at = 0
        self.declared = set(SYSTEM)
        self.used = []

    def peek(self):
        return self.tokens[self.at][1]

    def kind(self):
        return self.tokens[self.at][0]

    def fail(self, what):
        raise Outside(f"{self.tokens[self.at][2]}: {what}")

    def take(self, sign=None):
        token = self.peek()
        if sign is not None and token != sign:
            self.fail(f"чекали {sign!r}, а тут {token!r}" + hint(token))
        self.at += 1
        return token

    def eat(self, sign):
        if self.peek() == sign:
            self.at += 1
            return True
        return False

    def name(self):
        if self.kind() != "name" or self.peek() in KEYWORDS:
            self.fail(f"тут має бути ім'я, а не {self.peek()!r}" + hint(self.peek()))
        return self.take()

    def declare(self):
        name = self.name()
        if name in SYSTEM:
            self.fail(f"ім'я {name!r} належить модулю systema")
        self.declared.add(name)

    def use_name(self):
        line = self.tokens[self.at][2]
        self.used.append((self.name(), line))

    def program(self):
        for sign in ["#", "!", "[", "dialect", "(", "Checked", ")", "]"]:
            if self.peek() != sign:
                self.fail("перший рядок ядра: #![dialect(Checked)]")
            self.take()
        while self.kind() != "end":
            self.item()
        for name, line in self.used:
            if name not in self.declared:
                raise Outside(f"{line}: ім'я {name!r} не оголошене в цьому файлі "
                              "(std, Box, Vec у ядрі нема; оголоси своє або візьми масив фіксованої довжини)")

    def item(self):
        derived = self.peek() == "#"
        if derived:
            for sign in ["#", "[", "derive", "("]:
                self.take(sign)
            while True:
                if self.take() not in ("Clone", "Copy", "Drop"):
                    self.fail("у derive лише Clone, Copy, Drop")
                if not self.eat(","):
                    break
            self.take(")")
            self.take("]")
        public = self.eat("pub")
        word = self.peek()
        if derived and word != "struct":
            self.fail("derive лише перед struct")
        if word == "const":
            self.take()
            self.declare()
            self.take(":")
            self.type()
            self.take("=")
            self.expr()
            self.take(";")
        elif word == "struct":
            self.take()
            self.declare()
            self.take("{")
            while not self.eat("}"):
                self.eat("pub")
                self.name()
                self.take(":")
                self.type()
                if not self.eat(","):
                    self.take("}")
                    break
        elif word == "fn":
            self.take()
            self.declare()
            self.take("(")
            while not self.eat(")"):
                self.declare()
                self.take(":")
                self.type()
                if not self.eat(","):
                    self.take(")")
                    break
            if self.eat("->"):
                self.type()
            self.block()
        elif word == "mod":
            self.take()
            self.declare()
            self.take("{")
            while not self.eat("}"):
                self.item()
        elif word == "use" and not public:
            self.take()
            self.use_name()
            while self.eat("::"):
                self.use_name()
            self.take(";")
        else:
            self.fail(f"{word!r} не входить у ядро" + hint(word)
                      + "; на верхньому рівні можна const, struct, fn, mod, use")

    def type(self):
        if self.eat("&"):
            self.eat("mut")
            self.type()
        elif self.eat("["):
            self.type()
            self.take(";")
            self.expr()
            self.take("]")
        elif self.eat("fn"):
            self.take("(")
            while not self.eat(")"):
                self.type()
                if not self.eat(","):
                    self.take(")")
                    break
            if self.eat("->"):
                self.type()
        elif self.peek() in INTS or self.peek() == "bool":
            self.take()
        else:
            self.use_name()

    def block(self):
        self.take("{")
        while not self.eat("}"):
            word = self.peek()
            if word == "let":
                self.take()
                self.eat("mut")
                self.declare()
                if self.eat(":"):
                    self.type()
                self.take("=")
                self.expr()
                self.take(";")
            elif word == "while":
                self.take()
                self.expr(records=False)
                self.block()
            elif word == "for":
                self.take()
                self.declare()
                self.take("in")
                self.expr(records=False)
                self.take("..")
                self.expr(records=False)
                self.block()
            elif word == "if":
                self.condition()
            elif word == "return":
                self.take()
                if self.peek() != ";":
                    self.expr()
                self.take(";")
            elif word == "println" and self.tokens[self.at + 1][1] == "!":
                self.take()
                self.take("!")
                self.take("(")
                if self.kind() != "string":
                    self.fail("println! починається з рядка")
                self.take()
                while self.eat(","):
                    self.expr()
                self.take(")")
                self.take(";")
            else:
                self.expr()
                if self.peek() in ASSIGN:
                    self.take()
                    self.expr()
                if self.peek() != "}":
                    self.take(";")

    def condition(self):
        self.take("if")
        self.expr(records=False)
        self.block()
        if self.eat("else"):
            if self.peek() == "if":
                self.condition()
            else:
                self.block()

    def expr(self, level=0, records=True):
        if level == len(BINARY):
            self.unary(records)
            return
        self.expr(level + 1, records)
        while self.peek() in BINARY[level]:
            self.take()
            self.expr(level + 1, records)

    def unary(self, records):
        if self.peek() in ("-", "!", "*", "&"):
            if self.take() == "&":
                self.eat("mut")
            self.unary(records)
            return
        self.primary(records)
        while True:
            if self.eat("("):
                self.arguments(")")
            elif self.eat("["):
                self.expr()
                self.take("]")
            elif self.eat("."):
                self.name()
                if self.peek() == "(":
                    self.fail("виклик методу не входить у ядро: напиши процедуру і виклич f(x)")
            else:
                return

    def arguments(self, close):
        while not self.eat(close):
            self.expr()
            if not self.eat(","):
                self.take(close)
                return

    def primary(self, records):
        if self.kind() in ("number", "bytes") or self.peek() in ("true", "false"):
            self.take()
        elif self.eat("("):
            self.expr()
            self.take(")")
        elif self.eat("["):
            self.expr()
            if self.eat(";"):
                self.expr()
                self.take("]")
            elif self.eat(","):
                self.arguments("]")
            else:
                self.take("]")
        else:
            self.use_name()
            while self.eat("::"):
                self.use_name()
            if records and self.eat("{"):
                while not self.eat("}"):
                    self.name()
                    if self.eat(":"):
                        self.expr()
                    if not self.eat(","):
                        self.take("}")
                        break


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    if len(sys.argv) != 2:
        sys.exit("виклик: core_check.py програма.rt   або   core_check.py --opys")
    if sys.argv[1] == "--opys":
        print(describe())
        return
    try:
        with open(sys.argv[1], encoding="utf-8") as source:
            Parser(source.read()).program()
    except Outside as error:
        print(f"поза ядром, рядок {error}", file=sys.stderr)
        sys.exit(1)
    except RecursionError:
        print("поза ядром: надто глибока вкладеність", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
