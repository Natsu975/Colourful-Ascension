// Compressione LZMS di Windows (cabinet.dll, da Windows 8). La usano build.rs per stringere le dll e l'installatore per riaprirle.
use std::{ffi::c_void, ptr::{null, null_mut}};
const LZMS: u32 = 5;
type Fa = unsafe extern "system" fn(*mut c_void, *const u8, usize, *mut u8, usize, *mut usize) -> i32;

/// Prima chiede quanto spazio serve, poi lavora.
fn passa(f: Fa, h: *mut c_void, d: &[u8]) -> Option<Vec<u8>> {
    let mut n = 0;
    unsafe { f(h, d.as_ptr(), d.len(), null_mut(), 0, &mut n) };
    let mut v = vec![0; n];
    let ok = n > 0 && unsafe { f(h, d.as_ptr(), d.len(), v.as_mut_ptr(), v.len(), &mut n) } != 0;
    v.truncate(n);
    ok.then_some(v)
}
