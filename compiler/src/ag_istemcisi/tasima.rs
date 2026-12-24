//! K-450 (RFC-0049 D/E): teste özel güven kökü ve taşıma hatası sınıfı.
use crate::http_sonucu::{HttpHatasi, TlsNedeni};
use crate::yetkinlik::AgHedefi;

/// K-450 (RFC-0049 D): projenin `http_test_güven_kökü` bildirimi. Yalnız bu
/// loopback origin'e giden istekte ve sistem/webpki köklerinin YERİNE geçer.
#[derive(Debug, Clone)]
pub struct TestGuvenKoku {
    pub(super) hedef: AgHedefi,
    pub(super) sertifikalar: Vec<ureq::tls::Certificate<'static>>,
}

impl TestGuvenKoku {
    pub fn pemden(hedef: AgHedefi, pem: &[u8]) -> Result<Self, &'static str> {
        let mut sertifikalar = Vec::new();
        for oge in ureq::tls::parse_pem(pem) {
            match oge {
                Ok(ureq::tls::PemItem::Certificate(sertifika)) => sertifikalar.push(sertifika),
                Ok(_) => return Err("yalnız sertifika taşıyabilir; özel anahtar koyma"),
                Err(_) => return Err("geçerli PEM değil"),
            }
        }
        if !(1..=8).contains(&sertifikalar.len()) {
            return Err("1 ile 8 arasında PEM sertifikası taşımalı");
        }
        Ok(Self {
            hedef,
            sertifikalar,
        })
    }
}

/// Alt katman hatasını sabit sınıfa indirger; ileti metni okunmaz.
pub(super) fn siniflandir(hata: &ureq::Error) -> HttpHatasi {
    match hata {
        ureq::Error::Timeout(_) | ureq::Error::BodyStalled => HttpHatasi::ZamanAsimi,
        ureq::Error::Rustls(ic) => HttpHatasi::Tls(tls_nedeni(ic)),
        ureq::Error::Tls(_) | ureq::Error::Pem(_) => HttpHatasi::Tls(TlsNedeni::ElSikisma),
        ureq::Error::HostNotFound => HttpHatasi::AdCozumleme,
        ureq::Error::BodyExceedsLimit(_) | ureq::Error::LargeResponseHeader(..) => {
            HttpHatasi::YanitBoyutu
        }
        ureq::Error::Protocol(_) | ureq::Error::Http(_) => HttpHatasi::GecersizYanit,
        ureq::Error::Io(io) => match io.get_ref() {
            Some(ic) => match ic.downcast_ref::<rustls::Error>() {
                Some(tls) => HttpHatasi::Tls(tls_nedeni(tls)),
                None => match ic.downcast_ref::<ureq::Error>() {
                    Some(ic) => siniflandir(ic),
                    None => io_sinifi(io.kind()),
                },
            },
            None => io_sinifi(io.kind()),
        },
        ureq::Error::BadUri(_) | ureq::Error::RequireHttpsOnly(_) => HttpHatasi::IstekReddi,
        _ => HttpHatasi::Baglanti,
    }
}

/// K-546: klasik GET metni korunur; TLS reddinde kapalı kümeden neden sona eklenir.
pub(super) fn klasik_metin(hata: &ureq::Error) -> String {
    match siniflandir(hata).nedeni() {
        Some(neden) => format!("HTTP isteği başarısız: {hata} [tls: {neden}]"),
        None => format!("HTTP isteği başarısız: {hata}"),
    }
}

/// K-546: doğrulama reddini kapalı kümeye indirger; hata içeriği okunmaz.
/// Bağlı bağlantı yolundaki (`cli/ag_tls.rs`) adlarla aynıdır.
fn tls_nedeni(hata: &rustls::Error) -> TlsNedeni {
    use rustls::CertificateError as S;
    match hata {
        rustls::Error::InvalidCertificate(neden) => match neden {
            S::UnknownIssuer => TlsNedeni::BilinmeyenYayinci,
            S::NotValidForName | S::NotValidForNameContext { .. } => TlsNedeni::AdUyusmuyor,
            S::Expired | S::ExpiredContext { .. } => TlsNedeni::SuresiDolmus,
            S::NotValidYet | S::NotValidYetContext { .. } => TlsNedeni::HenuzGecerliDegil,
            S::Revoked => TlsNedeni::Iptal,
            _ => TlsNedeni::GecersizSertifika,
        },
        _ => TlsNedeni::ElSikisma,
    }
}

fn io_sinifi(tur: std::io::ErrorKind) -> HttpHatasi {
    match tur {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => HttpHatasi::ZamanAsimi,
        // DNS sonrası IP politikası (`PolitikaliCozucu`).
        std::io::ErrorKind::PermissionDenied => HttpHatasi::IstekReddi,
        _ => HttpHatasi::Baglanti,
    }
}

#[cfg(test)]
#[path = "tasima_testleri.rs"]
mod tests;
