#!/usr/bin/env python3
"""Evaluate whether a small model can write working programs in Anu.

    evaluate.py --judge                 test the judge against known solutions
    evaluate.py MODEL_DIRECTORY REPORT.json    run the exam (requires CUDA PyTorch and transformers)

Run the same tasks under three conditions:
  rust      - ordinary Rust, without a language description (model capability baseline);
  full      - Anu with the full description from core_check.py --opys;
  concise   - Anu with a short English reference.
The model gets one attempt per task, without hints or retries. The judge uses
the form checker, compiler, and output comparison.
"""
import json
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(HERE)), "tools"))
import core  # noqa: E402
from core_check import Outside, Parser, assemble, describe  # noqa: E402

NUMS = "3 41 7 12 8 100 5"
V = [int(x) for x in NUMS.split()]
WORDS = "one two  three four"

# (name, English prompt, input, expected output)
TASKS = [
    ("hello", "Print the line: hello", "", "hello"),
    ("sum10", "Print the sum of the integers from 1 to 10.", "", "55"),
    ("fact", "Print 10 factorial.", "", "3628800"),
    ("fib", "Print the 20th Fibonacci number (fib(1)=1, fib(2)=1).", "", "6765"),
    ("squares", "Print the squares of 1 to 5, one per line.", "", "1\n4\n9\n16\n25"),
    ("primes", "Print how many prime numbers are below 100.", "", "25"),
    ("gcd", "Print the greatest common divisor of 1071 and 462.", "", "21"),
    ("even", "Print the sum of the even integers from 1 to 100.", "", "2550"),
    ("bytes", "Read all of stdin. Print the number of bytes.", WORDS, str(len(WORDS))),
    ("spaces", "Read all of stdin. Print how many space characters it has.", WORDS, str(WORDS.count(" "))),
    ("letters_o", "Read all of stdin. Print how many times the letter o appears.", WORDS, str(WORDS.count("o"))),
    ("words", "Read all of stdin. Print the number of words separated by spaces.", WORDS, str(len(WORDS.split()))),
    ("digits", "Read all of stdin. Print the sum of all digit characters.", "a1b22c9", "14"),
    ("count", "Stdin has non-negative integers separated by spaces. Print how many there are.", NUMS, str(len(V))),
    ("sum", "Stdin has non-negative integers separated by spaces. Print their sum.", NUMS, str(sum(V))),
    ("max", "Stdin has non-negative integers separated by spaces. Print the largest.", NUMS, str(max(V))),
    ("min", "Stdin has non-negative integers separated by spaces. Print the smallest.", NUMS, str(min(V))),
    ("evens", "Stdin has non-negative integers separated by spaces. Print how many are even.", NUMS,
     str(sum(1 for x in V if x % 2 == 0))),
    ("reverse", "Stdin has non-negative integers separated by spaces. Print them in reverse order, one per line.", NUMS,
     "\n".join(str(x) for x in reversed(V))),
    ("sorted", "Stdin has non-negative integers separated by spaces. Print them in ascending order, one per line.", NUMS,
     "\n".join(str(x) for x in sorted(V))),
]

CRIB = """You write programs in a small subset of Rust. Rules:
- no for, loop, match, break, continue, closures, Vec, String, iterators, std::; use while and if.
- integer types u8 u32 u64 usize i32 i64; arrays like [0u64; 100]; no `as` casts, use u64::from(x).
- print with println!("{x}");
- read input only like this: use system::read_stdin; let mut buf = [0u8; 262144]; let n = read_stdin(&mut buf);
- to read numbers: mod numbers; use numbers::number; let x = number(&buf, n, &mut pos); returns the next number
  as usize and stops the program if there is none.
Example:
use system::read_stdin;
fn main() {
    let mut buf = [0u8; 262144];
    let n = read_stdin(&mut buf);
    let mut i = 0usize;
    let mut lines = 0usize;
    while i < n {
        if buf[i] == b'\\n' { lines += 1; }
        i += 1;
    }
    println!("{lines}");
}
"""

# Known solutions: the judge must accept correct programs and reject incorrect ones.
KNOWN = [
    ("rust", "sum10", "fn main() { println!(\"{}\", (1..=10).sum::<u32>()); }", "так"),
    ("rust", "sum10", "fn main() { println!(\"54\"); }", "вивід"),
    ("opys", "bytes", "use system::read_stdin;\nfn main() { let mut b = [0u8; 262144]; let n = read_stdin(&mut b); println!(\"{n}\"); }", "так"),
    ("opys", "sum10", "fn main() { let mut s = 0u32; for i in 1..11 { s += i; } println!(\"{s}\"); }", "мова"),
    ("opys", "sum10", "fn main() { let x: u32 = true; println!(\"{x}\"); }", "компілятор"),
    ("opys", "count", "mod numbers;\nuse numbers::number;\nuse system::read_stdin;\nfn main() { let mut b = [0u8; 262144]; let n = read_stdin(&mut b); let mut p = 0usize; let mut k = 0usize; while k < 7 { let x = number(&b, n, &mut p); assert!(x < 1000); k += 1; } println!(\"{k}\"); }", "так"),
]


def judge(mode, task, source):
    """Result fields: accepted | language | compiler | runtime stop | output | unsafe behavior."""
    _, _, stdin, expected = task
    # Model-generated code is executed, so file, network, and process access are disabled.
    if re.search(r"std::(fs|process|net|env|os)\b|\bunsafe\b|\binclude\w*!|\bextern\b|#\[path", source):
        return "небезпечне", ""
    with tempfile.TemporaryDirectory() as folder:
        if mode == "rust":
            text = source
        else:
            path = os.path.join(folder, "p.anu")
            with open(path, "w", encoding="utf-8") as out:
                out.write(source)
            try:
                text = assemble(path)[0]
                Parser(text).program()
            except (Outside, RecursionError) as error:
                return "мова", str(error)[:200]
        if mode == "rust":
            binary, message = build_rust(text, folder)
        else:
            binary, message = core.build(text, folder)
        if not binary:
            return "компілятор", message[:200]
        try:
            code, out, err = core.run(binary, stdin.encode(), timeout=10)
        except Exception as error:
            return "падіння", type(error).__name__
        if code != 0:
            return "падіння", err[-200:]
        got = out.decode("utf-8", "replace").strip().replace("\r\n", "\n")
        return ("так", "") if got == expected else ("вивід", got[:100])


def build_rust(text, folder):
    path, binary = os.path.join(folder, "r.rs"), os.path.join(folder, "r.exe")
    with open(path, "w", encoding="utf-8") as out:
        out.write(text)
    done = core.subprocess.run(["rustc", "--edition", "2021", "-o", binary, path], capture_output=True, timeout=300)
    return (binary, "") if done.returncode == 0 else (None, done.stderr.decode("utf-8", "replace"))


def prompt(mode, text):
    head = {"rust": "You write complete Rust programs using only the standard library.",
            "opys": describe(), "korotko": CRIB}[mode]
    ask = text + " Answer with one complete program in a ```rust block."
    return [{"role": "system", "content": head}, {"role": "user", "content": ask}]


def code_of(answer):
    found = re.search(r"```[a-z]*\n(.*?)(```|$)", answer, re.S)
    return found.group(1) if found else answer


def exam(folder, report):
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    tokenizer = AutoTokenizer.from_pretrained(folder, local_files_only=True)
    model = AutoModelForCausalLM.from_pretrained(folder, local_files_only=True, dtype=torch.float16).to("cuda").eval()
    rows = []
    for mode in ("rust", "korotko", "opys"):
        for task in TASKS:
            ids = tokenizer.apply_chat_template(prompt(mode, task[1]), add_generation_prompt=True,
                                                return_tensors="pt", return_dict=True).to("cuda")
            length = ids["input_ids"].shape[1]
            with torch.inference_mode():
                out = model.generate(**ids, max_new_tokens=500, do_sample=False, pad_token_id=tokenizer.eos_token_id)
            source = code_of(tokenizer.decode(out[0, length:], skip_special_tokens=True))
            verdict, why = judge(mode, task, source)
            rows.append({"mode": mode, "task": task[0], "verdict": verdict, "why": why, "tokens_in": length,
                         "source": source})
            print(f"{mode:8} {task[0]:10} {verdict}", flush=True)
        passed = sum(1 for r in rows if r["mode"] == mode and r["verdict"] == "так")
        print(f"== {mode}: {passed} з {len(TASKS)}", flush=True)
        with open(report, "w", encoding="utf-8") as out:
            json.dump(rows, out, ensure_ascii=False, indent=1)
    print(f"пам'ять карти, пік: {torch.cuda.max_memory_allocated() // 2**20} МіБ")


def self_test():
    by_name = {t[0]: t for t in TASKS}
    bad = 0
    for mode, name, source, expected in KNOWN:
        verdict, why = judge(mode, by_name[name], source)
        bad += verdict != expected
        print(f"{'так' if verdict == expected else 'НІ '} {mode} {name}: {verdict} (чекали {expected}) {why if verdict != expected else ''}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.setrecursionlimit(20000)
    if sys.argv[1:] == ["--suddia"]:
        self_test()
    exam(sys.argv[1], sys.argv[2])
