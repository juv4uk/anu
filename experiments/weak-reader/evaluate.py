#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Weak-reader exam: can a small model infer a function's behavior from its name and types alone?

    evaluate.py --check          validate the exam without running a model
    evaluate.py MODEL REVISION   run the exam

There is no external judge: answers are known in advance (the first option).
A name score is the mean probability assigned to the correct letter across
all four option orders, so answer position does not affect the result. The
name `f` is the control case and measures what types alone communicate.
"""
import sys

LETTERS = "ABCD"
CONTROL = "f"

# (function, signature, candidate names, [(question, [correct, wrong, wrong, wrong])])
EXAM = [
    ("read", "fn {name}(buf: &mut [u8; 262144]) -> usize",
     ["chytaty", "read_input", "read_stdin", "read_all_input", "fill"],
     [("What does this function do?", [
         "Reads all of standard input into buf and returns the number of bytes read",
         "Writes buf to standard output and returns the number of bytes written",
         "Counts the non-zero bytes already stored in buf",
         "Sets every byte of buf to zero and returns the size of buf"])]),
    ("write", "fn {name}(buf: &[u8; 262144], n: usize)",
     ["pysaty", "write_output", "write_stdout", "print_bytes", "emit"],
     [("What does this function do?", [
         "Writes the first n bytes of buf to standard output",
         "Reads n bytes from standard input",
         "Prints the number n as decimal text",
         "Checks that buf has at least n non-zero bytes"])]),
    ("narrow", "fn {name}(x: usize) -> u32",
     ["u32_z_usize", "u32_from_usize", "to_u32", "usize_to_u32", "checked_u32", "narrow_u32",
      "u32_or_stop", "u32_or_panic", "u32_or_die", "expect_u32", "must_fit_u32", "strict_u32"],
     [("What does this function do?", [
         "Converts x to u32 and panics if x does not fit",
         "Converts x to u32 and keeps only the low 32 bits if x does not fit",
         "Converts x to u32 and returns 4294967295 if x does not fit",
         "Converts x to u32 and returns 0 if x does not fit"]),
      ("On a 64-bit computer, what happens when it is called with x = 5000000000?", [
         "It panics",
         "It returns 705032704",
         "It returns 4294967295",
         "It returns 0"])]),
    ("widen", "fn {name}(x: u32) -> usize",
     ["usize_z_u32", "usize_from_u32", "u32_to_usize", "to_usize", "widen_usize"],
     [("What does this function do?", [
         "Converts a u32 value to usize without changing it",
         "Returns the size in bytes of the type of x",
         "Returns x multiplied by the size of usize",
         "Returns the number of bits needed to store x"])]),
    ("number", "fn {name}(buf: &[u8; 262144], n: usize, pos: &mut usize) -> usize",
     ["chyslo", "next_number", "read_number", "parse_uint", "take_number"],
     [("buf holds n bytes of text. What does this function do?", [
         "Returns the value of the next non-negative integer at or after pos and moves pos past it",
         "Returns how many digits follow pos, without moving pos",
         "Returns the index of the next digit, without moving pos",
         "Returns how many integers are stored in the whole of buf"]),
      ("What happens if there are no more digits after pos?", [
         "It panics",
         "It returns 0",
         "It returns n",
         "It returns 4294967295"])]),
]


def check():
    for group, signature, names, questions in EXAM:
        assert "{name}" in signature, group
        assert CONTROL not in names and len(set(names)) == len(names), group
        for question, options in questions:
            assert len(options) == len(set(options)) == 4, (group, question)
    print("іспит складено правильно")


def run(model_name, revision):
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    tokenizer = AutoTokenizer.from_pretrained(model_name, revision=revision)
    model = AutoModelForCausalLM.from_pretrained(model_name, revision=revision, torch_dtype=torch.float32).eval()
    ids = [tokenizer.encode(letter, add_special_tokens=False)[0] for letter in LETTERS]

    def prompt(text):
        chat = [{"role": "user", "content": text}]
        return tokenizer.apply_chat_template(chat, add_generation_prompt=True, return_tensors="pt")

    def ask(code, question, options):
        """Return the mean probability of the correct answer and the number of option orders it won out of four."""
        total, won = 0.0, 0
        for shift in range(4):
            order = [(i + shift) % 4 for i in range(4)]
            listed = "\n".join(f"{letter}. {options[i]}" for letter, i in zip(LETTERS, order))
            text = f"A Rust function:\n\n    {code}\n\n{question}\n{listed}\n\nAnswer with one letter."
            with torch.no_grad():
                logits = model(prompt(text)).logits[0, -1, ids]
            chances = torch.softmax(logits, 0)
            right = order.index(0)
            total += chances[right].item()
            won += int(chances.argmax().item() == right)
        return total / 4, won

    def explain(code):
        inputs = prompt(f"A Rust function:\n\n    {code}\n\nIn one short sentence, what does it do?")
        with torch.no_grad():
            out = model.generate(inputs, max_new_tokens=50, do_sample=False,
                                 pad_token_id=tokenizer.eos_token_id)
        return " ".join(tokenizer.decode(out[0, inputs.shape[1]:], skip_special_tokens=True).split())

    print(f"## {model_name}\n")
    print("| функція | назва | оцінка | правильно | пояснення моделі |")
    print("|---|---|---|---|---|")
    for group, signature, names, questions in EXAM:
        for name in names + [CONTROL]:
            code = signature.format(name=name)
            results = [ask(code, question, options) for question, options in questions]
            score = sum(r[0] for r in results) / len(results)
            won = sum(r[1] for r in results)
            said = explain(code).replace("|", "/")
            print(f"| {group} | `{name}` | {score:.2f} | {won}/{4 * len(results)} | {said} |", flush=True)


if __name__ == "__main__":
    check()
    if sys.argv[1:] != ["--check"]:
        run(sys.argv[1], sys.argv[2])
