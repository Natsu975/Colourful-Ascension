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
/// OKLab: luce e tinta come si vedono, uguali sul chiaro e sullo scuro.
pub fn lab(c: Rgb) -> [f32; 3] {
    let [r, g, b] = c.map(|x| {
        let x = x as f32 / 255.0;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s]
}
/// Da OKLab a colore; se lo schermo non ce l'ha si toglie un po' di tinta, non di luce.
pub fn da_lab([l, a, b]: [f32; 3]) -> Rgb {
    let luci = |k: f32| {
        let (a, b) = (a * k, b * k);
        let [l, m, s] = [l + 0.3963377774 * a + 0.2158037573 * b, l - 0.1055613458 * a - 0.0638541728 * b, l - 0.0894841775 * a - 1.2914855480 * b].map(|x| x * x * x);
        [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s]
    };
    let dentro = |v: &[f32; 3]| v.iter().all(|x| (-0.0005..=1.0005).contains(x));
    let k = (0..=40).rev().map(|k| k as f32 / 40.0).find(|k| dentro(&luci(*k))).unwrap_or(0.0);
    luci(k).map(|x| {
        let x = x.clamp(0.0, 1.0);
        ((if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
    })
}
/// Un po' di `b` dentro `a`, poi la luce moltiplicata.
pub fn verso(a: Rgb, b: Rgb, quanto: f32, luce: f32) -> Rgb {
    let (a, b) = (lab(a), lab(b));
    let c: [f32; 3] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * quanto);
    let l = (c[0] * luce).clamp(0.06, 0.96);
    // mischiando due tinte diverse il colore si spegne: si riporta vivo quanto loro. Poi cala con la luce, come in un'ombra vera
    let viva = |x: [f32; 3]| x[1].hypot(x[2]);
    let k = ((viva(a) + (viva(b) - viva(a)) * quanto) / viva(c).max(1e-4)).clamp(1.0, 1.4) * (l / c[0].max(0.02)).min(1.0);
    da_lab([l, c[1] * k, c[2] * k])
}
/// Fin dove si puo' schiarire un colore (luce OKLab) prima che sbiadisca: il rosso resta rosso e non diventa rosa.
pub fn vivo(c: Rgb) -> f32 {
    let m = c.iter().copied().max().unwrap() as f32 / 255.0;
    let m = if m <= 0.04045 { m / 12.92 } else { ((m + 0.055) / 1.055).powf(2.4) };
    (lab(c)[0].max(0.02) / m.max(1e-4).cbrt()).clamp(0.02, 1.0)
}
/// Quanto due colori sono diversi: la tinta conta piu' della luce, come nello shader.
pub fn distanza(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (lab(a), lab(b));
    (a[0] - b[0]).powi(2) + 9.0 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
}
/// Solo un'ombra o una sfumatura dello stesso colore, non una tinta diversa.
pub fn sfumatura(a: Rgb, b: Rgb) -> bool {
    let (a, b) = (lab(a), lab(b));
    // fra colori quasi neri la tinta non si distingue: un blu scurissimo su grigio scuro e' solo ombra
    let limite = if a[0].max(b[0]) < 0.32 { 0.06 } else { 0.05 };
    (a[0] - b[0]).abs() < 0.25 && (a[1] - b[1]).hypot(a[2] - b[2]) < limite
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
    for c in [[0, 0, 0], [255, 255, 255], [110, 20, 35], [32, 86, 106], [201, 162, 75], [255, 0, 255]] {
        assert!(da_lab(lab(c)).iter().zip(c).all(|(x, y)| x.abs_diff(y) <= 1), "{c:?} -> {:?}", da_lab(lab(c)));
        let (chiaro, scuro) = (verso(c, c, 0.4, 1.2), verso(c, c, 0.4, 0.7));
        assert!(lab(chiaro)[0] >= lab(c)[0] - 0.05 && (c == [0, 0, 0] || lab(scuro)[0] < lab(c)[0]), "{c:?}: {chiaro:?} {scuro:?}");
    }
}
