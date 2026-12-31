//! Scrive nel registro a che punto e' la ricerca dei compagni sui server del gioco: se due persone non si trovano, si vede
//! dove si ferma. Si guarda e basta: al server non si manda niente e niente cambia.
use crate::{gioco::*, scrivi};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};

/// CSQuickMatchingCtrl: a +8 la tabella dei passi (funzione e nome), a +0x40 il passo di adesso.
const CONTROLLO: usize = 0x2c76bd8;
const QUANTI_PASSI: usize = 26;
/// CSQuickMatchSearchJob: la quinta funzione riceve l'elenco delle stanze dal server.
const RISPOSTA: usize = 0x2c718d8 + 4 * 8;
const VERA: usize = 0xb69310;
const STANZA: usize = 0x28;

fn in_parole(passo: &str) -> &'static str {
    match passo {
        "None" => "ferma",
        "SearchRegister" => "chiede le stanze al server",
        "SearchRegister_Wait" => "aspetta la risposta del server",
        "GuestInviteWait" => "stanza trovata: chiede di entrare",
        "GuestWaitSession" => "sta entrando",
        "GuestReadyWait" => "entrato: aspetta chi ospita",
        "HostWaitSesstion" => "nessuna stanza adatta: apre la sua",
        "HostInvite" | "HostInvite_forKeywordScope" => "stanza aperta: aspetta qualcuno",
        "HostReadyWait" | "HostReadyWait_forKeywordScope" => "arrivato qualcuno: aspetta che sia pronto",
        "HostMultiGameIdWait" => "gruppo completo: sceglie la spedizione",
        "SingleStart" => "parte da soli",
        "FailedStartMultiplay" => "partenza in gruppo non riuscita",
        "Unregister" => "chiude la stanza",
        _ => "",
    }
}
/// Il nome che il gioco da' a un passo, senza il pezzo uguale per tutti.
fn nome(tabella: usize, passo: usize) -> Option<String> {
    let v: Vec<u16> = blocco(leggi(tabella + 16 * passo + 8), 16).iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>().chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
    Some(String::from_utf16(&v).ok()?.rsplit_once("STEP_")?.1.to_string())
}
static PRIMA: AtomicUsize = AtomicUsize::new(0);
static IN_CORSO: AtomicBool = AtomicBool::new(false);
/// Si sta cercando, o partendo, o giocando: tutto tranne "ferma".
pub fn in_corso() -> bool {
    IN_CORSO.load(SeqCst)
}
/// Il passo di adesso, se e' cambiato. Si chiama a ogni giro del motore.
pub fn guarda() {
    let c = leggi(leggi(leggi(rva(0x3c046a8)) + 0x68));
    if c == 0 || leggi(c) != rva(CONTROLLO) {
        return;
    }
    let p = leggi(c + 0x40) & 0xffff_ffff;
    if p < QUANTI_PASSI && PRIMA.swap(p, SeqCst) != p {
        let n = nome(leggi(c + 8), p).unwrap_or_default();
        IN_CORSO.store(!matches!(&n[..], "" | "None"), SeqCst);
        scrivi(&format!("[online] {n}: {}", in_parole(&n)));
    }
}
static ULTIMA: AtomicU64 = AtomicU64::new(u64::MAX);
/// Il server ha risposto alla ricerca: quante stanze vanno bene.
unsafe extern "system" fn risposta(lavoro: usize, b: usize, c: usize, d: usize) -> u32 {
    let r = f::<unsafe extern "system" fn(usize, usize, usize, usize) -> u32>(VERA)(lavoro, b, c, d);
    let dati = leggi(lavoro + 0x78);
    let (da, a) = (leggi(dati + 0x38), leggi(dati + 0x40));
    let n = if da != 0 && a > da { (a - da) / STANZA } else { 0 };
    // la domanda si ripete: si scrive solo quando cambia qualcosa
    let ora = (r as u64) << 32 | n as u64;
    if ULTIMA.swap(ora, SeqCst) != ora {
        scrivi(&format!("[online] risposta del server: {n} stanze adatte, esito {r}"));
    }
    r
}
pub fn installa() -> Result<(), String> {
    if leggi(rva(RISPOSTA)) != rva(VERA) {
        return Err("risposta alla ricerca diversa dal previsto".into());
    }
    scrivi_memoria(rva(RISPOSTA), &(risposta as *const () as usize).to_le_bytes())
}

#[cfg(test)]
mod prove {
    use super::*;
    /// Una tabella finta, come quella del gioco.
    #[test]
    fn nomi_dei_passi() {
        let largo = |t: &str| t.encode_utf16().chain([0; 40]).collect::<Vec<u16>>();
        let testi = ["CSQuickMatchingCtrl::STEP_None", "CSQuickMatchingCtrl::STEP_HostInvite_forKeywordScope", "senza passo"].map(largo);
        let t: Vec<usize> = testi.iter().flat_map(|v| [1, v.as_ptr() as usize]).collect();
        let n = |k| nome(t.as_ptr() as usize, k);
        assert_eq!((n(0).as_deref(), n(1).as_deref(), n(2)), (Some("None"), Some("HostInvite_forKeywordScope"), None));
        assert!(in_parole(&n(1).unwrap()).contains("aspetta qualcuno") && in_parole("StartCutscene").is_empty());
    }
}
