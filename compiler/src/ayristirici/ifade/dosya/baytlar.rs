//! RFC-0050 Dilim A (K-459): `Baytlar` değerinin saf kalıpları. Hepsi
//! `Ozellik`tir; yetkinlik istemez ve IO izine olay yazmaz.
//!
//! - `boş baytlar`, `"0a ff" onaltılık baytları` (derleme anında denetlenen değişmez)
//! - `metnin utf8 baytları`, `paketin bayt sayısı`, `paketin onaltılık karşılığı`
//! - `paketin utf8 metnini almayı dene`
//! - `kodun onaltılık baytlarını almayı dene`, `kodun base64 baytlarını almayı dene`

use super::super::*;

pub(super) fn kalip(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let kuyruk: Option<Vec<&str>> = tokenlar
        .iter()
        .skip(1)
        .map(|t| match &t.tur {
            TokenTur::Kelime(k) => Some(k.as_str()),
            _ => None,
        })
        .collect();
    let ozellik = match kuyruk.as_deref() {
        Some(["baytlar"]) if matches!(&tokenlar[0].tur, TokenTur::Kelime(k) if k == "boş") => {
            return Ok(Some(Ifade::Ozellik {
                nesne: Box::new(konumlu_ifade(
                    Ifade::MetinSabiti(String::new()),
                    std::slice::from_ref(&tokenlar[0]),
                )?),
                ozellik: Ozellik::OnaltilikSabiti,
            }));
        }
        Some(["onaltılık", "baytları"]) => return sabit(tokenlar).map(Some),
        Some(["utf8", "baytları"]) => Ozellik::Utf8Baytlari,
        Some(["bayt", "sayısı"]) => Ozellik::BaytSayisi,
        Some(["onaltılık", "karşılığı"]) => Ozellik::OnaltilikKarsiligi,
        Some(["utf8", "metnini", "almayı", "dene"]) => Ozellik::Utf8Metni,
        Some(["onaltılık", "baytlarını", "almayı", "dene"]) => Ozellik::OnaltilikBaytlari,
        Some(["base64", "baytlarını", "almayı", "dene"]) => Ozellik::Base64Baytlari,
        _ => return Ok(None),
    };
    Ok(Some(Ifade::Ozellik {
        nesne: Box::new(tekil_ifade(tokenlar[0].clone())?),
        ozellik,
    }))
}

/// `"0a ff 00" onaltılık baytları`: yalnız metin değişmezi alır ve biçimi
/// derleme anında denetler; çalışma anı girdisi `… baytlarını almayı dene` ister.
fn sabit(tokenlar: &[Token]) -> Result<Ifade, Tani> {
    let ilk = &tokenlar[0];
    let TokenTur::Metin(yazim) = &ilk.tur else {
        return Err(Tani::yeni(
            "S015",
            "`onaltılık baytları` yalnız tırnaklı bir değişmezden kurulur.".into(),
            ilk.satir,
            ilk.sutun,
            ilk.uzunluk,
        )
        .onerili(
            "Çalışma anında gelen metin için: `paket kodun onaltılık baytlarını almayı dene olsun`."
                .into(),
        ));
    };
    // Yalnız biçim denetlenir; boy kaynak metni sınırıyla çevrilidir ve değer
    // tavanı çalışma anında uygulanır.
    if let Err(hata) = crate::kodlama::onaltilik_coz(yazim, usize::MAX) {
        return Err(Tani::yeni(
            "S015",
            format!("Onaltılık değişmez geçersiz: {}.", hata.mesaj),
            ilk.satir,
            ilk.sutun,
            ilk.uzunluk,
        )
        .onerili(
            "Haneleri çift yaz, çiftleri en çok tek boşlukla ayır: `\"0a ff 00\" onaltılık baytları`."
                .into(),
        ));
    }
    Ok(Ifade::Ozellik {
        nesne: Box::new(tekil_ifade(ilk.clone())?),
        ozellik: Ozellik::OnaltilikSabiti,
    })
}
