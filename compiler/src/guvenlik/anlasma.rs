//! K-460 (RFC-0051 Dilim B): X25519 anahtar anlaşması (RFC 7748) ve
//! HKDF-SHA256 türetmesi (RFC 5869). Eğri aritmetiği `curve25519-dalek`,
//! HMAC `hmac` + `sha2` paketlerindedir; burada yalnız bileşim ve ara
//! değerlerin sıfırlanması vardır.

use curve25519_dalek::montgomery::MontgomeryPoint;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

/// X25519 anahtar ve nokta boyu.
pub const X25519_BOYU: usize = 32;
/// Tek HKDF-SHA256 çağrısının sır değerine sığan en büyük çıktısı.
pub const HKDF_AZAMI: usize = 255;

const OZET_BOYU: usize = 32;

/// Özel anahtarın açık anahtarı: taban noktasının sıkıştırılmış skalerle çarpımı.
pub fn x25519_acik(ozel: &[u8; X25519_BOYU]) -> [u8; X25519_BOYU] {
    let mut skaler = *ozel;
    let acik = MontgomeryPoint::mul_base_clamped(skaler).to_bytes();
    skaler.zeroize();
    acik
}

/// Ortak sır. Sonuç sıfırsa (düşük dereceli açık anahtar) `None` döner; karar
/// sabit zamanlı karşılaştırmayla verilir (RFC 7748 §6.1).
pub fn x25519_ortak(
    ozel: &[u8; X25519_BOYU],
    acik: &[u8; X25519_BOYU],
) -> Option<[u8; X25519_BOYU]> {
    let mut skaler = *ozel;
    let mut ortak = MontgomeryPoint(*acik).mul_clamped(skaler).to_bytes();
    skaler.zeroize();
    if bool::from(ortak.ct_eq(&[0u8; X25519_BOYU])) {
        ortak.zeroize();
        return None;
    }
    Some(ortak)
}

/// HMAC her boyda anahtarı kabul eder; `None` yalnız paket sözleşmesi
/// değişirse görülür ve çağırana iç hata olarak taşınır.
fn hmac(anahtar: &[u8], parcalar: &[&[u8]]) -> Option<[u8; OZET_BOYU]> {
    let mut mac = Hmac::<Sha256>::new_from_slice(anahtar).ok()?;
    for parca in parcalar {
        mac.update(parca);
    }
    Some(mac.finalize().into_bytes().into())
}

/// HKDF-SHA256 (çıkar + genişlet). `boy` 1–255 olmalıdır; çağıran denetler.
/// Boş tuz RFC 5869'daki gibi 32 sıfır bayt sayılır.
pub fn hkdf_sha256(girdi: &[u8], tuz: &[u8], bilgi: &[u8], boy: usize) -> Option<Vec<u8>> {
    debug_assert!((1..=HKDF_AZAMI).contains(&boy));
    let sifir_tuz = [0u8; OZET_BOYU];
    let mut prk = hmac(if tuz.is_empty() { &sifir_tuz } else { tuz }, &[girdi])?;
    let mut cikti = Vec::with_capacity(boy + OZET_BOYU);
    let mut onceki = [0u8; OZET_BOYU];
    let mut sayac = 1u8;
    while cikti.len() < boy {
        let blok = if sayac == 1 {
            hmac(&prk, &[bilgi, &[sayac]])
        } else {
            hmac(&prk, &[&onceki, bilgi, &[sayac]])
        };
        let Some(blok) = blok else {
            cikti.zeroize();
            prk.zeroize();
            onceki.zeroize();
            return None;
        };
        cikti.extend_from_slice(&blok);
        onceki = blok;
        sayac = sayac.wrapping_add(1);
    }
    // Fazla baytlar sıfırlanarak kırpılır; kapasite önceden ayrıldığı için
    // tampon yeniden tahsis edilmedi, geride kopya kalmadı.
    cikti[boy..].zeroize();
    cikti.truncate(boy);
    prk.zeroize();
    onceki.zeroize();
    Some(cikti)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn h(onaltilik: &str) -> Vec<u8> {
        crate::kodlama::onaltilik_coz(onaltilik, usize::MAX).expect("vektör")
    }

    fn h32(onaltilik: &str) -> [u8; 32] {
        h(onaltilik).try_into().expect("32 bayt")
    }

    #[test]
    fn x25519_rfc7748_vektorleri() {
        // RFC 7748 §5.2: iki tek adımlı vektör.
        for (skaler, nokta, beklenen) in [
            (
                "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4",
                "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c",
                "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552",
            ),
            (
                "4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d",
                "e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493",
                "95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957",
            ),
        ] {
            assert_eq!(
                x25519_ortak(&h32(skaler), &h32(nokta)),
                Some(h32(beklenen)),
                "{skaler}"
            );
        }
    }

    #[test]
    fn x25519_rfc7748_anahtar_degisimi() {
        // RFC 7748 §6.1: iki ucun açık anahtarları ve ortak sırrı.
        let a = h32("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
        let b = h32("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
        let a_acik = x25519_acik(&a);
        let b_acik = x25519_acik(&b);
        assert_eq!(
            a_acik,
            h32("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a")
        );
        assert_eq!(
            b_acik,
            h32("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f")
        );
        let ortak = h32("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
        assert_eq!(x25519_ortak(&a, &b_acik), Some(ortak));
        assert_eq!(x25519_ortak(&b, &a_acik), Some(ortak));
    }

    #[test]
    fn x25519_dusuk_dereceli_acik_anahtari_reddeder() {
        let ozel = h32("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
        // Sıfır noktası, 1 ve bilinen küçük dereceli bir nokta: ortak sır sıfırdır.
        for nokta in [
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0100000000000000000000000000000000000000000000000000000000000000",
            "e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800",
        ] {
            assert_eq!(x25519_ortak(&ozel, &h32(nokta)), None, "{nokta}");
        }
    }

    #[test]
    fn hkdf_rfc5869_vektorleri() {
        // Test Case 1 (temel), 2 (uzun girdiler) ve 3 (boş tuz ve bilgi).
        let uzun = |bas: u8| (0..80u8).map(|i| bas.wrapping_add(i)).collect::<Vec<u8>>();
        for (girdi, tuz, bilgi, boy, beklenen) in [
            (
                vec![0x0b; 22],
                h("000102030405060708090a0b0c"),
                h("f0f1f2f3f4f5f6f7f8f9"),
                42,
                "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
            ),
            (
                uzun(0x00),
                uzun(0x60),
                uzun(0xb0),
                82,
                "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87",
            ),
            (
                vec![0x0b; 22],
                Vec::new(),
                Vec::new(),
                42,
                "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
            ),
        ] {
            assert_eq!(hkdf_sha256(&girdi, &tuz, &bilgi, boy), Some(h(beklenen)));
        }
    }

    #[test]
    fn hkdf_boy_sinirlarinda_tam_boy_verir_ve_onek_tutarlidir() {
        let tam = hkdf_sha256(b"girdi", b"tuz", b"bilgi", HKDF_AZAMI).expect("hkdf");
        assert_eq!(tam.len(), HKDF_AZAMI);
        for boy in [1, 31, 32, 33, 64, 68] {
            assert_eq!(
                hkdf_sha256(b"girdi", b"tuz", b"bilgi", boy).as_deref(),
                Some(&tam[..boy])
            );
        }
    }
}
