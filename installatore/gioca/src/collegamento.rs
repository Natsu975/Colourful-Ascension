//! Collegamenti sul desktop e nel menu Start, fatti direttamente con Windows: PowerShell in qualche PC e' bloccato.
use std::{os::windows::ffi::OsStringExt, path::{Path, PathBuf}};
use windows::{core::{Interface, GUID, HSTRING}, Win32::{System::Com::*, UI::Shell::*}};

fn nota(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let r = PathBuf::from(std::ffi::OsString::from_wide(p.as_wide()));
        CoTaskMemFree(Some(p.0 as _));
        Some(r)
    }
}

/// Un testo di `l`, chiesto con `f`.
fn testo(f: impl FnOnce(&mut [u16]) -> windows::core::Result<()>) -> String {
    let mut b = [0u16; 1024];
    let _ = f(&mut b);
    String::from_utf16_lossy(&b[..b.iter().position(|x| *x == 0).unwrap_or(0)])
}

/// `true` solo se il file c'e' davvero. Uno che c'e' gia' non si cancella mai: Windows gli farebbe cambiare posto sul desktop.
pub fn uno(dove: &Path, exe: &Path, argomenti: &str, icona: &Path) -> bool {
    let fatto = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        (|| -> windows::core::Result<()> {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let (file, cartella) = (l.cast::<IPersistFile>()?, exe.parent().unwrap_or(exe));
            if dove.is_file() && file.Load(&HSTRING::from(dove), STGM_READ).is_ok() {
                let mut i = -1;
                let uguale = |t: String, p: &Path| Path::new(&t.to_lowercase()) == Path::new(&p.to_string_lossy().to_lowercase());
                if uguale(testo(|b| l.GetPath(b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)), exe) && testo(|b| l.GetArguments(b)) == argomenti && uguale(testo(|b| l.GetWorkingDirectory(b)), cartella) && uguale(testo(|b| l.GetIconLocation(b, &mut i)), icona) && i == 0 {
                    return Ok(());
                }
            }
            l.SetPath(&HSTRING::from(exe))?;
            l.SetArguments(&HSTRING::from(argomenti))?;
            l.SetWorkingDirectory(&HSTRING::from(cartella))?;
            l.SetIconLocation(&HSTRING::from(icona), 0)?;
            file.Save(&HSTRING::from(dove), true)
        })()
    };
    fatto.is_ok() && dove.is_file()
}

/// Quello del desktop conta, quello del menu Start e' un di piu'.
pub fn fai(d: &Path) -> bool {
    let exe = std::env::current_exe().unwrap_or_else(|_| d.join("Colourful Ascension.exe"));
    let metti = |id: &GUID| nota(id).is_some_and(|c| {
        let uno_in = |nome: &str, arg: &str| uno(&c.join(nome), &exe, arg, &exe);
        // ora si sceglie nella finestra: si rifa' solo a chi ce l'ha gia', che punta al vecchio programma
        if c.join("Colourful Ascension + boss e armi.lnk").is_file() {
            uno_in("Colourful Ascension + boss e armi.lnk", "--boss");
        }
        uno_in("Colourful Ascension.lnk", "")
    });
    metti(&FOLDERID_Programs);
    metti(&FOLDERID_Desktop)
}
