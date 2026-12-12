//! K-460 (RFC-0051 Dilim A): kriptografik rastgele bayt. Kaynak yalnız
//! işletim sisteminin üretecidir; üreteç yanıt vermezse hata döner, zayıf
//! kaynağa düşülmez.

/// Tek çağrıda istenebilecek en çok bayt.
pub const RASTGELE_BAYT_AZAMI: usize = 65_536;

/// `adet` rastgele baytın küçük harfli onaltılık yazımı (IO izi biçimi).
#[cfg(not(target_arch = "wasm32"))]
pub fn rastgele_baytlar(adet: usize) -> Result<String, String> {
    if !(1..=RASTGELE_BAYT_AZAMI).contains(&adet) {
        return Err("rastgele bayt sayısı 1 ile 65536 arasında olmalı".into());
    }
    Ok(crate::kodlama::onaltilik_kodla(&rastgele_ham(adet)?))
}

/// `adet` ham rastgele bayt (sır değeri için; onaltılık ara metin yok).
#[cfg(not(target_arch = "wasm32"))]
pub fn rastgele_ham(adet: usize) -> Result<Vec<u8>, String> {
    if !(1..=RASTGELE_BAYT_AZAMI).contains(&adet) {
        return Err("rastgele bayt sayısı 1 ile 65536 arasında olmalı".into());
    }
    let mut baytlar = vec![0u8; adet];
    getrandom::fill(&mut baytlar)
        .map_err(|hata| format!("işletim sistemi güvenli rastgelelik vermedi: {hata}"))?;
    Ok(baytlar)
}

/// Hermetik `zee-io-1` profili: sayaçtan SHA-256 ile türetilen deterministik
/// baytlar. Yalnız sınama ve yeniden oynatma içindir; gizlilik sağlamaz.
pub(crate) fn hermetik_baytlar(sira: u64, adet: usize) -> String {
    crate::kodlama::onaltilik_kodla(&hermetik_ham(sira, adet))
}

/// Hermetik baytların ham biçimi (sır değeri ve iz yeniden oynatması için).
pub(crate) fn hermetik_ham(sira: u64, adet: usize) -> Vec<u8> {
    let mut baytlar = Vec::with_capacity(adet);
    let mut blok = 0u64;
    while baytlar.len() < adet {
        let mut girdi = Vec::with_capacity(33);
        girdi.extend_from_slice(b"zee-io-1-rastgele");
        girdi.extend_from_slice(&sira.to_be_bytes());
        girdi.extend_from_slice(&blok.to_be_bytes());
        baytlar.extend_from_slice(&super::sha256(&girdi));
        blok += 1;
    }
    baytlar.truncate(adet);
    baytlar
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn hermetik_baytlar_deterministik_ve_siraya_baglidir() {
        assert_eq!(hermetik_baytlar(1, 32), hermetik_baytlar(1, 32));
        assert_ne!(hermetik_baytlar(1, 32), hermetik_baytlar(2, 32));
        assert_eq!(hermetik_baytlar(1, 70).len(), 140);
        assert!(hermetik_baytlar(1, 70).starts_with(&hermetik_baytlar(1, 32)));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn isletim_sistemi_ureteci_boyu_ve_siniri_korur() {
        let ilk = rastgele_baytlar(32).unwrap();
        assert_eq!(ilk.len(), 64);
        assert_ne!(
            ilk,
            rastgele_baytlar(32).unwrap(),
            "iki 256 bit değer eşit olamaz"
        );
        assert!(rastgele_baytlar(0).is_err());
        assert!(rastgele_baytlar(RASTGELE_BAYT_AZAMI + 1).is_err());
        assert_eq!(
            rastgele_baytlar(RASTGELE_BAYT_AZAMI).unwrap().len(),
            131_072
        );
    }
}
