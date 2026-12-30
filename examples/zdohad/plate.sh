#!/bin/sh
# Reads one old plate with two or three exposures: its stars, where it looked, and the lone dots with their places in the sky.
# Usage: sh plate.sh PLATE WIDE X0 X1 Y0 Y1 EXPOSURES RA DEC YEAR FOCUS
#   PLATE          one byte a point, without a header; WIDE to EXPOSURES as in plate.anu
#   RA DEC YEAR    from the log book: degrees, and the year with its part, 1972.87
#   FOCUS          in points of the picture. The zone astrograph of Mykolaiv, 2 m, at 600 points an inch: 48280
# PLATE_PROGRAM and SOLVE_PROGRAM are the built plate.anu and solve.anu. Needs curl, awk and the network: the stars are Tycho-2
# (Hog et al. 2000), from the VizieR service of the CDS; only the place in the sky is sent there. They are kept in STARS, if it is set.
set -eu
plate=$1; wide=$2; x0=$3; x1=$4; y0=$5; y1=$6; exposures=$7; ra=$8; dec=$9; shift 9; year=$1; focus=$2
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
stars=${STARS:-$work/stars}
if [ ! -s "$stars" ]; then
    width=$(awk -v d="$dec" 'BEGIN { printf "%d", 10 / cos(d * 3.14159265 / 180) + 1 }')
    curl -sSfL -m 100 -o "$stars" "https://vizier.cfa.harvard.edu/viz-bin/asu-tsv?-source=I/259/tyc2&-c=$(awk -v a="$ra" -v d="$dec" 'BEGIN { printf "%.4f%s%.4f", a, d < 0 ? "-" : "%2B", d < 0 ? -d : d }')&-c.eq=J2000&-c.bd=${width}x10&-out=_RAJ2000,_DEJ2000,pmRA,pmDE,BTmag,VTmag&-out.max=20000"
fi
# Each star where it was in that year.
awk -F'\t' -v t="$year" '/^ *[0-9]+\./ { m = $5; if (m + 0 == 0) m = $6; if (m + 0 == 0) next
    c = cos($2 * 3.14159265 / 180); y = (t - 2000) / 3600000
    printf "sight known ra %d dec %d mag %d\n", ($1 + $3 * y / c) * 1000000, ($2 + $4 * y) * 1000000, m * 1000 }' "$stars" > "$work/known"
"${PLATE_PROGRAM:-./plate}" "$wide" "$x0" "$x1" "$y0" "$y1" "$exposures" < "$plate" > "$work/said"
grep -v '^sight' "$work/said"
cat "$work/known" "$work/said" | "${SOLVE_PROGRAM:-./solve}" "$wide" "$x0" "$x1" "$y0" "$y1" \
    "$(awk -v a="$ra" 'BEGIN { printf "%d", a * 1000000 }')" "$(awk -v a="$dec" 'BEGIN { printf "%d", a * 1000000 }')" "$focus"
