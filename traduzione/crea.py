"""Crea i testi in italiano partendo da traduzione.json.

  python crea.py <cartella Daybreak> <cartella di uscita>

Prima imposta NIGHTREIGN_GAME con la cartella Game di Nightreign.
Legge i testi inglesi di Daybreak e quelli italiani gia' installati; scrive solo nella cartella di uscita."""
import sys,os,json,re,hashlib,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import nr
sys.stdout.reconfigure(encoding="utf-8")
QUI=os.path.dirname(os.path.abspath(__file__))
# testi inglesi di Daybreak 2.1.9 Hotfix-1: con un'altra versione la traduzione va aggiornata prima
MD5={"item_dlc01.msgbnd.dcx":"3a24593ea8d84465e3e599adda27a511","menu_dlc01.msgbnd.dcx":"3078c80a4b001dfbf53f2a2dcb3d0b1e"}
segni=lambda s:sorted(re.findall(r"<(?![A-Z ]+>)[^>]+>|%\w|https?://\S+",s))
def main(day,out):
    T=json.load(open(os.path.join(QUI,"traduzione.json"),encoding="utf-8")); male=[e for e,t in T.items() if segni(e)!=segni(t)]
    for e in male: print("SEGNI DIVERSI:",repr(e[:80]),"->",repr(T[e][:80]))
    if male: sys.exit("correggi i segni <...> prima di creare i file")
    en=os.path.join(day,"mod","msg","engus"); it=os.path.join(day,"Italiano e reliquie","testi","msg","itait")
    if os.path.abspath(out)==os.path.abspath(it): sys.exit("scegli un'altra cartella di uscita")
    pronti={}; usati=set(); c=collections.Counter()
    for n,h in MD5.items():
        if hashlib.md5(open(os.path.join(en,n),"rb").read()).hexdigest()!=h: sys.exit(n+": non e' Daybreak 2.1.9 Hotfix-1")
        _,_,M=nr.load(os.path.join(en,n)); b,hd,I=nr.load(os.path.join(it,n)); posti=json.load(open(os.path.join(QUI,"posti.json"),encoding="utf-8"))[n]; new={}
        for f,ks in posti.items():
            f=int(f); r=dict(I[f][1])
            for k in ks:
                e=M[f][1][k]; usati.add(e); c["cambiati" if r.get(k)!=T[e] else "uguali"]+=1; r[k]=T[e]
            new[f]=nr.refmg(r)
        x=nr.rebnd(b,new); d=nr.dcx(x,hd); assert nr.undcx(d)[0]==x; pronti[n]=d
    os.makedirs(out,exist_ok=True)
    for n,d in pronti.items(): open(os.path.join(out,n),"wb").write(d); print("scritto",n,len(d))
    print("testi:",len(T),"| posti",dict(c),"| mai usati",len(set(T)-usati))
if __name__=="__main__":
    if len(sys.argv)!=3: sys.exit(__doc__)
    main(*sys.argv[1:])
