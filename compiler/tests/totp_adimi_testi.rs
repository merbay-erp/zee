//! K-451 (RFC-0049 F): doğrulanan TOTP kodunun zaman adımı.

use dil::yetkinlik::YetkinlikPolitikasi;
use dil::yorumlayici::{
    calistir_io, GirdiCikti, IzKaydedenIo, IzYenidenOynatici, PolitikaliIo, ToplayanIo,
};

/// RFC 4648 örnek anahtarı; ToplayanIo saati 2026-09-09 12:00 UTC'dir.
const GIZLI: &str = "JBSWY3DPEHPK3PXP";
const ADIM: i64 = (20_705 * 86_400 + 12 * 3_600) / 30;
const ONCEKI: &str = "423204";
const SIMDIKI: &str = "954040";
const SONRAKI: &str = "667551";

fn kaynak(kod: &str) -> String {
    format!(
        r#"kod "{kod}" olsun
gizli "{GIZLI}" olsun
giriş kod gizli anahtarıyla totp adımını almayı dene olsun
giriş başarılıysa
    girişin değeri yaz
değilse
    hata girişin hatası olsun
    hatanın kodu yaz
    hatanın mesajı yaz
"#
    )
}

fn io() -> ToplayanIo {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.zaman = (2026, 9, 9, 12, 0);
    io
}

fn cikti(kod: &str) -> Vec<String> {
    let program = dil::kaynagi_derle(&kaynak(kod)).expect("derlenmeli");
    let mut io = io();
    calistir_io(&program, &mut io).expect("çalışmalı");
    io.cikti
}

#[test]
fn onceki_simdiki_ve_sonraki_adim_kendi_kimligini_verir() {
    for (kod, adim) in [(ONCEKI, ADIM - 1), (SIMDIKI, ADIM), (SONRAKI, ADIM + 1)] {
        assert_eq!(cikti(kod), [adim.to_string()], "{kod}");
    }
}

/// Yanlış, pencere dışı ve biçimsiz kod tek iletidir; kod ve anahtar sızmaz.
#[test]
fn gecersiz_kodlar_ayirt_edilemeyen_c028_sonucudur() {
    for kod in ["711684", "000000", "95404", "abcdef", ""] {
        assert_eq!(cikti(kod), ["C028", "TOTP kodu doğrulanmadı"], "{kod}");
    }
}

#[test]
fn adim_tam_sayidir_ve_argumanlar_metindir() {
    let hata = dil::kaynagi_derle(
        "kod 954040 olsun\ngizli \"A\" olsun\ngiriş kod gizli anahtarıyla totp adımını almayı dene olsun\n",
    )
    .expect_err("TamSayı kod reddedilmeli");
    assert_eq!(hata.kod, "T034");
    let toplam = format!(
        "{}    adım girişin değeri olsun\n    sonraki adım ile 1 in toplamı olsun\n",
        {
            let k = kaynak(SIMDIKI);
            k[..k.find("değilse").expect("dal")].to_string()
        }
    );
    dil::kaynagi_derle(&toplam).expect("adım aritmetiğe girer");
}

#[test]
fn kriptografi_kapaliyken_basarisiz_sonuctur() {
    let program = dil::kaynagi_derle(&kaynak(SIMDIKI)).expect("derlenmeli");
    let mut io = PolitikaliIo::politikali(io(), YetkinlikPolitikasi::kapali());
    calistir_io(&program, &mut io).expect("Sonuç olmalı");
    let hata = io.totp_adimi(GIZLI, SIMDIKI).expect_err("kapalı politika");
    assert_ne!(hata, dil::guvenlik::TOTP_REDDI);
}

/// Aşım yanlış kod değildir: rota kesilir, ürünün hata dalı çalışmaz. Eski
/// koşul kalıbıyla aynı kova kullanılır; iki yüzeyle deneme hakkı ikiye katlanmaz.
#[test]
fn web_giris_kovasi_ortaktir_ve_asim_rotayi_keser() {
    let program = dil::kaynagi_derle(&format!(
        r#"8080 kapısında sunucu başlat

GET "/adim" adresine istek geldiğinde
    kod isteğin "kod" değeri olsun
    gizli "{GIZLI}" olsun
    giriş kod gizli anahtarıyla totp adımını almayı dene olsun
    giriş başarılıysa
        "geçti" yanıtını gönder
    "hatalı dal" yaz
    "hatalı" yanıtını gönder

GET "/kosul" adresine istek geldiğinde
    kod isteğin "kod" değeri olsun
    kod "{GIZLI}" anahtarıyla doğrulanıyorsa
        "geçti" yanıtını gönder
    "hatalı" yanıtını gönder

GET "/saglik" adresine istek geldiğinde
    "iyi" yanıtını gönder
"#
    ))
    .expect("derlenmeli");
    let mut io = io();
    for yol in [
        "/adim?kod=000000",
        "/kosul?kod=000000",
        "/adim?kod=954040",
        "/kosul?kod=954040",
        "/adim?kod=000000",
        "/adim?kod=954040",
        "/kosul?kod=954040",
        "/saglik",
    ] {
        io.istekler.push_back(format!("GET {yol}"));
    }
    calistir_io(&program, &mut io).expect("işçi sürmeli");
    assert_eq!(
        io.sunucu_durumlari,
        [200, 200, 200, 200, 200, 429, 429, 200]
    );
    let govdeler: Vec<_> = io.sunucu_yanitlari.iter().map(|y| y.1.as_str()).collect();
    assert_eq!(
        govdeler,
        [
            "hatalı",
            "hatalı",
            "geçti",
            "geçti",
            "hatalı",
            "çok fazla giriş denemesi",
            "çok fazla giriş denemesi",
            "iyi"
        ]
    );
    let dal = io.cikti.iter().filter(|s| *s == "hatalı dal").count();
    assert_eq!(dal, 2, "aşımda ürün dalı çalışmamalı: {:?}", io.cikti);
}

#[test]
fn iz_kaydi_kod_ve_anahtari_tasimaz_ve_yeniden_oynar() {
    for kod in [SIMDIKI, "000000"] {
        let program = dil::kaynagi_derle(&kaynak(kod)).expect("derlenmeli");
        let mut kaydeden = IzKaydedenIo::yeni(io());
        calistir_io(&program, &mut kaydeden).expect("kayıt");
        let iz = kaydeden.iz_metni().expect("iz");
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        assert!(iz.contains(&hex("totp_adimi")) || iz.contains("totp_adimi"));
        assert!(!iz.contains(&hex(GIZLI)) && !iz.contains(GIZLI));
        assert!(!iz.contains(&format!("\t{}", hex(kod))));
        let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz okunmalı");
        calistir_io(&program, &mut oynatici).expect("oynatma");
        oynatici.bitir().expect("iz eşleşmeli");
    }
}
