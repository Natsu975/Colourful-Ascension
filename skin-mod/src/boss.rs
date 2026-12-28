//! Mette il boss scelto nel Colosseo: riscrive la mappa e gli eventi m13_20 installati con la mod, che il gioco apre solo
//! quando ci si arriva. Signori della Notte e Sovrani Oscuri restano invece nella loro arena del giorno 3.
use crate::{cartella_dll, dcx, scrivi};
use std::{path::Path, sync::OnceLock};

/// Il boss del Colosseo negli eventi, e il numero della sua copia sulla mappa: 9001 lo usano gia' i mostri che c'erano.
const NOSTRO: u32 = 13200810;
const COPIA: u32 = 9050;
/// Modelli che il Colosseo carica gia' per i suoi mostri.
const DI_CASA: [&str; 3] = ["c3400", "c4270", "c4640"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dove {
    /// Modello, mente (NpcThinkParam) e scheda (NpcParam).
    Colosseo(&'static str, i32, i32),
    /// Riga di NightBossMenuParam: e' il bersaglio della spedizione.
    SuaArena(u32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Voce {
    pub id: u32,
    /// Numero corto che viaggia nel gruppo: i nemici da 0 in su, i signori da 255 in giu'. Cosi' si aggiunge in fondo a tutti e due.
    pub numero: u8,
    pub dove: Dove,
}
fn tabella() -> &'static [Voce] {
    static T: OnceLock<Vec<Voce>> = OnceLock::new();
    T.get_or_init(|| {
        let (mut su, mut giu) = (0..=u8::MAX, (0..=u8::MAX).rev());
        include_str!("../../strumenti/boss_arena.txt").lines().filter_map(|r| {
            let v: Vec<&'static str> = r.split_whitespace().collect();
            match v[..] {
                ["nemico", id, modello, mente, scheda] => Some(Voce { id: id.parse().ok()?, numero: su.next()?, dove: Dove::Colosseo(modello, mente.parse().ok()?, scheda.parse().ok()?) }),
                ["signore", id, riga] => Some(Voce { id: id.parse().ok()?, numero: giu.next()?, dove: Dove::SuaArena(riga.parse().ok()?) }),
                _ => None,
            }
        }).collect()
    })
}
pub fn cerca(id: u32) -> Option<&'static Voce> {
    tabella().iter().find(|v| v.id == id)
}
pub fn col_numero(n: u8) -> Option<&'static Voce> {
    tabella().iter().find(|v| v.numero == n)
}
/// Uno a caso fra `n`.
pub fn a_caso(n: usize) -> usize {
    use std::hash::{BuildHasher, Hasher};
    std::hash::RandomState::new().build_hasher().finish() as usize % n.max(1)
}

// ---- i due file ----
fn u32_(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn u64_(d: &[u8], o: usize) -> Option<usize> {
    Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?) as usize).filter(|x| *x < 0x400_0000)
}
fn metti(d: &mut [u8], o: usize, v: u32) -> Option<()> {
    d.get_mut(o..o + 4)?.copy_from_slice(&v.to_le_bytes());
    Some(())
}
/// Parola a 16 bit, fino allo zero.
fn parola(d: &[u8], o: usize) -> Option<String> {
    let v: Vec<u16> = d.get(o..)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).take(300).collect();
    String::from_utf16(&v).ok()
}
/// Riscrive una parola con una lunga uguale.
fn riscrivi(d: &mut [u8], o: usize, nuova: &str) -> Option<()> {
    let b: Vec<u8> = nuova.encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
    if parola(d, o)?.encode_utf16().count() * 2 != b.len() {
        return None;
    }
    d.get_mut(o..o + b.len())?.copy_from_slice(&b);
    Some(())
}
/// Dove cominciano le voci di una sezione della mappa.
fn sezione(m: &[u8], nome: &str) -> Option<Vec<usize>> {
    let mut o = 0x10;
    while o != 0 {
        let n = u32_(m, o + 4)? as usize;
        let mut v = (0..n.min(0x10000)).map(|k| u64_(m, o + 16 + 8 * k)).collect::<Option<Vec<_>>>()?;
        let dopo = v.pop()?;
        if parola(m, u64_(m, o + 8)?)? == nome {
            return Some(v);
        }
        o = dopo;
    }
    None
}
/// La mappa col boss chiesto. `None`: non e' il Colosseo dell'arena, e allora non va usata nemmeno a meta'.
fn mappa(m: &mut [u8], modello: &str, mente: i32, scheda: i32) -> Option<()> {
    let modelli = sezione(m, "MODEL_PARAM_ST")?;
    let nomi = modelli.iter().map(|o| parola(m, o + u64_(m, *o)?)).collect::<Option<Vec<_>>>()?;
    let nemico = |o: usize, dove: usize| u32_(m, o + dove) == Some(2);
    let parte = sezione(m, "PARTS_PARAM_ST")?.into_iter().find(|o| nemico(*o, 0xc) && u64_(m, o + 0x60).and_then(|e| u32_(m, o + e)) == Some(NOSTRO))?;
    let quale = if DI_CASA.contains(&modello) {
        nomi.iter().position(|n| n == modello)?
    } else {
        // il posto lasciato libero per noi: l'unico mostro che non e' di casa
        let k = (0..nomi.len()).find(|k| nemico(modelli[*k], 8) && !DI_CASA.contains(&nomi[*k].as_str()))?;
        let o = modelli[k];
        let percorso = o + u64_(m, o + 0x10)?;
        let nuovo = parola(m, percorso)?.replace(&nomi[k], modello);
        riscrivi(m, percorso, &nuovo)?;
        riscrivi(m, o + u64_(m, o)?, modello)?;
        k
    };
    riscrivi(m, parte + u64_(m, parte)?, &format!("{modello}_{COPIA}"))?;
    metti(m, parte + 8, COPIA)?;
    metti(m, parte + 0x14, quale as u32)?;
    let dati = parte + u64_(m, parte + 0x68)?;
    metti(m, dati + 8, mente as u32)?;
    metti(m, dati + 0xc, scheda as u32)
}
/// Gli eventi col nome del boss chiesto, nella barra della vita e quando cade. Quante volte c'era.
fn eventi(d: &mut [u8], id: u32) -> Option<usize> {
    let testa = |k: usize| u64_(d, 16 + 8 * k);
    let (n_eventi, o_eventi, o_istr, l_arg, o_arg) = (testa(0)?, testa(1)?, testa(3)?, testa(12)?, testa(13)?);
    if !d.starts_with(b"EVD\0") {
        return None;
    }
    // evento 0: chi prepara il combattimento riceve il boss, la musica e il nome
    let zero = (0..n_eventi).map(|k| o_eventi + 48 * k).find(|e| u64_(d, *e) == Some(0))?;
    let prima = (0..u64_(d, zero + 8)?).find_map(|k| {
        let i = o_istr + u64_(d, zero + 16)? + 32 * k;
        let a = o_arg + u64_(d, i + 16).filter(|_| u32_(d, i) == Some(2000) && u32_(d, i + 4) == Some(6) && u64_(d, i + 8) == Some(20))?;
        (u32_(d, a + 4) == Some(90075901) && u32_(d, a + 8) == Some(NOSTRO)).then(|| u32_(d, a + 16))?
    })?;
    let posti: Vec<usize> = (o_arg..o_arg + l_arg).step_by(4).filter(|o| u32_(d, *o) == Some(prima)).collect();
    posti.iter().try_for_each(|o| metti(d, *o, id))?;
    Some(posti.len())
}
/// Riscrive un archivio solo se cambia qualcosa, e controlla di rileggere quello che ha scritto.
fn cambia(p: &Path, f: impl FnOnce(&mut [u8]) -> Option<()>) -> Result<bool, String> {
    let e = |x: std::io::Error| x.to_string();
    let prima = dcx::apri(&std::fs::read(p).map_err(e)?)?;
    let mut dopo = prima.clone();
    f(&mut dopo).ok_or("file diverso dal previsto")?;
    if dopo == prima {
        return Ok(false);
    }
    let c = dcx::chiudi(&dopo)?;
    if dcx::apri(&c)? != dopo {
        return Err("archivio riletto diverso".into());
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, c).and_then(|_| std::fs::rename(&tmp, p)).map_err(e)?;
    Ok(true)
}
fn in_cartella(mod_: &Path, v: &Voce) -> Result<bool, String> {
    let Dove::Colosseo(modello, mente, scheda) = v.dove else { return Ok(false) };
    let a = cambia(&mod_.join("map/mapstudio/m13_20_00_00.msb.dcx"), |m| mappa(m, modello, mente, scheda)).map_err(|e| format!("mappa: {e}"))?;
    let b = cambia(&mod_.join("event/m13_20_00_00.emevd.dcx"), |d| eventi(d, v.id).map(|_| ())).map_err(|e| format!("eventi: {e}"))?;
    Ok(a || b)
}
/// Prepara il Colosseo per questo boss. Va fatto prima di arrivarci.
pub fn prepara(v: &Voce) -> Result<(), String> {
    let c = cartella_dll().and_then(|c| Some(c.parent()?.join("mod"))).ok_or("cartella della mod sconosciuta")?;
    let cambiato = in_cartella(&c, v)?;
    scrivi(&format!("[boss] {} pronto al suo posto{}", v.id, if cambiato { "" } else { ", c'era gia'" }));
    Ok(())
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::arena_dati::prove::catalogo;
    #[test]
    fn tabella_completa() {
        let c = catalogo(true);
        assert_eq!(tabella().len(), c.boss.len());
        for b in &c.boss {
            let v = cerca(b.id).unwrap();
            assert_eq!(col_numero(v.numero), Some(v));
            // le prime due categorie sono Signori della Notte e Sovrani Oscuri
            assert_eq!(matches!(v.dove, Dove::SuaArena(_)), b.categorie[0] < 2, "{}", b.nome);
            if let Dove::Colosseo(m, mente, scheda) = v.dove {
                assert!(m.len() == 5 && m.starts_with('c') && m[1..].parse::<u32>().is_ok() && mente > 0 && scheda > 0);
            }
        }
        assert_eq!((cerca(902500300).unwrap().numero < 215, cerca(907500000).unwrap().numero), (true, 255));
        assert!(cerca(1).is_none() && a_caso(1) == 0 && (0..200).map(|_| a_caso(5)).max() == Some(4));
    }
    fn w16(d: &mut Vec<u8>, t: &str) {
        t.encode_utf16().chain([0]).for_each(|c| d.extend(c.to_le_bytes()));
    }
    /// Mappa finta: tre modelli e due mostri, il secondo e' il nostro.
    fn finta() -> Vec<u8> {
        let mut m = b"MSB ".to_vec();
        m.resize(0x10, 0);
        let sezione = |m: &mut Vec<u8>, nome: &str, voci: Vec<Vec<u8>>, ultima: bool| {
            let da = m.len();
            m.resize(da + 16 + 8 * (voci.len() + 1), 0);
            m[da + 4..da + 8].copy_from_slice(&(voci.len() as u32 + 1).to_le_bytes());
            let n = m.len() as u64;
            m[da + 8..da + 16].copy_from_slice(&n.to_le_bytes());
            w16(m, nome);
            for (k, v) in voci.iter().enumerate() {
                let n = m.len() as u64;
                m[da + 16 + 8 * k..da + 24 + 8 * k].copy_from_slice(&n.to_le_bytes());
                m.extend(v);
            }
            let n = if ultima { 0 } else { m.len() as u64 };
            m[da + 16 + 8 * voci.len()..da + 24 + 8 * voci.len()].copy_from_slice(&n.to_le_bytes());
        };
        let modello = |n: &str, tipo: u32| {
            let mut v = vec![0u8; 0x28];
            v[0] = 0x28;
            v[8..12].copy_from_slice(&tipo.to_le_bytes());
            w16(&mut v, n);
            let l = v.len() as u32;
            v[0x10..0x14].copy_from_slice(&l.to_le_bytes());
            w16(&mut v, &format!("W:\\chr\\{n}\\sib\\{n}.sib"));
            v
        };
        let parte = |n: &str, modello: u32, entita: u32| {
            let mut v = vec![0u8; 0x100];
            for (o, x) in [(0, 0xc0), (8, 9001), (0xc, 2), (0x14, modello), (0x60, 0x70), (0x68, 0x80), (0x70, entita), (0x88, 1), (0x8c, 2)] {
                v[o..o + 4].copy_from_slice(&u32::to_le_bytes(x));
            }
            let mut t = vec![];
            w16(&mut t, n);
            v[0xc0..0xc0 + t.len()].copy_from_slice(&t);
            v
        };
        sezione(&mut m, "MODEL_PARAM_ST", vec![modello("c3400", 2), modello("c2500", 2), modello("c4270", 2), modello("c4640", 2), modello("c0000", 4)], false);
        sezione(&mut m, "PARTS_PARAM_ST", vec![parte("c3400_9001", 0, 13200800), parte("c2500_9001", 1, NOSTRO)], true);
        m
    }
    /// Nome, copia, modello usato, mente e scheda del nostro mostro.
    fn letto(m: &[u8]) -> (String, u32, String, u32, u32) {
        let modelli = sezione(m, "MODEL_PARAM_ST").unwrap();
        let p = sezione(m, "PARTS_PARAM_ST").unwrap().into_iter().find(|o| u64_(m, o + 0x60).and_then(|e| u32_(m, o + e)) == Some(NOSTRO)).unwrap();
        let o = modelli[u32_(m, p + 0x14).unwrap() as usize];
        let y = p + u64_(m, p + 0x68).unwrap();
        let percorso = parola(m, o + u64_(m, o + 0x10).unwrap()).unwrap();
        let nome = parola(m, o + u64_(m, o).unwrap()).unwrap();
        assert_eq!(percorso.matches(&nome).count(), 2, "{percorso}");
        (parola(m, p + u64_(m, p).unwrap()).unwrap(), u32_(m, p + 8).unwrap(), nome, u32_(m, y + 8).unwrap(), u32_(m, y + 0xc).unwrap())
    }
    #[test]
    fn mappa_col_boss() {
        let mut m = finta();
        let lunga = m.len();
        // uno nuovo, uno di casa, di nuovo uno nuovo: si parte sempre da quello che c'e'
        for (n, a, b) in [("c4950", 7, 8), ("c4270", 9, 10), ("c2130", 11, 12), ("c2130", 11, 12)] {
            mappa(&mut m, n, a, b).unwrap();
            assert_eq!(letto(&m), (format!("{n}_9050"), 9050, n.to_string(), a as u32, b as u32));
        }
        assert_eq!(m.len(), lunga);
        let nomi: Vec<String> = sezione(&m, "MODEL_PARAM_ST").unwrap().iter().map(|o| parola(&m, o + 0x28).unwrap()).collect();
        assert_eq!(nomi, ["c3400", "c2130", "c4270", "c4640", "c0000"]);
        assert!(mappa(&mut finta(), "c99", 1, 1).is_none() && mappa(&mut [0; 64], "c4950", 1, 1).is_none() && mappa(&mut [], "c4950", 1, 1).is_none());
    }
    /// Con ARENA_PROVA = cartella coi file veri del Colosseo si prova anche su quelli, per tutti i boss.
    #[test]
    fn file_veri() {
        let Some(da) = std::env::var("ARENA_PROVA").ok().filter(|_| dcx::prove::oodle()) else { return };
        let qui = std::env::temp_dir().join(format!("boss_prova_{}", std::process::id()));
        for f in ["map/mapstudio/m13_20_00_00.msb.dcx", "event/m13_20_00_00.emevd.dcx"] {
            std::fs::create_dir_all(qui.join(f).parent().unwrap()).unwrap();
            std::fs::copy(Path::new(&da).join(f), qui.join(f)).unwrap();
        }
        let leggi = |f: &str| dcx::apri(&std::fs::read(qui.join(f)).unwrap()).unwrap();
        let (m0, e0) = (leggi("map/mapstudio/m13_20_00_00.msb.dcx"), leggi("event/m13_20_00_00.emevd.dcx"));
        for v in tabella() {
            let Dove::Colosseo(modello, mente, scheda) = v.dove else { continue };
            in_cartella(&qui, v).unwrap();
            let (m, mut e) = (leggi("map/mapstudio/m13_20_00_00.msb.dcx"), leggi("event/m13_20_00_00.emevd.dcx"));
            assert_eq!(letto(&m), (format!("{modello}_9050"), 9050, modello.to_string(), mente as u32, scheda as u32));
            assert!(m.len() == m0.len() && m.iter().zip(&m0).filter(|x| x.0 != x.1).count() < 60, "{}", v.id);
            // tornando al boss di partenza gli eventi sono quelli di kyrei71
            assert_eq!(eventi(&mut e, 902500300), Some(7));
            assert!(e == e0 && !in_cartella(&qui, v).unwrap());
        }
        std::fs::remove_dir_all(qui).unwrap();
    }
}
