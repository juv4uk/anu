#!/bin/sh
# Watches the living sky of a THEMIS all-sky camera, straight from the network, nothing is stored.
# Usage: live.sh PROGRAMS SITE MINUTES [WORK]     for example: live.sh . gako_themis20 30
#   PROGRAMS  where themis.exe and next.exe are; SITE as in the archive; WORK: 0 errors, 1 surprise, 2 flashes (default)
# STEP in the environment: how much light makes one step of a byte, see themis.anu, which finds it itself without this.
# Prints what next.anu prints. The newest MINUTES that are in the archive are watched, one after another.
# The data are open to everybody but may not be given on; name the source when you use them:
# University of Calgary, THEMIS ASI, https://data.phys.ucalgary.ca. Ask no more than you need.
set -eu
programs=$1; site=$2; minutes=$3; work=${4:-2}
list=$(mktemp); trap 'rm -f "$list"' EXIT
base=https://data.phys.ucalgary.ca/sort_by_project/THEMIS/asi/stream0
day=$(date -u +%Y/%m/%d)
hours=$(curl -s -f -m 30 "$base/$day/$site/" | grep -oE 'ut[0-9][0-9]/' | sort -u | tail -$((minutes / 60 + 2)))
for h in $hours; do
    curl -s -f -m 30 "$base/$day/$site/$h" | grep -oE '[0-9]{8}_[0-9]{4}_[a-z0-9_-]+\.pgm\.gz' | sort -u | sed "s,^,$base/$day/$site/$h,"
done | tail -"$minutes" > "$list"
[ -s "$list" ] || { echo "live.sh: no pictures of $site today" >&2; exit 1; }
echo "from $(head -1 "$list" | grep -oE "[0-9]{8}_[0-9]{4}") to $(tail -1 "$list" | grep -oE "[0-9]{8}_[0-9]{4}"), world time" >&2
while read -r url; do curl -s -f -m 60 --retry 2 "$url" | gunzip; done < "$list" |
    "$programs/themis.exe" ${STEP:-} | "$programs/next.exe" "$work"
