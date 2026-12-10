//! Hermetik adaptörün posta ailesi (K-444): bellek kutusu, son ek listesi ve
//! test DKIM anahtarları. MIME gönderimi desteklenmez.

use super::ToplayanIo;
use crate::posta_ailesi::{self, PostaIo};

impl PostaIo for ToplayanIo {
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        self.kamu_son_ekleri
            .as_ref()
            .map(|liste| liste.kurumsal_alan(ad))
            .ok_or_else(|| "proje `kamu_son_ekleri` bildirmiyor".into())
    }

    fn eposta_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        _zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        if let Some(url) = baglanti {
            posta_ailesi::EpostaAyari::ayristir(url)?;
        }
        if !posta_ailesi::adres_gecerli(alici) {
            return Err("alıcı e-posta adresi geçersiz".into());
        }
        self.eposta_kutusu
            .push((alici.to_string(), konu.to_string(), govde.to_string()));
        Ok(1)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        let kip = posta_ailesi::GovdeKipi::ayristir(kip)
            .ok_or_else(|| "aralık: gövde kipi simple ya da relaxed olmalı".to_string())?;
        let baytlar = match self.ikili_dosyalar.get(yol) {
            Some(baytlar) => baytlar.as_slice(),
            None => self
                .dosyalar
                .get(yol)
                .map(String::as_bytes)
                .ok_or_else(|| format!("\"{yol}\" dosyası bulunamadı"))?,
        };
        let mut govde = usize::try_from(bas)
            .ok()
            .and_then(|bas| baytlar.get(bas..))
            .ok_or_else(|| {
                format!(
                    "aralık: gövde başı {bas} dosya boyunun ({}) dışında",
                    baytlar.len()
                )
            })?;
        posta_ailesi::govde_ozetini_akit(&mut govde, kip, yol)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        let depo = self
            .dkim_anahtarlari
            .as_ref()
            .ok_or_else(|| "anahtar_bilinmiyor".to_string())?;
        depo.imzala(anahtar, algoritma, veri)
            .map_err(|hata| hata.turu().to_string())
    }
}
