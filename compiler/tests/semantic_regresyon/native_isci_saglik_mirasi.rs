//! K-345: çok işçi yöneticisinin sağlık bağlantılarının işçilere miras
//! kalmadığını ve her sağlık yanıtının EOF ile bittiğini gerçek native `dil`
//! yöneticisiyle sınar. 32 işçili grup (üç kez) başlarken sağlık uç noktası altı
//! iş parçacığıyla 4 sn yoklanır; ardından işçi PID'lerinin tuttuğu sağlık
//! kapısı soketleri sayılır (macOS `lsof`, Linux `/proc`). Proje Cargo hedef
//! klasöründe geçici kopyadır. ToplayanIo süreç yönetimini taklit edemediği
//! için toplu replay bu kipi atlar; Unix dışında sahte başarı yoktur.
//!
//! Bir grup 60 sn içinde 32 canlı işçiye ulaşmazsa grubun başarılı sağlık
//! okuma sayısı, son gövdesi, son yoklama hatası ve yöneticinin durumu ile
//! stderr günlüğü test çıktısına yazılır. v1.0.0-rc.4
//! sürüm kapısının ilk koşusunda bu vaka bir kez böyle düştü ve stderr
//! atıldığı için neden belirlenemedi (yük altında altı koşuda yinelenmedi).
#![allow(dead_code)]

use std::path::Path;

#[cfg(unix)]
fn saglik_govdesi(kapi: u16) -> Result<String, String> {
    use std::io::{Read, Write};
    let mut akis =
        std::net::TcpStream::connect(("127.0.0.1", kapi)).map_err(|e| format!("bağlanma: {e}"))?;
    akis.set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|e| format!("okuma süresi ayarı: {e}"))?;
    akis.write_all(b"GET /saglik HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
        .map_err(|e| format!("isteği yazma: {e}"))?;
    let mut yanit = String::new();
    akis.read_to_string(&mut yanit)
        .map_err(|e| format!("yanıtı okuma: {e}"))?;
    let (baslik, govde) = yanit
        .split_once("\r\n\r\n")
        .ok_or_else(|| "HTTP ayrıştırma: sağlık gövdesi yok".to_owned())?;
    if !baslik.starts_with("HTTP/1.1 200 ") && !baslik.starts_with("HTTP/1.1 503 ") {
        return Err("beklenmeyen sağlık yanıtı".into());
    }
    let boy = baslik
        .lines()
        .find_map(|s| s.strip_prefix("Content-Length: "))
        .and_then(|s| s.parse::<usize>().ok());
    if boy != Some(govde.len()) || govde.is_empty() {
        return Err("sağlık gövdesi eksik veya fazla".into());
    }
    if baslik.starts_with("HTTP/1.1 503 ") {
        return Err(format!("HTTP 503: {govde}"));
    }
    Ok(govde.to_owned())
}

// Sadece tek bir tamamlanmış hazır yanıtı kullan. Alt dize eşleşmesi yanlış
// bir işçi sayısını, tekrarlanan PID'leri ya da eski durumu maskeleyebilir.
fn hazir_pidler(govde: &str) -> Option<Vec<u32>> {
    let yanit: serde_json::Value = serde_json::from_str(govde).ok()?;
    if yanit["durum"] != "hazir" || yanit["isci"] != 32 || yanit["canli"] != 32 {
        return None;
    }
    let pidler: Vec<u32> = serde_json::from_value(yanit["surecler"].clone()).ok()?;
    let benzersiz = pidler.iter().collect::<std::collections::BTreeSet<_>>();
    (pidler.len() == 32 && benzersiz.len() == 32 && !pidler.contains(&0)).then_some(pidler)
}

#[test]
fn saglik_tam_ve_benzersiz_hazir_grup_ister() {
    let mut g = serde_json::json!({"durum":"hazir", "canli":32, "isci":32,
        "surecler": (1..=32).collect::<Vec<u32>>()});
    assert_eq!(hazir_pidler(&g.to_string()).unwrap().len(), 32);
    for (alan, deger) in [
        ("canli", serde_json::json!(320)),
        ("isci", serde_json::json!(31)),
        ("durum", serde_json::json!("kapaniyor")),
    ] {
        let mut bozuk = g.clone();
        bozuk[alan] = deger;
        assert!(hazir_pidler(&bozuk.to_string()).is_none());
    }
    g["surecler"][1] = serde_json::json!(1);
    assert!(hazir_pidler(&g.to_string()).is_none());
    assert!(hazir_pidler("eksik").is_none());
}

// Her yoklayıcının kendi sayacı var. İlk dört saniyedeki trafik, hazır
// grubun aranacağı sonraki döngüye yanıt ya da PID taşımaz.
#[derive(Default)]
struct IlkYoklama {
    http_200: usize,
    http_503: usize,
    diger: usize,
    baglanamadi: usize,
    yazamadi: usize,
    okuyamadi: usize,
}

impl IlkYoklama {
    fn kaydet(&mut self, yanit: &[u8]) {
        if yanit.starts_with(b"HTTP/1.1 200 ") {
            self.http_200 += 1;
        } else if yanit.starts_with(b"HTTP/1.1 503 ") {
            self.http_503 += 1;
        } else {
            self.diger += 1;
        }
    }

    fn ekle(&mut self, diger: Self) {
        self.http_200 += diger.http_200;
        self.http_503 += diger.http_503;
        self.diger += diger.diger;
        self.baglanamadi += diger.baglanamadi;
        self.yazamadi += diger.yazamadi;
        self.okuyamadi += diger.okuyamadi;
    }
}

fn yonetici_ozeti(gunluk: &str) -> String {
    // İşçi ve sağlık portları başta, çıkış nedeni genellikle sondadır.
    let adet = gunluk.lines().count();
    if adet <= 44 {
        return gunluk.to_owned();
    }
    let bas = gunluk.lines().take(4).collect::<Vec<_>>().join("\n");
    let son = gunluk
        .lines()
        .skip(adet - 40)
        .collect::<Vec<_>>()
        .join("\n");
    format!("{bas}\n... {} satır atlandı ...\n{son}", adet - 44)
}

#[derive(Default)]
struct SaglikTanisi {
    basarili: usize,
    son_yoklama: Option<&'static str>,
    son_govde: Option<String>,
    son_hata: Option<String>,
    son_gecis: Option<String>,
}

impl SaglikTanisi {
    // Önceki gövde yalnızca tanıda kullanılır. PID'ler son denemeden gelmeli.
    fn kaydet(&mut self, sonuc: Result<String, String>) -> &str {
        match sonuc {
            Ok(govde) => {
                self.son_yoklama = Some("HTTP 200");
                self.basarili += 1;
                self.son_govde.insert(govde)
            }
            Err(hata) => {
                if hata.starts_with("HTTP 503: ") {
                    self.son_yoklama = Some("HTTP 503");
                    self.son_gecis = Some(hata);
                } else {
                    self.son_yoklama = Some("yoklama hatası");
                    self.son_hata = Some(hata);
                }
                ""
            }
        }
    }
}

#[test]
fn saglik_hatasi_onceki_govdeyi_yalniz_tani_icin_saklar() {
    let mut ilk = IlkYoklama::default();
    ilk.kaydet(b"HTTP/1.1 503 Service Unavailable\r\n");
    ilk.kaydet(b"HTTP/1.1 2000 yanlis\r\n");
    let mut ikinci = IlkYoklama::default();
    ikinci.kaydet(b"HTTP/1.1 200 OK\r\n");
    ikinci.baglanamadi = 2;
    ilk.ekle(ikinci);
    assert_eq!(
        (ilk.http_200, ilk.http_503, ilk.diger, ilk.baglanamadi),
        (1, 1, 1, 2)
    );
    let uzun = (1..=97)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let ozet = yonetici_ozeti(&uzun);
    assert!(ozet.starts_with("1\n2\n3\n4\n... 53 satır atlandı ...\n58\n"));
    assert!(ozet.ends_with("\n96\n97"));
    assert_eq!(ozet.lines().count(), 45);
    assert_eq!(yonetici_ozeti("başladı\nçıktı"), "başladı\nçıktı");

    let mut tani = SaglikTanisi::default();
    assert_eq!(tani.basarili, 0);
    let govde = r#"{"canli":32}"#;
    assert_eq!(tani.kaydet(Ok(govde.into())), govde);
    assert_eq!(tani.kaydet(Err("yanıtı okuma".into())), "");
    assert_eq!(tani.son_govde.as_deref(), Some(govde));
    tani.kaydet(Ok(r#"{"canli":31}"#.into()));
    assert_eq!(tani.son_hata.as_deref(), Some("yanıtı okuma"));
    assert_eq!(tani.basarili, 2);
    assert_eq!(tani.son_yoklama, Some("HTTP 200"));
    assert_eq!(tani.kaydet(Err("HTTP 503: eksik".into())), "");
    assert_eq!(tani.son_yoklama, Some("HTTP 503"));
    tani.kaydet(Err("EOF".into()));
    assert_eq!(tani.son_yoklama, Some("yoklama hatası"));
    assert_eq!(tani.son_gecis.as_deref(), Some("HTTP 503: eksik"));
}

/// Linux: `/proc/<pid>/fd` soket inode'ları `/proc/net/tcp` içinde yerel ya
/// da uzak ucu sağlık kapısı olan bağlantılarla eşlenir.
#[cfg(target_os = "linux")]
fn tutulan_soketler(kapi: u16, pidler: &[u32]) -> usize {
    let hedef = format!(":{kapi:04X}");
    let mut inodelar = std::collections::HashSet::new();
    if let Ok(tablo) = std::fs::read_to_string("/proc/net/tcp") {
        for satir in tablo.lines().skip(1) {
            let alan: Vec<&str> = satir.split_whitespace().collect();
            if alan.len() > 9 && (alan[1].ends_with(&hedef) || alan[2].ends_with(&hedef)) {
                inodelar.insert(alan[9].to_string());
            }
        }
    }
    pidler
        .iter()
        .filter_map(|pid| std::fs::read_dir(format!("/proc/{pid}/fd")).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|g| std::fs::read_link(g.path()).ok())
        .filter_map(|h| {
            h.to_str()?
                .strip_prefix("socket:[")?
                .strip_suffix(']')
                .map(str::to_string)
        })
        .filter(|ino| inodelar.contains(ino))
        .count()
}

/// macOS ve diğer Unix: `lsof` ile sağlık kapısındaki TCP uçlarını tutan
/// işçi PID'leri sayılır (dinleyici hariç).
#[cfg(all(unix, not(target_os = "linux")))]
fn tutulan_soketler(kapi: u16, pidler: &[u32]) -> usize {
    let cikti = std::process::Command::new("lsof")
        .args(["-nP", &format!("-iTCP:{kapi}")])
        .output()
        .expect("lsof çalıştırılamadı (kip için gerekli)");
    String::from_utf8_lossy(&cikti.stdout)
        .lines()
        .skip(1)
        .filter(|s| !s.contains("LISTEN"))
        .filter_map(|s| s.split_whitespace().nth(1)?.parse::<u32>().ok())
        .filter(|pid| pidler.contains(pid))
        .count()
}

/// Ard arda açılan grup sayısı. Düzeltme öncesi macOS'ta 40 grupta 8 miras
/// soket görüldü (grup başına ≈%20); üç grup tek koşuda yakalama olasılığını
/// artırır, süreyi ≈20 sn'de tutar.
const GRUP: usize = 3;

/// `(0, ["miras <n>", "asili <n>"])`: `GRUP` koşu boyunca işçilerin tuttuğu
/// sağlık soketi ve 2 sn içinde EOF ile bitmeyen sağlık isteği toplamı; çıkış
/// bir grup 32 canlı işçiye ulaşmadıysa 1.
pub fn calistir(kaynak_yolu: &Path) -> (i64, Vec<String>) {
    #[cfg(not(unix))]
    {
        let _ = kaynak_yolu;
        panic!("actual Unix worker group capability unavailable; no synthetic pass");
    }
    #[cfg(unix)]
    {
        use std::io::{Read, Write};
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        use std::time::{Duration, Instant};

        let proje = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "zee-k345-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("saat")
                .as_nanos()
        ));
        std::fs::create_dir_all(&proje).expect("proje klasörü");
        struct Temizle(std::path::PathBuf);
        impl Drop for Temizle {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _temizle = Temizle(proje.clone());
        let ana = proje.join("ana.dil");
        std::fs::copy(kaynak_yolu, &ana).expect("kaynak kopyası");
        let (mut miras_toplam, mut asili_toplam, mut eksik_grup) = (0, 0, 0);
        for sira in 1..=GRUP {
            let kapi = super::native_web_kopma_fixture::bos_kapi();
            let saglik = super::native_web_kopma_fixture::bos_kapi();
            let mut yonetici = Command::new(env!("CARGO_BIN_EXE_dil"))
                .args([
                    "çalıştır",
                    "--web-proxy",
                    super::native_web_kopma_fixture::PROXY,
                    "--web-worker-port",
                    &kapi.to_string(),
                    "--web-isci-sayisi",
                    "32",
                    "--web-saglik-port",
                    &saglik.to_string(),
                    ana.to_str().expect("UTF-8 kaynak yolu"),
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::from(
                    std::fs::File::create(proje.join("yonetici.stderr")).expect("stderr dosyası"),
                ))
                .process_group(0)
                .spawn()
                .expect("yönetici süreci");
            let grup = yonetici.id() as libc::pid_t;
            let asili = Arc::new(AtomicUsize::new(0));
            let bitis = Instant::now() + Duration::from_secs(4);
            let yoklayicilar: Vec<_> = (0..6)
                .map(|_| {
                    let asili = Arc::clone(&asili);
                    std::thread::spawn(move || {
                        let mut ilk = IlkYoklama::default();
                        while Instant::now() < bitis {
                            let Ok(mut akis) = std::net::TcpStream::connect(("127.0.0.1", saglik))
                            else {
                                ilk.baglanamadi += 1;
                                std::thread::sleep(Duration::from_millis(2));
                                continue;
                            };
                            let _ = akis.set_read_timeout(Some(Duration::from_secs(2)));
                            if akis
                                .write_all(b"GET /saglik HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
                                .is_err()
                            {
                                ilk.yazamadi += 1;
                                continue;
                            }
                            let mut yanit = Vec::new();
                            if let Err(hata) = akis.read_to_end(&mut yanit) {
                                ilk.okuyamadi += 1;
                                if matches!(
                                    hata.kind(),
                                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                                ) {
                                    asili.fetch_add(1, Ordering::Relaxed);
                                }
                            } else {
                                ilk.kaydet(&yanit);
                            }
                        }
                        ilk
                    })
                })
                .collect();
            let mut ilk = IlkYoklama::default();
            let mut tamamlanan = 0;
            for y in yoklayicilar {
                if let Ok(sayac) = y.join() {
                    ilk.ekle(sayac);
                    tamamlanan += 1;
                }
            }
            let baslangic = Instant::now();
            let son = baslangic + Duration::from_secs(60);
            let mut tani = SaglikTanisi::default();
            let pidler: Vec<u32> = loop {
                let govde = tani.kaydet(saglik_govdesi(saglik));
                if let Some(pidler) = hazir_pidler(govde) {
                    break pidler;
                }
                if Instant::now() >= son || yonetici.try_wait().is_ok_and(|c| c.is_some()) {
                    break Vec::new();
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            if pidler.len() != 32 {
                let gunluk =
                    std::fs::read_to_string(proje.join("yonetici.stderr")).unwrap_or_default();
                let ozet = yonetici_ozeti(&gunluk);
                eprintln!(
                    "K-345 tanı: grup {sira}/{GRUP}, 32 ayrı canlı işçi doğrulanamadı, yönetici PID {grup} {:?}\n\
                     İlk 4 sn: {tamamlanan}/6 yoklayıcı, HTTP 200 {}, HTTP 503 {}, diğer {}, bağlantı hatası {}, yazma hatası {}, okuma hatası {}\n\
                     İşçi portu {kapi}, sağlık portu {saglik}, işçiler beklenirken okunan yanıt sayısı {}\n\
                     Bekleme: {:?}, son deneme: {}\n\
                     Son HTTP 200 gövdesi: {}\nSon geçiş: {}\nSon yoklama hatası: {}\n\
                     --- yönetici stderr ---\n{ozet}",
                    yonetici.try_wait(),
                    ilk.http_200,
                    ilk.http_503,
                    ilk.diger,
                    ilk.baglanamadi,
                    ilk.yazamadi,
                    ilk.okuyamadi,
                    tani.basarili,
                    baslangic.elapsed(),
                    tani.son_yoklama.unwrap_or("yok"),
                    tani.son_govde.as_deref().unwrap_or("yok"),
                    tani.son_gecis.as_deref().unwrap_or("yok"),
                    tani.son_hata.as_deref().unwrap_or("yok"),
                );
            }
            let miras = tutulan_soketler(saglik, &pidler);
            // SAFETY: SIGTERM, then SIGKILL, to the test-owned manager's group.
            unsafe { libc::kill(-grup, libc::SIGTERM) };
            let son = Instant::now() + Duration::from_secs(45);
            while yonetici.try_wait().ok().flatten().is_none() && Instant::now() < son {
                std::thread::sleep(Duration::from_millis(50));
            }
            // SAFETY: signals the process group this test created; no memory is passed.
            unsafe { libc::kill(-grup, libc::SIGKILL) };
            let _ = yonetici.wait();
            miras_toplam += miras;
            asili_toplam += asili.load(Ordering::Relaxed);
            eksik_grup += usize::from(pidler.len() != 32);
        }
        (
            i64::from(eksik_grup != 0),
            vec![
                format!("miras {miras_toplam}"),
                format!("asili {asili_toplam}"),
            ],
        )
    }
}
