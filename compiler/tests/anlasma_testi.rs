//! K-460 (RFC-0051 Dilim B): X25519 anahtar anlaşması, HKDF-SHA256 türetmesi
//! ve sır dilimi; resmî RFC 7748 ve RFC 5869 vektörleri Zee kaynağından geçer.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).unwrap_or_else(|t| panic!("derlenmeli: {t:?}\n{kaynak}"));
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).unwrap_or_else(|t| panic!("çalışmalı: {t:?}"));
    io.cikti
}

fn derleme_kodu(kaynak: &str) -> String {
    kaynagi_derle(kaynak).expect_err("derleme hatası").kod
}

fn calisma_hatasi(kaynak: &str) -> dil::tani::Tani {
    let program = kaynagi_derle(kaynak).unwrap_or_else(|t| panic!("derlenmeli: {t:?}"));
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect_err("çalışma hatası")
}

/// Onaltılık değerden sır tanımlayan satırlar: `<ad>` sır olur.
fn sir(ad: &str, onaltilik: &str) -> String {
    format!("{ad}_ham \"{onaltilik}\" onaltılık baytları olsun\n{ad} {ad}_hamın sırrı olsun\n")
}

// RFC 7748 §6.1.
const A_OZEL: &str = "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a";
const A_ACIK: &str = "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a";
const B_OZEL: &str = "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb";
const B_ACIK: &str = "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f";
const ORTAK: &str = "4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742";

const ORTAK_YAZ: &str = "sonuç başarılıysa\n    gizli sonucun değeri olsun\n    açılmış gizlinin ifşa edilmiş baytları olsun\n    açılmışın onaltılık karşılığı yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    hatanın verisi yaz\n";

#[test]
fn x25519_rfc7748_anahtar_degisimi_iki_ucta_ayni_sirri_verir() {
    let cikti = calistir(&format!(
        "{}{}alis_acik alisin x25519 açık anahtarı olsun\nbora_acik boranın x25519 açık anahtarı olsun\nalis_acikin onaltılık karşılığı yaz\nbora_acikin onaltılık karşılığı yaz\nsonuç alis bora_acik ile x25519 ortak sırrını almayı dene olsun\n{ORTAK_YAZ}sonuç bora alis_acik ile x25519 ortak sırrını almayı dene olsun\n{ORTAK_YAZ}",
        sir("alis", A_OZEL),
        sir("bora", B_OZEL),
    ));
    assert_eq!(cikti, [A_ACIK, B_ACIK, ORTAK, ORTAK]);
}

#[test]
fn x25519_zayif_ve_yanlis_boylu_anahtar_yakalanabilir_hatadir() {
    for (acik, tur) in [
        (
            "0000000000000000000000000000000000000000000000000000000000000000",
            "zayıf_anahtar",
        ),
        (
            "e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800",
            "zayıf_anahtar",
        ),
        ("0102", "uzunluk"),
    ] {
        let cikti = calistir(&format!(
            "{}karşı \"{acik}\" onaltılık baytları olsun\nsonuç alis karşı ile x25519 ortak sırrını almayı dene olsun\n{ORTAK_YAZ}",
            sir("alis", A_OZEL),
        ));
        assert_eq!(cikti, ["C035".to_string(), format!("tür: {tur}")], "{acik}");
    }
    // Özel anahtar 32 bayt değilse ortak sır da `uzunluk`tur; açık anahtar
    // türetmek ise program hatasıdır.
    let cikti = calistir(&format!(
        "{}karşı \"{B_ACIK}\" onaltılık baytları olsun\nsonuç kısa karşı ile x25519 ortak sırrını almayı dene olsun\n{ORTAK_YAZ}",
        sir("kısa", "0102"),
    ));
    assert_eq!(cikti, ["C035", "tür: uzunluk"]);
    let hata = calisma_hatasi(&format!(
        "{}açık kısanın x25519 açık anahtarı olsun\n",
        sir("kısa", "0102")
    ));
    assert_eq!(hata.kod, "C028", "{hata:?}");
}

#[test]
fn hkdf_rfc5869_vektorlerini_uretir() {
    // Test Case 1 ve 3 (boş tuz ve bilgi).
    for (tuz, bilgi, beklenen) in [
        (
            "\"000102030405060708090a0b0c\" onaltılık baytları",
            "\"f0f1f2f3f4f5f6f7f8f9\" onaltılık baytları",
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        ),
        (
            "boş baytlar",
            "boş baytlar",
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
        ),
    ] {
        let cikti = calistir(&format!(
            "{}tuz {tuz} olsun\nbilgi {bilgi} olsun\nsonuç girdi tuz bilgi ile 42 baytlık hkdf sırrını almayı dene olsun\n{ORTAK_YAZ}",
            sir("girdi", "0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b"),
        ));
        assert_eq!(cikti, [beklenen]);
    }
}

#[test]
fn hkdf_boy_siniri_yakalanabilir_hatadir() {
    for boy in ["0", "256"] {
        let cikti = calistir(&format!(
            "{}tuz boş baytlar olsun\nboy {boy} olsun\nsonuç girdi tuz tuz ile boy baytlık hkdf sırrını almayı dene olsun\n{ORTAK_YAZ}",
            sir("girdi", "0b0b"),
        ));
        assert_eq!(cikti, ["C035", "tür: uzunluk"], "{boy}");
    }
    let cikti = calistir(&format!(
        "{}tuz boş baytlar olsun\nsonuç girdi tuz tuz ile 255 baytlık hkdf sırrını almayı dene olsun\nsonuç başarılıysa\n    gizli sonucun değeri olsun\n    açılmış gizlinin ifşa edilmiş baytları olsun\n    açılmışın bayt sayısı yaz\n",
        sir("girdi", "0b0b"),
    ));
    assert_eq!(cikti, ["255"]);
}

#[test]
fn sir_dilimi_parcalari_ayri_sir_olarak_verir() {
    // Ürünün kullanımı: 68 baytlık türevden iki yön anahtarı ve doğrulama girdisi.
    let cikti = calistir(&format!(
        "{}tuz boş baytlar olsun\nsonuç girdi tuz tuz ile 68 baytlık hkdf sırrını almayı dene olsun\nsonuç başarılıysa\n    türev sonucun değeri olsun\n    giden türevin 0 baytından 32 baytlık sırrı olsun\n    gelen türevin 32 baytından 32 baytlık sırrı olsun\n    kod türevin 64 baytından 4 baytlık sırrı olsun\n    tüm türevin ifşa edilmiş baytları olsun\n    bir gidenin ifşa edilmiş baytları olsun\n    iki gelenin ifşa edilmiş baytları olsun\n    üç kodun ifşa edilmiş baytları olsun\n    yeniden bir ile iki ile üç olsun\n    yeniden tüme eşitse\n        \"parçalar bütünü verir\" yaz\n    üçün bayt sayısı yaz\n    giden gelene eşit değilse\n        \"yönler farklı\" yaz\n",
        sir("girdi", "0b0b0b0b"),
    ));
    assert_eq!(cikti, ["parçalar bütünü verir", "4", "yönler farklı"]);
}

#[test]
fn sir_dilimi_sinir_disinda_calisma_hatasidir() {
    for (konum, boy) in [("0", "0"), ("0", "5"), ("4", "1"), ("3", "2")] {
        let hata = calisma_hatasi(&format!(
            "{}konum {konum} olsun\nboy {boy} olsun\nparça gizli konum baytından boy baytlık sırrı olsun\n",
            sir("gizli", "01020304"),
        ));
        assert_eq!(hata.kod, "C028", "{konum}/{boy}: {hata:?}");
    }
    let cikti = calistir(&format!(
        "{}parça gizlinin 3 baytından 1 baytlık sırrı olsun\naçılmış parçanın ifşa edilmiş baytları olsun\naçılmışın onaltılık karşılığı yaz\n",
        sir("gizli", "01020304"),
    ));
    assert_eq!(cikti, ["04"]);
}

#[test]
fn tur_denetimi_sir_ve_baytlari_ayirir() {
    let bayt = "paket \"0102\" onaltılık baytları olsun\n";
    // Özel anahtar Baytlar olamaz; karşı açık anahtar Sır olamaz.
    assert_eq!(
        derleme_kodu(&format!("{bayt}açık paketin x25519 açık anahtarı olsun\n")),
        "T034"
    );
    assert_eq!(
        derleme_kodu(&format!(
            "{bayt}sonuç paket paket ile x25519 ortak sırrını almayı dene olsun\n"
        )),
        "T034"
    );
    assert_eq!(
        derleme_kodu(&format!(
            "{}{bayt}sonuç gizli gizli ile x25519 ortak sırrını almayı dene olsun\n",
            sir("gizli", "0102")
        )),
        "T034"
    );
    // HKDF girdisi Sır, tuz ve bilgi Baytlar, boy TamSayı.
    assert_eq!(
        derleme_kodu(&format!(
            "{bayt}sonuç paket paket paket ile 32 baytlık hkdf sırrını almayı dene olsun\n"
        )),
        "T034"
    );
    // Dilim yalnız Sır üzerindedir.
    assert_eq!(
        derleme_kodu(&format!(
            "{bayt}parça paketin 0 baytından 1 baytlık sırrı olsun\n"
        )),
        "T034"
    );
    // Korumasız Sonuç erişimi ve sonucu yazma.
    assert_eq!(
        derleme_kodu(&format!(
            "{}{bayt}sonuç gizli paket ile x25519 ortak sırrını almayı dene olsun\ngizlisi sonucun değeri olsun\n",
            sir("gizli", "0102")
        )),
        "T036"
    );
}

#[test]
fn sir_sonuc_ve_secenekte_tasinir_listede_tasinmaz() {
    let cikti = calistir(&format!(
        "işlem türet\n    girdiyi Sır olarak al\n    Sır sonucu döndürür\n\n    tuz boş baytlar olsun\n    sonuç girdi tuz tuz ile 32 baytlık hkdf sırrını almayı dene olsun\n    sonuç başarılıysa\n        sonucun değeri döndür\n    \"turetilemedi\" hatasını döndür\n\n{}çıktı gizli ile türet olsun\nçıktı başarılıysa\n    anahtar çıktının değeri olsun\n    açılmış anahtarın ifşa edilmiş baytları olsun\n    açılmışın bayt sayısı yaz\n",
        sir("gizli", "0102"),
    ));
    assert_eq!(cikti, ["32"]);
    for tur in ["Sır listesi", "Sır sözlüğü"] {
        assert_eq!(
            derleme_kodu(&format!(
                "işlem üret\n    {tur} döndürür\n\n    32 rastgele sır döndür\n"
            )),
            "T040",
            "{tur}"
        );
    }
    assert_eq!(
        derleme_kodu("anahtar 32 rastgele sır olsun\ndizi anahtar listesi olsun\n"),
        "T011"
    );
    assert_eq!(
        derleme_kodu("anahtar 32 rastgele sır olsun\ndizi boş liste olsun\ndiziye anahtar ekle\n"),
        "T011"
    );
}

#[test]
fn anlasma_ve_turetme_ize_olay_yazmaz() {
    let program = kaynagi_derle(&format!(
        "{}karşı \"{B_ACIK}\" onaltılık baytları olsun\nsonuç alis karşı ile x25519 ortak sırrını almayı dene olsun\nsonuç başarılıysa\n    ortak sonucun değeri olsun\n    tuz boş baytlar olsun\n    türev ortak tuz tuz ile 32 baytlık hkdf sırrını almayı dene olsun\n    \"bitti\" yaz\n",
        sir("alis", A_OZEL),
    ))
    .expect("derlenmeli");
    let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
    yorumlayici::calistir_io(&program, &mut kaydeden).expect("kayıt");
    let iz = kaydeden.iz_metni().expect("iz");
    for yasak in ["x25519", "hkdf", ORTAK, A_OZEL] {
        assert!(!iz.contains(yasak), "{yasak} ize yazıldı: {iz}");
    }
}

#[test]
fn ic_islevler_kriptografi_yetkinligi_ister() {
    use dil::intrinsic::{self, Yetkinlik};
    for kimlik in [
        intrinsic::X25519_ACIK_ANAHTAR,
        intrinsic::X25519_ORTAK_SIR,
        intrinsic::HKDF_SIR,
        intrinsic::SIR_DILIMI,
    ] {
        assert_eq!(
            intrinsic::tanim(kimlik).expect("kayıt").yetkinlik,
            Yetkinlik::Kriptografi,
            "{kimlik}"
        );
    }
}
