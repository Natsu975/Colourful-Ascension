"""Triangoli di un FLVER del gioco, e giro degli oggetti di una mappa."""
import struct,numpy as np
def testo(x,o):
    e=o
    while x[e:e+2]!=b'\0\0':e+=2
    return x[o:e].decode('utf-16le')
def triangoli(x):
    """primo livello: [(materiale, punti, indici)]"""
    U=lambda f,o:struct.unpack_from('<'+f,x,o);do,_,nd,nm,nb,ns,nv=U('7I',0xc);nf,nl=U('2I',0x50)
    o=0x80+64*nd;M=[testo(x,U('I',o+32*k)[0])+'|'+testo(x,U('I',o+32*k+4)[0]).split('\\')[-1] for k in range(nm)];o+=32*nm+128*nb;SS=[U('12I',o+48*k) for k in range(ns)];o+=48*ns
    fs=[U('IBBHIII',o+32*k) for k in range(nf)];o+=32*nf;V=[U('8I',o+32*k) for k in range(nv)];o+=32*nv
    L=[[U('5I',U('4I',o+16*k)[3]+20*j) for j in range(U('I',o+16*k)[0])] for k in range(nl)];R=[]
    for m in SS:
        b=l=None
        for i in U(f'{m[10]}I',m[11]):
            l=next((l for l in L[V[i][1]] if l[3]==0),None)
            if l:b=V[i];break
        f=next((fs[i] for i in U(f'{m[8]}I',m[9]) if fs[i][0]==0),None)
        if not l or not f:continue
        n=b[3];p=np.ndarray((n,3),'<f4',x,do+b[7]+l[1],(b[2],4)).copy();g=np.frombuffer(x,'<u4' if f[6]==4*f[4] else '<u2',f[4],do+f[5]).astype('i8')
        if f[1]==1:
            t=np.stack([g[:-2],g[1:-1],g[2:]],1);t[1::2]=t[1::2,::-1].copy();t=t[(t[:,0]!=t[:,1])&(t[:,1]!=t[:,2])&(t[:,0]!=t[:,2])&(t.max(1)<n)]
        else:t=g[:len(g)//3*3].reshape(-1,3)
        if len(t) and t.max()<n:R.append((M[m[1]],p,t))
    return R
def gira(g):
    a,b,c=np.radians(g);X=np.array([[1,0,0],[0,np.cos(a),np.sin(a)],[0,-np.sin(a),np.cos(a)]]);Y=np.array([[np.cos(b),0,-np.sin(b)],[0,1,0],[np.sin(b),0,np.cos(b)]]);Z=np.array([[np.cos(c),np.sin(c),0],[-np.sin(c),np.cos(c),0],[0,0,1]]);return X@Z@Y
