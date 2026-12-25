//! Katmanlardan bağımsız Gregoryen takvim dönüşümleri.

/// 1970-01-01'den itibaren gün sayısını UTC Gregoryen tarihe çevirir.
pub fn gunlerden_tarih_utc(gunler: i64) -> (i64, u32, u32) {
    gunlerden_tarih(gunler)
}

/// Gün sayısı ile Hinnant döneminin başlangıcı (0000-03-01) arasındaki kayma.
const DONEM_KAYMASI: i64 = 719_468;

/// Gregoryen tarih ↔ gün sayısı (Howard Hinnant'ın algoritmaları; 1970-01-01 = 0).
pub(crate) fn gunlerden_tarih(z: i64) -> (i64, u32, u32) {
    let z = z + DONEM_KAYMASI;
    let devir = if z >= 0 { z } else { z - 146096 } / 146097;
    let devir_gunu = (z - devir * 146097) as u64;
    let yil_gunu =
        (devir_gunu - devir_gunu / 1460 + devir_gunu / 36524 - devir_gunu / 146096) / 365;
    let yil = yil_gunu as i64 + devir * 400;
    let yilin_gunu = devir_gunu - (365 * yil_gunu + yil_gunu / 4 - yil_gunu / 100);
    let ay_kaba = (5 * yilin_gunu + 2) / 153;
    let gun = (yilin_gunu - (153 * ay_kaba + 2) / 5 + 1) as u32;
    let ay = if ay_kaba < 10 {
        ay_kaba + 3
    } else {
        ay_kaba - 9
    } as u32;
    (if ay <= 2 { yil + 1 } else { yil }, ay, gun)
}

pub(crate) fn tarihten_gunler(yil: i64, ay: u32, gun: u32) -> i64 {
    let yil = if ay <= 2 { yil - 1 } else { yil };
    let devir = if yil >= 0 { yil } else { yil - 399 } / 400;
    let devir_yili = (yil - devir * 400) as u64;
    let yilin_gunu = (153 * (if ay > 2 { ay - 3 } else { ay + 9 }) as u64 + 2) / 5 + gun as u64 - 1;
    let devir_gunu = devir_yili * 365 + devir_yili / 4 - devir_yili / 100 + yilin_gunu;
    devir * 146097 + devir_gunu as i64 - DONEM_KAYMASI
}

/// Tarihe gün ekler; toplam ya da dönem kayması `i64`e sığmazsa `None` (K-572).
pub(crate) fn gun_ekle((yil, ay, gun): (i64, u32, u32), miktar: i64) -> Option<(i64, u32, u32)> {
    let gunler = tarihten_gunler(yil, ay, gun).checked_add(miktar)?;
    gunler.checked_add(DONEM_KAYMASI)?;
    Some(gunlerden_tarih(gunler))
}

/// İki tarih arasındaki işaretli gün farkı; `i64`e sığmıyorsa `None` (K-572).
pub(crate) fn gun_farki(once: (i64, u32, u32), sonra: (i64, u32, u32)) -> Option<i64> {
    tarihten_gunler(sonra.0, sonra.1, sonra.2).checked_sub(tarihten_gunler(once.0, once.1, once.2))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn epoch_ve_artık_gun_cift_yonlu_aynidir() {
        for (gunler, tarih) in [
            (0, (1970, 1, 1)),
            (-1, (1969, 12, 31)),
            (19_782, (2024, 2, 29)),
        ] {
            assert_eq!(gunlerden_tarih_utc(gunler), tarih);
            assert_eq!(tarihten_gunler(tarih.0, tarih.1, tarih.2), gunler);
        }
    }

    #[test]
    fn gun_hesabi_sinirda_dogru_disinda_yoktur() {
        let epoch = (1970, 1, 1);
        let son = i64::MAX - DONEM_KAYMASI;
        for miktar in [0, 1, -1, son, i64::MIN] {
            let tarih = gun_ekle(epoch, miktar).expect("aralık içi");
            assert_eq!(gun_farki(epoch, tarih), Some(miktar));
        }
        assert_eq!(gun_ekle(epoch, son + 1), None);
        assert_eq!(gun_ekle((1970, 1, 2), i64::MAX), None);
        let uc = gun_ekle(epoch, i64::MIN).expect("aralık içi");
        assert_eq!(gun_farki(uc, epoch), None);
    }
}
