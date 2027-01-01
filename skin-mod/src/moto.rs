//! Animazioni del menu dei colori: riceve la finestra com'e' da ferma e la restituisce in movimento.
//! Usa solo posizione, ingrandimento e colore; alla fine gli elementi sono esattamente quelli ricevuti.
use crate::{lista::{Elemento, Quadro, FUORI}, misure::{ANELLO, CASELLE, TASTINI}};
use std::collections::BTreeMap;

/// Quanto durano, in secondi.
const FINESTRA: f32 = 0.28;
const ENTRA: f32 = 0.22;
const SCIVOLA: f32 = 0.16;
const COLORE: f32 = 0.18;
/// Quando l'ultimo elemento dell'apertura e' arrivato.
const APERTA: f32 = 0.7;
/// Il primo fotogramma puo' arrivare dopo un caricamento: non deve mangiarsi l'animazione.
const SALTO: f32 = 0.05;

/// Veloce all'inizio, si ferma dolcemente.
fn frena(k: f32) -> f32 {
    1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3)
}
fn fra(a: f32, b: f32, k: f32) -> f32 {
    if k >= 1.0 { b } else { a + (b - a) * k }
}
/// Il numero dopo il prefisso: "C12" con "C" e' 12, "Cur" non lo e'. Dei preset conta solo il primo: "P3_1" e' 3.
fn numero(nome: &str, prefisso: &str) -> Option<usize> {
    nome.strip_prefix(prefisso)?.split('_').next()?.parse().ok()
}
fn uno_di(nome: &str, prefissi: &[&str]) -> bool {
    prefissi.iter().any(|p| numero(nome, p).is_some())
}

/// Cosa sta succedendo nella finestra.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Modo {
    /// Si trascina una barra o la finestra sta cambiando vista: gli elementi seguono subito.
    pub subito: bool,
    pub pad: bool,
    pub scorri: usize,
    pub gruppo: char,
}
#[derive(Clone)]
struct Via {
    da: [f32; 4],
    colore: Option<[u8; 3]>,
    t: f32,
}
pub struct Moto {
    nata: f32,
    /// Da quanto e' cambiata la lista.
    lista: f32,
    /// Da quanto e' cambiato il colore in uso.
    scelto: f32,
    modo: Option<Modo>,
    fermo: Vec<Elemento>,
    /// Gli elementi che scivolano, da dove e da quanto.
    vie: BTreeMap<String, Via>,
}
impl Moto {
    pub const fn nuovo() -> Self {
        Moto { nata: 0.0, lista: 9.0, scelto: 9.0, modo: None, fermo: vec![], vie: BTreeMap::new() }
    }
    /// Vero se c'e' ancora qualcosa che si muove.
    pub fn vivo(&self) -> bool {
        !self.fermo.is_empty() && (self.nata < APERTA || self.lista < APERTA || self.scelto < COLORE || !self.vie.is_empty())
    }
    /// `nuovo`: la finestra da ferma, solo quando e' cambiata.
    pub fn passa(&mut self, nuovo: Option<(Quadro, Modo)>, dt: f32) -> Quadro {
        let dt = dt.clamp(0.0, SALTO);
        // alla prima volta si parte da zero
        if self.modo.is_some() {
            self.nata = (self.nata + dt).min(9.0);
            self.lista = (self.lista + dt).min(9.0);
            self.scelto = (self.scelto + dt).min(9.0);
            self.vie.values_mut().for_each(|v| v.t += dt);
            self.vie.retain(|_, v| v.t < COLORE);
        }
        if let Some((q, modo)) = nuovo {
            self.cambia(q, modo);
        }
        Quadro(self.fermo.iter().map(|e| self.muovi(e)).collect())
    }
    fn cambia(&mut self, q: Quadro, modo: Modo) {
        let Some(prima) = self.modo.replace(modo) else {
            self.fermo = q.0;
            return;
        };
        let subito = modo.subito || prima.subito;
        if modo.gruppo != prima.gruppo && !subito {
            self.lista = 0.0;
        }
        if subito {
            self.vie.clear();
            self.scelto = 9.0;
        }
        let scorsa = modo.scorri != prima.scorri;
        if scorsa {
            self.vie.remove("ScR");
        }
        let vecchi = std::mem::replace(&mut self.fermo, q.0);
        for (v, n) in vecchi.iter().zip(&self.fermo).filter(|(v, n)| v.nome == n.nome && v != n) {
            let dentro = v.x > FUORI / 2.0 && n.x > FUORI / 2.0;
            let sposta = (v.x, v.y, v.sx, v.sy) != (n.x, n.y, n.sx, n.sy);
            let si = !subito && dentro && match n.nome.as_str() {
                // scorrendo la lista la scelta resta attaccata alla sua riga
                "ScR" => sposta && !scorsa,
                "ScT" | "CurV" | "CurL" => sposta,
                "AnH" | "SoB" => sposta && modo.pad,
                "Titolo" => v.testo != n.testo,
                "Dopo" => v.colore != n.colore,
                _ => false,
            };
            if n.nome == "AnS" && !subito && n.x > FUORI / 2.0 && sposta {
                self.scelto = 0.0;
            }
            if si {
                // si riparte da dove si vede adesso, anche a meta' strada
                let a = self.scivola(v);
                self.vie.insert(n.nome.clone(), Via { da: [a.x, a.y, a.sx, a.sy], colore: a.colore, t: 0.0 });
            } else {
                self.vie.remove(&n.nome);
            }
        }
    }
    /// Dove si trova un elemento che sta andando verso `e`.
    fn scivola(&self, e: &Elemento) -> Elemento {
        let mut e = e.clone();
        let Some(v) = self.vie.get(&e.nome) else { return e };
        let k = frena(v.t / SCIVOLA);
        match e.nome.as_str() {
            "Titolo" => e.x += 10.0 * (1.0 - k),
            "Dopo" => {
                let k = frena(v.t / COLORE);
                if let (Some(a), Some(b)) = (v.colore, e.colore) {
                    e.colore = Some(std::array::from_fn(|i| fra(a[i] as f32, b[i] as f32, k).round() as u8));
                }
            }
            _ => (e.x, e.y, e.sx, e.sy) = (fra(v.da[0], e.x, k), fra(v.da[1], e.y, k), fra(v.da[2], e.sx, k), fra(v.da[3], e.sy, k)),
        }
        e
    }
    fn muovi(&self, fermo: &Elemento) -> Elemento {
        let mut e = self.scivola(fermo);
        let nome = fermo.nome.as_str();
        if e.x < FUORI / 2.0 || nome.starts_with("Fondo") {
            return e;
        }
        if self.scelto < COLORE {
            self.scegli(&mut e);
        }
        let riga = numero(nome, "R").or(numero(nome, "Q")).map(|n| n as f32);
        if let Some(n) = riga.filter(|_| self.lista < APERTA) {
            e.x = self.entra(e.x, self.lista - 0.012 * n, -16.0);
        }
        if self.nata >= APERTA {
            return e;
        }
        // apertura: la finestra arriva da sinistra, il contenuto un pezzo dopo l'altro
        let [cx, cy, passo, riga_dopo, ..] = CASELLE[0].map(|v| v as f32);
        let [tx, ty, largo, alto, _] = TASTINI[0].map(|v| v as f32);
        if let Some(n) = riga {
            e.x = self.entra(e.x, self.nata - 0.1 - 0.022 * n, -16.0);
        } else if uno_di(nome, &["O", "W"]) {
            let (x, y) = ((fermo.x - tx).max(0.0) / largo, (fermo.y - ty).max(0.0) / alto);
            let t = self.nata - 0.06 - 0.08 * x - 0.04 * y.floor();
            (e.x, e.y) = self.sale(e.x, e.y, t, 6.0);
        } else if uno_di(nome, &["FC", "C", "FU", "U", "FP", "P", "N"]) {
            let (x, y) = ((fermo.x - cx).max(0.0) / passo, (fermo.y - cy).max(0.0) / riga_dopo);
            (e.x, e.y) = self.sale(e.x, e.y, self.nata - 0.14 - 0.014 * (x.floor() + y.floor()), 8.0);
        } else if ["ScR", "ScT", "SoR", "SoT", "SoB", "AnH", "AnS"].contains(&nome) {
            e.x = self.entra(e.x, self.nata - 0.38, 0.0);
        }
        if e.x > FUORI / 2.0 {
            e.x -= 28.0 * (1.0 - frena(self.nata / FINESTRA));
        }
        e
    }
    /// Prima del suo momento non si vede, poi arriva di lato.
    fn entra(&self, x: f32, t: f32, da: f32) -> f32 {
        if t < 0.0 || x < FUORI / 2.0 { FUORI } else { x + da * (1.0 - frena(t / ENTRA)) }
    }
    fn sale(&self, x: f32, y: f32, t: f32, da: f32) -> (f32, f32) {
        (self.entra(x, t, 0.0), y + da * (1.0 - frena(t.max(0.0) / ENTRA)))
    }
    /// Il colore appena scelto: la casella si schiaccia e l'anello le si chiude intorno.
    fn scegli(&self, e: &mut Elemento) {
        let k = 1.0 - frena(self.scelto / COLORE);
        let anello = e.nome == "AnS";
        let (s, w, h) = if anello {
            (1.0 + 0.3 * k, ANELLO[0] * e.sx, ANELLO[1] * e.sy)
        } else if numero(&e.nome, "C").is_some() && self.fermo.iter().any(|a| a.nome == "AnS" && (a.x + ANELLO[2] - e.x).abs() < 0.5 && (a.y + ANELLO[2] - e.y).abs() < 0.5) {
            (1.0 - 0.16 * k, CASELLE[0][5] as f32, CASELLE[0][6] as f32)
        } else {
            return;
        };
        (e.x, e.y) = (e.x - w * (s - 1.0) / 2.0, e.y - h * (s - 1.0) / 2.0);
        (e.sx, e.sy) = (e.sx * s, e.sy * s);
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    const MODO: Modo = Modo { subito: false, pad: false, scorri: 0, gruppo: 'T' };
    fn el(nome: &str, x: f32, y: f32) -> Elemento {
        Elemento { nome: nome.into(), x, y, sx: 1.0, sy: 1.0, colore: None, testo: None }
    }
    fn dove(q: &Quadro, n: &str) -> (f32, f32) {
        q.0.iter().find(|e| e.nome == n).map(|e| (e.x, e.y)).unwrap()
    }
    fn aperto(v: Vec<Elemento>) -> Moto {
        let mut m = Moto::nuovo();
        m.passa(Some((Quadro(v), MODO)), 0.0);
        (0..40).for_each(|_| drop(m.passa(None, 0.02)));
        assert!(!m.vivo());
        m
    }
    #[test]
    fn numeri() {
        assert_eq!((numero("C12", "C"), numero("Cur", "C"), numero("P3_1", "P"), numero("FC4", "F")), (Some(12), None, Some(3), None));
    }
    #[test]
    fn apertura() {
        let v = vec![el("FondoO", 0.0, 0.0), el("Pann", 50.0, 284.0), el("R0", 84.0, 417.0), el("R5", 84.0, 627.0), el("C0", 520.0, 534.0), el("C15", 870.0, 584.0), el("ScR", 66.0, 412.0), el("AnH", FUORI, 0.0)];
        let mut m = Moto::nuovo();
        // un primo fotogramma lunghissimo non salta l'apertura
        let q = m.passa(Some((Quadro(v.clone()), MODO)), 5.0);
        assert!(m.vivo() && dove(&q, "FondoO").0 == 0.0 && dove(&q, "Pann").0 < 30.0 && dove(&q, "R0").0 == FUORI && dove(&q, "C0").0 == FUORI);
        let mut q = q;
        (0..8).for_each(|_| q = m.passa(None, 0.02));
        // a 0,16 secondi le prime righe ci sono, le ultime no
        assert!(dove(&q, "R0").0 > 0.0 && dove(&q, "R5").0 == FUORI && dove(&q, "C0").0 > 0.0 && dove(&q, "C15").0 == FUORI);
        (0..40).for_each(|_| q = m.passa(None, 0.02));
        assert!(q.0 == v && !m.vivo());
    }
    #[test]
    fn scelta_che_scivola() {
        let mut m = aperto(vec![el("ScR", 66.0, 412.0)]);
        let q = m.passa(Some((Quadro(vec![el("ScR", 66.0, 622.0)]), MODO)), 0.0);
        assert!(dove(&q, "ScR").1 == 412.0 && m.vivo());
        let meta = dove(&m.passa(None, 0.04), "ScR").1;
        assert!(meta > 412.0 && meta < 622.0);
        // cambiando idea a meta' strada non salta
        let q = m.passa(Some((Quadro(vec![el("ScR", 66.0, 454.0)]), MODO)), 0.0);
        assert!((dove(&q, "ScR").1 - meta).abs() < 0.01);
        // scorrendo la lista va subito al suo posto, e anche trascinando
        for modo in [Modo { scorri: 1, ..MODO }, Modo { subito: true, ..MODO }] {
            let y = 412.0 + 42.0 * modo.scorri as f32;
            assert_eq!(dove(&m.passa(Some((Quadro(vec![el("ScR", 66.0, y)]), modo)), 0.0), "ScR").1, y);
        }
    }
    #[test]
    fn colore_scelto() {
        let con = |x: f32, c| vec![Elemento { colore: Some(c), ..el("Dopo", 524.0, 348.0) }, el("C0", 520.0, 534.0), el("C3", 670.0, 534.0), el("AnS", x, 532.5)];
        let mut m = aperto(con(518.5, [0, 0, 0]));
        m.passa(Some((Quadro(con(668.5, [200, 100, 0])), MODO)), 0.0);
        let q = m.passa(None, 0.03);
        let c = q.0[0].colore.unwrap();
        assert!(c[0] > 0 && c[0] < 200 && q.0[1].sx == 1.0 && q.0[2].sx < 1.0 && q.0[3].sx > 1.0);
        let mut q = q;
        (0..12).for_each(|_| q = m.passa(None, 0.02));
        assert!(q.0 == con(668.5, [200, 100, 0]) && !m.vivo());
    }
    #[test]
    fn lista_nuova() {
        let mut m = aperto(vec![el("R0", 84.0, 417.0), el("R9", 84.0, 795.0)]);
        let q = m.passa(Some((Quadro(vec![el("R0", 84.0, 417.0), el("R9", 84.0, 795.0)]), Modo { gruppo: 'V', ..MODO })), 0.0);
        assert!(dove(&q, "R0").0 == 68.0 && dove(&q, "R9").0 == FUORI && m.vivo());
    }
}
