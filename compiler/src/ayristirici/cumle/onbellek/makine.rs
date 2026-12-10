//! K-405: `herkese açık makine uç noktası` rota politikası (ADR-179).

use super::*;

/// `None`, satırın `makine uç noktası` ile bitmediğini söyler. Kalıp yalnız
/// `herkese açık` ile birlikte tek politika cümlesidir; oturumlu/yetkili ya
/// da tek başına yazım S050'dir.
pub(super) fn makine_politikasi(tokenlar: &[Token], satir: usize) -> Option<Result<Cumle, Tani>> {
    if let [makine, anahtari, gerekli] = tokenlar {
        // K-449 (RFC-0049 C): kimlikli makine ucu.
        if kelime_mi(makine, "makine")
            && kelime_mi(anahtari, "anahtarı")
            && kelime_mi(gerekli, "gerekli")
        {
            return Some(Ok(Cumle::RotaPolitikasi {
                erisim: RotaErisimi::HerkeseAcik,
                kip: crate::agac::RotaKipi::MakineAnahtarli,
                satir,
            }));
        }
    }
    let n = tokenlar.len();
    if n < 3
        || !kelime_mi(&tokenlar[n - 3], "makine")
        || !kelime_mi(&tokenlar[n - 2], "uç")
        || !kelime_mi(&tokenlar[n - 1], "noktası")
    {
        return None;
    }
    if n == 5 && kelime_mi(&tokenlar[0], "herkese") && kelime_mi(&tokenlar[1], "açık") {
        return Some(Ok(Cumle::RotaPolitikasi {
            erisim: RotaErisimi::HerkeseAcik,
            kip: crate::agac::RotaKipi::Makine,
            satir,
        }));
    }
    Some(Err(Tani::yeni(
        "S050",
        "Makine uç noktası yalnız `herkese açık makine uç noktası` politika cümlesiyle yazılır."
            .into(),
        satir,
        1,
        1,
    )
    .onerili(
        "Rotanın ilk satırına `herkese açık makine uç noktası` yaz; Bearer anahtarı isteyen makine ucu için `makine anahtarı gerekli` yaz. Oturumlu ya da yetkili rota makine ucu olamaz."
            .into(),
    )))
}
