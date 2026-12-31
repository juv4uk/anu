#!/bin/sh
# Zdohad begins in 3230 BC and in 3146 BC, moves the bodies by Newton's law, and tells the sky as the almanacs of India do. Held against NASA JPL Horizons
# (https://ssd.jpl.nasa.gov/horizons/, DE441, read 31.12.2026) and against what the panchang of https://www.drikpanchang.com/ has for Mathura.
# Usage: sh almanac-check.sh WANDER.exe ALMANAC.exe
# Ends with an error when a body of 3228 BC is off by more than 10 seconds of arc, or the tithi, the mansion or the month are others.
# Measured 31.12.2026: over 128 years from the first start, on five nights, the Moon within 44 seconds, Mercury within 32, Venus 16, the Sun 11, all else 8.
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
cat > "$work/first" <<'END_OF_START'
sight start number 0 day -187335500000 x 36326977872 y -39840306644 z -18721715147 vx 5483118 vy 2176662 vz 774117
sight start number 1 day -187335500000 x 4320309901893 y -3606389539551 z -2394874550078 vx 13505428727 vy 19051963970 vz 8402819298
sight start number 2 day -187335500000 x 6444385806644 y -8036377388551 z -3886136335461 vx 15203418555 vy 10452872139 vz 3551850233
sight start number 3 day -187335500000 x -12520514524720 y 7207941959670 z 3251167182325 vx -8918954514 vy -12427650105 vz -5552401789
sight start number 4 day -187335500000 x -12486471073757 y 7226089668550 z 3257117801750 vx -9209251810 vy -11991354236 vz -5400677128
sight start number 5 day -187335500000 x 15162369510202 y -12860576415533 z -6418323419386 vx 9874697210 vy 9528815519 vz 3953269897
sight start number 6 day -187335500000 x -19185584603628 y 69550996570970 z 30529982108009 vx -6880809576 vy -1407158974 vz -413726437
sight start number 7 day -187335500000 x -99243736748050 y -109362727886239 z -41104293111628 vx 3641836928 vy -2944533109 vz -1319359228
sight start number 8 day -187335500000 x -166140092513347 y -209824184270430 z -89579266028443 vx 2940758999 vy -2123377808 vz -979080902
sight start number 9 day -187335500000 x 342312024475784 y 269224133827872 z 101774518709881 vx -1911108254 vy 2083921698 vz 899981339
END_OF_START
cat > "$work/later" <<'END_OF_START'
sight start number 0 day -184267400000 x 117954045431 y -25267828227 z -14578663448 vx 4863024 vy 5641660 vz 2260400
sight start number 1 day -184267400000 x -1901479480456 y -6045247448571 z -2936075891961 vx 20176689921 vy -4112227781 vz -4532708944
sight start number 2 day -184267400000 x -8225886961180 y 5985159299530 z 3119206741215 vx -12040538159 vy -13906996727 vz -5250369784
sight start number 3 day -184267400000 x -12360064040305 y 7330453928442 z 3300864285988 vx -9049104275 vy -12351415218 vz -5517028794
sight start number 4 day -184267400000 x -12326298444721 y 7345583230788 z 3309877926124 vx -9271838543 vy -11902491316 vz -5268482887
sight start number 5 day -184267400000 x -23730787503266 y -2382859912209 z -182523728003 vx 2070349108 vy -11137566220 vz -5139338151
sight start number 6 day -184267400000 x -54157170786485 y 53149013643346 z 24434049662697 vx -5205542736 vy -4218729498 vz -1673514235
sight start number 7 day -184267400000 x -146935460370704 y -4258673774892 z 3245417765837 vx -251590342 vy -4704933208 vz -1903777646
sight start number 8 day -184267400000 x -166966424558852 y -209166570530643 z -89278474902152 vx 2932491698 vy -2134247180 vz -983583639
sight start number 9 day -184267400000 x -327935985690601 y -294196393092182 z -112349028612789 vx 2019385865 vy -1932580207 vz -840711110
END_OF_START
# The midnight between 19 and 20 July 3228 BC in Mathura: right ascension and declination of 2000 in millionths of a degree.
cat > "$work/truth" <<'END_OF_TRUTH'
jupiter 176203813 3053910
mars 119361242 21629193
mercury 176604881 2866176
moon 68982098 18107531
neptune 45506887 15341561
saturn 249663443 -20372196
sun 163574581 7316794
uranus 240137898 -20495832
venus 130134164 12283401
END_OF_TRUTH
{ cat "$work/first"; for day in -187242621570 -187242521570 -187242421570; do echo "sight time day $day"; done; } | "$1" places | tr -d '\r' > "$work/births" &
{ cat "$work/later"; echo "sight time day -183971100910"; } | "$1" places | tr -d '\r' > "$work/war" &
wait
awk 'NR == FNR { ra[$1] = $2; dec[$1] = $3; next }
    /^sight body/ && $12 == -187242421570 { x = $6 - ra[$4]; if (x > 180e6) x -= 360e6; if (x < -180e6) x += 360e6
        x *= cos($8 / 1e6 * 0.01745329252); y = $8 - dec[$4]; off = sqrt(x * x + y * y) * 0.0036; n++
        printf "%-8s %5.1f\n", $4, off; if (off > 10) { print $4 " is lost"; bad = 1 } }
    END { exit bad || n != 9 }' "$work/truth" "$work/births"
"$2" 23857 27500000 77670000 < "$work/births" | tr -d '\r' | tee "$work/said"
# Saptami with Krittika on the 18th, Ashtami with Rohini on the 19th, in Shravana; and Vrishabha rising.
awk '{ got = got " " $6 "/" $12 "/" $10 } END { sub(/.* rising /, ""); if (got != " 21/2/5 22/3/5 23/4/5" || $0 < 30000 || $0 > 60000) { print "WRONG:" got " rising " $0; exit 1 } }' "$work/said"
# On the night of the birth Horizons has the Moon 4515 south of the path of that day (quantity 31); from the path of 2000 it would be 3890.
awk '{ for (i = 1; i < NF; i++) if ($i == "north") l = $(i + 1) } END { if (l > -4465 || l < -4565) { print "WRONG: north " l; exit 1 } }' "$work/said"
# Another zero moves the mansions of a body at a border, never the tithi.
for zero in 22411 23857 24740; do "$2" $zero < "$work/births" | tr -d '\r' | awk '{ print $6, $12 }' | tail -1; done | sort -u > "$work/zeros"
[ "$(cat "$work/zeros")" = "23 4" ]
# Before dawn of 11 February 3138 BC in India: a full Moon near enough to the path of the Sun for an eclipse.
"$2" < "$work/war" | tr -d '\r' | awk '{ print; for (i = 1; i < NF; i++) if ($i == "north") l = $(i + 1); if (l > 1050 || l < -1050 || $6 < 15 || $6 > 16) { print "WRONG: no eclipse"; exit 1 } }'
