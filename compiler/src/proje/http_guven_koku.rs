//! K-450 (RFC-0049 D): `http_test_güven_kökü`; K-552: `e_posta_test_güven_kökü`.
use super::*;
use crate::yetkinlik::AgSemasi;

/// K-450 (RFC-0049 D): yalnız tek loopback HTTPS hedefi için test güven kökü.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpTestGuvenKoku {
    pub hedef: AgHedefi,
    /// Proje köküne göreli PEM sertifika dosyası.
    pub yol: String,
}

/// K-552: yalnız tek loopback SMTP hedefi için sınama güven kökü.
pub type EpostaTestGuvenKoku = HttpTestGuvenKoku;

/// Bildirim alanının adı, kabul ettiği şemalar ve P015 metinleri.
pub(super) struct Alan(
    &'static str,
    &'static str,
    &'static [AgSemasi],
    &'static str,
);

pub(super) const HTTP: Alan = Alan("http_test_güven_kökü", "HTTPS origin'i", &[AgSemasi::Https], "Örnek: http_test_güven_kökü \"https://localhost:8443 test/ca.pem\" olsun; aynı origin'i `ağ_hedefleri` listesine yaz.");
/// K-552: `smtp://` ya da `smtps://` şemalı loopback hedefi.
pub(super) const EPOSTA: Alan = Alan("e_posta_test_güven_kökü", "SMTP hedefi", &[AgSemasi::Smtp, AgSemasi::Smtps], "Örnek: e_posta_test_güven_kökü \"smtp://localhost:2525 test/ca.pem\" olsun; aynı hedefi `ağ_hedefleri` listesine yaz.");

/// HTTP ve SMTP sınama köklerini sırayla okur.
pub(super) fn ikisini_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    hedefler: &BTreeSet<AgHedefi>,
) -> Result<(Option<HttpTestGuvenKoku>, Option<EpostaTestGuvenKoku>), Tani> {
    Ok((
        al(alanlar, hedefler, &HTTP)?,
        al(alanlar, hedefler, &EPOSTA)?,
    ))
}

/// Hedef `ağ_hedefleri` içinde de açıkça bildirilmiş olmalıdır.
fn al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    hedefler: &BTreeSet<AgHedefi>,
    Alan(alan, hedef_adi, semalar, ornek): &Alan,
) -> Result<Option<HttpTestGuvenKoku>, Tani> {
    let Some((yazim, satir)) = istege_bagli_sabit_metni_al(alanlar, alan)? else {
        return Ok(None);
    };
    let hata = |mesaj: String| proje_hatasi("P015", &mesaj, satir, ornek);
    let kok = ayristir(&yazim, semalar).ok_or_else(|| {
        hata(format!(
            "`{alan}` loopback {hedef_adi} ve proje içi PEM yolu taşımalı."
        ))
    })?;
    if !hedefler.contains(&kok.hedef) {
        return Err(hata(format!(
            "`{alan}` hedefi `ağ_hedefleri` içinde bildirilmemiş."
        )));
    }
    Ok(Some(kok))
}

fn ayristir(yazim: &str, semalar: &[AgSemasi]) -> Option<HttpTestGuvenKoku> {
    let (origin, yol) = yazim.split_once(' ')?;
    let hedef = AgHedefi::bildirimden(origin).ok()?;
    let konak = hedef.konagi();
    let yerel = konak == "localhost"
        || konak
            .trim_matches(|c| c == '[' || c == ']')
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
    let gecerli_yol = !yol.is_empty()
        && !yol.contains('\\')
        && std::path::Path::new(yol)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    (yerel && gecerli_yol && semalar.contains(&hedef.semasi())).then(|| HttpTestGuvenKoku {
        yol: yol.to_string(),
        hedef,
    })
}
