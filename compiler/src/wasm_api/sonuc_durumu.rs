//! Sonuç tamponunun durum kodu ve tanı başlangıcı (K-531).
//!
//! Host hata durumunu sonuç metninin içeriğinden ÇIKARMAZ; bu iki dışa
//! aktarımdan okur. Tampon kaydı `abi` modülündedir.

use super::abi::sonuc_kaydi;

pub const DIL_SONUC_BASARILI: u32 = 0;
pub const DIL_SONUC_TANI: u32 = 1;
pub const DIL_SONUC_SINIR_HATASI: u32 = 2;
pub const DIL_SONUC_ABI_HATASI: u32 = 3;
pub const DIL_SONUC_BILINMIYOR: u32 = u32::MAX;

/// Canlı sonuç tamponunun durumu: `DIL_SONUC_*`. Null, kayıtsız ya da girdi
/// tamponu için `DIL_SONUC_BILINMIYOR` döner.
#[no_mangle]
pub extern "C" fn dil_sonuc_durumu(ptr: *const u8) -> u32 {
    sonuc_kaydi(ptr).map_or(DIL_SONUC_BILINMIYOR, |(durum, _)| durum)
}

/// Sonuç gövdesinde tanının başladığı bayt konumu. Öncesi programın kendi
/// çıktısıdır; tanı yoksa gövde uzunluğuna eşittir. Kayıtsız pointer için 0.
#[no_mangle]
pub extern "C" fn dil_sonuc_tani_baslangici(ptr: *const u8) -> usize {
    sonuc_kaydi(ptr).map_or(0, |(_, tani_baslangici)| tani_baslangici)
}
