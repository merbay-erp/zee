//! K-456: stdout'un okuyan ucu kapalıyken her çıktı yolu Rust panik metni
//! olmadan çıkış 1 verir. Komutlar aynı regression kaynağıyla koşar.

use std::path::Path;
use std::process::{Command, Stdio};

pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    let mut satirlar = Vec::new();
    for komut in ["sürüm", "denetle", "dene", "çalıştır"] {
        let (okuyan, yazan) = std::io::pipe().expect("boru");
        drop(okuyan);
        let mut surec = Command::new(env!("CARGO_BIN_EXE_dil"));
        surec.arg(komut);
        if komut == "sürüm" {
            surec.arg("--json");
        } else {
            surec.arg(kaynak);
        }
        let sonuc = surec
            .stdin(Stdio::null())
            .stdout(yazan)
            .stderr(Stdio::piped())
            .output()
            .expect("dil süreci");
        let hata = String::from_utf8_lossy(&sonuc.stderr);
        let stderr = if hata.is_empty() { "boş" } else { "dolu" };
        if !hata.is_empty() {
            eprintln!("{komut}: {hata}");
        }
        satirlar.push(format!(
            "{komut} {} {stderr}",
            sonuc.status.code().unwrap_or(-1)
        ));
    }
    (0, satirlar)
}
