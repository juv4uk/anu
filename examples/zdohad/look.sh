#!/bin/sh
# Looks at a film of the sky in grey or in colour: one switch.
# Usage: sh look.sh PROGRAMS FILM grey|colour COLOURS [arguments of next.exe after its first 2]
#   PROGRAMS  the folder with colours.exe and next.exe
#   FILM      COLOURS pictures of 192 x 192 bytes for every moment (see colours.anu); 1 is a grey film
# grey    the colours are mixed into one picture and looked at once
# colour  every colour is looked at on its own, four at a time, and what they saw is joined; at the end of a
#         line stand the colour that saw the flash best and in how many colours it was seen (see sight.anu)
# LEAST=2 sh look.sh ... leaves out what only one colour saw.
set -eu
programs=$1; film=$2; how=$3; colours=$4; shift 4
case $colours in ''|*[!0-9]*|0) echo "COLOURS must be a whole number" >&2; exit 2;; esac
case $how in
    grey) "$programs/colours.exe" g "$colours" < "$film" | "$programs/next.exe" 2 "$@" | tr -d "\r"; exit;;
    colour) ;;
    *) echo "say grey or colour" >&2; exit 2;;
esac
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
c=1
while [ $c -le "$colours" ]; do
    { "$programs/colours.exe" p "$colours" $c < "$film" | "$programs/next.exe" 2 "$@" > "$work/$c" && : > "$work/ok$c"; } &
    [ $((c % 4)) -ne 0 ] || wait
    c=$((c + 1))
done
wait
c=1
while [ $c -le "$colours" ]; do
    [ -e "$work/ok$c" ] || { echo "look.sh: colour $c was not looked at" >&2; exit 1; }
    tr -d "\r" < "$work/$c" | sed "/^sight /s/\$/ colour $c/"
    c=$((c + 1))
done | sort -s -k4,4n | "$programs/colours.exe" j "${LEAST:-1}" | tr -d "\r"
