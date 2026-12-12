//! K-471: bağlantıya yazılan baytın adım bütçesine verdiği pay (spec/24).

/// K-471 (ürün H, ZM-AUD-16): bağlantıya başarıyla yazılan bayt başına birime
/// geri verilen adım. Ürünün başlık yanıtı ileti başına ~57 adım harcayıp
/// yüzlerce bayt yazar (bayt başına 1 adımın altında); 8 bu yolu payla taşır.
const YAZMA_BAYTI_ADIMI: usize = 8;

impl super::super::KaynakSinirlari {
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
}
