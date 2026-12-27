//! K-588 (RFC-0055 Dilim A, spec/32): Kayan32 ve Kayan64'ün kaynak yüzeyi.
//! Dört işlemin bit vektörleri `src/kayan.rs` birim testlerindedir.

fn ciktisi(kaynak: &str) -> Vec<String> {
    dil::kaynagi_calistir(kaynak).unwrap_or_else(|tani| panic!("{kaynak}\n{tani:?}"))
}

fn kodu(kaynak: &str) -> String {
    match dil::kaynagi_calistir(kaynak) {
        Ok(cikti) => panic!("hata bekleniyordu: {kaynak}\n{cikti:?}"),
        Err(tani) => tani.kod,
    }
}

fn dogru_mu(tanimlar: &str, kosul: &str) -> bool {
    let kaynak = format!("{tanimlar}{kosul}\n    \"doğru\" yaz\ndeğilse\n    \"yanlış\" yaz\n");
    ciktisi(&kaynak) == ["doğru"]
}

fn degeri(tanimlar: &str, ifade: &str) -> String {
    ciktisi(&format!("{tanimlar}sonuç {ifade} olsun\nsonuç yaz\n")).join("\n")
}

#[test]
fn sabitler_en_kisa_geri_donuslu_yazimla_basilir() {
    for (sabit, beklenen) in [
        ("kayan 3,14", "3,14"),
        ("kayan 3", "3,0"),
        ("kayan -5", "-5,0"),
        ("kayan -0,0", "-0,0"),
        ("kayan -0", "-0,0"),
        ("kayan 0,1", "0,1"),
        ("kayan32 0,1", "0,1"),
        ("kayan32 16777217", "16777216,0"),
        ("kayan sonsuz", "sonsuz"),
        ("kayan eksi sonsuz", "-sonsuz"),
        ("kayan sayı değil", "sayı değil"),
        ("kayan32 sayı değil", "sayı değil"),
    ] {
        assert_eq!(degeri("", sabit), beklenen, "{sabit}");
        assert_eq!(ciktisi(&format!("{sabit} yaz\n")), [beklenen], "{sabit}");
    }
}

#[test]
fn ondalik_kimligi_ve_ikilik_sonuc_ayri_kalir() {
    assert_eq!(degeri("", "0,1 ile 0,2 nin toplamı"), "0,3");
    assert_eq!(
        degeri("", "kayan 0,1 ile kayan 0,2 nin toplamı"),
        "0,30000000000000004"
    );
    // Kayan32 kendi genişliğinde yuvarlanır; sonuç 0,3 ile aynı bittir.
    assert_eq!(degeri("", "kayan32 0,1 ile kayan32 0,2 nin toplamı"), "0,3");
}

#[test]
fn tasma_ve_sifira_bolme_hata_degildir() {
    let tanim = "pay kayan 1 olsun\nartı kayan 0 olsun\neksi kayan -0,0 olsun\n";
    assert_eq!(degeri(tanim, "payın artıya bölümü"), "sonsuz");
    assert_eq!(degeri(tanim, "payın eksiye bölümü"), "-sonsuz");
    assert_eq!(degeri(tanim, "artının artıya bölümü"), "sayı değil");
}

#[test]
fn her_ortuk_donusum_yonu_reddedilir() {
    let degerler = [
        ("TamSayı", "1"),
        ("Ondalık", "1,5"),
        ("Kayan32", "kayan32 1,5"),
        ("Kayan64", "kayan 1,5"),
    ];
    for (hedef, hedef_degeri) in degerler {
        for (bulunan, bulunan_degeri) in degerler {
            if hedef == bulunan || !(hedef.starts_with('K') || bulunan.starts_with('K')) {
                continue;
            }
            let tanim = format!("hedef {hedef_degeri} olsun\nölçü {bulunan_degeri} olsun\n");
            for cumle in [
                "hedef ile ölçünün toplamı yaz",
                "hedef ile ölçünün farkı yaz",
                "hedef ile ölçünün çarpımı yaz",
                "hedefin ölçüye bölümü yaz",
                "hedef ölçüden büyükse\n    1 yaz",
                "hedef ölçüye eşitse\n    1 yaz",
                "hedef ölçü artır",
                "hedef ölçü azalt",
                "hedef ölçü olsun",
                "liste hedef, ölçü listesi olsun",
                "liste hedef listesi olsun\nlisteye ölçü ekle",
            ] {
                assert_eq!(
                    kodu(&format!("{tanim}{cumle}\n")),
                    "T072",
                    "{hedef} <- {bulunan}: {cumle}"
                );
            }
            let parametre = format!(
                "işlem göster\n    miktarı {hedef} olarak al\n    miktar yaz\nölçü {bulunan_degeri} olsun\nölçü ile göster\n"
            );
            assert_eq!(kodu(&parametre), "T072", "parametre {hedef} <- {bulunan}");
            let donus = format!(
                "işlem üret\n    {hedef} döndürür\n    {bulunan_degeri} döndür\nsonuç üret olsun\nsonuç yaz\n"
            );
            assert_eq!(kodu(&donus), "T072", "dönüş {hedef} <- {bulunan}");
            let alan = format!(
                "yapı Kutu\n    miktar {hedef}\nkutu yeni Kutu olsun\nkutunun miktarı {bulunan_degeri} olsun\n"
            );
            assert_eq!(kodu(&alan), "T072", "alan {hedef} <- {bulunan}");
        }
    }
}

#[test]
fn acik_donusumler_tek_yuvarlama_yapar() {
    let tanim =
        "tam 16777217 olsun\nonluk 0,1 olsun\ngeniş kayan 0,1 olsun\ndar kayan32 0,1 olsun\n";
    for (ifade, beklenen) in [
        ("tamın kayan32 yaklaşığı", "16777216,0"),
        ("tamın kayan64 yaklaşığı", "16777217,0"),
        ("onluğun kayan64 yaklaşığı", "0,1"),
        ("genişin kayan32 yaklaşığı", "0,1"),
        ("darın genişletilmişi", "0,10000000149011612"),
        ("genişin kısa ondalığı", "0,1"),
        (
            "genişin ondalığını almayı dene",
            "0,1000000000000000055511151231257827021181583404541015625",
        ),
        ("genişin tam kısmını almayı dene", "0"),
    ] {
        assert_eq!(degeri(tanim, ifade), beklenen, "{ifade}");
    }
}

#[test]
fn sonlu_olmayan_deger_ondaliga_ve_jsona_donusmez() {
    let hata = |deger: &str, kalip: &str| {
        ciktisi(&format!(
            "ölçü {deger} olsun\nsonuç ölçünün {kalip} almayı dene olsun\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n"
        ))
    };
    for deger in ["kayan sonsuz", "kayan32 eksi sonsuz", "kayan sayı değil"] {
        assert_eq!(hata(deger, "ondalığını"), ["C037"], "{deger}");
        assert_eq!(hata(deger, "tam kısmını"), ["C037"], "{deger}");
    }
    assert_eq!(hata("kayan 9300000000000000000,0", "tam kısmını"), ["C002"]);

    let sonsuz = "ölçü kayan sonsuz olsun\n";
    assert_eq!(
        kodu(&format!("{sonsuz}ölçünün kısa ondalığı yaz\n")),
        "C037"
    );
    assert_eq!(kodu(&format!("{sonsuz}ölçünün json metni yaz\n")), "C037");
    assert_eq!(
        kodu("liste kayan 1, kayan sayı değil listesi olsun\nlistenin json metni yaz\n"),
        "C037"
    );
    assert_eq!(
        ciktisi("liste kayan 1, kayan -2,5 listesi olsun\nlistenin json metni yaz\n"),
        ["[1.0,-2.5]"]
    );
}

#[test]
fn karsilastirma_ve_sorgular_ieee_kuralina_uyar() {
    let tanim = "boşluk kayan sayı değil olsun\nbirim kayan 1 olsun\nartı kayan 0,0 olsun\neksi kayan -0,0 olsun\n";
    for (kosul, beklenen) in [
        ("boşluk boşluğa eşitse", false),
        ("boşluk boşluğa eşit değilse", true),
        ("boşluk birimden büyükse", false),
        ("boşluk birimden küçükse", false),
        ("boşluk birimden büyük değilse", true),
        ("boşluk birim veya daha büyükse", false),
        ("boşluk birim veya daha küçükse", false),
        ("artı eksiye eşitse", true),
        ("boşluk sayı değilse", true),
        ("birim sayı değilse", false),
        ("birim sonluysa", true),
        ("boşluk sonluysa", false),
        ("boşluk sonlu değilse", true),
        ("eksinin işareti eksiyse", true),
        ("artının işareti eksiyse", false),
        ("boşluğun işareti eksiyse", false),
        ("birim sonluysa ve boşluk sayı değilse", true),
    ] {
        assert_eq!(dogru_mu(tanim, kosul), beklenen, "{kosul}");
    }
}

/// Bileşik eşitlik öğe öğe IEEE'dir; aynı ad olması kısa yol açmaz.
#[test]
fn sayi_degil_iceren_kap_kendine_esit_degildir() {
    let nan = "liste kayan 1, kayan sayı değil listesi olsun\nkopya liste olsun\n";
    assert!(!dogru_mu(nan, "liste listeye eşitse"));
    assert!(!dogru_mu(nan, "liste kopyaya eşitse"));
    let sifir = "liste kayan 0,0 listesi olsun\nkopya kayan -0,0 listesi olsun\n";
    assert!(dogru_mu(sifir, "liste kopyaya eşitse"));
}

#[test]
fn isaret_ve_buyukluk_islemleri() {
    let tanim = "borç kayan -2,5 olsun\nartı kayan 0,0 olsun\neksi kayan -0,0 olsun\nboşluk kayan sayı değil olsun\n";
    for (ifade, beklenen) in [
        ("borcun eksilisi", "2,5"),
        ("artının eksilisi", "-0,0"),
        ("borcun mutlak değeri", "2,5"),
        ("eksinin mutlak değeri", "0,0"),
        ("artı ile borcun küçüğü", "-2,5"),
        ("artı ile borcun büyüğü", "0,0"),
        ("artı ile eksinin küçüğü", "-0,0"),
        ("eksi ile artının büyüğü", "0,0"),
        ("artı ile boşluğun küçüğü", "sayı değil"),
        ("borç ile kayan 3 ün büyüğü", "3,0"),
    ] {
        assert_eq!(degeri(tanim, ifade), beklenen, "{ifade}");
    }
}

/// ADR-195: `kayan` ayrılmış sözcük değildir; bugünkü cümleler anlamını korur.
#[test]
fn bugunku_anlamlar_korunur() {
    assert_eq!(ciktisi("kayan 5 olsun\nkayan yaz\n"), ["5"]);
    assert!(dogru_mu("kayan 7 olsun\n", "kayan 5 ten büyükse"));
    assert!(dogru_mu(
        "sayı 5 olsun\nölçü 4 olsun\n",
        "ölçü sayı değilse"
    ));
    assert!(!dogru_mu(
        "sayı 5 olsun\nölçü 5 olsun\n",
        "ölçü sayı değilse"
    ));
    assert_eq!(
        ciktisi("yapı Kutu\n    kayan TamSayı\nkutu yeni Kutu olsun\nkutunun kayan 5 olsun\nkutunun kayan yaz\n"),
        ["5"]
    );
    assert_eq!(
        ciktisi("yapı Kutu\n    küçük Metin\nkutu yeni Kutu olsun\nkutunun küçüğü \"b\" olsun\nbaş \"a\" olsun\nbaş ile kutunun küçüğü yaz\n"),
        ["ab"]
    );
    assert_eq!(
        ciktisi("ölçüler boş sözlük olsun\nölçülerin \"m\" değeri 3 olsun\nmutlak \"m\" olsun\nölçülerin mutlak değeri yaz\n"),
        ["3"]
    );
}

/// Tamlayan ekine benzeyen ad (`yakın`) alan ataması sanılmaz.
#[test]
fn ekli_gorunen_ad_kayan_alabilir() {
    assert_eq!(ciktisi("yakın kayan 3,14 olsun\nyakın yaz\n"), ["3,14"]);
    assert_eq!(ciktisi("yakın kayan -0,0 olsun\nyakın yaz\n"), ["-0,0"]);
}

#[test]
fn iki_anlamli_sorgu_a002_verir() {
    let iki_kayan = "ölçü kayan 1 olsun\nsayı kayan 2 olsun\n";
    assert_eq!(
        kodu(&format!("{iki_kayan}ölçü sayı değilse\n    1 yaz\n")),
        "A002"
    );
    // Yazılı yüklem taşıyan karşılaştırma sorgu değildir.
    assert!(dogru_mu(iki_kayan, "ölçü sayıya eşit değilse"));
    // Başka türden `sayı` ikinci okuma doğurmaz.
    assert!(!dogru_mu(
        "ölçü kayan 1 olsun\nsayı 2 olsun\n",
        "ölçü sayı değilse"
    ));
}

#[test]
fn acik_red_kodlari() {
    for (kaynak, kod) in [
        (
            "sonuç kayan32 400000000000000000000000000000000000000,0 olsun\n",
            "T073",
        ),
        (
            "pay kayan 5 olsun\npayda kayan 3 olsun\nsonuç payın paydaya bölümünden kalanı olsun\n",
            "T008",
        ),
        ("sonuç 1 ile 2 nin küçüğü olsun\n", "T008"),
        (
            "ölçü kayan 1 olsun\nsonuç ölçünün genişletilmişi olsun\n",
            "T014",
        ),
        (
            "liste kayan 1, kayan 2 listesi olsun\nsonuç listenin sıralanmışı olsun\n",
            "T014",
        ),
        (
            "liste kayan 1, kayan 2 listesi olsun\nlisteden kayan 1 i sil\n",
            "T011",
        ),
        (
            "liste kayan 1, kayan 2 listesi olsun\nlistede kayan 1 varsa\n    1 yaz\n",
            "T021",
        ),
        (
            "defter boş sözlük olsun\ndefterin \"a\" değeri kayan 1 olsun\n",
            "T021",
        ),
        (
            "ölçü kayan 1 olsun\nölçüye göre\n    1 ise\n        1 yaz\n",
            "T026",
        ),
    ] {
        assert_eq!(kodu(kaynak), kod, "{kaynak}");
    }
}

/// spec/32: Kayan değer yapı alanı, `Seçenek` ve `Sonuç` değeri olabilir.
#[test]
fn kaplar_kayan_tasir() {
    assert_eq!(
        ciktisi("yapı Kutu\n    miktar Kayan32\nkutu yeni Kutu olsun\nkutunun miktarı yaz\nkutunun miktarı kayan32 0,1 olsun\nkutunun miktarı yaz\n"),
        ["0,0", "0,1"]
    );
    let ara = "işlem ara\n    anahtarı TamSayı olarak al\n    anahtar 1 e eşitse\n        kayan 1,5 döndür\n    yok döndür\n";
    assert_eq!(
        ciktisi(&format!(
            "{ara}bulunan 1 ile ara olsun\nbulunan varsa\n    bulunan yaz\n"
        )),
        ["1,5"]
    );
    let dene = "işlem hesapla\n    anahtarı TamSayı olarak al\n    anahtar 1 e eşitse\n        \"olmadı\" hatasını döndür\n    kayan -0,0 döndür\n";
    assert_eq!(
        ciktisi(&format!(
            "{dene}bulunan 2 ile hesapla olsun\nbulunan başarılıysa\n    bulunan yaz\n"
        )),
        ["-0,0"]
    );
}

/// spec/32: yazılan metin `Ondalık` okunup yaklaştırılınca aynı değer döner;
/// eksi sıfırın işareti ve özel değerler istisnadır.
#[test]
fn yazilan_metin_ondalik_uzerinden_geri_okunur() {
    let oku = |deger: &str| {
        ciktisi(&format!(
            "ölçü {deger} olsun\nyazım ölçünün metni olsun\nokunan yazımın ondalığını almayı dene olsun\nokunan başarılıysa\n    onluk okunanın değeri olsun\n    dönen onluğun kayan64 yaklaşığı olsun\n    dönen yaz\ndeğilse\n    \"okunmadı\" yaz\n"
        ))
    };
    assert_eq!(oku("kayan 0,30000000000000004"), ["0,30000000000000004"]);
    assert_eq!(oku("kayan -0,0"), ["0,0"]);
    assert_eq!(oku("kayan sonsuz"), ["okunmadı"]);
}
