#!/bin/sh
# The exam of gaze.anu on photographs of the real sky with the direction hidden from it.
# Usage: sh gaze-check.sh GAZE.exe PLACE.exe STARS [PHOTOGRAPHS] [SEED]
#   STARS  stars_0_0v0_*.cat of Stellarium, see compare.anu. Needs curl, perl and the network.
# The photographs are cuts of the panorama of Axel Mellinger, given by the service hips2fits of the CDS, Strasbourg
# (https://alasky.cds.unistra.fr/hips-image-services/hips2fits): 1152 x 768 points, some 18 x 12 degrees, any direction, any turn,
# a focus up to 2.5 hundredths away from what gaze is told. They are fetched for the exam and thrown away; they are not ours to give.
# Every photograph is then shown in a mirror too: such a sky is nowhere, and a view of it is an invention.
# The lower half is hidden too, as behind a roof; without a graphics card gaze leaves out its second way and fewer halves are recognised.
# Measured 31.12.2026, seed 1912, 24 photographs never seen before, with a card: 24 recognised, 17 with a half hidden, the worst corner
# 67 seconds of arc off (a point is 57), nothing invented. Without the second way: 23 and 12.
# Ends with an error when a view is wrong by more than 180 seconds in a corner, when a mirror is recognised or fewer than 3 of 4 are.
set -eu
gaze=$1; place=$2; stars=$3; count=${4:-8}; seed=${5:-1}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
awk -v n="$count" -v seed="$seed" 'BEGIN { srand(seed); for (i = 0; i < n; i++) { z = 2 * rand() - 1; d = atan2(z, sqrt(1 - z * z)) * 57.29577951
    printf "%d %.4f %.4f %.2f %.3f\n", i, rand() * 360, d, rand() * 360, 17.65 + rand() * 0.9 } }' > "$work/hidden"
while read -r i ra dec turn wide; do
    # The green of the colours; the lowest row stands first in a FITS file.
    curl -sSf --retry 3 --retry-all-errors -m 60 "https://alasky.cds.unistra.fr/hips-image-services/hips2fits?hips=CDS%2FP%2FMellinger%2Fcolor&width=1152&height=768&fov=$wide&projection=TAN&coordsys=icrs&ra=$ra&dec=$dec&rotation_angle=$turn&format=fits" < /dev/null > "$work/fits"
    perl -e 'binmode STDIN; binmode STDOUT; local $/; $_ = substr(<STDIN>, 2880 + 884736, 884736); for ($r = 767; $r >= 0; $r--) { print substr($_, $r * 1152, 1152) }' < "$work/fits" > "$work/sky"
    perl -e 'binmode STDIN; binmode STDOUT; while (read(STDIN, $_, 1152)) { print scalar reverse $_ }' < "$work/sky" > "$work/mirror"
    # The lower half behind a black roof.
    perl -e 'binmode STDIN; binmode STDOUT; local $/; print substr(<STDIN>, 0, 442368), "\0" x 442368' < "$work/sky" > "$work/roof"
    cat "$stars" "$work/roof" | "$gaze" 36345 1 | tr -d '\r' > "$work/half"
    cat "$stars" "$work/sky" | "$gaze" 36345 1 | tr -d '\r' > "$work/view"
    said=$(cat "$stars" "$work/mirror" | "$gaze" 36345 1 | tr -d '\r'); case $said in view*) echo "$i invented: $said";; esac
    # The truth from the header of the photograph.
    head -c 2880 "$work/fits" | fold -w 80 | awk '/^PC1_1/ { a = $3 } /^PC1_2/ { b = $3 } /^CRVAL1/ { r = $3 } /^CRVAL2/ { d = $3 }
        END { t = atan2(-b, -a) * 57.29577951; printf "view focus %.0f ra %.0f dec %.0f roll %.0f midx 5755 midy 3845 by fits\n", 572.957795 / sqrt(a * a + b * b), r * 1e6, d * 1e6, (720 - t) * 1e6 }' > "$work/true"
    for v in true view half; do
        case $(cat "$work/$v") in view*) { cat "$work/$v"; for p in "x 20 y 20" "x 1130 y 20" "x 20 y 750" "x 1130 y 750"; do echo "sight star picture 0 $p"; done; } | "$place" | tr -d '\r' | awk '$1 == "sight" { print $12, $14 }' > "$work/$v.at";;
        *) : > "$work/$v.at";; esac
    done
    for v in view half; do paste -d ' ' "$work/true.at" "$work/$v.at" | awk -v i="$i" -v v="$v" 'NF == 4 { n++; e = ($1 - $3) / 1e6; if (e > 180) e -= 360; if (e < -180) e += 360; e *= cos($2 / 1e6 * 0.0174532925)
        f = ($2 - $4) / 1e6; o = sqrt(e * e + f * f) * 3600; if (o > w) w = o } END { if (n == 4) printf "%d %s worst corner off by %.0f seconds of arc\n", i, v, w; else print i, v, "refused" }'; done
done < "$work/hidden" | tee "$work/said"
awk -v n="$count" '/invented/ { bad++ } /worst/ { if ($2 == "half") halves++; else seen++; if ($7 > 180) wrong++; if ($7 > w) w = $7 } END { printf "recognised %d of %d, with a half hidden %d, worst corner %d seconds, wrong %d, invented %d\n", seen, n, halves, w, wrong, bad
    exit !(!bad && !wrong && seen * 4 >= n * 3) }' "$work/said"
