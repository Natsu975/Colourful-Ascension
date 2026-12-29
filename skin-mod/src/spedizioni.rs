//! Bottoni "Arena" e "Boss Rush" nella lista delle spedizioni, sotto "Profondo della notte" e con lo stesso sfondo animato.
//! La lista del gioco (MatchingBossSelectDialog) e' fatta di voci da 0x28 byte: il numero della voce a +0x10 (100 e'
//! Profondo della notte, e solo lui da' lo sfondo animato), la sua riga di NightBossMenuParam a +0x18, poi otto
//! segni da un byte. La nostra e' una voce 100 con una copia privata della riga: da quella la si riconosce.
use crate::{gioco::*, scena::Pezzo, scrivi};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, Mutex, OnceLock},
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
/// Le nostre voci, nell'ordine in cui stanno in fondo alla lista.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Nostra {
    Arena,
    Rush,
}
const NOSTRE: [Nostra; 2] = [Nostra::Arena, Nostra::Rush];
impl Nostra {
    fn nome(self) -> &'static str {
        match self {
            Nostra::Arena => "Arena",
            Nostra::Rush => "Boss Rush",
        }
    }
    fn presente(self) -> bool {
        match self {
            Nostra::Arena => crate::arena::presente(),
            Nostra::Rush => crate::motore::rush_pronto(),
        }
    }
}
const RIGA: usize = 0x44;

/// Una copia a testa della riga di Profondo della notte: il suo indirizzo e' il segno della nostra voce.
static COPIE: OnceLock<Box<[[u64; RIGA.div_ceil(8)]; 2]>> = OnceLock::new();
fn segno(n: Nostra) -> usize {
    COPIE.get().map_or(0, |r| r[n as usize].as_ptr() as usize)
}
fn quale(voce: usize) -> Option<Nostra> {
    let riga = if voce != 0 { leggi(voce + 0x18) } else { 0 };
    NOSTRE.into_iter().find(|n| riga != 0 && segno(*n) == riga)
}
fn e_nostra(voce: usize) -> bool {
    quale(voce).is_some()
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
    let r = f::<unsafe extern "system" fn(usize) -> usize>(0x8dd320)(elenco);
    let _ = catch_unwind(AssertUnwindSafe(|| aggiungi(elenco)));
    r
}
unsafe fn aggiungi(elenco: usize) {
    let (a, z) = (leggi(elenco + 0x10), leggi(elenco + 0x18));
    let nostre: Vec<Nostra> = NOSTRE.into_iter().filter(|n| n.presente()).collect();
    if nostre.is_empty() || a == 0 || z <= a || (z - a) % VOCE != 0 {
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
    COPIE.get_or_init(|| Box::new([std::array::from_fn(|i| copia[i] as u64); 2]));
    #[repr(align(16))]
    struct Voce(#[allow(dead_code)] [u8; VOCE]);
    for n in &nostre {
        let v = Voce(voce_da(ultima, segno(*n)));
        f::<unsafe extern "system" fn(usize, *const Voce) -> usize>(0x9e77c0)(elenco, &v);
    }
    static UNA: std::sync::Once = std::sync::Once::new();
    UNA.call_once(|| scrivi(&format!("[arena] {nostre:?} in fondo alla lista delle spedizioni, voci {}", (z - a) / VOCE + nostre.len())));
}
/// Il gioco disegna una riga della lista. `oggetto` viene consumato: il testo si cerca prima.
unsafe extern "system" fn disegna(voce: usize, oggetto: usize) -> usize {
    let nostra = quale(voce);
    let testo = if nostra.is_some() {
        // sempre accesa, mai segnata come bersaglio scelto; il riquadro sulla riga (+0x24, +0x25) resta al gioco
        for k in [0x21, 0x22, 0x23, 0x26, 0x27] {
            *((voce + k) as *mut u8) = 0;
        }
        Pezzo::trova(oggetto, "Name/Text_0")
    } else {
        None
    };
    let r = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x8db570)(voce, oggetto);
    if let (Some(t), Some(n)) = (testo, nostra) {
        t.scrivi(n.nome());
    }
    r
}
/// Riquadro a destra coi dettagli della riga su cui si e'.
unsafe extern "system" fn dettagli(riquadro: usize, voce: usize) -> usize {
    let nostra = quale(voce);
    let r = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x9ff3c0)(riquadro, voce);
    if let Some(n) = nostra {
        if let Some(t) = Pezzo::trova(riquadro + 0x78, "ItemList/BossName/Value_1") {
            t.scrivi(n.nome());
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
/// Dove sta una nostra riga quando e' scelta: sono le ultime, quindi sempre in fondo alla lista. L'ultima e' proprio in
/// fondo; quella prima puo' starci, se si e' scesi fin li', oppure essere una riga piu' su.
const RIGA_IN_FONDO: [f32; 4] = [85.0, 842.0, 470.0, 70.0];
fn sulla_riga(x: f32, y: f32, ultima: bool) -> bool {
    let [rx, ry, w, h] = RIGA_IN_FONDO;
    let da = if ultima { ry } else { ry - h };
    x >= rx && x < rx + w && y >= da && y < ry + h
}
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
    let qui = scelta(d);
    let sopra = qui.is_some_and(|n| sulla_riga(m.x, m.y, NOSTRE.into_iter().filter(|n| n.presente()).last() == Some(n)));
    if m.sinistro && !std::mem::replace(&mut c.0, m.sinistro) && sopra {
        c.1 = Some(Instant::now());
    }
    c.0 = m.sinistro;
    // il gioco risponde premendo o lasciando: gli si da' il tempo di farlo
    if !m.sinistro && c.1.is_some_and(|t| t.elapsed().as_millis() > 180) {
        c.1 = None;
        drop(c);
        if sopra {
            scrivi("[arena] clic sulla riga non raccolto dal gioco");
            ok(d);
        }
    }
}
/// La nostra riga su cui si e', se si e' sulla lista.
unsafe fn scelta(d: usize) -> Option<Nostra> {
    // 1: si e' sul bottone "Avvia spedizione"
    if *((d + 0xde8) as *const u8) == 1 {
        return None;
    }
    let i = f::<unsafe extern "system" fn(usize) -> i32>(0x781a50)(d + GRIGLIA);
    let (a, z) = (leggi(d + ELENCO + 0x10), leggi(d + ELENCO + 0x18));
    let voce = a + i.max(0) as usize * VOCE;
    if i >= 0 && voce < z { quale(voce) } else { None }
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
/// Il bottone "Avvia spedizione" del gioco (0x9eebe0), coi bersagli scelti dal motore. Le domande, l'attesa dei compagni e
/// l'annullamento restano quelli del gioco.
unsafe fn parti(d: usize) {
    let bersagli = crate::motore::bersagli(&aperte(d));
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
    scrivi(&format!("[arena] avvio della spedizione, bersagli {bersagli:?}, da soli {}", da_solo()));
    NOSTRO.store(true, SeqCst);
    f::<unsafe extern "system" fn(usize)>(0x9eebe0)(d);
    NOSTRO.store(false, SeqCst);
}
/// Da alzare quando cambiano gli eventi o gli interruttori dell'arena: versioni diverse non si devono incontrare.
const VERSIONE: u8 = 3;
/// Password con cui l'arena cerca i compagni, ricavata da quella scritta dal giocatore: otto lettere, come le vuole il gioco.
fn password_arena(p: &[u16], rush: bool) -> [u16; 9] {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let boss = include_str!("../../strumenti/boss_arena.txt").lines().filter(|r| !r.starts_with('#')).flat_map(|r| r.trim_end().bytes());
    for b in [VERSIONE, rush as u8].into_iter().chain(boss).chain(p.iter().flat_map(|c| c.to_le_bytes())) {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    h ^= h >> 32;
    std::array::from_fn(|k| if k < 8 { b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"[(h >> (5 * k)) as usize & 31] as u16 } else { 0 })
}
/// Impostazioni della ricerca nel gioco, a parole da otto byte: 1 testo da usare al posto della password scritta, 3 password
/// scritta. A 0x48 il segno "usa la password", a 0x49 quanti si e' (2 = da soli).
const IMPOSTAZIONI: usize = 0x70 / 8;
const USA_PASSWORD: usize = 0x48;
const QUANTI: usize = 0x49;
/// Il gioco sta per cercare i compagni. Partendo dall'arena si usa una password sua: si incontra solo chi parte anche lui
/// dall'arena, quindi con la stessa mod e le armi gia' scelte; Boss Rush e arena hanno password diverse. Le impostazioni del giocatore non si toccano: si passa una copia.
unsafe extern "system" fn ricerca(a: usize, impostazioni: usize) -> u8 {
    let vera = f::<unsafe extern "system" fn(usize, usize) -> u8>(0xb67cc0);
    let byte = |o: usize| *((impostazioni + o) as *const u8);
    if !crate::motore::dall_arena() || byte(QUANTI) == 2 {
        return vera(a, impostazioni);
    }
    let mut copia = *(impostazioni as *const [usize; IMPOSTAZIONI]);
    let scritta = if copia[1] != 0 { copia[1] } else { copia[3] } as *const u16;
    let sua: Vec<u16> = if byte(USA_PASSWORD) == 1 && !scritta.is_null() { (0..16).map(|k| *scritta.add(k)).take_while(|c| *c != 0).collect() } else { vec![] };
    let parola = password_arena(&sua, crate::motore::e_rush());
    copia[1] = parola.as_ptr() as usize;
    *(copia.as_mut_ptr() as *mut u8).add(USA_PASSWORD) = 1;
    scrivi(&format!("[arena] si cercano solo compagni dell'arena, password di gruppo {}", if sua.is_empty() { "assente" } else { "presente" }));
    vera(a, copia.as_ptr() as usize)
}
/// L'avvio in corso e' quello del bottone dell'arena.
static NOSTRO: AtomicBool = AtomicBool::new(false);
/// Dentro "Avvia spedizione", nostro o del gioco, appena prima della domanda di conferma.
unsafe extern "system" fn avvio(a: usize, b: usize) -> usize {
    crate::motore::parte(NOSTRO.load(SeqCst));
    f::<unsafe extern "system" fn(usize, usize) -> usize>(0x7e8da0)(a, b)
}
/// Impostazioni matchmaking su "un giocatore": il bottone del gioco dice "in solitaria".
pub fn da_solo() -> bool {
    let d = SOTTO.load(SeqCst);
    d != 0 && leggi(leggi(d + 0xfc8) + USA_PASSWORD) >> 8 & 0xff == 2
}
/// Ogni fotogramma della schermata: se l'arena non c'e' piu', comunque sia stata chiusa, la lista torna.
unsafe extern "system" fn aggiorna(d: usize, dt: f32, x: usize) -> usize {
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
        let Some(n) = scelta(d) else { return false };
        if crate::ripetuto() {
            return true;
        }
        match n {
            Nostra::Arena => {
                crate::ui::prepara_fogli();
                if crate::arena::apri(d) {
                    nascondi_questa(d);
                }
            }
            // niente finestra: si parte subito, con le domande del gioco
            Nostra::Rush => match crate::motore::prepara_rush() {
                Ok(()) => {
                    SOTTO.store(d, SeqCst);
                    parti_dopo();
                }
                Err(e) => scrivi(&format!("[arena] Boss Rush non avviato: {e}")),
            },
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
    controlla(0x78dea0, &[0x40, 0x53, 0x48, 0x83])?;
    // chi legge le impostazioni della ricerca: password e segno
    controlla(0xb67f18, &[0x49, 0x8b, 0x55, 0x08, 0x48, 0x85, 0xd2, 0x75])?;
    controlla(0xb67f5e, &[0x41, 0x80, 0x7d, 0x48, 0x01])?;
    // prima chi disegna e risponde, per ultima la voce: se manca un pezzo il bottone non compare
    scrivi_memoria(posto, &(disegna as *const () as usize).to_le_bytes())?;
    scrivi_memoria(giro, &(aggiorna as *const () as usize).to_le_bytes())?;
    for sito in [0x9ef319, 0x9ea3af, 0x9ea940, 0x9e892e] {
        devia_chiamata(sito, 0x9ff3c0, dettagli as *const () as usize)?;
    }
    for sito in [0xb67199, 0xb671e0] {
        devia_chiamata(sito, 0xb67cc0, ricerca as *const () as usize)?;
    }
    devia_chiamata(0x9eecd8, 0x7e8da0, avvio as *const () as usize)?;
    devia_salto(0x9ead24, 0x9ec550, ok as *const () as usize)?;
    for sito in [0x9e9b01, 0x9e9d42] {
        devia_chiamata(sito, 0x8dd320, in_ordine as *const () as usize)?;
    }
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Uguale per tutti a parita' di password, mai uguale a quella vera.
    #[test]
    fn password_solo_arena() {
        let p = |t: &str| password_arena(&t.encode_utf16().collect::<Vec<_>>(), false);
        assert_eq!(p("kite"), p("kite"));
        let tutte: Vec<_> = ["", "a", "b", "kite", "Kite", "etik", "12345678", "12345679"].map(|t| String::from_utf16(&p(t)[..8]).unwrap()).into();
        assert_eq!(tutte.iter().collect::<std::collections::HashSet<_>>().len(), 8, "{tutte:?}");
        assert!(tutte.iter().all(|t| t.len() == 8 && t.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())));
        assert_eq!(p("")[8], 0);
        // chi fa l'arena non incontra chi fa il Boss Rush
        assert_ne!(p("kite"), password_arena(&"kite".encode_utf16().collect::<Vec<_>>(), true));
    }
    #[test]
    fn clic_sulle_righe() {
        // l'ultima solo in fondo; quella prima anche una riga piu' su; mai fuori dalla lista
        assert!(sulla_riga(100.0, 850.0, true) && !sulla_riga(100.0, 800.0, true));
        assert!(sulla_riga(100.0, 850.0, false) && sulla_riga(100.0, 800.0, false) && !sulla_riga(100.0, 760.0, false));
        assert!(!sulla_riga(600.0, 850.0, true) && !sulla_riga(100.0, 915.0, false));
        assert!(NOSTRE.iter().enumerate().all(|(k, n)| *n as usize == k));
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
