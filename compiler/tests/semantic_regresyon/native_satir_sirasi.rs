//! K-513: adlı dinleyicide satır okuyan gerçek native `dil` süreci. Harness
//! dinleyiciyi kendisi bağlar, süreç başlamadan önce iki bağlantı açar ve
//! ikisinin de bütün satırlarını yazar: ilki binlerce satır, ikincisi iki
//! satır taşır. Süreç başladığında iki bağlantının verisi de çekirdek
//! tamponunda hazırdır; sıra zamanlamaya değil yalnız zamanlayıcıya bağlıdır.
//! Her bağlantı bitince adını standart çıktıya yazar. Düzeltme öncesi uzun
//! bağlantı satırları bitene kadar sıra vermez: `UZUN`, `KISA`. Bağlantı
//! reaktörü unix dışında yoktur; kip orada ignored.
#![allow(dead_code)]

use std::path::Path;

/// Uzun bağlantının ara satır sayısı; okuma diliminin onlarca katı.
const SATIR: usize = 5000;

#[cfg(not(unix))]
pub fn calistir(_kaynak: &Path) -> (i64, Vec<String>) {
    panic!("bağlantı reaktörü unix dışında yok; sahte başarı yok")
}

#[cfg(unix)]
pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::DirBuilderExt;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    struct Temizle(std::path::PathBuf, Option<Child>);
    impl Drop for Temizle {
        fn drop(&mut self) {
            if let Some(mut cocuk) = self.1.take() {
                // SAFETY: signals only the process group this fixture created.
                unsafe {
                    libc::kill(-(cocuk.id() as libc::pid_t), libc::SIGKILL);
                }
                let _ = cocuk.wait();
            }
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let kok = std::env::temp_dir();
    let alan = (0..128)
        .map(|sira| kok.join(format!("zee-k513-{}-{sira}", std::process::id())))
        .find(
            |yol| match std::fs::DirBuilder::new().mode(0o700).create(yol) {
                Ok(()) => true,
                Err(hata) if hata.kind() == std::io::ErrorKind::AlreadyExists => false,
                Err(hata) => panic!("geçici dizin {yol:?}: {hata}"),
            },
        )
        .expect("K-513 için boş geçici dizin bulunamadı");
    let mut temizle = Temizle(alan.clone(), None);

    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = dinleyici.local_addr().unwrap();
    std::fs::write(
        alan.join("proje.dil"),
        format!(
            "proje \"k513\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ-dinleyici\" listesi olsun\nağ_hedefleri boş liste olsun\ndinleyiciler \"posta {adres}\" listesi olsun\nbağlantı_boşta_süresi 60 olsun\n"
        ),
    )
    .unwrap();
    std::fs::copy(kaynak, alan.join("ana.dil")).unwrap();

    // Süreç başlamadan önce iki bağlantı kabul kuyruğunda, verileri tamponda.
    let baglan = |yuk: &[u8]| {
        let mut soket = TcpStream::connect_timeout(&adres, Duration::from_secs(30)).unwrap();
        soket
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        soket
            .write_all(yuk)
            .expect("satırlar çekirdek tamponuna sığmalı");
        soket
    };
    let mut uzun_yuk = b"UZUN\r\n".to_vec();
    for _ in 0..SATIR {
        uzun_yuk.extend_from_slice(b"N\r\n");
    }
    uzun_yuk.extend_from_slice(b"SON\r\n");
    let mut uzun = baglan(&uzun_yuk);
    let mut kisa = baglan(b"KISA\r\nSON\r\n");

    let mut komut = Command::new("/bin/sh");
    komut
        .arg("-c")
        .arg("LISTEN_PID=$$ LISTEN_FDS=1 LISTEN_FDNAMES=posta exec \"$0\" \"$@\"")
        .arg(env!("CARGO_BIN_EXE_dil"))
        .arg("çalıştır")
        .arg(&alan)
        .current_dir(&alan)
        .env_remove("NOTIFY_SOCKET")
        .env_remove("CREDENTIALS_DIRECTORY")
        .stdout(Stdio::piped())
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
    let mut cocuk = komut.spawn().unwrap();
    let grup = -(cocuk.id() as libc::pid_t);
    let mut stdout = cocuk.stdout.take().expect("stdout borusu");
    temizle.1 = Some(cocuk);
    drop(dinleyici);

    // İki bağlantı da yanıtını alınca süreç düzenli kapatılır.
    for (ad, soket) in [("UZUN", &mut uzun), ("KISA", &mut kisa)] {
        let mut yanit = Vec::new();
        soket
            .read_to_end(&mut yanit)
            .unwrap_or_else(|hata| panic!("{ad} yanıtı: {hata}"));
        assert_eq!(
            String::from_utf8_lossy(&yanit),
            format!("250 {ad}\r\n"),
            "{ad} bağlantısının yanıtı"
        );
    }
    // SAFETY: signals only the process group this fixture created.
    assert_eq!(unsafe { libc::kill(grup, libc::SIGTERM) }, 0);
    let mut cikti = String::new();
    stdout.read_to_string(&mut cikti).expect("stdout okunmalı");
    let cikis = temizle
        .1
        .take()
        .expect("çocuk süreç")
        .wait()
        .expect("çocuk beklenmeli")
        .code()
        .map_or(-1, i64::from);
    let sira = cikti
        .lines()
        .filter(|satir| matches!(*satir, "UZUN" | "KISA"))
        .map(str::to_string)
        .collect();
    (cikis, sira)
}
