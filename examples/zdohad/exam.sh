#!/bin/sh
# Examines next.anu and flow.anu on a made-up sky whose truth is known, see film.anu.
# Usage: exam.sh PROGRAMS SPEED NOISE [SEED]    PROGRAMS: where film, next, flow and streak .exe are
# Prints one line, by tabs: speed, noise, seed; the mean square errors, in hundredths, of the guess "as it was", of
# the guess "moved on as before" and of next.anu; of flow.anu, whose four parts each see a quarter of the points of
# every fourth picture, the guess "as it was" and its own over the last hundred pictures; how many of the planted
# streaks were found, to 2 degrees and 3 points; how many streaks were named where there is none; how many of
# the flashes were found, to 1 point; and how many flashes were named where there is none. The pictures with a
# streak are left out of the last number: its points are flashes too.
# Ends with an error when next.anu looked ahead: the surprise of the first 200 pictures must not change
# when only the later ones do.
set -eu
programs=$1; speed=$2; noise=$3; seed=${4:-1}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
"$programs/film.exe" "$speed" "$noise" 300 "$seed" 40 > "$work/film"
"$programs/film.exe" "$speed" "$noise" 300 "$seed" 40 1 | tr -d '\r' > "$work/truth"
# The same 200 pictures, then the first hundred once more.
{ head -c 7372800 "$work/film"; head -c 3686400 "$work/film"; } > "$work/other"
"$programs/next.exe" < "$work/film" > "$work/errors" & a=$!
"$programs/next.exe" 1 < "$work/film" > "$work/surprise" & b=$!
"$programs/next.exe" 1 < "$work/other" > "$work/changed" & c=$!
"$programs/flow.exe" < "$work/film" > "$work/flow" & d=$!
"$programs/next.exe" 2 < "$work/film" > "$work/lights" & e=$!
wait $a; wait $b; wait $c; wait $d; wait $e
# The first surprise is of the third picture, so 198 pictures of it belong to the first 200.
seen=$((198 * 36864))
[ "$(wc -c < "$work/surprise")" -eq $((298 * 36864)) ] || { echo "exam.sh: surprise of a wrong length" >&2; exit 1; }
head -c $seen "$work/surprise" > "$work/one"; head -c $seen "$work/changed" > "$work/two"
cmp "$work/one" "$work/two" || { echo "exam.sh: next.anu looked ahead" >&2; exit 1; }
"$programs/streak.exe" 100 < "$work/surprise" | tr -d '\r' > "$work/streaks"
tr -d '\r' < "$work/lights" > "$work/flashes"
errors=$(tr -d '\r' < "$work/errors" | awk '$1 == 0 { print $3 "\t" $5 "\t" $7 }')
stream=$(tr -d '\r' < "$work/flow" | awk '$1 == "same" { line = $2 "\t" $4 } END { print line }')
events=$(awk '
    function off(v) { return v < 0 ? -v : v }
    FILENAME == ARGV[1] && $1 == "streak" { n++; angle[$2] = atan2($4, $3) * 57.29578; far[$2] = $6 }
    FILENAME == ARGV[1] && $1 == "flash" { m++; x[$2] = $3; y[$2] = $4 }
    # The places of the words are those in which streak.anu and next.anu write them, see sight.anu.
    FILENAME == ARGV[2] { t = $4 + 2
        if (t in angle && off($6 - angle[t]) <= 2 && off($8 - far[t]) <= 3) found++; else wrong++ }
    FILENAME == ARGV[3] && $2 == "flash" && !($4 in angle) { t = $4
        if (t in x && off($6 - x[t]) <= 1 && off($8 - y[t]) <= 1) { if (!(t in lit)) seen++; lit[t] = 1 } else more++ }
    END { printf "%d of %d\t%d\t%d of %d\t%d", found, n, wrong, seen, m, more }' "$work/truth" "$work/streaks" "$work/flashes")
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$speed" "$noise" "$seed" "$errors" "$stream" "$events"
