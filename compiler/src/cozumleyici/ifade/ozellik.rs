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
        Ozellik::KayanEksilisi => "eksilisi",
        Ozellik::KayanMutlak => "değeri",
        Ozellik::KayanYaklasigi(_) => "yaklaşığı",
        Ozellik::KayanGenisletilmisi => "genişletilmişi",
        Ozellik::KayanKisaOndaligi => "ondalığı",
        Ozellik::KayanTamKismiDene => "kısmını",
        // Koşul yüklemleri; alan adı olarak yazılamaz.
        Ozellik::KayanSayiDegilMi => "sayı değilse",
        Ozellik::KayanSonluMu => "sonluysa",
        Ozellik::KayanIsaretiEksiMi => "eksiyse",
        Ozellik::BaytSayisi => "sayısı",
        Ozellik::OnaltilikKarsiligi => "karşılığı",
        Ozellik::Utf8Metni => "metnini",
        Ozellik::OnaltilikBaytlari | Ozellik::Base64Baytlari | Ozellik::TamsayiBaytlari(_) => {
            "baytlarını"
        }
    }
}

/// K-390/K-397: dört salt okunur alan. İyelik biçimleri yalnız bu
/// yanıta aittir, kullanıcı yapılarının kök çözümü değişmez.
pub(super) fn mx_yaniti_alani(alan: &mut String, satir: usize) -> Result<Tur, Tani> {
    for (ad, iyelik, tur) in [
        ("durum", "durumu", Tur::Metin),
        ("doğrulama", "doğrulaması", Tur::Mantiksal),
        ("kanonik_ad", "kanonik_adı", Tur::Metin),
        ("kayıtlar", "kayıtları", Tur::Liste(VeriTuru::MetinSozluk)),
    ] {
        if alan == ad || alan == iyelik {
            *alan = ad.into();
            return Ok(tur);
        }
    }
    Err(Tani::yeni(
        "T028",
        format!("MX yanıtında `{alan}` alanı yok."),
        satir,
        1,
        1,
    )
    .onerili("Yanıtın durumu, doğrulaması, kanonik_adı veya kayıtları okunabilir.".into()))
}
