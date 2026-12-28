#include "regole.h"
#include <algorithm>
#include <set>
#include <string>
#include <climits>
#define SORT_INF LLONG_MAX
struct Pool{int id,da,n,deep;};
#include "dati.inc"
template<class T,size_t N> static const T* trova(const T(&a)[N],uint32_t id){auto i=std::lower_bound(a,a+N,id,[](const T&x,uint32_t v){return (uint32_t)x.id<v;});return i!=a+N&&(uint32_t)i->id==id?i:nullptr;}
const Eff* eff(uint32_t id){return trova(EFF,id);} const Rel* rel(uint32_t id){return trova(REL,id);}
int nCategorie(){return N_CAT;} const char* nomeCategoria(int k){return CAT_NOME[k];}
static const Pool* pool(int p){return p<0?nullptr:trova(POOL,(uint32_t)p);}
static unsigned segni(int p,uint32_t e){auto q=pool(p);if(!q)return 0;auto a=PV+q->da,b=a+q->n;auto i=std::lower_bound(a,b,e*4u);return i!=b&&*i/4==e?*i&3:0;}
static bool puo(int p,uint32_t e){return segni(p,e)&1;} static bool puoStretto(int p,uint32_t e){return segni(p,e)&2;}
bool vuoleMalus(uint32_t e){auto x=vuoto(e)?nullptr:eff(e);return x&&x->malus;}
static long long so(uint32_t e){auto x=vuoto(e)?nullptr:eff(e);return x?x->sort:SORT_INF;}
static const int SEQ[6][3]={{0,1,2},{0,2,1},{1,0,2},{1,2,0},{2,0,1},{2,1,0}};
static bool prima(uint32_t a,uint32_t b){auto x=so(a),y=so(b);return x!=y?x<y:a<b;}
int controlla(uint32_t rid,const Buff& f){
  if(rid>=20000&&rid<=30035)return 1; if(rid<100||rid>2013322)return 2; auto r=rel(rid); if(!r)return -1;
  int primo=0; bool ok=false;
  for(int s=0;s<6&&!ok;s++){int t[6];
    for(int i=0;i<3;i++){uint32_t e=f[SEQ[s][i]],c=f[SEQ[s][i]+3];int p=r->pool[i],q=r->pool[i+3];
      t[i]=p==-1?(vuoto(e)?0:3):vuoto(e)?4:puo(p,e)?0:5;
      t[i+3]=q==-1?(vuoto(c)?0:7):vuoto(c)?(vuoleMalus(e)?8:12):puo(q,c)?0:9;}
    ok=true;for(int x:t)if(x){ok=false;if(!s&&!primo)primo=x;}}
  if(!ok)return primo?primo:-1;
  int nm=0,nc=0;for(int i=0;i<3;i++){nm+=vuoleMalus(f[i]);nc+=!vuoto(f[i+3]);} if(nm>nc&&!r->unica)return 11;
  int g[6],n=0;for(int i=0;i<6;i++){if(vuoto(f[i]))continue;auto x=eff(f[i]);int c=x?x->gruppo:-1;if(c!=-1)for(int k=0;k<n;k++)if(g[k]==c)return i<3?6:10;g[n++]=c;}
  for(int i=0;i<2;i++)if(prima(f[i+1],f[i]))return 13; return 0;}
bool sospetta(uint32_t rid,const Buff& f){auto r=rel(rid);if(!r)return false;bool d=false;for(int i=0;i<3;i++){auto p=pool(r->pool[i]);d|=p&&p->deep;}if(!d)return false;
  for(auto&s:SEQ){bool ok=true;for(int i=0;i<3;i++){uint32_t e=f[s[i]];auto p=pool(r->pool[i]);if(vuoto(e)||!p||!p->deep)continue;if(!puoStretto(p->id,e)){ok=false;break;}}if(ok)return false;}return true;}
Buff ordina(const Buff& b){int k[3]={0,1,2};std::stable_sort(k,k+3,[&](int x,int y){return prima(b[x],b[y]);});return {b[k[0]],b[k[1]],b[k[2]],b[k[0]+3],b[k[1]+3],b[k[2]+3]};}
bool vaBene(uint32_t rid,const Buff& b){auto o=ordina(b);return controlla(rid,o)==0&&!sospetta(rid,o);}
int quanti(const Buff& b){return !vuoto(b[0])+!vuoto(b[1])+!vuoto(b[2]);}
int posti(uint32_t rid){auto r=rel(rid);return r?(r->pool[0]!=-1)+(r->pool[1]!=-1)+(r->pool[2]!=-1):0;}
bool modificabile(uint32_t rid,const Buff& b,const char** p){auto r=rel(rid);const char* m=nullptr;
  if(!r)m="Reliquia sconosciuta.";else if(r->unica)m="Le reliquie uniche non si possono modificare.";
  else if(!quanti(b))m="Questa reliquia non ha buff.";
  else for(auto e:b)if(!vuoto(e)&&!eff(e))m="Contiene un effetto che non conosco.";
  if(p)*p=m;return !m;}
const char* motivo(int c){switch(c){case 0:return"";case 1:case 2:case -1:return"reliquia non valida";case 3:case 4:return"numero di buff sbagliato";case 5:return"un buff non è ammesso su questa reliquia";case 6:return"due buff sono in conflitto";case 7:case 12:return"c'è un malus di troppo";case 8:case 11:return"manca un malus";case 9:return"un malus non è ammesso";case 10:return"due malus sono in conflitto";case 13:return"buff non in ordine";}return"combinazione impossibile nel gioco";}
// Tipi con gli stessi gruppi di effetti sono equivalenti: tengo solo il piu' basso.
static int disegno(const Rel* r){return r->ico>=19100?(r->ico-(r->ico>=19300?19300:19100))/12:0;} // stesso nome, tre disegni: crescendo si tiene il suo
// n = quanti buff: 1 delicata, 2 raffinata, 3 magnifica
static const std::vector<uint32_t>& tipi(uint32_t rid,int n){static std::vector<uint32_t> t[24],nulla;static bool fatto=false;if(!fatto){fatto=true;std::set<std::string> v;for(auto&r:REL){bool cr=(r.id>=100&&r.id<=299)||(r.id>=1000000&&r.id<=1009999)||(r.id>=2000000&&r.id<=2019999);int q=posti(r.id);if(!cr||r.unica||r.colore<0||r.colore>3||!q)continue;int k=r.colore+(r.id>=2000000?4:0)+8*(q-1);std::string f=std::to_string(k)+":"+std::to_string(disegno(&r));for(int p:r.pool)f+=","+std::to_string(p);if(v.insert(f).second)t[k].push_back(r.id);}}
  auto r=rel(rid);return r&&!r->unica&&r->colore>=0&&r->colore<=3&&n>=1&&n<=3?t[r->colore+(rid>=2000000?4:0)+8*(n-1)]:nulla;}
// Piu' severo di checker.js: li' un buff profondo messo contro un posto inesistente (-1) sfugge al controllo, quindi sulle piccole passano buff che il gioco non da' mai.
static bool davvero(uint32_t rid,const Buff& b){auto r=rel(rid);if(!vaBene(rid,b))return false;for(auto&s:SEQ){bool ok=true;for(int i=0;i<3&&ok;i++){uint32_t e=b[s[i]],c=b[s[i]+3];int p=r->pool[i],q=r->pool[i+3];if(vuoto(e)!=(p==-1)||vuoto(c)!=(q==-1)){ok=false;break;}if(vuoto(e))continue;auto z=pool(p);ok=z&&(segni(p,e)&(z->deep?2:1))&&(vuoto(c)||puo(q,c));}if(ok)return true;}return false;}
static uint32_t tipoPer(uint32_t rid,const Buff& b){if(!quanti(b))return 0;if(davvero(rid,b))return rid;int m=disegno(rel(rid));for(int g=0;g<2;g++)for(auto t:tipi(rid,quanti(b)))if((disegno(rel(t))==m)==!g&&davvero(t,b))return t;return 0;}
Esito sistema(uint32_t rid,const Buff& in){Buff b=in;for(int i=0;i<3;i++){if(vuoto(b[i]))b[i]=b[i+3]=VUOTO;if(vuoto(b[i+3]))b[i+3]=VUOTO;}if(auto t=tipoPer(rid,b))return{t,ordina(b)};Buff c=b;for(int i=0;i<3;i++)if(!vuoleMalus(c[i]))c[i+3]=VUOTO;if(c!=b)if(auto t=tipoPer(rid,c))return{t,ordina(c)};return{};}
static void gruppi(uint32_t rid,int n,int da,std::set<uint32_t>& s){for(auto t:tipi(rid,n))for(int i=da;i<da+3;i++)if(auto p=pool(rel(t)->pool[i]))for(int k=0;k<p->n;k++)if((PV[p->da+k]&3)==3||(!p->deep&&(PV[p->da+k]&1)))s.insert(PV[p->da+k]/4);}
static void perSort(std::vector<uint32_t>& o){std::sort(o.begin(),o.end(),[](uint32_t a,uint32_t b){return prima(a,b);});}
std::vector<uint32_t> malusPossibili(uint32_t rid,const Buff& b,int posto,uint32_t nuovo){std::vector<uint32_t> o;Buff x=b;x[posto]=nuovo;x[posto+3]=VUOTO;if(!vuoleMalus(nuovo))return o;std::set<uint32_t> s;gruppi(rid,quanti(x),3,s);
  for(auto c:s){x[posto+3]=c;if(sistema(rid,x))o.push_back(c);}
  if(o.empty())for(auto c:s){bool ok=true;for(int i=0;i<3;i++)if(i!=posto&&!vuoto(b[i+3])&&eff(c)&&eff(b[i+3])&&eff(c)->gruppo!=-1&&eff(c)->gruppo==eff(b[i+3])->gruppo)ok=false;if(ok)o.push_back(c);}
  perSort(o);return o;}
std::vector<uint32_t> buffPossibili(uint32_t rid,const Buff& b,int posto,bool* legali){std::vector<uint32_t> o,ris;std::set<uint32_t> s,c;Buff q=b;q[posto]=1;int n=quanti(q);gruppi(rid,n,0,s);gruppi(rid,n,3,c);std::set<std::string> nomi;
  for(auto e:s){auto x=eff(e);if(!x||e==b[posto])continue;Buff y=b;y[posto]=e;y[posto+3]=VUOTO;bool ok=false;
    if(!x->malus)ok=(bool)sistema(rid,y);else for(auto m:c){y[posto+3]=m;if(sistema(rid,y)){ok=true;break;}}
    if(ok){if(nomi.insert(x->nome).second)o.push_back(e);}
    else{bool cf=false;for(int i=0;i<3;i++)if(i!=posto)cf|=e==b[i]||(eff(b[i])&&x->gruppo!=-1&&x->gruppo==eff(b[i])->gruppo);if(!cf)ris.push_back(e);}}
  if(legali)*legali=!o.empty();
  if(o.empty())for(auto e:ris)if(nomi.insert(eff(e)->nome).second)o.push_back(e); // la reliquia di partenza e' gia' fuori regola: si sistema un buff alla volta
  perSort(o);return o;}
