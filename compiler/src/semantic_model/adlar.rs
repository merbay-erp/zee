//! Türlerin tanılarda ve kaynakta görünen adları.

use super::*;

impl VeriTuru {
    pub(crate) fn adi(&self) -> &'static str {
        match self {
            VeriTuru::TamSayi => "TamSayı",
            VeriTuru::Metin => "Metin",
            VeriTuru::Ondalik => "Ondalık",
            VeriTuru::Kayan(genislik) => genislik.tur_adi(),
            VeriTuru::Bilinmeyen => "belirsiz",
            VeriTuru::Yapi(_) => "Yapı",
            VeriTuru::Sozluk => "Sözlük",
            VeriTuru::MetinSozluk => "satır",
            VeriTuru::MetinSozlukListesi => "Metin sözlüğü listesi",
            VeriTuru::MxYaniti => "MXYanıtı",
            VeriTuru::MetinListesi => "Metin listesi",
            VeriTuru::Hata => "Hata",
            VeriTuru::Baytlar => "Baytlar",
            VeriTuru::Sir => "Sır",
        }
    }
}

impl SozlukDegerTuru {
    pub(crate) fn adi(&self) -> &'static str {
        match self {
            SozlukDegerTuru::Bilinmeyen => "belirsiz",
            SozlukDegerTuru::Ondalik => "Ondalık",
            SozlukDegerTuru::TamSayi => "TamSayı",
            SozlukDegerTuru::Metin => "Metin",
        }
    }
}

impl Tur {
    pub fn adi(&self) -> String {
        match self {
            Tur::TamSayi => "TamSayı".into(),
            Tur::Ondalik => "Ondalık".into(),
            Tur::Kayan(genislik) => genislik.tur_adi().into(),
            Tur::Metin => "Metin".into(),
            Tur::Mantiksal => "Mantıksal".into(),
            Tur::Liste(e) => format!("Liste<{}>", e.adi()),
            Tur::Sozluk(e) => format!("Sözlük<Metin, {}>", e.adi()),
            Tur::Secenek(e) => format!("Seçenek<{}>", e.adi()),
            Tur::Sonuc(e) => format!("Sonuç<{}>", e.adi()),
            Tur::Yok => "yok".into(),
            Tur::Hata => "Hata".into(),
            Tur::HataDonusu => "hata dönüşü".into(),
            Tur::Yapi(_) => "Yapı".into(),
            Tur::Tarih => "Tarih".into(),
            Tur::Saat => "Saat".into(),
            Tur::Sure => "Süre".into(),
            Tur::AgYaniti => "AğYanıtı".into(),
            Tur::MxYaniti => VeriTuru::MxYaniti.adi().into(),
            Tur::Baytlar => "Baytlar".into(),
            Tur::Sir => "Sır".into(),
        }
    }
}
