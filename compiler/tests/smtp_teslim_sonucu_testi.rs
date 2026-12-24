//! K-545 (RFC-0056): SMTP teslim sonucunun sınıfı. Gerçek `dil` ikilisi
//! loopback'teki betikli SMTP taklidine bağlanır; dış ağa çıkılmaz.
//! Düz metin ve ekli ileti aynı sınıflandırmayı vermelidir.
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SIRA: AtomicU64 = AtomicU64::new(0);
const SUNUCU_METNI: &str = "GIZLI-SUNUCU-METNI";
const PAROLA: &str = "SENTINEL_PAROLA";
const ALICI: &str = "alici@example.invalid";

const KARAR: &str = "sonuc başarılıysa\n    \"ok\" yaz\ndeğilse\n    hata sonucun hatası olsun\n    hatanın sınıfı yaz\n    hatanın json metni yaz\n";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kalip {
    Duz,
    Ekli,
    /// HTML gövdeli ve PDF ekli ileti.
    PdfEkli,
}

const KALIPLAR: [Kalip; 3] = [Kalip::Duz, Kalip::Ekli, Kalip::PdfEkli];

fn kaynak(kalip: Kalip) -> String {
    match kalip {
        Kalip::Duz => format!(
            "sonuc \"{ALICI}\" \"Konu\" \"Gövde\" ile ileti göndermeyi dene olsun\n{KARAR}"
        ),
        Kalip::Ekli => format!(
            "ekler boş liste olsun\nsonuc \"{ALICI}\" \"Konu\" \"Gövde\" \"<p>Gövde</p>\" \"\" ekler \"\" ile ekli ileti göndermeyi dene olsun\n{KARAR}"
        ),
        Kalip::PdfEkli => format!(
            "ekler \"rapor.pdf\" listesi olsun\nsonuc \"{ALICI}\" \"Konu\" \"Gövde\" \"<p>Gövde</p>\" \"\" ekler \"\" ile ekli ileti göndermeyi dene olsun\n{KARAR}"
        ),
    }
}

/// Taklit sunucunun hangi komutta ne yanıt vereceği. `None` yanıt: bağlantı
/// yanıt vermeden kapanır.
#[derive(Clone, Copy)]
struct Betik {
    karsilama: u16,
    auth: u16,
    mail: u16,
    rcpt: u16,
    data: u16,
    bitis: Option<u16>,
}

const OLAGAN: Betik = Betik {
    karsilama: 220,
    auth: 235,
    mail: 250,
    rcpt: 250,
    data: 354,
    bitis: Some(250),
};

fn sunucu(betik: Betik) -> (u16, std::thread::JoinHandle<()>) {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let kapi = dinleyici.local_addr().unwrap().port();
    let is = std::thread::spawn(move || {
        let (baglanti, _) = dinleyici.accept().unwrap();
        baglanti
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        let mut yaz = baglanti.try_clone().unwrap();
        let mut oku = BufReader::new(baglanti);
        let mut gonder = |kod: u16| {
            let _ = write!(yaz, "{kod} {SUNUCU_METNI}\r\n");
            let _ = yaz.flush();
        };
        gonder(betik.karsilama);
        let mut satir = String::new();
        loop {
            satir.clear();
            if oku.read_line(&mut satir).unwrap_or(0) == 0 {
                return;
            }
            let komut = satir.to_ascii_uppercase();
            if komut.starts_with("EHLO") {
                gonder(250);
            } else if komut.starts_with("AUTH") {
                gonder(betik.auth);
            } else if komut.starts_with("MAIL") {
                gonder(betik.mail);
            } else if komut.starts_with("RCPT") {
                gonder(betik.rcpt);
            } else if komut.starts_with("DATA") {
                gonder(betik.data);
                if betik.data != 354 {
                    continue;
                }
                loop {
                    satir.clear();
                    if oku.read_line(&mut satir).unwrap_or(0) == 0 || satir == ".\r\n" {
                        break;
                    }
                }
                match betik.bitis {
                    Some(kod) => gonder(kod),
                    None => return,
                }
            } else if komut.starts_with("QUIT") {
                gonder(221);
                return;
            } else {
                gonder(500);
            }
        }
    });
    (kapi, is)
}

struct Proje(PathBuf);

impl Proje {
    fn yeni(kalip: Kalip, kapi: u16) -> Self {
        let yol = std::env::temp_dir().join(format!(
            "zee-k545-{}-{}",
            std::process::id(),
            SIRA.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&yol).unwrap();
        std::fs::write(yol.join("ana.dil"), kaynak(kalip)).unwrap();
        std::fs::write(yol.join("rapor.pdf"), b"%PDF-1.7\n%fixture\n%%EOF\n").unwrap();
        std::fs::write(
            yol.join("proje.dil"),
            format!(
                "proje \"teslim-sonucu\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ\", \"dosya-okuma\", \"yerel-ağ\" listesi olsun\nağ_hedefleri \"smtp://127.0.0.1:{kapi}\" listesi olsun\ne_posta_bağlantı_değişkeni \"ZEE_K545_SMTP\" olsun\n"
            ),
        )
        .unwrap();
        Self(yol)
    }

    fn calistir(&self, url: &str) -> String {
        let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
            .current_dir(&self.0)
            .args(["çalıştır", "."])
            .env("ZEE_K545_SMTP", url)
            .output()
            .unwrap();
        let (metin, hata) = (
            String::from_utf8(cikti.stdout).unwrap(),
            String::from_utf8_lossy(&cikti.stderr).into_owned(),
        );
        assert!(cikti.status.success(), "{metin}\n{hata}");
        for sir in [SUNUCU_METNI, PAROLA, ALICI, "127.0.0.1"] {
            assert!(!metin.contains(sir), "çıktı `{sir}` sızdırıyor: {metin}");
            assert!(!hata.contains(sir), "stderr `{sir}` sızdırıyor: {hata}");
        }
        metin
    }
}

impl Drop for Proje {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn url(kapi: u16, kimlikli: bool) -> String {
    let kimlik = if kimlikli {
        format!("kullanici:{PAROLA}")
    } else {
        ":".into()
    };
    format!("smtp://{kimlik}@127.0.0.1:{kapi}?from=gonderen@example.invalid")
}

/// Betiği koşar; çıktının ilk satırı sınıf, ikincisi hata JSON'udur.
fn kos(kalip: Kalip, betik: Betik, kimlikli: bool) -> String {
    let (kapi, is) = sunucu(betik);
    let proje = Proje::yeni(kalip, kapi);
    let cikti = proje.calistir(&url(kapi, kimlikli));
    is.join().unwrap();
    cikti
}

fn beklenen(sinif: &str, tur: &str, asama: &str, kod: Option<u16>) -> String {
    let kod = kod.map_or(String::new(), |k| format!(",\"kod\":\"{k}\""));
    format!("{sinif}\n{{\"kod\":\"C029\",\"mesaj\":\"MESAJ\",\"neden\":null,\"veri\":{{\"tür\":\"{tur}\",\"aşama\":\"{asama}\"{kod}}}}}\n")
}

/// Mesaj alanı kalıba göre değişir ve bu testin konusu değildir; geri
/// uyumluluğu ayrı test doğrular.
fn mesajsiz(cikti: &str) -> String {
    let Some(bas) = cikti.find("\"mesaj\":\"") else {
        return cikti.into();
    };
    let bas = bas + "\"mesaj\":\"".len();
    let son = bas + cikti[bas..].find('"').unwrap();
    format!("{}MESAJ{}", &cikti[..bas], &cikti[son..])
}

fn her_kalipta(
    betik: Betik,
    kimlikli: bool,
    sinif: &str,
    tur: &str,
    asama: &str,
    kod: Option<u16>,
) {
    for kalip in KALIPLAR {
        assert_eq!(
            mesajsiz(&kos(kalip, betik, kimlikli)),
            beklenen(sinif, tur, asama, kod),
            "{kalip:?}"
        );
    }
}

#[test]
fn kabul_edilen_ileti_basarilidir() {
    for kalip in KALIPLAR {
        assert_eq!(kos(kalip, OLAGAN, false), "ok\n", "{kalip:?}");
    }
}

#[test]
fn ileti_sonundan_sonraki_4xx_kesin_gecici_rettir() {
    let betik = Betik {
        bitis: Some(450),
        ..OLAGAN
    };
    her_kalipta(betik, false, "geçici", "geçici_ret", "kabul", Some(450));
}

#[test]
fn ileti_sonundan_sonraki_5xx_kesin_kalici_rettir() {
    let betik = Betik {
        bitis: Some(550),
        ..OLAGAN
    };
    her_kalipta(betik, false, "kalıcı", "kalıcı_ret", "kabul", Some(550));
}

#[test]
fn ileti_sonundan_sonra_yanitsiz_kopma_teslim_belirsizligidir() {
    let betik = Betik {
        bitis: None,
        ..OLAGAN
    };
    her_kalipta(betik, false, "belirsiz", "teslim_belirsiz", "kabul", None);
}

#[test]
fn ileti_sonundan_sonraki_beklenmeyen_kod_teslim_belirsizligidir() {
    let betik = Betik {
        bitis: Some(354),
        ..OLAGAN
    };
    her_kalipta(betik, false, "belirsiz", "teslim_belirsiz", "kabul", None);
}

#[test]
fn alici_reddi_asamasiyla_ve_koduyla_ayrilir() {
    let betik = Betik {
        rcpt: 550,
        ..OLAGAN
    };
    her_kalipta(betik, false, "kalıcı", "kalıcı_ret", "alıcı", Some(550));
    let betik = Betik {
        rcpt: 452,
        ..OLAGAN
    };
    her_kalipta(betik, false, "geçici", "geçici_ret", "alıcı", Some(452));
}

#[test]
fn gonderen_ve_karsilama_reddi_gonderime_baslanmadan_ayrilir() {
    let betik = Betik {
        mail: 451,
        ..OLAGAN
    };
    her_kalipta(betik, false, "geçici", "geçici_ret", "gönderen", Some(451));
    let betik = Betik {
        karsilama: 421,
        ..OLAGAN
    };
    her_kalipta(betik, false, "geçici", "geçici_ret", "bağlantı", Some(421));
}

#[test]
fn kimlik_reddi_kalicidir_ve_parola_sizmaz() {
    let betik = Betik {
        auth: 535,
        ..OLAGAN
    };
    her_kalipta(betik, true, "kalıcı", "kalıcı_ret", "kimlik", Some(535));
}

#[test]
fn veri_komutuna_beklenmeyen_yanit_protokol_hatasidir() {
    let betik = Betik {
        data: 250,
        ..OLAGAN
    };
    her_kalipta(betik, false, "kalıcı", "protokol", "veri", None);
}

#[test]
fn dinlemeyen_kapi_baglanti_hatasidir() {
    let kapi = {
        let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
        dinleyici.local_addr().unwrap().port()
    };
    for kalip in KALIPLAR {
        let proje = Proje::yeni(kalip, kapi);
        assert_eq!(
            mesajsiz(&proje.calistir(&url(kapi, false))),
            beklenen("geçici", "bağlantı", "bağlantı", None),
            "{kalip:?}"
        );
    }
}

#[test]
fn gecersiz_ayar_aga_cikmadan_reddedilir() {
    for kalip in KALIPLAR {
        let proje = Proje::yeni(kalip, 9);
        assert_eq!(
            mesajsiz(&proje.calistir("http://gecersiz.invalid/")),
            beklenen("kalıcı", "geçersiz", "hazırlık", None),
            "{kalip:?}"
        );
    }
}

#[test]
fn gorunen_hata_metni_eski_sozlesmeyle_aynidir() {
    let betik = Betik {
        bitis: Some(550),
        ..OLAGAN
    };
    assert!(kos(Kalip::Duz, betik, false).contains(
        "\"mesaj\":\"E-posta gönderilemedi; ayar geçersiz veya gönderim sonucu belirsiz; ayrıntılar gizlendi; otomatik tekrar yok\""
    ));
    assert!(kos(Kalip::Ekli, betik, false).contains(
        "\"mesaj\":\"MIME e-posta gönderilemedi; sır içeren ayrıntılar gizlendi; otomatik tekrar yok\""
    ));
}

#[test]
fn kodlama_kapali_kume_disindaki_degeri_cozmez() {
    use dil::posta_ailesi::PostaHatasi;
    let ham = PostaHatasi::yeni("kalıcı_ret", "alıcı", Some(550)).kodla("görünen");
    let (hata, gorunen) = PostaHatasi::coz(&ham).unwrap();
    assert_eq!(
        (hata.tur, hata.asama, hata.kod),
        ("kalıcı_ret", "alıcı", Some(550))
    );
    assert_eq!(gorunen, "görünen");
    for bozuk in [
        ham.replace("kalıcı_ret", "uydurma"),
        ham.replace("alıcı", "uydurma"),
        ham.replace("550", "250"),
        ham.replace("550", "-"),
        ham.replace("|550", "|550|ek"),
        "düz metin".to_string(),
    ] {
        assert!(PostaHatasi::coz(&bozuk).is_none(), "{bozuk:?}");
    }
    let kodsuz = PostaHatasi::yeni("teslim_belirsiz", "kabul", None).kodla("");
    assert!(PostaHatasi::coz(&kodsuz.replace("|-", "|450")).is_none());
}

/// K-548: `?starttls=required` sunucusunun yükseltme anındaki davranışı.
#[derive(Clone, Copy, Debug)]
enum Yukseltme {
    Duyurmaz,
    Ret454,
    Kopar,
    GuvenilmezSertifika,
}

/// STARTTLS taklidi; şifresiz kanalda gördüğü komut adlarını döndürür.
fn starttls_sunucusu(kip: Yukseltme) -> (u16, std::thread::JoinHandle<Vec<String>>) {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let kapi = dinleyici.local_addr().unwrap().port();
    let is = std::thread::spawn(move || {
        let (baglanti, _) = dinleyici.accept().unwrap();
        baglanti
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        let mut yaz = baglanti.try_clone().unwrap();
        let mut oku = BufReader::new(baglanti);
        let mut komutlar = Vec::new();
        let _ = yaz.write_all(b"220 fixture\r\n");
        let mut satir = String::new();
        loop {
            satir.clear();
            if oku.read_line(&mut satir).unwrap_or(0) == 0 {
                return komutlar;
            }
            let komut = satir
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_uppercase();
            komutlar.push(komut.clone());
            match (komut.as_str(), kip) {
                ("EHLO", Yukseltme::Duyurmaz) => {
                    let _ = yaz.write_all(b"250-fixture\r\n250 AUTH PLAIN\r\n");
                }
                ("EHLO", _) => {
                    let _ = yaz.write_all(b"250-STARTTLS\r\n250 AUTH PLAIN\r\n");
                }
                ("STARTTLS", Yukseltme::Ret454) => {
                    let _ = yaz.write_all(b"454 fixture\r\n");
                }
                ("STARTTLS", Yukseltme::Kopar) => return komutlar,
                ("STARTTLS", Yukseltme::GuvenilmezSertifika) => {
                    let _ = yaz.write_all(b"220 fixture\r\n");
                    let kimlik = native_tls::Identity::from_pkcs12(
                        include_bytes!("fixtures/smtp-mime/server.p12"),
                        "zee-fixture",
                    )
                    .unwrap();
                    let kabul = native_tls::TlsAcceptor::new(kimlik).unwrap();
                    // İstemci fixture kökünü tanımaz. Sertifikayı el sıkışma içinde
                    // (macOS, Linux) ya da hemen ardından (Windows) reddeder; iki
                    // durumda da şifreli kanaldan tek bayt gelmemelidir. Kanal kapanır
                    // (0), hata verir ya da süre dolar; gelen bayt kayda geçer ve
                    // test istemci tanısını yazdıktan sonra komut listesinde düşer.
                    let tcp = oku.into_inner();
                    tcp.set_read_timeout(Some(std::time::Duration::from_secs(3)))
                        .unwrap();
                    if let Ok(mut kanal) = kabul.accept(tcp) {
                        let mut bayt = [0u8; 1];
                        if let Ok(1..) = std::io::Read::read(&mut kanal, &mut bayt) {
                            komutlar.push("ŞİFRELİ-KANALDA-BAYT".into());
                        }
                    }
                    return komutlar;
                }
                // Şifresiz kanalda başka komut gelirse yanıtla ki sızıntı kayda geçsin.
                _ => {
                    let _ = yaz.write_all(b"250 fixture\r\n");
                }
            }
        }
    });
    (kapi, is)
}

fn zorunlu_starttls_kos(kalip: Kalip, kip: Yukseltme, secenek: &str) -> (String, Vec<String>) {
    let (kapi, is) = starttls_sunucusu(kip);
    let proje = Proje::yeni(kalip, kapi);
    let cikti = proje.calistir(&format!("{}{secenek}", url(kapi, true)));
    (cikti, is.join().unwrap())
}

#[test]
fn zorunlu_starttls_loopbackte_sifresiz_devam_etmez() {
    for kalip in KALIPLAR {
        for kip in [
            Yukseltme::Duyurmaz,
            Yukseltme::Ret454,
            Yukseltme::Kopar,
            Yukseltme::GuvenilmezSertifika,
        ] {
            let (cikti, komutlar) = zorunlu_starttls_kos(kalip, kip, "&starttls=required");
            assert!(!cikti.starts_with("ok"), "{kalip:?} {kip:?}: {cikti}");
            assert!(
                cikti.contains("\"aşama\":\"tls\""),
                "{kalip:?} {kip:?}: {cikti}"
            );
            if matches!(kip, Yukseltme::GuvenilmezSertifika) {
                // İstemcinin tanısı platformdan bağımsızdır: sertifika reddi.
                assert_eq!(
                    mesajsiz(&cikti),
                    beklenen("güvenlik", "tls", "tls", None),
                    "{kalip:?}"
                );
            }
            // Kimlik, zarf ve ileti şifresiz kanala hiç çıkmaz; şifresiz tekrar yoktur.
            let beklenen: &[&str] = match kip {
                Yukseltme::Duyurmaz => &["EHLO"],
                _ => &["EHLO", "STARTTLS"],
            };
            let gorulen: Vec<&str> = komutlar
                .iter()
                .map(String::as_str)
                .filter(|komut| *komut != "QUIT")
                .collect();
            assert_eq!(gorulen, beklenen, "{kalip:?} {kip:?}: {cikti}");
        }
    }
}

#[test]
fn starttls_secenegi_verilmezse_loopback_istisnasi_surer() {
    // Geriye uyumluluk: seçenek yokken loopback'te duyurusuz sunucu eskisi gibi çalışır.
    let (cikti, komutlar) = zorunlu_starttls_kos(Kalip::Duz, Yukseltme::Duyurmaz, "");
    assert!(
        komutlar.iter().any(|komut| komut == "AUTH"),
        "{cikti} {komutlar:?}"
    );
}

// K-552: `e_posta_test_güven_kökü`. Kimlikler `fixtures/smtp-test-koku/`
// kümesindendir; ilgisiz kök K-546 zincirinin köküdür.
const SMTP_KOKU: &str = include_str!("fixtures/smtp-test-koku/kok.pem");
const SMTP_KIMLIGI: &[u8] = include_bytes!("fixtures/smtp-test-koku/gecerli.p12");
const YANLIS_AD: &[u8] = include_bytes!("fixtures/smtp-test-koku/yanlis-ad.p12");
const SURESI_DOLMUS: &[u8] = include_bytes!("fixtures/smtp-test-koku/suresi-dolmus.p12");
const ILGISIZ_KOK: &str = include_str!("fixtures/http-tls-zincir/kok.pem");

/// STARTTLS'i verilen kimlikle kuran sunucu. `true`: ileti TLS içinde kabul
/// edildi; `false`: el sıkışma kurulmadı ya da ileti gelmedi.
fn tls_sunucusu(p12: &'static [u8]) -> (u16, std::thread::JoinHandle<bool>) {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let kapi = dinleyici.local_addr().unwrap().port();
    let is = std::thread::spawn(move || {
        let (mut baglanti, _) = dinleyici.accept().unwrap();
        baglanti
            .set_read_timeout(Some(std::time::Duration::from_secs(10)))
            .unwrap();
        // Şifresiz bölüm bayt bayt okunur; TLS'e ait bayt tampona alınmaz.
        let satir_oku = |akis: &mut std::net::TcpStream| {
            let mut satir = Vec::new();
            let mut bayt = [0u8; 1];
            while !satir.ends_with(b"\r\n") {
                if std::io::Read::read(akis, &mut bayt).unwrap_or(0) == 0 {
                    break;
                }
                satir.push(bayt[0]);
            }
            String::from_utf8_lossy(&satir).to_ascii_uppercase()
        };
        let _ = baglanti.write_all(b"220 fixture\r\n");
        if !satir_oku(&mut baglanti).starts_with("EHLO") {
            return false;
        }
        let _ = baglanti.write_all(b"250-fixture\r\n250 STARTTLS\r\n");
        if !satir_oku(&mut baglanti).starts_with("STARTTLS") {
            return false;
        }
        let _ = baglanti.write_all(b"220 fixture\r\n");
        let kimlik = native_tls::Identity::from_pkcs12(p12, "zee-fixture").unwrap();
        let kabul = native_tls::TlsAcceptor::new(kimlik).unwrap();
        let Ok(akis) = kabul.accept(baglanti) else {
            return false;
        };
        let mut oku = BufReader::new(akis);
        let mut satir = String::new();
        let mut kabul_edildi = false;
        loop {
            satir.clear();
            if oku.read_line(&mut satir).unwrap_or(0) == 0 {
                return kabul_edildi;
            }
            let komut = satir.to_ascii_uppercase();
            let yanit: &[u8] = if komut.starts_with("AUTH") {
                b"235 fixture\r\n"
            } else if komut.starts_with("DATA") {
                let _ = oku.get_mut().write_all(b"354 fixture\r\n");
                loop {
                    satir.clear();
                    if oku.read_line(&mut satir).unwrap_or(0) == 0 {
                        return false;
                    }
                    if satir == ".\r\n" {
                        break;
                    }
                }
                kabul_edildi = true;
                b"250 fixture\r\n"
            } else if komut.starts_with("QUIT") {
                let _ = oku.get_mut().write_all(b"221 fixture\r\n");
                return kabul_edildi;
            } else {
                b"250 fixture\r\n"
            };
            let _ = oku.get_mut().write_all(yanit);
        }
    });
    (kapi, is)
}

/// Sunucunun kapısına giden proje; `bildirim` `KAPI` yerine o kapıyı alır ve
/// `proje.dil` sonuna eklenir. İki kök `test/` altında hazırdır.
fn koklu_proje(kalip: Kalip, kapi: u16, bildirim: &str) -> Proje {
    let proje = Proje::yeni(kalip, kapi);
    std::fs::create_dir(proje.0.join("test")).unwrap();
    std::fs::write(proje.0.join("test/smtp.pem"), SMTP_KOKU).unwrap();
    std::fs::write(proje.0.join("test/ilgisiz.pem"), ILGISIZ_KOK).unwrap();
    let yol = proje.0.join("proje.dil");
    let mut metin = std::fs::read_to_string(&yol).unwrap();
    metin.push_str(&bildirim.replace("KAPI", &kapi.to_string()));
    std::fs::write(&yol, metin).unwrap();
    proje
}

/// Çıktı ve sunucunun iletiyi TLS içinde kabul edip etmediği.
fn koklu_kos(kalip: Kalip, p12: &'static [u8], bildirim: &str) -> (String, bool) {
    let (kapi, is) = tls_sunucusu(p12);
    let proje = koklu_proje(kalip, kapi, bildirim);
    let cikti = proje.calistir(&format!("{}&starttls=required", url(kapi, true)));
    (cikti, is.join().unwrap())
}

const SMTP_KOK_BILDIRIMI: &str =
    "e_posta_test_güven_kökü \"smtp://127.0.0.1:KAPI test/smtp.pem\" olsun\n";
const ILGISIZ_KOK_BILDIRIMI: &str =
    "e_posta_test_güven_kökü \"smtp://127.0.0.1:KAPI test/ilgisiz.pem\" olsun\n";

fn tls_reddi_bekle(p12: &'static [u8], bildirim: &str, vaka: &str) {
    for kalip in KALIPLAR {
        let (cikti, kabul_edildi) = koklu_kos(kalip, p12, bildirim);
        assert!(!kabul_edildi, "{vaka} {kalip:?}: ileti gönderildi");
        assert_eq!(
            mesajsiz(&cikti),
            beklenen("güvenlik", "tls", "tls", None),
            "{vaka} {kalip:?}"
        );
    }
}

#[test]
fn sinama_koku_bildirilen_loopback_hedefinde_starttls_kurar() {
    for kalip in KALIPLAR {
        let (cikti, kabul_edildi) = koklu_kos(kalip, SMTP_KIMLIGI, SMTP_KOK_BILDIRIMI);
        assert_eq!(cikti, "ok\n", "{kalip:?}");
        assert!(kabul_edildi, "{kalip:?}");
    }
}

#[test]
fn sinama_koku_bildirilmezse_ya_da_baska_kokse_sertifika_reddedilir() {
    tls_reddi_bekle(SMTP_KIMLIGI, "", "bildirim yok");
    tls_reddi_bekle(SMTP_KIMLIGI, ILGISIZ_KOK_BILDIRIMI, "ilgisiz kök");
}

/// Kök yalnız bildirilen hedefindir: aynı makinedeki öteki kapı ona güvenmez.
#[test]
fn sinama_koku_baska_hedefe_tasinmaz() {
    let bildirim = "ağ_hedefleri \"smtp://127.0.0.1:KAPI\", \"smtp://127.0.0.1:1\", \"smtps://127.0.0.1:KAPI\", \"smtp://localhost:KAPI\" listesi olsun\n";
    for hedef in [
        "smtp://127.0.0.1:1",
        "smtps://127.0.0.1:KAPI",
        "smtp://localhost:KAPI",
    ] {
        let (kapi, is) = tls_sunucusu(SMTP_KIMLIGI);
        let proje = koklu_proje(Kalip::Duz, kapi, "");
        let yol = proje.0.join("proje.dil");
        let metin = std::fs::read_to_string(&yol).unwrap();
        let ilk = metin
            .lines()
            .filter(|satir| !satir.starts_with("ağ_hedefleri"))
            .collect::<Vec<_>>()
            .join("\n");
        let kok = format!("e_posta_test_güven_kökü \"{hedef} test/smtp.pem\" olsun\n");
        std::fs::write(
            &yol,
            format!("{ilk}\n{bildirim}{kok}").replace("KAPI", &kapi.to_string()),
        )
        .unwrap();
        let cikti = proje.calistir(&format!("{}&starttls=required", url(kapi, true)));
        assert!(!is.join().unwrap(), "{hedef}: ileti gönderildi");
        assert_eq!(
            mesajsiz(&cikti),
            beklenen("güvenlik", "tls", "tls", None),
            "{hedef}"
        );
    }
}

/// Kök güveni değiştirir, doğrulamayı değil: aynı kökün doğru adlı ve
/// geçerli yaprağı kabul edilirken yanlış adlı ve süresi dolmuş yaprak reddedilir.
#[test]
fn sinama_koku_ad_ve_sure_denetimini_kapatmaz() {
    tls_reddi_bekle(YANLIS_AD, SMTP_KOK_BILDIRIMI, "yanlış ad");
    tls_reddi_bekle(SURESI_DOLMUS, SMTP_KOK_BILDIRIMI, "süresi dolmuş");
}

#[test]
fn sinama_koku_bildirimi_loopback_disini_ve_bozuk_dosyayi_reddeder() {
    let kos = |bildirim: &str| {
        let proje = koklu_proje(Kalip::Duz, 2525, bildirim);
        let etiket = ["PRIVATE", "KEY"].join(" ");
        std::fs::write(
            proje.0.join("test/anahtar.pem"),
            format!("{SMTP_KOKU}-----BEGIN {etiket}-----\nMAA=\n-----END {etiket}-----\n"),
        )
        .unwrap();
        let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
            .current_dir(&proje.0)
            .args(["çalıştır", "."])
            .env("ZEE_K545_SMTP", url(2525, true))
            .output()
            .unwrap();
        assert!(!cikti.status.success(), "{bildirim}");
        assert!(cikti.stdout.is_empty(), "{bildirim}");
        String::from_utf8_lossy(&cikti.stderr).into_owned()
    };
    for hedef in [
        "smtp://example.invalid:2525 test/smtp.pem",
        "https://127.0.0.1:2525 test/smtp.pem",
        "smtp://127.0.0.1:2526 test/smtp.pem",
        "smtp://127.0.0.1:2525 ../smtp.pem",
        "smtp://127.0.0.1:2525",
    ] {
        let hata = kos(&format!("e_posta_test_güven_kökü \"{hedef}\" olsun\n"));
        assert!(hata.contains("P015"), "{hedef}: {hata}");
    }
    for (dosya, neden) in [
        ("yok.pem", "okunamadı"),
        ("anahtar.pem", "özel anahtar koyma"),
    ] {
        let hata = kos(&format!(
            "e_posta_test_güven_kökü \"smtp://127.0.0.1:2525 test/{dosya}\" olsun\n"
        ));
        assert!(hata.contains(neden), "{dosya}: {hata}");
    }
}
