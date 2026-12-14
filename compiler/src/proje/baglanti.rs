//! K-381 (RFC-0039 A2a): adlı dinleyici bağlantılarının kaynak sınırları.
//!
//! Hepsi isteğe bağlıdır; bildirimsiz varsayılanlar sıkıdır. Gevşetme yalnız
//! üst tavanın altında ve `dinleyiciler` bildirimiyle birlikte anlamlıdır.
use super::*;

/// Süreç geneli eşzamanlı bağlantı üst tavanı (`poll(2)` reaktörü için).
pub const BAGLANTI_SINIRI_UST: i64 = 4096;
pub const BAGLANTI_BOSTA_UST_SANIYE: i64 = 3600;
pub const BAGLANTI_OMRU_UST_SANIYE: i64 = 86_400;

pub use crate::ag_satiri::BaglantiAyari;

/// Bağlantı ayarı alan adları (dinleyici bildirimi şartı için).
pub(super) const ALANLAR: [&str; 11] = [
    "bağlantı_sınırı",
    "uzak_adres_bağlantı_sınırı",
    "bağlantı_satır_sınırı",
    "bağlantı_boşta_süresi",
    "bağlantı_yazma_süresi",
    "bağlantı_ömrü",
    "bağlantı_dolu_yanıtı",
    "bağlantı_blok_sınırı",
    "tls_dinleyicileri",
    "tls_sertifika_değişkeni",
    "tls_anahtar_değişkeni",
];

const ORNEK: &str = "Örnek: bağlantı_sınırı 256 olsun · bağlantı_boşta_süresi 300 olsun · bağlantı_dolu_yanıtı \"421 4.3.2 Hizmet meşgul\" olsun";

fn sayi_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
    alt: i64,
    ust: i64,
    varsayilan: i64,
) -> Result<(i64, bool), Tani> {
    let Some((ifade, satir)) = alanlar.remove(ad) else {
        return Ok((varsayilan, false));
    };
    match ifade.turu() {
        Ifade::SayiSabiti(deger) if (alt..=ust).contains(deger) => Ok((*deger, true)),
        Ifade::SayiSabiti(deger) => Err(proje_hatasi(
            "P020",
            &format!("\"{ad}\" {deger}; {alt} ile {ust} arasında olmalı."),
            satir,
            ORNEK,
        )),
        _ => Err(proje_hatasi(
            "P020",
            &format!("\"{ad}\" alanı sabit Sayı olmalı."),
            satir,
            ORNEK,
        )),
    }
}

fn dolu_yanitini_al(alanlar: &mut HashMap<String, (Ifade, usize)>) -> Result<Option<String>, Tani> {
    Ok(match alanlar.remove("bağlantı_dolu_yanıtı") {
        None => None,
        Some((ifade, satir)) => match ifade.turu() {
            Ifade::MetinSabiti(metin) if crate::ag_satiri::dolu_yaniti_gecerli(metin) => {
                Some(metin.clone())
            }
            _ => {
                return Err(proje_hatasi(
                    "P020",
                    "\"bağlantı_dolu_yanıtı\" en çok 512 baytlık, CR/LF içermeyen yazdırılabilir ASCII Metin olmalı.",
                    satir,
                    ORNEK,
                ))
            }
        },
    })
}

/// K-384 (A2c): dosyaya alınan blok ve dosyadan aktarım tavanı (bayt).
fn blok_siniri_al(alanlar: &mut HashMap<String, (Ifade, usize)>) -> Result<i64, Tani> {
    use crate::ag_satiri::{BLOK_SINIRI_ALT, BLOK_SINIRI_UST, BLOK_SINIRI_VARSAYILAN};
    let (deger, _) = sayi_al(
        alanlar,
        "bağlantı_blok_sınırı",
        BLOK_SINIRI_ALT as i64,
        BLOK_SINIRI_UST as i64,
        BLOK_SINIRI_VARSAYILAN as i64,
    )?;
    Ok(deger)
}

fn baglanti_sinirlarini_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    varsayilan: &BaglantiAyari,
) -> Result<(usize, usize), Tani> {
    let (sinir, _) = sayi_al(
        alanlar,
        "bağlantı_sınırı",
        1,
        BAGLANTI_SINIRI_UST,
        varsayilan.sinir as i64,
    )?;
    let uzak_satiri = alanlar.get("uzak_adres_bağlantı_sınırı").map(|(_, s)| *s);
    let (uzak, uzak_yazildi) = sayi_al(
        alanlar,
        "uzak_adres_bağlantı_sınırı",
        1,
        BAGLANTI_SINIRI_UST,
        varsayilan.uzak_adres_siniri as i64,
    )?;
    if uzak > sinir && uzak_yazildi {
        let mesaj = format!(
            "\"uzak_adres_bağlantı_sınırı\" {uzak}; \"bağlantı_sınırı\" ({sinir}) değerini aşamaz."
        );
        return Err(proje_hatasi(
            "P020",
            &mesaj,
            uzak_satiri.unwrap_or(1),
            ORNEK,
        ));
    }
    Ok((sinir as usize, uzak.min(sinir) as usize))
}

pub(super) fn alanlari_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    dinleyiciler: &[DinleyiciBildirimi],
) -> Result<BaglantiAyari, Tani> {
    let dinleyici_var = !dinleyiciler.is_empty();
    let ilk_satir = ALANLAR
        .iter()
        .filter_map(|ad| alanlar.get(*ad).map(|(_, satir)| *satir))
        .min();
    if let (Some(satir), false) = (ilk_satir, dinleyici_var) {
        return Err(proje_hatasi(
            "P020",
            "Bağlantı ayarı var ama `dinleyiciler` bildirimi yok.",
            satir,
            "Önce devralınacak dinleyicileri bildir: dinleyiciler \"smtp_v4 0.0.0.0:25\" listesi olsun",
        ));
    }
    let varsayilan = BaglantiAyari::default();
    let (sinir, uzak_adres_siniri) = baglanti_sinirlarini_al(alanlar, &varsayilan)?;
    let (satir_siniri, _) = sayi_al(
        alanlar,
        "bağlantı_satır_sınırı",
        crate::ag_satiri::SATIR_SINIRI_ALT as i64,
        crate::ag_satiri::SATIR_SINIRI_UST as i64,
        varsayilan.satir_siniri as i64,
    )?;
    let (bosta, _) = sayi_al(
        alanlar,
        "bağlantı_boşta_süresi",
        1,
        BAGLANTI_BOSTA_UST_SANIYE,
        varsayilan.bosta_suresi_ms / 1000,
    )?;
    let (yazma, yazma_bildirildi) = sayi_al(
        alanlar,
        "bağlantı_yazma_süresi",
        1,
        BAGLANTI_BOSTA_UST_SANIYE,
        0,
    )?;
    let (omur, _) = sayi_al(
        alanlar,
        "bağlantı_ömrü",
        1,
        BAGLANTI_OMRU_UST_SANIYE,
        varsayilan.omur_ms / 1000,
    )?;
    let dolu_yaniti = dolu_yanitini_al(alanlar)?;
    let blok_siniri = blok_siniri_al(alanlar)?;
    // TLS akış dinleyicilerine özgüdür. UDP üzerinde DTLS açılmaz.
    let tcp_adlari: Vec<_> = dinleyiciler
        .iter()
        .filter(|d| !d.udp)
        .map(|d| d.ad.as_str())
        .collect();
    let tls = super::baglanti_tls::alanlari_al(alanlar, &tcp_adlari)?;
    Ok(BaglantiAyari {
        sinir,
        uzak_adres_siniri,
        satir_siniri: satir_siniri as usize,
        bosta_suresi_ms: bosta * 1000,
        yazma_suresi_ms: yazma_bildirildi.then_some(yazma * 1000),
        omur_ms: omur * 1000,
        dolu_yaniti,
        tls,
        blok_siniri: blok_siniri as u64,
    })
}
