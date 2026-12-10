//! K-440 (GB-177): anahtar taşıyan süreç çekirdek dökümü bırakmaz.
//!
//! DKIM, TLS ve uygulama parolası anahtarları ile oturum belirteçleri süreç
//! belleğindedir. Çökme dökümü onları diske yazardı. Sınır çekirdeğin
//! `RLIMIT_CORE` değeridir: yumuşak ve sert sınır sıfırlanır, çocuk süreçler
//! devralır ve ayrıcalıksız süreç geri yükseltemez.

use super::{KaynakGirdisi, WebModu};

/// Üretim web profili ya da özel anahtar bildiren proje.
pub(super) fn gerekli_mi(girdi: &KaynakGirdisi, web_modu: &WebModu) -> bool {
    matches!(web_modu, WebModu::GuvenliProxy { .. })
        || girdi.proje.as_ref().is_some_and(|proje| {
            let bildirim = proje.ana_bildirim();
            !bildirim.dkim_anahtarlari.is_empty()
                || !bildirim.uygulama_parolasi_anahtarlari.is_empty()
                || bildirim.baglanti.tls.is_some()
        })
}

#[cfg(unix)]
pub(super) fn kapat() -> Result<(), String> {
    let sifir = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `sifir` çağrı boyunca geçerli, tam kurulmuş bir `rlimit` değeridir.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &sifir) } == 0 {
        return Ok(());
    }
    Err(format!(
        "çekirdek dökümü kapatılamadı: {}",
        std::io::Error::last_os_error()
    ))
}

/// Windows'ta süreç başına çekirdek dökümü sınırı yoktur; WER ayarı işletmenindir.
#[cfg(not(unix))]
pub(super) fn kapat() -> Result<(), String> {
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn yumusak_ve_sert_sinir_sifirlanir() {
        super::kapat().expect("sınır düşürme ayrıcalık istemez");
        let mut sinir = libc::rlimit {
            rlim_cur: 1,
            rlim_max: 1,
        };
        // SAFETY: `sinir` yazılabilir ve çağrı boyunca geçerlidir.
        let sonuc = unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut sinir) };
        assert_eq!((sonuc, sinir.rlim_cur, sinir.rlim_max), (0, 0, 0));
    }
}
