# ridisegna il file grafico leggendolo da zero: controlla forme, posizioni e testi
import sys,struct
sys.argv=[sys.argv[0],sys.argv[1],sys.argv[2]];b=open(sys.argv[1],'rb').read()
class B:
    def __init__(s,d):s.d=d;s.p=0
    def u(s,n):
        v=0
        for _ in range(n):v=v<<1|(s.d[s.p>>3]>>(7-(s.p&7))&1);s.p+=1
        return v
    def i(s,n):
        v=s.u(n);return v-(1<<n) if n and v>>(n-1) else v
    def al(s):s.p=(s.p+7)&~7;return s.p>>3
def mat(d):
    r=B(d);sx=sy=1
    if r.u(1):n=r.u(5);sx=r.i(n)/65536;sy=r.i(n)/65536
    if r.u(1):n=r.u(5);r.i(n);r.i(n)
    n=r.u(5);x=r.i(n)/20;y=r.i(n)/20;return (sx,sy,x,y),r.al()
def rect(d):
    r=B(d);n=r.u(5);v=[r.i(n)/20 for _ in range(4)];return v,r.al()
C={}
def leggi(p,fine,L):
    while p<fine:
        h,=struct.unpack('<H',b[p:p+2]);p+=2;c=h>>6;l=h&63
        if l==63:l,=struct.unpack('<I',b[p:p+4]);p+=4
        d=b[p:p+l]
        if c==39:
            i,=struct.unpack('<H',d[:2]);M=[];leggi(p+4,p+l,M);C[i]=('s',M)
        elif c==32:
            i,=struct.unpack('<H',d[:2]);_,k=rect(d[2:]);o=2+k;n=d[o];o+=1;F=[]
            if n<255 and i>100:
                for _ in range(n):assert d[o]==0;F.append(tuple(d[o+1:o+5]));o+=5
                assert d[o]==0;o+=1;r=B(d[o:]);nf=r.u(4);r.u(4);x=y=0;P=[];cur=None;f=None
                while 1:
                    if r.u(1)==0:
                        fl=r.u(5)
                        if fl==0:break
                        if fl&1:n=r.u(5);x=r.i(n);y=r.i(n)
                        if fl&2:r.u(nf)
                        if fl&4:f=r.u(nf)
                        cur=[(x/20,y/20)];P.append((F[f-1],cur))
                    else:
                        assert r.u(1);n=r.u(4)+2
                        if r.u(1):x+=r.i(n);y+=r.i(n)
                        elif r.u(1):y+=r.i(n)
                        else:x+=r.i(n)
                        cur.append((x/20,y/20))
                for _,q in P:assert q[0]==q[-1],'forma aperta'
                C[i]=('f',P)
        elif c==37:
            i,=struct.unpack('<H',d[:2]);R,_=rect(d[2:]);import re;h_=re.findall(rb'size="(\d+)".*?>([^<]*(?:<br>[^<]*)?)</font',d);al=re.findall(rb'align="(\w+)"',d);C[i]=('t',R,int(h_[0][0]),h_[0][1].decode().replace('<br>','\n'),al[0].decode())
        elif c in(26,70):
            f=d[0];o=1+(c==70);dp,=struct.unpack('<H',d[o:o+2]);o+=2
            if f&2 and not f&1:
                ch,=struct.unpack('<H',d[o:o+2]);o+=2;m=(1,1,0,0)
                if f&4:m,k=mat(d[o:]);o+=k
                L.append((dp,ch,m))
        elif c==1009:i,_,_,w_,h_=struct.unpack('<HHHHH',d[:10]);C[i]=('i',w_,h_)
        p+=l
        if c==0:break
nb=b[8]>>3;R=[];leggi(8+(5+4*nb+7)//8+4,len(b),R)
O=[]
def dis(ch,sx,sy,x,y):
    k=C.get(ch)
    if not k:return
    if k[0]=='s':
        for dp,c,(a,e,u,v) in sorted(k[1]):dis(c,sx*a,sy*e,x+u*sx,y+v*sy)
    elif k[0]=='f':
        for col,P in k[1]:
            X=[p[0]*sx+x for p in P];Y=[p[1]*sy+y for p in P];O.append(f'<rect x="{min(X)}" y="{min(Y)}" width="{max(X)-min(X)}" height="{max(Y)-min(Y)}" fill="rgb{col[:3]}" fill-opacity="{col[3]/255}" shape-rendering="crispEdges"/>')
    elif k[0]=='t':
        c=k[4]=='center';q=x+(k[1][1]/2 if c else 2)
        for j,r in enumerate(k[3].split('\n')):O.append(f'<text x="{q}" y="{y+k[2]*(1+j*1.2)}" font-size="{k[2]}" font-family="Georgia" fill="#c4c9ce" text-anchor="{"middle" if c else "start"}">{r}</text>')
    elif k[0]=='i':
        a,b_=sorted((x,x+sx*k[1]));c,d=sorted((y,y+sy*k[2]))
        if b_-a<400:O.append(f'<rect x="{a}" y="{c}" width="{b_-a}" height="{d-c}" fill="none" stroke="#3c5082"/>')
for dp,c,(a,e,u,v) in sorted(R):dis(c,a,e,u,v)
open(sys.argv[2],'w',encoding='utf-8').write('<body style="margin:0;background:#141828"><svg viewBox="0 200 900 810" width="900" height="810" xmlns="http://www.w3.org/2000/svg">'+''.join(O)+'</svg>');print('ok',len(C),len(O))
