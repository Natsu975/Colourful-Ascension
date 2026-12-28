// stesse risposte di Reliquiario (stackCode/stackCanon/isNew) per tutti gli effetti, e per tutte le coppie degli effetti ottenibili
const fs=require('fs'),cp=require('child_process');const P=(process.env.RELIQUIARIO||'.')+'/';const J=f=>JSON.parse(fs.readFileSync(P+f));const D=Object.assign({},J('data.json'),J('daybreak.json'));
const code=e=>((D.stack||{})[e]||['y'])[0],canon=e=>{const s=(D.stack||{})[e],t=s&&s.find(x=>typeof x==='string'&&x[0]==='=');return t?t.slice(1):String(e);},grp=e=>code(e)==='f'&&D.stack[e][1][0]!=='='?D.stack[e][1]:null;
const E=Object.keys(D.effects),R={};cp.execFileSync('./prova_somme.exe',{input:E.join('\n')}).toString().trim().split(/\r?\n/).forEach(l=>{const v=l.split(' ');R[v[0]]=v;});let ko=0,cp2=0;
for(const e of E){const r=R[e];if(!r||+r[1]!==(D.newE.includes(+e)?1:0)||r[2]!==code(e))ko++;}
const S=E.filter(e=>D.stack[e]);for(const a of S)for(const b of S){const js=grp(a)||grp(b)?grp(a)===grp(b):canon(a)===canon(b);if(js!==(R[a][3]===R[b][3]))ko++;cp2++;}
console.log('effetti',E.length,'coppie',cp2,'di Daybreak',E.filter(e=>R[e][1]==='1').length,'errori',ko);
