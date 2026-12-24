//! Hata sınıfı (K-462, RFC-0052): çalışma zamanı hatasının `kod` ve `tür`ünden
//! türetilen, kapalı kümeden karar alanı. Hata değerinde saklanmaz; var olan
//! `kod`, `tür`, `verisi` ve JSON çıktıları değişmez.

use super::{Deger, HataDegeri};

pub(super) const GECICI: &str = "geçici";
pub(super) const KALICI: &str = "kalıcı";
pub(super) const SINIR: &str = "sınır";
pub(super) const GUVENLIK: &str = "güvenlik";
pub(super) const KAPANIS: &str = "kapanış";
/// Programın kendi ürettiği ya da tabloda olmayan hata.
pub(super) const BELIRSIZ: &str = "belirsiz";

/// `kod` + `tür` → sınıf. Yeni `tür` buraya satır eklenmeden sınıflanmaz;
/// kapı testi enum yazımlarını ve kodlama sabitlerini kaynaktan tarar.
const TUR_TABLOSU: &[(&str, &str, &str)] = &[
    // C030 — ağ bağlantısı
    ("C030", "kapandı", KAPANIS),
    ("C030", "eksik", KALICI),
    ("C030", "kapanıyor", KAPANIS),
    ("C030", "zaman_aşımı", GECICI),
    ("C030", "yazılamadı", GECICI),
    ("C030", "çözülemedi", GECICI),
    ("C030", "bağlanamadı", GECICI),
    ("C030", "tls", GUVENLIK),
    ("C030", "hedef_yasak", GUVENLIK),
    ("C030", "boyut_aşımı", SINIR),
    ("C030", "satır_uzun", SINIR),
    ("C030", "sınır", SINIR),
    ("C030", "satır_sonu", KALICI),
    ("C030", "kodlama", KALICI),
    ("C030", "dosya", KALICI),
    ("C030", "geçersiz", KALICI),
    ("C030", "zaten_bağlı", KALICI),
    // C018 — HTTP istemcisi
    ("C018", "zaman_aşımı", GECICI),
    ("C018", "bağlantı", GECICI),
    ("C018", "ad_çözümleme", GECICI),
    ("C018", "tls", GUVENLIK),
    ("C018", "kaynak_sınırı", SINIR),
    ("C018", "yanıt_boyutu", SINIR),
    ("C018", "istek_reddi", KALICI),
    ("C018", "geçersiz_yanıt", KALICI),
    // C033 — DNS
    ("C033", "zaman_aşımı", GECICI),
    ("C033", "sunucu_hatası", GECICI),
    ("C033", "ağ", GECICI),
    ("C033", "boyut_aşımı", SINIR),
    ("C033", "bütçe", SINIR),
    ("C033", "ret", KALICI),
    ("C033", "geçersiz_ad", KALICI),
    ("C033", "bozuk_yanıt", KALICI),
    // C032 — kodlama ve baytlar
    ("C032", "boyut_aşımı", SINIR),
    ("C032", "alfabe", KALICI),
    ("C032", "dolgu", KALICI),
    ("C032", "uzunluk", KALICI),
    ("C032", "satır_sonu", KALICI),
    ("C032", "kaçış", KALICI),
    ("C032", "utf8", KALICI),
    ("C032", "biçim", KALICI),
    ("C032", "eksik", KALICI),
    ("C032", "aralık", KALICI),
    ("C032", "kod_noktası", KALICI),
    // C016 — JSON okuma
    ("C016", "boyut_aşımı", SINIR),
    ("C016", "düğüm_aşımı", SINIR),
    ("C016", "derinlik_aşımı", SINIR),
    ("C016", "biçim", KALICI),
    ("C016", "yinelenen_alan", KALICI),
    ("C016", "tür_uyuşmazlığı", KALICI),
    ("C016", "aralık", KALICI),
    // C034 — posta kimlik doğrulama
    ("C034", "algoritma_reddedildi", GUVENLIK),
    ("C034", "anahtar_iptal", GUVENLIK),
    ("C034", "anahtar_kısa", GUVENLIK),
    ("C034", "anahtar_uyuşmuyor", GUVENLIK),
    ("C034", "anahtar_dns_uyuşmuyor", GUVENLIK),
    ("C034", "yetkinlik", GUVENLIK),
    ("C034", "sınır", SINIR),
    ("C034", "algoritma_bilinmiyor", KALICI),
    ("C034", "anahtar_bozuk", KALICI),
    ("C034", "anahtar_uzun", KALICI),
    ("C034", "imza_bozuk", KALICI),
    ("C034", "veri_bozuk", KALICI),
    ("C034", "anahtar_bilinmiyor", KALICI),
    ("C034", "geçersiz", KALICI),
    ("C034", "dosya", KALICI),
    ("C034", "desteklenmiyor", KALICI),
    // C029 — SMTP teslim sonucu (K-545)
    ("C029", "geçici_ret", GECICI),
    ("C029", "bağlantı", GECICI),
    ("C029", "kalıcı_ret", KALICI),
    ("C029", "geçersiz", KALICI),
    ("C029", "ek_reddi", KALICI),
    ("C029", "protokol", KALICI),
    ("C029", "sınır", SINIR),
    ("C029", "tls", GUVENLIK),
    // `teslim_belirsiz` bilerek tabloda yok: sınıfı `belirsiz`dir.
    // C035 — kripto ilkelleri
    ("C035", "doğrulama", GUVENLIK),
    ("C035", "zayıf_anahtar", GUVENLIK),
    ("C035", "uzunluk", KALICI),
];

/// `tür` taşımayan hatalar kod düzeyinde sınıflanır.
const KOD_TABLOSU: &[(&str, &str)] = &[
    ("C013", KALICI),
    ("C016", KALICI),
    ("C018", KALICI),
    ("C022", KALICI),
    ("C028", GUVENLIK),
    ("DOSYA_OKUMA", KALICI),
    ("SAYI_BICIMI", KALICI),
    ("ONDALIK_BICIMI", KALICI),
    ("SIRA_DISI", KALICI),
];

fn metin<'a>(hata: &'a HataDegeri, anahtar: &str) -> Option<&'a str> {
    hata.veri.iter().find_map(|(ad, deger)| match deger {
        Deger::Metin(metin) if ad == anahtar => Some(metin.as_str()),
        _ => None,
    })
}

/// PostgreSQL (C025): çalışma zamanının kendi sınıfı, yoksa SQLSTATE sınıfı
/// (ilk iki karakter), o da yoksa bağlantı düzeyi hata sayılır.
fn veritabani_sinifi(hata: &HataDegeri) -> &'static str {
    match metin(hata, "hata_sinifi") {
        Some("db.response_frame_limit") => return SINIR,
        Some(_) => return KALICI,
        None => {}
    }
    let Some(sqlstate) = metin(hata, "sqlstate") else {
        return GECICI;
    };
    match sqlstate.get(..2) {
        Some("08" | "40" | "53" | "57") => GECICI,
        Some("28") => GUVENLIK,
        Some("54") => SINIR,
        _ if sqlstate == "55P03" => GECICI,
        _ if sqlstate == "42501" => GUVENLIK,
        _ => KALICI,
    }
}

pub(super) fn sinif(hata: &HataDegeri) -> &'static str {
    if hata.program_uretti {
        return BELIRSIZ;
    }
    if hata.kod == "C025" {
        return veritabani_sinifi(hata);
    }
    match metin(hata, "tür") {
        Some(tur) => TUR_TABLOSU
            .iter()
            .find(|(kod, ad, _)| *kod == hata.kod && *ad == tur)
            .map_or(BELIRSIZ, |(_, _, sinif)| sinif),
        None => KOD_TABLOSU
            .iter()
            .find(|(kod, _)| *kod == hata.kod)
            .map_or(BELIRSIZ, |(_, sinif)| sinif),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn hata(kod: &str, veri: &[(&str, &str)]) -> HataDegeri {
        HataDegeri {
            program_uretti: false,
            kod: kod.into(),
            mesaj: String::new(),
            neden: None,
            veri: veri
                .iter()
                .map(|(ad, deger)| ((*ad).to_string(), Deger::Metin((*deger).to_string())))
                .collect(),
        }
    }

    /// `onek` ardından (boşluk atlanarak) gelen dizgi sabitleri; sabitle
    /// başlamayan kullanım (değişken) atlanır.
    fn sabitler(kaynak: &str, onek: &str) -> Vec<String> {
        kaynak
            .split(onek)
            .skip(1)
            .filter_map(|kalan| kalan.trim_start().strip_prefix('"'))
            .filter_map(|kalan| kalan.split('"').next())
            .map(str::to_string)
            .collect()
    }

    fn yazim_govdesi<'a>(kaynak: &'a str, imza: &str) -> &'a str {
        let bas = kaynak.find(imza).expect("yazım işlevi");
        let govde = &kaynak[bas..];
        &govde[..govde.find("\n    }\n").expect("işlev sonu")]
    }

    #[test]
    fn enum_yazimlarinin_hepsi_siniflidir() {
        let kaynaklar = [
            ("C018", include_str!("../http_sonucu.rs"), "fn yazimi(self)"),
            (
                "C033",
                include_str!("../dns_teli.rs"),
                "Self::ZamanAsimi => \"zaman_aşımı\"",
            ),
            ("C034", include_str!("../dkim_kripto.rs"), "fn turu(self)"),
        ];
        for (kod, kaynak, imza) in kaynaklar {
            let turler = sabitler(yazim_govdesi(kaynak, imza), "=>");
            assert!(turler.len() >= 8, "{kod}: yazım işlevi okunamadı");
            for tur in turler {
                assert_ne!(
                    sinif(&hata(kod, &[("tür", &tur)])),
                    BELIRSIZ,
                    "{kod}/{tur} sınıf tablosunda yok"
                );
            }
        }
    }

    #[test]
    fn kodlama_sabitlerinin_hepsi_siniflidir() {
        let c032 = [
            include_str!("../kodlama.rs"),
            include_str!("../kodlama/onaltilik.rs"),
            include_str!("../kodlama/bayt_alani.rs"),
        ];
        let mut sayi = 0;
        for (kod, kaynaklar) in [
            ("C032", &c032[..]),
            ("C016", &[include_str!("../kodlama/json.rs")][..]),
        ] {
            for kaynak in kaynaklar {
                let yeni = sabitler(kaynak, "KodlamaHatasi::yeni(");
                let alan = sabitler(kaynak, "tur:");
                for tur in yeni.into_iter().chain(alan) {
                    sayi += 1;
                    assert_ne!(sinif(&hata(kod, &[("tür", &tur)])), BELIRSIZ, "{kod}/{tur}");
                }
            }
        }
        assert!(sayi >= 15, "kodlama sabitleri okunamadı: {sayi}");
    }

    #[test]
    fn tablo_tekil_ve_kapali_kumededir() {
        for (i, (kod, tur, sinif)) in TUR_TABLOSU.iter().enumerate() {
            assert!([GECICI, KALICI, SINIR, GUVENLIK, KAPANIS].contains(sinif));
            assert!(
                !TUR_TABLOSU[..i]
                    .iter()
                    .any(|(k, t, _)| k == kod && t == tur),
                "{kod}/{tur} iki kez"
            );
        }
    }

    #[test]
    fn urun_karar_tablosunun_dile_dusen_satirlari() {
        // Ürün J: karşı uç kapalı, ad çözülemedi, zaman aşımı → yeniden dene.
        for tur in ["bağlantı", "ad_çözümleme", "zaman_aşımı"] {
            assert_eq!(sinif(&hata("C018", &[("tür", tur)])), GECICI);
        }
        // TLS, mühür ve anahtar doğrulaması → yeniden deneme yok.
        assert_eq!(sinif(&hata("C018", &[("tür", "tls")])), GUVENLIK);
        assert_eq!(sinif(&hata("C035", &[("tür", "doğrulama")])), GUVENLIK);
        // Oturumda karşı uç kapattı / süreç kapanıyor → sessiz bitiş.
        assert_eq!(sinif(&hata("C030", &[("tür", "kapandı")])), KAPANIS);
        assert_eq!(sinif(&hata("C030", &[("tür", "kapanıyor")])), KAPANIS);
        // Ürün H: uzun satır kalıcı yanıt ister, zaman aşımı geçici.
        assert_eq!(sinif(&hata("C030", &[("tür", "satır_uzun")])), SINIR);
        assert_eq!(sinif(&hata("C030", &[("tür", "zaman_aşımı")])), GECICI);
    }

    #[test]
    fn koken_yalniz_sinifi_degistirir() {
        let asil = hata("C025", &[("sqlstate", "40001")]);
        let mut taklit = asil.clone();
        taklit.program_uretti = true;
        assert_eq!(asil, taklit);
        assert_eq!(sinif(&asil), GECICI);
        assert_eq!(sinif(&taklit), BELIRSIZ);
    }

    #[test]
    fn veritabani_ve_belirsiz() {
        assert_eq!(sinif(&hata("C025", &[])), GECICI);
        assert_eq!(sinif(&hata("C025", &[("sqlstate", "40001")])), GECICI);
        assert_eq!(sinif(&hata("C025", &[("sqlstate", "23505")])), KALICI);
        assert_eq!(sinif(&hata("C025", &[("sqlstate", "28P01")])), GUVENLIK);
        assert_eq!(
            sinif(&hata("C025", &[("hata_sinifi", "db.response_frame_limit")])),
            SINIR
        );
        assert_eq!(
            sinif(&hata("C025", &[("hata_sinifi", "db.commit_unknown")])),
            KALICI
        );
        assert_eq!(sinif(&hata("GENEL", &[])), BELIRSIZ);
        assert_eq!(sinif(&hata("SIPARIS_YOK", &[("tür", "kapandı")])), BELIRSIZ);
        assert_eq!(sinif(&hata("C030", &[("tür", "bilinmeyen")])), BELIRSIZ);
    }
}
