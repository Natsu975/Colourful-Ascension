//! Accesso al codice e alla memoria del gioco.
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
};
use windows::Win32::System::{
    Diagnostics::Debug::{FlushInstructionCache, ReadProcessMemory},
    LibraryLoader::GetModuleHandleW,
    Memory::*,
    Threading::GetCurrentProcess,
};

const DATA_EXE: u32 = 0x69e0dc2a;
static BASE: AtomicUsize = AtomicUsize::new(0);

pub fn rva(r: usize) -> usize {
    BASE.load(SeqCst) + r
}
pub unsafe fn f<T: Copy>(r: usize) -> T {
    let p = rva(r);
    std::mem::transmute_copy(&p)
}
/// Legge un puntatore; 0 se l'indirizzo non e' valido.
pub fn leggi(a: usize) -> usize {
    let mut v = 0usize;
    if a < 0x10000 || a > 0x7fff_ffff_ffff {
        return 0;
    }
    match unsafe { ReadProcessMemory(GetCurrentProcess(), a as _, &mut v as *mut _ as _, 8, None) } {
        Ok(()) => v,
        Err(_) => 0,
    }
}

/// Legge n puntatori in una volta; vuoto se la zona non e' valida.
pub fn blocco(a: usize, n: usize) -> Vec<usize> {
    let mut v = vec![0usize; n];
    if a < 0x10000 || a > 0x7fff_ffff_ffff {
        return vec![];
    }
    match unsafe { ReadProcessMemory(GetCurrentProcess(), a as _, v.as_mut_ptr() as _, n * 8, None) } {
        Ok(()) => v,
        Err(_) => vec![],
    }
}

/// Testo del gioco (UTF-16) fino allo zero finale, letto a pezzi; vuoto se l'indirizzo non e' valido.
pub fn testo_a(p: usize, massimo: usize) -> String {
    let mut v: Vec<u16> = vec![];
    while v.len() < massimo {
        let a = p + 2 * v.len();
        // non oltre la pagina: quella dopo puo' non esserci
        let pezzo = blocco(a, ((0x1000 - (a & 0xfff)) / 8).clamp(1, 32));
        if pezzo.is_empty() {
            break;
        }
        for c in pezzo.iter().flat_map(|x| (0..4).map(move |i| (x >> (16 * i)) as u16)) {
            if c == 0 {
                return String::from_utf16_lossy(&v);
            }
            v.push(c);
        }
    }
    String::from_utf16_lossy(&v)
}

/// `std::function` di MSVC: 56 byte per l'oggetto e il puntatore a chi lo implementa.
#[repr(C, align(16))]
pub struct Funzione {
    tabella: *const Tabella,
    spazio: [usize; 6],
    imp: *mut Funzione,
}
#[repr(C)]
pub struct Tabella {
    pub copia: unsafe extern "system" fn(*mut c_void, *mut *const Tabella) -> *mut c_void,
    pub sposta: unsafe extern "system" fn(*mut c_void, *mut *const Tabella) -> *mut c_void,
    pub chiama: *const c_void,
    pub tipo: unsafe extern "system" fn() -> *const c_void,
    pub elimina: unsafe extern "system" fn(*mut c_void, bool),
    pub dati: unsafe extern "system" fn(*mut c_void) -> *mut c_void,
}
unsafe impl Sync for Tabella {}
impl Funzione {
    pub fn nuova(t: &'static Tabella) -> Self {
        Self::con(t, 0)
    }
    /// Con un numero che l'azione rilegge con `dato`.
    pub fn con(t: &'static Tabella, n: usize) -> Self {
        Funzione { tabella: t, spazio: [n, 0, 0, 0, 0, 0], imp: null_mut() }
    }
    /// Da chiamare quando l'oggetto e' nella sua posizione definitiva.
    pub fn pronta(&mut self) -> *mut Funzione {
        self.imp = self;
        self
    }
}
/// Copia: la tabella e il numero.
pub unsafe extern "system" fn copia(da: *mut c_void, a: *mut *const Tabella) -> *mut c_void {
    *a = *(da as *const *const Tabella);
    *(a as *mut usize).add(1) = *(da as *const usize).add(1);
    a as _
}
pub unsafe extern "system" fn tipo() -> *const c_void {
    null()
}
pub unsafe extern "system" fn elimina(_: *mut c_void, _: bool) {}
pub unsafe extern "system" fn dati(p: *mut c_void) -> *mut c_void {
    p
}
#[macro_export]
macro_rules! azione {
    ($tab:ident, $nome:ident, ($($a:ident: $t:ty),*) -> $r:ty, $corpo:block) => {
        unsafe extern "system" fn $nome($($a: $t),*) -> $r $corpo
        static $tab: Tabella = Tabella { copia, sposta: copia, chiama: $nome as *const c_void, tipo, elimina, dati };
    };
}

pub fn prepara() -> Result<(), String> {
    let base = unsafe { GetModuleHandleW(None) }.map_err(|x| x.to_string())?.0 as usize;
    BASE.store(base, SeqCst);
    let pe = base + (leggi(base + 0x3c) & 0xffff_ffff);
    if (leggi(pe + 8) & 0xffff_ffff) as u32 != DATA_EXE {
        return Err("versione del gioco diversa da quella prevista".into());
    }
    Ok(())
}
pub fn controlla(r: usize, attesi: &[u8]) -> Result<(), String> {
    let v = leggi(rva(r)).to_le_bytes();
    if v[..attesi.len()] != *attesi {
        return Err(format!("codice diverso dal previsto a {r:#x}"));
    }
    Ok(())
}
pub fn scrivi_memoria(dove: usize, b: &[u8]) -> Result<(), String> {
    unsafe {
        let mut v = PAGE_PROTECTION_FLAGS(0);
        VirtualProtect(dove as _, b.len(), PAGE_EXECUTE_READWRITE, &mut v).map_err(|x| x.to_string())?;
        std::ptr::copy_nonoverlapping(b.as_ptr(), dove as *mut u8, b.len());
        let _ = VirtualProtect(dove as _, b.len(), v, &mut v);
        let _ = FlushInstructionCache(GetCurrentProcess(), Some(dove as _), b.len());
    }
    Ok(())
}
/// Devia una sola `call` verso `nuova`, con un ponte vicino al codice del gioco.
pub fn devia_chiamata(sito: usize, prima: usize, nuova: usize) -> Result<(), String> {
    devia_chiamata_in(rva(0), sito, prima, nuova)
}
/// Come sopra, in una dll caricata a `base`.
pub fn devia_chiamata_in(base: usize, sito: usize, prima: usize, nuova: usize) -> Result<(), String> {
    devia(base, 0xe8, sito, prima, nuova)
}
/// Devia un `jmp` lungo, quello con cui una funzione finisce passando la mano a un'altra.
pub fn devia_salto(sito: usize, prima: usize, nuova: usize) -> Result<(), String> {
    devia(rva(0), 0xe9, sito, prima, nuova)
}
fn devia(base: usize, istruzione: u8, sito: usize, prima: usize, nuova: usize) -> Result<(), String> {
    let mut atteso = vec![istruzione];
    atteso.extend((prima as i32 - (sito as i32 + 5)).to_le_bytes());
    if leggi(base + sito).to_le_bytes()[..5] != atteso[..] {
        return Err(format!("codice diverso dal previsto a {sito:#x}"));
    }
    let mut ponte: *mut c_void = null_mut();
    let mut a = base & !0xffff;
    while ponte.is_null() && a > 0x8000_0000 && base - a < 0x7000_0000 {
        a -= 0x10000;
        ponte = unsafe { VirtualAlloc(Some(a as _), 64, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) };
    }
    if ponte.is_null() {
        return Err("nessuno spazio vicino al codice del gioco".into());
    }
    let mut c = vec![0xff, 0x25, 0, 0, 0, 0];
    c.extend(nuova.to_le_bytes());
    scrivi_memoria(ponte as usize, &c)?;
    let rel = (ponte as i64 - (base + sito + 5) as i64) as i32;
    scrivi_memoria(base + sito + 1, &rel.to_le_bytes())
}
