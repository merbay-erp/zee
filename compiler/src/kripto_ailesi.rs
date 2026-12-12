//! K-460 (ADR-189): kripto ilkellerinin dış dünyaya dokunan arayüzü. Yeni
//! kripto IO işlevi `GirdiCikti`ya değil `KriptoIo`ya girer (ADR-183 kuralı).
//! Saf ilkeller (özet, karşılaştırma) IO değildir ve burada yer almaz.

/// Tek çağrıda istenebilecek en çok rastgele bayt.
pub use crate::guvenlik::RASTGELE_BAYT_AZAMI;

/// Programın kriptografik rastgelelik kaynağı. Desteklemeyen adaptör
/// (ör. playground) varsayılan reddi kullanır.
pub trait KriptoIo {
    /// İşletim sisteminin kriptografik üretecinden `adet` bayt; küçük harfli
    /// onaltılık döner (IO izi codec'iyle aynı biçim).
    fn rastgele_baytlar(&mut self, _adet: usize) -> Result<String, String> {
        Err("IO adaptörü rastgele bayt üretmiyor".into())
    }

    /// Anahtar malzemesi için `adet` ham bayt. Onaltılık ara metin üretilmez
    /// ve IO izi içeriği yazmaz; çağıran tamponu sır değerine sahiplendirir.
    fn rastgele_sir(&mut self, _adet: usize) -> Result<Vec<u8>, String> {
        Err("IO adaptörü rastgele sır üretmiyor".into())
    }
}
