#!/bin/sh
# Writes the clusters, nebulae and galaxies to magnitude 9 as lines for cloud.anu, some 350 of them. Needs curl and the network.
# Usage: sh clouds.sh > clouds.lines
# They come from the NGC 2000.0 catalogue at the HEASARC of NASA, https://heasarc.gsfc.nasa.gov/W3Browse/all/ngc2000.html, by its open TAP
# service; the list is not part of this repository. Only the question about the whole sky is sent. The Pleiades have no number there.
set -eu
curl -sSf -m 60 -G "https://heasarc.gsfc.nasa.gov/xamin/vo/tap/sync" --data-urlencode "REQUEST=doQuery" --data-urlencode "LANG=ADQL" --data-urlencode "FORMAT=text" \
    --data-urlencode "QUERY=SELECT name,ra,dec,app_mag,ang_diameter FROM ngc2000 WHERE app_mag<9 AND source_type<>'*' ORDER BY ra" |
    awk -F'|' '$1 ~ /^(NGC|IC) [0-9]+ *$/ { split($1, w, " "); printf "sight cloud %s %d ra %.0f dec %.0f wide %.0f light %.0f\n", tolower(w[1]), w[2], $2 * 1e6, $3 * 1e6, $5 * 60, $4 * 1000; n++ }
        END { exit !(n > 200) }'
