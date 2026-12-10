//! Veritabanı adaptörleri ile runtime arasındaki davranışsız veri sözleşmesi.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VeritabaniHatasi {
    pub mesaj: String,
    pub veri: Vec<(String, String)>,
}

/// K-375/RFC-0042: adaptör, etkin son tarihten türettiği `statement_timeout`
/// ya da `lock_timeout` sorguyu iptal ettiğinde bu sınıfı taşır. Yorumlayıcı
/// bu hatayı `C025` değerine değil, son tarihin sahibine `Ç001` olarak çevirir.
pub const SON_TARIH_IPTALI_SINIFI: &str = "db.deadline";

impl VeritabaniHatasi {
    pub fn commit_sonucu_belirsiz_mi(&self) -> bool {
        self.veri
            .iter()
            .any(|(ad, deger)| ad == "hata_sinifi" && deger == "db.commit_unknown")
    }

    pub fn son_tarih_iptali_mi(&self) -> bool {
        self.veri
            .iter()
            .any(|(ad, deger)| ad == "hata_sinifi" && deger == SON_TARIH_IPTALI_SINIFI)
    }
}

/// Okuma hücresinin Zee'ye nasıl verileceği.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OkumaBicimi {
    /// NULL olmayan metin sütunu, olduğu gibi.
    Metin,
    /// K-452 (RFC-0049 G): hücrenin kanonik JSON metni; NULL `null` olur.
    Json,
}

impl OkumaBicimi {
    /// IO izindeki olay adı.
    pub const fn iz_adi(self) -> &'static str {
        match self {
            Self::Metin => "postgresql_oku",
            Self::Json => "postgresql_json_oku",
        }
    }
}

pub type VeritabaniSatiri = Vec<(String, String)>;
pub type VeritabaniSatirlari = Vec<VeritabaniSatiri>;
pub type VeritabaniOkumaSonucu = Result<VeritabaniSatirlari, VeritabaniHatasi>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VeritabaniBildirimi {
    pub hedef: VeritabaniHedefi,
    pub baglanti_degiskeni: String,
    pub gocler: String,
    /// Korumalı web rotalarında doğrulanmış kullanıcıyı tenant kimliğine
    /// çeviren, `şema.işlev` biçimindeki security-definer PostgreSQL işlevi.
    pub istek_baglami_cozucusu: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VeritabaniHedefi {
    pub konak: String,
    pub kapi: u16,
    pub veritabani: String,
}

impl VeritabaniHedefi {
    pub fn ayristir(yazim: &str) -> Result<Self, String> {
        let kalan = yazim
            .strip_prefix("postgresql://")
            .ok_or_else(|| "hedef postgresql:// şemasıyla başlamalı".to_string())?;
        if kalan.contains(['@', '?', '#', '\\']) {
            return Err("hedef kullanıcı, parola, sorgu veya parça taşıyamaz".into());
        }
        let (otorite, veritabani) = kalan
            .split_once('/')
            .ok_or_else(|| "hedef veritabanı adını taşımalı".to_string())?;
        if veritabani.is_empty()
            || veritabani.contains('/')
            || !veritabani
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        {
            return Err("veritabanı adı yalnız ASCII harf, sayı, _ veya - taşımalı".into());
        }
        let (konak, kapi) = if otorite == "[::1]" {
            ("::1", 5432)
        } else if let Some(kapi) = otorite.strip_prefix("[::1]:") {
            (
                "::1",
                kapi.parse::<u16>()
                    .map_err(|_| "geçersiz PostgreSQL kapısı")?,
            )
        } else if let Some((konak, kapi)) = otorite.rsplit_once(':') {
            (
                konak,
                kapi.parse::<u16>()
                    .map_err(|_| "geçersiz PostgreSQL kapısı")?,
            )
        } else {
            (otorite, 5432)
        };
        let dns_gecerli = konak.len() <= 253
            && !konak.is_empty()
            && konak.split('.').all(|etiket| {
                !etiket.is_empty()
                    && etiket.len() <= 63
                    && !etiket.starts_with('-')
                    && !etiket.ends_with('-')
                    && etiket.bytes().all(|bayt| {
                        bayt.is_ascii_lowercase() || bayt.is_ascii_digit() || bayt == b'-'
                    })
            });
        let sayisal_konak = konak
            .split('.')
            .all(|etiket| !etiket.is_empty() && etiket.bytes().all(|bayt| bayt.is_ascii_digit()));
        if konak.parse::<std::net::Ipv4Addr>().is_err()
            && !matches!(konak, "localhost" | "::1")
            && (!dns_gecerli || sayisal_konak)
        {
            return Err(
                "PostgreSQL konağı kanonik küçük ASCII DNS adı, IPv4 veya ::1 olmalı".into(),
            );
        }
        if kapi == 0 {
            return Err("PostgreSQL kapısı 1..65535 arasında olmalı".into());
        }
        Ok(Self {
            konak: konak.to_string(),
            kapi,
            veritabani: veritabani.to_string(),
        })
    }

    pub fn yazimi(&self) -> String {
        let konak = if self.konak == "::1" {
            "[::1]".to_string()
        } else {
            self.konak.clone()
        };
        format!("postgresql://{}:{}/{}", konak, self.kapi, self.veritabani)
    }

    pub fn loopback_mi(&self) -> bool {
        self.konak == "localhost"
            || self.konak == "::1"
            || self
                .konak
                .parse::<std::net::Ipv4Addr>()
                .is_ok_and(|adres| adres.is_loopback())
    }
}
