#!/bin/sh
# Writes what five surveys of the whole sky saw, each in its own light, as lines for band.anu.
# Usage: sh bands.sh FOLDER     makes FOLDER/sky.lines and FOLDER/truth. Needs curl and the network; takes a minute or two.
#   radio     NVSS, 21 cm, from the north to declination -40, and SUMSS, 36 cm, south of it; 50 mJy and more
#   infrared  IRAS, 60 micrometres, or 12 where there is nothing at 60; a Jy and more
#   light     the stars of Hipparcos to magnitude 8, and the galaxies and clusters of NGC 2000.0
#   xray      the bright sources of ROSAT
#   gamma     Fermi, 14 years, 4FGL-DR4
# All from the HEASARC of NASA by its open TAP service; the lists are not part of this repository. truth: for every gamma source the
# place of what the people of Fermi hold it for, which band.anu is never shown.
set -eu
to=$1; mkdir -p "$to"
# The service gives 100000 lines at once and says nothing about the rest, so a full answer stops the work.
ask() { curl -sSf -m 170 -G "https://heasarc.gsfc.nasa.gov/xamin/vo/tap/sync" --data-urlencode "REQUEST=doQuery" --data-urlencode "LANG=ADQL" --data-urlencode "FORMAT=text" --data-urlencode "MAXREC=400000" --data-urlencode "QUERY=$1" > "$to/$2"; }
ask "SELECT ra,dec,dec_error,flux_20_cm FROM nvss WHERE flux_20_cm>=50 AND dec>-40 AND ra<180" radio1 &
ask "SELECT ra,dec,dec_error,flux_20_cm FROM nvss WHERE flux_20_cm>=50 AND dec>-40 AND ra>=180" radio3 &
ask "SELECT ra,dec,dec_error,int_flux_36_cm FROM sumss WHERE int_flux_36_cm>=50 AND dec<=-40" radio2 &
ask "SELECT ra,dec,error_semi_maj_axis,flux_60um,flux_12um FROM iraspsc WHERE (flux_60um>=1 OR flux_12um>=1) AND dec<0" infrared1 &
ask "SELECT ra,dec,error_semi_maj_axis,flux_60um,flux_12um FROM iraspsc WHERE (flux_60um>=1 OR flux_12um>=1) AND dec>=0" infrared2 &
ask "SELECT ra,dec,vmag FROM hipparcos WHERE vmag<8" light1 &
wait
ask "SELECT ra,dec,app_mag FROM ngc2000 WHERE app_mag<16" light2 &
ask "SELECT ra,dec,positional_error,count_rate FROM rassbsc" xray &
ask "SELECT ra,dec,semi_major_axis_95,energy_flux,assoc_ra,assoc_dec,source_type FROM fermilpsc" gamma &
wait
for f in radio1 radio2 radio3 infrared1 infrared2 light1 light2 xray gamma; do [ "$(wc -l < "$to/$f")" -lt 100000 ] || { echo "$f is cut off"; exit 1; }; done
# near: how sure the place is, in tenths of a second of arc, so that two of three are nearer; strong: how much light, in any unit of
# the survey, only to compare its own sources with each other.
line='function say(band, near, strong) { if ($1 + 0 == $1 && $2 + 0 == $2 && NF > 2) printf "sight source band %s ra %.0f dec %.0f near %.0f strong %.0f\n", band, $1 * 1e6, $2 * 1e6, near * 10, strong + 1 }'
{   awk -F'|' "$line"'{ say("radio", $3 > 1 ? $3 : 1, $4 * 1000) }' "$to/radio1" "$to/radio2" "$to/radio3"
    # The survey gives the long half of an ellipse that holds 95 of 100.
    awk -F'|' "$line"'{ say("infrared", $3 > 4 ? $3 / 2.4 : 2, ($4 + 0 > $5 + 0 ? $4 : $5) * 1000) }' "$to/infrared1" "$to/infrared2"
    awk -F'|' "$line"'{ say("light", 2, exp((16 - $3) * 0.921034) * 10) }' "$to/light1"
    awk -F'|' "$line"'{ say("light", 30, exp((16 - $3) * 0.921034) * 10) }' "$to/light2"
    awk -F'|' "$line"'{ say("xray", $3 > 6 ? $3 : 6, $4 * 100000) }' "$to/xray"
    awk -F'|' "$line"'{ say("gamma", $3 * 3600 / 1.62, $4 * 1e16) }' "$to/gamma"; } > "$to/sky.lines"
awk -F'|' '$1 + 0 == $1 && NF > 5 { t = $7; gsub(/ /, "", t); print n++, $1, $2, $3, ($5 + 0 || $6 + 0) ? $5 + 0 : "none", $6 + 0, t == "" ? "-" : t }' "$to/gamma" > "$to/truth"
awk '{ n[$4]++ } END { for (b in n) print b, n[b] }' "$to/sky.lines"
