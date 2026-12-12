//! RFC-0050 Dilim B (K-459): `Baytlar` içinden konumlu, sınır denetimli okuma.
//!
//! Saf ve IO'suzdur. Her okuma kalan bayt sayısını okumadan ÖNCE denetler;
//! sınır dışına erişim yoktur ve dilim yalnız var olan baytlar kadar yer
//! ayırır. Hata girdiyi taşımaz.

use super::KodlamaHatasi;

fn eksik(konum: usize) -> KodlamaHatasi {
    KodlamaHatasi::yeni("eksik", Some(konum), "istenen aralık içeriğin dışında")
}

fn aralik() -> KodlamaHatasi {
    KodlamaHatasi::yeni("aralık", None, "konum ve bayt sayısı negatif olamaz")
}

/// `veri[konum .. konum + adet]`; taşma ve sınır denetimi ayırmadan öncedir.
pub fn bayt_dilimi(veri: &[u8], konum: i64, adet: i64) -> Result<&[u8], KodlamaHatasi> {
    let (Ok(konum), Ok(adet)) = (usize::try_from(konum), usize::try_from(adet)) else {
        return Err(aralik());
    };
    match konum.checked_add(adet) {
        Some(son) if son <= veri.len() => Ok(&veri[konum..son]),
        _ => Err(eksik(konum.min(veri.len()))),
    }
}

/// `boy` (1..=7) baytlık işaretsiz büyük uçlu tamsayı; her zaman `i64`e sığar.
pub fn buyuk_uclu_tamsayi(veri: &[u8], konum: i64, boy: usize) -> Result<i64, KodlamaHatasi> {
    debug_assert!((1..=7).contains(&boy));
    let alan = bayt_dilimi(veri, konum, boy as i64)?;
    Ok(alan
        .iter()
        .fold(0i64, |toplam, bayt| (toplam << 8) | i64::from(*bayt)))
}

/// `deger`in `boy` (1..=7) baytlık işaretsiz büyük uçlu yazımı. Değer biçimin
/// aralığında değilse kırpılmaz ya da sarmalanmaz: `aralık` hatasıdır.
pub fn buyuk_uclu_baytlar(deger: i64, boy: usize) -> Result<Vec<u8>, KodlamaHatasi> {
    debug_assert!((1..=7).contains(&boy));
    if deger < 0 || deger >> (8 * boy) != 0 {
        return Err(KodlamaHatasi::yeni(
            "aralık",
            None,
            "değer biçimin taşıyabileceği aralığın dışında",
        ));
    }
    Ok(deger.to_be_bytes()[8 - boy..].to_vec())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn alanlar_buyuk_uclu_okunur() {
        let veri = [0x01, 0x02, 0xff, 0xff, 0xff, 0xff];
        assert_eq!(buyuk_uclu_tamsayi(&veri, 0, 1), Ok(1));
        assert_eq!(buyuk_uclu_tamsayi(&veri, 0, 2), Ok(0x0102));
        assert_eq!(buyuk_uclu_tamsayi(&veri, 2, 4), Ok(4_294_967_295));
        assert_eq!(bayt_dilimi(&veri, 1, 2), Ok(&veri[1..3]));
        assert_eq!(bayt_dilimi(&veri, 6, 0), Ok(&veri[6..6]));
    }

    #[test]
    fn sinir_disi_ve_negatif_okuma_reddedilir() {
        let veri = [1u8, 2, 3];
        for (konum, adet, tur, yer) in [
            (2, 2, "eksik", Some(2)),
            (3, 1, "eksik", Some(3)),
            (9, 0, "eksik", Some(3)),
            (0, i64::MAX, "eksik", Some(0)),
            (i64::MAX, i64::MAX, "eksik", Some(3)),
            (-1, 1, "aralık", None),
            (0, -1, "aralık", None),
        ] {
            let hata = bayt_dilimi(&veri, konum, adet).unwrap_err();
            assert_eq!((hata.tur, hata.konum), (tur, yer), "{konum}/{adet}");
        }
        assert_eq!(buyuk_uclu_tamsayi(&veri, 2, 2).unwrap_err().tur, "eksik");
    }

    #[test]
    fn yazim_okumanin_tersidir_ve_aralik_denetler() {
        for boy in [1usize, 2, 4] {
            let tavan = 1i64 << (8 * boy);
            for deger in [0, 1, 255, 256, tavan - 1] {
                if deger >= tavan {
                    continue;
                }
                let baytlar = buyuk_uclu_baytlar(deger, boy).unwrap();
                assert_eq!(baytlar.len(), boy);
                assert_eq!(buyuk_uclu_tamsayi(&baytlar, 0, boy), Ok(deger));
            }
            for deger in [tavan, tavan + 1, -1, i64::MIN, i64::MAX] {
                let hata = buyuk_uclu_baytlar(deger, boy).unwrap_err();
                assert_eq!((hata.tur, hata.konum), ("aralık", None), "{deger}/{boy}");
            }
        }
        assert_eq!(buyuk_uclu_baytlar(0x0102, 2).unwrap(), [1, 2]);
        assert_eq!(buyuk_uclu_baytlar(0x01020304, 4).unwrap(), [1, 2, 3, 4]);
    }

    /// Kâhin: her (konum, adet) için sonuç ya güvenli dilimle aynıdır ya da hata.
    #[test]
    fn her_aralik_guvenli_dilimle_ayni() {
        let veri: Vec<u8> = (0..9).collect();
        for konum in -2..12i64 {
            for adet in -2..12i64 {
                let beklenen = usize::try_from(konum)
                    .ok()
                    .zip(usize::try_from(adet).ok())
                    .and_then(|(k, a)| veri.get(k..k.checked_add(a)?));
                assert_eq!(bayt_dilimi(&veri, konum, adet).ok(), beklenen);
            }
        }
    }
}
