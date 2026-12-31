#!/bin/sh
# The great exam of Zdohad: a year of the sky with planted events whose truth is known (year.anu). The whole looks at it,
# then once more without each of its parts. A part without which nothing gets worse is not needed or badly joined.
# Usage: sh year.sh PROGRAMS FILM FIRST [SEED [PICTURES]]
#   PROGRAMS  a folder with year, next, streak, wander, why and blind .exe; blind is next.anu that never learns:
#             sed 's/RATE: i64 = 64i64/RATE: i64 = 1000000000000000i64/' next.anu
#   FILM      a hundred years over Hawaii as Stellarium draws them, 192 x 192 bytes, a picture a night, see next.anu
#   FIRST     the picture of FILM the year begins with;  PICTURES  770 without it; nothing is planted in the first 370, the sphere is walked round first
# A line for the whole and for each part left out, by tabs:
# YEAR_STARS=FILE gives the expert the names of the stars: lines of names.anu; star.exe must then be in PROGRAMS. Measured 30.12.2026 on six
# years never seen before, three over Hawaii and three from a balcony, 486 events, without and with 518 stars: right 455 and 452,
# wrong 2 and 5, false alarms without a name 62 and 1.
# YEAR_STEP=0 is for a camera that follows the sky: any film of a sky that stands still will do, as film.exe 0 3 770 1 0.
#   seen      of the planted flashes, particles, streaks, clouds and new stars, how many were noticed at all
#   right     how many of them got their true name; for a flash that is "nobody knows"
#   wrong     how many got a false one
#   moon      lights of the film itself given to the Moon, a planet or a restless star;   made   those given another cause, though nothing was
#             planted there: invented names;   open   those that got none: false alarms, but honest ones
set -eu
programs=$1; film=$2; first=$3; seed=${4:-1}; pictures=${5:-770}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
step=${YEAR_STEP:-11759230}
turn=$(awk -v n="$first" 'BEGIN { t = 1200306350 + n * 11759230; printf "%.0f", t - int(t / 4294967296) * 4294967296 }')
day=$((43186 + first * 100000))
cut() { dd if="$film" bs=36864 skip="$first" count="$pictures" 2> /dev/null; }
cut | "$programs/year.exe" 7018 2638 $step "$seed" 1 | tr -d '\r' > "$work/truth"
cut | "$programs/year.exe" 7018 2638 $step "$seed" > "$work/film"
look() { "$programs/$1.exe" 2 120 45 "$2" 7018 2638 "$turn" $step "$day" 100000 "${4:-1}" < "$work/film" > "$work/$3.raw" && tr -d "\\r" < "$work/$3.raw" > "$work/$3"; }
look next 24 whole & a=$!
look next 0 nosphere & b=$!
look next 24 plain 0 & e=$!
look blind 24 blind & c=$!
{ "$programs/next.exe" 1 120 45 0 7018 2638 "$turn" $step "$day" 100000 1 < "$work/film" > "$work/surprise" && "$programs/streak.exe" 100 < "$work/surprise" | tr -d '\r' |
    awk '{ $4 += 2; print }' > "$work/streaks"; } & d=$!
wait $a; wait $b; wait $c; wait $d; wait $e
# The surprise of a net that never learns is what the law alone misses.
"$programs/blind.exe" 1 120 45 0 7018 2638 "$turn" $step "$day" 100000 1 < "$work/film" > "$work/surprise"
"$programs/streak.exe" 100 < "$work/surprise" | tr -d '\r' | awk '{ $4 += 2; print }' > "$work/streaks.blind"
: > "$work/none"
# join NAME LIGHTS STREAKS LAW WHY
join() {
    { grep '^view' "$work/$2"; { cat "$work/$3"; grep '^sight' "$work/$2" || true; } | sort -s -k4,4n -k2,2r; } > "$work/lines"
    # The expert learns in the first year too; only the lines after it are counted.
    if [ -n "${YEAR_STARS:-}" ]; then cat "$YEAR_STARS" "$work/lines" | "$programs/star.exe" > "$work/named"; mv "$work/named" "$work/lines"; fi
    # First what the eye sees by itself, then the law, then the memory.
    if [ "$5" = why ]; then "$programs/why.exe" 3 24 1 < "$work/lines" > "$work/eyes"; else cp "$work/lines" "$work/eyes"; fi
    if [ "$4" = law ]; then "$programs/wander.exe" < "$work/eyes" > "$work/lawful"; else cp "$work/eyes" "$work/lawful"; fi
    if [ "$5" = why ]; then "$programs/why.exe" 3 24 2 < "$work/lawful"; else cat "$work/lawful"; fi | tr -d "\\r" > "$work/told"
    if [ -n "${YEAR_KEEP:-}" ]; then mkdir -p "$YEAR_KEEP"; cp "$work/told" "$YEAR_KEEP/$1"; cp "$work/truth" "$YEAR_KEEP/truth"; fi
    awk -v name="$1" -f "$here/year.awk" "$work/truth" "$work/told"
}
printf 'who\tseen: flash\tparticle\tstreak\tcloud\tnewstar\tright\twrong\tmoon\tmade\topen\n'
join "whole" whole streaks law why
join "without learning" blind streaks.blind law why
join "without sphere" nosphere streaks law why
join "net without law" plain streaks law why
join "without law" whole streaks no why
join "without streaks" whole none law why
join "without why" whole streaks law no
grep -v "^sight stays" "$work/whole" > "$work/once"
join "without second look" once streaks law why
