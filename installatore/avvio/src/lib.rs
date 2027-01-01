//! Entra nel gioco ancora fermo e lo prepara per la mod. Da me3-mod-host 0.14.0 di garyttierney
//! (MIT OR Apache-2.0, vedi LICENZA-me3-MIT.txt): qui resta solo quello che serve a Nightreign.
#![feature(fn_traits)]
#![feature(tuple_trait)]
#![feature(unboxed_closures)]

use std::sync::{Arc, Mutex};

use eyre::{Context, OptionExt};
use me3_binary_analysis::{dlrf, fd4_step::Fd4StepTables, rtti};
use me3_mod_host_assets::mapping::VfsOverrideMapping;
use me3_mod_host_types::dlrf::RuntimeClassEntry;
use tracing::{error, info, warn, Span};
use windows::{
    core::{w, HSTRING},
    Win32::{
        System::{
            SystemServices::DLL_PROCESS_ATTACH,
            Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE},
        },
        UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_SETFOREGROUND},
    },
};

use crate::{
    config::AttachConfig,
    deferred::{defer_init, Deferred},
    executable::Executable,
    host::{game_properties, ModHost},
};

mod asset_hooks;
pub mod config;
mod deferred;
mod detour;
mod executable;
mod filesystem;
mod host;
mod native;
mod savefile;
mod skip_logos;

/// Un pezzo mancato chiude il gioco: a meta' potrebbe toccare il salvataggio vero o i server ufficiali.
fn ferma(e: &eyre::Report) -> ! {
    error!("non parte: {e:#}");
    if std::env::var_os("CA_PROVA").is_some() {
        std::process::exit(1)
    }
    let testo = format!("La mod non si e' caricata, quindi il gioco si chiude.\n\n{e:#}\n\nI dettagli sono in avvio.log, nella cartella della mod.");
    unsafe {
        MessageBoxW(None, &HSTRING::from(testo), w!("Colourful Ascension"), MB_ICONERROR | MB_SETFOREGROUND);
    }
    std::process::exit(1)
}

fn prepara() -> Result<(), eyre::Error> {
    let testo = std::env::var(config::VARIABILE).wrap_err("avviato senza Gioca.exe")?;
    let config = Arc::new(config::leggi(&testo).map_err(eyre::Report::msg)?);

    if let Some(f) = config.registro.as_ref().and_then(|p| std::fs::File::create(p).ok()) {
        let _ = tracing_subscriber::fmt()
            .with_writer(Mutex::new(f))
            .with_ansi(false)
            .with_target(false)
            .without_time()
            .try_init();
    }

    // SAFETY: il gioco e' ancora fermo.
    let exe = unsafe { Executable::new() };
    match exe.version() {
        Ok(v) => info!("gioco: {v}"),
        Err(e) => warn!("versione del gioco non letta: {e}"),
    }

    ModHost::new(&config)?.attach();

    if let Some(p) = &config.cache_path {
        let _ = std::fs::create_dir_all(p);
    }

    skip_logos::attach_override(config.clone(), exe)?;

    let mut mapping = VfsOverrideMapping::new()?;
    mapping.scan_directories(config.packages.iter())?;
    savefile::attach_override(&config, &mut mapping)?;
    let mapping = Arc::new(mapping);
    filesystem::attach_override(mapping.clone())?;

    let prima = config.clone();
    defer_init(Span::current(), Deferred::BeforeMain, move || {
        for n in &prima.early_natives {
            if let Err(e) = ModHost::get_attached().load_native(&n.path, &n.initializer) {
                ferma(&e.wrap_err(format!("{} non si carica", n.path.display())));
            }
        }
    })?;

    let evento = config.evento.clone();
    defer_init(Span::current(), Deferred::AfterMain, move || {
        if let Err(e) = dopo(config, exe, mapping) {
            ferma(&e);
        }
        info!("pronta");
    })?;

    // da qui il programma che ci ha avviato puo' far partire il gioco
    let evento = evento.ok_or_eyre("manca l'evento")?;
    unsafe {
        let h = OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(evento))?;
        SetEvent(h)?;
    }
    Ok(())
}

fn dopo(config: Arc<AttachConfig>, exe: Executable, mapping: Arc<VfsOverrideMapping>) -> Result<(), eyre::Error> {
    let class_map = Arc::new(rtti::classes(exe)?);
    let step_tables = Fd4StepTables::from_initialized_data(exe)?;
    let runtime_classes = unsafe { RuntimeClassEntry::from_analysis(dlrf::runtime_classes(exe)?) };

    game_properties::attach_override(config.game, runtime_classes)?;
    if !config.start_online {
        game_properties::start_offline();
    }

    savefile::oversized_regulation_fix(config.clone(), exe, &step_tables, mapping.clone())?;
    asset_hooks::attach_override(config, exe, class_map, &step_tables, mapping)
        .wrap_err("i file della mod non si caricano")
}

#[unsafe(no_mangle)]
unsafe extern "system" fn DllMain(_: usize, motivo: u32, _: *mut usize) -> i32 {
    if motivo == DLL_PROCESS_ATTACH && std::env::var_os(config::VARIABILE).is_some() {
        std::thread::spawn(|| {
            // qui il gioco e' ancora fermo: l'avviso lo mostra il programma che ci ha avviato
            if let Err(e) = prepara() {
                error!("non parte: {e:#}");
                std::process::exit(1)
            }
        });
    }
    1
}
