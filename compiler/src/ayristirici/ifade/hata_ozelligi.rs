//! Yapılandırılmış Hata'nın iyelikli özellik kelimeleri (K-091, K-462).

use crate::agac::Ozellik;

/// `hatanın kodu`, `mesajı`, `nedeni`, `verisi`, `sınıfı` ve hal ekli biçimleri.
pub(super) fn coz(son: &str) -> Option<Ozellik> {
    match son {
        "kodu" | "kodunu" | "koduna" | "koduyla" => Some(Ozellik::HataKodu),
        "mesajı" | "mesajını" | "mesajına" | "mesajıyla" => Some(Ozellik::HataMesaji),
        "nedeni" | "nedenini" | "nedenine" | "nedeniyle" => Some(Ozellik::HataNedeni),
        "verisi" | "verisini" | "verisine" | "verisiyle" => Some(Ozellik::HataVerisi),
        "sınıfı" | "sınıfını" | "sınıfına" | "sınıfıyla" => Some(Ozellik::HataSinifi),
        _ => None,
    }
}
