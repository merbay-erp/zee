//! K-552: projenin `e_posta_test_güven_kökü` bildirimi. Yalnız bildirilen
//! loopback SMTP hedefinde ve işletim sistemi köklerinin YERİNE geçer; ad,
//! süre ve zincir doğrulaması açık kalır. Öteki her hedefte yok sayılır.
#[cfg(not(target_arch = "wasm32"))]
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtpTestKoku {
    implicit_tls: bool,
    konak: String,
    kapi: u16,
    /// DER sertifikalar; özel anahtar taşımaz.
    sertifikalar: Vec<Vec<u8>>,
}

impl SmtpTestKoku {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pemden(
        implicit_tls: bool,
        konak: &str,
        kapi: u16,
        pem: &[u8],
    ) -> Result<Self, &'static str> {
        let mut sertifikalar = Vec::new();
        for oge in ureq::tls::parse_pem(pem) {
            match oge {
                Ok(ureq::tls::PemItem::Certificate(sertifika)) => {
                    sertifikalar.push(sertifika.der().to_vec());
                }
                Ok(_) => return Err("yalnız sertifika taşıyabilir; özel anahtar koyma"),
                Err(_) => return Err("geçerli PEM değil"),
            }
        }
        if !(1..=8).contains(&sertifikalar.len()) {
            return Err("1 ile 8 arasında PEM sertifikası taşımalı");
        }
        Ok(Self {
            implicit_tls,
            konak: konak.trim_matches(|c| c == '[' || c == ']').to_string(),
            kapi,
            sertifikalar,
        })
    }

    /// Kök yalnız bildirilen şema, ad ve kapıda, çözülen adres de loopback
    /// ise geçerlidir; adı loopback dışına çözülen hedef onu kullanamaz.
    #[cfg(not(target_arch = "wasm32"))]
    fn uygular(&self, ayar: &super::EpostaAyari, ip: IpAddr) -> bool {
        ip.is_loopback()
            && ayar.implicit_tls == self.implicit_tls
            && ayar.kapi == self.kapi
            && ayar.konak.eq_ignore_ascii_case(&self.konak)
    }
}

/// Gönderimin TLS bağlayıcısı. Kök uygulanmıyorsa üretim bağlayıcısının
/// aynısıdır; uygulanıyorsa yalnız güven kaynağı değişir.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn baglayici(
    ayar: &super::EpostaAyari,
    ip: IpAddr,
) -> Result<native_tls::TlsConnector, native_tls::Error> {
    let mut kurucu = native_tls::TlsConnector::builder();
    kurucu.min_protocol_version(Some(native_tls::Protocol::Tlsv12));
    if let Some(kok) = ayar.test_koku.as_ref().filter(|kok| kok.uygular(ayar, ip)) {
        kurucu.disable_built_in_roots(true);
        for der in &kok.sertifikalar {
            kurucu.add_root_certificate(native_tls::Certificate::from_der(der)?);
        }
    }
    kurucu.build()
}

/// Hazır bağlayıcı yoksa çözülen adrese göre kurar ve `yuva` içinde tutar.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sec<'a>(
    hazir: Option<&'a native_tls::TlsConnector>,
    yuva: &'a mut Option<native_tls::TlsConnector>,
    ayar: &super::EpostaAyari,
    ip: IpAddr,
) -> Result<&'a native_tls::TlsConnector, native_tls::Error> {
    match hazir {
        Some(hazir) => Ok(hazir),
        None => Ok(yuva.insert(baglayici(ayar, ip)?)),
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::eposta::EpostaAyari;

    const PEM: &[u8] = include_bytes!("../../tests/fixtures/smtp-mime/ca.pem");

    fn ayar(url: &str) -> EpostaAyari {
        EpostaAyari::ayristir(url).unwrap()
    }

    #[test]
    fn kok_yalniz_bildirilen_loopback_hedefinde_uygulanir() {
        let kok = SmtpTestKoku::pemden(false, "localhost", 2525, PEM).unwrap();
        let v4: IpAddr = "127.0.0.1".parse().unwrap();
        let dis = IpAddr::V4(std::net::Ipv4Addr::BROADCAST);
        let hedef = ayar("smtp://u:p@LOCALHOST:2525?from=a@example.invalid");
        assert!(kok.uygular(&hedef, v4));
        assert!(kok.uygular(&hedef, "::1".parse().unwrap()));
        // Ad loopback dışına çözülürse kök yok sayılır.
        assert!(!kok.uygular(&hedef, dis));
        for baska in [
            "smtp://u:p@localhost:2526?from=a@example.invalid",
            "smtps://u:p@localhost:2525?from=a@example.invalid",
            "smtp://u:p@example.invalid:2525?from=a@example.invalid",
            "smtp://u:p@127.0.0.1:2525?from=a@example.invalid",
        ] {
            assert!(!kok.uygular(&ayar(baska), v4), "{baska}");
        }
        let v6 = SmtpTestKoku::pemden(true, "[::1]", 465, PEM).unwrap();
        let hedef = ayar("smtps://u:p@[::1]:465?from=a@example.invalid");
        assert!(v6.uygular(&hedef, "::1".parse().unwrap()));
    }

    #[test]
    fn pem_yalniz_sertifika_tasir() {
        let etiket = ["PRIVATE", "KEY"].join(" ");
        let anahtarli = format!(
            "{}-----BEGIN {etiket}-----\nMAA=\n-----END {etiket}-----\n",
            String::from_utf8_lossy(PEM)
        );
        let hata = |pem: &[u8]| SmtpTestKoku::pemden(false, "localhost", 25, pem).unwrap_err();
        assert!(hata(anahtarli.as_bytes()).contains("özel anahtar"));
        assert!(hata(b"").contains("1 ile 8"));
        assert!(hata(&PEM.repeat(9)).contains("1 ile 8"));
    }

    #[test]
    fn koksuz_ve_uygulanmayan_ayar_uretim_baglayicisini_kurar() {
        let v4: IpAddr = "127.0.0.1".parse().unwrap();
        let mut hedef = ayar("smtp://u:p@localhost:2525?from=a@example.invalid");
        assert!(baglayici(&hedef, v4).is_ok());
        hedef.test_koku = Some(SmtpTestKoku::pemden(false, "localhost", 2525, PEM).unwrap());
        assert!(baglayici(&hedef, v4).is_ok());
        assert!(baglayici(&hedef, IpAddr::V4(std::net::Ipv4Addr::BROADCAST)).is_ok());
    }
}
