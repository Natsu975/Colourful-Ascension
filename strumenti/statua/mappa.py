"""Aggiunge un oggetto a una mappa del gioco e, se serve, un punto d'azione copiato da un altro (stesso dialogo).
python di ComfyUI, -X utf8: mappa.py IMPOSTAZIONI.json MOD [mappa=file aperto]     -> MOD/map/mapstudio/MAPPA.msb.dcx
Niente cambia numero: il modello e l'oggetto vanno in fondo, il punto prende il posto di un personaggio invisibile che nessuno usa.
elenco: mappa.py elenco MAPPA [filtro]  -> personaggi con posto, numero, dialogo; segna quelli liberi (numero 0, dialogo 0)."""
import sys,os,json,struct
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import archivi,bnd
i_=lambda x,o:struct.unpack_from('<i',x,o)[0];q_=lambda x,o:struct.unpack_from('<q',x,o)[0]
nome=lambda x:x[q_(x,0):].decode('utf-16le','ignore').split('\0')[0]
def smonta(b):
    q,S=16,[]
    while q:
        v,c,no=struct.unpack_from('<iiq',b,q);of=struct.unpack_from('<%dq'%c,b,q+16);e=no
        while b[e:e+2]!=b'\0\0':e+=2
        S.append((v,b[no:e+2],of[:-1],q));q=of[-1]
    return b[:16],[[v,n,[b[x:y] for x,y in zip(of,[*of[1:],S[k+1][3] if k+1<len(S) else len(b)])]] for k,(v,n,of,_) in enumerate(S)]
def monta(testa,S):
    o,prec=bytearray(testa),None
    for v,n,voci in S:
        o+=bytes(-len(o)%8);q=len(o)
        if prec is not None:struct.pack_into('<q',o,prec,q)
        o+=struct.pack('<iiq',v,len(voci)+1,q+16+8*(len(voci)+1));tab=len(o);o+=bytes(8*(len(voci)+1))+n;o+=bytes(-len(o)%8)
        for k,x in enumerate(voci):struct.pack_into('<q',o,tab+8*k,len(o));o+=x
        prec=tab+8*len(voci)
    return bytes(o)
def sezioni(b):
    t,S=smonta(b);return S,{n.decode('utf-16le')[:-1]:v for _,n,v in S}
def cambia(x,a,b):
    a,b=a.encode('utf-16le'),b.encode('utf-16le');assert len(a)==len(b) and a in x,'nomi di lunghezza diversa';return x.replace(a,b)
def aggiungi(b,I):
    te,S=smonta(b);assert monta(te,S)==b,'la mappa rimontata non e uguale';T={n.decode('utf-16le')[:-1]:v for _,n,v in S};M,P=T['MODEL_PARAM_ST'],T['PARTS_PARAM_ST'];prima=list(P);mod=list(M)
    pn={nome(x):k for k,x in enumerate(P)};mn={nome(x):k for k,x in enumerate(M)};num={i_(x,q_(x,96)) for x in P}
    O=I.get('oggetto')
    if O:
        N,D,C=O['modello'],O['modello_come'],O['parte_come'];assert N not in mn,'modello gia nella mappa';assert i_(M[-1],8)==10 and i_(P[-1],12)==13
        m=bytearray(cambia(cambia(M[mn[D]],D,N),D[:6]+'\\'+D,N[:6]+'\\'+N) if D[:6]!=N[:6] else cambia(M[mn[D]],D,N));struct.pack_into('<i',m,12,i_(M[-1],12)+1);struct.pack_into('<i',m,24,1)
        y=P[pn[C]];a=C[:10];x=bytearray(cambia(cambia(y,C,N+'_9000'),a,N) if a.encode('utf-16le') in cambia(y,C,N+'_9000') else cambia(y,C,N+'_9000'));struct.pack_into('<i',x,8,9000);struct.pack_into('<2i',x,16,i_(P[-1],16)+1,len(M));s=O.get('scala',1.);struct.pack_into('<9f',x,32,*O['pos'],0,O.get('giro',0),0,s,s,s);struct.pack_into('<i',x,q_(x,96),O.get('numero',0));M.append(bytes(m));P.append(bytes(x))
    A=I.get('punto')
    if A:
        k=pn[A['posto']];v=P[k];assert i_(v,q_(v,96))==0 and i_(v,q_(v,104)+16)==0,A['posto']+' e usato';assert A['numero'] not in num,'numero gia usato'
        da=P[pn[A['azione_da']]];x=bytearray(cambia(P[pn[A['come']]],A['come'],A['posto']));assert i_(x,20)==i_(v,20),'modelli diversi'
        x[8:12]=v[8:12];x[16:20]=v[16:20];struct.pack_into('<6f',x,32,*A['pos'],0,A.get('giro',0),0);struct.pack_into('<i',x,q_(x,96),A['numero']);o,p=q_(x,104),q_(da,104);x[o+8:o+20]=da[p+8:p+20];P[k]=bytes(x)
    r=monta(te,S);_,T2=sezioni(r);P2,M2=T2['PARTS_PARAM_ST'],T2['MODEL_PARAM_ST'];assert monta(*smonta(r))==r
    diversi=[nome(y) for x,y in zip(prima,P2) if x!=y];assert diversi==([A['posto']] if A else []) and M2[:len(mod)]==mod,'e cambiato altro';assert len({nome(x) for x in P2})==len(P2)
    for x in P2:n=nome(x);assert nome(M2[i_(x,20)]) in(n,n.rsplit('_',1)[0]),n
    return r,f'parti {len(prima)} -> {len(P2)}, modelli {len(mod)} -> {len(M2)}, cambiate {diversi}'
if __name__=='__main__':
    if sys.argv[1]=='elenco':
        f=sys.argv[3] if len(sys.argv)>3 else ''
        for x in sezioni(archivi.leggi(f'/map/mapstudio/{sys.argv[2]}.msb.dcx'))[1]['PARTS_PARAM_ST']:
            if i_(x,12)==2 and f in nome(x):t=q_(x,104);e,d=i_(x,q_(x,96)),i_(x,t+16);print(nome(x),[round(v,1) for v in struct.unpack_from('<3f',x,32)],'numero',e,'dialogo',d,'' if e or d else 'LIBERO')
        sys.exit()
    I=json.load(open(sys.argv[1],encoding='utf-8'));K=dict(a.split('=',1) for a in sys.argv[3:]);b=open(K['mappa'],'rb').read() if 'mappa' in K else archivi.leggi(f"/map/mapstudio/{I['mappa']}.msb.dcx")
    r,t=aggiungi(b,I);p=f"{sys.argv[2]}/map/mapstudio/{I['mappa']}.msb.dcx";os.makedirs(os.path.dirname(p),exist_ok=True);z=bnd.chiudi(r);open(p,'wb').write(z);print(p,len(z),t)
