"""Compare token counts for the same diagnostics and code in Ukrainian and English.

    tokens.py TOKENIZER_DIRECTORY     (run from the anu repository; downloads nothing)
"""
import glob
import os
import subprocess
import sys

from transformers import AutoTokenizer

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import core_check as c  # noqa: E402

tok = AutoTokenizer.from_pretrained(sys.argv[1], local_files_only=True)


def n(text):
    return len(tok(text, add_special_tokens=False)["input_ids"])


def row(name, uk, en):
    print(f"{name}: Ukrainian {n(uk)} tokens / {len(uk)} characters; English {n(en)} / {len(en)}; ratio {n(uk) / n(en):.2f}x")


pairs = list(c.HINTS.values()) + [c.METHODS, c.STRINGS] + [(a[2], a[4]) for a in c.ADVICE]
row("Compiler hints", "\n".join(p[0] for p in pairs), "\n".join(p[1] for p in pairs))

said = {"uk": [], "en": []}
for path in sorted(glob.glob(os.path.join(ROOT, "tests", "core", "forbidden", "*.anu"))):
    for lang in said:
        os.environ["CORE_LANG"] = lang
        try:
            text, place = c.assemble(path)
            c.Parser(text).program()
        except c.Outside as error:
            said[lang].append(c.refusal(error, place))
row(f"Full compiler refusals ({len(said['en'])} cases)", "\n".join(said["uk"]), "\n".join(said["en"]))


def old(path):
    return subprocess.check_output(["git", "show", f"498fe025:research/rattle/{path}"]).decode("utf-8")


def code(text):
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


before = "".join(code(old(p)) for p in ("core/09-perevirnyk.rt", "core/10-stek-i-chysla.rt", "biblioteka/chysla.rt"))
now = subprocess.check_output(["git", "show", "eb975d64:research/rattle/core/09-checker.rt"]).decode("utf-8")
now = code(now) + "".join(code(open(os.path.join(ROOT, p), encoding="utf-8").read()) for p in ("tests/core/10-stack-and-numbers.anu", "lib/numbers.anu"))
row("Code without comments: transliterated names vs English names", before, now)

ukrainian_reference = open(os.path.join(ROOT, "docs", "reference", "language.uk.md"), encoding="utf-8").read()
print(f"Ukrainian language reference: {n(ukrainian_reference)} tokens, {len(ukrainian_reference)} characters")
