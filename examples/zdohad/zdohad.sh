#!/bin/sh
# Zdohad, both parts together. The learner looks at pictures of the sky and names the places that
# surprise it; the expert says which of them are known, and what nobody could explain is left.
#
# Usage: zdohad.sh PROGRAMS LEARN LOOK LIST MEMORY [MOST]
#   PROGRAMS  a folder with learn-gpu.exe, rest.exe, known.exe and streak.exe (anu build X.anu X.exe)
#   LEARN     1000 pictures to learn from, 192 x 192 bytes each, north up (see learn-gpu.anu)
#   LOOK      500 pictures to look at, of the same kind
#   LIST      the middle of every picture of LOOK, a line each, millionths of a degree (see stars.sh)
#   MEMORY    a folder, made if it is not there
#   MOST      about how many places the catalogues are asked in one run, 20 without it
#
# The two parts remember different things. The learner knows only the look of the sky, and learns it
# anew from LEARN each time. The expert keeps in MEMORY the known stars (stars-*.txt) and every
# answer it got (answers.txt): name, place, verdict, separated by tabs. A place that is remembered
# is not asked about again. The learner never sees that memory, so its surprise stays its own.
#
# Verdicts: "known" when a catalogue has something there or Pan-STARRS1 saw it too, "not seen again"
# when Pan-STARRS1 looked and has nothing (see again.sh), "nobody knows" when all four answered and
# have nothing, "do not know" when a service kept silent; the last ones are asked again next time.
# These pictures carry no day, so the minor planets are never asked and "nobody knows" cannot come.
set -eu
programs=$1; learn=$2; look=$3; list=$4; memory=$5; most=${6:-20}
here=$(dirname "$0")
mkdir -p "$memory"
answers=$memory/answers.txt
touch "$answers"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT

# The learner.
cat "$learn" "$look" | "$programs/learn-gpu.exe" 1 16 900 8 0 40 100 > "$work/learned"
sh "$here/places.sh" "$list" < "$work/learned" > "$work/named"

# Streaks: a satellite is a line of weak points, so another program looks at the whole picture.
"$programs/streak.exe" < "$look" > "$work/streaks"

# The expert: first the stars it already has, then its memory, then the world.
stars=$memory/stars-$(cksum < "$list" | tr ' ' '-').txt
if [ ! -s "$stars" ]; then sh "$here/stars.sh" "$list" > "$work/stars"; mv "$work/stars" "$stars"; fi
cat "$stars" "$work/named" | "$programs/rest.exe" > "$work/rest"
awk -F '\t' 'FILENAME == ARGV[1] { if ($3 != "do not know") told[$2] = 1; next }
    { split($0, w, " "); if (!((w[2] " " w[3]) in told)) print }' "$answers" "$work/rest" > "$work/new"
head -n "$most" "$work/new" > "$work/ask"
sh "$here/check.sh" "$programs/known.exe" "$most" < "$work/ask" > "$work/told"
awk 'function keep() { if (name != "") print name "\t" place "\t" verdict "\t" why }
    /^== / { keep(); name = $2; place = $3 " " $4; sub(",", "", place); verdict = "do not know"; why = ""; next }
    /^NOBODY KNOWS IT/ { verdict = "nobody knows"; next }
    /^DO NOT KNOW/ || /^silent:/ { next }
    { verdict = "known"; why = why (why == "" ? "" : " ") $0 }
    END { keep() }' "$work/told" > "$work/catalogues"
# What the catalogues left open: did another telescope see it, years later?
sh "$here/again.sh" < "$work/catalogues" > "$work/answers"
# A newer answer about a place takes the place of the older one.
awk -F '\t' 'FILENAME == ARGV[1] { new[$2] = 1; next } !($2 in new)' "$work/answers" "$answers" > "$work/kept"
cat "$work/kept" "$work/answers" > "$work/all"
mv "$work/all" "$answers"

count() { wc -l < "$1" | tr -d ' '; }
echo "the learner named $(count "$work/named") places"
echo "a known star explains $(($(count "$work/named") - $(count "$work/rest"))) of them, left $(count "$work/rest")"
echo "remembered from before $(($(count "$work/rest") - $(count "$work/new"))), asked now $(count "$work/ask"), not yet asked $(($(count "$work/new") - $(count "$work/ask")))"
awk -F '\t' 'FILENAME == ARGV[1] { told[$2] = $3 "\t" $4; next }
    { split($0, w, " "); p = w[2] " " w[3]; if (p in told) print w[1] "\t" p "\t" told[p] }' "$answers" "$work/rest" > "$work/report"
for v in "known" "nobody knows" "not seen again" "do not know"; do
    echo "$v: $(awk -F '\t' -v v="$v" '$3 == v' "$work/report" | wc -l | tr -d ' ')"
done
echo "worth a look:"
awk -F '\t' '$3 != "known" { print "  " $1 " " $2 ", " $3 }' "$work/report"
echo "streaks, $(count "$work/streaks"): picture, angle, distance, strength (see streak.anu)"
awk '{ print "  " $4 " " $6 " " $8 " " $10 ($12 ? ", most likely the ray of a star" : "") }' "$work/streaks"
