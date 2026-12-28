// Steam finto: tabella e nomi come quelli veri; i tasti arrivano solo da qui, come nel gioco
#include <cstdint>
#include <cstring>
#include <atomic>
struct D{bool a,b;};
#pragma pack(push,1)
struct A{int m;float x,y;bool b;};
#pragma pack(pop)
static std::atomic<uint32_t> st{0};static const char*N[]={"pad_l_up","pad_l_down","pad_l_left","pad_l_right","pad_l_shoulder","pad_r_shoulder","pad_r_down","pad_r_right","pad_r_left","pad_r_up","pad_r_thumb"};
__attribute__((noinline)) static D* dig(void*,D*r,uint64_t c,uint64_t h){r->a=c==77&&h>=100&&h<111&&(st>>(h-100)&1);r->b=true;return r;}
__attribute__((noinline)) static A* ana(void*,A*r,uint64_t c,uint64_t h){r->m=1;r->x=h==201?.7f:h==202?(st>>30&1):0;r->y=0;r->b=true;return r;}
#include <cstdlib>
static void vieta(){abort();}
static void* tab[40];static void** ogg=tab;typedef D*(*FD)(void*,D*,uint64_t,uint64_t);typedef A*(*FA)(void*,A*,uint64_t,uint64_t);
#define E extern "C" __declspec(dllexport)
E uint64_t SteamAPI_ISteamInput_GetDigitalActionHandle(void*,const char*n);
E void* SteamAPI_SteamInput_v006(){for(auto&x:tab)x=(void*)&vieta;tab[16]=(void*)&SteamAPI_ISteamInput_GetDigitalActionHandle;tab[17]=(void*)&dig;tab[21]=(void*)&ana;return &ogg;}
E D SteamAPI_ISteamInput_GetDigitalActionData(void*o,uint64_t c,uint64_t h){D r;return *((FD)(*(void***)o)[17])(o,&r,c,h);}
E uint64_t SteamAPI_ISteamInput_GetDigitalActionHandle(void*,const char*n){for(int i=0;i<11;i++)if(!strcmp(n,N[i]))return 100+i;return 0;}
E uint64_t SteamAPI_ISteamInput_GetAnalogActionHandle(void*,const char*n){return !strcmp(n,"left_analog_controls")?200:!strcmp(n,"pad_r_trigger")?202:!strcmp(n,"pad_l_trigger")?203:201;}
E float Leva(){A r;void*o=&ogg;return ((FA)(*(void***)o)[21])(o,&r,77,201)->x;}
E void Metti(uint32_t t){st=t;}
