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

    fn rastgele_sir(&mut self, adet: usize) -> Result<Vec<u8>, String> {
        let sonuc = self.ic.rastgele_sir(adet);
        // İçerik ize yazılmaz: yalnız boy ve başarı durumu.
        let durum = sonuc.as_ref().map(|_| ()).map_err(Clone::clone);
        self.kaydet(
            "rastgele_sir",
            vec![adet.to_string()],
            birim_sonuc_yaz(&durum),
        );
        sonuc
    }
}

impl crate::kripto_ailesi::KriptoIo for IzYenidenOynatici {
    fn rastgele_baytlar(&mut self, adet: usize) -> Result<String, String> {
        let sonuc = self.siradaki("rastgele_baytlar", vec![adet.to_string()]);
        self.metin_sonuc("rastgele_baytlar", sonuc)
    }

    fn rastgele_sir(&mut self, adet: usize) -> Result<Vec<u8>, String> {
        let sonuc = self.siradaki("rastgele_sir", vec![adet.to_string()]);
        self.birim_sonuc("rastgele_sir", sonuc)?;
        // İz sırrın içeriğini taşımaz; kayıtlı koşunun değeri yeniden üretilemez.
        Err("iz sır içeriği taşımaz; rastgele sır üreten koşu izden yeniden oynatılamaz".into())
    }
}
