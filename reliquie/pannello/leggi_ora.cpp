// sola lettura sul gioco aperto
#include "memoria.h"
#include <psapi.h>
#include <cstdio>
#include <cstdlib>
int main(int,char**v){HANDLE h=OpenProcess(PROCESS_VM_READ|PROCESS_QUERY_INFORMATION,0,atoi(v[1]));if(!h){puts("non aperto");return 1;}HMODULE m;DWORD n;EnumProcessModules(h,&m,sizeof m,&n);
 for(int g=0;g<2;g++){auto t=cerca(h,(uint64_t)m);printf("ok %d posto %d/%d codice %x id %u originali %zu %s %.0f ms\n",t.ok,t.posto,t.totale,t.codice,t.id,t.originali.size(),t.perche.c_str(),t.ms);if(!t.ok)continue;printf("  %s\n",rel(t.id)?rel(t.id)->nome:"?");for(auto e:t.b)printf("  %s\n",vuoto(e)?"-":eff(e)?eff(e)->nome:"?");
  const char*p="";printf("  modificabile %d, legale %d; scelte:",modificabile(t.id,t.b,&p),vaBene(t.id,t.b));for(int i=0;i<3;i++)printf(" %zu",buffPossibili(t.id,t.b,i).size());puts("");}}
