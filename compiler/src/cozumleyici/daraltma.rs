//! K-558: yeniden atamada düşen Seçenek/Sonuç daraltmaları (spec/04).

use super::*;

/// Seçenek/Sonuç daraltmalarının bir andaki durumu.
#[derive(Clone)]
pub(super) struct Daraltmalar {
    dolu: std::collections::HashSet<String>,
    basarili: std::collections::HashSet<String>,
    basarisiz: std::collections::HashSet<String>,
}

impl Daraltmalar {
    pub(super) fn al(baglam: &Baglam) -> Self {
        Self {
            dolu: baglam.dolu_secenekler.clone(),
            basarili: baglam.basarili_sonuclar.clone(),
            basarisiz: baglam.basarisiz_sonuclar.clone(),
        }
    }

    pub(super) fn yukle(&self, baglam: &mut Baglam) {
        baglam.dolu_secenekler.clone_from(&self.dolu);
        baglam.basarili_sonuclar.clone_from(&self.basarili);
        baglam.basarisiz_sonuclar.clone_from(&self.basarisiz);
    }

    /// Dalın sonunda düşmüş olan daraltma, dallardan sonra da düşüktür.
    fn kesistir(&mut self, baglam: &Baglam) {
        self.dolu.retain(|ad| baglam.dolu_secenekler.contains(ad));
        self.basarili
            .retain(|ad| baglam.basarili_sonuclar.contains(ad));
        self.basarisiz
            .retain(|ad| baglam.basarisiz_sonuclar.contains(ad));
    }
}

/// K-558: kardeş dallardan yalnız biri çalışır. Her dal `giris` durumuyla
/// başlar; dal bitince (hata yolunda da) `giris` geri konur ve dalda düşen
/// daraltmalar `cikis`ten de düşer.
pub(super) fn dal_denetle(
    giris: &Daraltmalar,
    cikis: &mut Daraltmalar,
    baglam: &mut Baglam,
    denetim: impl FnOnce(&mut Baglam) -> Result<(), Tani>,
) -> Result<(), Tani> {
    let sonuc = denetim(baglam);
    cikis.kesistir(baglam);
    giris.yukle(baglam);
    sonuc
}

/// K-558: yeniden atanan adın eski değeri için yapılan denetim geçersizdir.
pub(super) fn daraltmayi_dusur(baglam: &mut Baglam, ad: &str) {
    baglam.dolu_secenekler.remove(ad);
    baglam.basarili_sonuclar.remove(ad);
    baglam.basarisiz_sonuclar.remove(ad);
}

/// K-558: döngü gövdesindeki atama sonraki turun başını da etkiler; gövdede
/// atanan adların daraltması gövde denetlenmeden önce düşer.
pub(super) fn dongu_oncesi_dusur(govde: &[Cumle], ortam: &SembolTablosu, baglam: &mut Baglam) {
    for cumle in govde {
        match cumle {
            Cumle::Olsun { ad, .. } => {
                let mut ad = ad.clone();
                ortam.eski_yazimi_hedefe_cevir(&mut ad);
                daraltmayi_dusur(baglam, &ad);
            }
            Cumle::Eszamanli { gorevler, .. } => {
                for (ad, _, _) in gorevler {
                    daraltmayi_dusur(baglam, ad);
                }
            }
            Cumle::KezTekrarla { govde, .. }
            | Cumle::AralikDongusu { govde, .. }
            | Cumle::OlduguSurece { govde, .. }
            | Cumle::OlanaKadar { govde, .. }
            | Cumle::HerBiri { govde, .. } => dongu_oncesi_dusur(govde, ortam, baglam),
            Cumle::Ise {
                kollar, degilse, ..
            } => {
                for kol in kollar {
                    dongu_oncesi_dusur(&kol.govde, ortam, baglam);
                }
                dongu_oncesi_dusur(degilse.as_deref().unwrap_or_default(), ortam, baglam);
            }
            Cumle::Gore {
                kollar, degilse, ..
            } => {
                for (_, govde) in kollar {
                    dongu_oncesi_dusur(govde, ortam, baglam);
                }
                dongu_oncesi_dusur(degilse.as_deref().unwrap_or_default(), ortam, baglam);
            }
            Cumle::IcindeBlogu {
                govde, yetismezse, ..
            } => {
                dongu_oncesi_dusur(govde, ortam, baglam);
                dongu_oncesi_dusur(yetismezse.as_deref().unwrap_or_default(), ortam, baglam);
            }
            _ => {}
        }
    }
}
