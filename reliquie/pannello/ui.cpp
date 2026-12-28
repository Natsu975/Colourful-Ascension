#include "ui.h"
#include "imgui.h"
#include "imgui_internal.h"
#include <mutex>
#include <condition_variable>
#include <thread>
#include <algorithm>
#include <atomic>
#include <functional>
#include <cmath>
#include <cstring>
#include "img_nomi.inc"
extern "C" const unsigned char IMG_DATI[];
static std::mutex mx;static std::condition_variable cv;static std::function<void()> lavoro;static uint64_t modulo;
enum Sch{CHIUSO,TRE,BUFFS,MALUS};
static Sch sch=CHIUSO;static std::atomic<bool> aperto{false},scola{false};static bool cercando=false,scrivendo=false,chiediUscita=false;
static Trovata tr;                       // com'e' adesso nel gioco
static uint32_t bid=0;static Buff bz{};  // bozza: diventa vera solo con X
static uint32_t id0=0;static Buff b0{};  // com'era quando si e' aperto il pannello
static int riga=0,posto=0,scelta=0,cat=0;static uint32_t nuovo=0;static bool soloMalus=false,offerteLegali=true;
static std::vector<uint32_t> tutti,vista;static std::string msg,avviso;static ULONGLONG avvisoFino=0;static bool msgRosso=false;
static uint32_t ult=0;static ULONGLONG r3da=0,ripeti=0;static bool r3fatto=false;static ImFont* fnt=nullptr;static float H=1080;
static void di(const std::string& s,bool rosso=false){msg=s;msgRosso=rosso;}
static void manda(std::function<void()> f){lavoro=std::move(f);cv.notify_one();}
static void opera(){for(;;){std::function<void()> f;{std::unique_lock l(mx);cv.wait(l,[]{return !!lavoro;});f=std::move(lavoro);lavoro=nullptr;}f();}}
void uiAvvia(uint64_t m){modulo=m;std::thread(opera).detach();}
int uiSchermata(){std::lock_guard l(mx);return sch;}
bool uiBlocca(){return aperto||scola;} bool uiVisibile(){return aperto||GetTickCount64()<avvisoFino;}
struct Riga{int i;bool malus;};
static std::vector<Riga> righe(const Buff& b,bool conPosto=false){std::vector<Riga> r;int libero=-1;for(int i=0;i<3;i++){if(vuoto(b[i])){if(libero<0)libero=i;continue;}r.push_back({i,false});if(!vuoto(b[i+3]))r.push_back({i,true});}if(conPosto&&libero>=0)r.push_back({libero,false});return r;}
static std::vector<Riga> righeMie(){return righe(bz,modificabile(tr.id,tr.b,nullptr));} // con la riga "Aggiungi un buff" se c'e' posto
static bool cambiata(){return bid!=tr.id||bz!=tr.b;}
static bool legale(std::string* p=nullptr){int c=controlla(bid,bz);bool s=!c&&sospetta(bid,bz);if(p)*p=c?motivo(c):s?motivo(99):"";return !c&&!s;}
// si somma con altre copie? (dati di Reliquiario Daybreak, con i valori della mod)
static const char* somma(const Eff* e){switch(e->somma){case'y':return"Si somma";case'n':return"Non si somma: ne conta uno solo";case'f':return"Conta solo il primo di questo tipo";case'c':return"Regola particolare se ripetuto";}return"Non si sa se si somma";}
static bool scontro(const Eff* a,const Eff* b){return a->somma!='y'&&a->chiave==b->chiave;} // due buff della stessa reliquia che si annullano
static void chiudi(){sch=CHIUSO;aperto=false;scola=true;}
static void filtra(){vista.clear();for(auto e:tutti)if(cat==0||(eff(e)->cat>>(cat-1)&1))vista.push_back(e);scelta=0;}
static void apri(){cercando=true;manda([]{auto t=cerca(GetCurrentProcess(),modulo);std::lock_guard l(mx);cercando=false;
  nota("cerca: ok %d posto %d/%d codice %x id %u originali %zu %.0f ms %s",t.ok,t.posto,t.totale,t.codice,t.id,t.originali.size(),t.ms,t.perche.c_str());
  if(!t.ok){if(t.perche.find("non aperto")==std::string::npos){avviso="Modifica reliquie: "+t.perche+". Chiudi e riapri il menu.";avvisoFino=GetTickCount64()+4000;}return;}
  tr=t;bid=id0=t.id;bz=b0=t.b;riga=0;chiediUscita=false;msg.clear();const char*p;if(!modificabile(t.id,t.b,&p))di(p,true);sch=TRE;aperto=true;});}
static void salva(){std::string p;if(!cambiata()){di("Non hai cambiato niente.");return;}if(!legale(&p)){di("Non la salvo: "+p+".",true);return;}scrivendo=true;manda([]{Trovata t;uint32_t i;Buff o;{std::lock_guard l(mx);t=tr;i=bid;o=bz;}std::string p;bool ok=scrivi(GetCurrentProcess(),modulo,t,i,o,p);
  nota("scrivi %x id %u -> %u : %u %u %u %u %u %u -> %u %u %u %u %u %u : %s",t.codice,t.id,i,t.b[0],t.b[1],t.b[2],t.b[3],t.b[4],t.b[5],o[0],o[1],o[2],o[3],o[4],o[5],ok?"fatto":p.c_str());
  if(ok&&i!=t.id)dove(GetCurrentProcess(),t.codice,t.id,[](const char*s){nota("%s",s);});
  std::lock_guard l(mx);scrivendo=false;if(ok){tr.id=i;tr.b=o;di("Salvata! Chiudi e riapri il menu delle reliquie per vederla.");}else di("Non salvata: "+p+".",true);});}
static void metti(const Buff& y,uint32_t scelto){int prima=posti(bid);msg.clear();if(auto s=sistema(bid,y)){bid=s.id;bz=s.b;if(posti(bid)>prima)di(std::string("Reliquia ingrandita: ora è ")+rel(bid)->nome+".");}else bz=ordina(y);sch=TRE;auto r=righeMie();riga=0;for(int i=0;i<(int)r.size();i++)if(bz[r[i].i+(r[i].malus?3:0)]==scelto)riga=i;}
static void scegliMalus(uint32_t e){nuovo=e;tutti=malusPossibili(bid,bz,posto,e);if(tutti.empty()){Buff y=bz;y[posto]=e;y[posto+3]=VUOTO;metti(y,e);return;}sch=MALUS;cat=0;filtra();
  auto i=std::find(vista.begin(),vista.end(),bz[posto+3]);if(i!=vista.end())scelta=i-vista.begin();}
static void listaBuff(){tutti=buffPossibili(bid,bz,posto,&offerteLegali);sch=BUFFS;cat=0;filtra();}
static void entra(Riga r){const char*p;if(!modificabile(tr.id,tr.b,&p)){di(p,true);return;}posto=r.i;soloMalus=r.malus;msg.clear();
  if(r.malus){if(!vuoleMalus(bz[posto])){Buff y=bz;y[posto+3]=VUOTO;metti(y,bz[posto]);di("Questo buff non ha bisogno del malus: tolto.");return;}scegliMalus(bz[posto]);return;}
  listaBuff();if(tutti.empty()){sch=TRE;di("Nessun altro buff possibile in questo posto.",true);}}
static void tasto(uint32_t k){ // con mx preso
  if(cercando||scrivendo)return;
  if(sch==TRE){auto r=righeMie();int n=r.size();riga=std::clamp(riga,0,n-1);if(k&~B)chiediUscita=false;if(k&SU)riga=(riga+n-1)%n;if(k&GIU)riga=(riga+1)%n;
    if(k&B){if(cambiata()&&!chiediUscita){chiediUscita=true;di("Non hai salvato. X: salva     B: esci senza salvare",true);}else chiudi();}
    else if(k&X)salva();else if(k&A)entra(r[riga]);
    else if(k&Y){if(cambiata()){bid=tr.id;bz=tr.b;di("Tolte le modifiche non salvate.");}else if(tr.id!=id0||tr.b!=b0){bid=id0;bz=b0;di("Com'era all'inizio. Premi X per salvarla così.");}}return;}
  int n=vista.size();if(n){if(k&SU)scelta=(scelta+n-1)%n;if(k&GIU)scelta=(scelta+1)%n;if(k&(LT|SIN))scelta=std::max(0,scelta-10);if(k&(RT|DES))scelta=std::min(n-1,scelta+10);}
  if(sch==BUFFS&&(k&(LB|RB))){int nc=nCategorie()+1;do{cat=(cat+((k&RB)?1:nc-1))%nc;filtra();}while(vista.empty()&&cat);}
  if(k&B){if(sch==MALUS&&!soloMalus){listaBuff();auto i=std::find(vista.begin(),vista.end(),nuovo);if(i!=vista.end())scelta=i-vista.begin();}else sch=TRE;return;}
  if((k&A)&&n){uint32_t e=vista[scelta];if(sch==BUFFS){if(vuoleMalus(e))scegliMalus(e);else{Buff y=bz;y[posto]=e;y[posto+3]=VUOTO;metti(y,e);}}else{Buff y=bz;y[posto]=nuovo;y[posto+3]=e;metti(y,soloMalus?e:nuovo);}}}
void uiTasti(uint32_t p){std::lock_guard l(mx);auto t=GetTickCount64();uint32_t g=p&~ult;
  if(scola&&!aperto){ // Steam consegna il rilascio un attimo dopo: aspetto 200 ms a tasti fermi
    static ULONGLONG da=0;if(p)da=0;else if(!da)da=t;else if(t-da>=200){da=0;scola=false;}ult=p;return;}
  if(!aperto){ // R3 tenuto mezzo secondo, da solo: in combattimento R3 aggancia il bersaglio
    if(p==R3){if(!r3da){r3da=t;r3fatto=false;}else if(!r3fatto&&t-r3da>=400&&!cercando){r3fatto=true;apri();}}else r3da=0;ult=p;return;}
  r3da=0;uint32_t rip=p&(SU|GIU|LT|RT|SIN|DES);if(rip&&rip==(ult&(SU|GIU|LT|RT|SIN|DES))){if(t>=ripeti){g|=rip;ripeti=t+70;}}else ripeti=t+350;ult=p;if(g)tasto(g);}

// ---- disegno ----
static int trovaImg(const char* n);
static const int NI=sizeof IMG_NOME/sizeof*IMG_NOME;static ImFontAtlasRectId ir[NI];static int iw[NI],ih[NI];
static int trovaImg(const char* n){for(int i=0;i<NI;i++)if(!strcmp(IMG_NOME[i],n))return i;return -1;}
void uiFont(float alt){H=alt;auto&io=ImGui::GetIO();io.IniFilename=nullptr;io.LogFilename=nullptr;char w[MAX_PATH];GetWindowsDirectoryA(w,MAX_PATH);fnt=nullptr;
  for(auto f:{"\\Fonts\\pala.ttf","\\Fonts\\constan.ttf","\\Fonts\\segoeui.ttf"}){std::string p=std::string(w)+f;if(GetFileAttributesA(p.c_str())!=INVALID_FILE_ATTRIBUTES&&(fnt=io.Fonts->AddFontFromFileTTF(p.c_str(),alt*0.021f)))break;}if(!fnt)fnt=io.Fonts->AddFontDefault();
  io.Fonts->TexDesiredFormat=ImTextureFormat_RGBA32;auto p=IMG_DATI;for(int i=0;i<NI;i++){memcpy(&iw[i],p,4);memcpy(&ih[i],p+4,4);p+=8;ImFontAtlasRect r;ir[i]=io.Fonts->AddCustomRect(iw[i],ih[i],&r);if(ir[i]!=ImFontAtlasRectId_Invalid&&io.Fonts->TexData->BytesPerPixel==4)for(int y=0;y<ih[i];y++){auto o=(unsigned char*)io.Fonts->TexData->GetPixelsAt(r.x,r.y+y);for(int x=0;x<iw[i];x++){auto s=p+(y*iw[i]+x)*4;o[x*4]=s[2];o[x*4+1]=s[1];o[x*4+2]=s[0];o[x*4+3]=s[3];}}p+=iw[i]*ih[i]*4;}}
static const ImU32 BIANCO=IM_COL32(233,230,222,255),GRIGIO=IM_COL32(158,162,184,255),TENUE=IM_COL32(120,125,152,255),ORO=IM_COL32(222,199,146,255),ROSSO=IM_COL32(233,126,116,255),VERDE=IM_COL32(150,212,160,255),AZZ=IM_COL32(168,186,240,255);
static const ImU32 COLORE[4]={IM_COL32(214,74,66,255),IM_COL32(84,142,236,255),IM_COL32(232,190,74,255),IM_COL32(94,190,112,255)};
static ImU32 al(ImU32 c,float a){return(c&0x00ffffff)|((ImU32)((c>>24)*a)<<24);}
void uiDisegna(float W,float A_){std::lock_guard l(mx);H=A_;auto*d=ImGui::GetForegroundDrawList();float S=std::min(H,W*9/16)*0.021f;auto t=GetTickCount64();
  auto scr=[&](float x,float y,ImU32 c,const std::string& s,float k=1,float largo=0){d->AddText(fnt,S*k,ImVec2(x+1.5f,y+1.5f),IM_COL32(0,0,0,190),s.c_str(),nullptr,largo);d->AddText(fnt,S*k,ImVec2(x,y),c,s.c_str(),nullptr,largo);};
  auto mis=[&](const std::string& s,float k=1,float largo=0){return fnt->CalcTextSizeA(S*k,FLT_MAX,largo,s.c_str());};
  if(!aperto){if(t<avvisoFino){auto m=mis(avviso);float x=(W-m.x)/2,y=H*0.9f;d->AddRectFilled({x-S,y-S*.5f},{x+m.x+S,y+m.y+S*.5f},IM_COL32(16,18,42,235));scr(x,y,BIANCO,avviso);}return;}
  // riga che sfuma ai lati, come nei menu del gioco
  auto linea=[&](float x0,float x1,float y,ImU32 c,float sp=1.5f){float m=(x0+x1)/2;ImU32 z=c&0x00ffffff;d->AddRectFilledMultiColor({x0,y},{m,y+sp},z,c,c,z);d->AddRectFilledMultiColor({m,y},{x1,y+sp},c,z,z,c);};
  auto fascia=[&](float x0,float x1,float y,float h){ImU32 a=IM_COL32(74,86,132,120),z=IM_COL32(74,86,132,0);d->AddRectFilledMultiColor({x0,y},{x1,y+h},a,z,z,a);linea(x0-S,x1+S,y,IM_COL32(190,200,235,150));linea(x0-S,x1+S,y+h,IM_COL32(190,200,235,110));};
  auto rombo=[&](float x,float y,float q,ImU32 c,bool pieno=true){ImVec2 a(x,y-q),b(x+q,y),e(x,y+q),f(x-q,y);if(pieno)d->AddQuadFilled(a,b,e,f,c);else d->AddQuad(a,b,e,f,c,1.5f);};
  auto pezzo=[&](int i,float x0,float y0,float x1,float y1,float u0,float v0,float u1,float v1,ImU32 c=IM_COL32_WHITE){ImFontAtlasRect z;auto&fa=*ImGui::GetIO().Fonts;if(i<0||ir[i]==ImFontAtlasRectId_Invalid||!fa.GetCustomRect(ir[i],&z))return false;float w=z.uv1.x-z.uv0.x,h=z.uv1.y-z.uv0.y;d->AddImage(fa.TexRef,{x0,y0},{x1,y1},{z.uv0.x+w*u0,z.uv0.y+h*v0},{z.uv0.x+w*u1,z.uv0.y+h*v1},c);return true;};
  // cornice vera del cursore: angoli fissi, lati allungati
  auto sel=[&](float x0,float y0,float x1,float y1){static const int i=trovaImg("cornice");float p=.78f+.22f*std::sin(t%2400/2400.f*6.2832f);ImU32 a=al(IM_COL32(110,134,206,125),p),z=IM_COL32(80,98,164,30);d->AddRectFilledMultiColor({x0,y0},{x1,y1},a,z,z,a);if(i<0)return;float m=44,g=m*S/46,b=g*.62f;float X[4]={x0-b,x0-b+g,x1+b-g,x1+b},Y[4]={y0-b,y0-b+g,y1+b-g,y1+b};if(Y[2]<Y[1])Y[1]=Y[2]=(y0+y1)/2;float fx=m/iw[i],fy=m/ih[i],U[4]={0,fx,1-fx,1},V[4]={0,fy,1-fy,1};for(int r=0;r<3;r++)for(int c=0;c<3;c++)if(r!=1||c!=1)pezzo(i,X[c],Y[r],X[c+1],Y[r+1],U[c],V[r],U[c+1],V[r+1],al(IM_COL32_WHITE,p));};
  auto icona=[&](float x,float y,float q,uint32_t e,bool malus){auto f=eff(e);if(!f){static const int v=trovaImg("vuoto");pezzo(v,x,y,x+q,y+q,0,0,1,1);float c=q*.2f,mx=x+q/2,my=y+q/2;d->AddLine({mx-c,my},{mx+c,my},AZZ,1.8f);d->AddLine({mx,my-c},{mx,my+c},AZZ,1.8f);return;}
    char n[16];snprintf(n,16,"s%d",f->ico);if(!pezzo(trovaImg(n),x,y,x+q,y+q,0,0,1,1))rombo(x+q/2,y+q/2,q*.24f,malus?ROSSO:ORO,false);};
  auto glifo=[&](float& x,float y,const char* b,const char* s){float q=S*1.55f;std::string t=b;size_t p=0;while(p<t.size()){auto e=t.find(' ',p);if(e==std::string::npos)e=t.size();pezzo(trovaImg(("k"+t.substr(p,e-p)).c_str()),x,y+S*.55f-q/2,x+q,y+S*.55f+q/2,0,0,1,1);x+=q*(e<t.size()?.98f:1.f);p=e+1;}if(!*s)return;std::string z=std::string(":")+s;scr(x+S*.1f,y,BIANCO,z,.95f);x+=mis(z,.95f).x+S*1.2f;};
  auto figura=[&](float x,float y,float q,const Rel* r){static const int v=trovaImg("vuoto");pezzo(v,x-q*.03f,y-q*.03f,x+q*1.03f,y+q*1.03f,0,0,1,1);int i=r?trovaImg(("r"+std::to_string(r->ico)).c_str()):-1;if(i>=0){float k=q*.96f/std::max(iw[i],ih[i]),w=iw[i]*k,h=ih[i]*k;pezzo(i,x+(q-w)/2,y+(q-h)/2,x+(q+w)/2,y+(q+h)/2,0,0,1,1);}};
  // sfondo a tutto schermo
  {static const int i=trovaImg("sfondo");d->AddRectFilled({0,0},{W,H},IM_COL32(18,20,32,255));float k=std::max(W/16,H/9),h=k*9;pezzo(i,0,0,W,H,(k*16-W)/2/(k*16),1-H/h,1-(k*16-W)/2/(k*16),1);}
  float cw=std::min(W,H*16/9),ox=(W-cw)/2,oy=(H-cw*9/16)/2,ch=cw*9/16;auto X_=[&](float f){return ox+cw*f;};auto Y_=[&](float f){return oy+ch*f;};
  // intestazione
  float q=S*3;float hx=X_(.05f),hy=Y_(.055f);{static const int i=trovaImg("titolo");pezzo(i,hx-S*.6f,hy-S*.75f,hx+S*19,hy+q+S*.75f,0,0,1,1);}d->AddRect({hx,hy},{hx+q,hy+q},IM_COL32(170,184,226,220),0.f,1.8f);d->AddRect({hx+4,hy+4},{hx+q-4,hy+q-4},IM_COL32(170,184,226,110));rombo(hx+q/2,hy+q/2,q*.27f,IM_COL32(190,204,244,255),false);rombo(hx+q/2,hy+q/2,q*.13f,IM_COL32(190,204,244,255));scr(hx+q+S*.9f,hy+q/2-S*.85f,BIANCO,"Modifica reliquia",1.6f);linea(X_(.03f),X_(.6f),hy+q+S*.7f,IM_COL32(170,184,226,130));
  auto r=rel(bid);float lx=X_(.07f),lw=cw*.38f,ty=Y_(.185f),rx=X_(.51f),rw=cw*.43f,piede=Y_(.93f);bool mod=cambiata();
  // colonna sinistra: la reliquia
  fascia(lx,lx+lw,ty,S*1.9f);rombo(lx+S*.8f,ty+S*.95f,S*.4f,COLORE[r?std::clamp(r->colore,0,3):0]);scr(lx+S*1.7f,ty+S*.42f,BIANCO,r?r->nome:"?",1.08f);if(mod){auto m=mis("da salvare",.9f);scr(lx+lw-m.x-S*.4f,ty+S*.5f,ORO,"da salvare",.9f);}
  float cy=ty+S*3;float fq=S*6.2f;figura(lx+S*.2f,cy,fq,r);std::string perche;bool leg=legale(&perche);float ix=lx+fq+S*1.3f,iy=cy+S*.3f;const char*nm;bool puo=modificabile(tr.id,tr.b,&nm);
  if(!puo){scr(ix,iy,ROSSO,"Non modificabile",1.1f);scr(ix,iy+S*1.7f,GRIGIO,nm,.95f,lx+lw-ix);}
  else{rombo(ix+S*.4f,iy+S*.62f,S*.34f,leg?VERDE:ROSSO);scr(ix+S*1.2f,iy,leg?VERDE:ROSSO,leg?"Legale":"Non legale",1.12f);scr(ix,iy+S*1.7f,GRIGIO,leg?"Buff, ordine e ID a posto.":"Motivo: "+perche+".",.92f,lx+lw-ix);
    std::string s="ID "+std::to_string(bid);if(bid!=tr.id)s="ID "+std::to_string(tr.id)+"  »  "+std::to_string(bid);scr(ix,iy+S*(leg?3.f:4.2f),bid!=tr.id?ORO:TENUE,s,.92f);if(bid!=tr.id&&leg)scr(ix,iy+S*4.3f,TENUE,posti(bid)>posti(tr.id)?"Cambiato da solo: la reliquia diventa più grande.":"Cambiato da solo per i malus.",.85f,lx+lw-ix);}
  cy+=fq+S*1.1f;auto rr=righeMie();
  for(int i=0;i<(int)rr.size();i++){bool ma=rr[i].malus;uint32_t id=bz[rr[i].i+(ma?3:0)];auto e=eff(id);std::string n=e?e->nome:vuoto(id)?"Aggiungi un buff":"(sconosciuto)";float x=lx+(ma?S*2:0),iq=S*1.65f,lg=lx+lw-x-iq-S*1.4f;auto m=mis(n,1.02f,lg);float hh=std::max(m.y,iq)+S*.75f;if(!ma&&i)cy+=S*.3f;
    if(sch==TRE?i==riga:rr[i].i==posto&&ma==soloMalus){if(sch==TRE)sel(x-S*.1f,cy,lx+lw,cy+hh);else d->AddRect({x-S*.1f,cy},{lx+lw,cy+hh},IM_COL32(170,184,226,120),2);}
    icona(x+S*.3f,cy+(hh-iq)/2,iq,id,ma);bool nv=std::find(tr.b.begin()+(ma?3:0),tr.b.begin()+(ma?6:3),id)==tr.b.begin()+(ma?6:3);scr(x+iq+S*.9f,cy+(hh-m.y)/2,ma?ROSSO:!e?AZZ:nv?ORO:BIANCO,n,1.02f,lg);cy+=hh+S*.1f;}
  std::string eroe,nota2;for(int i=0;i<3;i++){auto e=vuoto(bz[i])?nullptr:eff(bz[i]);const char*f;if(!e||e->nome[0]!='['||!(f=strchr(e->nome,']')))continue;std::string z(e->nome+1,f);if(!eroe.empty()&&z!=eroe)nota2="Nota: ci sono buff di eroi diversi ("+eroe+" e "+z+"). Ognuno serve solo al suo.";eroe=z;}
  if(msg.empty()&&!nota2.empty())scr(lx+S*.3f,cy+S*1.2f,ORO,nota2,.95f,lw-S*.6f);
  if(!msg.empty()){linea(lx-S,lx+lw+S,cy+S*.7f,IM_COL32(170,184,226,80));scr(lx+S*.3f,cy+S*1.2f,msgRosso?ROSSO:ORO,msg,1,lw-S*.6f);}
  // in basso: cosa si somma
  auto colS=[&](const Eff* e){return e->somma=='y'?VERDE:e->somma=='n'?ROSSO:ORO;};{float by=piede-S*6.3f,bw=cw*.86f;
   if(sch==TRE&&quanti(bz)){linea(lx-S,lx+bw,by,IM_COL32(170,184,226,80));scr(lx+S*.3f,by+S*.35f,GRIGIO,"Se metti lo stesso buff anche su altre reliquie:",.9f);by+=S*1.6f;
    for(int i=0;i<3;i++){auto e=vuoto(bz[i])?nullptr:eff(bz[i]);if(!e)continue;bool sc=false;for(int k=0;k<3;k++)if(k!=i&&!vuoto(bz[k])&&eff(bz[k])&&scontro(e,eff(bz[k])))sc=true;ImU32 c=sc?ROSSO:colS(e);rombo(lx+S*.7f,by+S*.55f,S*.26f,c,e->somma=='y'&&!sc);scr(lx+S*1.4f,by,c,sc?"Non si somma con un buff di questa reliquia":somma(e),.9f);scr(lx+S*18,by,GRIGIO,e->nome,.9f);by+=S*1.22f;}}
   if(sch==BUFFS&&!vista.empty()){auto e=eff(vista[scelta]);linea(lx-S,lx+lw,by+S*2.4f,IM_COL32(170,184,226,80));scr(lx+S*.3f,by+S*2.8f,GRIGIO,"Se lo metti anche su altre reliquie:",.9f);rombo(lx+S*.7f,by+S*4.65f,S*.28f,colS(e),e->somma=='y');scr(lx+S*1.4f,by+S*4.1f,colS(e),somma(e),1);}}
  // colonna destra
  if(sch==TRE){if(mod){fascia(rx,rx+rw,ty,S*1.9f);scr(rx+S*.8f,ty+S*.42f,GRIGIO,"Com'è adesso",1.08f);float y=ty+S*3;for(auto&k:righe(tr.b)){uint32_t id=tr.b[k.i+(k.malus?3:0)];auto e=eff(id);std::string n=e?e->nome:"?";float x=rx+S*.4f+(k.malus?S*2:0),iq=S*1.5f,lg=rx+rw-x-iq-S;auto m=mis(n,.98f,lg);icona(x,y,iq,id,k.malus);scr(x+iq+S*.7f,y+(iq-S*.98f)/2,k.malus?al(ROSSO,.8f):GRIGIO,n,.98f,lg);y+=std::max(m.y,iq)+S*.8f;}}}
  else{fascia(rx,rx+rw,ty,S*1.9f);std::string num=vista.empty()?"0":std::to_string(scelta+1)+" / "+std::to_string(vista.size());scr(rx+S*.8f,ty+S*.42f,BIANCO,sch==BUFFS?"Scegli il buff":"Scegli il malus",1.08f);scr(rx+rw-mis(num).x-S*.4f,ty+S*.48f,GRIGIO,num);float y=ty+S*2.5f;
    if(sch==BUFFS){std::string c2=cat?nomeCategoria(cat-1):"Tutti";auto m=mis(c2,1.05f);float gx=rx;glifo(gx,y,"LB","");gx=rx+rw-S*2.4f;glifo(gx,y,"RB","");float mx2=rx+rw/2;scr(mx2-m.x/2,y-S*.05f,AZZ,c2,1.05f);int nc=nCategorie()+1;for(int i=0;i<nc;i++)rombo(mx2+(i-(nc-1)/2.f)*S*.75f,y+S*1.65f,S*.17f,i==cat?AZZ:al(TENUE,.7f),i==cat);y+=S*2.4f;if(!offerteLegali){scr(rx+S*.4f,y,ROSSO,"La reliquia è già fuori regola: sistema un buff alla volta.",.9f);y+=S*1.4f;}}
    else{auto e=eff(nuovo);std::string s=std::string(soloMalus?"Malus per: ":"Questo buff richiede un malus: ")+(e?e->nome:"?");auto m=mis(s,.95f,rw-S);scr(rx+S*.4f,y,ORO,s,.95f,rw-S);y+=m.y+S*.8f;}
    float rh=S*1.78f,fin=piede-S*1.6f;int per=std::max(1,int((fin-y)/rh)),n=vista.size(),da=std::clamp(scelta-per/2,0,std::max(0,n-per));float y0=y;
    for(int i=da;i<std::min(n,da+per);i++,y+=rh){auto e=eff(vista[i]);bool ma=sch==MALUS;if(i==scelta)sel(rx,y+1,rx+rw-S*.9f,y+rh-1);float iq=S*1.5f,k=1,lg=rw-iq-S*2.4f-(e->malus&&!ma?S*4.4f:0)-(e->nuovo&&!ma?S*4.9f:0);icona(rx+S*.3f,y+(rh-iq)/2,iq,vista[i],ma);auto z=mis(e->nome);if(z.x>lg)k=std::max(.62f,lg/z.x);scr(rx+iq+S*.9f,y+(rh-z.y*k)/2,ma?ROSSO:BIANCO,e->nome,k);if(e->nuovo&&!ma){auto g=mis("Daybreak",.8f);float x1=rx+rw-S*1.4f-(e->malus?S*4.4f:0);scr(x1-g.x,y+(rh-g.y)/2,ORO,"Daybreak",.8f);}if(e->malus&&!ma){auto g=mis("+ malus",.8f);scr(rx+rw-S*1.4f-g.x,y+(rh-g.y)/2,ROSSO,"+ malus",.8f);}}
    if(n>per){float bx=rx+rw-S*.2f,y1=y0+per*rh,a=y1-y0-S*1.6f,h=std::max(S*1.5f,a*per/n),o=(a-h)*da/(n-per);d->AddRect({bx-S*.12f,y0+S*.8f},{bx+S*.12f,y1-S*.8f},IM_COL32(120,136,190,170));rombo(bx,y0+S*.4f,S*.3f,AZZ,false);rombo(bx,y1-S*.4f,S*.3f,AZZ,false);d->AddRectFilled({bx-S*.1f,y0+S*.8f+o},{bx+S*.1f,y0+S*.8f+o+h},IM_COL32(176,196,255,230));}}
  linea(X_(.03f),X_(.97f),piede-S*.8f,IM_COL32(170,184,226,110));float gx=X_(.07f);
  if(scrivendo)scr(gx,piede,ORO,"Un attimo...");else if(sch==TRE){if(puo){glifo(gx,piede,"A",!rr.empty()&&vuoto(bz[rr[std::clamp(riga,0,(int)rr.size()-1)].i])?"Aggiungi":"Entra nel buff");if(mod&&leg)glifo(gx,piede,"X","Salva");if(mod||tr.id!=id0||tr.b!=b0)glifo(gx,piede,"Y",mod?"Togli modifiche":"Rimetti com'era");}glifo(gx,piede,"B","Esci");}
  else{glifo(gx,piede,"A","Scegli");glifo(gx,piede,"B","Indietro");if(sch==BUFFS)glifo(gx,piede,"LB RB","Categoria");glifo(gx,piede,"LT RT","Salta 10");}}
