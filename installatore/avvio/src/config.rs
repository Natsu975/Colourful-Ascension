//! Cosa caricare: lo scrive `Gioca.exe` nella variabile CA_AVVIO, una voce per riga (`nome=valore`).
use std::path::PathBuf;

use indexmap::IndexMap;
use me3_mod_protocol::{native::{Native, NativeInitializerCondition}, package::Package, Game};

pub const VARIABILE: &str = "CA_AVVIO";

#[derive(Debug)]
pub struct AttachConfig {
    pub game: Game,
    pub early_natives: Vec<Native>,
    pub packages: Vec<Package>,
    pub savefile: Option<String>,
    pub savefile_exts: Vec<String>,
    pub cache_path: Option<PathBuf>,
    pub boot_boost: bool,
    pub skip_logos: bool,
    pub start_online: bool,
    pub disable_arxan: bool,
    pub property_overrides: IndexMap<String, String>,
    pub registro: Option<PathBuf>,
    pub evento: Option<String>,
}

/// Una voce sconosciuta o senza salvataggio a parte ferma tutto: meglio non partire che usare quello vero.
pub fn leggi(testo: &str) -> Result<AttachConfig, String> {
    let mut c = AttachConfig {
        game: Game::Nightreign,
        early_natives: vec![],
        packages: vec![],
        savefile: None,
        savefile_exts: vec![],
        cache_path: None,
        boot_boost: false,
        skip_logos: true,
        start_online: false,
        disable_arxan: true,
        property_overrides: IndexMap::new(),
        registro: None,
        evento: None,
    };
    for riga in testo.lines().filter(|r| !r.trim().is_empty()) {
        let (nome, v) = riga.split_once('=').ok_or_else(|| format!("riga non capita: {riga}"))?;
        match nome {
            "file" => c.packages.push(Package::new(v.into())),
            "dll" => c.early_natives.push(Native::new(v)),
            "dll_mod" => {
                let mut n = Native::new(v);
                n.initializer = Some(NativeInitializerCondition::Function("skin_init".into()));
                c.early_natives.push(n);
            }
            "salvataggio" => c.savefile = Some(v.into()),
            "estensione" => c.savefile_exts.push(v.into()),
            "rete" => c.start_online = v == "1",
            "cache" => (c.cache_path, c.boot_boost) = (Some(v.into()), true),
            "registro" => c.registro = Some(v.into()),
            "evento" => c.evento = Some(v.into()),
            _ => return Err(format!("voce non capita: {nome}")),
        }
    }
    match &c.savefile {
        Some(s) if !s.is_empty() && !s.to_lowercase().ends_with(".sl2") && !s.contains(['/', '\\']) => Ok(c),
        _ => Err("manca il salvataggio a parte".into()),
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn voci() {
        let c = leggi("file=C:\\a b\\mod\nfile=C:\\c\ndll=s.dll\ndll_mod=m.dll\nsalvataggio=NR0000.ca2\nestensione=co2\nrete=1\n").unwrap();
        assert_eq!((c.packages.len(), c.early_natives.len(), c.start_online), (2, 2, true));
        assert!(c.early_natives[0].initializer.is_none() && c.early_natives[1].initializer.is_some());
        assert!(!leggi("salvataggio=NR0000.ca2").unwrap().start_online, "senza dirlo, niente rete");
        for male in ["", "salvataggio=", "salvataggio=NR0000.sl2", "salvataggio=..\\x.ca2", "salvataggio=a.ca2\nboh=1", "riga"] {
            assert!(leggi(male).is_err(), "{male}");
        }
    }
}
