//! Livello, armi coi loro effetti e ampolle: nella stanza prima del boss ognuno riceve i suoi, una volta sola.
//! Il motore dice quando ci si e' arrivati; a dare tutto pensa il gioco, con le sue funzioni e nel suo filo.
use crate::{
    arena_dati::{Catalogo, Posto, Rarita, Scelta, POSTO_MALUS, SCELTE},
    boss::a_caso,
    gioco::*,
    passive,
    poteri::Pronte,
    scrivi, tabelle,
};
use std::{
    collections::{HashMap, HashSet},
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::SeqCst},
        Mutex,
    },
};

const DATI: usize = 0x3c078d0;
const MONDO: usize = 0x3c0f0a8;
/// Chi tiene l'elenco dei bonus mostrati nel menu.
const MENU: usize = 0x3c14a70;
/// Chi tiene gli oggetti vivi, armi comprese.
const FABBRICA: usize = 0x3c131c8;
/// Il massimo di una partita normale (si parte da 3; e' anche il traguardo del trofeo). Nell'arena si hanno subito, nella Boss Rush
/// ci si arriva alla fine e non si passa mai.
const AMPOLLE: u8 = 7;
/// Boss Rush, all'inizio e dopo ogni boss: ampolle e rune avute in tutto fin li', comprese quelle lasciate dai boss.
/// Chi mette tutto nei livelli arriva al 5, all'8, all'11, al 13 e, caduto il secondo boss del giorno 2, al 15; dal Signore
/// gli restano 40 mila rune. Il mercante vende le armi a 12 mila l'una, piu' o meno: chi ne compra quattro al 15 non arriva.
const RUSH: [(u8, u32); 7] = [(3, 0), (4, 50_000), (4, 155_000), (5, 285_000), (5, 400_000), (6, 525_000), (AMPOLLE, 550_000)];
/// Lo stesso per i nove boss della torre: al 15 si arriva dopo l'ottavo, e solo senza comprare niente. Un'ampolla in piu' a fine piano, e
/// una da ogni altare: chi li prende tutti e due e' a 7 gia' dal terzo piano, gli altri dopo l'ultimo boss.
const TORRE: [(u8, u32); 10] = [(3, 0), (3, 40_000), (3, 95_000), (4, 165_000), (4, 230_000), (4, 300_000), (5, 380_000), (5, 450_000), (5, 515_000), (AMPOLLE, 550_000)];
const LIVELLO_RUSH: u32 = 2;
const MANI_NUDE: u32 = 110000;
const OGGETTO: u32 = 0x4000_0000;

#[derive(Clone, PartialEq, Debug)]
pub struct Arma {
    /// Numero dell'arma, coi gradini di rarita' gia' sommati.
    id: u32,
    /// Riga di EquipParamCustomWeapon da cui escono abilita' ed effetti suoi; -1 = nessuna.
    riga: i32,
    /// Come nella scelta: niente = quello dell'arma, 0 = nessuno.
    effetti: [Option<u32>; 3],
    /// Abilita' e due incantesimi; niente = quelli che escono dalla riga.
    poteri: [Option<u32>; 3],
    /// Come quelle della Profondita'.
    rossa: bool,
}
/// Quello che serve sapere degli effetti delle armi.
#[derive(Clone, PartialEq, Debug, Default)]
struct Noti {
    /// Quelli che sono malus: in un'arma rossa ce n'e' sempre uno.
    malus: HashSet<i32>,
    /// Due della stessa famiglia non possono stare sulla stessa arma.
    famiglie: HashMap<i32, u32>,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Consegna {
    livello: u32,
    /// Una per posto della finestra; un posto senza arma resta a mani nude. Niente = si tengono le armi di partenza.
    armi: Option<Vec<Option<Arma>>>,
    /// Bonus permanenti, e quante cose fatte: di queste valgono solo quelle con la loro reliquia addosso.
    passive: Vec<u32>,
    conteggi: Vec<u32>,
    pub sei_reliquie: bool,
    /// Da ricontare: succede una volta, davanti al primo boss.
    reliquie: bool,
    noti: Noti,
    pub respawn: bool,
    ampolle: u8,
    /// Rune avute in tutto da inizio partita: si aggiungono quelle che mancano. `None` = non si toccano.
    rune: Option<u32>,
}
/// Destra 1, 2, 3 e sinistra 1, 2, 3: il posto che hanno nel gioco.
fn mano(posto: usize) -> i32 {
    if posto < 3 { 2 * posto as i32 + 1 } else { 2 * (posto as i32 - 3) }
}
impl Consegna {
    /// Boss Rush, dopo `caduti` boss su `quanti`: livello solo all'inizio, poi ampolle e rune; quelle `trovate` agli altari si sommano. Le armi sono quelle del personaggio e quelle raccolte.
    pub fn rush(quanti: usize, caduti: usize, trovate: u8, sei_reliquie: bool) -> Consegna {
        let tutte: &[(u8, u32)] = if quanti == crate::boss::NELLA_TORRE { &TORRE } else { &RUSH };
        let (ampolle, rune) = tutte[caduti.min(tutte.len() - 1)];
        // dopo l'inizio il livello lo sceglie chi gioca, alla grazia
        Consegna { livello: if caduti == 0 { LIVELLO_RUSH } else { 0 }, ampolle: (ampolle + trovate).min(AMPOLLE), rune: Some(rune), sei_reliquie, reliquie: caduti == 0, ..Default::default() }
    }
    pub fn da(s: &Scelta, c: &Catalogo) -> Consegna {
        Self::con(s, c, &Pronte::da(&tabelle::Gioco))
    }
    fn con(s: &Scelta, c: &Catalogo, p: &Pronte) -> Consegna {
        let arma = |id: u32, effetti, poteri, r: Rarita| {
            let a = c.arma(id)?;
            Some(Arma { id: id + r.gradino().min(a.livello), riga: p.riga_di(id, a.id), effetti, poteri, rossa: r == Rarita::Rossa })
        };
        let una = || {
            let a = &c.armi[a_caso(c.armi.len())];
            let k = a_caso(a.varianti.len() + 1);
            arma(if k == 0 { a.id } else { a.varianti[k - 1].0 }, [None; 3], [None; 3], Rarita::Sua)
        };
        let armi: Vec<Option<Arma>> = s.armi.iter().zip(&s.effetti).zip(&s.poteri).zip(&s.rarita).map(|(((posto, e), q), r)| match (s.modo, posto) {
            (SCELTE, Posto::Vuoto) => None,
            (SCELTE, Posto::Arma(id)) => arma(*id, *e, *q, *r),
            _ => una(),
        }).collect();
        let noti = Noti { malus: p.malus(c), famiglie: c.effetti.iter().filter_map(|e| Some((e.id as i32, e.famiglia?))).collect() };
        // a mani nude su tutti e sei i posti non si combatte: restano le armi di partenza
        Consegna { livello: s.livello, armi: Some(armi).filter(|v| s.modo != 0 && v.iter().any(|a| a.is_some())), passive: s.passive.clone(), conteggi: s.conteggi.to_vec(), sei_reliquie: s.sei_reliquie, reliquie: true, noti, respawn: s.respawn, ampolle: AMPOLLE, rune: None }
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
/// La Grazia corroborante del gioco: a terra ci si rialza da soli. Finche' ce l'hai addosso vale di nuovo.
const GRAZIA: i32 = 540155;
static RIALZA: AtomicBool = AtomicBool::new(false);
pub fn rialza(si: bool) {
    if RIALZA.swap(si, SeqCst) != si {
        scrivi(&format!("[consegna] respawn infinito: {}", if si { "acceso" } else { "spento" }));
    }
}
/// Rimette la grazia se manca. Solo da vivi: a terra ci sta pensando il gioco.
unsafe fn grazia() {
    let (io, corpo) = (leggi(leggi(rva(DATI)) + 8), leggi(leggi(rva(MONDO)) + 0x174e8));
    if io == 0 || corpo == 0 || leggi(corpo + 0x190) == 0 || leggi(io + 0x10) & 0xffff_ffff == 0 {
        return;
    }
    if f::<unsafe extern "system" fn(usize, i32) -> u8>(0x3d2100)(corpo, GRAZIA) == 0 {
        f::<unsafe extern "system" fn(usize, i32, u8)>(0x3c7fd0)(corpo, GRAZIA, 0);
        scrivi("[consegna] grazia data");
    }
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
    if RIALZA.load(SeqCst) && GIRI.fetch_add(1, SeqCst) % 60 == 0 {
        let _ = catch_unwind(|| grazia());
    }
    let _ = catch_unwind(|| crate::trucchi::giro(leggi(leggi(rva(DATI)) + 8), leggi(leggi(rva(MONDO)) + 0x174e8)));
    r
}
static GIRI: AtomicU32 = AtomicU32::new(0);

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
/// Gli effetti scelti al posto di quelli usciti. Il malus scelto, che nella finestra e' il terzo, sostituisce quello uscito
/// dovunque sia, cosi' un'arma rossa ne ha sempre uno solo. I posti vuoti vanno in fondo.
fn effetti(scelti: [Option<u32>; 3], usciti: [i32; 3], malus: &HashSet<i32>) -> [i32; 3] {
    let dove = usciti.iter().position(|e| malus.contains(e)).unwrap_or(POSTO_MALUS);
    let mut v = usciti;
    for (k, posto) in (0..3).filter(|p| *p != dove).chain([dove]).enumerate() {
        if let Some(e) = scelti[k] {
            v[posto] = if e == 0 { -1 } else { e as i32 };
        }
    }
    v.sort_by_key(|e| *e <= 0);
    v
}
impl Noti {
    /// Lo stesso effetto, o due della stessa famiglia: il gioco un'arma cosi' non la fa.
    fn contrastano(&self, a: i32, b: i32) -> bool {
        a > 0 && b > 0 && (a == b || self.famiglie.get(&a).is_some_and(|f| self.famiglie.get(&b) == Some(f)))
    }
    /// Come `effetti`, ma quello uscito a sorte non ripete uno di quelli scelti: si sorteggia di nuovo, e se proprio non
    /// c'e' altro quel posto resta vuoto. Quelli scelti restano sempre.
    fn effetti(&self, scelti: [Option<u32>; 3], usciti: [i32; 3], mut ancora: impl FnMut() -> [i32; 3]) -> [i32; 3] {
        let mut v = effetti(scelti, usciti, &self.malus);
        let doppi = |v: &[i32; 3]| self.contrastano(v[0], v[1]) || self.contrastano(v[0], v[2]) || self.contrastano(v[1], v[2]);
        if scelti.iter().all(|e| e.is_none()) {
            return v;
        }
        for _ in 0..30 {
            if !doppi(&v) {
                return v;
            }
            v = effetti(scelti, ancora(), &self.malus);
        }
        let mut posti = [0, 1, 2];
        posti.sort_by_key(|i| !scelti.contains(&Some(v[*i].max(0) as u32)));
        for k in 1..3 {
            if posti[..k].iter().any(|i| self.contrastano(v[*i], v[posti[k]])) {
                v[posti[k]] = -1;
            }
        }
        v.sort_by_key(|e| *e <= 0);
        v
    }
}
unsafe fn ricetta(a: &Arma, noti: &Noti) -> Ricetta {
    let mut r = Ricetta([0; 24]);
    let vuota = f::<unsafe extern "system" fn(*mut Ricetta) -> usize>(0x6c0c10);
    vuota(&mut r);
    let mut riga = Riga { id: -1, dove: 0 };
    f::<unsafe extern "system" fn(*mut Riga, i32)>(0xe747f0)(&mut riga, a.riga);
    // ogni volta sorteggia abilita', effetti e incantesimi fra quelli possibili
    let estrai = |r: &mut Ricetta| {
        if riga.dove != 0 && a.rossa {
            // come quella sotto, ma di sicuro nella Profondita' (terzo e quarto) e di sicuro rossa (ultimo)
            f::<unsafe extern "system" fn(*const Riga, *mut Ricetta, u8, u8, i32, u8) -> u8>(0xe74a10)(&riga, r, 1, 1, 1, 1);
        } else if riga.dove != 0 {
            f::<unsafe extern "system" fn(*const Riga, *mut Ricetta, u8, u8)>(0xe74980)(&riga, r, 1, 0);
        }
    };
    estrai(&mut r);
    let altra = || {
        let mut altra = Ricetta([0; 24]);
        vuota(&mut altra);
        estrai(&mut altra);
        altra.0
    };
    let magie = incantesimi(a.poteri, [r.0[5], r.0[6]], || {
        let x = altra();
        [x[5], x[6]]
    });
    r.0[5..7].copy_from_slice(&magie);
    r.0[1] = a.poteri[0].map_or(r.0[1], |x| x as i32);
    r.0[0] = a.id as i32;
    let usciti = [r.0[2], r.0[3], r.0[4]];
    let v = noti.effetti(a.effetti, usciti, || {
        let x = altra();
        [x[2], x[3], x[4]]
    });
    r.0[2..5].copy_from_slice(&v);
    if !valida(&r) {
        // l'abilita' uscita dalla riga puo' non andare d'accordo con l'elemento: resta quella dell'arma
        r.0[1] = -1;
    }
    if !valida(&r) {
        // meglio solo gli effetti scelti, col malus, che nessuno
        let [x, y, z] = a.effetti;
        r.0[2..5].copy_from_slice(&effetti([x.or(Some(0)), y.or(Some(0)), z], v, &noti.malus));
    }
    if !valida(&r) {
        scrivi(&format!("[consegna] arma {} senza effetti: il gioco non li accetta", a.id));
        vuota(&mut r);
        r.0[0] = a.id as i32;
    }
    if a.rossa {
        *(&mut r as *mut Ricetta as *mut u8).add(0x1e) |= 2;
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
unsafe fn metti_in_mano(borsa: usize, mano: i32, a: &Arma, noti: &Noti) -> Result<(), String> {
    let r = ricetta(a, noti);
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
            let r = metti_in_mano(borsa, mano(posto), a, &c.noti);
            scrivi(&format!("[consegna] posto {}, arma {} dalla riga {}, rossa {}, effetti {:?}, abilita' e incantesimi {:?}: {r:?}", posto + 1, a.id, a.riga, a.rossa, a.effetti, a.poteri));
        }
    }
    // il gioco le ha contate creando il personaggio: a chi segue un compagno la sua scelta arriva dopo
    let ricontate = c.reliquie && crate::regole::riconta(corpo, c.sei_reliquie);
    if bonus(c, corpo) || c.armi.is_some() || ricontate {
        f::<unsafe extern "system" fn(usize)>(0x66eff0)(corpo);
    }
    ampolle(io, borsa, c.ampolle);
    if let Some(volute) = c.rune {
        rune(io, volute);
    }
    true
}
/// Le passive, come quando si raccolgono in partita (0x57a0f0): l'effetto sul personaggio e la voce fra i bonus nel menu.
/// Poi i conteggi, solo quelli con la loro reliquia. Vero se ha dato qualcosa.
unsafe fn bonus(c: &Consegna, corpo: usize) -> bool {
    let effetto = f::<unsafe extern "system" fn(usize, i32, u8)>(0x3c7fd0);
    for id in &c.passive {
        let Some(e) = passive::effetto_di(*id).filter(|e| *e > 0) else {
            scrivi(&format!("[consegna] passiva {id} sconosciuta"));
            continue;
        };
        effetto(corpo, e, 0);
        let menu = leggi(rva(MENU));
        if menu != 0 {
            f::<unsafe extern "system" fn(usize, u32, u8)>(0x7c5080)(menu, *id, 0);
        }
    }
    let reliquie = passive::addosso();
    let conti = passive::effetti_dei_conti(&c.conteggi, &passive::accese(&reliquie, c.sei_reliquie));
    conti.iter().for_each(|e| effetto(corpo, *e as i32, 0));
    scrivi(&format!("[consegna] passive {:?}, conteggi {:?}, reliquie {reliquie:?} (sei: {}): effetti {conti:?}", c.passive, c.conteggi, c.sei_reliquie));
    !c.passive.is_empty() || !conti.is_empty()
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
        (0xe74a10, [0x48, 0x89, 0x5c, 0x24]),
        (0x3c7fd0, [0x48, 0x8b, 0xc4, 0x48]),
        (0x7c5080, [0x48, 0x89, 0x5c, 0x24]),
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
        let v: Vec<_> = (0..5).map(|k| Consegna::rush(6, k, 0, true)).collect();
        assert!(v.windows(2).all(|x| x[0].rune <= x[1].rune && x[0].ampolle <= x[1].ampolle) && v.iter().all(|c| c.armi.is_none()));
        assert_eq!(v.iter().map(|c| c.livello).collect::<Vec<_>>(), [2, 0, 0, 0, 0]);
        // quanto costa ogni livello, dal 3 al 15: a che livello si arriva spendendo tutto, e cosa resta
        const COSTI: [u32; 13] = [7922, 12348, 16978, 21818, 26869, 32137, 37624, 43335, 49271, 55439, 61840, 68479, 75358];
        let arriva = |rune: u32| COSTI.iter().fold((2, rune, true), |(l, r, ancora), c| if ancora && r >= *c { (l + 1, r - c, true) } else { (l, r, false) });
        assert_eq!(RUSH.map(|x| arriva(x.1).0), [2, 5, 8, 11, 13, 15, 15]);
        assert_eq!(TORRE.map(|x| arriva(x.1).0), [2, 5, 7, 9, 10, 11, 13, 14, 15, 15]);
        assert!(TORRE.windows(2).all(|x| x[0].1 < x[1].1 && x[0].0 <= x[1].0) && arriva(TORRE[9].1 - 4 * 12_000).0 < 15);
        assert_eq!((Consegna::rush(9, 9, 0, false).rune, Consegna::rush(9, 20, 0, false).ampolle, Consegna::rush(9, 20, 2, false).ampolle), (Some(550_000), 7, 7));
        // come in una partita normale: si parte da 3 e si finisce a 7, con gli altari o senza; mai di piu'
        for t in [RUSH.as_slice(), &TORRE] {
            let q = if t.len() == 10 { 9 } else { 6 };
            let v = |trovate| (0..=q).map(|k| Consegna::rush(q, k, trovate, false).ampolle).collect::<Vec<_>>();
            assert!(v(0)[0] == 3 && v(0)[q] == 7 && v(0)[q - 1] + 2 >= 7 && v(2).iter().all(|n| *n <= 7), "{:?} {:?}", v(0), v(2));
        }
        assert!((30_000..50_000).contains(&arriva(RUSH[6].1).1), "alla fine resta qualcosa: {}", arriva(RUSH[6].1).1);
        assert!(arriva(RUSH[6].1 - 4 * 12_000).0 < 15, "quattro armi dal mercante costano un livello");
        // le reliquie si ricontano una volta sola, e la scelta resta
        assert_eq!(v.iter().map(|c| (c.reliquie, c.sei_reliquie)).collect::<Vec<_>>(), [(true, true), (false, true), (false, true), (false, true), (false, true)]);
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
    fn il_malus_al_suo_posto() {
        let malus = HashSet::from([90, 91]);
        let e = |s, u| effetti(s, u, &malus);
        assert_eq!(e([None; 3], [90, 1, 2]), [90, 1, 2], "niente di scelto: resta com'e' uscita");
        assert_eq!(e([Some(5), Some(6), None], [90, 1, 2]), [90, 5, 6], "i due bonus non tolgono il malus uscito");
        assert_eq!(e([Some(5), None, Some(91)], [90, 1, 2]), [91, 5, 2]);
        assert_eq!(e([Some(5), None, Some(91)], [1, 2, 90]), [5, 2, 91]);
        assert_eq!(e([None, None, Some(0)], [1, 90, 2]), [1, 2, -1]);
        // un'arma normale: un effetto solo, e il malus finisce subito dopo
        assert_eq!(e([Some(5), None, None], [1, -1, -1]), [5, -1, -1]);
        assert_eq!(e([Some(0), None, Some(91)], [1, -1, -1]), [91, -1, -1]);
    }
    #[test]
    fn effetti_diversi() {
        // 5 e 6 della stessa famiglia, 90 malus
        let noti = Noti { malus: HashSet::from([90]), famiglie: HashMap::from([(5, 1), (6, 1), (7, 2)]) };
        let mut volte = 0;
        let mut poi = |v: &'static [[i32; 3]]| {
            volte += 1;
            v[(volte - 1) % v.len()]
        };
        assert_eq!(noti.effetti([Some(5), None, None], [1, 5, 90], || poi(&[[6, 6, 90], [1, 7, 90]])), [5, 7, 90], "si rifa' finche' non e' un altro");
        assert_eq!(noti.effetti([Some(5), None, None], [1, 2, 90], || unreachable!()), [5, 2, 90]);
        // non esce mai altro: quello scelto e il malus restano
        assert_eq!(noti.effetti([Some(5), None, None], [1, 6, 90], || [1, 5, 90]), [5, 90, -1]);
        assert_eq!(noti.effetti([None, Some(5), None], [6, 1, 90], || [6, 1, 90]), [5, 90, -1]);
        // niente di scelto: quello che esce lo decide il gioco
        assert_eq!(noti.effetti([None; 3], [5, 6, 90], || unreachable!()), [5, 6, 90]);
    }
    #[test]
    fn dalla_scelta() {
        let c = catalogo(true);
        let a = c.armi.iter().find(|a| a.effetti == 3 && !a.varianti.is_empty()).unwrap();
        let mut s = Scelta::vuota(&c);
        s.livello = 9;
        let p = Pronte::default();
        // armi di partenza
        let v = Consegna::con(&s, &c, &p);
        assert!(v.livello == 9 && v.armi.is_none() && v.passive.is_empty() && v.conteggi.iter().all(|n| *n == 0) && !v.respawn && !v.sei_reliquie);
        // anche con le armi di partenza le passive arrivano
        (s.passive, s.conteggi[0], s.sei_reliquie) = (vec![8000000], 2, true);
        let v = Consegna::con(&s, &c, &p);
        assert_eq!((v.armi, v.passive, v.conteggi[0], v.sei_reliquie), (None, vec![8000000], 2, true));
        // scelte: ognuna alla sua rarita', posti vuoti a mani nude, casuale mai vuota
        s.modo = SCELTE;
        assert_eq!(Consegna::con(&s, &c, &p).armi, None, "tutto vuoto: restano quelle di partenza");
        s.armi[0] = Posto::Arma(a.varianti[0].0);
        s.effetti[0] = [Some(a.gruppo[0]), None, Some(0)];
        s.poteri[0] = [Some(4170), None, None];
        s.armi[4] = Posto::Caso;
        let v = Consegna::con(&s, &c, &p).armi.unwrap();
        let attesa = |piu, rossa| Some(Arma { id: a.varianti[0].0 + piu, riga: -1, effetti: [Some(a.gruppo[0]), None, Some(0)], poteri: [Some(4170), None, None], rossa });
        assert_eq!(v[0], attesa(0, false));
        for (r, atteso) in [(Rarita::Piu(1), attesa(1, false)), (Rarita::Piu(9), attesa(a.livello, false)), (Rarita::Rossa, attesa(0, true))] {
            s.rarita[0] = r;
            assert_eq!(Consegna::con(&s, &c, &p).armi.unwrap()[0], atteso);
        }
        assert_eq!(v.iter().map(|x| x.is_some()).collect::<Vec<_>>(), [true, false, false, false, true, false]);
        // tutte a caso: sei armi vere del catalogo, coi loro effetti
        s.modo = 1;
        let v = Consegna::con(&s, &c, &p).armi.unwrap();
        assert!(v.len() == 6 && v.iter().flatten().filter(|x| x.effetti == [None; 3] && x.poteri == [None; 3] && !x.rossa && c.arma(x.id).is_some()).count() == 6);
    }
}
