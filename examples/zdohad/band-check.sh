#!/bin/sh
# The exam of band.anu, which joins what is seen in many kinds of light into one thing.
# Usage: sh band-check.sh BAND.exe [SEED [FOLDER]]
# Without FOLDER on an invented sky, no network: 40000 radio and 9000 X-ray sources by chance, 1000 things that shine in both, and
# 2000 gamma sources with errors of 1 to 12 minutes of arc, of which 700 belong to such a thing. Who belongs to whom is known here only.
# With FOLDER, made by bands.sh, on the real sky: truth is what the people of Fermi hold a source for, right within a minute of arc; and
# every third gamma source is put 2 degrees away, where it belongs to nothing.
# Measured 31.12.2026 on the real sky, never fitted to it: 2286 gamma sources joined surely; Fermi names 2224 of them, 2170 the same,
# 29 up to 3 minutes away, 25 others. Of 2399 put away 25 were joined to something. With radio alone 1491 were right, with X-rays 2032.
# Ends with an error when more than 6 of 100 sure answers are wrong or fewer than half, on the real sky a fifth, are found.
set -eu
band=$1; seed=${2:-1}; folder=${3:-}
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
if [ -z "$folder" ]; then
    awk -v seed="$seed" -v truth="$work/truth" 'function normal() { return sqrt(-2 * log(1 - rand())) * cos(6.2831853 * rand()) }
        function place() { z = 2 * rand() - 1; dec = atan2(z, sqrt(1 - z * z)) * 57.29577951; ra = rand() * 360 }
        function light() { return 50 / (1 - rand()) }
        # near is in seconds of arc; the source is thrown off by it.
        function say(band, near, strong,   d, r) { d = dec + normal() * near / 3600; if (d > 90) d = 180 - d; if (d < -90) d = -180 - d
            r = ra + normal() * near / 3600 / cos(dec * 0.01745329); if (r < 0) r += 360; if (r >= 360) r -= 360
            printf "sight source band %s ra %.0f dec %.0f near %.0f strong %.0f\n", band, r * 1e6, d * 1e6, near * 10, strong; line++ }
        BEGIN { srand(seed)
            for (i = 0; i < 40000; i++) { place(); say("radio", 2, light()) }
            for (i = 0; i < 9000; i++) { place(); say("xray", 10, light()) }
            for (i = 0; i < 1000; i++) { place(); say("radio", 2, 4 * light()); say("xray", 10, light())
                if (i < 700) { print line, ra, dec > truth; say("gamma", 60 * 12 ^ rand(), light()) } }
            for (i = 0; i < 1300; i++) { place(); print line, "none", 0 > truth; say("gamma", 60 * 12 ^ rand(), light()) } }' > "$work/lines"
    right=60
else
    awk -v seed="$seed" -v truth="$work/truth" 'BEGIN { srand(seed) }
        FNR == NR { r[$1] = $5; d[$1] = $6; next }
        $4 == "gamma" { who = n++; if (who % 3) { if (r[who] != "none") print FNR - 1, r[who], d[who] > truth } else {
            t = rand() * 6.2831853; dec = $8 / 1e6 + 2 * sin(t); if (dec > 88) dec = 88; if (dec < -88) dec = -88
            ra = $6 / 1e6 + 2 * cos(t) / cos(dec * 0.01745329); while (ra < 0) ra += 360; while (ra >= 360) ra -= 360
            $6 = sprintf("%.0f", ra * 1e6); $8 = sprintf("%.0f", dec * 1e6); print FNR - 1, "none", 0 > truth } }
        { print }' "$folder/truth" "$folder/sky.lines" > "$work/lines"
    right=180
fi
"$band" < "$work/lines" | tr -d '\r' > "$work/said"
awk -v right="$right" -v real="$folder" 'FNR == NR { r[$1] = $2; d[$1] = $3; if ($2 == "none") none++; else some++; next }
    / gamma / { split("", v); for (i = 3; i < NF; i += 2) v[$i] = $(i + 1); g = v["gamma"]; if (!(g in r)) next
        if (r[g] == "none") { empty[$2]++; next }
        if ($2 != "object") { left[$2]++; next }
        a = v["ra"] / 1e6 - r[g]; if (a > 180) a -= 360; if (a < -180) a += 360; a *= cos(d[g] * 0.01745329); b = v["dec"] / 1e6 - d[g]
        if (sqrt(a * a + b * b) * 3600 <= right) good++; else bad++ }
    END { printf "belong to something %d: joined rightly %d, wrongly %d; perhaps %d, one of several %d, nothing found %d\n", some, good, bad, left["perhaps"], left["several"], left["alone"]
        printf "belong to nothing %d: joined all the same %d; perhaps %d, one of several %d, alone %d\n", none, empty["object"], empty["perhaps"], empty["several"], empty["alone"]
        wrong = bad + empty["object"]; exit !(good && wrong * 100 <= 6 * (good + wrong) && good * 10 >= some * (real == "" ? 5 : 2)) }' "$work/truth" "$work/said"
tail -4 "$work/said"
