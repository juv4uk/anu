#!/bin/sh
# Asks the world's catalogues about a place in the sky, for known.anu.
# Usage: ask.sh RA DEC DAY [CIRCLE]    RA and DEC in millionths of a degree, DAY as a Julian date
#   DAY 0 means that nobody knows when the picture was taken: the minor planets are then not asked about.
#   CIRCLE  how far from the place stars are looked for, seconds of arc; 45 without it, for old plates
# Only the place and the day are sent. Ask slowly and keep the answers: these are shared services.
# VizieR and SIMBAD are asked at mirrors named by their own centre, https://cds.unistra.fr/ (December 2026).
set -eu
degrees() { v=$1; s=; case $v in -*) s=-; v=${v#-};; esac; printf '%s%d.%06d' "$s" $((v / 1000000)) $((v % 1000000)); }
ra=$(degrees "$1"); dec=$(degrees "$2"); day=$3; circle=${4:-45}
case $dec in -*) sign=;; *) sign=%2B;; esac
answer=$(mktemp); trap 'rm -f "$answer"' EXIT
ask() {
    who=$1; shift
    code=$(curl -s -L -m 25 -o "$answer" -w "%{http_code}" "$@") || code=000
    # 204 is an answer too: nothing there.
    if [ "$code" = 204 ]; then code=200; : > "$answer"; fi
    printf "@%s %s\n" "$who" "$code"
    if [ "$code" = 200 ]; then cat "$answer"; echo; fi
}
vizier=https://vizier.cfa.harvard.edu/viz-bin/asu-tsv
ask vsx "$vizier?-source=B/vsx/vsx&-c=$ra$sign$dec&-c.rs=$circle&-out=Name,Type,max,min"
ask simbad --get https://simbad.idia.ac.za/simbad/sim-tap/sync --data-urlencode request=doQuery --data-urlencode lang=adql \
    --data-urlencode format=csv --data-urlencode "query=SELECT main_id,otype,nbref FROM basic WHERE 1=CONTAINS(POINT('ICRS',ra,dec),CIRCLE('ICRS',$ra,$dec,0.0125))"
ask gaia "$vizier?-source=I/355/gaiadr3&-c=$ra$sign$dec&-c.rs=$circle&-out=Source,Gmag"
if [ "$day" = 0 ]; then echo "@skybot 000"; exit 0; fi
ask skybot "https://ssp.imcce.fr/webservices/skybot/api/conesearch.php?-ep=$day&-ra=$ra&-dec=$dec&-rd=0.0125&-mime=text&-output=basic&-loc=500"
