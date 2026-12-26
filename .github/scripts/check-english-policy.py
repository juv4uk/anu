#!/usr/bin/env python3
"""Reject new violations of the repository English-first policy."""

from __future__ import annotations

import argparse
import io
import re
import subprocess
import tokenize
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CYRILLIC = re.compile(r"[А-Яа-яЁёІіЇїЄєҐґ]")
WORD = re.compile(r"[a-z0-9]+")

# Known Ukrainian transliterations only; this is not a general language detector.
TRANSLITERATED = {
    "chytach", "hramatyka", "kontrpryklad", "mezhi", "perebir",
    "perevirka", "porivniannia", "pryklad", "prohrama", "rezultaty",
    "samozbirannia", "slabkyi", "znannia", "zvit", "vypravleni", "pomylkamy",
}

# Deliberate Unicode fixtures. Every exception has a reason and an owner.
ALLOWED_PATHS = {
    "cml/tests/fixtures/знання.lisp": "Ukrainian identifier fixture; owner: Anu project owner.",
    "tools/core.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/core_check.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/testy.py": "Legacy development utility retains Ukrainian comments and test labels; migrate source comments under #761.",
    "tools/compiler_fuzz.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/fuzz.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/prove.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/counterexample.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/verify.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/tokens.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "tools/empty_program_size.py": "Legacy development utility retains Ukrainian comments and diagnostics; migrate source comments under #761.",
    "scripts/checked.sh": "Legacy Rattle helper retains Ukrainian comments and messages; migrate source comments under #761.",
    "scripts/rattle.sh": "Legacy Rattle helper retains Ukrainian comments and messages; migrate source comments under #761.",
    "scripts/verify-rattle.sh": "Legacy Rattle validation helper retains Ukrainian comments and messages; migrate source comments under #761.",
    "cml/tests/fixtures/приклад.lisp": "Ukrainian source fixture; owner: Anu project owner.",
    "cml/tests/fixtures/програма.lisp": "Ukrainian source fixture; owner: Anu project owner.",
}
EXCLUDED_PATH_REASONS = {
    "cml": "The preserved former CML project is isolated here; owner: Anu project owner.",
    ".git": "Git metadata is not maintained source; owner: Git tooling.",
    "build": "Build output is generated; owner: project build process.",
    "dist": "Distribution output is generated; owner: release process.",
    "target": "Compiler output is generated; owner: Cargo.",
    "vendor": "Vendored code keeps upstream provenance; owner: upstream maintainers.",
    "third_party": "Third-party code keeps its own rules and provenance; owner: upstream maintainers.",
    "external": "External submodule content is governed by its upstream repository; owner: upstream maintainers.",
    "generated": "Generated files are checked through their source inputs; owner: source generator.",
    "research": "Historical research snapshots are preserved verbatim from ecosystem; owner: Anu project owner.",
}
CORE_DOCS = ("README.md", "AGENTS.md", "docs/LANGUAGE-POLICY.md")
# Frozen historical inputs intentionally retained verbatim; each exception has a reason and owner.
ALLOWED_UKRAINIAN_DOCS = {
    "experiments/agent-evaluation/description.md": "Frozen Ukrainian experiment input; preserve verbatim for historical reproducibility.",
    "experiments/agent-evaluation/tasks.md": "Frozen Ukrainian task prompt; preserve verbatim for historical reproducibility.",
    "experiments/agent-evaluation/2/description.md": "Frozen Ukrainian experiment input; preserve verbatim for historical reproducibility.",
    "experiments/agent-evaluation/2/tasks.md": "Frozen Ukrainian task prompt; preserve verbatim for historical reproducibility.",
}

PYTHON = {".py"}
LISP = {".lisp", ".scm", ".rkt", ".cl", ".el"}
HASH = {".sh", ".bash", ".zsh", ".yml", ".yaml", ".toml", ".ini", ".cfg", ".conf", ".mk", ".service", ".gitignore"}
C_STYLE = {".rs", ".anu", ".rt", ".rattle", ".c", ".h", ".cc", ".cpp", ".hpp", ".js", ".jsx", ".ts", ".tsx", ".java", ".go"}
XML = {".xml", ".html", ".htm", ".svg"}
WIRTH = {".w0", ".ebnf"}
TEST_ANNOTATION = re.compile(r"^// (?:output|input|panic|does not compile|refusal|hint):")

def comment_for_policy(path: str, comment: str) -> str:
    # These English prefixes introduce expected test data, which may be Ukrainian.
    is_test_source = path.startswith("tests/") and path.endswith(".anu")
    is_exhaustive_example = path.startswith("experiments/exhaustive-checking/") and path.endswith(".anu")
    if is_test_source or is_exhaustive_example:
        match = TEST_ANNOTATION.match(comment)
        if match:
            return match.group(0)
    return comment


def excluded(path: str) -> bool:
    return any(part in EXCLUDED_PATH_REASONS for part in Path(path).parts)


def path_error(path: str) -> str | None:
    if path in ALLOWED_PATHS or excluded(path):
        return None
    if CYRILLIC.search(path):
        return "Cyrillic characters are not allowed in first-party paths."
    bad = sorted(set(WORD.findall(path.lower())) & TRANSLITERATED)
    return "Ukrainian transliteration in path token(s): " + ", ".join(bad) if bad else None


def add_comment_lines(out: list[tuple[int, str]], first: int, value: str) -> None:
    lines = value.splitlines() or [value]
    out.extend((first + offset, line) for offset, line in enumerate(lines))


def python_comments(source: str) -> list[tuple[int, str]]:
    out = []
    try:
        for token in tokenize.generate_tokens(io.StringIO(source).readline):
            if token.type == tokenize.COMMENT:
                out.append((token.start[0], token.string))
    except (tokenize.TokenError, IndentationError):
        pass
    return out


def semicolon_comments(source: str) -> list[tuple[int, str]]:
    out, i, line = [], 0, 1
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
    out, i, line, quote, escaped_char = [], 0, 1, None, False
    while i < len(source):
        ch = source[i]
        if quote:
            if escaped_char:
                escaped_char = False
            elif ch == "\\" and quote != "'":
                escaped_char = True
            elif ch == quote:
                quote = None
            if ch == "\n":
                line += 1
                quote = None
                escaped_char = False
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


def c_style_comments(source: str) -> list[tuple[int, str]]:
    out, i, line = [], 0, 1
    while i < len(source):
        raw = re.match(r"(?:br|r)(#+)?\"", source[i:])
        if raw and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
            end_mark = '"' + (raw.group(1) or "")
            end_at = source.find(end_mark, i + raw.end())
            end = len(source) if end_at < 0 else end_at + len(end_mark)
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
        if ch == "'":
            end = skip_quote(source, i, "'")
            if "\n" not in source[i:end] and end - i <= 8:
                i = end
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


def xml_comments(source: str) -> list[tuple[int, str]]:
    out, i, line = [], 0, 1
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
    out, i, line = [], 0, 1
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
    if suffix in PYTHON:
        return python_comments(source)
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


def sibling_link_exists(source: str, basename: str) -> bool:
    return re.search(r"\]\([^)]*" + re.escape(basename) + r"(?:#[^)]*)?\)", source, re.I) is not None


def read_text(path: str) -> str | None:
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return None


def markdown_prose_lines(source: str):
    """Yield Markdown prose lines, excluding fenced code blocks."""
    fence_char, fence_size = None, 0
    for number, line in enumerate(source.splitlines(), 1):
        stripped = line.lstrip()
        marker = re.match(r"(`{3,}|~{3,})", stripped)
        if fence_char is None:
            if marker:
                fence_char, fence_size = marker.group(1)[0], len(marker.group(1))
                continue
            yield number, line
        elif marker and marker.group(1)[0] == fence_char and len(marker.group(1)) >= fence_size:
            fence_char, fence_size = None, 0


def check_pair(path: str) -> list[str]:
    if not path.endswith(".md") or path.endswith(".uk.md"):
        return []
    uk_path = path[:-3] + ".uk.md"
    english, ukrainian = read_text(path), read_text(uk_path)
    if english is None or ukrainian is None:
        return [f"{path}: missing required Ukrainian counterpart {uk_path}."]
    errors = []
    if not sibling_link_exists(english, Path(uk_path).name):
        errors.append(f"{path}: add a link to {Path(uk_path).name}.")
    if not sibling_link_exists(ukrainian, Path(path).name):
        errors.append(f"{uk_path}: add a reciprocal link to {Path(path).name}.")
    return errors


def self_test() -> None:
    assert path_error("новий.ану")
    assert path_error("chytach/new.py")
    assert path_error("MEZHI.md")
    assert path_error("cml/tests/fixtures/знання.lisp") is None
    py = 'value = "# data"\n# Український коментар\n'
    assert len(python_comments(py)) == 1
    rust = 'let s = r#"// text"#; // real comment\n'
    assert len(c_style_comments(rust)) == 1
    lisp = '(print "; data") ; real comment\n'
    assert len(semicolon_comments(lisp)) == 1
    w0 = 'MODULE Demo; (* real comment *) END Demo;\n'
    assert len(wirth_comments(w0)) == 1
    assert comment_for_policy("tests/core/example.anu", "// output: український текст") == "// output:"
    assert comment_for_policy("tools/core.py", "// output: український текст") == "// output: український текст"
    prose = list(markdown_prose_lines("# Title\n\n```text\nУкраїнський приклад\n```\nEnglish text"))
    assert [line for _, line in prose] == ["# Title", "", "English text"]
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
    except AssertionError:
        print("ENGLISH-POLICY: internal self-test failed.")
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
    errors = []

    for path in sorted(added_paths):
        violation = path_error(path)
        if violation:
            errors.append(f"{path}: {violation}")

    for path in sorted(changed_paths):
        if excluded(path) or path in ALLOWED_PATHS:
            continue
        source = read_text(path)
        if source is None:
            continue
        changed = added_lines.get(path, set())
        if not changed:
            continue
        if path.endswith(".md") and not path.endswith(".uk.md") and path not in ALLOWED_UKRAINIAN_DOCS:
            for number, content in markdown_prose_lines(source):
                if number in changed and CYRILLIC.search(content):
                    errors.append(
                        f"{path}:{number}: український текст in an English canonical document; "
                        "move it to the .uk.md counterpart."
                    )
        for number, comment in comments_for(path, source):
            if number not in changed:
                continue
            checked_comment = comment_for_policy(path, comment)
            if CYRILLIC.search(checked_comment):
                errors.append(f"{path}:{number}: non-English source comment; rewrite it in simple English.")
            else:
                tokens = sorted(set(WORD.findall(checked_comment.lower())) & TRANSLITERATED)
                if tokens:
                    errors.append(
                        f"{path}:{number}: transliterated Ukrainian comment token(s) "
                        + ", ".join(tokens) + "; rewrite the comment in simple English."
                    )

    docs = set(CORE_DOCS)
    tracked_markdown = git("ls-files", "--", "*.md").splitlines()
    docs.update(
        p for p in tracked_markdown
        if p.endswith(".md")
        and not p.endswith(".uk.md")
        and not excluded(p)
        and p not in ALLOWED_UKRAINIAN_DOCS
    )
    for path in sorted(docs):
        errors.extend(check_pair(path))

    if errors:
        print("ENGLISH-POLICY: FAIL")
        for error in sorted(set(errors)):
            print("- " + error)
        return 1
    print(f"ENGLISH-POLICY: PASS (changed files={len(changed_paths)}, new paths={len(added_paths)})")
    print("Existing migration debt is not blocked; new violations are blocked.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
