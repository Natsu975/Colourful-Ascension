//! Cosa puo' avere ogni arma dell'arena: rarita', abilita', incantesimi, effetti di serie e i testi che li spiegano.
//! Viene tutto dalle tabelle e dai testi del gioco: nella sua lingua, e coi ritocchi di Daybreak.
use crate::{arena_dati::{Catalogo, Rarita}, finestra::semplice, tabelle::{Tavole, ARMI_PRONTE}, trovare::Uscite};
use std::{collections::{HashMap, HashSet}, sync::Arc};

const GRUPPI_ABILITA: usize = 0x3520; // SwordArtsTableParam
const GRUPPI_MAGIE: usize = 0x3568; // MagicTableParam
const GRUPPI_EFFETTI: usize = 0x34d8; // AttachEffectTableParam
const ABILITA: usize = 0x1828; // SwordArtsParam
const MAGIE: usize = 0x478; // MagicParam
/// Categorie dei testi: nome e spiegazione.
const T_ABILITA: [u32; 2] = [42, 45];
const T_MAGIE: [u32; 2] = [14, 28];
const T_ARMI: u32 = 25;
/// L'abilita' che vuol dire "nessuna abilita'".
const NESSUNA: u32 = 10;
pub const RARITA: [&str; 4] = ["Comune", "Non comune", "Rara", "Leggendaria"];

/// Cosa c'e' in un posto se non si sceglie niente.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Serie {
    #[default]
    Niente,
    Uno(u32),
    /// Uno a caso fra tanti, come quando l'arma si trova in partita.
    Caso,
}
/// Un'abilita' o un incantesimo.
#[derive(Clone, PartialEq, Debug)]
pub struct Potere {
    pub nome: String,
    pub info: String,
    pub icona: u32,
}
/// Quello che il gioco puo' dare a un'arma.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Possibili {
    pub rarita: usize,
    pub abilita: Serie,
    /// Fra cui scegliere, in ordine di nome; vuoto se non c'e' scelta.
    pub quali_abilita: Arc<[u32]>,
    /// Posti per gli incantesimi: bastoni e sigilli ne hanno due.
    pub incantesimi: usize,
    pub quali_incantesimi: Arc<[u32]>,
    pub effetti: [Serie; 3],
    /// Gli stessi posti quando e' rossa; niente = quest'arma rossa non c'e'.
    pub rossi: Option<[Serie; 3]>,
}

/// Un'arma gia' pronta del gioco (EquipParamCustomWeapon): da che gruppi escono abilita', effetti e incantesimi.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pronta {
    pub vale: bool,
    pub arma: u32,
    pub abilita: i32,
    pub effetti: [i32; 3],
    /// Gli effetti di quando esce rossa nella Profondita'.
    pub rossi: [i32; 3],
    pub incantesimi: [i32; 2],
}
/// Tutte le armi pronte, e per ogni arma la riga migliore fatta con lei.
#[derive(Default)]
pub struct Pronte {
    righe: HashMap<i32, Pronta>,
    migliori: HashMap<u32, (bool, i32)>,
    effetti: HashMap<i32, Vec<u32>>,
}
fn i(r: &[u8], o: usize) -> i32 {
    r.get(o..o + 4).map_or(0, |x| i32::from_le_bytes(x.try_into().unwrap()))
}
impl Pronte {
    pub fn da(t: &dyn Tavole) -> Pronte {
        let effetti = gruppi(t, GRUPPI_EFFETTI);
        let p = Self::con(t.tutte(ARMI_PRONTE, 0x30).into_iter().map(|(n, r)| {
            (n, Pronta { vale: r[0] == 1, arma: i(&r, 4) as u32, abilita: i(&r, 8), effetti: [0xc, 0x10, 0x14].map(|o| i(&r, o)), rossi: [0x24, 0x28, 0x2c].map(|o| i(&r, o)), incantesimi: [0x1c, 0x20].map(|o| i(&r, o)) })
        }));
        Pronte { effetti, ..p }
    }
    /// I malus: quelli del catalogo, e gli altri che escono dagli stessi gruppi (piu' forti, o che il catalogo non ha).
    pub fn malus(&self, c: &Catalogo) -> HashSet<i32> {
        let noti: HashSet<u32> = c.effetti.iter().filter(|e| c.malus(e)).map(|e| e.id).collect();
        self.effetti.values().filter(|g| g.iter().any(|e| noti.contains(e))).flatten().chain(&noti).map(|e| *e as i32).collect()
    }
    pub fn con(v: impl IntoIterator<Item = (i32, Pronta)>) -> Pronte {
        let righe: HashMap<i32, Pronta> = v.into_iter().collect();
        let mut migliori: HashMap<u32, (bool, i32)> = HashMap::new();
        for (n, p) in &righe {
            let q = (!p.vale, *n);
            migliori.entry(p.arma).and_modify(|m| *m = q.min(*m)).or_insert(q);
        }
        Pronte { righe, migliori, effetti: HashMap::new() }
    }
    /// La riga dell'arma, quella della stessa arma senza elemento, o la prima fatta con quest'arma; -1 = nessuna.
    pub fn riga_di(&self, id: u32, base: u32) -> i32 {
        if let Some(r) = [id, base].into_iter().find(|x| self.righe.contains_key(&(*x as i32))) {
            return r as i32;
        }
        [id, base].iter().filter_map(|x| self.migliori.get(x).map(|m| (m.0, *x != id, m.1))).min().map_or(-1, |x| x.2)
    }
}

/// Gruppi da cui il gioco sorteggia: numero del gruppo -> voci che possono uscire.
fn gruppi(t: &dyn Tavole, quale: usize) -> HashMap<i32, Vec<u32>> {
    let mut g: HashMap<i32, Vec<u32>> = HashMap::new();
    for (n, r) in t.tutte(quale, 10) {
        let (voce, peso) = (i(&r, 4), u16::from_le_bytes([r[8], r[9]]));
        if voce > 0 && peso > 0 {
            g.entry(n).or_default().push(voce as u32);
        }
    }
    g
}
#[derive(Default)]
pub struct Poteri {
    armi: HashMap<u32, Possibili>,
    abilita: HashMap<u32, Potere>,
    incantesimi: HashMap<u32, Potere>,
    descrizioni: HashMap<u32, String>,
    /// Quello che esce davvero in partita.
    pub uscite: Uscite,
}
/// `icona`: dove sta il suo numero nella riga.
fn leggi_poteri(t: &dyn Tavole, tabella: usize, icona: usize, testi: [u32; 2], quali: HashSet<i32>) -> HashMap<u32, Potere> {
    t.righe(tabella, &quali, icona + 2).into_iter().filter_map(|(n, r)| {
        let n = n as u32;
        let nome = t.testo(testi[0], n);
        let info = t.testo(testi[1], n).split_whitespace().collect::<Vec<_>>().join(" ");
        (!nome.trim().is_empty()).then(|| (n, Potere { nome: nome.trim().into(), info, icona: u16::from_le_bytes([r[icona], r[icona + 1]]) as u32 }))
    }).collect()
}
/// Solo quelli con un nome, in ordine di nome e senza doppioni.
fn in_ordine(v: impl IntoIterator<Item = u32>, nomi: &HashMap<u32, Potere>) -> Arc<[u32]> {
    let mut o: Vec<(String, u32)> = v.into_iter().filter_map(|x| nomi.get(&x).map(|p| (semplice(&p.nome), x))).collect();
    o.sort();
    o.dedup_by_key(|x| x.1);
    o.into_iter().map(|x| x.1).collect()
}
impl Poteri {
    /// `armi`: per ogni arma del catalogo, versioni comprese, la sua abilita' e la rarita'.
    pub fn da(t: &dyn Tavole, c: &Catalogo, armi: &HashMap<u32, (u32, usize)>) -> Poteri {
        let pronte = Pronte::da(t);
        let (ga, gi, ge) = (gruppi(t, GRUPPI_ABILITA), gruppi(t, GRUPPI_MAGIE), gruppi(t, GRUPPI_EFFETTI));
        let tutte = |base: &crate::arena_dati::Arma| std::iter::once(base.id).chain(base.varianti.iter().map(|v| v.0)).collect::<Vec<_>>();
        let righe: HashMap<u32, Option<Pronta>> = c.armi.iter().flat_map(|a| tutte(a).into_iter().map(|id| (id, pronte.righe.get(&pronte.riga_di(id, a.id)).copied())).collect::<Vec<_>>()).collect();
        let voci = |g: &HashMap<i32, Vec<u32>>, quali: &mut dyn Iterator<Item = i32>| quali.collect::<HashSet<_>>().iter().filter_map(|n| g.get(n)).flatten().map(|x| *x as i32).collect::<HashSet<i32>>();
        let mut servono = voci(&ga, &mut righe.values().flatten().map(|p| p.abilita));
        servono.extend(armi.values().map(|a| a.0 as i32));
        let abilita = leggi_poteri(t, ABILITA, 0x1a, T_ABILITA, servono);
        let incantesimi = leggi_poteri(t, MAGIE, 0x14, T_MAGIE, voci(&gi, &mut righe.values().flatten().flat_map(|p| p.incantesimi)));
        let (mut fatte_a, mut fatti_i): (HashMap<i32, Arc<[u32]>>, HashMap<[i32; 2], Arc<[u32]>>) = Default::default();
        let vuoto: Vec<u32> = vec![];
        let di = |g: &'_ HashMap<i32, Vec<u32>>, n: i32| g.get(&n).cloned().unwrap_or_default();
        let armi = righe.into_iter().map(|(id, p)| {
            let (sua, rarita) = armi.get(&id).copied().unwrap_or((NESSUNA, 0));
            let p = p.unwrap_or(Pronta { vale: false, arma: id, abilita: -1, effetti: [-1; 3], rossi: [-1; 3], incantesimi: [-1; 2] });
            let quali = fatte_a.entry(p.abilita).or_insert_with(|| in_ordine(ga.get(&p.abilita).unwrap_or(&vuoto).iter().copied(), &abilita)).clone();
            // senza un gruppo l'arma tiene l'abilita' che ha di suo
            let una = if quali.is_empty() { sua } else { quali[0] };
            let serie = if quali.len() > 1 { Serie::Caso } else if una == NESSUNA || !abilita.contains_key(&una) { Serie::Niente } else { Serie::Uno(una) };
            let magie = fatti_i.entry(p.incantesimi).or_insert_with(|| in_ordine(p.incantesimi.iter().flat_map(|n| di(&gi, *n)), &incantesimi)).clone();
            let serie_di = |v: [i32; 3]| v.map(|n| match ge.get(&n).map_or(&[][..], |v| v) {
                [] => Serie::Niente,
                [x] => Serie::Uno(*x),
                _ => Serie::Caso,
            });
            (id, Possibili {
                rarita: rarita.min(RARITA.len() - 1),
                abilita: serie,
                quali_abilita: if serie == Serie::Caso { quali } else { Arc::default() },
                incantesimi: if magie.is_empty() { 0 } else { p.incantesimi.iter().filter(|n| gi.contains_key(n)).count() },
                quali_incantesimi: magie,
                effetti: serie_di(p.effetti),
                // rosse escono solo quelle blu e viola
                rossi: (p.rossi.iter().any(|n| *n > 0) && (1..=2).contains(&rarita)).then(|| serie_di(p.rossi)),
            })
        }).collect();
        // della descrizione basta il primo pezzo: il resto e' storia
        let descrizioni = c.armi.iter().map(|a| (a.id, t.testo(T_ARMI, a.id).split("\n\n").next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" "))).filter(|x| !x.1.is_empty()).collect();
        Poteri { armi, abilita, incantesimi, descrizioni, uscite: Uscite::da(t) }
    }
    pub fn di(&self, arma: u32) -> Possibili {
        self.armi.get(&arma).cloned().unwrap_or_default()
    }
    /// `posto`: 0 l'abilita', 1 e 2 gli incantesimi.
    pub fn cerca(&self, posto: usize, id: u32) -> Option<&Potere> {
        if posto == 0 { self.abilita.get(&id) } else { self.incantesimi.get(&id) }
    }
    /// I posti che ha un'arma, fra i tre.
    pub fn posti(&self, arma: u32) -> Vec<usize> {
        self.armi.get(&arma).map_or(vec![], |p| (0..3).filter(|k| if *k == 0 { p.abilita != Serie::Niente } else { *k <= p.incantesimi }).collect())
    }
    pub fn quali(&self, arma: u32, posto: usize) -> Arc<[u32]> {
        self.armi.get(&arma).map_or(Arc::default(), |p| if posto == 0 { p.quali_abilita.clone() } else { p.quali_incantesimi.clone() })
    }
    /// Toglie quello che l'arma non puo' avere, e il secondo incantesimo se e' uguale al primo.
    pub fn sistema(&self, arma: Option<u32>, scelti: &mut [Option<u32>; 3]) {
        for k in 0..3 {
            let buono = arma.zip(scelti[k]).is_some_and(|(a, x)| self.posti(a).contains(&k) && self.quali(a, k).contains(&x));
            if !buono || (k == 2 && scelti[1] == scelti[2]) {
                scelti[k] = None;
            }
        }
    }
    /// Le rarita' con cui si puo' avere un'arma: la sua, quelle piu' alte e la rossa.
    pub fn rarita(&self, arma: u32, livello: u32) -> Vec<Rarita> {
        let di = self.di(arma);
        let piu = (1..=livello).filter(|n| di.rarita + *n as usize <= 3).map(Rarita::Piu);
        std::iter::once(Rarita::Sua).chain(piu).chain(di.rossi.map(|_| Rarita::Rossa)).collect()
    }
    /// Cosa c'e' di serie nei posti degli effetti.
    pub fn serie(&self, arma: u32, r: Rarita) -> [Serie; 3] {
        let di = self.di(arma);
        di.rossi.filter(|_| r == Rarita::Rossa).unwrap_or(di.effetti)
    }
    pub fn descrizione(&self, base: u32) -> &str {
        self.descrizioni.get(&base).map_or("", |t| t)
    }
    pub fn quanti(&self) -> [usize; 4] {
        [self.armi.len(), self.abilita.len(), self.incantesimi.len(), self.descrizioni.len()]
    }
}
impl Potere {
    pub fn immagine(&self) -> String {
        if self.icona == 0 { String::new() } else { format!("MENU_ItemIcon_{:05}", self.icona) }
    }
}

#[cfg(test)]
pub mod prove {
    use super::*;
    use crate::arena_dati::prove::catalogo;
    use std::path::PathBuf;
    /// Tabelle e testi veri, copiati dal gioco in una cartella (TABELLE) da strumenti/copia_tabelle.py: nel progetto non ci possono stare.
    pub struct Copia(PathBuf);
    pub fn copia() -> Option<Copia> {
        Some(Copia(std::env::var("TABELLE").ok()?.into()))
    }
    impl Tavole for Copia {
        fn righe(&self, quale: usize, cerca: &HashSet<i32>, lunga: usize) -> HashMap<i32, Vec<u8>> {
            self.tutte(quale, lunga).into_iter().filter(|r| cerca.contains(&r.0)).collect()
        }
        fn tutte(&self, quale: usize, lunga: usize) -> Vec<(i32, Vec<u8>)> {
            let d = std::fs::read(self.0.join(format!("{quale:x}.tab"))).unwrap();
            let l = i(&d, 0) as usize;
            assert!(l >= lunga, "{quale:x}: righe da {l} byte");
            d[4..].chunks_exact(4 + l).map(|r| (i(r, 0), r[4..4 + lunga].to_vec())).collect()
        }
        fn testo(&self, categoria: u32, numero: u32) -> String {
            use std::sync::OnceLock;
            static T: OnceLock<HashMap<(u32, u32), String>> = OnceLock::new();
            T.get_or_init(|| std::fs::read_to_string(self.0.join("testi.txt")).unwrap().lines().filter_map(|r| {
                let mut p = r.splitn(3, '\t');
                Some(((p.next()?.parse().ok()?, p.next()?.parse().ok()?), p.next()?.replace("\\n", "\n")))
            }).collect()).get(&(categoria, numero)).cloned().unwrap_or_default()
        }
    }
    /// Quello che serve alla finestra quando le tabelle vere non ci sono.
    pub fn finti(c: &Catalogo) -> Poteri {
        let potere = |n: u32, che: &str| (n, Potere { nome: format!("{che} {n}"), info: format!("Cosa fa {che} {n}, spiegato in una frase abbastanza lunga da andare a capo almeno una volta nella finestra"), icona: n });
        let (a, m): (Arc<[u32]>, Arc<[u32]>) = ((100..157).collect(), (4000..4090).collect());
        let mut p = Poteri { abilita: a.iter().map(|n| potere(*n, "Abilità")).chain([potere(1016, "Unica")]).collect(), incantesimi: m.iter().map(|n| potere(*n, "Incantesimo")).collect(), ..Default::default() };
        for x in &c.armi {
            p.descrizioni.insert(x.id, "Arma di prova descritta in modo piuttosto lungo, ".repeat(9));
            for (k, id) in std::iter::once(x.id).chain(x.varianti.iter().map(|v| v.0)).enumerate() {
                let magica = ["Bastoni", "Sigilli"].contains(&c.tipi[x.tipo].as_str());
                let unica = !magica && x.varianti.is_empty();
                p.armi.insert(id, Possibili {
                    rarita: id as usize / 10000 % 4,
                    abilita: if magica { Serie::Niente } else if unica { Serie::Uno(1016) } else { Serie::Caso },
                    // ogni elemento ha le sue abilita', in parte uguali
                    quali_abilita: if magica || unica { Arc::default() } else { a[k * 3..].into() },
                    incantesimi: if magica { 2 } else { 0 },
                    quali_incantesimi: if magica { m.clone() } else { Arc::default() },
                    effetti: [Serie::Caso, Serie::Niente, Serie::Niente],
                    rossi: (1..=2).contains(&(id as usize / 10000 % 4)).then_some([Serie::Caso; 3]),
                });
            }
        }
        // in partita: un effetto, tre se rossa; le versioni con un elemento non escono
        let gruppi = c.armi.iter().map(|a| (a.id as i32, a.gruppo.iter().copied().step_by(2).collect())).collect();
        p.uscite = Uscite::con(gruppi, c.armi.iter().map(|a| (a.id, crate::trovare::Uscita { gradino: 0, effetti: [a.id as i32, -1, -1], rossi: if p.di(a.id).rossi.is_some() { [a.id as i32; 3] } else { [-1; 3] } })));
        p
    }
    /// Nei gruppi dei malus non ci sono bonus, e si riconoscono anche i malus che il catalogo non ha.
    #[test]
    fn malus_veri() {
        let Some(t) = copia() else { return };
        let c = catalogo(true);
        let m = Pronte::da(&t).malus(&c);
        println!("malus: {}", m.len());
        assert!((50..80).contains(&m.len()) && [8760000, 8810050, 6851011].iter().all(|e| m.contains(e)));
        assert!(c.effetti.iter().all(|e| c.malus(e) == m.contains(&(e.id as i32))));
    }
    #[test]
    fn righe_delle_armi() {
        let p = |n: i32, vale, arma| (n, Pronta { vale, arma, abilita: -1, effetti: [-1; 3], rossi: [-1; 3], incantesimi: [-1; 2] });
        let p = Pronte::con([p(100, true, 100), p(7000, false, 200), p(8000, true, 200), p(9000, true, 205), p(9500, false, 300)]);
        assert_eq!(p.riga_di(100, 100), 100);
        assert_eq!(p.riga_di(105, 100), 100, "variante senza riga sua: quella dell'arma normale");
        assert_eq!(p.riga_di(205, 200), 9000, "prima una riga con proprio quest'arma");
        assert_eq!(p.riga_di(200, 200), 8000, "fra due vale quella buona");
        assert_eq!((p.riga_di(300, 300), p.riga_di(1, 2)), (9500, -1));
    }
    #[test]
    fn restano_solo_i_possibili() {
        let c = catalogo(true);
        let p = finti(&c);
        let normale = c.armi.iter().find(|a| a.varianti.len() > 6).unwrap();
        let bastone = c.armi.iter().find(|a| c.tipi[a.tipo] == "Bastoni").unwrap().id;
        let dopo = |arma: Option<u32>, mut s: [Option<u32>; 3]| {
            p.sistema(arma, &mut s);
            s
        };
        assert_eq!((p.posti(normale.id), p.posti(bastone), p.posti(1)), (vec![0], vec![1, 2], vec![]));
        assert_eq!(dopo(Some(normale.id), [Some(100), Some(4000), None]), [Some(100), None, None]);
        assert_eq!(dopo(Some(normale.varianti[0].0), [Some(100), None, None]), [None; 3], "l'elemento cambia le abilita' possibili");
        assert_eq!(dopo(Some(bastone), [Some(100), Some(4000), Some(4000)]), [None, Some(4000), None]);
        assert_eq!(dopo(None, [Some(100), Some(4000), None]), [None; 3]);
    }
    /// Con le tabelle vere: ogni arma ha rarita', immagine e spiegazione di tutto quello che puo' avere.
    #[test]
    fn dalle_tabelle_vere() {
        let Some(t) = copia() else { return };
        let c = catalogo(true);
        let s = crate::arena_numeri::Schede::da(&t, &c);
        let p = &s.poteri;
        let ids: Vec<u32> = c.armi.iter().flat_map(|a| std::iter::once(a.id).chain(a.varianti.iter().map(|v| v.0))).collect();
        println!("armi, abilita', incantesimi, descrizioni: {:?} su {}", p.quanti(), ids.len());
        assert_eq!(p.quanti()[0], ids.len());
        for id in &ids {
            assert!(s.armi[id].icona > 0, "{id} senza immagine");
            for k in p.posti(*id) {
                let v = p.quali(*id, k);
                assert!(k == 0 && p.di(*id).abilita != Serie::Caso || v.len() > 1);
                assert!(v.iter().all(|x| p.cerca(k, *x).is_some_and(|x| x.icona > 0 && !x.info.is_empty())), "{id} posto {k}");
            }
            if let Serie::Uno(x) = p.di(*id).abilita {
                assert!(p.cerca(0, x).is_some());
            }
        }
        let di = |n: &str| c.armi.iter().find(|a| a.nome == n).unwrap().id;
        let (pugnale, reduvia, bastone) = (di("Pugnale"), di("Reduvia"), di("Bastone di scintipietra"));
        assert_eq!((p.di(pugnale).abilita, p.di(reduvia).abilita, p.posti(bastone)), (Serie::Caso, Serie::Uno(1016), vec![1, 2]));
        assert_eq!(p.di(pugnale).effetti, [Serie::Caso, Serie::Niente, Serie::Niente]);
        // quella di serie c'e' fra le possibili dell'arma normale, non fra quelle della versione di fuoco
        assert!(p.quali(pugnale, 0).contains(&800) && !p.quali(pugnale + 500, 0).contains(&800) && p.quali(pugnale + 500, 0).contains(&4170));
    }
}
