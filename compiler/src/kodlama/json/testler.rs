use super::*;

fn tur(belge: &str) -> &'static str {
    json_coz(belge).expect_err("belge reddedilmeli").tur
}

#[test]
fn json_kanonik_metin_sirayi_sayi_yazimini_ve_unicodeu_korur() {
    let belge = " { \"ad\" : \"Çi\\u011fdem \\ud83d\\ude00\\/\" , \"n\" : [ 1.50 , -0 , 1E+2, null ] , \"ic\" : { \"a\" : true } } ";
    let kok = json_coz(belge).unwrap();
    assert_eq!(
        json_yaz(&kok),
        "{\"ad\":\"Çiğdem 😀/\",\"n\":[1.50,-0,1E+2,null],\"ic\":{\"a\":true}}"
    );
    // Kanonik metin sabit noktadır.
    assert_eq!(
        json_yaz(&json_coz(&json_yaz(&kok)).unwrap()),
        json_yaz(&kok)
    );
}

#[test]
fn json_kanonik_metin_kaynaktan_uzun_olmaz() {
    let belge = format!("\"{}\"", "\\b\\f\\n\\u0001".repeat(50));
    let kanonik = json_yaz(&json_coz(&belge).unwrap());
    assert!(kanonik.len() <= belge.len());
    assert_eq!(json_coz(&kanonik).unwrap(), json_coz(&belge).unwrap());
}

#[test]
fn json_bozuk_belgeleri_serde_ile_ayni_yerde_reddeder() {
    for belge in [
        "",
        " ",
        "{",
        "[",
        "[1,]",
        "{\"a\":1,}",
        "{a:1}",
        "{\"a\" 1}",
        "01",
        "-",
        "1.",
        ".5",
        "1e",
        "+1",
        "NaN",
        "tru",
        "nulll",
        "\"a",
        "\"\\x\"",
        "\"\\u12\"",
        "\"\\ud800\"",
        "\"\\udc00\"",
        "\"\\ud800\\u0041\"",
        "\"a\nb\"",
        "1 2",
        "{} []",
        "'a'",
        "\u{feff}{}",
        "[1 2]",
        "/**/1",
    ] {
        assert!(
            serde_json::from_str::<serde_json::Value>(belge).is_err(),
            "kâhin kabul etti: {belge:?}"
        );
        assert_eq!(tur(belge), "biçim", "{belge:?}");
    }
}

#[test]
fn json_gecerli_belgeler_serde_ile_ayni_degeri_verir() {
    for belge in [
        "0",
        "-0",
        "10.25e-3",
        "\"\"",
        "\"\\u0000\\\"\\\\\"",
        "[]",
        "{}",
        "[[],{}]",
        "false",
        "{\"\":{\"ş\":[\"\\r\\t\"]}}",
        "\u{20}\t\r\n1\n",
    ] {
        let kanonik = json_yaz(&json_coz(belge).unwrap());
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&kanonik).unwrap(),
            serde_json::from_str::<serde_json::Value>(belge).unwrap()
        );
    }
}

#[test]
fn json_yinelenen_alan_her_derinlikte_ve_kacisli_yazimda_reddedilir() {
    for belge in [
        "{\"a\":1,\"a\":2}",
        "[{\"x\":{\"a\":1,\"\\u0061\":2}}]",
        "{\"a\":1,\"b\":{\"c\":0,\"c\":0}}",
    ] {
        assert_eq!(tur(belge), "yinelenen_alan");
    }
    assert_eq!(json_coz("{\"a\":1,\"a\":2}").unwrap_err().konum, Some(7));
}

#[test]
fn json_boyut_derinlik_ve_dugum_siniri_tam_esikte_uygulanir() {
    let dizi = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
    assert!(json_coz(&dizi(AZAMI_JSON_DERINLIGI)).is_ok());
    assert_eq!(tur(&dizi(AZAMI_JSON_DERINLIGI + 1)), "derinlik_aşımı");
    assert_eq!(tur(&"[".repeat(500_000)), "derinlik_aşımı");

    let metin = |n: usize| format!("\"{}\"", "a".repeat(n - 2));
    assert!(json_coz(&metin(AZAMI_JSON_BAYTI)).is_ok());
    assert_eq!(tur(&metin(AZAMI_JSON_BAYTI + 1)), "boyut_aşımı");

    // Kök dizi de bir düğümdür.
    let sifirlar = |n: usize| format!("[{}]", vec!["0"; n].join(","));
    assert!(json_coz(&sifirlar(AZAMI_JSON_DUGUMU - 1)).is_ok());
    assert_eq!(tur(&sifirlar(AZAMI_JSON_DUGUMU)), "düğüm_aşımı");
}

#[test]
fn json_sayilari_kayipsiz_ve_sinirli_cevrilir() {
    assert_eq!(json_tam_sayisi("9223372036854775807"), Ok(i64::MAX));
    assert_eq!(json_tam_sayisi("-9223372036854775808"), Ok(i64::MIN));
    assert_eq!(
        json_tam_sayisi("9223372036854775808").unwrap_err().tur,
        "aralık"
    );
    assert_eq!(json_tam_sayisi("1.0").unwrap_err().tur, "tür_uyuşmazlığı");
    for (yazim, govde, olcek) in [
        ("-0.10", "-010", 2),
        ("1.5e3", "1500", 0),
        ("12e-3", "12", 3),
        ("7", "7", 0),
    ] {
        assert_eq!(json_ondalik_parcalari(yazim), Ok((govde.into(), olcek)));
    }
    for yazim in ["1e129", "1e-129", "1e99999999999", &"9".repeat(129)] {
        assert_eq!(json_ondalik_parcalari(yazim).unwrap_err().tur, "aralık");
    }
}

#[test]
fn json_hatasi_belge_icerigini_tasimaz() {
    let hata = json_coz("{\"parola\":\"gizli-deger\" x").unwrap_err();
    assert!(!hata.mesaj.contains("gizli") && !hata.mesaj.contains("parola"));
    assert!(hata.konum.is_some());
}
