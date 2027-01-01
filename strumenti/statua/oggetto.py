"""Trasforma uno o piu' pezzi cotti (cuoci.py) in un oggetto del gioco con le sue texture e gli urti di un oggetto vero.
python di ComfyUI, -X utf8: oggetto.py IMPOSTAZIONI.json MOD CARTELLA_NPZ
impostazioni "oggetto": modello (nome libero), urti_da (oggetto del gioco di forma simile), pezzi {npz: nome texture libero}, lucido (0-1, pietra .25)
Il modello usa il materiale base M[AMSN_V] con texture indicate nel file, come AEG574_022 del gioco."""
import sys,os,json,struct,numpy as np
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import archivi,bnd,urti
from geometria import testo,triangoli
from texture_gioco import tpf
MTD='M[AMSN_V].mtd';TA='M_AMSN_V__snp_Texture2D_2_AlbedoMap_0';TN='M_AMSN_V__snp_Texture2D_1_NormalMap_0';TESSUTI=[('_a',TA),('_n',TN)];LAY=[(0,2,0,12),(1,17,3,4),(2,17,6,4),(4,23,2,4),(7,21,5,4)]
by=lambda a:np.clip(np.rint(a*127+127),0,254).astype('u1')
def pezzi(D,massimo=60000):
    """righe uniche dei punti e triangoli, divisi in parti sotto i 65 mila punti"""
    D={k:np.ascontiguousarray(D[k]) for k in('p','n','t','s','uv','i')};n,t,s=D['n'],D['t'],D['s'];v=s*np.cross(n,t);v/=np.maximum(np.linalg.norm(v,axis=1,keepdims=True),1e-9);uv=np.ascontiguousarray(np.rint(D['uv']*2048));assert np.abs(uv).max()<32767;un=np.ones((len(n),1),'u1')
    w=np.where((np.cross(n,v)*t).sum(1,keepdims=True)>0,254,0).astype('u1');r=np.hstack([D['p'].astype('<f4').view('u1').reshape(-1,12),by(n),0*un,by(v),w,np.zeros((len(n),4),'u1'),uv.astype('<i2').view('u1').reshape(-1,4)]).astype('u1')
    i=D['i'];q=D['p'][i];g=np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0]);k=np.linalg.norm(g,axis=1)>1e-12;i,g,q=i[k],g[k],q[k];a=(g*n[i].mean(1)).sum(1)>0;i=np.where(a[:,None],i[:,::-1],i);i=i[np.argsort(q[:,:,1].mean(1))]
    u,inv=np.unique(r,axis=0,return_inverse=True);i=inv.ravel()[i];i=i[(i[:,0]!=i[:,1])&(i[:,1]!=i[:,2])&(i[:,0]!=i[:,2])];F=[];parti=max(1,-(-len(u)//massimo))
    for j in np.array_split(i,parti):x,y=np.unique(j,return_inverse=True);assert len(x)<65535;F.append((u[x],y.reshape(-1,3)))
    return F
def flver(nome,P,modello):
    """P = [(texture, punti, triangoli)]; modello = un FLVER semplice del gioco (testata e osso)"""
    x=modello;U=lambda f,o:struct.unpack_from('<'+f,x,o);nd0,nm0=U('2I',0x14);assert U('I',8)[0]==0x20021
    os0=0x80+64*nd0+32*nm0;o=bytearray(x[:0x80]);osso=bytearray(x[os0:os0+128]);gx=U('I',0x80+64*nd0+20)[0];e=gx
    while x[e:e+4]!=b'\xff\xff\xff\x7f':e+=U('I',e+8)[0];assert e-gx<4096 # l'elenco finisce con questo segno: senza, il gioco resta fermo sul caricamento
    e+=U('I',e+8)[0];g=x[gx:e];assert g[:4]==b'GX00' and g[-12:-8]==b'\xff\xff\xff\x7f'
    T=sorted({t for t,_,_ in P});nm,ns,nv,nt=len(T),len(P),5*len(P),len(TESSUTI)*len(T);o+=bytes(32*nm);b0=len(o);o+=osso;m0=len(o);o+=bytes(48*ns);f0=len(o);o+=bytes(32*ns);v0=len(o);o+=bytes(32*nv);l0=len(o);o+=bytes(16*5);t0=len(o);o+=bytes(32*nt)
    def metti(d,a=4):
        nonlocal o;o+=bytes(-len(o)%a);q=len(o);o+=d;return q
    s=lambda z:metti((z+'\0').encode('utf-16le'),2)
    for k,(b,ty,se,sz) in enumerate(LAY):struct.pack_into('<4I',o,l0+16*k,1,0,0,metti(struct.pack('<5I',b,0,ty,se,0),16))
    tutti=np.concatenate([p[:,:12].copy().view('<f4').reshape(-1,3) for _,p,_ in P]);lo,hi=tutti.min(0),tutti.max(0);dat=bytearray()
    def dati(d):
        nonlocal dat;dat+=bytes(-len(dat)%16);q=len(dat);dat+=d;return q
    for k,(t,p,i) in enumerate(P):
        c=p[:,:12].copy().view('<f4').reshape(-1,3);a,z=c.min(0),c.max(0);bb=metti(struct.pack('<9f',*((z-a)/2),0,0,0,*((a+z)/2)));fo=metti(struct.pack('<I',k));vo=metti(struct.pack('<5I',*range(5*k,5*k+5)))
        struct.pack_into('<12I',o,m0+48*k,0,T.index(t),0,0,k+1,0,bb,0,1,fo,5,vo);struct.pack_into('<IBBHIIIII',o,f0+32*k,0,0,1,0,i.size,dati(i.astype('<u2').tobytes()),i.size*2,0,16);r=0
        for j,(_,_,_,sz) in enumerate(LAY):struct.pack_into('<8I',o,v0+32*(5*k+j),[l[0] for l in LAY][j],j,sz,len(p),0,0,sz*len(p),dati(p[:,r:r+sz].tobytes()));r+=sz
    go=metti(g,16)
    for k,t in enumerate(T):
        struct.pack_into('<8I',o,0x80+32*k,s(t),s(MTD),len(TESSUTI),len(TESSUTI)*k,sum(2*len(v)+2 for v in(t,MTD,*(v for f,ty in TESSUTI for v in(f'{t}{f}.tif',ty)))),go,k,0)
        for j,(f,ty) in enumerate(TESSUTI):a,z=s(f'{t}{f}.tif'),s(ty);struct.pack_into('<2I2f4I',o,t0+32*(len(TESSUTI)*k+j),a,z,1,1,0,0,0,0)
    q=s(nome);struct.pack_into('<I',o,b0+12,q);struct.pack_into('<3f',o,b0+48,*lo);struct.pack_into('<3f',o,b0+64,*hi);o+=bytes(-len(o)%16);dat+=bytes(-len(dat)%16);tr=sum(len(i) for _,_,i in P)
    struct.pack_into('<7I',o,0xc,len(o),len(dat),0,nm,1,ns,nv);struct.pack_into('<6f',o,0x28,*lo,*hi);struct.pack_into('<2I',o,0x40,tr,tr);struct.pack_into('<3I',o,0x50,ns,5,nt);return bytes(o+dat)
def main():
    I=json.load(open(sys.argv[1],encoding='utf-8'))['oggetto'];MOD,NPZ=sys.argv[2:4];N=I['modello'];a=N[:6].lower();D=I['urti_da'];cart=f'{MOD}/asset/aeg/{a}';os.makedirs(cart,exist_ok=True)
    T=archivi.tab();libero=lambda p:archivi.h64(p) not in T;assert libero(f'/asset/aeg/{a}/{N.lower()}.geombnd.dcx'),'nome gia usato dal gioco'
    leggi=lambda c:archivi.leggi(f'/asset/aeg/{D[:6].lower()}/{D.lower()}{c}.dcx');P=[]
    for f,t in I['pezzi'].items():
        z=dict(np.load(f'{NPZ}/{f}.npz'));d=t[:6].lower()
        for l in('','_l'):
            assert libero(f'/asset/aet/{d}/{t.lower()}{l}.tpf.dcx'),t+' gia usata dal gioco';p=f'{MOD}/asset/aet/{d}/{t.lower()}{l}.tpf.dcx';os.makedirs(os.path.dirname(p),exist_ok=True);b=tpf(t,z,bool(l),I.get('lucido',.25));c=bnd.chiudi(b);open(p,'wb').write(c);print(os.path.basename(p),len(b),'->',len(c),flush=True)
        for p,i in pezzi(z):P.append((t,p,i));print(f,'punti',len(p),'triangoli',len(i),flush=True)
    for c in('.geombnd','_h.geomhkxbnd','_l.geomhkxbnd'):
        d=leggi(c)
        if not d:continue
        B=bnd.Bnd(d)
        for x in B.f:
            x[2]=x[2].replace(D,N).replace(D[:6]+'\\',N[:6]+'\\')
            if x[2].lower().endswith('.flver'):
                x[3]=flver(N,P,x[3]);x[4]=len(x[3]);R=triangoli(x[3]);assert sum(len(t) for *_,t in R)==sum(len(i) for *_,i in P);v=np.concatenate([p for _,p,_ in R]);print('riletto: pezzi',len(R),'da',v.min(0).round(2),'a',v.max(0).round(2))
        if 'hkxbnd' in c and I.get('urti'):
            U=I['urti'];z=np.load(f"{NPZ}/{U['pieno']}.npz");p,i=urti.semplice(z['p'][:,[0,2,1]],z['t'],U[c[1]]);x=next(x for x in B.f if x[2].lower().endswith('.hkx'));x[3]=urti.crea(x[3],p,i,U.get('materiale',1));x[4]=len(x[3]);k=urti.Urti(x[3]).controlla();assert all(k.values()),k;print('collisione vera',c[1],len(i),'triangoli')
        r=B.scrivi();assert [y[3] for y in bnd.Bnd(r).f]==[y[3] for y in B.f];z=bnd.chiudi(r);p=f'{cart}/{N.lower()}{c}.dcx';open(p,'wb').write(z);print(os.path.basename(p),len(r),'->',len(z))
if __name__=='__main__':main()
