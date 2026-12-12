//! K-459 (RFC-0050 Dilim A ve B, ADR-185/186): `Baytlar` değer türü. Değişmez ve
//! dönüşümler, içeriği göstermeyen değer metni, katı onaltılık/base64/UTF-8
//! çözümü (C032 `tür` + `konum`, girdiyi taşımayan mesaj), tür yönlü `ile`
//! birleştirmesi, değer semantiği, 16 MiB tavanı ve saflık (IO izi yok).

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    calistir_girdiyle(kaynak, Vec::new())
}

fn calistir_girdiyle(kaynak: &str, girdiler: Vec<String>) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-459 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(girdiler);
    yorumlayici::calistir_io(&program, &mut io).expect("K-459 programı çalışmalı");
    io.cikti
}

/// Girdiden gelen metni verilen kalıpla çözer; başarıda onaltılık karşılığı,
/// başarısızlıkta C032 kodu ve verisini yazar.
fn coz(kalip: &str, kod: &str) -> String {
    let kaynak = format!(
        "\"kod?\" diye sor\nkod yanıt olsun\nsonuç kodun {kalip} baytlarını almayı dene olsun\nsonuç başarılıysa\n    paket sonucun değeri olsun\n    paketin onaltılık karşılığı yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    hatanın verisi yaz\n"
    );
    calistir_girdiyle(&kaynak, vec![kod.into()])[1..].join("|")
}

#[test]
fn degismez_ve_temel_ozellikler() {
    let cikti = calistir(
        "paket \"0a FF 00\" onaltılık baytları olsun\npaketin bayt sayısı yaz\npaketin onaltılık karşılığı yaz\npaketin base64 karşılığı yaz\nboşluk boş baytlar olsun\nboşluğun bayt sayısı yaz\nboşluğun onaltılık karşılığı yaz\nbitişik \"0aff00\" onaltılık baytları olsun\nbitişik pakete eşitse\n    \"eşit\" yaz\nbitişik boşluğa eşit değilse\n    \"farklı\" yaz\n",
    );
    assert_eq!(cikti, ["3", "0aff00", "Cv8A", "0", "", "eşit", "farklı"]);
}

#[test]
fn deger_metni_icerigi_gostermez() {
    // Anahtar/belirteç kazara günlüğe düşmesin: `yaz`, `metni` ve karışık
    // `ile` zinciri yalnız boyu gösterir.
    let cikti = calistir(
        "anahtar \"de ad be ef\" onaltılık baytları olsun\nanahtar yaz\nanahtarın metni yaz\n\"anahtar: \" ile anahtar yaz\nanahtar ile \" son\" yaz\n",
    );
    assert_eq!(
        cikti,
        ["<4 bayt>", "<4 bayt>", "anahtar: <4 bayt>", "<4 bayt> son"]
    );
    assert!(!cikti.join("").contains("dead"));
}

#[test]
fn utf8_gidis_donusu_ve_kati_cozum() {
    let cikti = calistir(
        "selam \"şey 😀\" olsun\nham selamın utf8 baytları olsun\nhamın bayt sayısı yaz\nhamın onaltılık karşılığı yaz\ngeri hamın utf8 metnini almayı dene olsun\ngeri başarılıysa\n    gerinin değeri yaz\nboşluk \"\" olsun\nboşluğun utf8 baytları yaz\n",
    );
    assert_eq!(cikti, ["9", "c59f657920f09f9880", "şey 😀", "<0 bayt>"]);
    // Onarım yok: ilk geçersiz baytın konumu; NUL ve BOM geçerlidir.
    for (onaltilik, beklenen) in [
        ("ff", "C032|tür: utf8, konum: 0"),
        ("61 62 c3", "C032|tür: utf8, konum: 2"),
        ("61 ed a0 80", "C032|tür: utf8, konum: 1"),
        ("c0 af", "C032|tür: utf8, konum: 0"),
        ("00 ef bb bf 61", "tamam"),
    ] {
        let kaynak = format!(
            "paket \"{onaltilik}\" onaltılık baytları olsun\nsonuç paketin utf8 metnini almayı dene olsun\nsonuç başarılıysa\n    \"tamam\" yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    hatanın verisi yaz\n"
        );
        assert_eq!(calistir(&kaynak).join("|"), beklenen, "{onaltilik}");
    }
}

#[test]
fn onaltilik_cozum_kati_ve_konumlu() {
    assert_eq!(coz("onaltılık", "00ff7F"), "00ff7f");
    assert_eq!(coz("onaltılık", "00 ff 7f"), "00ff7f");
    assert_eq!(coz("onaltılık", ""), "");
    for (kod, konum) in [
        ("0", 0),
        ("000", 2),
        ("0g", 1),
        ("0x00", 1),
        ("00  11", 3),
        ("00 ", 2),
        (" 00", 0),
        ("00-11", 2),
        ("şş", 0),
    ] {
        assert_eq!(
            coz("onaltılık", kod),
            format!("C032|tür: biçim, konum: {konum}"),
            "{kod:?}"
        );
    }
}

#[test]
fn base64_ikili_icerigi_bozmadan_cozer() {
    // K-402 `base64 çözümünü` UTF-8 ister; `base64 baytlarını` istemez.
    assert_eq!(coz("base64", "Cv8A"), "0aff00");
    assert_eq!(coz("base64", "/w=="), "ff");
    assert_eq!(coz("base64", ""), "");
    assert_eq!(coz("base64", "Cv8"), "C032|tür: uzunluk, konum: 3");
    assert!(coz("base64", "Cv 8A").starts_with("C032|tür: alfabe"));
    assert!(coz("base64", "/x==").starts_with("C032|tür: "));
    let cikti = calistir(
        "paket \"00 01 fe ff\" onaltılık baytları olsun\nkod paketin base64 karşılığı olsun\nkod yaz\ngeri kodun base64 baytlarını almayı dene olsun\ngeri başarılıysa\n    aynı gerinin değeri olsun\n    aynı pakete eşitse\n        \"gidiş dönüş\" yaz\n",
    );
    assert_eq!(cikti, ["AAH+/w==", "gidiş dönüş"]);
}

#[test]
fn hata_girdiyi_tasimaz() {
    let gizli = "c0ffee-gizli-zz";
    let kaynak = "\"kod?\" diye sor\nkod yanıt olsun\nsonuç kodun onaltılık baytlarını almayı dene olsun\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın mesajı yaz\n    hatanın verisi yaz\n    sonuç yaz\n";
    let hepsi = calistir_girdiyle(kaynak, vec![gizli.into()])[1..].join("\n");
    assert!(hepsi.contains("tür: biçim"), "{hepsi}");
    assert!(
        !hepsi.contains("c0ffee") && !hepsi.contains("gizli"),
        "{hepsi}"
    );
}

#[test]
fn ile_zinciri_tur_yonlu_ve_deger_semantikli() {
    let cikti = calistir(
        "baş \"01 02\" onaltılık baytları olsun\nson \"03\" onaltılık baytları olsun\ntüm baş ile son ile baş olsun\ntümün onaltılık karşılığı yaz\nkopya baş olsun\nkopya kopya ile son olsun\nkopyanın onaltılık karşılığı yaz\nbaşın onaltılık karşılığı yaz\nboşluk boş baytlar olsun\nyalın boşluk ile baş olsun\nyalın başa eşitse\n    \"boş etkisiz\" yaz\n",
    );
    assert_eq!(cikti, ["0102030102", "010203", "0102", "boş etkisiz"]);
    // İşlem parametresi ve dönüşü kopyadır; çağıranın değeri değişmez.
    let cikti = calistir(
        "işlem çift yap\n    paketi al\n\n    paket paket ile paket olsun\n    paket döndür\n\nasıl \"aa\" onaltılık baytları olsun\niki asıl için çift yap olsun\nikinin onaltılık karşılığı yaz\naslın onaltılık karşılığı yaz\n",
    );
    assert_eq!(cikti, ["aaaa", "aa"]);
}

#[test]
fn on_alti_mib_tavani_ayirmadan_once() {
    // 8 MiB + 1 baytlık iki parçanın birleşimi tavanı aşar: C024.
    let yarim = 8 * 1024 * 1024 + 1;
    let kaynak = "\"metin?\" diye sor\nmetin yanıt olsun\nyarım metnin utf8 baytları olsun\nyarımın bayt sayısı yaz\ntüm yarım ile yarım olsun\n\"ulaşılmaz\" yaz\n";
    let program = kaynagi_derle(kaynak).unwrap();
    let mut io = ToplayanIo::yeni(vec!["a".repeat(yarim)]);
    let hata = yorumlayici::calistir_io(&program, &mut io).unwrap_err();
    assert_eq!(hata.kod, "C024", "{hata:?}");
    assert_eq!(io.cikti.last().unwrap(), &yarim.to_string());
    // Tam 16 MiB geçerlidir.
    let tam = "\"metin?\" diye sor\nmetin yanıt olsun\nyarım metnin utf8 baytları olsun\ntüm yarım ile yarım olsun\ntümün bayt sayısı yaz\n";
    let cikti = calistir_girdiyle(tam, vec!["a".repeat(8 * 1024 * 1024)]);
    assert_eq!(cikti.last().unwrap(), &(16 * 1024 * 1024).to_string());
}

#[test]
fn derleme_tanilari() {
    for (kaynak, kod) in [
        // Bozuk ya da değişmez olmayan onaltılık değişmez.
        ("paket \"0g\" onaltılık baytları olsun\n", "S015"),
        ("paket \"0\" onaltılık baytları olsun\n", "S015"),
        ("paket \"00  11\" onaltılık baytları olsun\n", "S015"),
        (
            "kod \"00\" olsun\npaket kodun onaltılık baytları olsun\n",
            "S015",
        ),
        // Tür hataları.
        ("sayı 5 olsun\nsayının bayt sayısı yaz\n", "T014"),
        ("sayı 5 olsun\nsayının utf8 baytları yaz\n", "T014"),
        (
            "metin \"a\" olsun\nmetnin onaltılık karşılığı yaz\n",
            "T014",
        ),
        (
            "metin \"a\" olsun\nsonuç metnin utf8 metnini almayı dene olsun\n",
            "T014",
        ),
        (
            "paket boş baytlar olsun\nsonuç paketin onaltılık baytlarını almayı dene olsun\n",
            "T014",
        ),
        ("paket boş baytlar olsun\npaketin uzunluğu yaz\n", "T014"),
        ("paket boş baytlar olsun\npaketin json metni yaz\n", "T014"),
        (
            "paket boş baytlar olsun\npaket \"00\" a eşitse\n    \"x\" yaz\n",
            "T001",
        ),
        (
            "paket boş baytlar olsun\npaket 3 ten büyükse\n    \"x\" yaz\n",
            "T001",
        ),
        (
            "paket boş baytlar olsun\nliste boş liste olsun\nlisteye paket ekle\n",
            "T011",
        ),
        (
            "paket boş baytlar olsun\nsözlük boş sözlük olsun\nsözlüğün \"a\" değeri paket olsun\n",
            "T021",
        ),
        (
            "paket boş baytlar olsun\nliste paket, paket listesi olsun\n",
            "T011",
        ),
        (
            "paket boş baytlar olsun\npakete göre\n    1 ise\n        \"a\" yaz\n",
            "T026",
        ),
        ("yapı Çerçeve\n    gövde Baytlar\n\nçerçeve yeni Çerçeve olsun\n", "T027"),
        (
            "işlem say\n    paketleri Baytlar listesi olarak al\n    TamSayı döndürür\n\n    1 döndür\n\n\"x\" yaz\n",
            "T038",
        ),
        (
            "işlem boyu ver\n    paketi Baytlar olarak al\n    TamSayı döndürür\n\n    paketin bayt sayısı döndür\n\n\"0011\" için boyu ver yaz\n",
            "T017",
        ),
        // Değer metni içeriği göstermediğinden dosyaya yazım reddedilir.
        (
            "paket boş baytlar olsun\n\"çıktı.bin\" dosyasına paket yaz\n",
            "T025",
        ),
    ] {
        let hata = kaynagi_derle(kaynak).expect_err(kaynak);
        assert_eq!(hata.kod, kod, "{kaynak}: {hata:?}");
    }
    let hata =
        kaynagi_derle("kod \"00\" olsun\npaket kodun onaltılık baytları olsun\n").unwrap_err();
    assert!(hata
        .oneri
        .as_deref()
        .unwrap_or("")
        .contains("baytlarını almayı dene"));
}

#[test]
fn saf_yetkinliksiz_ve_iz_olay_yazmaz() {
    let saf = "paket \"0a ff\" onaltılık baytları olsun\nmetin \"ğ\" olsun\ntüm paket ile metnin utf8 baytları olsun\ntümün onaltılık karşılığı yaz\nkod tümün base64 karşılığı olsun\nçözüm kodun base64 baytlarını almayı dene olsun\nçözüm başarılıysa\n    çözümün değeri yaz\n";
    let sabit = "\"0affc49f\" yaz\n\"<4 bayt>\" yaz\n";
    let iz = |kaynak: &str| {
        let program = kaynagi_derle(kaynak).unwrap();
        let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
        yorumlayici::calistir_io(&program, &mut kaydeden).unwrap();
        kaydeden.iz_metni().unwrap()
    };
    assert_eq!(iz(saf), iz(sabit), "saf dönüşüm IO izine olay yazmamalı");
}

#[test]
fn imzada_baytlar_sonuc_ve_secenek_tasir() {
    // Ürün J çerçeve çözümünün biçimi: tipli imza, `Baytlar sonucu` dönüşü.
    let cikti = calistir(
        "işlem çerçeveyi çöz\n    teli Metin olarak al\n    Baytlar sonucu döndürür\n\n    sonuç telin onaltılık baytlarını almayı dene olsun\n    sonuç başarılıysa\n        paket sonucun değeri olsun\n        boy paketin bayt sayısı olsun\n        boy 2 den küçükse\n            \"kisa\" hatasını döndür\n        paketi döndür\n    \"hane\" hatasını döndür\n\nişlem belki ver\n    sayıyı TamSayı olarak al\n    Baytlar seçeneği döndürür\n\n    sayı 1 e eşitse\n        \"0a\" onaltılık baytları döndür\n    yok döndür\n\nteller \"0aff\", \"0a\", \"zz\" listesi olsun\nher tel için\n    sonuç tel için çerçeveyi çöz olsun\n    sonuç başarılıysa\n        paket sonucun değeri olsun\n        paketin bayt sayısı yaz\n    sonuç başarısızsa\n        hata sonucun hatası olsun\n        hatanın mesajı yaz\ndolu 1 için belki ver olsun\ndolu varsa\n    iç dolunun değeri olsun\n    için onaltılık karşılığı yaz\neksik 2 için belki ver olsun\neksik yoksa\n    \"yok\" yaz\n",
    );
    assert_eq!(cikti, ["2", "kisa", "hane", "0a", "yok"]);
}

const USTBILGI: &str = "paket \"7a7a00010020000000000005 0000ffff ffffffff 0000000a 00000003 aabbcc\" onaltılık baytları olsun\n";

fn oku(ifade: &str) -> String {
    calistir(&format!(
        "{USTBILGI}sonuç {ifade} olsun\nsonuç başarılıysa\n    değer sonucun değeri olsun\n    değer yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu ile \" \" ile hatanın verisi yaz\n"
    ))
    .join("|")
}

#[test]
fn konumlu_tamsayi_buyuk_uclu_okunur() {
    assert_eq!(oku("paketin 0 baytından u8 okumayı dene"), "122");
    assert_eq!(oku("paketin 2 baytından u16be okumayı dene"), "1");
    assert_eq!(oku("paketin 4 baytından u16be okumayı dene"), "32");
    assert_eq!(oku("paketin 12 baytından u32be okumayı dene"), "65535");
    // u32 üst sınırı negatife dönmez.
    assert_eq!(oku("paketin 16 baytından u32be okumayı dene"), "4294967295");
    // Son bayt tam sınırda okunur.
    assert_eq!(oku("paketin 30 baytından u8 okumayı dene"), "204");
}

#[test]
fn konumlu_dilim_kopyadir_ve_bos_olabilir() {
    let cikti = calistir(&format!(
        "{USTBILGI}yük paketin 28 baytından 3 baytını okumayı dene olsun\nyük başarılıysa\n    gövde yükün değeri olsun\n    gövdenin onaltılık karşılığı yaz\n    gövde yaz\nson paketin 31 baytından 0 baytını okumayı dene olsun\nson başarılıysa\n    boş sonun değeri olsun\n    boşun bayt sayısı yaz\npaketin bayt sayısı yaz\n"
    ));
    assert_eq!(cikti, ["aabbcc", "<3 bayt>", "0", "31"]);
}

#[test]
fn sinir_disi_okuma_sonuctur_panik_degil() {
    for (ifade, beklenen) in [
        (
            "paketin 28 baytından u32be okumayı dene",
            "C032 tür: eksik, konum: 28",
        ),
        (
            "paketin 31 baytından u8 okumayı dene",
            "C032 tür: eksik, konum: 31",
        ),
        (
            "paketin 99 baytından u8 okumayı dene",
            "C032 tür: eksik, konum: 31",
        ),
        (
            "paketin 30 baytından 2 baytını okumayı dene",
            "C032 tür: eksik, konum: 30",
        ),
        ("paketin -1 baytından u8 okumayı dene", "C032 tür: aralık"),
        (
            "paketin 0 baytından -1 baytını okumayı dene",
            "C032 tür: aralık",
        ),
        (
            "paketin 9223372036854775807 baytından 9223372036854775807 baytını okumayı dene",
            "C032 tür: eksik, konum: 31",
        ),
    ] {
        assert_eq!(oku(ifade), beklenen, "{ifade}");
    }
}

#[test]
fn konumlu_okuma_derleme_tanilari() {
    for (kaynak, kod) in [
        // Bilinmeyen biçim derlemede reddedilir.
        (
            "paket boş baytlar olsun\nx paketin 0 baytından u64be okumayı dene olsun\n",
            "S015",
        ),
        // Kaynak Baytlar olmalı.
        (
            "metin \"ab\" olsun\nx metnin 0 baytından u8 okumayı dene olsun\n",
            "T017",
        ),
        // Konum ve bayt sayısı TamSayı olmalı.
        (
            "paket boş baytlar olsun\nx paketin \"0\" baytından u8 okumayı dene olsun\n",
            "T017",
        ),
        (
            "paket boş baytlar olsun\nx paketin 0 baytından \"2\" baytını okumayı dene olsun\n",
            "T017",
        ),
    ] {
        let hata = kaynagi_derle(kaynak).expect_err(kaynak);
        assert_eq!(hata.kod, kod, "{kaynak}: {hata:?}");
    }
}
