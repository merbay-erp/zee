use super::*;
use crate::kodlama::{base64_kodla, qp_coz};

#[test]
fn qp_bellekte_lf_ve_crlf_satir_sonunu_korur() {
    let coz = |g: &str| qp_coz_kipli(g, 1024, true);
    assert_eq!(coz("a=3D1  \nb=\nc").unwrap(), b"a=1\nbc");
    assert_eq!(coz("a\r\nb=\r\nc\r\n").unwrap(), b"a\r\nbc\r\n");
    // Karışık satır sonları girdideki biçimiyle kalır.
    assert_eq!(coz("a\nb\r\nc").unwrap(), b"a\nb\r\nc");
    let hata = coz("a\rb").unwrap_err();
    assert_eq!((hata.tur, hata.konum), ("satır_sonu", Some(1)));
    // Dosya kipi (K-389) değişmedi: çıplak LF ret.
    assert_eq!(qp_coz("a\nb", 64).unwrap_err().tur, "satır_sonu");
}

#[test]
fn tek_bayt_kumeleri_turkce_konumlari_ve_c1_tablosu() {
    let baytlar = vec![0xD0, 0xDD, 0xDE, 0xF0, 0xFD, 0xFE, 0xE7, 0xFC];
    let coz = |k| karakter_kumesiyle_coz(baytlar.clone(), k, 1024).unwrap();
    assert_eq!(coz(KarakterKumesi::Latin1), "ÐÝÞðýþçü");
    assert_eq!(coz(KarakterKumesi::Latin5), "ĞİŞğışçü");
    assert_eq!(coz(KarakterKumesi::Cp1254), "ĞİŞğışçü");
    let c1: Vec<u8> = (0x80..=0x9F).collect();
    let cp = karakter_kumesiyle_coz(c1.clone(), KarakterKumesi::Cp1254, 1024).unwrap();
    assert!(cp.starts_with("€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ"));
    assert!(cp.ends_with("œ\u{9d}\u{9e}Ÿ"));
    let l5 = karakter_kumesiyle_coz(c1, KarakterKumesi::Latin5, 1024).unwrap();
    assert_eq!(l5.chars().next(), Some('\u{80}'));
    // Her bayt tek harf; 256 bayt 256 harf.
    let tum: Vec<u8> = (0..=255).collect();
    for k in [
        KarakterKumesi::Latin1,
        KarakterKumesi::Latin5,
        KarakterKumesi::Cp1254,
    ] {
        let m = karakter_kumesiyle_coz(tum.clone(), k, 1024).unwrap();
        assert_eq!(m.chars().count(), 256);
        assert!(!m.contains(char::REPLACEMENT_CHARACTER));
    }
}

#[test]
fn karakter_kumesi_cikti_siniri_ayirmadan_once() {
    // 0xE7 Latin-1'de 2 UTF-8 bayttır: 4 bayt → 8 bayt.
    let b = vec![0xE7; 4];
    assert_eq!(
        karakter_kumesiyle_coz(b.clone(), KarakterKumesi::Latin1, 8)
            .unwrap()
            .len(),
        8
    );
    let hata = karakter_kumesiyle_coz(b, KarakterKumesi::Latin1, 7).unwrap_err();
    assert_eq!(hata.tur, "boyut_aşımı");
    let hata = karakter_kumesiyle_coz(vec![b'a', 0xC3], KarakterKumesi::Utf8, 8).unwrap_err();
    assert_eq!((hata.tur, hata.konum), ("utf8", Some(1)));
}

#[test]
fn mime_govdesi_base64_satirli_ve_qp_kumeyle() {
    let ham = "Ödeme bilgisi değişti — IBAN".repeat(20);
    let kod = base64_kodla(ham.as_bytes());
    let satirli: String = kod
        .as_bytes()
        .chunks(76)
        .map(|s| format!("{}\n", std::str::from_utf8(s).unwrap()))
        .collect();
    let coz = |g: &str, a, k| mime_govdesini_coz(g, a, k, 1 << 20);
    assert_eq!(
        coz(&satirli, AktarimKodlamasi::MimeBase64, KarakterKumesi::Utf8).unwrap(),
        ham
    );
    assert_eq!(
        coz(
            "=DEeker=FD=0D",
            AktarimKodlamasi::QuotedPrintable,
            KarakterKumesi::Latin5
        )
        .unwrap(),
        "Şekerı\r"
    );
    assert_eq!(
        coz(
            "=80 fiyat",
            AktarimKodlamasi::QuotedPrintable,
            KarakterKumesi::Cp1254
        )
        .unwrap(),
        "€ fiyat"
    );
    let hata = coz(
        "=C3=28",
        AktarimKodlamasi::QuotedPrintable,
        KarakterKumesi::Utf8,
    )
    .unwrap_err();
    assert_eq!((hata.tur, hata.konum), ("utf8", Some(0)));
    assert_eq!(
        coz("Zg=", AktarimKodlamasi::MimeBase64, KarakterKumesi::Utf8)
            .unwrap_err()
            .tur,
        "uzunluk"
    );
    assert_eq!(
        coz("", AktarimKodlamasi::QuotedPrintable, KarakterKumesi::Utf8).unwrap(),
        ""
    );
}

#[test]
fn qp_kodlama_kurallari_ve_gidis_donus() {
    assert_eq!(qp_kodla(""), "");
    assert_eq!(qp_kodla("a=b"), "a=3Db");
    assert_eq!(qp_kodla("çay \nson\t"), "=C3=A7ay=20\nson=09");
    assert_eq!(qp_kodla("a\r\nb\nc\rd"), "a\r\nb\r\nc=0Dd");
    let uzun = "x".repeat(80);
    let kod = qp_kodla(&uzun);
    assert_eq!(kod, format!("{}=\n{}", "x".repeat(75), "x".repeat(5)));
    // `=XY` yumuşak satır sonunda bölünmez.
    let kod = qp_kodla(&format!("{}ç", "x".repeat(73)));
    assert_eq!(kod, format!("{}=\n=C3=A7", "x".repeat(73)));
    for metin in [
        "Merhaba dünya =\n  girintili  \nson satır \t",
        "😀 emoji ve \u{0} NUL\r\nCRLF satırı ",
        &"ğüşiöç ".repeat(200),
    ] {
        let kod = qp_kodla(metin);
        assert_eq!(kod.len(), qp_kodla_boyu(metin));
        assert!(kod
            .split('\n')
            .all(|s| s.trim_end_matches('\r').len() <= 76));
        let geri = mime_govdesini_coz(
            &kod,
            AktarimKodlamasi::QuotedPrintable,
            KarakterKumesi::Utf8,
            1 << 20,
        )
        .unwrap();
        let beklenen = if metin.contains("\r\n") {
            metin.replace("\r\n", "\n").replace('\n', "\r\n")
        } else {
            metin.to_string()
        };
        assert_eq!(geri, beklenen);
    }
}
