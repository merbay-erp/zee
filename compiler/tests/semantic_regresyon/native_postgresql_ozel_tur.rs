//! K-437: sürücünün tanımadığı türde (enum, eklenti türü) sütun döndüren çok
//! parçalı PostgreSQL sonucu ve gerçek native `dil` süreci. Harness, protokolün
//! gereken kadarını konuşan yerel bir sunucu kurar; kullanıcı sorgusuna 9.000
//! satır, başka her sorguya boş sonuç döner. Düzeltme öncesi sürücü tür
//! kataloğunu sorarken ilk yanıtın dolu kuyruğunda sonsuza dek bekler; harness
//! süreci 20 saniyede öldürür ve çıkış -1 olur.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn ileti(etiket: u8, govde: &[u8]) -> Vec<u8> {
    let mut ileti = vec![etiket];
    ileti.extend_from_slice(&(govde.len() as u32 + 4).to_be_bytes());
    ileti.extend_from_slice(govde);
    ileti
}

/// Boydan sonraki gövdeyi okur (boy kendini içerir).
fn govde_oku(akis: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut boy = [0; 4];
    akis.read_exact(&mut boy)?;
    let mut govde = vec![0; (u32::from_be_bytes(boy) as usize).saturating_sub(4)];
    akis.read_exact(&mut govde)?;
    Ok(govde)
}

fn ozel_tur_sonucu() -> Vec<u8> {
    // Tek sütun `durum`: tür kimliği 99999, metin biçimi.
    let mut sutun = b"\0\x01durum\0\0\0\0\0\0\0".to_vec();
    sutun.extend_from_slice(&99_999u32.to_be_bytes());
    sutun.extend_from_slice(b"\0\x04\xff\xff\xff\xff\0\0");
    let mut yanit = [ileti(b'1', b""), ileti(b'2', b""), ileti(b'T', &sutun)].concat();
    // 9.000 satır × 128 bayt: satır sınırının altında, kuyruğun çok üstünde.
    let satir = ileti(b'D', &[&b"\0\x01\0\0\0\x80"[..], &[b'a'; 128]].concat());
    for _ in 0..9_000 {
        yanit.extend_from_slice(&satir);
    }
    yanit.extend(ileti(b'C', b"SELECT 9000\0"));
    yanit
}

fn oturum(mut akis: TcpStream) -> std::io::Result<()> {
    govde_oku(&mut akis)?;
    akis.write_all(
        &[
            ileti(b'R', &0u32.to_be_bytes()),
            ileti(b'K', &[0; 8]),
            ileti(b'Z', b"I"),
        ]
        .concat(),
    )?;
    let mut kullanici_sorgusu = false;
    loop {
        let mut etiket = [0];
        akis.read_exact(&mut etiket)?;
        let govde = govde_oku(&mut akis)?;
        match etiket[0] {
            b'X' => return Ok(()),
            b'P' => kullanici_sorgusu = govde.windows(10).any(|p| p == b"FROM isler"),
            b'Q' => akis.write_all(&[ileti(b'I', b""), ileti(b'Z', b"I")].concat())?,
            b'S' => {
                if kullanici_sorgusu {
                    akis.write_all(&ozel_tur_sonucu())?;
                }
                akis.write_all(&ileti(b'Z', b"I"))?;
            }
            _ => {}
        }
    }
}

pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    struct Temizle(std::path::PathBuf);
    impl Drop for Temizle {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let alan = std::env::temp_dir().join(format!(
        "zee-k437-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("saat")
            .as_nanos()
    ));
    std::fs::create_dir_all(alan.join("gocler")).expect("alan");
    let _temizle = Temizle(alan.clone());
    let dinleyici = TcpListener::bind("127.0.0.1:0").expect("dinleyici");
    let adres = dinleyici.local_addr().expect("adres");
    // Süreçle birlikte biter; havuz birden çok bağlantı açabilir.
    std::thread::spawn(move || {
        for akis in dinleyici.incoming().flatten() {
            std::thread::spawn(move || oturum(akis));
        }
    });
    std::fs::write(
        alan.join("proje.dil"),
        format!(
            "proje \"k437\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"veritabanı\" listesi olsun\nveritabanı_hedefi \"postgresql://{adres}/ornek\" olsun\nveritabanı_bağlantı_değişkeni \"K437_URL\" olsun\nveritabanı_göçleri \"gocler\" olsun\n"
        ),
    )
    .expect("proje bildirimi");
    std::fs::copy(kaynak, alan.join("ana.dil")).expect("kaynak kopyası");
    let mut surec = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["çalıştır", "."])
        .current_dir(&alan)
        .env_remove("CREDENTIALS_DIRECTORY")
        .env(
            "K437_URL",
            format!("postgresql://zee@{adres}/ornek?sslmode=disable"),
        )
        .stdout(Stdio::piped())
        .spawn()
        .expect("dil süreci");
    let son = Instant::now() + Duration::from_secs(20);
    while surec.try_wait().expect("süreç durumu").is_none() {
        if Instant::now() >= son {
            let _ = surec.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let cikti = surec.wait_with_output().expect("çıktı");
    let satirlar = String::from_utf8_lossy(&cikti.stdout)
        .lines()
        .filter(|satir| !satir.is_empty())
        .map(str::to_string)
        .collect();
    (i64::from(cikti.status.code().unwrap_or(-1)), satirlar)
}
