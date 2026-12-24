//! K-545 (RFC-0056): SMTP teslim sonucunun sır taşımayan sınıfı ve
//! taşıyıcının aşama izleyicisi.

/// K-545 (RFC-0056): SMTP gönderim hatasının sır taşımayan sınıfı. Adaptör
/// sonucu `Err(String)` içinde bu kodlamayla taşır; yorumlayıcı çözer ve
/// `hatanın verisi` alanlarına yazar. Sunucu metni, adres, konu ve kimlik
/// bilgisi kodlamaya girmez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostaHatasi {
    pub tur: &'static str,
    pub asama: &'static str,
    /// Yalnız `geçici_ret` ve `kalıcı_ret` için doğrulanmış 400–599 yanıt kodu.
    pub kod: Option<u16>,
}

/// Kapalı `tür` kümesi (spec/23 "SMTP teslim sonucu").
pub const POSTA_TURLERI: &[&str] = &[
    "geçersiz",
    "ek_reddi",
    "sınır",
    "bağlantı",
    "tls",
    "protokol",
    "geçici_ret",
    "kalıcı_ret",
    "teslim_belirsiz",
];

/// Kapalı `aşama` kümesi.
pub const POSTA_ASAMALARI: &[&str] = &[
    "hazırlık",
    "bağlantı",
    "tls",
    "kimlik",
    "gönderen",
    "alıcı",
    "veri",
    "kabul",
];

const POSTA_HATASI_ONEKI: &str = "\u{0}posta-sonucu\u{0}";

impl PostaHatasi {
    pub fn yeni(tur: &'static str, asama: &'static str, kod: Option<u16>) -> Self {
        Self { tur, asama, kod }
    }

    /// `gorunen` kullanıcıya gösterilebilecek sabit metindir (boş olabilir).
    pub fn kodla(&self, gorunen: &str) -> String {
        let kod = self.kod.map_or_else(|| "-".to_string(), |k| k.to_string());
        format!(
            "{POSTA_HATASI_ONEKI}{}|{}|{kod}\u{0}{gorunen}",
            self.tur, self.asama
        )
    }

    /// Kodlanmış hatayı çözer; kapalı kümelerin dışındaki her değer reddedilir.
    pub fn coz(ham: &str) -> Option<(Self, &str)> {
        let (alanlar, gorunen) = ham.strip_prefix(POSTA_HATASI_ONEKI)?.split_once('\u{0}')?;
        let mut parca = alanlar.split('|');
        let (tur, asama, kod) = (parca.next()?, parca.next()?, parca.next()?);
        if parca.next().is_some() {
            return None;
        }
        let tur = *POSTA_TURLERI.iter().find(|aday| **aday == tur)?;
        let asama = *POSTA_ASAMALARI.iter().find(|aday| **aday == asama)?;
        let kod = match kod {
            "-" => None,
            sayi => Some(
                sayi.parse::<u16>()
                    .ok()
                    .filter(|k| (400..600).contains(k))?,
            ),
        };
        if kod.is_some() != matches!(tur, "geçici_ret" | "kalıcı_ret") {
            return None;
        }
        Some((Self { tur, asama, kod }, gorunen))
    }

    /// Kodlanmış hatanın sınıfını koruyup görünen metnini değiştirir.
    pub fn gorunenle(ham: String, gorunen: &str) -> String {
        match Self::coz(&ham) {
            Some((hata, _)) => hata.kodla(gorunen),
            None => ham,
        }
    }
}

/// K-545: gönderimin hangi aşamada ve hangi yanıtla durduğunu izler. Sır
/// taşımaz: aşama adı, doğrulanmış yanıt kodu ve ileti sonunun yazılmaya
/// başlanıp başlanmadığı.
#[derive(Debug)]
pub(crate) struct GonderimDurumu {
    asama: std::cell::Cell<&'static str>,
    pub(super) kod: std::cell::Cell<Option<u16>>,
    bitis: std::cell::Cell<bool>,
    tur: std::cell::Cell<Option<&'static str>>,
}

impl GonderimDurumu {
    pub(crate) fn yeni() -> std::rc::Rc<Self> {
        std::rc::Rc::new(Self {
            asama: std::cell::Cell::new("hazırlık"),
            kod: std::cell::Cell::new(None),
            bitis: std::cell::Cell::new(false),
            tur: std::cell::Cell::new(None),
        })
    }

    pub(crate) fn asama(&self, asama: &'static str) {
        self.asama.set(asama);
    }

    /// Yerel bir ret nedeni (`sınır`, `tls`) yanıt kodundan önce gelir.
    pub(crate) fn tur(&self, tur: &'static str) {
        self.tur.set(Some(tur));
    }

    /// İleti sonu yazılmaya başlandı: bundan sonra kesin yanıt gelmeyen her
    /// durum teslim belirsizliğidir.
    pub(crate) fn bitis_basladi(&self) {
        self.asama.set("kabul");
        self.bitis.set(true);
    }

    /// Başarısız gönderimin sınıfı. 4xx ve 5xx kesin rettir; ileti sonu
    /// yazıldıktan sonra kesin yanıt yoksa sonuç bilinemez.
    pub(crate) fn hata(&self) -> PostaHatasi {
        let asama = self.asama.get();
        match self.kod.get() {
            Some(kod @ 400..=499) => PostaHatasi::yeni("geçici_ret", asama, Some(kod)),
            Some(kod @ 500..=599) => PostaHatasi::yeni("kalıcı_ret", asama, Some(kod)),
            _ if self.bitis.get() => PostaHatasi::yeni("teslim_belirsiz", asama, None),
            Some(_) => PostaHatasi::yeni("protokol", asama, None),
            None => {
                let tur = self.tur.get().unwrap_or(match asama {
                    "hazırlık" => "geçersiz",
                    "tls" => "tls",
                    _ => "bağlantı",
                });
                PostaHatasi::yeni(tur, asama, None)
            }
        }
    }
}
