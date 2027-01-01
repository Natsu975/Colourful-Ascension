"""Texture del gioco (TPF): colore BC1, normali BC7. Il verde delle normali e' girato e il blu e' il lucido."""
import struct,numpy as np
bl=lambda a:a.reshape(a.shape[0]//4,4,a.shape[1]//4,4,-1).swapaxes(1,2).reshape(-1,16,a.shape[2] if a.ndim>2 else 1).astype('f4')
def asse(b):
    m=b.mean(1,keepdims=True);c=b-m;C=np.einsum('bij,bik->bjk',c,c);v=np.ones((len(b),b.shape[2]),'f4')+np.arange(b.shape[2])*.01
    for _ in range(6):v=np.einsum('bij,bj->bi',C,v)+1e-6;v/=np.linalg.norm(v,axis=1,keepdims=True)
    p=(c*v[:,None]).sum(2);m=m[:,0];return m+v*p.min(1,keepdims=True),m+v*p.max(1,keepdims=True)
def vicino(b,pal):return ((b[:,:,None]-pal[:,None])**2).sum(3).argmin(2)
def bc1(a):
    b=bl(a);l,h=asse(b);q=lambda c:(lambda r:(r[:,0]<<11)|(r[:,1]<<5)|r[:,2])(np.clip(np.rint(c/255*[31,63,31]),0,[31,63,31]).astype('u4'))
    A,B=q(h),q(l);A,B=np.maximum(A,B),np.minimum(A,B);e=lambda c:np.stack([(c>>11)*255/31,(c>>5&63)*255/63,(c&31)*255/31],1).astype('f4')
    x,y=e(A),e(B);i=vicino(b,np.stack([x,y,(2*x+y)/3,(x+2*y)/3],1));i[A==B]=0
    return np.stack([A|B<<16,(i.astype('u4')<<(2*np.arange(16,dtype='u4'))).sum(1).astype('u4')],1).astype('<u4').tobytes()
def bc4(a):
    b=bl(a)[:,:,0];h,l=b.max(1),b.min(1);h=np.rint(h);l=np.rint(l);p=np.stack([h,l]+[((7-k)*h+k*l)/7 for k in range(1,7)],1);i=np.abs(b[:,:,None]-p[:,None]).argmin(2);i[h==l]=0
    w=h.astype('u8')|l.astype('u8')<<np.uint64(8)
    for k in range(16):w|=i[:,k].astype('u8')<<np.uint64(16+3*k)
    return w.astype('<u8').tobytes()
def bc7(a):
    a=np.dstack([a,np.full(a.shape[:2],255.)]);b=bl(a);l,h=asse(b)
    def q(c):
        R=[(np.clip(np.rint((c-p)/2),0,127).astype('u8'),p) for p in(0,1)];E=[((r*2+p-c)**2).sum(1) for r,p in R];p=(E[1]<E[0]);return np.where(p[:,None],R[1][0],R[0][0]),p.astype('u8')
    (A,pa),(B,pb)=q(l),q(h);W=np.array([0,4,9,13,17,21,26,30,34,38,43,47,51,55,60,64])/64
    x,y=(A*2+pa[:,None]).astype('f4'),(B*2+pb[:,None]).astype('f4');i=vicino(b,x[:,None]*(1-W[None,:,None])+y[:,None]*W[None,:,None]).astype('u8')
    s=i[:,0]>7;i[s]=15-i[s];A[s],B[s]=B[s].copy(),A[s].copy();pa[s],pb[s]=pb[s].copy(),pa[s].copy()
    u=np.uint64;lo=np.full(len(b),64,'u8')
    for c in range(4):lo|=A[:,c]<<u(7+14*c)|B[:,c]<<u(14+14*c)
    lo|=pa<<u(63);hi=pb|i[:,0]<<u(1)
    for k in range(1,16):hi|=i[:,k]<<u(4*k)
    return np.stack([lo,hi],1).astype('<u8').tobytes()
def dds(a,tipo):
    """tipo 72 = BC1 sRGB, 98 = BC7"""
    cod,pb=((bc1,8) if tipo==72 else (bc7,16));H,W=a.shape[:2];out=[];mip=0;a=a.astype('f4')
    while True:
        y,x=a.shape[:2];out.append(cod(np.pad(a,((0,-y%4),(0,-x%4),(0,0)),'edge')));mip+=1
        if y==1 and x==1:break
        a=(a[::2]+a[1::2])/2 if y>1 else a;a=(a[:,::2]+a[:,1::2])/2 if x>1 else a
    h=b'DDS '+struct.pack('<7I',124,0xa1007,H,W,W//4*(H//4)*pb,1,mip)+bytes(44)+struct.pack('<2I4s5I',32,4,b'DX10',0,0,0,0,0)+struct.pack('<5I',0x401008,0,0,0,0)+struct.pack('<5I',tipo,3,0,1,0);assert len(h)==148;return h+b''.join(out),mip
def srgb(c):c=np.clip(c,0,1);return np.where(c<=.0031308,c*12.92,1.055*c**(1/2.4)-.055)*255
def meta(a):a=(a[::2]+a[1::2])/2;return (a[:,::2]+a[:,1::2])/2
def tpf(nome,z,bassa,lucido=.25):
    """z: colore (lineare), normale (0-1, verde in su), ombra"""
    c=z['colore']*(.35+.65*np.clip(z['ombra']*1.35,0,1));n=z['normale'].copy();vuoto=n.sum(2)<.05;n[vuoto]=(.5,.5,1);n=np.dstack([n[...,0],1-n[...,1],np.full(n.shape[:2],lucido)])*255
    while bassa and c.shape[0]>128:c,n=meta(c),meta(n)
    E=[(f'{nome}_a'+'_l'*bassa,*dds(srgb(c),72),0),(f'{nome}_n'+'_l'*bassa,*dds(n,98),106)];t=bytearray(16+20*len(E));d=bytearray()
    for k,(a,x,m,f) in enumerate(E):struct.pack_into('<I',t,16+20*k+12,len(t));t+=(a+'\0').encode('utf-16le')
    t+=bytes(-len(t)%16)
    for k,(a,x,m,f) in enumerate(E):d+=bytes(-len(d)%16);struct.pack_into('<II4B',t,16+20*k,len(t)+len(d),len(x),f,0,m,0);d+=x
    t[:16]=b'TPF\0'+struct.pack('<II4B',len(d),len(E),0,3,1,0);return bytes(t+d)
