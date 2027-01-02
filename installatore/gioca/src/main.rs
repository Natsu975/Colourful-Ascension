//! Avvia Elden Ring Nightreign con la mod. Nessun altro programma serve: niente me3.
//! Senza niente: la finestra. `--gioca`: parte subito. `--boss`: col pacchetto di boss e armi. `--seamless`: la riserva. `--log`: la console. `--collegamento`: fa i collegamenti.
#![cfg_attr(not(test), windows_subsystem = "windows")]
fn main() {
    gioca::principale();
}
