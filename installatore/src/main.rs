//! Installatore da doppio clic: mette la mod in una cartella sua, accanto a quella di Daybreak se c'e', col programma che la avvia.
//! Non tocca il gioco ne' altre mod, e non serve installare altro.
mod apri;
mod novita;
use std::{collections::BTreeSet, fs, io::{self, Write}, path::{Path, PathBuf}};

/// (dove, dati, si sostituisce se c'e' gia'). Le .dll, il .dat, il .bin e l'.exe sono compressi da build.rs.
const FILE: [(&str, &[u8], bool); 13] = [
    ("skin/dll/skin_personalizzate.dll", include_bytes!(concat!(env!("OUT_DIR"), "/skin_personalizzate.lzms")), true),
    // il programma che avvia il gioco (gioca/) e la libreria che ci mette dentro (avvio/)
    ("skin/dll/avvio.dll", include_bytes!(concat!(env!("OUT_DIR"), "/avvio.lzms")), true),
    (GIOCA, include_bytes!(concat!(env!("OUT_DIR"), "/gioca.lzms")), true),
    // da questo il launcher prepara boss e armi in piu' con la copia di Daybreak di chi gioca: differenze e impronte, non i file
    ("skin/boss_e_armi.dat", include_bytes!(concat!(env!("OUT_DIR"), "/boss_e_armi.lzms")), true),
    ("skin/dll/skin_nuove.txt", include_bytes!("../dati/skin_nuove.txt"), false),
    ("skin/mod/menu/01_071_SkinEditor.gfx", include_bytes!("../dati/01_071_SkinEditor.gfx"), true),
    ("skin/mod/parts/METTI QUI LE SKIN.txt", include_bytes!("../dati/METTI QUI LE SKIN.txt"), false),
    // la schermata del titolo (strumenti/crea_intro.py)
    ("skin/dll/intro.bin", include_bytes!(concat!(env!("OUT_DIR"), "/intro.lzms")), true),
    ("skin/mod/menu/05_000_title.gfx", include_bytes!("../dati/intro/05_000_title.gfx"), true),
    ("skin/mod/menu/05_001_title_logo.gfx", include_bytes!("../dati/intro/05_001_title_logo.gfx"), true),
    ("skin/mod/menu/01_common_h.sblytbnd.dcx", include_bytes!("../dati/intro/01_common_h.sblytbnd.dcx"), true),
    ("skin/mod/menu/01_common_l.sblytbnd.dcx", include_bytes!("../dati/intro/01_common_l.sblytbnd.dcx"), true),
    // senza questo il bottone Arena non compare
    ("arena/catalogo.json", include_bytes!("../../arena/catalogo.json"), true),
];
/// Arena, Boss Rush e Torre: fatti dai file originali del gioco (strumenti/crea_salto_arena.py, crea_boss_rush.py, crea_torre.py).
const SALTO: [(&str, &[u8]); 43] = [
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
    // la statua del drago nel campo di prova: da li' si parte come dal tavolo della Tavola Rotonda (strumenti/statua)
    ("skin/mod/map/mapstudio/m10_00_00_00.msb.dcx", include_bytes!("../dati/statua/m10_00_00_00.msb.dcx")),
    ("skin/mod/asset/aeg/aeg574/aeg574_653.geombnd.dcx", include_bytes!("../dati/statua/aeg574_653.geombnd.dcx")),
    ("skin/mod/asset/aeg/aeg574/aeg574_653_h.geomhkxbnd.dcx", include_bytes!("../dati/statua/aeg574_653_h.geomhkxbnd.dcx")),
    ("skin/mod/asset/aeg/aeg574/aeg574_653_l.geomhkxbnd.dcx", include_bytes!("../dati/statua/aeg574_653_l.geomhkxbnd.dcx")),
    ("skin/mod/asset/aet/aet574/aet574_653.tpf.dcx", include_bytes!("../dati/statua/aet574_653.tpf.dcx")),
    ("skin/mod/asset/aet/aet574/aet574_653_l.tpf.dcx", include_bytes!("../dati/statua/aet574_653_l.tpf.dcx")),
    ("skin/mod/asset/aet/aet574/aet574_654.tpf.dcx", include_bytes!("../dati/statua/aet574_654.tpf.dcx")),
    ("skin/mod/asset/aet/aet574/aet574_654_l.tpf.dcx", include_bytes!("../dati/statua/aet574_654_l.tpf.dcx")),
    // il cielo della Tavola Rotonda: le tre immagini di quello del gioco rifatte al tramonto (strumenti/statua/cielo.py)
    ("skin/mod/asset/aet/aet596/aet596_530.tpf.dcx", include_bytes!("../dati/cielo/aet596_530.tpf.dcx")),
    ("skin/mod/asset/aet/aet596/aet596_530_l.tpf.dcx", include_bytes!("../dati/cielo/aet596_530_l.tpf.dcx")),
    ("skin/mod/asset/aet/aet596/aet596_531.tpf.dcx", include_bytes!("../dati/cielo/aet596_531.tpf.dcx")),
    ("skin/mod/asset/aet/aet596/aet596_531_l.tpf.dcx", include_bytes!("../dati/cielo/aet596_531_l.tpf.dcx")),
    ("skin/mod/asset/aet/aet596/aet596_533.tpf.dcx", include_bytes!("../dati/cielo/aet596_533.tpf.dcx")),
    ("skin/mod/asset/aet/aet596/aet596_533_l.tpf.dcx", include_bytes!("../dati/cielo/aet596_533_l.tpf.dcx")),
    // per ultimo: la mod accende il motore solo se trova questo
    ("skin/mod/event/m12_00_00_00.emevd.dcx", include_bytes!("../dati/salto/m12_00_00_00.emevd.dcx")),
];
/// Server di Church Guard (https://www.nexusmods.com/eldenringnightreign/mods/505): il suo file non e' nostro, quindi non e' qui dentro.
const GIOCA: &str = "Colourful Ascension.exe";
/// Il nome fino alla 2.0.2.
const GIOCA_PRIMA: &str = "Gioca.exe";
const SERVER: &str = "server/cl_server_redirector.dll";
const SERVER_INI: &str = "[cl_server_redirector]
CL_SERVER_URL=https://nightreign.fs-emu.net
;il nostro gruppo: si incontra solo chi ha scritto lo stesso nome
CL_CUSTOM_SHARD_NAME=ColourAscension
;il salvataggio a parte lo sceglie gia' la mod
CL_USE_ALT_SAVE=false
";
const SALVATAGGIO: &str = "NR0000.ca2";
/// La riserva, per chi vuole Seamless: il resto parte dal collegamento.
const SEAMLESS: &str = "@echo off\nstart \"\" \"%~dp0Colourful Ascension.exe\" --seamless\n";
const LEGGIMI: &str = "COLOURFUL ASCENSION

Per giocare: il collegamento \"Colourful Ascension\" sul desktop, oppure Colourful Ascension.exe in questa cartella.
Si apre il launcher: Gioca, Aggiorna, Aggiungi boss e armi, Log. Si usa con mouse, rotella, tastiera e controller.
Avvia con Seamless.bat e' la riserva, se il server va giu': serve Seamless Co-op, con la cartella SeamlessCoop dentro \"seamless\".

- Serve solo il gioco su Steam.
- Per giocare con gli altri serve il file di Church Guard, cl_server_redirector.dll, in \"server\":
  https://www.nexusmods.com/eldenringnightreign/mods/505
  Senza, si gioca da soli.
- \"Aggiungi boss e armi\" mette i boss e le armi di Elden Ring. I file li prende dalla tua copia di Daybreak 2.1.9 Hotfix-1,
  una volta sola: dopo Daybreak si puo' cancellare. Servono 2,5 GB liberi. Per giocare insieme li devono avere accesi tutti.
- Il salvataggio e' a parte (NR0000.ca2): quello del gioco e quello di Daybreak non vengono toccati.
- Se non parte, premi Log: c'e' scritto perche'. Se sparisce un file, guarda se l'ha tolto l'antivirus.
- Per toglierla basta cancellare questa cartella e i collegamenti.

avvio.dll usa parti di me3 di garyttierney (https://github.com/garyttierney/me3), licenza MIT: skin/dll/LICENZA-me3-MIT.txt
";
/// Gli avvii della 2.0.0, che passavano da me3. Si tolgono solo se sono quelli scritti dall'installatore.
fn togli_vecchi(d: &Path) {
    for (f, suo) in [("Colourful Ascension.me3", "Lo riscrive l'installatore"), ("Colourful Ascension + Seamless.me3", "Lo riscrive l'installatore"), ("Avvia.bat", "garyttierney\\me3")] {
        if fs::read_to_string(d.join(f)).is_ok_and(|t| t.contains(suo)) {
            let _ = fs::remove_file(d.join(f));
        }
    }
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
/// L'installatore ha lo stesso nome del programma: se e' stato messo proprio nella cartella della mod, si sposta e gli lascia il posto.
fn fatti_da_parte(p: &Path) {
    let vero = |x: &Path| x.canonicalize().ok();
    if let (Some(io), Some(li)) = (std::env::current_exe().ok().as_deref().and_then(vero), vero(p)) {
        if io == li {
            let _ = fs::rename(p, p.with_file_name("Installa Colourful Ascension.exe"));
        }
    }
}
/// Il launcher o la sua console possono essere aperti: un exe in uso non si sovrascrive, ma si puo' rinominare. Quello vecchio se ne
/// va alla volta dopo.
fn via_dal_posto(p: &Path) {
    let prima = p.with_extension("prima");
    let _ = fs::remove_file(&prima);
    if p.is_file() && fs::rename(p, &prima).is_ok() {
        let _ = fs::remove_file(&prima);
    }
}
/// Mette tutto nella cartella. `true`: c'e' anche il server.
fn installa(d: &Path) -> Result<bool, String> {
    let male = |p: &Path, e: io::Error| format!("non riesco a scrivere {}: {e}", p.display());
    let metti = |dove: &str, dati: &[u8]| {
        let p = d.join(dove);
        scrivi(&p, dati).map_err(|e| male(&p, e))
    };
    fatti_da_parte(&d.join(GIOCA));
    // prima la libreria: se il gioco e' aperto ci si ferma qui
    for (dove, dati, sopra) in FILE {
        if sopra || !d.join(dove).exists() {
            if [".dll", ".dat", ".bin"].iter().any(|x| dove.ends_with(x)) || dove == GIOCA {
                let dati = apri::apri(dati).ok_or("questo installatore e' rovinato: riscaricalo")?;
                if dove == GIOCA {
                    via_dal_posto(&d.join(dove));
                }
                metti(dove, &dati)?;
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
    metti("Avvia con Seamless.bat", &testo(SEAMLESS))?;
    metti("skin/dll/LICENZA-me3-MIT.txt", include_bytes!("../avvio/LICENZA-me3-MIT.txt"))?;
    metti("LEGGIMI.txt", &testo(LEGGIMI))?;
    // chi ha cambiato gruppo o server tiene il suo
    if !d.join("server/cl_server_redirector.ini").exists() {
        metti("server/cl_server_redirector.ini", &testo(SERVER_INI))?;
    }
    togli_vecchi(d);
    let _ = fs::remove_file(d.join(GIOCA_PRIMA));
    Ok(server)
}
/// Cartelle dei salvataggi del gioco, una per account, dove il nostro non c'e' ancora e quello del gioco si'.
fn senza_salvataggio(nightreign: &Path) -> Vec<PathBuf> {
    fs::read_dir(nightreign).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| p.join("NR0000.sl2").is_file() && !p.join(SALVATAGGIO).exists()).collect()
}
/// Collegamenti sul desktop e nel menu Start: li fa il programma della mod, che controlla che ci siano.
fn collegamento(d: &Path) -> bool {
    std::process::Command::new(d.join(GIOCA)).arg("--collegamento").status().is_ok_and(|r| r.success())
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
/// Dove si ricorda l'ultima installazione, per aggiornarla al suo posto.
fn ricordo() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Colourful Ascension/cartella.txt")
}
/// Quella data; se no quella di prima (`note`); se no accanto a Daybreak; se no nella cartella dell'utente, che e' l'ultima di `note`.
fn dove(arg: Option<&Path>, note: &[PathBuf], daybreak: Option<&Path>) -> PathBuf {
    arg.filter(|p| p.is_dir() && !e_daybreak(p)).map(Path::to_path_buf)
        .or_else(|| note.iter().find(|p| p.join("skin/dll/skin_personalizzate.dll").is_file()).cloned())
        .or_else(|| daybreak.and_then(Path::parent).map(|p| p.join("Colourful Ascension")))
        .unwrap_or_else(|| note.last().cloned().unwrap_or_default())
}
/// Le cartelle di Daybreak, quella usata per ultima davanti: dai collegamenti, o guardando nei dischi.
fn cerca_daybreak(arg: Option<&Path>) -> Vec<PathBuf> {
    println!("Cerco la cartella di Daybreak: la mod va li' accanto, e da li' prendo il file del server e i tuoi colori...");
    let mut v: Vec<PathBuf> = arg.filter(|p| e_daybreak(p)).map(Path::to_path_buf).into_iter().chain(dai_collegamenti()).collect();
    if v.is_empty() {
        println!("Non e' nei collegamenti: guardo nei dischi, puo' volerci un minuto...");
        v = nei_dischi().into_iter().collect();
    }
    let usata = |p: &PathBuf| fs::metadata(p.join("Italiano e reliquie/skin/dll/skin_colori.txt")).and_then(|m| m.modified()).ok();
    v.sort_by_key(|p| std::cmp::Reverse(usata(p)));
    v
}
/// La prima volta: il file del server e le cose di prima si prendono da Daybreak, se c'e'; se no il file lo si chiede.
fn prima_volta(d: &Path, v: &[PathBuf]) {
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
    let arg = arg.as_deref().map(Path::new);
    let casa = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_else(|| "C:\\".into())).join("Colourful Ascension");
    let note: Vec<PathBuf> = fs::read_to_string(ricordo()).ok().map(|t| PathBuf::from(t.trim())).into_iter().chain([casa]).collect();
    // se si sa gia' dove va e il server c'e', non si cerca niente
    let gia = dove(arg, &note, None);
    let v = if gia.join(SERVER).is_file() { vec![] } else { cerca_daybreak(arg) };
    let d = dove(arg, &note, v.first().map(PathBuf::as_path));
    println!("Cartella: {}", d.display());
    if !d.join(SERVER).is_file() {
        prima_volta(&d, &v);
    }
    loop {
        match installa(&d) {
            Ok(server) => {
                let _ = scrivi(&ricordo(), d.to_string_lossy().as_bytes());
                // prima delle domande: chi chiude la finestra qui ha gia' tutto
                if collegamento(&d) {
                    println!("\nFATTO. Per giocare: il collegamento \"Colourful Ascension\" sul desktop.");
                } else {
                    println!("\nFATTO, ma Windows non mi fa creare il collegamento. Ti apro la cartella: per giocare c'e' Colourful Ascension.exe.");
                    let _ = std::process::Command::new("explorer").arg(&d).spawn();
                }
                if !server {
                    println!("Senza il file del server si gioca da soli. Come metterlo e' scritto in LEGGIMI.txt.");
                }
                println!("\nNel gioco: specchio > Cambia aspetto > 2 per i colori, F6 (RT con il controller) nel menu delle reliquie per modificarle.");
                salvataggi();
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
    fn nel_collegamento() {
        let t = "xx\"C:\\Giochi\\Città\\Daybreak.me3\"";
        let d: Vec<u8> = [7u8].into_iter().chain(t.encode_utf16().flat_map(|x| x.to_le_bytes())).collect();
        assert!(dal_collegamento(&d).contains(&PathBuf::from("C:\\Giochi\\Città\\Daybreak.me3")));
    }
    /// Fa da launcher aperto in `installazione`.
    #[test]
    #[ignore]
    fn aspetta_un_po() {
        std::thread::sleep(std::time::Duration::from_secs(20));
    }
    #[test]
    fn installazione() {
        let (d, day) = (cartella("nuova"), cartella("daybreak"));
        // senza server si resta da soli
        assert!(!installa(&d).unwrap());
        for (dove, _, _) in FILE {
            let vero = Path::new("dati").join(if dove == GIOCA { "gioca.exe".as_ref() } else { Path::new(dove).file_name().unwrap() });
            assert!(fs::read(d.join(dove)).unwrap() == [vero.clone(), Path::new("dati/intro").join(vero.file_name().unwrap()), Path::new("../arena").join(vero.file_name().unwrap())].iter().find_map(|p| fs::read(p).ok()).unwrap(), "{dove}");
        }
        // con il launcher aperto si aggiorna lo stesso
        fs::copy(std::env::current_exe().unwrap(), d.join(GIOCA)).unwrap();
        let mut aperto = std::process::Command::new(d.join(GIOCA)).args(["aspetta_un_po", "--ignored"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(fs::write(d.join(GIOCA), b"x").is_err() && aperto.try_wait().unwrap().is_none());
        installa(&d).unwrap();
        assert!(fs::read(d.join(GIOCA)).unwrap() == fs::read("dati/gioca.exe").unwrap());
        aperto.kill().unwrap();
        aperto.wait().unwrap();
        installa(&d).unwrap();
        assert!(!d.join("Colourful Ascension.prima").exists());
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
        // gli avvii della 2.0.0 se ne vanno, un profilo fatto a mano resta
        for (f, x) in [("Colourful Ascension.me3", "# Colourful Ascension. Lo riscrive l'installatore."), ("Avvia.bat", "%LOCALAPPDATA%\\Programs\\garyttierney\\me3\\bin"), ("Colourful Ascension + Seamless.me3", "mio")] {
            scrivi(&d.join(f), x.as_bytes()).unwrap();
        }
        scrivi(&d.join(GIOCA_PRIMA), b"vecchio").unwrap();
        assert!(installa(&d).unwrap());
        assert!(!d.join(GIOCA_PRIMA).exists() && d.join(GIOCA).is_file());
        assert!(!d.join("Colourful Ascension.me3").exists() && !d.join("Avvia.bat").exists() && d.join("Colourful Ascension + Seamless.me3").exists());
        assert!(fs::read(d.join("server/cl_server_redirector.ini")).unwrap() == b"mio" && fs::read(d.join("skin/dll/skin_colori.txt")).unwrap() == b"colori");
        assert!(fs::read_to_string(d.join("Avvia con Seamless.bat")).unwrap().contains("Colourful Ascension.exe\" --seamless\r\n"));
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
        let casa = mia.join("casa");
        let note = [mia.join("prima"), casa.clone()];
        assert_eq!(dove(Some(&mia), &note, Some(&day)), mia);
        // la prima volta accanto a Daybreak, senza Daybreak nella cartella dell'utente
        assert_eq!(dove(Some(&day), &note, Some(&day)), day.with_file_name("Colourful Ascension"));
        assert!(dove(None, &note, None) == casa && dove(Some("Z:\\non c'e'".as_ref()), &note, None) == casa);
        // dopo, sempre al suo posto
        scrivi(&casa.join("skin/dll/skin_personalizzate.dll"), b"x").unwrap();
        assert_eq!(dove(Some(&day), &note, Some(&day)), casa);
        scrivi(&note[0].join("skin/dll/skin_personalizzate.dll"), b"x").unwrap();
        assert_eq!(dove(None, &note, Some(&day)), note[0]);
        [mia, day].iter().for_each(|x| fs::remove_dir_all(x).unwrap());
    }
}
