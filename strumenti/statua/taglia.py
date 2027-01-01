"""Taglia e cuci: divide un modello in pezzi pieni e chiusi, senza rigenerare niente. Fuori la forma resta identica, i tagli si tappano da soli.
python di ComfyUI: taglia.py MODELLO.npz TRIANGOLI.npz CARTELLA [pezzi="Elmo=0,1;Ali=2"] [passo=.005] [chiudi=.008] [sormonta=.006] [liscia=.012] [alta=1.78]
MODELLO.npz da esce.py (p, t); TRIANGOLI.npz da scomponi.py della skill scomponi-skin ("zona" di ogni triangolo, stesso modello). Senza pezzi= ogni zona e' un pezzo.
Le misure sono in metri per un modello alto `alta` (se il file e' in un'altra scala si adattano da sole). sormonta: quanto un pezzo entra nel vicino, cosi' muovendosi non si apre. liscia: quanto e' regolare il taglio. Ogni PEZZO.npz ha p, t, sotto_p, sotto_t: va cosi' com'e' in cuoci.py ("pieno")."""
import sys,os,time,numpy as np
from concurrent.futures import ThreadPoolExecutor
from scipy import ndimage as nd
from skimage import measure
M,Z,U=sys.argv[1:4];K=dict(a.split('=',1) for a in sys.argv[4:]);V,R,E,G=(float(K.get(k,d)) for k,d in(('passo',.005),('chiudi',.008),('sormonta',.006),('liscia',.012)));t0=time.time();z=np.load(M);p,t=z['p'].astype('f4'),z['t'];zona=np.load(Z)['zona'];SC=np.ptp(p[:,2])/float(K.get('alta',1.78));V,R,E,G=(x*SC for x in(V,R,E,G));assert len(zona)==len(t),f'zone di un altro modello: {len(zona)} e {len(t)} triangoli';os.makedirs(U,exist_ok=True)
if K.get('pezzi'):P={a:[int(x) for x in b.split(',')] for a,b in(q.split('=') for q in K['pezzi'].split(';'))}
else:P={f'zona_{k}':[int(k)] for k in np.unique(zona)}
ind=np.full(256,-1);[ind.__setitem__(k,j) for j,v in enumerate(P.values()) for k in v];di=ind[zona];assert (di>=0).all(),f'zone senza pezzo: {np.unique(zona[di<0])}'
m=int(np.ceil(max(R,E)/V))+4;o=p.min(0)-m*V;n=np.ceil((p.max(0)-o)/V).astype(int)+m+1;g=np.full(n,-1,'i2');a,b,c=p[t[:,0]],p[t[:,1]],p[t[:,2]];L=np.maximum(np.linalg.norm(b-a,axis=1),np.maximum(np.linalg.norm(c-a,axis=1),np.linalg.norm(c-b,axis=1)));Q=np.ceil(L/V*2).clip(1)
for q in range(1,int(Q.max())+1):
    s=Q==q
    if s.any():
        for i in range(q+1):
            for j in range(q+1-i):k=np.round(((a[s]*(q-i-j)+b[s]*i+c[s]*j)/q-o)/V).astype(int);g[k[:,0],k[:,1],k[:,2]]=di[s]
d,vic=nd.distance_transform_edt(g<0,return_indices=True);l,_=nd.label(d*V>R);fuori=l==l[0,0,0];del l;casa=g[vic[0],vic[1],vic[2]];del vic,d;f=(nd.distance_transform_edt(~fuori)*V-R).astype('f4')   # casa: il pezzo piu' vicino, anche dentro
l,_=nd.label(f>0);s=np.bincount(l.ravel());s[0]=0;f[(l!=s.argmax())&(l>0)]=-V;f=nd.gaussian_filter(f,.7);print('griglia',n,'litri',round(float((f>0).sum())*(V/SC)**3*1000,1),round(time.time()-t0,1),'s',flush=True);tot=np.zeros((),int)
def pezzo(j,nome):
    q=(casa==j)&(f>-3*V)
    if not q.any():return nome,None
    k=[slice(max(0,w.start-m),w.stop+m) for w in nd.find_objects(q.astype('i1'))[0]];q=casa[tuple(k)]==j;x=(nd.distance_transform_edt(q)-nd.distance_transform_edt(~q))*V;x=nd.gaussian_filter(x.astype('f4'),G/V)+E;h=np.minimum(f[tuple(k)],x);l,c=nd.label(h>0);s=np.bincount(l.ravel());s[0]=0;via=s<max(30,.0005*s.sum());via[0]=False;h[via[l]]=-V;h[[0,-1]]=h[:,[0,-1]]=h[:,:,[0,-1]]=-V
    O=o+np.array([w.start for w in k])*V;R={}
    for a,lv in(('',0.),('sotto_',V*1.5)):
        if h.max()<=lv:lv=h.max()*.5
        v,F,_,_=measure.marching_cubes(h,lv);w=v[F];F=F if (w[:,0]*np.cross(w[:,1],w[:,2])).sum()>0 else F[:,::-1];R[a+'p'],R[a+'t']=(v*V+O).astype('f4'),F.astype('i4')
    F=R['t'];e=np.sort(np.concatenate([F[:,[0,1]],F[:,[1,2]],F[:,[2,0]]]),1);ap=int((np.unique(e,axis=0,return_counts=True)[1]!=2).sum());np.savez(f'{U}/{nome}.npz',**R);return nome,(len(F),int((~via[1:]).sum()),ap,float((h>0).sum())*(V/SC)**3)
with ThreadPoolExecutor(4) as X:
    for nome,r in X.map(lambda a:pezzo(*a),enumerate(P)):print('PEZZO',nome,'vuoto' if r is None else f'triangoli {r[0]} parti staccate {r[1]} spigoli aperti {r[2]} litri {r[3]*1000:.1f}',flush=True)
print('fatto',round(time.time()-t0,1),'s')
