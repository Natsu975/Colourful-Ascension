//! Compagno di prova: fa la parte di un secondo giocatore dentro questo gioco, per provare l'arena in gruppo senza
//! disturbare nessuno. Prima si rifa' l'incontro, con le regole del gioco e quello che cercherebbero davvero i due
//! (`incontro`); poi la spedizione parte da soli, senza cercare nessuno online, e qui si rifa' quello che arriverebbe
//! dall'altro PC: la sua scelta e, se decide lui, gli interruttori del gruppo. Il suo personaggio non si vede.
//! Il tasto compare solo se nella cartella `arena` c'e' il file `prova_in_due.txt`, e vale per una partita sola.
use crate::{
    arena_dati::{self, Catalogo, Scelta},
    incontro,
    motore::{self, Mia, Sfida},
    scrivi, spedizioni,
};
use std::{
    sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex, MutexGuard},
    time::{Duration, Instant},
};

/// Che parte fa il compagno.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Parte {
    Nessuno,
    /// Senza invito, e ospita chi gioca qui.
    Segue,
    /// Senza invito, e ospita lui.
    Ospita,
    /// Senza invito, premendo tutti e due nello stesso momento: ospita chi dei due resta in attesa.
    Insieme,
    /// In squadra: lui e' il capo, qui si preme solo "Pronto".
    Capo,
}
pub const PARTI: [(Parte, &str); 5] = [(Parte::Nessuno, "Nessuno"), (Parte::Segue, "Ti segue"), (Parte::Ospita, "Ospita lui"), (Parte::Insieme, "Insieme"), (Parte::Capo, "Capo")];

struct Finto {
    parte: Parte,
    /// Cosa ha scelto lui, e come si chiama.
    scelta: Option<(Mia, String)>,
    /// Da quando si e' in spedizione.
    da: Option<Instant>,
}
#[cfg(not(test))]
fn finto() -> MutexGuard<'static, Finto> {
    static FINTO: Mutex<Finto> = Mutex::new(Finto { parte: Parte::Nessuno, scelta: None, da: None });
    FINTO.lock().unwrap()
}
/// Nelle prove, che girano insieme, uno per ognuna: se no una spegne il compagno dell'altra.
#[cfg(test)]
fn finto() -> MutexGuard<'static, Finto> {
    thread_local!(static FINTO: &'static Mutex<Finto> = Box::leak(Box::new(Mutex::new(Finto { parte: Parte::Nessuno, scelta: None, da: None }))));
    FINTO.with(|f| *f).lock().unwrap()
}
/// La partita avviata, o che si gioca, e' quella col compagno di prova.
static IN_CORSO: AtomicBool = AtomicBool::new(false);

pub fn permesso() -> bool {
    arena_dati::cartella().is_some_and(|c| c.join("prova_in_due.txt").is_file())
}
pub fn parte() -> Parte {
    finto().parte
}
pub fn acceso() -> bool {
    parte() != Parte::Nessuno
}
pub fn in_corso() -> bool {
    IN_CORSO.load(SeqCst)
}
/// Il compagno sceglie un boss suo, dell'altro tipo rispetto a quello scelto qui: cosi' si vede bene chi ha deciso.
pub fn metti(p: Parte, s: &Scelta, c: &Catalogo) {
    let scelta = (p != Parte::Nessuno).then(|| motore::altra(s, c)).flatten();
    let parte = if scelta.is_some() { p } else { Parte::Nessuno };
    *finto() = Finto { parte, scelta, da: None };
}
/// Cosa deve succedere, da leggere prima di partire. `lascio`: qui si e' messo "Lo sceglie un compagno".
pub fn racconta(lascio: bool) -> Option<String> {
    let f = finto();
    let nome = &f.scelta.as_ref()?.1;
    Some(match (f.parte, lascio) {
        (Parte::Segue, false) => format!("Prova in due: comandi tu. Lui ha scelto {nome}"),
        (Parte::Segue, true) => format!("Prova in due: lasci scegliere a lui, si va da {nome}"),
        (Parte::Ospita, _) => format!("Prova in due: ospita lui, si va da {nome}"),
        (Parte::Insieme, _) => format!("Prova in due: premete insieme, ospita chi resta in attesa. Lui ha scelto {nome}"),
        _ => format!("Prova in due: il capo è lui, si va da {nome}"),
    })
}
/// I due si cercano, prima di partire: cosa succede, riga per riga, o perche' non ci si troverebbe. Da qui si sa chi ospita.
pub fn incontro() -> Result<Vec<String>, String> {
    let p = parte();
    let da = match p {
        Parte::Capo => return Ok(["Entri nella sua squadra", "Premi Pronto", "Lui preme Pronto e avvia: si parte"].map(String::from).into()),
        Parte::Segue => [0.0, 12.0],
        Parte::Ospita => [12.0, 0.0],
        _ => [0.0, 0.0],
    };
    let [io, lui] = spedizioni::si_cercano()?;
    let e = incontro::dal_vivo([&io, &lui], da).map_err(|x| format!("Non vi trovereste: {x}"))?;
    if io.quanti > 2 {
        return Err("Vi trovereste, ma cerchi in tre e il gioco aspetterebbe il terzo: metti due giocatori".into());
    }
    let comuni = io.in_comune(&lui).len();
    let mut righe = e.righe;
    righe.push(format!("Siete in due, spedizioni in comune {comuni}: pronti"));
    righe.push(if e.ospita == 0 { "Ospiti tu: si parte" } else { "Ospita lui: si parte" }.into());
    finto().parte = if e.ospita == 0 { Parte::Segue } else { Parte::Ospita };
    scrivi(&format!("[prova] {p:?}, incontro dopo {} secondi simulati: {}", e.secondi, righe.join(" | ")));
    Ok(righe)
}
/// Si e' premuto un bottone di avvio: `con_lui` solo se e' quello dell'arena col compagno acceso.
pub fn avvio(con_lui: bool) {
    if IN_CORSO.swap(con_lui, SeqCst) != con_lui {
        let f = finto();
        scrivi(&format!("[prova] compagno di prova: {:?}, in corso {con_lui}, ha scelto {:?}", f.parte, f.scelta));
    }
}
/// Finita la partita, si torna a cercare compagni veri.
pub fn finisci() {
    if IN_CORSO.swap(false, SeqCst) {
        *finto() = Finto { parte: Parte::Nessuno, scelta: None, da: None };
        scrivi("[prova] finita: il compagno di prova e' spento");
    }
}
/// La scelta del compagno, solo mentre si gioca con lui.
pub fn sua() -> Option<(Parte, Mia)> {
    if !in_corso() {
        return None;
    }
    let f = finto();
    f.scelta.as_ref().map(|s| (f.parte, s.0))
}
/// Boss e difficolta' li decide il compagno?
pub fn decide(p: Parte, lascio: bool) -> bool {
    matches!((p, lascio), (Parte::Ospita | Parte::Capo, _) | (Parte::Segue, true))
}
/// Dopo quanto si accendono gli interruttori del gruppo: chi ospita decide appena arrivato, gli altri dopo quattro secondi.
fn attesa(p: Parte) -> Duration {
    Duration::from_millis(if p == Parte::Segue { 4500 } else { 1500 })
}
/// La sfida che il compagno sta dicendo a tutto il gruppo, quando e' il momento. Si chiama a ogni giro del motore.
pub fn dice_al_gruppo(spedizione: bool, lascio: bool) -> Option<Sfida> {
    let (p, mia) = sua().filter(|(p, _)| decide(*p, lascio))?;
    let mut f = finto();
    if !spedizione {
        f.da = None;
        return None;
    }
    (f.da.get_or_insert_with(Instant::now).elapsed() >= attesa(p)).then_some(mia.sfida)
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn chi_decide() {
        assert_eq!([Parte::Segue, Parte::Ospita, Parte::Capo].map(|p| (decide(p, false), decide(p, true))), [(false, true), (true, true), (true, true)]);
        assert!(!decide(Parte::Nessuno, true));
        // un vero compagno aspetta quattro secondi, e chi gli lascia scegliere ne aspetta otto
        assert!(attesa(Parte::Segue) > Duration::from_secs(4) && attesa(Parte::Segue) < Duration::from_secs(8));
    }
    /// I due si cercano con quello che la mod passa davvero al gioco; alla fine si sa chi ospita.
    #[test]
    fn si_trovano() {
        let c = arena_dati::prove::catalogo(true);
        let mut s = Scelta::vuota(&c);
        s.boss = Some(907500000);
        let mut visti = vec![];
        for (p, _) in PARTI.into_iter().skip(1).cycle().take(80) {
            metti(p, &s, &c);
            let r = incontro().unwrap();
            assert!(r.len() >= 3 && r.last().unwrap().ends_with("si parte"), "{r:?}");
            visti.push((p, parte()));
            assert_eq!(r.last().unwrap().starts_with("Ospiti tu"), parte() == Parte::Segue, "{r:?}");
        }
        assert!(visti.iter().all(|(p, poi)| p == poi || *p == Parte::Insieme && matches!(poi, Parte::Segue | Parte::Ospita)));
        // premendo insieme puo' ospitare l'uno o l'altro
        assert!([Parte::Segue, Parte::Ospita].iter().all(|x| visti.contains(&(Parte::Insieme, *x))));
        metti(Parte::Nessuno, &s, &c);
    }
    /// Una partita intera: scelta, avvio, attesa, interruttori, e alla fine si spegne da solo.
    #[test]
    fn una_partita_sola() {
        let c = arena_dati::prove::catalogo(true);
        let mut s = Scelta::vuota(&c);
        for boss in [907500000, 902500300] {
            s.boss = Some(boss);
            metti(Parte::Ospita, &s, &c);
            assert!(acceso() && !in_corso() && sua().is_none());
            assert!(racconta(false).unwrap().contains("ospita lui"));
            avvio(true);
            let (p, lui) = sua().unwrap();
            // un Signore della Notte contro uno del Colosseo, o il contrario: mai lo stesso posto
            assert_eq!((p, lui.sfida.colosseo, lui.riga.is_none()), (Parte::Ospita, boss == 907500000, boss == 907500000));
            assert!(dice_al_gruppo(true, false).is_none(), "non subito");
            finto().da = Some(Instant::now() - Duration::from_secs(3));
            assert_eq!(dice_al_gruppo(true, false), Some(lui.sfida));
            assert!(dice_al_gruppo(false, false).is_none());
            finisci();
            assert!(!acceso() && !in_corso() && sua().is_none() && racconta(false).is_none());
        }
        // comandando noi il compagno non tocca niente; una partita normale non lo usa
        metti(Parte::Segue, &s, &c);
        avvio(true);
        finto().da = Some(Instant::now() - Duration::from_secs(60));
        assert!(dice_al_gruppo(true, false).is_none() && dice_al_gruppo(true, true).is_some());
        avvio(false);
        assert!(acceso() && dice_al_gruppo(true, true).is_none());
        metti(Parte::Nessuno, &s, &c);
        assert!(!acceso());
        // senza boss pronti non c'e' niente da scegliere: resta spento
        metti(Parte::Ospita, &s, &arena_dati::prove::catalogo(false));
        assert!(!acceso());
    }
}
