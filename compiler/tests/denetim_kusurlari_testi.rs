//! K-581 ve K-582: denetimden geçen programın çalışırken söz verdiği davranış.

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
