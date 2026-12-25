//! K-448 (RFC-0049): URL sorgu/yol bileşeni yüzde kodlaması.

/// RFC 3986 §2.3: ayrılmamış karakterler dışındaki her UTF-8 baytı `%XX`.
pub fn url_bileseni_kodla(metin: &str) -> String {
    const ONALTILIK: &[u8; 16] = b"0123456789ABCDEF";
    let mut sonuc = String::with_capacity(url_bileseni_boyu(metin));
    for bayt in metin.bytes() {
        if url_ayrilmamis(bayt) {
            sonuc.push(char::from(bayt));
        } else {
            sonuc.push('%');
            sonuc.push(char::from(ONALTILIK[usize::from(bayt >> 4)]));
            sonuc.push(char::from(ONALTILIK[usize::from(bayt & 15)]));
        }
    }
    sonuc
}

pub fn url_bileseni_boyu(metin: &str) -> usize {
    metin
        .bytes()
        .map(|b| if url_ayrilmamis(b) { 1 } else { 3 })
        .sum()
}

/// spec/26: bu önekle başlayan alan adlarını yalnız çalışma zamanı yazar.
pub const AYRILMIS_ALAN_ONEKI: &str = "yukleme_";

/// Çözülmüş alan adı ayrılmış önekle mi başlıyor.
pub fn ayrilmis_alan_adi(ad: &str) -> bool {
    ad.starts_with(AYRILMIS_ALAN_ONEKI)
}

fn url_ayrilmamis(bayt: u8) -> bool {
    bayt.is_ascii_alphanumeric() || matches!(bayt, b'-' | b'.' | b'_' | b'~')
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn url_bileseni_rfc3986_ayrilmamis_kumesini_korur() {
        for (girdi, beklenen) in [
            ("A&B Ş/1", "A%26B%20%C5%9E%2F1"),
            ("+", "%2B"),
            ("", ""),
            ("😀", "%F0%9F%98%80"),
            ("aZ09-._~", "aZ09-._~"),
            ("%20\r\n", "%2520%0D%0A"),
        ] {
            assert_eq!(url_bileseni_kodla(girdi), beklenen);
            assert_eq!(url_bileseni_boyu(girdi), beklenen.len());
        }
    }
}
