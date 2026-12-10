//! K-449 (RFC-0049 C): `makine_anahtarı_çözücüsü "anahtar_coz" olsun`.
//! Bearer anahtarının SHA-256 özetiyle çağrılan salt okuma `işlem`in adıdır;
//! programdaki varlığı ve biçimi derlemede T070'tir.
use super::*;

pub(super) fn alani_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
) -> Result<Option<String>, Tani> {
    let Some((ad, satir)) = istege_bagli_sabit_metni_al(alanlar, "makine_anahtarı_çözücüsü")?
    else {
        return Ok(None);
    };
    if ad.is_empty() || ad.chars().any(|c| c.is_control() || c == '"') {
        return Err(proje_hatasi(
            "P015",
            "`makine_anahtarı_çözücüsü` bir işlem adı olmalı.",
            satir,
            "Örnek: makine_anahtarı_çözücüsü \"anahtar_coz\" olsun",
        ));
    }
    Ok(Some(ad))
}
