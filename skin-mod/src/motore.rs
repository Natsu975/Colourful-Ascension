//! Motore dell'arena: il menu accende degli interruttori del gioco e gli eventi (strumenti/crea_salto_arena.py) portano
//! il gruppo dal boss col salto del giorno 3. Qui si tengono accesi gli interruttori, si prepara il boss scelto da chi
//! ospita, si chiede la consegna delle armi e si scrive `stato.json`.
use crate::{
    arena_dati::{self, Catalogo, Scelta},
    boss::{self, Dove},
    buio, cartella_dll, consegna,
    gioco::*,
    grado, scrivi, spedizioni,
};
use std::{
    sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex},
    time::Duration,
};

const GESTORE: usize = 0x3c115a8;
/// Acceso su questo PC quando la spedizione e' partita dal bottone dell'arena. Gli interruttori scritti da qui stanno in
/// due byte tutti loro (7560-7567 e 7576-7583): cosi' non si tocca mai quello che scrive il gioco.
const MENU: u32 = 7560;
const MENU_COLOSSEO: u32 = 7561;
const MENU_GRADO: std::ops::Range<u32> = 7562..7565;
/// Boss e difficolta' li sceglie un compagno: gli eventi aspettano lui.
const MENU_SEGUE: u32 = 7565;
const MENU_BOSS: std::ops::Range<u32> = 7576..7584;
/// Li accende chi ospita, per tutto il gruppo.
const ARENA: u32 = 7525;
const COLOSSEO: u32 = 7526;
const BOSS: std::ops::Range<u32> = 7568..7576;
const GRADO: std::ops::Range<u32> = 7584..7587;
/// Solo su questo PC: si e' nella stanza prima del boss.
const ARRIVATI: u32 = 7527;
/// Boss Rush: caduti il primo e il secondo boss, per tutto il gruppo (strumenti/crea_boss_rush.py).
const CADUTI: [u32; 2] = [7587, 7588];
const SPEDIZIONE: u32 = 7500;
const SALTO: u32 = 7523;
const DAL_BOSS: u32 = 7510;

/// Byte e bit di un interruttore, come in 0x60d330: blocchi da mille in un albero ordinato. `None` se non si legge.
fn posto(gestore: usize, n: u32) -> Option<(usize, u8)> {
    let v = blocco(gestore + 0x18, 5);
    if v.len() != 5 {
        return None;
    }
    let (quanti, passo, zona, testa) = (v[0] >> 32, v[1] & 0xffff_ffff, v[2], v[4]);
    if quanti != 1000 || passo != 125 {
        return None;
    }
    let (g, r) = (n as usize / quanti, n as usize % quanti);
    let fine = |x: usize| leggi(x + 0x18) >> 8 & 0xff != 0;
    let chiave = |x: usize| leggi(x + 0x20) & 0xffff_ffff;
    let (mut nodo, mut buono) = (leggi(testa + 8), testa);
    for _ in 0..64 {
        if nodo == 0 || fine(nodo) {
            break;
        }
        nodo = if chiave(nodo) >= g {
            buono = nodo;
            leggi(nodo)
        } else {
            leggi(nodo + 0x10)
        };
    }
    if testa == 0 || buono == testa || fine(buono) || chiave(buono) != g {
        return None;
    }
    let inizio = match leggi(buono + 0x28) & 0xffff_ffff {
        1 => zona + (leggi(buono + 0x30) & 0xffff_ffff) * passo,
        2 => leggi(buono + 0x30),
        _ => 0,
    };
    (inizio > 0x10000).then_some((inizio + r / 8, 7 - (r % 8) as u8))
}
fn acceso(gestore: usize, n: u32) -> Option<bool> {
    let (a, b) = posto(gestore, n)?;
    Some(blocco(a & !7, 1).first()?.to_le_bytes()[a & 7] >> b & 1 == 1)
}
fn metti(gestore: usize, n: u32, si: bool) -> bool {
    use windows::Win32::System::{Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess};
    let Some((a, b)) = posto(gestore, n) else { return false };
    let Some(v) = blocco(a & !7, 1).first().map(|v| v.to_le_bytes()[a & 7]) else { return false };
    let v = if si { v | 1 << b } else { v & !(1 << b) };
    unsafe { WriteProcessMemory(GetCurrentProcess(), a as _, &v as *const u8 as _, 1, None) }.is_ok()
}

/// Quello che vale per tutto il gruppo.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Sfida {
    /// Numero corto del boss.
    boss: u8,
    /// Profondita', 0 = normale.
    grado: u8,
    colosseo: bool,
}
/// La sfida scelta qui.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Mia {
    sfida: Sfida,
    /// Vale solo se nessun compagno ne sceglie una.
    segue: bool,
    /// Riga del Signore della Notte, se si va nella sua arena.
    riga: Option<u32>,
}
fn bit(v: u8, dove: std::ops::Range<u32>) -> impl Iterator<Item = (u32, bool)> {
    let da = dove.start;
    dove.map(move |n| (n, v >> (n - da) & 1 == 1))
}
/// Come stanno gli interruttori di chi ha premuto Avvia, tranne `MENU` che si accende per ultimo.
fn da_accendere(m: Option<Mia>) -> Vec<(u32, bool)> {
    let (s, segue) = m.map_or((Sfida { boss: 0, grado: 0, colosseo: false }, false), |m| (m.sfida, m.segue));
    bit(s.boss, MENU_BOSS).chain(bit(s.grado, MENU_GRADO)).chain([(MENU_COLOSSEO, s.colosseo), (MENU_SEGUE, segue)]).collect()
}
/// La sfida di chi ospita, letta dagli interruttori del gruppo.
fn del_gruppo(c: impl Fn(u32) -> bool) -> Sfida {
    let numero = |dove: std::ops::Range<u32>| dove.clone().filter(|n| c(*n)).map(|n| 1u8 << (n - dove.start)).sum();
    Sfida { boss: numero(BOSS), grado: numero(GRADO), colosseo: c(COLOSSEO) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Visto {
    /// Premuto Avvia nell'arena.
    partita: bool,
    arena: bool,
    spedizione: bool,
    salto: bool,
    boss: bool,
}
/// Fase e messaggio per la finestra.
fn racconta(v: Visto) -> (&'static str, &'static str) {
    match v {
        Visto { spedizione: true, arena: true, boss: true, .. } => ("dal_boss", ""),
        Visto { spedizione: true, arena: true, .. } => ("in_viaggio", ""),
        _ => ("pronta", ""),
    }
}
fn testo(v: Visto) -> String {
    let (fase, m) = racconta(v);
    format!("{{ \"versione\": 1, \"fase\": \"{fase}\", \"messaggio\": \"{m}\", \"ospite\": null }}\n")
}
fn scrivi_stato(t: &str) -> std::io::Result<()> {
    let c = arena_dati::cartella().ok_or(std::io::ErrorKind::NotFound)?;
    let tmp = c.join("stato.json.tmp");
    std::fs::write(&tmp, t)?;
    std::fs::rename(tmp, c.join("stato.json"))
}
static PARTITA: AtomicBool = AtomicBool::new(false);
static PRONTO: AtomicBool = AtomicBool::new(false);
static SCELTA: Mutex<Option<Mia>> = Mutex::new(None);
/// Il salto c'e': senza, dal bottone dell'arena partirebbe una spedizione normale.
pub fn pronto() -> bool {
    cfg!(test) || PRONTO.load(SeqCst)
}
/// Premuto Avvia: sceglie il boss se e' casuale e lo mette al suo posto. L'errore si mostra e non si parte.
pub fn prepara(s: &Scelta, c: &Catalogo) -> Result<(), String> {
    if s.segue && spedizioni::da_solo() {
        return Err("Sei da solo: nessun compagno può scegliere il boss".into());
    }
    let v = scegli(s, c, |r| cfg!(test) || spedizioni::nella_lista(r))?;
    let mai = |e: String| {
        scrivi(&format!("[motore] boss {} non preparato: {e}", v.id));
        "Non riesco a mettere questo boss nel Colosseo".to_string()
    };
    let riga = match v.dove {
        Dove::SuaArena(r) => Some(r),
        Dove::Colosseo(..) if cfg!(test) => None,
        Dove::Colosseo(..) => boss::prepara(v).map_err(mai).map(|_| None)?,
    };
    let grado = c.difficolta[s.difficolta].0.strip_prefix("profondo_").and_then(|n| n.parse().ok()).unwrap_or(0);
    let sfida = Sfida { boss: v.numero, grado, colosseo: riga.is_none() };
    let mia = Mia { sfida, segue: s.segue, riga };
    scrivi(&format!("[motore] scelto {} ({}), {mia:?}", c.nome_boss(Some(v.id)), v.id));
    *SCELTA.lock().unwrap() = Some(mia);
    Ok(())
}
/// Il Boss Rush si puo' avviare: ci sono gli eventi del salto e i suoi Colossei.
pub fn rush_pronto() -> bool {
    pronto() && boss::rush_installato()
}
/// Premuto Boss Rush: una combinazione a caso, difficolta' normale. In gruppo vale quella di chi ospita.
pub fn prepara_rush() -> Result<(), String> {
    let numero = boss::rush_a_caso();
    boss::prepara_rush(boss::rush(numero).ok_or("combinazione sconosciuta")?)?;
    let mia = Mia { sfida: Sfida { boss: numero, grado: 0, colosseo: true }, segue: false, riga: None };
    scrivi(&format!("[motore] Boss Rush, {mia:?}"));
    *SCELTA.lock().unwrap() = Some(mia);
    Ok(())
}
/// Il boss scelto, o uno a caso fra quelli che si possono affrontare.
fn scegli(s: &Scelta, c: &Catalogo, aperta: impl Fn(u32) -> bool) -> Result<&'static boss::Voce, String> {
    let si_puo = |v: &boss::Voce| !matches!(v.dove, Dove::SuaArena(r) if !aperta(r));
    if let Some(b) = s.boss {
        let v = boss::cerca(b).ok_or("Questo boss non è ancora pronto")?;
        return if si_puo(v) { Ok(v) } else { Err("Questa spedizione non l'hai ancora sbloccata nel gioco".into()) };
    }
    let v: Vec<_> = c.boss.iter().filter(|b| b.pronto && b.difficolta.contains(&s.difficolta)).filter_map(|b| boss::cerca(b.id)).filter(|v| si_puo(v)).collect();
    v.get(boss::a_caso(v.len())).copied().ok_or("Nessun boss è ancora pronto".into())
}
/// Quali spedizioni cercare fra quelle aperte. Al Colosseo ci si va da una qualsiasi: la prima, uguale per tutti. Chi segue
/// un compagno le cerca tutte, cosi' va bene quella dell'altro.
pub fn bersagli(aperte: &[u32]) -> Vec<u32> {
    let m = *SCELTA.lock().unwrap();
    quali(aperte, m.is_some_and(|m| m.segue), m.and_then(|m| m.riga))
}
fn quali(aperte: &[u32], segue: bool, riga: Option<u32>) -> Vec<u32> {
    if segue {
        return aperte.to_vec();
    }
    riga.filter(|r| aperte.contains(r)).or(aperte.first().copied()).into_iter().collect()
}
/// Quella scelta qui e' un Boss Rush.
pub fn e_rush() -> bool {
    SCELTA.lock().unwrap().is_some_and(|m| boss::rush(m.sfida.boss).is_some())
}
/// L'ultima spedizione avviata qui viene dal bottone dell'arena.
pub fn dall_arena() -> bool {
    PARTITA.load(SeqCst)
}
/// La spedizione che sta per partire e' quella dell'arena, o una normale.
pub fn parte(arena: bool) {
    buio::metti(!arena);
    if PARTITA.swap(arena, SeqCst) != arena {
        scrivi(&format!("[motore] prossima spedizione: {}", if arena { "arena" } else { "normale" }));
    }
}
/// Cosa si e' gia' fatto in questa spedizione.
#[derive(Default)]
struct Fatto {
    visto: Option<Visto>,
    sfida: Option<Sfida>,
    consegnato: bool,
    /// Boss Rush: per quanti boss caduti si e' gia' dato il premio di livello.
    caduti: usize,
}
/// Tiene gli interruttori come devono stare. `MENU` si accende solo quando gli altri erano gia' tutti giusti: il gioco li
/// azzera fra una spedizione e l'altra, e gli eventi appena lo vedono acceso leggono il resto.
fn accendi(g: usize, voluta: Option<Mia>) {
    let mut giusti = true;
    for (n, si) in da_accendere(voluta) {
        if acceso(g, n) != Some(si) {
            giusti = false;
            metti(g, n, si);
        }
    }
    let si = voluta.is_some() && giusti;
    if acceso(g, MENU).is_some_and(|x| x != si) {
        metti(g, MENU, si);
    }
}
fn passo(fatto: &mut Fatto) {
    let g = leggi(rva(GESTORE));
    let c = |n| g != 0 && acceso(g, n) == Some(true);
    // vale per una spedizione sola: tornati indietro si riparte da una normale
    if fatto.visto.is_some_and(|p| p.spedizione) && !c(SPEDIZIONE) {
        PARTITA.store(false, SeqCst);
        *SCELTA.lock().unwrap() = None;
        consegna::lascia_stare();
        *fatto = Fatto { visto: fatto.visto, ..Default::default() };
    }
    let partita = PARTITA.load(SeqCst);
    if g != 0 {
        accendi(g, SCELTA.lock().unwrap().filter(|_| partita));
    }
    let v = Visto { partita, arena: c(ARENA), spedizione: c(SPEDIZIONE), salto: c(SALTO), boss: c(DAL_BOSS) };
    let dentro = v.arena && v.spedizione;
    if dentro {
        buio::metti(false);
    } else if v.spedizione && !v.partita {
        // una spedizione normale cominciata senza passare dalla lista
        buio::metti(true);
    }
    // per tutti vale la sfida di chi ospita, che puo' arrivare un pezzo alla volta
    let sfida = dentro.then(|| del_gruppo(c));
    if sfida != fatto.sfida {
        fatto.sfida = sfida;
        grado::metti(sfida.map_or(0, |s| s.grado));
        if let Some(s) = sfida {
            let rush = boss::rush(s.boss).filter(|_| s.colosseo);
            if let Some(Err(e)) = rush.map(boss::prepara_rush) {
                scrivi(&format!("[motore] Boss Rush non preparato: {e}"));
            }
            let b = boss::col_numero(s.boss);
            scrivi(&format!("[motore] sfida del gruppo: {s:?}, boss {:?}", b.map(|b| b.id)));
            if let Some(Err(e)) = b.filter(|_| s.colosseo).map(boss::prepara) {
                scrivi(&format!("[motore] boss non preparato: {e}"));
            }
        }
    }
    let rush = sfida.is_some_and(|s| s.colosseo && boss::rush(s.boss).is_some());
    if dentro && !fatto.consegnato && c(ARRIVATI) {
        fatto.consegnato = true;
        match if rush { Some(consegna::Consegna::rush(0)) } else { la_mia() } {
            Some(c) => consegna::chiedi(c),
            None => scrivi("[motore] catalogo dell'arena non leggibile: niente armi"),
        }
    }
    // dopo ogni boss si sale di livello: al Colosseo non c'e' un luogo di grazia dove spendere le rune
    let caduti = CADUTI.iter().filter(|n| c(**n)).count();
    if dentro && rush && fatto.consegnato && caduti > fatto.caduti {
        fatto.caduti = caduti;
        scrivi(&format!("[motore] Boss Rush: boss caduti {caduti}"));
        consegna::chiedi(consegna::Consegna::rush(caduti));
    }
    if fatto.visto != Some(v) {
        scrivi(&format!("[motore] {v:?}, interruttore del menu {:?}", acceso(g, MENU)));
        if fatto.visto.is_none_or(|p| racconta(p) != racconta(v)) {
            if let Err(e) = scrivi_stato(&testo(v)) {
                scrivi(&format!("[motore] stato non scritto: {e}"));
            }
        }
        fatto.visto = Some(v);
    }
}
/// Livello e armi scelti su questo PC. Chi non ha mai scelto sale al livello massimo e tiene le armi di partenza.
fn la_mia() -> Option<consegna::Consegna> {
    let c = Catalogo::da(&arena_dati::leggi_file("catalogo.json")?)?;
    let s = arena_dati::leggi_file("scelta.json").and_then(|t| Scelta::da(&t, &c)).unwrap_or_else(|| Scelta::vuota(&c));
    Some(consegna::Consegna::da(&s, &c))
}
/// Parte solo se ci sono gli eventi del salto e il codice del gioco e' quello previsto.
pub fn avvia() -> Result<(), String> {
    let eventi = cartella_dll().and_then(|c| Some(c.parent()?.join("mod/event/m12_00_00_00.emevd.dcx")));
    if !eventi.is_some_and(|p| p.is_file()) {
        return Err("eventi del salto non installati".into());
    }
    controlla(0x60d335, &[0x44, 0x8b, 0x49, 0x1c, 0x44, 0x8b, 0xd2, 0x33])?;
    consegna::installa().map_err(|e| format!("consegna: {e}"))?;
    grado::installa().map_err(|e| format!("difficolta': {e}"))?;
    std::thread::spawn(|| {
        let mut fatto = Fatto::default();
        loop {
            passo(&mut fatto);
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    PRONTO.store(true, SeqCst);
    scrivi("[motore] pronto: il salto dal boss lo comanda il menu Arena");
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Gestore finto: testa e due blocchi, uno nella zona comune e uno per conto suo.
    #[test]
    fn interruttori() {
        let mut m = vec![0usize; 0x400];
        let b = m.as_mut_ptr() as usize;
        let (testa, sette, nove, zona, suo) = (b + 0x100, b + 0x200, b + 0x300, b + 0x800, b + 0x1000);
        let w = |a: usize, v: usize| unsafe { (a as *mut usize).write(v) };
        w(b + 0x18, 1000 << 32);
        w(b + 0x20, 125);
        w(b + 0x28, zona);
        w(b + 0x38, testa);
        w(testa + 8, sette);
        w(testa + 0x18, 1 << 8);
        for (n, k, t, d, s) in [(sette, 7, 1, 1, testa), (nove, 9, 2, suo, testa)] {
            w(n, s);
            w(n + 0x10, testa);
            w(n + 0x20, k);
            w(n + 0x28, t);
            w(n + 0x30, d);
        }
        w(sette + 0x10, nove);
        assert_eq!(posto(b, 7500), Some((zona + 125 + 62, 3)));
        assert_eq!(posto(b, 9052), Some((suo + 6, 3)));
        assert_eq!((posto(b, 8000), posto(b, 10_000), posto(b, 0)), (None, None, None));
        assert!(metti(b, 7566, true) && metti(b, MENU, true));
        assert_eq!((acceso(b, MENU), acceso(b, 7559), acceso(b, 7566), acceso(b, 8000)), (Some(true), Some(false), Some(true), None));
        assert!(metti(b, MENU, false) && acceso(b, 7566) == Some(true) && acceso(b, MENU) == Some(false) && metti(b, 7566, false));
        assert_eq!(posto(0, 7500), None);
        // quelli scritti dal gioco stanno in altri byte
        let miei: Vec<u32> = da_accendere(None).into_iter().map(|x| x.0).chain([MENU]).collect();
        let suoi: Vec<u32> = [ARENA, COLOSSEO, ARRIVATI, SPEDIZIONE, SALTO, DAL_BOSS].into_iter().chain(CADUTI).chain(BOSS).chain(GRADO).collect();
        assert!(miei.iter().all(|a| suoi.iter().all(|b| a / 8 != b / 8)) && miei.len() == 14);

        // MENU per ultimo, un giro dopo gli altri; se il gioco azzera tutto si ricomincia da capo
        let s = Sfida { boss: 0b1010_0101, grado: 5, colosseo: true };
        let mia = Some(Mia { sfida: s, segue: true, riga: None });
        let visti = |n: u32| acceso(b, n) == Some(true);
        for _ in 0..2 {
            accendi(b, mia);
            assert!(!visti(MENU) && visti(MENU_SEGUE) && visti(MENU_COLOSSEO) && visti(7576) && !visti(7577) && visti(7583) && visti(7562) && !visti(7563));
            accendi(b, mia);
            assert!(visti(MENU));
            // gli eventi copiano quelli di chi ospita su quelli del gruppo
            for (da, a) in MENU_BOSS.zip(BOSS).chain(MENU_GRADO.zip(GRADO)).chain([(MENU_COLOSSEO, COLOSSEO)]) {
                metti(b, a, visti(da));
            }
            assert_eq!(del_gruppo(visti), s);
            (0..125).for_each(|k| unsafe { ((zona + 125 + k) as *mut u8).write(0) });
        }
        accendi(b, mia);
        accendi(b, mia);
        accendi(b, None);
        assert!(!miei.iter().any(|n| visti(*n)));
    }
    /// Gli interruttori sono gli stessi che copia lo script degli eventi.
    #[test]
    fn come_negli_eventi() {
        let py = include_str!("../../strumenti/crea_salto_arena.py");
        assert!(py.contains(&format!("MENU, ARENA, SALTO, FINE, DENTRO = {MENU}, {ARENA}, {SALTO}, {DAL_BOSS}, 9052")));
        assert!(py.contains(&format!("MENU_COLOSSEO, COLOSSEO, ARRIVATI = {MENU_COLOSSEO}, {COLOSSEO}, {ARRIVATI}")));
        assert!(py.contains(&format!("\nSEGUE = {MENU_SEGUE}\n")));
        assert!(py.contains(&format!("COPIE = [({} + k, {} + k) for k in range({})] + [({} + k, {} + k) for k in range({})]", MENU_BOSS.start, BOSS.start, BOSS.len(), MENU_GRADO.start, GRADO.start, GRADO.len())));
        assert!(BOSS.len() == MENU_BOSS.len() && GRADO.len() == MENU_GRADO.len());
        let py = include_str!("../../strumenti/crea_boss_rush.py");
        assert!(py.contains(&format!("CADUTI = ({}, {})", CADUTI[0], CADUTI[1])) && CADUTI.iter().all(|n| !GRADO.contains(n) && !BOSS.contains(n)));
    }
    #[test]
    fn boss_scelto_o_a_caso() {
        let c = arena_dati::prove::catalogo(true);
        let mut s = Scelta::vuota(&c);
        s.boss = Some(907500000);
        assert_eq!(scegli(&s, &c, |r| r == 0).unwrap().dove, Dove::SuaArena(0));
        assert!(scegli(&s, &c, |r| r != 0).unwrap_err().contains("sbloccata"));
        s.boss = Some(902500300);
        assert!(matches!(scegli(&s, &c, |_| false).unwrap().dove, Dove::Colosseo("c2500", ..)));
        // a caso: mai una spedizione chiusa
        s.boss = None;
        assert!((0..300).all(|_| matches!(scegli(&s, &c, |_| false).unwrap().dove, Dove::Colosseo(..))));
        assert!((0..300).any(|_| matches!(scegli(&s, &c, |_| true).unwrap().dove, Dove::SuaArena(_))));
        assert!(scegli(&s, &arena_dati::prove::catalogo(false), |_| true).is_err());
        // chi segue va bene con tutte; il Signore della Notte solo con la sua; il Colosseo sempre con la prima
        let aperte = [0, 1, 7, 12];
        assert_eq!((quali(&aperte, true, None), quali(&aperte, false, Some(7)), quali(&aperte, false, None)), (aperte.to_vec(), vec![7], vec![0]));
        assert_eq!((quali(&aperte, false, Some(3)), quali(&[], true, None)), (vec![0], vec![]));
    }
    #[test]
    fn fasi() {
        let v = |partita, arena, spedizione, salto, boss| Visto { partita, arena, spedizione, salto, boss };
        let f = |x| arena_dati::Motore::da(&testo(x)).unwrap().fase;
        assert_eq!(f(v(false, false, false, false, false)), "pronta");
        assert_eq!(f(v(true, false, false, false, false)), "pronta");
        assert_eq!(f(v(false, true, true, false, false)), "in_viaggio", "anche per chi segue chi ospita");
        assert_eq!(f(v(true, true, true, true, true)), "dal_boss");
        // giorno 3 normale: niente arena
        assert_eq!(f(v(false, false, true, true, true)), "pronta");
    }
}
