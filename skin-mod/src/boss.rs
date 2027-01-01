//! Mette il boss scelto nel Colosseo: riscrive la mappa e gli eventi m13_20 installati con la mod, che il gioco apre solo
//! quando ci si arriva. Signori della Notte e Sovrani Oscuri restano invece nella loro arena del giorno 3.
use crate::{cartella_dll, dcx, evocatori, invasori, scrivi};
use std::{path::Path, sync::{Mutex, OnceLock}};

/// Il boss del Colosseo negli eventi, e il numero della sua copia sulla mappa: 9001 lo usano gia' i mostri che c'erano.
const NOSTRO: u32 = 13200810;
const COPIA: u32 = 9050;
/// I boss del Boss Rush, sei al Colosseo (strumenti/crea_boss_rush.py) e nove nella torre (strumenti/crea_torre.py), e i nomi
/// segnaposto che hanno nei suoi eventi.
const BOSS_RUSH: [u32; 9] = [13200810, 13200811, 13200812, 13200813, 13200814, 13200815, 13200816, 13200817, 13200818];
const NOMI: [u32; 9] = [990000001, 990000002, 990000003, 990000004, 990000005, 990000006, 990000007, 990000008, 990000009];
/// Negli eventi, l'interruttore che fa saltare i premi se e' acceso: ci va uno che nel gioco e' sempre spento. Escono anche in gruppo:
/// come quelli del gioco li fa uscire ogni PC per se', quindi ognuno vede i suoi e non si sommano.
const SENZA_PREMI: u32 = 990000010;
const SEMPRE_SPENTO: u32 = 6000;
/// I boss di una Boss Rush, in ordine.
pub type Serie = Vec<&'static Voce>;
/// Quanti sono nella torre: tre per piano.
pub const NELLA_TORRE: usize = 9;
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
/// I boss che ci sono: quelli del gioco, e in fondo quelli di un pacchetto a parte.
pub(crate) fn tabella() -> &'static [Voce] {
    static T: OnceLock<Vec<Voce>> = OnceLock::new();
    T.get_or_init(|| voci(aggiunti()))
}
/// Righe `nemico`, come in boss_arena.txt, di un pacchetto che mette nel gioco altri boss: arena/boss_aggiunti.txt. Vuoto se non c'e'.
pub(crate) fn aggiunti() -> &'static str {
    static T: OnceLock<String> = OnceLock::new();
    T.get_or_init(|| if cfg!(test) { std::env::var("BOSS_IN_PIU").ok().and_then(|p| std::fs::read_to_string(p).ok()) } else { crate::arena_dati::leggi_file("boss_aggiunti.txt") }.unwrap_or_default())
}
/// Come sopra, ma solo se il gioco e' partito con quel pacchetto: l'elenco puo' esserci anche quando i suoi boss non ci sono.
pub(crate) fn aggiunti_presenti() -> &'static str {
    let del_gioco = voci("").len();
    let c_e = |v: &Voce| matches!(v.dove, Dove::Colosseo(_, _, scheda) if crate::tabelle::riga_del_tipo("NPC_PARAM_ST", scheda).is_some());
    // i signori stanno in mezzo solo nel file del gioco: quelli aggiunti sono tutti in fondo
    if tabella().get(del_gioco).is_some_and(c_e) { aggiunti() } else { "" }
}
fn voci(aggiunti: &'static str) -> Vec<Voce> {
    let (mut su, mut giu) = (0..=u8::MAX, (0..=u8::MAX).rev());
    let mut v: Vec<Voce> = vec![];
    let suoi = aggiunti.lines().filter(|r| r.starts_with("nemico "));
    for r in include_str!("../../strumenti/boss_arena.txt").lines().chain(suoi) {
        let parole: Vec<&'static str> = r.split('#').next().unwrap_or_default().split_whitespace().collect();
        let nuova = || match parole[..] {
            ["nemico", id, modello, mente, scheda] => Some((id.parse().ok()?, Dove::Colosseo(modello, mente.parse().ok()?, scheda.parse().ok()?))),
            ["signore", id, riga] => Some((id.parse().ok()?, Dove::SuaArena(riga.parse().ok()?))),
            _ => None,
        };
        let Some((id, dove)) = nuova().filter(|(id, _)| v.iter().all(|x| x.id != *id)) else { continue };
        let numero = if matches!(dove, Dove::Colosseo(..)) { su.next() } else { giu.next() };
        // i nemici salgono e i signori scendono: dove si incontrano non c'e' piu' posto
        let Some(numero) = numero.filter(|n| v.iter().all(|x| x.numero != *n)) else { break };
        v.push(Voce { id, numero, dove });
    }
    v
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

/// Un dado che dallo stesso seme tira sempre gli stessi numeri: quello che esce da qui e' uguale su tutti i PC del gruppo.
pub fn dado(mut caso: u64) -> impl FnMut(usize) -> usize {
    move |n| {
        caso = (caso ^ caso >> 29).wrapping_mul(0xbf58_476d_1ce4_e5b9).wrapping_add(1);
        (caso >> 33) as usize % n.max(1)
    }
}
/// Il seme di una partita: i suoi boss, che sono gli stessi per tutto il gruppo.
pub fn seme(serie: &[&Voce]) -> u64 {
    serie.iter().flat_map(|v| v.id.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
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
/// I temi della torre, nell'ordine di strumenti/temi_boss.txt.
fn temi() -> &'static (Vec<&'static str>, Vec<(u32, usize)>) {
    static T: OnceLock<(Vec<&'static str>, Vec<(u32, usize)>)> = OnceLock::new();
    T.get_or_init(|| {
        let mut nomi = vec![];
        let di = include_str!("../../strumenti/temi_boss.txt").lines().filter(|r| !r.starts_with('#')).filter_map(|r| {
            let (tema, id) = r.split(" # ").next()?.split_once(' ')?;
            let k = nomi.iter().position(|n| *n == tema).unwrap_or_else(|| { nomi.push(tema); nomi.len() - 1 });
            Some((id.parse().ok()?, k))
        }).collect();
        (nomi, di)
    })
}
fn tema(id: u32) -> Option<usize> {
    temi().1.iter().find(|t| t.0 == id).map(|t| t.1)
}
/// Con che cose si arreda ogni piano: quelle del tema che fra i suoi tre boss c'e' di piu' (alla pari, del primo che ne ha uno), mai
/// lo stesso di un piano piu' in basso.
fn temi_dei_piani(serie: &[&Voce]) -> Vec<usize> {
    serie.chunks(3).fold(vec![], |mut usati, boss| {
        let t: Vec<usize> = boss.iter().filter_map(|v| tema(v.id)).filter(|t| !usati.contains(t)).collect();
        let quanti = |x: usize| t.iter().filter(|y| **y == x).count();
        let resta = (0..temi().0.len()).find(|t| !usati.contains(t)).unwrap_or(0);
        usati.push(t.iter().copied().rev().max_by_key(|x| quanti(*x)).unwrap_or(resta));
        usati
    })
}
/// I nove boss della torre, tre per piano: quelli del primo sono quelli del giorno 1, gli altri escono da quello che viaggia
/// nel gruppo. `sorte`: da soli cambia a ogni partenza, se no con lo stesso giorno 1 e lo stesso Signore salendo si trovavano
/// sempre gli stessi; in gruppo e' zero, perche' non viaggia e deve essere uguale per tutti.
pub fn torre(signore: u8, giorno_1: [u8; 3], grado: u8, sorte: u8) -> Option<Serie> {
    col_numero(signore).filter(|v| matches!(v.dove, Dove::SuaArena(_)))?;
    let mut v = giorno_1.iter().map(|n| da_serie(col_numero(*n)?.id)).collect::<Option<Vec<_>>>()?;
    let mut uno = dado(giorno_1.iter().chain([&signore, &grado]).chain(Some(&sorte).filter(|s| **s > 0)).fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)));
    for posti in DELLA_TORRE[1..].iter().flatten() {
        let buoni: Vec<_> = candidati().iter().filter(|c| posti.contains(&c.posto)).map(|c| c.voce).filter(|x| !v.iter().any(|p| stesso(p, x))).collect();
        v.push(*buoni.get(uno(buoni.len()))?);
    }
    Some(v)
}
/// Se la Boss Rush di questa partita si fa nella torre: se c'e'. In gruppo sempre: si incontra solo chi ha questa stessa
/// versione, e la mappa deve essere la stessa per tutti.
pub fn si_fa_nella_torre(gruppo: bool) -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    gruppo || *C.get_or_init(|| cartelle().is_some_and(|c| c_e_torre(&c.1)))
}
/// I sei boss di una Boss Rush, da quello che viaggia nel gruppo: il numero corto del Signore della Notte che la chiude, quelli
/// dei tre boss del giorno 1 e la difficolta'. Quelli del giorno 2 non viaggiano: escono da questi, uguali su ogni PC.
pub fn rush(signore: u8, giorno_1: [u8; 3], grado: u8) -> Option<Serie> {
    col_numero(signore).filter(|v| matches!(v.dove, Dove::SuaArena(_)))?;
    let mut v = giorno_1.iter().map(|n| da_serie(col_numero(*n)?.id)).collect::<Option<Vec<_>>>()?;
    let mut caso = giorno_1.iter().chain([&signore, &grado]).fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3));
    for posto in GIORNO_2 {
        let buoni: Vec<_> = candidati().iter().filter(|c| c.posto == posto).map(|c| c.voce).filter(|x| !v.iter().any(|p| stesso(p, x))).collect();
        caso = (caso ^ caso >> 29).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v.push(*buoni.get((caso >> 33) as usize % buoni.len().max(1))?);
    }
    Some(v)
}
/// Da che gruppo escono i tre boss del giorno 2: la notte 1, poi due volte la notte 2.
const GIORNO_2: [usize; 3] = [2, 3, 3];
/// Da che gruppi esce ogni boss della torre, tre per piano: sempre piu' forti, boss della mappa, poi della notte 1, poi della notte 2.
/// Il primo di ogni piano nuovo puo' venire anche dal gruppo di prima. Un tema per piano non si chiede piu': coi soli boss di quel
/// tema la scelta erano tre o quattro nomi, e si trovavano sempre gli stessi.
const DELLA_TORRE: [[&[usize]; 3]; 3] = [[&[0], &[0], &[0, 1]], [&[1, 2], &[2], &[2]], [&[2, 3], &[3], &[3]]];
fn stesso(a: &Voce, b: &Voce) -> bool {
    a.id == b.id || matches!((a.dove, b.dove), (Dove::Colosseo(x, ..), Dove::Colosseo(y, ..)) if x == y)
}
/// Il Signore della Notte che chiude la Boss Rush, a caso fra quelli `aperti`, e se si puo' non quello della volta prima.
/// I Sovrani Oscuri solo nelle difficolta' alte.
pub fn signore(grado: u8, aperti: impl Fn(u32) -> bool) -> Option<&'static Voce> {
    static PRIMA: Mutex<u8> = Mutex::new(0);
    signore_dopo(&mut PRIMA.lock().unwrap(), grado, aperti)
}
fn signore_dopo(prima: &mut u8, grado: u8, aperti: impl Fn(u32) -> bool) -> Option<&'static Voce> {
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
    sorteggia_di(scelti, grado, prima, false)
}
/// Come sopra. `in_torre`: e' il primo piano della torre, coi suoi gruppi.
fn sorteggia_di(scelti: [Option<u32>; 3], grado: u8, prima: &[u32], in_torre: bool) -> Option<[u8; 3]> {
    let mut presi = scelti.iter().flatten().map(|id| da_serie(*id)).collect::<Option<Vec<_>>>()?;
    let mut fuori = [0; 3];
    for (k, x) in scelti.into_iter().enumerate() {
        let v = match x {
            Some(id) => da_serie(id)?,
            None => {
                let del_posto = |c: &&Candidato| match in_torre {
                    true => DELLA_TORRE[0][k].contains(&c.posto),
                    false => c.posto == k || c.posto == 3 && k == 2 && grado >= ALTA,
                };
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
pub fn nuova_serie(scelti: [Option<u32>; 3], grado: u8, in_torre: bool) -> Option<[u8; 3]> {
    static PRIMA: Mutex<Vec<u32>> = Mutex::new(vec![]);
    let mut prima = PRIMA.lock().unwrap();
    let v = sorteggia_di(scelti, grado, &prima, in_torre)?;
    *prima = v.iter().filter_map(|n| Some(col_numero(*n)?.id)).collect();
    Some(v)
}

/// Boss e Signori delle ultime Boss Rush, dalla piu' vecchia: restano su file, se no a ogni avvio del gioco si ricomincia.
const VISTI: &str = "gia_visti.txt";
const RICORDA: usize = 8;
/// Quante partite si provano a sorteggiare per tenere quella meno vista.
const PROVE: usize = 120;
/// Una partita nuova: il giorno 1, il Signore che la chiude e la sorte dei piani sopra. Fra tante sorteggiate vince quella con meno boss
/// delle ultime volte: cosi' cambia anche in gruppo, dove i piani sopra escono dagli altri due.
pub fn partita(scelti: [Option<u32>; 3], grado: u8, aperti: impl Fn(u32) -> bool, in_torre: bool, soli: bool) -> Result<([u8; 3], &'static Voce, u8), &'static str> {
    let prima = gia_visti(|v| v.clone());
    let mut meglio: Option<(usize, [u8; 3], &'static Voce, u8, Vec<u32>)> = None;
    for _ in 0..PROVE {
        let tua = nuova_serie(scelti, grado, in_torre).ok_or("Uno di questi boss non c'è più: scegline un altro")?;
        let fine = signore(grado, &aperti).ok_or("Nessun Signore della Notte è ancora sbloccato")?;
        let sorte = 1 + a_caso(255) as u8;
        let serie = if in_torre { torre(fine.numero, tua, grado, if soli { sorte } else { 0 }) } else { rush(fine.numero, tua, grado) }.ok_or("serie sconosciuta")?;
        let tutti: Vec<u32> = serie.iter().map(|v| v.id).chain([fine.id]).collect();
        let visti = prima.iter().enumerate().map(|(k, v)| (k + 1) * tutti.iter().filter(|id| v.contains(id)).count()).sum();
        if meglio.as_ref().is_none_or(|m| visti < m.0) {
            meglio = Some((visti, tua, fine, sorte, tutti));
        }
    }
    let (_, tua, fine, sorte, tutti) = meglio.ok_or("serie sconosciuta")?;
    ricorda(tutti);
    Ok((tua, fine, sorte))
}
fn gia_visti<R>(f: impl FnOnce(&mut Vec<Vec<u32>>) -> R) -> R {
    static PRIMA: Mutex<Option<Vec<Vec<u32>>>> = Mutex::new(None);
    f(PRIMA.lock().unwrap().get_or_insert_with(|| {
        let f = if cfg!(test) { None } else { crate::arena_dati::leggi_file(VISTI) };
        f.unwrap_or_default().lines().map(|r| r.split_whitespace().filter_map(|n| n.parse().ok()).collect()).collect()
    }))
}
/// Boss e Signore di una partita appena decisa, anche da un compagno: le prossime volte escono piu' di rado.
pub fn ricorda(tutti: Vec<u32>) {
    gia_visti(|prima| {
        if prima.last() == Some(&tutti) {
            return;
        }
        prima.push(tutti);
        let troppi = prima.len().saturating_sub(RICORDA);
        prima.drain(..troppi);
        if !cfg!(test) {
            let testo: Vec<String> = prima.iter().map(|v| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")).collect();
            if let Err(e) = crate::arena_dati::salva_in(VISTI, &testo.join("\n")) {
                scrivi(&format!("[boss] boss gia' visti non salvati: {e}"));
            }
        }
    })
}

// ---- i due file ----
pub fn u32_(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
pub fn u64_(d: &[u8], o: usize) -> Option<usize> {
    Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?) as usize).filter(|x| *x < 0x400_0000)
}
pub fn metti(d: &mut [u8], o: usize, v: u32) -> Option<()> {
    d.get_mut(o..o + 4)?.copy_from_slice(&v.to_le_bytes());
    Some(())
}
/// Parola a 16 bit, fino allo zero.
pub fn parola(d: &[u8], o: usize) -> Option<String> {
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
pub fn sezione(m: &[u8], nome: &str) -> Option<Vec<usize>> {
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
pub fn cambia_modello(m: &mut [u8], o: usize, nuovo: &str) -> Option<()> {
    let vecchio = parola(m, o + u64_(m, o)?)?;
    let percorso = o + u64_(m, o + 0x10)?;
    let p = parola(m, percorso)?.replace(&vecchio, nuovo);
    riscrivi(m, percorso, &p)?;
    riscrivi(m, o + u64_(m, o)?, nuovo)
}
pub fn parte_di(m: &[u8], chi: u32) -> Option<usize> {
    sezione(m, "PARTS_PARAM_ST")?.into_iter().find(|o| u32_(m, o + 0xc) == Some(2) && u64_(m, o + 0x60).and_then(|e| u32_(m, o + e)) == Some(chi))
}
pub fn metti_mostro(m: &mut [u8], parte: usize, copia: u32, quale: usize, (modello, mente, scheda): (&str, i32, i32)) -> Option<()> {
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
fn mappa_rush(m: &mut [u8], serie: &[&Voce]) -> Option<()> {
    let modelli = sezione(m, "MODEL_PARAM_ST")?;
    let nomi = |m: &[u8]| modelli.iter().map(|o| parola(m, o + u64_(m, *o)?)).collect::<Option<Vec<_>>>();
    let voluti = serie.iter().map(|v| if let Dove::Colosseo(m, ..) = v.dove { Some(m) } else { None }).collect::<Option<Vec<_>>>()?;
    let posti = BOSS_RUSH.iter().take(serie.len()).map(|t| Some(u32_(m, parte_di(m, *t)? + 0x14)? as usize)).collect::<Option<Vec<_>>>()?;
    let prima = nomi(m)?;
    let mut liberi = posti.into_iter().filter(|q| prima.get(*q).is_some_and(|n| !voluti.contains(&n.as_str())));
    for (k, v) in serie.iter().enumerate() {
        let Dove::Colosseo(modello, mente, scheda) = v.dove else { return None };
        let quale = match nomi(m)?.iter().position(|n| n == modello) {
            Some(q) => q,
            None => {
                let q = liberi.next()?;
                cambia_modello(m, modelli[q], modello)?;
                q
            }
        };
        let parte = parte_di(m, BOSS_RUSH[k])?;
        metti_mostro(m, parte, COPIA + k as u32, quale, (modello, mente, scheda))?;
    }
    Some(())
}
/// Dove cominciano i numeri delle cose a tema nella torre (crea_torre.py): cento per tema, tutte messe al primo piano.
const PRIMO_ARREDO: u32 = 13204000;
/// Per portarle a un altro piano: quanto piu' su, e di quanti gradi e' girata la sua porta d'ingresso da quella del primo.
const PIANI: [(f32, f32); 3] = [(0.0, 0.0), (31.09, 72.0), (62.09, 0.0)];
const SOTTO_TERRA: f32 = -3000.0;
/// Le cose dei tre temi vanno ognuna al suo piano; tutte le altre sotto terra. Dice quante ne sono rimaste.
fn arreda(m: &mut [u8], temi_piani: &[usize]) -> Option<usize> {
    let mut restano = 0;
    for o in sezione(m, "PARTS_PARAM_ST")? {
        let chi = u64_(m, o + 0x60).and_then(|e| u32_(m, o + e))?;
        let Some(n) = chi.checked_sub(PRIMO_ARREDO).map(|n| n as usize).filter(|n| *n < 100 * temi().0.len()) else { continue };
        let Some((su, gradi)) = temi_piani.iter().position(|t| *t == n / 100).and_then(|p| PIANI.get(p)) else {
            metti(m, o + 36, SOTTO_TERRA.to_bits())?;
            continue;
        };
        let v = |k| u32_(m, o + k).map(f32::from_bits);
        let (x, y, z, giro, (sin, cos)) = (v(32)?, v(36)?, v(40)?, v(48)?, gradi.to_radians().sin_cos());
        for (k, n) in [(32, x * cos + z * sin), (36, y + su), (40, z * cos - x * sin), (48, giro + gradi)] {
            metti(m, o + k, n.to_bits())?;
        }
        restano += 1;
    }
    Some(restano)
}
/// Le due chiese dove si prende un'ampolla (crea_torre.py), cento numeri l'una.
#[cfg(test)]
const PRIMO_ALTARE: u32 = 13203400;
#[cfg(test)]
const A_ALTARE: usize = 100;
#[cfg(test)]
const ALTARI: usize = 2;
/// Gli eventi del Boss Rush coi nomi dei suoi boss, coi premi, e nella torre con gli invasori.
fn eventi_rush(d: &mut [u8], serie: &[&Voce], invasioni: &[(u32, u32)]) -> Option<()> {
    let (l_arg, o_arg) = (u64_(d, 16 + 8 * 12)?, u64_(d, 16 + 8 * 13)?);
    if !d.starts_with(b"EVD\0") {
        return None;
    }
    for (n, v) in NOMI.into_iter().zip(serie.iter().map(|v| v.id)).chain([(SENZA_PREMI, SEMPRE_SPENTO)]).chain(invasioni.iter().copied()) {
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
/// Le reti su cui camminano i boss, l'indice dei muri invisibili, le luci e l'esposizione: nella torre i suoi, al Colosseo quelli
/// del gioco.
const RETI: [&str; 6] = ["m13_20_00_00.nva.dcx", "m13_20_00_00.nvmhktbnd.dcx", "h13_20_00_00.hkxbhd", "l13_20_00_00.hkxbhd", "m13_20_00_00_0000.btl.dcx", "m13_20_0000.gparam.dcx"];
/// Dove il gioco cerca uno di quei file.
fn dove_sta(f: &str) -> &'static str {
    if f.contains(".gparam.") { "param/drawparam" } else { "map/m13/m13_20_00_00" }
}
/// Le copia dal modello solo se sono diverse. Se il modello non le ha si lascia tutto com'e'.
fn reti(mod_: &Path, da: &Path) -> Result<bool, String> {
    let mut cambiate = false;
    if !RETI.iter().all(|f| da.join(f).is_file()) {
        return Ok(false);
    }
    for f in RETI {
        let dove = mod_.join(dove_sta(f));
        std::fs::create_dir_all(&dove).map_err(|e| e.to_string())?;
        let p = dove.join(f);
        let nuova = std::fs::read(da.join(f)).map_err(|e| e.to_string())?;
        if std::fs::read(&p).is_ok_and(|v| v == nuova) {
            continue;
        }
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, nuova).and_then(|_| std::fs::rename(&tmp, &p)).map_err(|e| e.to_string())?;
        cambiate = true;
    }
    Ok(cambiate)
}
/// `modelli`: la cartella coi due Colossei, "solo" e "rush".
fn in_cartella(mod_: &Path, modelli: &Path, v: &Voce) -> Result<bool, String> {
    let Dove::Colosseo(modello, mente, scheda) = v.dove else { return Ok(false) };
    let da = modelli.join("solo");
    let a = cambia(&da.join(MAPPA), &mod_.join("map/mapstudio").join(MAPPA), |m| mappa(m, modello, mente, scheda).and_then(|_| evocatori::mappa(m, &[v], &[NOSTRO])).map(|_| ())).map_err(|e| format!("mappa: {e}"))?;
    let b = cambia(&da.join(EVENTI), &mod_.join("event").join(EVENTI), |d| eventi(d, v.id).and_then(|_| evocatori::eventi(d, &[v], &[NOSTRO]))).map_err(|e| format!("eventi: {e}"))?;
    let c = reti(mod_, &da).map_err(|e| format!("reti: {e}"))?;
    Ok(a || b || c)
}
/// Nella torre se i boss sono nove, se no al Colosseo.
fn rush_in_cartella(mod_: &Path, modelli: &Path, serie: &[&Voce]) -> Result<bool, String> {
    let torre = serie.len() == NELLA_TORRE;
    if !c_e_rush(modelli) || torre && !c_e_torre(modelli) {
        return Err("mancano i file del Boss Rush".into());
    }
    let da = modelli.join(if torre { "torre" } else { "rush" });
    let piani = temi_dei_piani(serie);
    let (mut cose, mut gregari) = (0, 0);
    let invasioni = invasori::decidi(seme(serie));
    let a = cambia(&da.join(MAPPA), &mod_.join("map/mapstudio").join(MAPPA), |m| {
        mappa_rush(m, serie)?;
        cose = if torre { arreda(m, &piani)? } else { 0 };
        gregari = if torre { evocatori::mappa(m, serie, &BOSS_RUSH)? } else { 0 };
        if torre {
            invasori::mappa(m, &invasioni)?;
        }
        Some(())
    }).map_err(|e| format!("mappa: {e}"))?;
    let segni = if torre { invasori::segni(&invasioni) } else { vec![] };
    let b = cambia(&da.join(EVENTI), &mod_.join("event").join(EVENTI), |d| eventi_rush(d, serie, &segni).and_then(|_| evocatori::eventi(d, serie, &BOSS_RUSH))).map_err(|e| format!("eventi: {e}"))?;
    let c = reti(mod_, &if torre { da } else { modelli.join("solo") }).map_err(|e| format!("reti: {e}"))?;
    if torre {
        scrivi(&format!("[boss] Boss Rush nella torre: piani {:?}, {cose} oggetti a tema, {gregari} gregari, invasori sulle scale {:?}", piani.iter().map(|t| temi().0[*t]).collect::<Vec<_>>(), invasioni.each_ref().map(|v| v.len())));
    }
    Ok(a || b || c)
}
fn c_e_torre(modelli: &Path) -> bool {
    [MAPPA, EVENTI].iter().chain(&RETI).all(|f| modelli.join("torre").join(f).is_file()) && RETI.iter().all(|f| modelli.join("solo").join(f).is_file())
}
/// Servono tutti e quattro: senza i due dell'arena dopo un Boss Rush non si potrebbe tornare indietro.
fn c_e_rush(modelli: &Path) -> bool {
    ["solo", "rush"].iter().all(|c| [MAPPA, EVENTI].iter().all(|f| modelli.join(c).join(f).is_file()))
}
fn cartelle() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    Some((cartella_dll()?.parent()?.join("mod"), crate::arena_dati::cartella()?.join("colosseo")))
}
/// Prepara il Colosseo per i boss di una Boss Rush. Va fatto prima di arrivarci.
pub fn prepara_rush(serie: &[&Voce]) -> Result<(), String> {
    let (m, da) = cartelle().ok_or("cartella della mod sconosciuta")?;
    rush_in_cartella(&m, &da, serie)?;
    scrivi(&format!("[boss] Boss Rush pronto: {:?}", serie.iter().map(|v| v.id).collect::<Vec<_>>()));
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
pub mod prove {
    use super::*;
    use std::collections::HashSet;
    /// Quanti premi escono in ognuna delle pause (eventi dal 13202610), controllando che a saltarli sia solo un interruttore sempre spento.
    fn premi_nelle_pause(d: &[u8]) -> Vec<usize> {
        let testa = |k: usize| u64_(d, 16 + 8 * k).unwrap();
        let mut v = vec![];
        for e in (0..testa(0)).map(|k| testa(1) + 48 * k) {
            if !(13202610..13202620).contains(&u32_(d, e).unwrap()) {
                continue;
            }
            // tipo, istruzione e i primi due numeri
            let righe: Vec<_> = (0..u64_(d, e + 8).unwrap()).map(|k| {
                let i = testa(3) + u64_(d, e + 16).unwrap() + 32 * k;
                let n = |k: usize| if u64_(d, i + 8).unwrap() >= 4 * k + 4 { u32_(d, testa(13) + u64_(d, i + 16).unwrap() + 4 * k).unwrap() } else { 0 };
                (u32_(d, i).unwrap(), u32_(d, i + 4).unwrap(), n(0), n(1))
            }).collect();
            let primo = righe.iter().position(|r| (r.0, r.1) == (2004, 37)).unwrap();
            let quanti = righe[primo..].iter().take_while(|r| (r.0, r.1) == (2004, 37)).count();
            assert_eq!(righe[primo - 1], (1003, 1, quanti as u32 | 0x100, SEMPRE_SPENTO), "salta se e' acceso 6000");
            v.push(quanti);
        }
        v
    }
    use crate::arena_dati::prove::catalogo;
    /// I boss di un pacchetto a parte vanno in fondo e non spostano i numeri degli altri; le righe sbagliate si saltano.
    #[test]
    fn boss_di_un_pacchetto() {
        let base = voci("");
        assert_eq!(base, tabella());
        let v = voci("# commento\r\nnemico 900000001 c9999 1 2 # nome\r\nnemico 902100600 c2100 1 2\nsignore 5 6\nnemico rotto\nnemico 900000002 c9998 3 4");
        assert_eq!((&v[..base.len()], v.len()), (&base[..], base.len() + 2));
        assert_eq!(v[base.len()], Voce { id: 900000001, numero: 133, dove: Dove::Colosseo("c9999", 1, 2) });
        assert_eq!(v[base.len() + 1].numero, 134);
        // troppi: ci si ferma prima di finire sopra i signori
        let tanti: String = (0..300).map(|i| format!("nemico {} c9999 1 2\n", 800_000_000 + i)).collect();
        let v = voci(tanti.leak());
        assert_eq!((v.len(), v.iter().map(|x| x.numero).collect::<HashSet<_>>().len()), (256, 256));
    }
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
        assert_eq!((cerca(902500300).unwrap().numero < 133, cerca(907500000).unwrap().numero), (true, 255));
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
            assert!(v.len() >= 19, "{nome} {}", v.len());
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
    /// Numeri delle righe di una tabella vera, da PARAM/`versione`.
    pub fn numeri(dove: &str, versione: &str, nome: &str) -> HashSet<i32> {
        let d = std::fs::read(Path::new(dove).join(versione).join(nome).with_extension("param")).unwrap();
        (0..u16::from_le_bytes([d[10], d[11]]) as usize).map(|i| i32::from_le_bytes(d[0x40 + 24 * i..][..4].try_into().unwrap())).collect()
    }
    /// Le righe intere di una di quelle tabelle.
    pub fn righe(dove: &str, versione: &str, nome: &str) -> std::collections::HashMap<i32, Vec<u8>> {
        let d = std::fs::read(Path::new(dove).join(versione).join(nome).with_extension("param")).unwrap();
        let u = |o: usize| u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize;
        let r: Vec<(i32, usize)> = (0..u16::from_le_bytes([d[10], d[11]]) as usize).map(|i| 0x40 + 24 * i).map(|o| (i32::from_le_bytes(d[o..o + 4].try_into().unwrap()), u(o + 8))).collect();
        let mut posti: Vec<usize> = r.iter().map(|x| x.1).collect();
        posti.sort();
        posti.dedup();
        let lunga = posti.windows(2).map(|w| w[1] - w[0]).min().unwrap();
        r.into_iter().map(|(n, o)| (n, d[o..o + lunga].to_vec())).collect()
    }
    /// Solo schede e menti del gioco (PARAM), e Boss Rush e torre si riempiono.
    #[test]
    fn solo_quelli_del_gioco() {
        assert_eq!((tabella().len(), candidati().len()), (133 + 18, 116));
        assert!(candidati().iter().all(|c| tema(c.voce.id).is_some()), "senza tema: {:?}", candidati().iter().filter(|c| tema(c.voce.id).is_none()).map(|c| c.voce.id).collect::<Vec<_>>());
        for grado in [0, 2, 3, 5] {
            let mut viste = HashSet::new();
            for _ in 0..400 {
                let fine = signore(grado, |_| true).unwrap().numero;
                let (a, b) = (sorteggia([None; 3], grado, &[]).unwrap(), sorteggia_di([None; 3], grado, &[], true).unwrap());
                assert_eq!(rush(fine, a, grado).unwrap().len(), 6);
                let t = torre(fine, b, grado, 0).unwrap();
                assert_eq!(t.len(), NELLA_TORRE);
                viste.insert(t.iter().map(|v| v.id).collect::<Vec<_>>());
            }
            assert!(viste.len() > 350, "poche torri diverse: {}", viste.len());
        }
        let Ok(dove) = std::env::var("PARAM") else { return };
        let (schede, menti) = (numeri(&dove, "base", "NpcParam"), numeri(&dove, "base", "NpcThinkParam"));
        for v in tabella() {
            if let Dove::Colosseo(_, mente, scheda) = v.dove {
                assert!(menti.contains(&mente) && schede.contains(&scheda), "{}", v.id);
            }
            let suoi = evocatori::prove::gregari(v.id);
            assert!(suoi.iter().all(|(m, s)| schede.contains(s) && (*m <= 1 || menti.contains(m))), "{} {suoi:?}", v.id);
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
                assert!(rush(fine, giorno_1, grado).unwrap() == t && t.len() == 6);
                assert!((0..3).all(|k| sta(t[k], k, grado)), "{t:?}");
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
        let t = [(); 2].map(|_| nuova_serie([None; 3], 0, false).unwrap());
        assert!(t[0].iter().all(|x| !t[1].contains(x)));
    }
    /// La torre: nove boss diversi, ognuno dai suoi gruppi e con tanta scelta; ogni piano e' arredato con un tema dei suoi boss, diverso
    /// dagli altri due.
    #[test]
    fn torre_varia() {
        let (nomi, di) = temi();
        assert_eq!(nomi[..], ["fuoco", "sacro", "cristallo", "morte", "natura", "guerra", "fulmine"]);
        assert!(include_str!("../../strumenti/crea_torre.py").contains("PRIMO_ARREDO, A_TEMA = 13204000, 100\n"));
        assert!(include_str!("../../strumenti/crea_torre.py").contains("\nPIANI = (0.0, 31.09, 62.09)\n") && include_str!("../../strumenti/crea_torre.py").contains("ENTRA = (120, -168, 120), (-60, 12, -60)\n"));
        // ogni boss che puo' uscire ha un tema, uno solo, e nessun tema e' di troppo
        let usati: HashSet<u32> = candidati().iter().map(|c| c.voce.id).collect();
        assert!(usati.iter().all(|u| di.iter().filter(|t| t.0 == *u).count() == 1) && di.len() == usati.len());
        let (mut a_tema, mut visti, mut per_posto) = (0usize, std::collections::HashSet::new(), vec![std::collections::HashMap::<u32, usize>::new(); NELLA_TORRE]);
        for k in 0..600u32 {
            let grado = (k % 6) as u8;
            let (fine, primo) = (signore(grado, |_| true).unwrap().numero, nuova_serie([None; 3], grado, true).unwrap());
            let t = torre(fine, primo, grado, 0).unwrap();
            assert!(torre(fine, primo, grado, 0).unwrap() == t && t.len() == NELLA_TORRE);
            assert!(t[..3].iter().map(|v| v.numero).eq(primo));
            assert!((0..9).all(|a| (0..a).all(|b| !stesso(t[a], t[b]))), "{t:?}");
            // ogni posto solo dai suoi gruppi
            for (k, (v, posti)) in t.iter().zip(DELLA_TORRE.iter().flatten()).enumerate() {
                assert!(candidati().iter().any(|c| posti.contains(&c.posto) && c.voce.id == v.id));
                *per_posto[k].entry(v.id).or_default() += 1;
            }
            let piani = temi_dei_piani(&t);
            assert!(piani.len() == 3 && piani[0] != piani[1] && piani[1] != piani[2] && piani[0] != piani[2], "{piani:?}");
            a_tema += t.chunks(3).zip(&piani).filter(|(b, p)| b.iter().any(|v| tema(v.id) == Some(**p))).count();
            visti.insert(piani);
        }
        assert!(a_tema > 1700 && visti.len() > 150, "{a_tema} piani su 1800, {} giri di temi", visti.len());
        // in ogni posto tanti boss diversi, e nessuno torna di continuo
        for (k, v) in per_posto.iter().enumerate() {
            let piu = v.values().max().unwrap();
            assert!(v.len() >= 19 && *piu <= 65, "posto {k}: {} boss diversi, il piu' visto {piu} volte su 600", v.len());
        }
        // chi si sceglie a mano resta al suo posto
        let t = nuova_serie([None, Some(903471000), None], 0, true).unwrap().map(|n| col_numero(n).unwrap().id);
        assert!(t[1] == 903471000 && temi_dei_piani(&[cerca(903471000).unwrap(); 9]).len() == 3);
        assert!(torre(3, primo_qualsiasi(), 0, 0).is_none());
        // stesso giorno 1 e stesso Signore: da soli la sorte cambia i piani sopra, il primo no
        let (primo, fine) = (nuova_serie([Some(903320110), Some(904311000), Some(904311000)], 0, true).unwrap(), signore(0, |_| true).unwrap().numero);
        let t: Vec<_> = (1..=255).map(|s| torre(fine, primo, 0, s).unwrap().iter().map(|v| v.id).collect::<Vec<_>>()).collect();
        assert!(t.iter().all(|v| v[..3] == t[0][..3]) && t.iter().map(|v| &v[3..]).collect::<std::collections::HashSet<_>>().len() > 230);
    }
    /// Da una partita all'altra i boss cambiano, da soli e in gruppo, e nessuno torna di continuo; nemmeno con due boss scelti a mano.
    #[test]
    fn partite_diverse() {
        for soli in [true, false] {
            for scelti in [[None; 3], [Some(904311000), Some(903460500), None]] {
                let mut fatte: Vec<Vec<u32>> = vec![];
                let mut volte = std::collections::HashMap::<u32, usize>::new();
                for k in 0..150 {
                    let grado = (k / 50) as u8;
                    let (tua, fine, sorte) = partita(scelti, grado, |_| true, true, soli).unwrap();
                    let v: Vec<u32> = torre(fine.numero, tua, grado, if soli { sorte } else { 0 }).unwrap()[3..].iter().map(|v| v.id).collect();
                    v.iter().for_each(|id| *volte.entry(*id).or_default() += 1);
                    fatte.push(v);
                }
                let ripetuti: usize = fatte.windows(3).map(|w| w[2].iter().filter(|id| w[0].contains(id) || w[1].contains(id)).count()).sum();
                let (chi, piu) = volte.iter().max_by_key(|x| x.1).unwrap();
                // in gruppo, coi boss scelti a mano, cambiano solo il terzo e il Signore: meno giri possibili
                let (tanti, pochi) = if soli || scelti[0].is_none() { (26, 60) } else { (45, 45) };
                assert!(ripetuti < 60 && *piu <= tanti && volte.len() >= pochi, "soli {soli}, {scelti:?}: ripetuti {ripetuti}, {chi} {piu} volte su 150, {} diversi", volte.len());
            }
        }
        assert!(partita([Some(907500000), None, None], 0, |_| true, true, true).is_err() && partita([None; 3], 0, |_| false, true, true).is_err());
    }
    fn primo_qualsiasi() -> [u8; 3] {
        sorteggia([None; 3], 0, &[]).unwrap()
    }
    /// Il Signore della fine: solo fra quelli sbloccati, i Sovrani Oscuri solo nelle difficolta' alte, mai due volte di fila.
    #[test]
    fn signore_della_fine() {
        let riga = |v: &Voce| if let Dove::SuaArena(r) = v.dove { r } else { panic!() };
        for grado in 0..6 {
            let mut visti = std::collections::HashSet::new();
            let mut prima = 0;
            for _ in 0..400 {
                let scorsa = prima;
                let v = signore_dopo(&mut prima, grado, |r| r != 4).unwrap();
                assert!(v.numero != scorsa && prima == v.numero && riga(v) != 4);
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
        let casa: Vec<_> = DI_CASA.iter().chain(&["c2130", "c2140", "c3250", "c3470", "c3010", "c3050"]).filter_map(|m| col(m)).collect();
        assert!(casa.len() >= 4, "{}", casa.len());
        let mut serie: Vec<Serie> = (0..20).map(|k| rush(238 + k, sorteggia([None; 3], k % 6, &[]).unwrap(), k % 6).unwrap()).take(18).collect();
        let altro = cerca(904290310).unwrap();
        for (k, a) in casa.iter().enumerate() {
            let b = casa[(k + 1) % casa.len()];
            for t in [[*a, b, altro], [altro, *a, b], [b, altro, *a], [*a, *a, altro], [*a, *a, *a], [altro, altro, *a]] {
                serie.push(vec![t[0], t[1], t[2], t[2], t[0], t[1]]);
                serie.push(rush(255, t.map(|v| v.numero), 0).unwrap());
            }
        }
        let nemici: Vec<_> = tabella().iter().filter(|v| da_serie(v.id).is_some()).collect();
        serie.extend((0..nemici.len()).step_by(5).map(|k| (0..6).map(|j| nemici[(k + j * 37) % nemici.len()]).collect::<Serie>()));
        // le stesse, allungate, e altre sorteggiate per la torre
        let mut alte: Vec<Serie> = serie.iter().map(|s| s.iter().chain(s.iter().rev().take(3)).copied().collect()).collect();
        alte.extend((0..12).map(|k| torre(238 + k, nuova_serie([None; 3], k % 6, true).unwrap(), k % 6, k).unwrap()));
        alte.extend(evocatori::prove::serie_piene());
        serie.extend(alte);
        for sei in &serie {
            let in_alto = sei.len() == NELLA_TORRE;
            rush_in_cartella(&qui, da, sei).unwrap();
            // rifarla uguale non cambia niente
            assert!(!rush_in_cartella(&qui, da, sei).unwrap());
            let rete = |c: &dyn Fn(&str) -> std::path::PathBuf| RETI.map(|f| std::fs::read(c(f)).unwrap());
            let in_torre = |m: &[u8]| m.windows(12).any(|w| w == b"A\0E\0G\x003\x006\x001\0");
            assert!(rete(&|f| qui.join(dove_sta(f)).join(f)) == rete(&|f| da.join(if in_alto { "torre" } else { "solo" }).join(f)) && in_torre(&leggi("map/mapstudio", MAPPA)) == in_alto);
            assert!(!leggi("event", EVENTI).chunks_exact(4).any(|x| x == SENZA_PREMI.to_le_bytes()));
            if in_alto {
                // di ogni piano si vedono solo le cose del suo tema, e ce n'e' abbastanza
                let m = leggi("map/mapstudio", MAPPA);
                let piani = temi_dei_piani(sei);
                let (mut viste, mut di_altare) = ([0; 3], [0; ALTARI]);
                for o in sezione(&m, "PARTS_PARAM_ST").unwrap() {
                    let n = u32_(&m, o + u64_(&m, o + 0x60).unwrap()).unwrap();
                    let [x, y, z] = [32, 36, 40].map(|k| f32::from_bits(u32_(&m, o + k).unwrap()));
                    if let Some(n) = n.checked_sub(PRIMO_ARREDO).map(|n| n as usize).filter(|n| *n < 700) {
                        let piano = piani.iter().position(|t| *t == n / 100);
                        assert_eq!(y > -100.0, piano.is_some());
                        if let Some(piano) = piano {
                            // coi piedi per terra, o appese al muro; e mai davanti alle due porte, che stanno una di fronte all'altra
                            assert!((-3.0..11.0).contains(&(y - PIANI[piano].0)), "{n} {y}");
                            let (lontano, dalla_porta) = (x.hypot(z), (x.atan2(z).to_degrees() + 60.0 - PIANI[piano].1).rem_euclid(180.0));
                            assert!(lontano < 36.0 && (lontano < 28.5 || (25.0..155.0).contains(&dalla_porta)), "{n} {lontano} {dalla_porta}");
                            viste[piano] += 1;
                        }
                    } else if let Some(n) = n.checked_sub(PRIMO_ALTARE).map(|n| n as usize / A_ALTARE).filter(|n| *n < ALTARI) {
                        di_altare[n] += 1;
                        assert!((31.0..34.0).contains(&(y - 31.0 * n as f32)), "{n} {y}");
                    } else {
                        assert!(y > -300.0);
                    }
                }
                assert!(viste.iter().all(|n| *n >= 70), "{viste:?}");
                assert_eq!(di_altare, [9; ALTARI]);
                // e le torce sono accese: 0 a 0x1c dei loro dati, non -1
                let torce: Vec<_> = sezione(&m, "PARTS_PARAM_ST").unwrap().into_iter().filter(|o| parola(&m, o + u64_(&m, *o).unwrap()).unwrap().starts_with("AEG361_532")).collect();
                assert!(torce.len() > 50 && torce.iter().all(|o| u32_(&m, o + u64_(&m, o + 0x68).unwrap() + 0x1c).unwrap() & 0xffff == 0));
            }
            // in ogni pausa i premi si saltano solo con un interruttore sempre spento: due per boss, tre dall'ultimo del piano
            assert_eq!(premi_nelle_pause(&leggi("event", EVENTI)), (0..sei.len()).map(|k| if k % 3 == 2 { 3 } else { 2 }).collect::<Vec<_>>());
            let (m, e) = (leggi("map/mapstudio", MAPPA), leggi("event", EVENTI));
            let modelli = sezione(&m, "MODEL_PARAM_ST").unwrap();
            let nome = |o: usize| parola(&m, o + u64_(&m, o).unwrap()).unwrap();
            for (k, v) in sei.iter().enumerate() {
                let Dove::Colosseo(modello, mente, scheda) = v.dove else { panic!() };
                let p = parte_di(&m, BOSS_RUSH[k]).unwrap();
                let y = p + u64_(&m, p + 0x68).unwrap();
                assert_eq!((nome(p), nome(modelli[u32_(&m, p + 0x14).unwrap() as usize])), (format!("{modello}_{}", 9050 + k), modello.to_string()));
                assert_eq!((u32_(&m, y + 8), u32_(&m, y + 0xc)), (Some(mente as u32), Some(scheda as u32)));
                assert!(e.chunks_exact(4).any(|x| x == v.id.to_le_bytes()) && !e.chunks_exact(4).any(|x| x == NOMI[k].to_le_bytes()));
            }
            if in_alto {
                evocatori::prove::al_loro_posto(&m, &e, sei, &BOSS_RUSH);
                invasori::prove::al_loro_posto(&m, &e, &invasori::decidi(seme(sei)));
            }
            let mut tutti: Vec<String> = modelli.iter().map(|o| nome(*o)).collect();
            let quanti = tutti.len();
            tutti.sort();
            tutti.dedup();
            assert_eq!(tutti.len(), quanti, "modello doppio");
        }
        // ognuno di chi ha eventi suoi, anche da solo al Colosseo
        for v in evocatori::prove::tutti() {
            in_cartella(&qui, da, v).unwrap();
            evocatori::prove::al_loro_posto(&leggi("map/mapstudio", MAPPA), &leggi("event", EVENTI), &[v], &[NOSTRO]);
        }
        // dopo un Boss Rush l'arena torna com'era
        assert!(in_cartella(&qui, da, cerca(902500300).unwrap()).unwrap());
        assert!(RETI.iter().all(|f| std::fs::read(qui.join(dove_sta(f)).join(f)).unwrap() == std::fs::read(da.join("solo").join(f)).unwrap()));
        let mut dopo = (leggi("map/mapstudio", MAPPA), leggi("event", EVENTI));
        let mut p = prima.clone();
        mappa(&mut p.0, "c2500", 1, 1).and(mappa(&mut dopo.0, "c2500", 1, 1)).unwrap();
        evocatori::eventi(&mut p.1, &[], &[]).unwrap();
        assert!(p == dopo);
        std::fs::remove_dir_all(qui).unwrap();
    }
}
