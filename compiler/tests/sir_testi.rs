//! K-460 (RFC-0051 Dilim A): sır değeri. Anahtar malzemesi kapsayıcıya girmez,
//! metne dönmez, ize yazılmaz; içeriğe tek çıkış `ifşa edilmiş baytları`dır.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-460 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect("K-460 programı çalışmalı");
    io.cikti
}

fn derleme_kodu(kaynak: &str) -> String {
    kaynagi_derle(kaynak).expect_err("derleme hatası").kod
}

fn calisma_hatasi(kaynak: &str) -> dil::tani::Tani {
    let program = kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect_err("çalışma hatası")
}

const URET: &str = "anahtar 32 rastgele sır olsun\n";

#[test]
fn baytlardan_sirra_ve_bilincli_cikisla_geri() {
    let cikti = calistir(
        "paket \"00ff10\" onaltılık baytları olsun\ngizli paketin sırrı olsun\naçık gizlinin ifşa edilmiş baytları olsun\naçığın onaltılık karşılığı yaz\npaketin onaltılık karşılığı yaz\n",
    );
    // Kaynak Baytlar yerinde kalır; sır onun kopyasıdır.
    assert_eq!(cikti, ["00ff10", "00ff10"]);
}

#[test]
fn rastgele_sir_kriptografi_intrinsicine_iner() {
    use dil::agac::{Cumle, Ifade};
    use dil::intrinsic::{self, Yetkinlik, RASTGELE_SIR};
    let program = kaynagi_derle(URET).expect("derlenmeli");
    let Cumle::Olsun { deger, .. } = &program.cumleler[0] else {
        panic!("atama bekleniyordu")
    };
    let Ifade::Intrinsic { kimlik, argumanlar } = deger.turu() else {
        panic!("intrinsic bekleniyordu: {deger:?}")
    };
    assert_eq!(kimlik, RASTGELE_SIR);
    assert_eq!(argumanlar.len(), 1);
    assert_eq!(
        intrinsic::tanim(RASTGELE_SIR).expect("kayıt").yetkinlik,
        Yetkinlik::Kriptografi
    );
}

#[test]
fn rastgele_sir_boyu_dogru_ve_ardisik_degerler_farklidir() {
    let cikti = calistir(&format!(
        "{URET}öteki 32 rastgele sır olsun\nanahtar ötekine eşitse\n    \"aynı\" yaz\ndeğilse\n    \"farklı\" yaz\nkopya anahtar olsun\nkopya anahtara eşitse\n    \"kopya eşit\" yaz\naçık anahtarın ifşa edilmiş baytları olsun\naçığın bayt sayısı yaz\n"
    ));
    assert_eq!(cikti, ["farklı", "kopya eşit", "32"]);
}

#[test]
fn esitlik_icerige_ve_boya_bakar() {
    let cikti = calistir(
        "bir \"0102\" onaltılık baytları olsun\niki \"0103\" onaltılık baytları olsun\nkısa \"01\" onaltılık baytları olsun\nilk birin sırrı olsun\naynı birin sırrı olsun\nbaşka ikinin sırrı olsun\nkırpık kısanın sırrı olsun\nilk aynıya eşitse\n    \"eşit\" yaz\nilk başkaya eşitse\n    \"içerik farkı kaçtı\" yaz\nilk kırpığa eşitse\n    \"boy farkı kaçtı\" yaz\nilk başkaya eşit değilse\n    \"farklı\" yaz\n",
    );
    assert_eq!(cikti, ["eşit", "farklı"]);
}

#[test]
fn boy_siniri_calisma_hatasidir() {
    for kaynak in [
        "anahtar 0 rastgele sır olsun\n",
        "anahtar 256 rastgele sır olsun\n",
        "paket boş baytlar olsun\ngizli paketin sırrı olsun\n",
        "paket 256 rastgele bayt olsun\ngizli paketin sırrı olsun\n",
    ] {
        let hata = calisma_hatasi(kaynak);
        assert_eq!(hata.kod, "C028", "{kaynak}: {hata:?}");
        assert!(hata.mesaj.contains("1 ile 255"), "{}", hata.mesaj);
    }
    let cikti = calistir(
        "paket 255 rastgele bayt olsun\ngizli paketin sırrı olsun\nuzun 255 rastgele sır olsun\n\"oldu\" yaz\n",
    );
    assert_eq!(cikti, ["oldu"]);
}

#[test]
fn sir_yazilamaz_ve_metne_katilamaz() {
    for kaynak in [
        format!("{URET}anahtar yaz\n"),
        format!("{URET}satır \"anahtar: \" ile anahtar olsun\n"),
        format!("{URET}satır anahtar ile \" son\" olsun\n"),
    ] {
        let hata = kaynagi_derle(&kaynak).expect_err("sır metne çıkamaz");
        assert_eq!(hata.kod, "T071", "{kaynak}: {hata:?}");
        assert!(
            hata.oneri
                .as_deref()
                .is_some_and(|o| o.contains("ifşa edilmiş baytları")),
            "{hata:?}"
        );
    }
}

#[test]
fn sir_kapsayiciya_giremez() {
    // Liste öğesi, sonradan ekleme, liste/sözlük dönüşü ve yapı alanı. Sonuç
    // ve Seçenek taşıyıcısı Dilim B ile açıldı (`anlasma_testi`).
    assert_eq!(
        derleme_kodu(&format!("{URET}dizi anahtar listesi olsun\n")),
        "T011"
    );
    assert_eq!(
        derleme_kodu(&format!(
            "{URET}dizi boş liste olsun\ndiziye anahtar ekle\n"
        )),
        "T011"
    );
    for tur in ["Sır listesi", "Sır sözlüğü"] {
        assert_eq!(
            derleme_kodu(&format!(
                "işlem üret\n    {tur} döndürür\n\n    32 rastgele sır döndür\n"
            )),
            "T040",
            "{tur}"
        );
    }
    assert_eq!(derleme_kodu("yapı Kasa\n    anahtar Sır\n"), "T027");
}

#[test]
fn sir_baska_turle_karismaz() {
    // Baytlar ile eşitlik, büyüklük, bayt özellikleri ve `göre`.
    let bayt = "paket \"01\" onaltılık baytları olsun\n";
    assert_eq!(
        derleme_kodu(&format!(
            "{URET}{bayt}anahtar pakete eşitse\n    \"x\" yaz\n"
        )),
        "T001"
    );
    assert_eq!(
        derleme_kodu(&format!(
            "{URET}öteki 32 rastgele sır olsun\nanahtar ötekinden büyükse\n    \"x\" yaz\n"
        )),
        "T001"
    );
    for ozellik in [
        "bayt sayısı",
        "onaltılık karşılığı",
        "base64 karşılığı",
        "sha256 baytları",
        "sırrı",
    ] {
        assert_eq!(
            derleme_kodu(&format!("{URET}sonuç anahtarın {ozellik} olsun\n")),
            "T014",
            "{ozellik}"
        );
    }
    assert_eq!(
        derleme_kodu(&format!(
            "{bayt}sonuç paketin ifşa edilmiş baytları olsun\n"
        )),
        "T014"
    );
    assert_eq!(
        derleme_kodu("metin \"abc\" olsun\ngizli metnin sırrı olsun\n"),
        "T014"
    );
    assert_eq!(
        derleme_kodu(&format!(
            "{URET}anahtara göre\n    1 ise\n        \"a\" yaz\n"
        )),
        "T026"
    );
    assert_eq!(
        derleme_kodu("anahtar \"otuz\" rastgele sır olsun\n"),
        "T034"
    );
}

#[test]
fn sir_isleme_girer_ve_islemden_doner() {
    let cikti = calistir(
        "işlem anahtar üret\n    Sır döndürür\n\n    16 rastgele sır döndür\n\nişlem boy bul\n    girdiyi Sır olarak al\n    TamSayı döndürür\n\n    açık girdinin ifşa edilmiş baytları olsun\n    açığın bayt sayısı döndür\n\ngizli anahtar üret olsun\ngizli ile boy bul yaz\n",
    );
    assert_eq!(cikti, ["16"]);
}

#[test]
fn yetkinlik_kapaliyken_rastgele_sir_reddedilir_donusum_calisir() {
    use dil::yetkinlik::YetkinlikPolitikasi;
    use dil::yorumlayici::PolitikaliIo;
    let program = kaynagi_derle(URET).expect("derlenmeli");
    let mut io =
        PolitikaliIo::politikali(ToplayanIo::yeni(Vec::new()), YetkinlikPolitikasi::kapali());
    let hata = yorumlayici::calistir_io(&program, &mut io).expect_err("kapalı politika");
    assert_eq!(hata.kod, "C028", "{hata:?}");

    // Baytlar → Sır → Baytlar saftır: yetkinlik istemez.
    let saf = kaynagi_derle(
        "paket \"0a\" onaltılık baytları olsun\ngizli paketin sırrı olsun\naçık gizlinin ifşa edilmiş baytları olsun\naçığın bayt sayısı yaz\n",
    )
    .expect("derlenmeli");
    let mut io =
        PolitikaliIo::politikali(ToplayanIo::yeni(Vec::new()), YetkinlikPolitikasi::kapali());
    yorumlayici::calistir_io(&saf, &mut io).expect("saf dönüşüm");
}

#[test]
fn iz_sirrin_icerigini_tasimaz_ve_yeniden_oynatma_reddedilir() {
    use dil::yorumlayici::IzYenidenOynatici;
    let program = kaynagi_derle(&format!(
        "{URET}açık anahtarın ifşa edilmiş baytları olsun\naçığın onaltılık karşılığı yaz\n"
    ))
    .expect("derlenmeli");
    let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
    yorumlayici::calistir_io(&program, &mut kaydeden).expect("kayıt");
    let iz = kaydeden.iz_metni().expect("iz");
    assert!(iz.contains("rastgele_sir"), "{iz}");

    // Aynı hermetik koşunun ürettiği içerik izde hiçbir biçimde geçmez.
    let icerik = calistir(&format!(
        "{URET}açık anahtarın ifşa edilmiş baytları olsun\naçığın onaltılık karşılığı yaz\n"
    ))
    .remove(0);
    assert_eq!(icerik.len(), 64);
    let olay = iz
        .lines()
        .find(|satir| satir.contains("rastgele_sir"))
        .expect("olay satırı");
    assert!(!olay.contains(&icerik), "sır içeriği ize yazıldı: {olay}");
    assert!(!olay.contains(&icerik[..16]), "{olay}");

    // İz içeriği taşımadığı için koşu yeniden oynatılamaz; sessizce başka
    // bir değer üretmek yerine açık hatayla durur.
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz");
    let hata = yorumlayici::calistir_io(&program, &mut oynatici).expect_err("yeniden oynatılamaz");
    assert_eq!(hata.kod, "C028", "{hata:?}");
    assert!(hata.mesaj.contains("yeniden oynatılamaz"), "{}", hata.mesaj);
}
