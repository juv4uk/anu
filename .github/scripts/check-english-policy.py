#!/usr/bin/env python3
"""Enforce the repository's English-first rules for maintained Anu files."""

from __future__ import annotations

import argparse
import ast
import io
import json
import re
import subprocess
import tokenize
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CYRILLIC = re.compile(r"[А-Яа-яЁёІіЇїЄєҐґ]")
WORD = re.compile(r"[a-z0-9]+")

TRANSLITERATED = {
    "audyt", "bekend", "biblioteka", "chytach", "chytaty", "chysla", "chyslo",
    "dilyty", "dovidnyk", "dokaz", "dodavannia", "hramatyka", "ispyt",
    "kontrpryklad", "konveier", "korin", "mezhi", "mnozhennia", "opys",
    "perebir", "perevirka", "perevirnyk", "pomylkamy", "porivniannia",
    "pryklad", "pryntsyp", "proba", "prohrama", "pysaty", "rezultaty",
    "samozbirannia", "slabkyi", "slovnyk", "suddia", "svidok", "uchytel",
    "uchen", "vymir", "vypravleni", "zavdannia", "znannia", "zvirka", "zvit",
}

# Intentional Unicode fixtures. Each exception has a reason and an owner.
ALLOWED_PATHS = {
    "cml/tests/fixtures/знання.lisp": "Ukrainian identifier fixture; owner: Anu project owner.",
    "cml/tests/fixtures/приклад.lisp": "Ukrainian source fixture; owner: Anu project owner.",
    "cml/tests/fixtures/програма.lisp": "Ukrainian source fixture; owner: Anu project owner.",
}

# These paths are not maintained Anu source.
EXCLUDED_PATH_REASONS = {
    "cml": "Preserved former CML project; owner: Anu project owner.",
    "build": "Generated build output; owner: project build process.",
    "dist": "Generated distribution output; owner: release process.",
    "target": "Compiler output; owner: Cargo.",
    "vendor": "Vendored upstream source; owner: upstream maintainers.",
    "third_party": "Third-party code; owner: upstream maintainers.",
    "external": "External submodule content; owner: upstream maintainers.",
    "generated": "Generated files are checked through their source inputs; owner: source generator.",
    "research/docs": "Dated research and specification snapshots imported from ecosystem; retained as historical records; owner: Anu project owner.",
    "research/plans": "Original dated research plans imported from ecosystem; retained as historical records; owner: Anu project owner.",
    "research/pryntsyp-4": "Frozen historical agent experiment and original evidence; owner: Anu project owner.",
    "research/pryntsyp-5": "Frozen historical agent experiment and original evidence; owner: Anu project owner.",
    "research/prototypes": "Preserved experimental prototype code and contemporaneous research records; owner: Anu project owner.",
}

# Frozen experiment prompts are deliberately kept byte-for-byte unchanged.
ALLOWED_UKRAINIAN_DOCS = {
    "experiments/agent-evaluation/description.md": "Frozen Ukrainian experiment input; preserve verbatim for reproducibility; owner: Anu project owner.",
    "experiments/agent-evaluation/tasks.md": "Frozen Ukrainian task prompt; preserve verbatim for reproducibility; owner: Anu project owner.",
    "experiments/agent-evaluation/2/description.md": "Frozen Ukrainian experiment input; preserve verbatim for reproducibility; owner: Anu project owner.",
    "experiments/agent-evaluation/2/tasks.md": "Frozen Ukrainian task prompt; preserve verbatim for reproducibility; owner: Anu project owner.",
}

CORE_DOCS = ("README.md", "AGENTS.md", "docs/LANGUAGE-POLICY.md")
PYTHON = {".py"}
LISP = {".lisp", ".scm", ".rkt", ".cl", ".el"}
HASH = {
    ".sh", ".bash", ".zsh", ".yml", ".yaml", ".toml", ".ini", ".cfg", ".bazel",
    ".conf", ".mk", ".service", ".gitignore", ".gitattributes",
}
ANTT = {".antt"}
PATCH = {".patch"}
C_STYLE = {
    ".rs", ".anu", ".rt", ".rattle", ".c", ".h", ".cc", ".cpp", ".hpp",
    ".js", ".jsx", ".ts", ".tsx", ".java", ".go",
}
XML = {".xml", ".html", ".htm", ".svg"}
WIRTH = {".w0", ".ebnf"}
TEST_ANNOTATION = re.compile(r"^// (?:output|input|panic|does not compile|refusal|hint):")


def excluded(path: str) -> bool:
    normalized = Path(path).as_posix()
    for marker in EXCLUDED_PATH_REASONS:
        if "/" in marker:
            if normalized == marker or normalized.startswith(marker + "/"):
                return True
        elif marker in Path(path).parts:
            return True
    return False


def path_error(path: str) -> str | None:
    if path in ALLOWED_PATHS or excluded(path):
        return None
    if CYRILLIC.search(path):
        return "Cyrillic characters are not allowed in maintained paths."
    bad = sorted(set(WORD.findall(path.lower())) & TRANSLITERATED)
    if bad:
        return "Ukrainian transliteration in path token(s): " + ", ".join(bad)
    return None


def add_comment_lines(out: list[tuple[int, str]], first: int, value: str) -> None:
    out.extend((first + i, line) for i, line in enumerate(value.splitlines() or [value]))


def python_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    try:
        for token in tokenize.generate_tokens(io.StringIO(source).readline):
            if token.type == tokenize.COMMENT:
                out.append((token.start[0], token.string))
    except (tokenize.TokenError, IndentationError):
        pass
    try:
        tree = ast.parse(source)
    except SyntaxError:
        tree = None
    if tree is not None:
        docstring_nodes = (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)
        for node in ast.walk(tree):
            if not isinstance(node, docstring_nodes) or not node.body:
                continue
            first = node.body[0]
            if (
                isinstance(first, ast.Expr)
                and isinstance(first.value, ast.Constant)
                and isinstance(first.value.value, str)
            ):
                add_comment_lines(out, first.lineno, first.value.value)
    return out


def semicolon_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line = 0, 1
    while i < len(source):
        ch = source[i]
        if ch == "\n":
            line += 1
            i += 1
        elif ch == '"':
            i += 1
            while i < len(source):
                if source[i] == "\\":
                    i += 2
                elif source[i] == '"':
                    i += 1
                    break
                else:
                    line += source[i] == "\n"
                    i += 1
        elif ch == ";":
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
            add_comment_lines(out, line, source[i:end])
            i = end
        else:
            i += 1
    return out


def hash_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line, quote, escaped = 0, 1, None, False
    while i < len(source):
        ch = source[i]
        if quote:
            if escaped:
                escaped = False
            elif ch == "\\" and quote != "'":
                escaped = True
            elif ch == quote:
                quote = None
            if ch == "\n":
                line += 1
                quote = None
                escaped = False
            i += 1
            continue
        if ch in ("'", '"'):
            quote = ch
        elif ch == "#" and (i == 0 or source[i - 1].isspace()):
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
            add_comment_lines(out, line, source[i:end])
            i = end
            continue
        elif ch == "\n":
            line += 1
        i += 1
    return out


def git_config_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    for line_number, line in enumerate(source.splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith(("#", ";")):
            add_comment_lines(out, line_number, stripped)
    return out


def skip_quote(source: str, start: int, quote: str) -> int:
    i = start + 1
    while i < len(source):
        if source[i] == "\\":
            i += 2
        elif source[i] == quote:
            return i + 1
        else:
            i += 1
    return len(source)


def antt_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line = 0, 1
    while i < len(source):
        if source[i] == '"':
            end = skip_quote(source, i, '"')
            line += source[i:end].count("\n")
            i = end
        elif source.startswith("--", i):
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
            add_comment_lines(out, line, source[i:end])
            i = end
        else:
            line += source[i] == "\n"
            i += 1
    return out


def c_style_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line = 0, 1
    while i < len(source):
        raw = re.match(r"(?:br|r)(#+)?\"", source[i:])
        if raw and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            ending = '"' + (raw.group(1) or "")
            end_at = source.find(ending, i + raw.end())
            end = len(source) if end_at < 0 else end_at + len(ending)
            line += source[i:end].count("\n")
            i = end
            continue
        ch = source[i]
        if ch == '"':
            end = skip_quote(source, i, '"')
            line += source[i:end].count("\n")
            i = end
            continue
        if ch == chr(96):
            end = skip_quote(source, i, chr(96))
            line += source[i:end].count("\n")
            i = end
            continue
        if ch == "'" and re.match(r"'(?:\\.|[^'\\])'", source[i:]):
            i = skip_quote(source, i, "'")
            continue
        if source.startswith("//", i):
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
            add_comment_lines(out, line, source[i:end])
            i = end
            continue
        if source.startswith("/*", i):
            first, start, depth = line, i, 1
            i += 2
            while i < len(source) and depth:
                if source.startswith("/*", i):
                    depth += 1
                    i += 2
                elif source.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    line += source[i] == "\n"
                    i += 1
            add_comment_lines(out, first, source[start:i])
            continue
        line += ch == "\n"
        i += 1
    return out


def patch_comments(source: str) -> list[tuple[int, str]]:
    added_lines = []
    for line in source.splitlines(keepends=True):
        if line.startswith("+") and not line.startswith("+++"):
            added_lines.append(line[1:])
        else:
            added_lines.append("\n" if line.endswith("\n") else "")
    return c_style_comments("".join(added_lines))


def xml_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line = 0, 1
    while True:
        start = source.find("<!--", i)
        if start < 0:
            return out
        marker = source.find("-->", start + 4)
        end = len(source) if marker < 0 else marker + 3
        add_comment_lines(out, line + source[i:start].count("\n"), source[start:end])
        line += source[i:end].count("\n")
        i = end


def wirth_comments(source: str) -> list[tuple[int, str]]:
    out: list[tuple[int, str]] = []
    i, line = 0, 1
    while i < len(source):
        if source[i] in ('"', "'"):
            end = skip_quote(source, i, source[i])
            line += source[i:end].count("\n")
            i = end
        elif source.startswith("(*", i):
            first, start, depth = line, i, 1
            i += 2
            while i < len(source) and depth:
                if source.startswith("(*", i):
                    depth += 1
                    i += 2
                elif source.startswith("*)", i):
                    depth -= 1
                    i += 2
                else:
                    line += source[i] == "\n"
                    i += 1
            add_comment_lines(out, first, source[start:i])
        else:
            line += source[i] == "\n"
            i += 1
    return out


def comments_for(path: str, source: str) -> list[tuple[int, str]]:
    suffix, name = Path(path).suffix.lower(), Path(path).name
    if name == ".gitmodules":
        return git_config_comments(source)
    if suffix in PATCH:
        return patch_comments(source)
    if suffix in PYTHON:
        return python_comments(source)
    if suffix in ANTT:
        return antt_comments(source)
    if suffix in LISP:
        return semicolon_comments(source)
    if suffix in HASH or name in {"Makefile", "Dockerfile", ".gitignore", ".gitattributes"}:
        return hash_comments(source)
    if suffix in C_STYLE:
        return c_style_comments(source)
    if suffix in XML:
        return xml_comments(source)
    if suffix in WIRTH:
        return wirth_comments(source)
    return []


def comment_for_policy(path: str, comment: str) -> str:
    # Expected localized output is data, introduced by an English test marker.
    if path.startswith("tests/") and path.endswith(".anu"):
        match = TEST_ANNOTATION.match(comment)
        if match:
            return match.group(0)
    if path.startswith("experiments/exhaustive-checking/") and path.endswith(".anu"):
        match = TEST_ANNOTATION.match(comment)
        if match:
            return match.group(0)
    return comment


def sibling_link_exists(source: str, basename: str) -> bool:
    return re.search(r"\]\([^)]*" + re.escape(basename) + r"(?:#[^)]*)?\)", source, re.I) is not None


def read_text(path: str) -> str | None:
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return None


def markdown_prose_lines(source: str):
    """Yield prose lines, excluding fenced and inline code."""
    fence_char, fence_size = None, 0
    tick = re.escape(chr(96))
    for number, line in enumerate(source.splitlines(), 1):
        stripped = line.lstrip()
        marker = re.match("(" + tick + r"{3,}|~{3,})", stripped)
        if fence_char is None:
            if marker:
                fence_char, fence_size = marker.group(1)[0], len(marker.group(1))
                continue
            yield number, re.sub(tick + r"+.*?" + tick + r"+", "", line)
        elif marker and marker.group(1)[0] == fence_char and len(marker.group(1)) >= fence_size:
            fence_char, fence_size = None, 0


def transliterated_tokens(text: str) -> list[str]:
    """Return known Ukrainian transliteration tokens in prose."""
    return sorted(set(WORD.findall(text.lower())) & TRANSLITERATED)


def pair_errors(path: str, english: str | None, ukrainian: str | None) -> list[str]:
    uk_path = path[:-3] + ".uk.md"
    if english is None or ukrainian is None:
        return [f"{path}: missing required Ukrainian counterpart {uk_path}."]
    errors = []
    if not sibling_link_exists(english, Path(uk_path).name):
        errors.append(f"{path}: add a link to {Path(uk_path).name}.")
    if not sibling_link_exists(ukrainian, Path(path).name):
        errors.append(f"{uk_path}: add a reciprocal link to {Path(path).name}.")
    return errors


def check_pair(path: str) -> list[str]:
    if path in ALLOWED_UKRAINIAN_DOCS or excluded(path):
        return []
    if not path.endswith(".md") or path.endswith(".uk.md"):
        return []
    return pair_errors(path, read_text(path), read_text(path[:-3] + ".uk.md"))


def self_test() -> None:
    fixture_path = ROOT / ".github" / "scripts" / "english-policy-fixtures.json"
    fixtures = json.loads(fixture_path.read_text(encoding="utf-8"))
    assert path_error(fixtures["path_cyrillic"])
    assert path_error(fixtures["path_transliteration"])
    assert path_error("MEZHI.md")
    assert path_error("cml/tests/fixtures/знання.lisp") is None
    assert not excluded("research/README.md")
    assert not excluded("research/RATTLE-VALIDATION.md")
    assert not excluded("research/rattle-guide/01-frontend.md")
    assert excluded("research/docs/language/CHARTER-2026-12-23.uk.md")
    assert excluded("research/plans/LANGUAGE-CORE-PROGRAM-151-159-2026-12-23.uk.md")
    assert excluded("research/pryntsyp-4/README.md")
    assert excluded("research/pryntsyp-5/README.md")
    assert excluded("research/prototypes/rattle_w0/README.md")
    assert any(CYRILLIC.search(value) for _, value in python_comments(fixtures["python_comment"]))
    assert python_comments(fixtures["python_string"]) == []
    assert any(CYRILLIC.search(value) for _, value in python_comments(fixtures["python_docstring"]))
    assert any(CYRILLIC.search(value) for _, value in c_style_comments(fixtures["c_style_comment"]))
    assert any(CYRILLIC.search(value) for _, value in comments_for("BUILD.bazel", fixtures["bazel_comment"]))
    assert comments_for("BUILD.bazel", fixtures["bazel_string"]) == []
    assert any(CYRILLIC.search(value) for _, value in comments_for("Lib.antt", fixtures["antt_comment"]))
    assert comments_for("Lib.antt", fixtures["antt_string"]) == []
    assert comments_for("dialect.patch", fixtures["patch_comments"]) == [
        (4, "/// Український коментар")
    ]
    assert comments_for(".gitmodules", fixtures["git_config_comments"]) == [
        (1, "# Український коментар"),
        (2, "; Український коментар"),
    ]
    assert len(semicolon_comments('(print "; data") ; real comment\n')) == 1
    assert len(wirth_comments('MODULE Demo; (* real comment *) END Demo;\n')) == 1
    annotation = fixtures["test_annotation"].strip()
    assert comment_for_policy("tests/core/example.anu", annotation) == "// output:"
    assert comment_for_policy("tools/core.py", annotation) == annotation
    prose = list(markdown_prose_lines(fixtures["markdown"]))
    assert any(CYRILLIC.search(line) for _, line in prose)
    assert not any("коментар у прикладі" in line for _, line in prose)
    transliterated_prose = list(markdown_prose_lines(fixtures["markdown_transliteration"]))
    assert any("opys" in transliterated_tokens(line) for _, line in transliterated_prose)
    assert not any(
        transliterated_tokens(line)
        for _, line in markdown_prose_lines("The legacy flag is `--opys`.")
    )
    assert pair_errors(
        fixtures["missing_pair"]["path"],
        fixtures["missing_pair"]["english"],
        fixtures["missing_pair"]["ukrainian"],
    )
    assert any("reciprocal link" in error for error in pair_errors(
        fixtures["missing_reciprocal"]["path"],
        fixtures["missing_reciprocal"]["english"],
        fixtures["missing_reciprocal"]["ukrainian"],
    ))
    assert not pair_errors(
        "docs/example.md",
        "# Example\n\n[Ukrainian version](example.uk.md)",
        "# Приклад\n\n[English version](example.md)",
    )
    for entries in (ALLOWED_PATHS, EXCLUDED_PATH_REASONS, ALLOWED_UKRAINIAN_DOCS):
        assert all("owner:" in reason.lower() for reason in entries.values())
    assert sibling_link_exists("[Ukrainian version](README.uk.md)", "README.uk.md")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, check=True, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    ).stdout


def main() -> int:
    parser = argparse.ArgumentParser(description="Check new English-first policy violations.")
    parser.add_argument("--base", required=True, help="Base commit to compare with HEAD.")
    args = parser.parse_args()
    try:
        git("cat-file", "-e", args.base + "^{commit}")
        diff = git("diff", "--no-ext-diff", "--find-renames", "--unified=0", args.base + "...HEAD", "--")
        status = git("diff", "--name-status", "--find-renames", args.base + "...HEAD", "--")
    except subprocess.CalledProcessError as error:
        print("ENGLISH-POLICY: cannot compute the change set.")
        print(error.stderr.strip())
        return 2

    try:
        self_test()
    except (AssertionError, OSError, json.JSONDecodeError) as error:
        print("ENGLISH-POLICY: internal self-test failed.")
        print(str(error))
        return 2

    added_lines: dict[str, set[int]] = {}
    current_path, current_line = None, 0
    for row in diff.splitlines():
        if row.startswith("+++ b/"):
            current_path = row[6:]
            added_lines.setdefault(current_path, set())
        elif row.startswith("@@"):
            match = re.search(r"\+(\d+)(?:,(\d+))?", row)
            if match:
                current_line = int(match.group(1))
        elif row.startswith("+") and not row.startswith("+++"):
            if current_path is not None:
                added_lines.setdefault(current_path, set()).add(current_line)
                current_line += 1
        elif row.startswith(" ") and current_path is not None:
            current_line += 1

    changed_paths = set(added_lines)
    added_paths = {
        fields[1] for row in status.splitlines()
        if (fields := row.split("\t")) and fields[0] == "A" and len(fields) == 2
    }
    candidate_paths = set(added_paths)
    for row in status.splitlines():
        fields = row.split("\t")
        if fields[0].startswith(("R", "C")) and len(fields) >= 3:
            candidate_paths.add(fields[-1])

    errors = []

    # Check every tracked maintained path, including destinations of renames.
    tracked_paths = git("ls-files").splitlines()
    for path in sorted(set(tracked_paths) | candidate_paths):
        violation = path_error(path)
        if violation:
            errors.append(f"{path}: {violation}")

    # Scan all maintained source comments, not only new lines.
    for path in sorted(tracked_paths):
        if excluded(path) or path in ALLOWED_PATHS:
            continue
        source = read_text(path)
        if source is None:
            continue
        for number, comment in comments_for(path, source):
            checked_comment = comment_for_policy(path, comment)
            if CYRILLIC.search(checked_comment):
                errors.append(f"{path}:{number}: non-English source comment; rewrite it in simple English.")
            else:
                tokens = transliterated_tokens(checked_comment)
                if tokens:
                    errors.append(
                        f"{path}:{number}: transliterated Ukrainian comment token(s) "
                        + ", ".join(tokens) + "; rewrite the comment in simple English."
                    )

    # Scan canonical Markdown prose and enforce complete reciprocal pairs.
    tracked_markdown = git("ls-files", "--", "*.md").splitlines()
    for path in sorted(tracked_markdown):
        if not path.endswith(".md") or path.endswith(".uk.md"):
            continue
        if excluded(path) or path in ALLOWED_UKRAINIAN_DOCS:
            continue
        source = read_text(path)
        if source is not None:
            for number, content in markdown_prose_lines(source):
                if CYRILLIC.search(content):
                    errors.append(
                        f"{path}:{number}: Ukrainian text in an English canonical document; "
                        "move it to the .uk.md counterpart."
                    )
                tokens = transliterated_tokens(content)
                if tokens:
                    errors.append(
                        f"{path}:{number}: transliterated Ukrainian text in an English canonical document: "
                        + ", ".join(tokens)
                        + "; use an English term or move the text to the .uk.md counterpart."
                    )
        errors.extend(check_pair(path))

    if errors:
        print("ENGLISH-POLICY: FAIL")
        for error in sorted(set(errors)):
            print("- " + error)
        return 1
    print(f"ENGLISH-POLICY: PASS (tracked files={len(tracked_paths)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
