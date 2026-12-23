//! K-443: `dil dene <proje>` yalnız girişten ulaşılan birimlerin testlerini
//! koşar. Ulaşılmayan birimde test varsa sonuç sessizce yeşil görünmesin.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

/// Projede test taşıyan ama yüklenmeyen kaynakları stderr'e yazar ve koşulmayan
/// test sayısını döndürür. Varsayılan kipte çıkış kodu değişmez: ulaşılmayan
/// dosya örnek ya da ayrı program da olabilir.
pub(super) fn uyar(kok: &Path, yuklenenler: &BTreeSet<PathBuf>) -> usize {
    const GOSTERILEN: usize = 10;
    let bulunan = bul(kok, yuklenenler);
    let toplam: usize = bulunan.iter().map(|(_, adet)| adet).sum();
    if toplam == 0 {
        return 0;
    }
    let mut dosyalar: Vec<String> = bulunan
        .iter()
        .take(GOSTERILEN)
        .map(|(yol, adet)| format!("{} ({adet})", yol.display()))
        .collect();
    if bulunan.len() > GOSTERILEN {
        dosyalar.push(format!("{} dosya daha", bulunan.len() - GOSTERILEN));
    }
    eprintln!(
        "UYARI: giriş kaynağının kullanmadığı dosyalardaki {toplam} test koşulmadı: {}. \
         Girişte birimi kullan ya da `dil dene <dosya>` ile ayrıca koş.",
        dosyalar.join(", ")
    );
    toplam
}

/// K-532: sıkı kip süreç başına bir kez, seçenekler ayıklanırken belirlenir.
static SIKI_KIP: AtomicBool = AtomicBool::new(false);

/// K-532: `dil dene --sıkı` seçeneğini komuttan hemen sonra arar ve ayıklar.
/// Başka komutta dokunmaz.
pub(super) fn siki_kipi_ayikla(argumanlar: &mut Vec<String>) {
    let dene = argumanlar.first().is_some_and(|komut| komut == "dene");
    let secenek = matches!(
        argumanlar.get(1).map(String::as_str),
        Some("--sıkı" | "--siki")
    );
    if dene && secenek {
        argumanlar.remove(1);
        SIKI_KIP.store(true, Ordering::Relaxed);
    }
}

/// K-532: sıkı kipte hiç test koşmadıysa ya da projede koşulmayan test
/// kaldıysa koşu başarısızdır. Varsayılan kipte sonuç değişmez (K-443).
pub(super) fn siki_sonuc(kosulan: usize, kosulmayan: usize, basarili: bool) -> ExitCode {
    let siki = SIKI_KIP.load(Ordering::Relaxed);
    if siki && kosulan == 0 {
        eprintln!("SIKI KİP: koşulan test yok; koşu başarısız sayıldı.");
    } else if siki && basarili && kosulmayan > 0 {
        eprintln!("SIKI KİP: {kosulmayan} test koşulmadı; koşu başarısız sayıldı.");
    } else if basarili {
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}

fn bul(kok: &Path, yuklenenler: &BTreeSet<PathBuf>) -> Vec<(PathBuf, usize)> {
    let mut yollar = Vec::new();
    // Uyarı yardımcıdır; okunamayan klasör test sonucunu değiştirmez.
    if super::dil_dosyalarini_topla(kok, &mut yollar).is_err() {
        return Vec::new();
    }
    yollar
        .into_iter()
        .filter(|yol| !ic_projede(kok, yol))
        .filter(|yol| std::fs::canonicalize(yol).is_ok_and(|k| !yuklenenler.contains(&k)))
        .filter_map(|yol| {
            let kaynak = dil::kaynak_sinirlari::kaynak_dosyasi_oku(&yol).ok()?;
            let adet = kaynak.lines().filter(|s| s.starts_with("test \"")).count();
            let goreli = yol.strip_prefix(kok).unwrap_or(&yol).to_path_buf();
            (adet > 0).then_some((goreli, adet))
        })
        .collect()
}

/// Alt klasördeki ayrı proje kendi `dil dene` koşusunun işidir.
fn ic_projede(kok: &Path, yol: &Path) -> bool {
    yol.ancestors()
        .skip(1)
        .take_while(|klasor| *klasor != kok)
        .any(|klasor| klasor.join("proje.dil").is_file())
}
