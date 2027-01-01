"""Tutto insieme: cuoce i pezzi, crea l'oggetto del gioco e lo mette nella mappa col suo punto d'azione.
python di ComfyUI, -X utf8: porta.py impostazioni/NOME.json CARTELLA_MOD [salta=cuoci]      (2 minuti, niente scheda video)
La cartella MOD deve essere una prova o quella della mod, mai i file del gioco. Se la mappa c'e' gia' nella MOD fermati: vanno uniti i cambiamenti."""
import sys,os,json,subprocess as sp
Q=os.path.dirname(os.path.abspath(__file__));F,MOD=sys.argv[1:3];I=json.load(open(F,encoding='utf-8'));L=os.path.expandvars(I['lavoro']);os.makedirs(L,exist_ok=True)
if 'salta=cuoci' not in sys.argv:
    B=sorted(__import__('glob').glob('C:/Program Files/Blender Foundation/*/blender.exe'))[-1]
    if I.get('pieno'):                                                     # forme piene, senza buchi: per cuocere e per la collisione vera
        sp.run([B,'-b',os.path.expandvars(I['blend']),'--python',Q+'/esce.py','--',L],stdout=sp.DEVNULL,check=True)
        for p in [sp.Popen([sys.executable,'-X','utf8',Q+'/pieno.py','+'.join(f'{L}/{o}.npz' for o in k['oggetti']),f'{L}/{n}.npz',f"passo={k.get('passo',.005)}",f"chiudi={k.get('chiudi',.012)}"]) for n,k in I['pieno'].items()]:
            if p.wait():sys.exit('pieno non riuscito')
    P=[sp.Popen([B,'-b',os.path.expandvars(I['blend']),'--python',Q+'/cuoci.py','--',F,k,L],stdout=sp.PIPE,stderr=sp.STDOUT,text=True,encoding='utf-8',errors='replace') for k in I['cuoci']]
    for p in P:
        t=p.communicate()[0];print('\n'.join(r for r in t.split('\n') if r.startswith(('cotto','fatto','Error','Traceback')) or 'Error' in r))
        if 'fatto' not in t:sys.exit('cottura non riuscita')
for a in(['oggetto.py',F,MOD,L],['mappa.py',F,MOD]):
    if sp.run([sys.executable,'-X','utf8',f'{Q}/{a[0]}',*a[1:]]).returncode:sys.exit(a[0]+' non riuscito')
