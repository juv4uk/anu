#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Власний читач назв: рахує, які слова назви з якими словами опису трапляються разом.

    vocabulary.py [ТЕКА_library]     скласти той самий іспит, що й великі моделі

Вчиться лише з документації стандартної бібліотеки Rust (компонент rust-src), не
з нашої мови й не з пояснень того, хто придумав назви. Підписів не бачить, тільки
назву: незнана назва (чи `f`) дає рівно 0,25. Оцінка питання: 1, якщо правильний
варіант єдиний найкращий; 1/k, якщо ділить перше місце з k; інакше 0.
"""
import collections
import glob
import math
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from evaluate import CONTROL, EXAM, check  # noqa: E402

SMOOTHING = 10  # скільки "уявних" функцій із середніми словами: рідке слово майже нічого не каже
STOP = set("a an and are as at be but by can do does for from has have if in into is it its not of on "
           "or other so such than that the then there this to was what when which will with x buf".split())


def words(text):
    """Слова тексту, грубо зведені до основи: panics, panicked -> panic."""
    found = []
    for word in re.findall(r"[a-z][a-z0-9]*", text.lower()):
        for ending in ("ing", "ed", "s"):
            if len(word) > len(ending) + 3 and word.endswith(ending) and not word.endswith("ss"):
                word = word[:-len(ending)]
                break
        found.append(word)
    return [w for w in found if len(w) > 1 and w not in STOP]  # одна літера (`f`, `n`) не слово


def functions(library, skip=None):
    """{(назва, опис)} усіх задокументованих функцій; приклади коду в описі пропущено."""
    found = set()
    for path in glob.glob(os.path.join(library, "**", "*.rs"), recursive=True):
        if skip and skip in path:
            continue
        with open(path, encoding="utf-8", errors="replace") as source:
            doc, fenced = [], False
            for line in source:
                text = line.strip()
                if text.startswith("///"):
                    body = text[3:]
                    if body.strip().startswith("```"):
                        fenced = not fenced
                    elif not fenced:
                        doc.append(body)
                    continue
                name = re.match(r"(?:pub(?:\([^)]*\))? )?(?:const )?(?:unsafe )?(?:async )?fn (\w+)", text)
                if name and doc:
                    found.add((name[1], " ".join(doc)))
                if name or not (text.startswith("#") or text.startswith("//") or not text):
                    # атрибути між описом і fn лишають опис чинним
                    if not re.match(r"[\w\"=,()\[\] ]*[\]),]$", text):
                        doc, fenced = [], False
    return found


def library_path():
    """Тека з вихідним кодом стандартної бібліотеки (компонент rust-src)."""
    root = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    return os.path.join(root, "lib", "rustlib", "src", "rust", "library")


class Reader:
    def __init__(self, pairs):
        self.total = len(pairs)
        self.seen = collections.Counter()      # у скількох описах є слово
        self.named = collections.Counter()     # у скількох назвах є слово
        self.together = collections.defaultdict(collections.Counter)
        for name, doc in pairs:
            described = set(words(doc))
            self.seen.update(described)
            for part in set(words(name.replace("_", " "))):
                self.named[part] += 1
                self.together[part].update(described)

    def link(self, part, word):
        """Наскільки частіше слово word стоїть в описі, коли в назві є part."""
        if not self.named[part] or not self.seen[word]:
            return 0.0
        usual = self.seen[word] / self.total
        here = (self.together[part][word] + SMOOTHING * usual) / (self.named[part] + SMOOTHING)
        return math.log(here / usual)

    def score(self, name, option):
        known = [w for w in words(option) if self.seen[w]]
        if not known:
            return 0.0
        return sum(self.link(p, w) for p in words(name.replace("_", " ")) for w in known) / len(known)

    def why(self, name):
        """Три слова опису, найтісніше пов'язані з назвою."""
        parts = [p for p in words(name.replace("_", " ")) if self.named[p]]
        near = {w for p in parts for w, n in self.together[p].items() if n >= 3}
        best = sorted(near, key=lambda w: (-sum(self.link(p, w) for p in parts), w))[:3]
        return ", ".join(best) if parts else "назви не знає"

    def mark(self, name, options):
        scores = [round(self.score(name, option), 9) for option in options]
        return 1 / scores.count(scores[0]) if scores[0] == max(scores) else 0.0


def main():
    check()
    library = sys.argv[1] if sys.argv[1:] else library_path()
    pairs = functions(library)
    if len(pairs) < 1000:
        sys.exit(f"замало описів ({len(pairs)}): чи є компонент rust-src у {library}?")
    reader = Reader(pairs)
    print(f"## власний читач ({len(pairs)} функцій із документації Rust)\n")
    print("| функція | назва | оцінка | слова, які вона викликає |")
    print("|---|---|---|---|")
    for group, _, names, questions in EXAM:
        for name in names + [CONTROL]:
            marks = [reader.mark(name, options) for _, options in questions]
            print(f"| {group} | `{name}` | {sum(marks) / len(marks):.2f} | {reader.why(name)} |")


if __name__ == "__main__":
    main()
