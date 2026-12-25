//! K-561 (spec/26): web rotası gövdesinin ayrılmış alan adı denetimi.
//!
//! Private CLI adapter. Ad kararı çekirdekte tektir
//! (`dil::yorumlayici::istek_formunda_ayrilmis_alan`); burada yalnız ret
//! yanıtı ve gövdenin hangi yolda denetlendiği durur.

use std::path::Path;

/// spec/26: istemci sorgusu ya da gövdesi ayrılmış adlı alan taşıyorsa istek
/// rotaya ulaşmadan 400 ile reddedilir (multipart alan adı reddiyle aynı).
pub(crate) fn ayrilmis_alan_reddi(
    akis: &mut impl super::WebTasima,
    head: bool,
    https: bool,
) -> super::GovdeReddi {
    let mesaj = "istek alan adı `yukleme_` ile başlayamaz";
    super::ham_http_hatasi_gonder(akis, 400, mesaj, head, https);
    super::GovdeReddi::Gonderildi
}

/// spec/26: web rotasının gövdesini okur. Metin gövdesi rota sözlüğüne form
/// olarak açılır; istemcinin yazdığı gövde (yükleme taşımayan sonuç) ayrılmış
/// ad taşıyamaz. Makine ve DAV gövdesi form olarak açılmaz ve buradan geçmez.
#[allow(clippy::too_many_arguments)]
pub(crate) fn web_govdesini_oku(
    akis: &mut impl super::WebTasima,
    kok: &Path,
    baslik: &dil::http_istegi::HttpIstekBasligi<'_>,
    ilk_govde: &[u8],
    son_tarih: std::time::Instant,
    https: bool,
    oturum_cerez_adi: &str,
    form_butcesi: usize,
) -> Result<(String, Option<super::web_yukleme::IstekYuklemesi>), super::GovdeReddi> {
    let okunan = super::istek_govdesini_oku(
        akis,
        kok,
        baslik,
        ilk_govde,
        son_tarih,
        https,
        oturum_cerez_adi,
        form_butcesi,
    )?;
    if okunan.1.is_none() && dil::yorumlayici::istek_formunda_ayrilmis_alan(&okunan.0) {
        let head = baslik.yontem().eq_ignore_ascii_case("HEAD");
        return Err(ayrilmis_alan_reddi(akis, head, https));
    }
    Ok(okunan)
}
