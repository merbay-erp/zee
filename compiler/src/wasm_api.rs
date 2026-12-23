//! Playground köprüsü (Faz 6): derleyiciyi tarayıcıya taşıyan C-ABI yüzeyi.
//!
//! wasm-bindgen KULLANILMAZ (ADR-001 küçük bağımlılık yüzeyi): bellek, sürümlü
//! ve kayıtlı bir C ABI katmanında yönetilir. Ayrıntılı host sözleşmesi
//! `docs/wasm-c-abi.md` içindedir.
//!
//! Bu modül doğal (native) derlemede de derlenir ve testlenir — determinizm
//! garantisi playground'da da aynıdır.

use crate::yorumlayici::{GirdiCikti, SurumluRastgele, ToplayanIo};

mod abi;
mod sonuc_durumu;

pub use abi::{
    dil_abi_surumu, dil_bellek_ayir, dil_bellek_birak, dil_calistir, dil_playground_girdi_bayti,
    dil_playground_girdi_satiri, dil_playground_kaynak_bayti, dil_sonuc_tamponu_uzunlugu,
    DIL_ABI_BASARILI, DIL_ABI_SURUMU,
};
pub use sonuc_durumu::{
    dil_sonuc_durumu, dil_sonuc_tani_baslangici, DIL_SONUC_ABI_HATASI, DIL_SONUC_BASARILI,
    DIL_SONUC_BILINMIYOR, DIL_SONUC_SINIR_HATASI, DIL_SONUC_TANI,
};

/// Koşunun sonucu: host hata durumunu metinden ÇIKARMAZ (K-531).
/// `tani_baslangici`, `metin` içinde tanının başladığı bayt konumudur; öncesi
/// programın kendi çıktısıdır. Tanı yoksa `metin.len()` olur.
struct PlaygroundSonucu {
    durum: u32,
    metin: String,
    tani_baslangici: usize,
}

impl PlaygroundSonucu {
    fn yalniz_tani(durum: u32, metin: String) -> Self {
        Self {
            durum,
            metin,
            tani_baslangici: 0,
        }
    }
}

/// Tarayıcı IO'su: ToplayanIo'nun determinizmi + tohumlu rastgelelik.
/// Dosya sistemi RAM'dedir (sayfa yenilenince uçar — playground sözleşmesi).
struct PlaygroundIo {
    ic: ToplayanIo,
    rastgele: SurumluRastgele,
}

impl crate::posta_ailesi::PostaIo for PlaygroundIo {}
impl crate::kripto_ailesi::KriptoIo for PlaygroundIo {}

impl GirdiCikti for PlaygroundIo {
    fn yazdir(&mut self, satir: String) {
        self.ic.yazdir(satir);
    }
    fn sor(&mut self, istem: &str) -> Option<String> {
        self.ic.sor(istem)
    }
    fn rastgele(&mut self, alt: i64, ust: i64) -> i64 {
        self.rastgele.aralikta(alt, ust)
    }
    fn dosya_oku(&mut self, yol: &str) -> Result<String, String> {
        self.ic.dosya_oku(yol)
    }
    fn dosya_yaz(&mut self, yol: &str, satir: &str, ekleme: bool) -> Result<(), String> {
        self.ic.dosya_yaz(yol, satir, ekleme)
    }
    fn simdi(&mut self) -> (i64, u32, u32, u32, u32) {
        self.ic.simdi()
    }
    fn argumanlar(&mut self) -> Vec<String> {
        Vec::new()
    }
    fn http_getir(
        &mut self,
        _url: &str,
        _zaman_asimi_ms: Option<i64>,
    ) -> Result<(i64, String), String> {
        Err("playground'da ağ erişimi yok".into())
    }
    fn sunucu_kur(&mut self, _kapi: i64) -> Result<(), String> {
        Err("playground'da sunucu açılamaz".into())
    }
    fn istek_al(&mut self) -> Option<String> {
        None
    }
    fn yanit_gonder(&mut self, _yanit: &str) {}
    fn yonlendir_gonder(&mut self, _adres: &str) -> Result<(), String> {
        Ok(())
    }
    fn cerez_yaz(&mut self, _ad: &str, _deger: &str) -> Result<(), String> {
        Ok(())
    }
    fn cerez_sil(&mut self, _ad: &str) -> Result<(), String> {
        Ok(())
    }
    fn sensor_acik_mi(&mut self, ad: &str) -> bool {
        self.ic.sensor_acik_mi(ad)
    }
    fn isik_ayarla(&mut self, ad: &str, yansin: bool) {
        self.ic.isik_ayarla(ad, yansin);
    }
    fn bekle_ms(&mut self, milisaniye: i64) {
        // Tarayıcıyı gerçekten uyutma; ToplayanIo'nun sanal saatini ilerlet.
        // Böylece ardışık kısa beklemeler de masaüstündekiyle aynı son tarih
        // anlamını taşır.
        self.ic.bekle_ms(milisaniye);
    }
    fn an_ms(&mut self) -> i64 {
        self.ic.an_ms()
    }
}

/// Kaynağı verilen girdi satırları ve tohumla koşturur; çıktı metnini üretir.
/// (Saf çekirdek — hem wasm dışa aktarımı hem doğal testler bunu kullanır.)
pub fn playgroundda_calistir(kaynak: &str, girdiler: &str, tohum: u64) -> String {
    playgroundda_calistir_durumlu(kaynak, girdiler, tohum).metin
}

fn playgroundda_calistir_durumlu(kaynak: &str, girdiler: &str, tohum: u64) -> PlaygroundSonucu {
    let girdi_satiri = match playground_girdilerini_denetle(kaynak, girdiler) {
        Ok(satir) => satir,
        Err(hata) => return PlaygroundSonucu::yalniz_tani(DIL_SONUC_SINIR_HATASI, hata),
    };
    let mut girdi_listesi = Vec::new();
    if girdi_listesi.try_reserve_exact(girdi_satiri).is_err() {
        return PlaygroundSonucu::yalniz_tani(
            DIL_SONUC_SINIR_HATASI,
            "PLAYGROUND SINIR HATASI: soru girdisi satır tablosu ayrılamadı.".into(),
        );
    }
    girdi_listesi.extend(girdiler.lines().map(str::to_string));
    let mut io = PlaygroundIo {
        ic: ToplayanIo::yeni(girdi_listesi),
        rastgele: SurumluRastgele::yeni(tohum),
    };

    // Playground'da birimler gömülü kitaplıktan gelir (RFC-0014): yerel
    // dosya sistemi yok, ama standart birimler tarayıcıda da çalışır.
    let mut yukleyici = |ad: &str| -> Result<String, String> {
        crate::gomulu_birim(ad).map(str::to_string).ok_or_else(|| {
            format!(
                "playground'da yalnız gömülü birimler kullanılabilir (var olanlar: {})",
                crate::gomulu_birim_adlari().join(", ")
            )
        })
    };
    let program = match crate::kaynagi_derle_birimlerle(kaynak, &mut yukleyici) {
        Ok(program) => program,
        Err(tani) => {
            return PlaygroundSonucu::yalniz_tani(DIL_SONUC_TANI, tani.raporla(kaynak));
        }
    };
    match crate::yorumlayici::calistir_io(&program, &mut io) {
        Ok(()) => {
            let mut cikti = io.ic.cikti.join("\n");
            // Birimden miras testler (önekli) raporlanmaz: playground yalnız
            // kullanıcının kendi test bloklarını sayar (RFC-0014).
            let birim_testi = |ad: &str| {
                crate::gomulu_birim_adlari()
                    .iter()
                    .any(|birim| ad.starts_with(&format!("{}: ", birim)))
            };
            if program.testler.iter().any(|t| !birim_testi(&t.ad)) {
                let sonuclar: Vec<_> = crate::programi_dene(&program)
                    .into_iter()
                    .filter(|s| !birim_testi(&s.ad))
                    .collect();
                let gecen = sonuclar.iter().filter(|s| s.hata.is_none()).count();
                cikti.push_str(&format!(
                    "\n\n— testler: {} / {} geçti —",
                    gecen,
                    sonuclar.len()
                ));
                for sonuc in sonuclar.iter().filter(|s| s.hata.is_some()) {
                    cikti.push_str(&format!("\n✗ {}", sonuc.ad));
                }
            }
            PlaygroundSonucu {
                durum: DIL_SONUC_BASARILI,
                tani_baslangici: cikti.len(),
                metin: cikti,
            }
        }
        Err(tani) => {
            let mut cikti = io.ic.cikti.join("\n");
            if !cikti.is_empty() {
                cikti.push('\n');
            }
            let tani_baslangici = cikti.len();
            cikti.push_str(&tani.raporla(kaynak));
            PlaygroundSonucu {
                durum: DIL_SONUC_TANI,
                metin: cikti,
                tani_baslangici,
            }
        }
    }
}

fn playground_girdilerini_denetle(kaynak: &str, girdiler: &str) -> Result<usize, String> {
    let sinirlar = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.playground();
    if kaynak.len() > sinirlar.kaynak_bayti() {
        return Err(format!(
            "PLAYGROUND SINIR HATASI: kaynak {} bayt; sınır {} bayt.",
            kaynak.len(),
            sinirlar.kaynak_bayti()
        ));
    }
    if girdiler.len() > sinirlar.girdi_bayti() {
        return Err(format!(
            "PLAYGROUND SINIR HATASI: soru girdisi {} bayt; sınır {} bayt.",
            girdiler.len(),
            sinirlar.girdi_bayti()
        ));
    }
    let girdi_satiri = girdiler.lines().count();
    if girdi_satiri > sinirlar.girdi_satiri() {
        return Err(format!(
            "PLAYGROUND SINIR HATASI: soru girdisi {} satır; sınır {} satır.",
            girdi_satiri,
            sinirlar.girdi_satiri()
        ));
    }
    Ok(girdi_satiri)
}
