#!/bin/sh
# Did another telescope, years later, see something at the same place? Asked for places that the
# catalogues of ask.sh could not explain.
# Usage: again.sh < ANSWERS > ANSWERS     lines of zdohad.sh: name, place, verdict, why, with tabs
#
# The survey is Pan-STARRS1 (DR2, mean objects, https://catalogs.mast.stsci.edu/docs/panstarrs.html):
# the sky north of declination -30, most of it 2010 to 2014, deeper than the pictures of SDSS.
# Something within 3 seconds of arc, detected at least twice, makes the place "known". An answer
# without anything makes it "not seen again": a satellite, a flaw of the picture, a thing that moved
# or went out. That is a reason to look, not a discovery. Silence of the service changes nothing.
set -eu
tab=$(printf '\t')
answer=$(mktemp); trap 'rm -f "$answer"' EXIT
while IFS="$tab" read -r name place verdict why; do
    set -- $place
    if [ "$verdict" = "do not know" ] && [ "$2" -gt -30000000 ]; then
        url=$(echo "$place" | awk '{ printf "https://catalogs.mast.stsci.edu/api/v0.1/panstarrs/dr2/mean.csv?ra=%.6f&dec=%.6f&radius=0.000833&nDetections.gte=2&columns=%%5BobjName,nDetections,distance%%5D", $1 / 1000000, $2 / 1000000 }')
        # The service often answers 500 and is well a moment later.
        for try in 1 2 3; do
            code=$(curl -s -m 30 -o "$answer" -w '%{http_code}' "$url" </dev/null) || code=000
            [ "$code" = 200 ] && break
            sleep 1
        done
        if [ "$code" = 200 ]; then
            if [ ! -s "$answer" ] || ! grep -q '[^[:space:]]' "$answer"; then verdict="not seen again"; why="nothing in Pan-STARRS1"
            elif grep -q '^PSO ' "$answer"; then
                verdict=known; why="seen again by Pan-STARRS1: $(tr -d '\r' < "$answer" | awk -F, '/^PSO /{ print $1 ", " $2 " times"; exit }')"
            fi
        fi
    fi
    printf '%s\t%s\t%s\t%s\n' "$name" "$place" "$verdict" "$why"
done
