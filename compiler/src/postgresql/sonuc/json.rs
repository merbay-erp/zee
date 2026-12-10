//! K-452 (RFC-0049 G): hücrenin kanonik JSON metni. Kapalı tür kümesi;
//! kayıplı ya da yerel ayara bağlı tür sorguda açıkça `::text` yapılır.
use super::{surucu_hatasi, sutun_hatasi};
use crate::kodlama::{json_yaz, JsonDugumu};
use crate::veritabani_modeli::VeritabaniHatasi;
use postgres::{
    types::{FromSql, Type},
    Row,
};

/// Sürücünün kendi dönüşümü olmayan türün ikili tel baytları.
struct Ham<'a>(&'a [u8]);

impl<'a> FromSql<'a> for Ham<'a> {
    fn from_sql(_: &Type, ham: &'a [u8]) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        Ok(Self(ham))
    }
    fn accepts(tur: &Type) -> bool {
        matches!(*tur, Type::NUMERIC | Type::UUID)
    }
}

pub(super) fn hucre(satir: &Row, sira: usize) -> Result<String, VeritabaniHatasi> {
    let sutun = &satir.columns()[sira];
    fn oku<'a, T: FromSql<'a>>(satir: &'a Row, sira: usize) -> Result<Option<T>, VeritabaniHatasi> {
        satir.try_get(sira).map_err(surucu_hatasi)
    }
    let sayi = |deger: Option<i64>| deger.map(|s| JsonDugumu::Sayi(s.to_string()));
    let dugum = match *sutun.type_() {
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME => {
            oku::<String>(satir, sira)?.map(JsonDugumu::Metin)
        }
        Type::BOOL => oku::<bool>(satir, sira)?.map(JsonDugumu::Mantiksal),
        Type::INT2 => sayi(oku::<i16>(satir, sira)?.map(i64::from)),
        Type::INT4 => sayi(oku::<i32>(satir, sira)?.map(i64::from)),
        Type::INT8 => sayi(oku::<i64>(satir, sira)?),
        Type::UUID => match oku::<Ham>(satir, sira)? {
            Some(ham) => Some(JsonDugumu::Metin(uuid(ham.0).ok_or_else(|| {
                sutun_hatasi(sutun.name(), "geçerli bir uuid değeri değil")
            })?)),
            None => None,
        },
        Type::NUMERIC => match oku::<Ham>(satir, sira)? {
            Some(ham) => Some(JsonDugumu::Sayi(ondalik(ham.0).ok_or_else(|| {
                sutun_hatasi(sutun.name(), "sonlu bir sayı değil; NaN ve sonsuz okunmaz")
            })?)),
            None => None,
        },
        _ => {
            return Err(sutun_hatasi(
                sutun.name(),
                "JSON okumasında desteklenmeyen türde; sorguda açık ::text dönüşümü kullan",
            ))
        }
    };
    Ok(json_yaz(&dugum.unwrap_or(JsonDugumu::Bos)))
}

fn uuid(ham: &[u8]) -> Option<String> {
    let ham: &[u8; 16] = ham.try_into().ok()?;
    let mut yazim = String::with_capacity(36);
    for (sira, bayt) in ham.iter().enumerate() {
        if matches!(sira, 4 | 6 | 8 | 10) {
            yazim.push('-');
        }
        yazim.push_str(&format!("{bayt:02x}"));
    }
    Some(yazim)
}

/// `numeric` ikili biçimi: basamak sayısı, ağırlık, işaret, ölçek ve 10000
/// tabanında basamaklar. Yazım PostgreSQL'in `::text` çıktısıyla aynıdır.
fn ondalik(ham: &[u8]) -> Option<String> {
    let alan = |sira: usize| {
        let parca = ham.get(sira * 2..sira * 2 + 2)?;
        Some(u16::from_be_bytes([parca[0], parca[1]]))
    };
    let adet = usize::from(alan(0)?);
    let agirlik = i32::from(alan(1)? as i16);
    let isaret = alan(2)?;
    let olcek = usize::from(alan(3)?);
    if ham.len() != 8 + adet * 2 || !matches!(isaret, 0x0000 | 0x4000) || olcek > 0x3fff {
        return None;
    }
    let basamak = |kuvvet: i32| -> Option<u16> {
        match usize::try_from(agirlik - kuvvet) {
            Ok(sira) if sira < adet => alan(4 + sira).filter(|b| *b < 10_000),
            _ => Some(0),
        }
    };
    let mut yazim = String::new();
    if isaret == 0x4000 {
        yazim.push('-');
    }
    yazim.push_str(&basamak(agirlik.max(0))?.to_string());
    for kuvvet in (0..agirlik.max(0)).rev() {
        yazim.push_str(&format!("{:04}", basamak(kuvvet)?));
    }
    if olcek > 0 {
        yazim.push('.');
        let bas = yazim.len();
        let mut kuvvet = -1;
        while yazim.len() - bas < olcek {
            yazim.push_str(&format!("{:04}", basamak(kuvvet)?));
            kuvvet -= 1;
        }
        yazim.truncate(bas + olcek);
    }
    Some(yazim)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn tel(agirlik: i16, isaret: u16, olcek: u16, basamaklar: &[u16]) -> Vec<u8> {
        let mut ham = (basamaklar.len() as u16).to_be_bytes().to_vec();
        ham.extend(agirlik.to_be_bytes());
        for alan in [isaret, olcek].iter().chain(basamaklar) {
            ham.extend(alan.to_be_bytes());
        }
        ham
    }

    #[test]
    fn numeric_ikili_bicimi_postgresql_yazimiyla_aynidir() {
        for (ham, beklenen) in [
            (tel(0, 0, 0, &[]), "0"),
            (tel(0, 0, 2, &[]), "0.00"),
            (tel(0, 0, 2, &[1, 5000]), "1.50"),
            (tel(0, 0x4000, 2, &[12, 3400]), "-12.34"),
            (tel(1, 0, 0, &[1]), "10000"),
            (tel(1, 0, 1, &[1, 7, 5000]), "10007.5"),
            (tel(-2, 0, 8, &[12]), "0.00000012"),
            (tel(-1, 0, 3, &[10]), "0.001"),
        ] {
            assert_eq!(ondalik(&ham).as_deref(), Some(beklenen));
        }
    }

    #[test]
    fn numeric_sonsuz_nan_ve_bozuk_tel_reddedilir() {
        for isaret in [0xC000, 0xD000, 0xF000, 0x1234] {
            assert_eq!(ondalik(&tel(0, isaret, 0, &[1])), None);
        }
        let tam = tel(0, 0, 0, &[1]);
        assert_eq!(ondalik(&tam[..tam.len() - 1]), None);
        assert_eq!(ondalik(&[]), None);
        assert_eq!(ondalik(&tel(0, 0, 0, &[10_000])), None);
        assert_eq!(uuid(&[0; 15]), None);
        assert_eq!(
            uuid(&[0xab; 16]).as_deref(),
            Some("abababab-abab-abab-abab-abababababab")
        );
    }
}
