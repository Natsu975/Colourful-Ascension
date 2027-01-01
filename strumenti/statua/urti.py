"""Collisione con la forma vera: mette un modello pieno (pieno.py) dentro una collisione del gioco (hkx di Havok, fsnpCustomParamCompressedMeshShape).
Da programma: crea(hkx del gioco, punti, triangoli) -> hkx nuovo. Prova: urti.py SOLIDO.npz TRIANGOLI MODELLO.hkx ESCE.hkx  (python di ComfyUI)
Punti come nel gioco (Y in alto). Il file si tiene tutto il resto del modello: corpo, attrito, tipi."""
import os,struct,sys,numpy as np
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from tag0 import Tag
ORLO=.015                                                              # convexRadius del gioco: margine delle scatole
def semplice(p,t,n):
    """solido con circa n triangoli, sempre chiuso"""
    import pymeshlab as L
    m=L.MeshSet();m.add_mesh(L.Mesh(p.astype('f8'),t.astype('i4')));m.meshing_decimation_quadric_edge_collapse(targetfacenum=n,preservetopology=True,preservenormal=True,optimalplacement=True,planarquadric=True,qualitythr=.3);x=m.current_mesh();p,t=x.vertex_matrix(),x.face_matrix()
    e=np.sort(np.concatenate([t[:,[0,1]],t[:,[1,2]],t[:,[2,0]]]),1);assert (np.unique(e,axis=0,return_counts=True)[1]==2).all(),'solido aperto';return p,t
class Voce:
    def __init__(s,tipo,dati,n):s.tipo,s.dati,s.n,s.punta=tipo,bytearray(dati),n,[]
def apri(b):
    """gli oggetti del file, con i puntatori come oggetti e non come numeri"""
    t=Tag(b);V=[None]
    for ty,o,c in t.item[1:]:V.append(Voce(ty,t.d[t.base+o:t.base+o+t.dim(ty&0xffffff)*c],c))
    ini=sorted((o,k) for k,(ty,o,c) in enumerate(t.item) if k)
    for tp,L in t.ptch:
        for q in L:
            k=next(k for o,k in reversed(ini) if o<=q<o+len(V[k].dati));r=q-t.item[k][1];V[k].punta.append((r,tp,V[struct.unpack_from('<I',V[k].dati,r)[0]]))
    return t,V
def chiudi(t,V):
    """riscrive il file: posti, puntatori e indici nuovi"""
    d=bytearray();pos={};N={id(v):k for k,v in enumerate(V) if v};P={tp:[] for tp,_ in t.ptch}
    for v in V[1:]:
        d+=bytes(-len(d)%16);pos[id(v)]=len(d)
        for r,tp,w in v.punta:struct.pack_into('<I',v.dati,r,N[id(w)]);P[tp].append(len(d)+r)
        d+=v.dati
    d+=bytes(-len(d)%16);it=struct.pack('<3I',*t.item[0])+b''.join(struct.pack('<3I',v.tipo,pos[id(v)],v.n) for v in V[1:]);pt=b''.join(struct.pack(f'<2I{len(q)}I',tp,len(q),*sorted(q)) for tp,q in P.items())
    sz=lambda n,c,f=1:struct.pack('>I',len(c)+8|f<<30)+n+c+b'';par=lambda n:bytes(t.d[t.sez[n][0]:t.sez[n][1]]);a,e=t.sez['TYPE'];ty=bytes(t.d[a-8:e])
    it+=bytes(-len(it)%4);return sz(b'TAG0',sz(b'SDKV',par('SDKV'))+sz(b'DATA',bytes(d))+ty+sz(b'INDX',sz(b'ITEM',it)+sz(b'PTCH',pt),0),0)
def albero(lo,hi,foglia):
    """albero di scatole a due a due: (min, max, sinistra, destra) oppure (min, max, indici)"""
    c=(lo+hi)/2
    def fai(I):
        l,h=lo[I].min(0),hi[I].max(0)
        if len(I)<=foglia:return l,h,I
        a=int(np.argmax(np.ptp(c[I],0)));o=I[np.argsort(c[I,a],kind='stable')]
        if foglia==1:m=len(o)//2
        else:
            A=lambda q:(lambda e:e[:,0]*e[:,1]+e[:,1]*e[:,2]+e[:,2]*e[:,0])(q);s=A(np.maximum.accumulate(hi[o])-np.minimum.accumulate(lo[o]));z=A(np.maximum.accumulate(hi[o][::-1])-np.minimum.accumulate(lo[o][::-1]))[::-1]
            k=np.arange(1,len(o));costo=s[:-1]*k+z[1:]*(len(o)-k);j=max(1,len(o)//5);costo[:j-1]=costo[len(o)-j:]=np.inf;m=int(np.argmin(costo))+1
        return l,h,fai(o[:m]),fai(o[m:])
    return fai(np.arange(len(lo)))
def stringi(lo,hi,dlo,dhi):
    """scatola figlia in 3 byte, relativa a quella del padre: mai piu' piccola del vero"""
    e=np.maximum(dhi-dlo,1e-9);a=np.floor(np.sqrt(np.clip((lo-dlo)/e*226-1e-4,0,225))).astype(int);b=np.floor(np.sqrt(np.clip((dhi-hi)/e*226-1e-4,0,225))).astype(int);return bytes((a<<4|b).tolist()),dlo+a*a/226*e,dhi-b*b/226*e
def stendi(A,dlo,dhi,codice):
    """albero -> elenco in profondita'; codice(foglia, salto)"""
    R=[]
    def giu(x,dlo,dhi):
        k=len(R);R.append(None);b,l,h=stringi(x[0],x[1],dlo,dhi)
        if len(x)==3:R[k]=b+codice(int(x[2][0]),None)
        else:giu(x[2],l,h);s=len(R)-k;giu(x[3],l,h);R[k]=b+codice(None,s)
    giu(A,dlo,dhi);return b''.join(R),len(R)
def sezioni(A,massimi):
    if len(A)==3:return [A[2]]
    return sezioni(A[2],massimi)+sezioni(A[3],massimi)
def crea(modello,p,t,materiale=1):
    sys.setrecursionlimit(10000);p=p.astype('f8');a,b,c=p[t[:,0]],p[t[:,1]],p[t[:,2]]
    if (a*np.cross(b,c)).sum()<0:t=t[:,::-1]                          # facce verso l'esterno, come nel gioco
    k=np.linalg.norm(np.cross(b-a,c-a),axis=1)>1e-9;t=t[k];S=sezioni(albero(p[t].min(1),p[t].max(1),110),0);usi=np.zeros(len(p),int)
    for s in S:usi[np.unique(t[s])]+=1
    com=np.flatnonzero(usi>1);nc=np.full(len(p),-1);nc[com]=np.arange(len(com));assert len(com)<65536;D0,D1=p.min(0),p.max(0);D0,D1=D0-ORLO,D1+ORLO;f4=lambda v:np.asarray(v,'<f4').tobytes()
    q=np.rint((p[com]-D0)/(D1-D0)*[0x1fffff,0x1fffff,0x3fffff]).astype('u8');cv=q[:,0]|q[:,1]<<21|q[:,2]<<42;vc=q/[0x1fffff,0x1fffff,0x3fffff]*(D1-D0)+D0
    pv,si,pr,run,nodi,sez,key=[],[],[],[],[],[],np.zeros(len(t),int);B0,B1=[],[];slo,shi=np.zeros((len(S),3)),np.zeros((len(S),3))
    for j,I in enumerate(S):
        v=np.unique(t[I]);mie,sue=v[usi[v]==1],v[usi[v]>1];assert len(v)<=255 and len(I)<=127;o=p[mie].min(0) if len(mie) else D0;e=(np.ptp(p[mie],0) if len(mie) else np.ones(3))/[2047,2047,1023];e=np.maximum(e,1e-7);o,e=np.float32(o).astype('f8'),np.float32(e).astype('f8')
        z=np.clip(np.rint((p[mie]-o)/e),0,[2047,2047,1023]).astype('u4');P=np.concatenate([z*e+o,vc[nc[sue]]]);n=np.zeros(len(p),int);n[mie]=np.arange(len(mie));n[sue]=len(mie)+np.arange(len(sue));T=n[t[I]];lo,hi=P[T].min(1),P[T].max(1);B0.append(lo);B1.append(hi)
        slo[j],shi[j]=lo.min(0)-ORLO,hi.max(0)+ORLO;N,nn=stendi(albero(lo-ORLO,hi+ORLO,1),slo[j],shi[j],lambda f,s:bytes([f<<1 if s is None else s|1]));assert nn==2*len(I)-1
        sez.append([j,f4([*slo[j],1-ORLO,*shi[j],1+ORLO]),f4([*o,*e]),len(pv),len(si),len(pr),j,len(mie),len(I)]);nodi.append((N,nn));key[I]=j<<8|np.arange(len(I))<<1
        pv+=(z[:,0]|z[:,1]<<11|z[:,2]<<22).tolist();si+=nc[sue].tolist();pr+=np.c_[T,T[:,2]].tolist();run.append((65535,0,len(I)))
    D0,D1=np.minimum(D0,slo.min(0)),np.maximum(D1,shi.max(0));foglia={}
    def alto(f,s):return struct.pack('>H',f) if s is None else struct.pack('>H',0x8000|s>>1)
    N5,n5=stendi(albero(slo,shi,1),D0,D1,alto);i=0
    for i in range(n5):
        h=N5[5*i+3]<<8|N5[5*i+4]
        if not h&0x8000:foglia[h]=i
    # albero largo quattro, scatole giuste senza margine
    B0,B1=np.concatenate(B0),np.concatenate(B1);tutte=np.array([j<<8|k<<1 for j,I in enumerate(S) for k in range(len(I))]);A=albero(B0,B1,1);M=[f4([3.4028e38]*4+[-3.4028e38]*4)*3+bytes(32),None];coda=[(1,A)]
    while coda:
        k,x=coda.pop(0);F=[x] if len(x)==3 else [x[2],x[3]]
        while len(F)<4 and any(len(y)==4 for y in F):m=max((m for m in range(len(F)) if len(F[m])==4),key=lambda m:np.prod(F[m][1]-F[m][0]+1e-3));y=F.pop(m);F+=[y[2],y[3]]
        f=all(len(y)==3 for y in F)
        if not f:F=[y if len(y)==4 else (y[0],y[1],y,None) for y in F]    # una foglia da sola sta in un nodo suo
        L=np.full((4,3),3.4028e38);H=-L;dt=[0xffffffff if f else 0]*4
        for j,y in enumerate(F):
            L[j],H[j]=y[0],y[1]
            if f:dt[j]=int(tutte[y[2][0]])
            else:dt[j]=len(M);M.append(None);coda.append((dt[j],y if y[3] is not None else y[2]))
        M[k]=b''.join(np.nextafter(np.float32(L[:,a]),np.float32(-np.inf)).tobytes()+np.nextafter(np.float32(H[:,a]),np.float32(np.inf)).tobytes() for a in range(3))+struct.pack('<4I4I',*dt,int(f),0,0,0)
    # dentro il file del gioco
    g,V=apri(modello);X=lambda n:[v for v in V[1:] if g.nome(v.tipo&0xffffff)==n];uno=lambda n:X(n)[0];forma,dati,par=uno('fsnpCustomParamCompressedMeshShape'),uno('hknpCompressedMeshShapeData'),uno('fsnpCustomMeshParameter')
    def verso(v,o):return next(w for r,_,w in v.punta if r==o)
    o={m[0]:32+m[2] for m in g.membri(next(x.i for x in g.T[1:] if g.nome(x.i)=='hknpCompressedMeshShapeTree'))};fo={m[0]:m[2] for m in g.membri(forma.tipo&0xffffff)}
    def metti(v,d,n):v.dati,v.n=bytearray(d),n
    mk=int(key.max());bit=mk.bit_length();nt=len(t);arr=lambda f,x:np.asarray(x,f).tobytes();ps=verso(dati,o['sections']);vecchi=[w for _,_,w in ps.punta];tp=ps.punta[0][1];pn=V.index(vecchi[0]);V=[v for v in V if v is None or not any(v is w for w in vecchi)]
    nuovi=[Voce(vecchi[0].tipo,d,n) for d,n in nodi];V[pn:pn]=nuovi
    metti(ps,b''.join(bytes(16)+x[1]+x[2]+struct.pack('<4I4BH2B',x[3],x[4],x[5],x[6],x[7],x[8],1,0,foglia[x[0]],0,0) for x in sez),len(sez));ps.punta=[(96*j,tp,w) for j,w in enumerate(nuovi)]
    metti(verso(dati,o['nodes']),N5,n5);metti(verso(dati,o['primitives']),arr('u1',pr),len(pr));metti(verso(dati,o['sharedVerticesIndex']),arr('<u2',si),len(si));metti(verso(dati,o['packedVertices']),arr('<u4',pv),len(pv));metti(verso(dati,o['sharedVertices']),arr('<u8',cv),len(cv));metti(verso(dati,o['primitiveDataRuns']),b''.join(struct.pack('<H2B',*r) for r in run),len(run))
    so={m[0]:m[2] for m in g.membri(dati.tipo&0xffffff)}['simdTree'];sm=next(w for r,_,w in dati.punta if so<=r<so+24);metti(sm,b''.join(M),len(M))
    dati.dati[o['domain']:o['domain']+32]=f4([*D0,1-ORLO,*D1,1+ORLO]);struct.pack_into('<3I',dati.dati,o['numPrimitiveKeys'],nt,bit,mk);assert o['bitsPerKey']==o['numPrimitiveKeys']+4 and o['maxKeyValue']==o['bitsPerKey']+4
    forma.dati[fo['numShapeKeyBits']]=bit;b=fo['triangleIsInterior'];struct.pack_into('<I',forma.dati,b+16,mk+1);w=(mk+32)//32;metti(verso(forma,b),bytes(4*w),w);metti(verso(forma,fo['triangleIndexToShapeKey']),arr('<u4',(key.astype('u8')<<(32-bit))|((1<<32-bit)-1)),nt)
    T,Q=verso(par,24),verso(par,40);metti(T,arr('<u4',np.c_[np.zeros(nt,int),np.arange(nt),t]),nt);d=bytearray(56);struct.pack_into('<I',d,48,materiale);metti(Q,d,1);assert not Q.punta
    return chiudi(g,V)
class Urti:
    """Rilegge una collisione (del gioco o fatta qui) e ne controlla alberi, chiavi e margini."""
    def __init__(s,b):
        t=s.t=Tag(b);K=s.k={}
        for k,(ty,o,c) in enumerate(t.item):
            if k:K.setdefault(t.nome(ty&0xffffff),[]).append(k)
        r=s.raw;sec=K['hkcdStaticMeshTree::Section'][0];s.sf,s.su,s.sb=r(sec,'<f4',24),r(sec,'<u4',24),r(sec,'u1',96);s.pr=r(K['hkcdStaticMeshTree::Primitive'][0],'u1',4).astype(int);d=t.base+t.item[K['hknpCompressedMeshShapeData'][0]][1];s.dom=np.frombuffer(t.d,'<f4',8,d+48).astype('f8')
        o={m[0]:32+m[2] for m in t.membri(next(x.i for x in t.T[1:] if t.nome(x.i)=='hknpCompressedMeshShapeTree'))};P=lambda n:struct.unpack_from('<I',t.d,d+o[n])[0];s.nk,s.bit,s.maxk=P('numPrimitiveKeys'),P('bitsPerKey'),P('maxKeyValue');s.n5=r(P('nodes'),'u1',5)
        s.si,s.pv,sv=r(P('sharedVerticesIndex'),'<u2',1).ravel(),r(P('packedVertices'),'<u4',1).ravel(),r(P('sharedVertices'),'<u8',1).ravel();s.sv=np.stack([(sv&0x1fffff)/0x1fffff,((sv>>21)&0x1fffff)/0x1fffff,(sv>>42)/0x3fffff],1)*(s.dom[4:7]-s.dom[:3])+s.dom[:3]
        k=K['hkcdSimdTree::Node'][0];s.mf,s.mi=r(k,'<f4',32),r(k,'<u4',32);s.tk,s.tri=r(K['unsigned int'][0],'<u4',1).ravel(),r(K['fsnpCustomMeshParameter::TriangleData'][0],'<u4',5)
        h=t.base+t.item[K['fsnpCustomParamCompressedMeshShape'][0]][1];s.fbit=t.d[h+27];s.nint=struct.unpack_from('<I',t.d,h+96)[0];s.int=r(struct.unpack_from('<I',t.d,h+80)[0],'<u4',1)
    def raw(s,k,f,w):ty,o,c=s.t.item[k];return np.frombuffer(s.t.d,f,c*s.t.dim(ty&0xffffff)//np.dtype(f).itemsize,s.t.base+o).reshape(-1,w)
    def sez(s,i):
        fp,fs,fr,_=map(int,s.su[i,18:22]);npv,npr=map(int,s.sb[i,88:90]);p,q=s.pv[fp:fp+npv],s.sf[i,12:18].astype('f8');pr=s.pr[fr:fr+npr];n=max(0,int(pr[pr[:,0]*65536+pr[:,1]*256+pr[:,2]!=0xdeadde].max())+1-npv)
        return np.concatenate([np.stack([p&2047,p>>11&2047,p>>22],1)*q[3:]+q[:3],s.sv[s.si[fs:fs+n]]]),pr,s.raw(int(s.su[i,0]),'u1',4)
    def triangoli(s):
        V,T,C,n=[],[],[],0
        for i in range(len(s.su)):
            v,pr,_=s.sez(i)
            for j,(a,b,c,d) in enumerate(pr):
                if (a,b,c,d)==(0xde,0xad,0xde,0xad):continue
                T.append((n+a,n+b,n+c));C.append(i<<8|j<<1)
                if c!=d:T.append((n+a,n+c,n+d));C.append(i<<8|j<<1|1)
            V.append(v);n+=len(v)
        return np.concatenate(V),np.array(T),np.array(C)
    def controlla(s):
        V,T,C=s.triangoli();ok={};ns=len(s.su);d2=lambda q:((q>>4)**2/226,(q&15)**2/226);peggio=9;visti=[]
        def scendi(n,lo,hi,leggi):
            P,R=[(0,lo.astype('f8'),hi.astype('f8'))],{}
            while P:
                i,lo,hi=P.pop();a,b=d2(n[i,:3].astype(int));e=hi-lo;l,h=lo+a*e,hi-b*e;f,x=leggi(n[i])
                if f:R[x]=(l,h,i)
                else:P+=[(i+1,l,h),(i+x,l,h)]
            return R
        for i in range(ns):
            v,pr,n=s.sez(i);R=scendi(n,s.sf[i,4:7],s.sf[i,8:11],lambda x:(not x[3]&1,int(x[3]>>1) if not x[3]&1 else int(x[3]&254)));visti.append(sorted(R)==list(range(len(pr))))
            for j,(l,h,_) in R.items():q=v[pr[j]];peggio=min(peggio,(q.min(0)-l).min(),(h-q.max(0)).min())
        ok['foglie di ogni sezione']=all(visti);ok['scatole piccole col margine']=peggio>ORLO-6e-4;R=scendi(s.n5,s.dom[:3],s.dom[4:7],lambda x:(not x[3]&128,int(x[3])<<8|int(x[4]) if not x[3]&128 else 2*((int(x[3])&127)<<8|int(x[4]))))
        ok['albero delle sezioni']=sorted(R)==list(range(ns)) and all(int(s.su[j,23]&65535)==i and (s.sf[j,4:7]-l).min()>-1e-4 and (h-s.sf[j,8:11]).min()>-1e-4 for j,(l,h,i) in R.items())
        u=32-s.bit;k=s.tk[s.tk!=0xffffffff];ok['chiavi']=sorted((k>>u).tolist())==sorted(C.tolist()) and s.bit==s.fbit==int(C.max()).bit_length() and s.maxk==C.max() and s.nk==len(T) and s.nint==s.maxk+1 and len(s.int)==(s.maxk+32)//32
        P,F,m=[(1,None)],[],9
        while P:
            k,z=P.pop();f=s.mi[k,28]&255;b=s.mf[k,:24].reshape(6,4)
            for j in range(4):
                c=int(s.mi[k,24+j]);L,H=b[[0,2,4],j],b[[1,3,5],j]
                if c==(0xffffffff if f else 0):continue
                if z is not None:m=min(m,(L-z[0]).min(),(z[1]-H).min())
                if f:F.append(c);v,pr,_=s.sez(c>>8);q=v[pr[(c&255)>>1]];m=min(m,(q.min(0)-L).min(),(H-q.max(0)).min())
                else:P.append((c,(L,H)))
        ok['albero largo']=sorted(F)==sorted(set((C&~1).tolist())) and m>-1e-5;return ok
if __name__=='__main__':
    z=np.load(sys.argv[1]);p,t=semplice(z['p'][:,[0,2,1]],z['t'],int(sys.argv[2]));b=crea(open(sys.argv[3],'rb').read(),p,t);open(sys.argv[4],'wb').write(b);u=Urti(b);print(len(t),'triangoli',len(b),'byte',u.controlla())
