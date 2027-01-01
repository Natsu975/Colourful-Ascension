//! Installatore da doppio clic: mette la mod in una cartella sua, coi profili .me3 per avviarla. Non tocca il gioco ne' altre mod.
mod apri;
mod novita;
use std::{collections::BTreeSet, fs, io::{self, Write}, path::{Path, PathBuf}};

/// (dove, dati, si sostituisce se c'e' gia'). La .dll e' compressa da build.rs.
const FILE: [(&str, &[u8], bool); 5] = [
    ("skin/dll/skin_personalizzate.dll", include_bytes!(concat!(env!("OUT_DIR"), "/skin_personalizzate.lzms")), true),
    ("skin/dll/skin_nuove.txt", include_bytes!("../dati/skin_nuove.txt"), false),
    ("skin/mod/menu/01_071_SkinEditor.gfx", include_bytes!("../dati/01_071_SkinEditor.gfx"), true),
    ("skin/mod/parts/METTI QUI LE SKIN.txt", include_bytes!("../dati/METTI QUI LE SKIN.txt"), false),
    // senza questo il bottone Arena non compare
    ("arena/catalogo.json", include_bytes!("../../arena/catalogo.json"), true),
];
/// Arena, Boss Rush e Torre: fatti dai file originali del gioco (strumenti/crea_salto_arena.py, crea_boss_rush.py, crea_torre.py).
const SALTO: [(&str, &[u8]); 29] = [
    ("skin/mod/event/common.emevd.dcx", include_bytes!("../dati/salto/common.emevd.dcx")),
    ("skin/mod/event/m13_20_00_00.emevd.dcx", include_bytes!("../dati/salto/m13_20_00_00.emevd.dcx")),
    ("skin/mod/map/mapstudio/m13_20_00_00.msb.dcx", include_bytes!("../dati/salto/m13_20_00_00.msb.dcx")),
    // da questi la mod prepara ogni partita: Colosseo con un boss, e Boss Rush
    ("arena/colosseo/solo/m13_20_00_00.emevd.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.emevd.dcx")),
    ("arena/colosseo/solo/m13_20_00_00.msb.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.msb.dcx")),
    ("arena/colosseo/rush/m13_20_00_00.emevd.dcx", include_bytes!("../dati/colosseo/rush/m13_20_00_00.emevd.dcx")),
    ("arena/colosseo/rush/m13_20_00_00.msb.dcx", include_bytes!("../dati/colosseo/rush/m13_20_00_00.msb.dcx")),
    // la torre, e su cosa camminano i boss e i muri invisibili: per lei i suoi, per il Colosseo quelli del gioco
    ("arena/colosseo/torre/m13_20_00_00.emevd.dcx", include_bytes!("../dati/colosseo/torre/m13_20_00_00.emevd.dcx")),
    ("arena/colosseo/torre/m13_20_00_00.msb.dcx", include_bytes!("../dati/colosseo/torre/m13_20_00_00.msb.dcx")),
    ("arena/colosseo/torre/m13_20_00_00.nva.dcx", include_bytes!("../dati/colosseo/torre/m13_20_00_00.nva.dcx")),
    ("arena/colosseo/torre/m13_20_00_00.nvmhktbnd.dcx", include_bytes!("../dati/colosseo/torre/m13_20_00_00.nvmhktbnd.dcx")),
    ("arena/colosseo/torre/h13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/torre/h13_20_00_00.hkxbhd")),
    ("arena/colosseo/torre/l13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/torre/l13_20_00_00.hkxbhd")),
    ("arena/colosseo/torre/m13_20_00_00_0000.btl.dcx", include_bytes!("../dati/colosseo/torre/m13_20_00_00_0000.btl.dcx")),
    ("arena/colosseo/solo/m13_20_00_00_0000.btl.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00_0000.btl.dcx")),
    ("arena/colosseo/torre/m13_20_0000.gparam.dcx", include_bytes!("../dati/colosseo/torre/m13_20_0000.gparam.dcx")),
    ("arena/colosseo/solo/m13_20_0000.gparam.dcx", include_bytes!("../dati/colosseo/solo/m13_20_0000.gparam.dcx")),
    ("arena/colosseo/solo/m13_20_00_00.nva.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.nva.dcx")),
    ("arena/colosseo/solo/m13_20_00_00.nvmhktbnd.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.nvmhktbnd.dcx")),
    ("arena/colosseo/solo/h13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/solo/h13_20_00_00.hkxbhd")),
    ("arena/colosseo/solo/l13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/solo/l13_20_00_00.hkxbhd")),
    // devono esserci gia' all'avvio, o cambiarli non serve
    ("skin/mod/map/m13/m13_20_00_00/m13_20_00_00.nva.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.nva.dcx")),
    ("skin/mod/map/m13/m13_20_00_00/m13_20_00_00.nvmhktbnd.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00.nvmhktbnd.dcx")),
    ("skin/mod/map/m13/m13_20_00_00/h13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/solo/h13_20_00_00.hkxbhd")),
    ("skin/mod/map/m13/m13_20_00_00/l13_20_00_00.hkxbhd", include_bytes!("../dati/colosseo/solo/l13_20_00_00.hkxbhd")),
    ("skin/mod/map/m13/m13_20_00_00/m13_20_00_00_0000.btl.dcx", include_bytes!("../dati/colosseo/solo/m13_20_00_00_0000.btl.dcx")),
    ("skin/mod/param/drawparam/m13_20_0000.gparam.dcx", include_bytes!("../dati/colosseo/solo/m13_20_0000.gparam.dcx")),
    // dialoghi sempre caricati, piu' il mercante del Boss Rush
    ("skin/mod/script/talk/m00_00_00_00.talkesdbnd.dcx", include_bytes!("../dati/colosseo/m00_00_00_00.talkesdbnd.dcx")),
    // per ultimo: la mod accende il motore solo se trova questo
    ("skin/mod/event/m12_00_00_00.emevd.dcx", include_bytes!("../dati/salto/m12_00_00_00.emevd.dcx")),
];
/// Server di Church Guard (https://www.nexusmods.com/eldenringnightreign/mods/505): il suo file non e' nostro, quindi non e' qui dentro.
const SERVER: &str = "server/cl_server_redirector.dll";
const SERVER_INI: &str = "[cl_server_redirector]
CL_SERVER_URL=https://nightreign.fs-emu.net
;il nostro gruppo: si incontra solo chi ha scritto lo stesso nome
CL_CUSTOM_SHARD_NAME=ColourAscension
;il salvataggio a parte lo sceglie gia' il profilo .me3
CL_USE_ALT_SAVE=false
";
const SALVATAGGIO: &str = "NR0000.ca2";
const AVVIA: &str = "@echo off
set \"ME3=%LOCALAPPDATA%\\Programs\\garyttierney\\me3\\bin\\me3.exe\"
if not exist \"%ME3%\" (
  echo Manca me3: scaricalo da https://github.com/garyttierney/me3/releases, installalo e riprova.
  pause
  exit /b 1
)
\"%ME3%\" launch --auto-detect -p \"%~dp0PROFILO\"
if errorlevel 1 pause
";
const LEGGIMI: &str = "COLOURFUL ASCENSION

Avvia.bat                fa partire il gioco con la mod. Lo stesso fa il collegamento sul desktop.
Avvia con Seamless.bat   la riserva, se il server va giu': serve Seamless Co-op, con la cartella SeamlessCoop dentro \"seamless\".

- Serve me3: https://github.com/garyttierney/me3/releases
- Per giocare con gli altri serve il file di Church Guard, cl_server_redirector.dll, in \"server\":
  https://www.nexusmods.com/eldenringnightreign/mods/505
  Messo il file, riapri l'installatore. Senza, si gioca da soli.
- Il salvataggio e' a parte (NR0000.ca2): quello del gioco e quello di Daybreak non vengono toccati.
- Per toglierla basta cancellare questa cartella e il collegamento sul desktop.
";
/// Con che cosa si gioca in gruppo.
#[derive(Clone, Copy, PartialEq)]
enum Rete {
    Server,
    Seamless,
    Nessuna,
}
/// Il profilo per me3. Senza server non si va mai in linea: finirebbe su quello ufficiale.
fn profilo(rete: Rete) -> String {
    let (cima, suo) = match rete {
        Rete::Server => ("start_online = true\n", "[[natives]]\npath = 'server/cl_server_redirector.dll'\nload_early = true\n\n"),
        Rete::Seamless => ("savefile_exts = [\"co2\"]\nstart_online = false\n", "[[natives]]\npath = 'seamless/SeamlessCoop/nrsc.dll'\nload_early = true\n\n"),
        Rete::Nessuna => ("start_online = false\n", ""),
    };
    format!("# Colourful Ascension. Lo riscrive l'installatore.\nprofileVersion = \"v1\"\nsavefile = \"{SALVATAGGIO}\"\n{cima}disable_arxan = true\n
[[supports]]\ngame = \"nightreign\"\n\n{suo}[[natives]]\npath = 'skin/dll/skin_personalizzate.dll'\nload_early = true\ninitializer = {{ function = \"skin_init\" }}\n
[[packages]]\nid = 'colourful-ascension'\npath = 'skin/mod'\n")
}
/// Una cartella di Daybreak: serve solo a prendere il file del server e le cose fatte con la mod di prima. Non si tocca.
fn e_daybreak(d: &Path) -> bool {
    d.join("dll/ServerRedirector/cl_server_redirector.dll").is_file()
}
/// Percorsi .me3 scritti dentro un collegamento di Windows (testo a uno o due byte).
fn dal_collegamento(d: &[u8]) -> Vec<PathBuf> {
    let due = |da: usize| -> String { String::from_utf16_lossy(&d[da.min(d.len())..].chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect::<Vec<_>>()) };
    let mut r = vec![];
    for t in [due(0), due(1), d.iter().map(|x| *x as char).collect()] {
        let b = t.to_lowercase();
        // stessa lunghezza solo se il minuscolo non cambia i byte
        if b.len() != t.len() {
            continue;
        }
        for (i, _) in b.match_indices(".me3") {
            if let Some(due_punti) = t[..i].rfind(":\\").filter(|x| *x > 0 && t.is_char_boundary(x - 1)) {
                r.push(PathBuf::from(&t[due_punti - 1..i + 4]));
            }
        }
    }
    r
}
fn dai_collegamenti() -> BTreeSet<PathBuf> {
    let v = |k: &str| std::env::var(k).map(PathBuf::from).unwrap_or_default();
    let (casa, roaming) = (v("USERPROFILE"), v("APPDATA"));
    let mut da: Vec<PathBuf> = vec![casa.join("Desktop"), casa.join("OneDrive/Desktop"), v("PUBLIC").join("Desktop"), roaming.join("Microsoft/Windows/Start Menu"), roaming.join("Microsoft/Internet Explorer/Quick Launch"), roaming.join("Microsoft/Windows/Recent")];
    let mut r = BTreeSet::new();
    while let Some(d) = da.pop() {
        for x in fs::read_dir(d).into_iter().flatten().flatten() {
            let p = x.path();
            if x.file_type().is_ok_and(|t| t.is_dir()) {
                da.push(p);
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
                r.extend(dal_collegamento(&fs::read(&p).unwrap_or_default()).iter().filter_map(|m| m.parent()).filter(|c| e_daybreak(c)).map(Path::to_path_buf));
            }
        }
    }
    r
}
fn nei_dischi() -> BTreeSet<PathBuf> {
    let mut da: Vec<(PathBuf, u32)> = ('C'..='Z').map(|c| (PathBuf::from(format!("{c}:\\")), 0)).collect();
    let mut r = BTreeSet::new();
    while let Some((d, n)) = da.pop() {
        if e_daybreak(&d) {
            r.insert(d);
            continue;
        }
        for x in fs::read_dir(&d).into_iter().flatten().flatten().filter(|x| n < 10 && x.file_type().is_ok_and(|t| t.is_dir())) {
            let nome = x.file_name().to_string_lossy().to_lowercase();
            if !nome.starts_with('$') && !["windows", "programdata", "system volume information", "node_modules", ".git", "winsxs"].contains(&nome.as_str()) {
                da.push((x.path(), n + 1));
            }
        }
    }
    r
}
/// Scrive accanto e poi scambia: un errore a meta' non lascia file rotti.
fn scrivi(p: &Path, d: &[u8]) -> io::Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let t = p.with_extension("nuovo");
    fs::write(&t, d)?;
    fs::rename(&t, p).inspect_err(|_| drop(fs::remove_file(&t)))
}
/// Quello che uno si e' fatto con la versione per Daybreak: colori, preset, skin aggiunte, punti e scelte dell'arena. Si copia solo
/// quello che qui manca ancora.
fn porta(da: &Path, a: &Path) -> io::Result<usize> {
    const MIEI: [&str; 6] = ["skin/dll/skin_colori.txt", "skin/dll/skin_preset.txt", "skin/dll/skin_nuove.txt", "arena/penombra.json", "arena/gia_visti.txt", "arena/scelta.json"];
    let da = da.join("Italiano e reliquie");
    let skin = fs::read_dir(da.join("skin/mod/parts")).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dcx")))
        .filter_map(|p| Some(format!("skin/mod/parts/{}", p.file_name()?.to_str()?)));
    let mut n = 0;
    for f in MIEI.iter().map(|x| x.to_string()).chain(skin) {
        let (x, y) = (da.join(&f), a.join(&f));
        if x.is_file() && !y.exists() {
            scrivi(&y, &fs::read(x)?)?;
            n += 1;
        }
    }
    Ok(n)
}
/// Mette tutto nella cartella. `true`: c'e' anche il server.
fn installa(d: &Path) -> Result<bool, String> {
    let male = |p: &Path, e: io::Error| format!("non riesco a scrivere {}: {e}", p.display());
    let metti = |dove: &str, dati: &[u8]| {
        let p = d.join(dove);
        scrivi(&p, dati).map_err(|e| male(&p, e))
    };
    // prima la libreria: se il gioco e' aperto ci si ferma qui
    for (dove, dati, sopra) in FILE {
        if sopra || !d.join(dove).exists() {
            if dove.ends_with(".dll") {
                metti(dove, &apri::apri(dati).ok_or("questo installatore e' rovinato: riscaricalo")?)?;
            } else {
                metti(dove, dati)?;
            }
        }
    }
    for (dove, dati) in SALTO {
        metti(dove, dati)?;
    }
    let server = d.join(SERVER).is_file();
    let testo = |t: &str| t.replace('\n', "\r\n").into_bytes();
    let (normale, riserva) = ("Colourful Ascension.me3", "Colourful Ascension + Seamless.me3");
    metti(normale, &testo(&profilo(if server { Rete::Server } else { Rete::Nessuna })))?;
    metti(riserva, &testo(&profilo(Rete::Seamless)))?;
    metti("Avvia.bat", &testo(&AVVIA.replace("PROFILO", normale)))?;
    metti("Avvia con Seamless.bat", &testo(&AVVIA.replace("PROFILO", riserva)))?;
    metti("LEGGIMI.txt", &testo(LEGGIMI))?;
    // chi ha cambiato gruppo o server tiene il suo
    if !d.join("server/cl_server_redirector.ini").exists() {
        metti("server/cl_server_redirector.ini", &testo(SERVER_INI))?;
    }
    Ok(server)
}
/// Cartelle dei salvataggi del gioco, una per account, dove il nostro non c'e' ancora e quello del gioco si'.
fn senza_salvataggio(nightreign: &Path) -> Vec<PathBuf> {
    fs::read_dir(nightreign).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| p.join("NR0000.sl2").is_file() && !p.join(SALVATAGGIO).exists()).collect()
}
/// Collegamento sul desktop, fatto da Windows. I percorsi passano dall'ambiente: un nome strano non diventa un comando.
fn collegamento(d: &Path) -> bool {
    const FAI: &str = "$s=New-Object -ComObject WScript.Shell;$l=$s.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Colourful Ascension.lnk'));$l.TargetPath=Join-Path $env:CA_DOVE 'Avvia.bat';$l.WorkingDirectory=$env:CA_DOVE;if($env:CA_ICONA){$l.IconLocation=$env:CA_ICONA};$l.Save()";
    let io = std::env::current_exe().unwrap_or_default();
    novita::di_windows("WindowsPowerShell\\v1.0\\powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", FAI]).env("CA_DOVE", d).env("CA_ICONA", io).output().is_ok_and(|r| r.status.success())
}
fn chiedi(t: &str) -> String {
    print!("{t}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().trim_matches('"').to_string()
}
fn si(t: &str) -> bool {
    !chiedi(t).to_lowercase().starts_with('n')
}
/// Dove va: nella cartella data, o in quella dell'utente.
fn dove(arg: Option<&str>) -> PathBuf {
    arg.map(PathBuf::from).filter(|p| p.is_dir() && !e_daybreak(p)).unwrap_or_else(|| PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_else(|| "C:\\".into())).join("Colourful Ascension"))
}
/// La prima volta: il file del server e le cose di prima si prendono da Daybreak, se c'e'; se no il file lo si chiede.
fn prima_volta(d: &Path, arg: Option<&Path>) {
    println!("Cerco il file del server di Church Guard e i colori che avevi gia'...");
    let mut v: Vec<PathBuf> = arg.filter(|p| e_daybreak(p)).map(Path::to_path_buf).into_iter().chain(dai_collegamenti()).collect();
    if v.is_empty() {
        println!("Non e' nei collegamenti: guardo nei dischi, puo' volerci un minuto...");
        v = nei_dischi().into_iter().collect();
    }
    let usata = |p: &PathBuf| fs::metadata(p.join("Italiano e reliquie/skin/dll/skin_colori.txt")).and_then(|m| m.modified()).ok();
    v.sort_by_key(|p| std::cmp::Reverse(usata(p)));
    if let Some(da) = v.first() {
        println!("Trovata la cartella di Daybreak (non la cambio): {}", da.display());
        match porta(da, d) {
            Ok(n) => println!("Portati {n} file tuoi: colori, preset, skin aggiunte e punti dell'arena."),
            Err(e) => println!("Non ho potuto portare tutti i tuoi colori: {e}"),
        }
    }
    let mut da = v.first().map(|p| p.join("dll/ServerRedirector/cl_server_redirector.dll"));
    if da.is_none() {
        println!("\nPer giocare con gli altri serve il file cl_server_redirector.dll di Church Guard:\nhttps://www.nexusmods.com/eldenringnightreign/mods/505");
        let t = chiedi("Trascinalo qui e premi Invio, oppure solo Invio per giocare da soli: ");
        da = Some(PathBuf::from(t)).filter(|p| p.is_file() && p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("cl_server_redirector.dll")));
    }
    if let Some(Err(e)) = da.map(|p| fs::read(p).and_then(|t| scrivi(&d.join(SERVER), &t))) {
        println!("Non ho potuto copiare il file del server: {e}");
    }
}
fn salvataggi() {
    let v = senza_salvataggio(&PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Nightreign"));
    if v.is_empty() || !si("\nLa mod usa un salvataggio a parte. Vuoi partire da una copia di quello del gioco originale?\nInvio per si', N per cominciare da zero: ") {
        return;
    }
    for p in v {
        // si copia e basta: l'originale resta dov'e'
        match fs::read(p.join("NR0000.sl2")).and_then(|t| scrivi(&p.join(SALVATAGGIO), &t)) {
            Ok(()) => println!("Copiato."),
            Err(e) => println!("Non ci sono riuscito: {e}"),
        }
    }
}
fn main() {
    println!("COLOURFUL ASCENSION {}\nSkin, reliquie e arena per Elden Ring Nightreign\n{}\n", novita::QUESTA, novita::SITO);
    let (fatto, arg): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| a == novita::FATTO);
    let arg = arg.into_iter().next();
    novita::pulisci();
    if fatto.is_empty() && novita::cerca(arg.as_deref()) {
        return;
    }
    let d = dove(arg.as_deref());
    println!("Cartella: {}", d.display());
    if !d.join(SERVER).is_file() {
        prima_volta(&d, arg.as_deref().map(Path::new));
    }
    loop {
        match installa(&d) {
            Ok(server) => {
                salvataggi();
                let sul_desktop = collegamento(&d);
                println!("\nFATTO. Per giocare: {}", if sul_desktop { "il collegamento \"Colourful Ascension\" sul desktop." } else { "Avvia.bat in quella cartella." });
                if !server {
                    println!("Senza il file del server si gioca da soli. Come metterlo e' scritto in LEGGIMI.txt.");
                }
                if !PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Programs/garyttierney/me3/bin/me3.exe").is_file() {
                    println!("Manca me3, che serve per avviarla: https://github.com/garyttierney/me3/releases");
                }
                println!("\nNel gioco: specchio > Cambia aspetto > 2 per i colori, F6 (RT con il controller) nel menu delle reliquie per modificarle.");
                break;
            }
            Err(e) => {
                println!("\nNon ci sono riuscito: {e}");
                if !chiedi("Se il gioco e' aperto chiudilo. Invio per riprovare, N per uscire: ").is_empty() {
                    break;
                }
            }
        }
    }
    chiedi("\nPremi Invio per chiudere.");
}

#[cfg(test)]
mod prove {
    use super::*;
    fn cartella(nome: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("prova-installatore-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn profili() {
        let [server, seamless, soli] = [Rete::Server, Rete::Seamless, Rete::Nessuna].map(profilo);
        assert!(server.contains("start_online = true") && server.contains("cl_server_redirector.dll") && !server.contains("nrsc.dll"));
        // mai in linea senza il server nostro, mai i due insieme
        assert!([&seamless, &soli].iter().all(|t| t.contains("start_online = false") && !t.contains("redirector")) && seamless.contains("nrsc.dll") && !soli.contains("nrsc.dll"));
        assert!([server, seamless, soli].iter().all(|t| t.contains("savefile = \"NR0000.ca2\"") && t.contains("function = \"skin_init\"") && !t.to_lowercase().contains("daybreak")));
    }
    #[test]
    fn nel_collegamento() {
        let t = "xx\"C:\\Giochi\\Città\\Daybreak.me3\"";
        let d: Vec<u8> = [7u8].into_iter().chain(t.encode_utf16().flat_map(|x| x.to_le_bytes())).collect();
        assert!(dal_collegamento(&d).contains(&PathBuf::from("C:\\Giochi\\Città\\Daybreak.me3")));
    }
    #[test]
    fn installazione() {
        let (d, day) = (cartella("nuova"), cartella("daybreak"));
        // senza server si resta da soli
        assert!(!installa(&d).unwrap());
        assert!(fs::read_to_string(d.join("Colourful Ascension.me3")).unwrap().contains("start_online = false"));
        for (dove, _, _) in FILE {
            let vero = Path::new("dati").join(Path::new(dove).file_name().unwrap());
            assert!(fs::read(d.join(dove)).unwrap() == fs::read(&vero).unwrap_or_else(|_| fs::read("../arena/catalogo.json").unwrap()), "{dove}");
        }
        assert!(SALTO.iter().all(|(dove, dati)| fs::read(d.join(dove)).unwrap() == *dati));
        // le cose fatte con la versione di prima arrivano, e quelle che ci sono gia' restano
        for (f, t) in [("skin/dll/skin_colori.txt", "colori"), ("skin/dll/skin_nuove.txt", "vecchie"), ("skin/mod/parts/bd_m_1.partsbnd.dcx", "skin"), ("skin/mod/parts/note.txt", "no")] {
            scrivi(&day.join("Italiano e reliquie").join(f), t.as_bytes()).unwrap();
        }
        assert_eq!(porta(&day, &d).unwrap(), 2);
        assert!(fs::read(d.join("skin/dll/skin_colori.txt")).unwrap() == b"colori" && fs::read(d.join("skin/dll/skin_nuove.txt")).unwrap() != b"vecchie" && !d.join("skin/mod/parts/note.txt").exists());
        // col server, e installando sopra: il gruppo scritto a mano e i colori restano
        scrivi(&d.join(SERVER), b"x").unwrap();
        scrivi(&d.join("server/cl_server_redirector.ini"), b"mio").unwrap();
        assert!(installa(&d).unwrap());
        assert!(fs::read_to_string(d.join("Colourful Ascension.me3")).unwrap().contains("start_online = true"));
        assert!(fs::read(d.join("server/cl_server_redirector.ini")).unwrap() == b"mio" && fs::read(d.join("skin/dll/skin_colori.txt")).unwrap() == b"colori");
        assert!(fs::read_to_string(d.join("Avvia.bat")).unwrap().contains("-p \"%~dp0Colourful Ascension.me3\"\r\n"));
        [d, day].iter().for_each(|x| fs::remove_dir_all(x).unwrap());
    }
    #[test]
    fn salvataggio_a_parte() {
        let d = cartella("salvataggi");
        for f in ["1/NR0000.sl2", "2/NR0000.sl2", "2/NR0000.ca2", "3/altro"] {
            scrivi(&d.join(f), b"x").unwrap();
        }
        // si propone solo a chi ha quello del gioco e non ha ancora il nostro
        assert_eq!(senza_salvataggio(&d), [d.join("1")]);
        assert!(senza_salvataggio(&d.join("non c'e'")).is_empty());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn cartella_giusta() {
        let (mia, day) = (cartella("mia"), cartella("vecchia"));
        scrivi(&day.join("dll/ServerRedirector/cl_server_redirector.dll"), b"x").unwrap();
        // l'aggiornamento della versione vecchia puo' passare la cartella di Daybreak: li' non si installa
        assert_eq!(dove(mia.to_str()), mia);
        assert!(dove(day.to_str()) == dove(None) && dove(Some("Z:\\non c'e'")) == dove(None) && dove(None).ends_with("Colourful Ascension"));
        [mia, day].iter().for_each(|x| fs::remove_dir_all(x).unwrap());
    }
}
