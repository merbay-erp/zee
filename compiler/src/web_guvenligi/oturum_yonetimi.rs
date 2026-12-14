use super::*;

pub fn oturum_satiri(bilgi: OturumBilgisi) -> Vec<(String, String)> {
    vec![
        ("kimlik".into(), bilgi.kimlik),
        ("kullanıcı".into(), bilgi.kullanici),
        ("rol".into(), bilgi.rol),
        ("oluşturulma_ms".into(), bilgi.olusturma_ms.to_string()),
        ("son_erişim_ms".into(), bilgi.son_erisim_ms.to_string()),
        (
            "son_geçerlilik_ms".into(),
            bilgi.son_gecerlilik_ms.to_string(),
        ),
    ]
}

impl WebGuvenligi {
    pub fn oturum_bilgisi(&self, an_ms: i64) -> Option<OturumBilgisi> {
        let oturum = self.gecerli_oturum(an_ms)?;
        Some(OturumBilgisi {
            kimlik: self.gelen_anahtar.clone()?,
            kullanici: oturum.kullanici.clone()?,
            rol: oturum.rol.clone()?,
            olusturma_ms: oturum.olusturma_ms,
            son_erisim_ms: oturum.son_erisim_ms,
            son_gecerlilik_ms: oturum.son_gecerlilik_ms,
        })
    }

    pub fn kullanici_oturumlarini_listele(
        &self,
        kullanici: &str,
        an_ms: i64,
    ) -> Result<Vec<OturumBilgisi>, String> {
        self.depo.guncelle(|durum| {
            let mut gorunum = durum.clone();
            self.bekleyen.silinecekleri_cikar(&mut gorunum);
            for (anahtar, oturum) in &self.bekleyen.eklenecekler {
                gorunum.oturumlar.insert(anahtar.clone(), oturum.clone());
            }
            let mut sonuc = gorunum
                .oturumlar
                .into_iter()
                .filter_map(|(kimlik, oturum)| {
                    if oturum.son_gecerlilik_ms <= an_ms
                        || oturum.kullanici.as_deref() != Some(kullanici)
                    {
                        return None;
                    }
                    Some(OturumBilgisi {
                        kimlik,
                        kullanici: oturum.kullanici?,
                        rol: oturum.rol?,
                        olusturma_ms: oturum.olusturma_ms,
                        son_erisim_ms: oturum.son_erisim_ms,
                        son_gecerlilik_ms: oturum.son_gecerlilik_ms,
                    })
                })
                .collect::<Vec<_>>();
            sonuc.sort_by_key(|bilgi| (bilgi.olusturma_ms, bilgi.kimlik.clone()));
            Ok(sonuc)
        })
    }

    /// Sonuçla birlikte yanıt çerezinin silineceğini bildirir.
    pub fn oturum_iptal_et(
        &mut self,
        hedef: OturumIptali<'_>,
        an_ms: i64,
    ) -> Result<(i64, bool), String> {
        let mevcut = self.oturum_bilgisi(an_ms);
        match hedef {
            OturumIptali::Kimlik(kimlik) => {
                let adet = self.oturum_kimligini_iptal_et(kimlik)?;
                Ok((
                    adet,
                    adet == 1 && mevcut.is_some_and(|o| o.kimlik == kimlik),
                ))
            }
            OturumIptali::Kullanici(kullanici) => {
                let sonuc = self.kullanici_oturumlarini_iptal_et(kullanici)?;
                Ok((sonuc, mevcut.is_some_and(|o| o.kullanici == kullanici)))
            }
        }
    }

    pub fn oturum_kimligini_iptal_et(&mut self, kimlik: &str) -> Result<i64, String> {
        if kimlik.len() != 64
            || !kimlik
                .bytes()
                .all(|bayt| bayt.is_ascii_digit() || (b'a'..=b'f').contains(&bayt))
        {
            return Err("web oturum kimliği 64 haneli küçük harfli SHA-256 olmalı".into());
        }
        let bekleyende = self
            .bekleyen
            .eklenecekler
            .iter()
            .any(|(aday, _)| aday == kimlik);
        let depoda = self.depo.guncelle(|durum| {
            Ok(durum
                .oturumlar
                .get(kimlik)
                .is_some_and(|o| !self.bekleyen.iptal_mi(o)))
        })?;
        if !bekleyende && !depoda {
            return Ok(0);
        }
        self.bekleyen
            .eklenecekler
            .retain(|(aday, _)| aday != kimlik);
        if depoda {
            self.bekleyen.silinecekler.insert(kimlik.to_string());
        }
        if self.gelen_anahtar.as_deref() == Some(kimlik) {
            self.gelen_oturum = None;
            self.kayar_cerez_omru = None;
        }
        Ok(1)
    }
}

impl super::WebGuvenligi {
    /// The same request identity as rate limiting, supplied by the trusted host.
    pub fn istemci_adresi(&self) -> &str {
        self.istemci_kimligi.as_deref().unwrap_or("")
    }
}
