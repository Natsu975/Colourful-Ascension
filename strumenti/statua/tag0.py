"""Legge i file TAG0 di Havok (hkx del gioco): tipi, oggetti, puntatori."""
import struct
class Tipo:
    def __init__(s,i):s.i=i;s.nome='';s.tpl=[];s.padre=0;s.fmt=s.sub=0;s.size=s.al=0;s.mem=[]
class Tag:
    def __init__(s,d):
        s.d=d;s.sez={}
        def giro(o,e):
            while o<e:
                n=struct.unpack_from('>I',d,o)[0];fl=n>>30;n&=0x3fffffff;t=d[o+4:o+8].decode();s.sez[t]=(o+8,o+n)
                if not fl&1:giro(o+8,o+n)
                o+=n
        giro(0,len(d));st=lambda t:d[slice(*s.sez[t])].split(b'\0');T,F=[x.decode('latin1') for x in st('TSTR')],[x.decode('latin1') for x in st('FSTR')]
        o,e=s.sez['TNA1'];s.p=o
        def P():
            b=d[s.p]
            if not b&0x80:n=1;v=b
            elif b&0xc0==0x80:n=2;v=int.from_bytes(d[s.p:s.p+2],'big')&0x3fff
            elif b&0xe0==0xc0:n=3;v=int.from_bytes(d[s.p:s.p+3],'big')&0x1fffff
            elif b>>3 in(0x1c,0x1d,0x1e) or b&0xf0==0xe0:n=4 if b&0xf8!=0xe8 else 5;v=int.from_bytes(d[s.p:s.p+n],'big')&(0x7ffffff if n==4 else 0x7ffffffff)
            else:raise Exception(hex(b))
            s.p+=n;return v
        n=P();s.T=[Tipo(i) for i in range(n)]
        for t in s.T[1:]:
            t.nome=T[P()]
            for _ in range(P()):a=T[P()];t.tpl.append((a,P()))
        s.p,e=s.sez['TBDY']
        while s.p<e:
            i=P()
            if not i:continue
            t=s.T[i];t.padre=P();f=P()
            if f&1:t.fmt=P()
            if f&2:t.sub=P()
            if f&4:t.ver=P()
            if f&8:t.size=P();t.al=P()
            if f&16:P()
            if f&32:
                c=P()
                for _ in range(c&0xffff):nm=F[P()];fl=P();off=P();t.mem.append((nm,fl,off,P()))
            if f&64:
                for _ in range(P()):P();P()
            if f&128:P()
        o,e=s.sez['ITEM'];s.item=[struct.unpack_from('<3I',d,k) for k in range(o,e,12)];s.base=s.sez['DATA'][0]
        o,e=s.sez['PTCH'];s.ptch=[]
        while o<e:
            t,c=struct.unpack_from('<2I',d,o);s.ptch.append((t,struct.unpack_from(f'<{c}I',d,o+8)));o+=8+4*c
    def nome(s,i):
        t=s.T[i];return t.nome+('<'+','.join(s.nome(v) if a[0]=='t' else str(v) for a,v in t.tpl)+'>' if t.tpl else '')
    def membri(s,i):
        t=s.T[i];return (s.membri(t.padre) if t.padre else [])+t.mem
    def dim(s,i):
        t=s.T[i]
        while not t.size and t.padre:t=s.T[t.padre]
        return t.size
    def forma(s,i):
        t=s.T[i]
        while not t.fmt and t.padre:t=s.T[t.padre]
        return t.fmt,t.sub
    def val(s,i,o):
        f,sub=s.forma(i);k=f&0x1f;d=s.d
        if k==2:n=s.dim(i);return int.from_bytes(d[o:o+n],'little')
        if k==4:n=s.dim(i);return int.from_bytes(d[o:o+n],'little',signed=bool(f&0x200))
        if k==5:n=s.dim(i);return struct.unpack_from({2:'<e',4:'<f',8:'<d'}[n],d,o)[0]
        if k in(3,6,8):return '#%d'%struct.unpack_from('<I',d,o)[0]
        if k==7:return {m[0]:s.val(m[3],o+m[2]) for m in s.membri(i)}
        if k==0x28&0x1f or k==8:
            pass
        if f&0xff==0x28:
            n=f>>8;z=s.dim(sub);return [s.val(sub,o+z*j) for j in range(n)]
        return f'?{f:#x}'
    def voce(s,k,n=None):
        t,o,c=s.item[k];t&=0xffffff;z=s.dim(t);return [s.val(t,s.base+o+z*j) for j in range(c if n is None else min(c,n))]
