//! I file originali del gioco, letti dai suoi archivi (data*.bhd/bdt) sul PC di chi gioca. Si legge e basta.
use std::{fs, io::{Read, Seek, SeekFrom}, path::Path};
use windows::{Win32::Security::Cryptography::*};

const QUALI: [&str; 5] = ["data0", "data1", "data2", "data3", "dlc01"];

fn nome(p: &str) -> u64 {
    p.to_lowercase().bytes().fold(0u64, |h, c| h.wrapping_mul(133).wrapping_add(c as u64))
}
fn base64(t: &[u8]) -> Vec<u8> {
    let (mut r, mut a, mut n) = (vec![], 0u32, 0);
    for c in t {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        a = a << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            r.push((a >> n) as u8);
        }
    }
    r
}
/// Un numero della chiave, e quel che segue.
fn pezzo(d: &[u8]) -> Option<(&[u8], &[u8])> {
    let (mut i, mut l) = (2, *d.get(1)? as usize);
    if l & 128 != 0 {
        let k = l & 127;
        l = d.get(2..2 + k)?.iter().fold(0, |a, x| a << 8 | *x as usize);
        i += k;
    }
    Some((d.get(i..i.checked_add(l)?)?, &d[i + l..]))
}
struct Chiave(BCRYPT_KEY_HANDLE, usize);
impl Chiave {
    fn nuova(pem: &[u8]) -> Option<Self> {
        let der = base64(pem);
        let (n, r) = pezzo(pezzo(&der)?.0)?;
        let (n, e) = (&n[n.iter().position(|x| *x != 0)?..], pezzo(r)?.0);
        let mut b = vec![];
        [0x3141_5352u32, n.len() as u32 * 8, e.len() as u32, n.len() as u32, 0, 0].iter().for_each(|x| b.extend(x.to_le_bytes()));
        b.extend(e);
        b.extend(n);
        let mut h = BCRYPT_KEY_HANDLE::default();
        unsafe { BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPUBLIC_BLOB, &mut h, &b, 0).is_ok() }.then(|| Self(h, n.len()))
    }
    fn apri(&self, d: &[u8]) -> Option<Vec<u8>> {
        let (mut r, mut t) = (Vec::with_capacity(d.len()), vec![0u8; self.1]);
        for c in d.chunks_exact(self.1) {
            let mut n = 0;
            unsafe { BCryptEncrypt(self.0, Some(c), None, None, Some(&mut t), &mut n, BCRYPT_PAD_NONE) }.ok().ok()?;
            r.extend(&t[1..]);
        }
        Some(r)
    }
}
impl Drop for Chiave {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyKey(self.0) };
    }
}
/// Gli indici degli archivi, aperti con le chiavi pubbliche che stanno dentro l'exe del gioco.
pub struct Archivi<'a>(&'a Path, Vec<(&'static str, Vec<u8>)>);
impl<'a> Archivi<'a> {
    pub fn nuovi(gioco: &'a Path) -> Option<Self> {
        let e = fs::read(gioco).ok()?;
        let (da, a) = (b"-----BEGIN RSA PUBLIC KEY-----", b"-----END");
        let mut chiavi = vec![];
        let mut i = 0;
        while let Some(p) = e[i..].windows(da.len()).position(|x| x == da) {
            let q = i + p + da.len();
            let f = q + e.get(q..(q + 4096).min(e.len()))?.windows(a.len()).position(|x| x == a)?;
            // gli a capo possono essere scritti come \n
            let t: Vec<u8> = e[q..f].iter().scan(0u8, |prima, c| { let salta = *prima == b'\\' && *c == b'n'; *prima = *c; Some(if salta { b' ' } else { *c }) }).collect();
            chiavi.extend(Chiave::nuova(&t));
            i = f;
        }
        let v = QUALI.iter().filter_map(|n| {
            let d = fs::read(gioco.with_file_name(format!("{n}.bhd"))).ok()?;
            let k = chiavi.iter().find(|k| d.get(..k.1).and_then(|b| k.apri(b)).is_some_and(|t| t.starts_with(b"BHD5")))?;
            Some((*n, k.apri(&d)?))
        }).collect::<Vec<_>>();
        (!v.is_empty()).then_some(Self(gioco, v))
    }
    /// Un file com'e' nell'archivio, ancora compresso.
    pub fn leggi(&self, p: &str) -> Option<Vec<u8>> {
        let h = nome(p);
        self.1.iter().find_map(|(n, d)| {
            let (i4, i8) = (|o: usize| Some(u32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?) as usize), |o: usize| Some(u64::from_le_bytes(d.get(o..o + 8)?.try_into().ok()?)));
            let (quanti, da) = (i4(16)?, i4(20)?);
            let r = (0..quanti).find_map(|b| {
                let (n, o) = (i4(da + 8 * b)?, i4(da + 8 * b + 4)?);
                (0..n).map(|j| o + 40 * j).find(|r| i8(*r) == Some(h))
            })?;
            let mut t = vec![0u8; i4(r + 8)?];
            let mut f = fs::File::open(self.0.with_file_name(format!("{n}.bdt"))).ok()?;
            f.seek(SeekFrom::Start(i8(r + 16)?)).ok()?;
            f.read_exact(&mut t).ok()?;
            let k = i8(r + 32)? as usize;
            if k != 0 {
                for j in 0..i4(k + 16)? {
                    let (a, z) = (i8(k + 20 + 16 * j)?, i8(k + 28 + 16 * j)?);
                    if a != u64::MAX && a < z {
                        blocchi(d.get(k..k + 16)?, t.get_mut(a as usize..z as usize)?)?;
                    }
                }
            }
            Some(t)
        })
    }
}
/// AES a blocchi sciolti, sul posto.
fn blocchi(chiave: &[u8], d: &mut [u8]) -> Option<()> {
    let (mut k, mut n, c) = (BCRYPT_KEY_HANDLE::default(), 0u32, d.to_vec());
    unsafe {
        BCryptGenerateSymmetricKey(BCRYPT_AES_ECB_ALG_HANDLE, &mut k, None, chiave, 0).ok().ok()?;
        let r = BCryptDecrypt(k, Some(&c), None, None, Some(d), &mut n, BCRYPT_FLAGS(0));
        let _ = BCryptDestroyKey(k);
        r.ok().ok()
    }
}
