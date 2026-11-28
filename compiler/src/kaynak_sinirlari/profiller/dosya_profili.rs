//! Kalıcı dosya ve ham kopya sınırları.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KaliciDosyaSinirlari {
    pub(in crate::kaynak_sinirlari) kilit_bekleme_ms: u64,
    pub(in crate::kaynak_sinirlari) kilit_yeniden_dene_ms: u64,
}

impl KaliciDosyaSinirlari {
    /// Ham veri dosyası kopyasının üst sınırı (bayt).
    pub(crate) const HAM_KOPYA_TAVANI: u64 = 32 * 1024 * 1024;

    pub const fn kilit_bekleme_ms(self) -> u64 {
        self.kilit_bekleme_ms
    }

    pub const fn kilit_yeniden_dene_ms(self) -> u64 {
        self.kilit_yeniden_dene_ms
    }
}
