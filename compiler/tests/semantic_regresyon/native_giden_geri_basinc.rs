//! K-428 (ZM-F056, ADR-173 eki): STARTTLS sonrası yavaş okuyan alıcıya büyük
//! gövde yazıp yanıt bekleyen gerçek native `dil` süreci. Harness kendinden
//! imzalı test sertifikasını `openssl` ile üretir (fırsatçı TLS: doğrulama
//! sonucu açık alandır, el sıkışma tamamlanır), alma tamponu küçük, önce
//! susan sonra yavaş okuyan rustls alıcısı kurar ve manifestin kaynağındaki
//! `127.0.0.1:0`ı onun adresiyle değiştirir. Çıktı program satırları ile
//! `alınan <bayt>` satırıdır. Düzeltme öncesi son TLS kaydı yanıt beklenirken
//! gönderilmez: `yanıt hatası: zaman_aşımı`. Giden bağlantı reaktörü unix
//! dışında yoktur; kip orada ignored.
//! K-397 B4c aynı sunucuda yalnız el sıkışma sınırını sınar. 11 sertifika
//! verilir. İstemci eş zaman aşımını beklemeden TLS hatası döndürmelidir.
#![allow(dead_code)]

use std::path::Path;

/// Gövde: 6 MiB; satırlı base64'ü (~8,2 MB) yerel döngünün 4 MB'a kadar
/// büyüyen gönderme tamponunu aşar.
const GOVDE: usize = 6 * 1024 * 1024;

#[cfg(not(unix))]
pub fn calistir(_kaynak: &Path, _zincir_siniri: bool) -> (i64, Vec<String>) {
    panic!("giden bağlantı reaktörü unix dışında yok; sahte başarı yok")
}

#[cfg(unix)]
pub fn calistir(kaynak: &Path, zincir_siniri: bool) -> (i64, Vec<String>) {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::DirBuilderExt;
    use std::process::Command;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    struct Temizle(std::path::PathBuf);
    impl Drop for Temizle {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    // K-428 ve K-397 aynı süreçte aynı saat değerini okuyabilir. Yalnız
    // kendimizin atomik olarak oluşturduğu dizini kullanır ve kaldırırız.
    let kok = std::env::temp_dir();
    let alan = (0..128)
        .map(|sira| kok.join(format!("zee-k428-{}-{sira}", std::process::id())))
        .find(
            |yol| match std::fs::DirBuilder::new().mode(0o700).create(yol) {
                Ok(()) => true,
                Err(hata) if hata.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(hata) => panic!("geçici dizin {yol:?}: {hata}"),
            },
        )
        .expect("K-428/K-397 için boş geçici dizin bulunamadı");
    let _temizle = Temizle(alan.clone());
    let openssl = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:prime256v1",
            "-nodes",
            "-keyout",
            "k.key",
            "-out",
            "k.pem",
            "-days",
            "2",
            "-subj",
            "/CN=mx.zee.test",
            "-addext",
            "subjectAltName=DNS:mx.zee.test",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
        ])
        .current_dir(&alan)
        .output()
        .expect("openssl bulunamadı");
    assert!(openssl.status.success(), "openssl test sertifikası");
    let yapilandirma = {
        use rustls::pki_types::pem::PemObject;
        use rustls::pki_types::{CertificateDer, PrivateKeyDer};
        let mut zincir: Vec<CertificateDer<'static>> =
            CertificateDer::pem_file_iter(alan.join("k.pem"))
                .expect("pem")
                .collect::<Result<_, _>>()
                .expect("sertifika");
        if zincir_siniri {
            zincir.resize(11, zincir[0].clone());
        }
        let anahtar = PrivateKeyDer::from_pem_file(alan.join("k.key")).expect("anahtar");
        Arc::new(
            rustls::ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .expect("sürüm")
            .with_no_client_auth()
            .with_single_cert(zincir, anahtar)
            .expect("kimlik"),
        )
    };

    let dinleyici = TcpListener::bind("127.0.0.1:0").expect("dinleyici");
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
    let adres = dinleyici.local_addr().expect("adres");
    // İstemci bağlanmadan çıkarsa alıcıyı join içinde sonsuza kadar bekleme.
    dinleyici.set_nonblocking(true).expect("dinleyici kipi");
    let alici = std::thread::spawn(move || {
        let son = Instant::now() + Duration::from_secs(30);
        let mut akis = loop {
            match dinleyici.accept() {
                Ok((akis, _)) => break akis,
                Err(hata) if hata.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(
                        Instant::now() < son,
                        "istemci bağlanmadan kabul süresi doldu"
                    );
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(hata) => panic!("kabul: {hata}"),
            }
        };
        // macOS dinleyicinin kipini kabul edilen sokete aktarabilir.
        akis.set_nonblocking(false).expect("akış kipi");
        let sure = if zincir_siniri { 5 } else { 30 };
        akis.set_read_timeout(Some(Duration::from_secs(sure)))
            .expect("süre");
        akis.write_all(b"220 mx.zee.test ESMTP\r\n").expect("selam");
        let mut okuyucu = BufReader::new(akis.try_clone().expect("klon"));
        let mut satir = String::new();
        let _ = okuyucu.read_line(&mut satir);
        assert_eq!(satir.trim_end(), "STARTTLS");
        akis.write_all(b"220 2.0.0 hazir\r\n").expect("hazır");
        let oturum = rustls::ServerConnection::new(yapilandirma).expect("oturum");
        let mut tls = rustls::StreamOwned::new(oturum, akis);
        if zincir_siniri {
            // TLS uyarısı tek başına TCP kapanışını kanıtlamaz. Eş uyarıyı
            // okuyunca önce kendisi kapatırsa eski istemci de geçer.
            match tls.read(&mut [0u8; 1]) {
                Ok(n) => return n,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    panic!("K-397: istemci zincir reddini eşin zaman aşımına bıraktı")
                }
                Err(_) => {}
            }
            let mut son = [0u8; 1024];
            loop {
                match tls.sock.read(&mut son) {
                    Ok(0) => return 0,
                    Ok(_) => continue,
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::ConnectionReset
                                | std::io::ErrorKind::ConnectionAborted
                        ) =>
                    {
                        return 0
                    }
                    Err(e) => {
                        panic!("K-397: uyarıdan sonra istemci TCP bağlantısını kapatmadı: {e}")
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(1500));
        let (mut alinan, mut son) = (0usize, Vec::new());
        let mut parca = [0u8; 4 * 1024];
        let sonlandi = loop {
            if son.ends_with(b"\r\n.\r\n") {
                break true;
            }
            match tls.read(&mut parca) {
                Ok(0) | Err(_) => break false,
                Ok(n) => {
                    alinan += n;
                    son.extend_from_slice(&parca[..n]);
                    let fazla = son.len().saturating_sub(5);
                    son.drain(..fazla);
                }
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        if sonlandi {
            let _ = tls.write_all(b"250 2.0.0 kabul\r\n");
            let _ = tls.flush();
            std::thread::sleep(Duration::from_millis(300));
        }
        alinan
    });

    let proje = alan.join("proje");
    std::fs::create_dir_all(&proje).expect("proje");
    std::fs::write(
        proje.join("proje.dil"),
        format!(
            "proje \"k428\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ\", \"yerel-ağ\", \"dosya-okuma\" listesi olsun\nağ_hedefleri \"tcp://{adres}\" listesi olsun\n"
        ),
    )
    .expect("proje bildirimi");
    let metin = std::fs::read_to_string(kaynak).expect("kaynak");
    std::fs::write(
        proje.join("ana.dil"),
        metin.replace("127.0.0.1:0", &adres.to_string()),
    )
    .expect("kaynak kopyası");
    if !zincir_siniri {
        let govde: Vec<u8> = (0..GOVDE as u64)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();
        std::fs::write(proje.join("ileti.bin"), govde).expect("gövde");
    }

    let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["çalıştır", "."])
        .current_dir(&proje)
        .env_remove("CREDENTIALS_DIRECTORY")
        .env_remove("ZEE_TEST_TLS_KOKLERI")
        .output()
        .expect("dil süreci");
    let alinan = alici.join().expect("alıcı");
    let mut satirlar: Vec<String> = String::from_utf8_lossy(&cikti.stdout)
        .lines()
        .filter(|satir| !satir.is_empty())
        .map(str::to_string)
        .collect();
    satirlar.push(format!("alınan {alinan}"));
    (i64::from(cikti.status.code().unwrap_or(-1)), satirlar)
}
