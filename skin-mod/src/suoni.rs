//! Suoni delle nostre finestre: gli stessi dei menu del gioco, chiesti al gioco con la funzione che usano i suoi. Lui ne tiene
//! uno solo per fotogramma, il piu' importante, e non ripete lo stesso due fotogrammi di fila: qui non serve pensarci.
use crate::{gioco::*, scrivi};
use std::{cell::Cell, sync::OnceLock};

/// Chiede un suono: numero, importanza, canale (1: quello dei menu) e nome.
const CHIEDI: usize = 0x870290;
/// Nomi, nel gioco, dei suoni che la sua lista fa da sola: "Cursore" e "Errore".
const CURSORE: usize = 0x2c383c8;
const ERRORE: usize = 0x2c38410;
/// Quanto e' grande in memoria la finestra del gioco che sta sotto le nostre (0x7f1871).
const FINESTRA: usize = 0x2c50;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Suono {
    /// Il riquadro va su un'altra casella.
    Sposta,
    Conferma,
    Indietro,
    /// Si gira pagina, categoria o menu.
    Scheda,
    /// Una barra che si muove.
    Valore,
    /// Non si puo' fare.
    Errore,
}
impl Suono {
    /// Numero e importanza, come li scrivono i menu del gioco.
    fn numero(self) -> (i32, i32) {
        match self {
            Suono::Sposta => (0, 0),
            Suono::Conferma => (100, 2),
            Suono::Indietro => (200, 2),
            Suono::Scheda => (500, 1),
            Suono::Valore => (700, 0),
            Suono::Errore => (600, 2),
        }
    }
}
#[repr(C)]
struct Richiesta {
    numero: i32,
    importanza: i32,
    canale: i32,
    _vuoto: i32,
    nome: usize,
}

thread_local! {
    static NEGATO: Cell<bool> = const { Cell::new(false) };
}
/// Quello che si e' appena chiesto non si puo' fare.
pub fn nega() {
    NEGATO.set(true);
}
/// Vero se dall'ultima volta qualcosa e' stato negato.
pub fn negato() -> bool {
    NEGATO.take()
}

/// Da chiamare solo dal fotogramma di una finestra, dove il gioco fa suonare anche le sue.
pub fn suona(s: Suono) {
    #[cfg(test)]
    {
        SUONATI.with_borrow_mut(|v| v.push(s));
        return;
    }
    #[allow(unreachable_code)]
    {
        static BUONA: OnceLock<bool> = OnceLock::new();
        // push rbx; sub rsp, 0x20; mov edx, [rcx]
        let buona = BUONA.get_or_init(|| match controlla(CHIEDI, &[0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x11]) {
            Ok(()) => true,
            Err(x) => {
                scrivi(&format!("[suoni] finestre senza suoni: {x}"));
                false
            }
        });
        if *buona {
            let (numero, importanza) = s.numero();
            let r = Richiesta { numero, importanza, canale: 1, _vuoto: 0, nome: rva(CURSORE) };
            unsafe { f::<unsafe extern "system" fn(*const Richiesta)>(CHIEDI)(&r) }
        }
    }
}
/// Dove sono, in un pezzo di memoria, i suoni che la lista del gioco fa da sola: numero, canale 1 e uno dei due nomi.
fn della_lista(v: &[usize], nomi: [usize; 2]) -> Vec<usize> {
    (0..v.len().saturating_sub(2)).filter(|i| nomi.contains(&v[i + 2]) && v[i + 1] & 0xffff_ffff == 1 && v[*i] as i32 >= 0).collect()
}
/// Sotto la nostra finestra c'e' una lista del gioco che non si vede: le frecce muovono anche lei, e suonerebbe per conto suo.
pub fn zitta(dialogo: usize) {
    let v = blocco(dialogo, FINESTRA / 8);
    let trovati = della_lista(&v, [rva(CURSORE), rva(ERRORE)]);
    for i in &trovati {
        // un numero negativo per il gioco vuol dire nessun suono
        let _ = scrivi_memoria(dialogo + i * 8, &(-1i32).to_le_bytes());
    }
    scrivi(&format!("[suoni] lista sotto la finestra: {} suoni spenti", trovati.len()));
}

#[cfg(test)]
thread_local!(static SUONATI: std::cell::RefCell<Vec<Suono>> = const { std::cell::RefCell::new(vec![]) });
/// I suoni chiesti finora dalla prova.
#[cfg(test)]
pub fn sentiti() -> Vec<Suono> {
    SUONATI.take()
}

#[cfg(test)]
mod prove {
    use super::*;
    #[test]
    fn suoni_della_lista() {
        assert_eq!((size_of::<Richiesta>(), std::mem::offset_of!(Richiesta, nome)), (24, 16));
        // come li prepara il gioco (0x785060): cursore 0,0,1 ed errore 600,2,1; gli altri non si toccano
        let v = [7, 0, 1, 0x10, 600 | 2 << 32, 1, 0x20, 100 | 2 << 32, 1, 0x30, 0xffff_ffff, 1, 0x10, 5, 2, 0x20];
        assert_eq!(della_lista(&v, [0x10, 0x20]), [1, 4]);
        assert!(della_lista(&[], [0x10, 0x20]).is_empty() && della_lista(&[0x10], [0x10, 0x20]).is_empty());
    }
    /// I numeri scritti qui sono quelli che il gioco usa davvero coi suoi nomi.
    #[test]
    fn stessi_del_gioco() {
        let Some(g) = std::env::var_os("GIOCO") else { return };
        use std::io::{Read, Seek, SeekFrom};
        let mut e = std::fs::File::open(std::path::Path::new(&g).join("nightreign.exe")).unwrap();
        let mut leggi = |dove: u64, n: usize| {
            let mut b = vec![0u8; n];
            e.seek(SeekFrom::Start(dove)).unwrap();
            e.read_exact(&mut b).unwrap();
            b
        };
        // il codice sta 0xa00 byte prima che in memoria, i testi 0x1000
        assert_eq!(leggi(CHIEDI as u64 - 0xa00, 8), [0x40, 0x53, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x11]);
        let mut nome = |r: usize| {
            let b = leggi(r as u64 - 0x1000, 40);
            let v: Vec<u16> = b.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
            String::from_utf16(&v).unwrap()
        };
        assert_eq!((nome(CURSORE).as_str(), nome(ERRORE).as_str(), nome(0x2c39024).as_str()), ("カーソル移動", "エラー", "決定"));
    }
}
