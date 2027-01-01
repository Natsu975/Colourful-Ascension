//! Trovare il gioco e Steam, e far partire il gioco con dentro la nostra libreria.
use std::{ffi::{c_void, OsStr}, fs, mem, os::windows::{ffi::OsStrExt, io::AsRawHandle, process::{ChildExt, CommandExt}}, path::{Path, PathBuf}, process::{Child, Command, Stdio}};
use windows::{core::{s, w, HSTRING, PCWSTR, PWSTR}, Win32::{
    Foundation::*,
    System::{Diagnostics::{Debug::WriteProcessMemory, ToolHelp::*}, LibraryLoader::{GetModuleHandleW, GetProcAddress}, Memory::*, Registry::*, Threading::*},
    UI::{Controls::Dialogs::*, Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
}};

/// Elden Ring Nightreign su Steam.
const STEAM: &str = "2622380";

fn testo(dove: HKEY, chiave: &str, nome: &str) -> Option<String> {
    let (k, n) = (HSTRING::from(chiave), HSTRING::from(nome));
    let mut b = [0u16; 1024];
    let mut lungo = mem::size_of_val(&b) as u32;
    unsafe { RegGetValueW(dove, &k, &n, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut lungo)) }.ok().ok()?;
    Some(String::from_utf16_lossy(&b[..(lungo as usize / 2).saturating_sub(1)])).filter(|t| !t.is_empty())
}

fn numero(chiave: &str, nome: &str) -> u32 {
    let (mut v, mut lungo) = (0u32, 4u32);
    let (k, n) = (HSTRING::from(chiave), HSTRING::from(nome));
    let e = unsafe { RegGetValueW(HKEY_CURRENT_USER, &k, &n, RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut lungo)) };
    if e.is_ok() { v } else { 0 }
}

/// I valori con quel nome in un file di Steam: righe `"nome"  "valore"`.
pub fn valori(t: &str, nome: &str) -> Vec<String> {
    t.lines().filter_map(|r| {
        let p: Vec<&str> = r.trim().splitn(4, '"').collect();
        (p.len() == 4 && p[1].eq_ignore_ascii_case(nome)).then(|| p[3].trim().trim_matches('"').replace("\\\\", "\\"))
    }).collect()
}

fn cartelle_steam() -> Vec<PathBuf> {
    [testo(HKEY_CURRENT_USER, "Software\\Valve\\Steam", "SteamPath"), testo(HKEY_LOCAL_MACHINE, "SOFTWARE\\Wow6432Node\\Valve\\Steam", "InstallPath"), testo(HKEY_LOCAL_MACHINE, "SOFTWARE\\Valve\\Steam", "InstallPath")]
        .into_iter().flatten().map(|t| PathBuf::from(t.replace('/', "\\"))).collect()
}

/// Prima quello scelto a mano (gioco.txt), poi le librerie di Steam.
pub fn trova(d: &Path) -> Option<PathBuf> {
    let a_mano = fs::read_to_string(d.join("gioco.txt")).ok().map(|t| PathBuf::from(t.trim().trim_matches('"')));
    let librerie = cartelle_steam().into_iter().flat_map(|s| {
        let t = fs::read_to_string(s.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
        std::iter::once(s).chain(valori(&t, "path").into_iter().map(PathBuf::from)).collect::<Vec<_>>()
    });
    a_mano.into_iter().chain(librerie.filter_map(|l| {
        let t = fs::read_to_string(l.join(format!("steamapps/appmanifest_{STEAM}.acf"))).ok()?;
        Some(l.join("steamapps").join("common").join(valori(&t, "installdir").first()?).join("Game").join("nightreign.exe"))
    })).find(|p| p.is_file())
}

pub fn chiedi() -> Option<PathBuf> {
    let mut b = [0u16; 1024];
    let mut o = OPENFILENAMEW {
        lStructSize: mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: w!("nightreign.exe\0nightreign.exe\0"),
        lpstrFile: PWSTR(b.as_mut_ptr()),
        nMaxFile: b.len() as u32,
        lpstrTitle: w!("Dov'è nightreign.exe?"),
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    unsafe { GetOpenFileNameW(&mut o) }.as_bool().then(|| {
        let n = b.iter().position(|x| *x == 0).unwrap_or(0);
        PathBuf::from(String::from_utf16_lossy(&b[..n]))
    })
}

fn aperto(vale: impl Fn(u32, &str) -> bool) -> bool {
    unsafe {
        let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut p = PROCESSENTRY32W { dwSize: mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut c = Process32FirstW(h, &mut p).is_ok();
        let mut r = false;
        while c && !r {
            let n = p.szExeFile.iter().position(|x| *x == 0).unwrap_or(p.szExeFile.len());
            r = vale(p.th32ProcessID, &String::from_utf16_lossy(&p.szExeFile[..n]).to_lowercase());
            c = Process32NextW(h, &mut p).is_ok();
        }
        let _ = CloseHandle(h);
        r
    }
}

pub fn gia_aperto() -> bool {
    aperto(|_, n| n == "nightreign.exe")
}

/// Aperto, e con qualcuno entrato.
pub fn steam_pronto() -> bool {
    let (pid, chi) = (numero("Software\\Valve\\Steam\\ActiveProcess", "pid"), numero("Software\\Valve\\Steam\\ActiveProcess", "ActiveUser"));
    chi != 0 && aperto(|p, n| p == pid && n == "steam.exe")
}

pub fn apri_steam() {
    unsafe { ShellExecuteW(None, w!("open"), w!("steam://open/main"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
}

fn largo(t: &OsStr) -> Vec<u16> {
    t.encode_wide().chain([0]).collect()
}

/// Fa caricare la libreria al gioco ancora fermo.
fn metti_dentro(p: HANDLE, dll: &Path) -> windows::core::Result<()> {
    let n = largo(dll.as_os_str());
    unsafe {
        // kernel32 sta allo stesso posto in tutti i programmi
        let carica = GetProcAddress(GetModuleHandleW(w!("kernel32.dll"))?, s!("LoadLibraryW")).ok_or_else(windows::core::Error::from_thread)?;
        let la = VirtualAllocEx(p, None, n.len() * 2, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if la.is_null() {
            return Err(windows::core::Error::from_thread());
        }
        WriteProcessMemory(p, la, n.as_ptr() as *const c_void, n.len() * 2, None)?;
        let t = CreateRemoteThread(p, None, 0, Some(mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(*mut c_void) -> u32>(carica)), Some(la), 0, None)?;
        let fine = WaitForSingleObject(t, 30_000);
        let mut caricata = 0;
        let _ = GetExitCodeThread(t, &mut caricata);
        let _ = CloseHandle(t);
        if fine != WAIT_OBJECT_0 || caricata == 0 {
            return Err(windows::core::Error::new(E_FAIL, "la libreria non e' entrata nel gioco"));
        }
        VirtualFreeEx(p, la, 0, MEM_RELEASE)
    }
}

fn prepara(g: &Child, dll: &Path, evento: HANDLE) -> Result<(), String> {
    let p = HANDLE(g.as_raw_handle());
    metti_dentro(p, dll).map_err(|e| format!("La mod non riesce a entrare nel gioco. A volte e' l'antivirus che la blocca.\n\n{}", e.message()))?;
    // il gioco parte solo quando la libreria dice che e' pronta
    match unsafe { WaitForMultipleObjects(&[evento, p], false, 30_000) } {
        WAIT_OBJECT_0 => {}
        _ => return Err("La mod non si e' preparata, quindi il gioco non parte.".into()),
    }
    if unsafe { ResumeThread(HANDLE(g.main_thread_handle().as_raw_handle())) } == u32::MAX {
        return Err("Il gioco non riparte.".into());
    }
    Ok(())
}

pub fn avvia(exe: &Path, dll: &Path, testo: &str) -> Result<(), String> {
    if !dll.is_file() {
        return Err("Manca avvio.dll. Riapri l'installatore; se sparisce di nuovo, l'ha tolta l'antivirus.".into());
    }
    let nome = format!("Local\\ColourfulAscension-{}", std::process::id());
    let evento = unsafe { CreateEventW(None, true, false, &HSTRING::from(nome.as_str())) }.map_err(|e| e.message())?;
    unsafe { ResetEvent(evento) }.map_err(|e| e.message())?;
    let mut g = Command::new(exe)
        .current_dir(exe.parent().unwrap_or(exe))
        .envs(["SteamAppId", "SteamGameId", "SteamOverlayGameId"].map(|k| (k, STEAM)))
        .env("CA_AVVIO", format!("{testo}evento={nome}\n"))
        // lo leggono le parti prese da me3
        .env("ME3_GAME_LAUNCHED", "\"nightreign\"")
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .creation_flags(CREATE_SUSPENDED.0)
        .spawn()
        .map_err(|e| match e.raw_os_error() {
            Some(740) => "Il gioco e' impostato per aprirsi come amministratore: togli la spunta nelle proprieta' di nightreign.exe e riprova.".to_string(),
            _ => format!("Il gioco non si apre: {e}"),
        })?;
    let r = prepara(&g, dll, evento);
    if r.is_err() {
        let _ = g.kill();
    }
    unsafe { let _ = CloseHandle(evento); }
    r
}
