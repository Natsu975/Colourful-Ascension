//! Gioco finto per le prove: apre il salvataggio come il gioco e scrive cosa ci ha trovato.
fn main() {
    let dati = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap()).join("Nightreign/1/NR0000.sl2");
    let letto = std::fs::read_to_string(&dati).unwrap_or_else(|e| format!("errore {e}"));
    let _ = std::fs::write(&dati, "scritto dal gioco");
    std::fs::write(std::env::current_exe().unwrap().with_file_name("esito.txt"), format!("{letto}|{}", std::env::var("SteamAppId").unwrap_or_default())).unwrap();
    if std::env::var_os("CA_PROVA_STEAM").is_some() {
        // come il gioco vero: da qui la libreria cerca i suoi punti, che qui non ci sono
        unsafe {
            let d = windows::Win32::System::LibraryLoader::LoadLibraryW(windows::core::w!("steam_api64.dll")).unwrap();
            let f = windows::Win32::System::LibraryLoader::GetProcAddress(d, windows::core::s!("SteamAPI_Init")).unwrap();
            f();
        }
        std::fs::write(std::env::current_exe().unwrap().with_file_name("oltre.txt"), "non doveva arrivarci").unwrap();
    }
}
