//! K-404. İstek başındaki ortak sıra, hangi kullanıcının giriş yapacağı
//! bilinmeden önce alınır. Sadece parola sıfırlaması bu sınırı ilerletir.
use super::{anahtar, DepoDurumu, Oturum, AZAMI_OTURUM_SAYISI};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(target_arch = "wasm32"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub(super) struct Nesiller {
    // En eski kaydı atmak eski bir girişi yeniden geçerli yapmamalı.
    taban: u64,
    pub(super) son: BTreeMap<String, u64>,
}

pub(super) struct GeriAlma {
    onceki_taban: u64,
    taban: u64,
    // Değişen ve kapasite yüzünden çıkarılan anahtarların kesin farkı.
    fark: Vec<(String, Option<u64>, Option<u64>)>,
}

impl Nesiller {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn gecerli(&self, sira: u64) -> bool {
        !self.son.is_empty()
            && self.son.len() <= AZAMI_OTURUM_SAYISI
            && self.son.values().all(|&an| an > self.taban && an <= sira)
    }

    fn denetle(&self, kullanici: &str, baslangic: u64) -> Result<(), String> {
        if self.taban > baslangic
            || self
                .son
                .get(&anahtar(kullanici))
                .is_some_and(|&an| an > baslangic)
        {
            return Err("web oturum nesli istek sırasında değişti".into());
        }
        Ok(())
    }

    fn ilerlet(&mut self, hedefler: &BTreeSet<String>, sira: u64) -> GeriAlma {
        let onceki_taban = self.taban;
        let mut fark = Vec::with_capacity(hedefler.len());
        for kullanici in hedefler {
            let kimlik = anahtar(kullanici);
            let onceki = self.son.insert(kimlik.clone(), sira);
            fark.push((kimlik, onceki, Some(sira)));
        }
        if self.son.len() > AZAMI_OTURUM_SAYISI {
            let fazlalik = self.son.len() - AZAMI_OTURUM_SAYISI;
            let mut sirali = self
                .son
                .iter()
                .map(|(k, &s)| (s, k.clone()))
                .collect::<Vec<_>>();
            sirali.sort_unstable();
            // Tek commit'teki eş sıraları ayırma. Böylece her tahliye
            // tabanı kesin ilerletir ve eski bir geri alma onu ezemez.
            self.taban = sirali[fazlalik - 1].0;
            for (an, kimlik) in sirali.into_iter().take_while(|(s, _)| *s <= self.taban) {
                self.son.remove(&kimlik);
                fark.push((kimlik, Some(an), None));
            }
        }
        GeriAlma {
            onceki_taban,
            taban: self.taban,
            fark,
        }
    }
}

impl DepoDurumu {
    pub(super) fn nesli_denetle(&self, kullanici: &str, baslangic: u64) -> Result<(), String> {
        if let Some(nesiller) = &self.nesiller {
            nesiller.denetle(kullanici, baslangic)?;
        }
        Ok(())
    }

    pub(super) fn nesilleri_ilerlet(
        &mut self,
        hedefler: &BTreeSet<String>,
    ) -> Result<Option<GeriAlma>, String> {
        if hedefler.is_empty() {
            return Ok(None);
        }
        let sira = self
            .degisiklik_sirasi
            .checked_add(1)
            .ok_or("web oturum nesli tükendi")?;
        // Eski yazarın tanımadığı nesil alanını sessizce silmesine izin verme.
        self.bicim_surumu = 2;
        Ok(Some(
            self.nesiller
                .get_or_insert_with(Nesiller::default)
                .ilerlet(hedefler, sira),
        ))
    }

    pub(super) fn nesilleri_geri_al(&mut self, geri: &GeriAlma) -> Result<(), String> {
        let mut yeni = self.nesiller.clone().ok_or("web oturum nesilleri yok")?;
        if yeni.taban != geri.taban {
            return Err("web oturum nesil tabanı değişti".into());
        }
        for (kimlik, onceki, beklenen) in &geri.fark {
            if yeni.son.get(kimlik) != beklenen.as_ref() {
                return Err("web oturum nesli başka bir süreçte değişti".into());
            }
            match onceki {
                Some(an) => {
                    yeni.son.insert(kimlik.clone(), *an);
                }
                None => {
                    yeni.son.remove(kimlik);
                }
            }
        }
        if yeni.son.len() > AZAMI_OTURUM_SAYISI {
            return Err("web oturum nesli kapasitesi değişti".into());
        }
        yeni.taban = geri.onceki_taban;
        if yeni.son.is_empty() && yeni.taban == 0 {
            self.bicim_surumu = 1;
            self.nesiller = None;
        } else {
            self.nesiller = Some(yeni);
        }
        Ok(())
    }
}

impl super::BekleyenOturumIslemi {
    pub(super) fn silinecekleri_cikar(&self, durum: &mut DepoDurumu) {
        for anahtar in &self.silinecekler {
            durum.oturumlar.remove(anahtar);
        }
        if !self.iptaller.is_empty() {
            durum.oturumlar.retain(|_, oturum| !self.iptal_mi(oturum));
        }
    }

    pub(super) fn iptal_mi(&self, oturum: &Oturum) -> bool {
        oturum
            .kullanici
            .as_ref()
            .is_some_and(|k| self.iptaller.contains(k))
    }
}

impl super::WebGuvenligi {
    /// Aynı kullanıcı için tekrarlı istek de daha önce eklenmiş oturumu
    /// kaldırır. Ardından açıkça `oturuma al` gelirse yeni belirteç korunur.
    pub fn kullanici_oturumlarini_iptal_et(&mut self, kullanici: &str) -> Result<i64, String> {
        if !self.csrf_dogrulandi {
            return Err("web oturumlarının toplu iptali CSRF doğrulanmış istek gerektirir".into());
        }
        if kullanici.is_empty() || kullanici.len() > 1_024 {
            return Err("web oturum kullanıcısı 1–1024 bayt olmalı".into());
        }
        let iptaller = &mut self.bekleyen.iptaller;
        if iptaller.len() >= AZAMI_OTURUM_SAYISI && !iptaller.contains(kullanici) {
            return Err("web oturum iptal sınırı aşıldı".into());
        }
        let yeni = iptaller.insert(kullanici.to_string());
        if self
            .gelen_oturum
            .as_ref()
            .and_then(|o| o.kullanici.as_deref())
            == Some(kullanici)
        {
            self.oturum_kapat();
        }
        Ok(i64::from(yeni))
    }
}
