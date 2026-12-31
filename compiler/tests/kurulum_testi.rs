//! K-169/ADR-071 kurulum-kaldırma tatbikatı: gerçek `dil`/`dillsp` ikilileri
//! SHA256SUMS'lu sahte artefakttan kurulur, `dil sürüm` çalışır, manifestle
//! kaldırılır; oynanmış artefakt ve ikinci kurulum reddedilir.

use std::path::{Path, PathBuf};
#[cfg(any(unix, windows))]
use std::process::Command;

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_path_buf()
}

fn oku(goreli: &str) -> String {
    std::fs::read_to_string(depo().join(goreli)).expect("depo dosyası okunmalı")
}

#[test]
fn kurulum_betikleri_ve_tatbikat_workflowu_sozlesmeyi_tasir() {
    for betik in ["scripts/kur.sh", "scripts/kaldir.sh"] {
        let metin = oku(betik);
        assert!(metin.contains("set -euo pipefail"), "{betik}");
        assert!(metin.contains("zee-kurulum-1"), "{betik}");
        assert!(metin.contains("sha256"), "{betik}");
    }
    assert!(oku("scripts/kur.sh").contains("zaten var; kaldırmadan üzerine yazılmaz"));
    assert!(oku("scripts/kur.sh").contains("zee-kurulum-gunlugu-1"));
    assert!(oku("scripts/kaldir.sh").contains("kurulumdan sonra değişmiş; hiçbir dosya silinmedi"));
    for betik in ["scripts/kur.ps1", "scripts/kaldir.ps1"] {
        let metin = oku(betik);
        assert!(metin.contains("Get-FileHash -Algorithm SHA256"), "{betik}");
        assert!(metin.contains("zee-kurulum-1"), "{betik}");
    }
    for betik in [
        "scripts/kur.ps1",
        "scripts/kaldir.ps1",
        "scripts/tests/kurulum-literal-yol-test.ps1",
    ] {
        assert!(
            std::fs::read(depo().join(betik))
                .unwrap()
                .starts_with(b"\xef\xbb\xbf"),
            "Windows PowerShell 5.1 için UTF-8 BOM korunmalı: {betik}"
        );
    }
    let workflow = oku(".github/workflows/kurulum-tatbikati.yml");
    for parca in [
        "os: [ubuntu-latest, macos-latest, windows-latest]",
        "alt_sistem:\n    needs: tatbikat",
        "os: [ubuntu-24.04, macos-15]",
        "scripts/p29-arsiv.py",
        "bash scripts/imza-dogrula.sh",
        "--beklenen-sha \"$ZEE_KAYNAK\"",
        "name: calisma-ortami-${{ github.sha }}-${{ matrix.os }}",
        "bash scripts/surum-artefakti.sh --cikti",
        "bash scripts/kur.sh --artefakt",
        "bash scripts/kur.sh --uzlastir",
        "bash scripts/kaldir.sh --veri",
        "powershell -File scripts/kur.ps1",
        "powershell -File scripts/kaldir.ps1",
        "-File scripts/tests/kurulum-literal-yol-test.ps1",
        "literal yol kampanyası başarısız",
        "persist-credentials: false",
        "scripts/calisma-ortami-denetle.py --artefakt",
        "scripts/tests/calisma-ortami-test.py",
        "scripts/tests/uygulama-paketi-test.py --artefakt",
        "calisma-ortami-${{ github.sha }}-${{ runner.os }}",
        "if-no-files-found: error",
        "statik CRT kanıtı yok",
    ] {
        assert!(
            workflow.contains(parca),
            "tatbikat workflow adımı eksik: {parca}"
        );
    }
    assert!(!workflow.contains("Windows: tek derleme"));
    assert!(!workflow.contains("if: runner.os != 'Windows'\n        shell: bash\n        run: bash scripts/surum-artefakti.sh"));
    assert!(oku("scripts/calisma-ortami-denetle.py").contains("statik_crt_denetle"));
    for satir in workflow.lines().filter(|s| s.contains("cargo ")) {
        assert!(
            satir.contains("--locked"),
            "kilitsiz tatbikat komutu: {satir}"
        );
    }
    assert!(oku("docs/surum-runbook.md").contains("guvenlik-kapisi.sh --surum-adayi"));
}

#[cfg(any(unix, windows))]
fn sha256_hex(yol: &Path) -> String {
    use sha2::{Digest, Sha256};
    let ozet = Sha256::digest(std::fs::read(yol).expect("okunmalı"));
    ozet.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(any(unix, windows))]
fn betik(ad: &str, argumanlar: &[&str]) -> std::process::Output {
    let mut komut = if cfg!(windows) {
        let mut komut = Command::new("powershell");
        komut.args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ]);
        komut.arg(depo().join("scripts").join(ad.replace(".sh", ".ps1")));
        for arguman in argumanlar {
            komut.arg(match *arguman {
                "--artefakt" => "-Artefakt",
                "--hedef" => "-Hedef",
                "--veri" => "-Veri",
                "--zorla" => "-Zorla",
                diger => diger,
            });
        }
        komut
    } else {
        let mut komut = Command::new("bash");
        komut.arg(depo().join("scripts").join(ad)).args(argumanlar);
        komut
    };
    komut.output().expect("betik çalışmalı")
}

/// K-535: eksik sistem kitaplığı kurulumdan önce adıyla bildirilir ve hiçbir
/// dosya yayımlanmaz; kitaplıklar tamsa aynı artefakt kurulur.
#[cfg(unix)]
#[test]
fn eksik_sistem_kitapligi_kurulumdan_once_adiyla_reddedilir() {
    use std::os::unix::fs::PermissionsExt;
    let gecici = std::env::temp_dir().join(format!("zee-kitaplik-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&gecici);
    let artefakt = gecici.join("artefakt");
    let arac = gecici.join("arac");
    std::fs::create_dir_all(&artefakt).unwrap();
    std::fs::create_dir_all(&arac).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_dil"), artefakt.join("dil")).unwrap();
    std::fs::write(
        artefakt.join("SHA256SUMS"),
        format!("{}  dil\n", sha256_hex(&artefakt.join("dil"))),
    )
    .unwrap();
    let ldd_yaz = |govde: &str| {
        let yol = arac.join("ldd");
        std::fs::write(&yol, format!("#!/bin/sh\n{govde}\n")).unwrap();
        std::fs::set_permissions(&yol, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    let kur = |hedef: &Path, veri: &Path| {
        Command::new("bash")
            .arg(depo().join("scripts/kur.sh"))
            .args(["--artefakt", artefakt.to_str().unwrap()])
            .args(["--hedef", hedef.to_str().unwrap()])
            .args(["--veri", veri.to_str().unwrap()])
            .env(
                "PATH",
                format!("{}:{}", arac.display(), std::env::var("PATH").unwrap()),
            )
            .output()
            .expect("kur.sh çalışmalı")
    };

    ldd_yaz(
        "printf '\\tlibc.so.6 => /lib/libc.so.6 (0x1)\\n\\tlibssl.so.3 => not found\\n\\tlibcrypto.so.3 => not found\\n'",
    );
    let (hedef, veri) = (gecici.join("bin-red"), gecici.join("veri-red"));
    let cikti = kur(&hedef, &veri);
    let hata = String::from_utf8_lossy(&cikti.stderr);
    assert_eq!(cikti.status.code(), Some(1), "{hata}");
    assert!(
        hata.contains("eksik sistem kitaplığı: libcrypto.so.3 libssl.so.3"),
        "{hata}"
    );
    assert!(
        !hata.contains("libc.so.6"),
        "bulunan kitaplık sayılmaz: {hata}"
    );
    assert!(!hedef.join("dil").exists(), "ikili yayımlanmamalı");
    assert!(
        !veri.join("kurulum-v1.tsv").exists(),
        "manifest yazılmamalı"
    );
    let artik: Vec<_> = std::fs::read_dir(&hedef)
        .unwrap()
        .map(|g| g.unwrap().file_name())
        .collect();
    assert!(artik.is_empty(), "hazırlık klasörü kalmamalı: {artik:?}");

    // Olumlu kontrol: kitaplıklar tam; dinamik olmayan dosyada ldd hata verir.
    for govde in [
        "printf '\\tlibssl.so.3 => /lib/libssl.so.3 (0x1)\\n'",
        "echo 'not a dynamic executable' >&2; exit 1",
    ] {
        ldd_yaz(govde);
        let ad = sha256_hex(&arac.join("ldd"));
        let (hedef, veri) = (
            gecici.join(format!("bin-{ad}")),
            gecici.join(format!("veri-{ad}")),
        );
        let cikti = kur(&hedef, &veri);
        assert!(
            cikti.status.success(),
            "{}",
            String::from_utf8_lossy(&cikti.stderr)
        );
        assert!(hedef.join("dil").is_file());
        assert!(veri.join("kurulum-v1.tsv").is_file());
    }
    std::fs::remove_dir_all(&gecici).unwrap();
}

/// K-542 (AUD-007): kurulum gerçek SIGKILL ile her yazım adımında kesilir; her
/// kesitte durum bellidir (kurulu sürüm yok ya da yeni sürüm tam) ve
/// `--uzlastir` yarım kalanı yalnız kendi dosyalarını silerek geri alır.
#[cfg(unix)]
#[test]
fn yarida_kesilen_kurulum_her_kesitte_uzlastirilir() {
    use std::os::unix::fs::PermissionsExt;
    let gecici = std::env::temp_dir().join(format!("zee-uzlastir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&gecici);
    let artefakt = gecici.join("artefakt");
    let arac = gecici.join("arac");
    std::fs::create_dir_all(&artefakt).unwrap();
    std::fs::create_dir_all(&arac).unwrap();
    std::fs::write(artefakt.join("dil"), b"sahte derleyici").unwrap();
    std::fs::write(artefakt.join("dillsp"), b"sahte dil sunucusu").unwrap();
    std::fs::write(
        artefakt.join("SHA256SUMS"),
        format!(
            "{}  dil\n{}  dillsp\n",
            sha256_hex(&artefakt.join("dil")),
            sha256_hex(&artefakt.join("dillsp"))
        ),
    )
    .unwrap();
    // Gerçek aracın önüne geçen sahte: ZEE_TEST_KES="<araç>:<N>" ise N'inci
    // çağrıda kurulum kabuğunu SIGKILL ile öldürür; aksi halde gerçeğini çağırır.
    for ad in ["install", "ln", "rm"] {
        let gercek = ["/bin", "/usr/bin"]
            .iter()
            .map(|d| Path::new(d).join(ad))
            .find(|y| y.is_file())
            .expect("gerçek araç bulunmalı");
        let yol = arac.join(ad);
        std::fs::write(
            &yol,
            format!(
                "#!/bin/sh\nif [ \"${{ZEE_TEST_KES%%:*}}\" = {ad} ]; then\n  n=$(cat \"$ZEE_TEST_SAYAC\" 2>/dev/null || echo 0); n=$((n + 1)); echo \"$n\" > \"$ZEE_TEST_SAYAC\"\n  if [ \"$n\" = \"${{ZEE_TEST_KES##*:}}\" ]; then kill -9 \"$PPID\"; exit 137; fi\nfi\nexec {} \"$@\"\n",
                gercek.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&yol, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let kos = |argumanlar: &[&str], hedef: &Path, veri: &Path, kes: &str| {
        let sayac = gecici.join("sayac");
        let _ = std::fs::remove_file(&sayac);
        let cikti = Command::new("bash")
            .arg(depo().join("scripts/kur.sh"))
            .args(argumanlar)
            .args(["--hedef", hedef.to_str().unwrap()])
            .args(["--veri", veri.to_str().unwrap()])
            .env(
                "PATH",
                format!("{}:{}", arac.display(), std::env::var("PATH").unwrap()),
            )
            .env("ZEE_TEST_KES", kes)
            .env("ZEE_TEST_SAYAC", &sayac)
            .output()
            .expect("kur.sh çalışmalı");
        (
            cikti.status,
            format!(
                "{}{}",
                String::from_utf8_lossy(&cikti.stdout),
                String::from_utf8_lossy(&cikti.stderr)
            ),
        )
    };
    let kur = ["--artefakt", artefakt.to_str().unwrap()];
    let adlar = |klasor: &Path| {
        let mut adlar: Vec<String> = std::fs::read_dir(klasor)
            .map(|g| {
                g.map(|g| g.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        adlar.sort();
        adlar
    };

    // (kesim, kesimden sonra hedefte görünen ikililer, kurulum tamam mı)
    let kesimler: [(&str, &[&str], bool); 5] = [
        ("install:1", &[], false),
        ("ln:1", &[], false),
        ("ln:2", &["dil"], false),
        ("ln:3", &["dil", "dillsp"], false),
        ("rm:1", &["dil", "dillsp"], true),
    ];
    for (sira, (kesim, gorunen, tamam)) in kesimler.iter().enumerate() {
        let (hedef, veri) = (
            gecici.join(format!("bin-{sira}")),
            gecici.join(format!("veri-{sira}")),
        );
        let (durum, cikti) = kos(&kur, &hedef, &veri, kesim);
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(durum.signal(), Some(9), "{kesim}: öldürülmeliydi: {cikti}");
        }
        assert!(
            veri.join("kurulum-v1.yarim").is_file(),
            "{kesim}: günlük kalmalı"
        );
        assert_eq!(veri.join("kurulum-v1.tsv").is_file(), *tamam, "{kesim}");
        for ad in ["dil", "dillsp"] {
            assert_eq!(
                hedef.join(ad).is_file(),
                gorunen.contains(&ad),
                "{kesim}: {ad}"
            );
        }

        // Yarım durumda yeni kurulum başlamaz ve hiçbir şeyi değiştirmez.
        let once = (adlar(&hedef), adlar(&veri));
        let (durum, cikti) = kos(&kur, &hedef, &veri, "");
        assert_eq!(durum.code(), Some(1), "{kesim}: {cikti}");
        assert!(
            cikti.contains(if *tamam {
                "Önce var olan kurulumu kaldır"
            } else {
                "Önce uzlaştır: scripts/kur.sh --uzlastir"
            }),
            "{kesim}: {cikti}"
        );
        assert_eq!((adlar(&hedef), adlar(&veri)), once, "{kesim}");

        let (durum, cikti) = kos(&["--uzlastir"], &hedef, &veri, "");
        assert_eq!(durum.code(), Some(0), "{kesim}: {cikti}");
        if *tamam {
            assert!(cikti.contains("kurulum tamamlanmıştı"), "{kesim}: {cikti}");
            assert_eq!(adlar(&hedef), ["dil", "dillsp"], "{kesim}");
            assert_eq!(adlar(&veri), ["kurulum-v1.tsv"], "{kesim}");
            let kaldir = Command::new("bash")
                .arg(depo().join("scripts/kaldir.sh"))
                .args(["--veri", veri.to_str().unwrap()])
                .output()
                .unwrap();
            assert!(kaldir.status.success(), "{kesim}");
        } else {
            assert!(
                cikti.contains(&format!(
                    "yarım kurulum geri alındı ({} ikili silindi); kurulu sürüm yok",
                    gorunen.len()
                )),
                "{kesim}: {cikti}"
            );
        }
        assert!(adlar(&hedef).is_empty(), "{kesim}: {:?}", adlar(&hedef));
        assert!(!veri.exists(), "{kesim}: {:?}", adlar(&veri));

        // Uzlaştırmadan sonra aynı yere temiz kurulum yapılabilir.
        let (durum, cikti) = kos(&kur, &hedef, &veri, "");
        assert!(durum.success(), "{kesim}: {cikti}");
        assert_eq!(adlar(&hedef), ["dil", "dillsp"], "{kesim}");
        assert_eq!(adlar(&veri), ["kurulum-v1.tsv"], "{kesim}");
    }

    // Özeti tutmayan dosya bu kurulumun değildir: silinmez, kullanıcıya söylenir.
    let (hedef, veri) = (gecici.join("bin-yabanci"), gecici.join("veri-yabanci"));
    let (durum, _) = kos(&kur, &hedef, &veri, "ln:3");
    assert!(!durum.success());
    std::fs::remove_file(hedef.join("dillsp")).unwrap();
    std::fs::write(hedef.join("dillsp"), b"kullanicinin dosyasi").unwrap();
    let (durum, cikti) = kos(&["--uzlastir"], &hedef, &veri, "");
    assert_eq!(durum.code(), Some(0), "{cikti}");
    assert!(
        cikti.contains("bu kurulumun dosyası değil; dokunulmadı"),
        "{cikti}"
    );
    assert!(cikti.contains("(1 ikili silindi)"), "{cikti}");
    assert_eq!(adlar(&hedef), ["dillsp"]);
    assert_eq!(
        std::fs::read(hedef.join("dillsp")).unwrap(),
        b"kullanicinin dosyasi"
    );

    // Günlüğün süreci yaşıyorsa ya da hedef başka ise uzlaştırma hiçbir şeye dokunmaz.
    let (hedef, veri) = (gecici.join("bin-suren"), gecici.join("veri-suren"));
    let (durum, _) = kos(&kur, &hedef, &veri, "ln:2");
    assert!(!durum.success());
    let gunluk = veri.join("kurulum-v1.yarim");
    let asil = std::fs::read_to_string(&gunluk).unwrap();
    let once = (adlar(&hedef), adlar(&veri));
    let baska = gecici.join("bin-baska");
    std::fs::create_dir_all(&baska).unwrap();
    let (durum, cikti) = kos(&["--uzlastir"], &baska, &veri, "");
    assert_eq!(durum.code(), Some(1), "{cikti}");
    assert!(cikti.contains("Günlük başka hedef için"), "{cikti}");
    let suren: String = asil
        .lines()
        .map(|satir| {
            if satir.starts_with("surec\t") {
                format!("surec\t{}\n", std::process::id())
            } else {
                format!("{satir}\n")
            }
        })
        .collect();
    std::fs::write(&gunluk, suren).unwrap();
    let (durum, cikti) = kos(&["--uzlastir"], &hedef, &veri, "");
    assert_eq!(durum.code(), Some(1), "{cikti}");
    assert!(cikti.contains("hâlâ çalışıyor görünüyor"), "{cikti}");
    assert_eq!((adlar(&hedef), adlar(&veri)), once);
    std::fs::write(&gunluk, asil).unwrap();
    let (durum, cikti) = kos(&["--uzlastir"], &hedef, &veri, "");
    assert_eq!(durum.code(), Some(0), "{cikti}");

    // Günlük yoksa uzlaştırma zararsızdır; artefaktla birlikte verilemez.
    let (durum, cikti) = kos(&["--uzlastir"], &hedef, &veri, "");
    assert_eq!(durum.code(), Some(0), "{cikti}");
    assert!(
        cikti.contains("Uzlaştırılacak yarım kurulum yok"),
        "{cikti}"
    );
    let (durum, cikti) = kos(&["--uzlastir", kur[0], kur[1]], &hedef, &veri, "");
    assert_eq!(durum.code(), Some(2), "{cikti}");
    std::fs::remove_dir_all(&gecici).unwrap();
}

#[cfg(any(unix, windows))]
#[test]
fn gercek_ikililer_kurulur_calisir_kaldirilir_ve_oynanmis_artefakt_reddedilir() {
    let gecici = std::env::temp_dir().join(format!("zee-kurulum-Türkçe-{}", std::process::id()));
    std::fs::create_dir_all(&gecici).unwrap();
    #[cfg(windows)]
    {
        // K-244/K-506: literal yollar ve salt okunur kaynaklar aynı Windows vakasında sınanır.
        let literal_rapor = gecici.join("kurulum-literal-yol.json");
        let literal = Command::new("powershell")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(depo().join("scripts/tests/kurulum-literal-yol-test.ps1"))
            .arg("-SourceRoot")
            .arg(depo())
            .arg("-Report")
            .arg(&literal_rapor)
            .output()
            .expect("Windows literal yol kampanyası çalışmalı");
        assert!(
            literal.status.success(),
            "{}",
            String::from_utf8_lossy(&literal.stderr)
        );
        let rapor: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&literal_rapor).unwrap()).unwrap();
        std::fs::remove_file(&literal_rapor).unwrap();
        assert_eq!(rapor["schema"], "zee-kurulum-literal-yol-1");
        assert_eq!(rapor["result"], "gecti");
        assert_eq!(rapor["case_count"], 6);
        assert_eq!(rapor["owned_cleanup"], true);
        assert_eq!(rapor["synthetic_binaries_executed"], false);
        let vakalar = rapor["cases"].as_array().unwrap();
        assert_eq!(vakalar.len(), 6);
        for (vaka, ad) in vakalar.iter().zip([
            "normal",
            "unicode",
            "bracket-sibling",
            "changed-hash-no-delete-all",
            "force-literal-only",
            "missing-and-schema-fail-closed",
        ]) {
            assert_eq!(vaka["name"], ad);
            assert_eq!(vaka["result"], "gecti");
            if ad == "normal" {
                assert_eq!(vaka["installed_remaining"], 0);
                assert_eq!(vaka["manifest_removed"], true);
            } else if ad == "changed-hash-no-delete-all" {
                assert_eq!(vaka["installed_remaining"], 2);
                assert_eq!(vaka["manifest_unchanged"], true);
            }
        }
    }
    let dil_ad = format!("dil{}", std::env::consts::EXE_SUFFIX);
    let dillsp_ad = format!("dillsp{}", std::env::consts::EXE_SUFFIX);
    let artefakt = gecici.join("surum");
    let hedef = gecici.join("bin");
    let veri = gecici.join("veri");
    std::fs::create_dir_all(&artefakt).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_dil"), artefakt.join(&dil_ad)).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_dillsp"), artefakt.join(&dillsp_ad)).unwrap();
    std::fs::write(
        artefakt.join("SHA256SUMS"),
        format!(
            "{}  {}\n{}  {}\n",
            sha256_hex(&artefakt.join(&dil_ad)),
            dil_ad,
            sha256_hex(&artefakt.join(&dillsp_ad)),
            dillsp_ad
        ),
    )
    .unwrap();
    std::fs::write(
        artefakt.join("GIT_SHA"),
        "0123456789abcdef0123456789abcdef01234567\n",
    )
    .unwrap();
    let (artefakt_s, hedef_s, veri_s) = (
        artefakt.to_str().unwrap(),
        hedef.to_str().unwrap(),
        veri.to_str().unwrap(),
    );

    // K-194/GB-032: unsigned kaynak metadata'sı manifest sahipliğini genişletemez.
    let yabanci = gecici.join("yabanci-dosya");
    std::fs::write(&yabanci, b"kurulumun sahibi olmadigi veri").unwrap();
    std::fs::write(
        artefakt.join("GIT_SHA"),
        format!(
            "{}\n{}\t{}\t-\n",
            "1".repeat(40),
            yabanci.display(),
            sha256_hex(&yabanci)
        ),
    )
    .unwrap();
    let metadata_reddi = betik(
        "kur.sh",
        &[
            "--artefakt",
            artefakt_s,
            "--hedef",
            hedef_s,
            "--veri",
            veri_s,
        ],
    );
    assert!(
        !metadata_reddi.status.success(),
        "GIT_SHA üzerinden manifest satırı eklenemez"
    );
    assert!(!hedef.join(&dil_ad).exists() && !hedef.join(&dillsp_ad).exists());
    assert!(!veri.join("kurulum-v1.tsv").exists());
    assert_eq!(
        std::fs::read(&yabanci).unwrap(),
        b"kurulumun sahibi olmadigi veri"
    );
    std::fs::write(
        artefakt.join("GIT_SHA"),
        "0123456789abcdef0123456789abcdef01234567\n",
    )
    .unwrap();

    for kontrol in ['\t', '\r', '\n'] {
        let bozuk_yol = gecici.join(format!("hedef{kontrol}satir"));
        for (hedef_degeri, veri_degeri) in [
            (bozuk_yol.to_str().unwrap(), veri_s),
            (hedef_s, bozuk_yol.to_str().unwrap()),
        ] {
            let yol_reddi = betik(
                "kur.sh",
                &[
                    "--artefakt",
                    artefakt_s,
                    "--hedef",
                    hedef_degeri,
                    "--veri",
                    veri_degeri,
                ],
            );
            assert!(
                !yol_reddi.status.success(),
                "TSV kontrol karakterli yol reddedilmeli"
            );
            assert!(!hedef.join(&dil_ad).exists() && !hedef.join(&dillsp_ad).exists());
            assert!(!veri.join("kurulum-v1.tsv").exists());
        }
    }
    #[cfg(unix)]
    {
        let fiziksel = gecici.join("fiziksel\n");
        std::fs::create_dir_all(&fiziksel).unwrap();
        let takma_yol = gecici.join("gecerli-takma-yol");
        std::os::unix::fs::symlink(&fiziksel, &takma_yol).unwrap();
        let kanonik_ret = betik(
            "kur.sh",
            &[
                "--artefakt",
                artefakt_s,
                "--hedef",
                takma_yol.to_str().unwrap(),
                "--veri",
                veri_s,
            ],
        );
        assert!(
            !kanonik_ret.status.success(),
            "fiziksel yoldaki son newline gizlenemez"
        );
        assert!(!fiziksel.join(&dil_ad).exists() && !fiziksel.join(&dillsp_ad).exists());
        assert!(!veri.join("kurulum-v1.tsv").exists());
    }

    // K-194: ikinci kaydın reddi ilk ikiliyi manifestsiz bırakamaz.
    let iyi_ozetler = std::fs::read_to_string(artefakt.join("SHA256SUMS")).unwrap();
    let kur_argumanlari = [
        "--artefakt",
        artefakt_s,
        "--hedef",
        hedef_s,
        "--veri",
        veri_s,
    ];
    std::fs::write(
        artefakt.join("SHA256SUMS"),
        format!(
            "{}  {}\n{}  {}\n",
            sha256_hex(&artefakt.join(&dil_ad)),
            dil_ad,
            "0".repeat(64),
            dillsp_ad
        ),
    )
    .unwrap();
    let bozuk_ikinci = betik("kur.sh", &kur_argumanlari);
    assert!(!bozuk_ikinci.status.success());
    assert!(
        !hedef.join(&dil_ad).exists(),
        "ikinci checksum reddinde ilk ikili de kurulmaz"
    );
    assert!(!hedef.join(&dillsp_ad).exists());
    assert!(!veri.join("kurulum-v1.tsv").exists());
    std::fs::write(artefakt.join("SHA256SUMS"), &iyi_ozetler).unwrap();

    let saklanan = artefakt.join("dillsp-saklanan");
    std::fs::rename(artefakt.join(&dillsp_ad), &saklanan).unwrap();
    let eksik_ikinci = betik("kur.sh", &kur_argumanlari);
    assert!(!eksik_ikinci.status.success());
    assert!(!hedef.join(&dil_ad).exists());
    assert!(!veri.join("kurulum-v1.tsv").exists());
    std::fs::rename(&saklanan, artefakt.join(&dillsp_ad)).unwrap();

    std::fs::create_dir_all(&hedef).unwrap();
    std::fs::write(hedef.join(&dillsp_ad), b"yabanci dosya").unwrap();
    let mevcut_ikinci = betik("kur.sh", &kur_argumanlari);
    assert!(!mevcut_ikinci.status.success());
    assert!(!hedef.join(&dil_ad).exists());
    assert_eq!(
        std::fs::read(hedef.join(&dillsp_ad)).unwrap(),
        b"yabanci dosya"
    );
    assert!(!veri.join("kurulum-v1.tsv").exists());
    std::fs::remove_file(hedef.join(&dillsp_ad)).unwrap();

    let ilk_kayit = iyi_ozetler.lines().next().unwrap();
    std::fs::write(
        artefakt.join("SHA256SUMS"),
        format!("{iyi_ozetler}{ilk_kayit}\n"),
    )
    .unwrap();
    let yinelenen = betik("kur.sh", &kur_argumanlari);
    assert!(!yinelenen.status.success());
    assert!(!hedef.join(&dil_ad).exists() && !hedef.join(&dillsp_ad).exists());
    assert!(!veri.join("kurulum-v1.tsv").exists());
    std::fs::write(artefakt.join("SHA256SUMS"), &iyi_ozetler).unwrap();

    #[cfg(unix)]
    {
        // İlk yayınlanan ikiliden sonra ikinci ln hatası tüm koşuyu geri alır.
        use std::os::unix::fs::PermissionsExt;
        let sahte_araclar = gecici.join("sahte-araclar");
        std::fs::create_dir_all(&sahte_araclar).unwrap();
        let ln = sahte_araclar.join("ln");
        std::fs::write(
            &ln,
            "#!/bin/sh\ncase \"$2\" in */dillsp) exit 1 ;; esac\nexec /bin/ln \"$@\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&ln, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut yollar = vec![sahte_araclar];
        yollar.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let yayin_hatasi = Command::new("bash")
            .arg(depo().join("scripts/kur.sh"))
            .args(kur_argumanlari)
            .env("PATH", std::env::join_paths(yollar).unwrap())
            .output()
            .unwrap();
        assert!(!yayin_hatasi.status.success());
        assert!(!hedef.join(&dil_ad).exists() && !hedef.join(&dillsp_ad).exists());
        assert!(!veri.join("kurulum-v1.tsv").exists());

        std::os::unix::fs::symlink("/zee-olmayan-hedef", hedef.join(&dillsp_ad)).unwrap();
        let kirik_bag = betik("kur.sh", &kur_argumanlari);
        assert!(!kirik_bag.status.success());
        assert!(!hedef.join(&dil_ad).exists());
        assert!(hedef
            .join(&dillsp_ad)
            .symlink_metadata()
            .unwrap()
            .file_type()
            .is_symlink());
        std::fs::remove_file(hedef.join(&dillsp_ad)).unwrap();
    }

    // macOS P29: tarayıcıdan inen artefakt karantinalıdır; ad-hoc imzalı ikili
    // Gatekeeper'ca öldürülmemeli. Kurulum yalnız doğrulanmış kopyadan işareti kaldırır.
    #[cfg(target_os = "macos")]
    for ad in [&dil_ad, &dillsp_ad] {
        let isaret = Command::new("xattr")
            .args(["-w", "com.apple.quarantine", "0083;00000000;Safari;"])
            .arg(artefakt.join(ad))
            .status()
            .unwrap();
        assert!(isaret.success());
    }
    let kur = betik(
        "kur.sh",
        &[
            "--artefakt",
            artefakt_s,
            "--hedef",
            hedef_s,
            "--veri",
            veri_s,
        ],
    );
    assert!(
        kur.status.success(),
        "{}",
        String::from_utf8_lossy(&kur.stderr)
    );
    let manifest = std::fs::read_to_string(veri.join("kurulum-v1.tsv")).unwrap();
    assert!(manifest.starts_with("# zee-kurulum-1\n"));
    assert_eq!(manifest.lines().filter(|s| !s.starts_with('#')).count(), 2);
    let surum = Command::new(hedef.join(&dil_ad))
        .arg("sürüm")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&surum.stdout).starts_with("dil "));
    #[cfg(target_os = "macos")]
    {
        let karantina = Command::new("xattr")
            .args(["-p", "com.apple.quarantine"])
            .arg(hedef.join(&dil_ad))
            .output()
            .unwrap();
        assert!(
            !karantina.status.success(),
            "kurulu ikili karantinasız olmalı"
        );
    }

    let ikinci = betik(
        "kur.sh",
        &[
            "--artefakt",
            artefakt_s,
            "--hedef",
            hedef_s,
            "--veri",
            veri_s,
        ],
    );
    assert!(
        !ikinci.status.success(),
        "kurulu sistemde ikinci kurulum reddedilmeli"
    );

    std::fs::write(hedef.join(&dillsp_ad), b"degistirildi").unwrap();
    let kaldir_reddi = betik("kaldir.sh", &["--veri", veri_s]);
    assert!(
        !kaldir_reddi.status.success(),
        "değişmiş dosya zorlamadan silinmez"
    );
    assert!(hedef.join(&dil_ad).exists());
    let kaldir = betik("kaldir.sh", &["--veri", veri_s, "--zorla"]);
    assert!(
        kaldir.status.success(),
        "{}",
        String::from_utf8_lossy(&kaldir.stderr)
    );
    assert!(!hedef.join(&dil_ad).exists() && !hedef.join(&dillsp_ad).exists());
    assert!(!veri.join("kurulum-v1.tsv").exists());

    std::fs::write(artefakt.join(&dil_ad), b"oynanmis").unwrap();
    let oynanmis = betik(
        "kur.sh",
        &[
            "--artefakt",
            artefakt_s,
            "--hedef",
            hedef_s,
            "--veri",
            veri_s,
        ],
    );
    assert!(!oynanmis.status.success());
    assert!(String::from_utf8_lossy(&oynanmis.stderr).contains("SHA-256 uyuşmuyor"));
    assert!(
        !hedef.join(&dil_ad).exists(),
        "oynanmış artefakttan hiçbir dosya kurulmaz"
    );
    let _ = std::fs::remove_dir_all(&gecici);
}

#[test]
fn calisma_ortami_kaydi_exact_kaynak_ve_ikili_hashleriyle_program_lsp_kaniti_tasir() {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;
    let kayit = oku("docs/derleme-platform-kaniti-v1.tsv");
    assert_eq!(
        kayit.lines().next(),
        Some("# zee-derleme-platform-kaniti-1")
    );
    assert!(kayit.ends_with('\n') && !kayit.contains('\r'));
    let mut gorulen = BTreeSet::new();
    let mut platformlar = BTreeSet::new();
    for satir in kayit
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let alanlar = satir.split('\t').collect::<Vec<_>>();
        let [sha, os, run, job, artifact, zip_sha, rapor_sha, yol, sonuc] = alanlar.as_slice()
        else {
            panic!("platform kanıt satırı dokuz alan taşımalı");
        };
        for (deger, uzunluk) in [(sha, 40), (zip_sha, 64), (rapor_sha, 64)] {
            assert_eq!(deger.len(), uzunluk);
            assert!(deger
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        }
        assert!(matches!(*os, "Linux" | "macOS" | "Windows"));
        assert!(gorulen.insert((sha.to_string(), os.to_string())));
        platformlar.insert(os.to_string());
        for kimlik in [run, job, artifact] {
            assert!(kimlik.parse::<u64>().unwrap() > 0);
        }
        assert_eq!(*sonuc, "gecti");
        assert_eq!(
            *yol,
            format!(
                "compiler/tests/fixtures/calisma-ortami-v1/{sha}/{}.json",
                os.to_lowercase()
            )
        );
        let baytlar = std::fs::read(depo().join(yol)).unwrap();
        let bulunan = Sha256::digest(&baytlar)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        assert_eq!(
            bulunan, *rapor_sha,
            "kanıt raporu kayıtlı byte özetiyle eşleşmeli"
        );
        let rapor: serde_json::Value = serde_json::from_slice(&baytlar).unwrap();
        assert_eq!(rapor["sema"], "zee-calisma-ortami-1");
        assert_eq!(rapor["sonuc"], "gecti");
        assert_eq!(rapor["git_sha"], *sha);
        assert!(!rapor["os"].as_str().unwrap().is_empty());
        assert!(!rapor["mimari"].as_str().unwrap().is_empty());
        assert!(rapor["sinir"].as_str().unwrap().contains("temiz makine"));
        let prova = &rapor["prova"];
        assert_eq!(prova["rust_araclari"], "yok");
        assert_eq!(prova["program_ciktisi"], "Dünyaya merhaba\n");
        assert_eq!(prova["program_exit"], 0);
        assert_eq!(prova["lsp_initialize_shutdown_exit"], "gecti");
        let ikililer = rapor["ikililer"].as_object().unwrap();
        assert_eq!(ikililer.len(), 2);
        let provenance_yolu = depo()
            .join(yol)
            .with_file_name(format!("{}-provenance.json", os.to_lowercase()));
        if rapor.get("crt_sozlesmesi").is_some() {
            assert!(
                provenance_yolu.exists(),
                "CRT kanıtının ham provenance belgesi korunmalı"
            );
        }
        if provenance_yolu.exists() {
            let provenance: serde_json::Value =
                serde_json::from_slice(&std::fs::read(provenance_yolu).unwrap()).unwrap();
            let predicate = &provenance["predicate"];
            assert_eq!(predicate["zeeTekrarUretim"]["ikiTemizKlonEsit"], true);
            assert_eq!(
                predicate["buildDefinition"]["externalParameters"]["gitCommit"],
                *sha
            );
            if let Some(ortam) =
                predicate["buildDefinition"]["externalParameters"].get("buildEnvironment")
            {
                assert_eq!(ortam["schema"], "zee-build-environment-1");
                assert_eq!(ortam["gitCommit"], *sha);
                if let Some(deployment) = ortam.get("nativeDeploymentTarget") {
                    assert_eq!(*os, "macOS");
                    assert_eq!(deployment, "MACOSX_DEPLOYMENT_TARGET=11.0");
                    for klon in ["a", "b"] {
                        let native = &ortam["clones"][klon]["nativeDeployment"];
                        assert_eq!(native["schema"], "zee-native-deployment-1");
                        assert_eq!(native["target"], "11.0");
                        let nesneler = native["objects"].as_array().unwrap();
                        assert!(!nesneler.is_empty());
                        let mut bildirilen = 0;
                        for nesne in nesneler {
                            let yol = nesne["path"].as_str().unwrap();
                            assert!(yol.contains("build/") && yol.ends_with(".o"));
                            assert!(!yol.starts_with('/') && !yol.split('/').any(|p| p == ".."));
                            let hash = nesne["sha256"].as_str().unwrap();
                            assert_eq!(hash.len(), 64);
                            assert!(hash
                                .bytes()
                                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
                            for surum in nesne["deployment_versions"].as_array().unwrap() {
                                let mut parcalar = surum
                                    .as_str()
                                    .unwrap()
                                    .split('.')
                                    .map(|p| p.parse::<u32>().unwrap())
                                    .collect::<Vec<_>>();
                                parcalar.resize(3, 0);
                                assert!(parcalar.as_slice() <= [11, 0, 0].as_slice());
                                assert!(nesne["header"]
                                    .as_str()
                                    .unwrap()
                                    .contains(surum.as_str().unwrap()));
                                bildirilen += 1;
                            }
                        }
                        assert!(bildirilen > 0);
                    }
                }
                let klonlar = ortam["clones"].as_object().unwrap();
                assert_eq!(klonlar.len(), 2);
                for klon in ["a", "b"] {
                    let kayit = &klonlar[klon];
                    if let Some(native) = kayit.get("nativeTools") {
                        assert_eq!(native["schema"], "zee-native-tools-1");
                        let tools = native["tools"].as_array().unwrap();
                        assert!(!tools.is_empty());
                        let mut paths = BTreeSet::new();
                        for tool in tools {
                            let path = tool["path"].as_str().unwrap();
                            assert!(!path.is_empty() && paths.insert(path));
                            let hash = tool["sha256"].as_str().unwrap();
                            assert_eq!(hash.len(), 64);
                            assert!(hash
                                .bytes()
                                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
                            let query = &tool["versionQuery"];
                            match query["status"].as_str().unwrap() {
                                "available" => {
                                    assert!(!query["value"].as_str().unwrap().is_empty())
                                }
                                "unavailable" => {
                                    assert!(!query["reason"].as_str().unwrap().is_empty());
                                    assert!(query.get("value").is_none());
                                }
                                status => panic!("bilinmeyen native sürüm sorgusu: {status}"),
                            }
                        }
                        let calls = native["invocations"].as_array().unwrap();
                        let mut roles = BTreeSet::new();
                        for call in calls {
                            assert!(paths.contains(call["tool"].as_str().unwrap()));
                            for field in ["owner", "program", "command"] {
                                assert!(!call[field].as_str().unwrap().is_empty());
                            }
                            assert!(call["arguments"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .all(|a| a.is_string()));
                            roles.insert(call["role"].as_str().unwrap());
                        }
                        assert!(roles.contains("compile") && roles.contains("archive"));
                    }
                    let araclar = kayit["binaries"].as_object().unwrap();
                    assert_eq!(araclar.len(), 2);
                    for ad in ["dil", "dillsp"] {
                        let arac = &araclar[ad];
                        for alan in ["program", "path", "version", "command"] {
                            assert!(!arac[alan].as_str().unwrap().is_empty());
                        }
                        let ozet = arac["sha256"].as_str().unwrap();
                        assert_eq!(ozet.len(), 64);
                        assert!(ozet
                            .bytes()
                            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
                    }
                    let sdk = kayit["sdkVersions"].as_object().unwrap();
                    if *os != "Linux" {
                        assert!(!sdk.is_empty(), "Apple/Windows SDK sürüm kanıtı gerekli");
                        assert!(sdk.values().all(|v| !v.as_str().unwrap().is_empty()));
                    }
                }
            }
            let subject = provenance["subject"].as_array().unwrap();
            assert_eq!(subject.len(), 2);
            let mut subject_adlari = BTreeSet::new();
            for ikili in subject {
                let ad = ikili["name"].as_str().unwrap();
                assert!(subject_adlari.insert(ad));
                assert_eq!(ikili["digest"]["sha256"], ikililer[ad]["sha256"]);
            }
            assert_eq!(
                subject_adlari,
                ikililer.keys().map(String::as_str).collect()
            );
            let ozetler = predicate["runDetails"]["byproducts"].as_array().unwrap();
            assert_eq!(ozetler.len(), 2);
            let kanonik_ozet = ikililer
                .iter()
                .map(|(ad, ikili)| format!("{}  {ad}\n", ikili["sha256"].as_str().unwrap()))
                .collect::<String>();
            let manifest_sha = Sha256::digest(kanonik_ozet.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            assert_eq!(ozetler[0]["digest"]["sha256"], manifest_sha);
            assert_eq!(
                ozetler[0]["digest"]["sha256"],
                ozetler[1]["digest"]["sha256"]
            );
            if *os == "Windows" {
                assert_eq!(
                    predicate["buildDefinition"]["externalParameters"]["crtLinkage"],
                    "static"
                );
                assert_eq!(rapor["crt_sozlesmesi"], "statik-crt-import-yok");
            }
        }
        let uzanti = if *os == "Windows" { ".exe" } else { "" };
        for ad in ["dil", "dillsp"] {
            let ikili = &ikililer[&format!("{ad}{uzanti}")];
            let hash = ikili["sha256"].as_str().unwrap();
            assert_eq!(hash.len(), 64);
            assert!(hash
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            let kutuphaneler = ikili["dogrudan"].as_array().unwrap();
            assert!(!kutuphaneler.is_empty());
            assert!(kutuphaneler.iter().all(|v| !v.as_str().unwrap().is_empty()));
        }
    }
    assert_eq!(
        platformlar,
        BTreeSet::from(["Linux".into(), "macOS".into(), "Windows".into()])
    );
    let temiz = oku("docs/temiz-windows-platform-kaniti-v1.tsv");
    assert_eq!(
        temiz.lines().next(),
        Some("# zee-temiz-windows-platform-kaniti-1")
    );
    for satir in temiz
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let alanlar = satir.split('\t').collect::<Vec<_>>();
        let [release_sha, prova_sha, source_run, prova_run, job, artifact, zip_sha, rapor_sha, yol, sonuc] =
            alanlar.as_slice()
        else {
            panic!("temiz Windows kanıtı on alan taşımalı");
        };
        for (deger, uzunluk) in [
            (release_sha, 40),
            (prova_sha, 40),
            (zip_sha, 64),
            (rapor_sha, 64),
        ] {
            assert_eq!(deger.len(), uzunluk);
            assert!(deger
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        }
        for kimlik in [source_run, prova_run, job, artifact] {
            assert!(kimlik.parse::<u64>().unwrap() > 0);
        }
        assert_eq!(*sonuc, "gecti");
        let baytlar = std::fs::read(depo().join(yol)).unwrap();
        let ozet = Sha256::digest(&baytlar)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        assert_eq!(ozet, *rapor_sha);
        let rapor: serde_json::Value = serde_json::from_slice(&baytlar).unwrap();
        let kurulum_provasi = rapor["sema"] == "zee-temiz-windows-kurulum-1";
        assert!(kurulum_provasi || rapor["sema"] == "zee-temiz-windows-runtime-1");
        assert_eq!(rapor["sonuc"], "gecti");
        assert_eq!(rapor["git_sha"], *release_sha);
        assert_eq!(rapor["prova_git_sha"], *prova_sha);
        assert_eq!(rapor["program_ciktisi"], "Dünyaya merhaba\n");
        assert_eq!(rapor["program_exit"], 0);
        assert_eq!(rapor["rust_araclari"], "yok");
        assert_eq!(rapor["lsp_initialize_shutdown_exit"], "gecti");
        let image = rapor["base"].as_str().unwrap();
        assert!(image.starts_with(if kurulum_provasi {
            "mcr.microsoft.com/windows/servercore@sha256:"
        } else {
            "mcr.microsoft.com/windows/nanoserver@sha256:"
        }));
        assert_eq!(image.rsplit(':').next().unwrap().len(), 64);
        assert!(rapor["repo_digests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == image));
        let bagli = rapor["container_arguments"].as_array().unwrap();
        for deger in [
            "--isolation",
            "process",
            "--network",
            "none",
            "--user",
            "ContainerUser",
        ] {
            assert!(bagli.iter().any(|v| v == deger));
        }
        assert!(bagli
            .iter()
            .any(|v| v.as_str().unwrap().ends_with(",readonly")));
        let release: serde_json::Value = serde_json::from_slice(
            &std::fs::read(depo().join(format!(
                "compiler/tests/fixtures/calisma-ortami-v1/{release_sha}/windows.json"
            )))
            .unwrap(),
        )
        .unwrap();
        for ad in ["dil.exe", "dillsp.exe"] {
            assert_eq!(rapor["ikililer"][ad], release["ikililer"][ad]["sha256"]);
        }
        if kurulum_provasi {
            for alan in ["kurulum", "kaldirma", "container_temizligi"] {
                assert_eq!(rapor[alan], "gecti");
            }
            let manifest = rapor["manifest"].as_str().unwrap();
            assert!(manifest.starts_with("# zee-kurulum-1\n"));
            let kayitlar = manifest
                .lines()
                .filter(|s| !s.is_empty() && !s.starts_with('#'))
                .map(|s| s.split('\t').collect::<Vec<_>>())
                .collect::<Vec<_>>();
            assert_eq!(kayitlar.len(), 2);
            for (kayit, ad) in kayitlar.iter().zip(["dil.exe", "dillsp.exe"]) {
                assert_eq!(kayit.len(), 3);
                assert!(kayit[0].contains("Zee Türkçe\\bin\\"));
                assert!(kayit[0].ends_with(ad));
                assert_eq!(kayit[1], rapor["ikililer"][ad].as_str().unwrap());
                assert_eq!(kayit[2], *release_sha);
            }
            for ad in ["kur.ps1", "kaldir.ps1"] {
                let hash = rapor["kurulum_betikleri"][ad].as_str().unwrap();
                assert_eq!(hash.len(), 64);
                assert!(hash
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            }
        }
        let cevaplar = rapor["lsp_cevaplari"].as_array().unwrap();
        assert_eq!(cevaplar.len(), 2);
        assert_eq!(cevaplar[0]["id"], 1);
        assert!(cevaplar[0]["result"]["capabilities"].is_object());
        assert_eq!(cevaplar[1]["id"], 2);
        assert!(cevaplar[1]["result"].is_null());
    }
}

/// K-602: dil-kur'un yayın paketi kipi, sabitlenen özeti tutmayan paketi açmadan
/// reddeder; başarısız hiçbir yol hedefe dosya bırakmaz.
#[cfg(unix)]
#[test]
fn yayin_paketi_sabit_ozeti_tutmadan_kurulmaz() {
    let alan = std::env::temp_dir().join(format!("zee-paket-dogrula-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&alan);
    std::fs::create_dir_all(&alan).unwrap();
    let kaynak = "a".repeat(40);
    let betik_yolu = depo().join(".github/actions/dil-kur/paket-dogrula.sh");
    let paketle = |ad: &str, surum: &str, uyeler: &[&str]| {
        let ic = alan.join(format!("{ad}-ic"));
        std::fs::create_dir(&ic).unwrap();
        std::fs::write(
            ic.join("dil"),
            format!("#!/bin/sh\necho 'dil {surum} (aaaaaaaaaaaa, 2026-12-28, stable)'\n"),
        )
        .unwrap();
        std::fs::write(ic.join("GIT_SHA"), format!("{kaynak}\n")).unwrap();
        let paket = alan.join(format!("{ad}.tar.gz"));
        let durum = Command::new("tar")
            .arg("-czf")
            .arg(&paket)
            .arg("-C")
            .arg(&ic)
            .args(uyeler)
            .status()
            .unwrap();
        assert!(durum.success());
        paket
    };
    let hedef = alan.join("dil");
    let kos = |paket: &Path, ozet: &str, surum: &str| {
        Command::new("bash")
            .arg(&betik_yolu)
            .arg(paket)
            .args([ozet, surum])
            .arg(&hedef)
            .output()
            .unwrap()
    };
    let saglam = paketle("saglam", "1.2.3", &["./dil", "./GIT_SHA"]);
    let ozet = sha256_hex(&saglam);
    let baska_surum = paketle("baska", "1.2.4", &["./dil", "./GIT_SHA"]);
    let ikilisiz = paketle("ikilisiz", "1.2.3", &["./GIT_SHA"]);
    let kaynaksiz = paketle("kaynaksiz", "1.2.3", &["./dil"]);

    for (paket, ozet, surum, neden) in [
        (&saglam, "0".repeat(64), "v1.2.3", "paket özeti uyuşmuyor"),
        (
            &saglam,
            ozet[..63].to_string(),
            "v1.2.3",
            "64 küçük onaltılık",
        ),
        (&saglam, ozet.clone(), "1.2.3", "vX.Y.Z"),
        (
            &baska_surum,
            sha256_hex(&baska_surum),
            "v1.2.3",
            "paketle uyuşmuyor",
        ),
        (
            &ikilisiz,
            sha256_hex(&ikilisiz),
            "v1.2.3",
            "dil ikilisi yok",
        ),
        (&kaynaksiz, sha256_hex(&kaynaksiz), "v1.2.3", "GIT_SHA yok"),
    ] {
        let sonuc = kos(paket, &ozet, surum);
        let hata = String::from_utf8_lossy(&sonuc.stderr);
        assert_eq!(sonuc.status.code(), Some(1), "{neden}: {hata}");
        assert!(hata.contains(neden), "{neden}: {hata}");
        assert!(!hedef.exists(), "{neden}: reddedilen paketten ikili kaldı");
    }

    let sonuc = kos(&saglam, &ozet, "v1.2.3");
    assert!(
        sonuc.status.success(),
        "{}",
        String::from_utf8_lossy(&sonuc.stderr)
    );
    let surum = Command::new(&hedef).arg("sürüm").output().unwrap();
    assert!(String::from_utf8_lossy(&surum.stdout).starts_with("dil 1.2.3 (aaaaaaaaaaaa,"));
    std::fs::remove_dir_all(&alan).unwrap();

    let eylem = oku(".github/actions/dil-kur/action.yml");
    for parca in [
        "paket-surum ile paket-sha256 birlikte verilmelidir",
        "if: steps.kip.outputs.paket == 'evet'",
        "--proto '=https' --proto-redir '=https'",
        "bash \"$GITHUB_ACTION_PATH/paket-dogrula.sh\"",
    ] {
        assert!(eylem.contains(parca), "dil-kur eylemi eksik: {parca}");
    }
    assert_eq!(
        eylem.matches("steps.kip.outputs.paket == 'hayir'").count(),
        4,
        "kaynaktan derleme adımları varsayılan kipe bağlı kalmalı"
    );
}
