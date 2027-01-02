//! Le dll, il programma di avvio, le immagini del titolo e le differenze di boss e armi entrano nell'installatore compressi.
include!("stretta.rs");
#[link(name = "cabinet", kind = "raw-dylib")]
extern "system" {
    fn CreateCompressor(quale: u32, memoria: *const c_void, h: *mut *mut c_void) -> i32;
    fn SetCompressorInformation(h: *mut c_void, cosa: u32, dati: *const u32, lungo: usize) -> i32;
    fn Compress(h: *mut c_void, d: *const u8, n: usize, esce: *mut u8, spazio: usize, scritti: *mut usize) -> i32;
}
fn main() {
    println!("cargo::rerun-if-changed=gioca/grafica/icona.res");
    println!("cargo::rustc-link-arg-bins={}/gioca/grafica/icona.res", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=stretta.rs");
    let fuori = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for file in ["skin_personalizzate.dll", "avvio.dll", "gioca.exe", "boss_e_armi.dat", "intro/intro.bin"] {
        let (p, nome) = (format!("dati/{file}"), file.rsplit('/').next().unwrap().split('.').next().unwrap());
        println!("cargo::rerun-if-changed={p}");
        let d = std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
        let mut h = null_mut();
        // blocco da 64 MB: tutta la dll in un pezzo solo
        let blocco = 64u32 << 20;
        assert!(unsafe { CreateCompressor(LZMS, null(), &mut h) != 0 && SetCompressorInformation(h, 1, &blocco, 4) != 0 });
        std::fs::write(fuori.join(format!("{nome}.lzms")), passa(Compress, h, &d).expect("compressione")).unwrap();
    }
}
