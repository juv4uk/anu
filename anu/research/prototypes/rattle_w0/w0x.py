#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""W0-X: виконуване IR профілю W0 і перший цільовий backend x86-64.

Навіщо окремий файл. `w0.py dump` друкує *звіт* про програму: рядок, вид
оператора, тип і зобов'язання. Цей звіт не можна виконати: у ньому немає
операндів, ребер керування й адрес значень. Отже канонічне IR профілю (I1-I6)
описує програму, але не є придатним для зниження в машинний код.

`w0x.py` додає **IR-X** — найменше виконуване подання з явними операціями,
віртуальними регістрами й мітками, — і backend IR-X -> x86-64 (System V
для цілей, що не потребують libc: `_start`, сирі системні виклики, `as` + `ld`).

Режими:
    python3 w0x.py dump  FILE.w0           -- IR-X у тексті (детерміновано)
    python3 w0x.py asm   FILE.w0           -- асемблер x86-64 для IR-X
    python3 w0x.py build FILE.w0 OUT       -- IR-X -> asm -> as -> ld -> OUT
    python3 w0x.py run   FILE.w0           -- build у тимчасовий файл і виконати

Коди виходу збігаються з w0.py: 0 -- успіх, 1 -- помилка профілю, 2 --
порушений контракт, 3 -- конструкція поза підтримуваним підмножиною.

Підмножина першої версії backend-а (усе інше відхиляється з кодом 3, а не
компілюється мовчки): скаляри INTEGER і BOOLEAN, глобальні змінні, локальні
змінні, параметри за значенням, IF/ELSIF/ELSE, WHILE, FOR, RETURN, виклики
процедур і функцій, REQUIRES/ENSURES як перевірки під час виконання,
SYSTEM.WRITE та SYSTEM.WRITELN для INTEGER.
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile

import w0


class OutOfSubset(w0.W0Error):
    """Конструкція, якої перша версія backend-а не покриває."""

    exit_code = 3


SUPPORTED_BASIC = {"INTEGER", "BOOLEAN"}
MAX_PARAM_REGS = 6
PARAM_REGS = ["%rdi", "%rsi", "%rdx", "%rcx", "%r8", "%r9"]


# --------------------------------------------------------------------------
# IR-X: подання
# --------------------------------------------------------------------------


class IrxProgram:
    def __init__(self) -> None:
        self.module = ""
        self.globals: list[tuple[str, str]] = []
        self.consts: list[tuple[str, int]] = []
        self.procs: list["IrxProc"] = []
        self.messages: list[str] = []


class IrxProc:
    def __init__(self, name: str, params: list[str], result: str | None,
                 locals_: list[str] | None = None) -> None:
        self.name = name
        self.params = params
        self.result = result
        self.locals = locals_ or []
        self.ops: list[tuple] = []

    @property
    def label(self) -> str:
        return f"P_{self.name}"


def irx_text(program: IrxProgram) -> str:
    out = ["IRX 0", f"MODULE {program.module}"]
    for name, ty in program.globals:
        out.append(f"GLOBAL {name} : {ty}")
    for name, value in program.consts:
        out.append(f"CONST {name} = {value}")
    for i, message in enumerate(program.messages):
        out.append(f"MSG {i} {message!r}")
    for proc in program.procs:
        head = " ".join(f"{p}: INTEGER" for p in proc.params)
        ret = f" : {proc.result}" if proc.result else " : VOID"
        out.append(f"PROC {proc.name} ({head}){ret}")
        for name in proc.locals:
            out.append(f"  LOCAL {name} : INTEGER")
        for op in proc.ops:
            out.append("  " + " ".join(str(part) for part in op))
    return "\n".join(out) + "\n"


def irx_parse(text: str) -> IrxProgram:
    program = IrxProgram()
    current: IrxProc | None = None
    for raw in text.splitlines():
        line = raw.strip()
        if not line:
            continue
        head = line.split()[0]
        if head == "IRX":
            continue
        if head == "MODULE":
            program.module = line.split()[1]
            continue
        if head == "MSG":
            _, index, rest = line.split(" ", 2)
            program.messages.append(eval(rest))  # noqa: S307 -- власний формат
            continue
        if head == "GLOBAL":
            name, ty = line.split()[1], line.split()[-1]
            program.globals.append((name, ty))
            continue
        if head == "CONST":
            name, value = line.split()[1], line.split()[-1]
            program.consts.append((name, int(value)))
            continue
        if head == "PROC":
            name = line.split()[1]
            params: list[str] = []
            if "(" in line:
                inside = line[line.index("(") + 1:line.rindex(")")]
                for piece in inside.split(","):
                    piece = piece.strip()
                    if piece:
                        params.append(piece.split(":")[0].strip())
            result = None
            if ": VOID" not in line:
                result = line.rsplit(":", 1)[1].strip()
            current = IrxProc(name, params, result)
            program.procs.append(current)
            continue
        if current is None:
            raise w0.W0Error(f"IR-X: операція поза процедурою: {line}")
        parts = line.replace(",", " ").split()
        if parts[0] == "LOCAL":
            current.locals.append(parts[1])
            continue
        if parts[0] == "FAIL":
            current.ops.append(("FAIL", int(parts[1])))
            continue
        if parts[0] == "CONST":
            current.ops.append(("CONST", parts[1], int(parts[2])))
            continue
        current.ops.append(tuple(parts))
    return program


# --------------------------------------------------------------------------
# Зниження AST -> IR-X
# --------------------------------------------------------------------------


class Lowering:
    def __init__(self, module: w0.Module) -> None:
        self.module = module
        self.program = IrxProgram()
        self.program.module = module.name
        for name, ty in module.vars.items():
            resolved = w0.resolve(ty, module)
            self.require_basic(resolved, f"глобальна змінна {name}")
            self.program.globals.append((name, resolved.name))
        for name, expr in module.consts.items():
            if expr[0] != "int":
                raise OutOfSubset(f"константа {name}: перша версія приймає лише цілі літерали")
            self.program.consts.append((name, expr[1]))
        self.global_types = {name: ty for name, ty in self.program.globals}
        self.const_values = dict(self.program.consts)

    # -- дрібні перевірки
    @staticmethod
    def require_basic(ty: w0.TypeExpr, where: str) -> None:
        if ty.kind != "basic" or ty.name not in SUPPORTED_BASIC:
            raise OutOfSubset(
                f"{where}: тип {w0.type_name(ty)} поза підмножиною backend-а "
                f"(підтримано: INTEGER, BOOLEAN)")

    def message(self, text: str) -> int:
        if text not in self.program.messages:
            self.program.messages.append(text)
        return self.program.messages.index(text)

    # -- точки входу
    def run(self) -> IrxProgram:
        for proc in self.module.procs.values():
            self.lower_proc(proc)
        return self.program

    def lower_proc(self, proc: w0.Proc) -> None:
        self.proc = proc
        self.ops: list[tuple] = []
        self.reg_count = 0
        self.label_count = 0
        self.scope: dict[str, tuple[str, str]] = {}

        params: list[str] = []
        for param in proc.params:
            self.require_basic(param.type, f"{proc.name}: параметр {param.names[0]}")
            for name in param.names:
                params.append(name)
                self.scope[name] = ("varparam" if param.by_ref else "param",
                                    param.type.name)

        result = None
        if proc.result is not None:
            self.require_basic(proc.result, f"{proc.name}: результат")
            result = proc.result.name
        if len(params) > MAX_PARAM_REGS:
            raise OutOfSubset(f"{proc.name}: більше ніж {MAX_PARAM_REGS} параметрів")

        for name, ty in proc.decls:
            self.require_basic(ty, f"{proc.name}: локальна {name}")
            self.scope[name] = ("local", ty.name)

        for expr, line in proc.requires:
            reg = self.lower_expr(expr)
            ok = self.new_label("req_ok")
            self.ops.append(("JNZ", reg, ok))
            self.ops.append(("FAIL", self.message(
                f"REQUIRES {proc.name} порушено (рядок {line})")))
            self.ops.append(("LABEL", ok))

        self.lower_stmts(proc.body)

        self.ops.append(("LABEL", "L_end"))
        for expr, line in proc.ensures:
            reg = self.lower_expr(expr)
            ok = self.new_label("ens_ok")
            self.ops.append(("JNZ", reg, ok))
            self.ops.append(("FAIL", self.message(
                f"ENSURES {proc.name} порушено (рядок {line})")))
            self.ops.append(("LABEL", ok))
        self.ops.append(("RET",))

        self.program.procs.append(IrxProc(proc.name, params, result,
                                          [name for name, _ty in proc.decls]))
        self.program.procs[-1].ops = self.ops

    # -- службове
    def new_reg(self) -> str:
        self.reg_count += 1
        return f"r{self.reg_count - 1}"

    def new_label(self, prefix: str = "L") -> str:
        self.label_count += 1
        return f"{prefix}{self.label_count}"

    # -- оператори
    def lower_stmts(self, stmts: list) -> None:
        for stmt in stmts:
            self.lower_stmt(stmt)

    def lower_stmt(self, stmt) -> None:
        kind = stmt[0]
        if kind == "assign":
            target = stmt[1]
            if target[0] != "name":
                raise OutOfSubset(f"{self.proc.name}: присвоєння не в іменовану змінну")
            self.store_type(target[1], stmt[-1])
            reg = self.lower_expr(stmt[2])
            kind = self.scope.get(target[1], ("global", ""))[0]
            self.ops.append(("STOREP" if kind == "varparam" else "STORE",
                             target[1], reg))
            return
        if kind == "call":
            self.lower_call(stmt[1], stmt[2], None, stmt[-1])
            return
        if kind == "if":
            end = self.new_label("if_end")
            for cond, body in stmt[1]:
                nxt = self.new_label("if_next")
                reg = self.lower_expr(cond)
                self.ops.append(("JZ", reg, nxt))
                self.lower_stmts(body)
                self.ops.append(("JMP", end))
                self.ops.append(("LABEL", nxt))
            if stmt[2]:
                self.lower_stmts(stmt[2])
            self.ops.append(("LABEL", end))
            return
        if kind == "while":
            top = self.new_label("while_top")
            end = self.new_label("while_end")
            self.ops.append(("LABEL", top))
            reg = self.lower_expr(stmt[1])
            self.ops.append(("JZ", reg, end))
            self.lower_stmts(stmt[2])
            self.ops.append(("JMP", top))
            self.ops.append(("LABEL", end))
            return
        if kind == "for":
            var = stmt[1]
            if var not in self.scope and var not in self.global_types:
                raise OutOfSubset(f"{self.proc.name}: змінна циклу {var} не оголошена")
            start = self.lower_expr(stmt[2])
            stop = self.lower_expr(stmt[3])
            self.ops.append(("STORE", var, start))
            top = self.new_label("for_top")
            end = self.new_label("for_end")
            self.ops.append(("LABEL", top))
            cur = self.new_reg()
            self.ops.append(("LOAD", cur, var))
            test = self.new_reg()
            self.ops.append(("CMP", "LE", test, cur, stop))
            self.ops.append(("JZ", test, end))
            self.lower_stmts(stmt[4])
            step = self.new_reg()
            self.ops.append(("CONST", step, 1))
            nxt = self.new_reg()
            self.ops.append(("ADD", nxt, cur, step))
            self.ops.append(("STORE", var, nxt))
            self.ops.append(("JMP", top))
            self.ops.append(("LABEL", end))
            return
        if kind == "return":
            if stmt[1] is not None:
                if self.proc.result is None:
                    raise OutOfSubset(f"{self.proc.name}: RETURN зі значенням у процедурі")
                reg = self.lower_expr(stmt[1])
                self.ops.append(("SETRES", reg))
            self.ops.append(("JMP", "L_end"))
            return
        if kind == "block":
            self.lower_stmts(stmt[1])
            return
        raise OutOfSubset(f"{self.proc.name}: оператор {kind} поза підмножиною")

    def store_type(self, name: str, line: int) -> None:
        if name in self.scope or name in self.global_types or name in self.const_values:
            return
        raise OutOfSubset(f"{self.proc.name}:{line}: невідоме ім'я {name}")

    def lower_call(self, name: str, args: list, dst: str | None, line: int) -> None:
        if name.startswith("SYSTEM."):
            op = name.split(".", 1)[1]
            if op not in ("WRITE", "WRITELN"):
                raise OutOfSubset(f"SYSTEM.{op}: межа поза підмножиною backend-а")
            if len(args) != 1:
                raise OutOfSubset(f"SYSTEM.{op}: перша версія приймає рівно один аргумент")
            reg = self.lower_expr(args[0])
            self.ops.append(("PRINT", reg))
            return
        target = self.module.procs.get(name)
        if target is None:
            raise OutOfSubset(f"{self.proc.name}:{line}: невідома процедура {name}")
        slots = [(pname, param.by_ref)
                 for param in target.params for pname in param.names]
        if len(args) != len(slots):
            raise w0.W0Error(f"{self.proc.name}:{line}: {name}: невірна кількість аргументів")
        regs = []
        for arg, (_pname, by_ref) in zip(args, slots):
            if by_ref:
                if arg[0] != "name":
                    raise OutOfSubset(
                        f"{self.proc.name}:{line}: {name}: аргумент VAR-параметра "
                        f"мусить бути іменованою змінною")
                reg = self.new_reg()
                self.ops.append(("ADDR", reg, arg[1]))
                regs.append(reg)
            else:
                regs.append(self.lower_expr(arg))
        if dst is None:
            self.ops.append(("CALL", name, *regs))
        else:
            self.ops.append(("CALLR", name, dst, *regs))

    # -- вирази
    def lower_expr(self, node) -> str:
        kind = node[0]
        if kind == "int":
            reg = self.new_reg()
            self.ops.append(("CONST", reg, node[1]))
            return reg
        if kind == "bool":
            reg = self.new_reg()
            self.ops.append(("CONST", reg, 1 if node[1] else 0))
            return reg
        if kind == "name":
            name = node[1]
            if name in self.const_values:
                reg = self.new_reg()
                self.ops.append(("CONST", reg, self.const_values[name]))
                return reg
            if name not in self.scope and name not in self.global_types:
                raise OutOfSubset(f"{self.proc.name}: невідоме ім'я {name}")
            reg = self.new_reg()
            kind = self.scope.get(name, ("global", ""))[0]
            self.ops.append(("LOADP" if kind == "varparam" else "LOAD", reg, name))
            return reg
        if kind == "un":
            operand = self.lower_expr(node[2])
            reg = self.new_reg()
            op = {"-": "NEG", "+": "MOV", "NOT": "NOT"}[node[1]]
            self.ops.append((op, reg, operand))
            return reg
        if kind == "bin":
            left = self.lower_expr(node[2])
            right = self.lower_expr(node[3])
            reg = self.new_reg()
            op = node[1]
            if op in ("+", "-", "*", "DIV", "MOD", "AND", "OR"):
                mnemonic = {"+": "ADD", "-": "SUB", "*": "MUL", "DIV": "DIV",
                            "MOD": "MOD", "AND": "AND", "OR": "OR"}[op]
                self.ops.append((mnemonic, reg, left, right))
                return reg
            if op in ("=", "#", "<", "<=", ">", ">="):
                cmp = {"=": "EQ", "#": "NE", "<": "LT", "<=": "LE",
                       ">": "GT", ">=": "GE"}[op]
                self.ops.append(("CMP", cmp, reg, left, right))
                return reg
            raise OutOfSubset(f"{self.proc.name}: операція {op} поза підмножиною")
        if kind == "call_expr":
            target = node[1]
            if target[0] != "name":
                raise OutOfSubset(f"{self.proc.name}: виклик у виразі не за іменем")
            name = target[1]
            proc = self.module.procs.get(name)
            if proc is None:
                raise OutOfSubset(f"{self.proc.name}: невідома функція {name}")
            reg = self.new_reg()
            self.lower_call(name, node[2], reg, 0)
            return reg
        raise OutOfSubset(
            f"{self.proc.name}: вираз {kind} (масиви, записи, вказівники) "
            f"поза підмножиною backend-а")


# --------------------------------------------------------------------------
# Backend: IR-X -> x86-64 (без libc)
# --------------------------------------------------------------------------

RUNTIME = r"""
.text
.globl _start
_start:
    call P_Main
    movq $60, %rax
    xorq %rdi, %rdi
    syscall

# __print_int: %rdi = значення; друкує десяткове подання і символ нового рядка.
__print_int:
    pushq %rbx
    leaq __buf+32(%rip), %rbx
    movq %rdi, %rax
    xorq %r11, %r11
    testq %rax, %rax
    jns 1f
    negq %rax
    movq $1, %r11
1:  movq $10, %rsi
    xorq %r10, %r10
2:  xorq %rdx, %rdx
    divq %rsi
    addq $48, %rdx
    decq %rbx
    movb %dl, (%rbx)
    incq %r10
    testq %rax, %rax
    jnz 2b
    testq %r11, %r11
    jz 3f
    decq %rbx
    movb $45, (%rbx)
    incq %r10
3:  movq $1, %rax
    movq $1, %rdi
    movq %rbx, %rsi
    movq %r10, %rdx
    syscall
    movq $1, %rax
    movq $1, %rdi
    leaq __nl(%rip), %rsi
    movq $1, %rdx
    syscall
    popq %rbx
    ret

# __fail: %rsi = адреса повідомлення, %rdx = довжина; вихід з кодом 2.
__fail:
    movq $1, %rax
    movq $2, %rdi
    syscall
    movq $60, %rax
    movq $2, %rdi
    syscall
"""


class Backend:
    def __init__(self, program: IrxProgram) -> None:
        self.program = program
        self.slots: dict[str, int] = {}
        self.frame = 0
        self.text: list[str] = []
        self.current_result = False
        self.prefix = ""

    # -- слоти кадру
    def slot(self, name: str) -> int:
        if name not in self.slots:
            self.frame += 8
            self.slots[name] = self.frame
        return self.slots[name]

    def mem(self, name: str) -> str:
        return f"-{self.slot(name)}(%rbp)"

    def emit(self, line: str) -> None:
        self.text.append("    " + line)

    def label(self, name: str) -> None:
        self.text.append(f"{name}:")

    def compile(self) -> str:
        body: list[str] = []
        for proc in self.program.procs:
            body.append(self.compile_proc(proc))
        data = [".data"]
        for name, _ty in self.program.globals:
            data.append(f"{name}: .quad 0")
        for name, value in self.program.consts:
            data.append(f"{name}: .quad {value}")
        rodata = [".section .rodata"]
        rodata.append("__nl: .byte 10")
        for i, message in enumerate(self.program.messages):
            encoded = message.encode("utf-8")
            rodata.append(f"__msg{i}: .byte " + ",".join(str(b) for b in encoded))
        rodata.append("__ovf: .byte " + ",".join(str(b) for b in OVF.encode("utf-8")))
        rodata.append("__div0: .byte " + ",".join(str(b) for b in DIV0.encode("utf-8")))
        bss = [".section .bss", ".align 16", "__buf: .skip 64"]
        return "\n".join([RUNTIME, *data, *rodata, *bss, "", ".text", *body, ""])

    def compile_proc(self, proc: IrxProc) -> str:
        self.text = []
        self.slots = {}
        self.frame = 0
        self.current_result = bool(proc.result)
        self.prefix = proc.label + "_" 
        for param in proc.params:
            self.slot(param)
        for name in proc.locals:
            self.slot(name)
        if proc.result:
            self.slot("__result")
        # тіло генерується першим: слоти віртуальних регістрів з'являються
        # під час його побудови, тому розмір кадру відомий лише після цього.
        for op in proc.ops:
            self.compile_op(op)
        body = self.text
        self.text = []
        self.label(proc.label)
        self.emit("pushq %rbp")
        self.emit("movq %rsp, %rbp")
        self.emit(f"subq ${self.frame}, %rsp")
        for index, param in enumerate(proc.params):
            self.emit(f"movq {PARAM_REGS[index]}, {self.mem(param)}")
        lines = self.text + body
        return "\n".join(lines)

    def check_int32(self) -> None:
        """Переповнення INTEGER -- незакрите зобов'язання (§5 #153): trap, код 2."""
        unique = f"intok{len(self.text)}"
        self.emit("movq %rax, %rdx")
        self.emit("movslq %eax, %rcx")
        self.emit("cmpq %rcx, %rdx")
        self.emit(f"je {self.prefix}{unique}")
        self.emit("leaq __ovf(%rip), %rsi")
        self.emit(f"movq ${len(OVF.encode('utf-8'))}, %rdx")
        self.emit("call __fail")
        self.label(self.prefix + unique)

    def compile_op(self, op: tuple) -> None:
        head = op[0]
        args = op[1:]
        if head == "CONST":
            value = args[1]
            if -2**31 <= value < 2**31:
                self.emit(f"movq ${value}, {self.mem(args[0])}")
            else:
                # movq не приймає 64-бітний безпосередній операнд у пам'ять:
                # велика стала проходить через регістр (movabsq).
                self.emit(f"movabsq ${value}, %rax")
                self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "MOV":
            self.emit(f"movq {self.mem(args[1])}, %rax")
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "LOAD":
            name = args[1]
            if name in self.slots:
                self.emit(f"movq {self.mem(name)}, %rax")
            else:
                self.emit(f"movq {name}(%rip), %rax")
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "ADDR":
            name = args[1]
            if name in self.slots:
                self.emit(f"leaq {self.mem(name)}, %rax")
            else:
                self.emit(f"leaq {name}(%rip), %rax")
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "LOADP":
            self.emit(f"movq {self.mem(args[1])}, %rcx")
            self.emit("movq (%rcx), %rax")
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "STOREP":
            self.emit(f"movq {self.mem(args[1])}, %rax")
            self.emit(f"movq {self.mem(args[0])}, %rcx")
            self.emit("movq %rax, (%rcx)")
            return
        if head == "STORE":
            name = args[0]
            if name in self.slots:
                self.emit(f"movq {self.mem(args[1])}, %rax")
                self.emit(f"movq %rax, {self.mem(name)}")
            else:
                self.emit(f"movq {self.mem(args[1])}, %rax")
                self.emit(f"movq %rax, {name}(%rip)")
            return
        if head in ("ADD", "SUB", "MUL", "AND", "OR"):
            mnemonic = {"ADD": "addq", "SUB": "subq", "MUL": "imulq",
                        "AND": "andq", "OR": "orq"}[head]
            self.emit(f"movq {self.mem(args[1])}, %rax")
            if head == "MUL":
                self.emit(f"imulq {self.mem(args[2])}, %rax")
            else:
                self.emit(f"{mnemonic} {self.mem(args[2])}, %rax")
            if head in ("ADD", "SUB", "MUL"):
                self.check_int32()
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head in ("DIV", "MOD"):
            self.emit(f"movq {self.mem(args[2])}, %rcx")
            self.emit("testq %rcx, %rcx")
            ok = f"{args[0]}_dvok"
            self.emit(f"jnz {ok}")
            self.emit("leaq __div0(%rip), %rsi")
            self.emit(f"movq ${len(DIV0.encode('utf-8'))}, %rdx")
            self.emit("call __fail")
            self.label(ok)
            self.emit(f"movq {self.mem(args[1])}, %rax")
            self.emit("cqto")
            self.emit("idivq %rcx")
            if head == "MOD":
                self.emit("movq %rdx, %rax")
            self.check_int32()
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "NEG":
            self.emit(f"movq {self.mem(args[1])}, %rax")
            self.emit("negq %rax")
            self.check_int32()
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "NOT":
            self.emit(f"movq {self.mem(args[1])}, %rax")
            self.emit("testq %rax, %rax")
            self.emit("sete %al")
            self.emit("movzbq %al, %rax")
            self.emit(f"movq %rax, {self.mem(args[0])}")
            return
        if head == "CMP":
            cond = {"EQ": "sete", "NE": "setne", "LT": "setl", "LE": "setle",
                    "GT": "setg", "GE": "setge"}[args[0]]
            self.emit(f"movq {self.mem(args[2])}, %rax")
            self.emit(f"cmpq {self.mem(args[3])}, %rax")
            self.emit(f"{cond} %al")
            self.emit("movzbq %al, %rax")
            self.emit(f"movq %rax, {self.mem(args[1])}")
            return
        if head == "LABEL":
            self.label(self.prefix + args[0])
            return
        if head == "JMP":
            self.emit(f"jmp {self.prefix}{args[0]}")
            return
        if head in ("JZ", "JNZ"):
            mnemonic = "jz" if head == "JZ" else "jnz"
            self.emit(f"cmpq $0, {self.mem(args[0])}")
            self.emit(f"{mnemonic} {self.prefix}{args[1]}")
            return
        if head == "PRINT":
            self.emit(f"movq {self.mem(args[0])}, %rdi")
            self.emit("call __print_int")
            return
        if head in ("CALL", "CALLR"):
            name = args[0]
            regs = args[2:] if head == "CALLR" else args[1:]
            for index, reg in enumerate(regs):
                self.emit(f"movq {self.mem(reg)}, {PARAM_REGS[index]}")
            self.emit(f"call P_{name}")
            if head == "CALLR":
                self.emit(f"movq %rax, {self.mem(args[1])}")
            return
        if head == "SETRES":
            self.emit(f"movq {self.mem(args[0])}, %rax")
            self.emit(f"movq %rax, {self.mem('__result')}")
            return
        if head == "FAIL":
            index = args[0]
            message = self.program.messages[index]
            self.emit(f"leaq __msg{index}(%rip), %rsi")
            self.emit(f"movq ${len(message.encode('utf-8'))}, %rdx")
            self.emit("call __fail")
            return
        if head == "RET":
            if self.current_result:
                self.emit(f"movq {self.mem('__result')}, %rax")
            self.emit("leave")
            self.emit("ret")
            return
        raise w0.W0Error(f"IR-X: невідома операція {head}")


DIV0 = "ділення на нуль: зобов'язання b # 0 не виконане (код 2)"
OVF = "переповнення INTEGER: зобов'язання про діапазон не виконане (код 2)"


# --------------------------------------------------------------------------
# CLI
# --------------------------------------------------------------------------


def compile_source(path: str) -> IrxProgram:
    modules: dict[str, w0.Module] = {}
    module = w0.load_module(path, modules)
    w0.check_module(module, modules)
    return Lowering(module).run()


def main(argv: list[str]) -> int:
    if len(argv) < 3 or argv[1] not in {"dump", "asm", "build", "run"}:
        print(__doc__)
        return 1
    mode, path = argv[1], argv[2]
    try:
        program = compile_source(path)
        text = irx_text(program)
        if mode == "dump":
            print(text, end="")
            return 0
        backend = Backend(program)
        assembly = backend.compile()
        if mode == "asm":
            print(assembly)
            return 0
        with tempfile.TemporaryDirectory() as tmp:
            asm_path = os.path.join(tmp, "prog.s")
            obj_path = os.path.join(tmp, "prog.o")
            bin_path = argv[3] if mode == "build" and len(argv) > 3 else os.path.join(tmp, "prog")
            with open(asm_path, "w", encoding="utf-8") as handle:
                handle.write(assembly)
            subprocess.run(["as", "--64", "-o", obj_path, asm_path], check=True)
            subprocess.run(["ld", "-o", bin_path, obj_path], check=True)
            if mode == "build":
                print(f"OK {bin_path}")
                return 0
            result = subprocess.run([bin_path], capture_output=True, text=True)
            sys.stdout.write(result.stdout)
            if result.stderr:
                sys.stderr.write(result.stderr)
            return result.returncode
    except w0.W0Error as error:
        print(f"{type(error).__name__}: {error}", file=sys.stderr)
        return error.exit_code
    except subprocess.CalledProcessError as error:
        print(f"помилка інструмента: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
