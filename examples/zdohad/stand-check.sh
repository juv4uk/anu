#!/bin/sh
# Holds the place of the eye, stand.anu inside of wander.anu, against NASA JPL Horizons (https://ssd.jpl.nasa.gov/horizons/, DE441, read
# 31.12.2026): where the bodies are seen from the observatory of Mykolaiv (code 089), from Siding Spring in Australia (413), from Hubble and
# from Webb, at the times of the clock below. The ways of the two telescopes in space are from Horizons as well.
# Usage: sh stand-check.sh WANDER.exe
# Prints how far each is off in seconds of arc, and how far it would be if the eye were in the middle of the Earth. Ends with an error
# when a planet is off by more than 10 seconds or the Moon by more than 60.
# Measured 31.12.2026 on 101 times of ten weeks from every place, 19 of three hours from Hubble: the planets within 4 seconds, the Moon within 35, which
# is the error of its own motion; with the eye in the middle of the Earth the Moon is up to a degree off.
set -eu
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
# The place, the time of sight.anu, the body, right ascension and declination of 2000 in millionths of a degree.
cat > "$work/truth" <<'END'
hst 4608002778 mars 330951259 -13054441
hst 4608002778 moon 131289730 20057098
hst 4608006250 mars 330975401 -13044270
hst 4608006250 moon 133751126 20723130
hst 4608011111 mars 331013362 -13031070
hst 4608011111 moon 133752501 20153985
mk 4608300000 jupiter 106106070 22959673
mk 4608300000 mars 333197254 -12232043
mk 4608300000 moon 169551653 2648310
mk 4608300000 venus 357391423 -2557492
mk 4610700000 jupiter 106512336 22938378
mk 4610700000 mars 350879487 -5081279
mk 4610700000 moon 127622830 21078735
mk 4610700000 venus 24660283 9603548
mk 4613700000 jupiter 109562823 22609127
mk 4613700000 mars 12260679 4266874
mk 4613700000 moon 162643387 5940625
mk 4613700000 venus 60884970 21474947
sso 4608300000 mars 333197137 -12231059
sso 4608300000 moon 169303860 3762315
sso 4610700000 mars 350879224 -5080082
sso 4610700000 moon 128716793 21921573
sso 4613700000 mars 12260213 4268322
sso 4613700000 moon 163568329 7010212
webb 4608300000 jupiter 106030852 22949020
webb 4608300000 mars 333196279 -12267814
webb 4608300000 moon 325037257 -29866386
webb 4608300000 venus 357281132 -2655992
webb 4610700000 jupiter 106409321 22930465
webb 4610700000 mars 351000627 -5069883
webb 4610700000 moon 42291664 5199949
webb 4610700000 venus 24668428 9547713
webb 4613700000 jupiter 109485648 22621237
webb 4613700000 mars 12456141 4359952
webb 4613700000 moon 79996766 24397927
webb 4613700000 venus 60912285 21486500
END
echo "stand lat 46971577 lon 31974700 high 47" > "$work/mk"
echo "stand lat -31277105 lon 149066100 high 1172" > "$work/sso"
cat > "$work/hst" <<'END'
stand day 4608002639 x -3980693 y -4956229 z 2554706
stand day 4608002778 x -3340941 y -5539421 z 2257713
stand day 4608002917 x -2641618 y -6023843 z 1920351
stand day 4608003056 x -1895197 y -6400862 z 1548654
stand day 4608006111 x 3028517 y 5781932 z -2098047
stand day 4608006250 x 2306134 y 6216305 z -1742945
stand day 4608006389 x 1542691 y 6539996 z -1356723
stand day 4608006528 x 751771 y 6747196 z -946268
stand day 4608010972 x 5110042 y -3855330 z -2459622
stand day 4608011111 x 5492713 y -3069237 z -2727263
stand day 4608011250 x 5777740 y -2228581 z -2946287
stand day 4608011389 x 5960082 y -1348317 z -3112800
END
cat > "$work/webb" <<'END'
stand day 4608200000 x -1009344484 y 566750618 z 489592612
stand day 4608300000 x -1028630623 y 522933002 z 478178718
stand day 4608400000 x -1046781785 y 478380180 z 465980083
stand day 4608500000 x -1063744089 y 433193644 z 453026296
stand day 4610600000 x -1141243443 y -516813768 z 50776203
stand day 4610700000 x -1132689050 y -557915391 z 27040525
stand day 4610800000 x -1123003627 y -598318005 z 3113647
stand day 4610900000 x -1112197697 y -637946918 z -20947426
stand day 4613600000 x -637274198 y -1302254927 z -594389703
stand day 4613700000 x -619907233 y -1314603213 z -611802670
stand day 4613800000 x -602599480 y -1326273847 z -628876037
stand day 4613900000 x -585365553 y -1337243840 z -645582789
END
: > "$work/none"
for who in mk sso hst webb; do
    { cat "$work/$who"; awk -v who="$who" '$1 == who && !seen[$2]++ { print "sight time day", $2 }' "$work/truth"; } > "$work/$who.lines"
done
# All times at once and in order for the eye in the middle, four eyes beside each other.
{ awk '!seen[$2]++ { print $2 }' "$work/truth" | sort -n | sed 's/^/sight time day /'; } > "$work/none.lines"
for who in none mk sso; do "$1" places < "$work/$who.lines" > "$work/$who.said" & done; wait
for who in hst webb; do "$1" places < "$work/$who.lines" > "$work/$who.said" & done; wait
for who in none mk sso hst webb; do tr -d '\r' < "$work/$who.said" | awk -v who="$who" '/^sight body/ { print "said", who, $12, $4, $6, $8 }'; done | cat - "$work/truth" | awk '
    function far(k, r, d,  x, y) { split(at[k], a, " "); x = a[1] - r; if (x > 180e6) x -= 360e6; if (x < -180e6) x += 360e6
        x *= cos(d / 1e6 * 0.01745329252); y = a[2] - d; return sqrt(x * x + y * y) * 0.0036 }
    $1 == "said" { at[$2 " " $3 " " $4] = $5 " " $6; next }
    { k = $1 " " $2 " " $3; if (!(k in at)) { print "no answer: " k; bad = 1; next }
      off = far(k, $4, $5); n++
      printf "%-4s %s %-7s %5.1f   from the middle of the Earth %7.1f\n", $1, $2, $3, off, far("none " $2 " " $3, $4, $5)
      if (off > ($3 == "moon" ? 60 : 10)) { print $3 " is lost"; bad = 1 } }
    END { exit bad || n < 20 }'
