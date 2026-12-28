#pragma once
#include <cstdint>
#include <string>
#include "memoria.h"
enum Tasto{SU=1,GIU=2,SIN=4,DES=8,LB=16,RB=32,LT=64,RT=128,A=256,B=512,X=1024,Y=2048,R3=4096,ALTRO=8192};
void uiTasti(uint32_t premuti);        // stato di tutti i tasti in questo momento (chiamata a ogni lettura del controller)
bool uiBlocca();                       // vero: il gioco non deve ricevere i tasti
bool uiVisibile();                     // vero: c'e' qualcosa da disegnare
void uiDisegna(float larg,float alt);  // dentro un frame di ImGui
void uiFont(float alt);
void uiAvvia(uint64_t modulo);
int uiSchermata();                     // per le prove: 0 chiuso, 1 i tre buff, 2 elenco buff, 3 elenco malus
void nota(const char* f,...);          // registro.txt accanto alla dll
