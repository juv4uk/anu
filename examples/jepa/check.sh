#!/bin/sh
# Takes the places named by watch.sh and asks the catalogues what is known there.
# Usage: watch.sh ... | check.sh KNOWN [MOST]
#   KNOWN  known.anu built: anu build known.anu known.exe
#   MOST   how many places to ask about, 10 without it: these are shared services
# A star counts only within 3 seconds of arc, the survey is that exact; named objects are looked
# for within 45, so that the galaxy around a supernova is named too.
# "NOBODY KNOWS IT" speaks of these four catalogues only: the survey itself has already told of the
# place, and others may have named it, for example in the list of supernovae (TNS), not asked here.
set -eu
known=$1; most=${2:-10}; here=$(dirname "$0")
answer=$(mktemp); trap 'rm -f "$answer"' EXIT
while [ "$most" -gt 0 ] && read -r name ra dec light seen; do
    most=$((most - 1))
    # The day of the newest detection, for the minor planets.
    day=$(curl -s -m 40 "https://api.ztf.fink-portal.org/api/v1/objects?objectId=$name&columns=i:jd&output-format=csv" |
        tr -d '\r' | grep -E '^[0-9]{7}\.[0-9]+$' | sort -n | tail -n 1) || day=
    echo "== $name $ra $dec, brightness $light hundredths, seen $seen times"
    if [ -z "$day" ]; then echo "DO NOT KNOW: the day was not told"; continue; fi
    sh "$here/ask.sh" "$ra" "$dec" "$day" 3 < /dev/null > "$answer"
    "$known" 210 < "$answer"
done
