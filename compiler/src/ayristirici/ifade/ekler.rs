//! Yapısal ek yardımcıları: tamlayan ekleri ve yalın ad.

/// Tamlayan (genitif) ayrık ekleri: "10 un", "3 ün".
pub(in crate::ayristirici) const TAMLAYAN_EKLER: [&str; 8] =
    ["nın", "nin", "nun", "nün", "ın", "in", "un", "ün"];

/// Kelime tamlayan (genitif) ekiyle mi bitiyor? ("ayşenin", "öğrencinin")
pub(in crate::ayristirici) fn tamlayan_ekli(kelime: &str) -> bool {
    TAMLAYAN_EKLER.iter().any(|ek| kelime.ends_with(ek)) && kelime.chars().count() > 3
}

/// Belirtme eki almış adı yalın hale getirir ("sayıları"→"sayılar", "adı"→"ad").
/// Tanım anında kapsam olmadığı için yapısaldır: yalnız ek atılır, ünsüz
/// yumuşaması geri çevrilmez ("sonucu"→"sonuc"); çözümleyicinin aday üretimi
/// iki yönü de denediğinden gövde içi başvurular tutarlı çözülür.
pub(in crate::ayristirici) fn yalin_ad(ekli: &str) -> String {
    for ek in ["yı", "yi", "yu", "yü", "ı", "i", "u", "ü"] {
        if let Some(kok) = ekli.strip_suffix(ek) {
            let harfler: Vec<char> = kok.chars().collect();
            if harfler.len() >= 2 {
                // Ünsüz ikizleşmesi geri çevrimi (K-049): "üssü al" → üs,
                // "affı al" → af. (Belirtme ekiyle ikiz açığa çıkar.)
                let n = harfler.len();
                let unlu = |k: char| "aeıioöuüAEIİOÖUÜ".contains(k);
                if n >= 3 && harfler[n - 1] == harfler[n - 2] && !unlu(harfler[n - 1]) {
                    return harfler[..n - 1].iter().collect();
                }
                return kok.to_string();
            }
        }
    }
    ekli.to_string()
}
