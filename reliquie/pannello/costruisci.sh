#!/bin/bash
# bash costruisci.sh  (serve la cartella strumenti)
cd "$(dirname "$0")"; S=${STRUMENTI:-../strumenti}; I=$S/imgui-1.93.1; M=$S/minhook-1.3.4; export PATH="$(cd "$S" && pwd)/w64devkit/bin:$PATH"; mkdir -p ogg
F="-std=c++20 -O2 -DUNICODE_OFF -I$I -I$M/include"; p=()
for f in $I/imgui.cpp $I/imgui_draw.cpp $I/imgui_tables.cpp $I/imgui_widgets.cpp $I/backends/imgui_impl_dx12.cpp; do o=ogg/$(basename $f .cpp).o; [ -f $o ] || g++ $F -c $f -o $o & done
for f in $M/src/*.c $M/src/hde/hde64.c; do o=ogg/$(basename $f .c).o; [ -f $o ] || gcc -O2 -I$M/include -c $f -o $o & done
gcc -c img.S -o ogg/img.o &
for f in regole memoria ui pannello; do g++ $F -Wall -Wno-misleading-indentation -Wno-cast-function-type -Wno-unknown-pragmas -c $f.cpp -o ogg/$f.o & done; wait
g++ -shared -static -s -o ${1:-nuovo.dll} ogg/{img,regole,memoria,ui,pannello,imgui,imgui_draw,imgui_tables,imgui_widgets,imgui_impl_dx12,buffer,hook,trampoline,hde64}.o -ld3d12 -ldxgi -ld3dcompiler -ldxguid -ldinput8 -lgdi32 -luser32 && ls -la ${1:-nuovo.dll}
