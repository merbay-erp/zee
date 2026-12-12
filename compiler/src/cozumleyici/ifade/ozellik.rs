//! Özellik ifadelerinin saf tür ve ad tabloları.
use super::*;
use crate::agac::JsonOkuma;

/// K-448: `json <istenen> almayı dene` başarı değerinin türü.
pub(super) fn json_sonucu(okuma: JsonOkuma) -> VeriTuru {
    match okuma {
        JsonOkuma::Tur | JsonOkuma::Metin => VeriTuru::Metin,
        JsonOkuma::Alanlar => VeriTuru::MetinSozluk,
        JsonOkuma::Ogeler => VeriTuru::MetinListesi,
        JsonOkuma::TamSayi => VeriTuru::TamSayi,
        JsonOkuma::Ondalik => VeriTuru::Ondalik,
    }
}

/// K-064: özelliğin nesneye bağlanan son ad kelimesi (alan çözümü için).
pub(super) fn ozellik_kelimesi(ozellik: &Ozellik) -> &'static str {
    match ozellik {
        Ozellik::Adet => "adedi",
        Ozellik::Ilk => "ilki",
        Ozellik::Son => "sonu",
        Ozellik::Uzunluk => "uzunluğu",
        Ozellik::Kelimeler => "kelimeleri",
        Ozellik::Yil => "yılı",
        Ozellik::TamKisim => "kısmı",
        Ozellik::Yuvarlanmis => "yuvarlanmışı",
        Ozellik::HtmlGuvenli => "güvenlisi",
        Ozellik::Kirpilmis => "kırpılmışı",
        Ozellik::Harfler => "harfleri",
        Ozellik::JsonMetin => "metni",
        Ozellik::Siralanmis => "sıralanmışı",
        Ozellik::Ters => "tersi",
        Ozellik::CsvMetin => "metni",
        Ozellik::Kuruslu => "kuruşlusu",
        Ozellik::Metni => "metni",
        Ozellik::BinlikliKuruslu => "kuruşlusu",
        Ozellik::HataKodu => "kodu",
        Ozellik::HataMesaji => "mesajı",
        Ozellik::HataNedeni => "nedeni",
        Ozellik::HataVerisi => "verisi",
        Ozellik::HataSinifi => "sınıfı",
        Ozellik::Sha256Ozeti => "özeti",
        Ozellik::Utf8BaytSayisi => "sayısı",
        Ozellik::Base64Karsiligi | Ozellik::QpKarsiligi | Ozellik::UrlKarsiligi => "karşılığı",
        Ozellik::JsonOku(okuma) => okuma.kelimesi(),
        Ozellik::Base64Cozumu | Ozellik::MimeBase64Cozumu(_) | Ozellik::QpCozumu(_) => "çözümünü",
        Ozellik::KodNoktasi => "noktası",
        Ozellik::KodNoktasiHarfi => "harfini",
        Ozellik::OnaltilikSabiti
        | Ozellik::Utf8Baytlari
        | Ozellik::Sha256Baytlari
        | Ozellik::IfsaEdilmisBaytlari => "baytları",
        Ozellik::Sirri => "sırrı",
        Ozellik::BaytSayisi => "sayısı",
        Ozellik::OnaltilikKarsiligi => "karşılığı",
        Ozellik::Utf8Metni => "metnini",
        Ozellik::OnaltilikBaytlari | Ozellik::Base64Baytlari | Ozellik::TamsayiBaytlari(_) => {
            "baytlarını"
        }
    }
}
