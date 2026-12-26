//! K-586: uç nokta oran sayacında kendi anahtarını taşıyan sabit rotalar.

use super::{Cumle, HttpYontemi, Ifade, Program};
use std::collections::BTreeSet;

impl Program {
    /// Öneksiz ve sabit metinli rota yolları. Küme kaynakla sınırlıdır;
    /// istemci girdisi yeni öge ekleyemez.
    pub fn sabit_rota_yollari(&self) -> BTreeSet<String> {
        self.cumleler
            .iter()
            .filter_map(|cumle| match cumle {
                Cumle::IstekGeldiginde {
                    yol, onekli: false, ..
                } => match yol.turu() {
                    Ifade::MetinSabiti(yol) => Some(yol.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }
}

/// Yöntem kapalı kayıtta (ya da OPTIONS) ve yol sabit rotalardan biri.
pub fn sabit_uc_nokta(yollar: Option<&BTreeSet<String>>, yontem: &str, yol: &str) -> bool {
    (yontem == "OPTIONS" || HttpYontemi::ayristir(yontem).is_some())
        && yollar.is_some_and(|yollar| yollar.contains(yol))
}
