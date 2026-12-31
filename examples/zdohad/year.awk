# Holds the lines of Zdohad against the truth of year.anu. Used by year.sh.
function off(v) { return v < 0 ? -v : v }
function word(w,   i) { for (i = 3; i < NF; i++) if ($i == w) return $(i + 1); return "" }
FNR == NR {
    kind = $2; t = $4
    if (kind == "newstar") { if (word("night") == 0) star++; id = "newstar " star } else id = kind " " t
    if (!(id in planted)) { planted[id] = kind; number[kind]++; all++ }
    n = ++at[t]; which[t, n] = id
    if (kind == "streak") { angle[t, n] = word("angle") * 3.14159265 / 180; far[t, n] = word("distance") }
    else { x[t, n] = word("x"); y[t, n] = word("y") }
    next
}
$1 == "sight" && $4 >= 370 {
    t = $4; best = ""; cause = word("cause")
    for (i = 1; i <= at[t]; i++) {
        id = which[t, i]; k = planted[id]
        if ($2 == "streak") {
            if (k != "streak") continue
            a = off(word("angle") - angle[t, i] * 180 / 3.14159265); r = word("distance")
            if (a > 90) { a = 180 - a; r = -r }
            if (a <= 3 && off(r - far[t, i]) <= 4) { seen[id] = 1; right[id] = 1 }
        } else if ($2 == "glow") {
            if (k == "cloud" && off(word("x") - x[t, i]) <= 24 && off(word("y") - y[t, i]) <= 24) { seen[id] = 1; right[id] = 1 }
        } else if (k == "streak") {
            if (off(word("x") * cos(angle[t, i]) + word("y") * sin(angle[t, i]) - far[t, i]) <= 3) best = id
        } else if (k == "cloud") {
            if (best == "" && (word("x") - x[t, i]) ^ 2 + (word("y") - y[t, i]) ^ 2 <= 576) best = id
        } else if (off(word("x") - x[t, i]) <= 2 && off(word("y") - y[t, i]) <= 2) { best = id; break }
    }
    if ($2 == "stays" && (cause == "" || planted[best] != "newstar")) { if (cause != "") { if (best == "") made++; else wrong[best] = 1 } next }
    if ($2 != "flash" && $2 != "stays") next
    # The Moon and the planets may stand behind a planted cloud.
    if (planted[best] == "cloud" && cause ~ /^(moon|mercury|venus|mars|jupiter|saturn|uranus|neptune)$/) best = ""
    if (best == "") { if (cause == "") open++; else if (cause ~ /^(moon|mercury|venus|mars|jupiter|saturn|uranus|neptune|restless|star)$/) moon++; else made++; next }
    k = planted[best]; seen[best] = 1
    if (cause == k || (k == "flash" && cause == "")) right[best] = 1
    # The first night of a new star nobody can know that it will stay.
    else if (cause != "") wrong[best] = 1
}
END {
    for (id in planted) { k = planted[id]; if (id in seen) s[k]++; if (id in wrong) w++; else if (id in right) g++ }
    printf "%s", name
    split("flash particle streak cloud newstar", order, " ")
    for (i = 1; i <= 5; i++) printf "\t%d of %d", s[order[i]], number[order[i]]
    printf "\t%d of %d\t%d\t%d\t%d\t%d\n", g, all, w, moon, made, open
}
