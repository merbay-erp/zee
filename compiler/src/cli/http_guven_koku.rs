//! K-450 (RFC-0049 D): `http_test_güven_kökü` dosyasının açılış okuması.
//! K-552: `e_posta_test_güven_kökü` aynı dosya sınırlarıyla okunur.
use super::KaynakGirdisi;
use dil::ag_istemcisi::TestGuvenKoku;
use dil::eposta::test_koku::SmtpTestKoku;
use dil::proje::HttpTestGuvenKoku;

const AZAMI_PEM_BAYTI: u64 = 64 * 1024;

/// Bildirim varsa kök kaynak yürütülmeden yüklenir; yüklenemezse süreç
/// başlamaz. Sembolik bağla proje dışına çıkan yol reddedilir.
pub(super) fn yukle(girdi: &KaynakGirdisi) -> Result<Option<TestGuvenKoku>, String> {
    oku(girdi, "http_test_güven_kökü", |b| {
        b.http_test_guven_koku.as_ref()
    })?
    .map(|(bildirim, pem)| {
        TestGuvenKoku::pemden(bildirim.hedef.clone(), &pem)
            .map_err(|neden| hata("http_test_güven_kökü", bildirim, neden))
    })
    .transpose()
}

/// K-552: kök yalnız bildirilen loopback SMTP hedefinde kullanılır.
pub(super) fn eposta_yukle(girdi: &KaynakGirdisi) -> Result<Option<SmtpTestKoku>, String> {
    oku(girdi, "e_posta_test_güven_kökü", |b| {
        b.eposta_test_guven_koku.as_ref()
    })?
    .map(|(bildirim, pem)| {
        let hedef = &bildirim.hedef;
        let ortuk = hedef.semasi() == dil::yetkinlik::AgSemasi::Smtps;
        SmtpTestKoku::pemden(ortuk, hedef.konagi(), hedef.kapisi(), &pem)
            .map_err(|neden| hata("e_posta_test_güven_kökü", bildirim, neden))
    })
    .transpose()
}

fn hata(alan: &str, bildirim: &HttpTestGuvenKoku, neden: &str) -> String {
    format!("{alan} \"{}\": {neden}", bildirim.yol)
}

fn oku<'a>(
    girdi: &'a KaynakGirdisi,
    alan: &str,
    sec: impl Fn(&'a dil::proje::ProjeBildirimi) -> Option<&'a HttpTestGuvenKoku>,
) -> Result<Option<(&'a HttpTestGuvenKoku, Vec<u8>)>, String> {
    use std::io::Read;
    let Some(proje) = girdi.proje.as_ref() else {
        return Ok(None);
    };
    let Some(bildirim) = sec(proje.ana_bildirim()) else {
        return Ok(None);
    };
    let okunamadi = |_| hata(alan, bildirim, "okunamadı");
    let kok = proje.ana_kok().canonicalize().map_err(okunamadi)?;
    let yol = kok.join(&bildirim.yol).canonicalize().map_err(okunamadi)?;
    if !yol.starts_with(&kok) || !yol.is_file() {
        return Err(hata(alan, bildirim, "proje içinde normal dosya değil"));
    }
    let mut pem = Vec::new();
    std::fs::File::open(&yol)
        .and_then(|dosya| dosya.take(AZAMI_PEM_BAYTI + 1).read_to_end(&mut pem))
        .map_err(okunamadi)?;
    if pem.len() as u64 > AZAMI_PEM_BAYTI {
        return Err(hata(alan, bildirim, "64 KiB sınırını aşıyor"));
    }
    Ok(Some((bildirim, pem)))
}
