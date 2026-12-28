//! Tasti a schermo con lo stesso sistema del gioco: ogni tasto ha un numero, il gioco ne ricava il nome dell'icona
//! (Xbox, PS4 o PS5 secondo il controller) e la prende dai suoi fogli. Qui le stesse icone servono anche al pannello delle reliquie.
use crate::{gioco::*, parti, scrivi, tinta};
use std::sync::{
    atomic::{AtomicBool, Ordering::SeqCst},
    Mutex, OnceLock,
};
use windows::{
    core::Interface,
    Win32::Graphics::{Direct3D12::*, Dxgi::Common::*},
};

/// Numeri dei tasti nella tabella di testi 209.
pub const R3: u32 = 2017;
pub const F6: u32 = 712406;
const RELIQUIE: &str = "Modifica reliquie";
const RELIQUIE_R3: &str = "Modifica reliquie (tieni premuto)";
pub const CODICE_RELIQUIE: u32 = 0xd8;

/// Tasti che il pannello vuole mostrare -> numeri del gioco.
pub fn numeri(nome: &[u8], tastiera: bool) -> Option<&'static [u32]> {
    Some(match (nome, tastiera) {
        (b"A", false) => &[2002],
        (b"B", false) => &[2001],
        (b"X", false) => &[2011],
        (b"Y", false) => &[2010],
        (b"LB", false) => &[2012],
        (b"RB", false) => &[2013],
        (b"LB RB", false) => &[2012, 2013],
        (b"LT RT", false) => &[2014, 2015],
        (b"A", true) => &[712215],                 // F
        (b"B", true) => &[712226],                 // Q
        (b"X", true) => &[712407],                 // F7
        (b"Y", true) => &[712408],                 // F8
        (b"LB", true) => &[712401],                // F1
        (b"RB", true) => &[712402],                // F2
        (b"LB RB", true) => &[712401, 712402],     // F1 F2
        (b"LT RT", true) => &[712117, 712118],     // PagSu PagGiu'
        _ => return None,
    })
}

/// Testo del gioco: puntatore diretto, oppure stringa con i dati a +0x10.
fn testo(o: usize) -> String {
    let p = Some(leggi(o)).filter(|p| *p != 0).unwrap_or_else(|| leggi(o + 0x10));
    largo(p, 64)
}
fn largo(p: usize, n: usize) -> String {
    let v: Vec<u16> = (0..n).map(|i| leggi(p + i * 2) as u16).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&v)
}

// ---- voce nel menu dei Riti ----
/// Il gioco sta mostrando i tasti della tastiera?
pub fn gioco_con_tastiera() -> bool {
    unsafe { f::<unsafe extern "system" fn() -> u8>(0xfc1cf0)() == 1 }
}
#[repr(C, align(16))]
struct Spazio([u8; 0x100]);
fn scritta(r3: bool) -> usize {
    static S: OnceLock<[usize; 2]> = OnceLock::new();
    S.get_or_init(|| {
        [RELIQUIE, RELIQUIE_R3].map(|t| {
            let t: Vec<u16> = t.encode_utf16().chain([0]).collect();
            let formato: Vec<u16> = "%s\0".encode_utf16().collect();
            let o = Box::leak(Box::new(Spazio([0; 0x100]))) as *mut _ as usize;
            unsafe { f::<unsafe extern "C" fn(usize, *const u16, *const u16) -> usize>(0x7ab6d0)(o, formato.as_ptr(), t.as_ptr()) };
            o
        })
    })[r3 as usize]
}
type Voce = unsafe extern "system" fn(usize, u32, u8, usize, u8) -> usize;
/// Il gioco prepara una voce della barra in basso: icona del tasto e scritta. La nostra ha F6 oppure R3.
unsafe extern "system" fn voce(fuori: usize, codice: u32, x: u8, t: usize, y: u8) -> usize {
    if codice != CODICE_RELIQUIE || !testo(t).starts_with(RELIQUIE) {
        return f::<Voce>(0x79fb60)(fuori, codice, x, t, y);
    }
    let r3 = !gioco_con_tastiera();
    let copia = f::<unsafe extern "system" fn(usize, usize) -> usize>(0x5bea10);
    let mut icona = Spazio([0; 0x100]);
    let i = &mut icona as *mut _ as usize;
    f::<unsafe extern "system" fn(usize, u32, u32) -> usize>(0x79d060)(i, if r3 { R3 } else { F6 }, 1);
    *(fuori as *mut u32) = f::<unsafe extern "system" fn(u32) -> u32>(0x7a0730)(codice);
    copia(fuori + 8, i);
    *((fuori + 0x48) as *mut u8) = x;
    copia(fuori + 0x50, scritta(r3));
    *((fuori + 0x90) as *mut u8) = y;
    // la stringa lunga sta in memoria a parte e va restituita
    let s = i + 8;
    *(s as *mut usize) = rva(0x2bda010);
    let dati = *((s + 8) as *const usize);
    if dati != 0 && dati != s + 0x20 {
        let a = *((s + 0x28) as *const usize);
        let libera = *((*(a as *const usize) + 0x68) as *const usize);
        std::mem::transmute::<usize, unsafe extern "system" fn(usize, usize)>(libera)(a, dati);
    }
    f::<unsafe extern "system" fn(usize)>(0x2150b70)(s);
    fuori
}
pub fn installa() -> Result<(), String> {
    devia_chiamata(0x7a88ff, 0x79fb60, voce as *const () as usize)
}

// ---- icone nel pannello ----
struct Icona {
    foglio: String,
    dove: [i32; 4],
}
unsafe fn icona(numero: u32) -> Option<Icona> {
    let mut o = Spazio([0; 0x100]);
    let p = &mut o as *mut _ as usize;
    f::<unsafe extern "system" fn(usize, u32) -> usize>(0x7b0e40)(p, numero);
    let nome = *(p as *const usize);
    let rep = leggi(rva(0x3c28d98));
    if nome == 0 || leggi(rep) != rva(0x2cb2c78) {
        return None;
    }
    let v = f::<unsafe extern "system" fn(usize, usize) -> usize>(0xeb2b00)(rep, nome);
    if v == 0 {
        return None;
    }
    let foglio = largo(if leggi(v + 0x28) > 7 { leggi(v + 0x10) } else { v + 0x10 }, 64);
    let (a, b) = (leggi(v + 0x38), leggi(v + 0x40));
    let dove = [a as i32, (a >> 32) as i32, b as i32, (b >> 32) as i32];
    (dove[2] > dove[0] && dove[3] > dove[1] && dove[0] >= 0 && dove[1] >= 0).then_some(Icona { foglio, dove })
}
/// Il gioco sta usando le icone PlayStation? Lo dice il nome del foglio da cui prende il tasto di conferma.
pub fn playstation() -> bool {
    if cfg!(test) {
        return false;
    }
    let foglio = unsafe { icona(2002) }.map_or(String::new(), |i| i.foglio);
    scrivi(&format!("[menu] icone del controller: {foglio}"));
    let f = foglio.to_lowercase();
    ["ps4", "ps5", "_ps", "dual", "sony"].iter().any(|x| f.contains(x))
}
/// Foglio di icone del gioco reso visibile al pannello, che ha un elenco tutto suo di texture.
struct Foglio {
    nome: String,
    gx: usize,
    risorsa: ID3D12Resource,
    elenco: usize,
    gpu: u64,
    misure: [f32; 2],
}
static FOGLI: Mutex<Vec<Foglio>> = Mutex::new(Vec::new());
const DEV: usize = 0x15dd990;
const ELENCO: usize = 0x15dd9a8;
const POSTI: usize = 4;
unsafe fn foglio(base: usize, nome: &str) -> Option<(u64, [f32; 2])> {
    let (dev, elenco) = (leggi(base + DEV), leggi(base + ELENCO));
    if dev == 0 || elenco == 0 {
        return None;
    }
    let mut fogli = FOGLI.lock().ok()?;
    let i = fogli.iter().position(|x| x.nome == nome);
    if let Some(x) = i.map(|i| &fogli[i]) {
        if x.elenco == elenco && tinta::risorsa(x.gx) == Some(x.risorsa.as_raw() as usize) {
            return Some((x.gpu, x.misure));
        }
    }
    let mut gx = 0;
    parti::scorri_archivio(|n, g| {
        if n == nome {
            gx = g;
        }
    });
    let r = tinta::risorsa(gx)? as *mut std::ffi::c_void;
    let risorsa = ID3D12Resource::from_raw_borrowed(&r)?.clone();
    let (d, e) = (dev as *mut std::ffi::c_void, elenco as *mut std::ffi::c_void);
    let (dev, heap) = (ID3D12Device::from_raw_borrowed(&d)?, ID3D12DescriptorHeap::from_raw_borrowed(&e)?);
    let (dr, dh) = (risorsa.GetDesc(), heap.GetDesc());
    let posto = i.unwrap_or(fogli.len());
    // il pannello riempie l'elenco dall'inizio: si usano gli ultimi posti
    if posto >= POSTI || (dh.NumDescriptors as usize) < 32 {
        return None;
    }
    let n = dh.NumDescriptors as usize - 1 - posto;
    let passo = dev.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
    // colori presi come sono, senza conversioni
    let formato = match dr.Format {
        DXGI_FORMAT_BC7_TYPELESS | DXGI_FORMAT_BC7_UNORM_SRGB => DXGI_FORMAT_BC7_UNORM,
        DXGI_FORMAT_BC3_TYPELESS | DXGI_FORMAT_BC3_UNORM_SRGB => DXGI_FORMAT_BC3_UNORM,
        DXGI_FORMAT_BC1_TYPELESS | DXGI_FORMAT_BC1_UNORM_SRGB => DXGI_FORMAT_BC1_UNORM,
        x => x,
    };
    let vista = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: formato,
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
    };
    dev.CreateShaderResourceView(&risorsa, Some(&vista), D3D12_CPU_DESCRIPTOR_HANDLE { ptr: heap.GetCPUDescriptorHandleForHeapStart().ptr + n * passo });
    let gpu = heap.GetGPUDescriptorHandleForHeapStart().ptr + (n * passo) as u64;
    let misure = [dr.Width as f32, dr.Height as f32];
    scrivi(&format!("[reliquie] icone del gioco: {nome} {}x{} formato {}", dr.Width, dr.Height, dr.Format.0));
    let x = Foglio { nome: nome.into(), gx, risorsa, elenco, gpu, misure };
    match i {
        Some(i) => fogli[i] = x,
        None => fogli.push(x),
    }
    Some((gpu, misure))
}
type Immagine = unsafe extern "system" fn(usize, *const [u64; 2], *const [f32; 2], *const [f32; 2], *const [f32; 2], *const [f32; 2], u32);
const IMMAGINE: usize = 0x6f7f0;
/// Disegna le icone da `x`, con la riga di testo a `y` alta `s`, e sposta `x` dopo l'ultima. Falso se il gioco non le ha.
pub unsafe fn disegna(base: usize, lista: usize, x: &mut f32, y: f32, s: f32, numeri: &[u32]) -> bool {
    let mut pronte = vec![];
    for n in numeri {
        let Some(i) = icona(*n) else { return manca(*n) };
        let Some((gpu, m)) = foglio(base, &i.foglio) else { return manca(*n) };
        pronte.push((i.dove, gpu, m));
    }
    let (alto, mezzo) = (s * 1.55, y + s * 0.55);
    for (d, gpu, m) in pronte {
        let largo = alto * (d[2] - d[0]) as f32 / (d[3] - d[1]) as f32;
        let uv = |x: i32, y: i32| [x as f32 / m[0], y as f32 / m[1]];
        std::mem::transmute::<usize, Immagine>(base + IMMAGINE)(
            lista,
            &[0, gpu],
            &[*x, mezzo - alto / 2.],
            &[*x + largo, mezzo + alto / 2.],
            &uv(d[0], d[1]),
            &uv(d[2], d[3]),
            0xffff_ffff,
        );
        *x += largo;
    }
    true
}
fn manca(n: u32) -> bool {
    static DETTO: AtomicBool = AtomicBool::new(false);
    if !DETTO.swap(true, SeqCst) {
        scrivi(&format!("[reliquie] icona {n} non trovata nel gioco: resta quella del pannello"));
    }
    false
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn ogni_tasto_ha_le_due_versioni() {
        for n in [&b"A"[..], b"B", b"X", b"Y", b"LB", b"RB", b"LB RB", b"LT RT"] {
            let (c, t) = (numeri(n, false).unwrap(), numeri(n, true).unwrap());
            assert!(c.len() == t.len() && c.iter().all(|x| (2000..2100).contains(x)) && t.iter().all(|x| *x > 712000));
        }
        assert!(numeri(b"?", true).is_none());
    }
}
