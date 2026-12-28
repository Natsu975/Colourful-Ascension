//! Conversioni di colore e palette modificabile, salvata in skin_palette.txt accanto alla mod.
use std::{path::PathBuf, sync::Mutex};
pub type Rgb = [u8; 3];
pub fn da_hsv(h: f32, s: f32, v: f32) -> Rgb {
    let k = |n: f32| {
        let t = (n + h * 6.0) % 6.0;
        ((v - v * s * t.min(4.0 - t).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    [k(5.0), k(3.0), k(1.0)]
}
pub fn in_hsv(c: Rgb) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|x| x as f32 / 255.0);
    let (v, m) = (r.max(g).max(b), r.min(g).min(b));
    let d = v - m;
    let h = if d == 0.0 {
        0.0
    } else if v == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if v == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, if v == 0.0 { 0.0 } else { d / v }, v)
}
pub fn hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}
pub fn da_hex(t: &str) -> Option<Rgb> {
    let t = t.trim().trim_start_matches('#');
    let n = u32::from_str_radix(t, 16).ok().filter(|_| t.len() == 6)?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
/// Come `dal_blu` in colora.hlsl: solo le tinte blu diventano `c`.
pub fn dal_blu(x: Rgb, c: Rgb) -> Rgb {
    let (h, s, v) = in_hsv(x);
    let h = h * 6.0;
    let gradino = |a: f32, b: f32| {
        let t = ((h - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let peso = if s == 0.0 { 0.0 } else { gradino(2.75, 3.15) * (1.0 - gradino(4.35, 4.7)) };
    let tv = c.iter().copied().max().unwrap() as f32 / 255.0;
    std::array::from_fn(|i| {
        let puro = if tv > 0.0 { c[i] as f32 / 255.0 / tv } else { 1.0 };
        let n = v * (1.0 + (puro - 1.0) * (s * 1.15).min(1.0)) * (0.2 + 0.8 * tv);
        let o = x[i] as f32 / 255.0;
        ((o + (n - o) * peso) * 255.0).round().clamp(0.0, 255.0) as u8
    })
}
/// Punto di partenza: ogni casella si puo' poi cambiare.
const INIZIALE: [Rgb; 16] = [
    [242, 242, 242], [128, 128, 133], [33, 33, 38], [217, 31, 26], [128, 13, 31], [242, 115, 26], [230, 173, 56], [204, 178, 133],
    [115, 71, 41], [64, 153, 51], [20, 140, 107], [102, 184, 242], [31, 64, 204], [26, 33, 82], [128, 51, 191], [242, 128, 173],
];
static PALETTE: Mutex<[Rgb; 16]> = Mutex::new(INIZIALE);
static DOVE: Mutex<Option<PathBuf>> = Mutex::new(None);
pub fn palette() -> [Rgb; 16] {
    *PALETTE.lock().unwrap()
}
pub fn carica(p: PathBuf) {
    if let Ok(t) = std::fs::read_to_string(&p) {
        let mut v = PALETTE.lock().unwrap();
        for (c, r) in v.iter_mut().zip(t.lines()) {
            if let Some(x) = da_hex(r) {
                *c = x;
            }
        }
    }
    *DOVE.lock().unwrap() = Some(p);
}
pub fn cambia(i: usize, c: Rgb) {
    let mut v = PALETTE.lock().unwrap();
    v[i] = c;
    if let Some(p) = DOVE.lock().unwrap().as_ref() {
        let _ = std::fs::write(p, v.iter().map(|c| hex(*c) + "\n").collect::<String>());
    }
}
#[cfg(test)]
#[test]
fn conversioni() {
    assert_eq!(da_hsv(0.0, 1.0, 1.0), [255, 0, 0]);
    assert_eq!(da_hsv(1.0 / 3.0, 1.0, 1.0), [0, 255, 0]);
    assert_eq!(da_hsv(2.0 / 3.0, 1.0, 0.5), [0, 0, 128]);
    for r in (0..=255u8).step_by(15) {
        for g in (0..=255u8).step_by(15) {
            for b in (0..=255u8).step_by(15) {
                let (h, s, v) = in_hsv([r, g, b]);
                let c = da_hsv(h, s, v);
                assert!(c.iter().zip([r, g, b]).all(|(x, y)| x.abs_diff(y) <= 1), "{r} {g} {b} -> {c:?}");
            }
        }
    }
    assert_eq!(da_hex(&hex([1, 171, 255])), Some([1, 171, 255]));
}
