use std::{
    ffi::OsString,
    mem,
    os::windows::{ffi::OsStringExt, raw::HANDLE},
    sync::Arc,
};

use eyre::OptionExt;
use me3_mod_host_assets::mapping::VfsOverrideMapping;
use tracing::{info, info_span, instrument};
use windows::{
    core::{s, w, BOOL, PCSTR, PCWSTR},
    Win32::{
        Foundation::HMODULE,
        Security::SECURITY_ATTRIBUTES,
        Storage::FileSystem::{
            CREATEFILE2_EXTENDED_PARAMETERS, FILE_CREATION_DISPOSITION, FILE_FLAGS_AND_ATTRIBUTES,
            FILE_SHARE_MODE,
        },
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
    },
};

use crate::host::ModHost;

/// Il salvataggio del gioco senza mod (NR0000.sl2 e la sua copia .bak). Il motore usa gia' il nostro: questa e' una rete in piu'.
/// Leggerlo si puo', serve per partire da una copia.
fn salvataggio_vero(path: &std::ffi::OsStr) -> bool {
    let p = path.to_string_lossy().to_lowercase().replace('/', "\\");
    (p.ends_with(".sl2") || p.ends_with(".sl2.bak")) && p.contains("\\nightreign\\")
}

const GENERIC_WRITE: u32 = 0x4000_0000;
const GENERIC_ALL: u32 = 0x1000_0000;
/// FILE_WRITE_DATA, FILE_APPEND_DATA, DELETE
const SCRIVE: u32 = GENERIC_WRITE | GENERIC_ALL | 0x2 | 0x4 | 0x1_0000;

/// Vuole cambiarlo? CREATE_NEW, CREATE_ALWAYS e TRUNCATE_EXISTING lo cambiano anche senza chiedere di scrivere.
fn lo_cambia(path: &std::ffi::OsStr, accesso: u32, come: FILE_CREATION_DISPOSITION) -> bool {
    salvataggio_vero(path) && (accesso & SCRIVE != 0 || matches!(come.0, 1 | 2 | 5))
}

fn vietato() {
    tracing::error!("fermato chi voleva cambiare il salvataggio del gioco senza mod");
    unsafe { windows::Win32::Foundation::SetLastError(windows::Win32::Foundation::ERROR_ACCESS_DENIED) }
}

#[instrument(name = "filesystem", skip_all)]
pub fn attach_override(mapping: Arc<VfsOverrideMapping>) -> Result<(), eyre::Error> {
    let kernelbase = unsafe { GetModuleHandleW(w!("kernelbase.dll"))? };

    hook_create_file(kernelbase, mapping.clone())?;

    hook_create_directory(kernelbase, mapping.clone())?;

    hook_delete_file(kernelbase, mapping.clone())?;

    Ok(())
}

#[instrument(name = "create_file", skip_all)]
fn hook_create_file(kb: HMODULE, mapping: Arc<VfsOverrideMapping>) -> Result<(), eyre::Error> {
    type CreateFileA = unsafe extern "C" fn(
        lpfilename: PCSTR,
        dwdesiredaccess: u32,
        dwsharemode: FILE_SHARE_MODE,
        lpsecurityattributes: *const SECURITY_ATTRIBUTES,
        dwcreationdisposition: FILE_CREATION_DISPOSITION,
        dwflagsandattributes: FILE_FLAGS_AND_ATTRIBUTES,
        htemplatefile: HANDLE,
    ) -> HANDLE;

    type CreateFileW = unsafe extern "C" fn(
        lpfilename: PCWSTR,
        dwdesiredaccess: u32,
        dwsharemode: FILE_SHARE_MODE,
        lpsecurityattributes: *const SECURITY_ATTRIBUTES,
        dwcreationdisposition: FILE_CREATION_DISPOSITION,
        dwflagsandattributes: FILE_FLAGS_AND_ATTRIBUTES,
        htemplatefile: HANDLE,
    ) -> HANDLE;

    type CreateFile2 = unsafe extern "C" fn(
        lpfilename: PCWSTR,
        dwdesiredaccess: u32,
        dwsharemode: FILE_SHARE_MODE,
        dwcreationdisposition: FILE_CREATION_DISPOSITION,
        pcreateexparams: *const CREATEFILE2_EXTENDED_PARAMETERS,
    ) -> HANDLE;

    let (create_file_a, create_file_w, create_file_2) = unsafe {
        let create_file_a =
            GetProcAddress(kb, s!("CreateFileA")).ok_or_eyre("CreateFileA not found")?;
        let create_file_w =
            GetProcAddress(kb, s!("CreateFileW")).ok_or_eyre("CreateFileW not found")?;
        let create_file_2 =
            GetProcAddress(kb, s!("CreateFile2")).ok_or_eyre("CreateFile2 not found")?;

        (
            mem::transmute::<_, CreateFileA>(create_file_a),
            mem::transmute::<_, CreateFileW>(create_file_w),
            mem::transmute::<_, CreateFile2>(create_file_2),
        )
    };

    ModHost::get_attached()
        .hook(create_file_a)
        .with_span(info_span!("create_file_a"))
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, p3, p4, p5, p6, p7, trampoline| unsafe {
                if p1.is_null() {
                    return trampoline(p1, p2, p3, p4, p5, p6, p7);
                }

                if p1.to_string().is_ok_and(|p| lo_cambia(p.as_ref(), p2, p5)) {
                    vietato();
                    return -1isize as HANDLE;
                }

                if let Ok(path) = p1.to_string()
                    && let Some(mapped_override) = mapping.disk_or_uid_to_disk(path)
                {
                    info!("override" = %mapped_override);

                    let c_string = mapped_override.to_c_string();
                    return trampoline(PCSTR(c_string.as_ptr()), p2, p3, p4, p5, p6, p7);
                }

                trampoline(p1, p2, p3, p4, p5, p6, p7)
            }
        })
        .install()?;

    ModHost::get_attached()
        .hook(create_file_w)
        .with_span(info_span!("create_file_w"))
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, p3, p4, p5, p6, p7, trampoline| unsafe {
                if p1.is_null() {
                    return trampoline(p1, p2, p3, p4, p5, p6, p7);
                }

                let path = OsString::from_wide(p1.as_wide());

                if lo_cambia(&path, p2, p5) {
                    vietato();
                    return -1isize as HANDLE;
                }

                if let Some(mapped_override) = mapping.disk_or_uid_to_disk(path) {
                    info!("override" = %mapped_override);

                    return trampoline(mapped_override.into(), p2, p3, p4, p5, p6, p7);
                }

                trampoline(p1, p2, p3, p4, p5, p6, p7)
            }
        })
        .install()?;

    ModHost::get_attached()
        .hook(create_file_2)
        .with_span(info_span!("create_file_2"))
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, p3, p4, p5, trampoline| unsafe {
                if p1.is_null() {
                    return trampoline(p1, p2, p3, p4, p5);
                }

                let path = OsString::from_wide(p1.as_wide());

                if lo_cambia(&path, p2, p4) {
                    vietato();
                    return -1isize as HANDLE;
                }

                if let Some(mapped_override) = mapping.disk_or_uid_to_disk(path) {
                    info!("override" = %mapped_override);

                    return trampoline(mapped_override.into(), p2, p3, p4, p5);
                }

                trampoline(p1, p2, p3, p4, p5)
            }
        })
        .install()?;

    info!("applied filesystem hook");

    Ok(())
}

#[instrument(name = "create_directory", skip_all)]
fn hook_create_directory(kb: HMODULE, mapping: Arc<VfsOverrideMapping>) -> Result<(), eyre::Error> {
    type CreateDirectoryA = unsafe extern "C" fn(
        lppathname: PCSTR,
        lpsecurityattributes: *const SECURITY_ATTRIBUTES,
    ) -> HANDLE;

    type CreateDirectoryW = unsafe extern "C" fn(
        lppathname: PCWSTR,
        lpsecurityattributes: *const SECURITY_ATTRIBUTES,
    ) -> HANDLE;

    type CreateDirectoryExW = unsafe extern "C" fn(
        lptemplatedirectory: PCWSTR,
        lpnewdirectory: PCWSTR,
        lpsecurityattributes: *const SECURITY_ATTRIBUTES,
    ) -> HANDLE;

    let (create_dir_a, create_dir_w, create_dir_exw) = unsafe {
        let create_dir_a =
            GetProcAddress(kb, s!("CreateDirectoryA")).ok_or_eyre("CreateDirectoryA not found")?;
        let create_dir_w =
            GetProcAddress(kb, s!("CreateDirectoryW")).ok_or_eyre("CreateDirectoryW not found")?;
        let create_dir_exw = GetProcAddress(kb, s!("CreateDirectoryExW"))
            .ok_or_eyre("CreateDirectoryExW not found")?;

        (
            mem::transmute::<_, CreateDirectoryA>(create_dir_a),
            mem::transmute::<_, CreateDirectoryW>(create_dir_w),
            mem::transmute::<_, CreateDirectoryExW>(create_dir_exw),
        )
    };

    ModHost::get_attached()
        .hook(create_dir_a)
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, trampoline| unsafe {
                if p1.is_null() {
                    trampoline(p1, p2)
                } else if let Ok(path) = p1.to_string()
                    && let Some(mapped_override) = mapping.disk_or_uid_to_disk(path)
                {
                    let c_string = mapped_override.to_c_string();
                    trampoline(PCSTR(c_string.as_ptr()), p2)
                } else {
                    trampoline(p1, p2)
                }
            }
        })
        .install()?;

    ModHost::get_attached()
        .hook(create_dir_w)
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, trampoline| unsafe {
                if p1.is_null() {
                    trampoline(p1, p2)
                } else if let Some(mapped_override) =
                    mapping.disk_or_uid_to_disk(OsString::from_wide(p1.as_wide()))
                {
                    trampoline(mapped_override.into(), p2)
                } else {
                    trampoline(p1, p2)
                }
            }
        })
        .install()?;

    ModHost::get_attached()
        .hook(create_dir_exw)
        .with_closure({
            let mapping = mapping.clone();

            move |p1, p2, p3, trampoline| unsafe {
                if p1.is_null() {
                    trampoline(p1, p2, p3)
                } else if let Some(mapped_override) =
                    mapping.disk_or_uid_to_disk(OsString::from_wide(p1.as_wide()))
                {
                    trampoline(mapped_override.into(), p2, p3)
                } else {
                    trampoline(p1, p2, p3)
                }
            }
        })
        .install()?;

    info!("applied filesystem hook");

    Ok(())
}

#[instrument(name = "delete_file", skip_all)]
fn hook_delete_file(kb: HMODULE, mapping: Arc<VfsOverrideMapping>) -> Result<(), eyre::Error> {
    type DeleteFileA = unsafe extern "C" fn(lpfilename: PCSTR) -> BOOL;
    type DeleteFileW = unsafe extern "C" fn(lpfilename: PCWSTR) -> BOOL;

    let (delete_file_a, delete_file_w) = unsafe {
        let delete_file_a =
            GetProcAddress(kb, s!("DeleteFileA")).ok_or_eyre("DeleteFileA not found")?;
        let delete_file_w =
            GetProcAddress(kb, s!("DeleteFileW")).ok_or_eyre("DeleteFileW not found")?;

        (
            mem::transmute::<_, DeleteFileA>(delete_file_a),
            mem::transmute::<_, DeleteFileW>(delete_file_w),
        )
    };

    ModHost::get_attached()
        .hook(delete_file_a)
        .with_closure({
            let mapping = mapping.clone();

            move |p1, trampoline| unsafe {
                if p1.is_null() {
                    trampoline(p1)
                } else if p1.to_string().is_ok_and(|p| salvataggio_vero(p.as_ref())) {
                    vietato();
                    BOOL(0)
                } else if let Ok(path) = p1.to_string()
                    && let Some(mapped_override) = mapping.disk_or_uid_to_disk(path)
                {
                    let c_string = mapped_override.to_c_string();
                    trampoline(PCSTR(c_string.as_ptr()))
                } else {
                    trampoline(p1)
                }
            }
        })
        .install()?;

    ModHost::get_attached()
        .hook(delete_file_w)
        .with_closure({
            let mapping = mapping.clone();

            move |p1, trampoline| unsafe {
                if p1.is_null() {
                    trampoline(p1)
                } else if salvataggio_vero(&OsString::from_wide(p1.as_wide())) {
                    vietato();
                    BOOL(0)
                } else if let Some(mapped_override) =
                    mapping.disk_or_uid_to_disk(OsString::from_wide(p1.as_wide()))
                {
                    trampoline(mapped_override.into())
                } else {
                    trampoline(p1)
                }
            }
        })
        .install()?;

    info!("applied filesystem hook");

    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn solo_il_salvataggio_vero() {
        let c = FILE_CREATION_DISPOSITION;
        let vero = "C:\\Users\\x\\AppData\\Roaming\\Nightreign/1\\NR0000.sl2";
        assert!(!lo_cambia(vero.as_ref(), 0x8000_0000, c(3)), "leggere si'");
        assert!(lo_cambia(vero.as_ref(), GENERIC_WRITE, c(3)) && lo_cambia(vero.as_ref(), 0x8000_0000, c(2)));
        assert!(salvataggio_vero(format!("{vero}.bak").as_ref()));
        for nostro in ["C:\\Nightreign\\1\\NR0000.ca2", "C:\\Nightreign\\1\\NR0000.ca2.bak", "C:\\altro\\x.sl2"] {
            assert!(!lo_cambia(nostro.as_ref(), GENERIC_WRITE, c(2)), "{nostro}");
        }
    }
}
