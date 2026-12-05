//! K-432 (RFC-0048, ADR-167 eki): bellekteki MIME gövdesinin yerleşik
//! çözümü ve quoted-printable kodlama. `mime base64` / `quoted_printable`
//! çözümü tek çağrıda aktarım kodlamasını ve karakter kümesini (UTF-8 katı;
//! latin1, latin5, cp1254) çözer → `Sonuç<Metin>`; geçersiz girdi C032
//! (`tür`, `konum`), mesaj girdiyi taşımaz; sonuç spec/24 metin sınırına
//! bağlıdır. Saf: yetkinlik ve IO izi yok.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir_girdiyle(kaynak: &str, girdiler: Vec<String>) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-432 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(girdiler);
    yorumlayici::calistir_io(&program, &mut io).expect("K-432 programı çalışmalı");
    // İlk satır `diye sor` istemidir.
    io.cikti.into_iter().skip(1).collect()
}

/// Gövde girdiden gelir (kaynak literal kaçışlarına takılmaz); başarıda
/// değeri, başarısızlıkta C032 kodunu ve verisini yazar.
fn coz(govde: &str, kalip: &str) -> Vec<String> {
    let kaynak = format!(
        "\"gövde?\" diye sor\ngövde yanıt olsun\nsonuç gövdenin {kalip} olsun\nsonuç başarılıysa\n    sonucun değeri yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    hatanın mesajı yaz\n    hatanın verisi yaz\n"
    );
    calistir_girdiyle(&kaynak, vec![govde.to_string()])
}

fn qp(govde: &str) -> Vec<String> {
    coz(govde, "quoted_printable çözümünü almayı dene")
}

fn base64(veri: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut cikti = String::new();
    for grup in veri.chunks(3) {
        let b = [
            grup[0],
            *grup.get(1).unwrap_or(&0),
            *grup.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            cikti.push(if i <= grup.len() {
                A[((n >> (18 - 6 * i)) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    cikti
}

/// RFC 2045 §6.8 satır düzeni (76 karakter + LF; ürünün bellekteki metni LF'lidir).
fn satirli(kod: &str, son_ek: &str) -> String {
    kod.as_bytes()
        .chunks(76)
        .map(|s| format!("{}{son_ek}", std::str::from_utf8(s).unwrap()))
        .collect()
}

#[test]
fn qp_utf8_yumusak_ve_sert_satir_sonlari() {
    assert_eq!(
        qp("Merhaba =C3=A7ay=\nb=C4=B1rak=3D  \nson"),
        ["Merhaba çaybırak=\nson"]
    );
    // CRLF girdide sert satır sonu CRLF kalır; yumuşak satır sonu birleşir.
    assert_eq!(qp("a\r\nb=\r\nc"), ["a\r\nbc"]);
    assert_eq!(qp(""), [""]);
    assert_eq!(qp("son="), ["son"]);
}

#[test]
fn qp_ve_base64_karakter_kumeleriyle() {
    let latin = "=DEeker =FDs=FDk =D0=DD=F0";
    assert_eq!(
        coz(latin, "quoted_printable çözümünü latin5 olarak almayı dene"),
        ["Şeker ısık Ğİğ"]
    );
    assert_eq!(
        coz(latin, "quoted_printable çözümünü latin1 olarak almayı dene"),
        ["Þeker ýsýk ÐÝð"]
    );
    assert_eq!(
        coz(
            "=80 =93tamam=94 =FE",
            "quoted_printable çözümünü cp1254 olarak almayı dene"
        ),
        ["€ “tamam” ş"]
    );
    let ham: Vec<u8> = "Ödeme bilgisi değişti"
        .chars()
        .map(|c| match c {
            'Ö' => 0xD6,
            'ğ' => 0xF0,
            'ş' => 0xFE,
            c => c as u8,
        })
        .collect();
    assert_eq!(
        coz(
            &satirli(&base64(&ham), "\n"),
            "mime base64 çözümünü latin5 olarak almayı dene"
        ),
        ["Ödeme bilgisi değişti"]
    );
}

#[test]
fn mime_base64_satirli_utf8_ve_bosluk_atlama() {
    let metin = "IBAN değişti — lütfen yeni hesaba ödeyin. 😀 ".repeat(30);
    let kod = base64(metin.as_bytes());
    for son_ek in ["\n", "\r\n", " \t\n"] {
        assert_eq!(
            coz(&satirli(&kod, son_ek), "mime base64 çözümünü almayı dene"),
            std::slice::from_ref(&metin),
            "{son_ek:?}"
        );
    }
    assert_eq!(coz("", "mime base64 çözümünü almayı dene"), [""]);
}

#[test]
fn gecersiz_girdi_c032_tur_ve_konumla_girdiyi_tasimaz() {
    let mime = "mime base64 çözümünü almayı dene";
    for (govde, kalip, veri) in [
        ("Zm9v!A==", mime, "tür: alfabe, konum: 4"),
        ("Zg", mime, "tür: uzunluk, konum: 2"),
        ("Zg=", mime, "tür: uzunluk, konum: 3"),
        ("Zg==Zg==", mime, "tür: dolgu, konum: 4"),
        ("Zh==", mime, "tür: dolgu, konum: 3"),
        (
            "ab=G1",
            "quoted_printable çözümünü almayı dene",
            "tür: kaçış, konum: 2",
        ),
        (
            "ab=4",
            "quoted_printable çözümünü almayı dene",
            "tür: kaçış, konum: 2",
        ),
        (
            "a\rb",
            "quoted_printable çözümünü almayı dene",
            "tür: satır_sonu, konum: 1",
        ),
        (
            "çay",
            "quoted_printable çözümünü almayı dene",
            "tür: alfabe, konum: 0",
        ),
        (
            "a=C3=28",
            "quoted_printable çözümünü almayı dene",
            "tür: utf8, konum: 1",
        ),
        ("/w==", mime, "tür: utf8, konum: 0"),
    ] {
        let cikti = coz(govde, kalip);
        assert_eq!(cikti[0], "C032", "{govde:?}");
        assert_eq!(cikti[2], veri, "{govde:?}");
        assert!(
            !cikti[1].contains(govde),
            "mesaj girdiyi taşımamalı: {cikti:?}"
        );
    }
}

#[test]
fn bilinmeyen_karakter_kumesi_derlemede_s015() {
    for kume in ["latin2", "utf16", "\"iso-8859-9\""] {
        let kaynak = format!(
            "gövde \"a\" olsun\nsonuç gövdenin quoted_printable çözümünü {kume} olarak almayı dene olsun\n"
        );
        let hata = kaynagi_derle(&kaynak).expect_err(kume);
        assert_eq!(hata.kod, "S015", "{kume}");
        assert!(
            hata.oneri.as_deref().unwrap_or("").contains("latin5"),
            "{kume}"
        );
    }
}

#[test]
fn tur_hatalari_derleme_zamaninda() {
    for kaynak in [
        "sayı 5 olsun\nsonuç sayının quoted_printable çözümünü almayı dene olsun\n",
        "sayı 5 olsun\nsonuç sayının mime base64 çözümünü latin1 olarak almayı dene olsun\n",
        "sayı 5 olsun\nsayının quoted_printable karşılığı yaz\n",
    ] {
        let hata = kaynagi_derle(kaynak).expect_err(kaynak);
        assert!(hata.kod.starts_with('T'), "{kaynak}: {hata:?}");
    }
}

#[test]
fn qp_karsiligi_kurallari_ve_gidis_donus() {
    let kodla = |metin: &str| {
        calistir_girdiyle(
            "\"metin?\" diye sor\nmetin yanıt olsun\nmetnin quoted_printable karşılığı yaz\n",
            vec![metin.to_string()],
        )
    };
    assert_eq!(kodla("çay = 1 \nson"), ["=C3=A7ay =3D 1=20\nson"]);
    assert_eq!(
        kodla(&"x".repeat(80)),
        [format!("{}=\n{}", "x".repeat(75), "xxxxx")]
    );
    let metin = "Sayın müşterimiz,\n\nFatura tutarı: 1.250,00 ₺ = KDV dahil.\t\n".repeat(40);
    let kaynak = "\"metin?\" diye sor\nmetin yanıt olsun\nkod metnin quoted_printable karşılığı olsun\nsonuç kodun quoted_printable çözümünü almayı dene olsun\nsonuç başarılıysa\n    geri sonucun değeri olsun\n    geri metin e eşitse\n        \"eşit\" yaz\n";
    assert_eq!(calistir_girdiyle(kaynak, vec![metin]), ["eşit"]);
}

#[test]
fn sonuc_metin_siniri_asimi_yakalanir() {
    // cp1254'te 0x80 (€) üç UTF-8 bayttır: 6 MiB ham → 18 MiB > 16 MiB metin
    // sınırı. Aşım çalışma hatası değil, yakalanabilir C032 boyut_aşımı.
    let mib = 1024 * 1024;
    let kod = base64(&vec![0x80; 6 * mib]);
    let cikti = coz(&kod, "mime base64 çözümünü cp1254 olarak almayı dene");
    assert_eq!(
        (cikti[0].as_str(), cikti[2].as_str()),
        ("C032", "tür: boyut_aşımı")
    );
    // 5 MiB → 15 MiB sınır içinde.
    let kaynak = "\"gövde?\" diye sor\ngövde yanıt olsun\nsonuç gövdenin mime base64 çözümünü cp1254 olarak almayı dene olsun\nsonuç başarılıysa\n    metin sonucun değeri olsun\n    metnin utf8 bayt sayısı yaz\n";
    let cikti = calistir_girdiyle(kaynak, vec![base64(&vec![0x80; 5 * mib])]);
    assert_eq!(cikti, [(15 * mib).to_string()]);
}

#[test]
fn saf_yetkinliksiz_ve_iz_olay_yazmaz() {
    let saf = "metin \"gizli-ğ\" olsun\nkod metnin quoted_printable karşılığı olsun\nçözüm kodun quoted_printable çözümünü almayı dene olsun\nçözüm başarılıysa\n    çözümün değeri yaz\nbaşka \"Wg==\" olsun\nikinci başkanın mime base64 çözümünü latin5 olarak almayı dene olsun\nikinci başarılıysa\n    ikincinin değeri yaz\n";
    let sabit = "\"gizli-ğ\" yaz\n\"Z\" yaz\n";
    let iz = |kaynak: &str| {
        let program = kaynagi_derle(kaynak).unwrap();
        let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
        yorumlayici::calistir_io(&program, &mut kaydeden).unwrap();
        kaydeden.iz_metni().unwrap()
    };
    assert_eq!(iz(saf), iz(sabit), "saf dönüşüm IO izine olay yazmamalı");
}
