//! RFC-0043 bellekteki metin ↔ bayt kalıpları (saf `Ozellik`; yetkinlik ve
//! IO izi yok). K-389 Dilim 1 `sha256 özeti`; K-402 Dilim 2 UTF-8 bayt
//! sayısı, base64 ve kod noktası. K-432 (RFC-0048) MIME gövdesi çözümü
//! (`mime base64`/`quoted_printable`, isteğe bağlı karakter kümesi) ve QP
//! kodlama. K-448 (RFC-0049) JSON okuma ve URL bileşeni.

use super::super::*;
use crate::agac::{JsonOkuma, KarakterKumesi};

pub(super) fn kalip(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let kelimeler: Vec<Option<&str>> = tokenlar
        .iter()
        .skip(1)
        .map(|t| match &t.tur {
            TokenTur::Kelime(k) => Some(k.as_str()),
            _ => None,
        })
        .collect();
    // K-432: küme yerine metin/sayı yazılmışsa genel S015 yerine önerili ret.
    for (onek, bas) in [
        (&["mime", "base64", "çözümünü"][..], 4),
        (&["quoted_printable", "çözümünü"][..], 3),
    ] {
        let eslesir = kelimeler.len() >= onek.len()
            && onek.iter().zip(&kelimeler).all(|(k, b)| Some(*k) == *b);
        if eslesir && kelimeler.iter().any(Option::is_none) {
            return Err(kalip_hatasi(
                tokenlar,
                bas,
                "küme adı tırnaksız bir kelimedir",
            ));
        }
    }
    let kuyruk: Option<Vec<&str>> = kelimeler.into_iter().collect();
    let ozellik = match kuyruk.as_deref() {
        Some(["sha256", "özeti"]) => Ozellik::Sha256Ozeti,
        Some(["utf8", "bayt", "sayısı"]) => Ozellik::Utf8BaytSayisi,
        Some(["base64", "karşılığı"]) => Ozellik::Base64Karsiligi,
        Some(["base64", "çözümünü", "almayı", "dene"]) => Ozellik::Base64Cozumu,
        Some(["kod", "noktası"]) => Ozellik::KodNoktasi,
        Some(["kod", "noktası", "harfini", "almayı", "dene"]) => Ozellik::KodNoktasiHarfi,
        Some(["url", "karşılığı"]) => Ozellik::UrlKarsiligi,
        Some(["json", istenen @ .., "almayı", "dene"]) => Ozellik::JsonOku(match istenen {
            ["türünü"] => JsonOkuma::Tur,
            ["alanlarını"] => JsonOkuma::Alanlar,
            ["öğelerini"] => JsonOkuma::Ogeler,
            ["metnini"] => JsonOkuma::Metin,
            ["tam", "sayısını"] => JsonOkuma::TamSayi,
            ["ondalığını"] => JsonOkuma::Ondalik,
            _ => return Err(json_hatasi(tokenlar)),
        }),
        Some(["quoted_printable", "karşılığı"]) => Ozellik::QpKarsiligi,
        Some(["mime", "base64", "çözümünü", kalan @ ..]) => {
            Ozellik::MimeBase64Cozumu(govde_kumesi(kalan, tokenlar, 4)?)
        }
        Some(["quoted_printable", "çözümünü", kalan @ ..]) => {
            Ozellik::QpCozumu(govde_kumesi(kalan, tokenlar, 3)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(Ifade::Ozellik {
        nesne: Box::new(tekil_ifade(tokenlar[0].clone())?),
        ozellik,
    }))
}

/// K-432: `almayı dene` (UTF-8) ya da `<küme> olarak almayı dene`; kapalı
/// küme dışındaki ad S015 ile önerili reddedilir (sessizce UTF-8 sayılmaz).
fn govde_kumesi(kalan: &[&str], tokenlar: &[Token], bas: usize) -> Result<KarakterKumesi, Tani> {
    let kume = match kalan {
        ["almayı", "dene"] => return Ok(KarakterKumesi::Utf8),
        [kume, "olarak", "almayı", "dene"] => *kume,
        _ => {
            return Err(kalip_hatasi(
                tokenlar,
                bas,
                "`almayı dene` ya da `<küme> olarak almayı dene`",
            ))
        }
    };
    match kume {
        "latin1" => Ok(KarakterKumesi::Latin1),
        "latin5" => Ok(KarakterKumesi::Latin5),
        "cp1254" => Ok(KarakterKumesi::Cp1254),
        _ => Err(kalip_hatasi(
            tokenlar,
            bas,
            "bilinen karakter kümesi: latin1 (ISO-8859-1), latin5 (ISO-8859-9), cp1254 (Windows-1254); UTF-8 için küme yazılmaz",
        )),
    }
}

fn kalip_hatasi(tokenlar: &[Token], bas: usize, beklenen: &str) -> Tani {
    let ilk = &tokenlar[bas.min(tokenlar.len() - 1)];
    Tani::yeni(
        "S015",
        "MIME gövde çözümünün karakter kümesi anlaşılamadı.".into(),
        ilk.satir,
        ilk.sutun,
        ilk.uzunluk,
    )
    .onerili(format!(
        "Örnek: `düz gövdenin quoted_printable çözümünü latin5 olarak almayı dene olsun` — {beklenen}."
    ))
}

fn json_hatasi(tokenlar: &[Token]) -> Tani {
    let ilk = &tokenlar[2.min(tokenlar.len() - 1)];
    Tani::yeni(
        "S015",
        "JSON belgesinden ne okunacağı anlaşılamadı.".into(),
        ilk.satir,
        ilk.sutun,
        ilk.uzunluk,
    )
    .onerili(
        "Örnek: `alanlar belgenin json alanlarını almayı dene olsun` — seçenekler: türünü, alanlarını, öğelerini, metnini, tam sayısını, ondalığını.".into(),
    )
}
