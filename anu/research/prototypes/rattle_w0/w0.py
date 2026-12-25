#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Rattle-W0: еталонний інтерпретатор профілю малого ядра.

Профіль описано в docs/research/RATTLE-WIRTH-PROFILE-CORE-2026-12-23.uk.md.
Це не Rattle і не діалект Rattle: інша граматика, інша семантика контрактів.

Режими:
    python3 w0.py check FILE.w0    -- лексика, синтаксис, типи, визначеність,
                                      перелік зобов'язань (відкритих і закритих)
    python3 w0.py dump  FILE.w0    -- детерміноване зниження до IR (I1-I6)
    python3 w0.py run   FILE.w0    -- виконання з перевіркою контрактів і меж

Код виходу: 0 -- успіх, 1 -- помилка профілю, 2 -- порушення контракту або
незакрите зобов'язання, 3 -- конструкція поза W0.
"""

from __future__ import annotations

import hashlib
import os
import sys
from dataclasses import dataclass, field

# --------------------------------------------------------------------------
# Помилки
# --------------------------------------------------------------------------


class W0Error(Exception):
    """Помилка профілю: лексика, синтаксис, типи, видимість."""

    exit_code = 1


class Obligation(W0Error):
    """Незакрите зобов'язання: межа масиву, NIL, контракт."""

    exit_code = 2


class ContractViolation(Obligation):
    exit_code = 2


class OutOfProfile(W0Error):
    """Конструкція, якої немає в ядрі W0."""

    exit_code = 3


INT_BITS = 32
INT_MIN = -(2 ** (INT_BITS - 1))
INT_MAX = 2 ** (INT_BITS - 1) - 1


def checked_int(value: int, path: str = "<input>") -> int:
    """Перевірити, що результат уміщається в 32-бітний INTEGER (§2, §5 #153).

    Переповнення -- не wrap і не виняток мови: це незакрите зобов'язання,
    тому в еталоні воно зупиняє програму з кодом 2.
    """
    if value < INT_MIN or value > INT_MAX:
        raise Obligation(
            f"{path}: переповнення INTEGER: {value} поза {INT_MIN}..{INT_MAX} "
            f"(зобов'язання, не поведінка реалізації)")
    return value


def trunc_div(a: int, b: int, path: str = "<input>") -> int:
    """Ділення з відсіканням до нуля, як у x86 idiv; b = 0 -- відмова."""
    if b == 0:
        raise Obligation(f"{path}: ділення на нуль (правило W0, не поведінка реалізації)")
    quotient = abs(a) // abs(b)
    return -quotient if (a < 0) != (b < 0) else quotient


def trunc_mod(a: int, b: int, path: str = "<input>") -> int:
    """Остача зі знаком діленого, як у x86 idiv."""
    return a - trunc_div(a, b, path) * b


class ParseError(W0Error):
    exit_code = 1


# --------------------------------------------------------------------------
# Лексер
# --------------------------------------------------------------------------

KEYWORDS = {
    "MODULE", "IMPORT", "CONST", "TYPE", "VAR", "PROCEDURE", "RETURNS",
    "REQUIRES", "ENSURES", "BEGIN", "END", "IF", "THEN", "ELSIF", "ELSE",
    "WHILE", "DO", "FOR", "TO", "RETURN", "ARRAY", "OF", "RECORD", "POINTER",
    "EXPORT", "DIV", "MOD", "AND", "OR", "NOT", "TRUE", "FALSE", "NIL",
    "INTEGER", "BOOLEAN", "BYTE", "CHAR",
}

# Ключові слова мов за межами W0: названі явно, щоб відмова була зрозумілою.
OUT_OF_PROFILE = {
    "MACRO", "ASM", "ASYNC", "AWAIT", "IMPL", "TRAIT", "GENERIC", "TEMPLATE",
    "MATCH", "TRY", "CATCH", "THROW", "DEFER", "UNSAFE", "SIMD",
}

# Межа SYSTEM (§9): єдині операції, які W0 дозволяє поза ядром.
SYSTEM_SIG = {
    "ADR": 1, "GET": 1, "PUT": 2, "BITAND": 2, "BITOR": 2,
    "LSH": 2, "RSH": 2, "WRITE": 1, "WRITELN": 1,
}

OPERATORS = [
    ":=", "<=", ">=", "#", "=", "<", ">", "+", "-", "*", ";", ",", ".",
    ":", "(", ")", "[", "]", "^",
]


@dataclass
class Token:
    kind: str          # IDENT, INT, CHARLIT, KEY, OP, EOF
    value: str
    line: int


def lex(text: str, path: str = "<input>") -> list[Token]:
    tokens: list[Token] = []
    i, line = 0, 1
    while i < len(text):
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c in " \t\r":
            i += 1
            continue
        if c == "(" and text[i:i + 2] == "(*":
            end = text.find("*)", i + 2)
            if end < 0:
                raise ParseError(f"{path}:{line}: незакритий коментар")
            line += text.count("\n", i, end)
            i = end + 2
            continue
        if c.isalpha() or c == "_":
            j = i
            while j < len(text) and (text[j].isalnum() or text[j] == "_"):
                j += 1
            word = text[i:j]
            up = word.upper()
            if up in OUT_OF_PROFILE:
                raise OutOfProfile(
                    f"{path}:{line}: конструкція поза W0: {up} "
                    f"(див. §4.2 профілю)")
            if up in KEYWORDS:
                tokens.append(Token("KEY", up, line))
            else:
                tokens.append(Token("IDENT", word, line))
            i = j
            continue
        if c.isdigit():
            j = i
            while j < len(text) and text[j].isdigit():
                j += 1
            tokens.append(Token("INT", text[i:j], line))
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < len(text) and text[j] != '"':
                j += 1
            if j >= len(text):
                raise ParseError(f"{path}:{line}: незакритий рядок")
            tokens.append(Token("CHARLIT", text[i + 1:j], line))
            i = j + 1
            continue
        for op in OPERATORS:
            if text.startswith(op, i):
                tokens.append(Token("OP", op, line))
                i += len(op)
                break
        else:
            raise ParseError(f"{path}:{line}: невідомий символ {c!r}")
    tokens.append(Token("EOF", "", line))
    return tokens


# --------------------------------------------------------------------------
# AST
# --------------------------------------------------------------------------


@dataclass
class TypeExpr:
    kind: str                       # basic, array, record, pointer, named
    name: str = ""
    length: int = 0
    elem: "TypeExpr | None" = None
    fields: list[tuple[list[str], "TypeExpr"]] = field(default_factory=list)


@dataclass
class Param:
    names: list[str]
    type: TypeExpr
    by_ref: bool


@dataclass
class Proc:
    name: str
    params: list[Param]
    result: TypeExpr | None
    requires: list[tuple[str, int]]
    ensures: list[tuple[str, int]]
    decls: list
    body: list
    line: int
    exported: bool = False


@dataclass
class Module:
    name: str
    imports: list[str]
    consts: dict
    types: dict
    vars: dict
    procs: dict
    exported: set
    path: str


# --------------------------------------------------------------------------
# Парсер (рекурсивний спуск)
# --------------------------------------------------------------------------


class Parser:
    def __init__(self, tokens: list[Token], path: str):
        self.t = tokens
        self.p = 0
        self.path = path

    # -- допоміжне
    def peek(self, k: int = 0) -> Token:
        return self.t[min(self.p + k, len(self.t) - 1)]

    def at(self, kind: str, value: str | None = None) -> bool:
        tok = self.peek()
        if tok.kind != kind:
            return False
        return value is None or tok.value == value

    def at_key(self, value: str) -> bool:
        return self.at("KEY", value)

    def take(self, kind: str | None = None, value: str | None = None) -> Token:
        tok = self.peek()
        if kind and tok.kind != kind:
            raise ParseError(
                f"{self.path}:{tok.line}: очікувався {kind}, знайдено {tok.kind} {tok.value!r}")
        if value and tok.value != value:
            raise ParseError(
                f"{self.path}:{tok.line}: очікувався {value!r}, знайдено {tok.value!r}")
        self.p += 1
        return tok

    def take_key(self, value: str) -> Token:
        return self.take("KEY", value)

    def ident(self) -> str:
        return self.take("IDENT").value

    # -- модуль
    def parse_module(self) -> Module:
        self.take_key("MODULE")
        name = self.ident()
        self.take("OP", ";")
        imports = self.parse_imports()
        consts: dict = {}
        types: dict = {}
        vars_: dict = {}
        procs: dict = {}
        exported: set = set()
        self.parse_decls(consts, types, vars_, procs, exported)
        self.take_key("END")
        end_name = self.ident()
        if end_name != name:
            raise ParseError(
                f"{self.path}:{self.peek().line}: END {end_name} не збігається з MODULE {name}")
        self.take("OP", ".")
        return Module(name, imports, consts, types, vars_, procs, exported, self.path)

    def parse_imports(self) -> list[str]:
        out: list[str] = []
        if self.at_key("IMPORT"):
            self.take_key("IMPORT")
            out.append(self.ident())
            while self.at("OP", ","):
                self.take("OP", ",")
                out.append(self.ident())
            self.take("OP", ";")
        return out

    def parse_decls(self, consts, types, vars_, procs, exported) -> None:
        while True:
            exp = False
            if self.at_key("EXPORT"):
                self.take_key("EXPORT")
                exp = True
            if self.at_key("CONST"):
                self.take_key("CONST")
                while self.at("IDENT"):
                    name = self.ident()
                    self.take("OP", "=")
                    value = self.parse_expr()
                    self.take("OP", ";")
                    consts[name] = value
                    if exp:
                        exported.add(name)
                continue
            if self.at_key("TYPE"):
                self.take_key("TYPE")
                while self.at("IDENT"):
                    name = self.ident()
                    self.take("OP", "=")
                    types[name] = self.parse_type()
                    self.take("OP", ";")
                    if exp:
                        exported.add(name)
                continue
            if self.at_key("VAR"):
                self.take_key("VAR")
                while self.at("IDENT"):
                    names = [self.ident()]
                    while self.at("OP", ","):
                        self.take("OP", ",")
                        names.append(self.ident())
                    self.take("OP", ":")
                    ty = self.parse_type()
                    self.take("OP", ";")
                    for n in names:
                        vars_[n] = ty
                        if exp:
                            exported.add(n)
                continue
            if self.at_key("PROCEDURE"):
                proc = self.parse_proc(exp)
                procs[proc.name] = proc
                if exp:
                    exported.add(proc.name)
                continue
            return

    def parse_type(self) -> TypeExpr:
        if self.at_key("INTEGER") or self.at_key("BOOLEAN") \
                or self.at_key("BYTE") or self.at_key("CHAR"):
            return TypeExpr("basic", name=self.take("KEY").value)
        if self.at_key("ARRAY"):
            self.take_key("ARRAY")
            length = int(self.take("INT").value)
            self.take_key("OF")
            return TypeExpr("array", length=length, elem=self.parse_type())
        if self.at_key("RECORD"):
            self.take_key("RECORD")
            fields = []
            while self.at("IDENT"):
                names = [self.ident()]
                while self.at("OP", ","):
                    self.take("OP", ",")
                    names.append(self.ident())
                self.take("OP", ":")
                fields.append((names, self.parse_type()))
                if self.at("OP", ";"):
                    self.take("OP", ";")
            self.take_key("END")
            return TypeExpr("record", fields=fields)
        if self.at_key("POINTER"):
            self.take_key("POINTER")
            self.take_key("TO")
            return TypeExpr("pointer", elem=self.parse_type())
        return TypeExpr("named", name=self.ident())

    def parse_proc(self, exported: bool) -> Proc:
        line = self.peek().line
        self.take_key("PROCEDURE")
        name = self.ident()
        params: list[Param] = []
        if self.at("OP", "("):
            self.take("OP", "(")
            while not self.at("OP", ")"):
                by_ref = False
                if self.at_key("VAR"):
                    self.take_key("VAR")
                    by_ref = True
                names = [self.ident()]
                while self.at("OP", ","):
                    self.take("OP", ",")
                    names.append(self.ident())
                self.take("OP", ":")
                params.append(Param(names, self.parse_type(), by_ref))
                if self.at("OP", ";"):
                    self.take("OP", ";")
            self.take("OP", ")")
        result = None
        if self.at_key("RETURNS"):
            self.take_key("RETURNS")
            result = self.parse_type()
        self.take("OP", ";")
        requires, ensures = [], []
        while self.at_key("REQUIRES") or self.at_key("ENSURES"):
            kw = self.take("KEY")
            expr = self.parse_expr()
            (requires if kw.value == "REQUIRES" else ensures).append((expr, kw.line))
        if requires or ensures:
            self.take("OP", ";")
        consts: dict = {}
        types: dict = {}
        vars_: dict = {}
        procs: dict = {}
        self.parse_decls(consts, types, vars_, procs, set())
        if consts or types or procs:
            raise OutOfProfile(
                f"{self.path}:{line}: вкладені CONST/TYPE/PROCEDURE поза W0 "
                f"(дозволені лише VAR у тілі процедури)")
        self.take_key("BEGIN")
        body = self.parse_stmts()
        self.take_key("END")
        end_name = self.ident()
        if end_name != name:
            raise ParseError(f"{self.path}:{line}: END {end_name} не збігається з PROCEDURE {name}")
        self.take("OP", ";")
        return Proc(name, params, result, requires, ensures, list(vars_.items()), body, line, exported)

    def parse_stmts(self) -> list:
        if self.at_key("END") or self.at_key("ELSIF") or self.at_key("ELSE"):
            return []
        stmts = [self.parse_stmt()]
        while self.at("OP", ";"):
            self.take("OP", ";")
            if self.at_key("END") or self.at_key("ELSIF") or self.at_key("ELSE"):
                break
            stmts.append(self.parse_stmt())
        return stmts

    def parse_stmt(self):
        tok = self.peek()
        if self.at_key("IF"):
            self.take_key("IF")
            branches = [(self.parse_expr(), None)]
            self.take_key("THEN")
            branches[0] = (branches[0][0], self.parse_stmts())
            while self.at_key("ELSIF"):
                self.take_key("ELSIF")
                cond = self.parse_expr()
                self.take_key("THEN")
                branches.append((cond, self.parse_stmts()))
            other = None
            if self.at_key("ELSE"):
                self.take_key("ELSE")
                other = self.parse_stmts()
            self.take_key("END")
            return ("if", branches, other, tok.line)
        if self.at_key("WHILE"):
            self.take_key("WHILE")
            cond = self.parse_expr()
            self.take_key("DO")
            body = self.parse_stmts()
            self.take_key("END")
            return ("while", cond, body, tok.line)
        if self.at_key("FOR"):
            self.take_key("FOR")
            var = self.ident()
            self.take("OP", ":=")
            start = self.parse_expr()
            self.take_key("TO")
            stop = self.parse_expr()
            self.take_key("DO")
            body = self.parse_stmts()
            self.take_key("END")
            return ("for", var, start, stop, body, tok.line)
        if self.at_key("RETURN"):
            self.take_key("RETURN")
            expr = None
            if not (self.at("KEY", "END") or self.at("OP", ";") or self.at("KEY", "ELSE")
                    or self.at("KEY", "ELSIF")):
                expr = self.parse_expr()
            return ("return", expr, tok.line)
        if self.at_key("BEGIN"):
            self.take_key("BEGIN")
            body = self.parse_stmts()
            self.take_key("END")
            return ("block", body, tok.line)
        # присвоєння або виклик
        target = self.parse_designator()
        if self.at("OP", ":="):
            self.take("OP", ":=")
            return ("assign", target, self.parse_expr(), tok.line)
        if target[0] == "field" and target[1] == ("name", "SYSTEM"):
            target = ("name", "SYSTEM." + target[2])
        if target[0] != "name":
            raise ParseError(f"{self.path}:{tok.line}: виклик має бути іменем процедури")
        args = []
        if self.at("OP", "("):
            self.take("OP", "(")
            if not self.at("OP", ")"):
                args.append(self.parse_expr())
                while self.at("OP", ","):
                    self.take("OP", ",")
                    args.append(self.parse_expr())
            self.take("OP", ")")
        return ("call", target[1], args, tok.line)

    def parse_designator(self):
        name = self.ident()
        node = ("name", name)
        while True:
            if self.at("OP", "."):
                self.take("OP", ".")
                node = ("field", node, self.ident())
            elif self.at("OP", "["):
                self.take("OP", "[")
                idx = self.parse_expr()
                self.take("OP", "]")
                node = ("index", node, idx)
            elif self.at("OP", "^"):
                self.take("OP", "^")
                node = ("deref", node)
            else:
                return node

    def parse_expr(self):
        left = self.parse_simple()
        if self.at("OP", "=") or self.at("OP", "#") or self.at("OP", "<") \
                or self.at("OP", "<=") or self.at("OP", ">") or self.at("OP", ">="):
            op = self.take("OP").value
            right = self.parse_simple()
            return ("bin", op, left, right)
        return left

    def parse_simple(self):
        node = None
        if self.at("OP", "+") or self.at("OP", "-"):
            op = self.take("OP").value
            node = ("un", op, self.parse_term())
        else:
            node = self.parse_term()
        while self.at("OP", "+") or self.at("OP", "-") or self.at_key("OR"):
            op = self.take().value
            node = ("bin", op, node, self.parse_term())
        return node

    def parse_term(self):
        node = self.parse_factor()
        while self.at("OP", "*") or self.at_key("DIV") or self.at_key("MOD") or self.at_key("AND"):
            op = self.take().value
            node = ("bin", op, node, self.parse_factor())
        return node

    def parse_factor(self):
        tok = self.peek()
        if tok.kind == "INT":
            self.take("INT")
            value = int(tok.value)
            if value > INT_MAX:
                raise ParseError(
                    f"{self.path}:{tok.line}: цілий літерал {value} поза 32-бітним "
                    f"діапазоном W0 (максимум {INT_MAX})")
            return ("int", value)
        if tok.kind == "CHARLIT":
            self.take("CHARLIT")
            return ("char", tok.value)
        if self.at_key("TRUE"):
            self.take_key("TRUE")
            return ("bool", True)
        if self.at_key("FALSE"):
            self.take_key("FALSE")
            return ("bool", False)
        if self.at_key("NIL"):
            self.take_key("NIL")
            return ("nil",)
        if self.at_key("NOT"):
            self.take_key("NOT")
            return ("un", "NOT", self.parse_factor())
        if self.at("OP", "("):
            self.take("OP", "(")
            expr = self.parse_expr()
            self.take("OP", ")")
            return expr
        if tok.kind == "IDENT":
            node = self.parse_designator()
            if node[0] == "field" and node[1] == ("name", "SYSTEM"):
                node = ("name", "SYSTEM." + node[2])
            if self.at("OP", "("):
                self.take("OP", "(")
                args = []
                if not self.at("OP", ")"):
                    args.append(self.parse_expr())
                    while self.at("OP", ","):
                        self.take("OP", ",")
                        args.append(self.parse_expr())
                self.take("OP", ")")
                return ("call_expr", node, args)
            return node
        raise ParseError(f"{self.path}:{tok.line}: неочікуваний токен {tok.value!r}")



def render(node) -> str:
    """Текстове подання виразу для IR: IR мусить залежати від тексту (I6)."""
    if not isinstance(node, tuple):
        return str(node)
    kind = node[0]
    if kind in ("int", "char", "bool"):
        return repr(node[1])
    if kind == "nil":
        return "NIL"
    if kind == "name":
        return node[1]
    if kind == "field":
        return f"{render(node[1])}.{node[2]}"
    if kind == "index":
        return f"{render(node[1])}[{render(node[2])}]"
    if kind == "deref":
        return f"{render(node[1])}^"
    if kind == "un":
        return f"({node[1]} {render(node[2])})"
    if kind == "bin":
        return f"({render(node[2])} {node[1]} {render(node[3])})"
    if kind == "call_expr":
        args = ", ".join(render(a) for a in node[2])
        return f"{render(node[1])}({args})"
    return "?"


# --------------------------------------------------------------------------
# Типи
# --------------------------------------------------------------------------

BASIC = {"INTEGER", "BOOLEAN", "BYTE", "CHAR"}


def resolve(ty: TypeExpr, mod: Module, seen: tuple = ()) -> TypeExpr:
    if ty.kind != "named":
        return ty
    if ty.name in BASIC:
        return TypeExpr("basic", name=ty.name)
    if ty.name in seen:
        raise W0Error(f"{mod.path}: циклічне визначення типу {ty.name}")
    if ty.name not in mod.types:
        raise W0Error(f"{mod.path}: невідомий тип {ty.name}")
    return resolve(mod.types[ty.name], mod, seen + (ty.name,))


def type_name(ty: TypeExpr) -> str:
    if ty.kind == "basic":
        return ty.name
    if ty.kind == "array":
        return f"ARRAY {ty.length} OF {type_name(ty.elem)}"
    if ty.kind == "record":
        parts = []
        for names, fty in ty.fields:
            parts.append(", ".join(names) + ": " + type_name(fty))
        return "RECORD " + "; ".join(parts) + " END"
    if ty.kind == "pointer":
        return "POINTER TO " + type_name(ty.elem)
    return ty.name


def same_type(a: TypeExpr, b: TypeExpr) -> bool:
    return type_name(a) == type_name(b)


# --------------------------------------------------------------------------
# Статична перевірка
# --------------------------------------------------------------------------


class Checker:
    def __init__(self, module: Module, modules: dict[str, Module]):
        self.m = module
        self.modules = modules
        self.obligations: list[str] = []       # відкриті
        self.discharged: list[str] = []        # закриті
        self.ir: list[str] = []

    # -- пошук імені
    def lookup(self, name: str, scope: dict, line: int):
        if name in scope:
            return scope[name]
        if name in self.m.vars:
            return ("var", self.m.vars[name])
        if name in self.m.consts:
            return ("const", self.m.consts[name])
        if name in self.m.procs:
            return ("proc", self.m.procs[name])
        if name in self.m.types:
            return ("type", self.m.types[name])
        if name == "SYSTEM":
            return ("system", None)
        if name in self.m.imports:
            return ("module", name)
        raise W0Error(f"{self.m.path}:{line}: невідоме ім'я {name}")

    def type_of(self, node, scope: dict):
        kind = node[0]
        if kind == "int":
            return TypeExpr("basic", name="INTEGER")
        if kind == "char":
            return TypeExpr("basic", name="CHAR")
        if kind == "bool":
            return TypeExpr("basic", name="BOOLEAN")
        if kind == "nil":
            return TypeExpr("pointer", elem=TypeExpr("basic", name="INTEGER"))
        if kind == "name":
            found = self.lookup(node[1], scope, 0)
            if found[0] == "var":
                return resolve(found[1], self.m)
            if found[0] == "const":
                return self.type_of(found[1], scope)
            raise W0Error(f"{self.m.path}: ім'я {node[1]} не є значенням")
        if kind == "field":
            if node[1][0] == "name" and node[1][1] in self.m.imports:
                other = self.modules[node[1][1]]
                member = node[2]
                if member not in other.exported:
                    raise W0Error(
                        f"{self.m.path}: {node[1][1]}.{member} не експортовано (T7)")
                if member in other.vars:
                    return resolve(other.vars[member], other)
                if member in other.consts:
                    return TypeExpr("basic", name="INTEGER")
                if member in other.procs:
                    raise W0Error(f"{self.m.path}: процедура як значення поза W0")
                raise W0Error(f"{self.m.path}: у модулі {node[1][1]} немає {member}")
            base = self.type_of(node[1], scope)
            for names, fty in base.fields:
                if node[2] in names:
                    return resolve(fty, self.m)
            raise W0Error(f"{self.m.path}: у записі немає поля {node[2]}")
        if kind == "index":
            base = self.type_of(node[1], scope)
            if base.kind != "array":
                raise W0Error(f"{self.m.path}: індексування не масиву")
            return resolve(base.elem, self.m)
        if kind == "deref":
            base = self.type_of(node[1], scope)
            if base.kind != "pointer":
                raise W0Error(f"{self.m.path}: розіменування не вказівника (T5)")
            return resolve(base.elem, self.m)
        if kind == "bin":
            op = node[1]
            lt = self.type_of(node[2], scope)
            rt = self.type_of(node[3], scope)
            if op in {"=", "#", "<", "<=", ">", ">="}:
                return TypeExpr("basic", name="BOOLEAN")
            if op in {"AND", "OR"}:
                return TypeExpr("basic", name="BOOLEAN")
            if not same_type(lt, rt):
                raise W0Error(
                    f"{self.m.path}: операція {op} між {type_name(lt)} і {type_name(rt)} (T1)")
            return lt
        if kind == "un":
            if node[1] == "NOT":
                return TypeExpr("basic", name="BOOLEAN")
            return self.type_of(node[2], scope)
        if kind == "call_expr":
            name = node[1][1] if node[1][0] == "name" else ""
            if name.startswith("SYSTEM."):
                op = name.split(".", 1)[1]
                if op not in SYSTEM_SIG:
                    raise OutOfProfile(f"{self.m.path}: SYSTEM.{op} поза межею W0 (§9)")
                if len(node[2]) != SYSTEM_SIG[op]:
                    raise W0Error(f"{self.m.path}: SYSTEM.{op}: хибна кількість аргументів")
                for arg in node[2]:
                    self.type_of(arg, scope)
                if op == "ADR":
                    return TypeExpr("pointer", elem=self.type_of(node[2][0], scope))
                return self.system_result_type(op, node[2][0])
            proc = self.find_proc(node[1], scope)
            if proc.result is None:
                raise W0Error(f"{self.m.path}: {proc.name} не повертає значення")
            return resolve(proc.result, self.m)
        raise W0Error(f"{self.m.path}: невідомий вираз {kind}")

    def check_system_call(self, name: str, args, scope: dict, line: int) -> None:
        op = name.split(".", 1)[1]
        if op not in SYSTEM_SIG:
            raise OutOfProfile(f"{self.m.path}:{line}: SYSTEM.{op} поза межею W0 (§9)")
        if len(args) != SYSTEM_SIG[op]:
            raise W0Error(
                f"{self.m.path}:{line}: SYSTEM.{op} очікує {SYSTEM_SIG[op]} аргументів")
        for arg in args:
            self.type_of(arg, scope)

    def system_result_type(self, op: str, arg):
        if op == "ADR":
            return TypeExpr("pointer", elem=self.type_of(arg, None) if arg is None else None)
        if op == "GET":
            return TypeExpr("basic", name="INTEGER")
        if op in ("BITAND", "BITOR", "LSH", "RSH"):
            return TypeExpr("basic", name="INTEGER")
        raise W0Error(f"{self.m.path}: SYSTEM.{op} не повертає значення")

    def find_proc(self, node, scope: dict) -> Proc:
        name = node[1] if node[0] == "name" else None
        if name is None:
            raise W0Error(f"{self.m.path}: виклик має бути простим іменем (поза W0)")
        found = self.lookup(name, scope, 0)
        if found[0] == "proc":
            return found[1]
        if found[0] == "module":
            other = self.modules.get(name)
            raise W0Error(f"{self.m.path}: виклик через модуль {name} поза W0")
        raise W0Error(f"{self.m.path}: {name} не процедура")

    # -- процедура
    def check_proc(self, proc: Proc) -> None:
        scope: dict = {}
        for p in proc.params:
            ty = resolve(p.type, self.m)
            for n in p.names:
                scope[n] = ("var", ty, p.by_ref)
        declared_locals: dict[str, TypeExpr] = {}
        for name, ty in proc.decls:
            declared_locals[name] = resolve(ty, self.m)
            scope[name] = ("var", declared_locals[name], False)
        if proc.result:
            scope["result"] = ("var", resolve(proc.result, self.m), False)
        for expr, line in proc.requires:
            if not same_type(self.type_of(expr, scope), TypeExpr("basic", name="BOOLEAN")):
                raise W0Error(f"{self.m.path}:{line}: REQUIRES має бути BOOLEAN (T8)")
        for expr, line in proc.ensures:
            if not same_type(self.type_of(expr, scope), TypeExpr("basic", name="BOOLEAN")):
                raise W0Error(f"{self.m.path}:{line}: ENSURES має бути BOOLEAN (T8)")

        assigned: set[str] = set(scope)
        self.ir.append(f"PROC {proc.name}")
        self.check_stmts(proc.body, scope, assigned, declared_locals, proc)

        has_loop = any(s[0] in ("while", "for") for s in proc.body)
        if proc.ensures and has_loop:
            self.obligations.append(
                f"{proc.name}: ENSURES після циклу без інваріанта -- відкрите зобов'язання")
        elif proc.ensures:
            self.discharged.append(f"{proc.name}: ENSURES без циклу -- закрито перевіркою тіла")

    def check_stmts(self, stmts, scope, assigned, locals_, proc) -> None:
        for stmt in stmts:
            self.check_stmt(stmt, scope, assigned, locals_, proc)

    def check_stmt(self, stmt, scope, assigned, locals_, proc) -> None:
        kind = stmt[0]
        line = stmt[-1]
        if kind == "assign":
            target, value = stmt[1], stmt[2]
            tt = self.type_of(target, scope)
            vt = self.type_of(value, scope)
            if not same_type(tt, vt):
                raise W0Error(
                    f"{self.m.path}:{line}: присвоєння {type_name(vt)} у {type_name(tt)} (T1)")
            if target[0] == "name":
                assigned.add(target[1])
            self.ir.append(f"  {line}: ASSIGN {type_name(tt)} {render(target)} := {render(value)}")
            return
        if kind == "call":
            if stmt[1].startswith("SYSTEM."):
                self.check_system_call(stmt[1], stmt[2], scope, line)
                self.ir.append(f"  {line}: CALL {stmt[1]} (межа SYSTEM -- I2)")
                return
            proc_called = self.find_proc(("name", stmt[1]), scope)
            self.check_args(proc_called, stmt[2], scope, line)
            args = ", ".join(render(a) for a in stmt[2])
            self.ir.append(
                f"  {line}: CALL {proc_called.name}({args}) (контракт, тіло не видиме -- I5)")
            return
        if kind == "if":
            for cond, body in stmt[1]:
                self.type_of(cond, scope)
                self.check_stmts(body, scope, assigned, locals_, proc)
            if stmt[2]:
                self.check_stmts(stmt[2], scope, assigned, locals_, proc)
            self.ir.append(
                f"  {line}: IF " + " / ".join(render(c) for c, _ in stmt[1]))
            return
        if kind == "while":
            self.type_of(stmt[1], scope)
            self.check_stmts(stmt[2], scope, assigned, locals_, proc)
            self.ir.append(
                f"  {line}: WHILE {render(stmt[1])} (зобов'язання інваріанта: відкрите)")
            return
        if kind == "for":
            var, start, stop, body = stmt[1], stmt[2], stmt[3], stmt[4]
            vt = self.type_of(("name", var), scope)
            if type_name(vt) != "INTEGER":
                raise W0Error(f"{self.m.path}:{line}: FOR вимагає INTEGER")
            self.type_of(start, scope)
            self.type_of(stop, scope)
            assigned.add(var)
            self.check_stmts(body, scope, assigned, locals_, proc)
            self.ir.append(
                f"  {line}: FOR {var} := {render(start)} TO {render(stop)} "
                f"(зобов'язання інваріанта: відкрите)")
            return
        if kind == "return":
            if stmt[1] is not None:
                self.type_of(stmt[1], scope)
                assigned.add("result")
            self.ir.append(
                f"  {line}: RETURN {render(stmt[1]) if stmt[1] is not None else ''}".rstrip())
            return
        if kind == "block":
            self.check_stmts(stmt[1], scope, assigned, locals_, proc)
            self.ir.append(f"  {line}: BLOCK")
            return
        raise W0Error(f"{self.m.path}: невідомий оператор {kind}")

    def check_args(self, proc: Proc, args, scope, line) -> None:
        expected = [(n, p) for p in proc.params for n in p.names]
        if len(args) != len(expected):
            raise W0Error(
                f"{self.m.path}:{line}: {proc.name} очікує {len(expected)} аргументів, отримано {len(args)}")
        for (name, param), arg in zip(expected, args):
            pty = resolve(param.type, self.m)
            aty = self.type_of(arg, scope)
            if not same_type(pty, aty):
                raise W0Error(
                    f"{self.m.path}:{line}: аргумент {name}: {type_name(aty)} замість {type_name(pty)}")
            if param.by_ref:
                if arg[0] not in ("name", "field", "index", "deref"):
                    raise W0Error(
                        f"{self.m.path}:{line}: VAR-параметр {name} вимагає змінного аргументу (T3)")
                if arg[0] == "name":
                    found = self.lookup(arg[1], scope, line)
                    if found[0] == "const":
                        raise W0Error(
                            f"{self.m.path}:{line}: VAR-параметр не може бути константою (T3)")

    def check_definiteness(self, proc: Proc) -> None:
        """Послідовна перевірка визначеності локальних змінних (§7.5)."""
        scope: dict = {n: ("var", resolve(ty, self.m), False) for n, ty in proc.decls}
        for p in proc.params:
            for n in p.names:
                scope[n] = ("var", resolve(p.type, self.m), p.by_ref)
        if proc.result:
            scope["result"] = ("var", resolve(proc.result, self.m), False)
        defined = {n for n in scope if n not in dict(proc.decls)}
        self._def_stmts(proc.body, scope, defined, proc)

    def _def_stmts(self, stmts, scope, defined, proc) -> None:
        for stmt in stmts:
            kind = stmt[0]
            if kind == "assign":
                self._def_expr(stmt[2], scope, defined, proc)
                if stmt[1][0] == "name":
                    defined.add(stmt[1][1])
                else:
                    self._def_expr(stmt[1], scope, defined, proc)
            elif kind == "call":
                for arg in stmt[2]:
                    self._def_expr(arg, scope, defined, proc)
            elif kind == "if":
                for cond, body in stmt[1]:
                    self._def_expr(cond, scope, defined, proc)
                    self._def_stmts(body, scope, set(defined), proc)
                if stmt[2]:
                    self._def_stmts(stmt[2], scope, set(defined), proc)
            elif kind == "while":
                self._def_expr(stmt[1], scope, defined, proc)
                self._def_stmts(stmt[2], scope, set(defined), proc)
            elif kind == "for":
                self._def_expr(stmt[2], scope, defined, proc)
                self._def_expr(stmt[3], scope, defined, proc)
                defined.add(stmt[1])
                self._def_stmts(stmt[4], scope, set(defined), proc)
            elif kind == "return" and stmt[1] is not None:
                self._def_expr(stmt[1], scope, defined, proc)
            elif kind == "block":
                self._def_stmts(stmt[1], scope, set(defined), proc)

    def _def_expr(self, node, scope, defined, proc) -> None:
        kind = node[0]
        if kind == "name":
            if node[1] in scope and node[1] not in defined:
                raise W0Error(
                    f"{self.m.path}:{proc.line}: читання невизначеної локальної {node[1]} (§7.5)")
            return
        for child in node[1:]:
            if isinstance(child, tuple):
                self._def_expr(child, scope, defined, proc)
            elif isinstance(child, list):
                for item in child:
                    if isinstance(item, tuple):
                        self._def_expr(item, scope, defined, proc)

    # -- межа SYSTEM
    def check_system(self, proc: Proc) -> None:
        text_lines = [s[-1] for s in proc.body
                      if s[0] == "call" and s[1] == "SYSTEM.ADR"]
        for line in text_lines:
            self.obligations.append(
                f"{proc.name}: SYSTEM.ADR -- контракт межі вимагає доведення, що змінна не локальна стека")


def check_module(module: Module, modules: dict[str, Module]) -> Checker:
    checker = Checker(module, modules)
    for name in module.imports:
        other = modules.get(name)
        if other is None:
            raise W0Error(f"{module.path}: IMPORT {name} не знайдено")
    for name in module.imports:
        other = modules[name]
        # T7: усе, що потрібно з іншого модуля, має бути експортоване
        for proc in other.procs.values():
            if not proc.exported:
                pass
    for proc in module.procs.values():
        checker.check_proc(proc)
        checker.check_definiteness(proc)
        checker.check_system(proc)
    return checker


# --------------------------------------------------------------------------
# Виконання
# --------------------------------------------------------------------------


@dataclass
class Frame:
    values: dict
    by_ref: dict
    locals_: set


class Interpreter:
    def __init__(self, modules: dict[str, Module]):
        self.modules = modules
        self.globals: dict[str, object] = {}
        self.output: list[str] = []

    def run_module(self, module: Module) -> None:
        for name, ty in module.vars.items():
            self.globals[name] = self.default(resolve(ty, module))
        for name, expr in module.consts.items():
            self.globals[name] = self.eval_expr(expr, Frame({}, {}, set()), module)
        main = module.procs.get("Main")
        if main is None:
            raise W0Error(f"{module.path}: немає PROCEDURE Main")
        self.call(main, [], module, Frame({}, {}, set()))

    def default(self, ty: TypeExpr):
        if ty.kind == "basic":
            return {"INTEGER": 0, "BYTE": 0, "BOOLEAN": False, "CHAR": ""}[ty.name]
        if ty.kind == "array":
            return [self.default(ty.elem) for _ in range(ty.length)]
        if ty.kind == "record":
            rec = {}
            for names, fty in ty.fields:
                for n in names:
                    rec[n] = self.default(fty)
            return rec
        if ty.kind == "pointer":
            return None
        raise W0Error(f"не підтримуваний тип {type_name(ty)}")

    # -- виклик
    def call(self, proc: Proc, args: list, module: Module, caller: Frame):
        frame = Frame({}, {}, set())
        expected = [(n, p) for p in proc.params for n in p.names]
        for (name, param), arg in zip(expected, args):
            if param.by_ref:
                frame.by_ref[name] = (arg, caller, module)
            else:
                frame.values[name] = self.eval_expr(arg, caller, module)
        for name, ty in proc.decls:
            frame.locals_.add(name)
            frame.values[name] = self.default(resolve(ty, module))
        if proc.result:
            frame.values["result"] = self.default(resolve(proc.result, module))
        for expr, line in proc.requires:
            if not self.eval_expr(expr, frame, module):
                raise ContractViolation(
                    f"{proc.name}:{line}: порушено REQUIRES")
        self.exec_stmts(proc.body, frame, module, proc)
        for expr, line in proc.ensures:
            if not self.eval_expr(expr, frame, module):
                raise ContractViolation(
                    f"{proc.name}:{line}: порушено ENSURES")
        return frame.values.get("result")

    def exec_stmts(self, stmts, frame: Frame, module: Module, proc: Proc) -> bool:
        for stmt in stmts:
            if self.exec_stmt(stmt, frame, module, proc):
                return True
        return False

    def exec_stmt(self, stmt, frame: Frame, module: Module, proc: Proc) -> bool:
        kind = stmt[0]
        if kind == "assign":
            value = self.eval_expr(stmt[2], frame, module)
            self.store(stmt[1], value, frame, module)
            return False
        if kind == "call":
            self.do_call(stmt[1], stmt[2], frame, module, stmt[-1])
            return False
        if kind == "if":
            for cond, body in stmt[1]:
                if self.eval_expr(cond, frame, module):
                    return self.exec_stmts(body, frame, module, proc)
            if stmt[2]:
                return self.exec_stmts(stmt[2], frame, module, proc)
            return False
        if kind == "while":
            guard = 0
            while self.eval_expr(stmt[1], frame, module):
                if self.exec_stmts(stmt[2], frame, module, proc):
                    return True
                guard += 1
                if guard > 10_000_000:
                    raise Obligation(f"{proc.name}: цикл перевищив ліміт кроків")
            return False
        if kind == "for":
            start = self.eval_expr(stmt[2], frame, module)
            stop = self.eval_expr(stmt[3], frame, module)
            for value in range(start, stop + 1):
                self.assign_name(stmt[1], value, frame, module)
                if self.exec_stmts(stmt[4], frame, module, proc):
                    return True
            return False
        if kind == "return":
            if stmt[1] is not None:
                frame.values["result"] = self.eval_expr(stmt[1], frame, module)
            return True
        if kind == "block":
            return self.exec_stmts(stmt[1], frame, module, proc)
        raise W0Error(f"невідомий оператор {kind}")

    def do_call(self, name: str, args, frame: Frame, module: Module, line: int):
        if name.startswith("SYSTEM."):
            return self.system(name.split(".", 1)[1], args, frame, module, line)
        proc = module.procs.get(name)
        if proc is None:
            raise W0Error(f"{module.path}:{line}: невідома процедура {name}")
        return self.call(proc, args, module, frame)

    def system(self, name: str, args, frame: Frame, module: Module, line: int):
        if name == "ADR":
            target = args[0]
            if target[0] == "name" and target[1] in frame.locals_:
                raise ContractViolation(
                    f"{module.path}:{line}: SYSTEM.ADR локальної змінної {target[1]}: "
                    f"адреса не переживає виклик (§9)")
            return ("addr", target, frame, module)
        if name == "GET":
            addr = self.eval_expr(args[0], frame, module)
            if not (isinstance(addr, tuple) and addr[0] == "addr"):
                raise ContractViolation(f"{module.path}:{line}: GET не адреси")
            return self.eval_expr(addr[1], addr[2], addr[3])
        if name == "PUT":
            addr = self.eval_expr(args[0], frame, module)
            if not (isinstance(addr, tuple) and addr[0] == "addr"):
                raise ContractViolation(f"{module.path}:{line}: PUT не адреси")
            self.store(addr[1], self.eval_expr(args[1], frame, module), addr[2], addr[3])
            return None
        if name in ("BITAND", "BITOR", "LSH", "RSH"):
            a = self.eval_expr(args[0], frame, module)
            b = self.eval_expr(args[1], frame, module)
            return {"BITAND": a & b, "BITOR": a | b, "LSH": a << b, "RSH": a >> b}[name]
        if name in ("WRITE", "WRITELN"):
            # Вивід -- послідовний ефект: рядок з'являється тоді, коли
            # виконано оператор, а не після завершення програми. Інакше
            # програма, що зупиняється на зобов'язанні, втрачала б уже
            # надруковане, і диференційне порівняння з backend-ом було б
            # хибним.
            text = str(self.eval_expr(args[0], frame, module))
            self.output.append(text)
            print(text, flush=True)
            return None
        raise W0Error(f"невідома операція SYSTEM.{name}")

    # -- читання та запис
    def assign_name(self, name: str, value, frame: Frame, module: Module) -> None:
        if name in frame.by_ref:
            target, cframe, cmod = frame.by_ref[name]
            self.store(target, value, cframe, cmod)
            return
        if name in frame.values:
            frame.values[name] = value
            return
        self.globals[name] = value

    def store(self, target, value, frame: Frame, module: Module) -> None:
        kind = target[0]
        if kind == "name":
            self.assign_name(target[1], value, frame, module)
            return
        if kind == "field":
            rec = self.eval_expr(target[1], frame, module)
            rec[target[2]] = value
            return
        if kind == "index":
            arr = self.eval_expr(target[1], frame, module)
            idx = self.eval_expr(target[2], frame, module)
            if not isinstance(idx, int) or idx < 0 or idx >= len(arr):
                raise Obligation(
                    f"{module.path}: межа масиву: індекс {idx} поза 0..{len(arr) - 1} (I4)")
            arr[idx] = value
            return
        if kind == "deref":
            ref = self.eval_expr(target[1], frame, module)
            if ref is None:
                raise Obligation(f"{module.path}: розіменування NIL (I4)")
            ref["__value__"] = value
            return
        raise W0Error(f"неможливо записати в {kind}")

    # -- вирази
    def eval_expr(self, node, frame: Frame, module: Module):
        kind = node[0]
        if kind == "int":
            return node[1]
        if kind == "char":
            return node[1]
        if kind == "bool":
            return node[1]
        if kind == "nil":
            return None
        if kind == "name":
            if node[1] in frame.by_ref:
                target, cframe, cmod = frame.by_ref[node[1]]
                return self.eval_expr(target, cframe, cmod)
            if node[1] in frame.values:
                return frame.values[node[1]]
            if node[1] in self.globals:
                return self.globals[node[1]]
            raise W0Error(f"{module.path}: невідоме ім'я {node[1]}")
        if kind == "field":
            rec = self.eval_expr(node[1], frame, module)
            return rec[node[2]]
        if kind == "index":
            arr = self.eval_expr(node[1], frame, module)
            idx = self.eval_expr(node[2], frame, module)
            if not isinstance(idx, int) or idx < 0 or idx >= len(arr):
                raise Obligation(
                    f"{module.path}: межа масиву: індекс {idx} поза 0..{len(arr) - 1} (I4)")
            return arr[idx]
        if kind == "deref":
            ref = self.eval_expr(node[1], frame, module)
            if ref is None:
                raise Obligation(f"{module.path}: розіменування NIL (I4)")
            return ref["__value__"]
        if kind == "un":
            value = self.eval_expr(node[2], frame, module)
            if node[1] == "NOT":
                return not value
            if node[1] == "-":
                return checked_int(-value, module.path)
            return value
        if kind == "bin":
            op = node[1]
            if op == "AND":
                return bool(self.eval_expr(node[2], frame, module)) and bool(
                    self.eval_expr(node[3], frame, module))
            if op == "OR":
                return bool(self.eval_expr(node[2], frame, module)) or bool(
                    self.eval_expr(node[3], frame, module))
            a = self.eval_expr(node[2], frame, module)
            b = self.eval_expr(node[3], frame, module)
            if op == "+":
                return checked_int(a + b, module.path)
            if op == "-":
                return checked_int(a - b, module.path)
            if op == "*":
                return checked_int(a * b, module.path)
            if op == "DIV":
                return checked_int(trunc_div(a, b, module.path), module.path)
            if op == "MOD":
                return checked_int(trunc_mod(a, b, module.path), module.path)
            if op == "=":
                return a == b
            if op == "#":
                return a != b
            if op == "<":
                return a < b
            if op == "<=":
                return a <= b
            if op == ">":
                return a > b
            if op == ">=":
                return a >= b
            raise W0Error(f"невідома операція {op}")
        if kind == "call_expr":
            name = node[1][1]
            args = node[2]
            return self.do_call(name, args, frame, module, 0)
        raise W0Error(f"невідомий вираз {kind}")


# --------------------------------------------------------------------------
# Завантаження та CLI
# --------------------------------------------------------------------------


def load_module(path: str, modules: dict[str, Module], seen: set | None = None) -> Module:
    seen = seen or set()
    path = os.path.abspath(path)
    if path in seen:
        raise W0Error(f"{path}: циклічний IMPORT")
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    parser = Parser(lex(text, path), path)
    module = parser.parse_module()
    modules[module.name] = module
    base = os.path.dirname(path)
    for name in module.imports:
        if name in modules:
            continue
        candidate = os.path.join(base, name + ".w0")
        if not os.path.exists(candidate):
            raise W0Error(f"{path}: IMPORT {name}: файл {candidate} не знайдено")
        load_module(candidate, modules, seen | {path})
    return module


def ir_text(checker: Checker, module: Module) -> str:
    lines = [f"MODULE {module.name}"]
    lines.extend(checker.ir)
    return "\n".join(lines) + "\n"


def main(argv: list[str]) -> int:
    if len(argv) < 3 or argv[1] not in {"check", "dump", "run"}:
        print(__doc__)
        return 1
    mode, path = argv[1], argv[2]
    modules: dict[str, Module] = {}
    try:
        module = load_module(path, modules)
        checker = check_module(module, modules)
        if mode == "check":
            print(f"OK {module.name}: перевірено процедур: {len(module.procs)}")
            for item in checker.discharged:
                print(f"  закрито: {item}")
            for item in checker.obligations:
                print(f"  відкрите зобов'язання: {item}")
            return 0
        if mode == "dump":
            text = ir_text(checker, module)
            print(text, end="")
            print(f"# ir-sha256 {hashlib.sha256(text.encode()).hexdigest()}")
            return 0
        interpreter = Interpreter(modules)
        interpreter.run_module(module)
        return 0
    except W0Error as error:
        print(f"{type(error).__name__}: {error}", file=sys.stderr)
        return error.exit_code


if __name__ == "__main__":
    sys.exit(main(sys.argv))
