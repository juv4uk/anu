#!/bin/sh
# Asks the Fink broker (https://fink-portal.org) for last night's ZTF alerts and lets watch.anu
# name those worth a look. Only new names are printed; the names already told are kept in a file.
# Usage: watch.sh PROGRAM [FAINTEST MOST SEEN]
#   PROGRAM   watch.anu built: anu build watch.anu watch.exe
#   FAINTEST  tenths of a magnitude, 190 without it; MOST detections, 10 without it
#   SEEN      the file of names already told, seen.txt without it
# Nothing about the asker is sent. It is a shared service: ask a few times a day at most. Its
# database is filled about once a day, after the night.
set -eu
program=$1; faintest=${2:-190}; most=${3:-10}; seen=${4:-seen.txt}
answer=$(mktemp); found=$(mktemp); trap 'rm -f "$answer" "$found"' EXIT
curl -s -f -m 60 -o "$answer" "https://api.ztf.fink-portal.org/api/v1/latests?class=SN%20candidate&n=200&columns=i:objectId,i:ra,i:dec,i:magpsf,i:ndethist,i:jd&output-format=csv"
"$program" "$faintest" "$most" < "$answer" > "$found"
touch "$seen"
# An object has one line for each detection: tell each name once.
while read -r name rest; do
    if ! grep -q -x -F "$name" "$seen"; then
        echo "$name" >> "$seen"
        echo "$name $rest"
    fi
done < "$found"
