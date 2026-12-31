#!/bin/sh
# Gives omens.anu an invented sky of 60 years, in which everything moves evenly, and holds its answers against a second count, made here with awk
# in another way: which years have Saturn in Rohini, the Moon in Revati before the full Moon of Kartika, the turn of winter before the lighted half of
# Magha, and an omen thirty years later. The time is laid about 700 BC, where the turn of winter falls into Magha now and then.
# Usage: sh omens-check.sh OMENS.exe
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
awk 'BEGIN { for (n = 0; n < 21915; n++) { s = (300000 + n * 985.609) % 360000; m = (310000 + n * 13176.358) % 360000; a = (m - s + 360000) % 360000
    new = (s - a * 0.08085 + 360000) % 360000; sat = (10000 + n * 33.459) % 360000; mars = (n * 524.02) % 360000; jup = (n * 83.09) % 360000
    printf "sight almanac day %d tithi %d passed 0 month %d mansion 1 quarter 1 sun %d mercury 0 venus 0 moon %d mars %d jupiter %d saturn %d uranus 0 neptune 0 north 4000\n", -94900021570 + n * 100000, int(a / 12000) + 1, (int(new / 30000) + 1) % 12 + 1, s, m, mars, jup, sat } }' > "$work/nights"
cat > "$work/omens" <<'END_OF_OMENS'
sight omen number 0 first -25 last 0
sight clause number 0 of month low 8 high 8
sight clause number 0 of moon low 346667 high 13333
sight omen number 1 first -3 last 30
sight clause number 1 of saturn low 40000 high 53333
sight omen number 2 first 60 last 120
sight clause number 2 of month low 11 high 11
sight clause number 2 of tithi low 4 high 8
sight clause number 2 of turn low 0 high 15000
sight omen number 3 first 10900 last 11000
sight clause number 3 of mars low 120000 high 133333
sight clause number 3 of tithi low 30 high 1
sight omen number 4 first 0 last 200
sight clause number 4 of backmars low 1 high 1
END_OF_OMENS
cat "$work/omens" "$work/nights" | "$1" | tr -d '\r' | awk '/kartika/ { print $4, $8 }' > "$work/said"
awk '{ t[NR] = $6; mo[NR] = $10; su[NR] = $16; m[NR] = $22; ma[NR] = $24; sa[NR] = $28; d[NR] = $4 }
    function turn(n,  y) { y = (d[n] / 100000 - 36524.5) / 365.25; return (su[n] + 23857 - 270000 + (50.288 * y + 0.0001112 * y * y) / 3.6 + 720000) % 360000 }
    END { for (n = 2; n + 11000 <= NR; n++) if (mo[n] == 8 && t[n] == 16 && t[n - 1] <= 15) { b = 0
        for (k = n - 25; k <= n; k++) if (k > 0 && mo[k] == 8 && (m[k] >= 346667 || m[k] <= 13333)) { b += 1; break }
        for (k = n - 3; k <= n + 30; k++) if (k > 0 && sa[k] >= 40000 && sa[k] <= 53333) { b += 2; break }
        for (k = n + 60; k <= n + 120; k++) if (mo[k] == 11 && t[k] >= 4 && t[k] <= 8 && turn(k) <= 15000) { b += 4; break }
        for (k = n + 10900; k <= n + 11000; k++) if (ma[k] >= 120000 && ma[k] <= 133333 && (t[k] == 30 || t[k] == 1)) { b += 8; break }
        if (n > 25) print d[n], b } }' "$work/nights" > "$work/truth"
echo "years $(wc -l < "$work/truth"), kinds of answers $(cut -d' ' -f2 "$work/truth" | sort -u | wc -l)"
[ "$(wc -l < "$work/truth")" -gt 20 ]
[ "$(cut -d' ' -f2 "$work/truth" | sort -u | wc -l)" -gt 3 ]
cmp "$work/said" "$work/truth" || { diff "$work/said" "$work/truth" | head; exit 1; }
