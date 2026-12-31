#!/bin/sh
# Holds the bodies of wander.anu against NASA JPL Horizons (https://ssd.jpl.nasa.gov/horizons/, DE441, read
# 30.12.2026): their places on 1.1.1950 and 1.1.2000 from the start in 1900, on 1.1.2027 and 1.1.2050 from that in 2000.
# Usage: sh wander-check.sh WANDER.exe
# Prints how far each is off, seen from the Earth, in hundredths of a minute of arc. Ends with an error
# when a planet or the Sun is off by more than 0.5 minutes or the Moon by more than 3.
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
46386 0 0 0 0
46386 1 68641698 -396899929 -219139810
46386 2 -561359064 394653428 213099990
46386 3 -169829629 888665591 385221373
46386 4 -172208449 887767345 384602521
46386 5 -1024376958 1161188018 560237068
46386 6 -3991351096 3218535429 1476709591
46386 7 9120719003 2239718193 532295711
46386 8 8604622516 15996316020 6884143910
46386 9 29820434082 1819251553 2241294
54787 0 0 0 0
54787 1 -179514042 230458416 141713284
54787 2 141782224 -647347022 -300306171
54787 3 -171612168 888403841 385050347
54787 4 -169208520 889059269 385497619
54787 5 -1543231688 -472854659 -175359122
54787 6 -2391045955 4265693058 1886424762
54787 7 4766226141 -8034662290 -3524736782
54787 8 -17823237449 3637693666 1845095217
54787 9 17398204674 22558730208 8800287575
END
)
said=$(mktemp -d); trap 'rm -rf "$said"' EXIT
"$1" check > "$said/first" & a=$!
"$1" check 2000 > "$said/later"
wait "$a"
# A program that knows no second start says the same twice.
{ printf '%s\n' "$truth"; cat "$said/first" "$said/later" | tr -d '\r' | sort -u; } | awk '
    { if (n[$1 " " $2]++) told[$1]; k = n[$1 " " $2]; for (c = 3; c <= 5; c++) at[k, $1, $2, c] = $c }
    END {
        split("18262 36524 46386 54787", days, " ")
        split("Sun Mercury Venus Earth Moon Mars Jupiter Saturn Uranus Neptune", names, " ")
        for (d = 1; d <= 4; d++) for (b = 0; b <= 9; b++) {
            t = days[d]
            # Only wander.anu starts again in 2000 and goes on; examples/physics/century.anu ends there.
            if (d > 2 && !(46386 in told) && !(54787 in told)) continue
            if (n[t " " b] != 2) { print "no answer for body " b " on day " t; bad = 1; continue }
            if (b == 3) continue
            for (k = 1; k <= 2; k++) { long[k] = 0
                for (c = 3; c <= 5; c++) { v[k, c] = at[k, t, b, c] - at[k, t, 3, c]; long[k] += v[k, c] ^ 2 }
                long[k] = sqrt(long[k]) }
            off = 0
            for (c = 3; c <= 5; c++) off += (v[1, c] / long[1] - v[2, c] / long[2]) ^ 2
            off = int(sqrt(off) * 343774.7 + 0.5)
            print t, names[b + 1], off
            if (off > (b == 4 ? 300 : 50)) { print names[b + 1] " is lost"; bad = 1 }
        }
        exit bad }'
