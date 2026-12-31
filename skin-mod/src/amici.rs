//! Colori visibili agli amici in Seamless.
//! Ogni giocatore pubblica i propri nella stanza Steam (dati del membro); chi ha la mod legge quelli degli altri
//! e li applica ai personaggi caricati con la stessa skin. Cio' che arriva da fuori viene controllato prima dell'uso.
//! Nella stessa stanza si dice anche che boss si e' scelto nell'arena: serve a chi ospita e lascia scegliere a un compagno.
use crate::{capelli, colore::{da_hex, hex, Rgb}, gioco::*, parti::{self, Tinte, Trama}, scrivi};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{c_char, c_void, CStr, CString},
    sync::{Mutex, OnceLock},
};
use windows::{
    core::{s, PCSTR},
    Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress},
};

const CHIAVE: &CStr = c"skin_personalizzate_2";
const CHIAVE_ARENA: &CStr = c"skin_personalizzate_arena";
/// La versione dell'arena di chi c'e' nella stanza: in squadra la password non si usa, e senza questo due versioni diverse giocherebbero
/// insieme vedendo boss, mercanti e stanze diverse.
const CHIAVE_VERSIONE: &CStr = c"skin_personalizzate_versione";
/// Steam accetta fino a 8191 caratteri; una skin ne usa poche centinaia.
const MASSIMO: usize = 4000;

/// Texture della skin indossata e colore di quelle cambiate.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Aspetto {
    skin: BTreeSet<String>,
    colori: BTreeMap<String, Rgb>,
}
fn nomi(firma: &str) -> BTreeSet<String> {
    firma.split('|').filter(|x| !x.is_empty()).map(String::from).collect()
}
fn in_testo(a: &Aspetto) -> String {
    let mut t = a.skin.iter().map(String::as_str).collect::<Vec<_>>().join("|");
    // se lo spazio non basta si perde qualche lucidita', mai un colore
    let (lucidi, colori): (Vec<_>, Vec<_>) = a.colori.iter().partition(|x| x.0.starts_with('='));
    for (n, c) in colori.into_iter().chain(lucidi) {
        let r = format!("\n{n}\t{}", hex(*c));
        if t.len() + r.len() <= MASSIMO {
            t += &r;
        }
    }
    t
}
fn da_testo(t: &str) -> Option<Aspetto> {
    if t.len() > MASSIMO {
        return None;
    }
    let mut r = t.lines();
    let skin = nomi(r.next()?);
    if skin.is_empty() || skin.len() > 64 || !skin.iter().all(|n| n.to_lowercase().ends_with("_a")) {
        return None;
    }
    let colori = r.take(256).filter_map(|x| x.split_once('\t')).filter(|x| x.0.len() < 100).filter_map(|(n, c)| Some((n.to_string(), da_hex(c)?))).collect();
    Some(Aspetto { skin, colori })
}
/// Il proprio personaggio nel mondo: tutti i nomi delle sue texture (si scambiano) e la chiave dei colori salvati,
/// fatta solo con quelle caricate.
fn io() -> Option<(BTreeSet<String>, String)> {
    let mondo = leggi(rva(0x3c0f0a8));
    let p = leggi(mondo + 0x174e8);
    if leggi(mondo) != rva(0x2c1b930) || leggi(p) != rva(0x2c307f8) {
        return None; // caricamento
    }
    let m = leggi(p + 0x680);
    let intera = nomi(&parti::firma_nomi(parti::texture(m).iter().map(|x| x.nome.as_str())));
    (!intera.is_empty()).then(|| (intera, parti::chiave(m)))
}
/// Colore di ogni texture dell'archivio. La normale segue i propri colori, la leggera quelli degli amici:
/// cosi' si distinguono anche con la stessa skin. Chi non indossa quella texture non conta.
fn colore(t: &Trama, mio: &Aspetto, amici: &[Aspetto]) -> Tinte {
    if t.nome.to_lowercase().starts_with("c0010_") {
        // bestia del Giustiziere: la propria, altrimenti quella dell'amico che lo usa
        let suo = |a: &&Aspetto| parti::giustiziere(a.skin.iter().map(String::as_str));
        let chi = Some(mio).filter(suo).or_else(|| amici.iter().find(suo));
        let rilievi = parti::di_colore(&t.nome).is_some();
        return chi.map_or(vec![], |a| if rilievi { parti::tinte(&t.nome, |k| a.colori.get(k).copied()) } else { parti::tinte_bestia(&t.nome, &a.colori) });
    }
    // le texture della luce e dei rilievi non sono fra i nomi della skin: vale quella di colore che le accompagna
    let stoffa = t.nome.strip_suffix("_em").map(|x| format!("{x}_a")).or_else(|| parti::di_colore(&t.nome)).unwrap_or(t.nome.clone());
    let veste = |a: &Aspetto| a.skin.contains(&stoffa) || a.colori.keys().filter_map(|k| k.split('#').next()).any(|k| k == t.nome || k == stoffa);
    let amico = amici.iter().find(|a| veste(a));
    let chi = if veste(mio) && !(t.semplice && amico.is_some()) { Some(mio) } else { amico };
    chi.map_or(vec![], |a| parti::tinte(&t.nome, |k| a.colori.get(k).copied()))
}
/// Tinta dei capelli dei personaggi nel mondo: prima il proprio, poi gli altri.
fn capelli_nel_mondo(mio: &Aspetto, amici: &[Aspetto]) {
    let mondo = leggi(rva(0x3c0f0a8));
    let io = leggi(mondo + 0x174e8);
    let (da, a) = (leggi(mondo + 0x17b98), leggi(mondo + 0x17ba0));
    let altri = if da != 0 && a > da && a - da <= 0x800 { blocco(da, (a - da) / 8) } else { vec![] };
    let mut fatti = BTreeSet::new();
    for p in std::iter::once(io).chain(altri.into_iter().filter(|p| *p != io)) {
        if leggi(p) != rva(0x2c307f8) {
            continue;
        }
        let m = leggi(p + 0x680);
        let suo = if p == io {
            Some(mio)
        } else {
            let skin = nomi(&parti::firma_nomi(parti::texture(m).iter().map(|x| x.nome.as_str())));
            amici.iter().find(|a| !skin.is_empty() && a.skin == skin)
        };
        capelli::porta(m, |k| suo.and_then(|a| a.colori.get(k).copied()), &mut fatti);
    }
}

/// Stanze Steam in cui siamo entrati.
static STANZE: Mutex<Vec<u64>> = Mutex::new(vec![]);
/// Appena entrati, anche di nuovo nella stessa: i colori vanno ripubblicati.
static NUOVE: Mutex<Vec<u64>> = Mutex::new(vec![]);
/// Evento LobbyEnter_t: stanza a +0, esito a +16 (1 = entrati). Steam puo' chiamare una delle due forme di `Run`:
/// i primi due argomenti sono gli stessi.
unsafe extern "system" fn entrato(_: *mut c_void, dati: *const u8) {
    if dati.is_null() {
        return;
    }
    let (stanza, esito) = ((dati as *const u64).read_unaligned(), (dati.add(16) as *const u32).read_unaligned());
    if esito == 1 {
        NUOVE.lock().unwrap().push(stanza);
        let mut s = STANZE.lock().unwrap();
        if !s.contains(&stanza) {
            s.push(stanza);
        }
    }
}
unsafe extern "system" fn dimensione(_: *mut c_void) -> i32 {
    24
}
/// CCallbackBase di Steam.
#[repr(C)]
struct Avviso {
    tabella: *const [usize; 3],
    stato: u8,
    numero: i32,
}
type Membri = unsafe extern "C" fn(usize, u64) -> i32;
type Membro = unsafe extern "C" fn(usize, u64, i32) -> u64;
type Metti = unsafe extern "C" fn(usize, u64, *const c_char, *const c_char);
type Prendi = unsafe extern "C" fn(usize, u64, u64, *const c_char) -> *const c_char;
#[derive(Clone, Copy)]
struct Steam {
    stanze: usize,
    io: u64,
    membri: Membri,
    membro: Membro,
    metti: Metti,
    prendi: Prendi,
}
/// None finche' il gioco non ha avviato Steam.
unsafe fn collega() -> Option<Steam> {
    let m = GetModuleHandleA(s!("steam_api64.dll")).ok()?;
    let cerca = |n: PCSTR| GetProcAddress(m, n).map(|p| p as usize);
    let apri: unsafe extern "C" fn() -> usize = std::mem::transmute(cerca(s!("SteamAPI_SteamMatchmaking_v009"))?);
    let registra: unsafe extern "C" fn(*mut Avviso, i32) = std::mem::transmute(cerca(s!("SteamAPI_RegisterCallback"))?);
    let utente: unsafe extern "C" fn() -> usize = std::mem::transmute(cerca(s!("SteamAPI_SteamUser_v021"))?);
    let id: unsafe extern "C" fn(usize) -> u64 = std::mem::transmute(cerca(s!("SteamAPI_ISteamUser_GetSteamID"))?);
    let r = Steam {
        io: Some(utente()).filter(|p| *p != 0).map(|p| id(p)).filter(|i| *i != 0)?,
        membri: std::mem::transmute::<usize, Membri>(cerca(s!("SteamAPI_ISteamMatchmaking_GetNumLobbyMembers"))?),
        membro: std::mem::transmute::<usize, Membro>(cerca(s!("SteamAPI_ISteamMatchmaking_GetLobbyMemberByIndex"))?),
        metti: std::mem::transmute::<usize, Metti>(cerca(s!("SteamAPI_ISteamMatchmaking_SetLobbyMemberData"))?),
        prendi: std::mem::transmute::<usize, Prendi>(cerca(s!("SteamAPI_ISteamMatchmaking_GetLobbyMemberData"))?),
        stanze: Some(apri()).filter(|p| *p != 0)?,
    };
    // restano vivi per tutta la partita: Steam ne tiene l'indirizzo
    let tabella = Box::leak(Box::new([entrato as *const () as usize, entrato as *const () as usize, dimensione as *const () as usize]));
    registra(Box::leak(Box::new(Avviso { tabella, stato: 0, numero: 504 })), 504);
    Some(r)
}

/// Per chiedere a Steam anche fuori dal filo dei colori.
static COLLEGATO: OnceLock<Steam> = OnceLock::new();
/// Cosa dicono gli altri nelle stanze dove si e', chiesto a Steam adesso: per ognuno le `chiavi`, vuote se non le ha scritte.
fn dagli_altri<const N: usize>(chiavi: [&CStr; N]) -> Vec<[String; N]> {
    let Some(st) = COLLEGATO.get() else { return vec![] };
    let stanze = STANZE.lock().unwrap().clone();
    let mut v = vec![];
    for s in stanze {
        let n = unsafe { (st.membri)(st.stanze, s) };
        let membri: Vec<u64> = (0..n.clamp(0, 16)).map(|i| unsafe { (st.membro)(st.stanze, s, i) }).collect();
        if membri.contains(&st.io) {
            v.extend(membri.into_iter().filter(|m| *m != st.io).map(|m| {
                chiavi.map(|k| {
                    let p = unsafe { (st.prendi)(st.stanze, s, m, k.as_ptr()) };
                    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("").to_string() }
                })
            }));
        }
    }
    v
}
/// Cosa hanno scelto nell'arena gli altri.
pub fn scelte_dei_compagni() -> Vec<String> {
    dagli_altri([CHIAVE_ARENA]).into_iter().map(|[t]| t).filter(|t| !t.is_empty() && t.len() < 8).collect()
}
/// Fra gli altri nella stanza c'e' chi ha un'altra versione dell'arena?
pub fn versioni_diverse() -> bool {
    let altri = dagli_altri([CHIAVE_VERSIONE, CHIAVE]);
    let dette: Vec<&str> = altri.iter().map(|[v, _]| if v.is_empty() { "non detta" } else { v }).collect();
    if !altri.is_empty() {
        scrivi(&format!("[amici] versione dell'arena {}, dei compagni {dette:?}", crate::spedizioni::VERSIONE));
    }
    altri.iter().any(|[v, colori]| diversa(v, !colori.is_empty()))
}
/// Chi ha detto i colori ma non la versione ha una mod di prima. Chi non ha detto niente non si sa: puo' essere appena entrato.
fn diversa(versione: &str, colori: bool) -> bool {
    if versione.is_empty() { colori } else { versione != crate::spedizioni::VERSIONE.to_string() }
}
/// Pubblica i propri colori nelle stanze aperte e raccoglie quelli degli altri.
fn scambia(st: &Steam, mio: &Aspetto) -> Vec<Aspetto> {
    static PUBBLICATO: Mutex<BTreeMap<u64, Aspetto>> = Mutex::new(BTreeMap::new());
    static DETTO: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());
    let mut fatto = PUBBLICATO.lock().unwrap();
    let mut detto = DETTO.lock().unwrap();
    let arena = crate::motore::scelta_da_dire();
    let mut v = vec![];
    for s in std::mem::take(&mut *NUOVE.lock().unwrap()) {
        fatto.remove(&s);
        detto.remove(&s);
    }
    let stanze = STANZE.lock().unwrap().clone();
    for s in stanze {
        let n = unsafe { (st.membri)(st.stanze, s) };
        let membri: Vec<u64> = (0..n.clamp(0, 16)).map(|i| unsafe { (st.membro)(st.stanze, s, i) }).collect();
        if !membri.contains(&st.io) {
            // usciti: Steam continua a contare almeno un membro, ma non siamo noi
            STANZE.lock().unwrap().retain(|x| *x != s);
            fatto.remove(&s);
            detto.remove(&s);
            scrivi("[amici] stanza lasciata");
            continue;
        }
        if !detto.contains_key(&s) {
            // prima dei colori: chi vede quelli e non questa ci prende per una versione vecchia
            if let Ok(t) = CString::new(crate::spedizioni::VERSIONE.to_string()) {
                unsafe { (st.metti)(st.stanze, s, CHIAVE_VERSIONE.as_ptr(), t.as_ptr()) };
            }
            detto.insert(s, String::new());
        }
        if detto.get(&s).map_or("", |t| t) != arena {
            if let Ok(t) = CString::new(arena.as_str()) {
                unsafe { (st.metti)(st.stanze, s, CHIAVE_ARENA.as_ptr(), t.as_ptr()) };
                detto.insert(s, arena.clone());
            }
        }
        if !mio.skin.is_empty() && fatto.get(&s) != Some(mio) {
            if let Ok(t) = CString::new(in_testo(mio)) {
                unsafe { (st.metti)(st.stanze, s, CHIAVE.as_ptr(), t.as_ptr()) };
                scrivi(&format!("[amici] pubblicati {} colori, giocatori nella stanza {n}", mio.colori.len()));
                fatto.insert(s, mio.clone());
            }
        }
        for m in membri.into_iter().filter(|m| *m != st.io) {
            let p = unsafe { (st.prendi)(st.stanze, s, m, CHIAVE.as_ptr()) };
            if p.is_null() {
                continue;
            }
            if let Some(a) = unsafe { CStr::from_ptr(p) }.to_str().ok().and_then(da_testo) {
                if !v.contains(&a) {
                    v.push(a);
                }
            }
        }
    }
    v
}
/// Scrive nel registro, solo quando cambia, cosa e' arrivato e quante texture si sono trovate.
fn racconta(tutte: &[Trama], altri: &[Aspetto]) {
    static PRIMA: Mutex<String> = Mutex::new(String::new());
    let mut t = String::new();
    for a in altri {
        let sue = |s: bool| tutte.iter().filter(|x| x.semplice == s && a.colori.keys().any(|k| k.split('#').next() == Some(&x.nome))).count();
        t += &format!("[amici] ricevuti {} colori per {}; da colorare: {} normali, {} leggere\n", a.colori.len(), a.skin.iter().cloned().collect::<Vec<_>>().join(", "), sue(false), sue(true));
    }
    let mut prima = PRIMA.lock().unwrap();
    if *prima != t {
        scrivi(if t.is_empty() { "[amici] nessun aspetto ricevuto" } else { t.trim_end() });
        *prima = t;
    }
}
/// Ogni mezzo secondo, dal filo che tiene i colori. Con lo specchio aperto le texture le decide lui: si continua solo a scambiare.
pub fn passo(specchio: bool, finto: Option<&str>) {
    static STEAM: Mutex<Option<Steam>> = Mutex::new(None);
    static MIO: Mutex<Option<(BTreeSet<String>, String)>> = Mutex::new(None);
    let mut st = STEAM.lock().unwrap();
    if st.is_none() {
        *st = unsafe { collega() };
        if let Some(s) = *st {
            let _ = COLLEGATO.set(s);
            scrivi("[amici] Steam collegato");
        }
    }
    // durante i caricamenti il personaggio manca: si resta con l'ultimo aspetto
    let mut skin = MIO.lock().unwrap();
    let adesso = io();
    let nel_mondo = adesso.is_some();
    if let Some((i, k)) = adesso {
        // caricata solo in parte: vale la chiave completa gia' vista
        if !skin.as_ref().is_some_and(|(vi, vk)| *vi == i && vk.len() > k.len()) {
            *skin = Some((i, k));
        }
    }
    let mio = skin.as_ref().map_or(Aspetto::default(), |(i, k)| Aspetto { skin: i.clone(), colori: parti::compatta(parti::di(k)) });
    let mut altri = st.as_ref().map_or(vec![], |st| scambia(st, &mio));
    altri.extend(finto.and_then(da_testo)); // prova da soli: skin_prova_amico.txt fa da amico
    // fiamme e spiriti evocati: quelli della propria Rediviva, altrimenti dell'amico che la usa
    use crate::effetti::{self, FIAMME, SPIRITI};
    let di_chi = |giusta: &dyn Fn(&Aspetto) -> bool| std::iter::once(&mio).chain(&altri).find(|a| giusta(a));
    let rediviva = di_chi(&|a| effetti::rediviva(a.skin.iter().map(String::as_str)));
    let suo = |a: Option<&Aspetto>, k: &str| a.and_then(|a| parti::colore_effetto(k, &a.colori));
    // le aquile hanno modello e scia in comune fra i giocatori: tutte del colore di Giocatore 1
    let aquile = crate::ui::delle_aquile();
    effetti::porta([suo(rediviva, FIAMME), None, None, aquile], suo(rediviva, SPIRITI));
    if specchio || !nel_mondo {
        return;
    }
    let tutte = parti::archivio();
    racconta(&tutte, &altri);
    let n = parti::porta(parti::MONDO, tutte.into_iter().map(|t| (if parti::aquila(&t.nome) { aquile.map_or(vec![], |c| vec![Some(c)]) } else { colore(&t, &mio, &altri) }, t.nome, t.gx)).collect());
    capelli_nel_mondo(&mio, &altri);
    if n > 0 {
        scrivi(&format!("[amici] nel mondo: {n} texture cambiate"));
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    fn uno(skin: &str, colori: &[(&str, Rgb)]) -> Aspetto {
        Aspetto { skin: nomi(skin), colori: colori.iter().map(|(n, c)| (n.to_string(), *c)).collect() }
    }
    #[test]
    fn andata_e_ritorno() {
        let a = uno("BD_M_1[Arm]_a|BD_M_1[Leg]_a", &[("BD_M_1[Arm]_a", [1, 171, 255]), ("WP_A_1_a", [0, 0, 0])]);
        assert_eq!(da_testo(&in_testo(&a)), Some(a));
        // dati rovinati o esagerati
        for t in ["", "ciao", "|||", "0123456789abcdef", "\u{e8}\u{e8}\u{e8}\u{e8}\u{e8}\u{e8}\u{e8}\u{e8}"] {
            assert_eq!(da_testo(t), None, "{t}");
        }
        assert_eq!(da_testo(&"0".repeat(5000)), None);
        assert!(da_testo("BD_1_a\nriga\nx\t\u{e8}\u{e8}\u{e8}\ny\t#12").unwrap().colori.is_empty());
        let molti = Aspetto { skin: nomi("BD_1_a"), colori: (0..500).map(|i| (format!("BD_{i}_a"), [0; 3])).collect() };
        assert!(da_testo(&in_testo(&molti)).is_some());
        // una skin con tutte le parti e i dettagli colorati arriva intera
        let piena = Aspetto { skin: nomi("BD_1_a"), colori: (0..120).map(|i| (format!("BD_{i}_a"), [1; 3])).collect() };
        assert_eq!(da_testo(&in_testo(&piena)), Some(piena));
    }
    #[test]
    fn versione_dei_compagni() {
        let mia = crate::spedizioni::VERSIONE.to_string();
        assert_eq!([diversa(&mia, true), diversa(&mia, false), diversa("11", true), diversa("", true), diversa("", false)], [false, false, true, true, false]);
    }
    #[test]
    fn precedenze() {
        let c = |nome: &str, semplice, mio: &Aspetto, amici: &[Aspetto]| colore(&Trama { nome: nome.into(), gx: 0, semplice }, mio, amici).first().copied().flatten();
        let mio = uno("A_a|F_a", &[("A_a", [1; 3])]);
        let amici = [uno("B_a", &[("B_a", [2; 3]), ("W_a", [5; 3])]), uno("A_a|F_a", &[("A_a", [7; 3])])];
        // stessa skin: la normale e' mia, la leggera dell'amico
        assert_eq!((c("A_a", false, &mio, &amici), c("A_a", true, &mio, &amici)), (Some([1; 3]), Some([7; 3])));
        // da solo valgono i miei anche sulla leggera; una parte non colorata resta originale
        assert_eq!((c("A_a", true, &mio, &[]), c("F_a", false, &mio, &amici)), (Some([1; 3]), None));
        // skin e arma dell'amico, in tutte e due le forme; chi non c'entra resta originale
        assert_eq!((c("B_a", false, &mio, &amici), c("B_a", true, &mio, &amici), c("W_a", true, &mio, &amici)), (Some([2; 3]), Some([2; 3]), Some([5; 3])));
        assert_eq!(c("Z_a", true, &mio, &amici), None);
        // zone e capelli viaggiano nelle stesse righe di sempre e tornano identici
        let z = uno("BD_M_5000_a", &[("BD_M_5000_a#Guanti", [4; 3]), ("@capelli", [6; 3])]);
        let z = da_testo(&in_testo(&z)).unwrap();
        assert_eq!(z.colori.get("@capelli"), Some(&[6; 3]));
        let t = colore(&Trama { nome: "BD_M_5000_a".into(), gx: 0, semplice: true }, &mio, &[z]);
        assert!(t.len() > 8 && t.iter().flatten().count() == 1);
    }
    /// Con Steam acceso e il gioco chiuso: crea una stanza privata vera, pubblica e rilegge, poi la lascia.
    /// cargo test stanza_vera -- --ignored --nocapture, con steam_api64.dll del gioco in STEAM_DLL
    #[test]
    #[ignore]
    fn stanza_vera() {
        use windows::Win32::System::LibraryLoader::LoadLibraryW;
        unsafe {
            std::env::set_var("SteamAppId", "2622380");
            let m = LoadLibraryW(&windows::core::HSTRING::from(std::env::var("STEAM_DLL").unwrap())).unwrap();
            let cerca = |n: PCSTR| GetProcAddress(m, n).expect("funzione assente") as usize;
            let avvia: unsafe extern "C" fn() -> bool = std::mem::transmute(cerca(s!("SteamAPI_Init")));
            let gira: unsafe extern "C" fn() = std::mem::transmute(cerca(s!("SteamAPI_RunCallbacks")));
            let crea: unsafe extern "C" fn(usize, i32, i32) -> u64 = std::mem::transmute(cerca(s!("SteamAPI_ISteamMatchmaking_CreateLobby")));
            let lascia: unsafe extern "C" fn(usize, u64) = std::mem::transmute(cerca(s!("SteamAPI_ISteamMatchmaking_LeaveLobby")));
            let chiudi: unsafe extern "C" fn() = std::mem::transmute(cerca(s!("SteamAPI_Shutdown")));
            assert!(avvia(), "Steam non risponde");
            let st = collega().expect("funzioni di Steam");
            crea(st.stanze, 0, 1); // privata, un posto solo
            for _ in 0..100 {
                gira();
                if !STANZE.lock().unwrap().is_empty() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            let stanza = *STANZE.lock().unwrap().first().expect("avviso di ingresso non arrivato");
            let mio = uno("BD_M_1_a", &[("BD_M_1_a", [1, 171, 255])]);
            assert!(scambia(&st, &mio).is_empty());
            let io = st.io;
            let t = CStr::from_ptr((st.prendi)(st.stanze, stanza, io, CHIAVE.as_ptr())).to_str().unwrap().to_string();
            println!("membri {}, riletto {} caratteri", (st.membri)(st.stanze, stanza), t.len());
            assert_eq!(da_testo(&t), Some(mio));
            lascia(st.stanze, stanza);
            gira();
            scambia(&st, &Aspetto::default());
            assert!(STANZE.lock().unwrap().is_empty(), "uscita non riconosciuta");
            chiudi();
        }
    }
}
