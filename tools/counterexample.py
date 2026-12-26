#!/usr/bin/env python3
# SPDX-License-Identifier: LicenseRef-VOLNOSTI
"""Convert a Rattle log into one line per unproved goal, showing its location, goal, and counterexample values.

    counterexample.py LOG...

Example:
    divide, lib.rt:5 `a / b` (nonzero_div-result): false when b = 0, a = 0

Source paths in the log are relative to the build directory, so run this tool
from that directory.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from core_check import t  # noqa: E402

ERROR = re.compile(r"error: `([^`]+)` has goals")
PLACE = re.compile(r"^\s*--> (.+?):\d+:\d+")
GOAL = re.compile(r"^\s*goal (.+?), line (\d+) :")
# Accept only `known.name = value` pairs; expressions such as `Prim... known.args.x 2` are not values.
VALUE = re.compile(r"`known\.([\w.-]+)` = `([^`]*)`")


def source_line(path, number):
    """Return line number from path, or an empty string when the file is missing."""
    if not path or not os.path.isfile(path):
        return ""
    with open(path, encoding="utf-8") as source:
        lines = source.read().split("\n")
    return lines[number - 1].strip() if 0 < number <= len(lines) else ""


def name_of(known):
    """args.b -> b; r.result -> result; loop-i.i -> i."""
    return known.split(".", 1)[1] if "." in known else known


def goals(log):
    """Parse a Rattle log into (function, file, line, goal, {name: value}) records."""
    found, function, path, values = [], None, None, None
    for line in log.split("\n"):
        if match := ERROR.search(line):
            function, path, values = match[1], None, None
        elif function and (match := PLACE.match(line)):
            path = match[1]
        elif function and (match := GOAL.match(line)):
            values = {}
            found.append((function, path, int(match[2]), match[1], values))
        elif "if a goal is false" in line:
            values = None
        elif values is not None and line.strip().startswith("--"):
            for known, value in VALUE.findall(line):
                values[name_of(known)] = value
    return found


def lines(log):
    for function, path, number, goal, values in goals(log):
        code = source_line(path, number)
        where = f"{os.path.basename(path)}:{number}" if path else t("рядок", "line") + f" {number}"
        shown = ", ".join(f"{name} = {value}" for name, value in values.items())
        verdict = (t("хибно, коли ", "false when ") + shown if shown
                   else t("не доведено, значень Rattle не назвав", "not proved; Rattle named no values"))
        yield f"{function}, {where} {f'`{code}` ' if code else ''}({goal}): {verdict}"


def main():
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8", errors="replace") as log:
            name = os.path.splitext(os.path.basename(path))[0]
            for line in lines(log.read()):
                print(f"{name}: {line}")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    main()
