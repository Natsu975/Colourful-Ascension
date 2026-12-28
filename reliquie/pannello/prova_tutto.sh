#!/bin/bash
# prova la dll in prove/ a tre misure, in parallelo
cd "$(dirname "$0")"; for r in "1920 1080" "3440 1440" "1280 720"; do set -- $r; mkdir -p prove/$1/foto; cp prove/*.dll prove/finestra.exe finte.txt prove/$1/; (cd prove/$1; timeout 100 ./finestra.exe $1 $2 > esito.txt 2>&1; echo "== $1: uscita $? ok $(grep -c '^ok' esito.txt) $(grep '^NO' esito.txt)") & done; wait
