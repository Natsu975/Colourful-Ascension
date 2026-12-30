//! Riapre le dll compresse da build.rs.
include!("../stretta.rs");
#[link(name = "cabinet", kind = "raw-dylib")]
extern "system" {
    fn CreateDecompressor(quale: u32, memoria: *const c_void, h: *mut *mut c_void) -> i32;
    fn CloseDecompressor(h: *mut c_void) -> i32;
    fn Decompress(h: *mut c_void, d: *const u8, n: usize, esce: *mut u8, spazio: usize, scritti: *mut usize) -> i32;
}
/// `None` se i dati sono rovinati: Windows controlla la somma scritta da chi ha compresso.
pub fn apri(d: &[u8]) -> Option<Vec<u8>> {
    let mut h = null_mut();
    if unsafe { CreateDecompressor(LZMS, null(), &mut h) } == 0 {
        return None;
    }
    let r = passa(Decompress, h, d);
    unsafe { CloseDecompressor(h) };
    r
}
#[cfg(test)]
mod prove {
    #[test]
    fn dll_come_prima() {
        for (z, vera) in [
            (&include_bytes!(concat!(env!("OUT_DIR"), "/pannello_reliquie.lzms"))[..], "dati/pannello_reliquie.dll"),
            (&include_bytes!(concat!(env!("OUT_DIR"), "/skin_personalizzate.lzms"))[..], "dati/skin_personalizzate.dll"),
        ] {
            assert!(super::apri(z).unwrap() == std::fs::read(vera).unwrap(), "{vera}");
            assert!(super::apri(&z[..z.len() / 2]).is_none() && super::apri(b"niente").is_none());
        }
    }
}
