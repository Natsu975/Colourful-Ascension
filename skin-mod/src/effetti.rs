//! Colori degli effetti: evocazioni, spiriti e abilita' della Rediviva, ulti del Giustiziere.
//! Le fiamme sono effetti FXR gia' elaborati dal gioco, gli spiriti righe di PhantomParam: si cambiano i colori in memoria,
//! tenendo gli originali per poterli rimettere.
use crate::{colore::{in_hsv, Rgb}, gioco::*, scrivi, tabelle};
use std::{collections::HashMap, sync::Mutex};
use windows::Win32::System::{Diagnostics::Debug::WriteProcessMemory, Threading::GetCurrentProcess};

pub const FIAMME: &str = "@evocazioni";
pub const SPIRITI: &str = "@spiriti";
pub const CHIAVI: [(&str, &str); 2] = [(FIAMME, "Fiamme delle evocazioni"), (SPIRITI, "Spiriti evocati")];
/// A chi appartiene un effetto: 0 fiamme delle evocazioni (dagli effetti 295201-295204), 1 abilita' della Rediviva, 2 abilita' e ulti
/// del Giustiziere. Il gioco numera gli effetti di ogni eroe 6N0000; quelli della bestia stanno anche in 806000-806211.
/// 3 la scia delle aquile che portano in partita (animazioni 69300-69400 del giocatore).
/// Si tingono solo le luci azzurre: polvere, sangue e scintille hanno colori caldi e restano com'erano.
const AQUILE: usize = 3;
fn famiglia(numero: usize) -> Option<usize> {
    match numero {
        601041..=601043 | 601051..=601054 => Some(0),
        603050 | 650000..=659999 => Some(1),
        670000..=679999 | 806000..=806211 => Some(2),
        807219..=807230 => Some(AQUILE),
        _ => None,
    }
}
/// Righe di PhantomParam usate dagli effetti 295000, 295005 e 295200.
const RIGHE: [i32; 3] = [200, 201, 371];
/// Colori originali mostrati nell'anteprima: bordo, fiamma e cuore; alone e corpo dello spirito.
pub const ANTEPRIMA: [(&str, Rgb, f32); 5] = [(FIAMME, [56, 110, 255], 1.3), (FIAMME, [140, 170, 230], 1.3), (FIAMME, [222, 232, 240], 1.3), (SPIRITI, [200, 225, 255], 3.0), (SPIRITI, [45, 90, 150], 3.0)];

/// Skin della Rediviva: BD_M_5050, 5150, 5250...
pub fn rediviva<'a>(mut nomi: impl Iterator<Item = &'a str>) -> bool {
    nomi.any(|n| n.get(..9).is_some_and(|x| x.to_lowercase().starts_with("bd_m_5") && x.ends_with("50")))
}
/// Porta una luce azzurrina al colore scelto, tenendone la forza (puo' superare 1). `forza`: quanto si tinge cio' che e' quasi bianco.
pub fn tingi(x: [f32; 3], c: Rgb, forza: f32) -> [f32; 3] {
    let v = x[0].max(x[1]).max(x[2]);
    let s = if v > 0.0 { 1.0 - x[0].min(x[1]).min(x[2]) / v } else { 0.0 };
    if s < 0.03 || x[2] < v {
        return x; // bianchi, grigi e colori caldi restano com'erano
    }
    let tv = in_hsv(c).2;
    std::array::from_fn(|i| {
        let puro = if tv > 0.0 { c[i] as f32 / 255.0 / tv } else { 1.0 };
        v * (1.0 + (puro - 1.0) * (s * forza).min(1.0)) * (0.35 + 0.65 * tv)
    })
}
pub fn tingi_byte(x: Rgb, c: Rgb, forza: f32) -> Rgb {
    tingi(x.map(|v| v as f32 / 255.0), c, forza).map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8)
}
/// Tinta di una luce. La scia delle aquile e' verde acqua tenue: si riconosce anche quando il verde supera di poco il blu, e si tinge di piu'.
fn luce(x: [f32; 3], c: Rgb, famiglia: usize) -> [f32; 3] {
    if famiglia != AQUILE {
        return tingi(x, c, 1.3);
    }
    let acqua = x[1] > x[2] && x[2] > x[1] * 0.85 && x[0] <= x[2];
    let t = tingi(if acqua { [x[0], x[2], x[1]] } else { x }, c, 2.0);
    if acqua && t == [x[0], x[2], x[1]] { x } else { t }
}
/// Dove stanno i colori in un blocco di valori: uno fisso (4 numeri) o una sequenza (1 numero, minimo, massimo, n tempi, n colori).
fn colori(tipo: u16, n: usize) -> Vec<usize> {
    match (tipo, n) {
        (0x23, 4) => vec![0],
        (0x43, n) if n >= 14 && (n - 9) % 5 == 0 => {
            let k = (n - 9) / 5;
            [1, 5].into_iter().chain((0..k).map(|i| 9 + k + 4 * i)).collect()
        }
        _ => vec![],
    }
}
fn tinti(o: &[f32], tipo: u16, c: Rgb, famiglia: usize) -> Vec<f32> {
    let mut v = o.to_vec();
    for i in colori(tipo, o.len()) {
        v[i..i + 3].copy_from_slice(&luce([o[i], o[i + 1], o[i + 2]], c, famiglia));
    }
    v
}
fn byte_(a: usize, n: usize) -> Option<Vec<u8>> {
    let mut v: Vec<u8> = blocco(a, n.div_ceil(8)).iter().flat_map(|x| x.to_le_bytes()).collect();
    v.truncate(n);
    (v.len() == n).then_some(v)
}
fn u32_(d: &[u8], o: usize) -> usize {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize
}
/// Blocchi di colori di un effetto gia' elaborato: tipo, indirizzo, quanti numeri.
fn blocchi(a: usize, numero: usize) -> Vec<(u16, usize, usize)> {
    let Some(t) = byte_(a, 128) else { return vec![] };
    let (da, n) = (u32_(&t, 64), u32_(&t, 68));
    if &t[..4] != b"FXR\0" || u32_(&t, 12) != numero || n > 4096 {
        return vec![];
    }
    let Some(p) = byte_(a + da, 40 * n) else { return vec![] };
    p.chunks(40)
        .map(|e| (u16::from_le_bytes([e[0], e[1]]), u64::from_le_bytes(e[16..24].try_into().unwrap()) as usize, u32_(e, 8)))
        .filter(|(t, dove, n)| *n < 400 && *dove > 0x1_0000_0000 && !colori(*t, *n).is_empty())
        .collect()
}
/// L'elenco degli effetti del gioco, se e' gia' pronto: testa e quanti sono.
fn lista() -> Option<(usize, usize)> {
    let g = leggi(rva(0x4699738));
    let o = leggi(g + 0x28);
    if g == 0 || leggi(g) != rva(0x31256b8) || leggi(o) != rva(0x3149dc0) {
        return None;
    }
    let m = leggi(o + 0x60);
    Some((leggi(m + 0x20), leggi(m + 0x28))).filter(|x| x.0 != 0 && x.1 <= 0x20000)
}
/// Effetti che ci interessano, con le luci azzurre di ognuno.
fn elenco((testa, n): (usize, usize)) -> Vec<Effetto> {
    let mut r = vec![];
    let mut x = leggi(testa);
    for _ in 0..n {
        let w = blocco(x, 4);
        if x == testa || w.len() < 4 {
            break;
        }
        let numero = w[2] & 0xffff_ffff;
        if let Some(famiglia) = famiglia(numero) {
            let dati = leggi(w[3]);
            let luci: Vec<_> = blocchi(dati, numero).into_iter().filter(|b| byte_(b.1, 4 * b.2).is_some_and(|d| azzurro(&numeri(&d), b.0, famiglia))).collect();
            if !luci.is_empty() {
                r.push(Effetto { famiglia, posto: w[3], dati, luci });
            }
        }
        x = w[0];
    }
    r
}
fn numeri(d: &[u8]) -> Vec<f32> {
    d.chunks(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect()
}
/// C'e' almeno un colore che `luce` cambierebbe.
fn azzurro(o: &[f32], tipo: u16, famiglia: usize) -> bool {
    colori(tipo, o.len()).into_iter().any(|i| {
        let x = [o[i], o[i + 1], o[i + 2]];
        x.iter().all(|v| (0.0..1e4).contains(v)) && luce(x, [255, 0, 0], famiglia) != x
    })
}
struct Effetto {
    famiglia: usize,
    /// dove il gioco tiene il puntatore ai dati, e quanto valeva
    posto: usize,
    dati: usize,
    luci: Vec<(u16, usize, usize)>,
}
#[derive(Default)]
struct Stato {
    lista: Option<(usize, usize)>,
    effetti: Vec<Effetto>,
    /// ultimi colori portati a ogni famiglia
    portati: [Option<Rgb>; 4],
    /// indirizzo -> valori originali e ultimi scritti
    fatti: HashMap<usize, (Vec<u8>, Vec<u8>)>,
    giri: u32,
    detto: Option<([usize; 4], usize)>,
}
static STATO: Mutex<Option<Stato>> = Mutex::new(None);
impl Stato {
    /// Scrive `nuovi(originali)` se serve; None = originali.
    fn porta(&mut self, a: usize, n: usize, nuovi: Option<&dyn Fn(&[u8]) -> Vec<u8>>) -> bool {
        if nuovi.is_none() && !self.fatti.contains_key(&a) {
            return false;
        }
        let Some(ora) = byte_(a, n) else { return false };
        // se non e' quello scritto da noi il gioco ha ricaricato: e' un nuovo originale
        let orig = self.fatti.get(&a).filter(|x| x.1 == ora).map_or(ora.clone(), |x| x.0.clone());
        let voluti = nuovi.map_or(orig.clone(), |f| f(&orig));
        let fatto = voluti == ora || unsafe { WriteProcessMemory(GetCurrentProcess(), a as _, voluti.as_ptr() as _, n, None) }.is_ok();
        if nuovi.is_none() {
            self.fatti.remove(&a);
        } else if fatto {
            self.fatti.insert(a, (orig, voluti));
        }
        fatto
    }
}
/// Ogni mezzo secondo: porta luci (una per famiglia) e spiriti ai colori scelti.
pub fn porta(luci: [Option<Rgb>; 4], spiriti: Option<Rgb>) {
    let mut s = STATO.lock().unwrap();
    let s = s.get_or_insert_with(Stato::default);
    if luci.iter().all(|x| x.is_none()) && spiriti.is_none() && s.fatti.is_empty() {
        return;
    }
    s.giri += 1;
    // il gioco ha aggiunto o ricaricato effetti: si rifa' l'elenco
    let ora = lista();
    if s.giri % 4 == 1 && (ora != s.lista || s.effetti.iter().any(|e| leggi(e.posto) != e.dati)) {
        // si torna agli originali prima di rileggerli, cosi' le luci gia' tinte si riconoscono ancora
        let vecchi = std::mem::take(&mut s.effetti);
        for (_, dove, n) in vecchi.iter().filter(|e| leggi(e.posto) == e.dati).flat_map(|e| &e.luci) {
            s.porta(*dove, 4 * n, None);
        }
        let dentro: std::collections::HashSet<usize> = RIGHE.into_iter().filter_map(|id| tabelle::posto_riga(tabelle::FANTASMI, id)).map(|a| a + 20).collect();
        s.fatti.retain(|a, _| dentro.contains(a));
        s.effetti = ora.map_or(vec![], elenco);
        s.lista = ora;
        s.portati = [None; 4];
    }
    let effetti = std::mem::take(&mut s.effetti);
    let mut a = s.detto.map_or([0; 4], |x| x.0);
    for (k, c) in luci.into_iter().enumerate() {
        if s.portati[k] == c {
            continue;
        }
        s.portati[k] = c;
        a[k] = 0;
        for e in effetti.iter().filter(|e| e.famiglia == k && leggi(e.posto) == e.dati) {
            for (tipo, dove, n) in &e.luci {
                let f = |d: &[u8]| tinti(&numeri(d), *tipo, c.unwrap_or_default(), k).iter().flat_map(|x| x.to_le_bytes()).collect();
                a[k] += s.porta(*dove, 4 * n, c.is_some().then_some(&f)) as usize;
            }
        }
    }
    s.effetti = effetti;
    let mut b = 0;
    for id in RIGHE {
        if let Some(dove) = tabelle::posto_riga(tabelle::FANTASMI, id) {
            // cinque colori da tre byte dopo cinque numeri: bordo, fronte, diffuso, riflesso, luce
            let f = |d: &[u8]| d.chunks(3).flat_map(|x| tingi_byte([x[0], x[1], x[2]], spiriti.unwrap_or_default(), 3.0)).collect();
            b += s.porta(dove + 20, 15, spiriti.is_some().then_some(&f)) as usize;
        }
    }
    if s.detto != Some((a, b)) {
        s.detto = Some((a, b));
        scrivi(&format!("[effetti] {} effetti trovati; luci cambiate: evocazioni {}, Rediviva {}, Giustiziere {}, aquile {}; spiriti {b}", s.effetti.len(), a[0], a[1], a[2], a[3]));
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn fiamme() {
        // sequenza vera dell'effetto 601042
        let o = [0.0, 0.22, 0.43, 1.0, 0.0, 0.22, 0.43, 1.0, 1.0, 0.0, 0.5, 1.0, 0.22, 0.43, 1.0, 0.0, 0.22, 0.43, 1.0, 1.0, 0.22, 0.43, 1.0, 1.0];
        assert_eq!(colori(0x43, 24), [1, 5, 12, 16, 20]);
        assert_eq!(colori(0x43, 29).len(), 6);
        assert!(colori(0x43, 23).is_empty() && colori(0x13, 24).is_empty());
        let v = tinti(&o, 0x43, [255, 0, 0], 0);
        for i in colori(0x43, 24) {
            assert!(v[i] > 0.9 && v[i + 1] < 0.1 && v[i + 2] < 0.1);
        }
        // tempi e trasparenze non si toccano
        assert_eq!((v[0], &v[9..12], v[15], v[19]), (0.0, &o[9..12], 0.0, 1.0));
        assert!(azzurro(&o, 0x43, 0) && !azzurro(&[0.5, 0.44, 0.38, 1.0], 0x23, 0) && !azzurro(&[f32::NAN, 0.0, 1.0, 1.0], 0x23, 0));
        assert_eq!([601042, 650630, 675170, 806030, 807224, 271000].map(famiglia), [Some(0), Some(1), Some(2), Some(2), Some(AQUILE), None]);
        assert_eq!(tinti(&[5.0, 5.0, 5.0, 1.0], 0x23, [255, 0, 0], 0), [5.0, 5.0, 5.0, 1.0]);
    }
    #[test]
    fn scia_delle_aquile() {
        // luci vere degli effetti 807224 e 807222
        for x in [[0.53, 0.96, 0.97], [0.68, 0.83, 0.78]] {
            let t = luce(x, [217, 31, 26], AQUILE);
            assert!(t[0] > t[1] * 1.4 && t[0] > t[2] * 1.4, "{t:?}");
        }
        // bianco e colori caldi restano; gli altri effetti non riconoscono il verde
        for x in [[1.0; 3], [1.0, 0.87, 0.62], [0.58, 0.67, 0.36]] {
            assert_eq!(luce(x, [217, 31, 26], AQUILE), x);
        }
        assert_eq!(luce([0.68, 0.83, 0.78], [217, 31, 26], 2), [0.68, 0.83, 0.78]);
    }
    #[test]
    fn spiriti_e_skin() {
        let r = tingi_byte([200, 225, 255], [40, 200, 60], 3.0);
        assert!(r[1] > r[0] && r[1] > r[2]);
        assert_eq!(tingi_byte([255; 3], [40, 200, 60], 3.0), [255; 3]);
        assert!(rediviva(["BD_M_5250_a"].into_iter()) && !rediviva(["BD_M_5270[Body]_a", "WP_A_5052_a"].into_iter()));
    }
    #[test]
    fn scrive_e_rimette() {
        let v: Box<[u8; 24]> = Box::new([7; 24]);
        let a = v.as_ptr() as usize;
        let mut s = Stato::default();
        assert!(!s.porta(a, 15, None));
        assert!(s.porta(a, 15, Some(&|d| d.iter().map(|x| x + 1).collect())));
        assert!(s.porta(a, 15, Some(&|d| d.iter().map(|x| x + 2).collect())));
        assert_eq!(byte_(a, 16).unwrap()[..], [9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 7]);
        s.porta(a, 15, None);
        assert!(byte_(a, 24).unwrap().iter().all(|x| *x == 7) && s.fatti.is_empty());
    }
}
