//! Righe in piu' nelle tabelle del gioco (param), aggiunte solo in memoria: regulation.bin non si tocca.
use crate::gioco::*;
use std::collections::{HashMap, HashSet};

pub const NEGOZIO: usize = 0x8b0; // ShopLineupParam
pub const OGGETTI: usize = 0x160; // EquipParamGoods
pub const PEZZI: usize = 0xd0; // EquipParamProtector
pub const ASPETTI: usize = 0x748; // CharaInitParam
pub const FANTASMI: usize = 0xee0; // PhantomParam
pub const ARMI_PRONTE: usize = 0x2cf8; // EquipParamCustomWeapon
pub const PROFONDITA: usize = 0x4528; // ChaosMatchingCorrectParam

fn u16_(d: &[u8], o: usize) -> usize {
    u16::from_le_bytes(d[o..o + 2].try_into().unwrap()) as usize
}
fn u32_(d: &[u8], o: usize) -> usize {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize
}
fn u64_(d: &[u8], o: usize) -> usize {
    u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize
}
fn metti<const N: usize>(d: &mut [u8], o: usize, v: [u8; N]) {
    d[o..o + N].copy_from_slice(&v);
}
pub fn id(d: &[u8], i: usize) -> i32 {
    u32_(d, 0x40 + 24 * i) as i32
}
/// Contenuto di una riga.
pub fn riga(d: &[u8], cerca: i32) -> Option<Vec<u8>> {
    let i = (0..u16_(d, 10)).find(|i| id(d, *i) == cerca)?;
    let a = u64_(d, 0x48 + 24 * i);
    d.get(a..a + passo(d)?).map(|x| x.to_vec())
}
/// Lunghezza delle righe: la distanza piu' piccola dalla prima (dopo un'aggiunta l'ordine degli id non e' quello dei dati).
fn passo(d: &[u8]) -> Option<usize> {
    let prima = u64_(d, 0x48);
    (1..u16_(d, 10)).map(|i| u64_(d, 0x48 + 24 * i).abs_diff(prima)).filter(|x| *x > 0).min().filter(|x| *x < 0x1000)
}
/// Tabella con righe in piu', in ordine di id. Il risultato non ha i 16 byte davanti ne' l'indice in fondo.
pub fn unisci(d: &[u8], nuove: &[(i32, Vec<u8>)]) -> Option<Vec<u8>> {
    let (n, passo) = (u16_(d, 10), passo(d)?);
    let fine = (0..n).map(|i| u64_(d, 0x48 + 24 * i)).max()? + passo; // fine dei dati: dopo ci sono tipo e nomi
    let k = nuove.len();
    if d[0x2d] != 0x85 && d[0x2d] & 0x7f != 5 || n + k > 0xffff || nuove.iter().any(|(i, r)| r.len() != passo || (0..n).any(|j| id(d, j) == *i)) {
        return None;
    }
    let (testa, dopo) = (24 * k, 24 * k + passo * k);
    let mut righe: Vec<(i32, usize, usize)> = (0..n).map(|i| (id(d, i), u64_(d, 0x48 + 24 * i) + testa, u64_(d, 0x50 + 24 * i))).map(|(i, a, b)| (i, a, if b == 0 { 0 } else { b + dopo })).collect();
    let nome = righe[0].2;
    righe.extend(nuove.iter().enumerate().map(|(j, (i, _))| (*i, fine + testa + passo * j, nome)));
    righe.sort_by_key(|r| r.0);
    let mut o = d[..0x40].to_vec();
    metti(&mut o, 0, ((u32_(d, 0) + dopo) as u32).to_le_bytes());
    metti(&mut o, 10, ((n + k) as u16).to_le_bytes());
    metti(&mut o, 0x10, ((u64_(d, 0x10) + dopo) as u64).to_le_bytes());
    metti(&mut o, 0x30, ((u64_(d, 0x30) + testa) as u64).to_le_bytes());
    for (i, a, b) in righe {
        o.extend((i as i64 & 0xffff_ffff).to_le_bytes());
        o.extend((a as u64).to_le_bytes());
        o.extend((b as u64).to_le_bytes());
    }
    o.extend(&d[0x40 + 24 * n..fine]);
    nuove.iter().for_each(|r| o.extend(&r.1));
    o.extend(&d[fine..]);
    Some(o)
}
/// Davanti misura e numero di righe, in fondo l'indice (id, posto) che il gioco usa per cercare.
fn completa(d: &[u8]) -> Vec<u8> {
    let n = u16_(d, 10);
    let mut o = vec![0u8; 16];
    metti(&mut o, 0, (d.len() as u32).to_le_bytes());
    metti(&mut o, 4, (n as u32).to_le_bytes());
    o.extend(d);
    o.resize(o.len().next_multiple_of(16), 0);
    for i in 0..n {
        o.extend(id(d, i).to_le_bytes());
        o.extend((i as i32).to_le_bytes());
    }
    o
}
/// Dove il gioco tiene il puntatore alla tabella; 0 se non e' ancora caricata.
fn posto(quale: usize) -> usize {
    let rep = leggi(rva(0x3c28880));
    let file = leggi(leggi(rep + quale) + 0x80);
    if rep == 0 || file == 0 || leggi(file + 0x80) == 0 { 0 } else { file + 0x80 }
}
/// Indirizzo in memoria di una riga.
pub fn posto_riga(quale: usize, cerca: i32) -> Option<usize> {
    let a = leggi(Some(posto(quale)).filter(|p| *p != 0)?);
    let n = leggi(a + 8) >> 16 & 0xffff;
    let t = blocco(a + 0x40, 3 * n);
    t.chunks(3).find(|r| r[0] as u32 as i32 == cerca).map(|r| a + r[1])
}
/// Indirizzi in memoria di tante righe insieme.
pub fn posti(quale: usize, quali: impl Fn(i32) -> bool) -> HashMap<i32, usize> {
    let Some(a) = Some(posto(quale)).filter(|p| *p != 0).map(leggi) else { return HashMap::new() };
    let n = leggi(a + 8) >> 16 & 0xffff;
    blocco(a + 0x40, 3 * n).chunks(3).map(|r| (r[0] as u32 as i32, a + r[1])).filter(|r| quali(r.0)).collect()
}
/// Indirizzo della prima riga della tabella con quel tipo, cercata per nome fra tutte: il suo posto non serve saperlo.
pub fn per_tipo(tipo: &str) -> Option<usize> {
    (0x88..0x5000).step_by(0x48).find_map(|q| di_tipo(q, tipo)).map(|a| a + leggi(a + 0x48))
}
/// I numeri di tutte le righe della tabella di quel tipo; nessuno se non e' ancora caricata.
#[cfg_attr(test, allow(dead_code))]
pub fn numeri(tipo: &str) -> HashSet<i32> {
    (0x88..0x5000).step_by(0x48).find(|q| di_tipo(*q, tipo).is_some()).map(|q| posti(q, |_| true).into_keys().collect()).unwrap_or_default()
}
/// Indirizzo della riga con quel numero, nella prima tabella di quel tipo che ce l'ha.
pub fn riga_del_tipo(tipo: &str, cerca: i32) -> Option<usize> {
    (0x88..0x5000).step_by(0x48).filter(|q| di_tipo(*q, tipo).is_some()).find_map(|q| posto_riga(q, cerca))
}
/// Dove comincia quella tabella, se e' di quel tipo.
fn di_tipo(quale: usize, tipo: &str) -> Option<usize> {
    let a = leggi(Some(posto(quale)).filter(|p| *p != 0)?);
    let nome = blocco(a + (leggi(a + 0x10) & 0xffff_ffff), tipo.len() / 8 + 1);
    let mut nome = nome.iter().flat_map(|x| x.to_le_bytes());
    (tipo.bytes().all(|c| nome.next() == Some(c)) && nome.next() == Some(0)).then_some(a)
}
/// I primi `lunga` byte di tante righe insieme: l'indice si legge una volta sola.
pub fn righe(quale: usize, cerca: &HashSet<i32>, lunga: usize) -> HashMap<i32, Vec<u8>> {
    let p = posto(quale);
    if p == 0 {
        return HashMap::new();
    }
    let a = leggi(p);
    let n = leggi(a + 8) >> 16 & 0xffff;
    blocco(a + 0x40, 3 * n).chunks(3).map(|r| (r[0] as u32 as i32, r[1])).filter(|r| cerca.contains(&r.0)).filter_map(|(i, o)| {
        let v: Vec<u8> = blocco(a + o, lunga.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).collect();
        (v.len() >= lunga).then_some((i, v))
    }).collect()
}
/// I primi `lunga` byte di tutte le righe.
pub fn tutte(quale: usize, lunga: usize) -> Vec<(i32, Vec<u8>)> {
    let Some((d, _)) = intera(quale) else { return vec![] };
    (0..u16_(&d, 10)).filter_map(|i| {
        let a = u64_(&d, 0x48 + 24 * i);
        Some((id(&d, i), d.get(a..a + lunga)?.to_vec()))
    }).collect()
}
/// Da dove si leggono tabelle e testi: il gioco, o una loro copia nelle prove.
pub trait Tavole {
    fn righe(&self, quale: usize, cerca: &HashSet<i32>, lunga: usize) -> HashMap<i32, Vec<u8>>;
    fn tutte(&self, quale: usize, lunga: usize) -> Vec<(i32, Vec<u8>)>;
    /// Testo nella lingua del gioco; vuoto se non c'e'.
    fn testo(&self, categoria: u32, numero: u32) -> String;
}
pub struct Gioco;
impl Tavole for Gioco {
    fn righe(&self, quale: usize, cerca: &HashSet<i32>, lunga: usize) -> HashMap<i32, Vec<u8>> {
        righe(quale, cerca, lunga)
    }
    fn tutte(&self, quale: usize, lunga: usize) -> Vec<(i32, Vec<u8>)> {
        tutte(quale, lunga)
    }
    fn testo(&self, categoria: u32, numero: u32) -> String {
        const CERCA: usize = 0xe5bfd0; // prima i testi dell'espansione, poi quelli di base
        let tutti = leggi(rva(0x3c246a8));
        if tutti == 0 || controlla(CERCA, &[0x48, 0x89, 0x5c, 0x24]).is_err() {
            return String::new();
        }
        testo_a(unsafe { f::<unsafe extern "system" fn(usize, u32, u32) -> usize>(CERCA)(tutti, categoria, numero) }, 2000)
    }
}
/// La tabella com'e' in memoria, e quanti numeri diversi dice di avere.
fn intera(quale: usize) -> Option<(Vec<u8>, usize)> {
    let p = posto(quale);
    if p == 0 {
        return None;
    }
    let a = leggi(p);
    let n = leggi(a - 16) & 0xffff_ffff;
    if !(0x100..0x400_0000).contains(&n) {
        return None;
    }
    let mut v: Vec<u8> = blocco(a, n.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).collect();
    v.truncate(n);
    let diversi = leggi(a - 12) & 0xffff_ffff;
    (v.len() == n && torna(u16_(&v, 10), diversi)).then_some((v, diversi))
}
/// Nelle tabelle dei gruppi lo stesso numero sta su tante righe: i numeri diversi sono meno delle righe.
fn torna(righe: usize, diversi: usize) -> bool {
    righe > 1 && diversi > 0 && diversi <= righe
}
/// Copia di una tabella con una riga per numero, l'unico tipo che si puo' allungare con `installa`.
pub fn copia_di(quale: usize) -> Option<Vec<u8>> {
    intera(quale).filter(|(v, diversi)| u16_(v, 10) == *diversi).map(|x| x.0)
}
/// La vecchia tabella resta in memoria: il gioco puo' avere ancora puntatori alle sue righe.
pub fn installa(quale: usize, nuove: &[(i32, Vec<u8>)]) -> bool {
    let Some(o) = copia_di(quale).and_then(|d| unisci(&d, nuove)) else { return false };
    let c = completa(&o);
    let m: &'static mut [u128] = vec![0u128; c.len().div_ceil(16)].leak();
    unsafe {
        std::ptr::copy_nonoverlapping(c.as_ptr(), m.as_mut_ptr() as *mut u8, c.len());
        let p = posto(quale);
        if p == 0 {
            return false;
        }
        (*(p as *const std::sync::atomic::AtomicUsize)).store(m.as_ptr() as usize + 16, std::sync::atomic::Ordering::SeqCst);
    }
    true
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Numeri veri: armi, abilita' a gruppi, incantesimi a gruppi.
    #[test]
    fn righe_e_gruppi() {
        assert!(torna(2672, 2672) && torna(14575, 984) && torna(3295, 245));
        assert!(!torna(1, 1) && !torna(100, 0) && !torna(100, 101));
    }
    fn finta(ids: &[i32]) -> Vec<u8> {
        let (n, p) = (ids.len(), 8);
        let dati = 0x40 + 24 * n;
        let fine = dati + p * n;
        let mut d = vec![0u8; 0x40];
        metti(&mut d, 0, (fine as u32).to_le_bytes());
        metti(&mut d, 10, (n as u16).to_le_bytes());
        metti(&mut d, 0x10, (fine as u64).to_le_bytes());
        d[0x2d] = 0x85;
        metti(&mut d, 0x30, (dati as u64).to_le_bytes());
        for (i, x) in ids.iter().enumerate() {
            d.extend((*x as i64).to_le_bytes());
            d.extend(((dati + p * i) as u64).to_le_bytes());
            d.extend(((fine + 5) as u64).to_le_bytes());
        }
        ids.iter().for_each(|x| d.extend((*x as u64 * 10).to_le_bytes()));
        d.extend(b"TIPO\0nome\0");
        d
    }
    #[test]
    fn righe_in_mezzo() {
        let d = finta(&[1, 5, 9]);
        let o = unisci(&d, &[(7, vec![7; 8]), (2, vec![2; 8])]).unwrap();
        assert_eq!((0..5).map(|i| id(&o, i)).collect::<Vec<_>>(), [1, 2, 5, 7, 9]);
        for x in [1u64, 5, 9] {
            assert_eq!(riga(&o, x as i32).unwrap(), (x * 10).to_le_bytes());
        }
        assert_eq!((riga(&o, 7).unwrap(), riga(&o, 2).unwrap(), riga(&o, 3)), (vec![7; 8], vec![2; 8], None));
        let t = u64_(&o, 0x10);
        assert_eq!((&o[t..t + 4], &o[u64_(&o, 0x50)..][..4]), (&b"TIPO"[..], &b"nome"[..]));
        // un id gia' presente o una riga di misura diversa non passano
        assert!(unisci(&d, &[(5, vec![0; 8])]).is_none() && unisci(&d, &[(6, vec![0; 7])]).is_none());
        let c = completa(&o);
        let coda = (16 + o.len()).next_multiple_of(16);
        assert_eq!((u32_(&c, 0), u32_(&c, 4), c.len() - coda, u32_(&c, coda + 8), u32_(&c, coda + 12)), (o.len(), 5, 40, 2, 1));
    }
}
