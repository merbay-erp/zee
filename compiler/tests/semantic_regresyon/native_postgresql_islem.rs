//! K-577: eylem transaction'ı ve gerçek native `dil` süreci. Harness,
//! PostgreSQL'in transaction durumunu taşıyan yerel bir sunucu kurar: hata
//! sonrası transaction abort olur, `ROLLBACK TO` onu iyileştirir ve abort
//! durumunda COMMIT hata vermeden ROLLBACK uygular. `HATALI` geçen sorgu
//! reddedilir; `KAPANMAZ` geçen okuma sonrasında savepoint işlemleri de
//! reddedilir. Çıktıya kalıcı satır sayısı eklenir.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

fn ileti(etiket: u8, govde: &[u8]) -> Vec<u8> {
    let mut ileti = vec![etiket];
    ileti.extend_from_slice(&(govde.len() as u32 + 4).to_be_bytes());
    ileti.extend_from_slice(govde);
    ileti
}

fn govde_oku(akis: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut boy = [0; 4];
    akis.read_exact(&mut boy)?;
    let mut govde = vec![0; (u32::from_be_bytes(boy) as usize).saturating_sub(4)];
    akis.read_exact(&mut govde)?;
    Ok(govde)
}

fn hata(kod: &str, metin: &str) -> Vec<u8> {
    ileti(
        b'E',
        format!("SERROR\0VERROR\0C{kod}\0M{metin}\0\0").as_bytes(),
    )
}

fn iptal_durumu() -> Vec<u8> {
    hata("25P02", "current transaction is aborted")
}

#[derive(Default)]
struct Islem {
    acik: bool,
    abort: bool,
    kapanmaz: bool,
    satir: usize,
    noktalar: Vec<(String, usize)>,
}

impl Islem {
    fn durum(&self) -> Vec<u8> {
        ileti(
            b'Z',
            match (self.acik, self.abort) {
                (false, _) => b"I",
                (true, false) => b"T",
                (true, true) => b"E",
            },
        )
    }

    fn bitir(&mut self) {
        *self = Self::default();
    }

    /// Transaction denetim komutu; hata ilk komutta batch'i keser.
    fn komut(&mut self, sql: &str, kalici: &AtomicUsize) -> Result<Vec<u8>, Vec<u8>> {
        let etiket = |ad: &str| Ok(ileti(b'C', format!("{ad}\0").as_bytes()));
        let ad = sql.rsplit(' ').next().unwrap_or_default().to_string();
        if sql == "BEGIN" {
            self.acik = true;
            return etiket("BEGIN");
        }
        if sql == "COMMIT" || sql == "ROLLBACK" {
            let yazilir = sql == "COMMIT" && !self.abort;
            if yazilir {
                kalici.fetch_add(self.satir, Ordering::SeqCst);
            }
            self.bitir();
            return etiket(if yazilir { "COMMIT" } else { "ROLLBACK" });
        }
        if sql.starts_with("ROLLBACK TO") && !self.kapanmaz {
            let sira = self.noktalar.iter().rposition(|n| n.0 == ad);
            let sira = sira.ok_or_else(|| hata("3B001", "savepoint does not exist"))?;
            self.noktalar.truncate(sira + 1);
            self.satir = self.noktalar[sira].1;
            self.abort = false;
            return etiket("ROLLBACK");
        }
        if self.abort {
            return Err(iptal_durumu());
        }
        if sql.starts_with("SAVEPOINT") {
            self.noktalar.push((ad, self.satir));
            return etiket("SAVEPOINT");
        }
        if sql.starts_with("RELEASE") {
            if self.kapanmaz {
                self.abort = true;
                return Err(hata("57014", "canceling statement"));
            }
            let sira = self.noktalar.iter().rposition(|n| n.0 == ad);
            self.noktalar.truncate(sira.unwrap_or(0));
            return etiket("RELEASE");
        }
        etiket("SET")
    }

    fn sorgu(&mut self, sql: &str) -> Vec<u8> {
        if self.abort {
            return iptal_durumu();
        }
        if sql.contains("HATALI") {
            self.abort = self.acik;
            return hata("22012", "division by zero");
        }
        self.kapanmaz |= sql.contains("KAPANMAZ");
        let yazma = sql.starts_with("INSERT");
        self.satir += usize::from(yazma);
        let etiket: &[u8] = if yazma {
            b"INSERT 0 1\0"
        } else {
            b"SELECT 0\0"
        };
        [
            ileti(b'1', b""),
            ileti(b'2', b""),
            ileti(b'n', b""),
            ileti(b'C', etiket),
        ]
        .concat()
    }
}

fn oturum(mut akis: TcpStream, kalici: &AtomicUsize) -> std::io::Result<()> {
    govde_oku(&mut akis)?;
    akis.write_all(
        &[
            ileti(b'R', &0u32.to_be_bytes()),
            ileti(b'K', &[0; 8]),
            ileti(b'Z', b"I"),
        ]
        .concat(),
    )?;
    let mut islem = Islem::default();
    let mut bekleyen = String::new();
    loop {
        let mut etiket = [0];
        akis.read_exact(&mut etiket)?;
        let govde = govde_oku(&mut akis)?;
        match etiket[0] {
            b'X' => return Ok(()),
            b'P' => {
                // İfade adı, sorgu metni ve parametre türleri NUL ile ayrılır.
                let sorgu = govde.split(|b| *b == 0).nth(1).unwrap_or_default();
                bekleyen = String::from_utf8_lossy(sorgu).into_owned();
            }
            b'Q' => {
                let metin = String::from_utf8_lossy(&govde).replace('\0', "");
                let mut yanit = Vec::new();
                for sql in metin.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    match islem.komut(sql, kalici) {
                        Ok(parca) => yanit.extend(parca),
                        Err(parca) => {
                            yanit.extend(parca);
                            break;
                        }
                    }
                }
                if yanit.is_empty() {
                    yanit = ileti(b'I', b"");
                }
                yanit.extend(islem.durum());
                akis.write_all(&yanit)?;
            }
            b'S' => {
                let mut yanit = Vec::new();
                if !bekleyen.is_empty() {
                    yanit = islem.sorgu(&std::mem::take(&mut bekleyen));
                }
                yanit.extend(islem.durum());
                akis.write_all(&yanit)?;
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
        "zee-k577-{}-{}",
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
    let kalici = Arc::new(AtomicUsize::new(0));
    let sayac = Arc::clone(&kalici);
    std::thread::spawn(move || {
        for akis in dinleyici.incoming().flatten() {
            let sayac = Arc::clone(&sayac);
            std::thread::spawn(move || oturum(akis, &sayac));
        }
    });
    std::fs::write(
        alan.join("proje.dil"),
        format!(
            "proje \"k577\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"veritabanı\" listesi olsun\nveritabanı_hedefi \"postgresql://{adres}/ornek\" olsun\nveritabanı_bağlantı_değişkeni \"K577_URL\" olsun\nveritabanı_göçleri \"gocler\" olsun\n"
        ),
    )
    .expect("proje bildirimi");
    std::fs::copy(kaynak, alan.join("ana.dil")).expect("kaynak kopyası");
    let mut surec = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["çalıştır", "."])
        .current_dir(&alan)
        .env_remove("CREDENTIALS_DIRECTORY")
        .env(
            "K577_URL",
            format!("postgresql://zee@{adres}/ornek?sslmode=disable"),
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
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
    let mut satirlar: Vec<String> = String::from_utf8_lossy(&cikti.stdout)
        .lines()
        .filter(|satir| !satir.is_empty())
        .map(str::to_string)
        .collect();
    let gunluk = String::from_utf8_lossy(&cikti.stderr);
    for kod in ["C021", "C027"] {
        if gunluk.contains(kod) {
            satirlar.push(kod.to_string());
        }
    }
    satirlar.push(format!("kalıcı={}", kalici.load(Ordering::SeqCst)));
    (i64::from(cikti.status.code().unwrap_or(-1)), satirlar)
}
