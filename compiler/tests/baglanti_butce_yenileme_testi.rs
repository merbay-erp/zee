//! K-388 (ZM-F035, spec/12 §9, spec/24): bağlantı görevinde çalışma bütçesi
//! protokol birimi sınırında yenilenir. Sınır, girdi tüketen ya da süresini
//! dolduran her okuma dönüşüdür (başarı, `zaman_aşımı`, `satır_uzun`,
//! `satır_sonu`, `kodlama`, nokta bloğunda `boyut_aşımı`). Anında dönen
//! `kapandı` ve okumadan dönen `boyut_aşımı` sınır değildir; tek birimdeki
//! 64 MiB zarf aynen geçerlidir. K-393: birim içinde düşen değer iade edilir,
//! canlı birikim zarfı tüketir.

use dil::yorumlayici::{calistir_io_kodla, SahteBaglanti, ToplayanIo};

/// Her birim ~22 MiB canlı değer üretir ve bağlantı boyunca tutar
/// (`tutulan`). K-393'ten beri atılan değer zarfa iade edildiğinden yenileme
/// geçici çöple değil canlı birikimle sınanır: iki birim tek bütçeyle 64 MiB
/// zarfını aşar, birim başına yenilenen bütçeyle aşmaz (birim sınırını aşan
/// değer yeni zarfa yeniden sayılmaz — K-381 sınırı).
const CALKALA: &str = r#"
işlem çalkala
    adı al
    blok "0123456789" olsun
    7 kez tekrarla
        blok blok ile blok olsun
    parçalar boş liste olsun
    parçalara ad ekle
    17000 kez tekrarla
        parçalara blok ekle
    parçaları döndür
"#;

fn calistir(govde: &str, io: &mut ToplayanIo) {
    let kaynak = format!("{CALKALA}\n{govde}");
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    calistir_io_kodla(&program, io).expect("çalışmalı");
}

fn gunluk(io: &ToplayanIo) -> Vec<String> {
    io.baglanti.gunluk.iter().map(|(_, n)| n.clone()).collect()
}

fn c024_var(io: &ToplayanIo) -> bool {
    gunluk(io).iter().any(|n| n.starts_with("C024"))
}

#[test]
fn idle_yoklamasi_zaman_asiminda_butceyi_yeniler() {
    let mut io = ToplayanIo::yeni(Vec::new());
    let mut b = SahteBaglanti::satirlarla("imap_v4", "192.0.2.24", &["A1 IDLE"]);
    b.sessiz_kalir = true;
    io.baglanti.bekleyenler.push_back(b);
    calistir(
        r#"
"imap_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    ilk bağlantıdan satır okumayı dene olsun
    4 kez tekrarla
        yoklama bağlantıdan satır okumayı 1 saniye içinde dene olsun
        t "x" için çalkala olsun
        tutulana t ekle
    bağlantıya "A1 OK bitti" satırını yaz
"#,
        &mut io,
    );
    assert_eq!(gunluk(&io), Vec::<String>::new());
    assert_eq!(io.baglanti.baglantilar[0].giden, vec!["A1 OK bitti"]);
}

#[test]
fn girdi_tuketen_ret_birim_sinirdir() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti.ayar.satir_siniri = 64;
    let uzun = "u".repeat(200);
    let satirlar = [uzun.as_str(), uzun.as_str(), uzun.as_str(), "QUIT"];
    io.baglanti.bekleyenler.push_back(SahteBaglanti::satirlarla(
        "smtp_v4",
        "192.0.2.10",
        &satirlar,
    ));
    calistir(
        r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    açık doğru olsun
    açık olduğu sürece
        komut bağlantıdan satır okumayı dene olsun
        komut başarılıysa
            açık yanlış olsun
        değilse
            t "x" için çalkala olsun
            tutulana t ekle
            bağlantıya "500 uzun" satırını yaz
    bağlantıya "221 hoşça kal" satırını yaz
"#,
        &mut io,
    );
    assert_eq!(gunluk(&io), Vec::<String>::new());
    assert_eq!(
        io.baglanti.baglantilar[0].giden,
        vec!["500 uzun", "500 uzun", "500 uzun", "221 hoşça kal"]
    );
}

#[test]
fn cok_komutlu_oturum_basarili_okumada_yenilenir() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti.bekleyenler.push_back(SahteBaglanti::satirlarla(
        "smtp_v4",
        "192.0.2.10",
        &["NOOP", "NOOP", "NOOP", "NOOP"],
    ));
    calistir(
        r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    açık doğru olsun
    açık olduğu sürece
        komut bağlantıdan satır okumayı dene olsun
        komut başarılıysa
            t "x" için çalkala olsun
            tutulana t ekle
            bağlantıya "250 tamam" satırını yaz
        değilse
            açık yanlış olsun
"#,
        &mut io,
    );
    assert_eq!(gunluk(&io), Vec::<String>::new());
    assert_eq!(io.baglanti.baglantilar[0].giden.len(), 4);
}

#[test]
fn tek_birimde_zarf_asimi_yine_c024() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti.bekleyenler.push_back(SahteBaglanti::satirlarla(
        "smtp_v4",
        "192.0.2.10",
        &["DATA"],
    ));
    calistir(
        r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    komut bağlantıdan satır okumayı dene olsun
    3 kez tekrarla
        t "x" için çalkala olsun
        tutulana t ekle
    bağlantıya "250 tamam" satırını yaz
"#,
        &mut io,
    );
    assert!(c024_var(&io), "{:?}", gunluk(&io));
    assert!(io.baglanti.baglantilar[0].giden.is_empty());
    assert!(io.baglanti.baglantilar[0].kapandi);
}

#[test]
fn kapandi_donusu_butceyi_yenilemez() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti
        .bekleyenler
        .push_back(SahteBaglanti::satirlarla("smtp_v4", "192.0.2.10", &[]));
    calistir(
        r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    3 kez tekrarla
        komut bağlantıdan satır okumayı dene olsun
        t "x" için çalkala olsun
        tutulana t ekle
    bağlantıya "yanlış: kapandı döngüsü bitti" satırını yaz
"#,
        &mut io,
    );
    assert!(c024_var(&io), "{:?}", gunluk(&io));
    assert!(io.baglanti.baglantilar[0].giden.is_empty());
}

#[test]
fn okumadan_donen_boyut_asimi_butceyi_yenilemez() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti.ayar.blok_siniri = 1024;
    let mut b = SahteBaglanti::satirlarla("imap_v4", "192.0.2.24", &["A1 APPEND"]);
    b.sessiz_kalir = true;
    io.baglanti.bekleyenler.push_back(b);
    calistir(
        r#"
"imap_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    ilk bağlantıdan satır okumayı dene olsun
    3 kez tekrarla
        ek bağlantıdan 4096 baytı dosyaya almayı dene olsun
        t "x" için çalkala olsun
        tutulana t ekle
    bağlantıya "yanlış: boyut döngüsü bitti" satırını yaz
"#,
        &mut io,
    );
    assert!(c024_var(&io), "{:?}", gunluk(&io));
    assert!(io.baglanti.baglantilar[0].giden.is_empty());
}

/// Birim başına canlı veriyi büyüten oturum; `{okuma}` döngüden sonra okur.
/// Liste birimi ~22 MiB (`çalkala`), sözlük birimi 12 MiB metin değeri ekler.
fn buyuyen_oturum(okuma: &str, birim: usize) {
    let mut io = ToplayanIo::yeni(Vec::new());
    let komutlar = vec!["NOOP"; birim];
    io.baglanti.bekleyenler.push_back(SahteBaglanti::satirlarla(
        "smtp_v4",
        "192.0.2.10",
        &komutlar,
    ));
    calistir(
        &format!(
            r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    defter boş sözlük olsun
    sayaç 0 olsun
    açık doğru olsun
    açık olduğu sürece
        komut bağlantıdan satır okumayı dene olsun
        komut başarılıysa
            sayacı 1 artır
            anahtar "k" ile sayaç olsun
            {okuma_hazirligi}
            bağlantıya "250 tamam" satırını yaz
        değilse
            açık yanlış olsun
    boyut 0 olsun
    {okuma}
    bağlantıya "yanlış: okuma geçti" satırını yaz
"#,
            okuma_hazirligi = if okuma.contains("tutulan") {
                "t \"x\" için çalkala olsun\n            tutulana t ekle"
            } else {
                "m \"xxx\" olsun\n            22 kez tekrarla\n                m m ile m olsun\n            defterin anahtar değeri m olsun"
            },
        ),
        &mut io,
    );
    assert!(c024_var(&io), "{okuma}: {:?}", gunluk(&io));
    assert_eq!(io.baglanti.baglantilar[0].giden.len(), birim, "{okuma}");
}

/// Değişken okumasının yeniden ölçümü yalnız canlı her değeri sayan zarfta
/// atlanır. Birim yenilemesi canlı değeri yeni zarfa saymadığından birimler
/// arasında 64 MiB'ı geçen değer okunurken eskisi gibi C024 vermelidir:
/// düz değişken, sözlük değeri ve üyelik okuması aynı tanıyı korur.
#[test]
fn birimler_arasi_buyuyen_deger_okunurken_c024_korunur() {
    buyuyen_oturum("boyut tutulanın adedi olsun", 4);
    buyuyen_oturum("ilk defterin \"k1\" değeri olsun", 6);
    buyuyen_oturum("defterde \"k1\" varsa\n        boyut 1 olsun", 6);
}

fn c023_var(io: &ToplayanIo) -> bool {
    gunluk(io).iter().any(|n| n.starts_with("C023"))
}

fn yazan_oturum(govde: &str) -> ToplayanIo {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.baglanti.bekleyenler.push_back(SahteBaglanti::satirlarla(
        "imap_v4",
        "192.0.2.24",
        &["A1 FETCH"],
    ));
    calistir(govde, &mut io);
    io
}

/// Yanıt satırı başına ~20 sayaç artırımı: ileti başına alan derleyen
/// ürün döngüsünün yerini tutar. 600.000 satır tek birimin 10 M adımını aşar.
const YANIT_DONGUSU: &str = r#"
    sıra 0 olsun
    600000 kez tekrarla
        sırayı 1 artır
        sayaç 0 olsun
        20 kez tekrarla
            sayacı 1 artır
"#;

#[test]
fn buyuk_yanit_yazildikca_adim_payi_alir() {
    // K-471 (ürün H, ZM-AUD-16): tek komutun yanıtı 10 M adımdan pahalıdır;
    // yazılan bayt payı olmadan C023 ile ortasında kesilir.
    let govde = format!(
        "\n\"imap_v4\" dinleyicisinde bağlantı geldiğinde\n    komut bağlantıdan satır okumayı dene olsun{YANIT_DONGUSU}        bağlantıya \"* \" ile sıra ile \" FETCH (UID \" ile sıra ile \" FLAGS ())\" satırını yaz\n    bağlantıya \"A1 OK bitti\" satırını yaz\n"
    );
    let io = yazan_oturum(&govde);
    assert_eq!(gunluk(&io), Vec::<String>::new());
    let giden = &io.baglanti.baglantilar[0].giden;
    assert_eq!(giden.len(), 600_001);
    assert_eq!(giden[599_999], "* 600000 FETCH (UID 600000 FLAGS ())");
    assert_eq!(giden.last().map(String::as_str), Some("A1 OK bitti"));
}

#[test]
fn yazmayi_dene_bicimi_de_pay_alir() {
    let govde = format!(
        "\n\"imap_v4\" dinleyicisinde bağlantı geldiğinde\n    komut bağlantıdan satır okumayı dene olsun{YANIT_DONGUSU}        yazılan bağlantıya \"* \" ile sıra ile \" FETCH (UID \" ile sıra ile \" FLAGS ())\" parçasını yazmayı dene olsun\n    bağlantıya \"A1 OK bitti\" satırını yaz\n"
    );
    let io = yazan_oturum(&govde);
    assert_eq!(gunluk(&io), Vec::<String>::new());
}

#[test]
fn az_yazip_cok_hesaplayan_dongu_yine_c023() {
    // Pay yazılan bayta bağlıdır: satır başına 8 × 3 = 24 adım geri gelir,
    // döngü satır başına yüzlerce adım harcar.
    let io = yazan_oturum(
        r#"
"imap_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    1000000 kez tekrarla
        sayaç 0 olsun
        200 kez tekrarla
            sayacı 1 artır
        bağlantıya "x" satırını yaz
    bağlantıya "yanlış: döngü bitti" satırını yaz
"#,
    );
    assert!(c023_var(&io), "{:?}", gunluk(&io));
    assert!(io.baglanti.baglantilar[0].giden.len() < 1_000_000);
}

#[test]
fn bos_parca_yazan_dongu_pay_almaz() {
    let govde = format!(
        "\n\"imap_v4\" dinleyicisinde bağlantı geldiğinde\n    komut bağlantıdan satır okumayı dene olsun{YANIT_DONGUSU}        yazılan bağlantıya \"\" parçasını yazmayı dene olsun\n    bağlantıya \"yanlış: döngü bitti\" satırını yaz\n"
    );
    let io = yazan_oturum(&govde);
    assert!(c023_var(&io), "{:?}", gunluk(&io));
}

#[test]
fn ham_baytlar_bos_okuma_ve_yazma_butceyi_yenilemez() {
    let io = yazan_oturum(
        r#"
"imap_v4" dinleyicisinde bağlantı geldiğinde
    tutulan boş liste olsun
    paket boş baytlar olsun
    3 kez tekrarla
        sonuç bağlantıdan 0 baytı ham okumayı dene olsun
        gönderim bağlantıya paket baytlarını yazmayı dene olsun
        t "x" için çalkala olsun
        tutulana t ekle
    bağlantıya "yanlış: sıfır bayt bütçe yeniledi" satırını yaz
"#,
    );
    assert!(c024_var(&io), "{:?}", gunluk(&io));
    assert!(io.baglanti.baglantilar[0].ham_giden.is_empty());
}
