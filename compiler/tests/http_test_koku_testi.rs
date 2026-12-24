//! K-450 (RFC-0049 D/E): gerçek `dil çalıştır` HTTPS istemcisi, tek loopback
//! hedefine özgü test CA'sı, sabit hata sınıfları ve `Retry-After`.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener};
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const CA: &str = include_str!("fixtures/http-post-tls/ca.pem");
const YABANCI_CA: &str = include_str!("fixtures/http-post-tls/yabanci-ca.pem");
const SIR: &str = "TEST_SENTINEL";
static SIRA: AtomicU64 = AtomicU64::new(0);

struct Proje(PathBuf);

impl Proje {
    fn yeni(origin: &str, kok: &str, sure: u32) -> Self {
        let yol = std::env::temp_dir().join(format!(
            "zee-k450-{}-{}",
            std::process::id(),
            SIRA.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(yol.join("test")).expect("klasör");
        std::fs::write(yol.join("test/ca.pem"), CA).expect("CA");
        std::fs::write(yol.join("test/yabanci.pem"), YABANCI_CA).expect("CA");
        std::fs::write(yol.join("test/anahtar.pem"), anahtarli_pem()).expect("PEM");
        std::fs::write(
            yol.join("proje.dil"),
            format!("proje \"istemci\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ\", \"yerel-ağ\" listesi olsun\nağ_hedefleri \"{origin}\" listesi olsun\n{kok}"),
        )
        .expect("proje.dil");
        std::fs::write(
            yol.join("ana.dil"),
            format!(
                r#"başlıklar boş sözlük olsun
başlıkların "Authorization" değeri "Bearer {SIR}" olsun
sonuç "{origin}/{SIR}" "POST" başlıklar "{SIR}" {sure} ile HTTP isteğini dene olsun
sonuç başarılıysa
    yanıt sonucun değeri olsun
    yanıtın "durum" değeri yaz
    yanıtta "yeniden_dene_saniye" varsa
        yanıtın "yeniden_dene_saniye" değeri yaz
değilse
    hata sonucun hatası olsun
    hatanın kodu yaz
    veri hatanın verisi olsun
    verinin "tür" değeri yaz
    veride "neden" varsa
        verinin "neden" değeri yaz
    hata yaz
"#
            ),
        )
        .expect("ana.dil");
        Self(yol)
    }

    fn calistir(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_dil"))
            .arg("çalıştır")
            .arg(&self.0)
            .output()
            .expect("dil")
    }

    fn satirlar(&self) -> Vec<String> {
        let cikti = self.calistir();
        let hata = String::from_utf8_lossy(&cikti.stderr);
        assert!(cikti.status.success(), "{hata}");
        let metin = String::from_utf8(cikti.stdout).expect("UTF-8");
        assert!(!metin.contains(SIR) && !hata.contains(SIR), "{metin}{hata}");
        metin.lines().map(String::from).collect()
    }
}

impl Drop for Proje {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Sertifika olmayan PEM öğesi; biçimi geçerli, içeriği anahtar değildir.
fn anahtarli_pem() -> String {
    let etiket = ["PRIVATE", "KEY"].join(" ");
    format!("{CA}-----BEGIN {etiket}-----\nMAA=\n-----END {etiket}-----\n")
}

fn kok(origin: &str, dosya: &str) -> String {
    format!("http_test_güven_kökü \"{origin} test/{dosya}\" olsun\n")
}

/// Tek bağlantılık TLS sunucusu; sertifika `localhost` ve `127.0.0.1` içindir.
fn sunucu(ip: IpAddr, yanit: &'static str, bekle_ms: u64) -> u16 {
    let kimlik = include_bytes!("fixtures/http-post-tls/server.p12");
    kimlikli_sunucu(ip, kimlik, yanit, bekle_ms)
}

/// Verilen PKCS12 kimliğini sunar; pakette ara sertifika varsa onu da gönderir.
fn kimlikli_sunucu(ip: IpAddr, p12: &'static [u8], yanit: &'static str, bekle_ms: u64) -> u16 {
    let dinleyici = TcpListener::bind((ip, 0)).expect("dinleyici");
    let kapi = dinleyici.local_addr().expect("adres").port();
    let kimlik = native_tls::Identity::from_pkcs12(p12, "zee-fixture").expect("kimlik");
    let kabul = native_tls::TlsAcceptor::new(kimlik).expect("TLS");
    std::thread::spawn(move || {
        let Ok((akis, _)) = dinleyici.accept() else {
            return;
        };
        akis.set_read_timeout(Some(Duration::from_secs(5))).ok();
        let Ok(mut akis) = kabul.accept(akis) else {
            return;
        };
        let mut gelen = Vec::new();
        let mut parca = [0; 2048];
        // POST gövdesi işaretle, gövdesiz GET başlık sonuyla biter.
        while !(gelen.ends_with(format!("\r\n\r\n{SIR}").as_bytes())
            || gelen.starts_with(b"GET ") && gelen.ends_with(b"\r\n\r\n"))
        {
            match akis.read(&mut parca) {
                Ok(n) if n > 0 => gelen.extend_from_slice(&parca[..n]),
                _ => return,
            }
        }
        std::thread::sleep(Duration::from_millis(bekle_ms));
        let _ = akis.write_all(yanit.as_bytes());
        let _ = akis.shutdown();
    });
    kapi
}

const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const TAMAM: &str = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";

#[test]
fn gercek_cli_bildirilen_ca_ve_dogru_adla_baglanir() {
    let origin = format!("https://127.0.0.1:{}", sunucu(V4, TAMAM, 0));
    assert_eq!(
        Proje::yeni(&origin, &kok(&origin, "ca.pem"), 5000).satirlar(),
        ["200"]
    );
}

#[test]
fn bildirimsiz_yabanci_ca_ve_yanlis_ad_tls_hatasidir() {
    // K-546: neden kapalı kümedendir; sertifika içeriği çıktıya girmez.
    let bekle = |origin: &str, kok: &str, neden: &str| {
        let satirlar = Proje::yeni(origin, kok, 5000).satirlar();
        assert_eq!(satirlar[..3], ["C018", "tls", neden], "{kok}: {satirlar:?}");
        assert!(!satirlar.join("\n").contains("zee-fixture"), "{satirlar:?}");
    };
    let origin = format!("https://127.0.0.1:{}", sunucu(V4, TAMAM, 0));
    bekle(&origin, "", "bilinmeyen_yayıncı");
    let origin = format!("https://127.0.0.1:{}", sunucu(V4, TAMAM, 0));
    bekle(&origin, &kok(&origin, "yabanci.pem"), "bilinmeyen_yayıncı");
    // Sertifika ::1 adını taşımaz; doğru CA yanlış adı kurtarmaz.
    if TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).is_ok() {
        let kapi = sunucu(IpAddr::V6(Ipv6Addr::LOCALHOST), TAMAM, 0);
        let origin = format!("https://[::1]:{kapi}");
        bekle(&origin, &kok(&origin, "ca.pem"), "ad_uyuşmuyor");
    }
}

/// K-546: klasik GET yakalanamayan C018 verir; eski metin korunur, sonuna
/// kapalı kümeden neden eklenir.
#[test]
fn klasik_get_tls_reddinde_nedeni_metnin_sonuna_ekler() {
    let origin = format!("https://127.0.0.1:{}", sunucu(V4, TAMAM, 0));
    let proje = Proje::yeni(&origin, "", 5000);
    std::fs::write(
        proje.0.join("ana.dil"),
        format!("cevap \"{origin}/\" adresinden gelen yanıt olsun\ncevabın durum kodu yaz\n"),
    )
    .expect("ana.dil");
    let cikti = proje.calistir();
    assert!(!cikti.status.success());
    let hata = String::from_utf8_lossy(&cikti.stderr);
    assert!(hata.contains("C018"), "{hata}");
    assert!(hata.contains("HTTP isteği başarısız: "), "{hata}");
    assert!(hata.contains("[tls: bilinmeyen_yayıncı]"), "{hata}");
}

/// Kök yalnız bildirilen origin'indir: aynı makinedeki öteki kapı ona güvenmez.
#[test]
fn kok_baska_hedefe_tasinmaz() {
    let origin = format!("https://127.0.0.1:{}", sunucu(V4, TAMAM, 0));
    let baska = "https://127.0.0.1:1";
    let proje = Proje::yeni(&origin, &kok(baska, "ca.pem"), 5000);
    let bildirim = proje.0.join("proje.dil");
    let metin = std::fs::read_to_string(&bildirim).expect("proje.dil");
    std::fs::write(
        &bildirim,
        metin.replace(
            &format!("ağ_hedefleri \"{origin}\""),
            &format!("ağ_hedefleri \"{origin}\", \"{baska}\""),
        ),
    )
    .expect("proje.dil");
    assert_eq!(proje.satirlar()[..2], ["C018", "tls"]);
}

#[test]
fn sure_asimi_baglanti_ve_gecersiz_yanit_ayri_siniftir() {
    for (yanit, bekle_ms, sure, tur) in [
        (TAMAM, 3000, 700, "zaman_aşımı"),
        (
            "bu bir HTTP yanıtı değil\r\n\r\n",
            0,
            5000,
            "geçersiz_yanıt",
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 9000000\r\n\r\nx",
            0,
            5000,
            "bağlantı",
        ),
    ] {
        let origin = format!("https://127.0.0.1:{}", sunucu(V4, yanit, bekle_ms));
        let satirlar = Proje::yeni(&origin, &kok(&origin, "ca.pem"), sure).satirlar();
        assert_eq!(satirlar[..2], ["C018", tur], "{satirlar:?}");
    }
    let kapi = TcpListener::bind((V4, 0))
        .and_then(|d| d.local_addr())
        .expect("kapı")
        .port();
    let origin = format!("https://127.0.0.1:{kapi}");
    let satirlar = Proje::yeni(&origin, "", 5000).satirlar();
    assert_eq!(satirlar[..2], ["C018", "bağlantı"], "{satirlar:?}");
}

#[test]
fn retry_after_yalniz_gecerli_ve_tek_baslikta_okunur() {
    for (baslik, beklenen) in [
        ("HTTP/1.1 429 X\r\nRetry-After: 120\r\nContent-Length: 0\r\n\r\n", Some("120")),
        ("HTTP/1.1 503 X\r\nDate: Sun, 06 Nov 1994 08:49:37 GMT\r\nRetry-After: Sun, 06 Nov 1994 08:50:07 GMT\r\nContent-Length: 0\r\n\r\n", Some("30")),
        ("HTTP/1.1 429 X\r\nRetry-After: hemen\r\nContent-Length: 0\r\n\r\n", None),
        ("HTTP/1.1 429 X\r\nRetry-After: 1\r\nRetry-After: 2\r\nContent-Length: 0\r\n\r\n", None),
    ] {
        let origin = format!("https://127.0.0.1:{}", sunucu(V4, baslik, 0));
        let satirlar = Proje::yeni(&origin, &kok(&origin, "ca.pem"), 5000).satirlar();
        assert_eq!(satirlar[0], &baslik[9..12]);
        assert_eq!(satirlar.get(1).map(String::as_str), beklenen, "{baslik}");
    }
}

#[test]
fn bildirim_loopback_disini_bildirilmemis_hedefi_ve_bozuk_dosyayi_reddeder() {
    let origin = "https://127.0.0.1:1";
    for kok in [
        "http_test_güven_kökü \"https://api.ornek.test test/ca.pem\" olsun\n".to_string(),
        "http_test_güven_kökü \"https://192.168.1.5 test/ca.pem\" olsun\n".to_string(),
        "http_test_güven_kökü \"http://127.0.0.1:1 test/ca.pem\" olsun\n".to_string(),
        "http_test_güven_kökü \"https://127.0.0.1:2 test/ca.pem\" olsun\n".to_string(),
        "http_test_güven_kökü \"https://127.0.0.1:1 ../ca.pem\" olsun\n".to_string(),
        "http_test_güven_kökü \"https://127.0.0.1:1\" olsun\n".to_string(),
    ] {
        let cikti = Proje::yeni(origin, &kok, 1000).calistir();
        let hata = String::from_utf8_lossy(&cikti.stderr);
        assert!(
            !cikti.status.success() && hata.contains("P015"),
            "{kok}{hata}"
        );
    }
    for (dosya, neden) in [
        ("yok.pem", "okunamadı"),
        ("anahtar.pem", "özel anahtar koyma"),
        ("../ana.dil", "P015"),
    ] {
        let cikti = Proje::yeni(origin, &kok(origin, dosya), 1000).calistir();
        let hata = String::from_utf8_lossy(&cikti.stderr);
        assert!(
            !cikti.status.success() && hata.contains(neden),
            "{dosya}: {hata}"
        );
    }
}

// K-546 zincir vakaları: `fixtures/http-tls-zincir/` kümesi (kök → ara → yaprak).
const ZINCIR_KOKU: &str = include_str!("fixtures/http-tls-zincir/kok.pem");
const TAM: &[u8] = include_bytes!("fixtures/http-tls-zincir/tam.p12");
const EKSIK_ARA: &[u8] = include_bytes!("fixtures/http-tls-zincir/eksik-ara.p12");
const YANLIS_AD: &[u8] = include_bytes!("fixtures/http-tls-zincir/yanlis-ad.p12");
const SURESI_DOLMUS: &[u8] = include_bytes!("fixtures/http-tls-zincir/suresi-dolmus.p12");
const HENUZ_GECERLI_DEGIL: &[u8] =
    include_bytes!("fixtures/http-tls-zincir/henuz-gecerli-degil.p12");

const DENETIMLI_GET: &str = r#"başlıklar boş sözlük olsun
sonuç "ORIGIN/" "GET" başlıklar "" 5000 ile HTTP isteğini dene olsun
sonuç başarılıysa
    yanıt sonucun değeri olsun
    yanıtın "durum" değeri yaz
değilse
    hata sonucun hatası olsun
    hatanın kodu yaz
    hatanın sınıfı yaz
    veri hatanın verisi olsun
    verinin "tür" değeri yaz
    veride "neden" varsa
        verinin "neden" değeri yaz
"#;
const KLASIK_GET: &str = "cevap \"ORIGIN/\" adresinden gelen yanıt olsun\ncevabın durum kodu yaz\n";

/// Zincir kümesinden bir kimliği sunan loopback hedefi ve ona GET atan proje.
/// `kok` verilirse `test/` altındaki o dosya hedefin test kökü olarak bildirilir.
fn zincir_projesi(p12: &'static [u8], kok_dosyasi: Option<&str>, kaynak: &str) -> Proje {
    let origin = format!("https://127.0.0.1:{}", kimlikli_sunucu(V4, p12, TAMAM, 0));
    let bildirim = kok_dosyasi.map_or(String::new(), |dosya| kok(&origin, dosya));
    let proje = Proje::yeni(&origin, &bildirim, 5000);
    std::fs::write(proje.0.join("test/zincir-koku.pem"), ZINCIR_KOKU).expect("kök");
    std::fs::write(proje.0.join("ana.dil"), kaynak.replace("ORIGIN", &origin)).expect("ana.dil");
    proje
}

/// Denetimli GET'in tam çıktısı: başarıda durum; hatada kod, sınıf, tür, neden.
fn zincir_sonucu(p12: &'static [u8], kok_dosyasi: Option<&str>) -> Vec<String> {
    zincir_projesi(p12, kok_dosyasi, DENETIMLI_GET).satirlar()
}

const ZINCIR: Option<&str> = Some("zincir-koku.pem");

#[test]
// Windows sınama sunucusu (Schannel) kimlik dosyasındaki ara sertifikayı göndermez.
#[cfg_attr(windows, ignore = "sınama sunucusu ara sertifikayı göndermez")]
fn zincir_tam_gonderilince_denetimli_get_200_alir() {
    assert_eq!(zincir_sonucu(TAM, ZINCIR), ["200"]);
}

#[test]
fn zincir_ara_sertifika_gonderilmezse_bilinmeyen_yayincidir() {
    // Yaprak ve kök tam vakadakiyle aynıdır; eksik olan yalnız ara sertifikadır.
    assert_eq!(
        zincir_sonucu(EKSIK_ARA, ZINCIR),
        ["C018", "güvenlik", "tls", "bilinmeyen_yayıncı"]
    );
}

#[test]
// Windows sınama sunucusu (Schannel) kimlik dosyasındaki ara sertifikayı göndermez.
#[cfg_attr(windows, ignore = "sınama sunucusu ara sertifikayı göndermez")]
fn zincir_yanlis_ad_ad_uyusmuyordur() {
    assert_eq!(
        zincir_sonucu(YANLIS_AD, ZINCIR),
        ["C018", "güvenlik", "tls", "ad_uyuşmuyor"]
    );
}

#[test]
fn zincir_suresi_dolmus_sertifika_suresi_dolmustur() {
    assert_eq!(
        zincir_sonucu(SURESI_DOLMUS, ZINCIR),
        ["C018", "güvenlik", "tls", "süresi_dolmuş"]
    );
}

#[test]
fn zincir_henuz_gecerli_olmayan_sertifika_henuz_gecerli_degildir() {
    assert_eq!(
        zincir_sonucu(HENUZ_GECERLI_DEGIL, ZINCIR),
        ["C018", "güvenlik", "tls", "henüz_geçerli_değil"]
    );
}

#[test]
fn zincir_guvenilmeyen_kok_bilinmeyen_yayincidir() {
    // Sunucu tam zinciri gönderir; istemci kökü tanımaz ya da başka köke güvenir.
    for kok_dosyasi in [None, Some("yabanci.pem"), Some("ca.pem")] {
        assert_eq!(
            zincir_sonucu(TAM, kok_dosyasi),
            ["C018", "güvenlik", "tls", "bilinmeyen_yayıncı"],
            "{kok_dosyasi:?}"
        );
    }
}

/// Test kökü yalnız `HTTP isteğini dene` içindir: aynı proje, aynı bildirim ve
/// aynı tam zincirle klasik GET kökü kullanmaz ve reddeder.
#[test]
fn zincir_klasik_get_test_kokunu_kullanmaz() {
    let cikti = zincir_projesi(TAM, ZINCIR, KLASIK_GET).calistir();
    assert!(!cikti.status.success());
    assert!(cikti.stdout.is_empty(), "{cikti:?}");
    let hata = String::from_utf8_lossy(&cikti.stderr);
    assert!(hata.contains("C018"), "{hata}");
    assert!(hata.contains("[tls: bilinmeyen_yayıncı]"), "{hata}");
}
