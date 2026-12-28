import struct,re,base64,ctypes,zlib,os
GAME=os.environ.get("NIGHTREIGN_GAME",r"C:\Program Files (x86)\Steam\steamapps\common\ELDEN RING NIGHTREIGN\Game")
_o=None
def oodle():
    global _o
    if _o is None:
        _o=ctypes.WinDLL(GAME+r"\oo2core_9_win64.dll")
        L,V,I=ctypes.c_int64,ctypes.c_void_p,ctypes.c_int
        _o.OodleLZ_Decompress.restype=L
        _o.OodleLZ_Decompress.argtypes=[V,L,V,L,I,I,I,V,L,V,V,V,L,I]
        _o.OodleLZ_Compress.restype=L
        _o.OodleLZ_Compress.argtypes=[I,V,L,V,I,V,V,V,V,L]
        _o.OodleLZ_CompressOptions_GetDefault.restype=V
        _o.OodleLZ_CompressOptions_GetDefault.argtypes=[I,I]
    return _o
def undcx(b):
    if b[:4]!=b"DCX\0": return b,None
    us,cs=struct.unpack(">II",b[0x1c:0x24]); fmt=b[0x28:0x2c].decode(); d=b[0x4c:0x4c+cs]
    if fmt=="KRAK":
        out=ctypes.create_string_buffer(us+64)
        n=oodle().OodleLZ_Decompress(d,cs,out,us,1,0,0,None,0,None,None,None,0,3)
        assert n==us,(n,us); r=out.raw[:us]
    elif fmt=="DFLT": r=zlib.decompress(d)
    else: raise Exception("dcx "+fmt)
    assert len(r)==us
    return r,b[:0x4c]
def dcx(data,hdr):
    fmt=hdr[0x28:0x2c]
    if fmt==b"KRAK":
        o=oodle(); lvl=hdr[0x30]; opt=o.OodleLZ_CompressOptions_GetDefault(8,lvl)
        # come SoulsFormats: seekChunkReset attivo, blocchi da 0x40000
        buf=(ctypes.c_int32*32)(); ctypes.memmove(buf,opt,80); buf[2]=1; buf[3]=0x40000
        out=ctypes.create_string_buffer(len(data)+274*((len(data)+0x3ffff)//0x40000)+64)
        n=o.OodleLZ_Compress(8,data,len(data),out,lvl,buf,None,None,None,0); assert n>0
        c=out.raw[:n]
    elif fmt==b"DFLT": c=zlib.compress(data,9)
    else: raise Exception(fmt)
    r=hdr[:0x1c]+struct.pack(">II",len(data),len(c))+hdr[0x24:0x4c]+c
    return r+b"\0"*(-len(r)%16)
def bnd(b):
    assert b[:4]==b"BND4" and b[9]==0
    n=struct.unpack_from("<i",b,12)[0]; hs=struct.unpack_from("<q",b,0x20)[0]
    assert hs==0x24,hex(hs)
    r=[]
    for i in range(n):
        p=0x40+i*hs
        fl,cs,us,off,fid,no=struct.unpack_from("<B7xqqIiI",b,p)
        e=no
        while b[e:e+2]!=b"\0\0": e+=2
        assert cs==us
        r.append(dict(id=fid,name=b[no:e].decode("utf-16le"),data=b[off:off+cs]))
    return r
def rebnd(b,new):
    """stesso contenitore di b, con i dati sostituiti per ID"""
    fs=bnd(b); end=struct.unpack_from("<q",b,0x28)[0]
    first=min(struct.unpack_from("<I",b,0x40+i*0x24+24)[0] for i in range(len(fs)))
    out=bytearray(b[:max(end,0)]); assert end<=first
    for i,f in enumerate(fs):
        d=new.get(f["id"],f["data"])
        if d: out+=b"\0"*(-len(out)%16)
        struct.pack_into("<qqI",out,0x40+i*0x24+8,len(d),len(d),len(out)); out+=d
    return bytes(out)
def fmg(b):
    assert b[0]==0 and b[2]==2
    g=struct.unpack_from("<i",b,12)[0]; so=struct.unpack_from("<q",b,24)[0]; r={}
    for i in range(g):
        oi,a,z=struct.unpack_from("<iii",b,40+i*16)
        for j in range(z-a+1):
            o=struct.unpack_from("<q",b,so+(oi+j)*8)[0]
            if o<=0: r[a+j]=None; continue
            e=o
            while b[e:e+2]!=b"\0\0": e+=2
            r[a+j]=b[o:e].decode("utf-16le","surrogatepass")
    return r
def refmg(d):
    ids=sorted(d); gr=[]
    for i,k in enumerate(ids):
        if gr and gr[-1][2]==k-1: gr[-1][2]=k
        else: gr.append([i,k,k])
    so=40+16*len(gr); pos=so+8*len(ids); offs=[]; s=bytearray()
    for k in ids:
        if d[k] is None: offs.append(0)
        else: offs.append(pos+len(s)); s+=d[k].encode("utf-16le","surrogatepass")+b"\0\0"
    tot=pos+len(s); pad=-tot%4
    return struct.pack("<BBBBiBBBBiiiqq",0,0,2,0,tot+pad,1,0,0,0,len(gr),len(ids),255,so,0)+b"".join(struct.pack("<iiii",*g,0) for g in gr)+struct.pack("<%dq"%len(offs),*offs)+bytes(s)+b"\0"*pad
def load(p):
    raw=open(p,"rb").read(); b,h=undcx(raw); return b,h,{f["id"]:(f["name"].split("\\")[-1],fmg(f["data"])) for f in bnd(b)}
