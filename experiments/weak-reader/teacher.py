#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Вчитель: мала відкрита модель відповідає на тисячі питань про назви функцій.

    teacher.py МОДЕЛЬ РЕВІЗІЯ ФАЙЛ.jsonl

Питання складаються з документації стандартної бібліотеки Rust: назва і чотири
перші речення описів, з яких одне - її власне (стоїть у списку першим). Модель
бачить лише назву. У файл пишеться, яку ймовірність вона дала кожному варіанту,
усередині чотирьох порядків, щоб місце не впливало. Туди ж - наш іспит.
"""
import json
import os
import random
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from evaluate import CONTROL, EXAM  # noqa: E402
from vocabulary import functions, library_path  # noqa: E402

SEED, TRAIN, TEST = 1, 1500, 300
SKIP = "stdarch"  # машинні інструкції (_mm256_...): це не назви, якими пишуть люди


def first_sentence(doc):
    text = re.sub(r"\[`?([^\]`]*)`?\](\([^)]*\))?", r"\1", " ".join(doc.split())).replace("`", "")
    return re.split(r"(?<=\.)\s", text.split(" # ")[0])[0].strip()


def questions(pairs):
    """Питання з відомою відповіддю: {частина, назва, варіанти}; перший варіант правильний."""
    described = {}
    for name, doc in sorted(pairs):
        sentence = first_sentence(doc)
        if len(name) >= 3 and 25 <= len(sentence) <= 160 and name not in sentence:
            described.setdefault(name, sentence)
    chance = random.Random(SEED)
    names = sorted(described)
    chance.shuffle(names)
    sentences = sorted(set(described.values()))
    for number, name in enumerate(names[:TRAIN + TEST]):
        others = [s for s in chance.sample(sentences, 8) if s != described[name]][:3]
        yield {"set": "train" if number < TRAIN else "test", "name": name,
               "options": [described[name]] + others}
    for group, _, candidates, asked in EXAM:
        for name in candidates + [CONTROL]:
            for index, (_, options) in enumerate(asked):
                yield {"set": "exam", "group": group, "question": index, "name": name, "options": options}


def main():
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    model_name, revision, output = sys.argv[1:4]
    tokenizer = AutoTokenizer.from_pretrained(model_name, revision=revision)
    model = AutoModelForCausalLM.from_pretrained(model_name, revision=revision, torch_dtype=torch.float32).eval()
    ids = [tokenizer.encode(letter, add_special_tokens=False)[0] for letter in "ABCD"]
    pairs = functions(library_path(), SKIP)
    with open(output, "w", encoding="utf-8", newline="\n") as target:
        for number, item in enumerate(questions(pairs)):
            chances = [0.0] * 4
            for shift in range(4):
                order = [(i + shift) % 4 for i in range(4)]
                listed = "\n".join(f"{letter}. {item['options'][i]}" for letter, i in zip("ABCD", order))
                text = (f"A Rust function is named `{item['name']}`. Which description fits it best?\n"
                        f"{listed}\n\nAnswer with one letter.")
                prompt = tokenizer.apply_chat_template([{"role": "user", "content": text}],
                                                       add_generation_prompt=True, return_tensors="pt")
                with torch.no_grad():
                    share = torch.softmax(model(prompt).logits[0, -1, ids], 0).tolist()
                for position, option in enumerate(order):
                    chances[option] += share[position] / 4
            item["teacher"] = chances
            target.write(json.dumps(item, ensure_ascii=False) + "\n")
            if number % 100 == 0:
                print(f"питання {number}", file=sys.stderr, flush=True)


if __name__ == "__main__":
    main()
