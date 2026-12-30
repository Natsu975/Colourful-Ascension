//! Installatore da doppio clic: trova Daybreak, copia la mod e la aggiunge al profilo .me3 gia' usato per giocare.
mod apri;
mod novita;
use std::{collections::BTreeSet, fs, io::{self, Write}, path::{Path, PathBuf}};

const CASA: &str = "Italiano e reliquie";
/// (dove, dati, si sostituisce se c'e' gia'). Le .dll sono compresse da build.rs.
const FILE: [(&str, &[u8], bool); 8] = [
    ("pannello_reliquie.dll", include_bytes!(concat!(env!("OUT_DIR"), "/pannello_reliquie.lzms")), true),
    ("skin/dll/skin_personalizzate.dll", include_bytes!(concat!(env!("OUT_DIR"), "/skin_personalizzate.lzms")), true),
    ("skin/dll/skin_nuove.txt", include_bytes!("../dati/skin_nuove.txt"), false),
    ("skin/mod/menu/01_071_SkinEditor.gfx", include_bytes!("../dati/01_071_SkinEditor.gfx"), true),
    ("skin/mod/parts/METTI QUI LE SKIN.txt", include_bytes!("../dati/METTI QUI LE SKIN.txt"), false),
    ("testi/msg/itait/item_dlc01.msgbnd.dcx", include_bytes!("../dati/item_dlc01.msgbnd.dcx"), true),
    ("testi/msg/itait/menu_dlc01.msgbnd.dcx", include_bytes!("../dati/menu_dlc01.msgbnd.dcx"), true),
    // senza questo il bottone Arena non compare
    ("arena/catalogo.json", include_bytes!("../../arena/catalogo.json"), true),
];
/// Salto al Colosseo comandato dal menu Arena: vale solo per la versione di Daybreak da cui e' stato fatto.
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
/// Impronta FNV-1a di mod/event/common.emevd.dcx di Daybreak 2.1.9 Hotfix-1.
const EVENTI_DAYBREAK: u64 = 0x5d60a5bef4e8e5cf;
const TITOLO: &str = "# Skin, reliquie e testi in italiano (aggiunti dall'installatore)";
const AGGIUNTA: &str = "[[packages]]
id = 'testi'
path = 'Italiano e reliquie/testi'
load_after = [{ id = 'daybreak', optional = false }]

[[natives]]
path = 'Italiano e reliquie/pannello_reliquie.dll'
optional = true

[[natives]]
path = 'Italiano e reliquie/skin/dll/skin_personalizzate.dll'
load_early = true
initializer = { function = \"skin_init\" }

[[packages]]
id = 'skin-personalizzate'
path = 'Italiano e reliquie/skin/mod'
load_after = [{ id = 'daybreak', optional = false }]
";

/// Profilo con la mod aggiunta. Toglie le versioni vecchie della mod; il resto, salvataggio compreso, non cambia.
fn aggiorna(testo: &str) -> Option<String> {
    let mut blocchi: Vec<Vec<&str>> = vec![vec![]];
    for r in testo.trim_start_matches('\u{feff}').lines() {
        if r.trim_start().starts_with('[') {
            blocchi.push(vec![]);
        }
        blocchi.last_mut().unwrap().push(r.trim_end());
    }
    let valore = |b: &[&str], k: &str| b.iter().find_map(|r| r.split_once('=').filter(|x| x.0.trim() == k).map(|x| x.1.trim().trim_matches(['\'', '"']).replace('\\', "/")));
    let (mut fuori, mut base) = (vec![], false);
    for mut b in blocchi {
        let p = valore(&b, "path").unwrap_or_default().to_lowercase();
        if ["skin_personalizzate.dll", "pannello_reliquie.dll", "skin-personalizzate", "italiano e reliquie"].iter().any(|x| p.contains(x)) {
            // restano solo i commenti che non parlano della mod
            b.retain(|r| r.starts_with('#') && !["# Colori delle skin", "# Modifica reliquie", "# Testi in italiano", TITOLO].contains(r));
        } else {
            b.retain(|r| !["# Colori delle skin", "# Modifica reliquie", "# Testi in italiano", TITOLO].contains(r));
            if b.first().is_some_and(|r| r.trim() == "[[packages]]") && p.trim_start_matches("./").trim_end_matches('/') == "mod" {
                match valore(&b, "id") {
                    None => b.insert(1, "id = 'daybreak'"),
                    Some(x) if x == "daybreak" => {}
                    Some(_) => return None,
                }
                base = true;
            }
        }
        while b.last().is_some_and(|r| r.is_empty()) {
            b.pop();
        }
        if !b.is_empty() {
            fuori.push(b.join("\n"));
        }
    }
    base.then(|| format!("{}\n\n{TITOLO}\n{AGGIUNTA}", fuori.join("\n\n")).replace('\n', "\r\n"))
}
fn e_daybreak(d: &Path) -> bool {
    d.join("dll/ServerRedirector/cl_server_redirector.dll").is_file() && d.join("mod/regulation.bin").is_file()
}
/// Profili che avviano Daybreak dalla sua cartella.
fn profili(d: &Path) -> Vec<PathBuf> {
    let mut r: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("me3")))
        .filter(|p| fs::read_to_string(p).is_ok_and(|t| t.to_lowercase().contains("cl_server_redirector.dll"))).collect();
    r.sort();
    r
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
fn impronta(d: &[u8]) -> u64 {
    d.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3))
}
/// Con un'altra versione di Daybreak i file del salto si tolgono: sostituirebbero i suoi eventi.
fn salto(d: &Path) -> Result<bool, (PathBuf, io::Error)> {
    let giusta = fs::read(d.join("mod/event/common.emevd.dcx")).is_ok_and(|t| impronta(&t) == EVENTI_DAYBREAK);
    for (dove, dati) in SALTO {
        let p = d.join(CASA).join(dove);
        let r = if giusta { scrivi(&p, dati) } else if p.exists() { fs::remove_file(&p) } else { Ok(()) };
        r.map_err(|e| (p, e))?;
    }
    Ok(giusta)
}
fn installa(d: &Path) -> Result<Vec<String>, String> {
    let da_fare: Vec<_> = profili(d).into_iter().filter_map(|p| Some((aggiorna(&fs::read_to_string(&p).ok()?)?, p))).collect();
    if da_fare.is_empty() {
        return Err("non trovo il profilo .me3 di Daybreak in questa cartella".into());
    }
    let male = |p: &Path, e: io::Error| format!("non riesco a scrivere {}: {e}", p.display());
    let mut file = vec![];
    for (dove, dati, sopra) in FILE {
        let dati = if dove.ends_with(".dll") { apri::apri(dati).ok_or("questo installatore e' rovinato: riscaricalo")? } else { dati.to_vec() };
        file.push((dove, dati, sopra));
    }
    // prima le librerie: se il gioco e' aperto ci si ferma qui, senza toccare i profili
    for (dove, dati, sopra) in file {
        let p = d.join(CASA).join(dove);
        if sopra || !p.exists() {
            scrivi(&p, &dati).map_err(|e| male(&p, e))?;
        }
    }
    if !salto(d).map_err(|(p, e)| male(&p, e))? {
        println!("Versione di Daybreak diversa dalla 2.1.9 Hotfix-1: il salto dell'arena non e' stato installato.");
    }
    let mut r = vec![];
    for (t, p) in da_fare {
        let copia = p.with_extension("me3.originale");
        if !copia.exists() {
            fs::copy(&p, &copia).map_err(|e| male(&copia, e))?;
        }
        scrivi(&p, t.as_bytes()).map_err(|e| male(&p, e))?;
        r.push(p.file_name().unwrap().to_string_lossy().into_owned());
    }
    Ok(r)
}
fn chiedi(t: &str) -> String {
    print!("{t}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().trim_matches('"').to_string()
}
fn scegli() -> Option<PathBuf> {
    println!("Cerco Daybreak...");
    let mut v = dai_collegamenti();
    if v.is_empty() {
        println!("Non e' nei collegamenti: guardo nei dischi, puo' volerci un minuto...");
        v = nei_dischi();
    }
    let v: Vec<_> = v.into_iter().collect();
    match v.len() {
        1 => return v.into_iter().next(),
        0 => println!("Non ho trovato la cartella di Daybreak."),
        _ => {
            println!("\nHo trovato piu' di una cartella di Daybreak:");
            v.iter().enumerate().for_each(|(i, p)| println!("  {}. {}", i + 1, p.display()));
            let n = chiedi("Scrivi il numero di quella che usi e premi Invio: ");
            return n.parse::<usize>().ok().and_then(|n| v.get(n.wrapping_sub(1)).cloned());
        }
    }
    let p = PathBuf::from(chiedi("Trascina qui la cartella di Daybreak e premi Invio: "));
    e_daybreak(&p).then_some(p)
}
fn main() {
    println!("COLOURFUL ASCENSION {}\nSkin, reliquie, arena e testi in italiano per Nightreign Daybreak\n{}\n", novita::QUESTA, novita::SITO);
    let (fatto, arg): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| a == novita::FATTO);
    let arg = arg.into_iter().next();
    if arg.as_deref() == Some("--cerca") {
        println!("collegamenti: {:?}", dai_collegamenti());
        println!("dischi: {:?}", nei_dischi());
        return;
    }
    novita::pulisci();
    if fatto.is_empty() && novita::cerca(arg.as_deref()) {
        return;
    }
    match arg.map(PathBuf::from).filter(|p| e_daybreak(p)).or_else(scegli) {
        None => println!("\nCartella non valida: non ho cambiato niente."),
        Some(d) => {
            println!("Cartella: {}", d.display());
            loop {
                match installa(&d) {
                    Ok(p) => {
                        println!("\nFATTO. Avvia il gioco come hai sempre fatto.\nProfili aggiornati: {}", p.join(", "));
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
        }
    }
    chiedi("\nPremi Invio per chiudere.");
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn profilo() {
        let o = "savefile = \"X.te2\"\n\n[[natives]] \npath = 'dll/ServerRedirector/cl_server_redirector.dll'\n\n[[natives]]\npath = 'dll/skin_personalizzate.dll'\n\n[[packages]] \npath = 'mod'\n\n# Optional\n\n[[natives]]\npath = 'dll/UltrawideFix.dll'\noptional = true\n";
        let n = aggiorna(o).unwrap();
        assert!(n.starts_with("savefile = \"X.te2\"") && n.contains("id = 'daybreak'\r\npath = 'mod'") && n.contains("UltrawideFix") && n.contains("# Optional"));
        assert!(!n.contains("'dll/skin_personalizzate.dll'") && n.matches("skin_personalizzate.dll").count() == 1);
        assert_eq!(aggiorna(&n).unwrap(), n);
        assert!(aggiorna("[[packages]]\npath = 'altro'").is_none());
    }
    #[test]
    fn collegamento() {
        let t = "xx\"C:\\Giochi\\Città\\Daybreak.me3\"";
        let d: Vec<u8> = [7u8].into_iter().chain(t.encode_utf16().flat_map(|x| x.to_le_bytes())).collect();
        assert!(dal_collegamento(&d).contains(&PathBuf::from("C:\\Giochi\\Città\\Daybreak.me3")));
    }
    #[test]
    fn installazione() {
        let d = std::env::temp_dir().join(format!("prova-installatore-{}", std::process::id()));
        fs::create_dir_all(d.join("mod")).unwrap();
        fs::write(d.join("Daybreak.me3"), "[[natives]]\npath = 'dll/ServerRedirector/cl_server_redirector.dll'\n\n[[packages]]\npath = 'mod'\n").unwrap();
        assert_eq!(installa(&d).unwrap(), ["Daybreak.me3"]);
        for (dove, _, _) in FILE {
            let (p, vero) = (d.join(CASA).join(dove), Path::new("dati").join(Path::new(dove).file_name().unwrap()));
            assert!(fs::read(&p).unwrap() == fs::read(&vero).unwrap_or_else(|_| fs::read("../arena/catalogo.json").unwrap()), "{dove}");
        }
        fs::remove_dir_all(d).unwrap();
    }
}
