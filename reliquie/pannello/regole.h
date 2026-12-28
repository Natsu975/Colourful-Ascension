#pragma once
#include <cstdint>
#include <vector>
#include <array>
constexpr uint32_t VUOTO=0xFFFFFFFFu;
struct Eff{uint32_t id;int gruppo;long long sort;int malus;uint32_t cat;int ico;int nuovo;char somma;long long chiave;const char* nome;}; // nuovo = aggiunto da Daybreak; somma: y si', n no, f conta il primo del gruppo, c regola sua, u non si sa; stessa chiave = stesso effetto
struct Rel{uint32_t id;int colore;int unica;int pool[6];int ico;const char* nome;};
using Buff=std::array<uint32_t,6>;                       // 3 buff + 3 malus, ognuno legato al buff nello stesso posto
const Eff* eff(uint32_t id); const Rel* rel(uint32_t id);
inline bool vuoto(uint32_t e){return e==0||e==VUOTO;}
int  controlla(uint32_t rid,const Buff& b);              // 0 = valida (stessi codici di checker.js)
bool sospetta(uint32_t rid,const Buff& b);               // combinazione che il gioco non puo' estrarre
Buff ordina(const Buff& b);
bool vaBene(uint32_t rid,const Buff& b);                 // ordinata, valida e non sospetta
int quanti(const Buff& b);int posti(uint32_t rid);           // buff presenti; buff previsti dal tipo
bool modificabile(uint32_t rid,const Buff& b,const char** perche);
// Il tipo (ID) si adatta: stesso colore, normale o profonda come prima, grande quanto i buff che ci sono (1, 2 o 3). Prima l'ID attuale, poi il piu' basso (come typeFor di Reliquiario).
struct Esito{uint32_t id=0;Buff b{};explicit operator bool()const{return id!=0;}}; // id giusto e buff in ordine; id 0 = impossibile
Esito sistema(uint32_t rid,const Buff& b);               // toglie i malus che non servono solo se altrimenti non c'e' un ID adatto
bool vuoleMalus(uint32_t e);
std::vector<uint32_t> buffPossibili(uint32_t rid,const Buff& b,int posto,bool* tuttiLegali=nullptr);
std::vector<uint32_t> malusPossibili(uint32_t rid,const Buff& b,int posto,uint32_t nuovo); // vuoto = non serve
const char* motivo(int codice);
int nCategorie(); const char* nomeCategoria(int k);
