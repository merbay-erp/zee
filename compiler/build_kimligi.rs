// K-534: `build.rs` ve `build_kimligi_testi` bu dosyayı `include!` ile paylaşır.

/// Çalışma ağacı durumu yalnız okunmuş ve boşsa temizdir. Durum okunamıyorsa
/// (`git` ya da depo yok) kaynak doğrulanmamıştır ve temiz sayılmaz.
fn kaynak_kirli_mi(durum: Option<&str>) -> bool {
    durum != Some("")
}
