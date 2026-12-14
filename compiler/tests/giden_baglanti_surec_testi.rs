//! K-397 (RFC-0044 B4a, ADR-173): gerçek `dil` süreci + gerçek TCP ile giden
//! bağlantı ve istemci STARTTLS. Test sunucusu bu süreçte rustls ile koşar;
//! sertifikalar test anında `openssl` ile üretilir (depoda özel anahtar yok).
//! Geçerli zincir, yanlış SNI, kendinden imzalı ve süresi dolmuş sertifika;
//! SPKI özeti openssl'in bağımsız hesabıyla karşılaştırılır. `ZEE_TEST_TLS_KOKLERI`
//! yalnız hata ayıklama derlemesinde okunur.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

static SIRA: AtomicUsize = AtomicUsize::new(0);

fn gecici(on_ek: &str) -> PathBuf {
    let kok = PathBuf::from("/tmp").join(format!(
        "{on_ek}-{}-{}",
        std::process::id(),
        SIRA.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&kok).unwrap();
    kok
}

fn openssl(kok: &Path, argumanlar: &[&str]) -> Vec<u8> {
    let cikti = Command::new("openssl")
        .args(argumanlar)
        .current_dir(kok)
        .output()
        .expect("openssl bulunamadı (TLS testleri test sertifikasını openssl ile üretir)");
    assert!(
        cikti.status.success(),
        "openssl {argumanlar:?}: {}",
        String::from_utf8_lossy(&cikti.stderr)
    );
    cikti.stdout
}

struct Kimlikler {
    kok: PathBuf,
}

impl Drop for Kimlikler {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.kok);
    }
}

impl Kimlikler {
    fn yol(&self, ad: &str) -> PathBuf {
        self.kok.join(ad)
    }

    fn oku(&self, ad: &str) -> Vec<u8> {
        std::fs::read(self.yol(ad)).unwrap()
    }

    /// `ad`.pem yaprağının SPKI SHA-256'sı (openssl ile bağımsız).
    fn spki_sha256(&self, ad: &str) -> String {
        let pem = self.yol(&format!("{ad}.pem"));
        let anahtar = openssl(
            &self.kok,
            &["x509", "-in", pem.to_str().unwrap(), "-pubkey", "-noout"],
        );
        std::fs::write(self.yol(&format!("{ad}.pub")), anahtar).unwrap();
        openssl(
            &self.kok,
            &[
                "pkey",
                "-pubin",
                "-in",
                &format!("{ad}.pub"),
                "-outform",
                "DER",
                "-out",
                &format!("{ad}.spki"),
            ],
        );
        let der = self.oku(&format!("{ad}.spki"));
        let dgst = openssl(&self.kok, &["dgst", "-sha256", "-r", &format!("{ad}.spki")]);
        assert!(!der.is_empty());
        String::from_utf8(dgst)
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .to_string()
    }
}

const EC: [&str; 5] = [
    "-newkey",
    "ec",
    "-pkeyopt",
    "ec_paramgen_curve:prime256v1",
    "-nodes",
];

/// Test CA ve üç yaprak: `gecerli` (mx.zee.test, CA imzalı), `dolmus`
/// (aynı ad, süresi 2020'de bitti), `kendi` (kendinden imzalı).
fn kimlikler() -> Kimlikler {
    let kok = gecici("zk397k");
    let mut ca = vec!["req", "-x509"];
    ca.extend(EC);
    ca.extend([
        "-keyout",
        "ca.key",
        "-out",
        "ca.pem",
        "-days",
        "2",
        "-subj",
        "/CN=Zee K397 Test CA",
        "-addext",
        "basicConstraints=critical,CA:TRUE",
        "-addext",
        "keyUsage=critical,keyCertSign,cRLSign",
        "-addext",
        "subjectKeyIdentifier=hash",
    ]);
    openssl(&kok, &ca);
    std::fs::write(
        kok.join("ek.cnf"),
        "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:mx.zee.test\nsubjectKeyIdentifier=hash\nauthorityKeyIdentifier=keyid,issuer\n",
    )
    .unwrap();
    // `openssl x509 -req -not_before/-not_after` yalnız OpenSSL 3.4+'tadır
    // (ubuntu-24.04 3.0); geçmiş tarihli yaprak her sürümde bulunan
    // `openssl ca -startdate/-enddate` ile imzalanır.
    std::fs::write(
        kok.join("ca.cnf"),
        "[ca]\ndefault_ca=zk\n[zk]\ndatabase=index.txt\nnew_certs_dir=.\nserial=serial\ndefault_md=sha256\npolicy=pol\nunique_subject=no\n[pol]\ncommonName=supplied\n",
    )
    .unwrap();
    std::fs::write(kok.join("index.txt"), "").unwrap();
    std::fs::write(kok.join("serial"), "1000\n").unwrap();
    for ad in ["gecerli", "dolmus"] {
        let mut istek = vec!["req"];
        istek.extend(EC);
        let anahtar = format!("{ad}.key");
        let csr = format!("{ad}.csr");
        istek.extend([
            "-keyout",
            &anahtar,
            "-out",
            &csr,
            "-subj",
            "/CN=mx.zee.test",
        ]);
        openssl(&kok, &istek);
        let pem = format!("{ad}.pem");
        let mut imza = vec![
            "ca", "-batch", "-notext", "-config", "ca.cnf", "-cert", "ca.pem", "-keyfile",
            "ca.key", "-in", &csr, "-out", &pem, "-extfile", "ek.cnf",
        ];
        if ad == "dolmus" {
            imza.extend([
                "-startdate",
                "20190101000000Z",
                "-enddate",
                "20200101000000Z",
            ]);
        } else {
            imza.extend(["-days", "2"]);
        }
        openssl(&kok, &imza);
    }
    let mut kendi = vec!["req", "-x509"];
    kendi.extend(EC);
    kendi.extend([
        "-keyout",
        "kendi.key",
        "-out",
        "kendi.pem",
        "-days",
        "2",
        "-subj",
        "/CN=mx.zee.test",
        "-addext",
        "subjectAltName=DNS:mx.zee.test",
        // openssl varsayılanı CA:TRUE'dur; webpki onu `geçersiz_sertifika`
        // (CA uç sertifika olarak) sayar. Tipik kendinden imzalı MX yaprağı:
        "-addext",
        "basicConstraints=critical,CA:FALSE",
    ]);
    openssl(&kok, &kendi);
    Kimlikler { kok }
}

fn sunucu_yapilandirmasi(k: &Kimlikler, ad: &str) -> Arc<rustls::ServerConfig> {
    sunucu_zinciri(k, ad, if ad == "kendi" { &[] } else { &["ca"] })
}

fn sunucu_zinciri(k: &Kimlikler, ad: &str, ekler: &[&str]) -> Arc<rustls::ServerConfig> {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    let mut zincir: Vec<CertificateDer<'static>> =
        CertificateDer::pem_slice_iter(&k.oku(&format!("{ad}.pem")))
            .collect::<Result<_, _>>()
            .unwrap();
    for ek in ekler {
        zincir.extend(
            CertificateDer::pem_slice_iter(&k.oku(&format!("{ek}.pem"))).map(Result::unwrap),
        );
    }
    let anahtar = PrivateKeyDer::from_pem_slice(&k.oku(&format!("{ad}.key"))).unwrap();
    Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(zincir, anahtar)
        .unwrap(),
    )
}

fn satir(okuyucu: &mut impl BufRead) -> String {
    let mut metin = String::new();
    okuyucu.read_line(&mut metin).unwrap();
    metin.trim_end().to_string()
}

/// Tek oturumluk SMTP benzeri sunucu: 220 → EHLO/250 → STARTTLS/220 →
/// TLS → NOOP/250 tls-ok. Dönen dizi sunucunun aldığı satırlardır.
fn smtp_sunucusu(yapilandirma: Arc<rustls::ServerConfig>) -> (SocketAddr, JoinHandle<Vec<String>>) {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = dinleyici.local_addr().unwrap();
    let is = std::thread::spawn(move || {
        let (akis, _) = dinleyici.accept().unwrap();
        akis.set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        let mut alinan = Vec::new();
        let mut yazici = akis.try_clone().unwrap();
        let mut okuyucu = BufReader::new(akis.try_clone().unwrap());
        yazici.write_all(b"220 mx.zee.test ESMTP\r\n").unwrap();
        alinan.push(satir(&mut okuyucu));
        yazici.write_all(b"250 mx.zee.test\r\n").unwrap();
        alinan.push(satir(&mut okuyucu));
        yazici.write_all(b"220 2.0.0 hazir\r\n").unwrap();
        let oturum = rustls::ServerConnection::new(yapilandirma).unwrap();
        let mut tls = rustls::StreamOwned::new(oturum, akis);
        let mut tls_satir = Vec::new();
        let mut bayt = [0u8; 1];
        loop {
            match tls.read(&mut bayt) {
                Ok(1) if bayt[0] == b'\n' => {
                    let _ = tls.write_all(b"250 tls-ok\r\n");
                    let _ = tls.flush();
                    break;
                }
                Ok(1) => tls_satir.push(bayt[0]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    panic!("TLS istemcisi sunucunun zaman aşımını bekledi: {e}")
                }
                _ => break,
            }
        }
        alinan.push(String::from_utf8_lossy(&tls_satir).trim_end().to_string());
        std::thread::sleep(Duration::from_millis(200));
        alinan
    });
    (adres, is)
}

struct Proje {
    kok: PathBuf,
}

impl Drop for Proje {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.kok);
    }
}

fn proje(hedefler: &str, kaynak: &str) -> Proje {
    let kok = gecici("zk397p");
    std::fs::write(
        kok.join("proje.dil"),
        format!(
            "proje \"giden\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ\", \"yerel-ağ\", \"dosya-okuma\" listesi olsun\nağ_hedefleri {hedefler} listesi olsun\n"
        ),
    )
    .unwrap();
    std::fs::write(kok.join("ana.dil"), kaynak).unwrap();
    Proje { kok }
}

fn calistir(p: &Proje, kokler: Option<&Path>) -> (Vec<String>, String) {
    let mut komut = Command::new(env!("CARGO_BIN_EXE_dil"));
    komut
        .arg("çalıştır")
        .arg(&p.kok)
        .current_dir(&p.kok)
        .env_remove("CREDENTIALS_DIRECTORY")
        .env_remove("ZEE_TEST_TLS_KOKLERI");
    if let Some(kokler) = kokler {
        komut.env("ZEE_TEST_TLS_KOKLERI", kokler);
    }
    let cikti = komut.output().unwrap();
    (
        String::from_utf8_lossy(&cikti.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        String::from_utf8_lossy(&cikti.stderr).into_owned(),
    )
}

fn tls_kaynagi(adres: SocketAddr, sni: &str) -> String {
    format!(
        r#"sonuç "{adres}" adresine bağlanmayı dene olsun
sonuç başarılıysa
    selam bağlantıdan satır okumayı dene olsun
    selam başarılıysa
        selamın değeri yaz
    bağlantıya "EHLO gonderen.zee.test" satırını yaz
    ehlo bağlantıdan satır okumayı 5 saniye içinde dene olsun
    bağlantıya "STARTTLS" satırını yaz
    hazır bağlantıdan satır okumayı dene olsun
    tls bağlantıda TLS istemcisi başlatmayı dene "{sni}" ile olsun
    tls başarılıysa
        rapor tlsin değeri olsun
        raporun "doğrulandı" değeri yaz
        raporun "doğrulama_hatası" değeri yaz
        raporun "sürüm" değeri yaz
        raporun "spki_sha256" değeri yaz
        raporun "zincir_spki_sha256" değeri yaz
        bağlantıya "NOOP" satırını yaz
        noop bağlantıdan satır okumayı dene olsun
        noop başarılıysa
            noopun değeri yaz
    değilse
        hata tlsin hatası olsun
        veri hatanın verisi olsun
        "tls hatası: " ile verinin "tür" değeri yaz
    bağlantıyı kapat
değilse
    hata sonucun hatası olsun
    veri hatanın verisi olsun
    "bağlanma hatası: " ile verinin "tür" değeri yaz
"#
    )
}

fn tls_kosusu(sertifika: &str, sni: &str) -> (Vec<String>, Vec<String>, Kimlikler) {
    let k = kimlikler();
    let (adres, is) = smtp_sunucusu(sunucu_yapilandirmasi(&k, sertifika));
    let p = proje(&format!("\"tcp://{adres}\""), &tls_kaynagi(adres, sni));
    let (cikti, hata) = calistir(&p, Some(&k.yol("ca.pem")));
    let alinan = is.join().unwrap_or_default();
    assert!(!cikti.is_empty(), "çıktı yok; stderr: {hata}");
    (cikti, alinan, k)
}

#[test]
fn gecerli_zincir_dogrulanir_spki_openssl_ile_esit_ve_tls_ustunden_konusur() {
    let (cikti, alinan, k) = tls_kosusu("gecerli", "mx.zee.test");
    let spki = k.spki_sha256("gecerli");
    assert_eq!(cikti[0], "220 mx.zee.test ESMTP");
    assert_eq!(&cikti[1..3], ["evet", ""], "{cikti:?}");
    assert!(cikti[3].starts_with("TLSv1_"), "{cikti:?}");
    assert_eq!(cikti[4], spki);
    let zincir: Vec<&str> = cikti[5].split(' ').collect();
    assert_eq!(zincir.len(), 2, "yaprak + CA");
    assert_eq!(zincir[0], spki);
    assert_eq!(cikti[6], "250 tls-ok");
    assert_eq!(alinan, vec!["EHLO gonderen.zee.test", "STARTTLS", "NOOP"]);
}

#[test]
fn yanlis_sni_kendinden_imzali_ve_suresi_dolmus_acik_hata_verir() {
    for (sertifika, sni, neden) in [
        ("gecerli", "baska.zee.test", "ad_uyuşmuyor"),
        ("kendi", "mx.zee.test", "bilinmeyen_yayıncı"),
        ("dolmus", "mx.zee.test", "süresi_dolmuş"),
    ] {
        let (cikti, alinan, k) = tls_kosusu(sertifika, sni);
        assert_eq!(
            &cikti[1..3],
            ["hayır", neden],
            "{sertifika}/{sni}: {cikti:?}"
        );
        // El sıkışma tamamlandı (DANE/fırsatçı TLS), SPKI yine raporlandı.
        assert_eq!(cikti[4], k.spki_sha256(sertifika), "{sertifika}");
        assert_eq!(cikti.last().unwrap(), "250 tls-ok");
        assert_eq!(alinan.last().unwrap(), "NOOP");
    }
}

#[test]
fn kok_verilmezse_test_ca_tanimsiz_kalir() {
    let k = kimlikler();
    let (adres, is) = smtp_sunucusu(sunucu_yapilandirmasi(&k, "gecerli"));
    let p = proje(
        &format!("\"tcp://{adres}\""),
        &tls_kaynagi(adres, "mx.zee.test"),
    );
    let (cikti, hata) = calistir(&p, None);
    let _ = is.join();
    assert_eq!(
        &cikti[1..3],
        ["hayır", "bilinmeyen_yayıncı"],
        "{cikti:?} {hata}"
    );
}

#[test]
fn joker_yerel_adrese_gercek_soket_acmaz_ve_izinsiz_kapi_reddedilir() {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    dinleyici.set_nonblocking(true).unwrap();
    let adres = dinleyici.local_addr().unwrap();
    let kaynak = format!(
        "{}{}",
        tls_kaynagi(adres, "mx.zee.test"),
        tls_kaynagi("127.0.0.1:25".parse().unwrap(), "mx.zee.test")
    );
    let p = proje("\"tcp://*:25\"", &kaynak);
    let (cikti, hata) = calistir(&p, None);
    assert_eq!(
        cikti,
        vec![
            "bağlanma hatası: hedef_yasak",
            "bağlanma hatası: hedef_yasak"
        ],
        "{hata}"
    );
    assert_eq!(
        dinleyici.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock,
        "hiç bağlantı açılmamalı"
    );
}

#[test]
fn duz_giden_baglantida_parca_aktarim_ve_sureli_okuma_calisir() {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = dinleyici.local_addr().unwrap();
    let is = std::thread::spawn(move || {
        let (mut akis, _) = dinleyici.accept().unwrap();
        akis.set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        akis.write_all(b"220 hazir\r\n").unwrap();
        let mut alinan = Vec::new();
        let mut parca = [0u8; 256];
        while !alinan.ends_with(b"SON\r\n") {
            match akis.read(&mut parca) {
                Ok(0) | Err(_) => break,
                Ok(n) => alinan.extend_from_slice(&parca[..n]),
            }
        }
        // Yanıt vermeden bekle: istemcinin 1 sn'lik okuması zaman aşımına düşer.
        std::thread::sleep(Duration::from_millis(2500));
        let _ = akis.write_all(b"250 gec\r\n");
        std::thread::sleep(Duration::from_millis(300));
        alinan
    });
    let kaynak = format!(
        r#"sonuç "{adres}" adresine bağlanmayı dene olsun
sonuç başarılıysa
    selam bağlantıdan satır okumayı dene olsun
    selam başarılıysa
        selamın değeri yaz
    parça bağlantıya "DATA" parçasını yazmayı dene olsun
    parça başarılıysa
        bağlantıya "" satırını yaz
    aktarım bağlantıya "ileti.txt" dosyasını aktarmayı dene olsun
    aktarım başarılıysa
        "aktarılan " ile aktarımın değeri yaz
    bağlantıya "SON" satırını yaz
    bekleme bağlantıdan satır okumayı 1 saniye içinde dene olsun
    bekleme başarısızsa
        hata beklemenin hatası olsun
        veri hatanın verisi olsun
        verinin "tür" değeri yaz
    ikinci bağlantıdan satır okumayı dene olsun
    ikinci başarılıysa
        ikincinin değeri yaz
    bağlantıyı kapat
"#
    );
    let p = proje(&format!("\"tcp://{adres}\""), &kaynak);
    std::fs::write(p.kok.join("ileti.txt"), "Konu: deneme\r\n\r\ngövde\r\n").unwrap();
    let (cikti, hata) = calistir(&p, None);
    let alinan = is.join().unwrap();
    assert_eq!(
        cikti,
        vec!["220 hazir", "aktarılan 24", "zaman_aşımı", "250 gec"],
        "{hata}"
    );
    assert_eq!(
        String::from_utf8(alinan).unwrap(),
        "DATA\r\nKonu: deneme\r\n\r\ngövde\r\nSON\r\n"
    );
}

/// Kütüphaneden bağımsız başvuru: bit tamponlu kodlama, 76'da bir CRLF.
fn basvuru_base64_satirli(veri: &[u8]) -> Vec<u8> {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut kod, mut tampon, mut bit) = (Vec::with_capacity(veri.len() / 3 * 4 + 4), 0u32, 0u32);
    for &b in veri {
        tampon = ((tampon << 8) | u32::from(b)) & 0xffff;
        bit += 8;
        while bit >= 6 {
            bit -= 6;
            kod.push(A[((tampon >> bit) & 63) as usize]);
        }
    }
    if bit > 0 {
        kod.push(A[((tampon << (6 - bit)) & 63) as usize]);
    }
    while kod.len() % 4 != 0 {
        kod.push(b'=');
    }
    let mut cikti = Vec::with_capacity(kod.len() + kod.len() / 38 + 2);
    for satir in kod.chunks(76) {
        cikti.extend_from_slice(satir);
        cikti.extend_from_slice(b"\r\n");
    }
    cikti
}

/// K-428 (ZM-F056): gövde boyu; base64 çıktısı ~8,1 MB. Yerel döngüde
/// çekirdek gönderme tamponu kendiliğinden 4 MB'a kadar büyür (macOS
/// `autosndbufmax`, Linux `tcp_wmem`); gövde ondan büyük olmalı ki istemci
/// son parçada da geri basınç altında kalsın.
const GERI_BASINC_GOVDESI: usize = 6 * 1024 * 1024;

/// Yavaş okuyan alıcının davranışı.
#[derive(Clone, Copy, PartialEq)]
enum Alici {
    /// Bütün gövdeyi yavaş okur, `.` satırından sonra `250` yanıtı verir.
    Tam,
    /// İlk 64 KiB'tan sonra okumadan bağlantıyı kapatır.
    ErkenKapat,
}

/// K-428 (ZM-F056): küçük alma tamponlu, önce susan sonra yavaş okuyan
/// SMTP benzeri alıcı (yüksek RTT'li MX'in yerel benzeri). `tls` doluysa
/// `STARTTLS` sonrası TLS üstünden okur. Dönen: alınan gövde ve sonlandırıcı
/// görüldü mü.
fn yavas_alici(
    tls: Option<Arc<rustls::ServerConfig>>,
    davranis: Alici,
) -> (SocketAddr, JoinHandle<(Vec<u8>, bool)>) {
    use std::os::fd::AsRawFd;
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let boy: libc::c_int = 16 * 1024;
    // SAFETY: setsockopt receives a live listener fd and a pointer/size pair
    // describing a local c_int that outlives the call.
    let sonuc = unsafe {
        libc::setsockopt(
            dinleyici.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_RCVBUF,
            (&boy as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        )
    };
    assert_eq!(sonuc, 0, "SO_RCVBUF");
    let adres = dinleyici.local_addr().unwrap();
    let is = std::thread::spawn(move || {
        let (mut akis, _) = dinleyici.accept().unwrap();
        akis.set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        akis.write_all(b"220 mx.zee.test ESMTP\r\n").unwrap();
        let mut akis: Box<dyn ReadWrite> = match tls {
            None => Box::new(akis),
            Some(yapilandirma) => {
                let mut okuyucu = BufReader::new(akis.try_clone().unwrap());
                assert_eq!(satir(&mut okuyucu), "STARTTLS");
                akis.write_all(b"220 2.0.0 hazir\r\n").unwrap();
                let oturum = rustls::ServerConnection::new(yapilandirma).unwrap();
                Box::new(rustls::StreamOwned::new(oturum, akis))
            }
        };
        // Önce sus: istemcinin soket, TLS ve giden tamponları dolsun.
        std::thread::sleep(Duration::from_millis(1500));
        let mut alinan = Vec::new();
        let mut parca = [0u8; 4 * 1024];
        let sonlandi = loop {
            if alinan.ends_with(b"\r\n.\r\n") {
                break true;
            }
            if davranis == Alici::ErkenKapat && alinan.len() >= 64 * 1024 {
                return (alinan, false);
            }
            match akis.read(&mut parca) {
                Ok(0) | Err(_) => break false,
                Ok(n) => alinan.extend_from_slice(&parca[..n]),
            }
            // Yavaş okuyucu: istemci kalıcı olarak geri basınç altında kalır.
            std::thread::sleep(Duration::from_millis(2));
        };
        if sonlandi {
            let _ = akis.write_all(b"250 2.0.0 kabul\r\n");
            let _ = akis.flush();
            std::thread::sleep(Duration::from_millis(300));
        }
        (alinan, sonlandi)
    });
    (adres, is)
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

/// ZeeMail DATA akışı: (STARTTLS →) gövde base64 satırlarıyla, `.` satırı,
/// sonra yanıt satırı. Yanıt beklemesi 15 sn; geri basınçta kalan çıktı bu
/// sürede boşalmazsa `zaman_aşımı` görülür.
fn geri_basinc_kaynagi(adres: SocketAddr, tls: bool) -> String {
    let yukseltme = if tls {
        "    bağlantıya \"STARTTLS\" satırını yaz\n    hazır bağlantıdan satır okumayı dene olsun\n    tls bağlantıda TLS istemcisi başlatmayı dene \"mx.zee.test\" ile olsun\n    tls başarılıysa\n        \"tls tamam\" yaz\n"
    } else {
        ""
    };
    format!(
        r#"sonuç "{adres}" adresine bağlanmayı dene olsun
sonuç başarılıysa
    selam bağlantıdan satır okumayı dene olsun
{yukseltme}    aktarım "ileti.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
    aktarım başarılıysa
        "aktarılan " ile aktarımın değeri yaz
    değilse
        hata aktarımın hatası olsun
        veri hatanın verisi olsun
        "aktarım hatası: " ile verinin "tür" değeri yaz
    bağlantıya "." satırını yaz
    yanıt bağlantıdan satır okumayı 15 saniye içinde dene olsun
    yanıt başarılıysa
        yanıtın değeri yaz
    değilse
        hata yanıtın hatası olsun
        veri hatanın verisi olsun
        "yanıt hatası: " ile verinin "tür" değeri yaz
    bağlantıyı kapat
"#
    )
}

fn geri_basinc_kosusu(tls: bool, davranis: Alici) -> (Vec<String>, Vec<u8>, bool, Vec<u8>) {
    let k = kimlikler();
    let yapilandirma = tls.then(|| sunucu_yapilandirmasi(&k, "gecerli"));
    let (adres, is) = yavas_alici(yapilandirma, davranis);
    let p = proje(
        &format!("\"tcp://{adres}\""),
        &geri_basinc_kaynagi(adres, tls),
    );
    let govde: Vec<u8> = (0..GERI_BASINC_GOVDESI as u64)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    std::fs::write(p.kok.join("ileti.bin"), &govde).unwrap();
    let (cikti, hata) = calistir(&p, tls.then(|| k.yol("ca.pem")).as_deref());
    let (alinan, sonlandi) = is.join().unwrap();
    assert!(!cikti.is_empty(), "çıktı yok; stderr: {hata}");
    (cikti, alinan, sonlandi, basvuru_base64_satirli(&govde))
}

fn geri_basinc_tam_ulasir(tls: bool) {
    let (cikti, alinan, sonlandi, kodlu) = geri_basinc_kosusu(tls, Alici::Tam);
    let mut beklenen = Vec::new();
    if tls {
        beklenen.push("tls tamam".into());
    }
    beklenen.push(format!("aktarılan {}", kodlu.len()));
    beklenen.push("250 2.0.0 kabul".into());
    assert_eq!(cikti, beklenen, "tls={tls}");
    assert!(sonlandi, "alıcı `.` satırını görmedi");
    let mut tam = kodlu;
    tam.extend_from_slice(b".\r\n");
    assert_eq!(alinan.len(), tam.len(), "tls={tls}: alınan bayt");
    assert!(
        alinan == tam,
        "tls={tls}: alınan gövde base64 başvurusundan farklı"
    );
}

/// K-428 (ZM-F056): STARTTLS sonrası yavaş okuyan alıcıya ~8 MB base64
/// gövde + `.` satırı; yanıt beklenirken rustls'te ve giden tamponda kalan
/// kayıtlar boşalır. Düzeltme öncesi istemci yalnız POLLIN beklerdi: gövde
/// yarıda kalır, yanıt `zaman_aşımı` olurdu.
#[test]
fn starttls_sonrasi_yavas_aliciya_buyuk_govde_yanit_beklerken_bosalir() {
    geri_basinc_tam_ulasir(true);
}

/// K-428: aynı açık düz TCP'de giden tamponda kalan son parça için.
#[test]
fn duz_tcp_yavas_aliciya_buyuk_govde_yanit_beklerken_bosalir() {
    geri_basinc_tam_ulasir(false);
}

/// K-428 olumsuz: alıcı gövdenin ortasında kapatırsa istemci yanıt için
/// süresini beklemez (`zaman_aşımı` değil); kırık bağlantı hatası görünür
/// ve sahte `250` yoktur.
#[test]
fn yavas_alici_govde_ortasinda_kapatirsa_hata_doner_asili_kalmaz() {
    for tls in [true, false] {
        let (cikti, alinan, sonlandi, kodlu) = geri_basinc_kosusu(tls, Alici::ErkenKapat);
        assert!(!sonlandi);
        assert!(alinan.len() < kodlu.len());
        assert!(
            !cikti.iter().any(|satir| satir.starts_with("250")),
            "tls={tls}: {cikti:?}"
        );
        let son = cikti.last().unwrap();
        assert!(
            son.starts_with("yanıt hatası: ") || son.starts_with("aktarım hatası: "),
            "tls={tls}: {cikti:?}"
        );
        assert!(
            !son.ends_with("zaman_aşımı"),
            "tls={tls}: kapanış zaman aşımı beklemeden görülmeli: {cikti:?}"
        );
    }
}

fn dane_kimlikleri() -> Kimlikler {
    let k = kimlikler();
    // Aynı ada ve anahtara rağmen CA olmayan ve sertifika imzalayamayan
    // adaylar. Yalnızca rustls kök deposuna eklenmeleri yetki kanıtlamaz.
    openssl(
        &k.kok,
        &[
            "req",
            "-new",
            "-key",
            "ca.key",
            "-subj",
            "/CN=Zee K397 Test CA",
            "-out",
            "ca.csr",
        ],
    );
    for (ad, ca) in [("uc", "FALSE"), ("izinsiz", "TRUE")] {
        std::fs::write(
            k.yol("red.cnf"),
            format!("basicConstraints=critical,CA:{ca}\nkeyUsage=critical,digitalSignature\n"),
        )
        .unwrap();
        openssl(
            &k.kok,
            &[
                "x509",
                "-req",
                "-in",
                "ca.csr",
                "-signkey",
                "ca.key",
                "-days",
                "2",
                "-extfile",
                "red.cnf",
                "-out",
                &format!("{ad}.pem"),
            ],
        );
    }
    // Yabancı CA aynı isme sahip ama yaprağı imzalamamış.
    std::fs::write(k.yol("baska.pem"), kimlikler().oku("ca.pem")).unwrap();
    let mut ara = vec!["req", "-new"];
    ara.extend(EC);
    ara.extend([
        "-keyout",
        "ara.key",
        "-out",
        "ara.csr",
        "-subj",
        "/CN=Zee Ara CA",
    ]);
    openssl(&k.kok, &ara);
    std::fs::write(k.yol("ara.cnf"), "basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign,cRLSign\nsubjectKeyIdentifier=hash\n").unwrap();
    openssl(
        &k.kok,
        &[
            "x509",
            "-req",
            "-in",
            "ara.csr",
            "-CA",
            "ca.pem",
            "-CAkey",
            "ca.key",
            "-set_serial",
            "15",
            "-days",
            "2",
            "-extfile",
            "ara.cnf",
            "-out",
            "ara.pem",
        ],
    );
    openssl(
        &k.kok,
        &[
            "x509",
            "-req",
            "-in",
            "gecerli.csr",
            "-CA",
            "ara.pem",
            "-CAkey",
            "ara.key",
            "-set_serial",
            "16",
            "-days",
            "2",
            "-extfile",
            "ek.cnf",
            "-out",
            "arali.pem",
        ],
    );
    std::fs::copy(k.yol("gecerli.key"), k.yol("arali.key")).unwrap();
    k
}

fn sertifika_sha256(k: &Kimlikler, ad: &str) -> String {
    openssl(
        &k.kok,
        &[
            "x509",
            "-in",
            &format!("{ad}.pem"),
            "-outform",
            "DER",
            "-out",
            "cert.der",
        ],
    );
    let ozet = openssl(&k.kok, &["dgst", "-sha256", "-r", "cert.der"]);
    String::from_utf8(ozet)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_string()
}

fn dane_kosusu(
    k: &Kimlikler,
    uc: &str,
    ekler: &[&str],
    sni: &str,
    tlsa_adayi: &str,
    yollar: &[&str],
) {
    let der = sertifika_sha256(k, tlsa_adayi);
    let spki = k.spki_sha256(tlsa_adayi);
    let (adres, is) = smtp_sunucusu(sunucu_zinciri(k, uc, ekler));
    let kaynak = format!(
        r#"{denetim}
sonuç "{adres}" adresine bağlanmayı dene olsun
sonuç başarılıysa
    selam bağlantıdan satır okumayı dene olsun
    bağlantıya "EHLO gonderen.zee.test" satırını yaz
    ehlo bağlantıdan satır okumayı dene olsun
    bağlantıya "STARTTLS" satırını yaz
    hazır bağlantıdan satır okumayı dene olsun
    tls bağlantıda TLS istemcisi başlatmayı dene "{sni}" ile olsun
    tls başarılıysa
        rapor tlsin değeri olsun
        raporun "doğrulandı" değeri yaz
        raporun "dane_ta_sha256" değeri yaz
        raporun "dane_ta_spki_sha256" değeri yaz
        ilk rapor ve doğru ve doğru ve "2 0 1" ve "{der}" ile çapayı denetle olsun
        son rapor ve doğru ve doğru ve "2 1 1" ve "{spki}" ile çapayı denetle olsun
        ilk yaz
        son yaz
        rapor ve yanlış ve doğru ve "2 0 1" ve "{der}" ile çapayı denetle yaz
        rapor ve doğru ve yanlış ve "2 1 1" ve "{spki}" ile çapayı denetle yaz
        rapor ve doğru ve doğru ve "2 1 2" ve "{spki}" ile çapayı denetle yaz
        ilk "eşleşti" ye eşitse ve son "eşleşti" ye eşitse
            bağlantıya "NOOP" satırını yaz
            noop bağlantıdan satır okumayı dene olsun
            noop başarılıysa
                noopun değeri yaz
    bağlantıyı kapat
"#,
        denetim = include_str!("../../dogfood/urun-h/korpus/zm-f041-dane-ta.dil")
    );
    // Bu denemede özel CA PKIX deposuna hiç eklenmez.
    let p = proje(&format!("\"tcp://{adres}\""), &kaynak);
    let (cikti, hata) = calistir(&p, None);
    assert!(!cikti.is_empty(), "{uc} {ekler:?} {sni}: {hata}");
    let alinan = is.join().unwrap();
    let eslesti = yollar.contains(&tlsa_adayi);
    let karar = if eslesti { "eşleşti" } else { "ertele" };
    let mut beklenen = vec![
        "hayır".to_string(),
        yollar
            .iter()
            .map(|y| sertifika_sha256(k, y))
            .collect::<Vec<_>>()
            .join(" "),
        yollar
            .iter()
            .map(|y| k.spki_sha256(y))
            .collect::<Vec<_>>()
            .join(" "),
        karar.into(),
        karar.into(),
        "ertele".into(),
        "ertele".into(),
        "ertele".into(),
    ];
    if eslesti {
        beklenen.push("250 tls-ok".into());
    }
    assert_eq!(cikti, beklenen, "{uc} {ekler:?} {sni} {tlsa_adayi}: {hata}");
    assert_eq!(
        alinan,
        [
            "EHLO gonderen.zee.test",
            "STARTTLS",
            if eslesti { "NOOP" } else { "" }
        ]
    );
}

#[test]
fn dane_ta_yolu_yalniz_gercek_capa_ve_mx_adi_icin_iki_ozeti_verir() {
    let k = dane_kimlikleri();
    let mx = "mx.zee.test";
    dane_kosusu(&k, "gecerli", &["ca"], mx, "ca", &["ca"]);
    dane_kosusu(&k, "arali", &["ara", "ca"], mx, "ca", &["ara", "ca"]);
    dane_kosusu(&k, "arali", &["ara"], mx, "ara", &["ara"]);
    dane_kosusu(&k, "gecerli", &["baska", "ca"], mx, "baska", &["ca"]);
    dane_kosusu(&k, "gecerli", &["ca", "ca"], mx, "gecerli", &["ca"]);
}

#[test]
fn dane_ta_on_sertifika_sinirini_asinca_el_sikismasi_kesilir() {
    let k = kimlikler();
    let mx = "mx.zee.test";
    // Yaprak + dokuz tekrarlı çapa sığar. Tek yol raporlanır.
    dane_kosusu(&k, "gecerli", &["ca"; 9], mx, "ca", &["ca"]);
    let (adres, is) = smtp_sunucusu(sunucu_zinciri(&k, "gecerli", &["ca"; 10]));
    let p = proje(&format!("\"tcp://{adres}\""), &tls_kaynagi(adres, mx));
    let (cikti, hata) = calistir(&p, None);
    assert_eq!(
        cikti,
        ["220 mx.zee.test ESMTP", "tls hatası: tls"],
        "{hata}"
    );
    assert_eq!(
        is.join().unwrap(),
        ["EHLO gonderen.zee.test", "STARTTLS", ""]
    );
}

#[test]
fn dane_ta_kopuk_yol_yetkisiz_capa_yanlis_mx_ve_suresi_dolmus_yaprakta_bostur() {
    let k = dane_kimlikleri();
    let mx = "mx.zee.test";
    dane_kosusu(&k, "arali", &["ca"], mx, "ca", &[]);
    dane_kosusu(&k, "gecerli", &["ca"], "baska.zee.test", "ca", &[]);
    dane_kosusu(&k, "dolmus", &["ca"], mx, "ca", &[]);
    dane_kosusu(&k, "kendi", &[], mx, "kendi", &[]);
    for aday in ["baska", "uc", "izinsiz"] {
        dane_kosusu(&k, "gecerli", &[aday], mx, aday, &[]);
    }
}
