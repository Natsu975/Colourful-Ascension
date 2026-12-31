//! Trova nel gioco la reliquia scelta nel menu e ne cambia gli effetti. Stesso metodo e stessi controlli di
//! `reliquie/pannello/memoria.cpp`; in piu' si sa gia' qual e' il menu aperto, quindi l'elenco si cerca prima li'.
use crate::{gioco::*, reliquie::{dati, quanti, Buff}};
use std::{
    collections::HashSet,
    ffi::c_void,
    sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Mutex},
};
use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Memory::*, Threading::GetCurrentProcess};

const T_GRIGLIA: usize = 0x2be4990;
const T_ORIGINALE: usize = 0x2c321d0;
/// Una reliquia nell'elenco del menu.
const PASSO: usize = 0x1e8;
const PEZZO: usize = 8 << 20;
const CODA: usize = 0x200;
const FILI: usize = 4;
/// Quanto e' grande al massimo la finestra del menu delle reliquie.
const MENU: usize = 0x6000;

#[derive(Clone, Debug, PartialEq)]
pub struct Trovata {
    pub codice: u32,
    pub id: u32,
    pub b: Buff,
    originali: Vec<usize>,
}
fn copia(a: usize, d: &mut [u8]) -> usize {
    let mut l = 0;
    let _ = unsafe { ReadProcessMemory(GetCurrentProcess(), a as _, d.as_mut_ptr() as _, d.len(), Some(&mut l)) };
    l
}
fn u32_a(d: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(d[i..i + 4].try_into().unwrap())
}
fn u64_a(d: &[u8], i: usize) -> usize {
    u64::from_le_bytes(d[i..i + 8].try_into().unwrap()) as usize
}
/// 0xc08 e il posto nella tabella del gioco (16 bit). I sette bit in mezzo crescono ogni volta che il gioco ricarica
/// l'inventario, per esempio tornando da una spedizione in gruppo: 0xc080..., 0xc081..., fino a 0xc0ff...
fn codice_buono(c: u32) -> bool {
    c & 0xff80_0000 == 0xc080_0000
}
/// L'oggetto vero: codice, tipo ed effetti.
fn originale(a: usize) -> Option<(u32, u32, Buff)> {
    let mut d = [0u8; 80];
    if copia(a, &mut d) != 80 || u64_a(&d, 0) != rva(T_ORIGINALE) {
        return None;
    }
    let (c, i) = (u32_a(&d, 8), u32_a(&d, 12));
    if !codice_buono(c) || i >> 31 == 0 || u32_a(&d, 16) != i {
        return None;
    }
    Some((c, i & 0x7fff_ffff, std::array::from_fn(|k| u32_a(&d, if k < 3 { 24 + 4 * k } else { 52 + 4 * k }))))
}
/// Appunti della ricerca, in una zona nota: altrimenti si troverebbero le proprie copie.
fn banco() -> usize {
    static B: Mutex<usize> = Mutex::new(0);
    let mut b = B.lock().unwrap();
    if *b == 0 {
        *b = unsafe { VirtualAlloc(None, FILI * (PEZZO + CODA), MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as usize;
    }
    *b
}
fn zone() -> Vec<(usize, usize)> {
    let (mut v, mut a, mio) = (vec![], 0x10000usize, banco());
    let mut m = MEMORY_BASIC_INFORMATION::default();
    while unsafe { VirtualQuery(Some(a as *const c_void), &mut m, size_of_val(&m)) } != 0 {
        let b = m.BaseAddress as usize;
        let vietata = PAGE_GUARD | PAGE_NOCACHE | PAGE_WRITECOMBINE;
        if m.AllocationBase as usize != mio && m.State == MEM_COMMIT && m.Type == MEM_PRIVATE && m.Protect.0 & 0xff == PAGE_READWRITE.0 && m.Protect.0 & vietata.0 == 0 {
            v.push((b, m.RegionSize));
        }
        a = b + m.RegionSize;
    }
    v
}
/// `f(indirizzo, dati, fin dove cercare)`: i dati vanno un po' oltre, per chi sta a cavallo di due pezzi.
fn scorri(zone: &[(usize, usize)], f: impl Fn(usize, &[u8], usize) + Sync) {
    let pezzi: Vec<_> = zone.iter().flat_map(|(a, n)| (0..*n).step_by(PEZZO).map(move |o| (a + o, (PEZZO + CODA).min(n - o)))).collect();
    let (k, b) = (AtomicUsize::new(0), banco());
    if b == 0 {
        return;
    }
    std::thread::scope(|s| {
        for i in 0..FILI {
            let (k, f, pezzi) = (&k, &f, &pezzi);
            s.spawn(move || {
                let d = unsafe { std::slice::from_raw_parts_mut((b + i * (PEZZO + CODA)) as *mut u8, PEZZO + CODA) };
                while let Some((a, n)) = pezzi.get(k.fetch_add(1, SeqCst)) {
                    let l = copia(*a, &mut d[..*n]);
                    if l >= 80 {
                        f(*a, &d[..l], l.min(PEZZO));
                    }
                }
            });
        }
    });
}
/// Cursori di una griglia del gioco: (indirizzo, quante voci, quale).
fn cursori(a: usize, d: &[u8], fin: usize) -> Vec<(usize, usize, usize)> {
    let g = rva(T_GRIGLIA);
    ((8 - a % 8) % 8..fin).step_by(8).filter(|i| i + 0x18 <= d.len() && u32_a(d, *i) == 8 && u32_a(d, i + 4) == 5 && u64_a(d, i + 0x10) == g).filter_map(|i| {
        let w = leggi(a + i - 8);
        let (n, c) = (w & 0xffff_ffff, w >> 32);
        (n > 0 && n < 5000 && c < n).then_some((a + i - 4, n, c))
    }).collect()
}
/// Codice della reliquia su cui sta un cursore, se la griglia mostra proprio delle reliquie.
fn sotto(&(a, n, c): &(usize, usize, usize)) -> Option<u32> {
    let v = blocco(leggi(leggi(a + 0x694) + 0x1f0) + 0x18, 2);
    if v.len() != 2 || v[1] <= v[0] || v[1] - v[0] != n * PASSO {
        return None;
    }
    let w = leggi(v[0] + c * PASSO + 0x54);
    let (id, codice) = (w as u32, (w >> 32) as u32);
    (codice_buono(codice) && id >> 31 != 0).then_some(codice)
}
/// Dove sta il cursore nella schermata delle reliquie: sugli slot a sinistra o sulla lista a destra.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dove {
    /// Codice della reliquia nello slot.
    Slot(u32),
    Lista,
}
/// Schermata dell'equipaggiamento: +0x9d68 dice da che parte si e' (0 slot, 1 lista), +0xb838 e' la griglia dei sei slot,
/// col posto a +0xd4. Gli slot sono i posti 26-31 dell'equipaggiamento del personaggio, come in 0x91ca00.
/// Sugli slot il cursore della lista resta fermo sulla prima reliquia: senza guardare qui si prenderebbe quella.
pub fn dove(menu: usize) -> Result<Dove, String> {
    if leggi(menu) != rva(0x2c4b078) {
        return Ok(Dove::Lista);
    }
    match leggi(menu + 0x9d68) & 0xff {
        1 => return Ok(Dove::Lista),
        0 => {}
        _ => return Err("nessuna reliquia selezionata".into()),
    }
    let posto = leggi(menu + 0xb838 + 0xd4) & 0xffff_ffff;
    let chi = leggi(leggi(rva(0x3c0f0a8)) + 0x174e8);
    if posto > 5 || leggi(leggi(chi) + 0x190) != rva(0x66c6e0) {
        return Err("slot non leggibile".into());
    }
    match leggi(leggi(chi + 0x5a0) + 0x1d8 + 0x11c + 4 * posto) as u32 {
        c if codice_buono(c) => Ok(Dove::Slot(c)),
        _ => Err("lo slot è vuoto".into()),
    }
}
/// Il codice della reliquia in ognuno dei sei slot del personaggio; vuoto se non si leggono.
fn negli_slot() -> Vec<Option<u32>> {
    if cfg!(test) {
        return vec![];
    }
    let chi = leggi(leggi(rva(0x3c0f0a8)) + 0x174e8);
    if leggi(leggi(chi) + 0x190) != rva(0x66c6e0) {
        return vec![];
    }
    (0..6).map(|i| Some(leggi(leggi(chi + 0x5a0) + 0x1d8 + 0x11c + 4 * i) as u32).filter(|c| codice_buono(*c))).collect()
}
/// Codici delle reliquie addosso al personaggio.
pub fn equipaggiate() -> Vec<u32> {
    negli_slot().into_iter().flatten().collect()
}
/// Gli effetti della reliquia in ognuno dei sei slot, nell'ordine degli slot. Il codice dice il posto fra gli oggetti vivi.
pub fn nei_posti() -> Vec<Option<Buff>> {
    let oggetti = if cfg!(test) { 0 } else { leggi(rva(0x3c131c8)) };
    negli_slot().into_iter().map(|c| originale(leggi(oggetti + 8 + 8 * (c? as usize & 0xffff))).filter(|o| Some(o.0) == c).map(|o| o.2)).collect()
}
/// Codici delle reliquie messe in un calice o in un preset, di qualunque eroe; `None` se i calici non si leggono tutti.
pub type Calici = Option<HashSet<u32>>;
/// I sette calici di ogni eroe (1000-1006, 2000-2006... 10000-10006) e i quattro per tutti.
fn calice(c: u32) -> bool {
    (1000..=10006).contains(&c) && c % 1000 <= 6 || matches!(c, 19000..=19002 | 19010)
}
/// Lo stesso codice senza i bit che cambiano quando il gioco ricarica l'inventario.
fn stabile(c: u32) -> u32 {
    c & 0xff80_ffff
}
pub fn nei_calici(calici: &HashSet<u32>, codice: u32) -> bool {
    calici.contains(&stabile(codice))
}
/// Cerca calici e preset: nel salvataggio sono il codice del calice e poi le sei reliquie. Non sapendo dove il gioco li
/// tiene in memoria si cerca la stessa forma, e ci si fida solo se si trovano insieme quelli di tutti gli eroi.
/// Lenta come `cerca`: non va chiamata dal thread del gioco.
pub fn calici() -> Calici {
    let _una = UNA.lock().unwrap_or_else(|x| x.into_inner());
    let trovati = Mutex::new((vec![], HashSet::new()));
    scorri(&zone(), |a, d, fin| {
        let (mut dove, mut codici) = (vec![], vec![]);
        for i in (0..fin.min(d.len() - 27)).step_by(4) {
            let quale = u32_a(d, i);
            if !calice(quale) {
                continue;
            }
            let r: [u32; 6] = std::array::from_fn(|k| u32_a(d, i + 4 + 4 * k));
            if r.iter().all(|c| matches!(*c, 0 | u32::MAX) || codice_buono(*c)) {
                dove.push((a + i, quale));
                codici.extend(r.into_iter().filter(|c| codice_buono(*c)).map(stabile));
            }
        }
        let mut t = trovati.lock().unwrap();
        t.0.extend(dove);
        t.1.extend(codici);
    });
    let (mut dove, codici) = trovati.into_inner().unwrap();
    dove.sort();
    let interi = dove.iter().enumerate().filter(|(_, x)| x.1 == 1000).any(|(i, (a, _))| {
        let vicini = dove[..i].iter().rev().take_while(|x| a - x.0 < 0x8000).chain(dove[i..].iter().take_while(|x| x.0 - a < 0x8000));
        vicini.filter(|x| x.1 < 19000).map(|x| x.1).collect::<HashSet<_>>().len() == 70
    });
    // quelle nel calice in uso si leggono da un'altra parte: devono esserci anche qui
    let bene = interi && equipaggiate().iter().all(|c| nei_calici(&codici, *c));
    crate::scrivi(&format!("[reliquie] calici: {} posti, {} reliquie, tutti gli eroi {interi}, letti bene {bene}", dove.len(), codici.len()));
    bene.then_some(codici)
}
/// Codici delle reliquie in un elenco dell'inventario: posti da 20 byte, il codice e' all'inizio.
fn codici_in(d: &[u8]) -> HashSet<u32> {
    d.chunks_exact(20).map(|p| u32_a(p, 0)).filter(|c| codice_buono(*c)).collect()
}
/// Le reliquie nell'inventario del personaggio; `None` se non si legge.
fn mie() -> Option<HashSet<u32>> {
    if cfg!(test) {
        return None;
    }
    let elenco = leggi(leggi(rva(0x3c078d0)) + 8) + 0x1d8 + 0x1c8;
    let posti = leggi(elenco + 8) & 0xffff_ffff;
    if !(1..=0x2000).contains(&posti) {
        return None;
    }
    let mut d = vec![0u8; posti * 20];
    let intero = copia(leggi(elenco + 0x10), &mut d) == d.len();
    Some(codici_in(&d)).filter(|c| intero && !c.is_empty())
}
/// Tutte le reliquie dell'inventario, una volta sola. Lenta come `cerca`.
/// Dopo una partita in gruppo in memoria restano anche quelle dei compagni: non sono da controllare.
pub fn tutte() -> Vec<Trovata> {
    let _una = UNA.lock().unwrap_or_else(|x| x.into_inner());
    let (trovate, tipo) = (Mutex::new(vec![]), rva(T_ORIGINALE));
    scorri(&zone(), |a, d, fin| {
        for i in ((8 - a % 8) % 8..fin.min(d.len() - 79)).step_by(8) {
            if u64_a(d, i) == tipo {
                if let Some(o) = originale(a + i) {
                    trovate.lock().unwrap().push((o, a + i));
                }
            }
        }
    });
    let mut v: Vec<Trovata> = vec![];
    let mut t = trovate.into_inner().unwrap();
    t.sort();
    for ((codice, id, b), a) in t {
        match v.last_mut().filter(|x| x.codice == codice) {
            Some(x) if (x.id, x.b) == (id, b) => x.originali.push(a),
            // due originali diversi con lo stesso codice: non si sa quale valga
            Some(x) => x.originali.clear(),
            None => v.push(Trovata { codice, id, b, originali: vec![a] }),
        }
    }
    let mie = mie();
    v.retain(|x| !x.originali.is_empty() && mie.as_ref().is_none_or(|m| m.contains(&x.codice)));
    v
}
static UNA: Mutex<()> = Mutex::new(());
/// `menu`: la finestra del gioco con l'elenco. Ci mette circa mezzo secondo: non va chiamata dal thread del gioco.
pub fn cerca(menu: usize, dove: Dove) -> Result<Trovata, String> {
    let _una = UNA.lock().unwrap_or_else(|x| x.into_inner());
    MENU_APERTO.store(menu, SeqCst);
    let tutte = zone();
    let codice = match dove {
        Dove::Slot(c) => c,
        Dove::Lista => nella_lista(menu, &tutte)?,
    };
    // sempre tutta la memoria: gli originali potrebbero essere piu' di uno
    originali(codice, &tutte)
}
/// Codice della reliquia su cui sta il cursore della lista.
fn nella_lista(menu: usize, tutte: &[(usize, usize)]) -> Result<u32, String> {
    let mut d = vec![0u8; MENU];
    let l = (0..MENU).step_by(0x1000).take_while(|o| copia(menu + o, &mut d[*o..o + 0x1000]) == 0x1000).count() * 0x1000;
    let mut codici: Vec<u32> = cursori(menu, &d[..l], l).iter().filter_map(sotto).collect();
    drop(d);
    if codici.is_empty() {
        let trovati = Mutex::new(vec![]);
        let piccole: Vec<_> = tutte.iter().copied().filter(|z| z.1 <= 900 << 20).collect();
        scorri(&piccole, |a, d, fin| trovati.lock().unwrap().extend(cursori(a, d, fin).iter().filter_map(sotto)));
        codici = trovati.into_inner().unwrap();
    }
    codici.sort();
    codici.dedup();
    match codici[..] {
        [] => Err("elenco delle reliquie non trovato".into()),
        [c] => Ok(c),
        _ => Err("più elenchi aperti, non so quale sia quello giusto".into()),
    }
}
fn originali(codice: u32, tutte: &[(usize, usize)]) -> Result<Trovata, String> {
    let (trovati, tipo) = (Mutex::new(vec![]), rva(T_ORIGINALE));
    scorri(tutte, |a, d, fin| {
        for i in ((8 - a % 8) % 8..fin.min(d.len() - 79)).step_by(8) {
            if u64_a(d, i) == tipo && u32_a(d, i + 8) == codice {
                if let Some((_, id, b)) = originale(a + i).filter(|o| o.0 == codice) {
                    trovati.lock().unwrap().push((a + i, id, b));
                }
            }
        }
    });
    let v = trovati.into_inner().unwrap();
    let Some(&(_, id, b)) = v.first() else { return Err("originale della reliquia non trovato".into()) };
    if v.iter().any(|x| (x.1, x.2) != (id, b)) {
        return Err("originali diversi fra loro".into());
    }
    Ok(Trovata { codice, id, b, originali: v.iter().map(|x| x.0).collect() })
}
fn tutti(t: &Trovata, id: u32, b: &Buff) -> bool {
    t.originali.iter().all(|a| originale(*a) == Some((t.codice, id, *b)))
}
/// Vero se la zona si puo' ancora scrivere: fra il controllo e la scrittura non deve sparire.
fn metti(a: usize, id: u32, b: &Buff) -> bool {
    use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
    let scrivi = |a: usize, v: &[u32]| {
        let mut l = 0;
        unsafe { WriteProcessMemory(GetCurrentProcess(), a as _, v.as_ptr() as _, v.len() * 4, Some(&mut l)) }.is_ok() && l == v.len() * 4
    };
    let i = id | 0x8000_0000;
    scrivi(a + 12, &[i, i]) && scrivi(a + 24, &b[..3]) && scrivi(a + 64, &b[3..])
}
/// Ultimo menu in cui si e' cercata una reliquia.
static MENU_APERTO: AtomicUsize = AtomicUsize::new(0);
/// Una voce dell'elenco che mostra la reliquia di prima diventa quella nuova: tipo, disegno, e i buff e malus se ci sono. Restituisce
/// le parole da riscrivere. Si cambia solo quello che era uguale a prima.
fn voce_nuova(v: &[u32], codice: u32, da: (u32, &Buff, u32), a: (u32, &Buff, u32)) -> Vec<(usize, u32)> {
    if v.get(0x58 / 4) != Some(&codice) || v[0x54 / 4] != da.0 | 0x8000_0000 {
        return vec![];
    }
    let mut n = v.to_vec();
    n.iter_mut().for_each(|x| match *x {
        x_ if x_ == da.0 | 0x8000_0000 => *x = a.0 | 0x8000_0000,
        x_ if x_ == da.2 && da.2 >= 19000 => *x = a.2,
        _ => {}
    });
    for (prima, dopo) in [(&da.1[..3], &a.1[..3]), (&da.1[3..], &a.1[3..])] {
        // tre posti vuoti si trovano dappertutto: non dicono niente
        for i in (0..v.len() - 2).filter(|i| v[*i..i + 3] == *prima && !prima.iter().all(|e| crate::reliquie::vuoto(*e))) {
            n[i..i + 3].copy_from_slice(dopo);
        }
    }
    (0..v.len()).filter(|i| n[*i] != v[*i]).map(|i| (i, n[i])).collect()
}
/// Il menu ha copie sue delle reliquie, e finche' non le rifa' mostra quella di prima: due buff e la forma vecchia. Si aggiornano nelle
/// griglie del menu aperto, riconosciute come quando si cerca il cursore. Quante voci e quante parole.
fn aggiorna_elenco(menu: usize, t: &Trovata, id: u32, b: &Buff) -> (usize, usize) {
    let disegno = |id: u32| dati().and_then(|d| d.rel(id)).map_or(0, |r| r.icona as u32);
    let mut d = vec![0u8; MENU];
    let l = (0..MENU).step_by(0x1000).take_while(|o| copia(menu + o, &mut d[*o..o + 0x1000]) == 0x1000).count() * 0x1000;
    let (mut voci, mut parole) = (0, 0);
    for c in cursori(menu, &d[..l], l).iter().filter(|c| sotto(c).is_some()) {
        let inizio = leggi(leggi(leggi(c.0 + 0x694) + 0x1f0) + 0x18);
        for k in 0..c.1 {
            let a = inizio + k * PASSO;
            if (leggi(a + 0x54) >> 32) as u32 != t.codice {
                continue;
            }
            let v: Vec<u32> = blocco(a, PASSO / 8).iter().flat_map(|x| [*x as u32, (*x >> 32) as u32]).collect();
            let nuove = voce_nuova(&v, t.codice, (t.id, &t.b, disegno(t.id)), (id, b, disegno(id)));
            parole += nuove.iter().filter(|(i, x)| scrivi_memoria(a + 4 * i, &x.to_le_bytes()).is_ok()).count();
            voci += !nuove.is_empty() as usize;
        }
    }
    (voci, parole)
}
/// Scrive solo combinazioni in regola, e solo se la reliquia e' ancora come quando e' stata letta.
/// `calici`: serve solo per cambiare colore.
pub fn salva(t: &Trovata, id: u32, b: &Buff, calici: Option<&HashSet<u32>>) -> Result<(), &'static str> {
    let d = dati().ok_or("dati mancanti")?;
    let (Some(v), Some(n)) = (d.rel(t.id), d.rel(id)) else { return Err("reliquia non trovata") };
    if t.originali.is_empty() {
        return Err("reliquia non trovata");
    }
    if d.modificabile(t.id, &t.b).is_err() || quanti(b) == 0 || n.unica || (id >= 2000000) != (t.id >= 2000000) || d.ordina(b) != *b || !d.va_bene(id, b) {
        return Err("combinazione non legale");
    }
    if n.colore != v.colore && (equipaggiate().contains(&t.codice) || calici.is_none_or(|c| nei_calici(c, t.codice))) {
        return Err("è in un calice o in un preset: toglila prima di cambiarle colore");
    }
    if !tutti(t, t.id, &t.b) {
        return Err("la reliquia è cambiata nel frattempo");
    }
    let mut ok = true;
    for a in &t.originali {
        ok &= metti(*a, id, b);
    }
    if ok && tutti(t, id, b) {
        let (voci, parole) = aggiorna_elenco(MENU_APERTO.load(SeqCst), t, id, b);
        crate::scrivi(&format!("[reliquie] elenco del menu: {voci} voci aggiornate, {parole} parole"));
        return Ok(());
    }
    for a in &t.originali {
        metti(*a, t.id, &t.b);
    }
    Err("scrittura non riuscita, rimessa com'era")
}
/// Quello che il gioco copia nella reliquia nuova, da +0x10: tipo, tre buff, tre malus. Il resto e' come in 0x6c0c10.
#[repr(C, align(16))]
struct Descrizione([u32; 20]);
fn descrizione(id: u32, b: &Buff) -> Descrizione {
    let mut d = [0u32; 20];
    d[..7].fill(u32::MAX);
    d[7] = 0xff00_0000;
    d[10..16].fill(u32::MAX);
    d[0] = id | 0x8000_0000;
    d[2..5].copy_from_slice(&b[..3]);
    d[12..15].copy_from_slice(&b[3..]);
    Descrizione(d)
}
/// Reliquie del gioco (0x3c131c8) e inventario del personaggio, solo se tutto e' dove deve essere.
fn magazzini() -> Option<(usize, usize)> {
    // inizio di: costruisce la reliquia, la mette nell'inventario, lascia il codice
    const INIZI: [(usize, u64); 3] = [(0x69fed0, 0x6c89_4808_245c_8948), (0x1f0160, 0x7489_4810_245c_8948), (0x6c1c80, 0xc085_018b_28ec_8348)];
    if INIZI.iter().any(|(f, v)| leggi(rva(*f)) as u64 != *v) {
        return None;
    }
    let (imp, chi) = (leggi(rva(0x3c131c8)), leggi(leggi(rva(0x3c078d0)) + 8));
    let inv = chi + 0x1d8;
    // quello dell'inventario vero e' acceso; i codici liberi sono in un anello da 5120
    let (coda, acceso) = (leggi(imp + 0x19008), leggi(inv + 0x300) & 0xff);
    let liberi = ((coda >> 32) + 5120 - (coda & 0xffff_ffff)) % 5120;
    (leggi(imp) == rva(0x2c32260) && chi != 0 && acceso == 1 && liberi > 64).then_some((imp, inv))
}
/// Crea una reliquia e la mette nell'inventario, come fa il gioco quando se ne compra una (0x1fdab0).
/// Da chiamare solo dall'aggiornamento di un menu: e' il filo da cui lo fa anche il gioco.
pub fn crea(id: u32, b: &Buff) -> Result<Trovata, &'static str> {
    let d = dati().ok_or("dati mancanti")?;
    let r = d.rel(id).ok_or("reliquia non trovata")?;
    if quanti(b) == 0 || r.unica || d.ordina(b) != *b || !d.va_bene(id, b) {
        return Err("combinazione non legale");
    }
    if cfg!(test) {
        return Ok(Trovata { codice: 0xc080_0002, id, b: *b, originali: vec![1] });
    }
    let (imp, inv) = magazzini().ok_or("inventario del gioco non riconosciuto")?;
    let spec = descrizione(id, b);
    let mut codice = [0u32; 4];
    let posto = unsafe {
        f::<unsafe extern "system" fn(usize, *mut u32, *const u32, u8) -> usize>(0x69fed0)(imp, codice.as_mut_ptr(), spec.0.as_ptr(), 0);
        if codice[0] == 0 {
            return Err("il gioco non l'ha costruita");
        }
        f::<unsafe extern "system" fn(usize, *mut u32, u32, u8, u8, u8) -> i32>(0x1f0160)(inv, codice.as_mut_ptr(), 1, 0, 0, 0)
    };
    let nata = codice[0];
    // se non e' entrata nell'inventario, lasciando il codice il gioco la elimina
    unsafe { f::<unsafe extern "system" fn(*mut u32)>(0x6c1c80)(codice.as_mut_ptr()) };
    if posto < 0 {
        return Err("inventario pieno");
    }
    let a = leggi(imp + 8 + (nata & 0xffff) as usize * 8);
    if originale(a) != Some((nata, id, *b)) {
        return Err("creata, ma con effetti diversi: controllala nel menu");
    }
    Ok(Trovata { codice: nata, id, b: *b, originali: vec![a] })
}
impl Trovata {
    pub fn nessuna() -> Self {
        Trovata { codice: 0, id: 0, b: [crate::reliquie::VUOTO; 6], originali: vec![] }
    }
    /// Com'e' dopo averla salvata.
    pub fn cambiata(&self, id: u32, b: Buff) -> Self {
        Trovata { id, b, ..self.clone() }
    }
    #[cfg(test)]
    pub fn finta(id: u32, b: Buff) -> Self {
        Trovata { codice: 0xc080_0001, id, b, originali: vec![] }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    /// La descrizione, copiata dal gioco a +0x10, deve rileggersi come la reliquia voluta.
    #[test]
    fn descrizione_giusta() {
        let b: Buff = [1, 2, 3, 4, 5, 6];
        let d = descrizione(2001002, &b);
        assert_eq!(size_of_val(&d), 0x50);
        let mut o = [0u32; 24];
        o[4..24].copy_from_slice(&d.0);
        o[2] = 0xc080_0100;
        o[3] = d.0[0];
        let t = rva(T_ORIGINALE) as u64;
        (o[0], o[1]) = (t as u32, (t >> 32) as u32);
        assert_eq!(originale(o.as_ptr() as usize), Some((0xc080_0100, 2001002, b)));
        // come nelle reliquie vere lette dal gioco
        assert_eq!((o[5], o[9], o[10], o[11], o[12], o[13], o[14], o[15], o[19]), (u32::MAX, u32::MAX, u32::MAX, 0xff00_0000, 0, 0, u32::MAX, u32::MAX, u32::MAX));
    }
    #[test]
    fn codici_dopo_le_spedizioni() {
        for c in [0xc080_00c1, 0xc081_067f, 0xc082_0001, 0xc0ff_13ff] {
            assert!(codice_buono(c), "{c:x}");
        }
        for c in [0, u32::MAX, 0x8080_0001, 0xc000_0001, 0xc07f_ffff, 0xc100_0000, 0xb000_1f40] {
            assert!(!codice_buono(c), "{c:x}");
        }
        let mut d = vec![0u8; 60];
        d[20..24].copy_from_slice(&0xc081_067fu32.to_le_bytes());
        d[40..44].copy_from_slice(&0x8080_0001u32.to_le_bytes());
        // un codice fuori dall'inizio del posto non conta
        d[48..52].copy_from_slice(&0xc081_0001u32.to_le_bytes());
        assert_eq!(codici_in(&d), HashSet::from([0xc081_067f]));
    }
    /// Calici di tutti gli eroi e un preset, messi come nel salvataggio. Se ne manca uno non ci si fida.
    #[test]
    fn calici_e_preset() {
        let m = unsafe { VirtualAlloc(None, 0x10000, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as usize;
        let p32 = |a: usize, v: u32| unsafe { (a as *mut u32).write_unaligned(v) };
        for h in 0..10u32 {
            for k in 0..7u32 {
                let a = m + 0x4b0 + (h * 7 + k) as usize * 28;
                p32(a, (h + 1) * 1000 + k);
                p32(a + 4, 0xc081_0300 + h * 7 + k);
            }
        }
        p32(m + 0x2000 + 44, 3002);
        p32(m + 0x2000 + 48 + 20, 0xc080_0999);
        // con un codice che non e' di una reliquia non e' un calice
        p32(m + 0x3000, 3003);
        p32(m + 0x3004, 0xc080_0888);
        p32(m + 0x3008, 77);
        let c = calici().unwrap();
        assert!((0..70).all(|i| nei_calici(&c, 0xc083_0300 + i)), "anche dopo altre spedizioni");
        assert!(nei_calici(&c, 0xc080_0999) && !nei_calici(&c, 0xc080_0888) && !nei_calici(&c, 0xc080_0500));
        p32(m + 0x4b0 + 30 * 28, 0);
        assert_eq!(calici(), None);
        unsafe { VirtualFree(m as _, 0, MEM_RELEASE).unwrap() };
    }
    use crate::reliquie::prove::finte;
    /// Un menu finto fatto come quello del gioco, nella memoria di questo programma.
    #[test]
    fn trova_e_scrive() {
        let d = dati().unwrap();
        let rr: Vec<_> = finte().into_iter().take(40).collect();
        let quale = rr.iter().position(|(r, b)| d.modificabile(*r, b).is_ok() && d.va_bene(*r, b) && quanti(b) == 3).unwrap();
        let m = unsafe { VirtualAlloc(None, 0x40000, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as usize;
        let p32 = |a: usize, v: u32| unsafe { (a as *mut u32).write_unaligned(v) };
        let p64 = |a: usize, v: usize| unsafe { (a as *mut usize).write_unaligned(v) };
        let (griglia, elenco, veri) = (m + 0x10000, m + 0x11000, m + 0x30000);
        // come dopo zero, una, due spedizioni
        let codice = |i: usize| 0xc080_0100 + i as u32 + ((i as u32 % 3) << 16);
        // cursore dentro il menu: quante, quale, 8, 5, tipo della griglia
        p32(m + 0x1000, rr.len() as u32);
        p32(m + 0x1004, quale as u32);
        p32(m + 0x1008, 8);
        p32(m + 0x100c, 5);
        p64(m + 0x1018, rva(T_GRIGLIA));
        p64(m + 0x1004 + 0x694, griglia);
        p64(griglia + 0x1f0, griglia + 0x400);
        p64(griglia + 0x418, elenco);
        p64(griglia + 0x420, elenco + rr.len() * PASSO);
        for (i, (id, b)) in rr.iter().enumerate() {
            p32(elenco + i * PASSO + 0x54, id | 0x8000_0000);
            p32(elenco + i * PASSO + 0x58, codice(i));
            let a = veri + i * 0x100;
            p64(a, rva(T_ORIGINALE));
            p32(a + 8, codice(i));
            metti(a, *id, b);
        }
        // in ogni voce, piu' avanti, il disegno e i buff, come li potrebbe tenere il menu
        let disegno = |id: u32| d.rel(id).unwrap().icona as u32;
        for (i, (id, b)) in rr.iter().enumerate() {
            p32(elenco + i * PASSO + 0x100, disegno(*id));
            (0..3).for_each(|k| p32(elenco + i * PASSO + 0x120 + 4 * k, b[k]));
        }
        let voce = |i: usize| -> Vec<usize> { blocco(elenco + i * PASSO, PASSO / 8) };
        let voci: Vec<_> = (0..rr.len()).map(voce).collect();
        let t = cerca(m, Dove::Lista).unwrap();
        assert_eq!((t.codice, t.id, t.b, &t.originali[..]), (codice(quale), rr[quale].0, rr[quale].1, &[veri + quale * 0x100][..]));
        // sugli slot conta il codice dello slot, non il cursore della lista
        let altro = (quale + 1) % rr.len();
        let insieme = tutte();
        assert!(rr.iter().enumerate().all(|(i, (id, b))| insieme.iter().any(|t| (t.codice, t.id, t.b) == (codice(i), *id, *b))), "{}", insieme.len());
        assert_eq!(cerca(m, Dove::Slot(codice(altro))).unwrap().id, rr[altro].0);
        // una scelta vera, salvata e riletta
        let (v, legali) = d.buff_possibili(t.id, &t.b, 1);
        assert!(legali);
        let mut y = t.b;
        (y[1], y[4]) = (*v.iter().find(|e| !d.vuole_malus(**e)).unwrap(), crate::reliquie::VUOTO);
        let (id, b) = d.sistema(t.id, &y).unwrap();
        salva(&t, id, &b, None).unwrap();
        assert_eq!(cerca(m, Dove::Lista).unwrap(), t.cambiata(id, b));
        // anche l'elenco del menu mostra subito quella nuova, e solo quella
        let e = elenco + quale * PASSO;
        assert_eq!((leggi(e + 0x54) as u32, leggi(e + 0x100) as u32), (id | 0x8000_0000, disegno(id)));
        assert_eq!([0, 1, 2].map(|k| leggi(e + 0x120 + 4 * k) as u32), b[..3]);
        assert!((0..rr.len()).filter(|i| *i != quale).all(|i| voce(i) == voci[i]));
        for (i, (id, b)) in rr.iter().enumerate().filter(|(i, _)| *i != quale) {
            assert_eq!(originale(veri + i * 0x100), Some((codice(i), *id, *b)), "le altre non si toccano");
        }
        assert_eq!(salva(&t, id, &b, None), Err("la reliquia è cambiata nel frattempo"));
        let mut brutta = b;
        brutta[0] = b[1];
        assert_eq!(salva(&t.cambiata(id, b), id, &brutta, None), Err("combinazione non legale"));
        assert_eq!(cerca(m, Dove::Lista).unwrap().b, b);
        unsafe { VirtualFree(m as _, 0, MEM_RELEASE).unwrap() };
    }
}
