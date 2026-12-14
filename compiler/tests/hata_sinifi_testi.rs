//! K-462 (RFC-0052, ADR-194, spec/15 §3a): `hatanın sınıfı` — `kod` ve
//! `tür`den türetilen kapalı karar alanı. Sınıf saklanmaz; var olan çıktılar
//! değişmez. Tablonun kaynakla eşliği `yorumlayici::hata_sinifi` birim
//! testlerindedir; burada dil yüzeyi ve gerçek hatalar sınanır.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-462 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect("K-462 programı çalışmalı");
    io.cikti
}

const MUHUR: &str = "ham \"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f\" onaltılık baytları olsun\nanahtar hamın sırrı olsun\nnonce \"000000070000000000000001\" onaltılık baytları olsun\nüst \"0a0b0c0d\" onaltılık baytları olsun\nyük \"ekran\" utf8 baytları olsun\nmühürlü anahtar nonce üst yük ile chacha20 mühürlemeyi dene olsun\nmühürlü başarılıysa\n    mühür mühürlünün değeri olsun\n    başka \"0a0b0c0e\" onaltılık baytları olsun\n    oynanmış anahtar nonce başka mühür ile chacha20 açmayı dene olsun\n    oynanmış başarısızsa\n        ret oynanmışın hatası olsun\n        retin sınıfı yaz\n";

#[test]
fn gercek_hatalar_siniflanir() {
    let cikti = calistir(
        "bozuk \"zz\" onaltılık baytlarını almayı dene olsun\nbozuk başarısızsa\n    hata bozuğun hatası olsun\n    hatanın sınıfı yaz\nbüyük \"AAAA\" base64 baytlarını almayı dene olsun\nsayı \"12x\" sayısını almayı dene olsun\nsayı başarısızsa\n    sorun sayının hatası olsun\n    sorunun sınıfı yaz\n",
    );
    assert_eq!(cikti, ["kalıcı", "kalıcı"]);
    assert_eq!(calistir(MUHUR), ["güvenlik"]);
}

#[test]
fn programin_kendi_hatasi_belirsizdir() {
    let kaynak = r#"işlem sıraya ekle
    sayıyı TamSayı olarak al
    Metin sonucu döndürür

    sayı 0 dan büyükse
        "tamam" döndür
    "C029" kodlu "dolu" hatasını döndür

sonuç 0 ile sıraya ekle olsun
sonuç başarısızsa
    hata sonucun hatası olsun
    hatanın sınıfı yaz
"#;
    // PostgreSQL'in özel eşlemesi ve türsüz yerleşik kodlar da programdan gelebilir.
    for kod in [
        "C029",
        "C025",
        "C028",
        "C013",
        "SAYI_BICIMI",
        "C030",
        "DOLU",
    ] {
        assert_eq!(
            calistir(&kaynak.replace("C029", kod)),
            ["belirsiz"],
            "{kod}"
        );
    }
}

#[test]
fn sarmalayan_program_hatasi_ile_yeniden_yayilan_neden_ayrilir() {
    let cikti = calistir(
        r#"işlem yeniden yay
    metni Metin olarak al
    sonuç metnin sayısını almayı dene olsun
    sonuç başarısızsa
        hata sonucun hatası olsun
        hata hatasını döndür
    1 döndür

işlem sar
    metni Metin olarak al
    sonuç metin için yeniden yay olsun
    sonuç başarısızsa
        neden sonucun hatası olsun
        bilgi boş sözlük olsun
        bilginin "tür" değeri "kapandı" olsun
        "C030" kodlu "dolu" hatasını neden nedeniyle bilgi verisiyle döndür
    1 döndür

çıktı "12x" için sar olsun
çıktı başarısızsa
    hata çıktının hatası olsun
    hatanın sınıfı yaz
    hatanın json metni yaz
    neden hatanın nedeni olsun
    neden varsa
        alt nedenin değeri olsun
        altın sınıfı yaz
"#,
    );
    assert_eq!(
        cikti,
        [
            "belirsiz",
            r#"{"kod":"C030","mesaj":"dolu","neden":{"kod":"SAYI_BICIMI","mesaj":"\"12x\" sayıya çevrilemedi","neden":null,"veri":{}},"veri":{"tür":"kapandı"}}"#,
            "kalıcı",
        ]
    );
}

#[test]
fn sinif_karsilastirilir_ve_var_olan_ciktilar_degismez() {
    let cikti = calistir(
        "bozuk \"zz\" onaltılık baytlarını almayı dene olsun\nbozuk başarısızsa\n    hata bozuğun hatası olsun\n    sınıf hatanın sınıfı olsun\n    sınıf \"kalıcı\" ya eşitse\n        \"vazgeç\" yaz\n    hatanın kodu yaz\n    hatanın verisi yaz\n    hatanın json metni yaz\n",
    );
    assert_eq!(cikti[0], "vazgeç");
    assert_eq!(cikti[1], "C032");
    for satir in &cikti[2..] {
        assert!(!satir.contains("sınıf"), "sınıf saklanmamalı: {satir}");
        assert!(!satir.contains("kalıcı"), "sınıf saklanmamalı: {satir}");
    }
}

#[test]
fn yapi_alani_sinif_etkilenmez() {
    let cikti = calistir(
        "yapı Öğrenci\n    sınıf Metin\n\nayşe yeni Öğrenci olsun\nayşenin sınıfı \"5-A\" olsun\nayşenin sınıfı yaz\n",
    );
    assert_eq!(cikti, ["5-A"]);
}

#[test]
fn hata_olmayan_degerde_tur_tanisi() {
    let tani =
        kaynagi_derle("ad \"Ayşe\" olsun\nadın sınıfı yaz\n").expect_err("Metin'in sınıfı yoktur");
    assert_eq!(tani.kod, "T014", "{tani:?}");
}
