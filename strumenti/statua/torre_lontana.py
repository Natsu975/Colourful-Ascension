"""Mette nel mare attorno alla Tavola Rotonda una copia della torre della Boss Rush, da guardare da lontano.
python di ComfyUI, -X utf8: torre_lontana.py MAPPA.msb.dcx|originale USCITA.msb.dcx da=X,Z [verso=X,Z | gradi=G] [lontana=250] [alta=-15] [giro=0] [intera=1]
Senza intera=1 solo i pezzi che da fuori si vedono (torre_visibili.txt: modello e quali delle sue copie).
da: il punto da cui si guarda (F9, Posizione 1); verso: un punto nella direzione in cui si guarda; gradi: 0 verso +Z, 90 verso +X
lontana: metri dal punto al centro della torre; alta: a che altezza sta il suo pavimento (il mare e' circa a -20)
I pezzi sono del gioco: si aggiungono solo righe in fondo alla mappa. Si puo' rilanciare: la torre di prima viene tolta."""
import sys,os,struct,math,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import archivi,bnd
from mappa import smonta,monta,nome,cambia,i_,q_
MAPPA,VERA,CENTRO='m10_00_00_00','m60_45_36_40',(-47.898,-590.021,90.442)
# una roccia del mare, che il gioco mostra gia' da lontano: le righe nuove sono copie della sua
COME='AEG574_231_3003'
# come la torre vera si fa disegnare (ombre e riflessi): tutti i suoi pezzi hanno questo valore
DISEGNO=16777216
# riga di PARTS_DRAW_PARAM: senza, i pezzi della torre spariscono oltre 170-200 metri. Con questa (la usano gli scogli lontani del gioco) non spariscono mai
# e tengono sempre il modello e le texture migliori. Vale solo con l'interruttore a q96+4 acceso
DISTANZA=2060
def dentro(n):return n.startswith('AEG361_')
def gira(x,z,g):
    a=math.radians(g);return x*math.cos(a)+z*math.sin(a),-x*math.sin(a)+z*math.cos(a)
def pezzi(vera):
    """I pezzi della torre vera, col centro del primo pavimento nell'origine, e sotto un altro giro di muri che finisce in acqua."""
    r=[]
    for x in vera:
        p=struct.unpack_from('<9f',x,32);q=[p[k]-CENTRO[k] for k in range(3)];n=nome(x)
        if i_(x,12)==13 and dentro(n) and -20<q[1]<135 and math.hypot(q[0],q[2])<80:r.append((n[:10],q,p[3:6],p[6:9]));assert i_(x,q_(x,96)+12)==DISEGNO
    assert len(r)>100,len(r)
    r+=[(n,[q[0],q[1]-119,q[2]],a,s) for n,q,a,s in r if n=='AEG361_520']
    lato=next(p for p in r if p[0]=='AEG361_503' and abs(p[1][1])<2)
    for k in range(5):
        x,z=gira(lato[1][0],lato[1][2],72*k);r.append((lato[0],[x,lato[1][1]-33.8,z],(lato[2][0],lato[2][1]+72*k,lato[2][2]),lato[3]))
    return r
def visibili(Z):
    f=os.path.join(os.path.dirname(os.path.abspath(__file__)),'torre_visibili.txt');V={r.split()[0]:{*map(int,r.split()[1:])} for r in open(f) if r.strip()};c,r=collections.Counter(),[]
    for p in Z:
        if c[p[0]] in V.get(p[0],()):r.append(p)
        c[p[0]]+=1
    assert len(r)==sum(map(len,V.values()));return r
def aggiungi(b,v,centro,alta,giro,intera=False):
    te,S=smonta(b);assert monta(te,S)==b,'la mappa rimontata non e uguale'
    T={n.decode('utf-16le')[:-1]:x for _,n,x in S};M,P=T['MODEL_PARAM_ST'],T['PARTS_PARAM_ST']
    P[:]=[x for x in P if not dentro(nome(x))];M[:]=[x for x in M if not dentro(nome(x))]
    prima,modelli=list(P),list(M);assert i_(M[-1],8)==10 and i_(P[-1],12)==13
    V={n.decode('utf-16le')[:-1]:x for _,n,x in smonta(v)[1]};gm={nome(x):x for x in V['MODEL_PARAM_ST']};Z=pezzi(V['PARTS_PARAM_ST']);Z=sorted(Z if intera else visibili(Z),key=lambda p:p[0])
    dove={};conto=collections.Counter(p[0] for p in Z)
    for n in sorted(conto):
        x=bytearray(gm[n]);struct.pack_into('<i',x,12,i_(M[-1],12)+1);struct.pack_into('<i',x,24,conto[n]);dove[n]=len(M);M.append(bytes(x))
    come,k=next(x for x in P if nome(x)==COME),collections.Counter();assert i_(come,q_(come,96))==0
    for n,q,a,s in Z:
        m=f'{n}_{7000+k[n]}';x=bytearray(cambia(come,COME,m));X,W=gira(q[0],q[2],giro)
        struct.pack_into('<i',x,8,7000+k[n]);k[n]+=1;struct.pack_into('<2i',x,16,i_(P[-1],16)+1,dove[n])
        struct.pack_into('<3i',x,q_(x,96)+4,1,DISTANZA,DISEGNO);x[q_(x,80):q_(x,80)+72]=bytes(72);struct.pack_into('<i',x,q_(x,80)+192,0);   # nessuna zona, e spento il campo che ne chiede una (q80+192): si vede da ovunque
        struct.pack_into('<9f',x,32,centro[0]+X,alta+q[1],centro[1]+W,a[0],a[1]+giro,a[2],*s);P.append(bytes(x))
    r=monta(te,S);R={n.decode('utf-16le')[:-1]:x for _,n,x in smonta(r)[1]};P2,M2=R['PARTS_PARAM_ST'],R['MODEL_PARAM_ST']
    assert monta(*smonta(r))==r and P2[:len(prima)]==prima and M2[:len(modelli)]==modelli,'e cambiato altro'
    assert len({nome(x) for x in P2})==len(P2) and len({nome(x) for x in M2})==len(M2)
    assert all(struct.unpack_from('<3i',x,q_(x,96)+4)==(1,DISTANZA,DISEGNO) and not any(x[q_(x,80):q_(x,80)+196]) for x in P2 if dentro(nome(x)))
    for x in P2:n=nome(x);assert nome(M2[i_(x,20)]) in(n,n.rsplit('_',1)[0]),n
    return r,f'parti {len(prima)} -> {len(P2)}, modelli {len(modelli)} -> {len(M2)}'
if __name__=='__main__':
    K=dict(a.split('=',1) for a in sys.argv[3:]);due=lambda s:[float(t) for t in s.split(',')]
    da=due(K['da']);g=math.radians(float(K['gradi'])) if 'gradi' in K else math.atan2(*[a-b for a,b in zip(due(K['verso']),da)])
    L=float(K.get('lontana',250));c=(da[0]+L*math.sin(g),da[1]+L*math.cos(g))
    b=archivi.leggi(f'/map/mapstudio/{MAPPA}.msb.dcx') if sys.argv[1]=='originale' else archivi.apri(open(sys.argv[1],'rb').read())
    r,t=aggiungi(b,archivi.leggi(f'/map/mapstudio/{VERA}.msb.dcx'),c,float(K.get('alta',-15)),float(K.get('giro',0)),K.get('intera')=='1')
    z=bnd.chiudi(r);open(sys.argv[2],'wb').write(z);print(f'centro {c[0]:.1f}, {c[1]:.1f}, direzione {math.degrees(g):.0f} gradi;',t,len(z))
