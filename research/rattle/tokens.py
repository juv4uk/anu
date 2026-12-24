"""Скільки токенів коштують ті самі повідомлення й код українською та англійською.

    tokens.py ТЕКА_ТОКЕНІЗАТОРА     (запускати з research/rattle; нічого не качає)
"""
import glob
import os
import subprocess
import sys

from transformers import AutoTokenizer

sys.path.insert(0, os.getcwd())
import core_check as c  # noqa: E402

tok = AutoTokenizer.from_pretrained(sys.argv[1], local_files_only=True)


def n(text):
    return len(tok(text, add_special_tokens=False)["input_ids"])


def row(name, uk, en):
    print(f"{name}: укр {n(uk)} токенів / {len(uk)} знаків; англ {n(en)} / {len(en)}; у {n(uk) / n(en):.2f} раза")


pairs = list(c.HINTS.values()) + [c.METHODS, c.STRINGS] + [(a[2], a[4]) for a in c.ADVICE]
row("поради", "\n".join(p[0] for p in pairs), "\n".join(p[1] for p in pairs))

said = {"uk": [], "en": []}
for path in sorted(glob.glob("core/forbidden/*.rt")):
    for lang in said:
        os.environ["CORE_LANG"] = lang
        try:
            text, place = c.assemble(path)
            c.Parser(text).program()
        except c.Outside as error:
            said[lang].append(c.refusal(error, place))
row(f"повні відмови ({len(said['en'])} прикладів)", "\n".join(said["uk"]), "\n".join(said["en"]))


def old(path):
    return subprocess.check_output(["git", "show", f"498fe025:research/rattle/{path}"]).decode("utf-8")


def code(text):
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


before = "".join(code(old(p)) for p in ("core/09-perevirnyk.rt", "core/10-stek-i-chysla.rt", "biblioteka/chysla.rt"))
now = subprocess.check_output(["git", "show", "eb975d64:research/rattle/core/09-checker.rt"]).decode("utf-8")
now = code(now) + "".join(code(open(p, encoding="utf-8").read()) for p in ("core/10-stack-and-numbers.rt", "lib/numbers.rt"))
row("код без коментарів, імена трансліт проти англійських", before, now)

zvit = open("ZVIT.md", encoding="utf-8").read()
print(f"ZVIT.md (опис, українською): {n(zvit)} токенів, {len(zvit)} знаків")
