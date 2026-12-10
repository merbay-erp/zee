//! Native outbound HTTP(S) istemcisi: rustls + kapalı redirect + DNS sonrası
//! IP capability denetimi. WASM host adaptörü bu modülü kullanmaz.

mod istek;
mod tasima;
pub use istek::istek;
pub use tasima::TestGuvenKoku;

use crate::yetkinlik::YetkinlikPolitikasi;
use std::time::Duration;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

pub const VARSAYILAN_ZAMAN_ASIMI_MS: i64 = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .ag()
    .zaman_asimi_ms();
pub const AZAMI_YANIT_BAYTI: usize = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .ag()
    .yanit_bayti();
pub const AZAMI_BASLIK_BAYTI: usize = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .ag()
    .baslik_bayti();

#[derive(Debug)]
struct PolitikaliCozucu {
    ic: DefaultResolver,
    politika: YetkinlikPolitikasi,
    /// K-397: istek yalnız `https://mta-sts.*` jokeriyle izinli; `yerel-ağ`
    /// açık olsa bile çözülen adres public olmalı.
    yalniz_public: bool,
    /// K-450: teste özel güven kökü yalnız loopback adresinde kullanılır.
    yalniz_loopback: bool,
}

impl Resolver for PolitikaliCozucu {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let adresler = self.ic.resolve(uri, config, timeout)?;
        for adres in adresler.iter() {
            if self.yalniz_loopback && !adres.ip().is_loopback() {
                return Err(ureq::Error::Io(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "test güven kökü yalnız loopback adresinde geçerli",
                )));
            }
            self.politika
                .cozulmus_ipyi_kipli_denetle(adres.ip(), self.yalniz_public)
                .map_err(|neden| {
                    ureq::Error::Io(std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        neden,
                    ))
                })?;
        }
        Ok(adresler)
    }
}

pub fn getir(
    url: &str,
    zaman_asimi_ms: Option<i64>,
    politika: &YetkinlikPolitikasi,
) -> Result<(i64, String), String> {
    let (durum, govde) = getir_bayt(
        url,
        zaman_asimi_ms,
        politika,
        AZAMI_YANIT_BAYTI - AZAMI_BASLIK_BAYTI,
    )?;
    Ok((durum, String::from_utf8_lossy(&govde).into_owned()))
}

/// Registry ve benzeri ikili protokoller için kayıpsız, çağıranın ortak
/// profilden seçtiği üst sınıra bağlı HTTP(S) GET yüzeyi.
pub fn getir_bayt(
    url: &str,
    zaman_asimi_ms: Option<i64>,
    politika: &YetkinlikPolitikasi,
    azami_govde_bayti: usize,
) -> Result<(i64, Vec<u8>), String> {
    let (_, yalniz_public) = politika.ag_istegini_ayrintili_denetle(url)?;
    if azami_govde_bayti == 0 {
        return Err("HTTP yanıt gövdesi sınırı sıfır olamaz".into());
    }
    let _baglanti_izni = crate::kaynak_sinirlari::baglanti_izni_al()?;
    let toplam_ms = zaman_asimi_ms.unwrap_or(VARSAYILAN_ZAMAN_ASIMI_MS);
    if toplam_ms <= 0 {
        return Err("son tarih doldu".into());
    }
    let zaman_asimi = Duration::from_millis(toplam_ms as u64);
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_global(Some(zaman_asimi))
        .timeout_resolve(Some(zaman_asimi))
        .max_response_header_size(AZAMI_BASLIK_BAYTI)
        .build();
    let agent = ureq::Agent::with_parts(
        config,
        DefaultConnector::default(),
        PolitikaliCozucu {
            ic: DefaultResolver::default(),
            politika: politika.clone(),
            yalniz_public,
            yalniz_loopback: false,
        },
    );
    let mut yanit = agent
        .get(url)
        .call()
        .map_err(|hata| format!("HTTP isteği başarısız: {}", hata))?;
    let durum = i64::from(yanit.status().as_u16());
    let govde = govdeyi_sinirli_oku(yanit.body_mut(), azami_govde_bayti)?;
    Ok((durum, govde))
}

fn govdeyi_sinirli_oku(
    govde: &mut ureq::Body,
    azami_govde_bayti: usize,
) -> Result<Vec<u8>, String> {
    govde
        .with_config()
        .limit(azami_govde_bayti as u64)
        .read_to_vec()
        .map_err(|hata| {
            format!(
                "HTTP yanıt gövdesi {} byte sınırında okunamadı: {}",
                azami_govde_bayti, hata
            )
        })
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::yetkinlik::{AgHedefi, Yetkinlik};
    use std::collections::BTreeSet;
    use std::io::{Read, Write};

    #[test]
    fn yanit_govdesi_bellek_sinirini_asamaz() {
        let mut govde = ureq::Body::builder().data(vec![0; AZAMI_YANIT_BAYTI]);
        assert!(
            govdeyi_sinirli_oku(&mut govde, AZAMI_YANIT_BAYTI - AZAMI_BASLIK_BAYTI)
                .unwrap_err()
                .contains("byte sınırında")
        );
    }

    #[test]
    fn yerel_hedef_acik_izin_ister_ve_redirect_izlenmez() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let url = format!("http://{adres}/ilk");
        let sunucu = std::thread::spawn(move || {
            let (mut akis, _) = dinleyici.accept().unwrap();
            let mut istek = [0u8; 1024];
            let _ = akis.read(&mut istek).unwrap();
            akis.write_all(
                b"HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndur!",
            )
            .unwrap();
        });
        let politika = YetkinlikPolitikasi::proje(
            BTreeSet::from([Yetkinlik::Ag, Yetkinlik::YerelAg]),
            BTreeSet::from([AgHedefi::bildirimden(&format!("http://{adres}")).unwrap()]),
        );

        let (durum, govde) = getir(&url, Some(2_000), &politika).expect("ilk yanıt dönmeli");
        assert_eq!(durum, 302);
        assert_eq!(govde, "dur!");
        sunucu.join().unwrap();
    }
}
