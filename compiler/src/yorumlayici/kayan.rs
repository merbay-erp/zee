//! K-588 (RFC-0055 Dilim A, spec/32): Kayan değerlerin yürütülmesi.

use super::*;
use crate::kayan::{Genislik, Kayan, KayanYazimi};
use std::cmp::Ordering;

/// Kip iş parçacığı başınadır; her program ve test koşusu başında sorulur.
pub(super) fn kipi_denetle() -> Result<(), Tani> {
    kip_sonucu(crate::kayan::subnormal_kipi_uygun())
}

/// Karar, ölçümden ayrıdır: işlemci kipi değiştirilmeden sınanabilir.
fn kip_sonucu(uygun: bool) -> Result<(), Tani> {
    if uygun {
        return Ok(());
    }
    Err(Tani::yeni(
        "C038",
        "Bu süreçte subnormal sayıları sıfırlayan işlemci kipi açık; Zee bu kipte çalışmaz. \
         Program yürütülmedi."
            .into(),
        1,
        1,
        1,
    )
    .onerili(
        "Zee'yi başlatan programda \"flush to zero\" ve \"denormals are zero\" kiplerini kapat."
            .into(),
    ))
}

pub(super) fn sabit(yazim: &KayanYazimi, genislik: Genislik) -> Option<Kayan> {
    match yazim {
        KayanYazimi::Onluk(metin) => Kayan::onluktan(metin, genislik),
        KayanYazimi::Sonsuz { eksi } => Some(Kayan::sonsuz(genislik, *eksi)),
        KayanYazimi::SayiDegil => Some(Kayan::sayi_degil(genislik)),
    }
}

/// Yeni yapı örneğinde Kayan alanın başlangıç değeri.
pub(super) fn sifir(tur: &str) -> Deger {
    let genislik = if tur == "Kayan32" {
        Genislik::Iki32
    } else {
        Genislik::Iki64
    };
    Deger::Kayan(Kayan::tam_sayidan(0, genislik))
}

pub(super) fn islem(islec: &AritmetikIslec, a: Kayan, b: Kayan) -> Option<Deger> {
    match islec {
        AritmetikIslec::Topla => a.topla(b),
        AritmetikIslec::Cikar => a.cikar(b),
        AritmetikIslec::Carp => a.carp(b),
        AritmetikIslec::Bol => a.bol(b),
        AritmetikIslec::Kucugu => a.kucugu(b),
        AritmetikIslec::Buyugu => a.buyugu(b),
        AritmetikIslec::Kalan => None,
    }
    .map(Deger::Kayan)
}

/// `sayı değil` sırasızdır: bütün karşılaştırmalar yanlıştır.
pub(super) fn karsilastir(islec: &Islec, a: &Kayan, b: &Kayan) -> bool {
    let sira = a.partial_cmp(b);
    match islec {
        Islec::Esit => sira == Some(Ordering::Equal),
        Islec::Buyuk => sira == Some(Ordering::Greater),
        Islec::Kucuk => sira == Some(Ordering::Less),
        Islec::BuyukEsit => matches!(sira, Some(Ordering::Greater | Ordering::Equal)),
        Islec::KucukEsit => matches!(sira, Some(Ordering::Less | Ordering::Equal)),
    }
}

const SONLU_DEGIL: &str = "Kayan değer sonlu değil";

pub(super) fn json_metni(deger: Kayan, satir: usize) -> Result<String, Tani> {
    deger.json_metni().ok_or_else(|| {
        sonlu_degil_tanisi(deger, satir)
            .onerili("JSON'a yazmadan önce `değer sonluysa` ile sına.".into())
    })
}

fn sonlu_degil_tanisi(deger: Kayan, satir: usize) -> Tani {
    Tani::yeni(
        "C037",
        format!("{SONLU_DEGIL}: {}.", deger.metne()),
        satir,
        1,
        1,
    )
}

fn sonlu_degil_sonucu(deger: Kayan) -> Deger {
    Deger::hatali_sonuc(
        "C037",
        format!("{SONLU_DEGIL}: {}.", deger.metne()),
        Vec::new(),
    )
}

fn basarili(icerik: Deger) -> Deger {
    Deger::Sonuc {
        basarili: true,
        icerik: Box::new(icerik),
    }
}

pub(super) fn ondaligi_dene(deger: Kayan) -> Deger {
    match deger.ondaliga() {
        Some(ondalik) => basarili(ondalik_degeri(ondalik)),
        None => sonlu_degil_sonucu(deger),
    }
}

pub(super) fn kapsar(ozellik: &Ozellik) -> bool {
    matches!(
        ozellik,
        Ozellik::KayanEksilisi
            | Ozellik::KayanMutlak
            | Ozellik::KayanYaklasigi(_)
            | Ozellik::KayanGenisletilmisi
            | Ozellik::KayanKisaOndaligi
            | Ozellik::KayanTamKismiDene
            | Ozellik::KayanSayiDegilMi
            | Ozellik::KayanSonluMu
            | Ozellik::KayanIsaretiEksiMi
    )
}

pub(super) fn ozellik(ozellik: &Ozellik, deger: &Deger, satir: usize) -> Result<Deger, Tani> {
    if let Ozellik::KayanYaklasigi(genislik) = ozellik {
        let sonuc = match deger {
            Deger::TamSayi(sayi) => Some(Kayan::tam_sayidan(*sayi, *genislik)),
            Deger::Ondalik(ondalik) => {
                metin_sinirini_denetle(ondalik.metin_bayti_ust_siniri(), satir)?;
                Kayan::onluktan(&ondalik.metne(), *genislik)
            }
            Deger::Kayan(kayan) if *genislik == Genislik::Iki32 => kayan.daraltilmisi(),
            _ => None,
        };
        return sonuc.map(Deger::Kayan).ok_or_else(|| ic_hata(satir));
    }
    let Deger::Kayan(kayan) = *deger else {
        return Err(ic_hata(satir));
    };
    Ok(match ozellik {
        Ozellik::KayanEksilisi => Deger::Kayan(kayan.eksilisi()),
        Ozellik::KayanMutlak => Deger::Kayan(kayan.mutlak()),
        Ozellik::KayanGenisletilmisi => {
            Deger::Kayan(kayan.genisletilmisi().ok_or_else(|| ic_hata(satir))?)
        }
        Ozellik::KayanKisaOndaligi => ondalik_degeri(kayan.kisa_ondaligi().ok_or_else(|| {
            sonlu_degil_tanisi(kayan, satir)
                .onerili("Önce `değer sonluysa` ile sına ya da ondalığını almayı dene.".into())
        })?),
        Ozellik::KayanTamKismiDene if !kayan.sonlu_mu() => sonlu_degil_sonucu(kayan),
        Ozellik::KayanTamKismiDene => match kayan.tam_kismi() {
            Some(sayi) => basarili(Deger::TamSayi(sayi)),
            None => Deger::hatali_sonuc("C002", "İşlem sonucu sayı sınırını aştı.", Vec::new()),
        },
        Ozellik::KayanSayiDegilMi => Deger::Mantiksal(kayan.sayi_degil_mi()),
        Ozellik::KayanSonluMu => Deger::Mantiksal(kayan.sonlu_mu()),
        Ozellik::KayanIsaretiEksiMi => Deger::Mantiksal(kayan.isareti_eksi_mi()),
        _ => return Err(ic_hata(satir)),
    })
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn uygun_olmayan_kip_nedeni_ve_cozumu_soyler() {
        assert!(kip_sonucu(true).is_ok());
        let tani = kip_sonucu(false).unwrap_err();
        assert_eq!(tani.kod, "C038");
        assert!(tani.mesaj.contains("subnormal"));
        assert!(tani.oneri.unwrap().contains("flush to zero"));
    }
}
