//! Bottone "Arena" nella lista delle spedizioni, sotto "Profondo della notte" e con lo stesso sfondo animato.
//! La lista del gioco (MatchingBossSelectDialog) e' fatta di voci da 0x28 byte: il numero della voce a +0x10 (100 e'
//! Profondo della notte, e solo lui da' lo sfondo animato), la sua riga di NightBossMenuParam a +0x18, poi otto
//! segni da un byte. La nostra e' una voce 100 con una copia privata della riga: da quella la si riconosce.
use crate::{boss::a_caso, compagno, gioco::*, incontro::Cerca, penombra, scena::Pezzo, scrivi};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{atomic::{AtomicU32, AtomicU8, AtomicUsize, Ordering::SeqCst}, Mutex, OnceLock},
    time::Instant,
};

const PROFONDO: u32 = 100;
const VOCE: usize = 0x28;
/// Voci della finestra: elenco, griglia col cursore.
const ELENCO: usize = 0x19a0;
const GRIGLIA: usize = 0xff0;
/// La schermata con la lista, e dentro il riquadro dei dettagli a destra.
const LISTA: usize = 0x2c5e408;
const RIQUADRO: usize = 0x2010;
const NOME: &str = "Arena";
const TITOLO: &str = "Arena";
/// Sotto la barra dei punti, al posto della spiegazione del Profondo della notte.
const SPIEGA: &str = "Penombra: i tuoi punti nella Boss Rush. Si sale battendo il Signore della Notte; dal secondo grado in poi, cadere costa punti.";
const RIGA: usize = 0x44;

/// Copia della riga di Profondo della notte: il suo indirizzo e' il segno della nostra voce.
static NOSTRA: OnceLock<Box<[u64; RIGA.div_ceil(8)]>> = OnceLock::new();
fn segno() -> usize {
    NOSTRA.get().map_or(0, |r| r.as_ptr() as usize)
}
fn e_nostra(voce: usize) -> bool {
    segno() != 0 && voce != 0 && leggi(voce + 0x18) == segno()
}
/// La voce nuova, partendo dall'ultima della lista (di solito Profondo della notte).
fn voce_da(ultima: [u8; VOCE], riga: usize) -> [u8; VOCE] {
    let mut v = ultima;
    v[0x10..0x14].copy_from_slice(&PROFONDO.to_le_bytes());
    v[0x18..0x20].copy_from_slice(&riga.to_le_bytes());
    v[0x20..].fill(0);
    v
}
/// Il gioco ha appena messo in ordine la sua lista: la nostra voce va in fondo.
unsafe extern "system" fn in_ordine(elenco: usize) -> usize {
    crate::motore::in_lista();
    let r = f::<unsafe extern "system" fn(usize) -> usize>(0x8dd320)(elenco);
    let _ = catch_unwind(AssertUnwindSafe(|| aggiungi(elenco)));
    r
}
unsafe fn aggiungi(elenco: usize) {
    let (a, z) = (leggi(elenco + 0x10), leggi(elenco + 0x18));
    if !crate::arena::presente() || a == 0 || z <= a || (z - a) % VOCE != 0 {
        return;
    }
    if (a..z).step_by(VOCE).any(e_nostra) {
        return;
    }
    let ultima = *((z - VOCE) as *const [u8; VOCE]);
    let riga = leggi(z - VOCE + 0x18);
    let copia = blocco(riga, RIGA.div_ceil(8));
    if copia.is_empty() {
        return scrivi("[arena] riga della lista spedizioni non leggibile");
    }
    NOSTRA.get_or_init(|| Box::new(std::array::from_fn(|i| copia[i] as u64)));
    #[repr(align(16))]
    struct Voce(#[allow(dead_code)] [u8; VOCE]);
    let v = Voce(voce_da(ultima, segno()));
    f::<unsafe extern "system" fn(usize, *const Voce) -> usize>(0x9e77c0)(elenco, &v);
    static UNA: std::sync::Once = std::sync::Once::new();
    UNA.call_once(|| scrivi(&format!("[arena] bottone aggiunto alla lista delle spedizioni, voci {}", (z - a) / VOCE + 1)));
}
/// Il gioco disegna una riga della lista. `oggetto` viene consumato: il testo si cerca prima.
unsafe extern "system" fn disegna(voce: usize, oggetto: usize) -> usize {
    let nostra = e_nostra(voce);
    let testo = if nostra {
        // sempre accesa, mai segnata come bersaglio scelto; il riquadro sulla riga (+0x24, +0x25) resta al gioco
        for k in [0x21, 0x22, 0x23, 0x26, 0x27] {
            *((voce + k) as *mut u8) = 0;
        }
        Pezzo::trova(oggetto, "Name/Text_0")
    } else {
        None
    };
    let r = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x8db570)(voce, oggetto);
    if let Some(t) = testo {
        t.scrivi(NOME);
    }
    r
}
/// Punti da mostrare nel riquadro al posto di quelli del Profondo, mentre il gioco lo riempie per la nostra riga.
static PUNTI: AtomicU32 = AtomicU32::new(DEL_PROFONDO);
const DEL_PROFONDO: u32 = u32::MAX;
fn i_nostri() -> Option<u32> {
    Some(PUNTI.load(SeqCst)).filter(|p| *p != DEL_PROFONDO)
}
/// Quelli della Penombra; il file si rilegge al massimo una volta al secondo.
fn della_penombra() -> u32 {
    static LETTI: Mutex<Option<(Instant, u32)>> = Mutex::new(None);
    let mut l = LETTI.lock().unwrap();
    match *l {
        Some((t, p)) if t.elapsed().as_secs() < 1 => p,
        _ => l.insert((Instant::now(), penombra::leggi().punti)).1,
    }
}
/// Fa riempire qualcosa al gioco coi punti giusti per questa voce.
unsafe fn coi_punti<R>(voce: usize, riempi: impl FnOnce() -> R) -> R {
    let prima = PUNTI.swap(if e_nostra(voce) { della_penombra() } else { DEL_PROFONDO }, SeqCst);
    let r = riempi();
    PUNTI.store(prima, SeqCst);
    r
}
/// Il riquadro chiede una alla volta le cose da scrivere: barra, punti, soglia, emblema.
unsafe extern "system" fn valore(voce: usize, esce: usize, quale: u32) -> usize {
    coi_punti(voce, || f::<unsafe extern "system" fn(usize, usize, u32) -> usize>(0x8daf40)(voce, esce, quale))
}
/// I punti del Profondo: barra, soglia ed emblema il gioco li ricava da questi, e le soglie della Penombra sono le stesse.
unsafe extern "system" fn punti(rete: usize) -> u32 {
    i_nostri().unwrap_or_else(|| f::<unsafe extern "system" fn(usize) -> u32>(0xb66db0)(rete))
}
unsafe extern "system" fn punti_di_chi_gioca() -> u32 {
    i_nostri().unwrap_or_else(|| f::<unsafe extern "system" fn() -> u32>(0x7ec680)())
}
/// I primati nel Profondo, da cui escono i distintivi in alto a destra: sulla nostra riga non c'entrano.
unsafe extern "system" fn primati() -> usize {
    static NESSUNO: [u64; 0x40] = [0; 0x40];
    if i_nostri().is_some() { NESSUNO.as_ptr() as usize } else { f::<unsafe extern "system" fn() -> usize>(0x1fea80)() }
}
/// L'ultima volta che la lista delle spedizioni si e' mossa: quando si ferma, e' stata chiusa.
static MOSSA: Mutex<Option<Instant>> = Mutex::new(None);
/// Quattro volte al secondo: chiuse la lista e la finestra dell'arena, che mostra il nostro, gli emblemi tornano quelli del gioco.
pub fn guarda() {
    if !crate::arena::aperta() && MOSSA.lock().unwrap().is_none_or(|t| t.elapsed().as_millis() > 700) {
        penombra::nel_menu(false);
    }
}
/// Riquadro a destra coi dettagli della riga su cui si e'.
unsafe extern "system" fn dettagli(riquadro: usize, voce: usize) -> usize {
    let nostra = e_nostra(voce);
    if !nostra {
        crate::motore::in_lista();
    }
    *MOSSA.lock().unwrap() = Some(Instant::now());
    penombra::nel_menu(nostra);
    let r = coi_punti(voce, || f::<unsafe extern "system" fn(usize, usize) -> usize>(0x9ff3c0)(riquadro, voce));
    if nostra {
        if let Some(t) = Pezzo::trova(riquadro + 0x78, "ItemList/Item_2_0/Value_1") {
            t.scrivi(SPIEGA);
        }
        if let Some(t) = Pezzo::trova(riquadro + 0x78, "ItemList/BossName/Value_1") {
            t.scrivi(TITOLO);
        }
    }
    r
}
/// La schermata delle spedizioni nascosta mentre c'e' l'arena; 0 = nessuna. Resta aperta: il gioco non deve ricaricarla.
static NASCOSTA: AtomicUsize = AtomicUsize::new(0);
/// La lista e, se si riconosce, la schermata che la contiene, con titolo e schede. Il riquadro dei dettagli e' una schermata
/// per conto suo: senza spegnerlo, la descrizione di Profondo della notte si legge dietro la nostra finestra.
unsafe fn si_vede(d: usize, si: bool) {
    let mostra = |pezzo: usize| {
        if leggi(pezzo) == rva(0x2be4990) {
            f::<unsafe extern "system" fn(usize, bool)>(0x777770)(pezzo, si);
        }
    };
    let sopra = leggi(leggi(d + 0xfc0) + 8);
    for s in [d, sopra] {
        if [LISTA, 0x2c60178, 0x2c4b078, 0x2c4a6e8].contains(&leggi(s).wrapping_sub(rva(0))) {
            mostra(s + 0x120);
        }
    }
    if leggi(d) == rva(LISTA) {
        mostra(d + RIQUADRO + 0x78);
    }
}
/// L'ultima schermata da cui si e' aperta l'arena, che finche' l'arena c'e' non puo' essere stata chiusa.
static SOTTO: AtomicUsize = AtomicUsize::new(0);
pub unsafe fn nascondi() {
    let d = SOTTO.load(SeqCst);
    if d != 0 {
        NASCOSTA.store(d, SeqCst);
        si_vede(d, false);
    }
}
/// Nasconde la schermata `d` finche' c'e' una nostra finestra.
pub unsafe fn nascondi_questa(d: usize) {
    SOTTO.store(d, SeqCst);
    nascondi();
}
/// A ogni fotogramma di `d`: se la nostra finestra non c'e' piu', torna in vista.
pub unsafe fn rivela_se(d: usize) {
    if NASCOSTA.load(SeqCst) == d && !crate::finestra::viva() {
        rivela();
    }
}
/// Rimette in vista la schermata. Si chiama appena si preme indietro, quando c'e' ancora di sicuro.
pub unsafe fn rivela() {
    let d = NASCOSTA.swap(0, SeqCst);
    if d != 0 {
        si_vede(d, true);
    }
}
/// Dove sta la nostra riga quando e' scelta: e' l'ultima, quindi sempre in fondo alla lista.
const RIGA_IN_FONDO: [f32; 4] = [85.0, 842.0, 470.0, 70.0];
/// Pulsante premuto, e il clic sulla nostra riga a cui il gioco non ha ancora risposto.
static CLIC: Mutex<(bool, Option<Instant>)> = Mutex::new((true, None));
/// Se il gioco non raccoglie un clic sulla nostra riga, lo si fa valere qui.
unsafe fn clic(d: usize) {
    let mut c = CLIC.lock().unwrap();
    let m = crate::mouse::leggi();
    if crate::finestra::viva() || m.is_none() {
        *c = (true, None);
        return;
    }
    let m = m.unwrap();
    let [x, y, w, h] = RIGA_IN_FONDO;
    let sopra = m.x >= x && m.x < x + w && m.y >= y && m.y < y + h;
    if m.sinistro && !std::mem::replace(&mut c.0, m.sinistro) && sopra && scelta(d) {
        c.1 = Some(Instant::now());
    }
    c.0 = m.sinistro;
    // il gioco risponde premendo o lasciando: gli si da' il tempo di farlo
    if !m.sinistro && c.1.is_some_and(|t| t.elapsed().as_millis() > 180) {
        c.1 = None;
        drop(c);
        if sopra && scelta(d) {
            scrivi("[arena] clic sulla riga non raccolto dal gioco");
            ok(d);
        }
    }
}
/// La riga su cui si e' e' la nostra, e si e' sulla lista.
unsafe fn scelta(d: usize) -> bool {
    // 1: si e' sul bottone "Avvia spedizione"
    if *((d + 0xde8) as *const u8) == 1 {
        return false;
    }
    let i = f::<unsafe extern "system" fn(usize) -> i32>(0x781a50)(d + GRIGLIA);
    let (a, z) = (leggi(d + ELENCO + 0x10), leggi(d + ELENCO + 0x18));
    let voce = a + i.max(0) as usize * VOCE;
    i >= 0 && voce < z && e_nostra(voce)
}
/// La schermata da cui avviare la spedizione dell'arena appena la nostra finestra non c'e' piu'; 0 = nessuna.
static PARTE: AtomicUsize = AtomicUsize::new(0);
pub fn parti_dopo() {
    PARTE.store(SOTTO.load(SeqCst), SeqCst);
}
/// Le spedizioni che si possono scegliere, nell'ordine della lista: il numero e' la riga di NightBossMenuParam.
fn aperte(d: usize) -> Vec<u32> {
    let (a, z) = (leggi(d + ELENCO + 0x10), leggi(d + ELENCO + 0x18));
    if a == 0 || z <= a || z - a > 200 * VOCE {
        return vec![];
    }
    (a..z).step_by(VOCE).filter(|v| !e_nostra(*v)).map(|v| leggi(v + 0x10) as u32).filter(|n| *n != PROFONDO).collect()
}
pub fn nella_lista(riga: u32) -> bool {
    let d = SOTTO.load(SeqCst);
    d != 0 && aperte(d).contains(&riga)
}
/// Il gestore della ricerca: +0xa8 si e' in squadra, +0xba si e' il capo, +0x1c6 il bottone non risponde.
fn squadra(d: usize) -> Option<bool> {
    let g = leggi(d + 0xfc0);
    (d != 0 && g != 0 && leggi(g + 0xa8) & 0xff != 0).then(|| leggi(g + 0xb8) >> 16 & 0xff != 0)
}
/// Cosa fa adesso il bottone in fondo alla lista, come in 0x9eb570: 0 avvia, 1 annulla la ricerca; in squadra 2 pronto,
/// 3 non piu' pronto. La squadra parte solo quando sono pronti tutti, capo compreso: "Avvia" non la fa partire.
fn bottone(modo: u32, fermo: bool) -> Option<usize> {
    match modo {
        0 if !fermo => Some(0x9eebe0),
        2 if !fermo => Some(0x9ed090),
        _ => None,
    }
}
/// Il bottone "Avvia spedizione" del gioco, o "Pronto" se si e' in squadra, coi bersagli scelti dal motore. Le domande,
/// l'attesa dei compagni e l'annullamento restano quelli del gioco.
unsafe fn parti(d: usize) {
    let modo = leggi(d + 0x19c8) as u32;
    let Some(premi) = bottone(modo, leggi(leggi(d + 0xfc0) + 0x1c0) >> 48 & 0xff != 0) else {
        return scrivi(&format!("[arena] il bottone del gioco e' occupato ({modo}): non si parte"));
    };
    if squadra(d) == Some(false) {
        // spedizione, boss e difficolta' sono del capo: da qui contano solo armi e livello, gia' salvati
        scrivi("[arena] pronto, decide il capo della squadra");
        return f::<unsafe extern "system" fn(usize)>(premi)(d);
    }
    let finto = squadra(d).is_none() && compagno::acceso();
    let bersagli = crate::motore::bersagli(&aperte(d), finto || !soli(d) && squadra(d).is_none());
    if bersagli.is_empty() {
        return scrivi("[arena] lista delle spedizioni vuota: non si parte");
    }
    // vettore dei bersagli: inizio, fine, fine dello spazio
    let v = leggi(d + 0xfc8) + 0x50;
    if v < 0x10000 {
        return scrivi("[arena] bersagli della spedizione non trovati");
    }
    *((v + 0x10) as *mut usize) = leggi(v + 8);
    for b in &bersagli {
        if leggi(v + 0x18) > leggi(v + 0x10) {
            *(leggi(v + 0x10) as *mut u32) = *b;
            *((v + 0x10) as *mut usize) += 4;
        } else {
            f::<unsafe extern "system" fn(usize, usize, *const u32)>(0x1ddb90)(v, leggi(v + 0x10), b);
        }
    }
    *CERCATI.lock().unwrap() = bersagli.clone();
    scrivi(&format!("[arena] avvio della spedizione, bersagli {bersagli:?}, da soli {}, in squadra {}", da_solo(), in_squadra()));
    NOSTRO.store(match compagno::parte() {
        _ if !finto => ARENA,
        compagno::Parte::Capo => SOLO_PRONTO,
        _ => COL_COMPAGNO,
    }, SeqCst);
    f::<unsafe extern "system" fn(usize)>(premi)(d);
    NOSTRO.store(DEL_GIOCO, SeqCst);
}
/// Da alzare quando cambiano gli eventi, gli interruttori o i boss dell'arena: versioni diverse non si devono incontrare. Cercando
/// ci pensa la password, in squadra `amici::versioni_diverse`.
pub const VERSIONE: u8 = 15;
/// La versione da dire ai compagni: chi ha un pacchetto di boss in piu' va d'accordo solo con chi ha lo stesso.
pub fn versione() -> String {
    versione_con(crate::boss::aggiunti_presenti())
}
fn versione_con(aggiunti: &str) -> String {
    let righe = aggiunti.lines().filter(|r| r.starts_with("nemico ")).flat_map(|r| r.trim_end().bytes());
    match righe.fold(0u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193).wrapping_add(1)) {
        0 => VERSIONE.to_string(),
        h => format!("{VERSIONE}+{h:08x}"),
    }
}
/// Password con cui l'arena cerca i compagni, ricavata da quella scritta dal giocatore: otto lettere, come le vuole il gioco.
/// Chi fa il Boss Rush non incontra chi fa l'arena. Maiuscole e spazi ai lati non contano: due amici che la scrivono un po' diversa si trovano lo stesso.
fn password_arena(p: &[u16], rush: bool) -> [u16; 9] {
    let p: Vec<u16> = String::from_utf16_lossy(p).trim().to_lowercase().encode_utf16().collect();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let boss = include_str!("../../strumenti/boss_arena.txt").lines().chain(crate::boss::aggiunti_presenti().lines()).filter(|r| !r.starts_with('#')).flat_map(|r| r.trim_end().bytes());
    for b in [VERSIONE, rush as u8].into_iter().chain(boss).chain(p.iter().flat_map(|c| c.to_le_bytes())) {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    h ^= h >> 32;
    std::array::from_fn(|k| if k < 8 { b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"[(h >> (5 * k)) as usize & 31] as u16 } else { 0 })
}
/// Impostazioni della ricerca nel gioco, a parole da otto byte: 1 testo da usare al posto della password scritta, 3 password
/// scritta, vuota se non c'e'. A 0x48 a quanti si chiede: 0 a tutti, 1 a due soltanto, e il terzo posto va a uno sconosciuto
/// senza password. A 0x49 quanti si e': 0 tre, 1 due, 2 da soli.
const IMPOSTAZIONI: usize = 0x70 / 8;
const PASSWORD_A_DUE: usize = 0x48;
const QUANTI: usize = 0x49;
/// Vettore dei bersagli: inizio, fine e fine dello spazio.
const BERSAGLI: usize = 0x58 / 8;
/// Col compagno di prova si fa qui quello che farebbe il gruppo completo, poi si parte da soli nella spedizione decisa: senza
/// password e con un giocatore solo il gioco non cerca nessuno.
unsafe fn da_soli_col_compagno(impostazioni: usize) -> Option<([usize; IMPOSTAZIONI], Box<([u32; 1], [u16; 1])>)> {
    let mut copia = *(impostazioni as *const [usize; IMPOSTAZIONI]);
    let righe: Vec<u32> = (copia[BERSAGLI]..copia[BERSAGLI + 1]).step_by(4).map(|x| *(x as *const u32)).collect();
    if righe.is_empty() {
        return None;
    }
    let comuni: Vec<u32> = righe.iter().map(|r| numero(*r)).collect();
    let i = decisa(&comuni).unwrap_or_else(|| a_caso(righe.len()));
    let sue = Box::new(([righe[i]], [0]));
    let da = sue.0.as_ptr() as usize;
    copia[BERSAGLI..BERSAGLI + 3].copy_from_slice(&[da, da + 4, da + 4]);
    copia[1] = sue.1.as_ptr() as usize;
    let byte = copia.as_mut_ptr() as *mut u8;
    *byte.add(PASSWORD_A_DUE) = 0;
    *byte.add(QUANTI) = 2;
    Some((copia, sue))
}
/// Il gioco sta per cercare i compagni. Partendo dall'arena si usa una password sua: si incontra solo chi parte anche lui
/// dall'arena, quindi con la stessa mod e le armi gia' scelte. Le impostazioni del giocatore non si toccano: si passa una copia.
/// Con che password si cerca davvero, e se il giocatore ne ha scritta una.
unsafe fn parola(impostazioni: &[usize; IMPOSTAZIONI]) -> ([u16; 9], bool) {
    let scritta = if impostazioni[1] != 0 { impostazioni[1] } else { impostazioni[3] } as *const u16;
    let sua: Vec<u16> = if scritta.is_null() { vec![] } else { (0..16).map(|k| *scritta.add(k)).take_while(|c| *c != 0).collect() };
    (password_arena(&sua, crate::motore::e_rush()), !sua.is_empty())
}
/// Cosa cercherebbero questo giocatore e il compagno di prova: stesse impostazioni, ognuno con la sua scelta. Non cerca nessuno.
pub fn si_cercano() -> Result<[Cerca; 2], String> {
    let d = SOTTO.load(SeqCst);
    let finte = cfg!(test) && d == 0;
    let i = blocco(leggi(d + 0xfc8), IMPOSTAZIONI);
    let i: [usize; IMPOSTAZIONI] = if finte { [0; IMPOSTAZIONI] } else { i.try_into().map_err(|_| "Impostazioni di matchmaking non trovate")? };
    let quanti = if finte { 2 } else { [3, 2, 1][quanti(d).min(2)] };
    if quanti == 1 {
        return Err("Hai messo un giocatore: così non si cerca nessuno. Metti due giocatori".into());
    }
    let aperte = if finte { (0..20).collect() } else { aperte(d) };
    let parola = unsafe { parola(&i) }.0;
    let mio = Cerca { parola, quanti, spedizioni: crate::motore::bersagli(&aperte, true) };
    let mut suo = mio.clone();
    suo.spedizioni.reverse();
    Ok([mio, suo])
}
unsafe extern "system" fn ricerca(a: usize, impostazioni: usize) -> u8 {
    let vera = f::<unsafe extern "system" fn(usize, usize) -> u8>(0xb67cc0);
    let byte = |o: usize| *((impostazioni + o) as *const u8);
    crate::incontro::ricerca_nostra(false);
    if compagno::in_corso() {
        // se qualcosa non torna non si parte: mai cercare qualcuno per sbaglio
        return da_soli_col_compagno(impostazioni).map_or(0, |(copia, _sue)| {
            scrivi("[prova] si parte da soli, niente ricerca online");
            vera(a, copia.as_ptr() as usize)
        });
    }
    if !crate::motore::verso_l_arena() || byte(QUANTI) == 2 {
        return vera(a, impostazioni);
    }
    let mut copia = *(impostazioni as *const [usize; IMPOSTAZIONI]);
    let (parola, scritta) = parola(&copia);
    copia[1] = parola.as_ptr() as usize;
    // la chiede a tutti: nessuno sconosciuto senza mod al terzo posto
    *(copia.as_mut_ptr() as *mut u8).add(PASSWORD_A_DUE) = 0;
    scrivi(&format!("[arena] si cercano solo compagni dell'arena, in {}, password di gruppo {}", if byte(QUANTI) == 1 { "due" } else { "tre" }, if scritta { "presente" } else { "assente" }));
    crate::incontro::ricerca_nostra(!in_squadra());
    vera(a, copia.as_ptr() as usize)
}
/// Il numero con cui la ricerca chiama una spedizione (0xe7e150, 0xe7e1a0, 0xb46ef0): da 10 in su sono i Sovrani Oscuri.
fn numero(riga: u32) -> u32 {
    if riga < 10 { riga } else { riga - 10 + 100 }
}
/// Le spedizioni che hanno in comune tutti quelli del gruppo: nei parametri della ricerca, a +0x148.
fn in_comune() -> Vec<u32> {
    let e = leggi(leggi(leggi(rva(0x3c046a8)) + 0x68) + 8) + 0x148;
    let (a, z) = (leggi(e + 8), leggi(e + 0x10));
    if a == 0 || z <= a || z - a > 100 * 4 { vec![] } else { (a..z).step_by(4).map(|x| leggi(x) as u32).collect() }
}
/// Per il Colosseo va bene qualsiasi spedizione: la prima, sempre la stessa.
fn posto(comuni: &[u32], voluta: Option<u32>) -> Option<usize> {
    match voluta {
        Some(r) => comuni.iter().position(|n| *n == numero(r)),
        None => (0..comuni.len()).min_by_key(|i| comuni[*i]),
    }
}
/// Il posto, fra quelle in comune, della spedizione che vuole chi ospita.
fn decisa(comuni: &[u32]) -> Option<usize> {
    let voluta = crate::motore::voluta();
    let i = posto(comuni, voluta);
    scrivi(&format!("[arena] chi ospita sceglie: spedizione {voluta:?}, in comune {comuni:?}, posto {i:?}"));
    i
}
/// Il gruppo e' completo e chi ospita tira a sorte una spedizione fra quelle in comune. Nell'arena non e' a sorte: e' quella
/// del suo boss. Se un compagno non l'ha sbloccata resta il sorteggio, e si affronta il Signore che esce.
unsafe extern "system" fn sorteggio(caso: usize, da: i32, a: i32) -> i32 {
    let voluta = catch_unwind(|| {
        if !crate::motore::verso_l_arena() {
            return None;
        }
        decisa(&in_comune()).map(|i| i as i32).filter(|i| (da..=a).contains(i))
    });
    voluta.ok().flatten().unwrap_or_else(|| f::<unsafe extern "system" fn(usize, i32, i32) -> i32>(0xf563c0)(caso, da, a))
}
/// Di chi e' l'avvio in corso: del bottone del gioco o del nostro, da soli o col compagno di prova. Con `SOLO_PRONTO` il capo
/// della squadra di prova e' lui: qui e' come aver premuto il "Pronto" del gioco.
static NOSTRO: AtomicU8 = AtomicU8::new(DEL_GIOCO);
/// Le spedizioni passate al gioco dal nostro bottone.
static CERCATI: Mutex<Vec<u32>> = Mutex::new(vec![]);
const DEL_GIOCO: u8 = 0;
const ARENA: u8 = 1;
const COL_COMPAGNO: u8 = 2;
const SOLO_PRONTO: u8 = 3;
/// Dentro "Avvia spedizione" o "Pronto", nostro o del gioco, appena prima della domanda di conferma.
unsafe extern "system" fn avvio(a: usize, b: usize) -> usize {
    let chi = NOSTRO.load(SeqCst);
    compagno::avvio(chi >= COL_COMPAGNO);
    crate::motore::parte(matches!(chi, ARENA | COL_COMPAGNO), chi < COL_COMPAGNO && soli(APERTA.load(SeqCst)), CERCATI.lock().unwrap().clone());
    f::<unsafe extern "system" fn(usize, usize) -> usize>(0x7e8da0)(a, b)
}
/// La schermata delle spedizioni disegnata per ultima: vale solo mentre e' lei a chiamare.
static APERTA: AtomicUsize = AtomicUsize::new(0);
/// Impostazioni matchmaking su "un giocatore": il bottone del gioco dice "in solitaria".
fn soli(d: usize) -> bool {
    d != 0 && squadra(d).is_none() && quanti(d) == 2
}
fn quanti(d: usize) -> usize {
    leggi(leggi(d + 0xfc8) + QUANTI - 1) >> 8 & 0xff
}
/// Impostazioni matchmaking su "due giocatori": si trova solo chi cerca anche lui in due.
pub fn in_due() -> bool {
    quanti(SOTTO.load(SeqCst)) == 1
}
pub fn da_solo() -> bool {
    soli(SOTTO.load(SeqCst)) && !compagno::acceso()
}
/// In una squadra gia' formata, da capo o da compagno.
pub fn in_squadra() -> bool {
    squadra(SOTTO.load(SeqCst)).is_some()
}
/// Boss e difficolta' li sceglie il capo della squadra, e non e' chi guarda.
pub fn decide_il_capo() -> bool {
    squadra(SOTTO.load(SeqCst)) == Some(false)
}
/// Ogni fotogramma della schermata: se l'arena non c'e' piu', comunque sia stata chiusa, la lista torna.
unsafe extern "system" fn aggiorna(d: usize, dt: f32, x: usize) -> usize {
    APERTA.store(d, SeqCst);
    *MOSSA.lock().unwrap() = Some(Instant::now());
    if NASCOSTA.load(SeqCst) == d && !crate::finestra::viva() {
        rivela();
    }
    let _ = catch_unwind(AssertUnwindSafe(|| clic(d)));
    if PARTE.load(SeqCst) == d && !crate::finestra::viva() {
        PARTE.store(0, SeqCst);
        let _ = catch_unwind(AssertUnwindSafe(|| parti(d)));
    }
    f::<unsafe extern "system" fn(usize, f32, usize) -> usize>(0x9e81d0)(d, dt, x)
}
/// OK, o clic, sulla lista.
unsafe extern "system" fn ok(d: usize) {
    let aperta = catch_unwind(AssertUnwindSafe(|| {
        if !scelta(d) {
            return false;
        }
        if !crate::ripetuto() {
            crate::ui::prepara_fogli();
            if crate::arena::apri(d) {
                nascondi_questa(d);
            }
        }
        true
    }));
    if !aperta.unwrap_or(false) {
        f::<unsafe extern "system" fn(usize)>(0x9ec550)(d);
    }
}
pub fn installa() -> Result<(), String> {
    let posto = rva(0x2c48a70 + 8);
    if leggi(posto) != rva(0x8db570) {
        return Err("lista delle spedizioni diversa dal previsto".into());
    }
    let giro = rva(LISTA + 0x78);
    if leggi(giro) != rva(0x9e81d0) {
        return Err("schermata delle spedizioni diversa dal previsto".into());
    }
    controlla(0x9e77c0, &[0x4c, 0x8b, 0xc2, 0x48])?;
    controlla(0x9eebe0, &[0x48, 0x89, 0x5c, 0x24, 0x08, 0x55, 0x56, 0x57])?;
    controlla(0x9ed090, &[0x48, 0x89, 0x5c, 0x24, 0x08, 0x55, 0x56, 0x57])?;
    controlla(0x78dea0, &[0x40, 0x53, 0x48, 0x83])?;
    // chi legge le impostazioni della ricerca: password e segno
    controlla(0xb67f18, &[0x49, 0x8b, 0x55, 0x08, 0x48, 0x85, 0xd2, 0x75])?;
    controlla(0xb67f5e, &[0x41, 0x80, 0x7d, 0x48, 0x01])?;
    // l'elenco in comune: `lea rax, [rcx+0x148]`
    controlla(0xb44cc0, &[0x48, 0x8d, 0x81, 0x48, 0x01, 0x00, 0x00, 0xc3])?;
    // i punti del riquadro: prima chi li da', poi chi dice di quale riga sono
    for sito in [0x8db350, 0x8db3f2, 0x8db416, 0x8db449] {
        devia_chiamata(sito, 0xb66db0, punti as *const () as usize)?;
    }
    devia_chiamata(0x9ff796, 0x7ec680, punti_di_chi_gioca as *const () as usize)?;
    for sito in [0x8db464, 0x9ff89a] {
        devia_chiamata(sito, 0x1fea80, primati as *const () as usize)?;
    }
    devia_chiamata(0x9ffc2c, 0x8daf40, valore as *const () as usize)?;
    // prima chi disegna e risponde, per ultima la voce: se manca un pezzo il bottone non compare
    scrivi_memoria(posto, &(disegna as *const () as usize).to_le_bytes())?;
    scrivi_memoria(giro, &(aggiorna as *const () as usize).to_le_bytes())?;
    for sito in [0x9ef319, 0x9ea3af, 0x9ea940, 0x9e892e] {
        devia_chiamata(sito, 0x9ff3c0, dettagli as *const () as usize)?;
    }
    for sito in [0xb67199, 0xb671e0] {
        devia_chiamata(sito, 0xb67cc0, ricerca as *const () as usize)?;
    }
    devia_chiamata(0xb577f6, 0xf563c0, sorteggio as *const () as usize)?;
    for sito in [0x9eecd8, 0x9ed187] {
        devia_chiamata(sito, 0x7e8da0, avvio as *const () as usize)?;
    }
    devia_salto(0x9ead24, 0x9ec550, ok as *const () as usize)?;
    for sito in [0x9e9b01, 0x9e9d42] {
        devia_chiamata(sito, 0x8dd320, in_ordine as *const () as usize)?;
    }
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn versione_col_pacchetto() {
        assert_eq!((versione(), versione_con("# solo note\n")), (VERSIONE.to_string(), VERSIONE.to_string()));
        let v = versione_con("# a\r\nnemico 1 c0001 2 3\r\n");
        assert_eq!(v, versione_con("nemico 1 c0001 2 3\n"));
        assert!(v.starts_with(&format!("{VERSIONE}+")) && v != versione_con("nemico 1 c0001 2 4"));
    }
    /// Uguale per tutti a parita' di password, mai uguale a quella vera.
    #[test]
    fn password_solo_arena() {
        let p = |t: &str| password_arena(&t.encode_utf16().collect::<Vec<_>>(), false);
        assert_eq!(p("kite"), p("kite"));
        assert_eq!((p("kite"), p("")), (p(" Kite "), p(" ")));
        let tutte: Vec<_> = ["", "a", "b", "kite", "k ite", "etik", "12345678", "12345679"].map(|t| String::from_utf16(&p(t)[..8]).unwrap()).into();
        assert_eq!(tutte.iter().collect::<std::collections::HashSet<_>>().len(), 8, "{tutte:?}");
        assert!(tutte.iter().all(|t| t.len() == 8 && t.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())));
        assert_eq!(p("")[8], 0);
    }
    /// La password si legge dove la legge il gioco, e chi la scrive in un altro modo trova lo stesso la stanza.
    #[test]
    fn stessa_parola() {
        let v = |t: &str| t.encode_utf16().chain([0; 20]).collect::<Vec<u16>>();
        let (a, b, c, no) = (v("Kite"), v("kite "), v("altra"), v(""));
        let p = |k: usize, t: &Vec<u16>| {
            let mut i = [0usize; IMPOSTAZIONI];
            i[k] = t.as_ptr() as usize;
            unsafe { parola(&i) }
        };
        assert_eq!((p(3, &a), p(1, &a)), (p(3, &b), p(3, &a)));
        assert!(p(3, &a).1 && p(3, &a).0 != p(3, &c).0 && !p(3, &no).1);
        assert_eq!(p(3, &no), unsafe { parola(&[0; IMPOSTAZIONI]) });
        let [io, lui] = si_cercano().unwrap();
        assert_eq!((io.parola, io.quanti, io.in_comune(&lui).len()), (lui.parola, 2, io.spedizioni.len()));
    }
    #[test]
    fn numeri_della_ricerca() {
        assert_eq!([0, 7, 9, 10, 17, 19].map(numero), [0, 7, 9, 100, 107, 109]);
        // l'elenco in comune arriva mescolato
        let comuni = [103, 7, 100, 0, 4];
        assert_eq!([Some(10), Some(0), Some(4), Some(9), None].map(|v| posto(&comuni, v)), [Some(2), Some(3), Some(4), None, Some(3)]);
        assert_eq!((posto(&[], None), posto(&[], Some(1))), (None, None));
    }
    /// Col compagno di prova si parte sempre da soli, senza password e con un bersaglio solo: quello di chi ospita.
    #[test]
    fn compagno_mai_online() {
        use crate::arena_dati::{prove::catalogo, Scelta};
        let c = catalogo(true);
        let mut s = Scelta::vuota(&c);
        s.boss = Some(907500000);
        crate::motore::prepara(&s, &c).unwrap();
        let righe = [4u32, 0, 12];
        let parola: Vec<u16> = "kite\0".encode_utf16().collect();
        let mut imp = [0usize; IMPOSTAZIONI];
        let da = righe.as_ptr() as usize;
        (imp[3], imp[BERSAGLI], imp[BERSAGLI + 1], imp[BERSAGLI + 2]) = (parola.as_ptr() as usize, da, da + 12, da + 12);
        unsafe { (imp.as_mut_ptr() as *mut u8).add(QUANTI).write(1) };
        let prima = imp;
        let va = |imp: &[usize; IMPOSTAZIONI]| unsafe {
            let (copia, _sue) = da_soli_col_compagno(imp.as_ptr() as usize).unwrap();
            let b = |o: usize| *(copia.as_ptr() as *const u8).add(o);
            assert_eq!((b(QUANTI), b(PASSWORD_A_DUE), *(copia[1] as *const u16)), (2, 0, 0));
            assert_eq!((copia[BERSAGLI + 1] - copia[BERSAGLI], copia[BERSAGLI + 2]), (4, copia[BERSAGLI + 1]));
            *(copia[BERSAGLI] as *const u32)
        };
        // comando io: Gladius, riga 0. Comanda lui: ha scelto il Colosseo, quindi la prima spedizione
        for p in [compagno::Parte::Segue, compagno::Parte::Ospita] {
            compagno::metti(p, &s, &c);
            compagno::avvio(true);
            assert_eq!(va(&imp), 0);
        }
        // un Signore della Notte scelto da lui, col Colosseo scelto qui
        s.boss = Some(902500300);
        crate::motore::prepara(&s, &c).unwrap();
        compagno::metti(compagno::Parte::Capo, &s, &c);
        compagno::avvio(true);
        let sua = compagno::sua().unwrap().1.riga.unwrap();
        assert!(!righe.contains(&sua) || va(&imp) == sua);
        let tutte: Vec<u32> = (0..20).rev().collect();
        let da = tutte.as_ptr() as usize;
        (imp[BERSAGLI], imp[BERSAGLI + 1], imp[BERSAGLI + 2]) = (da, da + 80, da + 80);
        assert_eq!(va(&imp), sua);
        // le impostazioni del giocatore non si toccano, e senza bersagli non si parte
        assert_eq!((imp[3], unsafe { *(imp.as_ptr() as *const u8).add(QUANTI) }), (prima[3], 1));
        imp[BERSAGLI + 1] = da;
        assert!(unsafe { da_soli_col_compagno(imp.as_ptr() as usize) }.is_none());
        compagno::finisci();
    }
    /// Una schermata finta: da soli, in squadra da capo e da compagno.
    #[test]
    fn bottone_giusto() {
        assert_eq!([0, 1, 2, 3, 9].map(|m| bottone(m, false)), [Some(0x9eebe0), None, Some(0x9ed090), None, None]);
        assert_eq!([0, 2].map(|m| bottone(m, true)), [None, None]);
        let (mut d, mut g, mut s) = (vec![0u8; 0x1000], vec![0u8; 0x200], vec![0u8; 0x80]);
        d[0xfc0..0xfc8].copy_from_slice(&(g.as_ptr() as usize).to_le_bytes());
        d[0xfc8..0xfd0].copy_from_slice(&(s.as_ptr() as usize).to_le_bytes());
        let p = d.as_ptr() as usize;
        assert_eq!((squadra(p), soli(p), squadra(0), soli(0)), (None, false, None, false));
        s[QUANTI] = 2;
        g[0xba] = 1;
        assert_eq!((squadra(p), soli(p)), (None, true));
        g[0xa8] = 1;
        assert_eq!((squadra(p), soli(p)), (Some(true), false));
        g[0xba] = 0;
        assert_eq!((squadra(p), soli(p)), (Some(false), false));
    }
    #[test]
    fn voce_nuova() {
        let mut u = [7u8; VOCE];
        u[0x10..0x14].copy_from_slice(&18u32.to_le_bytes());
        let v = voce_da(u, 0x1234_5678_9abc);
        assert_eq!(v[..0x10], u[..0x10]);
        assert_eq!(v[0x10..0x14], 100u32.to_le_bytes());
        assert_eq!(v[0x14..0x18], u[0x14..0x18]);
        assert_eq!(v[0x18..0x20], 0x1234_5678_9abcu64.to_le_bytes());
        assert_eq!(v[0x20..], [0; 8]);
    }
}
