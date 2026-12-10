//! K-448 (RFC-0049): yetkinlik istemeyen saf JSON okuma ve URL bileşeni.
//! Kaynak `kaynagi_derle` ile derlenir, belge girdiden gelir; hata C016'dır
//! (`tür`, `konum`) ve belgeyi taşımaz.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str, girdi: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).unwrap_or_else(|t| panic!("derlenmeli: {t:?}"));
    let mut io = ToplayanIo::yeni(vec![girdi.to_string()]);
    yorumlayici::calistir_io(&program, &mut io).expect("çalışmalı");
    io.cikti.into_iter().skip(1).collect()
}

/// Belgeye tek kalıp uygular; başarıda değeri, ret hâlinde kod ve veriyi yazar.
fn oku(belge: &str, istenen: &str) -> Vec<String> {
    calistir(
        &format!(
            "\"belge?\" diye sor\nbelge yanıt olsun\nsonuç belgenin json {istenen} almayı dene olsun\nsonuç başarılıysa\n    sonucun değeri yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    veri hatanın verisi olsun\n    verinin \"tür\" değeri yaz\n    hatanın mesajı yaz\n"
        ),
        belge,
    )
}

#[test]
fn json_turu_alti_degeri_ayirir() {
    for (belge, tur) in [
        ("{}", "nesne"),
        ("[]", "dizi"),
        ("\"null\"", "metin"),
        ("1.5", "sayı"),
        ("false", "mantıksal"),
        ("null", "boş"),
    ] {
        assert_eq!(oku(belge, "türünü"), [tur]);
    }
}

#[test]
fn json_ic_ice_alanlar_null_bos_metin_ve_bulunmayan_ayrilir() {
    let program = r#""belge?" diye sor
belge yanıt olsun
kök belgenin json alanlarını almayı dene olsun
kök başarılıysa
    alanlar kökün değeri olsun
    adlar "kişi", "not", "boşluk", "olmayan" listesi olsun
    her ad için
        alanlarda ad varsa
            düğüm alanların ad değeri olsun
            tür düğümün json türünü almayı dene olsun
            tür başarılıysa
                ad ile ": " ile türün değeri yaz
        değilse
            ad ile ": bulunmadı" yaz
    kişi alanların "kişi" değeri olsun
    ayrıntı kişinin json alanlarını almayı dene olsun
    ayrıntı başarılıysa
        bilgiler ayrıntının değeri olsun
        ham bilgilerin "ad" değeri olsun
        isim hamın json metnini almayı dene olsun
        isim başarılıysa
            ismin değeri yaz
        yaş bilgilerin "yaş" değeri olsun
        sayı yaşın json tam sayısını almayı dene olsun
        sayı başarılıysa
            toplam sayının değeri olsun
            toplamı 1 artır
            toplam yaz
"#;
    assert_eq!(
        calistir(
            program,
            "{\"kişi\":{\"ad\":\"Işıl Çağ\\u0131\",\"yaş\":41},\"not\":null,\"boşluk\":\"\"}"
        ),
        [
            "kişi: nesne",
            "not: boş",
            "boşluk: metin",
            "olmayan: bulunmadı",
            "Işıl Çağı",
            "42"
        ]
    );
}

#[test]
fn json_ogeleri_ve_turkce_gidis_donus() {
    let kaynak = r#""belge?" diye sor
belge yanıt olsun
okuma belgenin json öğelerini almayı dene olsun
okuma başarılıysa
    öğeler okumanın değeri olsun
    her öğe için
        çözüm öğenin json metnini almayı dene olsun
        çözüm başarılıysa
            metin çözümün değeri olsun
            metin yaz
            metnin json metni yaz
"#;
    assert_eq!(
        calistir(kaynak, r#"["ğüşıöç İ", "a\"b\\", "\ud83d\ude00"]"#),
        [
            "ğüşıöç İ",
            "\"ğüşıöç İ\"",
            "a\"b\\",
            r#""a\"b\\""#,
            "😀",
            "\"😀\""
        ]
    );
}

#[test]
fn json_sayilari_tam_ve_ondalik_kayipsizdir() {
    assert_eq!(
        oku("9007199254740993", "tam sayısını"),
        ["9007199254740993"]
    );
    assert_eq!(
        oku("0.12345678901234567890123", "ondalığını"),
        ["0,12345678901234567890123"]
    );
    assert_eq!(oku("1.5e3", "ondalığını"), ["1500,0"]);
    assert_eq!(
        oku("9223372036854775808", "tam sayısını")[..2],
        ["C016", "aralık"]
    );
    assert_eq!(oku("1.0", "tam sayısını")[..2], ["C016", "tür_uyuşmazlığı"]);
}

#[test]
fn json_reddi_c016_tur_tasir_belgeyi_tasimaz() {
    for (belge, istenen, tur) in [
        ("{\"gizli\":", "alanlarını", "biçim"),
        ("{\"gizli\":1,\"gizli\":2}", "alanlarını", "yinelenen_alan"),
        (
            "{\"x\":{\"gizli\":1,\"gizli\":2}}",
            "türünü",
            "yinelenen_alan",
        ),
        ("\"gizli\"", "tam sayısını", "tür_uyuşmazlığı"),
        ("null", "metnini", "tür_uyuşmazlığı"),
        ("[\"gizli\"]", "alanlarını", "tür_uyuşmazlığı"),
    ] {
        let cikti = oku(belge, istenen);
        assert_eq!(cikti[..2], ["C016", tur], "{belge}");
        assert!(!cikti.concat().contains("gizli"), "{cikti:?}");
    }
    let derin = format!("{}{}", "[".repeat(65), "]".repeat(65));
    assert_eq!(oku(&derin, "türünü")[1], "derinlik_aşımı");
    let buyuk = format!("\"{}\"", "a".repeat(1024 * 1024));
    assert_eq!(oku(&buyuk, "türünü")[1], "boyut_aşımı");
}

#[test]
fn json_kalibi_bilinmeyen_istekte_onerili_s015_ve_metin_disinda_t014_verir() {
    let tani = kaynagi_derle("belge \"{}\" olsun\nx belgenin json değerini almayı dene olsun\n")
        .expect_err("bilinmeyen istek");
    assert_eq!(tani.kod, "S015");
    assert!(tani.oneri.unwrap().contains("alanlarını"));
    let tani = kaynagi_derle("sayı 5 olsun\nx sayının json türünü almayı dene olsun\n")
        .expect_err("TamSayı JSON belgesi değildir");
    assert_eq!(tani.kod, "T014");
}

#[test]
fn url_karsiligi_sorgu_bilesenini_kodlar() {
    let kaynak = "\"metin?\" diye sor\nmetin yanıt olsun\nmetnin url karşılığı yaz\n";
    for (girdi, beklenen) in [
        ("A&B Ş/1", "A%26B%20%C5%9E%2F1"),
        ("+", "%2B"),
        ("", ""),
        ("😀", "%F0%9F%98%80"),
    ] {
        assert_eq!(calistir(kaynak, girdi), [beklenen]);
    }
}

#[test]
fn json_ve_url_yetkinlik_istemez_ize_olay_yazmaz() {
    let saf = "belge \"[1]\" olsun\nöğeler belgenin json öğelerini almayı dene olsun\nkod belgenin url karşılığı olsun\nkod yaz\n";
    let sabit = "\"%5B1%5D\" yaz\n";
    let iz = |kaynak: &str| {
        let program = kaynagi_derle(kaynak).unwrap();
        let yetkisiz =
            dil::yetkinlik::YetkinlikPolitikasi::proje(Default::default(), Default::default());
        dil::cozumleyici::yetkinlikleri_denetle(&program, &yetkisiz).expect("yetkinlik istememeli");
        let mut io = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
        yorumlayici::calistir_io(&program, &mut io).unwrap();
        io.iz_metni().unwrap()
    };
    assert_eq!(iz(saf), iz(sabit));
}
