#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Vocabulary reader: estimate which words in a function name co-occur with words in its documentation.

    vocabulary.py [LIBRARY_DIRECTORY]     run the same exam as the larger models

The reader learns only from Rust standard-library documentation (rust-src),
not from our language or from explanations written by the naming author. It
sees only names, not signatures. An unknown name (or `f`) scores exactly
0.25. A question scores 1 when the correct option is the unique top choice,
1/k when it ties with k options, and 0 otherwise.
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

SMOOTHING = 10  # Number of "imaginary" functions with average words; a rare word carries little information.
STOP = set("a an and are as at be but by can do does for from has have if in into is it its not of on "
           "or other so such than that the then there this to was what when which will with x buf".split())


def words(text):
    """Return text words with simple stemming: panics and panicked become panic."""
    found = []
    for word in re.findall(r"[a-z][a-z0-9]*", text.lower()):
        for ending in ("ing", "ed", "s"):
            if len(word) > len(ending) + 3 and word.endswith(ending) and not word.endswith("ss"):
                word = word[:-len(ending)]
                break
        found.append(word)
    return [w for w in found if len(w) > 1 and w not in STOP]  # A single letter (`f`, `n`) is not a word.


def functions(library, skip=None):
    """Return all documented (function name, description) pairs, skipping code examples."""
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
                    # Attributes between documentation and fn do not end the documentation block.
                    if not re.match(r"[\w\"=,()\[\] ]*[\]),]$", text):
                        doc, fenced = [], False
    return found


def library_path():
    """Return the source directory for the standard library (from the rust-src component)."""
    root = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    return os.path.join(root, "lib", "rustlib", "src", "rust", "library")


class Reader:
    def __init__(self, pairs):
        self.total = len(pairs)
        self.seen = collections.Counter()      # Number of descriptions containing the word.
        self.named = collections.Counter()     # Number of names containing the word.
        self.together = collections.defaultdict(collections.Counter)
        for name, doc in pairs:
            described = set(words(doc))
            self.seen.update(described)
            for part in set(words(name.replace("_", " "))):
                self.named[part] += 1
                self.together[part].update(described)

    def link(self, part, word):
        """Measure how much more often word appears in a description when part appears in the name."""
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
        """Return the three description words most strongly associated with the name."""
        parts = [p for p in words(name.replace("_", " ")) if self.named[p]]
        near = {w for p in parts for w, n in self.together[p].items() if n >= 3}
        best = sorted(near, key=lambda w: (-sum(self.link(p, w) for p in parts), w))[:3]
        return ", ".join(best) if parts else "unknown name"

    def mark(self, name, options):
        scores = [round(self.score(name, option), 9) for option in options]
        return 1 / scores.count(scores[0]) if scores[0] == max(scores) else 0.0


def main():
    check()
    library = sys.argv[1] if sys.argv[1:] else library_path()
    pairs = functions(library)
    if len(pairs) < 1000:
        sys.exit(f"Not enough documentation entries ({len(pairs)}); is the rust-src component installed at {library}?")
    reader = Reader(pairs)
    print(f"## Vocabulary reader ({len(pairs)} documented Rust functions)\n")
    print("| Function | Name | Score | Associated documentation words |")
    print("|---|---|---|---|")
    for group, _, names, questions in EXAM:
        for name in names + [CONTROL]:
            marks = [reader.mark(name, options) for _, options in questions]
            print(f"| {group} | `{name}` | {sum(marks) / len(marks):.2f} | {reader.why(name)} |")


if __name__ == "__main__":
    main()
