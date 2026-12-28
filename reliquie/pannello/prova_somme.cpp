#include "regole.h"
#include <cstdio>
int main(){unsigned e;while(scanf("%u",&e)==1){auto x=eff(e);if(x)printf("%u %d %c %lld\n",e,x->nuovo,x->somma,x->chiave);}}
