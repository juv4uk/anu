#!/bin/sh
# Six lights near Sirius and a star of magnitude 3.5: which of them are the stars themselves. Usage: sh star-check.sh STAR.exe
set -eu
said=$(printf '%s\n' "star hip 32349 ra 101284620 dec -16721415 light -1460" "star hip 7 ra 10000000 dec 20000000 light 3500" \
    "sight flash picture 1 strength 192 ra 100650000 dec -16700000" "sight flash picture 2 strength 192 ra 102200000 dec -16700000" \
    "sight flash picture 3 strength 150 ra 10100000 dec 20000000" "sight flash picture 4 strength 150 ra 10500000 dec 20000000" \
    "sight flash picture 5 strength 1600 ra 10100000 dec 20000000" "sight flash picture 6 strength 150 ra 10100000 dec 20000000 cause moon" |
    "$1" | tr -d '\r' | awk '{ c = "none"; for (i = 1; i < NF; i++) if ($i == "cause") c = $(i + 1); printf "%s ", c }')
echo "$said"
[ "$said" = "star none star none none moon " ]
