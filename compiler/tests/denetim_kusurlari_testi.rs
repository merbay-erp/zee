//! K-581, K-582, K-589 ve K-590: denetimden geçen programın çalışırken söz verdiği davranış.

use dil::{kaynagi_calistir, kaynagi_derle};

fn kod(kaynak: &str) -> String {
    kaynagi_derle(kaynak).expect_err("tanı").kod.to_string()
}

#[test]
fn cikarimli_ondalik_parametre_genisler() {
    for (kaynak, beklenen) in [
        (
            "işlem ikile\n    sayıyı al\n    sayı döndür\n\n1 için ikile yaz\n1,5 için ikile yaz\n",
            ["1,0", "1,5"],
        ),
        (
            "işlem ikile\n    sayıyı al\n    sayı döndür\n\n1,5 için ikile yaz\n1 için ikile yaz\n",
            ["1,5", "1,0"],
        ),
    ] {
        assert_eq!(kaynagi_calistir(kaynak).expect("çalışmalı"), beklenen);
    }
}

const BUL: &str = "işlem bul\n    sayıyı al\n    sayı 0 a eşitse\n        0 döndür\n\n";

#[test]
fn degersiz_biten_yol_yalniz_degeri_beklenince_c036dir() {
    let calisir = format!("{BUL}5 için bul\nx 0 için bul olsun\nx yaz\n");
    assert_eq!(kaynagi_calistir(&calisir).expect("çalışmalı"), ["0"]);
    let tani = kaynagi_calistir(&format!("{BUL}x 5 için bul olsun\n")).expect_err("C036");
    assert_eq!((tani.kod.to_string().as_str(), tani.satir), ("C036", 6));
    assert!(tani.mesaj.contains("\"bul\""), "{}", tani.mesaj);
}

#[test]
fn sabite_artirma_t006dir() {
    for kaynak in ["0 1 artır\n", "0 1 azalt\n", "1,5 1 artır\n"] {
        assert_eq!(kod(kaynak), "T006", "{kaynak}");
    }
}

#[test]
fn testte_ham_govde_t062dir() {
    assert_eq!(
        kod("test \"a\"\n    gövde isteğin ham gövdesi olsun\n    gövde yaz\n"),
        "T062"
    );
}

#[test]
fn dongu_adi_distaki_adin_turunu_degistiremez() {
    let sayilar = "sayılar 1, 2 listesi olsun\n";
    for (kaynak, satir) in [
        (
            format!("öğe \"a\" olsun\n{sayilar}sayılardaki her öğe için\n    öğe yaz\n"),
            3,
        ),
        (
            format!("sayı \"a\" olsun\n{sayilar}her sayı için\n    sayı yaz\n"),
            3,
        ),
        (
            "sayı \"a\" olsun\n1 den 3 e kadar her sayı için\n    sayı yaz\n".to_string(),
            2,
        ),
        (
            format!(
                "öğe \"a\" olsun\n{sayilar}öğe \"b\" ye eşitse\n    \
                 sayılardaki her öğe için\n        öğe yaz\n"
            ),
            4,
        ),
    ] {
        let tani = kaynagi_derle(&kaynak).expect_err("T002");
        assert_eq!(
            (tani.kod.to_string().as_str(), tani.satir),
            ("T002", satir),
            "{kaynak}"
        );
        assert!(tani.mesaj.contains("döngü"), "{}", tani.mesaj);
    }
}

#[test]
fn soru_yaniti_distaki_adin_turunu_degistiremez() {
    let kaynak = "yanıt 5 olsun\nyanıt 9 a eşitse\n    \"Adın?\" diye sor\nyanıt yaz\n";
    let tani = kaynagi_derle(kaynak).expect_err("T002");
    assert_eq!((tani.kod.to_string().as_str(), tani.satir), ("T002", 3));
    kaynagi_derle("yanıt \"\" olsun\n\"Adın?\" diye sor\n\"Kentin?\" diye sor\nyanıt yaz\n")
        .expect("Metin yanıt güncellenir");
}

#[test]
fn ayni_turdeki_dis_ad_dongude_guncellenir() {
    let kaynak = "öğe 7 olsun\nsayılar 1, 2 listesi olsun\nsayılardaki her öğe için\n    \
                  öğe yaz\nöğe yaz\n";
    assert_eq!(
        kaynagi_calistir(kaynak).expect("çalışmalı"),
        ["1", "2", "2"]
    );
    // Döngüyle ölen ad, başka türde yeniden kullanılabilir.
    let kaynak = "sayılar 1, 2 listesi olsun\nadlar \"a\" listesi olsun\n\
                  sayılardaki her öğe için\n    öğe yaz\nadlardaki her öğe için\n    öğe yaz\n";
    assert_eq!(
        kaynagi_calistir(kaynak).expect("çalışmalı"),
        ["1", "2", "a"]
    );
}

#[test]
fn rota_adresi_ve_dinleyici_adi_dogrudan_yazilir() {
    let yanit = "\"tamam\" yanıtını gönder";
    for (olay, govde) in [
        ("GET adres adresine istek geldiğinde", yanit),
        ("GET adres önekli adrese istek geldiğinde", yanit),
        (
            "adres dinleyicisinde bağlantı geldiğinde",
            "bağlantıyı kapat",
        ),
        ("adres dinleyicisinde datagram geldiğinde", "\"geldi\" yaz"),
    ] {
        let adla = format!("adres \"/a\" olsun\n{olay}\n    {govde}\n");
        let tani = kaynagi_derle(&adla).expect_err("T034");
        assert_eq!(
            (tani.kod.to_string().as_str(), tani.satir),
            ("T034", 2),
            "{adla}: {}",
            tani.mesaj
        );
        let dogrudan = format!("{}\n    {govde}\n", olay.replace("adres ", "\"/a\" "));
        kaynagi_derle(&dogrudan).expect("doğrudan yazılan adres");
    }
}
