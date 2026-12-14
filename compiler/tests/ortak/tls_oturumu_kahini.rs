//! K-435: üretim TLS adaptörünün (`cli/ag_tls.rs`) oturum özellikleri. Karşı
//! uç ya yalnız ham fuzz baytıdır ya da gerçek bir `rustls` oturumudur ve
//! aradaki saldırgan akışın seçilen baytlarını bozar. Özel anahtar depoda
//! yoktur; kimlik süreç başında `openssl` ile üretilir.

use super::ag_tls::{self, Kanal};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, OnceLock};

const AD: &str = "ornek.test";

struct Kimlik {
    pem: String,
    sertifika_sha256: String,
}

fn kimlik() -> &'static Kimlik {
    static KIMLIK: OnceLock<Kimlik> = OnceLock::new();
    KIMLIK.get_or_init(|| {
        let cikti = std::process::Command::new("openssl")
            .args(["req", "-x509", "-newkey", "ec", "-nodes", "-days", "3650"])
            .args(["-pkeyopt", "ec_paramgen_curve:prime256v1"])
            .args([
                "-subj",
                "/CN=ornek.test",
                "-addext",
                "subjectAltName=DNS:ornek.test",
            ])
            .args(["-keyout", "/dev/stdout", "-out", "/dev/stdout"])
            .output()
            .expect("openssl bulunmalı");
        assert!(cikti.status.success(), "test kimliği üretilemedi");
        let pem = String::from_utf8(cikti.stdout).expect("PEM metni");
        let der = CertificateDer::from_pem_slice(pem.as_bytes()).expect("sertifika");
        let sertifika_sha256 = Sha256::digest(der.as_ref())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        // Üretimdeki yükleme yolu: bildirimdeki değişken adları ortamdan okunur.
        std::env::set_var("ZEE_FUZZ_TLS_KIMLIGI", &pem);
        ag_tls::hazirla(&dil::ag_satiri::TlsBildirimi {
            dinleyiciler: Vec::new(),
            sertifika_degiskeni: "ZEE_FUZZ_TLS_KIMLIGI".into(),
            anahtar_degiskeni: "ZEE_FUZZ_TLS_KIMLIGI".into(),
        })
        .expect("TLS kimliği");
        std::env::remove_var("ZEE_FUZZ_TLS_KIMLIGI");
        Kimlik {
            pem,
            sertifika_sha256,
        }
    })
}

/// Karşı istemcinin doğrulayıcısı: zinciri sormaz, imzayı doğrular.
#[derive(Debug)]
struct ImzaDogrulayici(rustls::crypto::CryptoProvider);

impl ServerCertVerifier for ImzaDogrulayici {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        m: &[u8],
        s: &CertificateDer<'_>,
        i: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, s, i, &self.0.signature_verification_algorithms)
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        s: &CertificateDer<'_>,
        i: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, s, i, &self.0.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

fn karsi_uc(sunucu: bool, tls12: bool) -> rustls::Connection {
    static UCLAR: OnceLock<[(Arc<rustls::ServerConfig>, Arc<rustls::ClientConfig>); 2]> =
        OnceLock::new();
    let uclar = UCLAR.get_or_init(|| {
        [&rustls::version::TLS13, &rustls::version::TLS12].map(|surum| {
            let pem = kimlik().pem.as_bytes();
            let saglayici = Arc::new(ag_tls::saglayici());
            let s = rustls::ServerConfig::builder_with_provider(Arc::clone(&saglayici))
                .with_protocol_versions(&[surum])
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(
                    vec![CertificateDer::from_pem_slice(pem).unwrap()],
                    rustls::pki_types::PrivateKeyDer::from_pem_slice(pem).unwrap(),
                )
                .unwrap();
            let mut i = rustls::ClientConfig::builder_with_provider(saglayici)
                .with_protocol_versions(&[surum])
                .unwrap()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(ImzaDogrulayici(ag_tls::saglayici())))
                .with_no_client_auth();
            i.resumption = rustls::client::Resumption::disabled();
            (Arc::new(s), Arc::new(i))
        })
    });
    let (s, i) = &uclar[usize::from(tls12)];
    if sunucu {
        rustls::ServerConnection::new(Arc::clone(s)).unwrap().into()
    } else {
        rustls::ClientConnection::new(Arc::clone(i), ServerName::try_from(AD).unwrap())
            .unwrap()
            .into()
    }
}

/// Ağ yok: engellemeyen Unix soket çifti, adaptörün beklediği türe taşınır.
fn kanal_ac(istemci: bool) -> (Kanal, UnixStream) {
    let (bizim, karsi) = UnixStream::pair().expect("soket çifti");
    bizim.set_nonblocking(true).unwrap();
    karsi.set_nonblocking(true).unwrap();
    let mut kanal = Kanal::duz(TcpStream::from(OwnedFd::from(bizim)), None);
    if istemci {
        kanal.tls_istemci_ac(AD).expect("istemci oturumu");
    } else {
        kanal.tls_ac().expect("sunucu oturumu");
    }
    (kanal, karsi)
}

/// Engellemeyen kaynaktan hazır olanı okur; `true` akış bitti/koptu.
fn hazir_oku(kaynak: &mut impl Read, hedef: &mut Vec<u8>) -> bool {
    let mut tampon = [0; 4096];
    loop {
        match kaynak.read(&mut tampon) {
            Ok(0) => return true,
            Ok(n) => hedef.extend_from_slice(&tampon[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return false,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return true,
        }
    }
}

/// Oturumun vardığı nokta (korpus testinin derinlik kanıtı).
#[derive(Debug, PartialEq, Eq)]
pub enum Asama {
    HamRet,
    BozukRet,
    Tamam,
}

/// Karşı uç yalnız fuzz baytı: oturumun taze anahtarı bilinmeden el sıkışma
/// tamamlanamaz ve tek bayt düz metin teslim edilemez.
fn ham(istemci: bool, parca: usize, akis: &[u8]) -> Asama {
    let (mut kanal, mut karsi) = kanal_ac(istemci);
    let mut cop = Vec::new();
    for dilim in akis.chunks(parca) {
        match karsi.write(dilim) {
            Ok(n) if n == dilim.len() => {}
            _ => break,
        }
        hazir_oku(&mut karsi, &mut cop);
        match kanal.el_sikis() {
            Ok(bitti) => assert!(!bitti, "ham baytla el sıkışma tamamlandı"),
            Err(_) => break,
        }
    }
    drop(karsi);
    assert!(!matches!(kanal.el_sikis(), Ok(true)));
    let mut metin = Vec::new();
    hazir_oku(&mut kanal, &mut metin);
    assert!(metin.is_empty(), "el sıkışmasız düz metin teslim edildi");
    Asama::HamRet
}

/// Aradaki saldırgan: yön başına akış konumuna göre bayt bozar.
struct Bozucu<'a> {
    kurallar: &'a [u8],
    konum: [usize; 2],
    bozuldu: bool,
}

impl Bozucu<'_> {
    fn uygula(&mut self, yon: usize, veri: &mut [u8]) {
        let bas = self.konum[yon];
        for k in self.kurallar.chunks_exact(4) {
            let yer = usize::from(u16::from_be_bytes([k[1], k[2]]));
            if usize::from(k[0] & 1) == yon && k[3] != 0 && yer >= bas && yer < bas + veri.len() {
                veri[yer - bas] ^= k[3];
                self.bozuldu = true;
            }
        }
        self.konum[yon] += veri.len();
    }
}

/// Gerçek karşı uç + saldırgan. `yukler`: sırayla iki yöne uygulama verisi.
fn arada(istemci: bool, tls12: bool, parca: usize, kurallar: &[u8], yuk: &[u8]) -> Asama {
    let (mut kanal, mut soket) = kanal_ac(istemci);
    let mut karsi = karsi_uc(istemci, tls12);
    let mut bozucu = Bozucu {
        kurallar,
        konum: [0; 2],
        bozuldu: false,
    };
    let (giden_yuk, gelen_yuk) = yuk.split_at(yuk.len() / 2);
    let mut kanala: Vec<u8> = Vec::new();
    let (mut gelen, mut teslim) = (Vec::new(), Vec::new());
    let (mut kuruldu, mut karsi_yazdi, mut yazilan) = (false, false, 0);
    let mut koptu = false;
    // Her tur en az bir bayt taşır ya da durur; sınır sonsuz döngüyü yakalar.
    let mut bos_tur = 0;
    while bos_tur < 4 && !koptu {
        let once = (
            bozucu.konum,
            kanala.len(),
            yazilan,
            teslim.len(),
            gelen.len(),
        );
        if !karsi.is_handshaking() && !karsi_yazdi {
            karsi.writer().write_all(gelen_yuk).expect("karşı yük");
            karsi_yazdi = true;
        }
        while karsi.wants_write() {
            let mut kayit = Vec::new();
            karsi.write_tls(&mut kayit).expect("bellek yazımı");
            bozucu.uygula(0, &mut kayit);
            kanala.extend_from_slice(&kayit);
        }
        let adet = parca.min(kanala.len());
        if let Ok(n) = soket.write(&kanala[..adet]) {
            kanala.drain(..n);
        }
        if kuruldu {
            koptu |= hazir_oku(&mut kanal, &mut teslim);
            if yazilan < giden_yuk.len() {
                match kanal.write(&giden_yuk[yazilan..]) {
                    Ok(n) => yazilan += n,
                    Err(e) => koptu |= e.kind() != ErrorKind::WouldBlock,
                }
            }
            koptu |= kanal.flush().is_err();
        } else {
            match kanal.el_sikis() {
                Ok(bitti) => kuruldu = bitti,
                Err(_) => koptu = true,
            }
        }
        let mut kayit = Vec::new();
        hazir_oku(&mut soket, &mut kayit);
        bozucu.uygula(1, &mut kayit);
        let mut kalan = &kayit[..];
        while !kalan.is_empty() {
            if !matches!(karsi.read_tls(&mut kalan), Ok(n) if n > 0)
                || karsi.process_new_packets().is_err()
            {
                koptu = true;
                break;
            }
            hazir_oku(&mut karsi.reader(), &mut gelen);
        }
        let sonra = (
            bozucu.konum,
            kanala.len(),
            yazilan,
            teslim.len(),
            gelen.len(),
        );
        bos_tur = if once == sonra { bos_tur + 1 } else { 0 };
    }
    assert!(
        gelen_yuk.starts_with(&teslim),
        "bozuk düz metin teslim edildi"
    );
    assert!(
        giden_yuk.starts_with(&gelen),
        "karşı uca bozuk düz metin gitti"
    );
    if kuruldu && istemci {
        let kayit = kanal.istemci_kaydi();
        assert_eq!(kayit.sertifika_sha256, kimlik().sertifika_sha256);
        assert!(!kayit.dogrulandi, "köksüz sertifika PKIX'ten geçti");
        assert_eq!(kayit.sunucu_adi, AD);
        assert!(!kayit.spki_sha256.is_empty());
    }
    if bozucu.bozuldu {
        return Asama::BozukRet;
    }
    assert!(kuruldu && !koptu, "bozulmamış oturum tamamlanmadı");
    assert_eq!((&teslim[..], &gelen[..]), (gelen_yuk, giden_yuk));
    let surum = if tls12 { "TLSv1_2 " } else { "TLSv1_3 " };
    assert!(kanal.tls_bilgisi().starts_with(surum), "sürüm düşürüldü");
    Asama::Tamam
}

/// İlk bayt kip (bit0 istemci, bit1 arada, bit2 TLS 1.2, bit3–5 kural sayısı),
/// ikinci bayt parça boyu. Kalanı ham akış ya da kurallar + uygulama verisi.
pub fn denetle(baytlar: &[u8]) -> Option<Asama> {
    let (&[kip, parca], akis) = baytlar.split_first_chunk::<2>()?;
    let kimlik = kimlik();
    debug_assert!(!kimlik.pem.is_empty());
    let istemci = kip & 1 != 0;
    let parca = if parca == 255 {
        4096
    } else {
        usize::from(parca) + 1
    };
    if kip & 2 == 0 {
        return Some(ham(istemci, parca, akis));
    }
    let kural = (usize::from(kip >> 3 & 7) * 4).min(akis.len());
    let (kurallar, yuk) = akis.split_at(kural);
    Some(arada(istemci, kip & 4 != 0, parca, kurallar, yuk))
}
