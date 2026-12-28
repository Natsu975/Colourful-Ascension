#include "memoria.h"
#include <algorithm>
#include <atomic>
#include <mutex>
#include <thread>
#include <cstring>
#include <cstdio>
using u8=uint8_t;using u32=uint32_t;using u64=uint64_t;
constexpr u64 PASSO=0x1e8,PEZZO=8u<<20,CODA=0x200;
struct Zona{u64 a,n;};
// Appunti della ricerca in una zona nota, esclusa dalla ricerca: dentro il gioco altrimenti troverebbe le proprie copie.
constexpr int MAXT=6;static u8* banco(){static u8*b=(u8*)VirtualAlloc(0,MAXT*(PEZZO+CODA),MEM_COMMIT|MEM_RESERVE,PAGE_READWRITE);return b;}
static std::mutex una; // una ricerca alla volta
static std::vector<Zona> zone(HANDLE h){std::vector<Zona> z;MEMORY_BASIC_INFORMATION m;bool io=GetProcessId(h)==GetCurrentProcessId();u64 mio=(u64)banco();u64 a=0x10000;
  while(VirtualQueryEx(h,(void*)a,&m,sizeof m)){u64 b=(u64)m.BaseAddress;if(!(io&&(u64)m.AllocationBase==mio)&&m.State==MEM_COMMIT&&m.Type==MEM_PRIVATE&&(m.Protect&0xff)==PAGE_READWRITE&&!(m.Protect&(PAGE_GUARD|PAGE_NOCACHE|PAGE_WRITECOMBINE)))z.push_back({b,m.RegionSize});a=b+m.RegionSize;}return z;}
template<class F> static void scorri(HANDLE h,const std::vector<Zona>& z,F f){ // f(indirizzo,dati,utili,letti)
  std::vector<Zona> p;for(auto&x:z)for(u64 o=0;o<x.n;o+=PEZZO)p.push_back({x.a+o,std::min(PEZZO+CODA,x.n-o)});
  std::atomic<size_t> k{0};int nt=std::clamp<int>(std::thread::hardware_concurrency()/3,2,MAXT);std::vector<std::thread> t;
  for(int i=0;i<nt;i++)t.emplace_back([&,i]{u8*d=banco()+i*(PEZZO+CODA);for(size_t j;(j=k++)<p.size();){SIZE_T l=0;ReadProcessMemory(h,(void*)p[j].a,d,p[j].n,&l);if(l>=64)f(p[j].a,d,std::min<u64>(l,PEZZO),(u64)l);}});
  for(auto&x:t)x.join();}
static u32 g32(const u8*p){u32 v;memcpy(&v,p,4);return v;} static u64 g64(const u8*p){u64 v;memcpy(&v,p,8);return v;}
static bool codiceBuono(u32 c){return c>=0xC0800000&&c<0xC0810000;}
bool leggiOriginale(HANDLE h,u64 m,u64 a,u32& c,u32& id,Buff& b){u8 d[80];SIZE_T l;if(!ReadProcessMemory(h,(void*)a,d,80,&l)||l!=80||g64(d)!=m+T_ORIG)return false;
  c=g32(d+8);u32 i=g32(d+12);if(!codiceBuono(c)||!(i>>31)||g32(d+16)!=i)return false;id=i&0x7fffffff;for(int k=0;k<3;k++){b[k]=g32(d+24+4*k);b[k+3]=g32(d+64+4*k);}return true;}
template<class T>static bool prendi(HANDLE h,u64 a,T&v){SIZE_T l;return a>0x10000&&ReadProcessMemory(h,(void*)a,&v,sizeof v,&l)&&l==sizeof v;}
// Dal cursore all'elenco mostrato: cur+0x694 -> +0x1f0 -> +0x18 = inizio, fine (come un vector). Deve contenere esattamente n reliquie.
static bool elenco(HANDLE h,u64 cur,u32 n,u64& inizio){u64 p,q,v[2];if(!prendi(h,cur+0x694,p)||!prendi(h,p+0x1f0,q)||!prendi(h,q+0x18,v)||v[1]<=v[0]||v[1]-v[0]!=n*PASSO)return false;inizio=v[0];return true;}
static bool voce(HANDLE h,u64 a,u32& c,u32& id){u8 d[0xe8];if(!prendi(h,a,d))return false;c=g32(d+0x58);u32 i=g32(d+0x54);id=i&0x7fffffff;return codiceBuono(c)&&(i>>31);}
struct Cur{u64 a;u32 c,n;};static std::vector<Zona> zMenu;
Trovata cerca(HANDLE h,u64 m){std::lock_guard solo(una);auto t0=GetTickCount64();Trovata r;auto tutte=zone(h);std::vector<Zona> pic;for(auto&z:tutte)if(z.n<=(900ull<<20))pic.push_back(z);std::mutex mx;
  auto fine=[&](const char*p){r.perche=p;r.ms=double(GetTickCount64()-t0);return r;};
  struct Sc{u32 c,id;Cur k;u64 z;};std::vector<Sc> sc;std::vector<Cur> cu;
  auto guarda=[&](const std::vector<Zona>& z){cu.clear();sc.clear();scorri(h,z,[&](u64 a,const u8*d,u64 n,u64 l){for(u64 i=(8-(a&7))&7;i<n&&i+0x18<=l;i+=8)if(g32(d+i)==8&&g32(d+i+4)==5&&g64(d+i+0x10)==m+T_GRIGLIA){Cur c{a+i-4,0,0};u32 w[2];if(!prendi(h,c.a-4,w))continue;c.n=w[0];c.c=w[1];if(c.n&&c.n<5000&&c.c<c.n){std::lock_guard g(mx);cu.push_back(c);}}});
    for(auto&c:cu){u64 s;u32 k,id;if(elenco(h,c.a,c.n,s)&&voce(h,s+c.c*PASSO,k,id)){bool gia=false;for(auto&x:sc)gia|=x.c==k;if(!gia)sc.push_back({k,id,c,s});}}};
  if(!zMenu.empty())guarda(zMenu);
  if(sc.empty())guarda(pic);
  if(cu.empty())return fine("menu delle reliquie non aperto");
  if(sc.size()!=1)return fine(sc.empty()?"elenco delle reliquie non trovato":"piu' elenchi aperti, non so quale sia quello giusto");
  r.menu=true;r.codice=sc[0].c;r.id=sc[0].id;r.posto=sc[0].k.c;r.totale=sc[0].k.n;zMenu.clear();for(auto&z:pic)if(sc[0].k.a>=z.a&&sc[0].k.a<z.a+z.n)zMenu.push_back(z);
  std::vector<u32> ids;std::vector<std::pair<u64,Buff>> of; // sempre tutta la memoria: gli originali potrebbero essere piu' di uno
  scorri(h,tutte,[&](u64 a,const u8*d,u64 n,u64 l){for(u64 i=0;i+80<=l&&i<n;i+=8)if(g64(d+i)==m+T_ORIG&&g32(d+i+8)==r.codice){u32 c,id;Buff b;if(leggiOriginale(h,m,a+i,c,id,b)&&c==r.codice){std::lock_guard g(mx);of.push_back({a+i,b});ids.push_back(id);}}});
  if(of.empty())return fine("originale della reliquia non trovato");for(auto&x:of){if(x.second!=of[0].second)return fine("originali diversi fra loro");r.originali.push_back(x.first);}
  for(auto i:ids)if(i!=ids[0])return fine("originali diversi fra loro");r.id=ids[0]; // l'ID vero e' quello dell'originale: la copia del menu puo' essere vecchia
  r.b=of[0].second;r.ok=true;r.ms=double(GetTickCount64()-t0);return r;}
bool scrivi(HANDLE h,u64 m,const Trovata& t,u32 nid,const Buff& nv,std::string& p){
  if(!t.ok||t.originali.empty()){p="reliquia non trovata";return false;}auto v=rel(t.id),n=rel(nid);
  if(!modificabile(t.id,t.b,nullptr)||!n||n->unica||n->colore!=v->colore||(nid>=2000000)!=(t.id>=2000000)||ordina(nv)!=nv||!vaBene(nid,nv)){p="combinazione non legale";return false;}
  auto tutti=[&](u32 id,const Buff& at){for(auto a:t.originali){u32 c,i;Buff b;if(!leggiOriginale(h,m,a,c,i,b)||c!=t.codice||i!=id||b!=at)return false;}return true;};
  if(!tutti(t.id,t.b)){p="la reliquia è cambiata nel frattempo";return false;}
  auto metti=[&](u64 a,u32 id,const Buff& b){SIZE_T l;u32 d[2]={id|0x80000000,id|0x80000000};return WriteProcessMemory(h,(void*)(a+12),d,8,&l)&&WriteProcessMemory(h,(void*)(a+24),&b[0],12,&l)&&WriteProcessMemory(h,(void*)(a+64),&b[3],12,&l);};
  bool ok=true;for(auto a:t.originali)ok=metti(a,nid,nv)&&ok;if(ok&&tutti(nid,nv))return true;
  for(auto a:t.originali)metti(a,t.id,t.b);p="scrittura non riuscita, rimessa com'era";return false;}
void dove(HANDLE h,u32 cod,u32 id,void(*riga)(const char*)){std::lock_guard solo(una);std::mutex mx;int n=0;scorri(h,zone(h),[&](u64 a,const u8*d,u64 u,u64 l){for(u64 i=16;i<u&&i+32<=l;i+=4)if(g32(d+i)==cod){for(int k=-8;k<=8;k+=4)if(k&&(g32(d+i+k)&0x0fffffff)==id){std::lock_guard g(mx);if(n++<24){char s[200];snprintf(s,200,"dove %llx [%+d]: %x %x %x %x (%x) %x %x %x %x %x %x",a+i,k,g32(d+i-16),g32(d+i-12),g32(d+i-8),g32(d+i-4),g32(d+i),g32(d+i+4),g32(d+i+8),g32(d+i+12),g32(d+i+16),g32(d+i+20),g32(d+i+24));riga(s);}break;}}});}
