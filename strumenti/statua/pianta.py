"""Pianta dall'alto di un pezzo di mappa, per scegliere dove mettere un oggetto. Python di ComfyUI, -X utf8:
pianta.py MAPPA x0 x1 z0 z1 USCITA.png [quota=14.5] [raggio=1.45] [liberi=x0,x1,z0,z1,y0,y1] [mappa=file.msb aperto]   (15 secondi)
Grigio = terreno, arancio/rosso = piu' alto, verde = erba, giallo = personaggi e dialoghi, ciano = altri. Stampa i punti piani e liberi piu' lontani dai personaggi."""
import sys,os,re,struct,numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import archivi,bnd
from geometria import *
from mappa import sezioni,nome,q_,i_
def prendi(n):
    a,c=n.lower().split('_')[:2]
    try:return n,triangoli(next(f[3] for f in bnd.Bnd(archivi.leggi(f'/asset/aeg/{a}/{a}_{c}.geombnd.dcx')).f if f[2].lower().endswith('.flver')))
    except Exception as e:return n,[]
def punti(z,R):
    l=np.maximum.reduce([np.linalg.norm(z[:,a]-z[:,b],axis=1) for a,b in((0,1),(1,2),(2,0))]);n=np.clip(np.ceil(l/(R*.7)),1,400).astype(int)
    for k in np.unique(n):
        q=z[n==k];i,j=np.meshgrid(range(k+1),range(k+1));o=(i+j)<=k;u,v=(i[o]/k)[:,None],(j[o]/k)[:,None];m=max(1,2_000_000//len(u))
        for s in range(0,len(q),m):e=q[s:s+m];yield (e[:,None,0]*(1-u-v)+e[:,None,1]*u+e[:,None,2]*v).reshape(-1,3)
if __name__=='__main__':
    from PIL import Image,ImageDraw
    MA=sys.argv[1];X0,X1,Z0,Z1=map(float,sys.argv[2:6]);US=sys.argv[6];K=dict(a.split('=',1) for a in sys.argv[7:]);Q=float(K.get('quota',14.5));R=max(X1-X0,Z1-Z0)/800
    b=open(K['mappa'],'rb').read() if 'mappa' in K else archivi.leggi(f'/map/mapstudio/{MA}.msb.dcx');P=sezioni(b)[1]['PARTS_PARAM_ST'];O=[(nome(x),struct.unpack_from('<9f',x,32)) for x in P if i_(x,12)==13]
    with ProcessPoolExecutor(8) as ex:G=dict(ex.map(prendi,sorted({'_'.join(n.split('_')[:2]) for n,_ in O}),chunksize=4))
    W,H=int((X1-X0)/R),int((Z1-Z0)/R);alto=np.full((H,W),-999.,'f4');verde=np.zeros((H,W),bool);fuori=[k for k,v in G.items() if not v]
    for n,v in O:
        A=gira(v[3:6]);er0=n.startswith('AEG801')
        for m,p,t in G['_'.join(n.split('_')[:2])]:
            q=((p*np.array(v[6:9],'f4'))@A+np.array(v[:3])).astype('f4');lo,hi=q.min(0),q.max(0)
            if hi[0]<X0 or lo[0]>X1 or hi[2]<Z0 or lo[2]>Z1 or lo[1]>Q:continue
            z=q[t];k=(z[:,:,0].max(1)>X0)&(z[:,:,0].min(1)<X1)&(z[:,:,2].max(1)>Z0)&(z[:,:,2].min(1)<Z1)&(z[:,:,1].min(1)<Q);z=z[k]
            if not len(z):continue
            er=er0 or bool(re.search('grass|leaf|foliage|ivy|plant|flower|weed|bush|decal|fog|water|speedtree|vesitation',m,re.I))
            for q in punti(z,R):
                q=q[(q[:,0]>X0)&(q[:,0]<X1)&(q[:,2]>Z0)&(q[:,2]<Z1)&(q[:,1]<Q)];c=((Z1-q[:,2])/R).astype(int).clip(0,H-1),((q[:,0]-X0)/R).astype(int).clip(0,W-1)
                if er:verde[c]=True
                else:np.maximum.at(alto,c,q[:,1])
    ok=alto>-900;md=float(np.median(alto[ok]));lo,hi=md-1.5,md+.8;g=np.zeros((H,W,3),'f4');h=alto;k=ok&(h>lo)&(h<hi);g[k]=(np.clip((h[k]-lo)/(hi-lo),0,1)*200+40)[:,None];g[ok&(h<=lo)]=(25,35,70);a=ok&(h>=hi);g[a]=np.stack([180+np.clip((h[a]-hi)*18,0,75),np.clip(120-(h[a]-hi)*25,20,120),0*h[a]+40],1);g[verde&k]=g[verde&k]*.8+np.array([0,40,0])
    im=Image.fromarray(g.clip(0,255).astype('u1'));d=ImageDraw.Draw(im);chi=[]
    for x in P:
        if i_(x,12) in(2,4):
            px,py,pz=struct.unpack_from('<3f',x,32)
            if X0<px<X1 and Z0<pz<Z1 and py<Q:
                pa=i_(x,q_(x,104)+16);chi.append((px,pz));u,v=(px-X0)/R,(Z1-pz)/R;c='yellow' if pa>0 else 'cyan';d.ellipse([u-4,v-4,u+4,v+4],outline=c,width=2);d.text((u+6,v-6),nome(x)[:5],fill=c)
    for x in range(int(X0//5*5)+5,int(X1),5):d.text(((x-X0)/R,2),str(x),fill='white')
    for z in range(int(Z0//5*5)+5,int(Z1),5):d.text((2,(Z1-z)/R-6),str(z),fill='white')
    im.save(US);print('pianta',US,im.size,'quota tipica',round(md,2),'modelli senza file',fuori[:5])
    r=float(K.get('raggio',1.45));zona=[float(v) for v in K['liberi'].split(',')] if 'liberi' in K else [X0+r,X1-r,Z0+r,Z1-r,md-.6,md+.6];yy,xx=np.mgrid[0:H,0:W];X=X0+(xx+.5)*R;Z=Z1-(yy+.5)*R;C=[];n=int(r/R)+1
    for x in np.arange(zona[0],zona[1],.5):
        for z in np.arange(zona[2],zona[3],.5):
            i,j=int((Z1-z)/R),int((x-X0)/R);s=np.s_[max(0,i-n):i+n,max(0,j-n):j+n];h=alto[s][np.hypot(X[s]-x,Z[s]-z)<r]
            if len(h)<20 or (h<-900).mean()>.02:continue
            h=h[h>-900];m=float(np.median(h))
            if zona[4]<m<zona[5] and np.percentile(h,99.5)-m<.45 and m-np.percentile(h,2)<.35:C.append((round(min([np.hypot(x-a,z-c) for a,c in chi] or [99]),1),round(float(x),2),round(float(z),2),round(m,2)))
    C.sort(reverse=True);print('punti liberi',len(C),'(distanza dal personaggio piu vicino, x, z, quota)');[print('  ',c) for c in C[:12]]
