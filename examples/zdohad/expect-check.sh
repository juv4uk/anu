#!/bin/sh
# The exam of expect.anu on photographs of the real sky in which stars were hidden and new lights planted.
# Usage: sh expect-check.sh GAZE.exe EXPECT.exe CLOUD.exe NAMES.exe PLACE.exe STARS DEEPER [PHOTOGRAPHS] [SEED]
#   STARS, DEEPER  stars_0_0v0_*.cat and stars_1_0v0_*.cat of Stellarium, see expect.anu. Needs curl, perl and the network.
# The photographs are the same kind of cuts as in gaze-check.sh, fetched for the exam and thrown away; gaze itself finds the direction.
# In each, up to 3 lone stars of magnitude 3 to 5 are covered with the sky beside them, and the light of up to 3 others of magnitude 3
# to 4.4 is laid on empty places, where it is stronger than what was there: such a photograph is not even in light, sums would lie. Where the stars are is told by the header of the photograph, not by gaze or expect.
# Asked down to magnitude 5. Known variable stars are named as restless, not reported as missing or changed. Other news on an untouched
# photograph may be a star that changes or two faint ones that the lens made one.
# Earlier baseline, before naming listed variables. Measured 31.12.2026, seeds 61301 to 61303, 24 photographs never seen before:
# 196 stars of 196 on their places, 49 hidden of 52 and 34
# planted of 35 noticed, 13 clusters named, 24 news left on the untouched. Two variable-star cases prompted this rule: chi Cygni was not there
# (seed 7) and R Hydrae was fainter by two magnitudes (seed 61301); VSX marks both as variable stars.
# Seeds 21 and 22 fail, with the program of that day as with the one before: 29 hidden of 35, and 22 news in one photograph of Carina.
# Ends with an error when fewer than 9 of 10 are found, or when there are more than two such news a photograph.
set -eu
gaze=$1; expect=$2; cloud=$3; names=$4; place=$5; stars=$6; deeper=$7; count=${8:-8}; seed=${9:-1}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
sh "$(dirname "$0")/clouds.sh" > "$work/clouds"
"$names" 6000 < "$stars" | tr -d '\r' > "$work/lines"
awk -v n="$count" -v seed="$seed" 'BEGIN { srand(seed); for (i = 0; i < n; i++) { z = 2 * rand() - 1; d = atan2(z, sqrt(1 - z * z)) * 57.29577951
    printf "%d %.4f %.4f %.2f %.3f\n", i, rand() * 360, d, rand() * 360, 17.65 + rand() * 0.9 } }' > "$work/hidden"
one() {
    d=$work/$1; mkdir "$d"
    curl -sSf --retry 3 --retry-all-errors -m 60 "https://alasky.cds.unistra.fr/hips-image-services/hips2fits?hips=CDS%2FP%2FMellinger%2Fcolor&width=1152&height=768&fov=$5&projection=TAN&coordsys=icrs&ra=$2&dec=$3&rotation_angle=$4&format=fits" < /dev/null > "$d/fits"
    perl -e 'binmode STDIN; binmode STDOUT; local $/; $_ = substr(<STDIN>, 2880 + 884736, 884736); for ($r = 767; $r >= 0; $r--) { print substr($_, $r * 1152, 1152) }' < "$d/fits" > "$d/sky"
    { head -c 2880 "$d/fits" | fold -w 80 | awk '/^PC1_1/ { a = $3 } /^PC1_2/ { b = $3 } /^CRVAL1/ { r = $3 } /^CRVAL2/ { d = $3 }
        END { t = atan2(-b, -a) * 57.29577951; printf "view focus %.0f ra %.0f dec %.0f roll %.0f midx 5755 midy 3845 by fits\n", 572.957795 / sqrt(a * a + b * b), r * 1e6, d * 1e6, (720 - t) * 1e6 }'
      sed 's/^star/sight star picture 0/' "$work/lines"; } | "$place" | tr -d '\r' | awk '/ x10 / { for (i = 1; i < NF; i++) v[$i] = $(i + 1); print v["x10"] / 10, v["y10"] / 10, v["light"], v["hip"] }' > "$d/at"
    # Spoils the photograph and says what it did: gone X Y, new X Y.
    perl -e 'binmode STDOUT; my ($at, $sky, $seed) = @ARGV; srand($seed); open F, "<", $at; my @s = map { [split] } <F>; close F; open F, "<:raw", $sky; local $/; my $p = <F>; close F;
        sub px { ord substr($p, $_[1] * 1152 + $_[0], 1) } sub put { my ($x, $y, $v) = @_; $v = $v < 0 ? 0 : $v > 255 ? 255 : int($v); substr($p, $y * 1152 + $x, 1) = chr $v }
        sub lone { my ($x, $y, $r) = @_; !grep { my $q = ($_->[0] - $x) ** 2 + ($_->[1] - $y) ** 2; $q > 1 && $q < $r * $r } @s }
        my @ok = sort { $a->[4] <=> $b->[4] } map { [@$_, rand] } grep { $_->[0] > 40 && $_->[0] < 1112 && $_->[1] > 40 && $_->[1] < 728 && $_->[2] >= 3000 && $_->[2] <= 5000 && lone($_->[0], $_->[1], 25) } @s;
        my @gone = splice @ok, 0, @ok > 5 ? 3 : @ok / 2; my @from = grep { $_->[2] <= 4400 } @ok; $#from = 2 if @from > 3; my @did;
        for my $s (@from) { my ($x, $y); do { $x = 40 + int rand 1072; $y = 40 + int rand 688 } until lone($x, $y, 25); my ($a, $b) = (int $s->[0], int $s->[1]);
            my @add; for my $j (-8 .. 8) { for my $i (-8 .. 8) { push @add, [$x + $i, $y + $j, px($a + $i, $b + $j)] if $i * $i + $j * $j < 72 } }
            $_->[2] > px($_->[0], $_->[1]) and put(@$_) for @add; push @did, "new $x $y $s->[2]" }
        for my $s (@gone) { my ($a, $b) = (int $s->[0], int $s->[1]); my @t; for my $w ([22, 0], [-22, 0], [0, 22], [0, -22]) { my $sum = 0; for my $j (-9 .. 9) { for my $i (-9 .. 9) { $sum += px($a + $w->[0] + $i, $b + $w->[1] + $j) } } push @t, [$sum, $w] }
            my $w = (sort { $a->[0] <=> $b->[0] } @t)[0][1]; for my $j (-9 .. 9) { for my $i (-9 .. 9) { put($a + $i, $b + $j, px($a + $w->[0] + $i, $b + $w->[1] + $j)) if $i * $i + $j * $j < 90 } } push @did, "gone $s->[0] $s->[1] $s->[2]" }
        print $p; print STDERR "$_\n" for @did' "$d/at" "$d/sky" "$((seed * 1000 + $1))" > "$d/bad" 2> "$d/did"
    for v in sky bad; do
        cat "$stars" "$d/$v" | "$gaze" 36345 1 | tr -d '\r' > "$d/view"
        case $(cat "$d/view") in view*) ;; *) echo "$1 $v nowhere"; continue;; esac
        # shellcheck disable=SC2046
        cat "$stars" "$deeper" "$d/$v" | "$expect" 2 1 5000 $(cat "$d/view") | cat "$work/clouds" - | "$cloud" | tr -d '\r' | grep -v ' faint 1 ' > "$d/said"
        [ "$v" = bad ] || : > "$d/none"
        awk -v n="$1" -v v="$v" -v did="$([ "$v" = bad ] && echo "$d/did" || echo "$d/none")" 'BEGIN { while ((getline line < did) > 0) { split(line, f, " "); k++; kind[k] = f[1]; x[k] = f[2]; y[k] = f[3]; m[k] = f[4]; all[f[1]]++ } }
            /^sight restless / { variable++; for (i = 1; i <= k; i++) if (kind[i] == "gone" && ($6 - x[i]) ^ 2 + ($8 - y[i]) ^ 2 < 16 && !hit[i]++) got[kind[i]]++; next }
            /^sight/ { own = 0; for (i = 1; i <= k; i++) if (($6 - x[i]) ^ 2 + ($8 - y[i]) ^ 2 < 16 && (kind[i] == "new") == ($2 == "flash")) { own = 1; if (/ cause /) wrong++; else if (!hit[i]++) got[kind[i]]++ }
                if (!own && / cause /) clouds++; else if (!own) { extra++; print n, v, "false:", $0 } }
            /^expected/ { print n, v, "sum gone", got["gone"] + 0, "of", all["gone"] + 0, "new", got["new"] + 0, "of", all["new"] + 0, "false", extra + 0, "expected", $2, "there", $4, "clouds", clouds + 0, "known variables", variable + 0 }
            END { for (i = 1; i <= k; i++) if (!hit[i]) print n, v, "not noticed:", kind[i], x[i], y[i], m[i] }' "$d/said"
    done > "$d/result"
    rm -f "$d/fits"
}
while read -r i ra dec turn wide; do
    one "$i" "$ra" "$dec" "$turn" "$wide" &
    [ $((i % 4)) = 3 ] && wait
done < "$work/hidden"
wait
cat "$work"/*/result | sort -n | tee "$work/all" | grep -v " sum "
awk '/ sum / { gone += $5; g += $7; new += $9; w += $11; variables += $22; if ($2 == "sky") { quiet++; f0 += $13; e += $15; t += $17; c += $19 } else { f1 += $13 } } / nowhere/ { lost++ }
    END { printf "stars that must be there and are: %d of %d; hidden stars noticed: %d of %d; planted lights noticed: %d of %d; clusters called by name: %d; known variables named: %d; news left: %d on %d untouched photographs, %d on the spoiled; nowhere %d\n", t, e, gone, g, new, w, c, variables, f0, quiet, f1, lost
    exit !(gone * 10 >= g * 9 && new * 10 >= w * 9 && f0 <= 2 * quiet && quiet) }' "$work/all"
