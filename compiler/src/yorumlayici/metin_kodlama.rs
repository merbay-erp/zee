//! RFC-0043 bellekteki metin ↔ bayt dönüşümleri (ADR-167; K-402 Dilim 2).
//!
//! Hepsi saftır: yetkinlik istemez, IO izine olay yazmaz. Kodlama toplamdır,
//! çözme yakalanabilir C032 `Sonuç`tur; `harfin kod noktası` tek harf
//! olmayan girdide programcı hatası olarak C032 çalışma hatası verir. Hata
//! mesajı girdiyi taşımaz (AUTH PLAIN parolası olabilir).
//!
//! K-432 (RFC-0048): MIME gövdesinin (`mime base64`/`quoted_printable`)
//! karakter kümesiyle tek çağrıda çözümü; ara bayt ve sonuç metni spec/24
//! metin sınırına (16 MiB) bağlıdır, aşım C032 `boyut_aşımı` Sonucudur. QP
//! kodlama toplamdır, çıktı boyu ayırmadan önce C024 ile denetlenir.

use super::kodlanmis_dosya::{kodlama_hatasi, kodlama_hatasi_kodlu};
use super::*;
use crate::agac::JsonOkuma;
use crate::kodlama::{self, KodlamaHatasi, AZAMI_PARCA_BAYTI};

/// Bu modülün değerlendirdiği özellikler (dağıtıcının tek kolu).
pub(super) fn kapsar(ozellik: &Ozellik) -> bool {
    matches!(
        ozellik,
        Ozellik::Sha256Ozeti
            | Ozellik::Utf8BaytSayisi
            | Ozellik::Base64Karsiligi
            | Ozellik::Base64Cozumu
            | Ozellik::KodNoktasi
            | Ozellik::KodNoktasiHarfi
            | Ozellik::MimeBase64Cozumu(_)
            | Ozellik::QpCozumu(_)
            | Ozellik::QpKarsiligi
            | Ozellik::JsonOku(_)
            | Ozellik::UrlKarsiligi
    )
}

pub(super) fn ozellik(ozellik: Ozellik, deger: Deger, satir: usize) -> Result<Deger, Tani> {
    match (ozellik, deger) {
        (Ozellik::Sha256Ozeti, Deger::Metin(m)) => {
            Ok(Deger::Metin(crate::guvenlik::sha256_hex(m.as_bytes())))
        }
        (Ozellik::Utf8BaytSayisi, Deger::Metin(m)) => Ok(Deger::TamSayi(m.len() as i64)),
        (Ozellik::Base64Karsiligi, Deger::Metin(m)) => {
            metin_sinirini_denetle(kodlama::base64_boyu(m.len()), satir)?;
            Ok(Deger::Metin(kodlama::base64_kodla(m.as_bytes())))
        }
        (Ozellik::Base64Cozumu, Deger::Metin(m)) => Ok(base64_coz(&m)),
        (Ozellik::KodNoktasi, Deger::Metin(m)) => {
            let mut harfler = m.chars();
            match (harfler.next(), harfler.next()) {
                (Some(harf), None) => Ok(Deger::TamSayi(i64::from(u32::from(harf)))),
                _ => Err(Tani::yeni(
                    "C032",
                    format!(
                        "`kod noktası` tek harfli metin ister; bu metin {} harfli.",
                        m.chars().count()
                    ),
                    satir,
                    1,
                    1,
                )
                .onerili("Metni önce `harfleri` ile harflerine ayır.".into())),
            }
        }
        (Ozellik::KodNoktasiHarfi, Deger::TamSayi(sayi)) => Ok(kod_noktasi_harfi(sayi)),
        (Ozellik::MimeBase64Cozumu(kume), Deger::Metin(m)) => {
            Ok(govde_coz(&m, kodlama::AktarimKodlamasi::MimeBase64, kume))
        }
        (Ozellik::QpCozumu(kume), Deger::Metin(m)) => Ok(govde_coz(
            &m,
            kodlama::AktarimKodlamasi::QuotedPrintable,
            kume,
        )),
        (Ozellik::QpKarsiligi, Deger::Metin(m)) => {
            metin_sinirini_denetle(kodlama::qp_kodla_boyu(&m), satir)?;
            Ok(Deger::Metin(kodlama::qp_kodla(&m)))
        }
        (Ozellik::JsonOku(okuma), Deger::Metin(m)) => Ok(json_oku(okuma, &m)),
        (Ozellik::UrlKarsiligi, Deger::Metin(m)) => {
            metin_sinirini_denetle(kodlama::url_bileseni_boyu(&m), satir)?;
            Ok(Deger::Metin(kodlama::url_bileseni_kodla(&m)))
        }
        _ => Err(ic_hata(satir)),
    }
}

/// K-448: JSON okuma. Hata C016'dır ve belgeden hiçbir parça taşımaz.
fn json_oku(okuma: JsonOkuma, belge: &str) -> Deger {
    match json_degeri(okuma, belge) {
        Ok(deger) => Deger::Sonuc {
            basarili: true,
            icerik: Box::new(deger),
        },
        Err(hata) => kodlama_hatasi_kodlu("C016", hata),
    }
}

fn json_degeri(okuma: JsonOkuma, belge: &str) -> Result<Deger, KodlamaHatasi> {
    use kodlama::JsonDugumu as D;
    Ok(match (okuma, kodlama::json_coz(belge)?) {
        (JsonOkuma::Tur, dugum) => Deger::Metin(dugum.tur_adi().into()),
        (JsonOkuma::Alanlar, D::Nesne(alanlar)) => Deger::Sozluk(
            alanlar
                .into_iter()
                .map(|(ad, deger)| (ad, Deger::Metin(deger)))
                .collect(),
        ),
        (JsonOkuma::Ogeler, D::Dizi(ogeler)) => {
            Deger::Liste(ogeler.into_iter().map(Deger::Metin).collect())
        }
        (JsonOkuma::Metin, D::Metin(metin)) => Deger::Metin(metin),
        (JsonOkuma::TamSayi, D::Sayi(yazim)) => Deger::TamSayi(kodlama::json_tam_sayisi(&yazim)?),
        (JsonOkuma::Ondalik, D::Sayi(yazim)) => {
            let (govde, olcek) = kodlama::json_ondalik_parcalari(&yazim)?;
            let sayi = crate::ondalik::Ondalik::govdeden(&govde, olcek).ok_or(KodlamaHatasi {
                tur: "aralık",
                konum: None,
                mesaj: "JSON sayısı Ondalık değere çevrilemedi".into(),
            })?;
            Deger::Ondalik(Box::new(sayi))
        }
        (istenen, dugum) => {
            let istenen = match istenen {
                JsonOkuma::Alanlar => "nesne",
                JsonOkuma::Ogeler => "dizi",
                JsonOkuma::Metin => "metin",
                _ => "sayı",
            };
            return Err(KodlamaHatasi {
                tur: "tür_uyuşmazlığı",
                konum: None,
                mesaj: format!("JSON değeri {istenen} değil, {}", dugum.tur_adi()),
            });
        }
    })
}

fn basarili(metin: String) -> Deger {
    Deger::Sonuc {
        basarili: true,
        icerik: Box::new(Deger::Metin(metin)),
    }
}

fn base64_coz(kod: &str) -> Deger {
    let baytlar = match kodlama::base64_coz(kod, AZAMI_PARCA_BAYTI) {
        Ok(baytlar) => baytlar,
        Err(hata) => return kodlama_hatasi(hata),
    };
    match kodlama::utf8_coz(baytlar, 0) {
        Ok(metin) => basarili(metin),
        Err(hata) => kodlama_hatasi(KodlamaHatasi {
            mesaj: "çözülen baytlar geçerli UTF-8 metin değil".into(),
            ..hata
        }),
    }
}

fn govde_coz(
    govde: &str,
    aktarim: kodlama::AktarimKodlamasi,
    kume: crate::agac::KarakterKumesi,
) -> Deger {
    use crate::agac::KarakterKumesi as K;
    let kume = match kume {
        K::Utf8 => kodlama::KarakterKumesi::Utf8,
        K::Latin1 => kodlama::KarakterKumesi::Latin1,
        K::Latin5 => kodlama::KarakterKumesi::Latin5,
        K::Cp1254 => kodlama::KarakterKumesi::Cp1254,
    };
    let azami = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.metin_bayti();
    match kodlama::mime_govdesini_coz(govde, aktarim, kume, azami) {
        Ok(metin) => basarili(metin),
        Err(hata) => kodlama_hatasi(hata),
    }
}

fn kod_noktasi_harfi(sayi: i64) -> Deger {
    match u32::try_from(sayi).ok().and_then(char::from_u32) {
        Some(harf) => basarili(harf.to_string()),
        None => kodlama_hatasi(KodlamaHatasi {
            tur: "kod_noktası",
            konum: None,
            mesaj: "kod noktası 0..=1114111 aralığında ve vekil (55296..=57343) dışında olmalı"
                .into(),
        }),
    }
}
