//! K-390 kurumsal alan, K-397 DKIM ve K-210 e-posta kapıları: posta ailesini
//! aynı politika ile açar (K-444).

use super::{PolitikaliIo, Yetkinlik};
use crate::posta_ailesi::{MimeGonderim, PostaIo};
use crate::yorumlayici::GirdiCikti;

impl<T: GirdiCikti> PostaIo for PolitikaliIo<T> {
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        self.gerektir(Yetkinlik::Dns)?;
        self.ic.kurumsal_alan(ad)
    }

    fn eposta_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        self.politika.gerektir(Yetkinlik::Ag)?;
        self.ic
            .eposta_gonder(baglanti, alici, konu, govde, zaman_asimi_ms)
    }

    fn eposta_mime_gonder(
        &mut self,
        b: Option<&str>,
        a: &str,
        k: &str,
        g: &str,
        s: &MimeGonderim<'_>,
    ) -> Result<i64, String> {
        self.politika.gerektir(Yetkinlik::Ag)?;
        for yol in s.ekler {
            self.dosya_yolunu_denetle(yol, Yetkinlik::DosyaOkuma)?;
        }
        self.ic.eposta_mime_gonder(b, a, k, g, s)
    }

    /// K-397 B3: dosya gövde özeti `kriptografi` + dosyayı okuma ister.
    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        self.politika.gerektir(Yetkinlik::Kriptografi)?;
        self.dosya_yolunu_denetle(yol, Yetkinlik::DosyaOkuma)?;
        self.ic.dosya_dkim_govde_ozeti(yol, bas, kip)
    }

    /// K-397 B3: DKIM imzası `kriptografi` ister (anahtar bildirimi adaptörde).
    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        self.politika.gerektir(Yetkinlik::Kriptografi)?;
        self.ic.dkim_imzala(anahtar, algoritma, veri)
    }
}
