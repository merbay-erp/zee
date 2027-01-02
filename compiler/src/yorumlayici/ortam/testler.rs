use super::*;
use std::collections::HashSet;

fn sayi(ortam: &Ortam, ad: &str) -> Option<i64> {
    match ortam.get(ad) {
        Some(Deger::TamSayi(sayi)) => Some(*sayi),
        _ => None,
    }
}

#[test]
fn yarida_kalan_ic_kapsamin_adlari_dis_kapsamla_duser() {
    let mut ortam = Ortam::default();
    ortam.insert("dış".into(), Deger::TamSayi(1));
    let dis = kapsam_baslat(&ortam);
    ortam.insert("yerel".into(), Deger::TamSayi(2));
    // İç kapsam hata ya da erken dönüşle kapanmadan kalır.
    let _ic = kapsam_baslat(&ortam);
    ortam.insert("iç".into(), Deger::TamSayi(3));
    ortam.insert("dış".into(), Deger::TamSayi(4));
    kapsam_bitir(&mut ortam, &dis);
    assert_eq!(ortam.len(), 1);
    assert_eq!(sayi(&ortam, "dış"), Some(4));
    // Düşen ad yeniden doğabilir ve yine düşer.
    ortam.insert("iç".into(), Deger::TamSayi(5));
    assert_eq!(sayi(&ortam, "iç"), Some(5));
    kapsam_bitir(&mut ortam, &dis);
    assert_eq!(sayi(&ortam, "iç"), None);
}

/// Eski kural ("girişteki ad kümesi dışındakiler düşer") ölçüttür.
#[test]
fn dogus_sirasi_ad_kumesi_kuraliyla_ayni_sonucu_verir() {
    let mut ortam = Ortam::default();
    let mut eski: HashMap<String, i64> = HashMap::new();
    let mut sinirlar: Vec<(usize, HashSet<String>)> = Vec::new();
    let mut tohum = 0x610_u64;
    for tur in 0..8192_i64 {
        tohum ^= tohum << 13;
        tohum ^= tohum >> 7;
        tohum ^= tohum << 17;
        match tohum % 4 {
            0 if sinirlar.len() < 8 => {
                sinirlar.push((kapsam_baslat(&ortam), eski.keys().cloned().collect()));
            }
            1 => {
                // Arada kapanmamış kapsam bırakılabilir.
                let atlanan = (tohum >> 32) as usize % 2;
                sinirlar.truncate(sinirlar.len().saturating_sub(atlanan));
                if let Some((sinir, adlar)) = sinirlar.pop() {
                    kapsam_bitir(&mut ortam, &sinir);
                    eski.retain(|ad, _| adlar.contains(ad));
                }
            }
            _ => {
                let ad = format!("ad{}", (tohum >> 8) % 24);
                let onceki = eski.insert(ad.clone(), tur);
                let yerinden = ortam.insert(ad, Deger::TamSayi(tur));
                assert_eq!(yerinden.is_some(), onceki.is_some());
            }
        }
        assert_eq!(ortam.len(), eski.len());
        assert_eq!(ortam.dogus.len(), eski.len());
        for (ad, deger) in &eski {
            assert_eq!(sayi(&ortam, ad), Some(*deger));
        }
    }
}
