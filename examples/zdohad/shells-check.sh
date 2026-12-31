#!/bin/sh
# Holds the first shell of the sphere, what a person sees with bare eyes, against Stellarium 26.4 (https://stellarium.org/), read by its script
# 31.12.2026 over the observatory of Mykolaiv: at noon, in the dusk and in a night of a nearly full Moon of 2026.
# Usage: sh shells-check.sh WANDER.exe SHELLS.exe
# Ends with an error when a body above the ground stands more than 0.05 of a degree elsewhere, or is more than 0.15 of a magnitude brighter or
# fainter; when the faintest star of the best place of the sky is out of what is known for noon, dusk and night; or when the eye sees what it cannot.
# The Moon within a day of being new is left out: how bright it is there nobody has measured, and the two formulas are 1.2 magnitudes apart.
# Measured 31.12.2026 on ten moments: heights within 0.012 of a degree, planets within 0.08 of a magnitude, the Moon 0.11 where it is lit.
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
# The time of sight.anu, the body, how high in degrees, the magnitude.
cat > "$work/truth" <<'END_OF_TRUTH'
4618641667 sun 66.305 -26.708
4618641667 mercury 58.978 0.492
4618641667 venus 49.460 -4.001
4618641667 mars 47.235 1.257
4618641667 jupiter 52.735 -1.840
4618641667 saturn 14.226 0.833
4618641667 uranus 56.813 5.831
4618641667 neptune 6.457 7.781
4618675000 mercury 13.394 0.514
4618675000 venus 21.912 -4.002
4618675000 jupiter 17.414 -1.839
4608191667 moon 52.050 -12.652
4608191667 jupiter 39.425 -2.425
4608191667 uranus 3.340 5.772
END_OF_TRUTH
# Sirius, Vega, Arcturus, Rigel, Polaris, and one star of magnitude 5.5 beside Vega.
cat > "$work/stars" <<'END_OF_STARS'
star hip 32349 ra 101284620 dec -16721415 light -1460
star hip 91262 ra 279235926 dec 38785087 light 30
star hip 69673 ra 213910165 dec 19173629 light -50
star hip 24436 ra 78634605 dec -8201482 light 130
star hip 11767 ra 37954561 dec 89264109 light 1980
star hip 1 ra 280000000 dec 39000000 light 5500
END_OF_STARS
for day in 4618641667 4618675000 4608191667 4618691667; do
    { echo "stand lat 46971577 lon 31974700 high 47"; echo "sight time day $day"; } | "$1" places > "$work/$day.places" &
done; wait
for day in 4618641667 4618675000 4608191667 4618691667; do
    cat "$work/$day.places" "$work/stars" | "$2" 250 | tr -d '\r' | sed "s/^/$day /" > "$work/$day.said"
done
cat "$work/truth" "$work"/*.said | awk '
    function word(w,  i) { for (i = 1; i < NF; i++) if ($i == w) return $(i + 1); return "" }
    function wrong(what) { print "WRONG: " what; bad = 1 }
    function apart(a, b) { return a > b ? a - b : b - a }
    NF == 4 { high[$1 " " $2] = $3; light[$1 " " $2] = $4; next }
    $2 == "stand" { next }
    { who = $2 == "star" ? word("hip") : word("name"); k = $1 " " who; up = word("alt") / 1000; m = word("light") / 1000
      if (word("limit") != "" && (!($1 in best) || word("limit") / 1000 > best[$1])) best[$1] = word("limit") / 1000
      if (word("eye") == 1) seen[$1] = seen[$1] " " who
      if (word("eye") == 1 && up < 0) wrong(k " is seen below the ground")
      if (k in high) { n++
          printf "%s %-8s height %7.3f, Stellarium %7.3f; magnitude %7.3f, Stellarium %7.3f\n", $1, who, up, high[k], m, light[k]
          if (apart(up, high[k]) > 0.05 || apart(m, light[k]) > 0.15) wrong(k) } }
    END { noon = 4618641667; dusk = 4618675000; moonlit = 4608191667; dark = 4618691667
      for (d in best) print d, "faintest", best[d], "seen:" seen[d]
      if (n != 14) wrong("not all bodies were named")
      if (best[noon] > -3 || seen[noon] != " sun") wrong("noon")
      if (seen[dusk] !~ /venus/ || seen[dusk] !~ /jupiter/ || seen[dusk] ~ /uranus/) wrong("dusk")
      if (seen[moonlit] !~ /moon/ || seen[moonlit] !~ /jupiter/ || seen[moonlit] ~ /uranus/) wrong("night of the Moon")
      if (best[dark] < 5.5 || best[dark] > 7 || seen[dark] !~ / 1$/) wrong("dark night")
      exit bad }'
