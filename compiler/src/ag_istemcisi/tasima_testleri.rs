//! K-546: TLS ret nedeninin kapalı kümeye indirgenmesi.
use super::*;
use rustls::CertificateError as S;

#[test]
fn tls_nedeni_kapali_kumeye_iner_ve_adlar_tekildir() {
    let vakalar = [
        (S::UnknownIssuer, "bilinmeyen_yayıncı"),
        (S::NotValidForName, "ad_uyuşmuyor"),
        (S::Expired, "süresi_dolmuş"),
        (S::NotValidYet, "henüz_geçerli_değil"),
        (S::Revoked, "iptal"),
        (S::BadEncoding, "geçersiz_sertifika"),
        (S::BadSignature, "geçersiz_sertifika"),
    ];
    for (hata, beklenen) in vakalar {
        let hata = ureq::Error::Rustls(rustls::Error::InvalidCertificate(hata));
        assert_eq!(siniflandir(&hata).nedeni(), Some(beklenen));
        assert_eq!(siniflandir(&hata).yazimi(), "tls");
    }
    let uyari = ureq::Error::Rustls(rustls::Error::HandshakeNotComplete);
    assert_eq!(siniflandir(&uyari).nedeni(), Some("el_sıkışma"));
    // Io içine sarılmış ret de aynı nedene iner.
    let sarili = ureq::Error::Io(std::io::Error::other(rustls::Error::InvalidCertificate(
        S::Expired,
    )));
    assert_eq!(siniflandir(&sarili).nedeni(), Some("süresi_dolmuş"));
    assert_eq!(siniflandir(&ureq::Error::HostNotFound).nedeni(), None);
    let mut adlar: Vec<_> = TlsNedeni::TUMU.iter().map(|n| n.adi()).collect();
    adlar.sort_unstable();
    adlar.dedup();
    assert_eq!(adlar.len(), TlsNedeni::TUMU.len());
}
