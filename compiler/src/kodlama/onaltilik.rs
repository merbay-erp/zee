//! RFC-0050 (K-459): onaltılık metin ↔ bayt. Saf ve IO'suzdur.
//!
//! Çözüm katıdır: yalnız `0-9a-fA-F` çiftleri ve çiftler ARASINDA tek boşluk
//! kabul edilir. Tek sayıda hane, alfabe dışı karakter, baştaki/sondaki boşluk
//! ya da çift boşluk `biçim` hatasıdır ve ilk hatalı baytın konumunu verir.
//! Hata girdinin kendisini taşımaz (girdi anahtar olabilir).

use super::KodlamaHatasi;

const HANELER: &[u8; 16] = b"0123456789abcdef";

fn hane(bayt: u8) -> Option<u8> {
    match bayt {
        b'0'..=b'9' => Some(bayt - b'0'),
        b'a'..=b'f' => Some(bayt - b'a' + 10),
        b'A'..=b'F' => Some(bayt - b'A' + 10),
        _ => None,
    }
}

fn bicim(konum: usize, mesaj: &str) -> KodlamaHatasi {
    KodlamaHatasi::yeni("biçim", Some(konum), mesaj)
}

/// Küçük harfli, ayırıcısız onaltılık metin.
pub fn onaltilik_kodla(veri: &[u8]) -> String {
    let mut cikti = String::with_capacity(onaltilik_boyu(veri.len()));
    for bayt in veri {
        cikti.push(HANELER[usize::from(bayt >> 4)] as char);
        cikti.push(HANELER[usize::from(bayt & 15)] as char);
    }
    cikti
}

/// Kodlamanın çıktı boyu (ayırmadan önce bütçe denetimi için).
pub fn onaltilik_boyu(girdi_bayti: usize) -> usize {
    girdi_bayti.saturating_mul(2)
}

/// Katı çözüm; çıktı `azami` baytı aşarsa ayırmadan önce `boyut_aşımı`.
pub fn onaltilik_coz(girdi: &str, azami: usize) -> Result<Vec<u8>, KodlamaHatasi> {
    let girdi = girdi.as_bytes();
    // Çıktı en çok girdinin yarısıdır; ön ayırma girdi boyuyla sınırlıdır.
    if girdi.len() / 3 > azami {
        return Err(super::boyut_asimi(azami));
    }
    let mut cikti = Vec::with_capacity((girdi.len() / 2).min(azami));
    let mut konum = 0;
    while konum < girdi.len() {
        if !cikti.is_empty() && girdi[konum] == b' ' {
            konum += 1;
            if konum == girdi.len() {
                return Err(bicim(konum - 1, "onaltılık metin boşlukla bitemez"));
            }
        }
        let ust = hane(girdi[konum])
            .ok_or_else(|| bicim(konum, "onaltılık hane bekleniyor (0-9, a-f)"))?;
        let Some(alt_bayt) = girdi.get(konum + 1) else {
            return Err(bicim(konum, "onaltılık haneler çift olmalı"));
        };
        let alt = hane(*alt_bayt)
            .ok_or_else(|| bicim(konum + 1, "onaltılık hane bekleniyor (0-9, a-f)"))?;
        if cikti.len() == azami {
            return Err(super::boyut_asimi(azami));
        }
        cikti.push(ust << 4 | alt);
        konum += 2;
    }
    Ok(cikti)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gidis_donus_ve_bicim() {
        assert_eq!(onaltilik_kodla(&[0, 10, 255]), "000aff");
        assert_eq!(onaltilik_coz("000aff", 16).unwrap(), vec![0, 10, 255]);
        assert_eq!(onaltilik_coz("00 0A fF", 16).unwrap(), vec![0, 10, 255]);
        assert_eq!(onaltilik_coz("", 16).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn kati_retler_konum_verir() {
        for (girdi, konum) in [
            ("0", 0),
            ("000", 2),
            ("0g", 1),
            ("g0", 0),
            (" 00", 0),
            ("00 ", 2),
            ("00  11", 3),
            ("0 0", 1),
            ("00\n11", 2),
            ("0x00", 1),
        ] {
            let hata = onaltilik_coz(girdi, 16).unwrap_err();
            assert_eq!((hata.tur, hata.konum), ("biçim", Some(konum)), "{girdi:?}");
            assert!(!hata.mesaj.contains(girdi) || girdi.len() < 2);
        }
    }

    #[test]
    fn boyut_siniri_ayirmadan_once() {
        assert_eq!(onaltilik_coz("0011", 2).unwrap(), vec![0, 17]);
        assert_eq!(onaltilik_coz("001122", 2).unwrap_err().tur, "boyut_aşımı");
        assert_eq!(
            onaltilik_coz(&"00 ".repeat(9), 2).unwrap_err().tur,
            "boyut_aşımı"
        );
    }
}
