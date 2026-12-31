#!/bin/sh
# Holds far.anu against the same sums made another way: over the redshift itself, by Simpson's rule in floating point, with the same numbers of Planck.
# Then an invented wall of four quarters, each with its own warmth, tells whether the map lies on the sphere the right way round.
# Usage: sh far-check.sh FAR.exe
# Ends with an error when a distance, a flight or an age is off by more than one part in 10000 (the age of the wall, 372 thousand years, by more than one thousand).
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
awk 'function e(x) { return sqrt(0.3111 * x * x * x + 0.0000915 * x * x * x * x + 0.6888085) }
    function sum(kind, a, b, n,  h, i, s, x) { h = (b - a) / n; s = 0
        for (i = 0; i <= n; i++) { x = exp(a + h * i); s += (i == 0 || i == n ? 1 : (i % 2 ? 4 : 2)) * (kind ? x : 1) / e(x) } return s * h / 3 }
    BEGIN { t = 977.7922217 / 67.66 * 1e6; split("0.1 1 2.5 7 14.44 1089.8", z, " ")
        for (i = 1; i <= 6; i++) { l = log(1 + z[i]); printf "%.0f %.0f %.0f %.0f\n", z[i] * 1e6, t * sum(1, 0, l, 2000), t * sum(0, 0, l, 2000), t * sum(0, l, 40, 20000) } }' > "$work/truth"
{ awk '{ print "sight galaxy number " NR " ra 45000000 dec 45000000 red " $1 }' "$work/truth"; echo "sight end"; } > "$work/lines"
"$1" < "$work/lines" | tr -d '\r' | awk '$2 == "galaxy" { print $10, $12, $14, $16 }' > "$work/said"
paste -d' ' "$work/truth" "$work/said" | awk 'function off(a, b) { return a > b ? a - b : b - a }
    { print; if ($1 != $5 || off($2, $6) > $2 / 10000 || off($3, $7) > $3 / 10000 || off($4, $8) > $4 / 10000 + 1) { print "WRONG"; bad = 1 } n++ } END { exit bad || n != 6 }'
# The first row is the south; along a row the right ascension goes down from 180 degrees through 0 to 180 again.
half() { printf "$1" > "$work/h"; i=0; while [ $i -lt 9 ]; do cat "$work/h" "$work/h" > "$work/hh"; mv "$work/hh" "$work/h"; i=$((i + 1)); done; cat "$work/h"; }
rows() { { half "$1"; half "$2"; } > "$work/r"; i=0; while [ $i -lt 8 ]; do cat "$work/r" "$work/r" > "$work/rr"; mv "$work/rr" "$work/r"; i=$((i + 1)); done; cat "$work/r"; }
{ printf '%-80s%-2800s' 'SIMPLE  =                    T' 'END'
  # 0.0001, 0.0002, -0.0001, -0.0002
  rows '\070\321\267\027' '\071\121\267\027'; rows '\270\321\267\027' '\271\121\267\027'; } > "$work/wall"
{ printf 'sight galaxy number %s red 1000000\n' '1 ra 90000000 dec -45000000' '2 ra 270000000 dec -45000000' '3 ra 90000000 dec 45000000' '4 ra 270000000 dec 45000000'; echo "sight end"; cat "$work/wall"; } > "$work/in"
got=$("$1" wall < "$work/in" | tr -d '\r' | awk '$2 == "galaxy" { printf "%s ", int($NF / 1000 + ($NF > 0 ? 0.5 : -0.5)) }')
echo "the wall behind four quarters: $got"
[ "$got" = "100 200 -100 -200 " ]
"$1" draw < "$work/in" > "$work/ppm"
[ "$(wc -c < "$work/ppm" | tr -d ' ')" = 3000017 ]
