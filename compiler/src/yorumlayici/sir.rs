//! K-460 (RFC-0051 Dilim A): sır değeri. Anahtar malzemesi `Baytlar` yerine bu
//! türde taşınır: tampon düşerken sıfırlanır, eşitlik sabit zamanlıdır ve
//! hata ayıklama çıktısı içeriği de boyu da göstermez. İçeriğe yalnız
//! `ifşa edilmiş baytları` özelliği ile çıkılır.

use super::*;
use zeroize::Zeroize;

/// Bir sır değerinin taşıyabileceği en çok bayt.
pub(crate) const SIR_AZAMI: usize = 255;

/// 1–255 baytlık anahtar malzemesi. Her kopya ayrı tampondur ve ayrı sıfırlanır.
pub struct SirDegeri(Vec<u8>);

impl SirDegeri {
    /// Tamponu sahiplenir; boy sınırı çağıranın sorumluluğundadır.
    pub(crate) fn yeni(baytlar: Vec<u8>) -> Self {
        Self(baytlar)
    }

    pub(crate) fn ac(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for SirDegeri {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl Clone for SirDegeri {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl PartialEq for SirDegeri {
    fn eq(&self, diger: &Self) -> bool {
        super::baytlar::esit(&self.0, &diger.0)
    }
}

impl std::fmt::Debug for SirDegeri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<sır>")
    }
}

/// Bu modülün değerlendirdiği (özellik, değer) çiftleri.
pub(super) fn kapsar(ozellik: &Ozellik, deger: &Deger) -> bool {
    matches!(
        (ozellik, deger),
        (Ozellik::Sirri, Deger::Baytlar(_)) | (Ozellik::IfsaEdilmisBaytlari, Deger::Sir(_))
    )
}

fn boy_hatasi(satir: usize) -> Tani {
    Tani::yeni(
        "C028",
        "Sır 1 ile 255 bayt arasında olmalı.".into(),
        satir,
        1,
        1,
    )
}

pub(super) fn ozellik(ozellik: Ozellik, deger: Deger, satir: usize) -> Result<Deger, Tani> {
    match (ozellik, deger) {
        // Kaynak `Baytlar` yerinde kalır ve sıfırlanmaz; sır onun kopyasıdır.
        (Ozellik::Sirri, Deger::Baytlar(baytlar)) => {
            if !(1..=SIR_AZAMI).contains(&baytlar.len()) {
                return Err(boy_hatasi(satir));
            }
            Ok(Deger::Sir(SirDegeri::yeni(baytlar)))
        }
        // Tek bilinçli çıkış: dönen `Baytlar` artık sıfırlanmaz.
        (Ozellik::IfsaEdilmisBaytlari, Deger::Sir(sir)) => Ok(Deger::Baytlar(sir.ac().to_vec())),
        _ => Err(ic_hata(satir)),
    }
}

/// `<n> rastgele sır`: işletim sistemi üretecinden; boy 1–255, hata C028.
pub(super) fn rastgele(io: &mut dyn GirdiCikti, adet: i64, satir: usize) -> Result<Deger, Tani> {
    let adet = usize::try_from(adet)
        .ok()
        .filter(|adet| (1..=SIR_AZAMI).contains(adet))
        .ok_or_else(|| boy_hatasi(satir))?;
    let hata = |ileti: String| Tani::yeni("C028", ileti, satir, 1, 1);
    let baytlar = io
        .rastgele_sir(adet)
        .map_err(|neden| hata(format!("Rastgele sır üretilemedi: {neden}.")))?;
    let sir = SirDegeri::yeni(baytlar);
    if sir.ac().len() != adet {
        return Err(hata(
            "Rastgele sır üretilemedi: adaptör yanıtı bozuk.".into(),
        ));
    }
    Ok(Deger::Sir(sir))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn hata_ayiklama_ciktisi_icerik_ve_boy_gostermez() {
        let sir = SirDegeri::yeni(vec![0xAB; 32]);
        assert_eq!(format!("{sir:?}"), "<sır>");
        assert_eq!(format!("{:?}", Deger::Sir(sir)), "Sir(<sır>)");
    }

    #[test]
    fn esitlik_icerige_ve_boya_bakar_kopya_ayri_tampondur() {
        let a = SirDegeri::yeni(vec![1, 2, 3]);
        let b = a.clone();
        assert_eq!(a, b);
        assert_ne!(a.ac().as_ptr(), b.ac().as_ptr());
        assert_ne!(a, SirDegeri::yeni(vec![1, 2, 4]));
        assert_ne!(a, SirDegeri::yeni(vec![1, 2]));
    }

    #[test]
    fn dusen_sirrin_tamponu_sifirlanir() {
        let mut sir = SirDegeri::yeni(vec![0x5A; 16]);
        // Drop'un yaptığı işlemi tampon hâlâ erişilebilirken gözle.
        sir.0.zeroize();
        assert!(sir.0.is_empty());
        assert!(sir.0.capacity() >= 16);
    }
}
