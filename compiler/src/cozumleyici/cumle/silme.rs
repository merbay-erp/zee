//! `listeden x i sil` hangi öğe türlerinde açıktır (K-611).

use super::*;

/// Silinecek öğe değer eşitliğiyle aranır. Eşitliği tanımlı olmayan öğede
/// arama hiçbir zaman tutmaz, silme de sessizce boşa giderdi.
pub(super) fn degerle_silmeyi_reddet(kap: &Tur, satir: usize) -> Result<(), Tani> {
    let Tur::Liste(oge) = kap else {
        return Ok(());
    };
    if matches!(
        oge,
        VeriTuru::TamSayi | VeriTuru::Ondalik | VeriTuru::Metin | VeriTuru::Bilinmeyen
    ) {
        return Ok(());
    }
    Err(Tani::yeni(
        "T011",
        format!("{} listesinden değerle silme yapılamaz.", oge.adi()),
        satir,
        1,
        1,
    )
    .onerili("Kalacak öğeleri yeni bir listeye ekle.".into()))
}
