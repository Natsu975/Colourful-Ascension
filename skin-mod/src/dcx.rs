//! Archivi DCX (Kraken). Si aprono e si chiudono con la libreria Oodle che il gioco ha gia' in memoria.
use std::{ffi::c_void, ptr::null};
use windows::{
    core::{s, w, PCSTR},
    Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
};

type V = *const c_void;
type Apri = unsafe extern "system" fn(*const u8, usize, *mut u8, usize, i32, i32, i32, V, usize, V, V, V, usize, i32) -> isize;
type Chiudi = unsafe extern "system" fn(i32, *const u8, isize, *mut u8, i32, V, V, V, V, isize) -> isize;
const KRAKEN: i32 = 8;
const LIVELLO: i32 = 6;
/// Nessuna mappa e nessun file di eventi si avvicina a questa misura.
const TROPPO: usize = 0x400_0000;

fn funzione(nome: PCSTR) -> Result<usize, String> {
    unsafe {
        let m = GetModuleHandleW(w!("oo2core_9_win64.dll")).map_err(|_| "libreria Oodle non caricata")?;
        GetProcAddress(m, nome).map(|p| p as usize).ok_or("libreria Oodle diversa dal previsto".into())
    }
}
fn be(d: &[u8], o: usize) -> Option<usize> {
    Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?) as usize)
}
/// Misura finale e dati compressi.
fn dentro(d: &[u8]) -> Option<(usize, &[u8])> {
    let trova = |t: &[u8]| d.get(..0x100.min(d.len()))?.windows(4).position(|x| x == t);
    let (s, a) = (trova(b"DCS\0")?, trova(b"DCA\0")?);
    trova(b"KRAK")?;
    let da = a + be(d, a + 4)?;
    let n = be(d, s + 4)?;
    Some((n, d.get(da..da + be(d, s + 8)?)?)).filter(|x| d.starts_with(b"DCX\0") && x.0 > 0 && x.0 < TROPPO)
}
pub fn apri(d: &[u8]) -> Result<Vec<u8>, String> {
    let (n, c) = dentro(d).ok_or("archivio diverso dal previsto")?;
    let mut r = vec![0u8; n];
    let p = funzione(s!("OodleLZ_Decompress"))?;
    let k = unsafe { std::mem::transmute::<usize, Apri>(p)(c.as_ptr(), c.len(), r.as_mut_ptr(), n, 1, 0, 0, null(), 0, null(), null(), null(), 0, 3) };
    if k == n as isize { Ok(r) } else { Err("archivio rovinato".into()) }
}
/// Come gli archivi di mappe ed eventi del gioco.
pub fn chiudi(d: &[u8]) -> Result<Vec<u8>, String> {
    let mut c = vec![0u8; d.len() + 0x10000];
    let p = funzione(s!("OodleLZ_Compress"))?;
    let k = unsafe { std::mem::transmute::<usize, Chiudi>(p)(KRAKEN, d.as_ptr(), d.len() as isize, c.as_mut_ptr(), LIVELLO, null(), null(), null(), null(), 0) };
    if k <= 0 || k as usize > c.len() {
        return Err("compressione non riuscita".into());
    }
    let mut r = testa(d.len(), k as usize);
    r.extend(&c[..k as usize]);
    Ok(r)
}
fn testa(intero: usize, compresso: usize) -> Vec<u8> {
    let mut r = vec![];
    let mut n = |t: &[u8], v: &[u32]| {
        r.extend(t);
        v.iter().for_each(|x| r.extend(x.to_be_bytes()));
    };
    n(b"DCX\0", &[0x11000, 0x18, 0x24, 0x44, 0x4c]);
    n(b"DCS\0", &[intero as u32, compresso as u32]);
    n(b"DCP\0KRAK", &[0x20, (LIVELLO as u32) << 24, 0, 0, 0, 0x10100]);
    n(b"DCA\0", &[8]);
    r
}

#[cfg(test)]
pub mod prove {
    use super::*;
    /// Con GIOCO = cartella del gioco si prova la libreria vera; senza, si salta.
    pub fn oodle() -> bool {
        use windows::{core::HSTRING, Win32::System::LibraryLoader::LoadLibraryW};
        std::env::var("GIOCO").is_ok_and(|g| unsafe { LoadLibraryW(&HSTRING::from(format!("{g}\\oo2core_9_win64.dll"))) }.is_ok())
    }
    #[test]
    fn va_e_torna() {
        let t = testa(1000, 70);
        assert_eq!((t.len(), &t[0x18..0x1c], &t[0x24..0x2c], &t[0x44..0x48]), (0x4c, &b"DCS\0"[..], &b"DCP\0KRAK"[..], &b"DCA\0"[..]));
        assert_eq!(dentro(&[&t[..], &[7; 70]].concat()), Some((1000, &[7u8; 70][..])));
        for rotto in [&t[..], b"", b"DCX\0", &[0; 300]] {
            assert!(dentro(rotto).is_none() && apri(rotto).is_err());
        }
        if oodle() {
            let d: Vec<u8> = (0..50_000u32).flat_map(|x| (x / 7).to_le_bytes()).collect();
            let c = chiudi(&d).unwrap();
            assert!(c.len() < d.len() / 2);
            assert_eq!(apri(&c).unwrap(), d);
        }
    }
}
