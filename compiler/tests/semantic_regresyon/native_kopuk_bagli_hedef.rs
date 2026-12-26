//! K-586: hedef adı var olmayan bir yere giden sembolik bağken dosya taşıma
//! başarısız olur; kaynak ve bağ yerinde kalır. Harness klasörü kurar ve
//! manifestin kaynağını gerçek native `dil` ile koşar. Unix dışında ignored.
#![allow(dead_code)]

use std::path::Path;

#[cfg(not(unix))]
pub fn calistir(_kaynak: &Path) -> (i64, Vec<String>) {
    panic!("sembolik bağ vakası unix dışında koşmaz; sahte başarı yok")
}

#[cfg(unix)]
pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    struct Temizle(std::path::PathBuf);
    impl Drop for Temizle {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let proje = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "zee-k586-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("saat")
            .as_nanos()
    ));
    let _temizle = Temizle(proje.clone());
    std::fs::create_dir_all(&proje).expect("proje klasörü");
    std::fs::copy(kaynak, proje.join("ana.dil")).expect("kaynak kopyası");
    std::fs::write(proje.join("kaynak.txt"), "veri").expect("kaynak dosya");
    std::os::unix::fs::symlink("yok.txt", proje.join("hedef.txt")).expect("kopuk bağ");
    let cikti = std::process::Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["çalıştır", "ana.dil"])
        .current_dir(&proje)
        .output()
        .expect("dil süreci");
    let mut satirlar: Vec<String> = String::from_utf8_lossy(&cikti.stdout)
        .lines()
        .filter(|satir| !satir.is_empty())
        .map(str::to_string)
        .collect();
    let kaynak_ayni = std::fs::read(proje.join("kaynak.txt")).is_ok_and(|b| b == b"veri");
    let bag_ayni =
        std::fs::read_link(proje.join("hedef.txt")).is_ok_and(|b| b == Path::new("yok.txt"));
    for (ad, ayni) in [("kaynak", kaynak_ayni), ("bağ", bag_ayni)] {
        satirlar.push(format!("{ad} {}", if ayni { "aynı" } else { "değişti" }));
    }
    (i64::from(cikti.status.code().unwrap_or(-1)), satirlar)
}
