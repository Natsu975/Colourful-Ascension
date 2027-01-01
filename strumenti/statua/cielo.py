"""Un cielo nostro attorno alla Tavola Rotonda: una cupola con un'immagine a 360 gradi. Luci, nebbia ed esposizione del gioco non si toccano.
python di ComfyUI, -X utf8:
 cielo.py immagine USCITA.npy A.png B.png ZENIT.png [alto=70]      unisce due meta' (180 gradi l'una, orizzonte in basso) e il pezzo sopra la testa
 cielo.py panorama USCITA.npy FOTO                                 al posto di immagine, se la foto e' gia' a 360 gradi
 cielo.py tramonto USCITA.npy FOTO.npy A.png B.png ZENIT.png [sole=0]   foto a 360 gradi con tinte da tramonto e sopra le nuvole generate
 cielo.py modello IMMAGINE.npy MOD [luce=.16] [giro=0] [raggio=3000]   scrive AEG596_350 e la sua texture
 cielo.py vero IMMAGINE.npy MOD [giro=0]                          CONSIGLIATO: cambia le immagini del cielo vero (AET596_530/531/533, usate solo alla Tavola Rotonda), stessa luminosita' media
 cielo.py mappa MAPPA.msb.dcx USCITA.msb.dcx                       mette la cupola in m10_00_00_00 (si puo' rilanciare)
luce: luminosita' media del cielo in valori di scena (esposizione della Tavola Rotonda 4,3). Il materiale M[A]_NoLight non prende luce e non ne da'.
AEG596_350 non esiste nel gioco ma ha gia' la sua riga, uguale a quella dei cieli veri (AEG596_305)."""
import sys,os,struct,math,numpy as np
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import archivi,bnd,oggetto,texture_gioco as tx
from mappa import smonta,monta,nome,cambia,i_,q_
N,TEX,COME='AEG596_350','AET596_350','AEG574_231_3003'
DISEGNO=2160   # riga di PartsDrawParam: si vede da ovunque, texture piena, niente ombra. Quella dei cieli del gioco (62590) e' solo per i materiali dell'atmosfera: con quella la texture non viene mai chiesta
L,A=8192,2048;GIU,SU=-8.,90.    # da dove a dove arriva l'immagine, in gradi sopra l'orizzonte
lin=lambda c:np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)
def apri(f):
    from PIL import Image;return np.asarray(Image.open(f).convert('RGB'),'f4')/255
def prendi(im,x,y,giro=False):
    """lettura morbida; x,y da 0 a 1"""
    h,w=im.shape[:2];x=x*(w if giro else w-1);y=np.clip(y*(h-1),0,h-1.001);x=x%w if giro else np.clip(x,0,w-1.001);a,b=x.astype(int),y.astype(int);p,q=(x-a)[...,None],(y-b)[...,None];a%=w;c=(a+1)%w
    return (im[b,a]*(1-p)+im[b,c]*p)*(1-q)+(im[b+1,a]*(1-p)+im[b+1,c]*p)*q
morbido=lambda t:(lambda t:t*t*(3-2*t))(np.clip(t,0,1))
def immagine(a,b,z,alto=70.):
    """ogni meta' copre 180 gradi piu' i bordi; si uniscono a strati: i colori larghi sfumano su tanti gradi, i dettagli su pochi, cosi' la giuntura non si vede.
    Verso l'alto sfuma nel pezzo dello zenit, che e' visto da sotto e non si stringe; sotto l'orizzonte resta una tinta liscia"""
    from scipy.ndimage import gaussian_filter as sfoca
    a,b,z=(lin(apri(f)) for f in(a,b,z));az=(np.arange(L)+.5)/L*360;el=SU-(np.arange(A)+.5)/A*(SU-GIU);BORDO=22.
    m=[i[-i.shape[0]//3:].mean((0,1)) for i in(a,b)];b=b*((m[0]/m[1])**.7)     # stesse tinte in basso
    Y=(1-np.clip(el/alto,0,1))[:,None]*np.ones(L);D=[(az-c+180)%360-180 for c in(90.,270.)]
    I=[prendi(im,np.clip(.5+d/(180+BORDO),0,1)[None]*np.ones((A,1)),Y).astype('f4') for im,d in zip((a,b),D)];o=np.zeros((A,L,3),'f4')
    for s0,s1,g in((0,6,2.),(6,24,5.),(24,96,11.),(96,None,BORDO)):
        w=morbido((90+g/2-np.abs(D[0]))/g).astype('f4')[None,:,None]
        for im,p in zip(I,(w,1-w)):
            f=lambda s:sfoca(im,(s,s,0),mode=('nearest','wrap','nearest'),truncate=3) if s else im
            o+=(f(s0)-(f(s1) if s1 else 0))*p
    k=morbido((el-38)/22)[:,None,None];R=((90-el)/110)[:,None];g=np.radians(az);o=o*(1-k)+prendi(z,np.clip(.5+R*np.sin(g),0,1),np.clip(.5-R*np.cos(g),0,1))*k
    r0=int(np.searchsorted(-el,-.5));riga=sfoca(o[r0-60:r0].mean(0),(170,0),mode=('wrap','nearest'));k=morbido((2.5-el)/2.5)[:,None,None];return np.maximum(o*(1-k)+riga[None]*k,0).astype('f4')
def panorama(f):
    """una foto gia' a 360 gradi (2:1; .png, oppure .npy fatto da exr_npy.py): si tiene dall'orizzonte in su"""
    im=np.load(f) if f.endswith('.npy') else lin(apri(f))
    return prendi(im,(np.arange(L)/L)[None]*np.ones((A,1)),((90-SU+(np.arange(A)+.5)/A*(SU-GIU))/180)[:,None]*np.ones(L),True).astype('f4')
def tramonto(f,a,b,z,alto=70.,sole=0.):
    """la foto a 360 gradi da' luce e sfumature (col chiarore girato a `sole` gradi), con le tinte di un tramonto; sopra vanno le nuvole delle due meta' e dello zenit.
    Dove le due meta' si toccano il cielo resta sereno, con un bordo irregolare"""
    from scipy.ndimage import gaussian_filter as sfoca
    P=panorama(f);Y=P@np.array([.2126,.7152,.0722],'f4');el=(SU-(np.arange(A)+.5)/A*(SU-GIU))[:,None];az=(np.arange(L)+.5)/L*360;fascia=(el[:,0]>3)&(el[:,0]<25)
    chi=sfoca(Y[fascia].mean(0),L/40,mode='wrap').argmax();gira=int(round(sole/360*L))-int(chi);Y=np.roll(Y,gira,1);k0=sfoca(Y,(A/50,L/50),mode=('nearest','wrap'));dett=np.clip(Y/k0,.5,1.6)[...,None]
    luce=np.clip(np.log(k0/k0.min())/np.log(k0.max()/k0.min()),0,1)[...,None]
    tinte=np.array([[0,.62,.27,.22],[7,.60,.27,.25],[16,.42,.27,.34],[28,.24,.25,.42],[45,.13,.17,.39],[65,.085,.095,.31],[90,.07,.07,.27]]);e=np.maximum(el[:,0],0)
    base=np.stack([np.interp(e,tinte[:,0],tinte[:,i]) for i in(1,2,3)],1)[:,None]*(.62+.55*luce);oro=np.array([1.,.52,.17]);q=(luce**1.6)*morbido((34-el)/34)[...,None];base=(base*(1-.85*q)+oro*q*.95)*dett
    R=np.random.default_rng(7);rum=sfoca(R.standard_normal((A,L)),(A/26,L/40),mode=('nearest','wrap'));rum/=rum.std();rum2=sfoca(R.standard_normal((A,L)),(A/90,L/60),mode=('nearest','wrap'));rum+=.5*rum2/rum2.std()
    o=base;Ye=(1-np.clip(el/alto,0,1))*np.ones(L)
    for im,cen in((a,90.),(b,270.)):
        d=(az-cen+180)%360-180;N_=prendi(lin(apri(im)),np.clip(.5+d/202,0,1)[None]*np.ones((A,1)),Ye);M_=N_.max(-1);sat=(M_-N_.min(-1))/np.maximum(M_,1e-4)
        al=morbido((sat-.34)/.34)*morbido((100-np.abs(d)[None]+rum*16)/62)*morbido((52+rum*8-el)/30)*morbido((el-.5)/5)*(.5+.45*morbido((rum+1.1)/1.6));viola=morbido((el-6)/34)[...,None]
        N_=N_*(1+viola*np.array([-.18,.16,.62]))+viola*np.array([.015,.012,.04]);o=o*(1-al[...,None])+N_*al[...,None]
    r=((90-el)/110);g=np.radians(az);Z=prendi(lin(apri(z)),np.clip(.5+r*np.sin(g),0,1),np.clip(.5-r*np.cos(g),0,1));al=morbido((Z[...,0]/np.maximum(Z[...,2],1e-4)-.30)/.55)*morbido((el-34+rum*5)/22)*.8
    return np.maximum(o*(1-al[...,None])+Z*al[...,None],0).astype('f4')
def cupola(raggio):
    """griglia vista da dentro, con sotto un giro che scende sotto il mare"""
    col,el=128,np.r_[GIU,-4,0,np.arange(4,89,4),90.];n=len(el);a=np.linspace(0,2*np.pi,col+1);E=np.radians(el)[:,None];C=np.where(el>=90,0,np.cos(np.radians(el)))[:,None]
    p=np.stack([C*np.sin(a),np.sin(E)*np.ones_like(a),C*np.cos(a)],2)*raggio;uv=np.stack([np.ones((n,1))*np.linspace(0,1,col+1),((SU-el)/(SU-GIU))[:,None]*np.ones(col+1)],2)
    i=np.arange(n*(col+1)).reshape(n,-1);q=np.stack([i[:-1,:-1],i[:-1,1:],i[1:,1:],i[1:,:-1]],2).reshape(-1,4);t=np.concatenate([q[:,[0,1,2]],q[:,[0,2,3]]]);p=p.reshape(-1,3);d=-p/raggio
    t2=np.stack([np.cos(a),0*a,-np.sin(a)],1)[None].repeat(n,0).reshape(-1,3);return dict(p=p.astype('f4'),n=d.astype('f4'),t=t2.astype('f4'),s=np.ones((len(p),1),'f4'),uv=uv.reshape(-1,2).astype('f4'),i=t)
def modello(f,MOD,luce=.16,giro=0.,raggio=3000.):
    T=archivi.tab();libero=lambda p:archivi.h64(p) not in T;assert libero(f'/asset/aeg/aeg596/{N.lower()}.geombnd.dcx') and libero(f'/asset/aet/aet596/{TEX.lower()}.tpf.dcx')
    o=np.load(f);o=np.roll(o,int(round(giro/360*L)),1);e=np.cos(np.radians(SU-(np.arange(A)+.5)/A*(SU-GIU)))[:,None];v=(np.arange(A)+.5)/A*(SU-GIU)<SU-3;Y=(o@np.array([.2126,.7152,.0722]))[v];m=(Y*e[v]).mean()/e[v].mean()
    o=o*(luce/m);print('luminosita: media',round(float(m),3),'->',luce,'; le parti piu chiare (1%)',round(float(np.percentile(o,99)),3))
    o=o/(1+np.maximum(o-.8,0)*.5);o=np.clip(o,0,1);os.makedirs(f'{MOD}/asset/aet/aet596',exist_ok=True);os.makedirs(f'{MOD}/asset/aeg/aeg596',exist_ok=True)
    rng=np.random.default_rng(1)                   # un filo di grana: senza, le sfumature scure fanno le righe
    for l in('','_l'):
        c=o
        while l and c.shape[0]>256:c=tx.meta(c)
        h,w=c.shape[:2];s=tx.srgb(c);s=np.clip(s+rng.uniform(-.5,.5,(h,w,1)),0,255)
        x,mi=tx.dds(s,72 if l else 99);t=bytearray(36)+f'{TEX}_a{l}\0'.encode('utf-16le');t+=bytes(-len(t)%16);struct.pack_into('<II4BI',t,16,len(t),len(x),1 if l else 102,0,mi,0,36);t[:16]=b'TPF\0'+struct.pack('<II4B',len(x),1,0,3,1,0)
        z=bnd.chiudi(bytes(t+x));open(f'{MOD}/asset/aet/aet596/{TEX.lower()}{l}.tpf.dcx','wb').write(z);print(TEX+l,w,h,len(z),flush=True)
    d=archivi.leggi('/asset/aeg/aeg596/aeg596_305.geombnd.dcx');B=bnd.Bnd(d);P=[(TEX,p,i) for p,i in oggetto.pezzi(cupola(raggio))];B.f=[x for x in B.f if x[2].lower().endswith('.flver')];assert len(B.f)==1
    oggetto.MTD='M[A]_NoLight.matxml';oggetto.TESSUTI=[('_a','M_A__NoLight_snp_Texture2D_1_AlbedoMap_0')]
    semplice=next(x[3] for x in bnd.Bnd(archivi.leggi('/asset/aeg/aeg571/aeg571_128.geombnd.dcx')).f if x[2].lower().endswith('.flver'))
    x=B.f[0];x[2]=x[2].replace('AEG596_305',N);x[3]=oggetto.flver(N,P,semplice);x[4]=len(x[3]);r=B.scrivi();assert [y[3] for y in bnd.Bnd(r).f]==[y[3] for y in B.f]
    R=oggetto.triangoli(x[3]);v=np.concatenate([p for _,p,_ in R]);assert sum(len(t) for *_,t in R)==len(cupola(raggio)['i'])-128;z=bnd.chiudi(r);open(f'{MOD}/asset/aeg/aeg596/{N.lower()}.geombnd.dcx','wb').write(z);print(x[2].split('\\')[-1],'da',v.min(0).round(),'a',v.max(0).round(),len(z))
def originale(n):
    import io;from PIL import Image
    d=archivi.leggi(f'/asset/aet/aet596/aet596_{n}.tpf.dcx');o,z=struct.unpack_from('<2I',d,16);return lin(np.asarray(Image.open(io.BytesIO(d[o:o+z])).convert('RGB'),'f4')/255)
def scrivi(nome,o,MOD,lato_basso):
    """o = colore lineare; testata TPF come quelle del gioco, in alta (BC7) e bassa (BC1)"""
    os.makedirs(f'{MOD}/asset/aet/aet596',exist_ok=True);rng=np.random.default_rng(1)
    for l in('','_l'):
        c=o
        while l and c.shape[0]>lato_basso:c=tx.meta(c)
        h,w=c.shape[:2];s=np.clip(tx.srgb(c)+rng.uniform(-.5,.5,(h,w,1)),0,255);x,mi=tx.dds(s,72 if l else 99);t=bytearray(36)+f'{nome}_a{l}\0'.encode('utf-16le');t+=bytes(-len(t)%16)
        struct.pack_into('<II4BI',t,16,len(t),len(x),1 if l else 102,0,mi,0,36);t[:16]=b'TPF\0'+struct.pack('<II4B',len(x),1,0,3,1,0);b=bytes(t+x);z=bnd.chiudi(b);assert archivi.apri(z)==b
        open(f'{MOD}/asset/aet/aet596/{nome.lower()}{l}.tpf.dcx','wb').write(z);print(nome+l,w,h,len(z),flush=True)
def luminoso(o,meta_):
    """porta la luminosita' media a quella voluta senza bruciare le parti chiare"""
    W=np.array([.2126,.7152,.0722],'f4');g=1.;f=lambda g:(lambda x:np.where(x<.6,x,.6+.4*(1-np.exp(-(x-.6)/.4))))(o*g)
    for _ in range(12):g*=meta_/float((f(g)[::4,::4]@W).mean())
    return f(g).astype('f4')
def vero(f,MOD,giro=0.):
    """sulla cupola del gioco (AEG596_403) la riga v e' l'altezza 90*(1-v) e la colonna u gira al contrario"""
    W=np.array([.2126,.7152,.0722]);o=np.load(f);H=2048;el=90*(1-(np.arange(H)+.5)/H);X=((-(np.arange(2*A*2)+.5)/(4*A)*360+giro)%360)/360
    c=prendi(o,X[None]*np.ones((H,1)),((SU-el)/(SU-GIU))[:,None]*np.ones(len(X)),True).astype('f4')
    scrivi('AET596_531',luminoso(c,(originale(531)@W).mean()),MOD,128);scrivi('AET596_530',luminoso(tx.meta(c),(originale(530)@W).mean()),MOD,128)
    v=originale(533);n=2048;fr=np.hypot(*np.meshgrid(np.fft.fftfreq(n)*n,np.fft.fftfreq(n)*n));R=np.random.default_rng(5);z=np.fft.ifft2(np.fft.fft2(R.standard_normal((n,n)))*np.where(fr>0,np.maximum(fr,2.)**-1.75,0)).real;z/=z.std()
    y=(v@W);l=np.clip(y.mean()+z*y.std(),y.min(),y.max())[...,None];k=morbido((z+1.5)/3)[...,None];tinta=np.array([.62,.50,.95])*(1-k)+np.array([1.25,.72,.80])*k;scrivi('AET596_533',np.clip(l*tinta/(tinta@W)[...,None],0,1).astype('f4'),MOD,256)
def mappa(b,centro=(32.,0.,112.)):
    te,S=smonta(b);assert monta(te,S)==b;T={n.decode('utf-16le')[:-1]:x for _,n,x in S};M,P=T['MODEL_PARAM_ST'],T['PARTS_PARAM_ST'];P[:]=[x for x in P if not nome(x).startswith(N)];M[:]=[x for x in M if nome(x)!=N]
    p0,m0=list(P),list(M);assert i_(M[-1],8)==10 and i_(P[-1],12)==13;D=COME[:10];x=bytearray(cambia(cambia(next(x for x in M if nome(x)==D),D,N),D[:6],N[:6]));struct.pack_into('<i',x,12,i_(M[-1],12)+1);struct.pack_into('<i',x,24,1);M.append(bytes(x))
    c=next(x for x in P if nome(x)==COME);x=bytearray(cambia(c,COME,N+'_9000'));assert D.encode('utf-16le') not in x;struct.pack_into('<i',x,8,9000);struct.pack_into('<2i',x,16,i_(P[-1],16)+1,len(M)-1);struct.pack_into('<3i',x,q_(x,96)+4,1,DISEGNO,16777216);x[q_(x,80):q_(x,80)+72]=bytes(72);struct.pack_into('<i',x,q_(x,80)+192,0);struct.pack_into('<9f',x,32,*centro,0,0,0,1,1,1);P.append(bytes(x))
    r=monta(te,S);R={n.decode('utf-16le')[:-1]:x for _,n,x in smonta(r)[1]};P2,M2=R['PARTS_PARAM_ST'],R['MODEL_PARAM_ST'];assert monta(*smonta(r))==r and P2[:-1]==p0 and M2[:-1]==m0 and len({nome(x) for x in P2})==len(P2)
    for x in P2:n=nome(x);assert nome(M2[i_(x,20)]) in(n,n.rsplit('_',1)[0]),n
    return r,f'parti {len(p0)} -> {len(P2)}'
if __name__=='__main__':
    K={a:float(b) for a,b in(x.split('=') for x in sys.argv[2:] if '=' in x)};a=[x for x in sys.argv[2:] if '=' not in x]
    if sys.argv[1]=='immagine':np.save(a[0],immagine(*a[1:4],**K))
    elif sys.argv[1]=='tramonto':np.save(a[0],tramonto(*a[1:5],**K))
    elif sys.argv[1]=='panorama':np.save(a[0],panorama(a[1]))
    elif sys.argv[1]=='modello':modello(a[0],a[1],**K)
    elif sys.argv[1]=='vero':vero(a[0],a[1],**K)
    else:r,t=mappa(archivi.apri(open(a[0],'rb').read()));z=bnd.chiudi(r);open(a[1],'wb').write(z);print(t,len(z))
