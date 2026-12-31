# SPDX-License-Identifier: LicenseRef-VOLNOSTI
# An Anu program as Rattle proves it. Every function but main must be total; printing is left out.
# The asserts that open a function are what it requires of the caller, so they become `requires`.
# The asserts just before the last `return name;` are what it promises, so they also become `ensures`.
function proposition(c,   side) {
    if (split(c, side, / != 0$/) == 2) return "0 < " side[1]
    if (split(c, side, / == /) == 2) return side[1] " ≡ " side[2]
    if (split(c, side, / >= /) == 2) return side[2] " ≤ " side[1]
    if (split(c, side, / <= /) == 2) return side[1] " ≤ " side[2]
    if (split(c, side, / > /) == 2) return side[2] " < " side[1]
    return c
}
function assertion(line) {
    return line ~ /^[ \t]*assert!\(.*\);[ \t]*$/
}
# Replaces whole words only; written out because not every awk knows word boundaries.
function renamed(text, name,   out, word) {
    while (match(text, /[A-Za-z0-9_]+/)) {
        word = substr(text, RSTART, RLENGTH)
        out = out substr(text, 1, RSTART - 1) (word == name ? "result" : word)
        text = substr(text, RSTART + RLENGTH)
    }
    return out text
}
function clauses(word, line, name,   condition, parts, count, i, out) {
    condition = line
    sub(/^[ \t]*assert!\(/, "", condition)
    sub(/\);[ \t]*$/, "", condition)
    if (name != "") condition = renamed(condition, name)
    count = split(condition, parts, / && /)
    for (i = 1; i <= count; i++) out = out "    " word " { " proposition(parts[i]) " }\n"
    return out
}
function function_out(   first, last, i, name, head, needs, gives) {
    first = 1
    while (first <= n && assertion(body[first])) needs = needs clauses("requires", body[first++], "")
    last = n
    if (last > first && body[last] ~ /^[ \t]*return [a-z_][a-z0-9_]*;[ \t]*$/) {
        name = body[last]
        sub(/^[ \t]*return /, "", name)
        sub(/;[ \t]*$/, "", name)
        for (i = last - 1; i >= first && assertion(body[i]); i--) gives = clauses("ensures", body[i], name) gives
    }
    head = header
    sub(/[ \t]*\{[ \t]*$/, "", head)
    print "#[total]"
    if (needs gives == "") print head " {"
    else printf "%s\n%s%s{\n", head, needs, gives
    for (i = first; i <= n; i++) print body[i]
    print "}"
}
/println!/ { next }
inside && /^\}[ \t]*$/ { function_out(); inside = 0; next }
inside { body[++n] = $0; next }
/^(pub )?fn main[ \t]*\(/ { print; next }
/^(pub )?fn .*\{[ \t]*$/ { header = $0; inside = 1; n = 0; next }
{ print }
