//! K-460 (ADR-189): kripto ailesinin IO izi; kaydetme ve yeniden oynatma.

use super::*;

impl<T: GirdiCikti> crate::kripto_ailesi::KriptoIo for IzKaydedenIo<T> {
    fn rastgele_baytlar(&mut self, adet: usize) -> Result<String, String> {
        let sonuc = self.ic.rastgele_baytlar(adet);
        self.kaydet(
            "rastgele_baytlar",
            vec![adet.to_string()],
            metin_sonuc_yaz(&sonuc),
        );
        sonuc
    }
}

impl crate::kripto_ailesi::KriptoIo for IzYenidenOynatici {
    fn rastgele_baytlar(&mut self, adet: usize) -> Result<String, String> {
        let sonuc = self.siradaki("rastgele_baytlar", vec![adet.to_string()]);
        self.metin_sonuc("rastgele_baytlar", sonuc)
    }
}
