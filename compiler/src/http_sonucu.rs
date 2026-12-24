//! K-450 (RFC-0049 E): giden HTTP isteğinin taşıma sonucu. Hata yalnız sabit
//! sınıf taşır; URL, başlık, gövde ve alt katman iletisi bu türlere giremez.

use crate::zaman::tarihten_gunler;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpYaniti {
    pub durum: i64,
    pub govde: String,
    /// Geçerli `Retry-After` değerinin saniye karşılığı.
    pub yeniden_dene_saniye: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpHatasi {
    /// İstek ağa çıkmadan reddedildi: biçim, sınır, yetkinlik ya da hedef.
    IstekReddi,
    KaynakSiniri,
    AdCozumleme,
    Baglanti,
    /// K-546: neden yalnız kapalı kümeden bir addır.
    Tls(TlsNedeni),
    ZamanAsimi,
    YanitBoyutu,
    GecersizYanit,
}

impl HttpHatasi {
    /// `hatanın verisi` sözlüğündeki `tür` değeri.
    pub const fn yazimi(self) -> &'static str {
        match self {
            Self::IstekReddi => "istek_reddi",
            Self::KaynakSiniri => "kaynak_sınırı",
            Self::AdCozumleme => "ad_çözümleme",
            Self::Baglanti => "bağlantı",
            Self::Tls(_) => "tls",
            Self::ZamanAsimi => "zaman_aşımı",
            Self::YanitBoyutu => "yanıt_boyutu",
            Self::GecersizYanit => "geçersiz_yanıt",
        }
    }
}

impl HttpHatasi {
    /// K-546: `tür` `tls` iken `hatanın verisi` sözlüğündeki `neden` değeri.
    pub const fn nedeni(self) -> Option<&'static str> {
        match self {
            Self::Tls(neden) => Some(neden.adi()),
            _ => None,
        }
    }
}

/// K-546 (ürün L): TLS reddinin kapalı alt nedeni. Sertifika içeriği, ad,
/// yayıncı ve alt katman iletisi bu türe giremez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsNedeni {
    BilinmeyenYayinci,
    AdUyusmuyor,
    SuresiDolmus,
    HenuzGecerliDegil,
    Iptal,
    GecersizSertifika,
    /// Sertifika dışı el sıkışma hatası: sürüm, şifre takımı, uyarı, PEM.
    ElSikisma,
}

impl TlsNedeni {
    pub const TUMU: [Self; 7] = [
        Self::BilinmeyenYayinci,
        Self::AdUyusmuyor,
        Self::SuresiDolmus,
        Self::HenuzGecerliDegil,
        Self::Iptal,
        Self::GecersizSertifika,
        Self::ElSikisma,
    ];

    pub const fn adi(self) -> &'static str {
        match self {
            Self::BilinmeyenYayinci => "bilinmeyen_yayıncı",
            Self::AdUyusmuyor => "ad_uyuşmuyor",
            Self::SuresiDolmus => "süresi_dolmuş",
            Self::HenuzGecerliDegil => "henüz_geçerli_değil",
            Self::Iptal => "iptal",
            Self::GecersizSertifika => "geçersiz_sertifika",
            Self::ElSikisma => "el_sıkışma",
        }
    }
}

/// RFC 9110 §10.2.3: saniye ya da IMF-fixdate. Tarih biçimi yerel saate değil
/// aynı yanıtın `Date` başlığına göre çözülür; geçmiş tarih 0'dır. En çok dokuz
/// haneli saniye kabul edilir, başka her değer yok sayılır.
pub fn yeniden_dene_saniyesi(deger: &str, yanit_tarihi: Option<&str>) -> Option<i64> {
    let deger = deger.trim();
    if (1..=9).contains(&deger.len()) && deger.bytes().all(|b| b.is_ascii_digit()) {
        return deger.parse().ok();
    }
    let fark = imf_tarihi(deger)? - imf_tarihi(yanit_tarihi?.trim())?;
    (fark <= 999_999_999).then_some(fark.max(0))
}

/// `Sun, 06 Nov 1994 08:49:37 GMT` → epoch saniyesi.
fn imf_tarihi(metin: &str) -> Option<i64> {
    const AYLAR: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const GUNLER: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    if metin.len() != 29 || !metin.is_ascii() || !metin.ends_with(" GMT") {
        return None;
    }
    let b = metin.as_bytes();
    if &metin[3..5] != ", " || b[7] != b' ' || b[11] != b' ' || b[16] != b' ' {
        return None;
    }
    if b[19] != b':' || b[22] != b':' {
        return None;
    }
    let sayi = |bas: usize, son: usize| -> Option<u32> {
        let parca = &metin[bas..son];
        parca
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| parca.parse().ok())?
    };
    let ay = AYLAR.iter().position(|ay| *ay == &metin[8..11])? as u32 + 1;
    let (gun, yil) = (sayi(5, 7)?, i64::from(sayi(12, 16)?));
    let (saat, dakika, saniye) = (sayi(17, 19)?, sayi(20, 22)?, sayi(23, 25)?);
    let gunler = tarihten_gunler(yil, ay, gun);
    let gecerli = saat < 24
        && dakika < 60
        && saniye <= 60
        && yil >= 1970
        && crate::zaman::gunlerden_tarih(gunler) == (yil, ay, gun)
        && GUNLER[gunler.rem_euclid(7) as usize] == &metin[..3];
    gecerli.then(|| gunler * 86_400 + i64::from(saat * 3600 + dakika * 60 + saniye))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn retry_after_saniye_ve_tarih_bicimini_kati_okur() {
        let tarih = "Sun, 06 Nov 1994 08:49:37 GMT";
        assert_eq!(imf_tarihi(tarih), Some(784_111_777));
        for (deger, beklenen) in [
            ("120", Some(120)),
            (" 0 ", Some(0)),
            ("999999999", Some(999_999_999)),
            ("Sun, 06 Nov 1994 08:51:37 GMT", Some(120)),
            ("Sun, 06 Nov 1994 08:00:00 GMT", Some(0)),
            ("1000000000", None),
            ("-1", None),
            ("+5", None),
            ("1.5", None),
            ("", None),
            ("Mon, 06 Nov 1994 08:51:37 GMT", None),
            ("Wed, 30 Feb 1994 08:51:37 GMT", None),
            ("Sun, 06 Nov 1994 24:51:37 GMT", None),
            ("Sunday, 06-Nov-94 08:49:37 GMT", None),
            ("Sun, 06 Nov 1994 08:49:3ş GMT", None),
        ] {
            assert_eq!(
                yeniden_dene_saniyesi(deger, Some(tarih)),
                beklenen,
                "{deger}"
            );
        }
        assert_eq!(
            yeniden_dene_saniyesi("Sun, 06 Nov 1994 08:51:37 GMT", None),
            None,
            "Date başlığı yoksa tarih biçimi çözülmez"
        );
    }
}
