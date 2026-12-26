#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Student: a simple linear model trained to predict the teacher's answers.

    student.py ANSWERS.jsonl [LIBRARY_DIRECTORY]

Features for each (name, option) pair include shared words, shared prefixes,
the vocabulary.py score, and name-word/option-word pairs. Training uses only
the train subset. All reported metrics use unseen names. Random baseline: 25%.
"""
import collections
import json
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from vocabulary import Reader, functions, library_path, words  # noqa: E402
from teacher import SKIP  # noqa: E402

EPOCHS, RATE, DECAY = 15, 0.2, 1e-4  # Chosen in advance; not tuned against the test set.


def features(reader, name, option):
    parts, said = set(words(name.replace("_", " "))), set(words(option))
    found = {"same": len(parts & said) / max(len(parts), 1),
             "start": len({p[:4] for p in parts} & {w[:4] for w in said}) / max(len(parts), 1),
             "count": reader.score(name, option),
             "length": len(said) / 20}
    for p in parts:
        for w in said:
            found[p + " " + w] = 1 / math.sqrt(len(parts) * len(said))
    return found


def shares(weights, rows):
    scores = [sum(weights.get(k, 0.0) * v for k, v in row.items()) for row in rows]
    top = max(scores)
    exp = [math.exp(s - top) for s in scores]
    return [e / sum(exp) for e in exp]


def train(data):
    weights = collections.defaultdict(float)
    chance = random.Random(1)
    for epoch in range(EPOCHS):
        chance.shuffle(data)
        step = RATE / (1 + epoch / 5)
        for rows, teacher in data:
            guess = shares(weights, rows)
            for row, mine, theirs in zip(rows, guess, teacher):
                for key, value in row.items():
                    weights[key] += step * ((theirs - mine) * value - DECAY * weights[key])
    return weights


def best(values):
    """Return the index of the unique maximum, or None when the top score is tied."""
    top = max(values)
    return values.index(top) if sum(v > top - 1e-9 for v in values) == 1 else None


def agreement(rows):
    """Return the fraction of questions with matching choices; a tie counts as one quarter, the random baseline."""
    return sum(0.25 if a is None or b is None else float(a == b) for a, b in rows) / len(rows)


def correlation(a, b):
    mean_a, mean_b = sum(a) / len(a), sum(b) / len(b)
    top = sum((x - mean_a) * (y - mean_b) for x, y in zip(a, b))
    bottom = math.sqrt(sum((x - mean_a) ** 2 for x in a) * sum((y - mean_b) ** 2 for y in b))
    return top / bottom if bottom else 0.0


def main():
    with open(sys.argv[1], encoding="utf-8") as source:
        items = [json.loads(line) for line in source]
    library = sys.argv[2] if sys.argv[2:] else library_path()
    unseen = {i["name"] for i in items if i["set"] != "train"}
    # The baseline reader also excludes descriptions of the test names.
    reader = Reader({(n, d) for n, d in functions(library, SKIP) if n not in unseen})
    rows = lambda item: [features(reader, item["name"], o) for o in item["options"]]
    weights = train([(rows(i), i["teacher"]) for i in items if i["set"] == "train"])
    test = [i for i in items if i["set"] == "test"]
    learned = sum(i["set"] == "train" for i in items)
    student = [shares(weights, rows(i)) for i in test]
    counter = [[reader.score(i["name"], o) for o in i["options"]] for i in test]

    print(f"## Student model: {learned} training answers, {len(test)} held-out names\n")
    print("| Model | Top-choice accuracy | Agreement with teacher |")
    print("|---|---|---|")
    teacher_top = [best(i["teacher"]) for i in test]
    for title, answers in (("Teacher (large)", [i["teacher"] for i in test]),
                           ("Student (small)", student), ("Word-count baseline", counter)):
        tops = [best(a) for a in answers]
        right = agreement([(t, 0) for t in tops])
        print(f"| {title} | {right:.0%} | {agreement(list(zip(tops, teacher_top))):.0%} |")

    exam = collections.defaultdict(lambda: ([], []))
    for item in (i for i in items if i["set"] == "exam"):
        theirs, mine = exam[item["group"], item["name"]]
        theirs.append(item["teacher"][0])
        mine.append(shares(weights, rows(item))[0])
    print("\n| Function | Name | Teacher score | Student score |")
    print("|---|---|---|---|")
    all_theirs, all_mine = [], []
    for (group, name), (theirs, mine) in exam.items():
        a, b = sum(theirs) / len(theirs), sum(mine) / len(mine)
        all_theirs.append(a)
        all_mine.append(b)
        print(f"| {group} | `{name}` | {a:.2f} | {b:.2f} |")
    print(f"\nScore correlation on the held-out exam: {correlation(all_theirs, all_mine):.2f}")


if __name__ == "__main__":
    main()
