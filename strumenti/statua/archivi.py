"""Legge i file originali del gioco da data*.bhd/bdt. archivi.leggi('/map/mapstudio/....msb.dcx') -> bytes aperti, o None"""
import re,base64,struct,os,sys,ctypes as C
from concurrent.futures import ProcessPoolExecutor
GD='C:/Program Files (x86)/Steam/steamapps/common/ELDEN RING NIGHTREIGN/Game/';QUI=os.path.dirname(os.path.abspath(__file__))+'/indici';N=['data0','data1','data2','data3','dlc01']
def h64(p):
    h=0
    for c in p.lower():h=(h*133+ord(c))&(2**64-1)
    return h
def der(d):
    def tlv(i):
        t=d[i];l=d[i+1];i+=2
        if l&128:k=l&127;l=int.from_bytes(d[i:i+k],'big');i+=k
        return t,i,l
    _,i,_=tlv(0);_,a,l=tlv(i);n=int.from_bytes(d[a:a+l],'big');_,b,m=tlv(a+l);return n,int.from_bytes(d[b:b+m],'big')
def dec(a):
    d,n,e=a;k=(n.bit_length()+7)//8;return b''.join(pow(int.from_bytes(d[i:i+k],'big'),e,n).to_bytes(k,'big')[1:] for i in range(0,len(d),k))
def prepara():
    os.makedirs(QUI,exist_ok=True)
    K=[der(base64.b64decode(re.sub(rb'\s|\\n',b'',m[1]))) for m in re.finditer(rb'-----BEGIN RSA PUBLIC KEY-----(.*?)-----END',open(GD+'nightreign.exe','rb').read(),re.S)]
    with ProcessPoolExecutor(6) as ex:
        for nm in N:
            f=f'{QUI}/{nm}.hdr'
            if os.path.exists(f):continue
            d=open(GD+nm+'.bhd','rb').read()
            for n,e in K:
                k=(n.bit_length()+7)//8
                if dec((d[:k],n,e))[:4]==b'BHD5':
                    s=k*300;h=b''.join(ex.map(dec,[(d[i:i+s],n,e) for i in range(0,len(d),s)]));open(f,'wb').write(h);print(nm,len(h),h[:40].hex(),flush=True);break
            else:print(nm,'nessuna chiave')
_T=None
def tab():
    global _T
    if _T is None:
        _T={}
        for nm in N:
            h=open(f'{QUI}/{nm}.hdr','rb').read();nb,ob=struct.unpack_from('<iq' if False else '<ii',h,16);nb,ob=struct.unpack_from('<i',h,16)[0],struct.unpack_from('<i',h,20)[0]
            for i in range(nb):
                n,o=struct.unpack_from('<ii',h,ob+8*i)
                for j in range(n):
                    r=struct.unpack_from('<QiiQQQ',h,o+40*j);_T.setdefault(r[0],(nm,h,r))
    return _T
def aes(key,d):
    from Crypto.Cipher import AES;return AES.new(key,AES.MODE_ECB).decrypt(d)
def apri(raw):
    if raw[:4]!=b'DCX\0':return bytes(raw)
    us,cs=struct.unpack_from('>II',raw,0x1c);q=raw.index(b'DCA\0')+8;f=bytes(raw[0x28:0x2c]);d=bytes(raw[q:q+cs])
    if f==b'ZSTD':
        import zstandard;return zstandard.ZstdDecompressor().decompress(d,max_output_size=us)
    if f==b'DFLT':
        import zlib;return zlib.decompress(d)
    L=C.WinDLL(GD.replace('/','\\')+'oo2core_9_win64.dll');o=C.create_string_buffer(us);V,I=C.c_void_p,C.c_int;L.OodleLZ_Decompress.argtypes=[C.c_char_p,C.c_int64,V,C.c_int64,I,I,I,V,C.c_int64,V,V,V,C.c_int64,I];L.OodleLZ_Decompress.restype=C.c_int64
    assert L.OodleLZ_Decompress(d,cs,o,us,1,0,0,None,0,None,None,None,0,3)==us;return o.raw
def leggi(p):
    x=tab().get(h64(p))
    if not x:return None
    nm,h,r=x
    with open(GD+nm+'.bdt','rb') as f:f.seek(r[3]);raw=bytearray(f.read(r[1]))
    if r[5]:
        key=h[r[5]:r[5]+16];cn,=struct.unpack_from('<i',h,r[5]+16)
        for j in range(cn):
            a,z=struct.unpack_from('<qq',h,r[5]+20+16*j)
            if a!=-1 and a<z:raw[a:z]=aes(key,bytes(raw[a:z]))
    return apri(raw)
if __name__=='__main__':prepara();print(len(tab()))
