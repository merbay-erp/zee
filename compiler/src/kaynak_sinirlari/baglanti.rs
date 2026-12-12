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

/// K-430 (ZM-F057): dosyaya alınan blok/literal baytı başına birime eklenen
/// adım. Üretimde saf Zee QP/base64 + UTF-8 çözümü kodlanmış bayt başına en
/// az ~190–220 adım harcadı; 1024 bu yolu ~4,6 kat payla taşır.
const BLOK_BAYTI_ADIMI: usize = 1_024;

/// K-471 (ürün H, ZM-AUD-16): bağlantıya başarıyla yazılan bayt başına birime
/// geri verilen adım. Ürünün başlık yanıtı ileti başına ~57 adım harcayıp
/// yüzlerce bayt yazar (bayt başına 1 adımın altında); 8 bu yolu payla taşır.
const YAZMA_BAYTI_ADIMI: usize = 8;

impl super::KaynakSinirlari {
    /// K-471: yazılan bayt başına geri verilen adım (spec/24, spec/12 §9).
    pub const fn yazma_bayti_adimi(self) -> usize {
        YAZMA_BAYTI_ADIMI
    }

    /// K-471: `bayt` bayt başarıyla yazıldıktan sonraki adım bütçesi. Pay
    /// `kalan`a eklenir ama birim tabanını aşamaz; taban üstündeki blok
    /// bütçesi (K-430) küçülmez.
    pub const fn yazma_sonrasi_adim(self, kalan: usize, bayt: u64) -> usize {
        let taban = self.calistirma_adimi();
        if kalan >= taban {
            return kalan;
        }
        let pay = (bayt as u128).saturating_mul(YAZMA_BAYTI_ADIMI as u128);
        let toplam = (kalan as u128).saturating_add(pay);
        if toplam > taban as u128 {
            taban
        } else {
            toplam as usize
        }
    }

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
