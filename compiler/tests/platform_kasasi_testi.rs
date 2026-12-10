//! K-453 (RFC-0049): platform kasasındaki sentetik kaydı gerçek `dil` sürecine
//! veren başlatıcılar. macOS kolu geçici anahtar zinciri, Windows kolu test
//! hedefli genel kayıt kullanır; ikisi de test sonunda silinir.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[cfg(any(target_os = "macos", windows))]
const DEGER: &str = "SENTETIK-k453 $x 'a'";

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_path_buf()
}

fn sirsiz(cikti: &Output) -> (Option<i32>, String) {
    let metin = format!(
        "{}{}",
        String::from_utf8_lossy(&cikti.stdout),
        String::from_utf8_lossy(&cikti.stderr)
    );
    assert!(!metin.contains("SENTETIK"), "değer çıktıya sızdı");
    (cikti.status.code(), metin)
}

/// Sırrı yazmadan beklenen sentetik değerle karşılaştıran proje.
#[cfg(any(target_os = "macos", windows))]
fn proje(kok: &Path) -> PathBuf {
    let yol = kok.join("proje");
    std::fs::create_dir_all(&yol).expect("klasör");
    std::fs::write(
        yol.join("proje.dil"),
        "proje \"kasa\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ\" listesi olsun\nağ_hedefleri \"https://ornek.test\" listesi olsun\nhttp_gizli_değişkenleri \"AJAN_ANAHTARI\" listesi olsun\n",
    )
    .expect("proje.dil");
    std::fs::write(
        yol.join("ana.dil"),
        format!("ad \"AJAN_ANAHTARI\" olsun\nbeklenen \"{DEGER}\" olsun\nokuma ad gizli ortam değerini okumayı dene olsun\nokuma başarılıysa\n    sır okumanın değeri olsun\n    sır beklenene eşitse\n        \"eşleşti\" yaz\n        programı 7 ile bitir\n\"okunamadı\" yaz\n"),
    )
    .expect("ana.dil");
    yol
}

#[cfg(unix)]
mod bash {
    use super::*;

    /// `kasadan_oku` yerine sabit çıkış ve metin koyar; gerçek kasa açılmaz.
    fn sahte(govde: &str) -> (Option<i32>, String) {
        let betik = depo().join("scripts/kasa-ile-calistir.sh");
        let cikti = Command::new("bash")
            .args(["-c", &format!(
                "source \"$1\"; kasadan_oku() {{ {govde}; }}; calistir --ad AJAN --kayit k --hesap h -- sh -c 'printf %s \"${{#AJAN}}\"; exit 9'"
            ), "test"])
            .arg(betik)
            .env_remove("AJAN")
            .output()
            .expect("bash");
        sirsiz(&cikti)
    }

    #[test]
    fn hata_siniflari_degeri_yazmadan_ayrilir() {
        for (govde, kod, ileti) in [
            ("return 44", 3, "kayıt yok"),
            ("return 36", 4, "izni verilmedi"),
            ("return 51", 4, "izni verilmedi"),
            ("return 128", 4, "izni verilmedi"),
            ("echo SENTETIK; return 1", 4, "çıkış kodu 1"),
            ("echo 'password: 0x53454E  \"SENTETIK\"'", 5, "ASCII değil"),
            ("echo 'password: '", 5, "boş"),
            ("printf 'password: \"SENTETIK\\nb\"'", 5, "çok satırlı"),
        ] {
            let (bulunan, metin) = sahte(govde);
            assert_eq!(bulunan, Some(kod), "{govde}: {metin}");
            assert!(metin.contains(ileti), "{govde}: {metin}");
        }
        assert_eq!(
            sahte("echo 'password: \"SENTETIK\"'"),
            (Some(9), "8".into())
        );
    }

    #[test]
    fn ortam_adi_ayrilmis_gecersiz_ya_da_tanimliysa_reddedilir() {
        let betik = depo().join("scripts/kasa-ile-calistir.sh");
        for ad in ["PATH", "DYLD_INSERT_LIBRARIES", "ajan", "A-B", "TANIMLI"] {
            let cikti = Command::new("bash")
                .arg(&betik)
                .args(["--ad", ad, "--kayit", "k", "--hesap", "h", "--", "true"])
                .env("TANIMLI", "x")
                .output()
                .expect("bash");
            assert_eq!(cikti.status.code(), Some(2), "{ad}");
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn gercek_anahtar_zinciri_kaydi_yalniz_cocuk_surece_gider() {
    struct Zincir(PathBuf);
    impl Zincir {
        fn guvenlik(&self, komut: &str, ek: &[&str]) {
            let durum = Command::new("/usr/bin/security")
                .arg(komut)
                .args(ek)
                .arg(self.0.join("t.keychain-db"))
                .status()
                .expect("security");
            assert!(durum.success(), "{komut}");
        }
    }
    impl Drop for Zincir {
        fn drop(&mut self) {
            let _ = Command::new("/usr/bin/security")
                .arg("delete-keychain")
                .arg(self.0.join("t.keychain-db"))
                .status();
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let z = Zincir(std::env::temp_dir().join(format!("zee-k453-{}", std::process::id())));
    std::fs::create_dir_all(&z.0).expect("klasör");
    z.guvenlik("create-keychain", &["-p", "zee-test"]);
    z.guvenlik("unlock-keychain", &["-p", "zee-test"]);
    z.guvenlik(
        "add-generic-password",
        &[
            "-s",
            "zee-k453",
            "-a",
            "sentetik",
            "-w",
            DEGER,
            "-T",
            "/usr/bin/security",
        ],
    );
    let proje = proje(&z.0);
    let kostur = |hesap: &str| {
        let cikti = Command::new("bash")
            .arg(depo().join("scripts/kasa-ile-calistir.sh"))
            .args(["--ad", "AJAN_ANAHTARI", "--kayit", "zee-k453", "--hesap"])
            .args([hesap, "--kasa"])
            .arg(z.0.join("t.keychain-db"))
            .args(["--", env!("CARGO_BIN_EXE_dil"), "çalıştır"])
            .arg(&proje)
            .output()
            .expect("başlatıcı");
        sirsiz(&cikti)
    };
    let (kod, metin) = kostur("sentetik");
    assert_eq!((kod, metin.trim()), (Some(7), "eşleşti"));
    let (kod, metin) = kostur("olmayan");
    assert_eq!(kod, Some(3), "{metin}");
}

/// Yalnız bu oturum süresince duran genel kayıt; değer ortamdan alınır.
#[cfg(windows)]
const KAYIT_EKLE: &str = r#"
$ErrorActionPreference = "Stop"
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ZeeKasaYaz {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Kayit {
        public uint Flags; public uint Type; public string TargetName; public string Comment;
        public long LastWritten; public uint BlobSize; public IntPtr Blob; public uint Persist;
        public uint AttributeCount; public IntPtr Attributes; public string TargetAlias; public string UserName;
    }
    [DllImport("advapi32.dll", EntryPoint = "CredWriteW", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CredWrite(ref Kayit kayit, uint bayrak);
    public static int Yaz(string hedef, string deger) {
        Kayit k = new Kayit();
        k.Type = 1; k.Persist = 1; k.TargetName = hedef; k.UserName = "sentetik";
        k.BlobSize = (uint)(deger.Length * 2);
        k.Blob = Marshal.StringToCoTaskMemUni(deger);
        try { return CredWrite(ref k, 0) ? 0 : Marshal.GetLastWin32Error(); }
        finally { Marshal.ZeroFreeCoTaskMemUnicode(k.Blob); }
    }
}
"@
$hata = [ZeeKasaYaz]::Yaz($env:ZEE_TEST_HEDEF, $env:ZEE_TEST_DEGER)
if ($hata -ne 0) { [Console]::Error.WriteLine("CredWrite Win32 $hata"); exit 1 }
"#;

#[cfg(windows)]
#[test]
fn gercek_kimlik_bilgisi_kaydi_yalniz_cocuk_surece_gider() {
    struct Kayit(String);
    impl Drop for Kayit {
        fn drop(&mut self) {
            let _ = Command::new("cmdkey")
                .arg(format!("/delete:{}", self.0))
                .output();
            let _ = std::fs::remove_dir_all(std::env::temp_dir().join(&self.0));
        }
    }
    let kayit = Kayit(format!("zee-k453-{}", std::process::id()));
    let ekle_kok = std::env::temp_dir().join(&kayit.0);
    std::fs::create_dir_all(&ekle_kok).expect("klasör");
    let betik = ekle_kok.join("ekle.ps1");
    std::fs::write(&betik, KAYIT_EKLE).expect("betik");
    let ekle = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&betik)
        .env("ZEE_TEST_HEDEF", &kayit.0)
        .env("ZEE_TEST_DEGER", DEGER)
        .output()
        .expect("powershell");
    assert!(
        ekle.status.success(),
        "sentetik kayıt eklenmeli: {}",
        String::from_utf8_lossy(&ekle.stderr)
    );
    let kok = std::env::temp_dir().join(&kayit.0);
    let proje = proje(&kok);
    let kostur = |hedef: &str| {
        let cikti = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(depo().join("scripts/kasa-ile-calistir.ps1"))
            .args(["-Ad", "AJAN_ANAHTARI", "-Kayit", hedef, "-Program"])
            .args([env!("CARGO_BIN_EXE_dil"), "çalıştır"])
            .arg(&proje)
            .output()
            .expect("başlatıcı");
        sirsiz(&cikti)
    };
    let (kod, metin) = kostur(&kayit.0);
    assert_eq!(kod, Some(7), "{metin}");
    let (kod, metin) = kostur("zee-k453-olmayan");
    assert_eq!(kod, Some(3), "{metin}");
}

#[test]
fn windows_betigi_bom_tasir_ve_kayit_adini_komuta_gommez() {
    let ham = std::fs::read(depo().join("scripts/kasa-ile-calistir.ps1")).expect("ps1");
    assert!(
        ham.starts_with(b"\xef\xbb\xbf"),
        "PowerShell 5.1 için BOM gerekir"
    );
    let metin = String::from_utf8(ham).expect("UTF-8");
    for parca in ["CredReadW", "CredFree", "1168 { Bitir 3", "5 { Bitir 4"] {
        assert!(metin.contains(parca), "{parca}");
    }
    assert!(!metin.contains("Invoke-Expression"));
}
