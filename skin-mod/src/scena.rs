//! Elementi della schermata del gioco: trovarli per nome, spostarli, colorarli, scriverci.
use crate::gioco::*;

#[repr(C, align(16))]
struct Spazio([u8; 0x100]);
/// Cambia insieme posizione, grandezza e trasparenza di un elemento.
pub const DISPONI: usize = 0xed20c0;
pub struct Pezzo(Box<Spazio>);
impl Pezzo {
    /// `radice`: l'oggetto grafico della finestra; `nome` per esempio "Skin/Cur".
    pub unsafe fn trova(radice: usize, nome: &str) -> Option<Pezzo> {
        let mut m = Box::new(Spazio([0; 0x100]));
        let n = format!("{nome}\0");
        f::<unsafe extern "C" fn(usize, usize, *const u8) -> usize>(0x792fa0)(radice, &mut *m as *mut _ as usize, n.as_ptr());
        let p = Pezzo(m);
        p.valore().map(|_| ()).map(|_| p)
    }
    /// Valore grafico, se l'elemento esiste davvero.
    unsafe fn valore(&self) -> Option<usize> {
        let o = &*self.0 as *const _ as usize;
        let g: unsafe extern "system" fn(usize) -> usize = std::mem::transmute(leggi(leggi(o) + 8));
        let v = g(o);
        (v != 0 && *((v + 0x20) as *const u32) & 0x8f >= 2).then_some(v)
    }
    pub unsafe fn sposta(&self, x: f32, y: f32) {
        if let Some(v) = self.valore() {
            f::<unsafe extern "system" fn(usize, f32, f32) -> usize>(0xed0cc0)(v, x, y);
        }
    }
    /// Ingrandimento, 1 = com'e' nel file.
    pub unsafe fn scala(&self, x: f32, y: f32) {
        if let Some(v) = self.valore() {
            f::<unsafe extern "system" fn(usize, *const [f32; 2]) -> usize>(0xed0f30)(v, &[x, y]);
        }
    }
    /// Posizione, ingrandimento e trasparenza (da 0 a 1) in una volta sola.
    pub unsafe fn disponi(&self, x: f32, y: f32, sx: f32, sy: f32, alfa: f32) {
        if let Some(v) = self.valore() {
            let mut m = Spazio([0; 0x100]);
            let mut metti = |dove: usize, b: &[u8]| m.0[dove..dove + b.len()].copy_from_slice(b);
            // x, y, poi dopo la rotazione le due grandezze e la trasparenza, queste in centesimi
            for (dove, n) in [(0, x), (8, y), (0x18, sx * 100.0), (0x20, sy * 100.0), (0x28, alfa * 100.0)] {
                metti(dove, &(n as f64).to_le_bytes());
            }
            // le due matrici di chi usa il 3D: ferme, come le prepara il gioco (0xed0cc0)
            for dove in [0x60, 0x74, 0x88, 0x90, 0x9c + 0x8, 0x9c + 0x1c, 0x9c + 0x30] {
                metti(dove, &1f32.to_le_bytes());
            }
            // quali valori contano: x, y, le due grandezze e la trasparenza
            metti(0xd4, &0x3bu16.to_le_bytes());
            f::<unsafe extern "system" fn(usize, *const Spazio) -> usize>(DISPONI)(v, &m);
        }
    }
    pub unsafe fn colora(&self, c: [u8; 3]) {
        if let Some(v) = self.valore() {
            f::<unsafe extern "system" fn(usize, u32) -> usize>(0xed0730)(v, u32::from_le_bytes([c[0], c[1], c[2], 255]));
        }
    }
    pub unsafe fn scrivi(&self, t: &str) {
        if let Some(v) = self.valore() {
            let w: Vec<u16> = t.encode_utf16().chain([0]).collect();
            f::<unsafe extern "system" fn(usize, *const u16) -> u8>(0xed1140)(v, w.as_ptr());
        }
    }
}
impl Drop for Pezzo {
    fn drop(&mut self) {
        unsafe {
            let o = &mut *self.0 as *mut _ as usize;
            *(o as *mut usize) = rva(0x2be4990);
            f::<unsafe extern "system" fn(usize)>(0xecaae0)(o + 0x28);
        }
    }
}
