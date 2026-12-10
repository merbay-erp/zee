//! Posta ailesinin IO izi: kaydetme ve yeniden oynatma (K-444). Olay adları ve
//! sırası ailenin ayrılmasından önceki biçimle aynıdır.

use super::*;
use crate::posta_ailesi::{MimeGonderim, PostaIo};

impl<T: GirdiCikti> PostaIo for IzKaydedenIo<T> {
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        let sonuc = self.ic.kurumsal_alan(ad);
        self.kaydet(dns::KURUMSAL_ALAN, vec![ad.into()], metin_sonuc_yaz(&sonuc));
        sonuc
    }

    fn eposta_gonder(
        &mut self,
        b: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        k181::kaydet_eposta_gonder(self, b, alici, konu, govde, zaman_asimi_ms)
    }

    fn eposta_mime_gonder(
        &mut self,
        _b: Option<&str>,
        _a: &str,
        _k: &str,
        _g: &str,
        _s: &MimeGonderim<'_>,
    ) -> Result<i64, String> {
        self.hata = Some("MIME e-posta IO iz kaydında kapalı".into());
        Err("MIME e-posta IO iz kaydında kapalı".into())
    }

    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        let sonuc = self.ic.dosya_dkim_govde_ozeti(yol, bas, kip);
        self.kaydet(
            dns::DOSYA_GOVDE_OZETI,
            vec![yol.into(), bas.to_string(), kip.into()],
            metin_sonuc_yaz(&sonuc),
        );
        sonuc
    }

    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        let sonuc = self.ic.dkim_imzala(anahtar, algoritma, veri);
        let argumanlar = dns::dkim_argumanlari(anahtar, algoritma, veri);
        self.kaydet(dns::DKIM_IMZALA, argumanlar, metin_sonuc_yaz(&sonuc));
        sonuc
    }
}

impl PostaIo for IzYenidenOynatici {
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        let sonuc = self.siradaki(dns::KURUMSAL_ALAN, vec![ad.into()]);
        self.metin_sonuc(dns::KURUMSAL_ALAN, sonuc)
    }

    fn eposta_gonder(
        &mut self,
        b: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        _zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        k181::oynat_eposta_gonder(self, b, alici, konu, govde)
    }

    fn eposta_mime_gonder(
        &mut self,
        _b: Option<&str>,
        _a: &str,
        _k: &str,
        _g: &str,
        _s: &MimeGonderim<'_>,
    ) -> Result<i64, String> {
        self.hata_yaz("MIME e-posta IO yeniden oynatımında kapalı".into());
        Err("MIME e-posta IO yeniden oynatımında kapalı".into())
    }

    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        let argumanlar = vec![yol.into(), bas.to_string(), kip.into()];
        let sonuc = self.siradaki(dns::DOSYA_GOVDE_OZETI, argumanlar);
        self.metin_sonuc(dns::DOSYA_GOVDE_OZETI, sonuc)
    }

    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        let argumanlar = dns::dkim_argumanlari(anahtar, algoritma, veri);
        let sonuc = self.siradaki(dns::DKIM_IMZALA, argumanlar);
        self.metin_sonuc(dns::DKIM_IMZALA, sonuc)
    }
}
