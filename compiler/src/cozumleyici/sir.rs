//! K-460 (RFC-0051 Dilim A): sır değerinin derleme zamanı sınırı. Sır
//! yazılamaz, metne katılamaz ve dosyaya gidemez; içeriğe tek çıkış
//! `ifşa edilmiş baytları` özelliğidir. Çalışma zamanı ayrıca değer metnini
//! `<sır>` olarak verir: bu tanı atlansa bile içerik metne çıkmaz.

use super::*;

pub(super) fn metne_katilamaz(tur: Tur, satir: usize) -> Result<(), Tani> {
    if tur != Tur::Sir {
        return Ok(());
    }
    Err(Tani::yeni(
        "T071",
        "Sır yazılamaz, metne katılamaz ve dosyaya gidemez.".into(),
        satir,
        1,
        1,
    )
    .onerili(
        "İçerik gerçekten dışarı çıkacaksa bunu açıkça yaz: `anahtarın ifşa edilmiş baytları`."
            .into(),
    ))
}
