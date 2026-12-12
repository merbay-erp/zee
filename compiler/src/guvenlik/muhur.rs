//! K-460 (RFC-0051 Dilim C): RFC 8439 ChaCha20-Poly1305 mühürleme ve açma.
//! Şifreleme ve doğrulama `chacha20poly1305` paketindedir; burada yalnız
//! girdi biçimi ve tek adlı hata vardır.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

/// Anahtar boyu.
pub const ANAHTAR_BOYU: usize = 32;
/// Nonce boyu.
pub const NONCE_BOYU: usize = 12;
/// Çıktının sonundaki doğrulama etiketinin boyu.
pub const ETIKET_BOYU: usize = 16;

/// Açık metni mühürler: şifreli metin ‖ 16 baytlık etiket. `None` yalnız
/// paketin iç sınırı aşılırsa görülür; çağıran boyu önceden denetler.
pub fn muhurle(
    anahtar: &[u8; ANAHTAR_BOYU],
    nonce: &[u8; NONCE_BOYU],
    ek: &[u8],
    acik: &[u8],
) -> Option<Vec<u8>> {
    ChaCha20Poly1305::new(&Key::from(*anahtar))
        .encrypt(&Nonce::from(*nonce), Payload { msg: acik, aad: ek })
        .ok()
}

/// Mührü doğrulayıp açar. Yanlış anahtar, nonce, ek veri, bozuk şifreli metin
/// ya da etiket ayırt edilmeden `None` verir; doğrulanmamış bayt dönmez.
pub fn ac(
    anahtar: &[u8; ANAHTAR_BOYU],
    nonce: &[u8; NONCE_BOYU],
    ek: &[u8],
    muhur: &[u8],
) -> Option<Vec<u8>> {
    if muhur.len() < ETIKET_BOYU {
        return None;
    }
    ChaCha20Poly1305::new(&Key::from(*anahtar))
        .decrypt(
            &Nonce::from(*nonce),
            Payload {
                msg: muhur,
                aad: ek,
            },
        )
        .ok()
}

#[cfg(test)]
mod testler {
    use super::*;

    fn h(onaltilik: &str) -> Vec<u8> {
        crate::kodlama::onaltilik_coz(onaltilik, usize::MAX).expect("vektör")
    }

    // RFC 8439 §2.8.2.
    const ANAHTAR: &str = "808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f";
    const NONCE: &str = "070000004041424344454647";
    const EK: &str = "50515253c0c1c2c3c4c5c6c7";
    const ACIK: &[u8] = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    const SIFRELI: &str = "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116";
    const ETIKET: &str = "1ae10b594f09e26a7e902ecbd0600691";

    fn girdiler() -> ([u8; 32], [u8; 12], Vec<u8>) {
        (
            h(ANAHTAR).try_into().expect("anahtar"),
            h(NONCE).try_into().expect("nonce"),
            h(EK),
        )
    }

    #[test]
    fn rfc8439_vektorunu_muhurler_ve_acar() {
        let (anahtar, nonce, ek) = girdiler();
        let muhur = muhurle(&anahtar, &nonce, &ek, ACIK).expect("mühür");
        assert_eq!(muhur, [h(SIFRELI), h(ETIKET)].concat());
        assert_eq!(ac(&anahtar, &nonce, &ek, &muhur).as_deref(), Some(ACIK));
    }

    #[test]
    fn her_bozulma_ayni_reddi_verir() {
        let (anahtar, nonce, ek) = girdiler();
        let muhur = muhurle(&anahtar, &nonce, &ek, ACIK).expect("mühür");
        let mut baska_anahtar = anahtar;
        baska_anahtar[0] ^= 1;
        let mut baska_nonce = nonce;
        baska_nonce[11] ^= 1;
        assert_eq!(ac(&baska_anahtar, &nonce, &ek, &muhur), None);
        assert_eq!(ac(&anahtar, &baska_nonce, &ek, &muhur), None);
        assert_eq!(ac(&anahtar, &nonce, b"baska ek", &muhur), None);
        assert_eq!(ac(&anahtar, &nonce, &[], &muhur), None);
        // Şifreli metnin ve etiketin her baytında tek bit.
        for konum in [
            0,
            muhur.len() / 2,
            muhur.len() - ETIKET_BOYU,
            muhur.len() - 1,
        ] {
            let mut bozuk = muhur.clone();
            bozuk[konum] ^= 0x80;
            assert_eq!(ac(&anahtar, &nonce, &ek, &bozuk), None, "{konum}");
        }
        // Kırpılmış ve etiketten kısa girdi.
        assert_eq!(ac(&anahtar, &nonce, &ek, &muhur[..muhur.len() - 1]), None);
        assert_eq!(ac(&anahtar, &nonce, &ek, &muhur[..ETIKET_BOYU - 1]), None);
        assert_eq!(ac(&anahtar, &nonce, &ek, &[]), None);
    }

    #[test]
    fn bos_acik_metin_yalniz_etiket_uretir() {
        let (anahtar, nonce, ek) = girdiler();
        let muhur = muhurle(&anahtar, &nonce, &ek, &[]).expect("mühür");
        assert_eq!(muhur.len(), ETIKET_BOYU);
        assert_eq!(ac(&anahtar, &nonce, &ek, &muhur), Some(Vec::new()));
    }
}
