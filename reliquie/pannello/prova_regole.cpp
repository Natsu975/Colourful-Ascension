// legge righe "rid b0..b5" e stampa controllo, sospetta e ordine: confrontate con checker.js
#include "regole.h"
#include <cstdio>
int main(){unsigned r;Buff b;while(scanf("%u %u %u %u %u %u %u",&r,&b[0],&b[1],&b[2],&b[3],&b[4],&b[5])==7){auto o=ordina(b);printf("%d %d %d %u %u %u %u %u %u\n",controlla(r,b),controlla(r,o),(int)sospetta(r,o),o[0],o[1],o[2],o[3],o[4],o[5]);}}
