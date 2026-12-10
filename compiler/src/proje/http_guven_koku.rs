//! K-450 (RFC-0049 D): `http_test_güven_kökü` bildirimi.
use super::*;

/// K-450 (RFC-0049 D): yalnız tek loopback HTTPS hedefi için test güven kökü.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpTestGuvenKoku {
    pub hedef: AgHedefi,
    /// Proje köküne göreli PEM sertifika dosyası.
    pub yol: String,
}

/// Hedef `ağ_hedefleri` içinde de açıkça bildirilmiş olmalıdır.
pub(super) fn al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    hedefler: &BTreeSet<AgHedefi>,
) -> Result<Option<HttpTestGuvenKoku>, Tani> {
    let Some((yazim, satir)) = istege_bagli_sabit_metni_al(alanlar, "http_test_güven_kökü")?
    else {
        return Ok(None);
    };
    let kok = ayristir(&yazim).ok_or_else(|| {
        guven_koku_hatasi(
            "`http_test_güven_kökü` loopback HTTPS origin'i ve proje içi PEM yolu taşımalı.",
            satir,
        )
    })?;
    if !hedefler.contains(&kok.hedef) {
        return Err(guven_koku_hatasi(
            "`http_test_güven_kökü` hedefi `ağ_hedefleri` içinde bildirilmemiş.",
            satir,
        ));
    }
    Ok(Some(kok))
}

fn ayristir(yazim: &str) -> Option<HttpTestGuvenKoku> {
    let (origin, yol) = yazim.split_once(' ')?;
    let hedef = AgHedefi::https_origininden(origin).ok()?;
    let konak = hedef.konagi();
    let yerel = konak == "localhost"
        || konak
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
    let gecerli_yol = !yol.is_empty()
        && !yol.contains('\\')
        && std::path::Path::new(yol)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    (yerel && gecerli_yol).then(|| HttpTestGuvenKoku {
        yol: yol.to_string(),
        hedef,
    })
}

fn guven_koku_hatasi(mesaj: &str, satir: usize) -> Tani {
    proje_hatasi(
        "P015",
        mesaj,
        satir,
        "Örnek: http_test_güven_kökü \"https://localhost:8443 test/ca.pem\" olsun; aynı origin'i `ağ_hedefleri` listesine yaz.",
    )
}
