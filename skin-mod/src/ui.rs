//! Colore dell'interfaccia: al posto del blu dei menu mette quello scelto, per tutto o per sezione.
//! Stesso ricoloratore delle skin, ma sui fogli grafici SB_* e solo sulle tinte blu.
use crate::{colore::Rgb, gioco::*, parti, scrivi, tinta};
use std::{collections::BTreeMap, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex}};

/// Nome con cui i colori stanno in skin_colori.txt e skin_preset.txt, al posto delle texture di una skin.
pub const SKIN: &str = "@interfaccia";
const TUTTO: &str = "Tutto";
/// Colori dei due compagni di squadra: segnalini, frecce e tacche. Il proprio e' quello dell'interfaccia.
const COMPAGNI: [&str; 2] = ["Compagno 1", "Compagno 2"];
/// Il proprio segnalino: senza una scelta segue l'interfaccia.
const IO: &str = "Giocatore 1";
const SEZIONI: [(&str, &[&str]); 9] = [
    (TUTTO, &[]),
    ("Sfondi", &["SB_Common_0", "SB_Common_1"]),
    ("Riquadri", &["SB_In_Game_0"]),
    ("Cornici", &["SB_In_Game_1"]),
    ("In partita", &["SB_FE_0", "SB_FE_DLC01_0", "SB_SaveIcon_0"]),
    ("Tasti", &["SB_KeyTop_0", "SB_KeyTop_02_0", "SB_KG_0", "SB_KG_DLC01_0"]),
    ("Icone", &["SB_MenuIcon_0", "SB_MenuIcon_1", "SB_MenuIcon_DLC01_0", "SB_MenuIcon_DLC01_1", "SB_MenuIcon_DLC01_2"]),
    ("Mappa", &["SB_MapCursor_0", "SB_MapCursor_02_0", "SB_MapIcon_DLC01_0", "SB_MainMenu_02_0"]),
    ("Personaggi", &["SB_Preset_0", "SB_Preset_DLC01_0"]),
];
/// Varianti pronte: nome, colore di tutto, colore di cornici, tasti e icone.
pub const VARIANTI: [(&str, Rgb, Rgb); 32] = [
    ("Bordeaux", [0xd9, 0x1f, 0x1a], [0xd9, 0x1f, 0x1a]),
    ("Azzurro", [0x3f, 0xb4, 0xf0], [0x9b, 0xe0, 0xff]),
    ("Giallo", [0xf2, 0xc2, 0x2e], [0xff, 0xe5, 0x8a]),
    ("Verde", [0x35, 0xb8, 0x4f], [0x9c, 0xeb, 0x8c]),
    ("Arancio", [0xf0, 0x7a, 0x1e], [0xff, 0xc0, 0x78]),
    ("Viola", [0x8a, 0x4b, 0xe0], [0xc9, 0xa4, 0xff]),
    ("Rosa", [0xf0, 0x60, 0x9e], [0xff, 0xb8, 0xd4]),
    ("Turchese", [0x1c, 0xc8, 0xc0], [0x8f, 0xf5, 0xea]),
    ("Smeraldo e oro", [0x12, 0xa6, 0x7c], [0xf0, 0xc7, 0x5a]),
    ("Rame", [0xb8, 0x62, 0x3a], [0xf0, 0xb0, 0x8a]),
    ("Lime", [0xa6, 0xd6, 0x2b], [0xe0, 0xff, 0x8a]),
    ("Argento", [0x9a, 0xa3, 0xae], [0xe6, 0xed, 0xf5]),
    ("Magenta", [0xd0, 0x2f, 0xc8], [0xff, 0x9c, 0xf2]),
    ("Ametista e oro", [0x74, 0x3f, 0xb4], [0xf0, 0xc7, 0x5a]),
    ("Cenere e fuoco", [0xa8, 0xa0, 0x98], [0xff, 0x6a, 0x2a]),
    ("Rubino e ghiaccio", [0xc4, 0x1c, 0x4e], [0xa8, 0xe4, 0xff]),
    ("Corallo", [0xff, 0x6f, 0x5c], [0xff, 0xc7, 0xa8]),
    ("Petrolio e rame", [0x1a, 0x7f, 0x8c], [0xf0, 0xa0, 0x70]),
    ("Zaffiro e oro", [0x2a, 0x5a, 0xe8], [0xff, 0xd3, 0x5a]),
    ("Oliva", [0x8c, 0x9a, 0x2e], [0xdf, 0xe0, 0x8a]),
    ("Prugna e menta", [0x8c, 0x2f, 0x6e], [0xa0, 0xff, 0xd8]),
    ("Menta", [0x4f, 0xd6, 0xa0], [0xd0, 0xff, 0xe8]),
    ("Lavanda", [0xa0, 0x8c, 0xf0], [0xe6, 0xde, 0xff]),
    ("Bronzo antico", [0x9a, 0x7a, 0x3a], [0x8f, 0xd8, 0xc0]),
    ("Sangue e oro", [0xa0, 0x10, 0x18], [0xff, 0xcf, 0x60]),
    ("Notte e fulmine", [0x4a, 0x50, 0x78], [0xff, 0xf0, 0x5a]),
    ("Bosco e ambra", [0x3a, 0x7a, 0x3a], [0xff, 0xb4, 0x3a]),
    ("Fucsia e ciano", [0xf0, 0x2a, 0x8c], [0x5a, 0xf0, 0xff]),
    ("Cielo e pesca", [0x62, 0xa8, 0xff], [0xff, 0xc8, 0xa0]),
    ("Grafite e scarlatto", [0x6a, 0x6e, 0x78], [0xff, 0x3a, 0x3a]),
    ("Caffe' e panna", [0x8a, 0x5a, 0x40], [0xff, 0xf0, 0xd0]),
    ("Aurora", [0x2a, 0xc8, 0x90], [0xc8, 0x90, 0xff]),
];
pub fn usa_variante(i: usize) {
    let (nome, base, risalto) = VARIANTI[i];
    let [a, b] = contrasto(base);
    let c = [(TUTTO, base), ("Cornici", risalto), ("Tasti", risalto), ("Icone", risalto), (COMPAGNI[0], a), (COMPAGNI[1], b)];
    parti::sostituisci(SKIN, &c.into_iter().map(|(n, c)| (n.to_string(), c)).collect());
    scrivi(&format!("[interfaccia] variante {nome}"));
    porta();
}
/// Due colori ben distinti da quello dato e fra loro.
pub fn contrasto(c: Rgb) -> [Rgb; 2] {
    let (h, s, _) = crate::colore::in_hsv(c);
    let h = if s < 0.2 { 0.75 } else { h };
    [0.37, 0.68].map(|d| crate::colore::da_hsv((h + d) % 1.0, 0.62, 0.95))
}
/// Dove stanno verde e rosso dei compagni in ogni foglio.
pub fn dei_compagni(foglio: &str) -> tinta::Zone {
    let mut z = tinta::Zone::default();
    let v: &[[u32; 4]] = match foglio {
        "SB_MapCursor_0" => &[[3872, 0, 4096, 2480]],
        "SB_FE_0" => &[[3960, 2684, 4056, 2836], [3960, 3300, 4056, 3456], [4048, 0, 4076, 152], [3700, 3736, 3728, 3912]],
        _ => &[],
    };
    z[..v.len()].copy_from_slice(v);
    z
}
/// None = verde e rosso del gioco. Senza una scelta propria seguono il colore dell'interfaccia.
fn compagni(c: &BTreeMap<String, Rgb>) -> [Option<Rgb>; 2] {
    let auto = c.get(TUTTO).map(|t| contrasto(*t));
    std::array::from_fn(|i| c.get(COMPAGNI[i]).copied().or(auto.map(|a| a[i]).filter(|_| !c.contains_key(&ferma(COMPAGNI[i])))))
}
/// Colore delle aquile che portano in partita: quello di Giocatore 1, mai cosi' scuro da spegnerle. None = originale.
pub fn delle_aquile() -> Option<Rgb> {
    di_sezione(&parti::di(SKIN), IO).map(da_luce)
}
fn da_luce(c: Rgb) -> Rgb {
    let (h, s, v) = crate::colore::in_hsv(c);
    crate::colore::da_hsv(h, s, v.max(0.6))
}
/// Compagni e proprio, come li vuole il ricoloratore. "Originale" con l'interfaccia colorata = il blu del gioco.
fn giocatori(c: &BTreeMap<String, Rgb>) -> [Option<Rgb>; 3] {
    let [a, b] = compagni(c);
    [a, b, c.get(IO).copied().or(c.contains_key(&ferma(IO)).then_some([0x5a, 0x90, 0xff]))]
}
/// Segno salvato per una sezione che resta originale anche se "Tutto" ha un colore.
fn ferma(sezione: &str) -> String {
    format!("={sezione}")
}
/// Colore di una voce; None = originale. "Tutto" vale davvero per tutto: toglie i colori delle sezioni.
pub fn metti(voce: &str, c: Option<Rgb>) {
    if voce == TUTTO {
        parti::sostituisci(SKIN, &c.into_iter().map(|c| (TUTTO.to_string(), c)).collect());
        return;
    }
    let segno = c.is_none() && parti::di(SKIN).contains_key(TUTTO);
    parti::scegli(SKIN, voce, c);
    parti::scegli(SKIN, &ferma(voce), segno.then_some([0; 3]));
}
/// Colore con cui si vede una voce; un gruppo ne ha uno solo se le sue parti sono uguali.
pub fn effettivo(p: &parti::Parte) -> Option<Rgb> {
    let c = parti::di(SKIN);
    let primo = di_sezione(&c, &p.membri[0]);
    primo.filter(|_| p.membri.iter().all(|m| di_sezione(&c, m) == primo))
}
fn di_sezione(c: &BTreeMap<String, Rgb>, s: &str) -> Option<Rgb> {
    if let Some(i) = COMPAGNI.iter().position(|x| *x == s) {
        return compagni(c)[i];
    }
    c.get(s).or(c.get(TUTTO).filter(|_| !c.contains_key(&ferma(s)))).copied()
}
/// Zone in cui il blu ha un significato: x, y iniziali e finali.
pub fn da_salvare(foglio: &str) -> tinta::Ferme {
    let mut z = tinta::Ferme::default();
    let v: &[[u32; 4]] = match foglio {
        "SB_MenuIcon_0" => &[[1700, 616, 2000, 2004], [3768, 784, 3952, 1344]], // slot colorati delle reliquie, affinita'
        "SB_FE_0" => &[[0, 3528, 2892, 3724], [1052, 3728, 1872, 3756], [0, 3864, 820, 3892], // barre
            [3640, 3336, 3964, 3496], [2296, 3160, 2624, 3322]], // magia, fuoco, fulmine e sacro da assorbire sul nemico (Reclusa)
        "SB_MenuIcon_1" => &[[752, 984, 1084, 1064]],           // gli stessi, gia' assorbiti
        // sfondo delle armi secondo la rarita': bianco, blu, viola, oro, rosso. Il viola ha dentro del blu, e cambiava anche lui
        "SB_In_Game_1" => &[[3684, 296, 4076, 652], [3676, 656, 4068, 1012], [1336, 680, 1728, 1036], [1320, 1040, 1712, 1396], [1288, 1400, 1680, 1756]],
        _ => &[],
    };
    z[..v.len()].copy_from_slice(v);
    z
}
pub fn sezioni() -> Vec<parti::Parte> {
    let gruppo = |n: &str| match n {
        "Sfondi" | "Riquadri" | "Cornici" => 'F',
        "Tasti" | "Icone" => 'I',
        _ => 'G',
    };
    let tre = [("Giocatore 1 (tu)", IO), ("Giocatore 2", COMPAGNI[0]), ("Giocatore 3", COMPAGNI[1])];
    let foglie = SEZIONI[1..].iter().map(|s| (s.0, s.0, gruppo(s.0))).chain(tre.map(|(e, k)| (e, k, 'N'))).map(|(e, k, g)| parti::Parte { gruppo: g, ..parti::Parte::nuova(e, k) }).collect();
    let mut v = parti::con_gruppi(TUTTO, &[('F', "Finestre"), ('I', "Tasti e icone"), ('G', "Gioco"), ('N', "Giocatori")], foglie);
    v[0].membri = vec![TUTTO.into()];
    v
}
fn sezione(foglio: &str) -> Option<&'static str> {
    // pezzi di mappa sotto terra: hanno il contorno blu disegnato dentro
    if foglio.starts_with("MENU_MapTile") && foglio.ends_with("_B1") {
        return Some("Mappa");
    }
    SEZIONI.iter().find(|s| s.1.contains(&foglio)).map(|s| s.0)
}
/// La sezione vince su "Tutto".
fn colore(c: &BTreeMap<String, Rgb>, foglio: &str) -> Option<Rgb> {
    di_sezione(c, sezione(foglio)?)
}
/// Colore di riferimento per cio' che non sta nei fogli (pannello delle reliquie).
pub fn principale() -> Option<Rgb> {
    let c = parti::di(SKIN);
    c.get(TUTTO).or(c.get("Riquadri")).copied()
}

/// Colore delle tinte blu e dei due compagni.
type Voluto = (Option<Rgb>, [Option<Rgb>; 3]);
#[derive(Default)]
struct Stato {
    /// (foglio, texture del gioco)
    fogli: Vec<(String, usize)>,
    /// risorsa -> (giri da quando si vede, colore messo)
    fatte: BTreeMap<usize, (u32, Option<Voluto>)>,
}
static STATO: Mutex<Stato> = Mutex::new(Stato { fogli: Vec::new(), fatte: BTreeMap::new() });
/// Giri da 500 ms prima di toccare un foglio appena comparso: deve aver finito di arrivare sulla scheda video.
const ATTESA: u32 = 4;

/// Ogni 500 ms: cerca i fogli caricati, se c'e' qualcosa da colorare o da rimettere com'era.
pub fn passo() {
    let voluti = !parti::di(SKIN).is_empty();
    let mut s = STATO.lock().unwrap();
    if !voluti && s.fatte.values().all(|x| x.1.is_none()) && !titoli_cambiati() {
        return;
    }
    cerca(&mut s);
    porta_con(&mut s);
    let pronti = !s.fogli.is_empty() && s.fatte.values().any(|x| x.0 >= ATTESA * 4);
    drop(s);
    if pronti {
        porta_titoli();
    }
}
fn cerca(s: &mut Stato) {
    let mut v = vec![];
    parti::scorri_archivio(|nome, gx| {
        if sezione(nome).is_some() {
            v.push((nome.to_string(), gx));
        }
    });
    if v.len() != s.fogli.len() {
        scrivi(&format!("[interfaccia] fogli trovati {}", v.len()));
        CERCA_TITOLI.store(true, SeqCst);
    }
    s.fogli = v;
    let ora: Vec<usize> = s.fogli.iter().filter_map(|x| tinta::risorsa(x.1)).collect();
    // quelli spariti si dimenticano: il loro indirizzo puo' passare a un foglio nuovo, che deve aspettare di arrivare
    s.fatte.retain(|r, f| f.1.is_some() || ora.contains(r));
    for r in ora {
        s.fatte.entry(r).or_insert((0, None)).0 += 1;
    }
}
/// Da chiamare quando si apre la finestra: i fogli sono li' da tempo, il primo colore deve vedersi subito.
pub fn prepara_fogli() {
    CERCA_TITOLI.store(true, SeqCst);
    let mut s = STATO.lock().unwrap();
    cerca(&mut s);
    s.fatte.values_mut().for_each(|x| x.0 += ATTESA);
}
/// Porta i fogli ai colori scelti.
pub fn porta() {
    porta_con(&mut STATO.lock().unwrap());
}
fn porta_con(s: &mut Stato) {
    prepara_colore();
    let c = parti::di(SKIN);
    for (foglio, gx) in &s.fogli {
        let Some(r) = tinta::risorsa(*gx) else { continue };
        let Some(f) = s.fatte.get_mut(&r) else { continue };
        let dove = dei_compagni(foglio);
        let amici = if dove == tinta::Zone::default() { [None; 3] } else { giocatori(&c) };
        let voluto = Some((colore(&c, foglio), amici)).filter(|v| *v != (None, [None; 3]));
        if f.0 >= ATTESA && f.1 != voluto {
            f.1 = voluto;
            parti::in_coda(*gx, r, voluto.map_or(parti::Lavoro::Originale, |(c, a)| parti::Lavoro::Interfaccia(c, da_salvare(foglio), a, dove)));
        }
    }
}
/// Fogli che il gioco ha buttato.
pub fn dimentica(via: &[usize]) {
    let mut s = STATO.lock().unwrap();
    via.iter().for_each(|r| {
        s.fatte.remove(r);
    });
}

/// Il colore non e' riuscito: fra un po' si riprova. `originale`: era da rimettere com'era, quindi un colore ce l'ha ancora.
pub fn riprova(r: usize, originale: bool) {
    if let Some(f) = STATO.lock().unwrap().fatte.get_mut(&r) {
        *f = (0, originale.then_some((None, [None; 3])));
    }
}

/// Colore principale pronto per chi lo chiede di continuo: 0xAARRGGBB, 0 = originale.
static PRONTO: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn prepara_colore() {
    let c = principale().map_or(0, |c| u32::from_be_bytes([255, c[0], c[1], c[2]]));
    PRONTO.store(c, SeqCst);
}
/// Tinte che dicono la rarita' di un oggetto: caselle piccole dell'inventario, schede, negozio e avvisi. Non prendono mai il colore
/// dell'interfaccia; quelle delle caselle piccole, spente nel gioco, si marcano un po' per non confonderle con lo sfondo.
const RARITA: [(Rgb, Rgb); 14] = [
    ([0x3d, 0x52, 0x64], [0x24, 0x5a, 0x96]), ([0x6c, 0x82, 0xa5], [0x4f, 0x92, 0xe6]), // blu
    ([0x4f, 0x3d, 0x66], [0x62, 0x2a, 0xa0]), ([0x9e, 0x7b, 0xb5], [0xb8, 0x5c, 0xf4]), // viola
    ([0x6c, 0x4f, 0x33], [0x90, 0x60, 0x14]), ([0xbf, 0xa5, 0x6e], [0xec, 0xb8, 0x3c]), // oro
    ([0x71, 0x33, 0x33], [0x92, 0x20, 0x20]), ([0xb7, 0x76, 0x6e], [0xe4, 0x50, 0x40]), // rosso
    ([0x1c, 0x3b, 0x4d], [0x1c, 0x3b, 0x4d]), ([0x4d, 0x26, 0x54], [0x4d, 0x26, 0x54]), // schede degli oggetti
    ([0x3d, 0x76, 0xa5], [0x3d, 0x76, 0xa5]), ([0x78, 0x4a, 0xb0], [0x78, 0x4a, 0xb0]), // negozio
    ([0x2c, 0x61, 0x87], [0x2c, 0x61, 0x87]), ([0x48, 0x1f, 0x78], [0x48, 0x1f, 0x78]), // avvisi in partita
];
/// Molte schermate usano immagini bianche con una tinta blu scritta nel file: la si cambia mentre viene letta.
type Leggi = unsafe extern "system" fn(usize, *mut [f32; 8]) -> usize;
unsafe fn cambia_tinta(t: *mut [f32; 8]) {
    // prima la tinta che moltiplica, poi quella che si somma (freccette, bagliori)
    for (i, v) in (*t).chunks_exact_mut(4).enumerate() {
        if v[..3] == crate::titolo::MURO_GRIGIO {
            continue;
        }
        // sopra 1 la tinta schiarisce, e la somma puo' essere in ottavi di byte
        let piena = v[0].max(v[1]).max(v[2]);
        let scritta = [v[0], v[1], v[2]].map(|x| (x * 255.0).round().clamp(0.0, 255.0) as u8);
        if let Some((_, sua)) = RARITA.iter().find(|x| i == 0 && x.0 == scritta) {
            if PRONTO.load(SeqCst) >> 24 != 0 {
                v.iter_mut().zip(sua).for_each(|(v, x)| *v = *x as f32 / 255.0);
            }
            continue;
        }
        if v[..3].iter().any(|x| *x < 0.0) || piena <= 0.0 || v[2] <= v[0] {
            continue;
        }
        let scala = piena.max(1.0);
        let m = [v[0] / scala, v[1] / scala, v[2] / scala];
        nota(m, v[3], if i == 1 { "somma" } else { "tinta" }, scala);
        let [a, r, g, b] = PRONTO.load(SeqCst).to_be_bytes();
        if a != 0 {
            let n = crate::colore::dal_blu(m.map(|x| (x * 255.0).round() as u8), [r, g, b]);
            v.iter_mut().zip(n).for_each(|(v, x)| *v = x as f32 / 255.0 * scala);
        }
    }
}
/// Scrive nel registro ogni tinta la prima volta che si vede.
fn nota(m: [f32; 3], alfa: f32, cosa: &str, scala: f32) {
    static VISTE: Mutex<std::collections::BTreeSet<Rgb>> = Mutex::new(std::collections::BTreeSet::new());
    let c = m.map(|x| (x * 255.0).round() as u8);
    let mut v = VISTE.lock().unwrap();
    if v.len() < 200 && v.insert(c) {
        scrivi(&format!("[interfaccia] {cosa} {} x{scala:.2} trasparenza {alfa:.2}", crate::colore::hex(c)));
    }
}
unsafe extern "system" fn tinta_rgb(l: usize, t: *mut [f32; 8]) -> usize {
    let r = f::<Leggi>(0x13267a0)(l, t);
    cambia_tinta(t);
    r
}
unsafe extern "system" fn tinta_rgba(l: usize, t: *mut [f32; 8]) -> usize {
    let r = f::<Leggi>(0x13269b0)(l, t);
    cambia_tinta(t);
    r
}

/// I titoli hanno il colore scritto nella schermata, in due modi: color="#b9c6ec" nel testo, che si cambia cifra per
/// cifra, oppure tre byte (blu, verde, rosso) nella definizione del testo, a +0x54.
const TITOLO: &[u8; 14] = b"color=\"#b9c6ec";
const CHIARO: Rgb = [0xb9, 0xc6, 0xec];
const DEFINIZIONE: usize = 0x2da04f0;
struct Titoli {
    /// Indirizzo del colore; vero = nel testo, falso = nella definizione.
    dove: BTreeMap<usize, bool>,
    ora: Rgb,
    cercati: Option<std::time::Instant>,
}
static TITOLI: Mutex<Titoli> = Mutex::new(Titoli { dove: BTreeMap::new(), ora: CHIARO, cercati: None });
/// Il gioco puo' aver caricato altre schermate.
static CERCA_TITOLI: AtomicBool = AtomicBool::new(false);
fn titoli_cambiati() -> bool {
    TITOLI.lock().unwrap().ora != CHIARO
}
/// Il colore a quell'indirizzo e' proprio quello?
fn titolo_uguale(p: usize, testo: bool, c: Rgb) -> bool {
    let v = leggi(p).to_le_bytes();
    if testo {
        v[..6].eq_ignore_ascii_case(crate::colore::hex(c)[1..].as_bytes()) && v[6] == b'"'
    } else {
        v[..4] == [c[2], c[1], c[0], 255] && leggi(p - 0x54) == rva(DEFINIZIONE)
    }
}
fn scrivi_titolo(p: usize, testo: bool, c: Rgb) {
    unsafe {
        if testo {
            let t: [u8; 6] = crate::colore::hex(c)[1..].to_lowercase().into_bytes().try_into().unwrap();
            (p as *mut [u8; 6]).write_unaligned(t);
        } else {
            (p as *mut [u8; 3]).write_unaligned([c[2], c[1], c[0]]);
        }
    }
}
/// Titoli ancora col colore di partenza in tutta la memoria del gioco.
fn trova_titoli() -> Vec<(usize, bool)> {
    use windows::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Memory::*, Threading::GetCurrentProcess};
    const PEZZO: usize = 1 << 20;
    let (mut trovati, tabella) = (vec![], rva(DEFINIZIONE) as u64);
    let (mut dove, mut m, mut buf) = (0usize, MEMORY_BASIC_INFORMATION::default(), vec![0u64; PEZZO / 8]);
    let nostro = buf.as_ptr() as usize..buf.as_ptr() as usize + PEZZO;
    while unsafe { VirtualQuery(Some(dove as _), &mut m, size_of::<MEMORY_BASIC_INFORMATION>()) } != 0 {
        let (base, n) = (m.BaseAddress as usize, m.RegionSize);
        dove = base + n;
        if m.State != MEM_COMMIT || m.Type != MEM_PRIVATE || m.Protect != PAGE_READWRITE || n > 1 << 28 {
            continue;
        }
        for o in (0..n).step_by(PEZZO - 32) {
            let q = (n - o).min(PEZZO);
            if unsafe { ReadProcessMemory(GetCurrentProcess(), (base + o) as _, buf.as_mut_ptr() as _, q, None) }.is_err() {
                break;
            }
            trovati.extend(buf[..q / 8].iter().enumerate().filter(|x| *x.1 == tabella).map(|x| (base + o + x.0 * 8 + 0x54, false)));
            let b = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, q) };
            let mut i = 0;
            // si cerca il cancelletto: e' raro
            while let Some(k) = b[i..].iter().position(|x| *x == b'#').map(|k| i + k) {
                if k >= 7 && k + 7 <= q && b[k - 7..k + 7].eq_ignore_ascii_case(TITOLO) {
                    trovati.push((base + o + k + 1, true));
                }
                i = k + 1;
            }
        }
    }
    trovati.retain(|(p, t)| !nostro.contains(p) && titolo_uguale(*p, *t, CHIARO));
    trovati
}
fn porta_titoli() {
    let [a, r, g, b] = PRONTO.load(SeqCst).to_be_bytes();
    let voluto = if a == 0 { CHIARO } else { crate::colore::dal_blu(CHIARO, [r, g, b]) };
    let mut t = TITOLI.lock().unwrap();
    let prima = t.ora;
    if prima != voluto {
        t.dove.retain(|p, testo| {
            let ok = titolo_uguale(*p, *testo, prima);
            if ok {
                scrivi_titolo(*p, *testo, voluto);
            }
            ok
        });
        t.ora = voluto;
    }
    // le schermate arrivano a gruppi: si ricercano quando ne compaiono di nuove e ogni tanto
    let tempo = t.cercati.map_or(u64::MAX, |x| x.elapsed().as_secs());
    if a != 0 && (tempo >= 30 || tempo >= 3 && CERCA_TITOLI.swap(false, SeqCst)) {
        let inizio = std::time::Instant::now();
        // le schermate chiuse si dimenticano, se no l'elenco cresce per tutta la partita
        t.dove.retain(|p, testo| titolo_uguale(*p, *testo, voluto));
        let nuovi = trova_titoli();
        for (p, testo) in &nuovi {
            scrivi_titolo(*p, *testo, voluto);
            t.dove.insert(*p, *testo);
        }
        t.cercati = Some(std::time::Instant::now());
        if !nuovi.is_empty() {
            let testi = nuovi.iter().filter(|x| x.1).count();
            scrivi(&format!("[interfaccia] titoli nuovi {} + {testi}, in tutto {}, in {} ms", nuovi.len() - testi, t.dove.len(), inizio.elapsed().as_millis()));
        }
    }
}

/// Scheda attiva del menu Start.
static SCHEDA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
type Aggiorna = unsafe extern "system" fn(usize, f32, usize) -> usize;
/// La barra dei comandi e i tasti sono della scheda attiva (MainDialog+0x2208), che nasce quando ci si passa.
unsafe extern "system" fn aggiorna(d: usize, dt: f32, x: usize) -> usize {
    let r = f::<Aggiorna>(0x9e3130)(d, dt, x);
    let s = leggi(d + 0x2208);
    if s != 0 && !ha_voce(s, &crate::START_PREMUTO) {
        crate::aggiungi_tasto(s, "Colori interfaccia", 0xd3, &crate::START_PREMUTO);
        if PROVA_TASTI {
            for c in [0xccu32, 0xcd, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0x134, 0x135, 0x136, 0x137] {
                crate::aggiungi_tasto(s, &format!("{c:x}"), c, &crate::NIENTE);
            }
        }
    }
    SCHEDA.store(s, SeqCst);
    r
}
/// Solo per vedere in gioco che tasto corrisponde a ogni codice.
const PROVA_TASTI: bool = option_env!("PROVA_TASTI").is_some();
unsafe extern "system" fn riti_equip(d: usize, dt: f32, x: usize) -> usize {
    voce_riti(d);
    f::<Aggiorna>(0x920500)(d, dt, x)
}
unsafe extern "system" fn riti_base(d: usize, dt: f32, x: usize) -> usize {
    voce_riti(d);
    f::<Aggiorna>(0x916170)(d, dt, x)
}
/// Ultimo menu delle reliquie disegnato dal gioco, e quando.
static RITI: Mutex<(usize, Option<std::time::Instant>)> = Mutex::new((0, None));
/// "Modifica reliquie", dal menu o con F6.
pub unsafe fn apri_reliquie() {
    let (d, quando) = *RITI.lock().unwrap();
    if d == 0 || quando.is_none_or(|t| t.elapsed().as_millis() > 200) || crate::finestra::viva() {
        return;
    }
    prepara_fogli();
    if crate::reliquia::apri(d) {
        crate::spedizioni::nascondi_questa(d);
    } else {
        crate::tasti::CHIEDI.store(true, SeqCst);
    }
}
unsafe fn voce_riti(d: usize) {
    static F6: AtomicBool = AtomicBool::new(true);
    *RITI.lock().unwrap() = (d, Some(std::time::Instant::now()));
    crate::reliquia::se_chiusa();
    crate::spedizioni::rivela_se(d);
    let giu = crate::mouse::leggi().is_some() && crate::tasti::f6();
    if giu && !F6.swap(giu, SeqCst) && !crate::ripetuto() {
        apri_reliquie();
    }
    F6.store(giu, SeqCst);
    if !ha_voce(d, &crate::RELIQUIE_PREMUTO) {
        // il tasto mostrato, F6 o RT, lo sceglie `icone`
        crate::aggiungi_tasto(d, "Modifica reliquie", crate::icone::CODICE_RELIQUIE, &crate::RELIQUIE_PREMUTO);
        scrivi(&format!("[reliquie] voce aggiunta al menu {:#x}", leggi(d).wrapping_sub(rva(0))));
    }
}
/// La nostra azione e' gia' fra i comandi della scheda?
fn ha_voce(s: usize, azione: &'static Tabella) -> bool {
    let (a, z) = (leggi(s + 0x208), leggi(s + 0x210));
    let nostra = azione as *const _ as usize;
    a != 0 && z >= a && z - a < 0x8000 && blocco(a, (z - a) / 8).contains(&nostra)
}
pub unsafe fn premuto() {
    let s = SCHEDA.load(SeqCst);
    if s != 0 && ha_voce(s, &crate::START_PREMUTO) {
        prepara_fogli();
        crate::lista::apri_con(s, SKIN.into(), sezioni());
    }
}
pub fn installa() -> Result<(), String> {
    prepara_colore();
    devia_chiamata(0x1327104, 0x13267a0, tinta_rgb as *const () as usize)?;
    for sito in [0x1327a8e, 0x1327d2f] {
        devia_chiamata(sito, 0x13269b0, tinta_rgba as *const () as usize)?;
    }
    let posto = rva(0x2c5deb8 + 0x78);
    if leggi(posto) != rva(0x9e3130) {
        return Err("menu Start diverso dal previsto".into());
    }
    scrivi_memoria(posto, &(aggiorna as *const () as usize).to_le_bytes())?;
    // menu delle reliquie: equipaggiamento e, con la stessa base, le altre schede
    for (v, prima, nuova) in [(0x2c4b078, 0x920500, riti_equip as *const () as usize), (0x2c4a6e8, 0x916170, riti_base as *const () as usize)] {
        if leggi(rva(v + 0x78)) != rva(prima) {
            return Err("menu delle reliquie diverso dal previsto".into());
        }
        scrivi_memoria(rva(v + 0x78), &nuova.to_le_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn la_sezione_vince_su_tutto() {
        let mut c = BTreeMap::new();
        assert_eq!(colore(&c, "SB_FE_0"), None);
        c.insert(TUTTO.to_string(), [1, 2, 3]);
        assert_eq!(colore(&c, "SB_FE_0"), Some([1, 2, 3]));
        c.insert("In partita".to_string(), [9, 9, 9]);
        assert_eq!((colore(&c, "SB_FE_0"), colore(&c, "SB_Common_0"), colore(&c, "SB_ItemIcon_0")), (Some([9, 9, 9]), Some([1, 2, 3]), None));
    }
    #[test]
    fn originale_funziona() {
        let _una = crate::lista::una_alla_volta();
        let effettivo = |v: &str| super::effettivo(&parti::Parte::nuova(v, v));
        // variante, poi una sezione torna originale anche se "Tutto" ha un colore
        usa_variante(0);
        assert!(effettivo("Tasti").is_some() && effettivo("Mappa") == effettivo(TUTTO));
        for s in ["Tasti", "Mappa"] {
            metti(s, None);
            assert_eq!(effettivo(s), None, "{s}");
        }
        assert_eq!(colore(&parti::di(SKIN), "SB_MapCursor_0"), None);
        assert!(!parti::usati(SKIN).contains(&[0; 3]));
        metti("Mappa", Some([1, 2, 3]));
        assert_eq!(effettivo("Mappa"), Some([1, 2, 3]));
        metti(TUTTO, None); // tutto originale
        assert!(parti::di(SKIN).is_empty());
        metti("Mappa", Some([1, 2, 3]));
        metti("Mappa", None);
        assert!(parti::di(SKIN).is_empty());
    }
    #[test]
    fn tre_giocatori_distinti() {
        let d = |a: Rgb, b: Rgb| (0..3).map(|j| (a[j] as i32 - b[j] as i32).pow(2)).sum::<i32>();
        for v in VARIANTI {
            let [a, b] = contrasto(v.1);
            assert!(d(a, b) > 80 * 80 && d(a, v.1) > 80 * 80 && d(b, v.1) > 80 * 80, "{}", v.0);
        }
        let mut c = BTreeMap::new();
        assert_eq!(compagni(&c), [None; 2]);
        c.insert(TUTTO.to_string(), [217, 31, 26]);
        assert_eq!(compagni(&c), contrasto([217, 31, 26]).map(Some));
        c.insert(ferma(COMPAGNI[0]), [0; 3]);
        c.insert(COMPAGNI[1].to_string(), [1, 2, 3]);
        assert_eq!(compagni(&c), [None, Some([1, 2, 3])]);
        assert_eq!(sezione("MENU_MapTile_L0_03_03_B1"), Some("Mappa"));
        assert_eq!(sezione("MENU_MapTile_L0_03_03"), None);
        let s = sezioni();
        assert_eq!(s.iter().filter(|p| p.gruppo == 'N').map(|p| p.etichetta.as_str()).collect::<Vec<_>>(), ["Giocatori", "Giocatore 1 (tu)", "Giocatore 2", "Giocatore 3"]);
        assert_eq!((da_luce([0x4e, 0, 0]), da_luce([217, 31, 26])), ([153, 0, 0], [217, 31, 26]));
        assert_eq!(giocatori(&c)[2], None);
        c.insert(IO.to_string(), [7, 8, 9]);
        assert_eq!(giocatori(&c)[2], Some([7, 8, 9]));
    }
    #[test]
    fn varianti_leggibili_e_diverse() {
        let luce = |c: Rgb| {
            let l = c.map(|x| {
                let x = x as f32 / 255.0;
                if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
            });
            0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
        };
        let contrasto = |a: Rgb, b: Rgb| (luce(a).max(luce(b)) + 0.05) / (luce(a).min(luce(b)) + 0.05);
        for (i, v) in VARIANTI.iter().enumerate() {
            // sfondo dei riquadri, pulsanti e voce evidenziata, col testo chiaro del gioco sopra
            for blu in [[0x0a, 0x0d, 0x18], [0x18, 0x22, 0x40], [0x2c, 0x3a, 0x62]] {
                let k = contrasto([0xc4, 0xc9, 0xce], crate::colore::dal_blu(blu, v.1));
                assert!(k >= 4.5, "{} contrasto {k}", v.0);
            }
            for w in &VARIANTI[i + 1..] {
                let d = |a: Rgb, b: Rgb| (0..3).map(|j| (a[j] as i32 - b[j] as i32).pow(2)).sum::<i32>();
                assert!(d(v.1, w.1) + d(v.2, w.2) > 45 * 45, "{} troppo simile a {}", v.0, w.0);
            }
        }
    }
    #[test]
    fn tinte_scritte_nelle_schermate() {
        PRONTO.store(0xffd91f1a, SeqCst);
        let mut t = [0.21875, 0.2890625, 0.48828125, 0.2, 0.0, 0.0, 0.0, 0.0];
        unsafe { cambia_tinta(&mut t) };
        assert!(t[0] > t[2] * 1.5 && t[3] == 0.2, "{t:?}");
        for prima in [[1.0, 1.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0], [0.9, 0.8, 0.4, 1.0, 0.0, 0.0, 0.0, 0.0]] {
            let mut t = prima;
            unsafe { cambia_tinta(&mut t) };
            assert_eq!(t, prima);
        }
    }
    /// La schermata del titolo resta com'e' con qualunque interfaccia, e la tinta esclusa e' proprio quella scritta nel file.
    #[test]
    fn titolo_mai_ricolorato() {
        let [r, g, b] = crate::titolo::MURO_GRIGIO.map(|x| (x * 256.0) as u32);
        assert!(include_str!("../../strumenti/crea_intro.py").contains(&format!("murog=('muro', ({r}, {g}, {b}))")));
        let prima = PRONTO.swap(0xffd91f1a, SeqCst);
        let [m0, m1, m2] = crate::titolo::MURO_GRIGIO;
        let (mut muro, mut altra) = ([m0, m1, m2, 1.0, 0.0, 0.0, 0.0, 0.0], [0.6, 0.8, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        unsafe {
            cambia_tinta(&mut muro);
            cambia_tinta(&mut altra);
        }
        PRONTO.store(prima, SeqCst);
        assert_eq!(muro, [m0, m1, m2, 1.0, 0.0, 0.0, 0.0, 0.0]);
        assert!(altra[0] > altra[2], "le altre tinte blu prendono ancora il colore: {altra:?}");
    }
    /// Le cinque rarita' delle armi restano del colore del gioco, qualunque sia quello dell'interfaccia.
    #[test]
    fn rarita_come_nel_gioco() {
        let z = da_salvare("SB_In_Game_1");
        for (i, a) in z.iter().enumerate() {
            assert_eq!((a[2] - a[0], a[3] - a[1]), (392, 356), "riquadro {i}");
            assert!(z[..i].iter().all(|b| a != b));
        }
    }
    /// La chiave viola resta viola anche nella casella piccola, e l'oro oro, con qualunque interfaccia.
    #[test]
    fn rarita_nelle_caselle() {
        PRONTO.store(0xffd91f1a, SeqCst);
        for (scritta, sua) in RARITA {
            // il gioco scrive la tinta in duecentocinquantaseiesimi
            let [r, g, b] = scritta.map(|x| (x as f32 * 256.0 / 255.0).round() / 256.0);
            let mut t = [r, g, b, 1.0, 0.0, 0.0, 0.0, 0.0];
            unsafe { cambia_tinta(&mut t) };
            assert_eq!([t[0], t[1], t[2]].map(|x| (x * 255.0).round() as u8), sua);
            let tinta = |c: Rgb| crate::colore::in_hsv(c).0;
            let d = (tinta(scritta) - tinta(sua)).abs();
            assert!(d.min(1.0 - d) < 0.05, "{scritta:?} {sua:?}");
        }
    }
    #[test]
    fn fogli_senza_doppioni() {
        let mut v: Vec<_> = SEZIONI.iter().flat_map(|s| s.1).collect();
        let n = v.len();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), n);
    }
}
