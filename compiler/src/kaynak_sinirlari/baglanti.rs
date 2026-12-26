//! Süreç genelindeki inbound ve outbound ağ bağlantısı izinleri.

use super::VARSAYILAN_KAYNAK_SINIRLARI;
use std::sync::atomic::{AtomicUsize, Ordering};

static ACIK_BAGLANTI: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
pub struct BaglantiIzni {
    _ozel: (),
}

pub fn baglanti_izni_al() -> Result<BaglantiIzni, String> {
    let azami = VARSAYILAN_KAYNAK_SINIRLARI.ag_baglantisi();
    ACIK_BAGLANTI
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |acik| {
            (acik < azami).then_some(acik + 1)
        })
        .map(|_| BaglantiIzni { _ozel: () })
        .map_err(|_| format!("süreç {} eşzamanlı ağ bağlantısı sınırına ulaştı", azami))
}

impl Drop for BaglantiIzni {
    fn drop(&mut self) {
        let onceki = ACIK_BAGLANTI.fetch_sub(1, Ordering::AcqRel);
        debug_assert!(onceki > 0, "bağlantı izni sayacı sıfırın altına inemez");
    }
}

mod adres_kumesi;
mod yazma_payi;
pub use adres_kumesi::{adres_kumesi, metin_adres_kumesi};

/// K-430 (ZM-F057): dosyaya alınan blok/literal baytı başına birime eklenen
/// adım. Üretimde saf Zee QP/base64 + UTF-8 çözümü kodlanmış bayt başına en
/// az ~190–220 adım harcadı; 1024 bu yolu ~4,6 kat payla taşır.
const BLOK_BAYTI_ADIMI: usize = 1_024;

impl super::KaynakSinirlari {
    /// K-430: blok baytı başına adım (spec/24, spec/12 §9).
    pub const fn blok_bayti_adimi(self) -> usize {
        BLOK_BAYTI_ADIMI
    }

    /// K-430: blok birimi sonrası taze adım bütçesi; taban + bayt × pay,
    /// blok `bağlantı_blok_sınırı` ile tavanlı, taşma doymalı.
    pub const fn blok_birimi_adimi(self, bayt: u64) -> usize {
        let pay = (bayt as u128).saturating_mul(BLOK_BAYTI_ADIMI as u128);
        let toplam = (self.calistirma_adimi() as u128).saturating_add(pay);
        if toplam > usize::MAX as u128 {
            usize::MAX
        } else {
            toplam as usize
        }
    }
}
