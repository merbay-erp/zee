//! K-454: üçüncü taraf uygulamanın yerel paketi. Gerçek `dil` ikilisi örnek
//! projeyle paketlenir, kurulur, çalıştırılır ve kaldırılır.

use std::path::Path;
use std::process::Command;

#[test]
fn ornek_uygulama_paketlenir_kurulur_calisir_ve_kaldirilir() {
    let depo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü");
    let artefakt = std::env::temp_dir().join(format!("zee-k454-artefakt-{}", std::process::id()));
    std::fs::create_dir_all(&artefakt).expect("klasör");
    let ad = if cfg!(windows) { "dil.exe" } else { "dil" };
    std::fs::copy(env!("CARGO_BIN_EXE_dil"), artefakt.join(ad)).expect("ikili kopyası");
    let ozet = Command::new("python3")
        .args(["-I", "-c", "import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest(),end='')"])
        .arg(artefakt.join(ad))
        .output()
        .expect("python3");
    let ozet = String::from_utf8(ozet.stdout).expect("özet");
    std::fs::write(artefakt.join("SHA256SUMS"), format!("{ozet}  {ad}\n")).expect("SHA256SUMS");
    let cikti = Command::new("python3")
        .arg("-I")
        .arg(depo.join("scripts/tests/uygulama-paketi-test.py"))
        .arg("--artefakt")
        .arg(&artefakt)
        .output()
        .expect("paket testi");
    let _ = std::fs::remove_dir_all(&artefakt);
    let metin = String::from_utf8_lossy(&cikti.stderr);
    assert!(cikti.status.success(), "{metin}");
    assert!(metin.contains("Ran 5 tests"), "{metin}");
}
