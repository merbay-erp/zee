//! K-443: `dil dene <proje>` yalnız girişten ulaşılan birimlerin testlerini
//! koşar. Ulaşılmayan birimde test varsa sonuç sessizce yeşil görünmesin.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Projede test taşıyan ama yüklenmeyen kaynakları stderr'e yazar. Çıkış kodu
/// değişmez: ulaşılmayan dosya örnek ya da ayrı program da olabilir.
pub(super) fn uyar(kok: &Path, yuklenenler: &BTreeSet<PathBuf>) {
    const GOSTERILEN: usize = 10;
    let bulunan = bul(kok, yuklenenler);
    let toplam: usize = bulunan.iter().map(|(_, adet)| adet).sum();
    if toplam == 0 {
        return;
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
