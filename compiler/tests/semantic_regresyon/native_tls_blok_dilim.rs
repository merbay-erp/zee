//! K-510: implicit TLS dinleyicisinde nokta bloğu okuyan gerçek native `dil`
//! süreci. Harness test CA'sı ile `localhost` yaprağını `openssl` ile üretir,
//! 4096 baytlık düz metin kayıtlarıyla yazan rustls istemcisi kurar. Sunucu
//! durdurulmuşken bloğun tamamı gönderilir; böylece sunucu bloğu tek dilimde
//! kesintisiz okur ve 256 KiB dilim bütçesi son baytlar TLS katmanında
//! çözülmüş beklerken dolar. Çıktı her gövde boyu için `<bayt> <yanıt>`
//! satırıdır. Düzeltme öncesi dilim sonu okunabilirlik beklemesine çevrilir,
//! soket boş olduğu için görev uyanmaz: `<bayt> yanıt yok`. Bağlantı reaktörü
//! unix dışında yoktur; kip orada ignored.
#![allow(dead_code)]

use std::path::Path;

/// Gövde boyları; sonlandırıcı `.\r\n` ile birlikte 256 KiB'in bir katını
/// birkaç bayt ile birkaç KiB arasında aşar.
const GOVDELER: [usize; 4] = [262_143, 262_145, 264_500, 524_286];

/// TLS kaydı başına düz metin baytı.
const KAYIT: usize = 4096;

#[cfg(not(unix))]
pub fn calistir(_kaynak: &Path) -> (i64, Vec<String>) {
    panic!("bağlantı reaktörü unix dışında yok; sahte başarı yok")
}

#[cfg(unix)]
pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    use rustls::pki_types::pem::PemObject;
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpListener, TcpStream};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::DirBuilderExt;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;
    use std::time::Duration;

    struct Temizle(std::path::PathBuf, Option<Child>);
    impl Drop for Temizle {
        fn drop(&mut self) {
            if let Some(mut cocuk) = self.1.take() {
                // SAFETY: signals only the process group this fixture created.
                unsafe {
                    libc::kill(-(cocuk.id() as libc::pid_t), libc::SIGCONT);
                    libc::kill(-(cocuk.id() as libc::pid_t), libc::SIGKILL);
                }
                let _ = cocuk.wait();
            }
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let kok = std::env::temp_dir();
    let alan = (0..128)
        .map(|sira| kok.join(format!("zee-k510-{}-{sira}", std::process::id())))
        .find(
            |yol| match std::fs::DirBuilder::new().mode(0o700).create(yol) {
                Ok(()) => true,
                Err(hata) if hata.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(hata) => panic!("geçici dizin {yol:?}: {hata}"),
            },
        )
        .expect("K-510 için boş geçici dizin bulunamadı");
    let mut temizle = Temizle(alan.clone(), None);

    let openssl = |argumanlar: &[&str]| {
        let cikti = Command::new("openssl")
            .args(argumanlar)
            .current_dir(&alan)
            .output()
            .expect("openssl bulunamadı (fixture test sertifikasını openssl ile üretir)");
        assert!(
            cikti.status.success(),
            "openssl {argumanlar:?}: {}",
            String::from_utf8_lossy(&cikti.stderr)
        );
    };
    let ec = [
        "-newkey",
        "ec",
        "-pkeyopt",
        "ec_paramgen_curve:prime256v1",
        "-nodes",
    ];
    let mut ca = vec!["req", "-x509"];
    ca.extend(ec);
    ca.extend([
        "-keyout",
        "ca.key",
        "-out",
        "ca.pem",
        "-days",
        "2",
        "-subj",
        "/CN=Zee K510 Test CA",
        "-addext",
        "basicConstraints=critical,CA:TRUE",
        "-addext",
        "keyUsage=critical,keyCertSign,cRLSign",
        "-addext",
        "subjectKeyIdentifier=hash",
    ]);
    openssl(&ca);
    let mut istek = vec!["req"];
    istek.extend(ec);
    istek.extend([
        "-keyout",
        "anahtar.pem",
        "-out",
        "yaprak.csr",
        "-subj",
        "/CN=localhost",
    ]);
    openssl(&istek);
    std::fs::write(
        alan.join("ek.cnf"),
        "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:localhost,IP:127.0.0.1\nsubjectKeyIdentifier=hash\nauthorityKeyIdentifier=keyid,issuer\n",
    )
    .unwrap();
    openssl(&[
        "x509",
        "-req",
        "-in",
        "yaprak.csr",
        "-CA",
        "ca.pem",
        "-CAkey",
        "ca.key",
        "-CAcreateserial",
        "-out",
        "yaprak.pem",
        "-days",
        "2",
        "-extfile",
        "ek.cnf",
    ]);
    let ca_pem = std::fs::read(alan.join("ca.pem")).unwrap();
    let mut zincir = std::fs::read_to_string(alan.join("yaprak.pem")).unwrap();
    zincir.push_str(&String::from_utf8_lossy(&ca_pem));
    let anahtar = std::fs::read_to_string(alan.join("anahtar.pem")).unwrap();

    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = dinleyici.local_addr().unwrap();
    let proje = alan.join("proje");
    std::fs::create_dir(&proje).unwrap();
    std::fs::write(
        proje.join("proje.dil"),
        format!(
            "proje \"k510\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ-dinleyici\" listesi olsun\nağ_hedefleri boş liste olsun\ndinleyiciler \"posta {adres}\" listesi olsun\nbağlantı_boşta_süresi 60 olsun\ntls_sertifika_değişkeni \"ZK510_ZINCIR\" olsun\ntls_anahtar_değişkeni \"ZK510_ANAHTAR\" olsun\ntls_dinleyicileri \"posta\" listesi olsun\n"
        ),
    )
    .unwrap();
    std::fs::copy(kaynak, proje.join("ana.dil")).unwrap();
    let mut komut = Command::new("/bin/sh");
    komut
        .arg("-c")
        .arg("LISTEN_PID=$$ LISTEN_FDS=1 LISTEN_FDNAMES=posta exec \"$0\" \"$@\"")
        .arg(env!("CARGO_BIN_EXE_dil"))
        .arg("çalıştır")
        .arg(&proje)
        .current_dir(&proje)
        .env_remove("NOTIFY_SOCKET")
        .env_remove("CREDENTIALS_DIRECTORY")
        .env("ZK510_ZINCIR", &zincir)
        .env("ZK510_ANAHTAR", &anahtar)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let fd = dinleyici.as_raw_fd();
    // SAFETY: async-signal-safe fcntl/dup2 in the forked child before exec.
    unsafe {
        komut.pre_exec(move || {
            let yuksek = libc::fcntl(fd, libc::F_DUPFD, 200);
            if yuksek < 0 || libc::dup2(yuksek, 3) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let cocuk = komut.spawn().unwrap();
    let grup = -(cocuk.id() as libc::pid_t);
    temizle.1 = Some(cocuk);
    drop(dinleyici);

    let mut kokler = rustls::RootCertStore::empty();
    for sertifika in rustls::pki_types::CertificateDer::pem_slice_iter(&ca_pem) {
        kokler.add(sertifika.unwrap()).unwrap();
    }
    let yapilandirma = Arc::new(
        rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(kokler)
        .with_no_client_auth(),
    );

    let mut cikti = Vec::new();
    for govde_boyu in GOVDELER {
        // 78 baytlık satırlar; hiçbiri nokta ile başlamaz.
        let mut blok = Vec::with_capacity(govde_boyu + 3);
        while blok.len() < govde_boyu {
            let kalan = govde_boyu - blok.len();
            let satir = kalan.min(78);
            assert!(satir >= 2, "gövde boyu satır sonuna yer bırakmalı");
            blok.resize(blok.len() + satir - 2, b'x');
            blok.extend_from_slice(b"\r\n");
        }
        blok.extend_from_slice(b".\r\n");

        let soket = TcpStream::connect_timeout(&adres, Duration::from_secs(30)).unwrap();
        soket
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        let ad = rustls::pki_types::ServerName::try_from("localhost").unwrap();
        let oturum = rustls::ClientConnection::new(yapilandirma.clone(), ad).unwrap();
        let mut tls = rustls::StreamOwned::new(oturum, soket);
        while tls.conn.is_handshaking() {
            tls.conn.complete_io(&mut tls.sock).expect("el sıkışma");
        }
        // Sunucu bloğu beklemeye geçsin; sonra durdurulmuşken tamamı gelsin.
        std::thread::sleep(Duration::from_millis(200));
        // SAFETY: signals only the process group this fixture created.
        assert_eq!(unsafe { libc::kill(grup, libc::SIGSTOP) }, 0);
        let yazici = std::thread::spawn(move || {
            // Her yazım ayrı bir TLS kaydıdır. Şifreli kayıt sunucunun
            // soket okuma boyunu aştığı için son kayıt, dilim dolduğunda
            // TLS katmanına çoktan alınmış olur.
            for kayit in blok.chunks(KAYIT) {
                tls.write_all(kayit).expect("blok yazımı");
            }
            tls.flush().expect("blok boşaltımı");
            tls
        });
        std::thread::sleep(Duration::from_millis(500));
        // SAFETY: signals only the process group this fixture created.
        assert_eq!(unsafe { libc::kill(grup, libc::SIGCONT) }, 0);
        let tls = yazici.join().expect("yazıcı iş parçacığı");
        // Hata hâlinde görev 60 saniyelik boşta süresine kadar uyanmaz.
        tls.sock
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut okuyucu = BufReader::new(tls);
        let mut yanit = String::new();
        let yanit = match okuyucu.read_line(&mut yanit) {
            Ok(n) if n > 0 => yanit.trim_end_matches("\r\n").to_string(),
            _ => "yanıt yok".to_string(),
        };
        cikti.push(format!("{govde_boyu} {yanit}"));
    }
    (0, cikti)
}
