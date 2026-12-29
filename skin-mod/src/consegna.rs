//! Livello, armi coi loro effetti e ampolle: nella stanza prima del boss ognuno riceve i suoi, una volta sola.
//! Il motore dice quando ci si e' arrivati; a dare tutto pensa il gioco, con le sue funzioni e nel suo filo.
use crate::{
    arena_dati::{Catalogo, Posto, Scelta, SCELTE},
    boss::a_caso,
    gioco::*,
    poteri::Pronte,
    scrivi, tabelle,
};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{atomic::{AtomicU32, Ordering::SeqCst}, Mutex},
};

const DATI: usize = 0x3c078d0;
const MONDO: usize = 0x3c0f0a8;
/// Chi tiene gli oggetti vivi, armi comprese.
const FABBRICA: usize = 0x3c131c8;
/// Ampolle che si hanno di solito arrivando al giorno 3.
const AMPOLLE: u8 = 7;
/// Boss Rush, all'inizio e dopo ogni boss: ampolle e rune avute in tutto fin li', comprese quelle lasciate dai boss.
/// Le rune bastano per arrivare alla grazia al livello 5 e all'8, piu' qualcosa per il mercante (12000, poi altre 25000).
/// Al secondo boss del secondo giro si dovra' poter essere al 15.
const RUSH: [(u8, u32); 3] = [(4, 0), (5, 50_000), (6, 155_000)];
const LIVELLO_RUSH: u32 = 2;
const MANI_NUDE: u32 = 110000;
const OGGETTO: u32 = 0x4000_0000;

#[derive(Clone, PartialEq, Debug)]
pub struct Arma {
    /// Numero dell'arma, col livello gia' sommato.
    id: u32,
    /// Riga di EquipParamCustomWeapon da cui escono abilita' ed effetti suoi; -1 = nessuna.
    riga: i32,
    /// Come nella scelta: niente = quello dell'arma, 0 = nessuno.
    effetti: [Option<u32>; 3],
    /// Abilita' e due incantesimi; niente = quelli che escono dalla riga.
    poteri: [Option<u32>; 3],
}
#[derive(Clone, PartialEq, Debug)]
pub struct Consegna {
    livello: u32,
    /// Una per posto della finestra; un posto senza arma resta a mani nude. Niente = si tengono le armi di partenza.
    armi: Option<Vec<Option<Arma>>>,
    ampolle: u8,
    /// Rune avute in tutto da inizio partita: si aggiungono quelle che mancano. `None` = non si toccano.
    rune: Option<u32>,
}
/// Destra 1, 2, 3 e sinistra 1, 2, 3: il posto che hanno nel gioco.
fn mano(posto: usize) -> i32 {
    if posto < 3 { 2 * posto as i32 + 1 } else { 2 * (posto as i32 - 3) }
}
impl Consegna {
    /// Boss Rush, dopo `caduti` boss: livello solo all'inizio, poi ampolle e rune; le armi sono quelle del personaggio e quelle raccolte.
    pub fn rush(caduti: usize) -> Consegna {
        let (ampolle, rune) = RUSH[caduti.min(RUSH.len() - 1)];
        // dopo l'inizio il livello lo sceglie chi gioca, alla grazia
        Consegna { livello: if caduti == 0 { LIVELLO_RUSH } else { 0 }, armi: None, ampolle, rune: Some(rune) }
    }
    pub fn da(s: &Scelta, c: &Catalogo) -> Consegna {
        Self::con(s, c, &Pronte::da(&tabelle::Gioco))
    }
    fn con(s: &Scelta, c: &Catalogo, p: &Pronte) -> Consegna {
        let arma = |id: u32, effetti, poteri| {
            let a = c.arma(id)?;
            Some(Arma { id: id + a.livello, riga: p.riga_di(id, a.id), effetti, poteri })
        };
        let una = || {
            let a = &c.armi[a_caso(c.armi.len())];
            let k = a_caso(a.varianti.len() + 1);
            arma(if k == 0 { a.id } else { a.varianti[k - 1].0 }, [None; 3], [None; 3])
        };
        let armi: Vec<Option<Arma>> = s.armi.iter().zip(&s.effetti).zip(&s.poteri).map(|((posto, e), q)| match (s.modo, posto) {
            (SCELTE, Posto::Vuoto) => None,
            (SCELTE, Posto::Arma(id)) => arma(*id, *e, *q),
            _ => una(),
        }).collect();
        // a mani nude su tutti e sei i posti non si combatte: restano le armi di partenza
        Consegna { livello: s.livello, armi: Some(armi).filter(|v| s.modo != 0 && v.iter().any(|a| a.is_some())), ampolle: AMPOLLE, rune: None }
    }
}

static ASPETTA: Mutex<Option<Consegna>> = Mutex::new(None);
/// Da dare appena il personaggio c'e'.
pub fn chiedi(c: Consegna) {
    *ASPETTA.lock().unwrap() = Some(c);
}
pub fn lascia_stare() {
    *ASPETTA.lock().unwrap() = None;
}
/// Ogni fotogramma, finiti i personaggi: qui si possono usare le funzioni del gioco.
unsafe extern "system" fn giro(a: usize) -> usize {
    let r = f::<unsafe extern "system" fn(usize) -> usize>(0x4f12c0)(a);
    if let Ok(mut c) = ASPETTA.try_lock() {
        // se qualcosa va storto non si riprova: meglio senza armi che un gioco bloccato
        if c.as_ref().is_some_and(|c| catch_unwind(AssertUnwindSafe(|| dai(c))).unwrap_or(true)) {
            *c = None;
        }
    }
    r
}

/// Descrizione di un'arma da creare: 0 numero, 1 abilita' (-1 = la sua), 2-4 effetti, 5 e 6 incantesimi.
#[repr(C, align(16))]
struct Ricetta([i32; 24]);
#[repr(C)]
struct Riga {
    id: i32,
    dove: usize,
}
unsafe fn valida(r: &Ricetta) -> bool {
    f::<unsafe extern "system" fn(*const Ricetta) -> u8>(0x6c12f0)(r) != 0
}
/// I due incantesimi: quelli scelti, e al posto degli altri quelli usciti. Due uguali si sorteggiano di nuovo.
fn incantesimi(scelti: [Option<u32>; 3], usciti: [i32; 2], mut ancora: impl FnMut() -> [i32; 2]) -> [i32; 2] {
    let insieme = |u: [i32; 2]| [scelti[1].map_or(u[0], |x| x as i32), scelti[2].map_or(u[1], |x| x as i32)];
    let mut m = insieme(usciti);
    for _ in 0..30 {
        if m[0] != m[1] || m[0] <= 0 {
            break;
        }
        m = insieme(ancora());
    }
    m
}
unsafe fn ricetta(a: &Arma) -> Ricetta {
    let mut r = Ricetta([0; 24]);
    let vuota = f::<unsafe extern "system" fn(*mut Ricetta) -> usize>(0x6c0c10);
    vuota(&mut r);
    let mut riga = Riga { id: -1, dove: 0 };
    f::<unsafe extern "system" fn(*mut Riga, i32)>(0xe747f0)(&mut riga, a.riga);
    // ogni volta sorteggia abilita', effetti e incantesimi fra quelli possibili
    let estrai = |r: &mut Ricetta| {
        if riga.dove != 0 {
            f::<unsafe extern "system" fn(*const Riga, *mut Ricetta, u8, u8)>(0xe74980)(&riga, r, 1, 0);
        }
    };
    estrai(&mut r);
    let magie = incantesimi(a.poteri, [r.0[5], r.0[6]], || {
        let mut altra = Ricetta([0; 24]);
        vuota(&mut altra);
        estrai(&mut altra);
        [altra.0[5], altra.0[6]]
    });
    r.0[5..7].copy_from_slice(&magie);
    r.0[1] = a.poteri[0].map_or(r.0[1], |x| x as i32);
    r.0[0] = a.id as i32;
    for (k, e) in a.effetti.iter().enumerate() {
        if let Some(e) = e {
            r.0[2 + k] = if *e == 0 { -1 } else { *e as i32 };
        }
    }
    if !valida(&r) {
        // l'abilita' uscita dalla riga puo' non andare d'accordo con l'elemento: resta quella dell'arma
        r.0[1] = -1;
    }
    if !valida(&r) {
        scrivi(&format!("[consegna] arma {} senza effetti: il gioco non li accetta", a.id));
        vuota(&mut r);
        r.0[0] = a.id as i32;
    }
    r
}
/// Cosa c'e' in un posto della borsa: categoria nei quattro bit alti, poi il numero.
unsafe fn codice_di(lista: usize, i: i32) -> u32 {
    let mut codice = [u32::MAX; 4];
    f::<unsafe extern "system" fn(usize, *mut u32, i32) -> usize>(0x1f5a20)(lista, codice.as_mut_ptr(), i);
    codice[0]
}
/// L'arma che c'e' in una mano; `None` a mani nude.
unsafe fn in_mano(borsa: usize, mano: i32) -> Option<u32> {
    let i = f::<unsafe extern "system" fn(usize, i32) -> i32>(0x1f2130)(borsa, mano);
    let codice = if i >= 0 { codice_di(borsa + 0x1c8, i) } else { u32::MAX };
    (codice >> 28 == 0 && codice != MANI_NUDE).then_some(codice)
}
unsafe fn metti_in_mano(borsa: usize, mano: i32, a: &Arma) -> Result<(), String> {
    let r = ricetta(a);
    let mut codice = [0u32; 4];
    f::<unsafe extern "system" fn(usize, *mut u32, *const Ricetta) -> usize>(0x6a08b0)(leggi(rva(FABBRICA)), codice.as_mut_ptr(), &r);
    if codice[0] == 0 {
        return Err("non creata".into());
    }
    // spento questo segno l'arma non finisce fra quelle scoperte nel salvataggio: e' solo in prestito
    let mio = (borsa + 0x300) as *mut u8;
    let prima = mio.replace(0);
    let i = f::<unsafe extern "system" fn(usize, *mut u32, u32, u8, u8, u8) -> i32>(0x1f0160)(borsa, codice.as_mut_ptr(), 1, 1, 0, 0);
    mio.write(prima);
    if i >= 0 {
        f::<unsafe extern "system" fn(usize, i32, i32, u8, u8) -> usize>(0x1f3430)(borsa, mano, i, 1, 1);
    }
    f::<unsafe extern "system" fn(*mut u32)>(0x6c1c80)(codice.as_mut_ptr());
    if i >= 0 && in_mano(borsa, mano) == Some(a.id) { Ok(()) } else { Err(format!("non entrata nella borsa ({i})")) }
}
/// Vero quando non c'e' piu' niente da fare.
unsafe fn dai(c: &Consegna) -> bool {
    let (io, corpo) = (leggi(leggi(rva(DATI)) + 8), leggi(leggi(rva(MONDO)) + 0x174e8));
    let byte = |o: usize| *((io + o) as *const u8);
    let numero = |o: usize| *((io + o) as *const u32);
    if io == 0 || corpo == 0 || byte(0x710) != 1 || numero(0x10) == 0 {
        return false;
    }
    let borsa = io + 0x1d8;
    // prima il livello: il gioco ritocca le armi di partenza quando si sale
    let da = numero(0x68);
    if c.livello > 0 && da != c.livello {
        f::<unsafe extern "system" fn(u32)>(0x7ecfd0)(c.livello);
    }
    scrivi(&format!("[consegna] livello da {da} a {}, vita {}/{}", numero(0x68), numero(0x10), numero(0x14)));
    if let Some(armi) = &c.armi {
        let togli = f::<unsafe extern "system" fn(i32, u8)>(0x7eddf0);
        for posto in 0..armi.len() {
            if in_mano(borsa, mano(posto)).is_some() {
                togli(mano(posto), 1);
            }
        }
        for (posto, a) in armi.iter().enumerate() {
            let Some(a) = a else { continue };
            let r = metti_in_mano(borsa, mano(posto), a);
            scrivi(&format!("[consegna] posto {}, arma {} dalla riga {}, effetti {:?}, abilita' e incantesimi {:?}: {r:?}", posto + 1, a.id, a.riga, a.effetti, a.poteri));
        }
        f::<unsafe extern "system" fn(usize)>(0x66eff0)(corpo);
    }
    ampolle(io, borsa, c.ampolle);
    if let Some(volute) = c.rune {
        rune(io, volute);
    }
    true
}
/// Rune avute in tutto quando e' cominciato il Boss Rush.
static RUNE_PRIMA: AtomicU32 = AtomicU32::new(0);
fn da_aggiungere(volute: u32, avute: u32) -> i32 {
    volute.saturating_sub(avute).min(1_000_000) as i32
}
unsafe fn rune(io: usize, volute: u32) {
    let numero = |o: usize| *((io + o) as *const u32);
    // in mano 0x6c, avute in tutto 0x110: le tiene il gioco, e contano anche quelle gia' spese
    if volute == 0 {
        RUNE_PRIMA.store(numero(0x110), SeqCst);
    }
    let (prima, avute) = (numero(0x6c), numero(0x110).saturating_sub(RUNE_PRIMA.load(SeqCst)));
    let n = da_aggiungere(volute, avute);
    if n > 0 {
        f::<unsafe extern "system" fn(usize, i32) -> i32>(0x2098c0)(io, n);
    }
    scrivi(&format!("[consegna] rune in mano da {prima} a {}, avute dai boss {avute}, aggiunte {n}", numero(0x6c)));
}
/// Porta le ampolle a `volute` e le riempie.
unsafe fn ampolle(io: usize, borsa: usize, volute: u8) {
    let (quante, seconde) = (*((io + 0xff) as *const u8), *((io + 0x100) as *const u8));
    if quante < volute {
        f::<unsafe extern "system" fn(usize, u8, u8)>(0x20d9d0)(io, volute, seconde);
    }
    let lista = borsa + 0x1c8;
    let n = f::<unsafe extern "system" fn(usize) -> i32>(0x1f5e00)(lista);
    for i in 0..n.min(4000) {
        let codice = codice_di(lista, i);
        if codice >> 28 != OGGETTO >> 28 {
            continue;
        }
        let id = codice & 0xfff_ffff;
        // tipo 1: le ampolle di lacrime cremisi
        if tabelle::posto_riga(tabelle::OGGETTI, id as i32).is_none_or(|r| *((r + 0x6d) as *const u8) != 1) {
            continue;
        }
        let ora = f::<unsafe extern "system" fn(usize, i32) -> i32>(0x1f5ca0)(lista, i);
        let mancano = *((io + 0xff) as *const u8) as i32 - ora;
        if mancano > 0 {
            f::<unsafe extern "system" fn(u32, u32, i32)>(0x5fdb10)(OGGETTO, id, mancano);
        }
        return scrivi(&format!("[consegna] ampolle da {ora}/{quante} a {}/{}", f::<unsafe extern "system" fn(usize, i32) -> i32>(0x1f5ca0)(lista, i), *((io + 0xff) as *const u8)));
    }
    scrivi("[consegna] ampolle non trovate nella borsa");
}
pub fn installa() -> Result<(), String> {
    for (r, b) in [
        (0x7ecfd0, [0x48, 0x83, 0xec, 0x58]),
        (0x6c0c10, [0x80, 0x61, 0x1e, 0xfc]),
        (0x6c12f0, [0x48, 0x89, 0x5c, 0x24]),
        (0xe747f0, [0x48, 0x89, 0x5c, 0x24]),
        (0xe74980, [0x48, 0x89, 0x5c, 0x24]),
        (0x6a08b0, [0x48, 0x89, 0x5c, 0x24]),
        (0x1f0160, [0x48, 0x89, 0x5c, 0x24]),
        (0x1f3430, [0x48, 0x89, 0x5c, 0x24]),
        (0x6c1c80, [0x48, 0x83, 0xec, 0x28]),
        (0x7eddf0, [0x48, 0x89, 0x5c, 0x24]),
        (0x1f2130, [0x83, 0xfa, 0x31, 0x77]),
        (0x1f5a20, [0x40, 0x53, 0x48, 0x83]),
        (0x1f5ca0, [0x40, 0x53, 0x48, 0x83]),
        (0x1f5e00, [0x8b, 0x41, 0x70, 0xff]),
        (0x5fdb10, [0x48, 0x89, 0x5c, 0x24]),
        (0x20d9d0, [0x48, 0x89, 0x5c, 0x24]),
        (0x2098c0, [0x48, 0x89, 0x5c, 0x24]),
        (0x66eff0, [0x40, 0x53, 0x48, 0x83]),
    ] {
        controlla(r, &b)?;
    }
    devia_salto(0x4ebaf1, 0x4f12c0, giro as *const () as usize)
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::arena_dati::prove::catalogo;
    #[test]
    fn mani() {
        assert_eq!([0, 1, 2, 3, 4, 5].map(mano), [1, 3, 5, 0, 2, 4]);
    }
    #[test]
    fn boss_rush() {
        let v: Vec<_> = (0..5).map(Consegna::rush).collect();
        assert!(v.windows(2).all(|x| x[0].rune <= x[1].rune && x[0].ampolle <= x[1].ampolle) && v.iter().all(|c| c.armi.is_none()));
        assert_eq!(v.iter().map(|c| c.livello).collect::<Vec<_>>(), [2, 0, 0, 0, 0]);
        // si aggiunge solo quello che manca
        assert_eq!((da_aggiungere(50_000, 1_875), da_aggiungere(50_000, 60_000), da_aggiungere(0, 5)), (48_125, 0, 0));
    }
    #[test]
    fn incantesimi_diversi() {
        let mut volte = 0;
        let mut ancora = |v: &'static [[i32; 2]]| {
            volte += 1;
            v[(volte - 1) % v.len()]
        };
        // scelti tutti e due: quelli. Uno solo: l'altro esce a sorte, e se e' uguale si rifa'
        assert_eq!(incantesimi([None, Some(7), Some(8)], [1, 2], || [3, 3]), [7, 8]);
        assert_eq!(incantesimi([None, None, Some(1)], [1, 2], || ancora(&[[1, 5], [4, 6]])), [4, 1]);
        assert_eq!(incantesimi([None; 3], [2, 2], || [2, 9]), [2, 9]);
        // un'arma senza incantesimi resta senza; se non c'e' alternativa non si gira all'infinito
        assert_eq!(incantesimi([None; 3], [-1, -1], || unreachable!()), [-1, -1]);
        assert_eq!(incantesimi([None, Some(3), None], [3, 3], || [3, 3]), [3, 3]);
    }
    #[test]
    fn dalla_scelta() {
        let c = catalogo(true);
        let a = c.armi.iter().find(|a| a.effetti == 3 && !a.varianti.is_empty()).unwrap();
        let mut s = Scelta::vuota(&c);
        s.livello = 9;
        let p = Pronte::default();
        // armi di partenza
        assert_eq!(Consegna::con(&s, &c, &p), Consegna { livello: 9, armi: None, ampolle: 7, rune: None });
        // scelte: numero col livello massimo, posti vuoti a mani nude, casuale mai vuota
        s.modo = SCELTE;
        assert_eq!(Consegna::con(&s, &c, &p).armi, None, "tutto vuoto: restano quelle di partenza");
        s.armi[0] = Posto::Arma(a.varianti[0].0);
        s.effetti[0] = [Some(a.gruppo[0]), None, Some(0)];
        s.poteri[0] = [Some(4170), None, None];
        s.armi[4] = Posto::Caso;
        let v = Consegna::con(&s, &c, &p).armi.unwrap();
        assert_eq!(v[0], Some(Arma { id: a.varianti[0].0 + a.livello, riga: -1, effetti: [Some(a.gruppo[0]), None, Some(0)], poteri: [Some(4170), None, None] }));
        assert_eq!(v.iter().map(|x| x.is_some()).collect::<Vec<_>>(), [true, false, false, false, true, false]);
        // tutte a caso: sei armi vere del catalogo, coi loro effetti
        s.modo = 1;
        let v = Consegna::con(&s, &c, &p).armi.unwrap();
        assert!(v.len() == 6 && v.iter().flatten().filter(|x| x.effetti == [None; 3] && x.poteri == [None; 3] && (0..4).any(|l| c.arma(x.id - l).is_some_and(|a| a.livello == l))).count() == 6);
    }
}
