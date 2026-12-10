//! K-210/K-451 TOTP değer kalıpları.
use super::*;

/// TOTP anahtarı üretimi ve doğrulanan adım.
pub(super) fn kalip(tokenlar: &[Token], son: &str) -> Result<Option<Ifade>, Tani> {
    let n = tokenlar.len();
    let k = |i: usize| kelime(tokenlar, i);
    // yeni totp anahtarı — 160 bit Base32 gizli anahtar (K-210).
    if n == 3 && k(0) == Some("yeni") && k(1) == Some("totp") && son == "anahtarı" {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: TOTP_ANAHTARI.into(),
            argumanlar: Vec::new(),
        }));
    }

    // <kod> <gizli> anahtarıyla totp adımını almayı dene → TamSayı Sonucu (K-451).
    if n == 7
        && k(2) == Some("anahtarıyla")
        && k(3) == Some("totp")
        && k(4) == Some("adımını")
        && k(5) == Some("almayı")
        && son == "dene"
    {
        return Ok(Some(Ifade::Intrinsic {
            kimlik: TOTP_ADIMI.into(),
            argumanlar: vec![
                tekil_ifade(tokenlar[0].clone())?,
                tekil_ifade(tokenlar[1].clone())?,
            ],
        }));
    }

    Ok(None)
}
