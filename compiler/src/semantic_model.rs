//! Checker ve HIR'ın birlikte kullandığı bağımsız semantic tür modeli.

use crate::kayan::Genislik;
use crate::kimlik::YapiId;

mod adlar;

/// Kapsayıcı türlerin (Liste, Seçenek) taşıyabildiği öğe türleri (v0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VeriTuru {
    TamSayi,
    Metin,
    Ondalik,
    /// IEEE 754 binary32/binary64 (K-588, spec/32).
    Kayan(Genislik),
    /// v0'da örtük olarak Sözlük<Metin, TamSayı> demektir (CSV satırları).
    Sozluk,
    /// Kullanıcı yapısı öğesi (K-060): checker yapı dizinine semantic bağ.
    Yapi(YapiId),
    /// Metin değerli satır sözlüğü (K-062): CSV satırları böyle okunur.
    MetinSozluk,
    /// PostgreSQL okumasının metin değerli satır listesi.
    MetinSozlukListesi,
    /// K-390/K-397: MX sorgusunun salt okunur yanıtı.
    MxYaniti,
    /// Dış kaynak işlemlerinin metin listesi sonucu.
    MetinListesi,
    /// Yapılandırılmış beklenen hata değeri (K-091).
    Hata,
    /// Değişmez oktet dizisi (RFC-0050, K-459): `Sonuç<Baytlar>` taşıyıcısı.
    Baytlar,
    /// Anahtar malzemesi (RFC-0051, K-460): yalnız `Sonuç<Sır>` ve `Seçenek<Sır>` taşıyıcısı.
    Sir,
    /// Boş koleksiyonun henüz belirlenmemiş öğe türü (K-045): ilk eklemede
    /// somutlaşır. Guard'lı yollar dışında `ture` çağrılmaz.
    Bilinmeyen,
}

/// Sözlük değerlerinin türü (v0: TamSayı, Ondalık ya da Metin).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SozlukDegerTuru {
    /// Boş sözlüğün henüz belirlenmemiş değer türü (K-045).
    Bilinmeyen,
    /// Para/oran sözlükleri (K-067).
    Ondalik,
    TamSayi,
    Metin,
}

/// Zee ifadelerinin checker ile HIR arasında taşınan semantic türü.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tur {
    TamSayi,
    /// Onluk tam değerli ondalık sayı (RFC-0013).
    Ondalik,
    /// IEEE 754 binary32/binary64 (K-588, spec/32): hiçbir sayı türüyle
    /// örtük karışmaz, bu yüzden `sayisal()` dışındadır.
    Kayan(Genislik),
    Metin,
    Mantiksal,
    Liste(VeriTuru),
    /// Sözlük<Metin, değer türü>; anahtarlar v0'da hep Metin.
    Sozluk(SozlukDegerTuru),
    Secenek(VeriTuru),
    /// Sonuç<değer, Hata>: değer türü parametreli, hata yapılandırılmıştır.
    Sonuc(VeriTuru),
    /// Yalnız "yok" sabitinin türü; dönüş birleşiminde Seçenek'e erir.
    Yok,
    /// Kullanıcının erişebildiği yapılandırılmış beklenen hata değeri (K-091).
    Hata,
    /// Yalnız "hatasını döndür"ün iç işareti; birleşimde Sonuç'a erir.
    HataDonusu,
    /// Kullanıcı yapısı — depolama konumundan bağımsız semantic bağ.
    Yapi(YapiId),
    Tarih,
    Saat,
    /// Milisaniye hassasiyetli süre (RFC-0011/0013).
    Sure,
    /// HTTP yanıtı: durum kodu + gövde (golden 24).
    AgYaniti,
    /// K-390/K-397: kayıt bulunmadığında da erişilebilen yanıt bilgisi.
    MxYaniti,
    /// Değişmez oktet dizisi (RFC-0050, K-459).
    Baytlar,
    /// Anahtar malzemesi (RFC-0051, K-460): kapsayıcıya girmez, metne dönmez.
    Sir,
}

impl VeriTuru {
    pub(crate) fn ture(&self) -> Tur {
        match self {
            VeriTuru::TamSayi => Tur::TamSayi,
            VeriTuru::Metin => Tur::Metin,
            VeriTuru::Ondalik => Tur::Ondalik,
            VeriTuru::Kayan(genislik) => Tur::Kayan(*genislik),
            VeriTuru::Bilinmeyen => Tur::Yok, // guard'lar erişimi engeller
            VeriTuru::Yapi(i) => Tur::Yapi(*i),
            VeriTuru::Sozluk => Tur::Sozluk(SozlukDegerTuru::TamSayi),
            VeriTuru::MetinSozluk => Tur::Sozluk(SozlukDegerTuru::Metin),
            VeriTuru::MetinSozlukListesi => Tur::Liste(VeriTuru::MetinSozluk),
            VeriTuru::MxYaniti => Tur::MxYaniti,
            VeriTuru::MetinListesi => Tur::Liste(VeriTuru::Metin),
            VeriTuru::Hata => Tur::Hata,
            VeriTuru::Baytlar => Tur::Baytlar,
            VeriTuru::Sir => Tur::Sir,
        }
    }
}

impl SozlukDegerTuru {
    pub(crate) fn ture(&self) -> Tur {
        match self {
            SozlukDegerTuru::Bilinmeyen => Tur::Yok, // guard'lar erişimi engeller
            SozlukDegerTuru::Ondalik => Tur::Ondalik,
            SozlukDegerTuru::TamSayi => Tur::TamSayi,
            SozlukDegerTuru::Metin => Tur::Metin,
        }
    }
}

impl Tur {
    pub(crate) fn veri_turu(&self) -> Option<VeriTuru> {
        match self {
            Tur::TamSayi => Some(VeriTuru::TamSayi),
            Tur::Metin => Some(VeriTuru::Metin),
            Tur::Ondalik => Some(VeriTuru::Ondalik),
            Tur::Kayan(genislik) => Some(VeriTuru::Kayan(*genislik)),
            Tur::Hata => Some(VeriTuru::Hata),
            Tur::Baytlar => Some(VeriTuru::Baytlar),
            Tur::Sir => Some(VeriTuru::Sir),
            _ => None,
        }
    }

    /// TamSayı ya da Ondalık mı? (Karışımda TamSayı, Ondalık'a kayıpsız genişler.)
    pub(crate) fn sayisal(&self) -> bool {
        matches!(self, Tur::TamSayi | Tur::Ondalik)
    }
}
