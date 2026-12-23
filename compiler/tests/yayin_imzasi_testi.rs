//! K-317 / ADR-156: resmî sürüm imzası derlemesiz doğrulanır. Gerçek `dil anahtar üret`,
//! `surum_artefakti imzala` ve `scripts/imza-dogrula.sh` (OpenSSL Ed25519) zinciri; olumsuz
//! durumlar: değişmiş ikili, değişmiş SHA256SUMS, sabit olmayan yayıncı anahtarı.
//! Kabuk zinciri POSIX `bash` ister (Windows'ta `bash` WSL'e çözülür); yayın doğrulaması
//! Linux yayın işinde koşar, tutarlılık denetimi her platformda.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::path::{Path, PathBuf};
use std::process::Command;

fn depo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("depo kökü")
        .to_path_buf()
}

fn anahtar_alanlari(anahtar: &Path) -> (String, String) {
    let metin = std::fs::read_to_string(anahtar).expect("anahtar okunmalı");
    let alan = |on: &str| {
        metin
            .lines()
            .find_map(|satir| satir.strip_prefix(on))
            .expect("anahtar alanı")
            .to_string()
    };
    (alan("kimlik "), alan("açık "))
}

fn imzala(klasor: &Path, anahtar: &Path) {
    let cikti = Command::new(env!("CARGO_BIN_EXE_surum_artefakti"))
        .args(["imzala", "--anahtar"])
        .arg(anahtar)
        .arg(klasor.join("SHA256SUMS"))
        .output()
        .expect("surum_artefakti çalışmalı");
    assert!(
        cikti.status.success(),
        "{}",
        String::from_utf8_lossy(&cikti.stderr)
    );
    std::fs::write(klasor.join("SHA256SUMS.zee-imza"), cikti.stdout).expect("imza yazılmalı");
}

fn dogrula(klasor: &Path, sabit: &Path) -> (bool, String) {
    let cikti = Command::new("bash")
        .arg(depo().join("scripts/imza-dogrula.sh"))
        .arg(klasor)
        .arg("--anahtar-dosyasi")
        .arg(sabit)
        .output()
        .expect("bash çalışmalı");
    (
        cikti.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&cikti.stdout),
            String::from_utf8_lossy(&cikti.stderr)
        ),
    )
}

fn anahtar_uret(yol: &Path) {
    let cikti = Command::new(env!("CARGO_BIN_EXE_dil"))
        .args(["anahtar", "üret"])
        .arg(yol)
        .output()
        .expect("dil çalışmalı");
    assert!(
        cikti.status.success(),
        "{}",
        String::from_utf8_lossy(&cikti.stderr)
    );
}

#[cfg(unix)]
#[test]
fn resmi_imza_dogrulanir_degisiklik_ve_yabanci_anahtar_reddedilir() {
    let kok_yolu = std::env::temp_dir().join(format!("zee-yayin-imzasi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&kok_yolu);
    std::fs::create_dir_all(&kok_yolu).unwrap();
    struct Temizle(PathBuf);
    impl Drop for Temizle {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _temizle = Temizle(kok_yolu.clone());
    let kok = kok_yolu.as_path();
    let klasor = kok.join("surum");
    std::fs::create_dir(&klasor).unwrap();
    std::fs::write(klasor.join("dil"), b"derleyici").unwrap();
    std::fs::write(klasor.join("dillsp"), b"dil sunucusu").unwrap();
    let sha = |veri: &[u8]| {
        use sha2::{Digest, Sha256};
        Sha256::digest(veri)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let toplam = format!(
        "{}  dil\n{}  dillsp\n",
        sha(b"derleyici"),
        sha(b"dil sunucusu")
    );
    std::fs::write(klasor.join("SHA256SUMS"), &toplam).unwrap();

    let anahtar = kok.join("yayinci.zee-anahtar");
    anahtar_uret(&anahtar);
    let (kimlik, acik) = anahtar_alanlari(&anahtar);
    let sabit = kok.join("yayinci-anahtari.txt");
    std::fs::write(&sabit, format!("# test\nkimlik {kimlik}\nacik {acik}\n")).unwrap();
    imzala(&klasor, &anahtar);
    let (gecti, cikti) = dogrula(&klasor, &sabit);
    assert!(gecti, "geçerli imza reddedildi: {cikti}");
    assert!(cikti.contains(&kimlik));

    std::fs::write(klasor.join("dil"), b"degismis").unwrap();
    let (gecti, cikti) = dogrula(&klasor, &sabit);
    assert!(!gecti && cikti.contains("özeti uyuşmuyor"), "{cikti}");
    std::fs::write(klasor.join("dil"), b"derleyici").unwrap();

    std::fs::write(klasor.join("SHA256SUMS"), format!("{toplam}00  ek\n")).unwrap();
    let (gecti, cikti) = dogrula(&klasor, &sabit);
    assert!(!gecti && cikti.contains("imzası geçersiz"), "{cikti}");
    std::fs::write(klasor.join("SHA256SUMS"), &toplam).unwrap();

    let yabanci = kok.join("yabanci.zee-anahtar");
    anahtar_uret(&yabanci);
    imzala(&klasor, &yabanci);
    let (gecti, cikti) = dogrula(&klasor, &sabit);
    assert!(
        !gecti && cikti.contains("resmî yayıncı anahtarıyla atılmamış"),
        "{cikti}"
    );
}

/// K-540 (AUD-013): tek adımlı doğrulama imzalı özetleri kaynak kimliği, SBOM
/// ve provenance ile bağlar; her kopuk bağ ayrı nedenle reddedilir.
#[cfg(unix)]
#[test]
fn tek_adimli_dogrulama_sbom_ve_provenance_bagini_denetler() {
    let kok = std::env::temp_dir().join(format!("zee-surum-dogrula-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&kok);
    let klasor = kok.join("surum");
    std::fs::create_dir_all(&klasor).unwrap();
    let ozet = |veri: &[u8]| {
        use sha2::{Digest, Sha256};
        Sha256::digest(veri)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let (dil, dillsp) = (ozet(b"derleyici"), ozet(b"dil sunucusu"));
    std::fs::write(klasor.join("dil"), b"derleyici").unwrap();
    std::fs::write(klasor.join("dillsp"), b"dil sunucusu").unwrap();
    std::fs::write(
        klasor.join("SHA256SUMS"),
        format!("{dil}  dil\n{dillsp}  dillsp\n"),
    )
    .unwrap();
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let provenance = |dil: &str, kaynak: &str| {
        serde_json::json!({
            "_type": "https://in-toto.io/Statement/v1",
            "predicateType": "https://slsa.dev/provenance/v1",
            "subject": [
                {"name": "dil", "digest": {"sha256": dil}},
                {"name": "dillsp", "digest": {"sha256": dillsp}}
            ],
            "predicate": {"buildDefinition": {
                "externalParameters": {"gitCommit": kaynak},
                "resolvedDependencies": [{"uri": "git+https://example.invalid/zee", "digest": {"gitCommit": kaynak}}]
            }}
        })
        .to_string()
    };
    let sbom = |dil: &str, kaynak: &str| {
        let kayit = |ad: &str, ozet: &str| {
            serde_json::json!([
                {"type": "software_File", "name": ad,
                 "verifiedUsing": [{"type": "Hash", "algorithm": "sha256", "hashValue": ozet}]},
                {"type": "software_Package", "name": ad, "software_packageVersion": "9.9.9",
                 "software_downloadLocation": format!("git+https://example.invalid/zee@{kaynak}")}
            ])
        };
        let mut cizge = kayit("dil", dil).as_array().unwrap().clone();
        cizge.extend(kayit("dillsp", &dillsp).as_array().unwrap().clone());
        serde_json::json!({"@context": "https://spdx.org/rdf/3.0.1/spdx-context.jsonld", "@graph": cizge})
            .to_string()
    };
    let yaz = |ad: &str, metin: String| std::fs::write(klasor.join(ad), metin).unwrap();
    let temiz = || {
        yaz("GIT_SHA", format!("{sha}\n"));
        yaz("provenance.intoto.json", provenance(&dil, sha));
        yaz("sbom.spdx.json", sbom(&dil, sha));
    };
    let anahtar = kok.join("yayinci.zee-anahtar");
    anahtar_uret(&anahtar);
    let (kimlik, acik) = anahtar_alanlari(&anahtar);
    let sabit = kok.join("yayinci-anahtari.txt");
    std::fs::write(&sabit, format!("# test\nkimlik {kimlik}\nacik {acik}\n")).unwrap();
    imzala(&klasor, &anahtar);
    let dogrula = |ek: &[&str]| {
        let cikti = Command::new("python3")
            .args(["-I", "-B"])
            .arg(depo().join("scripts/surum-dogrula.py"))
            .arg(&klasor)
            .arg("--anahtar-dosyasi")
            .arg(&sabit)
            .args(ek)
            .output()
            .expect("python3 çalışmalı");
        (
            cikti.status.code(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&cikti.stdout),
                String::from_utf8_lossy(&cikti.stderr)
            ),
        )
    };

    temiz();
    let (kod, cikti) = dogrula(&["--beklenen-sha", sha, "--beklenen-surum", "9.9.9"]);
    assert_eq!(kod, Some(0), "{cikti}");
    assert!(
        cikti.contains("SBOM ve provenance imzalı özetlerle tutarlı"),
        "{cikti}"
    );
    assert!(cikti.contains("imza yalnız SHA256SUMS'u kapsar"), "{cikti}");

    let baska = "f".repeat(40);
    let sahte = "0".repeat(64);
    let ek_kaynak = ["--beklenen-sha", baska.as_str()];
    type Bozma<'a> = (&'a str, Box<dyn Fn() + 'a>, &'a [&'a str], &'a str);
    let vakalar: Vec<Bozma> = vec![
        ("beklenen kaynak", Box::new(|| {}), &ek_kaynak, "GIT_SHA"),
        (
            "beklenen sürüm",
            Box::new(|| {}),
            &["--beklenen-surum", "1.0.0"],
            "SBOM sürümü 9.9.9",
        ),
        (
            "değişmiş GIT_SHA",
            Box::new(|| yaz("GIT_SHA", format!("{baska}\n"))),
            &[],
            "provenance kaynak commit'i GIT_SHA ile aynı değil",
        ),
        (
            "provenance başka ikili",
            Box::new(|| yaz("provenance.intoto.json", provenance(&sahte, sha))),
            &[],
            "provenance konuları imzalı SHA256SUMS ile aynı değil",
        ),
        (
            "SBOM başka ikili",
            Box::new(|| yaz("sbom.spdx.json", sbom(&sahte, sha))),
            &[],
            "SBOM'daki dil özeti imzalı özetle aynı değil",
        ),
        (
            "SBOM başka kaynak",
            Box::new(|| yaz("sbom.spdx.json", sbom(&dil, &baska))),
            &[],
            "kaynak konumu GIT_SHA ile bitmiyor",
        ),
        (
            "SBOM yok",
            Box::new(|| std::fs::remove_file(klasor.join("sbom.spdx.json")).unwrap()),
            &[],
            "sbom.spdx.json yok",
        ),
        (
            "bozuk provenance",
            Box::new(|| yaz("provenance.intoto.json", "{".into())),
            &[],
            "geçerli UTF-8 JSON değil",
        ),
    ];
    for (ad, boz, ek, beklenen) in vakalar {
        temiz();
        boz();
        let (kod, cikti) = dogrula(ek);
        assert_eq!(kod, Some(1), "{ad}: {cikti}");
        assert!(
            cikti.contains("RET: ") && cikti.contains(beklenen),
            "{ad}: {cikti}"
        );
        assert!(!cikti.contains("tutarlı."), "{ad}: {cikti}");
    }

    // İmza katmanı önce gelir: değişmiş ikili SBOM'a bakılmadan reddedilir.
    temiz();
    std::fs::write(klasor.join("dil"), b"degismis").unwrap();
    let (kod, cikti) = dogrula(&[]);
    assert_eq!(kod, Some(1), "{cikti}");
    assert!(cikti.contains("özeti uyuşmuyor"), "{cikti}");
    std::fs::remove_dir_all(&kok).unwrap();
}

#[test]
fn sabit_yayinci_anahtari_ve_yayin_akisi_tutarli() {
    let sabit = std::fs::read_to_string(depo().join("docs/yayinci-anahtari-v1.txt")).unwrap();
    let kimlik = sabit
        .lines()
        .find_map(|s| s.strip_prefix("kimlik "))
        .unwrap();
    let acik = sabit.lines().find_map(|s| s.strip_prefix("acik ")).unwrap();
    assert_eq!(acik.len(), 64);
    use sha2::{Digest, Sha256};
    let bayt = (0..32)
        .map(|i| u8::from_str_radix(&acik[i * 2..i * 2 + 2], 16).unwrap())
        .collect::<Vec<_>>();
    let ozet = Sha256::digest(&bayt)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(
        kimlik,
        format!("sha256:{ozet}"),
        "kimlik açık anahtarın SHA-256'sı olmalı"
    );
    let akis = std::fs::read_to_string(depo().join(".github/workflows/surum-adayi.yml")).unwrap();
    assert!(
        akis.contains("bash scripts/imza-dogrula.sh"),
        "yayın imzayı doğrulamalı"
    );
    assert!(
        akis.contains("imzasız; resmî yayın yapılmaz"),
        "imzasız yayın reddedilmeli"
    );
    let (hazirlik, yayin) = akis.split_once("\n  yayinla:\n").unwrap();
    let (uretim, paket) = hazirlik.split_once("\n  paketle:\n").unwrap();
    let yeni_etiket = "    if: github.event_name == 'push' && github.event.created && startsWith(github.ref, 'refs/tags/v')\n";
    assert!(paket.starts_with(yeni_etiket) && yayin.starts_with(yeni_etiket));
    assert!(uretim.contains("scripts/yayin-kabul.py on\n"));
    assert_eq!(uretim.matches("    needs: yetki\n").count(), 3);
    assert!(paket.contains("needs: [yetki, tekrar-uretilebilir-surum, kurulum, bellek]"));
    assert!(yayin.contains("needs: [yetki, paketle]\n    environment: zee-kararli\n"));
    assert_eq!(akis.matches("contents: write").count(), 1);
    assert!(yayin.contains("contents: write"));
    assert!(!akis.contains("gh release"));
    assert!(akis.contains("&& 'zee-yayin'") && akis.contains("cancel-in-progress: false"));
    // K-519: üretimin yinelenip yinelenemeyeceğine iş koşulu değil, deneme geçmişini
    // okuyan `muhur` karar verir; yayın işi kümeyi üreten denemeyi taşır.
    assert!(!akis.contains("github.run_attempt =="));
    assert!(paket.contains("scripts/yayin-kabul.py muhur\n"));
    assert!(paket.contains("      deneme: ${{ github.run_attempt }}\n"));
    assert!(yayin.contains("URETIM_DENEME: ${{ needs.paketle.outputs.deneme }}"));
    // K-521: etiket izni ilk denemenin `yetki` çıktısından taşınır.
    assert!(uretim.contains("      izin: ${{ steps.kontrol.outputs.izin }}\n"));
    assert!(paket.contains("ETIKET_IZNI: ${{ needs.yetki.outputs.izin }}"));
    assert!(yayin.contains("ETIKET_IZNI: ${{ needs.yetki.outputs.izin }}"));
    assert!(uretim.contains("github.ref_type == 'branch' && !inputs.yalniz_koruma"));
    assert_eq!(akis.matches("digest-mismatch: error").count(), 4);
    assert!(yayin.contains("KABUL_SHA: ${{ needs.paketle.outputs.ozet }}"));
    assert!(yayin.contains("KABUL_ID: ${{ needs.paketle.outputs.artefakt }}"));
    for yasak in [
        "cargo ",
        "surum-artefakti.sh",
        "tar -C",
        "ZEE_SURUM_ANAHTARI",
    ] {
        assert!(!yayin.contains(yasak), "yayında yeniden üretim: {yasak}");
    }
    let teslim = std::fs::read_to_string(depo().join(".github/workflows/p29-teslim.yml")).unwrap();
    assert!(teslim.contains("scripts/yayin-kabul.py teslim"));
    assert!(!teslim.contains("contents: write") && !teslim.contains("gh release"));
    // GB-230: koruma uygulamasının yetkisi yalnız dört denetim adımına aittir.
    let (yetki, derleme) = uretim
        .split_once("\n  yetki:\n")
        .unwrap()
        .1
        .split_once("\n  tekrar-uretilebilir-surum:\n")
        .unwrap();
    assert!(yetki
        .lines()
        .any(|s| s.starts_with("    environment:") && s.contains("zee-koruma")));
    let uygulama = "actions/create-github-app-token";
    let uygulama_yok = |is: &str| {
        !is.contains(uygulama) && !is.contains("ZEE_KORUMA_") && !is.contains("steps.koruma")
    };
    assert!(uygulama_yok(derleme) && uygulama_yok(paket) && uygulama_yok(&teslim));
    for is in [yetki, yayin] {
        assert_eq!(is.matches(uygulama).count(), 1);
        assert_eq!(is.matches("ZEE_KORUMA_APP_KEY").count(), 1);
        let adim = is
            .split("\n      - ")
            .find(|s| s.contains(uygulama))
            .unwrap();
        assert!(adim
            .contains("actions/create-github-app-token@f418cff399f7aef4c2f0ad47e25ca7a6abbdd6fc"));
        assert!(adim.lines().any(|s| s.trim() == "id: koruma"));
        let girdiler = adim.split_once("\n        with:\n").unwrap().1;
        let mut alanlar = girdiler
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .collect::<Vec<_>>();
        alanlar.sort_unstable();
        assert_eq!(
            alanlar,
            [
                "client-id: Iv23ligLUxkQSQ1eW8nC",
                "permission-administration: write",
                "private-key: ${{ secrets.ZEE_KORUMA_APP_KEY }}",
                "repositories: zee",
            ]
        );
    }
    assert_eq!(akis.matches("steps.koruma.outputs.token").count(), 4);
    assert_eq!(akis.matches("ZEE_KORUMA_TOKEN").count(), 4);
    let github = "GH_TOKEN: ${{ github.token }}";
    for satir in akis.lines().chain(teslim.lines()).map(str::trim) {
        if satir.starts_with("GH_TOKEN:") {
            assert_eq!(satir, github);
        }
    }
    for (is, komut) in [
        (yetki, "scripts/yayin-koruma.py"),
        (yetki, "scripts/yayin-kabul.py on"),
        (yayin, "scripts/yayin-kabul.py once"),
        (yayin, "scripts/yayin-kabul.py son"),
    ] {
        let adim = is
            .split("\n      - ")
            .find(|s| s.lines().any(|l| l.trim_end().ends_with(komut)))
            .unwrap();
        assert!(adim.contains("ZEE_KORUMA_TOKEN: ${{ steps.koruma.outputs.token }}"));
    }
    for komut in [
        "scripts/yayin-kabul.py hazirla",
        "scripts/yayin-kabul.py tamamla",
    ] {
        let yukle = yayin
            .split("\n      - ")
            .find(|s| s.contains(komut))
            .unwrap();
        assert!(yukle.contains(github) && uygulama_yok(yukle));
        assert!(yukle.contains("KONTROL_ZAMANI:") && yukle.contains("KONTROL:"));
    }
    assert!(
        teslim.contains("digest-mismatch: error") && teslim.contains("cancel-in-progress: false")
    );
    for ad in ["kurulum-tatbikati", "soak"] {
        let yol = format!(".github/workflows/{ad}.yml");
        assert!(akis.contains(&format!("uses: ./{yol}")));
        let alt = std::fs::read_to_string(depo().join(yol)).unwrap();
        assert!(alt.contains("\n  workflow_call:"));
        assert!(uygulama_yok(&alt));
    }
    assert!(akis.contains("actions: read\n    uses: ./.github/workflows/kurulum-tatbikati.yml"));
    let mut kalan = paket;
    for adim in [
        "pattern: calisma-ortami-",
        "scripts/yayin-kumesi.py",
        "for ad in linux-x86_64 macos-arm64 windows-x86_64",
        "bash scripts/imza-dogrula.sh",
        "tar -C",
        "sha256sum zee-*.tar.gz",
        "scripts/yayin-arsivleri.py",
        "scripts/yayin-kabul.py muhur",
        "actions/upload-artifact@",
        "overwrite: false",
    ] {
        kalan = kalan
            .split_once(adim)
            .unwrap_or_else(|| panic!("paketleme adımı eksik ya da sıra yanlış: {adim}"))
            .1;
    }
    let mut kalan = yayin;
    for adim in [
        "scripts/yayin-kabul.py onay",
        "artifact-ids: ${{ needs.paketle.outputs.artefakt }}",
        "artifact-ids: ${{ steps.onay.outputs.rapor_id }}",
        "run-id: ${{ steps.onay.outputs.teslim }}",
        "scripts/yayin-kabul.py once",
        "scripts/yayin-kabul.py hazirla",
        "TASLAK: ${{ steps.hazirla.outputs.taslak }}",
        "scripts/yayin-kabul.py son",
        "TASLAK: ${{ steps.hazirla.outputs.taslak }}",
        "scripts/yayin-kabul.py tamamla",
    ] {
        kalan = kalan
            .split_once(adim)
            .unwrap_or_else(|| panic!("yayın adımı eksik ya da sıra yanlış: {adim}"))
            .1;
    }
    let betik = std::fs::read_to_string(depo().join("scripts/imza-dogrula.sh")).unwrap();
    assert!(
        betik.contains("LibreSSL Ed25519 doğrulamaz") && betik.contains("openssl@3"),
        "macOS LibreSSL araç eksikliği imza reddi gibi raporlanmamalı"
    );
    assert!(
        !betik.contains("xxd"),
        "K-529: doğrulama Bash ve OpenSSL dışında araç istememeli"
    );
}
