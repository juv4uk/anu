#!/bin/sh
# Asks once for all known stars (Gaia DR3) around a list of places, for rest.anu.
# Usage: stars.sh LIST > stars.txt
#        (cat stars.txt; places.sh LIST < places.txt) | rest.exe | check.sh known.exe
#   LIST  one line a picture: right ascension and declination of its middle, millionths of a degree
# Around each place 0.0625 of a degree is taken, enough for a picture of 192 x 192 points of SDSS.
# One request for the whole list; keep the answer. The service is that of the GAVO data center,
# https://dc.zah.uni-heidelberg.de/ ; only the places are sent.
set -eu
places=$(mktemp); answer=$(mktemp); trap 'rm -f "$places" "$answer"' EXIT
{
    echo '<VOTABLE version="1.3"><RESOURCE><TABLE><FIELD name="ra" datatype="double"/><FIELD name="de" datatype="double"/><DATA><TABLEDATA>'
    awk '{ printf "<TR><TD>%.6f</TD><TD>%.6f</TD></TR>\n", $1 / 1000000, $2 / 1000000 }' "$1"
    echo '</TABLEDATA></DATA></TABLE></RESOURCE></VOTABLE>'
} > "$places"
curl -s -f -m 120 -o "$answer" https://dc.zah.uni-heidelberg.de/tap/sync --form-string REQUEST=doQuery --form-string LANG=ADQL \
    --form-string FORMAT=csv --form-string MAXREC=60000 --form-string UPLOAD=c,param:c -F "c=@$places" \
    --form-string "QUERY=SELECT g.ra, g.dec, g.phot_g_mean_mag FROM tap_upload.c AS c JOIN gaia.dr3lite AS g ON 1=CONTAINS(POINT('ICRS',g.ra,g.dec),CIRCLE('ICRS',c.ra,c.de,0.0625))"
# As many lines as were allowed means that the list was cut.
[ "$(wc -l < "$answer")" -lt 60000 ] || { echo "too many stars, ask for fewer places" >&2; exit 1; }
tr -d '\r' < "$answer" | awk -F, 'NR > 1 && $3 != "" { printf "%.0f %.0f %d\n", $1 * 1000000, $2 * 1000000, $3 * 10; n++ } END { if (!n) exit 1 }'
echo '#'
