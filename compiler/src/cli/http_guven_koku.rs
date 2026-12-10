//! K-450 (RFC-0049 D): `http_test_güven_kökü` dosyasının açılış okuması.
use super::KaynakGirdisi;
use dil::ag_istemcisi::TestGuvenKoku;

const AZAMI_PEM_BAYTI: u64 = 64 * 1024;

/// Bildirim varsa kök kaynak yürütülmeden yüklenir; yüklenemezse süreç
/// başlamaz. Sembolik bağla proje dışına çıkan yol reddedilir.
pub(super) fn yukle(girdi: &KaynakGirdisi) -> Result<Option<TestGuvenKoku>, String> {
    use std::io::Read;
    let Some(proje) = girdi.proje.as_ref() else {
        return Ok(None);
    };
    let Some(bildirim) = proje.ana_bildirim().http_test_guven_koku.as_ref() else {
        return Ok(None);
    };
    let hata = |neden: &str| format!("http_test_güven_kökü \"{}\": {neden}", bildirim.yol);
    let okunamadi = |_| hata("okunamadı");
    let kok = proje.ana_kok().canonicalize().map_err(okunamadi)?;
    let yol = kok.join(&bildirim.yol).canonicalize().map_err(okunamadi)?;
    if !yol.starts_with(&kok) || !yol.is_file() {
        return Err(hata("proje içinde normal dosya değil"));
    }
    let mut pem = Vec::new();
    std::fs::File::open(&yol)
        .and_then(|dosya| dosya.take(AZAMI_PEM_BAYTI + 1).read_to_end(&mut pem))
        .map_err(okunamadi)?;
    if pem.len() as u64 > AZAMI_PEM_BAYTI {
        return Err(hata("64 KiB sınırını aşıyor"));
    }
    TestGuvenKoku::pemden(bildirim.hedef.clone(), &pem)
        .map(Some)
        .map_err(hata)
}
