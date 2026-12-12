//! K-460 (ADR-189): kripto ailesinin yetkinlik kapısı.

use super::{PolitikaliIo, Yetkinlik};
use crate::yorumlayici::GirdiCikti;

impl<T: GirdiCikti> crate::kripto_ailesi::KriptoIo for PolitikaliIo<T> {
    fn rastgele_baytlar(&mut self, adet: usize) -> Result<String, String> {
        self.gerektir(Yetkinlik::Kriptografi)?;
        self.ic.rastgele_baytlar(adet)
    }

    fn rastgele_sir(&mut self, adet: usize) -> Result<Vec<u8>, String> {
        self.gerektir(Yetkinlik::Kriptografi)?;
        self.ic.rastgele_sir(adet)
    }
}
