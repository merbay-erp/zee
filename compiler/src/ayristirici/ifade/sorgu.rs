//! SQL sorgu kalıpları. Değerler SQL metnine eklenmez; native adaptör
//! extended-query bind'i yapar.
use super::*;

/// `<SQL> sorgusunu <parametreler> ile [json olarak] okumayı/değiştirmeyi dene`.
pub(super) fn yapili_kalip(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let kelimeler: Vec<&str> = tokenlar
        .iter()
        .map(|token| match &token.tur {
            TokenTur::Kelime(k) => k.as_str(),
            _ => "",
        })
        .collect();
    let [_, "sorgusunu", _, "ile", islem @ .., "dene"] = kelimeler.as_slice() else {
        return Ok(None);
    };
    let kimlik = match islem {
        ["okumayı"] => POSTGRESQL_OKU,
        ["değiştirmeyi"] => POSTGRESQL_DEGISTIR,
        // K-452: hücreler kanonik JSON metni olur.
        ["json", "olarak", "okumayı"] => POSTGRESQL_JSON_OKU,
        _ => return Ok(None),
    };
    Ok(Some(Ifade::Intrinsic {
        kimlik: kimlik.into(),
        argumanlar: vec![
            tekil_ifade(tokenlar[0].clone())?,
            tekil_ifade(tokenlar[2].clone())?,
        ],
    }))
}
