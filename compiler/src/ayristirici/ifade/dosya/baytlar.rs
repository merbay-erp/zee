//! RFC-0050 Dilim A (K-459): `Baytlar` değerinin saf kalıpları. Hepsi
//! `Ozellik`tir; yetkinlik istemez ve IO izine olay yazmaz.
//!
//! - `boş baytlar`, `"0a ff" onaltılık baytları` (derleme anında denetlenen değişmez)
//! - `metnin utf8 baytları`, `paketin bayt sayısı`, `paketin onaltılık karşılığı`
//! - `paketin utf8 metnini almayı dene`
//! - `kodun onaltılık baytlarını almayı dene`, `kodun base64 baytlarını almayı dene`
//! - `boyun u32be baytlarını almayı dene` (Dilim C: tamsayı yazımı)

use super::super::*;
use crate::agac::BaytBicimi;

pub(super) fn kalip(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    if let Some(ifade) = konumlu_okuma(tokenlar)? {
        return Ok(Some(ifade));
    }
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
        Some(["sha256", "baytları"]) => Ozellik::Sha256Baytlari,
        // RFC-0051 (K-460): sır değerine giriş ve tek bilinçli çıkış.
        Some(["sırrı"]) => Ozellik::Sirri,
        Some(["ifşa", "edilmiş", "baytları"]) => Ozellik::IfsaEdilmisBaytlari,
        Some(["bayt", "sayısı"]) => Ozellik::BaytSayisi,
        Some(["onaltılık", "karşılığı"]) => Ozellik::OnaltilikKarsiligi,
        Some(["utf8", "metnini", "almayı", "dene"]) => Ozellik::Utf8Metni,
        Some(["onaltılık", "baytlarını", "almayı", "dene"]) => Ozellik::OnaltilikBaytlari,
        Some(["base64", "baytlarını", "almayı", "dene"]) => Ozellik::Base64Baytlari,
        // Dilim C: `boyun u32be baytlarını almayı dene` → `Sonuç<Baytlar>`.
        Some([bicim, "baytlarını", "almayı", "dene"]) => match BaytBicimi::addan(bicim) {
            Some(bicim) => Ozellik::TamsayiBaytlari(bicim),
            None => return Err(bilinmeyen_bicim(&tokenlar[1])),
        },
        _ => return Ok(None),
    };
    Ok(Some(Ifade::Ozellik {
        nesne: Box::new(tekil_ifade(tokenlar[0].clone())?),
        ozellik,
    }))
}

/// Dilim B: konumdan saf okuma. Konum sıfır tabanlıdır.
///
/// - `paketin K baytından u16be okumayı dene` → `Sonuç<TamSayı>`
/// - `paketin K baytından N baytını okumayı dene` → `Sonuç<Baytlar>`
fn konumlu_okuma(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let kelime = |i: usize| -> Option<&str> {
        match &tokenlar.get(i)?.tur {
            TokenTur::Kelime(k) => Some(k.as_str()),
            _ => None,
        }
    };
    let n = tokenlar.len();
    if !(n == 6 || n == 7)
        || kelime(2) != Some("baytından")
        || kelime(n - 2) != Some("okumayı")
        || kelime(n - 1) != Some("dene")
    {
        return Ok(None);
    }
    let mut argumanlar = vec![
        tekil_ifade(tokenlar[0].clone())?,
        tekil_ifade(tokenlar[1].clone())?,
    ];
    if n == 7 {
        if kelime(4) != Some("baytını") {
            return Ok(None);
        }
        argumanlar.push(tekil_ifade(tokenlar[3].clone())?);
        return Ok(Some(Ifade::BaytOkuma(None, argumanlar)));
    }
    let bicim = &tokenlar[3];
    match kelime(3).and_then(BaytBicimi::addan) {
        Some(bicim) => Ok(Some(Ifade::BaytOkuma(Some(bicim), argumanlar))),
        None => Err(bilinmeyen_bicim(bicim)),
    }
}

fn bilinmeyen_bicim(bicim: &Token) -> Tani {
    Tani::yeni(
        "S015",
        format!(
            "Bilinmeyen tamsayı biçimi; geçerli biçimler: {}.",
            BaytBicimi::ADLAR
        ),
        bicim.satir,
        bicim.sutun,
        bicim.uzunluk,
    )
    .onerili(
        "Okuma: `boy paketin 24 baytından u32be okumayı dene olsun`; yazım: `alan boyun u32be baytlarını almayı dene olsun`."
            .into(),
    )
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
