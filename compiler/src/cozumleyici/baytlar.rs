//! K-459 (RFC-0050 Dilim B): konumlu bayt okumasının tür denetimi.

use super::*;

fn beklenen(
    ifade: &mut Ifade,
    tur: Tur,
    rol: &str,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<(), Tani> {
    let bulunan = ifade::ifade_denetle(ifade, ortam, baglam, satir)?;
    if bulunan == tur {
        return Ok(());
    }
    Err(Tani::yeni(
        "T017",
        format!(
            "Bayt okumasında {rol} {} olmalı; burada {} var.",
            tur.adi(),
            bulunan.adi()
        ),
        satir,
        1,
        1,
    ))
}

pub(super) fn konumlu_okuma(
    bicim: Option<crate::agac::BaytBicimi>,
    argumanlar: &mut [Ifade],
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<Tur, Tani> {
    let roller = [
        (Tur::Baytlar, "kaynak"),
        (Tur::TamSayi, "konum"),
        (Tur::TamSayi, "bayt sayısı"),
    ];
    for (arguman, (tur, rol)) in argumanlar.iter_mut().zip(roller) {
        beklenen(arguman, tur, rol, ortam, baglam, satir)?;
    }
    Ok(Tur::Sonuc(match bicim {
        Some(_) => VeriTuru::TamSayi,
        None => VeriTuru::Baytlar,
    }))
}
