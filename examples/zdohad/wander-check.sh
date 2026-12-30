#!/bin/sh
# Holds the bodies of wander.anu against NASA JPL Horizons (https://ssd.jpl.nasa.gov/horizons/, DE441, read
# 30.12.2026): their places on 1.1.1950 and 1.1.2000, a hundred years after the start.
# Usage: sh wander-check.sh WANDER.exe
# Prints how far each is off, seen from the Earth, in hundredths of a minute of arc. Ends with an error
# when a planet or the Sun is off by more than 0.5 minutes or the Moon by more than 15.
# The truth: days since 1.1.1900, the body (0 Sun .. 9 Neptune), its place from the Sun, 10^-9 of the
# distance from the Earth to the Sun, axes of the equator of 2000.
set -eu
truth=$(cat <<'END'
18262 0 0 0 0
18262 1 320881513 99520902 19826667
18262 2 94277941 653305915 287830346
18262 3 -182717127 886352255 384398487
18262 4 -181470373 888443439 385497450
18262 5 -1395553775 808534681 408722224
18262 6 3406606568 -3425997667 -1551719753
18262 7 -9007365273 2169201348 1282693306
18262 8 -1241444804 17310175332 7599136950
18262 9 -29092624134 -8050608456 -2571132454
36524 0 0 0 0
36524 1 -140728080 -397984836 -197992792
36524 2 -718630217 -37024051 28822928
36524 3 -168524648 888842943 385356087
36524 4 -170648009 887262275 384937122
36524 5 1390361066 -5505788 -40118595
36524 6 4003460108 2733637166 1074195804
36524 7 6408554727 6172893323 2273949708
36524 8 14430517493 -12507497204 -5682210238
36524 9 16810757307 -22980934688 -9824737048
END
)
{ printf '%s\n' "$truth"; "$1" check | tr -d '\r'; } | awk '
    { n[$1 " " $2]++; k = n[$1 " " $2]; for (c = 3; c <= 5; c++) at[k, $1, $2, c] = $c }
    END {
        split("18262 36524", days, " ")
        split("Sun Mercury Venus Earth Moon Mars Jupiter Saturn Uranus Neptune", names, " ")
        for (d = 1; d <= 2; d++) for (b = 0; b <= 9; b++) {
            t = days[d]
            if (n[t " " b] != 2) { print "no answer for body " b " on day " t; bad = 1; continue }
            if (b == 3) continue
            for (k = 1; k <= 2; k++) { long[k] = 0
                for (c = 3; c <= 5; c++) { v[k, c] = at[k, t, b, c] - at[k, t, 3, c]; long[k] += v[k, c] ^ 2 }
                long[k] = sqrt(long[k]) }
            off = 0
            for (c = 3; c <= 5; c++) off += (v[1, c] / long[1] - v[2, c] / long[2]) ^ 2
            off = int(sqrt(off) * 343774.7 + 0.5)
            print t, names[b + 1], off
            if (off > (b == 4 ? 1500 : 50)) { print names[b + 1] " is lost"; bad = 1 }
        }
        exit bad }'
