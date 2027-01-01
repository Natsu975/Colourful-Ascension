//! Aspetto del pannello delle reliquie: tasti della tastiera al posto di quelli del controller
//! quando si usano tastiera e mouse, e lo stesso colore scelto per l'interfaccia del gioco.
use crate::{colore::{dal_blu, Rgb}, gioco::*, icone, scrivi, ui};
use std::{
    ffi::CStr,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
        Mutex,
    },
};

/// Ultimo comando usato: tastiera o mouse (altrimenti controller).
pub static TASTIERA: AtomicBool = AtomicBool::new(true);
static BASE: AtomicUsize = AtomicUsize::new(0);
static COLORE: Mutex<(u32, Option<Rgb>)> = Mutex::new((0, None));

const TASTO: usize = 0xc3a0;
const DISEGNA: usize = 0xc1e40;
const SITI: [usize; 10] = [0x146cc, 0x1470a, 0x1472c, 0x1474e, 0x15697, 0x156df, 0x15982, 0x159ae, 0x159e7, 0x173f3];

type Tasto = unsafe extern "system" fn(usize, usize, f32, *const i8, *const i8);
/// `c`: variabili prese in prestito dal pannello, altezza della scritta a +0 e disegno a +0x10; `x`: punto da cui scrivere, che va avanti.
unsafe extern "system" fn tasto(c: usize, x: usize, y: f32, nome: *const i8, testo: *const i8) {
    let base = BASE.load(SeqCst);
    let originale = std::mem::transmute::<usize, Tasto>(base + TASTO);
    let s = f32::from_bits(leggi(leggi(c)) as u32);
    let lista = leggi(leggi(leggi(c + 0x10)));
    let numeri = icone::numeri(CStr::from_ptr(nome).to_bytes(), TASTIERA.load(SeqCst));
    let fatto = match numeri {
        Some(n) if lista != 0 && s > 1. && s < 400. => icone::disegna(base, lista, &mut *(x as *mut f32), y, s, n),
        _ => false,
    };
    // senza nome il pannello aggiunge solo la scritta
    originale(c, x, y, if fatto { c"".as_ptr() } else { nome }, testo)
}
type Disegna = unsafe extern "system" fn(usize, usize);
/// Prima di mandare il disegno alla scheda video: `d` e' l'ImDrawData del pannello.
unsafe extern "system" fn disegna(d: usize, comandi: usize) {
    let c = {
        // il colore scelto si rilegge ogni tanto, non a ogni disegno
        let mut c = COLORE.lock().unwrap();
        if c.0 % 15 == 0 {
            c.1 = ui::principale();
        }
        c.0 = c.0.wrapping_add(1);
        c.1
    };
    foglio(d, c);
    if let Some(c) = c {
        for l in blocco(leggi(d + 0x18), (leggi(d + 0x10) & 0xffff_ffff).min(64)) {
            colora(l, c);
        }
    }
    let p = BASE.load(SeqCst) + DISEGNA;
    std::mem::transmute::<usize, Disegna>(p)(d, comandi)
}
/// Vertici da 20 byte: posizione, texture e colore (R nel byte basso).
unsafe fn colora(lista: usize, c: Rgb) {
    let (n, dati) = (leggi(lista + 0x20) & 0xffff_ffff, leggi(lista + 0x28));
    if n == 0 || n > 0x40000 || leggi(dati) == 0 && leggi(dati + n * 20 - 8) == 0 {
        return;
    }
    let mut prima = ([0u8; 3], [0u8; 3]);
    for i in 0..n {
        let v = (dati + i * 20 + 16) as *mut [u8; 3];
        let x = v.read_unaligned();
        if x != prima.0 {
            prima = (x, dal_blu(x, c));
        }
        v.write_unaligned(prima.1);
    }
}

/// Riquadro del foglio unico in cui il pannello tiene scritte, icone e grafica.
type Riquadro = [u16; 4];
/// Sfondo, cornici, barra di selezione, testata e tasti del controller: si riconoscono dalla misura, le icone sono da 160, 64 o 40.
fn di_grafica(r: Riquadro) -> bool {
    matches!((r[2], r[3]), (1280, 720) | (904, 140) | (956, 224) | (524, 86) | (408, 166) | (110, 110) | (66, 66))
}
struct Foglio {
    /// Pixel del foglio e colore gia' messo.
    pixel: usize,
    colore: Option<Rgb>,
    /// numero del riquadro -> (dov'e' adesso, pixel com'erano)
    originali: Vec<(usize, Riquadro, Vec<[u8; 4]>)>,
}
static FOGLIO: Mutex<Foglio> = Mutex::new(Foglio { pixel: 0, colore: None, originali: Vec::new() });
/// Il foglio e' un ImTextureData: stato +4, misure +0x24, byte per pixel +0x2c, pixel +0x30, zona da ricaricare +0x40.
unsafe fn foglio(d: usize, c: Option<Rgb>) {
    let v = leggi(d + 0x40);
    let tutti = blocco(leggi(v + 8), (leggi(v) & 0xffff_ffff).min(64));
    let Some(t) = tutti.into_iter().rev().find(|t| matches!(leggi(*t) >> 32, 0 | 2 | 3)) else { return };
    let (largo, alto, byte, pixel) = (leggi(t + 0x24) & 0xffff_ffff, leggi(t + 0x28) & 0xffff_ffff, leggi(t + 0x2c) & 0xffff_ffff, leggi(t + 0x30));
    if byte != 4 || pixel == 0 || largo > 16384 || alto > 16384 {
        return;
    }
    let mut f = FOGLIO.lock().unwrap();
    if f.pixel == pixel && f.colore == c {
        return;
    }
    // contesto -> atlante (+0x60) -> costruttore (+0xa0) -> riquadri (+0x60)
    let costruttore = leggi(leggi(leggi(BASE.load(SeqCst) + 0x15ddb08) + 0x60) + 0xa0);
    let n = leggi(costruttore + 0x60) & 0xffff_ffff;
    if n > 20000 {
        return;
    }
    let riquadri: Vec<(usize, Riquadro)> = blocco(leggi(costruttore + 0x68), n)
        .into_iter()
        .map(|x| std::array::from_fn(|i| (x >> (16 * i)) as u16))
        .enumerate()
        .filter(|(_, r)| di_grafica(*r) && r[0] as usize + r[2] as usize <= largo && r[1] as usize + r[3] as usize <= alto)
        .collect();
    let riga = |r: Riquadro, y: usize| (pixel + ((r[1] as usize + y) * largo + r[0] as usize) * 4) as *mut [u8; 4];
    let mut zona = [u16::MAX, u16::MAX, 0, 0];
    for (i, r) in riquadri {
        // la prima volta si tiene l'originale; se il foglio e' stato rifatto cambia solo il posto
        if !f.originali.iter().any(|o| o.0 == i && o.1[2..] == r[2..]) {
            // stesso posto ma misure nuove: quello di prima non vale piu'
            f.originali.retain(|o| o.0 != i);
            let mut o = Vec::with_capacity(r[2] as usize * r[3] as usize);
            for y in 0..r[3] as usize {
                o.extend_from_slice(std::slice::from_raw_parts(riga(r, y), r[2] as usize));
            }
            f.originali.push((i, r, o));
        }
        let o = f.originali.iter_mut().find(|o| o.0 == i).unwrap();
        o.1 = r;
        let mut prima = ([0u8; 3], [0u8; 3]);
        for (y, da) in o.2.chunks_exact(r[2] as usize).enumerate() {
            for (a, x) in std::slice::from_raw_parts_mut(riga(r, y), r[2] as usize).iter_mut().zip(da) {
                let k = [x[0], x[1], x[2]];
                if k != prima.0 {
                    prima = (k, c.map_or(k, |c| dal_blu(k, c)));
                }
                *a = [prima.1[0], prima.1[1], prima.1[2], x[3]];
            }
        }
        zona = [zona[0].min(r[0]), zona[1].min(r[1]), zona[2].max(r[0] + r[2]), zona[3].max(r[1] + r[3])];
    }
    if zona[2] == 0 {
        return; // la grafica non e' ancora nel foglio
    }
    (f.pixel, f.colore) = (pixel, c);
    let (stato, z) = ((t + 4) as *mut u32, (t + 0x40) as *mut Riquadro);
    if *stato == 3 {
        let g = *z;
        zona = [zona[0].min(g[0]), zona[1].min(g[1]), zona[2].max(g[0] + g[2]), zona[3].max(g[1] + g[3])];
    }
    if *stato != 2 {
        *z = [zona[0], zona[1], zona[2] - zona[0], zona[3] - zona[1]];
        *stato = 3;
    }
    scrivi(&format!("[reliquie] grafica del pannello colorata, riquadri {}", f.originali.len()));
}
/// `p`: indirizzo del pannello, gia' riconosciuto.
pub fn installa(p: usize) -> Result<(), String> {
    BASE.store(p, SeqCst);
    for s in SITI {
        devia_chiamata_in(p, s, TASTO, tasto as *const () as usize)?;
    }
    devia_chiamata_in(p, 0x1b18b, DISEGNA, disegna as *const () as usize)?;
    scrivi("[reliquie] tasti da PC e colore pronti");
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn colora_i_vertici() {
        let mut v = [0u8; 60];
        v[16..20].copy_from_slice(&[60, 90, 200, 77]);
        v[36..40].copy_from_slice(&[240, 200, 80, 255]);
        v[56..60].copy_from_slice(&[255, 255, 255, 255]);
        let mut l = [0usize; 8];
        (l[4], l[5]) = (3, v.as_ptr() as usize);
        unsafe { colora(l.as_ptr() as usize, [200, 30, 30]) };
        assert!(v[16] > 100 && v[18] < 80 && v[19] == 77, "{:?}", &v[16..20]);
        assert_eq!((&v[36..40], &v[56..60]), (&[240, 200, 80, 255][..], &[255, 255, 255, 255][..]));
    }
}
