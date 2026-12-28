#pragma once
#include <windows.h>
#include <string>
#include <vector>
#include "regole.h"
// Trova la reliquia selezionata. Legge sempre con ReadProcessMemory: una zona sparita da' errore, non un blocco.
struct Trovata{bool menu=false,ok=false;std::string perche;uint32_t codice=0,id=0;Buff b{};std::vector<uint64_t> originali;int posto=0,totale=0;double ms=0;};
Trovata cerca(HANDLE h,uint64_t modulo);
bool leggiOriginale(HANDLE h,uint64_t modulo,uint64_t a,uint32_t& cod,uint32_t& id,Buff& b);
bool scrivi(HANDLE h,uint64_t modulo,const Trovata& t,uint32_t nuovoId,const Buff& nuovi,std::string& perche); // solo se gli originali sono ancora come in t
void dove(HANDLE h,uint32_t codice,uint32_t id,void(*riga)(const char*)); // solo lettura: altri punti che tengono codice e ID vicini
constexpr uint64_t T_GRIGLIA=0x2be4990,T_ORIG=0x2c321d0; // gioco 1.3.3.0
