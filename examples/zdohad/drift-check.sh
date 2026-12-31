#!/bin/sh
# The exam of drift.anu on drawn films with known answers, see drift-film.anu.
# Usage: sh drift-check.sh PROGRAMS [FIRST [LAST]]     PROGRAMS holds drift.exe and drift-film.exe; seeds 1 to 10 without FIRST and LAST
# A light counts when it stays in the picture for six pictures or more. Found is one whose way ends agree with the truth within 4 points.
set -eu
programs=$1; first=${2:-1}; last=${3:-10}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
s=$first
while [ "$s" -le "$last" ]; do
    "$programs/drift-film.exe" "$s" 1 | tr -d '\r' > "$work/truth"
    "$programs/drift-film.exe" "$s" | "$programs/drift.exe" | tr -d '\r' | grep '^sight went' > "$work/told" || true
    awk 'function at(a, b, k) { return a + (b - a) * k / 15 }
        function off(a, b) { return a > b ? a - b : b - a }
        FNR == NR { n++; x[n] = $2; y[n] = $3; u[n] = $5; v[n] = $6; for (k = 0; k < 16; k++) { p = at($2, $5, k); q = at($3, $6, k); if (p > 8 && q > 8 && p < 1143 && q < 759) in_[n]++ } if (in_[n] >= 6) all++; next }
        { hit = 0
          for (i = 1; i <= n; i++) if (off(at(x[i], u[i], $6), $10 / 10) < 4 && off(at(y[i], v[i], $6), $12 / 10) < 4 && off(at(x[i], u[i], $8), $14 / 10) < 4 && off(at(y[i], v[i], $8), $16 / 10) < 4) hit = i
          if (!hit) false_++; else if (in_[hit] >= 6 && !done[hit]++) found++ }
        END { print all + 0, found + 0, false_ + 0 }' "$work/truth" "$work/told" >> "$work/sum"
    s=$((s + 1))
done
awk '{ a += $1; f += $2; w += $3 } END { print "lights that go: " a ", found: " f ", invented: " w; exit !(f * 100 >= a * 90 && w * 20 <= a) }' "$work/sum"
