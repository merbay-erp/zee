//! K-460 (RFC-0051 Dilim B): X25519 anahtar anlaşması, HKDF-SHA256 türetmesi
//! ve sır dilimi. Hepsi saftır: IO adaptörüne gitmez ve IO izine olay yazmaz
//! (girdileri sırdır). Boy ve zayıf anahtar hataları yakalanabilir C035
//! `Sonuç`tur ve içerik taşımaz.

use super::sir::SirDegeri;
use super::*;

/// Bu modülün değerlendirdiği iç işlevler.
pub(super) const INTRINSICLER: &[&str] =
    &[X25519_ACIK_ANAHTAR, X25519_ORTAK_SIR, HKDF_SIR, SIR_DILIMI];

fn basarisiz(tur: &str, mesaj: &str) -> Deger {
    Deger::Sonuc {
        basarili: false,
        icerik: Box::new(Deger::Hata(Box::new(HataDegeri {
            kod: "C035".into(),
            mesaj: mesaj.into(),
            neden: None,
            veri: vec![("tür".into(), Deger::Metin(tur.into()))],
        }))),
    }
}

fn basarili(sir: Vec<u8>) -> Deger {
    Deger::Sonuc {
        basarili: true,
        icerik: Box::new(Deger::Sir(SirDegeri::yeni(sir))),
    }
}

fn program_hatasi(mesaj: &str, satir: usize) -> Tani {
    Tani::yeni("C028", mesaj.into(), satir, 1, 1)
}

#[cfg(not(target_arch = "wasm32"))]
fn anahtar32(baytlar: &[u8]) -> Option<[u8; 32]> {
    baytlar.try_into().ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn acik_anahtar(ozel: &SirDegeri, satir: usize) -> Result<Deger, Tani> {
    let mut anahtar = anahtar32(ozel.ac())
        .ok_or_else(|| program_hatasi("X25519 özel anahtarı 32 baytlık Sır olmalı.", satir))?;
    let acik = crate::guvenlik::anlasma::x25519_acik(&anahtar);
    zeroize::Zeroize::zeroize(&mut anahtar);
    Ok(Deger::Baytlar(acik.to_vec()))
}

#[cfg(not(target_arch = "wasm32"))]
fn ortak_sir(ozel: &SirDegeri, acik: &[u8]) -> Deger {
    let (Some(mut anahtar), Some(karsi)) = (anahtar32(ozel.ac()), anahtar32(acik)) else {
        return basarisiz("uzunluk", "X25519 özel ve açık anahtarı 32 bayt olmalı.");
    };
    let ortak = crate::guvenlik::anlasma::x25519_ortak(&anahtar, &karsi);
    zeroize::Zeroize::zeroize(&mut anahtar);
    match ortak {
        Some(ortak) => basarili(ortak.to_vec()),
        None => basarisiz(
            "zayıf_anahtar",
            "Karşı ucun açık anahtarı ortak sır üretmiyor.",
        ),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn hkdf(
    girdi: &SirDegeri,
    tuz: &[u8],
    bilgi: &[u8],
    boy: i64,
    satir: usize,
) -> Result<Deger, Tani> {
    let Some(boy) = usize::try_from(boy)
        .ok()
        .filter(|boy| (1..=super::sir::SIR_AZAMI).contains(boy))
    else {
        return Ok(basarisiz(
            "uzunluk",
            "HKDF çıktısı 1 ile 255 bayt arasında olmalı.",
        ));
    };
    crate::guvenlik::anlasma::hkdf_sha256(girdi.ac(), tuz, bilgi, boy)
        .map(basarili)
        .ok_or_else(|| ic_hata(satir))
}

/// `<sır>ın <k> baytından <n> baytlık sırrı`: konum ve boy program sabitidir;
/// aralık dışı dilim çalışma hatasıdır.
fn dilim(sir: &SirDegeri, konum: i64, boy: i64, satir: usize) -> Result<Deger, Tani> {
    let aralik = usize::try_from(konum)
        .ok()
        .zip(usize::try_from(boy).ok())
        .filter(|(_, boy)| *boy >= 1)
        .and_then(|(konum, boy)| Some(konum..konum.checked_add(boy)?))
        .filter(|aralik| aralik.end <= sir.ac().len())
        .ok_or_else(|| program_hatasi("Sır dilimi sırrın sınırları içinde olmalı.", satir))?;
    Ok(Deger::Sir(SirDegeri::yeni(sir.ac()[aralik].to_vec())))
}

pub(super) fn intrinsic_degerlendir(
    kimlik: &str,
    degerler: &[Deger],
    satir: usize,
) -> Result<Deger, Tani> {
    match (kimlik, degerler) {
        (SIR_DILIMI, [Deger::Sir(sir), Deger::TamSayi(konum), Deger::TamSayi(boy)]) => {
            dilim(sir, *konum, *boy, satir)
        }
        #[cfg(not(target_arch = "wasm32"))]
        (X25519_ACIK_ANAHTAR, [Deger::Sir(ozel)]) => acik_anahtar(ozel, satir),
        #[cfg(not(target_arch = "wasm32"))]
        (X25519_ORTAK_SIR, [Deger::Sir(ozel), Deger::Baytlar(acik)]) => Ok(ortak_sir(ozel, acik)),
        #[cfg(not(target_arch = "wasm32"))]
        (
            HKDF_SIR,
            [Deger::Sir(girdi), Deger::Baytlar(tuz), Deger::Baytlar(bilgi), Deger::TamSayi(boy)],
        ) => hkdf(girdi, tuz, bilgi, *boy, satir),
        #[cfg(target_arch = "wasm32")]
        (X25519_ACIK_ANAHTAR | X25519_ORTAK_SIR | HKDF_SIR, _) => Err(program_hatasi(
            "Bu ortam anahtar anlaşması ve türetme yapmıyor.",
            satir,
        )),
        _ => Err(ic_hata(satir)),
    }
}
