//! K-381 (RFC-0039 A2a): gerçek süreç + gerçek TCP ile bağlantı yüzeyi.
//!
//! systemd soket etkinleştirmesi K-376 testindeki gibi taklit edilir: test
//! dinleyiciyi açar, `sh -c 'LISTEN_PID=$$ … exec dil …'` ile fd 3'e devreder.
//! Sabit kapı yoktur (çekirdek seçer); zaman eşikleri CI yüküne dayanıklı
//! geniş pencerelerdir.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static SIRA: AtomicUsize = AtomicUsize::new(0);

pub const YANKI_SUNUCUSU: &str = r#"# K-381 test: SMTP benzeri satır yankı sunucusu.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    bağlantıya "220 zee.test ESMTP" satırını yaz
    açık doğru olsun
    açık olduğu sürece
        komut bağlantıdan satır okumayı dene olsun
        komut başarılıysa
            metin komutun değeri olsun
            metin "QUIT" e eşitse
                bağlantıya "221 hoşça kal" satırını yaz
                açık yanlış olsun
            değilse
                bağlantıya "250 " ile metin satırını yaz
        değilse
            hata komutun hatası olsun
            veri hatanın verisi olsun
            tür verinin "tür" değeri olsun
            tür "kapandı" e eşitse
                açık yanlış olsun
            değilse
                tür "zaman_aşımı" e eşitse
                    bağlantıya "421 4.4.2 zaman aşımı" satırını yaz
                    açık yanlış olsun
                değilse
                    tür "kapanıyor" e eşitse
                        bağlantıya "421 4.3.2 kapanıyor" satırını yaz
                        açık yanlış olsun
                    değilse
                        bağlantıya "500 " ile tür satırını yaz
    bağlantıyı kapat
"#;

struct Proje(PathBuf);

impl Proje {
    fn yeni(adres: SocketAddr, ayarlar: &str, kaynak: &str) -> Self {
        let kok = PathBuf::from("/tmp").join(format!(
            "zk381-{}-{}",
            std::process::id(),
            SIRA.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&kok).expect("proje kökü");
        // K-384: ayarlar kendi yetkinlik listesini taşıyabilir (dosya aktarımı).
        let yetkinlik = if ayarlar.contains("yetkinlikler ") {
            ""
        } else {
            "yetkinlikler \"ağ-dinleyici\" listesi olsun\n"
        };
        std::fs::write(
            kok.join("proje.dil"),
            format!(
                "proje \"baglanti\" olsun\nsürüm \"0.1.0\" olsun\nmorfoloji \"zee-tr-1\" olsun\ngiriş \"ana.dil\" olsun\n{yetkinlik}ağ_hedefleri boş liste olsun\ndinleyiciler \"smtp_v4 {adres}\" listesi olsun\n{ayarlar}"
            ),
        )
        .expect("proje.dil");
        std::fs::write(kok.join("ana.dil"), kaynak).expect("ana.dil");
        Self(kok)
    }
}

impl Drop for Proje {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Sunucu {
    cocuk: Option<Child>,
    adres: SocketAddr,
    _proje: Proje,
}

impl Sunucu {
    /// K-384: blok geçici dizinindeki `.parca` dosyaları.
    fn blok_dosyalari(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self._proje.0.join(".zee/baglanti-bloklari"))
            .map(|girdiler| girdiler.filter_map(|g| g.ok().map(|g| g.path())).collect())
            .unwrap_or_default()
    }

    fn kok(&self) -> &std::path::Path {
        &self._proje.0
    }
}

impl Sunucu {
    fn baslat(ayarlar: &str, kaynak: &str, bildirim: Option<&std::path::Path>) -> Self {
        Self::baslat_ortamla(ayarlar, kaynak, bildirim, "")
    }

    /// K-396: `ek_ortam` kabuk önekine eklenir (ör. `veri_kökü` değişkeni).
    fn baslat_ortamla(
        ayarlar: &str,
        kaynak: &str,
        bildirim: Option<&std::path::Path>,
        ek_ortam: &str,
    ) -> Self {
        let dinleyici = TcpListener::bind("127.0.0.1:0").expect("dinleyici");
        let adres = dinleyici.local_addr().unwrap();
        let proje = Proje::yeni(adres, ayarlar, kaynak);
        Self::devral(proje, adres, dinleyici, bildirim, ek_ortam, "smtp_v4")
    }

    fn devral(
        proje: Proje,
        adres: SocketAddr,
        dinleyici: impl AsRawFd,
        bildirim: Option<&std::path::Path>,
        ek_ortam: &str,
        ad: &str,
    ) -> Self {
        use std::os::unix::process::CommandExt;
        let ortam = match bildirim {
            Some(yol) => format!(
                "NOTIFY_SOCKET={} LISTEN_PID=$$ LISTEN_FDS=1 LISTEN_FDNAMES={ad}",
                yol.display()
            ),
            None => format!("LISTEN_PID=$$ LISTEN_FDS=1 LISTEN_FDNAMES={ad}"),
        };
        let mut komut = Command::new("/bin/sh");
        komut
            .arg("-c")
            .arg(format!("{ek_ortam} {ortam} exec \"$0\" \"$@\""))
            .arg(env!("CARGO_BIN_EXE_dil"))
            .arg("çalıştır")
            .arg(&proje.0)
            .current_dir(&proje.0)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .process_group(0);
        if bildirim.is_none() {
            komut.env_remove("NOTIFY_SOCKET");
        }
        let fd = dinleyici.as_raw_fd();
        // SAFETY: async-signal-safe dup2 in the forked child before exec.
        unsafe {
            komut.pre_exec(move || {
                // Kaynak fd zaten 3 olabilir: dup2(3, 3) FD_CLOEXEC'i temizlemez.
                let yuksek = libc::fcntl(fd, libc::F_DUPFD, 200);
                if yuksek < 0 || libc::dup2(yuksek, 3) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let cocuk = komut.spawn().expect("dil");
        drop(dinleyici);
        Self {
            cocuk: Some(cocuk),
            adres,
            _proje: proje,
        }
    }

    fn baglan(&mut self) -> Istemci {
        let akis = match TcpStream::connect_timeout(&self.adres, Duration::from_secs(30)) {
            Ok(akis) => akis,
            Err(hata) => {
                let cocuk = self.cocuk.take().unwrap();
                let cikti = cocuk.wait_with_output().unwrap();
                panic!(
                    "bağlantı: {hata}; dil {:?}: {}",
                    cikti.status,
                    String::from_utf8_lossy(&cikti.stderr)
                );
            }
        };
        akis.set_read_timeout(Some(Duration::from_secs(60)))
            .unwrap();
        Istemci {
            okuyucu: BufReader::new(akis.try_clone().unwrap()),
            akis,
        }
    }

    fn sigterm(&self) {
        let pid = self.cocuk.as_ref().unwrap().id() as libc::pid_t;
        // SAFETY: signal to the test-owned child process.
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }

    fn bitir(mut self, sure: Duration) -> (Option<i32>, String) {
        let mut cocuk = self.cocuk.take().unwrap();
        let son = Instant::now() + sure;
        let durum = loop {
            if let Some(d) = cocuk.try_wait().expect("durum") {
                break d;
            }
            if Instant::now() >= son {
                // SAFETY: SIGKILL to the test-owned process group.
                unsafe { libc::kill(-(cocuk.id() as libc::pid_t), libc::SIGKILL) };
                break cocuk.wait().expect("sonuç");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let mut hata = String::new();
        if let Some(mut boru) = cocuk.stderr.take() {
            let _ = boru.read_to_string(&mut hata);
        }
        (durum.code(), hata)
    }
}

impl Drop for Sunucu {
    fn drop(&mut self) {
        if let Some(mut cocuk) = self.cocuk.take() {
            // SAFETY: SIGKILL to the test-owned process group.
            unsafe { libc::kill(-(cocuk.id() as libc::pid_t), libc::SIGKILL) };
            let _ = cocuk.wait();
        }
    }
}

struct Istemci {
    akis: TcpStream,
    okuyucu: BufReader<TcpStream>,
}

impl Istemci {
    fn satir(&mut self) -> String {
        let mut satir = String::new();
        self.okuyucu.read_line(&mut satir).expect("satır");
        assert!(satir.ends_with("\r\n") || satir.is_empty(), "{satir:?}");
        satir.trim_end_matches("\r\n").to_string()
    }

    fn gonder(&mut self, bayt: &[u8]) {
        self.akis.write_all(bayt).expect("gönder");
    }

    fn komut(&mut self, satir: &str) -> String {
        self.gonder(format!("{satir}\r\n").as_bytes());
        self.satir()
    }

    /// K-384: tam `adet` bayt (satır sonu beklemeden).
    fn bayt(&mut self, adet: usize) -> Vec<u8> {
        let mut tampon = vec![0u8; adet];
        self.okuyucu.read_exact(&mut tampon).expect("bayt");
        tampon
    }

    fn kapandi_mi(&mut self) -> bool {
        let mut tampon = [0u8; 1];
        matches!(self.okuyucu.read(&mut tampon), Ok(0) | Err(_))
    }
}

const AYARLAR: &str = "bağlantı_satır_sınırı 128 olsun\nbağlantı_boşta_süresi 3 olsun\nbağlantı_sınırı 3 olsun\nuzak_adres_bağlantı_sınırı 3 olsun\nbağlantı_dolu_yanıtı \"421 4.3.2 Hizmet mesgul\" olsun\n";

#[test]
fn uctan_uca_satirlar_sinirlar_ve_quit() {
    let mut sunucu = Sunucu::baslat(AYARLAR, YANKI_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    assert_eq!(a.komut("EHLO istemci.test"), "250 EHLO istemci.test");
    // SMTP smuggling sınıfı: çıplak LF ve <CR>.<CR> satır sonu sayılmaz.
    a.gonder(b"MAIL FROM:<a@b>\n");
    assert_eq!(a.satir(), "500 satır_sonu");
    a.gonder(b"x\r.\rRCPT TO:<c@d>\r\n");
    assert_eq!(a.satir(), "500 satır_sonu");
    // 128 baytı aşan satır kırpılmadan reddedilir; kalanı atlanır.
    a.gonder(format!("{}\r\n", "A".repeat(300)).as_bytes());
    assert_eq!(a.satir(), "500 satır_uzun");
    a.gonder(b"\xff\xfe\r\n");
    assert_eq!(a.satir(), "500 kodlama");
    // Aynı pakette iki komut sırayla işlenir (pipelining).
    a.gonder(b"NOOP\r\nRSET\r\n");
    assert_eq!(a.satir(), "250 NOOP");
    assert_eq!(a.satir(), "250 RSET");
    assert_eq!(a.komut("QUIT"), "221 hoşça kal");
    assert!(a.kapandi_mi());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(stderr.contains("bağlantı kabul ediliyor"), "{stderr}");
}

#[test]
fn eszamanli_oturumlar_birbirini_beklemez_ve_sinir_kibar_ret_verir() {
    let mut sunucu = Sunucu::baslat(AYARLAR, YANKI_SUNUCUSU, None);
    let mut sessiz = sunucu.baglan();
    assert_eq!(sessiz.satir(), "220 zee.test ESMTP");
    let mut b = sunucu.baglan();
    let mut c = sunucu.baglan();
    assert_eq!(b.satir(), "220 zee.test ESMTP");
    assert_eq!(c.satir(), "220 zee.test ESMTP");
    // Sessiz bağlantı okumada beklerken diğerleri hemen yanıt alır.
    let bas = Instant::now();
    assert_eq!(b.komut("EHLO b"), "250 EHLO b");
    assert_eq!(c.komut("EHLO c"), "250 EHLO c");
    assert_eq!(b.komut("NOOP"), "250 NOOP");
    assert!(
        bas.elapsed() < Duration::from_secs(2),
        "{:?}",
        bas.elapsed()
    );
    // Dördüncü bağlantı: sınır dolu → kibar ret satırı ve kapanış.
    let mut d = sunucu.baglan();
    assert_eq!(d.satir(), "421 4.3.2 Hizmet mesgul");
    assert!(d.kapandi_mi());
    assert_eq!(b.komut("QUIT"), "221 hoşça kal");
    assert_eq!(c.komut("QUIT"), "221 hoşça kal");
    drop(sessiz);
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(stderr.contains("kibar retle"), "{stderr}");
}

#[test]
fn yavas_istemci_damla_damla_bayt_ile_sureyi_uzatamaz() {
    let mut sunucu = Sunucu::baslat(AYARLAR, YANKI_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    let bas = Instant::now();
    // 3 sn boşta süresi mutlaktır: her 300 ms'de bir bayt süreyi uzatmaz.
    let mut akis = a.akis.try_clone().unwrap();
    let damla = std::thread::spawn(move || {
        for _ in 0..40 {
            if akis.write_all(b"E").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    });
    assert_eq!(a.satir(), "421 4.4.2 zaman aşımı");
    let gecen = bas.elapsed();
    assert!(
        gecen >= Duration::from_millis(2500) && gecen < Duration::from_secs(10),
        "{gecen:?}"
    );
    assert!(a.kapandi_mi());
    let _ = damla.join();
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn sigterm_bosaltmasi_bekleyen_okumaya_kapaniyor_verir_ve_bildirir() {
    let kok = PathBuf::from("/tmp").join(format!(
        "zk381n-{}-{}",
        std::process::id(),
        SIRA.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&kok).unwrap();
    let yol = kok.join("n.sock");
    let bildirim = UnixDatagram::bind(&yol).expect("notify");
    bildirim
        .set_read_timeout(Some(Duration::from_secs(60)))
        .unwrap();
    let mut sunucu = Sunucu::baslat(
        "bağlantı_boşta_süresi 120 olsun\n",
        YANKI_SUNUCUSU,
        Some(&yol),
    );
    let mut a = sunucu.baglan();
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    let mut tampon = [0u8; 64];
    let n = bildirim.recv(&mut tampon).expect("READY");
    assert_eq!(&tampon[..n], b"READY=1");
    sunucu.sigterm();
    assert_eq!(a.satir(), "421 4.3.2 kapanıyor");
    assert!(a.kapandi_mi());
    let n = bildirim.recv(&mut tampon).expect("STOPPING");
    assert_eq!(&tampon[..n], b"STOPPING=1");
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    let _ = std::fs::remove_dir_all(&kok);
}

#[test]
fn baglanti_blogu_dinleyicisi_yetkinligi_ve_bildirimi_olmadan_calismaz() {
    // Yetkinlik yok: denetim aşamasında yetkinlik reddi, kaynak yürütülmez.
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let adres = dinleyici.local_addr().unwrap();
    let proje = Proje::yeni(adres, "", YANKI_SUNUCUSU);
    let pd = std::fs::read_to_string(proje.0.join("proje.dil"))
        .unwrap()
        .replace(
            "yetkinlikler \"ağ-dinleyici\" listesi olsun",
            "yetkinlikler boş liste olsun",
        );
    std::fs::write(proje.0.join("proje.dil"), pd).unwrap();
    let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["denetle"])
        .arg(&proje.0)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&cikti.stderr);
    assert!(!cikti.status.success(), "{stderr}");
    let stdout = String::from_utf8_lossy(&cikti.stdout);
    assert!(
        stderr.contains("T054") && stderr.contains("ağ-dinleyici"),
        "{stdout}{stderr}"
    );
    // Devir yokken (systemd dışı) bind'e geri dönülmez: çıkış 2.
    let pd = std::fs::read_to_string(proje.0.join("proje.dil"))
        .unwrap()
        .replace(
            "yetkinlikler boş liste olsun",
            "yetkinlikler \"ağ-dinleyici\" listesi olsun",
        );
    std::fs::write(proje.0.join("proje.dil"), pd).unwrap();
    let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["çalıştır"])
        .arg(&proje.0)
        .env_remove("LISTEN_PID")
        .env_remove("LISTEN_FDS")
        .output()
        .unwrap();
    assert_eq!(cikti.status.code(), Some(2));
    drop(dinleyici);
}

const BUYUK_YAZAN: &str = r#""smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    parça "0123456789" olsun
    satır parça ile parça ile parça ile parça ile parça ile parça ile parça ile parça olsun
    sıra 0 olsun
    3000 kez tekrarla
        sıra 1 artır
        bağlantıya sıra ile " " ile satır satırını yaz
    bağlantıya "SON" satırını yaz
    bağlantıyı kapat
"#;

/// 64 KiB giden tampon dolunca yazma görevi askıya alınır (geri basınç);
/// okumayan istemci sonradan okuduğunda bütün satırlar sırayla gelir, kardeş
/// bağlantı bu sırada hizmet almaya devam eder.
#[test]
fn geri_basinc_giden_tamponu_sinirlar_ve_kayipsiz_teslim_eder() {
    let kaynak = format!("{BUYUK_YAZAN}\n");
    let mut sunucu = Sunucu::baslat("bağlantı_boşta_süresi 30 olsun\n", &kaynak, None);
    let mut a = sunucu.baglan();
    a.gonder(b"BASLA\r\n");
    std::thread::sleep(Duration::from_millis(800));
    // Kardeş bağlantı geri basınç altındaki görevi beklemez.
    let mut b = sunucu.baglan();
    b.gonder(b"BASLA\r\n");
    assert_eq!(b.satir(), format!("1 {}", "0123456789".repeat(8)));
    for i in 1..=3000 {
        assert_eq!(a.satir(), format!("{i} {}", "0123456789".repeat(8)));
    }
    assert_eq!(a.satir(), "SON");
    assert!(a.kapandi_mi());
    drop(b);
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// Hiç okumayan istemci: giden tampon boşta süresi içinde boşalmazsa yazma
/// cümlesi C030 ile görevi bitirir, bağlantı kapanır, süreç yaşar.
#[test]
fn hic_okumayan_istemci_yazma_suresinde_kesilir() {
    let kaynak = format!("{BUYUK_YAZAN}\n");
    let mut sunucu = Sunucu::baslat("bağlantı_boşta_süresi 2 olsun\n", &kaynak, None);
    let mut a = sunucu.baglan();
    a.akis.set_nonblocking(false).unwrap();
    // Alma tamponunu küçült ki çekirdek tamponları dolsun.
    a.gonder(b"BASLA\r\n");
    std::thread::sleep(Duration::from_secs(6));
    let mut yeni = sunucu.baglan();
    yeni.gonder(b"BASLA\r\n");
    assert!(yeni.satir().starts_with("1 "));
    drop(yeni);
    drop(a);
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(
        stderr.contains("C030") && stderr.contains("yazılamadı"),
        "{stderr}"
    );
}

/// K-384 (RFC-0039 A2c): SMTP DATA kesiti — blok dosyaya akar, yanıt bayt,
/// SHA-256 ve göreli yol taşır; hata türü 554 ile döner.
pub const DATA_SUNUCUSU: &str = r#"# K-384 test: SMTP DATA gövdesi dosyaya akar.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    bağlantıya "220 zee.test ESMTP" satırını yaz
    açık doğru olsun
    açık olduğu sürece
        komut bağlantıdan satır okumayı dene olsun
        komut başarılıysa
            metin komutun değeri olsun
            metin "DATA" e eşitse
                bağlantıya "354 bitir" satırını yaz
                ileti bağlantıdan nokta bloğunu dosyaya almayı dene olsun
                ileti başarılıysa
                    bilgi iletinin değeri olsun
                    bağlantıya "250 " ile bilginin "bayt" değeri ile " " ile bilginin "sha256" değeri ile " " ile bilginin "yol" değeri satırını yaz
                değilse
                    hata iletinin hatası olsun
                    veri hatanın verisi olsun
                    son bağlantıya "554 " ile verinin "tür" değeri satırını yazmayı dene olsun
            değilse metin "QUIT" e eşitse
                bağlantıya "221 hoşça kal" satırını yaz
                açık yanlış olsun
            değilse
                bağlantıya "250 " ile metin satırını yaz
        değilse
            hata komutun hatası olsun
            veri hatanın verisi olsun
            son bağlantıya "421 " ile verinin "tür" değeri satırını yazmayı dene olsun
            açık yanlış olsun
    bağlantıyı kapat
"#;

fn sha256(icerik: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(icerik)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn bekle_ki(mut kosul: impl FnMut() -> bool) -> bool {
    let son = Instant::now() + Duration::from_secs(30);
    while Instant::now() < son {
        if kosul() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn data_blogu_dosyaya_akar_smuggling_ve_sinir_oturumu_bozmaz() {
    let ayarlar = "bağlantı_boşta_süresi 20 olsun\nbağlantı_blok_sınırı 1048576 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, DATA_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    assert_eq!(a.satir(), "220 zee.test ESMTP");

    // 900 KiB'lık gövde, 7 KiB'lık parçalar hâlinde; nokta doldurma çözülür.
    let mut govde = Vec::new();
    let mut beklenen = Vec::new();
    let satir = format!("{}\r\n", "z".repeat(900));
    while govde.len() < 900 * 1024 {
        govde.extend_from_slice(b"..b\r\n");
        beklenen.extend_from_slice(b".b\r\n");
        govde.extend_from_slice(satir.as_bytes());
        beklenen.extend_from_slice(satir.as_bytes());
    }
    govde.extend_from_slice(b".\r\n");
    assert_eq!(a.komut("DATA"), "354 bitir");
    for parca in govde.chunks(7 * 1024) {
        a.gonder(parca);
    }
    let yanit = a.satir();
    let alanlar: Vec<&str> = yanit.split(' ').collect();
    assert_eq!(
        alanlar[..3],
        ["250", &beklenen.len().to_string(), &sha256(&beklenen)]
    );
    let yol = sunucu.kok().join(alanlar[3]);
    assert!(alanlar[3].starts_with(".zee/baglanti-bloklari/"), "{yanit}");
    assert_eq!(std::fs::read(&yol).expect("blok dosyası"), beklenen);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let izin = std::fs::metadata(&yol).unwrap().permissions().mode() & 0o777;
        assert_eq!(izin, 0o600);
    }
    // Pipelining: sonlandırıcıdan sonra aynı pakette gelen komut işlenir.
    a.gonder(b"NOOP\r\n");
    assert_eq!(a.satir(), "250 NOOP");

    // SMTP smuggling: <LF>.<LF> sonlandırıcı değildir; kaçak komut blokla atılır.
    assert_eq!(a.komut("DATA"), "354 bitir");
    a.gonder(b"Subject: a\r\n\n.\nMAIL FROM:<kotu@ornek.test>\r\n.\r\n");
    assert_eq!(a.satir(), "554 satır_sonu");
    // Önceki taşınmamış blok yeni blokta silindi.
    assert!(!yol.exists());

    // Sınırı aşan gövde sonuna kadar tüketilir, oturum eşzamanlı sürer.
    assert_eq!(a.komut("DATA"), "354 bitir");
    let buyuk = vec![b'q'; 1_100_000];
    a.gonder(&buyuk);
    a.gonder(b"\r\n.\r\nNOOP\r\n");
    assert_eq!(a.satir(), "554 boyut_aşımı");
    assert_eq!(a.satir(), "250 NOOP");
    assert!(
        sunucu.blok_dosyalari().is_empty(),
        "{:?}",
        sunucu.blok_dosyalari()
    );

    // Tamamlanan ama taşınmayan blok bağlantı bitince silinir.
    assert_eq!(a.komut("DATA"), "354 bitir");
    a.gonder(b"kisa\r\n.\r\n");
    assert!(a.satir().starts_with("250 6 "));
    assert_eq!(sunucu.blok_dosyalari().len(), 1);
    assert_eq!(a.komut("QUIT"), "221 hoşça kal");
    assert!(a.kapandi_mi());
    assert!(bekle_ki(|| sunucu.blok_dosyalari().is_empty()));
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn yavas_ve_kesilen_data_yarim_dosyayi_siler_okuma_yonu_kapanir() {
    let ayarlar = "bağlantı_boşta_süresi 2 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, DATA_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    assert_eq!(a.komut("DATA"), "354 bitir");
    // Damla damla bayt (hız tabanının çok altında) bütçeyi uzatmaz.
    let baslangic = Instant::now();
    let mut yazici = a.akis.try_clone().unwrap();
    let damla = std::thread::spawn(move || {
        for _ in 0..80 {
            if yazici.write_all(b"d").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    assert_eq!(a.satir(), "554 zaman_aşımı");
    let gecen = baslangic.elapsed();
    assert!(gecen < Duration::from_secs(7), "{gecen:?}");
    // Akış eşzamanı bozuk: sonraki okuma `kapandı`, Zee 421 yazıp kapatır.
    assert_eq!(a.satir(), "421 kapandı");
    assert!(a.kapandi_mi());
    let _ = damla.join();
    assert!(bekle_ki(|| sunucu.blok_dosyalari().is_empty()));

    // Blok ortasında kopan istemci: yarım dosya silinir, sunucu sürer.
    let mut b = sunucu.baglan();
    assert_eq!(b.satir(), "220 zee.test ESMTP");
    assert_eq!(b.komut("DATA"), "354 bitir");
    b.gonder(b"Subject: yarim\r\n\r\nbaslangic");
    assert!(bekle_ki(|| sunucu.blok_dosyalari().len() == 1));
    let _ = b.akis.shutdown(std::net::Shutdown::Both);
    assert!(bekle_ki(|| sunucu.blok_dosyalari().is_empty()));
    let mut c = sunucu.baglan();
    assert_eq!(c.satir(), "220 zee.test ESMTP");
    assert_eq!(c.komut("QUIT"), "221 hoşça kal");
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-384 (ZM-F031): IMAP benzeri literal: `+ ` satır sonusuz, literal tam
/// bayt dosyaya, küçük literal bellekte, alınan dosya bağlantıya geri akar.
const LITERAL_SUNUCUSU: &str = r#"# K-384 test: IMAP literal'i ve dosya aktarımı.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    komut başarılıysa
        bağlantıya "+ " parçasını yaz
        bağlantıya "hazır" satırını yaz
        ek bağlantıdan 70000 baytı dosyaya almayı dene olsun
        ek başarılıysa
            bilgi ekin değeri olsun
            bağlantıya "A1 OK " ile bilginin "sha256" değeri satırını yaz
            bağlantıya "+ " parçasını yaz
            bağlantıya "parola" satırını yaz
            parola bağlantıdan 6 bayt okumayı dene olsun
            parola başarılıysa
                bağlantıya "A2 OK " ile parolanın değeri satırını yaz
            bağlantıya "* 1 FETCH (BODY[] {70000}" satırını yaz
            geri bağlantıya bilginin "yol" değeri dosyasını aktarmayı dene olsun
            bağlantıya ")" satırını yaz
            geri başarılıysa
                bağlantıya "A3 OK " ile gerinin değeri satırını yaz
    bağlantıyı kapat
"#;

#[test]
fn literal_parca_bayt_okuma_ve_dosya_aktarimi_bayt_kesindir() {
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\" listesi olsun\nbağlantı_boşta_süresi 20 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, LITERAL_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    a.gonder(b"A1 APPEND kutu {70000}\r\n");
    // Satır sonu eklenmeden yazılan devam yanıtı: tam iki bayt.
    assert_eq!(a.bayt(2), b"+ ");
    assert_eq!(a.satir(), "hazır");
    // İkili literal (CRLF, NUL, 8 bit dahil) ve ardından gelen fazla bayt.
    let literal: Vec<u8> = (0..70000u32).map(|i| (i % 251) as u8).collect();
    a.gonder(&literal[..30000]);
    std::thread::sleep(Duration::from_millis(50));
    a.gonder(&literal[30000..]);
    assert_eq!(a.satir(), format!("A1 OK {}", sha256(&literal)));
    assert_eq!(a.bayt(2), b"+ ");
    assert_eq!(a.satir(), "parola");
    a.gonder(b"gizli1");
    assert_eq!(a.satir(), "A2 OK gizli1");
    assert_eq!(a.satir(), "* 1 FETCH (BODY[] {70000}");
    assert_eq!(a.bayt(70000), literal);
    assert_eq!(a.satir(), ")");
    assert_eq!(a.satir(), "A3 OK 70000");
    assert!(a.kapandi_mi());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-384 (ZM-F032): IDLE benzeri kısa süreli okuma; zaman aşımında oturum
/// sürer, sunucu yoklama satırını yazar ve beklemeye döner.
const IDLE_SUNUCUSU: &str = r#"# K-384 test: IDLE benzeri yoklama.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    bağlantıya "+ idling" satırını yaz
    açık doğru olsun
    yoklama 0 olsun
    açık olduğu sürece
        satır bağlantıdan satır okumayı 1 saniye içinde dene olsun
        satır başarılıysa
            bağlantıya "A1 OK " ile satırın değeri satırını yaz
            açık yanlış olsun
        değilse
            hata satırın hatası olsun
            veri hatanın verisi olsun
            tür verinin "tür" değeri olsun
            tür "zaman_aşımı" e eşitse
                yoklamayı 1 artır
                bağlantıya "* yoklama " ile yoklama satırını yaz
            değilse
                açık yanlış olsun
    bağlantıyı kapat
"#;

#[test]
fn sureli_okuma_zaman_asiminda_oturum_surer_yarim_satir_korunur() {
    let ayarlar = "bağlantı_boşta_süresi 120 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, IDLE_SUNUCUSU, None);
    let mut a = sunucu.baglan();
    let baslangic = Instant::now();
    assert_eq!(a.satir(), "+ idling");
    assert_eq!(a.satir(), "* yoklama 1");
    // Yarım satır zaman aşımında atılmaz; sonraki okuma onu tamamlar.
    a.gonder(b"DO");
    assert_eq!(a.satir(), "* yoklama 2");
    assert!(baslangic.elapsed() < Duration::from_secs(30));
    a.gonder(b"NE\r\n");
    assert_eq!(a.satir(), "A1 OK DONE");
    assert!(a.kapandi_mi());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-396 (RFC-0039 A2d, ZM-F040): IMAP `BODY[n]` için satırlı base64 akışı,
/// kodlanmış çıktı üzerinde aralık (`BODY[n]<o.n>`), kaçış ve yokluk.
const BASE64_SUNUCUSU: &str = r#"# K-396 test: satırlı base64 aktarımı.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    komut başarılıysa
        kodlu "ekler/ek.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        bağlantıya ")" satırını yaz
        kodlu başarılıysa
            bağlantıya "A1 OK " ile kodlunun değeri satırını yaz
        parça "ekler/ek.bin" dosyasının base64 satırlarının 77 baytından 1024 baytını bağlantıya aktarmayı dene olsun
        bağlantıya ")" satırını yaz
        parça başarılıysa
            bağlantıya "A2 OK " ile parçanın değeri satırını yaz
        uç "ekler/ek.bin" dosyasının base64 satırlarının 999999999 baytından 10 baytını bağlantıya aktarmayı dene olsun
        uç başarılıysa
            bağlantıya "A3 OK " ile ucun değeri satırını yaz
        kaçış "../dis.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        kaçış başarısızsa
            hata kaçışın hatası olsun
            veri hatanın verisi olsun
            bağlantıya "A4 NO " ile verinin "tür" değeri satırını yaz
        eksik "ekler/eksik.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        eksik başarısızsa
            hata eksiğin hatası olsun
            veri hatanın verisi olsun
            bağlantıya "A5 NO " ile verinin "tür" değeri satırını yaz
    bağlantıyı kapat
"#;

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

fn ikili_ek(boy: usize) -> Vec<u8> {
    (0..boy as u64)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect()
}

#[test]
fn base64_satirli_aktarim_16_mib_bayt_kesin_aralikli_ve_kacissizdir() {
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\" listesi olsun\nbağlantı_boşta_süresi 20 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, BASE64_SUNUCUSU, None);
    // ZM-F040 ölçeği: 16 MiB + 5 bayt (son satır kısa, dolgulu).
    let ek = ikili_ek(16 * 1024 * 1024 + 5);
    std::fs::create_dir_all(sunucu.kok().join("ekler")).unwrap();
    std::fs::write(sunucu.kok().join("ekler/ek.bin"), &ek).unwrap();
    let beklenen = basvuru_base64_satirli(&ek);
    let e = 4 * ek.len().div_ceil(3);
    assert_eq!(beklenen.len(), e + 2 * e.div_ceil(76));
    let mut a = sunucu.baglan();
    let baslangic = Instant::now();
    a.gonder(b"A1 FETCH 1 BODY[2]\r\n");
    assert!(a.bayt(beklenen.len()) == beklenen, "kodlanmış çıktı farklı");
    let sure = baslangic.elapsed();
    assert_eq!(a.satir(), ")");
    assert_eq!(a.satir(), format!("A1 OK {}", beklenen.len()));
    // Aralık satır ortasından başlar (77 = birinci satırın LF'si).
    assert_eq!(a.bayt(1024), &beklenen[77..77 + 1024]);
    assert_eq!(a.satir(), ")");
    assert_eq!(a.satir(), "A2 OK 1024");
    assert_eq!(a.satir(), "A3 OK 0");
    assert_eq!(a.satir(), "A4 NO dosya");
    assert_eq!(a.satir(), "A5 NO dosya");
    assert!(a.kapandi_mi());
    // ZM-F040 geçici çözümü (57 baytlık okuma döngüsü) 29,6 sn sürüyordu.
    assert!(sure < Duration::from_secs(20), "16 MiB aktarım {sure:?}");
    eprintln!("K-396 16 MiB satırlı base64 aktarımı: {sure:?}");
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-396: kaynak dosya tavanı 32 MiB (K-395 yazma tavanıyla hizalı);
/// `bağlantı_blok_sınırı` 1 GiB olsa da tavanı aşan dosyadan bayt çıkmaz.
const BASE64_TAVAN: &str = r#"# K-396 test: 32 MiB kaynak tavanı.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    komut başarılıysa
        tam "ekler/tavan.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        bağlantıya ")" satırını yaz
        tam başarılıysa
            bağlantıya "B1 OK " ile tamın değeri satırını yaz
        son "ekler/tavan.bin" dosyasının base64 satırlarının 45916494 baytından 100 baytını bağlantıya aktarmayı dene olsun
        bağlantıya ")" satırını yaz
        son başarılıysa
            bağlantıya "B2 OK " ile sonun değeri satırını yaz
        fazla "ekler/fazla.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        fazla başarısızsa
            hata fazlanın hatası olsun
            veri hatanın verisi olsun
            bağlantıya "B3 NO " ile verinin "tür" değeri satırını yaz
        dilim "ekler/fazla.bin" dosyasının base64 satırlarının 0 baytından 10 baytını bağlantıya aktarmayı dene olsun
        dilim başarısızsa
            hata dilimin hatası olsun
            veri hatanın verisi olsun
            bağlantıya "B4 NO " ile verinin "tür" değeri satırını yaz
    bağlantıyı kapat
"#;

#[test]
fn base64_aktarim_kaynak_tavani_32_mib_gecer_bir_bayt_fazlasi_reddedilir() {
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\" listesi olsun\nbağlantı_boşta_süresi 20 olsun\nbağlantı_blok_sınırı 1073741824 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, BASE64_TAVAN, None);
    const TAVAN: usize = 32 * 1024 * 1024;
    let ek = ikili_ek(TAVAN + 1);
    std::fs::create_dir_all(sunucu.kok().join("ekler")).unwrap();
    std::fs::write(sunucu.kok().join("ekler/tavan.bin"), &ek[..TAVAN]).unwrap();
    std::fs::write(sunucu.kok().join("ekler/fazla.bin"), &ek).unwrap();
    let beklenen = basvuru_base64_satirli(&ek[..TAVAN]);
    // e = 4·⌈b/3⌉ = 44 739 244; toplam = e + 2·⌈e/76⌉ = 45 916 594.
    assert_eq!(beklenen.len(), 45_916_594);
    let mut a = sunucu.baglan();
    a.gonder(b"B1 FETCH 1 BODY[2]\r\n");
    assert!(a.bayt(beklenen.len()) == beklenen, "tavandaki dosya farklı");
    assert_eq!(a.satir(), ")");
    assert_eq!(a.satir(), format!("B1 OK {}", beklenen.len()));
    // Aralıklı biçim tavandaki dosyanın son 100 baytına konumlanır.
    assert_eq!(a.bayt(100), &beklenen[beklenen.len() - 100..]);
    assert_eq!(a.satir(), ")");
    assert_eq!(a.satir(), "B2 OK 100");
    assert_eq!(a.satir(), "B3 NO boyut_aşımı");
    assert_eq!(a.satir(), "B4 NO boyut_aşımı");
    assert!(a.kapandi_mi());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn base64_aktarim_dosya_okuma_yetkinligi_olmadan_denetimden_gecmez() {
    let dinleyici = TcpListener::bind("127.0.0.1:0").unwrap();
    let proje = Proje::yeni(dinleyici.local_addr().unwrap(), "", BASE64_SUNUCUSU);
    let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["denetle"])
        .arg(&proje.0)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&cikti.stderr);
    assert!(!cikti.status.success(), "{stderr}");
    assert!(
        stderr.contains("T054") && stderr.contains("dosya-okuma"),
        "{stderr}"
    );
}

const BASE64_KOPAN: &str = r#"# K-396 test: karşı taraf akış ortasında kapatır.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    kodlu "ekler/ek.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
    kodlu başarısızsa
        hata kodlunun hatası olsun
        veri hatanın verisi olsun
        "sonuc.txt" dosyasına verinin "tür" değeri yaz
    bağlantıyı kapat
"#;

#[test]
fn base64_aktarimda_kopan_karsi_taraf_yazilamadi_sonucudur() {
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\", \"dosya-yazma\" listesi olsun\nbağlantı_boşta_süresi 20 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, BASE64_KOPAN, None);
    std::fs::create_dir_all(sunucu.kok().join("ekler")).unwrap();
    std::fs::write(
        sunucu.kok().join("ekler/ek.bin"),
        ikili_ek(16 * 1024 * 1024),
    )
    .unwrap();
    let mut a = sunucu.baglan();
    a.gonder(b"A1 FETCH 1 BODY[2]\r\n");
    assert_eq!(a.bayt(4096).len(), 4096);
    drop(a);
    let sonuc = sunucu.kok().join("sonuc.txt");
    assert!(
        bekle_ki(|| std::fs::read_to_string(&sonuc).is_ok_and(|m| m.contains("yazılamadı"))),
        "{:?}",
        std::fs::read_to_string(&sonuc)
    );
    // Sunucu ayakta: sonraki bağlantı yeniden aktarıma başlar.
    let mut b = sunucu.baglan();
    b.gonder(b"A2 FETCH 1 BODY[2]\r\n");
    assert_eq!(b.bayt(76), &basvuru_base64_satirli(&ikili_ek(57))[..76]);
    drop(b);
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

const BASE64_VERI: &str = r#"# K-396 test: paylaşılan veri kökünden aktarım.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    kodlu "veri:ekler/t1-ab12" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
    kodlu başarılıysa
        bağlantıya "A1 OK " ile kodlunun değeri satırını yaz
    kaçış "veri:../sir.txt" dosyasının base64 satırlarının 0 baytından 10 baytını bağlantıya aktarmayı dene olsun
    kaçış başarısızsa
        hata kaçışın hatası olsun
        veri hatanın verisi olsun
        bağlantıya "A2 NO " ile verinin "tür" değeri satırını yaz
    bağlantıyı kapat
"#;

#[test]
fn base64_aktarim_veri_kokunden_okur_kok_disina_cikmaz() {
    use std::os::unix::fs::PermissionsExt;
    let taban = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "zee-k396-{}-{}",
        std::process::id(),
        SIRA.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(taban.join("depo/ekler")).unwrap();
    std::fs::write(taban.join("sir.txt"), b"kok disi sir").unwrap();
    for (klasor, kip) in [("", 0o700), ("depo", 0o755), ("depo/ekler", 0o770)] {
        std::fs::set_permissions(taban.join(klasor), std::fs::Permissions::from_mode(kip)).unwrap();
    }
    let ek = ikili_ek(1000);
    std::fs::write(taban.join("depo/ekler/t1-ab12"), &ek).unwrap();
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"veri-okuma\" listesi olsun\nveri_kökü \"ZEE_K396_DEPO\" olsun\nbağlantı_boşta_süresi 20 olsun\n";
    let ortam = format!("ZEE_K396_DEPO='{}'", taban.join("depo").display());
    let mut sunucu = Sunucu::baslat_ortamla(ayarlar, BASE64_VERI, None, &ortam);
    let mut a = sunucu.baglan();
    a.gonder(b"A1 FETCH 1 BODY[2]\r\n");
    let beklenen = basvuru_base64_satirli(&ek);
    assert_eq!(a.bayt(beklenen.len()), beklenen);
    assert_eq!(a.satir(), format!("A1 OK {}", beklenen.len()));
    assert_eq!(a.satir(), "A2 NO dosya");
    assert!(a.kapandi_mi());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    let _ = std::fs::remove_dir_all(&taban);
}

/// K-408 (ZM-F049): `… dosyasını base64 satırlarıyla "<hedef>" dosyasına
/// eklemeyi dene` K-396 bağlantı aktarımının dosya hedefli aynasıdır; aynı
/// kaynaktan bağlantıya akan baytlar ile hedefe eklenen baytlar bayt bayt
/// aynıdır (ekli giden iletinin DKIM `bh=`'si dosyadan alınabilsin diye).
const BASE64_AYNA: &str = r#"# K-408 test: bağlantı ve dosya çıktısı aynı.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    komut bağlantıdan satır okumayı dene olsun
    komut başarılıysa
        kodlu "ekler/ek.bin" dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun
        bağlantıya ")" satırını yaz
        eklenen "ekler/ek.bin" dosyasını base64 satırlarıyla "govde.eml" dosyasına eklemeyi dene olsun
        kodlu başarılıysa
            eklenen başarılıysa
                bağlantıya "C1 OK " ile kodlunun değeri ile " " ile eklenenin değeri satırını yaz
    bağlantıyı kapat
"#;

#[test]
fn base64_satirlari_dosyaya_ekleme_baglanti_aktarimiyla_bayt_bayt_ayni() {
    let ayarlar = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\", \"dosya-yazma\" listesi olsun\nbağlantı_boşta_süresi 20 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, BASE64_AYNA, None);
    // Son satır kısa ve dolgulu: 1 MiB + 5 bayt.
    let ek = ikili_ek(1024 * 1024 + 5);
    std::fs::create_dir_all(sunucu.kok().join("ekler")).unwrap();
    std::fs::write(sunucu.kok().join("ekler/ek.bin"), &ek).unwrap();
    let onek = b"Content-Transfer-Encoding: base64\r\n\r\n";
    std::fs::write(sunucu.kok().join("govde.eml"), onek).unwrap();
    let beklenen = basvuru_base64_satirli(&ek);
    let mut a = sunucu.baglan();
    a.gonder(b"C1 FETCH 1 BODY[2]\r\n");
    let agdan = a.bayt(beklenen.len());
    assert!(agdan == beklenen, "bağlantı çıktısı başvurudan farklı");
    assert_eq!(a.satir(), ")");
    let n = beklenen.len();
    assert_eq!(a.satir(), format!("C1 OK {n} {n}"));
    assert!(a.kapandi_mi());
    let dosya = std::fs::read(sunucu.kok().join("govde.eml")).unwrap();
    assert_eq!(&dosya[..onek.len()], onek, "önek korunur");
    assert!(
        dosya[onek.len()..] == agdan[..],
        "dosya çıktısı bağlantıyla aynı"
    );
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-430 (ZM-F057): saf Zee ile QP + UTF-8 çözen alıcı (fixture başlığına bak).
const BLOK_ADIM_SUNUCUSU: &str = include_str!("fixtures/blok-adim-butcesi/ana.dil");
const BLOK_ADIM_AYARLARI: &str = "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\" listesi olsun\nbağlantı_boşta_süresi 1200 olsun\n";

/// Türkçe yoğun HTML gövdesi: her paragraf ~110 harf, ~25'i iki baytlık.
fn turkce_html(paragraf: usize) -> String {
    let p = "<p>Değerli müşterimiz, şubemizdeki işlemlerinizi güvenle sürdürebilmeniz için ödeme çizelgenizi güncelledik; ağır yük taşıyan özgün gümüş çiçekli çekmeceler İğdır ve Çorum şubelerinde.</p>\n";
    format!("<html><body>\n{}</body></html>\n", p.repeat(paragraf))
}

/// RFC 2045 quoted-printable (76 sütun, `=\r\n` yumuşak kırma, CRLF satır
/// sonu) ve SMTP nokta doldurma; `.\r\n` sonlandırıcısı dahil.
fn qp_data_blogu(metin: &str) -> Vec<u8> {
    let mut qp = Vec::new();
    let mut sutun = 0;
    for &b in metin.as_bytes() {
        if b == b'\n' {
            qp.extend_from_slice(b"\r\n");
            sutun = 0;
            continue;
        }
        let parca = if (b == b' ' || b.is_ascii_graphic()) && b != b'=' {
            vec![b]
        } else {
            format!("={b:02X}").into_bytes()
        };
        if sutun + parca.len() > 75 {
            qp.extend_from_slice(b"=\r\n");
            sutun = 0;
        }
        sutun += parca.len();
        qp.extend(parca);
    }
    let mut blok = Vec::new();
    for satir in qp.split_inclusive(|&b| b == b'\n') {
        if satir.first() == Some(&b'.') {
            blok.push(b'.');
        }
        blok.extend_from_slice(satir);
    }
    blok.extend_from_slice(b".\r\n");
    blok
}

/// Zee çözücüsünün yanıtı: HTML kaçışlı metin + ASCII katlamalı arama metni
/// harf sayısı (CRLF iki harf, `<`/`>` dört, `&` beş).
fn beklenen_harf_sayisi(metin: &str) -> usize {
    let kacisli: usize = metin
        .chars()
        .map(|h| match h {
            '\n' => 2,
            '<' | '>' => 4,
            '&' => 5,
            _ => 1,
        })
        .sum();
    2 * kacisli
}

fn yavas_istemci(sunucu: &mut Sunucu) -> Istemci {
    let a = sunucu.baglan();
    // Debug derlemede ve yavaş CI'da on milyonlarca adım dakikalar sürebilir.
    a.akis
        .set_read_timeout(Some(Duration::from_secs(900)))
        .unwrap();
    a
}

#[test]
fn blok_birimi_buyuk_kodlanmis_turkce_govdeyi_saf_zee_ile_cozer() {
    let mut sunucu = Sunucu::baslat(BLOK_ADIM_AYARLARI, BLOK_ADIM_SUNUCUSU, None);
    let mut a = yavas_istemci(&mut sunucu);
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    // ~880 KB QP; çözücü kodlanmış bayt başına ~18 adım harcar (~16 M adım).
    let html = turkce_html(2500);
    let blok = qp_data_blogu(&html);
    assert!(blok.len() >= 800 * 1024, "{}", blok.len());
    assert_eq!(a.komut("DATA"), "354 bitir");
    a.gonder(&blok);
    // Düzeltme öncesi tek bloğun işlenmesi 10 000 000 adımı aşar: C023,
    // bağlantı yanıtsız kapanır.
    let yanit = a.satir();
    if yanit != format!("250 {}", beklenen_harf_sayisi(&html)) {
        sunucu.sigterm();
        let (_, stderr) = sunucu.bitir(Duration::from_secs(60));
        panic!("blok birimi çözüm adımlarını taşımalı; yanıt {yanit:?}: {stderr}");
    }
    assert_eq!(a.komut("QUIT"), "221 hoşça kal");
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(60));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(!stderr.contains("C023"), "{stderr}");
}

#[test]
fn kucuk_bloktan_sonra_sonlanmayan_dongu_yine_c023_ile_kesilir() {
    let mut sunucu = Sunucu::baslat(BLOK_ADIM_AYARLARI, BLOK_ADIM_SUNUCUSU, None);
    let mut a = yavas_istemci(&mut sunucu);
    assert_eq!(a.satir(), "220 zee.test ESMTP");
    assert_eq!(a.komut("DONGU"), "354 bitir");
    a.gonder(b"kisa govde\r\n.\r\n");
    // Bütçe 10 000 000 + 1024 x 12 adımdır; döngü onu tüketip yalnız bu
    // bağlantıyı kapatır, yanıt yazılmaz.
    assert!(a.kapandi_mi(), "sonsuz döngü adım bütçesiyle kesilmeli");
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(60));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(
        stderr.contains("C023") && stderr.contains("çalışma adımı"),
        "{stderr}"
    );
}

/// K-471 (ürün H, ZM-AUD-16): tek komutun yanıtı 600.000 satırdır ve satır
/// başına ~20 sayaç artırımı harcar; tek birimin 10 M adımını aşar.
const BUYUK_YANIT_SUNUCUSU: &str = r#"# K-471 test: gerçek sokette büyük yanıt.
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    bağlantıya "+ hazır" satırını yaz
    komut bağlantıdan satır okumayı dene olsun
    sıra 0 olsun
    600000 kez tekrarla
        sırayı 1 artır
        sayaç 0 olsun
        20 kez tekrarla
            sayacı 1 artır
        bağlantıya "* " ile sıra ile " FETCH (UID " ile sıra ile " FLAGS ())" satırını yaz
    bağlantıya "A1 OK bitti" satırını yaz
    bağlantıyı kapat
"#;

fn yanit_satirini_denetle(
    okuyucu: &mut impl BufRead,
    sira: usize,
    beklenen: &str,
) -> Result<(), String> {
    let mut gelen = String::new();
    let adet = okuyucu
        .read_line(&mut gelen)
        .map_err(|hata| format!("{sira}. satır okunamadı: {hata}"))?;
    if adet == 0 {
        return Err(format!("{sira}. satır beklenirken erken EOF"));
    }
    if gelen != beklenen {
        return Err(format!(
            "{sira}. satırda {beklenen:?} beklendi, {gelen:?} geldi"
        ));
    }
    Ok(())
}

fn buyuk_yaniti_denetle(okuyucu: &mut impl BufRead, adet: usize) -> Result<(), String> {
    for sira in 1..=adet {
        let satir = format!("* {sira} FETCH (UID {sira} FLAGS ())\r\n");
        yanit_satirini_denetle(okuyucu, sira, &satir)?;
    }
    yanit_satirini_denetle(okuyucu, adet + 1, "A1 OK bitti\r\n")?;
    // Boş bir CRLF satırı bile fazladır. Önce BufReader'da kalan baytları gör.
    let kalan = okuyucu
        .fill_buf()
        .map_err(|hata| format!("{}. satırdan sonra EOF okunamadı: {hata}", adet + 1))?;
    if !kalan.is_empty() {
        return Err(format!("{}. satırda EOF yerine ek veri geldi", adet + 2));
    }
    Ok(())
}

#[test]
fn buyuk_yanit_denetimi_bozuk_eksik_ve_fazla_satirlari_reddeder() {
    let tam = "* 1 FETCH (UID 1 FLAGS ())\r\n* 2 FETCH (UID 2 FLAGS ())\r\nA1 OK bitti\r\n";
    buyuk_yaniti_denetle(&mut tam.as_bytes(), 2).unwrap();
    for (bozuk, sira) in [
        (tam.replace("* 2", "? 2"), 2),
        (tam.replace("UID 2", "UID 1"), 2),
        (tam.replacen("\r\n", "\n", 1), 1),
        (tam.replace("* 2 FETCH (UID 2 FLAGS ())\r\n", ""), 2),
        (tam.replace("A1 OK bitti\r\n", ""), 3),
        (tam.replace("A1 OK", "A1 NO"), 3),
        (format!("{tam}\r\n"), 4),
        (format!("{tam}fazla\r\n"), 4),
        (format!("{tam}x"), 4),
    ] {
        let hata = buyuk_yaniti_denetle(&mut bozuk.as_bytes(), 2).unwrap_err();
        assert!(hata.starts_with(&format!("{sira}. satır")), "{hata}");
    }
}

fn buyuk_yaniti_iste(mut a: Istemci) -> Result<(), String> {
    yanit_satirini_denetle(&mut a.okuyucu, 0, "+ hazır\r\n")?;
    a.akis
        .write_all(b"A1 FETCH\r\n")
        .map_err(|hata| format!("FETCH gönderilemedi: {hata}"))?;
    std::thread::sleep(Duration::from_secs(3));
    buyuk_yaniti_denetle(&mut a.okuyucu, 600_000)
}

/// K-471: gerçek süreç ve gerçek TCP. İstemci komutu gönderip üç saniye
/// okumaz. Gecikmeli okumada tüm yanıt sırayla ve C023 olmadan gelmelidir.
/// Çekirdek tamponunun ne zaman dolduğu ayrıca ölçülmez.
#[test]
fn buyuk_yanit_gercek_sokette_geri_basincla_kesilmeden_yazilir() {
    let ayarlar = "bağlantı_boşta_süresi 120 olsun\n";
    let mut sunucu = Sunucu::baslat(ayarlar, BUYUK_YANIT_SUNUCUSU, None);
    let sonuc = buyuk_yaniti_iste(yavas_istemci(&mut sunucu));
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(60));
    if let Err(hata) = sonuc {
        panic!("{hata}; sunucu çıkışı {kod:?}, stderr: {stderr}");
    }
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(!stderr.contains("C023"), "{stderr}");
}

/// K-473 (ürün H, ZM-ZEE-02). Sunucu yardımcısının devrettiği soketin adı
/// smtp_v4. Proje kaynağında yalnızca dinleyicinin bu adını uyarla.
fn imap_literal_sunucusu(bosta_sn: u64) -> Sunucu {
    let kaynak = include_str!("../../dogfood/urun-h/imap-literal-baytlari/ana.dil")
        .replace("\"imap_v4\" dinleyicisinde", "\"smtp_v4\" dinleyicisinde");
    let ayarlar = format!(
        "yetkinlikler \"ağ-dinleyici\", \"dosya-okuma\", \"dosya-yazma\" listesi olsun\n\
         bağlantı_sınırı 1 olsun\nbağlantı_boşta_süresi {bosta_sn} olsun\n"
    );
    Sunucu::baslat(&ayarlar, &kaynak, None)
}

const IMAP_ISTEK: &[u8] = b"5\r\n\x00\x80\xff\r\nA2 NOOP\r\n";

fn imap_literal_yaniti(sunucu: &Sunucu, mut a: Istemci, beklenen: &[u8]) {
    let mut gelen = Vec::new();
    a.okuyucu
        .by_ref()
        .take(beklenen.len() as u64 + 1)
        .read_to_end(&mut gelen)
        .expect("literal ve EOF");
    assert_eq!(gelen, beklenen);
    assert!(bekle_ki(|| sunucu.blok_dosyalari().is_empty()));
}

fn imap_yarim_blok(sunucu: &Sunucu, beklenen: &[u8]) -> bool {
    matches!(sunucu.blok_dosyalari().as_slice(), [yol]
        if std::fs::read(yol).ok().as_deref() == Some(beklenen))
}

fn imap_beklenen(ham: &[u8]) -> Vec<u8> {
    let mut yanit = ham.to_vec();
    yanit.extend_from_slice(format!("A2 OK {}\r\n", sha256(ham)).as_bytes());
    yanit
}

#[test]
fn imap_literal_iki_blok_ve_ardindaki_komut_bayt_bayt_korunur() {
    let mut sunucu = imap_literal_sunucusu(30);
    let hedef = sunucu.kok().join("literal.bin");
    let yanit = imap_beklenen(b"\x00\x80\xff\r\n");
    let mut a = sunucu.baglan();
    a.gonder(IMAP_ISTEK);
    imap_literal_yaniti(&sunucu, a, &yanit);
    assert!(!hedef.try_exists().unwrap());

    // TCP yazımları birleşebilir. İkinci bloğun önce ilk baytını, sonra
    // CR'ye kadarki bölümünü dosyada görmeden sonrakini gönderme.
    let mut b = sunucu.baglan();
    b.gonder(b"5\r\n\x00\x80");
    assert!(bekle_ki(|| imap_yarim_blok(&sunucu, b"\x80")));
    b.gonder(b"\xff\r");
    assert!(bekle_ki(|| imap_yarim_blok(&sunucu, b"\x80\xff\r")));
    b.gonder(b"\nA2 NOOP\r\n");
    imap_literal_yaniti(&sunucu, b, &yanit);

    // Beş baytlık örneğe sabitlenmediğini ve üst sınırın dahil olduğunu göster.
    for boy in [2, 8192] {
        let ham: Vec<_> = (0..boy).map(|i| (i % 256) as u8).collect();
        let mut c = sunucu.baglan();
        c.gonder(format!("{boy}\r\n").as_bytes());
        c.gonder(&ham);
        c.gonder(b"A2 NOOP\r\n");
        imap_literal_yaniti(&sunucu, c, &imap_beklenen(&ham));
        assert!(!hedef.try_exists().unwrap());
    }
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn imap_literal_sinir_eof_yarim_blok_ve_sureyi_ayirir_hedefi_ezmez() {
    let mut sunucu = imap_literal_sunucusu(2);
    let hedef = sunucu.kok().join("literal.bin");
    for (istek, tur) in [
        ("8193\r\n", "boyut_aşımı"),
        ("1\r\n", "geçersiz"),
        ("x\r\n", "geçersiz"),
        ("2\r\nabA9 NOOP\r\n", "komut"),
    ] {
        let mut a = sunucu.baglan();
        a.gonder(istek.as_bytes());
        imap_literal_yaniti(&sunucu, a, format!("A2 NO {tur}\r\n").as_bytes());
    }

    // Boy satırından sonra 0, 1 ve 4 baytta yazma ucunu kapat.
    for (boy, tur) in [(0, "kapandı"), (1, "yarım"), (4, "yarım")] {
        let mut a = sunucu.baglan();
        a.gonder(&IMAP_ISTEK[..3 + boy]);
        a.akis.shutdown(std::net::Shutdown::Write).unwrap();
        imap_literal_yaniti(&sunucu, a, format!("A2 NO {tur}\r\n").as_bytes());
        assert!(!hedef.try_exists().unwrap());
    }
    // Yazma ucu açık ve aynı son bayt eksik. Hata türü farklı olmalı.
    let mut a = sunucu.baglan();
    a.gonder(&IMAP_ISTEK[..7]);
    imap_literal_yaniti(&sunucu, a, "A2 NO zaman_aşımı\r\n".as_bytes());
    assert!(!hedef.try_exists().unwrap());

    let mut a = sunucu.baglan();
    a.gonder(IMAP_ISTEK);
    imap_literal_yaniti(&sunucu, a, &imap_beklenen(b"\x00\x80\xff\r\n"));

    // İlk bayt gittiğinde ikinci dosya oluşturulamazsa, hata satırı da
    // istemcinin gözünde literal'in parçasıdır. Yalnız ilk bayt ve EOF gelmeli.
    let devam = sunucu.kok().join("devam.bin");
    assert!(!devam.try_exists().unwrap());
    std::fs::write(&devam, b"koru").unwrap();
    let mut a = sunucu.baglan();
    a.gonder(IMAP_ISTEK);
    imap_literal_yaniti(&sunucu, a, b"\x00");
    assert_eq!(std::fs::read(&devam).unwrap(), b"koru");
    assert!(!hedef.try_exists().unwrap());
    std::fs::remove_file(&devam).unwrap();

    std::fs::write(&hedef, b"ilk").unwrap();
    let mut a = sunucu.baglan();
    a.gonder(IMAP_ISTEK);
    imap_literal_yaniti(&sunucu, a, b"A2 NO dosya\r\n");
    assert_eq!(std::fs::read(&hedef).unwrap(), b"ilk");
    std::fs::remove_file(&hedef).unwrap();

    // Her iki çakışmadan sonra yeni bağlantı tam yanıt alabilmeli.
    let mut a = sunucu.baglan();
    a.gonder(IMAP_ISTEK);
    imap_literal_yaniti(&sunucu, a, &imap_beklenen(b"\x00\x80\xff\r\n"));
    assert!(!hedef.try_exists().unwrap());
    assert!(!devam.try_exists().unwrap());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn imap_ham_baytlar_dosyasiz_sinir_eof_eksik_ve_zaman_asimi() {
    let kaynak = include_str!("../../dogfood/urun-h/imap-ham-baytlar/ana.dil")
        .replace("\"imap_v4\" dinleyicisinde", "\"smtp_v4\" dinleyicisinde");
    // Dosya yetkileri yok. Eski iki aktarma yolu doluyken de çalışmalı.
    let mut sunucu = Sunucu::baslat(
        "bağlantı_satır_sınırı 8192 olsun\nbağlantı_boşta_süresi 2 olsun\n",
        &kaynak,
        None,
    );
    for yol in ["literal.bin", "devam.bin"] {
        std::fs::write(sunucu.kok().join(yol), b"koru").unwrap();
    }
    for boy in [2, 5, 8192] {
        let ham = if boy == 5 {
            IMAP_ISTEK[3..8].to_vec()
        } else {
            ikili_ek(boy)
        };
        let mut a = sunucu.baglan();
        a.gonder(format!("{boy}\r\n").as_bytes());
        for k in ham.chunks(137) {
            a.gonder(k);
        }
        a.gonder(b"A2 NOOP\r\n");
        imap_literal_yaniti(&sunucu, a, &imap_beklenen(&ham));
    }
    for (istek, tur) in [
        ("8193\r\n", "boyut_aşımı"),
        ("1\r\n", "geçersiz"),
        ("2\r\nabA9 NOOP\r\n", "komut"),
    ] {
        let mut a = sunucu.baglan();
        a.gonder(istek.as_bytes());
        imap_literal_yaniti(&sunucu, a, format!("A2 NO {tur}\r\n").as_bytes());
    }
    for (adet, tur) in [(0, "kapandı"), (1, "yarım"), (4, "yarım")] {
        let mut a = sunucu.baglan();
        a.gonder(&IMAP_ISTEK[..3 + adet]);
        a.akis.shutdown(std::net::Shutdown::Write).unwrap();
        imap_literal_yaniti(&sunucu, a, format!("A2 NO {tur}\r\n").as_bytes());
    }
    let mut a = sunucu.baglan();
    a.gonder(&IMAP_ISTEK[..7]);
    imap_literal_yaniti(&sunucu, a, "A2 NO zaman_aşımı\r\n".as_bytes());
    for yol in ["literal.bin", "devam.bin"] {
        assert_eq!(std::fs::read(sunucu.kok().join(yol)).unwrap(), b"koru");
    }
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

#[test]
fn ham_baytlar_yavas_istemci_hizliyi_bekletmez_ve_sira_korunur() {
    let kaynak = r#"
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    başlangıç bağlantıdan 8192 baytı ham okumayı dene olsun
    başlangıç başarılıysa
        paket başlangıcın değeri olsun
        512 kez tekrarla
            yazım bağlantıya paket baytlarını yazmayı dene olsun
            yazım başarısızsa
                bağlantıyı kapat
        bağlantıya "SON" satırını yaz
    bağlantıyı kapat
"#;
    let mut sunucu = Sunucu::baslat(
        "bağlantı_satır_sınırı 8192 olsun\nbağlantı_boşta_süresi 60 olsun\n",
        kaynak,
        None,
    );
    let veri = ikili_ek(8192);
    let mut yavas = sunucu.baglan();
    yavas.gonder(&veri);
    let mut farkli = veri.clone();
    farkli.reverse();
    let mut hizli = sunucu.baglan();
    hizli.gonder(&farkli);
    for (istemci, beklenen) in [(&mut hizli, &farkli), (&mut yavas, &veri)] {
        for _ in 0..512 {
            assert_eq!(&istemci.bayt(8192), beklenen);
        }
        assert_eq!(istemci.satir(), "SON");
        assert!(istemci.kapandi_mi());
    }
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
}

/// K-471, ürün H, ZM-ZEE-05. Aynı ürün küçültmesi, test dinleyicisinin adıyla.
fn imap_yazma_sunucusu(adet: usize, okuma: usize, yazma: usize) -> Sunucu {
    let kaynak = include_str!("../../dogfood/urun-h/imap-yazma-suresi/ana.dil")
        .replace("\"imap_v4\"", "\"smtp_v4\"")
        .replace("3000000 kez", &format!("{adet} kez"));
    let ayarlar = format!(
        "bağlantı_boşta_süresi {okuma} olsun\nbağlantı_yazma_süresi {yazma} olsun\n\
         bağlantı_sınırı 2 olsun\nbağlantı_dolu_yanıtı \"421 Dolu\" olsun\n"
    );
    Sunucu::baslat(&ayarlar, &kaynak, None)
}

#[test]
fn yazma_suresi_okumayan_imap_esini_keser_ve_yuvayi_birakir() {
    let mut sunucu = imap_yazma_sunucusu(3_000_000, 1800, 2);
    let mut a = sunucu.baglan();
    let mut b = sunucu.baglan();
    assert_eq!(a.satir(), "+ hazır");
    assert_eq!(b.satir(), "+ hazır");
    let bas = Instant::now();
    a.gonder(b"A1 FETCH\r\n");
    // İlk satırı gördükten sonra A hiçbir bayt okumaz. B okumada bekler.
    assert_eq!(a.satir(), "* 1 FETCH (UID 1 FLAGS ())");
    assert_eq!(sunucu.baglan().satir(), "421 Dolu");
    // İki yuvadan biri serbest kalınca yeni eş hemen hizmet alabilmeli.
    assert!(bekle_ki(|| {
        let mut c = sunucu.baglan();
        match c.satir().as_str() {
            "421 Dolu" => false,
            "+ hazır" => {
                assert_eq!(c.komut("A2 NOOP"), "A2 OK");
                true
            }
            yanit => panic!("beklenmeyen karşılama {yanit:?}"),
        }
    }));
    assert!(bas.elapsed() >= Duration::from_secs(2));
    assert_eq!(b.komut("A2 NOOP"), "A2 OK");
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(
        stderr.contains("C030")
            && stderr.contains("yazılamadı")
            && stderr.contains("bağlantı_yazma_süresi"),
        "{stderr}"
    );
    assert!(!stderr.contains("C023"), "{stderr}");
}

#[test]
fn yazma_suresi_ilerleyen_imap_yanitini_ve_kardesini_kesmez() {
    // Release koşusu ürünün üç milyon satırlık yanıtını birebir doğrular.
    // Günlük debug kapısında aynı akışın ilk 150 bin satırı yeterli.
    let adet = if cfg!(debug_assertions) {
        150_000
    } else {
        3_000_000
    };
    let mut sunucu = imap_yazma_sunucusu(adet, 1, 4);
    let mut a = yavas_istemci(&mut sunucu);
    assert_eq!(a.satir(), "+ hazır");
    a.gonder(b"A1 FETCH\r\n");
    // İlk okuma duraklaması okuma süresini aşar. Sonra istemci 4 sn'den
    // uzun bir süre boyunca küçük dilimler halinde okumaya devam eder.
    std::thread::sleep(Duration::from_secs(2));
    let mut b = sunucu.baglan();
    assert_eq!(b.satir(), "+ hazır");
    assert_eq!(b.komut("A2 NOOP"), "A2 OK");
    for sira in 1..=adet {
        if sira <= 120_000 && sira % 5_000 == 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        let satir = format!("* {sira} FETCH (UID {sira} FLAGS ())\r\n");
        yanit_satirini_denetle(&mut a.okuyucu, sira, &satir).unwrap();
    }
    yanit_satirini_denetle(&mut a.okuyucu, adet + 1, "A1 OK bitti\r\n").unwrap();
    assert!(a.okuyucu.fill_buf().unwrap().is_empty());
    sunucu.sigterm();
    let (kod, stderr) = sunucu.bitir(Duration::from_secs(30));
    assert_eq!(kod, Some(0), "{stderr}");
    assert!(
        !stderr.contains("C023") && !stderr.contains("C030"),
        "{stderr}"
    );
}

const URUN_J_UDP: &str = include_str!("../../dogfood/urun-j/datagram/ana.dil");
const UDP_PROJE: &str = include_str!("../../dogfood/urun-j/datagram/proje.dil");

fn udp_sunucu(adres: SocketAddr, soket: impl AsRawFd, kaynak: &str, bildirim: &str) -> Sunucu {
    let proje = Proje::yeni(adres, "", kaynak);
    std::fs::write(
        proje.0.join("proje.dil"),
        bildirim.replace("127.0.0.1:4400", &adres.to_string()),
    )
    .unwrap();
    Sunucu::devral(proje, adres, soket, None, "", "medya_v4")
}

fn udp_istemci(sunucu: &Sunucu) -> UdpSocket {
    let soket = UdpSocket::bind((sunucu.adres.ip(), 0)).unwrap();
    soket.connect(sunucu.adres).unwrap();
    soket
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    soket
}

fn udp_yanit(soket: &UdpSocket, beklenen: &[u8]) {
    let mut yanit = [0; 1500];
    let n = soket.recv(&mut yanit).unwrap();
    assert_eq!(&yanit[..n], beklenen);
}

#[test]
fn udp_urun_j_iki_gonderen_tek_paket_kesme_ve_birlestirme_yok() {
    let soket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let s = udp_sunucu(soket.local_addr().unwrap(), soket, URUN_J_UDP, UDP_PROJE);
    let (a, b) = (udp_istemci(&s), udp_istemci(&s));
    let mut tam = vec![0u8; 1200];
    tam[24..28].copy_from_slice(&1168u32.to_be_bytes());
    tam[32..36].copy_from_slice(&[0, 0xff, 13, 10]);
    let mut uzun = tam.clone();
    uzun[32] = 9;
    uzun.push(1);
    // Kesilmiş 1200 baytlık ilk kısmı tek başına geçerli olurdu.
    a.send(&uzun).unwrap();
    a.send(&uzun[..100]).unwrap();
    a.send(&uzun[100..1200]).unwrap();
    let mut diger = tam.clone();
    diger[32] = 8;
    a.send(&tam).unwrap();
    b.send(&diger).unwrap();
    udp_yanit(&a, &tam);
    udp_yanit(&b, &diger);
    a.send(&diger).unwrap();
    udp_yanit(&a, &diger);
    s.sigterm();
    let (kod, hata) = s.bitir(Duration::from_secs(10));
    assert_eq!(kod, Some(0), "{hata}");
}

const DATAGRAM_YANKI: &str = r#"
"medya_v4" dinleyicisinde datagram geldiğinde
    ilk bağlantıya datagram baytlarını yazmayı dene olsun
    ikinci bağlantıya datagram baytlarını yazmayı dene olsun
"#;

#[test]
fn udp_bos_datagram_eof_degil_ve_tek_yanit_var() {
    let soket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let s = udp_sunucu(
        soket.local_addr().unwrap(),
        soket,
        DATAGRAM_YANKI,
        UDP_PROJE,
    );
    let a = udp_istemci(&s);
    for yuk in [&[][..], &[0, 13, 10, 0xff], &[0x42]] {
        a.send(yuk).unwrap();
        udp_yanit(&a, yuk);
    }
    s.sigterm();
    let (kod, hata) = s.bitir(Duration::from_secs(10));
    assert_eq!(kod, Some(0), "{hata}");
}

#[test]
fn udp_yanlis_tur_bagli_es_ve_yetkisiz_program_reddedilir() {
    let bitir = |s: Sunucu, beklenen: &str| {
        let (kod, hata) = s.bitir(Duration::from_secs(10));
        assert!(
            matches!(kod, Some(1 | 2)) && hata.contains(beklenen),
            "{kod:?} {hata}"
        );
    };
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    bitir(
        udp_sunucu(tcp.local_addr().unwrap(), tcp, URUN_J_UDP, UDP_PROJE),
        "datagram soketi değil",
    );
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let hedef = UdpSocket::bind("127.0.0.1:0").unwrap();
    udp.connect(hedef.local_addr().unwrap()).unwrap();
    bitir(
        udp_sunucu(udp.local_addr().unwrap(), udp, URUN_J_UDP, UDP_PROJE),
        "eşe bağlı olmayan",
    );
    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    let adres = udp.local_addr().unwrap();
    bitir(
        udp_sunucu(
            adres,
            udp.try_clone().unwrap(),
            URUN_J_UDP,
            &UDP_PROJE.replace(" udp ", " "),
        ),
        "TCP soketi değil",
    );
    bitir(
        udp_sunucu(
            adres,
            udp.try_clone().unwrap(),
            URUN_J_UDP,
            &UDP_PROJE.replace("\"ağ-dinleyici\" listesi", "boş liste"),
        ),
        "ağ-dinleyici",
    );
    bitir(
        udp_sunucu(
            adres,
            udp,
            "\"medya_v4\" dinleyicisinde bağlantı geldiğinde\n    bağlantıyı kapat\n",
            UDP_PROJE,
        ),
        "C030",
    );
}
