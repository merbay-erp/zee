//! K-449 (RFC-0049 C): `makine anahtarı gerekli` rotasının rota öncesi kimlik
//! kararı.
//!
//! Adaptör `Authorization: Bearer` değerini çözer ve yalnız SHA-256 özetini
//! verir; ham anahtar hiçbir zaman Zee değeri, IO izi alanı ya da tanı parçası
//! olmaz. Karar sırası: kimlik yok → 401; başarısız kova dolu → 429; çözücü
//! özetle çağrılır; kaydın `özet` alanı sabit zamanda aynı olmalı ve `kimlik`
//! dolu olmalıdır, aksi kovayı artırır ve 401 olur; başarılı kova dolu → 429.

use super::*;

/// Bearer anahtarının adaptörde hesaplanan özeti ve bildirilen çözücü.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MakineAnahtari {
    /// Küçük harf onaltılık SHA-256; Zee'nin `sha256 özeti` ile aynı yazım.
    pub ozet: String,
    /// Projenin `makine_anahtarı_çözücüsü` bildirimi.
    pub cozucu: Option<String>,
}

/// 401 gövdesi: anahtarın varlığından bağımsız tek sabit metin.
pub const MAKINE_KIMLIK_REDDI: &str = "makine anahtarı doğrulanamadı";

/// RFC 6750 §2.1 `Bearer b64token`. 32 karakterden kısa değer tahmin
/// edilebilir sayılır ve anahtar değildir; üst sınır 512 karakterdir.
pub fn bearer_ozeti(deger: &str) -> Option<String> {
    let (sema, anahtar) = deger.trim().split_once(' ')?;
    let anahtar = anahtar.trim_start_matches(' ');
    let govde = anahtar.trim_end_matches('=');
    let gecerli = sema.eq_ignore_ascii_case("Bearer")
        && (32..=512).contains(&anahtar.len())
        && !govde.is_empty()
        && govde
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b));
    gecerli.then(|| crate::guvenlik::sha256_hex(anahtar.as_bytes()))
}

/// Çözücünün kaydı; tanımsız çözücü ve sözlük dışı sonuç "kayıt yok"tur.
fn kaydi_coz(
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    anahtar: &MakineAnahtari,
    satir: usize,
) -> Result<Option<Vec<(String, Deger)>>, Tani> {
    let Some(islem) = anahtar
        .cozucu
        .as_ref()
        .and_then(|ad| program.program().islemler.get(ad))
    else {
        return Ok(None);
    };
    let mut yerel = Ortam::default();
    if let [parametre] = islem.parametreler.as_slice() {
        let ozet = Deger::Metin(anahtar.ozet.clone());
        ortama_yaz(&mut yerel, &parametre.ad, ozet, satir)?;
    }
    let sonuc = blok_calistir(&islem.govde, &mut yerel, program, io, 1);
    heap_butcesini_iade_et(ortam_iade_bayti(&yerel));
    Ok(match sonuc? {
        Akis::Don(Deger::Sozluk(alanlar)) => Some(alanlar),
        _ => None,
    })
}

/// Kaydı doğrular; `özet` alanı rotaya verilmez.
fn oturuma_cevir(mut alanlar: Vec<(String, Deger)>, ozet: &str) -> Option<(String, Deger)> {
    let metin = |ad: &str| {
        alanlar.iter().find_map(|(anahtar, deger)| match deger {
            Deger::Metin(metin) if anahtar == ad => Some(metin.clone()),
            _ => None,
        })
    };
    let kayitli = metin("özet").unwrap_or_default();
    let kimlik = metin("kimlik").filter(|kimlik| !kimlik.is_empty());
    if !crate::guvenlik::sabit_zamanli_esit(&kayitli, ozet) {
        return None;
    }
    let kimlik = kimlik?;
    alanlar.retain(|(ad, _)| ad != "özet" && ad != "kimlik_türü");
    alanlar.push(("kimlik_türü".into(), Deger::Metin("makine_anahtarı".into())));
    Some((kimlik, Deger::Sozluk(alanlar)))
}

/// `Some(oturum)` rotanın çalışacağını, `None` 401/429 yanıtının adaptöre
/// gönderildiğini söyler.
pub(super) fn kimligi_coz(
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Option<Deger>, Tani> {
    let Some(anahtar) = io.makine_anahtari() else {
        io.makine_kimlik_reddi_gonder();
        return Ok(None);
    };
    let kova = format!("makine:{}", anahtar.ozet);
    if let Err(saniye) = io.dav_kovasi(DavKova::Bak, &kova) {
        io.dav_kova_reddi_gonder(saniye);
        return Ok(None);
    }
    let kayit = kaydi_coz(program, io, &anahtar, satir)?
        .and_then(|alanlar| oturuma_cevir(alanlar, &anahtar.ozet));
    let Some((kimlik, oturum)) = kayit else {
        match io.dav_kovasi(DavKova::Basarisiz, &kova) {
            Err(saniye) => io.dav_kova_reddi_gonder(saniye),
            Ok(()) => io.makine_kimlik_reddi_gonder(),
        }
        return Ok(None);
    };
    if let Err(saniye) = io.dav_kovasi(DavKova::Basarili, &format!("makine:{kimlik}")) {
        io.dav_kova_reddi_gonder(saniye);
        return Ok(None);
    }
    Ok(Some(oturum))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn bearer_yalniz_rfc6750_bicimini_ve_yeterli_uzunlugu_kabul_eder() {
        let anahtar = "aZ09-._~+/".repeat(4);
        let beklenen = crate::guvenlik::sha256_hex(anahtar.as_bytes());
        for deger in [format!("Bearer {anahtar}"), format!(" bearer  {anahtar} ")] {
            assert_eq!(bearer_ozeti(&deger).as_deref(), Some(beklenen.as_str()));
        }
        assert!(bearer_ozeti(&format!("Bearer {anahtar}==")).is_some());
        for kotu in [
            String::new(),
            anahtar.clone(),
            format!("Basic {anahtar}"),
            format!("Bearer {}", "a".repeat(31)),
            format!("Bearer {}", "a".repeat(513)),
            format!("Bearer {}", "=".repeat(40)),
            format!("Bearer {anahtar} {anahtar}"),
            format!("Bearer {anahtar}ş"),
            format!("Bearer {}=a", "a".repeat(40)),
        ] {
            assert!(bearer_ozeti(&kotu).is_none(), "{kotu}");
        }
    }

    #[test]
    fn kayit_ozeti_uyusmazsa_ya_da_kimlik_bossa_oturum_acilmaz() {
        let ozet = "a".repeat(64);
        let kayit = |o: &str, k: &str| {
            vec![
                ("özet".to_string(), Deger::Metin(o.into())),
                ("kimlik".to_string(), Deger::Metin(k.into())),
                ("kimlik_türü".to_string(), Deger::Metin("yönetici".into())),
            ]
        };
        assert!(oturuma_cevir(Vec::new(), &ozet).is_none());
        assert!(oturuma_cevir(kayit("", "7"), &ozet).is_none());
        assert!(oturuma_cevir(kayit(&"b".repeat(64), "7"), &ozet).is_none());
        assert!(oturuma_cevir(kayit(&ozet, ""), &ozet).is_none());
        let (kimlik, oturum) = oturuma_cevir(kayit(&ozet, "7"), &ozet).expect("geçerli kayıt");
        assert_eq!(kimlik, "7");
        let Deger::Sozluk(alanlar) = oturum else {
            panic!("sözlük beklenir")
        };
        let yazim: Vec<_> = alanlar.iter().map(|(ad, _)| ad.as_str()).collect();
        assert_eq!(yazim, ["kimlik", "kimlik_türü"]);
        assert!(matches!(&alanlar[1].1, Deger::Metin(m) if m == "makine_anahtarı"));
    }
}
