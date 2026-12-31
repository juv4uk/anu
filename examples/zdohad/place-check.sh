#!/bin/sh
# Holds the sheet of place.anu against the textbook formulas of the projection TAN, with sines, in floating point.
# Usage: sh place-check.sh PLACE.exe
# 200 cameras looking anywhere, turned anyhow, 5 points of each: the four corners and the middle of the photograph of a Canon EOS 350D,
# with a lens of 70, 135 and 300 mm. There and back. Ends with an error when a place is off by more than 1 second of arc or a point
# does not come back to 0.4 of itself. Measured 30.12.2026: 0.59 and 0.3; one point of that camera is 4.4 seconds wide at 300 mm.
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
awk -v lines="$work/lines" -v truth="$work/truth" '
    function asin(s) { return atan2(s, sqrt(1 - s * s)) }
    BEGIN {
        srand(7); pi = atan2(0, -1); rad = pi / 180
        split("0 3455 0 3455 1728", xs, " "); split("0 0 2303 2303 1152", ys, " "); split("109034 210281 467290", f, " ")
        for (c = 0; c < 200; c++) {
            ra = int(rand() * 360000000); dec = int(asin(2 * rand() - 1) / rad * 1000000); roll = int(rand() * 360000000); focus = f[c % 3 + 1]
            printf "view focus %d ra %d dec %d roll %d midx 17280 midy 11520 by hand\n", focus, ra, dec, roll > lines
            for (k = 1; k <= 5; k++) {
                printf "sight star picture %d x %d y %d\n", c, xs[k], ys[k] > lines
                # Standard coordinates xi to the east and eta to the north, then the formulas of any textbook.
                left = (17280 - xs[k] * 10 - 5) / focus; top = (11520 - ys[k] * 10 - 5) / focus; r = roll * rad / 1000000
                xi = left * cos(r) + top * sin(r); eta = top * cos(r) - left * sin(r); d0 = dec * rad / 1000000
                a = ra / 1000000 + atan2(xi, cos(d0) - eta * sin(d0)) / rad
                d = asin((sin(d0) + eta * cos(d0)) / sqrt(1 + xi * xi + eta * eta)) / rad
                printf "%.9f %.9f\n", a, d > truth
            }
        }
    }'
"$1" < "$work/lines" | tr -d '\r' > "$work/there"
awk '$1 == "view" { print; next } { print "sight star picture", $4, "ra", $12, "dec", $14, "was", $6, $8 }' "$work/there" > "$work/turned"
"$1" < "$work/turned" | tr -d '\r' > "$work/back"
awk '
    FILENAME == ARGV[1] { a[++n] = $1; d[n] = $2; next }
    $1 == "view" { next }
    FILENAME == ARGV[2] { k++
        e = $12 / 1000000 - a[k]; while (e > 180) e -= 360; while (e < -180) e += 360
        off = sqrt((e * cos(d[k] * 0.01745329252)) ^ 2 + ($14 / 1000000 - d[k]) ^ 2) * 3600; if (off > most) most = off; next }
    { j++; x[j] = $10 * 10 + 5; y[j] = $11 * 10 + 5; if (!($12 == "x10")) { lost++; next }
        off = $13 - x[j]; if (off < 0) off = -off; if (off > point) point = off; off = $15 - y[j]; if (off < 0) off = -off; if (off > point) point = off }
    END { printf "places %d, farthest off %.3f seconds of arc; back to the point within %.1f of a point, lost %d\n", k, most, point / 10, lost
        exit !(k == 1000 && j == 1000 && most <= 1 && point <= 4 && !lost) }' "$work/truth" "$work/there" "$work/back"
