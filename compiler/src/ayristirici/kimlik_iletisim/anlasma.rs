//! K-460 (RFC-0051 Dilim B–C): anahtar anlaşması, türetme, sır dilimi ve
//! kimlik doğrulamalı şifreleme kalıpları.
use super::*;
use crate::intrinsic::{
    CHACHA20_AC, CHACHA20_MUHURLE, HKDF_SIR, SIR_DILIMI, X25519_ACIK_ANAHTAR, X25519_ORTAK_SIR,
};

pub(super) fn kalip(tokenlar: &[Token], son: &str) -> Result<Option<Ifade>, Tani> {
    let n = tokenlar.len();
    let k = |i: usize| kelime(tokenlar, i);
    let arguman = |sira: &[usize]| -> Result<Vec<Ifade>, Tani> {
        sira.iter()
            .map(|i| tekil_ifade(tokenlar[*i].clone()))
            .collect()
    };

    // <özel>in x25519 açık anahtarı → Baytlar (32).
    if n == 4 && k(1) == Some("x25519") && k(2) == Some("açık") && son == "anahtarı" {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: X25519_ACIK_ANAHTAR.into(),
            argumanlar: arguman(&[0])?,
        }));
    }

    // <özel> <karşı açık> ile x25519 ortak sırrını almayı dene → Sır Sonucu.
    if n == 8
        && k(2) == Some("ile")
        && k(3) == Some("x25519")
        && k(4) == Some("ortak")
        && k(5) == Some("sırrını")
        && k(6) == Some("almayı")
        && son == "dene"
    {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: X25519_ORTAK_SIR.into(),
            argumanlar: arguman(&[0, 1])?,
        }));
    }

    // <girdi> <tuz> <bilgi> ile <n> baytlık hkdf sırrını almayı dene → Sır Sonucu.
    if n == 10
        && k(3) == Some("ile")
        && k(5) == Some("baytlık")
        && k(6) == Some("hkdf")
        && k(7) == Some("sırrını")
        && k(8) == Some("almayı")
        && son == "dene"
    {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: HKDF_SIR.into(),
            argumanlar: arguman(&[0, 1, 2, 4])?,
        }));
    }

    // <sır>ın <k> baytından <n> baytlık sırrı → Sır.
    if n == 6 && k(2) == Some("baytından") && k(4) == Some("baytlık") && son == "sırrı" {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: SIR_DILIMI.into(),
            argumanlar: arguman(&[0, 1, 3])?,
        }));
    }

    // <anahtar> <nonce> <ek> <açık> ile chacha20 mühürlemeyi dene → Baytlar Sonucu.
    // <anahtar> <nonce> <ek> <mühür> ile chacha20 açmayı dene → Baytlar Sonucu.
    if n == 8 && k(4) == Some("ile") && k(5) == Some("chacha20") && son == "dene" {
        let kimlik = match k(6) {
            Some("mühürlemeyi") => Some(CHACHA20_MUHURLE),
            Some("açmayı") => Some(CHACHA20_AC),
            _ => None,
        };
        if let Some(kimlik) = kimlik {
            return Ok(Some(Ifade::Intrinsic {
                kimlik: kimlik.into(),
                argumanlar: arguman(&[0, 1, 2, 3])?,
            }));
        }
    }

    Ok(None)
}
