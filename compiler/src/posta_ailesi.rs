//! K-444 (ADR-183): posta/DKIM ailesinin arayüzü. Yorumlayıcı posta
//! altyapısını (`eposta`, `dkim_imza`, `dkim_kripto`, `kamu_son_ekleri`) yalnız
//! bu modülden görür; yeni posta işlevi `GirdiCikti`ya değil `PostaIo`ya girer.
//! Saf DKIM işlemlerinin tarayıcı (wasm) reddi de buradadır.

#[cfg(not(target_arch = "wasm32"))]
pub use crate::dkim_imza::DkimAnahtarDeposu;
#[cfg(not(target_arch = "wasm32"))]
pub use crate::dkim_kripto::{govde_ozetini_akit, GovdeKipi};
pub use crate::eposta::sonuc::{PostaHatasi, POSTA_ASAMALARI, POSTA_TURLERI};
pub(crate) use crate::eposta::GONDERIM_HATASI;
pub use crate::eposta::{adres_gecerli, EpostaAyari, MIME_EK_REDDI_ONEKI};
pub use crate::kamu_son_ekleri::KamuSonEkleri;

/// K-232: MIME metadata ve host tarafından sınırlandırılan ek yolları.
/// Native olmayan adaptör bu gönderimi bilinçli olarak desteklemez.
pub struct MimeGonderim<'a> {
    pub html: &'a str,
    pub yanit_adresi: &'a str,
    pub ekler: &'a [String],
    pub zaman_asimi_ms: i64,
}

/// Programın posta ve DKIM dünyası. Desteklemeyen adaptör varsayılan reddi kullanır.
pub trait PostaIo {
    /// K-390 B1b: proje `kamu_son_ekleri` listesine göre RFC 7489 kurumsal alanı.
    fn kurumsal_alan(&mut self, _ad: &str) -> Result<String, String> {
        Err("proje `kamu_son_ekleri` bildirmiyor".into())
    }

    /// K-210: SMTP ile düz metin e-posta gönderir; başarıda 1. `baglanti`
    /// verilmezse proje bildirimindeki ortam değişkeni kullanılır.
    /// K-371: `zaman_asimi_ms` 20 sn tavanı ile dış son tarihin kalanının
    /// küçüğüdür; native gönderim tek mutlak bütçeyi bunun içinde tutar.
    fn eposta_gonder(
        &mut self,
        _baglanti: Option<&str>,
        _alici: &str,
        _konu: &str,
        _govde: &str,
        _zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        Err("IO adaptörü e-posta göndermiyor".into())
    }

    /// K-232: ekli ileti native host'ta; default/WASM adaptör göndermez.
    fn eposta_mime_gonder(
        &mut self,
        _baglanti: Option<&str>,
        _alici: &str,
        _konu: &str,
        _govde: &str,
        _secenek: &MimeGonderim<'_>,
    ) -> Result<i64, String> {
        Err("Native MIME e-posta adaptörü desteklenmiyor".into())
    }

    /// K-397 B3 (ZM-F046): dosyanın `bas` baytından başlayan gövdesinin `kip`
    /// (simple/relaxed) kanonik akışlı `bh=` özeti. Hata metni: tam
    /// `veri_bozuk` (LF'siz CR), `sınır: …` (32 MiB), `aralık: …` (baş/kip).
    fn dosya_dkim_govde_ozeti(
        &mut self,
        _yol: &str,
        _bas: i64,
        _kip: &str,
    ) -> Result<String, String> {
        Err("IO adaptörü DKIM dosya gövde özetini desteklemiyor".into())
    }

    /// K-397 B3: proje `dkim_anahtarları` anahtarıyla imza girdisini imzalar
    /// → `b=`. Hata DKIM C034 `tür` değeridir (anahtar baytı taşımaz).
    fn dkim_imzala(
        &mut self,
        _anahtar: &str,
        _algoritma: &str,
        _veri: &str,
    ) -> Result<String, String> {
        Err("anahtar_bilinmiyor".into())
    }
}

/// C034 reddi: Hata verisindeki `tür` ve kullanıcı iletisi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostaReddi {
    pub tur: &'static str,
    pub mesaj: &'static str,
}

/// Tek DKIM doğrulaması; `tuttu == false` DKIM `fail`tir, hata değil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DkimDogrulamasi {
    pub tuttu: bool,
    pub algoritma: &'static str,
    pub bit: usize,
}

#[cfg(not(target_arch = "wasm32"))]
mod dkim {
    use super::{DkimDogrulamasi, PostaReddi};
    use crate::dkim_kripto::{DkimAlgoritmasi, DkimHatasi};

    impl From<DkimHatasi> for PostaReddi {
        fn from(hata: DkimHatasi) -> Self {
            Self {
                tur: hata.turu(),
                mesaj: hata.mesaji(),
            }
        }
    }

    /// Kanonik gövdenin `bh=` özeti.
    pub fn dkim_govde_ozeti(govde: &str) -> Result<String, PostaReddi> {
        Ok(crate::dkim_kripto::govde_ozeti(govde)?)
    }

    pub fn dkim_dogrula(
        algoritma: &str,
        p: &str,
        veri: &str,
        b: &str,
    ) -> Result<DkimDogrulamasi, PostaReddi> {
        let sonuc = crate::dkim_kripto::base64_imzayi_dogrula(algoritma, p, veri, b)?;
        Ok(DkimDogrulamasi {
            tuttu: sonuc.tuttu,
            algoritma: sonuc.algoritma.adi(),
            bit: sonuc.bit,
        })
    }

    /// K-397 B3 (ADR-174): imza kâhini önlemi. `a=` Zee'nin verdiği
    /// algoritmayla aynı olmalı; başarı algoritmanın kanonik adıdır.
    pub fn dkim_imza_istegini_denetle(
        veri: &str,
        algoritma: &str,
    ) -> Result<&'static str, PostaReddi> {
        let istenen = DkimAlgoritmasi::ayristir(algoritma)?;
        let etiketler = crate::dkim_imza::imza_girdisini_denetle(veri)?;
        if etiketler.algoritma != istenen {
            return Err(DkimHatasi::GirdiGecersiz(
                "DKIM-Signature `a=` değeri imzalama algoritmasıyla aynı değil",
            )
            .into());
        }
        Ok(istenen.adi())
    }

    /// Adaptör sınırında taşınan `tür` değerinin reddi; tanınmıyorsa `None`.
    pub fn dkim_imza_reddi(tur: &str) -> Option<PostaReddi> {
        DkimHatasi::turden(tur).map(Into::into)
    }
}

#[cfg(target_arch = "wasm32")]
mod dkim {
    use super::{DkimDogrulamasi, PostaReddi};

    const fn yok(mesaj: &'static str) -> PostaReddi {
        PostaReddi {
            tur: "desteklenmiyor",
            mesaj,
        }
    }

    pub fn dkim_govde_ozeti(_govde: &str) -> Result<String, PostaReddi> {
        Err(yok("DKIM gövde özeti tarayıcı oyun alanında yok"))
    }

    pub fn dkim_dogrula(
        _algoritma: &str,
        _p: &str,
        _veri: &str,
        _b: &str,
    ) -> Result<DkimDogrulamasi, PostaReddi> {
        Err(yok("DKIM doğrulaması tarayıcı oyun alanında yok"))
    }

    pub fn dkim_imza_istegini_denetle(
        _veri: &str,
        _algoritma: &str,
    ) -> Result<&'static str, PostaReddi> {
        Err(yok("DKIM imzası tarayıcı oyun alanında yok"))
    }

    pub fn dkim_imza_reddi(_tur: &str) -> Option<PostaReddi> {
        None
    }
}

pub use dkim::{dkim_dogrula, dkim_govde_ozeti, dkim_imza_istegini_denetle, dkim_imza_reddi};
