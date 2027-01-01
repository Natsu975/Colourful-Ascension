"""BND4 e DCX: legge e riscrive gli archivi del gioco."""
import struct,re
class Bnd:
    def __init__(s,d):
        assert d[:4]==b'BND4';s.testa=bytearray(d[:0x40]);n,=struct.unpack_from('<i',d,12);s.hs,=struct.unpack_from('<q',d,0x20);s.f=[]
        s.fmt,s.ext=d[0x31],d[0x32]
        for i in range(n):
            p=0x40+i*s.hs;h=bytes(d[p:p+s.hs]);cs,us,off,fid,no=struct.unpack_from('<qqIiI',h,8);e=no
            while d[e:e+2]!=b'\0\0':e+=2
            s.f.append([h,fid,d[no:e].decode('utf-16le'),d[off:off+cs],us])
        s.orig=d
    def __contains__(s,n):return n.lower() in s.nomi()
    def nomi(s):return {x[2].replace('\\','/').split('/')[-1].lower():x for x in s.f}
    def metti(s,x,dati=None):
        y=list(x)
        if dati is not None:y[3]=dati;y[4]=len(dati)
        s.f.append(y)
    def scrivi(s):
        n=len(s.f);o=bytearray(s.testa);struct.pack_into('<i',o,12,n);p=0x40+n*s.hs;nomi=b'';pos=[]
        for x in s.f:pos.append(p+len(nomi));nomi+=(x[2]+'\0').encode('utf-16le')
        corpo=nomi;th=0
        if s.ext==4:
            corpo+=b'\0'*(-(p+len(corpo))%8);th=p+len(corpo);corpo+=tavola([x[2] for x in s.f],th)
        struct.pack_into('<q',o,0x28,p+len(corpo));corpo+=b'\0'*(-(p+len(corpo))%16);inizio=p+len(corpo);struct.pack_into('<q',o,0x38,th)
        hh=bytearray();dd=[];q=inizio
        for x,np_ in zip(s.f,pos):
            h=bytearray(x[0]);struct.pack_into('<qqIiI',h,8,len(x[3]),x[4],q if x[3] else 0,x[1],np_);hh+=h;dd.append(x[3]);q+=len(x[3]);z=-q%16
            if x is not s.f[-1]:dd.append(b'\0'*z);q+=z
        return bytes(o)+bytes(hh)+corpo+b''.join(dd)
def h32(n):
    n=n.replace('\\','/').lower();n=n if n[:1]=='/' else '/'+n;h=0
    for c in n:h=(h*37+ord(c))&0xffffffff
    return h
def primo(x):return x>1 and all(x%k for k in range(2,int(x**.5)+1))
def tavola(nomi,qui):
    g=len(nomi)//7
    while not primo(g):g+=1
    b=[[] for _ in range(g)]
    for i,n in enumerate(nomi):k=h32(n);b[k%g].append((k,i))
    t=b'';v=b'';c=0
    for l in b:
        l.sort();t+=struct.pack('<ii',len(l),c);c+=len(l)
        for k,i in l:v+=struct.pack('<Ii',k,i)
    return struct.pack('<qi4B',qui+0x10+len(t),g,0x10,8,8,0)+t+v
_BL=None
def chiudi(d,livello=6):
    """DCX KRAK. Il gioco apre ogni blocco da 256 KB per conto suo: seekChunkReset e seekChunkLen, se no i file grandi lo fanno cadere."""
    import ctypes as C,archivi
    o=C.WinDLL(archivi.GD.replace('/','\\')+'oo2core_9_win64.dll');f=o.OodleLZ_Compress;f.restype=C.c_int64;f.argtypes=[C.c_int,C.c_char_p,C.c_int64,C.c_char_p,C.c_int]+[C.c_void_p]*4+[C.c_int64]
    o.OodleLZ_CompressOptions_GetDefault.restype=C.POINTER(C.c_int32*12);z=(C.c_int32*32)(*o.OodleLZ_CompressOptions_GetDefault(8,livello).contents);z[2],z[3]=1,0x40000
    b=C.create_string_buffer(len(d)+len(d)//64+65536);n=f(8,d,len(d),b,livello,z,None,None,None,0);assert n>0
    h=b'DCX\0'+struct.pack('>6I',0x11000,0x18,0x24,0x44,0x4c,0)[:20]+b'DCS\0'+struct.pack('>2I',len(d),n)+b'DCP\0KRAK'+struct.pack('>6I',0x20,livello<<24,0,0,0,0x10100)+b'DCA\0'+struct.pack('>I',8)
    r=h+b.raw[:n];assert archivi.apri(r)==d;return r
