#include <windows.h>
#include <d3d12.h>
#include <dxgi1_4.h>
#include <xinput.h>
#define DIRECTINPUT_VERSION 0x0800
#include <dinput.h>
#include <atomic>
#include <mutex>
#include <vector>
#include <algorithm>
#include <cstdarg>
#include <cstdio>
#include <thread>
#include "MinHook.h"
#include "imgui.h"
#include "backends/imgui_impl_dx12.h"
#include "ui.h"
static HMODULE io_;static bool prova=false;static std::mutex mn;static std::string cartella;
void nota(const char*f,...){std::lock_guard l(mn);FILE*o=fopen((cartella+"registro.txt").c_str(),"a");if(!o)return;SYSTEMTIME s;GetLocalTime(&s);fprintf(o,"%02d:%02d:%02d.%03d ",s.wHour,s.wMinute,s.wSecond,s.wMilliseconds);va_list v;va_start(v,f);vfprintf(o,f,v);va_end(v);fputc('\n',o);fclose(o);}
// ---- schermo ----
typedef HRESULT(STDMETHODCALLTYPE*PPres)(IDXGISwapChain*,UINT,UINT);typedef HRESULT(STDMETHODCALLTYPE*PPres1)(IDXGISwapChain1*,UINT,UINT,const DXGI_PRESENT_PARAMETERS*);
typedef HRESULT(STDMETHODCALLTYPE*PRes)(IDXGISwapChain*,UINT,UINT,UINT,DXGI_FORMAT,UINT);typedef HRESULT(STDMETHODCALLTYPE*PRes1)(IDXGISwapChain3*,UINT,UINT,UINT,DXGI_FORMAT,UINT,const UINT*,IUnknown*const*);
typedef void(STDMETHODCALLTYPE*PEx)(ID3D12CommandQueue*,UINT,ID3D12CommandList*const*);
static PPres oPres;static PPres1 oPres1;static PRes oRes;static PRes1 oRes1;static PEx oEx;
static std::atomic<ID3D12CommandQueue*> code_[16];static std::atomic<int> nCode{0};static std::recursive_mutex ms;static thread_local int dentro=0;
struct Fr{ID3D12CommandAllocator*al=nullptr;ID3D12Resource*bb=nullptr;D3D12_CPU_DESCRIPTOR_HANDLE rtv{};UINT64 f=0;};
static struct{bool pronto=false,rotto=false;IDXGISwapChain3*sc=nullptr;ID3D12Device*dev=nullptr;ID3D12CommandQueue*q=nullptr;ID3D12DescriptorHeap*hr=nullptr,*hs=nullptr;ID3D12GraphicsCommandList*cl=nullptr;ID3D12Fence*fe=nullptr;HANDLE ev=nullptr;UINT64 v=0;std::vector<Fr> fr;UINT w=0,h=0;bool usati[64]{};}g;
static void STDMETHODCALLTYPE hEx(ID3D12CommandQueue*q,UINT n,ID3D12CommandList*const*l){int k=nCode;bool c=false;for(int i=0;i<k&&i<16;i++)c|=code_[i]==q;if(!c&&k<16){auto d=q->GetDesc();if(d.Type==D3D12_COMMAND_LIST_TYPE_DIRECT){std::lock_guard z(ms);k=nCode;for(int i=0;i<k;i++)c|=code_[i]==q;if(!c&&k<16){code_[k]=q;nCode=k+1;}}}oEx(q,n,l);}
static ID3D12CommandQueue* codaDi(IDXGISwapChain*s){int n=nCode;uint64_t m[128];SIZE_T l=0;ReadProcessMemory(GetCurrentProcess(),s,m,sizeof m,&l);for(size_t i=0;i<l/8;i++)for(int k=0;k<n;k++)if(m[i]==(uint64_t)code_[k].load())return code_[k];nota("coda non trovata nello schermo, code viste %d",n);return n==1?code_[0].load():nullptr;}
static void aspetta(UINT64 v){if(g.fe&&v&&g.fe->GetCompletedValue()<v){g.fe->SetEventOnCompletion(v,g.ev);WaitForSingleObject(g.ev,1000);}}
template<class T>static void via(T*&p){if(p){p->Release();p=nullptr;}}
static void smonta(){if(!g.dev)return;aspetta(g.v);if(ImGui::GetCurrentContext()){if(ImGui::GetIO().BackendRendererUserData)ImGui_ImplDX12_Shutdown();ImGui::DestroyContext();}for(auto&f:g.fr){via(f.al);via(f.bb);}g.fr.clear();via(g.cl);via(g.hr);via(g.hs);via(g.fe);if(g.ev)CloseHandle(g.ev);g.ev=nullptr;via(g.dev);g.pronto=false;g.sc=nullptr;g.v=0;memset(g.usati,0,sizeof g.usati);}
static bool monta(IDXGISwapChain*s){IDXGISwapChain3*s3;if(FAILED(s->QueryInterface(IID_PPV_ARGS(&s3))))return false;s3->Release();auto q=codaDi(s);if(!q)return false;if(FAILED(s->GetDevice(IID_PPV_ARGS(&g.dev))))return false;g.q=q;g.sc=s3;DXGI_SWAP_CHAIN_DESC d;s->GetDesc(&d);UINT n=d.BufferCount;
  auto no=[&](const char*c){nota("schermo: %s non riuscito",c);smonta();return false;};D3D12_DESCRIPTOR_HEAP_DESC h{D3D12_DESCRIPTOR_HEAP_TYPE_RTV,n,D3D12_DESCRIPTOR_HEAP_FLAG_NONE,0};if(FAILED(g.dev->CreateDescriptorHeap(&h,IID_PPV_ARGS(&g.hr))))return no("rtv");
  h={D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,64,D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,0};if(FAILED(g.dev->CreateDescriptorHeap(&h,IID_PPV_ARGS(&g.hs))))return no("srv");if(FAILED(g.dev->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&g.fe))))return no("fence");g.ev=CreateEventA(0,0,0,0);
  g.fr.resize(n);UINT pr=g.dev->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);auto c=g.hr->GetCPUDescriptorHandleForHeapStart();for(UINT i=0;i<n;i++){auto&f=g.fr[i];if(FAILED(g.dev->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&f.al)))||FAILED(s->GetBuffer(i,IID_PPV_ARGS(&f.bb))))return no("fotogramma");f.rtv={c.ptr+i*pr};g.dev->CreateRenderTargetView(f.bb,nullptr,f.rtv);}
  if(FAILED(g.dev->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,g.fr[0].al,nullptr,IID_PPV_ARGS(&g.cl))))return no("comandi");g.cl->Close();auto bd=g.fr[0].bb->GetDesc();g.w=(UINT)bd.Width;g.h=bd.Height;
  IMGUI_CHECKVERSION();ImGui::CreateContext();uiFont((float)g.h);ImGui_ImplDX12_InitInfo ii;ii.Device=g.dev;ii.CommandQueue=q;ii.NumFramesInFlight=n;ii.RTVFormat=bd.Format;ii.SrvDescriptorHeap=g.hs;
  ii.SrvDescriptorAllocFn=[](ImGui_ImplDX12_InitInfo*,D3D12_CPU_DESCRIPTOR_HANDLE*a,D3D12_GPU_DESCRIPTOR_HANDLE*b){UINT p=g.dev->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);int i=0;while(i<63&&g.usati[i])i++;g.usati[i]=true;a->ptr=g.hs->GetCPUDescriptorHandleForHeapStart().ptr+i*p;b->ptr=g.hs->GetGPUDescriptorHandleForHeapStart().ptr+i*p;};
  ii.SrvDescriptorFreeFn=[](ImGui_ImplDX12_InitInfo*,D3D12_CPU_DESCRIPTOR_HANDLE a,D3D12_GPU_DESCRIPTOR_HANDLE){UINT p=g.dev->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);g.usati[(a.ptr-g.hs->GetCPUDescriptorHandleForHeapStart().ptr)/p]=false;};
  if(!ImGui_ImplDX12_Init(&ii))return no("imgui");g.pronto=true;nota("schermo pronto %ux%u formato %d fotogrammi %u",g.w,g.h,(int)bd.Format,n);return true;}
static void disegna(IDXGISwapChain*s){std::lock_guard l(ms);if(!uiVisibile()||g.rotto)return;static IDXGISwapChain*saltato=nullptr;if(!g.pronto||(void*)g.sc!=(void*)s){IDXGISwapChain3*s3=nullptr;s->QueryInterface(IID_PPV_ARGS(&s3));if(s3)s3->Release();if(!g.pronto||g.sc!=s3){if(s==saltato)return;smonta();if(!monta(s)){nota("non riesco a disegnare su questo schermo");saltato=s;return;}}}
  UINT i=g.sc->GetCurrentBackBufferIndex();if(i>=g.fr.size())return;auto&f=g.fr[i];aspetta(f.f);ImGui_ImplDX12_NewFrame();auto&io=ImGui::GetIO();io.DisplaySize={(float)g.w,(float)g.h};static ULONGLONG u=0;auto t=GetTickCount64();io.DeltaTime=std::clamp((t-u)/1000.f,.001f,.1f);u=t;ImGui::NewFrame();uiDisegna((float)g.w,(float)g.h);ImGui::Render();
  if(FAILED(f.al->Reset())||FAILED(g.cl->Reset(f.al,nullptr))){g.rotto=true;nota("comandi rotti");return;}
  D3D12_RESOURCE_BARRIER b{};b.Type=D3D12_RESOURCE_BARRIER_TYPE_TRANSITION;b.Transition={f.bb,D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,D3D12_RESOURCE_STATE_PRESENT,D3D12_RESOURCE_STATE_RENDER_TARGET};g.cl->ResourceBarrier(1,&b);g.cl->OMSetRenderTargets(1,&f.rtv,FALSE,nullptr);g.cl->SetDescriptorHeaps(1,&g.hs);ImGui_ImplDX12_RenderDrawData(ImGui::GetDrawData(),g.cl);std::swap(b.Transition.StateBefore,b.Transition.StateAfter);g.cl->ResourceBarrier(1,&b);
  if(FAILED(g.cl->Close())){g.rotto=true;nota("lista rotta");return;}ID3D12CommandList*c[]={g.cl};(oEx?oEx:nullptr)(g.q,1,c);g.q->Signal(g.fe,++g.v);f.f=g.v;}
struct Giro{Giro(){dentro++;}~Giro(){dentro--;}};
static HRESULT STDMETHODCALLTYPE hPres(IDXGISwapChain*s,UINT a,UINT f){Giro z;if(dentro==1&&!(f&DXGI_PRESENT_TEST))disegna(s);return oPres(s,a,f);}
static HRESULT STDMETHODCALLTYPE hPres1(IDXGISwapChain1*s,UINT a,UINT f,const DXGI_PRESENT_PARAMETERS*p){Giro z;if(dentro==1&&!(f&DXGI_PRESENT_TEST))disegna(s);return oPres1(s,a,f,p);}
static HRESULT STDMETHODCALLTYPE hRes(IDXGISwapChain*s,UINT n,UINT w,UINT h,DXGI_FORMAT f,UINT x){{std::lock_guard l(ms);smonta();}return oRes(s,n,w,h,f,x);}
static HRESULT STDMETHODCALLTYPE hRes1(IDXGISwapChain3*s,UINT n,UINT w,UINT h,DXGI_FORMAT f,UINT x,const UINT*m,IUnknown*const*q){{std::lock_guard l(ms);smonta();}return oRes1(s,n,w,h,f,x,m,q);}
// ---- controller ----
typedef DWORD(WINAPI*PXi)(DWORD,XINPUT_STATE*);static PXi oXi,oXiEx;
static std::atomic<uint32_t> TastiFinti{0};extern "C" __declspec(dllexport) void MettiTasti(uint32_t t){TastiFinti=t;}extern "C" __declspec(dllexport) int Schermata(){return uiSchermata();}
static uint32_t traduci(const XINPUT_GAMEPAD&p){uint32_t t=0;auto b=p.wButtons;auto m=[&](int k,uint32_t v){if(b&k)t|=v;};m(XINPUT_GAMEPAD_DPAD_UP,SU);m(XINPUT_GAMEPAD_DPAD_DOWN,GIU);m(XINPUT_GAMEPAD_DPAD_LEFT,SIN);m(XINPUT_GAMEPAD_DPAD_RIGHT,DES);m(XINPUT_GAMEPAD_LEFT_SHOULDER,LB);m(XINPUT_GAMEPAD_RIGHT_SHOULDER,RB);m(XINPUT_GAMEPAD_A,A);m(XINPUT_GAMEPAD_B,B);m(XINPUT_GAMEPAD_X,X);m(XINPUT_GAMEPAD_Y,Y);m(XINPUT_GAMEPAD_RIGHT_THUMB,R3);m(XINPUT_GAMEPAD_LEFT_THUMB|XINPUT_GAMEPAD_START|XINPUT_GAMEPAD_BACK,ALTRO);
  if(p.bLeftTrigger>100)t|=LT;if(p.bRightTrigger>100)t|=RT;if(p.sThumbLY>18000)t|=SU;if(p.sThumbLY<-18000)t|=GIU;return t;}
static DWORD vero(PXi o,DWORD i,XINPUT_STATE*s){DWORD r=o(i,s);if(prova&&i==0&&s){memset(s,0,sizeof*s);r=0;auto f=TastiFinti.load();auto&b=s->Gamepad.wButtons;if(f&SU)b|=1;if(f&GIU)b|=2;if(f&SIN)b|=4;if(f&DES)b|=8;if(f&LB)b|=0x100;if(f&RB)b|=0x200;if(f&A)b|=0x1000;if(f&B)b|=0x2000;if(f&X)b|=0x4000;if(f&Y)b|=0x8000;if(f&R3)b|=0x80;if(f&RT)s->Gamepad.bRightTrigger=255;}return r;}
static DWORD leggi(PXi o,DWORD i,XINPUT_STATE*s){static bool d=false;if(!d){d=true;nota("il gioco legge da: xinput");}DWORD r=vero(o,i,s);
  if(r==0&&s&&uiBlocca()){auto n=s->dwPacketNumber;memset(s,0,sizeof(XINPUT_STATE));s->dwPacketNumber=n;}return r;}
static DWORD WINAPI hXi(DWORD i,XINPUT_STATE*s){return leggi(oXi,i,s);} static DWORD WINAPI hXiEx(DWORD i,XINPUT_STATE*s){return leggi(oXiEx,i,s);}
// il pannello legge il controller da solo: il gioco puo' usare Steam Input e non chiamare mai xinput
// ---- Steam Input: SteamInput006: 17 = GetDigitalActionData, 21 = GetAnalogActionData (16 e' GetDigitalActionHandle, da non confondere). Verificato in nightreign.exe a 0x2663cda e 0x2663d4a ----
struct SDig{bool stato,attivo;};
#pragma pack(push,1)
struct SAna{int modo;float x,y;bool attivo;};
#pragma pack(pop)
typedef SDig*(*PDig)(void*,SDig*,uint64_t,uint64_t);typedef SAna*(*PAna)(void*,SAna*,uint64_t,uint64_t);static PDig oDig;static PAna oAna;
// Steam nasconde il controller a chi lo legge dentro il gioco: chiedo a Steam gli stessi tasti che chiede il gioco (nomi letti in nightreign.exe),
// solo dal thread del gioco, quando il gioco li chiede.
typedef uint64_t(*PNome)(void*,const char*);static PNome nomeDig,nomeAna;
static const struct{const char*n;uint32_t t;}AZ[]={{"pad_l_up",SU},{"pad_l_down",GIU},{"pad_l_left",SIN},{"pad_l_right",DES},{"pad_r_down",A},{"pad_r_right",B},{"pad_r_left",X},{"pad_r_up",Y},{"pad_l_shoulder",LB},{"pad_r_shoulder",RB},{"pad_r_thumb",R3},{"pad_l_thumb",ALTRO},{"pad_c_left",ALTRO},{"pad_c_right",ALTRO}};
static uint64_t hAz[14],hLeva,hGr[2];static struct Pad{uint64_t c;std::atomic<uint32_t> t;std::atomic<ULONGLONG> q;}pads[4];static std::mutex mst;
static void chiedi(void*o,uint64_t c){std::unique_lock l(mst,std::try_to_lock);if(!l||!c||!nomeDig)return;auto ora=GetTickCount64();static ULONGLONG prossima=0;
  if(!hAz[10]){if(ora<prossima)return;prossima=ora+1000;int n=0;for(int i=0;i<14;i++)n+=!!(hAz[i]=nomeDig(o,AZ[i].n));if(nomeAna){hLeva=nomeAna(o,"left_analog_controls");hGr[0]=nomeAna(o,"pad_l_trigger");hGr[1]=nomeAna(o,"pad_r_trigger");}static int v=0;if(v++<3||n)nota("Steam: tasti riconosciuti %d su 14, levetta %d",n,hLeva!=0);if(!hAz[10])return;}
  Pad*p=nullptr;for(auto&x:pads)if(x.c==c||!x.c){x.c=c;p=&x;break;}if(!p||ora-p->q<4)return;uint32_t t=0;for(int i=0;i<14;i++)if(hAz[i]){SDig r{};auto x=oDig(o,&r,c,hAz[i]);if(x&&x->attivo&&x->stato)t|=AZ[i].t;}
  if(hLeva&&oAna){SAna r{};auto x=oAna(o,&r,c,hLeva);if(x&&x->attivo){if(x->y>.55f)t|=SU;if(x->y<-.55f)t|=GIU;}}
  for(int i=0;i<2;i++)if(hGr[i]&&oAna){SAna r{};auto x=oAna(o,&r,c,hGr[i]);if(x&&x->attivo&&x->x>.4f)t|=i?RT:LT;}
  static int note=0;if(t!=p->t&&note<60){note++;nota("tasti da Steam %x",t);}p->t=t;p->q=ora;}
static SDig* hDig(void*t,SDig*r,uint64_t c,uint64_t h){static bool d=false;if(!d){d=true;nota("il gioco legge da: Steam Input");}chiedi(t,c);auto x=oDig(t,r,c,h);if(x&&uiBlocca())x->stato=false;return x;}
static SAna* hAna(void*t,SAna*r,uint64_t c,uint64_t h){auto x=oAna(t,r,c,h);if(x&&uiBlocca())x->x=x->y=0;return x;}
static void lettore(){ULONGLONG salta[4]{};for(;;){Sleep(prova?2:7);uint32_t t=0;DWORD pid=0;GetWindowThreadProcessId(GetForegroundWindow(),&pid);auto ora=GetTickCount64();if(prova||pid==GetCurrentProcessId()){
    if(!prova)for(DWORD i=0;i<4;i++){if(ora<salta[i])continue;XINPUT_STATE s{};if(oXi(i,&s)==0)t|=traduci(s.Gamepad);else salta[i]=ora+2000;}
    for(auto&x:pads){auto q=x.q.load();if(q&&ora<q+300)t|=x.t;}}uiTasti(t);}}
// ---- DirectInput, solo controller (80 o 272 byte) ----
typedef HRESULT(STDMETHODCALLTYPE*PDi)(void*,DWORD,void*);static PDi oDi;static std::mutex md;static struct{void*d;uint8_t s[272];}fermo[8];
static HRESULT STDMETHODCALLTYPE hDi(void*d,DWORD n,void*p){auto r=oDi(d,n,p);if(FAILED(r)||!p||(n!=80&&n!=272))return r;auto b=(uint8_t*)p;auto pov=(DWORD*)(b+32);std::lock_guard l(md);int k=0;while(k<7&&fermo[k].d&&fermo[k].d!=d)k++;
  if(uiBlocca()){if(fermo[k].d==d)memcpy(b,fermo[k].s,n);else{memset(b+48,0,n-48);for(int i=0;i<4;i++)pov[i]=~0u;}}
  else{bool q=LOWORD(pov[0])==0xFFFF;for(int i=48;i<(n==80?80:176);i++)q&=!b[i];if(q){if(!fermo[k].d){nota("il gioco legge da: DirectInput");fermo[k].d=d;}memcpy(fermo[k].s,b,n);}}return r;}
// ---- avvio ----
static bool giocoGiusto(){auto m=(uint8_t*)GetModuleHandleA(0);auto n=(IMAGE_NT_HEADERS*)(m+((IMAGE_DOS_HEADER*)m)->e_lfanew);return n->FileHeader.TimeDateStamp==0x69e0dc2a&&n->OptionalHeader.SizeOfImage==0x7c5d600;}
template<class F>static bool aggancia(void*a,F f,F*o,const char*n){auto r=a?MH_CreateHook(a,(void*)f,(void**)o):MH_ERROR_NOT_EXECUTABLE;if(r==MH_OK)r=MH_EnableHook(a);nota("aggancio %s: %s",n,MH_StatusToString(r));return r==MH_OK;}
static void avvia(){char p[MAX_PATH];GetModuleFileNameA(io_,p,MAX_PATH);cartella=p;cartella.resize(cartella.find_last_of("\\/")+1);DeleteFileA((cartella+"registro.txt").c_str());prova=GetEnvironmentVariableA("PANNELLO_PROVA",p,8)>0;nota("pannello reliquie, prova %d",prova);
  if(!prova&&!giocoGiusto()){nota("versione del gioco diversa: non faccio niente");return;}if(!prova)Sleep(8000);
  WNDCLASSA wc{};wc.lpfnWndProc=DefWindowProcA;wc.hInstance=io_;wc.lpszClassName="PannelloRel";RegisterClassA(&wc);HWND w=CreateWindowA("PannelloRel","",WS_POPUP,0,0,64,64,0,0,io_,0);IDXGIFactory4*fa=nullptr;ID3D12Device*de=nullptr;ID3D12CommandQueue*q=nullptr;IDXGISwapChain1*s=nullptr;IDXGISwapChain3*s3=nullptr;D3D12_COMMAND_QUEUE_DESC qd{};DXGI_SWAP_CHAIN_DESC1 sd{};sd.Format=DXGI_FORMAT_R8G8B8A8_UNORM;sd.SampleDesc.Count=1;sd.BufferUsage=DXGI_USAGE_RENDER_TARGET_OUTPUT;sd.BufferCount=2;sd.SwapEffect=DXGI_SWAP_EFFECT_FLIP_DISCARD;sd.Width=sd.Height=64;
  auto CD=(PFN_D3D12_CREATE_DEVICE)GetProcAddress(LoadLibraryA("d3d12.dll"),"D3D12CreateDevice");typedef HRESULT(WINAPI*PCF)(REFIID,void**);auto CF=(PCF)GetProcAddress(LoadLibraryA("dxgi.dll"),"CreateDXGIFactory1");
  if(!CD||!CF||FAILED(CF(IID_PPV_ARGS(&fa)))||FAILED(CD(0,D3D_FEATURE_LEVEL_11_0,IID_PPV_ARGS(&de)))||FAILED(de->CreateCommandQueue(&qd,IID_PPV_ARGS(&q)))||FAILED(fa->CreateSwapChainForHwnd(q,w,&sd,0,0,&s))||FAILED(s->QueryInterface(IID_PPV_ARGS(&s3)))){nota("schermo di appoggio non riuscito");return;}
  auto vs=*(void***)s3,vq=*(void***)q;void*a8=vs[8],*a22=vs[22],*a13=vs[13],*a39=vs[39],*a10=vq[10];s3->Release();s->Release();q->Release();de->Release();fa->Release();DestroyWindow(w);
  uiAvvia((uint64_t)GetModuleHandleA(0));MH_Initialize();bool ok=aggancia(a10,&hEx,&oEx,"comandi")&&aggancia(a13,&hRes,&oRes,"ridimensiona")&&aggancia(a39,&hRes1,&oRes1,"ridimensiona1")&&aggancia(a8,&hPres,&oPres,"schermo")&&aggancia(a22,&hPres1,&oPres1,"schermo1");if(!ok){nota("rinuncio");MH_DisableHook(MH_ALL_HOOKS);return;}
  auto x=LoadLibraryA("xinput1_4.dll");void*x1=(void*)GetProcAddress(x,"XInputGetState"),*x2=(void*)GetProcAddress(x,(LPCSTR)100);if(!aggancia(x1,&hXi,&oXi,"controller")){nota("rinuncio");MH_DisableHook(MH_ALL_HOOKS);return;}if(x2&&x2!=x1)aggancia(x2,&hXiEx,&oXiEx,"controller2");
  {auto dm=GetModuleHandleA("dinput8.dll");typedef HRESULT(WINAPI*PDC)(HINSTANCE,DWORD,REFIID,void**,IUnknown*);auto DC=dm?(PDC)GetProcAddress(dm,"DirectInput8Create"):nullptr;IDirectInput8W*di=nullptr;IDirectInputDevice8W*dd=nullptr;if(DC&&SUCCEEDED(DC(io_,DIRECTINPUT_VERSION,IID_IDirectInput8W,(void**)&di,0))&&SUCCEEDED(di->CreateDevice(GUID_SysKeyboard,&dd,0))){aggancia((*(void***)dd)[9],&hDi,&oDi,"directinput");dd->Release();}else nota("directinput non usato");if(di)di->Release();}
  std::thread(lettore).detach();nota("pronto");
  for(int i=0;i<120;i++){auto sm=GetModuleHandleA("steam_api64.dll");auto f=sm?(void*(*)())GetProcAddress(sm,"SteamAPI_SteamInput_v006"):nullptr;if(!f){nota("Steam Input: non presente");break;}if(void*o=f()){nomeDig=(PNome)GetProcAddress(sm,"SteamAPI_ISteamInput_GetDigitalActionHandle");nomeAna=(PNome)GetProcAddress(sm,"SteamAPI_ISteamInput_GetAnalogActionHandle");auto posto=[&](const char*n)->int{auto b=(const uint8_t*)GetProcAddress(sm,n);for(int k=0;b&&k<48;k++)if(b[k]==0xff&&b[k+1]==0x90)return*(const int*)(b+k+2)/8;return-1;};int pd=posto("SteamAPI_ISteamInput_GetDigitalActionData"),pa=posto("SteamAPI_ISteamInput_GetAnalogActionData");nota("Steam: posti %d e %d",pd,pa);if(!prova&&(pd!=17||pa!=21)){nota("tabella di Steam diversa: rinuncio");break;}auto v=*(void***)o;aggancia(v[21],&hAna,&oAna,"steam levette");aggancia(v[17],&hDig,&oDig,"steam tasti");break;}Sleep(1000);if(i==119)nota("Steam Input: mai partito");}}
BOOL WINAPI DllMain(HINSTANCE i,DWORD m,LPVOID){if(m==DLL_PROCESS_ATTACH){io_=i;DisableThreadLibraryCalls(i);CloseHandle(CreateThread(0,0,[](LPVOID)->DWORD{avvia();return 0;},0,0,0));}return TRUE;}
