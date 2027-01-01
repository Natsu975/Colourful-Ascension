"""Riempie un modello: dentro tutto pieno, buchi e strappi chiusi. python di ComfyUI: pieno.py ENTRA.npz[+ALTRO.npz...] ESCE.npz [passo=.005] [chiudi=.02]
npz: p punti, t triangoli. chiudi: meta' della larghezza dei buchi da chiudere (metri)."""
import sys,time,numpy as np
from scipy import ndimage as nd
from skimage import measure
K=dict(a.split('=') for a in sys.argv[3:]);V=float(K.get('passo',.005));R=float(K.get('chiudi',.02));t0=time.time();Z=[np.load(f) for f in sys.argv[1].split('+')];n=np.cumsum([0]+[len(z['p']) for z in Z]);p,t=np.concatenate([z['p'] for z in Z]).astype('f4'),np.concatenate([z['t']+k for z,k in zip(Z,n)]);m=int(np.ceil(R/V))+3;o=p.min(0)-m*V;n=np.ceil((p.max(0)-o)/V).astype(int)+m+1
a,b,c=p[t[:,0]],p[t[:,1]],p[t[:,2]];L=np.maximum(np.linalg.norm(b-a,axis=1),np.maximum(np.linalg.norm(c-a,axis=1),np.linalg.norm(c-b,axis=1)));g=np.zeros(n,bool)
for q in range(1,int(np.ceil(L.max()/V*2))+1):
    s=np.ceil(L/V*2).clip(1)==q
    if s.any():
        for i in range(q+1):
            for j in range(q+1-i):
                x=(a[s]*(q-i-j)+b[s]*i+c[s]*j)/q;k=np.round((x-o)/V).astype(int);g[k[:,0],k[:,1],k[:,2]]=True
print('griglia',n,'superficie',int(g.sum()),round(time.time()-t0,1),'s',flush=True)
d=nd.distance_transform_edt(~g).astype('f4')*V                       # distanza dalla superficie
l,_=nd.label(d>R);fuori=l==l[0,0,0];del l                              # l'aria di fuori, entrando solo dove passa una palla larga 2R
chiuso=nd.distance_transform_edt(~fuori).astype('f4')*V               # quanto e' lontana l'aria di fuori
f=chiuso-R;del chiuso                                                  # >0 dentro
l,k=nd.label(f>0);s=np.bincount(l.ravel());s[0]=0;f[(l!=s.argmax())&(l>0)]=-V;print('pezzi',k,'tenuto il piu grande',round(s.max()/s.sum(),4),'volume m3',round(float((f>0).sum())*V**3,3))
f=nd.gaussian_filter(f,.7);v,F,N,_=measure.marching_cubes(f,0.);v=(v*V+o).astype('f4');gira=(np.cross(v[F[:,1]]-v[F[:,0]],v[F[:,2]]-v[F[:,0]])*(v[F].mean(1)-v.mean(0))).sum()<0;F=F[:,::-1] if gira else F
e=np.sort(np.concatenate([F[:,[0,1]],F[:,[1,2]],F[:,[2,0]]]),1);_,c=np.unique(e,axis=0,return_counts=True);print('punti',len(v),'triangoli',len(F),'spigoli non doppi',int((c!=2).sum()),round(time.time()-t0,1),'s');np.savez(sys.argv[2],p=v,t=F.astype('i4'),**dict(zip(('sotto_p','sotto_t'),(lambda q:((q[0]*V+o).astype('f4'),(q[1][:,::-1] if gira else q[1]).astype('i4')))(measure.marching_cubes(f,V*1.5)))))
