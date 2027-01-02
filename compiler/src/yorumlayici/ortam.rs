//! Çalışma ortamı: adların değerleri ve doğuş sırası (K-610).

use super::*;
use std::collections::hash_map::Entry;

/// Okuyan yollar tabloyu olduğu gibi görür. Yazma yalnız `insert` iledir;
/// böylece doğan her ad sıraya girer. Ad yalnız `kapsam_bitir`de düşer.
#[derive(Clone, Default)]
pub(super) struct Ortam {
    degerler: HashMap<String, Deger>,
    dogus: Vec<String>,
}

impl std::ops::Deref for Ortam {
    type Target = HashMap<String, Deger>;

    fn deref(&self) -> &Self::Target {
        &self.degerler
    }
}

impl Ortam {
    pub(super) fn insert(&mut self, ad: String, deger: Deger) -> Option<Deger> {
        match self.degerler.entry(ad) {
            Entry::Occupied(mut yer) => Some(yer.insert(deger)),
            Entry::Vacant(yer) => {
                self.dogus.push(yer.key().clone());
                yer.insert(deger);
                None
            }
        }
    }

    pub(super) fn get_mut(&mut self, ad: &str) -> Option<&mut Deger> {
        self.degerler.get_mut(ad)
    }
}

/// Blok kapsamı (RFC-0004): gövdede doğan adlar gövde bitince düşer;
/// dıştaki ada atama kalıcıdır. Çözümleyicideki kuralın birebir aynısı.
/// Maliyet ortamın değil, kapsamda doğan adların sayısıyla büyür.
pub(super) fn kapsam_baslat(ortam: &Ortam) -> usize {
    ortam.dogus.len()
}

/// K-393: kapsamda doğup düşen adların zarf payı iade edilir. Yarıda kalan
/// iç kapsamların adları da sınırdan sonradır, onlarla birlikte düşer.
pub(super) fn kapsam_bitir(ortam: &mut Ortam, kapsam: &usize) {
    let mut iade = 0usize;
    for ad in ortam.dogus.drain(*kapsam..) {
        if let Some(deger) = ortam.degerler.remove(&ad) {
            iade = iade.saturating_add(ortam_girdisi_iade_bayti(&ad, &deger));
        }
    }
    heap_butcesini_iade_et(iade);
}

#[cfg(test)]
mod testler;
