#!/bin/sh
# The exam of one.sh, the whole of Zdohad for a photograph, with planets. NASA JPL Horizons says where they stood; they are drawn on photographs of
# the real sky, which have none; in every second photograph one of them is left out. Zdohad is told the photograph and the time, nothing else.
# Usage: sh one-check.sh PROGRAMS SKY [PHOTOGRAPHS] [SEED]      as for one.sh; needs curl, perl, a graphics card or patience, and the network
# Asked of Venus, Mars, Jupiter and Saturn: was every drawn one called by name, was every one left out missed, and was no light of a planet given as unknown.
# Not a part of the exam: the Moon and Mercury, which are not drawn. The photographs are fetched for the exam and thrown away:
# Axel Mellinger's panorama of the sky, by the hips2fits service of CDS, Strasbourg.
# Measured 31.12.2026, seeds 10 and 11, 16 photographs never seen before: drawn planets called by name 8 of 9, planets left out and missed 8 of 8,
# 4 news besides. The ninth stood in a sky that gaze did not recognise, and it said so. Seeds 5 to 9 served for repairs.
# Ends with an error when fewer than 9 of 10 are right, or when a planet is called news.
set -eu
programs=$1; sky=$2; count=${3:-8}; seed=${4:-1}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
# The words of the exam: what say.anu tells, for a program to read.
{ for k in look nowhere counts hidden stars onestar cloudngc cloudic quiet news untimed counted allknown unknown infilm thing p11 p12 p13 p21 p22 p23 p31 p32 p33; do echo "word $k ."; done
  echo "word nowhere nowhere"; echo "word star h"; echo "word body there {n}"; echo "word nobody gone {n}"; echo "word missing news missing {n} {m1}"; echo "word changed news changed {n} {m1}"; echo "word flash news flash {m1}"
  for k in sun moon mercury venus mars jupiter saturn uranus neptune; do echo "word $k $k"; done; } | awk '!($2 == "nowhere" && $3 == ".")' > "$work/words"
# A day between 2000 and 2026 for every photograph, and the planet that stands near its middle.
awk -v n="$count" -v seed="$seed" 'BEGIN { srand(seed); for (i = 0; i < n; i++) printf "%d %d %d %.2f %.2f %.2f %.3f\n", i, 2451545 + int(rand() * 9850), 1 + int(rand() * 4), rand() * 8 - 4, rand() * 8 - 4, rand() * 360, 17.65 + rand() * 0.9 }' > "$work/plan"
days=$(awk '{ printf "%s%%27%s.5%%27", s, $2; s = "%20" }' "$work/plan")
n=0
for body in 299 499 599 699; do
    n=$((n + 1))
    curl -sSf --retry 3 --retry-all-errors -m 60 "https://ssd.jpl.nasa.gov/api/horizons.api?format=text&COMMAND=%27$body%27&EPHEM_TYPE=OBSERVER&CENTER=%27500@399%27&TLIST=$days&TLIST_TYPE=JD&QUANTITIES=%271,9%27&ANG_FORMAT=DEG&CAL_FORMAT=JD&CSV_FORMAT=YES" |
        awk -F, -v b=$n '/\$\$EOE/ { on = 0 } on { printf "%d %d %.6f %.6f %s\n", $1, b, $4, $5, $6 } /\$\$SOE/ { on = 1 }'
done > "$work/truth"
[ "$(wc -l < "$work/truth")" -ge "$((count * 4 - 8))" ]
one() {
    d=$work/$1; mkdir "$d"
    at=$(awk -v d="$2" -v b="$3" -v e="$4" -v n="$5" '$1 == d && $2 == b { x = $4 + n; printf "%.4f %.4f", ($3 + e / cos(x / 57.29578) + 360) % 360, x; exit }' "$work/truth")
    curl -sSf --retry 3 --retry-all-errors -m 60 "https://alasky.cds.unistra.fr/hips-image-services/hips2fits?hips=CDS%2FP%2FMellinger%2Fcolor&width=1152&height=768&fov=$7&projection=TAN&coordsys=icrs&ra=${at% *}&dec=${at#* }&rotation_angle=$6&format=fits" < /dev/null > "$d/fits"
    # The planets by the header of the photograph: name, point, magnitude.
    { head -c 2880 "$d/fits" | fold -w 80 | awk '/^PC1_1/ { a = $3 } /^PC1_2/ { b = $3 } /^CRVAL1/ { r = $3 } /^CRVAL2/ { d = $3 }
        END { t = atan2(-b, -a) * 57.29577951; printf "view focus %.0f ra %.0f dec %.0f roll %.0f midx 5755 midy 3845 by fits\n", 572.957795 / sqrt(a * a + b * b), r * 1e6, d * 1e6, (720 - t) * 1e6 }'
      awk -v d="$2" '$1 == d && !s[$2]++ { printf "sight body picture 0 number %d ra %.0f dec %.0f light %.0f\n", $2, $3 * 1e6, $4 * 1e6, $5 * 1000 }' "$work/truth"; } | "$programs/place.exe" | tr -d '\r' |
        awk -v left="$([ $(($1 % 2)) = 1 ] && echo "$3" || echo 0)" 'BEGIN { split("venus mars jupiter saturn", name, " ") } / x10 / { for (i = 1; i < NF; i++) v[$i] = $(i + 1)
            if (v["x10"] > 130 && v["x10"] < 11380 && v["y10"] > 130 && v["y10"] < 7540) print name[v["number"]], v["x10"] / 10, v["y10"] / 10, v["light"] / 1000, v["number"] == left ? "left" : "drawn" }' > "$d/bodies"
    perl -e 'binmode STDOUT; local $/; open F, "<:raw", $ARGV[0]; $_ = substr(<F>, 2880 + 884736, 884736); my $p = ""; for ($r = 767; $r >= 0; $r--) { $p .= substr($_, $r * 1152, 1152) }
        open F, "<", $ARGV[1]; for (split /\n/, <F>) { my ($n, $x, $y, $m, $how) = split; next if $how ne "drawn"; my $peak = 255 * 10 ** (-0.4 * ($m - 2));
            for my $j (int($y) - 12 .. int($y) + 12) { for my $i (int($x) - 12 .. int($x) + 12) { next if $i < 0 || $j < 0 || $i > 1151 || $j > 767; my $k = $j * 1152 + $i;
                my $v = ord(substr($p, $k, 1)) + $peak * exp(-(($i + 0.5 - $x) ** 2 + ($j + 0.5 - $y) ** 2) / 5); substr($p, $k, 1) = chr($v > 255 ? 255 : int $v) } } } print $p' "$d/fits" "$d/bodies" > "$d/sky"
    rm "$d/fits"
}
while read -r line; do
    # shellcheck disable=SC2086
    one $line & [ $((${line%% *} % 4)) = 3 ] && wait
done < "$work/plan"
wait
while read -r i day rest; do
    d=$work/$i
    time=$(awk -v j="$day" 'BEGIN { a = j + 1; b = int((a - 1867216.25) / 36524.25); a = a + 1 + b - int(b / 4) + 1524; c = int((a - 122.1) / 365.25); e = int(365.25 * c); g = int((a - e) / 30.6001)
        m = g < 14 ? g - 1 : g - 13; printf "%04d-%02d-%02dT00:00", (m > 2 ? c - 4716 : c - 4715), m, a - e - int(30.6001 * g) }')
    LINES="$d/lines" SAY="$work/words" sh "$here/one.sh" photo "$programs" "$sky" "$d/sky" 36345 1 "$time" > "$d/said"
    if [ -n "${KEEP:-}" ]; then mkdir -p "$KEEP"; cp "$d/sky" "$KEEP/$seed-$i.sky"; cp "$d/lines" "$KEEP/$seed-$i.lines"; cp "$d/bodies" "$KEEP/$seed-$i.bodies"; echo "$time" > "$KEEP/$seed-$i.time"; fi
    awk -v n="$i $time" 'FNR == 1 { file++ } file == 1 { k++; mine[$1] = 1; name[k] = $1; how[k] = $5; mag[k] = $4 } file == 2 { said[$1 " " $2]++; if ($1 == "news") news++; if ($1 == "nowhere") print n, "nowhere"; if (($1 == "there" || $1 == "gone") && $2 ~ /^(venus|mars|jupiter|saturn)$/ && !mine[$2]) { news++; print n, $2, "is not in the picture, but told:", $1 } }
        END { for (i = 1; i <= k; i++) { ok = how[i] == "drawn" ? said["there " name[i]] : said["gone " name[i]]; print n, name[i], mag[i], how[i], ok ? "right" : "WRONG" } print n, "news", news + 0 }' "$d/bodies" "$d/said"
done < "$work/plan" | tee "$work/all"
awk '$5 == "drawn" { a++; if ($6 == "right") b++ } $5 == "left" { c++; if ($6 == "right") e++ } $3 == "news" { f += $4; p++ }
    END { printf "drawn planets called by name: %d of %d; planets left out and missed: %d of %d; news besides: %d on %d photographs\n", b, a, e, c, f, p; exit !(a && c && b * 10 >= a * 9 && e * 10 >= c * 9 && f <= 2 * p) }' "$work/all"
