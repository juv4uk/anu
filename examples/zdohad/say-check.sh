#!/bin/sh
# The exam of say.anu without a photograph and without the network: lines whose meaning is known go in, the sentences are held against it.
# Usage: sh say-check.sh SAY.exe
# A planet in its place is told as seen, one without its light as gone, a star that is missing and a light without a cause as news;
# the Sun outside the picture and a planet at its very edge are not spoken of.
set -eu
say=$1
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
{ for k in look counts hidden stars onestar quiet news untimed; do echo "word $k -"; done
  echo "word body there {n}"; echo "word nobody gone {n} {p}"; echo "word missing missing {m1}"; echo "word flash flash {m1} {p}"
  for k in sun mars venus jupiter saturn p11 p12 p13 p21 p22 p23 p31 p32 p33; do echo "word $k $k"; done
  cat << 'LINES'
view focus 36000 ra 10000000 dec 5000000 roll 0 midx 5760 midy 3840 stars 20 of 20 by test
sight body picture 0 name sun ra 1 dec 1 x10 -10600 y10 3535
sight body picture 0 name mars ra 1 dec 1 x10 8245 y10 2083
sight body picture 0 name jupiter ra 1 dec 1 x10 5000 y10 7000
sight body picture 0 name saturn ra 1 dec 1 x10 60 y10 3000
sight flash picture 0 x 825 y 209 seen 5092 faint 1 by expect asked wander cause mars
sight flash picture 0 x 100 y 100 seen 3400 by expect asked cloud asked wander
sight missing picture 0 x 700 y 400 hip 101 mag 3200 by expect
expected 9 there 8 hidden 0 missing 1 changed 0 flash 1
LINES
} | "$say" | tr -d '\r' | grep -E '^(there|gone|missing|flash)' | sort > "$work/said"
printf 'flash 3,4 p11\ngone jupiter p32\nmissing 3,2\nthere mars\n' > "$work/right"
if diff "$work/right" "$work/said"; then echo "say: told what was to be told, and nothing else"; else exit 1; fi
