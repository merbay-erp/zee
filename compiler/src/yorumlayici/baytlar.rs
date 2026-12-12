//! RFC-0050 Dilim A (K-459): `Baytlar` değerinin saf dönüşümleri.
//!
//! Yetkinlik istemez, IO izine olay yazmaz. Tek değer spec/24 metin tavanıyla
//! (16 MiB) sınırlıdır ve çıktı boyu ayırmadan ÖNCE denetlenir (aşım C024).
//! Çözme yakalanabilir C032 `Sonuç`tur; hata girdiyi ya da çözülen içeriği
//! taşımaz (anahtar, belirteç olabilir).

use super::kodlanmis_dosya::kodlama_hatasi;
use super::*;
use crate::kodlama::{self, KodlamaHatasi};

/// Bu modülün değerlendirdiği (özellik, değer) çiftleri.
pub(super) fn kapsar(ozellik: &Ozellik, deger: &Deger) -> bool {
    matches!(
        (ozellik, deger),
        (
            Ozellik::OnaltilikSabiti
                | Ozellik::Utf8Baytlari
                | Ozellik::OnaltilikBaytlari
                | Ozellik::Base64Baytlari,
            Deger::Metin(_)
        ) | (
            Ozellik::BaytSayisi
                | Ozellik::OnaltilikKarsiligi
                | Ozellik::Utf8Metni
                | Ozellik::Base64Karsiligi,
            Deger::Baytlar(_)
        )
    )
}

fn azami() -> usize {
    crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.metin_bayti()
}

fn basarili(deger: Deger) -> Deger {
    Deger::Sonuc {
        basarili: true,
        icerik: Box::new(deger),
    }
}

fn cozum(sonuc: Result<Vec<u8>, KodlamaHatasi>) -> Deger {
    match sonuc {
        Ok(baytlar) => basarili(Deger::Baytlar(baytlar)),
        Err(hata) => kodlama_hatasi(hata),
    }
}

pub(super) fn ozellik(ozellik: Ozellik, deger: Deger, satir: usize) -> Result<Deger, Tani> {
    match (ozellik, deger) {
        // Biçim ayrıştırıcıda denetlendi; buraya bozuk değişmez ulaşamaz.
        (Ozellik::OnaltilikSabiti, Deger::Metin(m)) => {
            metin_sinirini_denetle(m.len() / 3, satir)?;
            let baytlar = kodlama::onaltilik_coz(&m, usize::MAX).map_err(|_| ic_hata(satir))?;
            metin_sinirini_denetle(baytlar.len(), satir)?;
            Ok(Deger::Baytlar(baytlar))
        }
        // Metin zaten 16 MiB ile sınırlıdır; baytları aynı boydadır.
        (Ozellik::Utf8Baytlari, Deger::Metin(m)) => Ok(Deger::Baytlar(m.into_bytes())),
        (Ozellik::BaytSayisi, Deger::Baytlar(b)) => Ok(Deger::TamSayi(b.len() as i64)),
        (Ozellik::OnaltilikKarsiligi, Deger::Baytlar(b)) => {
            metin_sinirini_denetle(kodlama::onaltilik_boyu(b.len()), satir)?;
            Ok(Deger::Metin(kodlama::onaltilik_kodla(&b)))
        }
        (Ozellik::Base64Karsiligi, Deger::Baytlar(b)) => {
            metin_sinirini_denetle(kodlama::base64_boyu(b.len()), satir)?;
            Ok(Deger::Metin(kodlama::base64_kodla(&b)))
        }
        (Ozellik::Utf8Metni, Deger::Baytlar(b)) => Ok(match kodlama::utf8_coz(b, 0) {
            Ok(metin) => basarili(Deger::Metin(metin)),
            Err(hata) => kodlama_hatasi(KodlamaHatasi {
                mesaj: "baytlar geçerli UTF-8 metin değil".into(),
                ..hata
            }),
        }),
        (Ozellik::OnaltilikBaytlari, Deger::Metin(m)) => {
            Ok(cozum(kodlama::onaltilik_coz(&m, azami())))
        }
        (Ozellik::Base64Baytlari, Deger::Metin(m)) => Ok(cozum(kodlama::base64_coz(&m, azami()))),
        _ => Err(ic_hata(satir)),
    }
}

/// `a ile b` zincirinin bütün parçaları `Baytlar` ise sonuç `Baytlar`dır;
/// toplam boy ayırmadan önce denetlenir. Karışık zincir çağıranda metne
/// birleşir (değer metni `<N bayt>`).
pub(super) fn birlestir(parcalar: Vec<Deger>, satir: usize) -> Result<Deger, Tani> {
    let mut toplam = 0usize;
    for parca in &parcalar {
        let Deger::Baytlar(b) = parca else {
            return Err(ic_hata(satir));
        };
        toplam = toplam.checked_add(b.len()).ok_or_else(|| ic_hata(satir))?;
        metin_sinirini_denetle(toplam, satir)?;
    }
    let mut cikti = Vec::with_capacity(toplam);
    for parca in parcalar {
        if let Deger::Baytlar(b) = parca {
            cikti.extend_from_slice(&b);
        }
    }
    Ok(Deger::Baytlar(cikti))
}

/// Dilim B: konumlu okuma. `bicim` varsa `Sonuç<TamSayı>`, yoksa kaynağın
/// içinde kalan (boyu kaynağı, yani 16 MiB'ı aşamayan) dilimin kopyası.
pub(super) fn konumlu_oku(
    bicim: Option<crate::agac::BaytBicimi>,
    degerler: &[Deger],
    satir: usize,
) -> Result<Deger, Tani> {
    Ok(match (bicim, degerler) {
        (Some(bicim), [Deger::Baytlar(veri), Deger::TamSayi(konum)]) => {
            match kodlama::buyuk_uclu_tamsayi(veri, *konum, bicim.boy()) {
                Ok(sayi) => basarili(Deger::TamSayi(sayi)),
                Err(hata) => kodlama_hatasi(hata),
            }
        }
        (None, [Deger::Baytlar(veri), Deger::TamSayi(konum), Deger::TamSayi(adet)]) => {
            cozum(kodlama::bayt_dilimi(veri, *konum, *adet).map(<[u8]>::to_vec))
        }
        _ => return Err(ic_hata(satir)),
    })
}
