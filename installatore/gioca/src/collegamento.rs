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

/// `true` solo se il file c'e' davvero.
pub fn uno(dove: &Path, exe: &Path, argomenti: &str, icona: &Path) -> bool {
    let _ = std::fs::remove_file(dove);
    let fatto = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        (|| -> windows::core::Result<()> {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(exe))?;
            l.SetArguments(&HSTRING::from(argomenti))?;
            l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
            l.SetIconLocation(&HSTRING::from(icona), 0)?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(dove), true)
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
