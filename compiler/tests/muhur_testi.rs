//! K-460 (RFC-0051 Dilim C): ChaCha20-Poly1305 mühürleme ve açma; RFC 8439
//! vektörü Zee kaynağından geçer.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).unwrap_or_else(|t| panic!("derlenmeli: {t:?}\n{kaynak}"));
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).unwrap_or_else(|t| panic!("çalışmalı: {t:?}"));
    io.cikti
}

fn derleme_kodu(kaynak: &str) -> String {
    kaynagi_derle(kaynak).expect_err("derleme hatası").kod
}

// RFC 8439 §2.8.2.
const ANAHTAR: &str = "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f";
const NONCE: &str = "070000004041424344454647";
const EK: &str = "50515253c0c1c2c3c4c5c6c7";
const ACIK: &str = "Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
const MUHUR: &str = "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b61161ae10b594f09e26a7e902ecbd0600691";

/// `anahtar` (Sır), `nonce`, `ek` (Baytlar) tanımları.
fn girdiler(anahtar: &str, nonce: &str, ek: &str) -> String {
    format!(
        "ham \"{anahtar}\" onaltılık baytları olsun\nanahtar hamın sırrı olsun\nnonce \"{nonce}\" onaltılık baytları olsun\nek \"{ek}\" onaltılık baytları olsun\n"
    )
}

const SONUC_YAZ: &str = "sonuç başarılıysa\n    çıktı sonucun değeri olsun\n    çıktının onaltılık karşılığı yaz\nsonuç başarısızsa\n    hata sonucun hatası olsun\n    hatanın kodu yaz\n    hatanın verisi yaz\n";

fn ac(anahtar: &str, nonce: &str, ek: &str, muhur: &str) -> Vec<String> {
    calistir(&format!(
        "{}mühür \"{muhur}\" onaltılık baytları olsun\nsonuç anahtar nonce ek mühür ile chacha20 açmayı dene olsun\n{SONUC_YAZ}",
        girdiler(anahtar, nonce, ek)
    ))
}

fn onaltilik(metin: &str) -> String {
    metin.bytes().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn rfc8439_vektorunu_muhurler() {
    let cikti = calistir(&format!(
        "{}metin \"{ACIK}\" olsun\naçık metnin utf8 baytları olsun\nsonuç anahtar nonce ek açık ile chacha20 mühürlemeyi dene olsun\n{SONUC_YAZ}",
        girdiler(ANAHTAR, NONCE, EK)
    ));
    assert_eq!(cikti, [MUHUR]);
}

#[test]
fn rfc8439_vektorunu_acar() {
    assert_eq!(ac(ANAHTAR, NONCE, EK, MUHUR), [onaltilik(ACIK)]);
}

#[test]
fn her_bozulma_ayni_dogrulama_hatasini_verir() {
    let red = ["C035", "tür: doğrulama"];
    let cevir = |metin: &str, konum: usize| {
        let mut b = metin.as_bytes().to_vec();
        b[konum] = if b[konum] == b'0' { b'1' } else { b'0' };
        String::from_utf8(b).expect("onaltılık")
    };
    // Yanlış anahtar, nonce, ek veri; boş ek veri.
    assert_eq!(ac(&cevir(ANAHTAR, 0), NONCE, EK, MUHUR), red);
    assert_eq!(ac(ANAHTAR, &cevir(NONCE, 23), EK, MUHUR), red);
    assert_eq!(ac(ANAHTAR, NONCE, &cevir(EK, 5), MUHUR), red);
    assert_eq!(ac(ANAHTAR, NONCE, "", MUHUR), red);
    // Şifreli metnin başı, ortası; etiketin ilk ve son baytı.
    for konum in [0, MUHUR.len() / 2, MUHUR.len() - 32, MUHUR.len() - 1] {
        assert_eq!(ac(ANAHTAR, NONCE, EK, &cevir(MUHUR, konum)), red, "{konum}");
    }
    // Kırpılmış, etiketten kısa ve boş mühür.
    assert_eq!(ac(ANAHTAR, NONCE, EK, &MUHUR[..MUHUR.len() - 2]), red);
    assert_eq!(ac(ANAHTAR, NONCE, EK, &MUHUR[..30]), red);
    assert_eq!(ac(ANAHTAR, NONCE, EK, ""), red);
}

#[test]
fn anahtar_ve_nonce_boyu_uzunluk_hatasidir() {
    let red = ["C035", "tür: uzunluk"];
    assert_eq!(ac(&ANAHTAR[..62], NONCE, EK, MUHUR), red);
    assert_eq!(ac(ANAHTAR, &NONCE[..22], EK, MUHUR), red);
    assert_eq!(ac(ANAHTAR, &format!("{NONCE}00"), EK, MUHUR), red);
    for (anahtar, nonce) in [(&ANAHTAR[..62], NONCE), (ANAHTAR, &NONCE[..22])] {
        let cikti = calistir(&format!(
            "{}açık \"00\" onaltılık baytları olsun\nsonuç anahtar nonce ek açık ile chacha20 mühürlemeyi dene olsun\n{SONUC_YAZ}",
            girdiler(anahtar, nonce, EK)
        ));
        assert_eq!(cikti, red);
    }
}

#[test]
fn bos_acik_metin_ve_bos_ek_veri_gidis_donus_yapar() {
    let cikti = calistir(&format!(
        "{}boş boş baytlar olsun\nmühürlü anahtar nonce boş boş ile chacha20 mühürlemeyi dene olsun\nmühürlü başarılıysa\n    mühür mühürlünün değeri olsun\n    mühürün bayt sayısı yaz\n    sonuç anahtar nonce boş mühür ile chacha20 açmayı dene olsun\n    sonuç başarılıysa\n        açık sonucun değeri olsun\n        açığın bayt sayısı yaz\n",
        girdiler(ANAHTAR, NONCE, EK)
    ));
    assert_eq!(cikti, ["16", "0"]);
}

#[test]
fn gidis_donus_acik_metni_geri_verir_ve_hata_icerik_tasimaz() {
    let cikti = calistir(&format!(
        "{}metin \"gizli ileti\" olsun\naçık metnin utf8 baytları olsun\nmühürlü anahtar nonce ek açık ile chacha20 mühürlemeyi dene olsun\nmühürlü başarılıysa\n    mühür mühürlünün değeri olsun\n    mühürün bayt sayısı yaz\n    sonuç anahtar nonce ek mühür ile chacha20 açmayı dene olsun\n    sonuç başarılıysa\n        geri sonucun değeri olsun\n        geri açığa eşitse\n            \"açıldı\" yaz\n    başka boş baytlar olsun\n    ret anahtar nonce başka mühür ile chacha20 açmayı dene olsun\n    ret başarısızsa\n        hata retin hatası olsun\n        hatanın mesajı yaz\n        ret yaz\n",
        girdiler(ANAHTAR, NONCE, EK)
    ));
    assert_eq!(cikti[..3], ["27", "açıldı", "Mühür doğrulanamadı."]);
    // Hata ve Sonuç metni anahtar, açık metin ya da mühür baytı taşımaz.
    for yasak in [ANAHTAR, &onaltilik("gizli ileti"), "gizli ileti"] {
        assert!(!cikti[3].contains(yasak), "{}", cikti[3]);
    }
}

#[test]
fn tur_denetimi_anahtari_sir_otekileri_baytlar_ister() {
    let bayt = "paket \"0102\" onaltılık baytları olsun\ngizli paketin sırrı olsun\n";
    for (kalip, argumanlar) in [
        ("mühürlemeyi", "paket paket paket paket"),
        ("açmayı", "paket paket paket paket"),
        ("mühürlemeyi", "gizli gizli paket paket"),
        ("açmayı", "gizli paket gizli paket"),
        ("mühürlemeyi", "gizli paket paket gizli"),
    ] {
        assert_eq!(
            derleme_kodu(&format!(
                "{bayt}sonuç {argumanlar} ile chacha20 {kalip} dene olsun\n"
            )),
            "T034",
            "{kalip} {argumanlar}"
        );
    }
    // Sonuç korumasız açılamaz.
    assert_eq!(
        derleme_kodu(&format!(
            "{bayt}sonuç gizli paket paket paket ile chacha20 açmayı dene olsun\naçık sonucun değeri olsun\n"
        )),
        "T036"
    );
}

#[test]
fn muhurleme_ize_olay_yazmaz() {
    let program = kaynagi_derle(&format!(
        "{}metin \"gizli ileti\" olsun\naçık metnin utf8 baytları olsun\nmühürlü anahtar nonce ek açık ile chacha20 mühürlemeyi dene olsun\nmühürlü başarılıysa\n    mühür mühürlünün değeri olsun\n    sonuç anahtar nonce ek mühür ile chacha20 açmayı dene olsun\n    \"bitti\" yaz\n",
        girdiler(ANAHTAR, NONCE, EK)
    ))
    .expect("derlenmeli");
    let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
    yorumlayici::calistir_io(&program, &mut kaydeden).expect("kayıt");
    let iz = kaydeden.iz_metni().expect("iz");
    for yasak in ["chacha20", ANAHTAR, "gizli ileti"] {
        assert!(!iz.contains(yasak), "{yasak} ize yazıldı: {iz}");
    }
}

#[test]
fn ic_islevler_kriptografi_yetkinligi_ister() {
    use dil::intrinsic::{self, Yetkinlik};
    for kimlik in [intrinsic::CHACHA20_MUHURLE, intrinsic::CHACHA20_AC] {
        assert_eq!(
            intrinsic::tanim(kimlik).expect("kayıt").yetkinlik,
            Yetkinlik::Kriptografi,
            "{kimlik}"
        );
    }
}
