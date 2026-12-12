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
                | Ozellik::Sha256Baytlari
                | Ozellik::OnaltilikKarsiligi
                | Ozellik::Utf8Metni
                | Ozellik::Base64Karsiligi,
            Deger::Baytlar(_)
        ) | (Ozellik::TamsayiBaytlari(_), Deger::TamSayi(_))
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
        (Ozellik::Sha256Baytlari, Deger::Baytlar(b)) => {
            Ok(Deger::Baytlar(crate::guvenlik::sha256(&b).to_vec()))
        }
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
        (Ozellik::TamsayiBaytlari(bicim), Deger::TamSayi(sayi)) => {
            Ok(cozum(kodlama::buyuk_uclu_baytlar(sayi, bicim.boy())))
        }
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

/// K-460: iki `Baytlar`ın eşitliği sabit zamanlıdır. Boylar eşitse süre
/// içerikten bağımsızdır (taahhüt, etiket ve belirteç karşılaştırması ilk
/// farklı baytın yerini sızdırmaz). Farklı boy hemen `false`tur; boy gizli
/// değildir.
pub(super) fn esit(sol: &[u8], sag: &[u8]) -> bool {
    use subtle::ConstantTimeEq;
    sol.len() == sag.len() && bool::from(sol.ct_eq(sag))
}

/// Dilim C: `paket paket ile ek olsun` yerinde büyür (metindeki K-323 kuralının
/// eşi). Sağ parçalar `Birlestir` sırasıyla bir kez değerlendirilir ve hedef
/// kopyalanmadan uzar. Tür denetimi `Baytlar` değişkenine metin bağlanmasını
/// T002 ile reddettiğinden karışık zincir buraya ulaşamaz.
pub(super) async fn kendine_ekle(
    ad: &str,
    kalan: &[Ifade],
    ortam: &mut HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    cikti: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<(), Tani> {
    let mut parcalar = Vec::with_capacity(kalan.len());
    for parca in kalan {
        parcalar.push(degerlendir_async(parca, ortam, program, cikti, derinlik, satir).await?);
    }
    match ortam.get_mut(ad) {
        Some(Deger::Baytlar(hedef)) => yerinde_buyut(hedef, &parcalar, satir),
        _ => Err(ic_hata(satir)),
    }
}

/// Zarftan yalnız gerçek kapasite artışı düşülür (K-393); eski tampon yeniden
/// tahsiste bırakıldığından döngü birikimi O(n) kalır. Toplam boy ayırmadan
/// önce 16 MiB ile denetlenir. Bütçe tükenirse kapasite geri bırakılır ve
/// hedef değişmeden C024 döner.
fn yerinde_buyut(hedef: &mut Vec<u8>, parcalar: &[Deger], satir: usize) -> Result<(), Tani> {
    let mut gereken = hedef.len();
    for parca in parcalar {
        let Deger::Baytlar(ek) = parca else {
            return Err(ic_hata(satir));
        };
        gereken = gereken
            .checked_add(ek.len())
            .ok_or_else(|| ic_hata(satir))?;
        metin_sinirini_denetle(gereken, satir)?;
    }
    let eski = hedef.capacity();
    if gereken > eski {
        let yeni = eski.saturating_mul(2).min(azami()).max(gereken);
        hedef.reserve_exact(yeni - hedef.len());
        if let Err(tani) = heap_butcesini_tuket(hedef.capacity() - eski, satir) {
            hedef.shrink_to(eski);
            return Err(tani);
        }
    }
    for parca in parcalar {
        if let Deger::Baytlar(ek) = parca {
            hedef.extend_from_slice(ek);
        }
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::esit;

    #[test]
    fn esitlik_subtle_ile_ve_boyla_karar_verir() {
        let taban = [0x5au8; 64];
        assert!(esit(&taban, &taban.clone()));
        assert!(esit(&[], &[]));
        // Tek bit farkı her konumda yakalanır; erken çıkış yoktur ama sonuç aynıdır.
        for konum in 0..taban.len() {
            let mut baska = taban;
            baska[konum] ^= 1;
            assert!(!esit(&taban, &baska), "konum {konum}");
        }
        assert!(!esit(&taban, &taban[..63]));
        assert!(!esit(&[], &[0]));
    }
}
