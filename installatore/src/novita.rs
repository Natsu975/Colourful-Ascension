//! Aggiornamento da solo: guarda l'ultima versione su GitHub e, se e' piu' nuova di questa, la scarica,
//! le lascia il posto di questo exe e la avvia. Alla fine non restano zip ne' file vecchi.
//!
//! Per funzionare con le versioni future, a ogni release su GitHub servono: l'etichetta uguale alla versione
//! in `installatore/Cargo.toml` (es. v1.8.0) e uno zip con dentro l'exe dell'installatore.
use std::{env, ffi::c_void, fs, path::{Path, PathBuf}, process::{Child, Command}, time::Duration, os::windows::process::CommandExt};

pub const SITO: &str = "https://github.com/Natsu975/Colourful-Ascension";
const ULTIMA: &str = "https://api.github.com/repos/Natsu975/Colourful-Ascension/releases/latest";
pub const QUESTA: &str = env!("CARGO_PKG_VERSION");
/// Lo riceve la versione appena scaricata: non ricontrolla, o un numero sbagliato su GitHub girerebbe all'infinito.
pub const FATTO: &str = "--aggiornato";

#[derive(Debug, PartialEq)]
struct Nuova {
    versione: String,
    zip: String,
    /// quanti byte sono; 0 se GitHub non lo dice
    grande: u64,
    /// SHA-256 calcolato da GitHub, in esadecimale.
    impronta: String,
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptHash(quale: *mut c_void, segreto: *const u8, lungo: u32, dati: *const u8, quanti: u32, esce: *mut u8, spazio: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetConsoleProcessList(chi: *mut u32, quanti: u32) -> u32;
}
fn sha256(d: &[u8]) -> Option<String> {
    let mut h = [0u8; 32];
    // 0x41: BCRYPT_SHA256_ALG_HANDLE
    let r = unsafe { BCryptHash(0x41 as *mut c_void, std::ptr::null(), 0, d.as_ptr(), d.len().try_into().ok()?, h.as_mut_ptr(), 32) };
    (r == 0).then(|| h.iter().map(|x| format!("{x:02x}")).collect())
}
/// "v1.8.0" -> [1, 8, 0]. Quello che non e' un numero vale zero: non sembra mai piu' nuovo.
fn numeri(v: &str) -> [u32; 3] {
    let mut p = v.trim_start_matches(['v', 'V']).split('.').map(|x| x.parse().unwrap_or(0));
    std::array::from_fn(|_| p.next().unwrap_or(0))
}
/// Il testo fra virgolette all'inizio di `t`.
fn fra_virgolette(t: &str) -> Option<&str> {
    t.trim_start().strip_prefix('"')?.split('"').next()
}
/// La risposta di GitHub. Dentro un testo le virgolette sono precedute da una barra, quindi `"nome":` e' sempre un campo vero.
fn leggi(t: &str) -> Option<Nuova> {
    let versione = fra_virgolette(t.split_once("\"tag_name\":")?.1)?.to_string();
    // ogni file della release finisce col suo indirizzo, e l'impronta viene prima
    let pezzi: Vec<&str> = t.split_once("\"assets\":")?.1.split("\"browser_download_url\":").collect();
    pezzi.windows(2).find_map(|p| {
        let zip = fra_virgolette(p[1])?;
        let impronta = fra_virgolette(p[0].rsplit_once("\"digest\":")?.1)?.strip_prefix("sha256:")?;
        let grande = p[0].rsplit_once("\"size\":").and_then(|x| x.1.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(0);
        (zip.starts_with("https://github.com/") && zip.to_lowercase().ends_with(".zip") && impronta.len() == 64).then(|| Nuova { versione: versione.clone(), zip: zip.into(), grande, impronta: impronta.to_lowercase() })
    })
}
/// Programmi di Windows, presi dalla sua cartella e non da dove capita.
pub fn di_windows(nome: &str) -> Command {
    let mut c = Command::new(PathBuf::from(env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("System32").join(nome));
    // dal launcher, che non ha la finestra nera, non deve comparirne una
    if unsafe { GetConsoleProcessList([0u32; 1].as_mut_ptr(), 1) } == 0 {
        c.creation_flags(0x0800_0000);
    }
    c
}
fn curl() -> Command {
    let mut c = di_windows("curl.exe");
    c.args(["-q", "-fL", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10"]);
    c
}
fn ultima() -> Option<Nuova> {
    let r = curl().args(["-s", "--max-time", "20", ULTIMA]).output().ok().filter(|r| r.status.success())?;
    leggi(&String::from_utf8_lossy(&r.stdout))
}
/// Il nome resta quello di prima: chi aggiorna da una versione vecchia ha scaricato qui, e la nuova deve ripulire.
fn appoggio() -> PathBuf {
    env::temp_dir().join("installa-skin-nightreign")
}
/// Dove finisce questo exe mentre quello nuovo prende il suo nome.
fn vecchio(io: &Path) -> PathBuf {
    io.with_extension("vecchio")
}
/// Toglie zip ed exe di un aggiornamento, anche rimasto a meta'. L'exe di prima ci mette un attimo a chiudersi.
pub fn pulisci() {
    let vecchio = env::current_exe().map(|p| vecchio(&p)).unwrap_or_default();
    for _ in 0..20 {
        let _ = fs::remove_file(&vecchio);
        let _ = fs::remove_dir_all(appoggio());
        if !vecchio.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}
/// Aspetta che `p` finisca di scrivere `f`, lungo `grande`, e intanto dice a che punto e'.
fn segui(mut p: Child, f: &Path, grande: u64, avanti: &mut dyn FnMut(f32)) -> bool {
    loop {
        match p.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) => {}
            Err(_) => return false,
        }
        if let (1.., Ok(m)) = (grande, fs::metadata(f)) {
            avanti((m.len() as f32 / grande as f32).min(1.));
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}
/// Scarica lo zip, controlla che sia quello di GitHub e ne tira fuori l'exe. `avanti`: quanto ne e' arrivato, da 0 a 1.
fn scarica(n: &Nuova, avanti: &mut dyn FnMut(f32)) -> Result<PathBuf, String> {
    let d = appoggio();
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let zip = d.join("nuova.zip");
    let ok = curl().args(["-#", "--retry", "2", "--speed-limit", "1000", "--speed-time", "30", "-o"]).arg(&zip).arg(&n.zip).spawn().is_ok_and(|p| segui(p, &zip, n.grande, avanti));
    if !ok {
        return Err("il collegamento si e' interrotto".into());
    }
    if fs::read(&zip).ok().and_then(|t| sha256(&t)).as_ref() != Some(&n.impronta) {
        return Err("il file scaricato e' rovinato".into());
    }
    if !di_windows("tar.exe").arg("-xf").arg(&zip).arg("-C").arg(&d).status().is_ok_and(|s| s.success()) {
        return Err("non riesco ad aprire lo zip".into());
    }
    let _ = fs::remove_file(&zip);
    fs::read_dir(&d).into_iter().flatten().flatten().map(|x| x.path()).find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))).ok_or("nello zip non c'e' l'installatore".into())
}
/// Per il launcher: il numero della versione nuova, se c'e'. `Err`: GitHub non risponde.
#[allow(dead_code)]
pub fn piu_nuova() -> Result<Option<String>, ()> {
    let n = ultima().ok_or(())?;
    Ok((numeri(&n.versione) > numeri(QUESTA)).then(|| n.versione.trim_start_matches(['v', 'V']).to_string()))
}
/// Per il launcher: scarica l'ultima e dice dov'e' l'installatore.
#[allow(dead_code)]
pub fn prendi(avanti: &mut dyn FnMut(f32)) -> Result<PathBuf, String> {
    scarica(&ultima().ok_or("Impossibile leggere la release. Riprova.")?, avanti).map_err(|e| {
        let _ = fs::remove_dir_all(appoggio());
        format!("Non ci sono riuscito: {e}.")
    })
}
#[allow(dead_code)]
pub fn pulisci_scaricato() {
    let _ = fs::remove_dir_all(appoggio());
}
/// Mette `nuovo` al posto di `io`, che e' in uso: un exe aperto si puo' rinominare, non sovrascrivere.
fn scambia(io: &Path, nuovo: &Path) -> bool {
    let via = vecchio(io);
    if fs::rename(io, &via).is_err() {
        return false;
    }
    let fatto = fs::copy(nuovo, io).is_ok();
    if !fatto {
        rimetti(io);
    }
    fatto
}
fn rimetti(io: &Path) {
    let _ = fs::remove_file(io);
    let _ = fs::rename(vecchio(io), io);
}
/// La finestra nera e' solo nostra (doppio clic), o c'e' un terminale che aspetta?
fn doppio_clic() -> bool {
    let mut chi = [0u32; 4];
    unsafe { GetConsoleProcessList(chi.as_mut_ptr(), 4) == 1 }
}
/// Se c'e' una versione piu' nuova fa tutto lei, nella stessa finestra. `true`: qui non resta niente da fare.
pub fn cerca(cartella: Option<&str>) -> bool {
    println!("Guardo se c'e' una versione nuova...");
    let Some(n) = ultima() else {
        println!("Non riesco a guardare su GitHub: installo questa, la {QUESTA}.\n");
        return false;
    };
    if numeri(&n.versione) <= numeri(QUESTA) {
        println!("Questa e' l'ultima.\n");
        return false;
    }
    println!("C'e' la {}: la scarico.", n.versione);
    let (io, nuovo) = match env::current_exe().map_err(|e| e.to_string()).and_then(|io| Ok((io, scarica(&n, &mut |_| ())?))) {
        Ok(x) => x,
        Err(e) => {
            let _ = fs::remove_dir_all(appoggio());
            println!("Non ci sono riuscito: {e}.\nInstallo questa, la {QUESTA}. L'ultima e' qui: {SITO}/releases/latest\n");
            return false;
        }
    };
    // se la cartella non si puo' scrivere la nuova parte da dov'e'
    let al_posto = scambia(&io, &nuovo);
    let parte = if al_posto { &io } else { &nuovo };
    let conta = doppio_clic();
    match Command::new(parte).args(cartella).arg(FATTO).spawn() {
        Ok(mut figlio) => {
            // chiudendosi subito lascia cancellare il proprio file; altrimenti si aspetta, per non litigarsi la tastiera
            if !al_posto || !conta {
                let _ = figlio.wait();
                let _ = fs::remove_dir_all(appoggio());
            }
            true
        }
        Err(e) => {
            if al_posto {
                rimetti(&io);
            }
            let _ = fs::remove_dir_all(appoggio());
            println!("La versione nuova non parte: {e}.\nInstallo questa, la {QUESTA}. L'ultima e' qui: {SITO}/releases/latest\n");
            false
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn versioni() {
        assert!(numeri("v1.10.0") > numeri("1.9.9") && numeri("v2") > numeri("1.99.0") && numeri("v1.8") == numeri("1.8.0"));
        assert!(numeri("prova-boss-rush") < numeri(QUESTA) && numeri(QUESTA) > [1, 0, 0]);
    }
    #[test]
    fn risposta_di_github() {
        let sha = "ab".repeat(32);
        let t = format!(r#"{{"tag_name": "v9.1.0", "body": "finto \"tag_name\": \"v0\" e \"assets\": []", "assets": [
            {{"name": "note.txt", "digest": "sha256:{sha}", "browser_download_url": "https://github.com/x/note.txt"}},
            {{"name": "vecchio.zip", "digest": null, "browser_download_url": "https://github.com/x/vecchio.zip"}},
            {{"name": "Colourfull.Ascension.zip", "size": 39106240, "digest": "sha256:{sha}", "browser_download_url": "https://github.com/x/Colourfull.Ascension.zip"}}]}}"#);
        assert_eq!(leggi(&t), Some(Nuova { versione: "v9.1.0".into(), zip: "https://github.com/x/Colourfull.Ascension.zip".into(), grande: 39106240, impronta: sha }));
        assert_eq!(leggi(&t.replace("\"size\": 39106240, ", "")).unwrap().grande, 0);
        assert_eq!(leggi(&t.replace("https://github.com/x/Colourful", "https://altrove.example/Colourful")), None);
        assert_eq!(leggi(&t.replace("sha256:", "md5:")), None);
        assert!(leggi("{\"message\":\"Not Found\"}").is_none() && leggi("").is_none());
    }
    #[test]
    fn percentuale() {
        let f = env::temp_dir().join(format!("prova-percentuale-{}", std::process::id()));
        let _ = fs::remove_file(&f);
        let g = f.clone();
        let scrive = std::thread::spawn(move || {
            let mut t = fs::File::create(&g).unwrap();
            for _ in 0..8 {
                std::io::Write::write_all(&mut t, &[7; 1000]).unwrap();
                std::thread::sleep(Duration::from_millis(80));
            }
        });
        // un programma che dura un secondo, al posto di curl
        let aspetta = || di_windows("ping.exe").args(["-n", "2", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let mut visti = vec![];
        assert!(segui(aspetta(), &f, 8000, &mut |q| visti.push(q)));
        scrive.join().unwrap();
        fs::remove_file(&f).unwrap();
        assert!(visti.windows(2).all(|x| x[0] <= x[1]) && visti.last() == Some(&1.), "{visti:?}");
        assert!(visti.iter().filter(|x| (0.1..0.9).contains(*x)).count() > 3, "{visti:?}");
        // senza la grandezza non si inventa niente
        assert!(segui(aspetta(), &f, 0, &mut |_| panic!()));
    }
    #[test]
    fn impronta_giusta() {
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
    #[test]
    fn scambio_e_ritorno() {
        let d = env::temp_dir().join(format!("prova-scambio-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let (io, nuovo) = (d.join("Colourful Ascension.exe"), d.join("nuovo.exe"));
        fs::write(&io, "prima").unwrap();
        assert!(!scambia(&io, &nuovo) && fs::read(&io).unwrap() == b"prima" && !vecchio(&io).exists());
        fs::write(&nuovo, "dopo").unwrap();
        assert!(scambia(&io, &nuovo) && fs::read(&io).unwrap() == b"dopo" && vecchio(&io).exists());
        rimetti(&io);
        assert!(fs::read(&io).unwrap() == b"prima" && !vecchio(&io).exists());
        fs::remove_dir_all(&d).unwrap();
    }
}
