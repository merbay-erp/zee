//! K-460 (RFC-0051 Dilim B): anahtar anlaşması, türetme ve sır dilimi kalıpları.
use super::*;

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

    Ok(None)
}
