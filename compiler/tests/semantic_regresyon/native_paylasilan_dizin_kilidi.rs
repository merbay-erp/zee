//! ZM-F053: ikinci yazar ilk hizmetin gruba salt okuma izniyle bıraktığı kilidin (0644; burada 0440) aynı inode'unu kullanır.

use std::path::Path;

#[cfg(unix)]
pub fn calistir(kaynak: &Path) -> (i64, Vec<String>) {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
    use std::process::Command;

    struct Gecici(std::path::PathBuf);
    impl Drop for Gecici {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let taban = std::env::temp_dir().canonicalize().unwrap();
    let zaman = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let proje = Gecici(taban.join(format!("zee-k425-{}-{zaman}", std::process::id())));
    let depo = proje.0.join("veri");
    let paylasim = depo.join("paylasim");
    fs::create_dir_all(&paylasim).unwrap();
    fs::set_permissions(&paylasim, Permissions::from_mode(0o2770)).unwrap();
    let kilit = paylasim.join(".zee-yazma-kilidi");
    fs::write(&kilit, []).unwrap();
    fs::set_permissions(&kilit, Permissions::from_mode(0o440)).unwrap();
    let inode = fs::metadata(&kilit).unwrap().ino();

    fs::write(
        proje.0.join("proje.dil"),
        concat!(
            "proje \"paylasilan_kilit\" olsun\nsürüm \"0.1.0\" olsun\n",
            "giriş \"ana.dil\" olsun\nyetkinlikler \"veri-okuma\", \"veri-yazma\" listesi olsun\n",
            "ağ_hedefleri boş liste olsun\nveri_kökü \"ZEE_K425_DEPO\" olsun\n",
        ),
    )
    .unwrap();
    fs::copy(kaynak, proje.0.join("ana.dil")).unwrap();
    let calistir = || {
        Command::new(env!("CARGO_BIN_EXE_dil"))
            .arg("çalıştır")
            .arg(&proje.0)
            .env("ZEE_K425_DEPO", &depo)
            .output()
            .unwrap()
    };
    let cikti = calistir();
    assert!(
        cikti.status.success(),
        "{}",
        String::from_utf8_lossy(&cikti.stderr)
    );
    assert_eq!(
        fs::read(paylasim.join("ek.bin")).unwrap_or_default(),
        b"Z",
        "{}",
        String::from_utf8_lossy(&cikti.stdout)
    );
    let yeni = fs::metadata(&kilit).unwrap();
    assert_eq!(yeni.ino(), inode);
    assert_eq!(yeni.mode() & 0o777, 0o440);

    fs::remove_file(&kilit).unwrap();
    let dis = proje.0.join("diger-dosya");
    fs::write(&dis, b"koru").unwrap();
    symlink(&dis, &kilit).unwrap();
    fs::remove_file(paylasim.join("ek.bin")).unwrap();
    let red = calistir();
    assert!(!String::from_utf8_lossy(&red.stdout).contains("ek yazıldı"));
    assert!(!paylasim.join("ek.bin").exists());
    assert!(fs::symlink_metadata(&kilit).unwrap().is_symlink());
    assert_eq!(fs::read(&dis).unwrap(), b"koru");
    (
        i64::from(cikti.status.code().unwrap_or(-1)),
        String::from_utf8_lossy(&cikti.stdout)
            .lines()
            .map(str::to_owned)
            .collect(),
    )
}

#[cfg(not(unix))]
pub fn calistir(_: &Path) -> (i64, Vec<String>) {
    unreachable!("Bu vaka yerel Unix flock gerektirir.")
}
