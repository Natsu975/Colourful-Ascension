//! Mette il boss scelto nel Colosseo: riscrive la mappa e gli eventi m13_20 installati con la mod, che il gioco apre solo
//! quando ci si arriva. Signori della Notte e Sovrani Oscuri restano invece nella loro arena del giorno 3.
use crate::{cartella_dll, dcx, scrivi};
use std::{path::Path, sync::{Mutex, OnceLock}};

/// Il boss del Colosseo negli eventi, e il numero della sua copia sulla mappa: 9001 lo usano gia' i mostri che c'erano.
const NOSTRO: u32 = 13200810;
const COPIA: u32 = 9050;
/// I sei boss del Boss Rush, tre al giorno (strumenti/crea_boss_rush.py), e i nomi segnaposto che hanno nei suoi eventi.
const SEI: [u32; 6] = [13200810, 13200811, 13200812, 13200813, 13200814, 13200815];
const NOMI: [u32; 6] = [990000001, 990000002, 990000003, 990000004, 990000005, 990000006];
/// Negli eventi, l'interruttore che fa saltare i premi se e' acceso: in gruppo quello dell'arena, che li' lo e' sempre; da
/// soli uno che nel gioco e' sempre spento.
const SENZA_PREMI: u32 = 990000010;
const IN_GRUPPO: u32 = 7525;
const DA_SOLI: u32 = 6000;
/// I boss di una Boss Rush, in ordine.
pub type Sei = [&'static Voce; 6];
/// Modelli che il Colosseo carica gia' per i suoi mostri.
const DI_CASA: [&str; 3] = ["c3400", "c4270", "c4640"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dove {
    /// Modello, mente (NpcThinkParam) e scheda (NpcParam).
    Colosseo(&'static str, i32, i32),
    /// Riga di NightBossMenuParam: e' il bersaglio della spedizione.
    SuaArena(u32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Voce {
    pub id: u32,
    /// Numero corto che viaggia nel gruppo: i nemici da 0 in su, i signori da 255 in giu'. Cosi' si aggiunge in fondo a tutti e due.
    pub numero: u8,
    pub dove: Dove,
}
fn tabella() -> &'static [Voce] {
    static T: OnceLock<Vec<Voce>> = OnceLock::new();
    T.get_or_init(|| {
        let (mut su, mut giu) = (0..=u8::MAX, (0..=u8::MAX).rev());
        include_str!("../../strumenti/boss_arena.txt").lines().filter_map(|r| {
            let v: Vec<&'static str> = r.split_whitespace().collect();
            match v[..] {
                ["nemico", id, modello, mente, scheda] => Some(Voce { id: id.parse().ok()?, numero: su.next()?, dove: Dove::Colosseo(modello, mente.parse().ok()?, scheda.parse().ok()?) }),
                ["signore", id, riga] => Some(Voce { id: id.parse().ok()?, numero: giu.next()?, dove: Dove::SuaArena(riga.parse().ok()?) }),
                _ => None,
            }
        }).collect()
    })
}
pub fn cerca(id: u32) -> Option<&'static Voce> {
    tabella().iter().find(|v| v.id == id)
}
pub fn col_numero(n: u8) -> Option<&'static Voce> {
    tabella().iter().find(|v| v.numero == n)
}
/// Uno a caso fra `n`.
pub fn a_caso(n: usize) -> usize {
    use std::hash::{BuildHasher, Hasher};
    std::hash::RandomState::new().build_hasher().finish() as usize % n.max(1)
}

/// Un boss che puo' uscire a sorte nella Boss Rush, in quel posto.
struct Candidato {
    voce: &'static Voce,
    /// Primo, secondo, terzo; 3 = notte 2.
    posto: usize,
}
const POSTI: [&str; 4] = ["primo", "secondo", "terzo", "notte_2"];
/// Da questa Profondita' al terzo posto escono anche i boss della notte 2, e alla fine anche i Sovrani Oscuri.
const ALTA: u8 = 3;
/// I boss da sorteggiare, un gruppo per posto (strumenti/crea_gruppi_rush.py).
fn candidati() -> &'static [Candidato] {
    static T: OnceLock<Vec<Candidato>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../strumenti/boss_rush.txt").lines().filter(|r| !r.starts_with('#')).filter_map(|r| {
            let (posto, id) = r.split(" # ").next()?.split_once(' ')?;
            Some(Candidato { voce: da_serie(id.parse().ok()?)?, posto: POSTI.iter().position(|p| *p == posto)? })
        }).collect()
    })
}
/// I sei boss di una Boss Rush, da quello che viaggia nel gruppo: il numero corto del Signore della Notte che la chiude, quelli
/// dei tre boss del giorno 1 e la difficolta'. Quelli del giorno 2 non viaggiano: escono da questi, uguali su ogni PC.
pub fn rush(signore: u8, giorno_1: [u8; 3], grado: u8) -> Option<Sei> {
    col_numero(signore).filter(|v| matches!(v.dove, Dove::SuaArena(_)))?;
    let mut v = giorno_1.iter().map(|n| da_serie(col_numero(*n)?.id)).collect::<Option<Vec<_>>>()?;
    let mut caso = giorno_1.iter().chain([&signore, &grado]).fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
    for posto in GIORNO_2 {
        let buoni: Vec<_> = candidati().iter().filter(|c| c.posto == posto).map(|c| c.voce).filter(|x| !v.iter().any(|p| stesso(p, x))).collect();
        caso = (caso ^ caso >> 29).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v.push(*buoni.get((caso >> 33) as usize % buoni.len().max(1))?);
    }
    v.try_into().ok()
}
/// Da che gruppo escono i tre boss del giorno 2: la notte 1, poi due volte la notte 2.
const GIORNO_2: [usize; 3] = [2, 3, 3];
fn stesso(a: &Voce, b: &Voce) -> bool {
    a.id == b.id || matches!((a.dove, b.dove), (Dove::Colosseo(x, ..), Dove::Colosseo(y, ..)) if x == y)
}
/// Il Signore della Notte che chiude la Boss Rush, a caso fra quelli `aperti`, e se si puo' non quello della volta prima.
/// I Sovrani Oscuri solo nelle difficolta' alte.
pub fn signore(grado: u8, aperti: impl Fn(u32) -> bool) -> Option<&'static Voce> {
    static PRIMA: Mutex<u8> = Mutex::new(0);
    let mut prima = PRIMA.lock().unwrap();
    let si_puo = |v: &&Voce| matches!(v.dove, Dove::SuaArena(r) if aperti(r) && (r < SOVRANI_DA || grado >= ALTA));
    let v: Vec<_> = tabella().iter().filter(si_puo).collect();
    let nuovi: Vec<_> = v.iter().copied().filter(|v| v.numero != *prima).collect();
    let v = if nuovi.is_empty() { v } else { nuovi };
    let v = *v.get(a_caso(v.len()))?;
    *prima = v.numero;
    Some(v)
}
/// Riga del primo Sovrano Oscuro: prima ci sono i Signori della Notte.
const SOVRANI_DA: u32 = 10;
/// Un boss che si puo' mettere nella propria serie: tutti quelli che si affrontano al Colosseo.
pub fn da_serie(id: u32) -> Option<&'static Voce> {
    cerca(id).filter(|v| matches!(v.dove, Dove::Colosseo(..)))
}
/// Il giorno 1, coi numeri corti dei suoi boss: quelli scelti a mano restano al loro posto, gli altri si sorteggiano
/// dal gruppo di quel posto. Mai due uguali, e se si puo' nessuno della volta prima.
pub fn sorteggia(scelti: [Option<u32>; 3], grado: u8, prima: &[u32]) -> Option<[u8; 3]> {
    let mut presi = scelti.iter().flatten().map(|id| da_serie(*id)).collect::<Option<Vec<_>>>()?;
    let mut fuori = [0; 3];
    for (k, x) in scelti.into_iter().enumerate() {
        let v = match x {
            Some(id) => da_serie(id)?,
            None => {
                let del_posto = |c: &&Candidato| c.posto == k || c.posto == 3 && k == 2 && grado >= ALTA;
                let buoni: Vec<_> = candidati().iter().filter(del_posto).map(|c| c.voce).filter(|v| !presi.iter().any(|p| stesso(p, v))).collect();
                let nuovi: Vec<_> = buoni.iter().copied().filter(|v| !prima.contains(&v.id)).collect();
                let v = if nuovi.is_empty() { buoni } else { nuovi };
                *v.get(a_caso(v.len()))?
            }
        };
        presi.push(v);
        fuori[k] = v.numero;
    }
    Some(fuori)
}
/// Come sopra, ricordando cosa e' uscito.
pub fn nuova_serie(scelti: [Option<u32>; 3], grado: u8) -> Option<[u8; 3]> {
    static PRIMA: Mutex<Vec<u32>> = Mutex::new(vec![]);
    let mut prima = PRIMA.lock().unwrap();
    let v = sorteggia(scelti, grado, &prima)?;
    *prima = v.iter().filter_map(|n| Some(col_numero(*n)?.id)).collect();
    Some(v)
}

// ---- i due file ----
fn u32_(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn u64_(d: &[u8], o: usize) -> Option<usize> {
    Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?) as usize).filter(|x| *x < 0x400_0000)
}
fn metti(d: &mut [u8], o: usize, v: u32) -> Option<()> {
    d.get_mut(o..o + 4)?.copy_from_slice(&v.to_le_bytes());
    Some(())
}
/// Parola a 16 bit, fino allo zero.
fn parola(d: &[u8], o: usize) -> Option<String> {
    let v: Vec<u16> = d.get(o..)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).take(300).collect();
    String::from_utf16(&v).ok()
}
/// Riscrive una parola con una lunga uguale.
fn riscrivi(d: &mut [u8], o: usize, nuova: &str) -> Option<()> {
    let b: Vec<u8> = nuova.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    if parola(d, o)?.encode_utf16().count() * 2 != b.len() {
        return None;
    }
    d.get_mut(o..o + b.len())?.copy_from_slice(&b);
    Some(())
}
/// Dove cominciano le voci di una sezione della mappa.
fn sezione(m: &[u8], nome: &str) -> Option<Vec<usize>> {
    let mut o = 0x10;
    while o != 0 {
        let n = u32_(m, o + 4)? as usize;
        let mut v = (0..n.min(0x10000)).map(|k| u64_(m, o + 16 + 8 * k)).collect::<Option<Vec<_>>>()?;
        let dopo = v.pop()?;
        if parola(m, u64_(m, o + 8)?)? == nome {
            return Some(v);
        }
        o = dopo;
    }
    None
}
/// Un modello prende il posto di un altro, nel nome e nel percorso.
fn cambia_modello(m: &mut [u8], o: usize, nuovo: &str) -> Option<()> {
    let vecchio = parola(m, o + u64_(m, o)?)?;
    let percorso = o + u64_(m, o + 0x10)?;
    let p = parola(m, percorso)?.replace(&vecchio, nuovo);
    riscrivi(m, percorso, &p)?;
    riscrivi(m, o + u64_(m, o)?, nuovo)
}
fn parte_di(m: &[u8], chi: u32) -> Option<usize> {
    sezione(m, "PARTS_PARAM_ST")?.into_iter().find(|o| u32_(m, o + 0xc) == Some(2) && u64_(m, o + 0x60).and_then(|e| u32_(m, o + e)) == Some(chi))
}
fn metti_mostro(m: &mut [u8], parte: usize, copia: u32, quale: usize, (modello, mente, scheda): (&str, i32, i32)) -> Option<()> {
    riscrivi(m, parte + u64_(m, parte)?, &format!("{modello}_{copia}"))?;
    metti(m, parte + 8, copia)?;
    metti(m, parte + 0x14, quale as u32)?;
    let dati = parte + u64_(m, parte + 0x68)?;
    metti(m, dati + 8, mente as u32)?;
    metti(m, dati + 0xc, scheda as u32)
}
/// La mappa col boss chiesto. `None`: non e' il Colosseo dell'arena, e allora non va usata nemmeno a meta'.
fn mappa(m: &mut [u8], modello: &str, mente: i32, scheda: i32) -> Option<()> {
    let modelli = sezione(m, "MODEL_PARAM_ST")?;
    let nomi = modelli.iter().map(|o| parola(m, o + u64_(m, *o)?)).collect::<Option<Vec<_>>>()?;
    let parte = parte_di(m, NOSTRO)?;
    let quale = if DI_CASA.contains(&modello) {
        nomi.iter().position(|n| n == modello)?
    } else {
        // il posto lasciato libero per noi: l'unico mostro che non e' di casa
        let k = (0..nomi.len()).find(|k| u32_(m, modelli[*k] + 8) == Some(2) && !DI_CASA.contains(&nomi[*k].as_str()))?;
        cambia_modello(m, modelli[k], modello)?;
        k
    };
    metti_mostro(m, parte, COPIA, quale, (modello, mente, scheda))
}
/// La mappa del Boss Rush coi suoi boss. I posti liberi fra i modelli sono quelli dei segnaposto: chi ha gia' il suo (un
/// mostro di casa, un segnaposto, o lo stesso boss due volte) usa quello, gli altri prendono i posti che restano.
fn mappa_rush(m: &mut [u8], sei: &[&Voce; 6]) -> Option<()> {
    let modelli = sezione(m, "MODEL_PARAM_ST")?;
    let nomi = |m: &[u8]| modelli.iter().map(|o| parola(m, o + u64_(m, *o)?)).collect::<Option<Vec<_>>>();
    let voluti = sei.iter().map(|v| if let Dove::Colosseo(m, ..) = v.dove { Some(m) } else { None }).collect::<Option<Vec<_>>>()?;
    let posti = SEI.iter().map(|t| Some(u32_(m, parte_di(m, *t)? + 0x14)? as usize)).collect::<Option<Vec<_>>>()?;
    let prima = nomi(m)?;
    let mut liberi = posti.into_iter().filter(|q| prima.get(*q).is_some_and(|n| !voluti.contains(&n.as_str())));
    for (k, v) in sei.iter().enumerate() {
        let Dove::Colosseo(modello, mente, scheda) = v.dove else { return None };
        let quale = match nomi(m)?.iter().position(|n| n == modello) {
            Some(q) => q,
            None => {
                let q = liberi.next()?;
                cambia_modello(m, modelli[q], modello)?;
                q
            }
        };
        let parte = parte_di(m, SEI[k])?;
        metti_mostro(m, parte, COPIA + k as u32, quale, (modello, mente, scheda))?;
    }
    Some(())
}
/// Gli eventi del Boss Rush coi nomi dei suoi boss. In gruppo niente premi.
fn eventi_rush(d: &mut [u8], sei: &[&Voce; 6], gruppo: bool) -> Option<()> {
    let (l_arg, o_arg) = (u64_(d, 16 + 8 * 12)?, u64_(d, 16 + 8 * 13)?);
    if !d.starts_with(b"EVD\0") {
        return None;
    }
    let premi = (SENZA_PREMI, if gruppo { IN_GRUPPO } else { DA_SOLI });
    for (n, v) in NOMI.into_iter().zip(sei.iter().map(|v| v.id)).chain([premi]) {
        let posti: Vec<usize> = (o_arg..o_arg + l_arg).step_by(4).filter(|o| u32_(d, *o) == Some(n)).collect();
        if posti.is_empty() {
            return None;
        }
        posti.iter().try_for_each(|o| metti(d, *o, v))?;
    }
    Some(())
}
/// Gli eventi col nome del boss chiesto, nella barra della vita e quando cade. Quante volte c'era.
fn eventi(d: &mut [u8], id: u32) -> Option<usize> {
    let testa = |k: usize| u64_(d, 16 + 8 * k);
    let (n_eventi, o_eventi, o_istr, l_arg, o_arg) = (testa(0)?, testa(1)?, testa(3)?, testa(12)?, testa(13)?);
    if !d.starts_with(b"EVD\0") {
        return None;
    }
    // evento 0: chi prepara il combattimento riceve il boss, la musica e il nome
    let zero = (0..n_eventi).map(|k| o_eventi + 48 * k).find(|e| u64_(d, *e) == Some(0))?;
    let prima = (0..u64_(d, zero + 8)?).find_map(|k| {
        let i = o_istr + u64_(d, zero + 16)? + 32 * k;
        let a = o_arg + u64_(d, i + 16).filter(|_| u32_(d, i) == Some(2000) && u32_(d, i + 4) == Some(6) && u64_(d, i + 8) == Some(20))?;
        (u32_(d, a + 4) == Some(90075901) && u32_(d, a + 8) == Some(NOSTRO)).then(|| u32_(d, a + 16))?
    })?;
    let posti: Vec<usize> = (o_arg..o_arg + l_arg).step_by(4).filter(|o| u32_(d, *o) == Some(prima)).collect();
    posti.iter().try_for_each(|o| metti(d, *o, id))?;
    Some(posti.len())
}
/// Riscrive un archivio solo se cambia qualcosa, e controlla di rileggere quello che ha scritto. Si parte dal `modello`, che
/// resta com'e'; se non c'e', da quello che si trova al suo posto.
fn cambia(modello: &Path, p: &Path, f: impl FnOnce(&mut [u8]) -> Option<()>) -> Result<bool, String> {
    let e = |x: std::io::Error| x.to_string();
    let prima = dcx::apri(&std::fs::read(p).map_err(e)?)?;
    let mut dopo = match std::fs::read(modello) {
        Ok(m) => dcx::apri(&m)?,
        Err(_) => prima.clone(),
    };
    f(&mut dopo).ok_or("file diverso dal previsto")?;
    if dopo == prima {
        return Ok(false);
    }
    let c = dcx::chiudi(&dopo)?;
    if dcx::apri(&c)? != dopo {
        return Err("archivio riletto diverso".into());
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, c).and_then(|_| std::fs::rename(&tmp, p)).map_err(e)?;
    Ok(true)
}
const MAPPA: &str = "m13_20_00_00.msb.dcx";
const EVENTI: &str = "m13_20_00_00.emevd.dcx";
/// `modelli`: la cartella coi due Colossei, "solo" e "rush".
fn in_cartella(mod_: &Path, modelli: &Path, v: &Voce) -> Result<bool, String> {
    let Dove::Colosseo(modello, mente, scheda) = v.dove else { return Ok(false) };
    let da = modelli.join("solo");
    let a = cambia(&da.join(MAPPA), &mod_.join("map/mapstudio").join(MAPPA), |m| mappa(m, modello, mente, scheda)).map_err(|e| format!("mappa: {e}"))?;
    let b = cambia(&da.join(EVENTI), &mod_.join("event").join(EVENTI), |d| eventi(d, v.id).map(|_| ())).map_err(|e| format!("eventi: {e}"))?;
    Ok(a || b)
}
fn rush_in_cartella(mod_: &Path, modelli: &Path, sei: &[&Voce; 6], gruppo: bool) -> Result<bool, String> {
    let da = modelli.join("rush");
    if !c_e_rush(modelli) {
        return Err("mancano i file del Boss Rush".into());
    }
    let a = cambia(&da.join(MAPPA), &mod_.join("map/mapstudio").join(MAPPA), |m| mappa_rush(m, sei)).map_err(|e| format!("mappa: {e}"))?;
    let b = cambia(&da.join(EVENTI), &mod_.join("event").join(EVENTI), |d| eventi_rush(d, sei, gruppo)).map_err(|e| format!("eventi: {e}"))?;
    Ok(a || b)
}
/// Servono tutti e quattro: senza i due dell'arena dopo un Boss Rush non si potrebbe tornare indietro.
fn c_e_rush(modelli: &Path) -> bool {
    ["solo", "rush"].iter().all(|c| [MAPPA, EVENTI].iter().all(|f| modelli.join(c).join(f).is_file()))
}
fn cartelle() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    Some((cartella_dll()?.parent()?.join("mod"), crate::arena_dati::cartella()?.join("colosseo")))
}
/// Prepara il Colosseo per i boss di una Boss Rush. Va fatto prima di arrivarci.
pub fn prepara_rush(sei: &[&Voce; 6], gruppo: bool) -> Result<(), String> {
    let (m, da) = cartelle().ok_or("cartella della mod sconosciuta")?;
    rush_in_cartella(&m, &da, sei, gruppo)?;
    scrivi(&format!("[boss] Boss Rush pronto: {:?}, premi {}", sei.map(|v| v.id), if gruppo { "no, si e' in gruppo" } else { "si'" }));
    Ok(())
}
/// Prepara il Colosseo per questo boss. Va fatto prima di arrivarci.
pub fn prepara(v: &Voce) -> Result<(), String> {
    let (m, da) = cartelle().ok_or("cartella della mod sconosciuta")?;
    let cambiato = in_cartella(&m, &da, v)?;
    scrivi(&format!("[boss] {} pronto al suo posto{}", v.id, if cambiato { "" } else { ", c'era gia'" }));
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::arena_dati::prove::catalogo;
    #[test]
    fn tabella_completa() {
        let c = catalogo(true);
        assert_eq!(tabella().len(), c.boss.len());
        for b in &c.boss {
            let v = cerca(b.id).unwrap();
            assert_eq!(col_numero(v.numero), Some(v));
            // le prime due categorie sono Signori della Notte e Sovrani Oscuri
            assert_eq!(matches!(v.dove, Dove::SuaArena(_)), b.categorie[0] < 2, "{}", b.nome);
            if let Dove::Colosseo(m, mente, scheda) = v.dove {
                assert!(m.len() == 5 && m.starts_with('c') && m[1..].parse::<u32>().is_ok() && mente > 0 && scheda > 0);
            }
        }
        assert_eq!((cerca(902500300).unwrap().numero < 215, cerca(907500000).unwrap().numero), (true, 255));
        assert!(cerca(1).is_none() && a_caso(1) == 0 && (0..200).map(|_| a_caso(5)).max() == Some(4));
    }
    fn w16(d: &mut Vec<u8>, t: &str) {
        t.encode_utf16().chain([0]).for_each(|c| d.extend(c.to_le_bytes()));
    }
    /// Mappa finta: tre modelli e due mostri, il secondo e' il nostro.
    fn finta() -> Vec<u8> {
        let mut m = b"MSB ".to_vec();
        m.resize(0x10, 0);
        let sezione = |m: &mut Vec<u8>, nome: &str, voci: Vec<Vec<u8>>, ultima: bool| {
            let da = m.len();
            m.resize(da + 16 + 8 * (voci.len() + 1), 0);
            m[da + 4..da + 8].copy_from_slice(&(voci.len() as u32 + 1).to_le_bytes());
            let n = m.len() as u64;
            m[da + 8..da + 16].copy_from_slice(&n.to_le_bytes());
            w16(m, nome);
            for (k, v) in voci.iter().enumerate() {
                let n = m.len() as u64;
                m[da + 16 + 8 * k..da + 24 + 8 * k].copy_from_slice(&n.to_le_bytes());
                m.extend(v);
            }
            let n = if ultima { 0 } else { m.len() as u64 };
            m[da + 16 + 8 * voci.len()..da + 24 + 8 * voci.len()].copy_from_slice(&n.to_le_bytes());
        };
        let modello = |n: &str, tipo: u32| {
            let mut v = vec![0u8; 0x28];
            v[0] = 0x28;
            v[8..12].copy_from_slice(&tipo.to_le_bytes());
            w16(&mut v, n);
            let l = v.len() as u32;
            v[0x10..0x14].copy_from_slice(&l.to_le_bytes());
            w16(&mut v, &format!("W:\\chr\\{n}\\sib\\{n}.sib"));
            v
        };
        let parte = |n: &str, modello: u32, entita: u32| {
            let mut v = vec![0u8; 0x100];
            for (o, x) in [(0, 0xc0), (8, 9001), (0xc, 2), (0x14, modello), (0x60, 0x70), (0x68, 0x80), (0x70, entita), (0x88, 1), (0x8c, 2)] {
                v[o..o + 4].copy_from_slice(&u32::to_le_bytes(x));
            }
            let mut t = vec![];
            w16(&mut t, n);
            v[0xc0..0xc0 + t.len()].copy_from_slice(&t);
            v
        };
        sezione(&mut m, "MODEL_PARAM_ST", vec![modello("c3400", 2), modello("c2500", 2), modello("c4270", 2), modello("c4640", 2), modello("c0000", 4)], false);
        sezione(&mut m, "PARTS_PARAM_ST", vec![parte("c3400_9001", 0, 13200800), parte("c2500_9001", 1, NOSTRO)], true);
        m
    }
    /// Nome, copia, modello usato, mente e scheda del nostro mostro.
    fn letto(m: &[u8]) -> (String, u32, String, u32, u32) {
        let modelli = sezione(m, "MODEL_PARAM_ST").unwrap();
        let p = sezione(m, "PARTS_PARAM_ST").unwrap().into_iter().find(|o| u64_(m, o + 0x60).and_then(|e| u32_(m, o + e)) == Some(NOSTRO)).unwrap();
        let o = modelli[u32_(m, p + 0x14).unwrap() as usize];
        let y = p + u64_(m, p + 0x68).unwrap();
        let percorso = parola(m, o + u64_(m, o + 0x10).unwrap()).unwrap();
        let nome = parola(m, o + u64_(m, o).unwrap()).unwrap();
        assert_eq!(percorso.matches(&nome).count(), 2, "{percorso}");
        (parola(m, p + u64_(m, p).unwrap()).unwrap(), u32_(m, p + 8).unwrap(), nome, u32_(m, y + 8).unwrap(), u32_(m, y + 0xc).unwrap())
    }
    #[test]
    fn mappa_col_boss() {
        let mut m = finta();
        let lunga = m.len();
        // uno nuovo, uno di casa, di nuovo uno nuovo: si parte sempre da quello che c'e'
        for (n, a, b) in [("c4950", 7, 8), ("c4270", 9, 10), ("c2130", 11, 12), ("c2130", 11, 12)] {
            mappa(&mut m, n, a, b).unwrap();
            assert_eq!(letto(&m), (format!("{n}_9050"), 9050, n.to_string(), a as u32, b as u32));
        }
        assert_eq!(m.len(), lunga);
        let nomi: Vec<String> = sezione(&m, "MODEL_PARAM_ST").unwrap().iter().map(|o| parola(&m, o + 0x28).unwrap()).collect();
        assert_eq!(nomi, ["c3400", "c2130", "c4270", "c4640", "c0000"]);
        assert!(mappa(&mut finta(), "c99", 1, 1).is_none() && mappa(&mut [0; 64], "c4950", 1, 1).is_none() && mappa(&mut [], "c4950", 1, 1).is_none());
    }
    /// Con ARENA_PROVA = cartella coi file veri del Colosseo si prova anche su quelli, per tutti i boss.
    #[test]
    fn file_veri() {
        let Some(da) = std::env::var("ARENA_PROVA").ok().filter(|_| dcx::prove::oodle()) else { return };
        let qui = std::env::temp_dir().join(format!("boss_prova_{}", std::process::id()));
        for f in ["map/mapstudio/m13_20_00_00.msb.dcx", "event/m13_20_00_00.emevd.dcx"] {
            std::fs::create_dir_all(qui.join(f).parent().unwrap()).unwrap();
            std::fs::copy(Path::new(&da).join(f), qui.join(f)).unwrap();
        }
        let leggi = |f: &str| dcx::apri(&std::fs::read(qui.join(f)).unwrap()).unwrap();
        let (m0, e0) = (leggi("map/mapstudio/m13_20_00_00.msb.dcx"), leggi("event/m13_20_00_00.emevd.dcx"));
        for v in tabella() {
            let Dove::Colosseo(modello, mente, scheda) = v.dove else { continue };
            in_cartella(&qui, Path::new("non c'e'"), v).unwrap();
            let (m, mut e) = (leggi("map/mapstudio/m13_20_00_00.msb.dcx"), leggi("event/m13_20_00_00.emevd.dcx"));
            assert_eq!(letto(&m), (format!("{modello}_9050"), 9050, modello.to_string(), mente as u32, scheda as u32));
            assert!(m.len() == m0.len() && m.iter().zip(&m0).filter(|x| x.0 != x.1).count() < 60, "{}", v.id);
            // tornando al boss di partenza gli eventi sono quelli di kyrei71
            assert_eq!(eventi(&mut e, 902500300), Some(7));
            assert!(e == e0 && !in_cartella(&qui, Path::new("non c'e'"), v).unwrap());
        }
        std::fs::remove_dir_all(qui).unwrap();
    }
    /// Un gruppo per posto, coi boss giusti del catalogo e abbastanza scelta anche da soli, dove serve il premio.
    #[test]
    fn gruppi_del_sorteggio() {
        let c = catalogo(true);
        let righe = include_str!("../../strumenti/boss_rush.txt").lines().filter(|r| !r.starts_with('#')).count();
        assert_eq!(candidati().len(), righe, "una riga non si legge");
        let cat = |x: &Candidato, quale: usize| c.boss.iter().find(|b| b.id == x.voce.id).unwrap().categorie.contains(&quale);
        for (posto, nome) in POSTI.iter().enumerate() {
            let v: Vec<_> = candidati().iter().filter(|x| x.posto == posto).collect();
            assert!(v.len() >= 20, "{nome} {}", v.len());
            for x in &v {
                // categorie del catalogo: 2 e 3 le notti, 4 minori, 5 luoghi
                let giusto = match posto {
                    0 | 1 => (cat(x, 4) || cat(x, 5)) && !cat(x, 2) && !cat(x, 3),
                    2 => cat(x, 2),
                    _ => cat(x, 3) && !cat(x, 2),
                };
                assert!(giusto && v.iter().filter(|y| y.voce.id == x.voce.id).count() == 1, "{nome} {}", x.voce.id);
            }
        }
    }
    /// Centinaia di sorteggi: ogni boss dal gruppo del suo posto, niente doppioni, niente boss della volta prima.
    #[test]
    fn sorteggio() {
        let modello = |v: &Voce| if let Dove::Colosseo(m, ..) = v.dove { m } else { panic!() };
        let sta = |v: &Voce, k: usize, grado: u8| candidati().iter().any(|c| c.voce.id == v.id && (c.posto == k || c.posto == 3 && k == 2 && grado >= ALTA));
        for grado in [0, 2, 3, 5] {
            let (mut prima, mut visti, mut giorno_2, mut notte_2) = (vec![], std::collections::HashSet::new(), std::collections::HashSet::new(), 0);
            for _ in 0..600 {
                let (fine, giorno_1) = (signore(grado, |_| true).unwrap().numero, sorteggia([None; 3], grado, &prima).unwrap());
                let t = rush(fine, giorno_1, grado).unwrap();
                // su ogni PC gli stessi sei
                assert_eq!(rush(fine, giorno_1, grado).unwrap().map(|v| v.id), t.map(|v| v.id));
                assert!((0..3).all(|k| sta(t[k], k, grado)), "{:?}", t.map(|v| v.id));
                let del = |v: &Voce, posto: usize| candidati().iter().any(|c| c.voce.id == v.id && c.posto == posto);
                assert!(del(t[3], 2) && del(t[4], 3) && del(t[5], 3));
                assert_eq!(t.iter().map(|v| modello(v)).collect::<std::collections::HashSet<_>>().len(), 6);
                assert!(t[..3].iter().all(|v| !prima.contains(&v.id)));
                prima = t[..3].iter().map(|v| v.id).collect();
                giorno_2.insert(t[3..].iter().map(|v| v.id).collect::<Vec<_>>());
                notte_2 += candidati().iter().any(|c| c.posto == 3 && c.voce.id == t[2].id) as usize;
                visti.insert(prima.clone());
            }
            assert!(visti.len() > 550 && giorno_2.len() > 550, "poche serie diverse: {} {}", visti.len(), giorno_2.len());
            assert_eq!(notte_2 > 0, grado >= ALTA);
        }
        let t = [(); 2].map(|_| nuova_serie([None; 3], 0).unwrap());
        assert!(t[0].iter().all(|x| !t[1].contains(x)));
    }
    /// Il Signore della fine: solo fra quelli sbloccati, i Sovrani Oscuri solo nelle difficolta' alte, mai due volte di fila.
    #[test]
    fn signore_della_fine() {
        let riga = |v: &Voce| if let Dove::SuaArena(r) = v.dove { r } else { panic!() };
        for grado in 0..6 {
            let mut visti = std::collections::HashSet::new();
            let mut prima = 0;
            for _ in 0..400 {
                let v = signore(grado, |r| r != 4).unwrap();
                assert!(v.numero != prima && riga(v) != 4);
                prima = v.numero;
                visti.insert(riga(v));
            }
            assert_eq!(visti.iter().any(|r| *r >= SOVRANI_DA), grado >= ALTA);
            assert_eq!(visti.len(), if grado >= ALTA { 17 } else { 9 });
        }
        // uno solo sbloccato esce sempre, nessuno sbloccato no
        assert!((0..3).all(|_| signore(0, |r| r == 2).map(riga) == Some(2)) && signore(0, |_| false).is_none() && signore(0, |r| r > 9).is_none());
        // i nomi coi numeri di riga: da 10 in su sono i Sovrani Oscuri
        let c = include_str!("../../arena/catalogo.json");
        assert!(tabella().iter().filter(|v| matches!(v.dove, Dove::SuaArena(_))).all(|v| c.contains(&v.id.to_string())));
    }
    /// La serie del giocatore: i boss scelti restano al loro posto, gli altri escono dal gruppo giusto; i signori non ci vanno.
    #[test]
    fn serie_tua() {
        let (a, b) = (904290310, 903050600);
        for _ in 0..300 {
            let t = rush(255, sorteggia([Some(a), None, Some(b)], 0, &[a, b]).unwrap(), 0).unwrap();
            assert!(t[0].id == a && t[2].id == b && candidati().iter().any(|c| c.posto == 1 && c.voce.id == t[1].id));
        }
        // lo stesso boss tre volte si puo'
        assert!(rush(255, sorteggia([Some(a); 3], 0, &[]).unwrap(), 0).unwrap()[..3].iter().all(|v| v.id == a));
        assert!(sorteggia([Some(907500000), None, None], 0, &[]).is_none() && sorteggia([Some(1), None, None], 0, &[]).is_none());
        // i boss sono nemici e alla fine c'e' un signore: tutto il resto, comprese le serie delle versioni di prima, no
        assert!(rush(255, [255, 0, 0], 0).is_none() && rush(255, [223, 0, 0], 0).is_none() && (0..238).all(|n| rush(n, [0; 3], 0).is_none()) && (238..=255).all(|n| rush(n, [0; 3], 0).is_some()));
    }
    /// Con COLOSSEO = cartella scritta da crea_boss_rush.py: serie di ogni tipo, e ritorno all'arena.
    #[test]
    fn rush_vero() {
        let Some(da) = std::env::var("COLOSSEO").ok().filter(|_| dcx::prove::oodle()) else { return };
        let da = Path::new(&da);
        let qui = std::env::temp_dir().join(format!("rush_prova_{}", std::process::id()));
        for (c, f) in [("map/mapstudio", MAPPA), ("event", EVENTI)] {
            std::fs::create_dir_all(qui.join(c)).unwrap();
            std::fs::copy(da.join("solo").join(f), qui.join(c).join(f)).unwrap();
        }
        let leggi = |c: &str, f: &str| dcx::apri(&std::fs::read(qui.join(c).join(f)).unwrap()).unwrap();
        let prima = (leggi("map/mapstudio", MAPPA), leggi("event", EVENTI));
        // oltre a quelle a sorte, quelle fatte a mano: boss di casa, uguali fra loro, coi modelli dei segnaposto, e ognuno in ogni posto
        let col = |modello: &str| tabella().iter().find(|v| matches!(v.dove, Dove::Colosseo(m, ..) if m == modello));
        let casa: Vec<_> = DI_CASA.iter().chain(&["c2130", "c2140", "c2190", "c2120", "c3010", "c3050"]).filter_map(|m| col(m)).collect();
        assert!(casa.len() >= 4, "{}", casa.len());
        let mut serie: Vec<Sei> = (0..20).map(|k| rush(238 + k, sorteggia([None; 3], k % 6, &[]).unwrap(), k % 6).unwrap()).take(18).collect();
        let altro = cerca(904290310).unwrap();
        for (k, a) in casa.iter().enumerate() {
            let b = casa[(k + 1) % casa.len()];
            for t in [[*a, b, altro], [altro, *a, b], [b, altro, *a], [*a, *a, altro], [*a, *a, *a], [altro, altro, *a]] {
                serie.push([t[0], t[1], t[2], t[2], t[0], t[1]]);
                serie.push(rush(255, t.map(|v| v.numero), 0).unwrap());
            }
        }
        let nemici: Vec<_> = tabella().iter().filter(|v| da_serie(v.id).is_some()).collect();
        serie.extend((0..nemici.len()).step_by(5).map(|k| std::array::from_fn(|j| nemici[(k + j * 37) % nemici.len()])));
        for sei in &serie {
            // da soli e in gruppo cambia solo l'interruttore dei premi, nelle sei pause
            rush_in_cartella(&qui, da, sei, false).unwrap();
            let soli = leggi("event", EVENTI);
            assert!(rush_in_cartella(&qui, da, sei, true).unwrap() && !rush_in_cartella(&qui, da, sei, true).unwrap());
            let gruppo = leggi("event", EVENTI);
            let diversi: Vec<_> = soli.chunks_exact(4).zip(gruppo.chunks_exact(4)).filter(|(a, b)| a != b).collect();
            assert!(diversi.len() == 6 && diversi.iter().all(|(a, b)| **a == DA_SOLI.to_le_bytes() && **b == IN_GRUPPO.to_le_bytes()), "{}", diversi.len());
            let (m, e) = (leggi("map/mapstudio", MAPPA), leggi("event", EVENTI));
            let modelli = sezione(&m, "MODEL_PARAM_ST").unwrap();
            let nome = |o: usize| parola(&m, o + u64_(&m, o).unwrap()).unwrap();
            for (k, v) in sei.iter().enumerate() {
                let Dove::Colosseo(modello, mente, scheda) = v.dove else { panic!() };
                let p = parte_di(&m, SEI[k]).unwrap();
                let y = p + u64_(&m, p + 0x68).unwrap();
                assert_eq!((nome(p), nome(modelli[u32_(&m, p + 0x14).unwrap() as usize])), (format!("{modello}_{}", 9050 + k), modello.to_string()));
                assert_eq!((u32_(&m, y + 8), u32_(&m, y + 0xc)), (Some(mente as u32), Some(scheda as u32)));
                assert!(e.chunks_exact(4).any(|x| x == v.id.to_le_bytes()) && !e.chunks_exact(4).any(|x| x == NOMI[k].to_le_bytes()));
            }
            let mut tutti: Vec<String> = modelli.iter().map(|o| nome(*o)).collect();
            let quanti = tutti.len();
            tutti.sort();
            tutti.dedup();
            assert_eq!(tutti.len(), quanti, "modello doppio");
        }
        // dopo un Boss Rush l'arena torna com'era
        assert!(in_cartella(&qui, da, cerca(902500300).unwrap()).unwrap());
        let mut dopo = (leggi("map/mapstudio", MAPPA), leggi("event", EVENTI));
        let mut p = prima.clone();
        mappa(&mut p.0, "c2500", 1, 1).and(mappa(&mut dopo.0, "c2500", 1, 1)).unwrap();
        assert!(p == dopo);
        std::fs::remove_dir_all(qui).unwrap();
    }
}
