//! Yerleşik bir ifadeye bağlı etkiyi çözümleyici bilgisine ekler.
use super::{Bilgi, Ifade};
use crate::intrinsic::{self, IntrinsicEtkisi};

pub(super) fn etkisi(kimlik: &str, ifade: &Ifade, bilgi: &mut Bilgi) {
    if let Some(tanim) = intrinsic::tanim(kimlik) {
        bilgi.onbellek.intrinsic(tanim.yetkinlik, ifade);
        match tanim.etki {
            IntrinsicEtkisi::DisYazma => {
                bilgi.uygulama_yazma = true;
                bilgi.durum_yazma = true;
            }
            IntrinsicEtkisi::WebAdaptoru => {
                bilgi.web = true;
                // CSRF oluşturma GET'te serbest, toplu iptal durum yazar.
                bilgi.durum_yazma |= kimlik == intrinsic::WEB_OTURUMLARINI_IPTAL_ET;
            }
            IntrinsicEtkisi::GeriAlinamaz => bilgi.geri_alinamaz = true,
            IntrinsicEtkisi::Saf | IntrinsicEtkisi::DisOkuma => {}
        }
    }
}
