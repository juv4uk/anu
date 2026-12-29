#!/bin/sh
# Turns the places named by learn-gpu into the line that check.sh asks the catalogues about.
# Usage: learn-gpu 1 16 900 8 0 40 100 < IMAGES | places.sh LIST | check.sh known.exe
#   LIST  one line for each image of the exam: right ascension and declination of its middle,
#         in millionths of a degree, in the order of the images
# An image is 192 x 192 points of the SDSS survey, 0.000444 degree each, north up, east left.
# Output: name ra dec brightness seen day. A single point has no magnitude and these images carry
# no day, so brightness and day are 0; seen is 1.
set -eu
list=$1
awk -v list="$list" '
BEGIN {
    n = 0
    while ((getline line < list) > 0) { split(line, part, " "); ra[n] = part[1]; dec[n] = part[2]; n++ }
}
$1 == "at" {
    if (!($2 in ra)) { print "no position for image " $2 > "/dev/stderr"; exit 1 }
    d = dec[$2] + (96 - $4) * 444.44
    a = ra[$2] - ($3 - 95) * 444.44 / cos(d / 1000000 * 3.14159265358979 / 180)
    if (a < 0) a += 360000000
    if (a >= 360000000) a -= 360000000
    printf "sdss%d %.0f %.0f 0 1 0\n", $2, a, d
}'
