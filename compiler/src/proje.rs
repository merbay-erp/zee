//! Proje bildirimi (`proje.dil`) — Faz 3 proje/paket temelinin ilk katmanı.
//!
//! Bildirim ayrı bir veri dili öğretmez; sıradan zee değer tanımlarından oluşur:
//!
//! ```text
//! proje "benim-projem" olsun
//! sürüm "0.1.0" olsun
//! morfoloji "zee-tr-1" olsun
//! giriş "program.dil" olsun
//! yetkinlikler boş liste olsun
//! ağ_hedefleri boş liste olsun
//! yerel_bağımlılıklar "../ortak" listesi olsun
//! registry "https://paketler.example" olsun
//! registry_kök_sürümü "1" olsun
//! registry_kök_özeti "sha256:<64 küçük hex>" olsun
//! uzak_bağımlılıklar "grafik@1.2.3" listesi olsun
//! veritabanı_hedefi "postgresql://127.0.0.1:5432/uygulama" olsun
//! veritabanı_bağlantı_değişkeni "UYGULAMA_DATABASE_URL" olsun
//! veritabanı_göçleri "göçler" olsun
//! veritabanı_istek_bağlamı "platform.session_context" olsun
//! dinleyiciler "smtp_v4 0.0.0.0:25", "smtp_v6 [::]:25" listesi olsun
//! çok_parçalı_yükleme doğru olsun
//! e_posta_ek_türleri "pdf", "docx", "csv" listesi olsun
//! dns_çözücü "127.0.0.1:53" olsun
//! dns_dnssec "zorunlu" olsun
//! veri_kökü "UYGULAMA_DEPO" olsun
//! ```

mod baglanti;
mod baglanti_tls;
mod dinleyici;
mod dkim;
pub use dkim::DkimAnahtarBildirimi;
mod uygulama_parolasi;
pub use uygulama_parolasi::UygulamaParolasiAnahtari;
mod dav;
mod makine;
pub use dav::DavBildirimi;
mod dns;
pub use dns::KamuSonEkiBildirimi;
mod eposta_ek;
mod form_yukleme;
mod govde_siniri;
mod http_guven_koku;
mod http_istek;
pub use http_guven_koku::{EpostaTestGuvenKoku, HttpTestGuvenKoku};
mod kimlik_iletisim;
mod veri_koku;
mod web_oturumu;

pub use crate::ag_satiri::TlsBildirimi;
pub use baglanti::BaglantiAyari;
pub use dinleyici::{gecerli_dinleyici_adi, DinleyiciBildirimi, DINLEYICI_AZAMI};
pub use web_oturumu::{
    WebOturumuBildirimi, OTURUM_OMRU_ALT_SANIYE, OTURUM_OMRU_UST_SANIYE,
    OTURUM_OMRU_VARSAYILAN_SANIYE,
};

use crate::agac::{Cumle, Ifade};
use crate::tani::Tani;
use crate::yetkinlik::{AgHedefi, Yetkinlik, YetkinlikPolitikasi};
use std::collections::{BTreeSet, HashMap};
use std::path::{Component, Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjeBildirimi {
    pub ad: String,
    pub surum: String,
    /// Kaynak adlarının hangi sürümlü Türkçe ek tablosuyla çözüleceği.
    pub morfoloji: String,
    pub giris: String,
    /// Dış dünya erişimleri kaynakta değil proje sahibinin bildiriminde açılır.
    pub yetkinlikler: BTreeSet<Yetkinlik>,
    /// Outbound ağ için tam şema+host+port allowlist'i.
    pub ag_hedefleri: BTreeSet<AgHedefi>,
    /// Her yol, kendi `proje.dil` bildirimi olan yerel bir projedir. Paket adı
    /// ve sürümü bağımlı projenin bildiriminden gelir; iki yerde tekrarlanmaz.
    pub yerel_bagimliliklar: Vec<String>,
    /// Uzak bağımlılıkların tek, açık HTTPS aynası ve ağ dışı root kimliği.
    pub registry: Option<RegistryBildirimi>,
    /// V1 yalnız exact `ad@X.Y.Z` kabul eder; sürüm çözümü yapmaz.
    pub uzak_bagimliliklar: Vec<UzakBagimlilik>,
    /// K-163 ilk dogfood profili: sır içermeyen loopback hedef kimliği,
    /// bağlantı URL'sini taşıyan ortam değişkeni ve repo içi migration kökü.
    pub veritabani: Option<VeritabaniBildirimi>,
    /// K-210: SMTP bağlantı URL'sini taşıyan ortam değişkeninin adı
    /// (`smtps://kullanici:parola@sunucu:465?from=gonderen@alan`). Sır kaynakta
    /// değildir; sunucu `ağ_hedefleri` içinde açıkça listelenir.
    pub eposta_baglanti_degiskeni: Option<String>,
    /// K-210 eki 3: gizli değer anahtarını taşıyan ortam değişkeninin adı (kriptografi yetkinliği ister).
    pub gizli_anahtar_degiskeni: Option<String>,
    pub http_gizli_degiskenleri: Vec<String>,
    /// K-450 (RFC-0049 D): tek loopback hedefine özgü test CA dosyası.
    pub http_test_guven_koku: Option<HttpTestGuvenKoku>,
    /// K-552: tek loopback SMTP hedefine özgü sınama CA dosyası.
    pub eposta_test_guven_koku: Option<EpostaTestGuvenKoku>,
    /// K-330: kimlikli web oturumunun ömrü ve kayar yenilemesi; yoksa 30 dakika mutlak.
    pub web_oturumu: Option<WebOturumuBildirimi>,
    /// K-376: dış yöneticiden (systemd) adla devralınacak dinleyiciler.
    pub dinleyiciler: Vec<DinleyiciBildirimi>,
    /// K-381: adlı dinleyici bağlantılarının kaynak sınırları (RFC-0039 A2a).
    pub baglanti: BaglantiAyari,
    /// K-378: `çok_parçalı_yükleme doğru olsun` — multipart form yüklemesi.
    pub cok_parcali_yukleme: bool,
    /// K-378: `e_posta_ek_türleri` — SMTP ek türü kümesi; `None` dört varsayılan.
    pub eposta_ek_turleri: Option<Vec<String>>,
    /// K-391: web isteği ve SQL parametresi boyut ayarları (ADR-168).
    pub govde_siniri: GovdeSiniriAyari,
    /// K-390: `dns` yetkinliğinin loopback çözücüsü ve DNSSEC kipi.
    pub dns: Option<crate::dns_teli::DnsAyari>,
    /// K-394: `veri_kökü` — paylaşılan veri kökünün mutlak yolunu taşıyan
    /// ortam değişkeni / systemd credential adı (RFC-0045).
    pub veri_koku_degiskeni: Option<String>,
    /// K-390 B1b: kamu son ek listesi (PSL) dosyası ve exact SHA-256'sı.
    pub kamu_son_ekleri: Option<KamuSonEkiBildirimi>,
    /// K-397 B3: giden DKIM imza anahtarları (credential adlarıyla).
    pub dkim_anahtarlari: Vec<DkimAnahtarBildirimi>,
    /// RFC-0047 E: uygulama parolası HMAC anahtarları; ilki etkin (ADR-182).
    pub uygulama_parolasi_anahtarlari: Vec<UygulamaParolasiAnahtari>,
    /// RFC-0047 (ADR-182 dilim C): DAV kimlik çözücüsü ve ayrı DAV origin'i.
    pub dav: DavBildirimi,
    /// K-449 (RFC-0049 C): `makine anahtarı gerekli` rotalarının çözücüsü.
    pub makine_anahtari_cozucusu: Option<String>,
}

pub use govde_siniri::{GovdeSiniriAyari, GENIS_GOVDE_UST};

pub use crate::veritabani_modeli::{VeritabaniBildirimi, VeritabaniHedefi};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegistryBildirimi {
    pub origin: String,
    pub kok_surumu: u64,
    pub kok_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UzakBagimlilik {
    pub ad: String,
    pub surum: String,
}

impl RegistryBildirimi {
    pub fn yeni(origin: &str, kok_surumu: u64, kok_sha256: &str) -> Result<Self, String> {
        let hedef = AgHedefi::bildirimden(origin)
            .map_err(|neden| format!("Geçersiz registry origin'i: {}.", neden))?;
        if hedef.semasi() != crate::yetkinlik::AgSemasi::Https {
            return Err("Registry origin'i yalnız https:// olabilir.".into());
        }
        if kok_surumu == 0 {
            return Err("Registry root sürümü pozitif olmalı.".into());
        }
        if !gecerli_sha256(kok_sha256) {
            return Err("Registry root özeti sha256:<64 küçük hex> biçiminde olmalı.".into());
        }
        Ok(Self {
            origin: hedef.yazimi(),
            kok_surumu,
            kok_sha256: kok_sha256.to_string(),
        })
    }
}

impl UzakBagimlilik {
    pub fn ayristir(yazim: &str) -> Result<Self, String> {
        let (ad, surum) = yazim
            .rsplit_once('@')
            .ok_or_else(|| "Uzak bağımlılık ad@X.Y.Z biçiminde olmalı.".to_string())?;
        if !gecerli_paket_adi(ad) || !gecerli_surum(surum) {
            return Err("Paket adı küçük harfli tek tanımlayıcı, sürüm exact X.Y.Z olmalı.".into());
        }
        Ok(Self {
            ad: ad.to_string(),
            surum: surum.to_string(),
        })
    }
}

/// `proje.dil` kaynağını doğrular ve proje sözleşmesine çevirir.
///
/// Bildirim geçerli zee kaynağı olmak zorundadır; bunun üstüne yalnız tanımlı
/// alanları kabul eden, yan etkisiz ve deterministik proje biçimi uygulanır.
pub fn bildirimi_oku(kaynak: &str) -> Result<ProjeBildirimi, Tani> {
    let program = crate::kaynagi_derle(kaynak)?;
    if !program.islemler.is_empty() || !program.yapilar.is_empty() || !program.testler.is_empty() {
        return Err(proje_hatasi(
            "P001",
            "Proje bildiriminde işlem, eylem, yapı veya test tanımlanamaz.",
            1,
            "proje.dil yalnız proje, sürüm ve giriş metinlerini tanımlar.",
        ));
    }

    let mut alanlar: HashMap<String, (Ifade, usize)> = HashMap::new();
    for cumle in program.cumleler {
        let Cumle::Olsun {
            ad, deger, satir, ..
        } = cumle
        else {
            return Err(proje_hatasi(
                "P001",
                "Proje bildiriminde yalnız değer tanımları kullanılabilir.",
                cumle_satiri(&cumle),
                "Örnek: giriş \"program.dil\" olsun",
            ));
        };
        if !bilinen_alan(&ad) {
            return Err(proje_hatasi(
                "P001",
                &format!("\"{}\" proje bildirimi alanı değil.", ad),
                satir,
                "Geçerli alanlar: proje, sürüm, morfoloji, giriş, yetkinlikler, ağ_hedefleri, yerel_bağımlılıklar, registry, registry_kök_sürümü, registry_kök_özeti, uzak_bağımlılıklar, veritabanı_hedefi, veritabanı_bağlantı_değişkeni, veritabanı_göçleri, veritabanı_istek_bağlamı, e_posta_bağlantı_değişkeni, gizli_anahtar_değişkeni, http_gizli_değişkenleri, http_test_güven_kökü, e_posta_test_güven_kökü, oturum_ömrü_saniye, oturum_kayar, dinleyiciler, bağlantı_sınırı, uzak_adres_bağlantı_sınırı, bağlantı_satır_sınırı, bağlantı_boşta_süresi, bağlantı_yazma_süresi, bağlantı_ömrü, bağlantı_dolu_yanıtı, çok_parçalı_yükleme, e_posta_ek_türleri, gövde_aşımı_rotası, geniş_gövde_rotaları, geniş_gövde_sınırı, veritabanı_parametre_sınırı, dns_çözücü, dns_dnssec, veri_kökü, kamu_son_ekleri, kamu_son_ekleri_özeti, dkim_anahtarları, uygulama_parolası_anahtarları, dav_kimlik_çözücüsü, dav_kökeni, makine_anahtarı_çözücüsü.",
            ));
        }
        if alanlar.insert(ad.clone(), (deger, satir)).is_some() {
            return Err(proje_hatasi(
                "P001",
                &format!("\"{}\" alanı birden çok kez tanımlandı.", ad),
                satir,
                "Her proje alanını yalnız bir kez tanımla.",
            ));
        }
    }

    let (ad, ad_satiri) = gerekli_metni_al(&mut alanlar, "proje")?;
    let (surum, surum_satiri) = gerekli_metni_al(&mut alanlar, "sürüm")?;
    let (morfoloji, morfoloji_satiri) = istege_bagli_metni_al(
        &mut alanlar,
        "morfoloji",
        crate::morfoloji::MORFOLOJI_PROFILI,
    )?;
    let (giris, giris_satiri) = gerekli_metni_al(&mut alanlar, "giriş")?;
    let yerel_bagimliliklar = bagimliliklari_al(&mut alanlar)?;
    let uzak_bagimliliklar = uzak_bagimliliklari_al(&mut alanlar)?;
    let registry = registry_bildirimini_al(&mut alanlar, !uzak_bagimliliklar.is_empty())?;
    let (yetkinlik_yazimlari, yetkinlik_satiri) =
        metin_listesini_al(&mut alanlar, "yetkinlikler", "P015")?;
    let (ag_hedef_yazimlari, ag_hedef_satiri) =
        metin_listesini_al(&mut alanlar, "ağ_hedefleri", "P015")?;
    let veritabani = veritabani_bildirimini_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let (eposta_baglanti_degiskeni, gizli_anahtar_degiskeni, eposta_ek_turleri) =
        kimlik_iletisim::alanlari_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let http_gizli_degiskenleri = http_istek::gizli_adlari_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let web_oturumu = web_oturumu::alanlari_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let dinleyiciler = dinleyici::alanlari_al(&mut alanlar)?;
    let baglanti = baglanti::alanlari_al(&mut alanlar, &dinleyiciler)?;
    let cok_parcali_yukleme = form_yukleme::alani_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let govde_siniri = govde_siniri::alanlari_al(&mut alanlar, veritabani.is_some())?;
    let dns = dns::alanlari_al(&mut alanlar, &yetkinlik_yazimlari, yetkinlik_satiri)?;
    let veri_koku_degiskeni =
        veri_koku::alani_al(&mut alanlar, &yetkinlik_yazimlari, yetkinlik_satiri)?;
    let kamu_son_ekleri = dns::kamu_son_eklerini_al(&mut alanlar, dns.is_some())?;
    let (dkim_anahtarlari, dkim_satiri) = dkim::alanlari_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let makine_anahtari_cozucusu = makine::alani_al(&mut alanlar)?;
    let (uygulama_parolasi_anahtarlari, up_satiri, dav) =
        uygulama_parolasi::alanlari_al(&mut alanlar, &yetkinlik_yazimlari)?;
    let mut yetkinlikler = BTreeSet::new();
    for yazim in yetkinlik_yazimlari {
        let Some(yetkinlik) = Yetkinlik::ayristir(&yazim) else {
            return Err(proje_hatasi(
                "P015",
                &format!("\"{}\" bilinen bir proje yetkinliği değil.", yazim),
                yetkinlik_satiri,
                &format!(
                    "Geçerli yetkinlikler: {}.",
                    Yetkinlik::TUMU
                        .into_iter()
                        .map(Yetkinlik::yazimi)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        };
        if !yetkinlikler.insert(yetkinlik) {
            return Err(proje_hatasi(
                "P015",
                &format!("\"{}\" yetkinliği birden çok kez yazıldı.", yazim),
                yetkinlik_satiri,
                "Her yetkinliği yalnız bir kez bildir.",
            ));
        }
    }
    let mut ag_hedefleri = BTreeSet::new();
    for yazim in ag_hedef_yazimlari {
        let hedef = AgHedefi::bildirimden(&yazim).map_err(|neden| {
            proje_hatasi(
                "P015",
                &format!("Geçersiz ağ hedefi \"{}\": {}.", yazim, neden),
                ag_hedef_satiri,
                "Tam origin yaz; örnek: https://api.example.com veya http://127.0.0.1:8080",
            )
        })?;
        if !ag_hedefleri.insert(hedef) {
            return Err(proje_hatasi(
                "P015",
                &format!("\"{}\" ağ hedefi birden çok kez yazıldı.", yazim),
                ag_hedef_satiri,
                "Her şema+host+port hedefini yalnız bir kez bildir.",
            ));
        }
    }
    let http_test_guven_koku =
        http_guven_koku::al(&mut alanlar, &ag_hedefleri, &http_guven_koku::HTTP)?;
    let eposta_test_guven_koku =
        http_guven_koku::al(&mut alanlar, &ag_hedefleri, &http_guven_koku::EPOSTA)?;
    if yetkinlikler.contains(&Yetkinlik::YerelAg) && !yetkinlikler.contains(&Yetkinlik::Ag) {
        return Err(proje_hatasi(
            "P015",
            "`yerel-ağ` yetkinliği tek başına kullanılamaz.",
            yetkinlik_satiri,
            "Yetkinliklere `ağ`ı da ekle ve hedefleri açıkça bildir.",
        ));
    }
    if yetkinlikler.contains(&Yetkinlik::WebOturumu)
        && !yetkinlikler.contains(&Yetkinlik::AgSunucusu)
    {
        return Err(proje_hatasi(
            "P015",
            "`web-oturumu` yetkinliği tek başına kullanılamaz.",
            yetkinlik_satiri,
            "Yetkinliklere `ağ-sunucusu`nu da ekle.",
        ));
    }
    if yetkinlikler.contains(&Yetkinlik::Ag) == ag_hedefleri.is_empty() {
        return Err(proje_hatasi(
            "P015",
            "`ağ` yetkinliği ile `ağ_hedefleri` birlikte ve boş olmayan biçimde bildirilmelidir.",
            if yetkinlikler.contains(&Yetkinlik::Ag) {
                ag_hedef_satiri
            } else {
                yetkinlik_satiri
            },
            "Ağ gerekmiyorsa ikisini de boş bırak; gerekiyorsa `ağ` ve en az bir tam origin yaz.",
        ));
    }
    if ag_hedefleri
        .iter()
        .any(|hedef| hedef.semasi() == crate::yetkinlik::AgSemasi::Http)
        && !yetkinlikler.contains(&Yetkinlik::YerelAg)
    {
        return Err(proje_hatasi(
            "P015",
            "Düz http:// hedefi yalnız açık `yerel-ağ` yetkinliğiyle kullanılabilir.",
            ag_hedef_satiri,
            "Public ağ için https:// kullan; yerel geliştirme gerekiyorsa `yerel-ağ`ı ayrıca bildir.",
        ));
    }

    if ad.trim().is_empty() || ad.chars().any(char::is_control) {
        return Err(proje_hatasi(
            "P003",
            "Proje adı boş ya da denetim karakterli olamaz.",
            ad_satiri,
            "Kısa ve ayırt edici bir proje adı yaz.",
        ));
    }
    if !gecerli_surum(&surum) {
        return Err(proje_hatasi(
            "P003",
            &format!("\"{}\" geçerli bir proje sürümü değil.", surum),
            surum_satiri,
            "Sürümü üç sayıyla yaz: 0.1.0",
        ));
    }
    if morfoloji != crate::morfoloji::MORFOLOJI_PROFILI {
        return Err(proje_hatasi(
            "P011",
            &format!(
                "\"{}\" morfoloji profili bu derleyicide desteklenmiyor.",
                morfoloji
            ),
            morfoloji_satiri,
            &format!(
                "Bu sürüm için `morfoloji \"{}\" olsun` yaz.",
                crate::morfoloji::MORFOLOJI_PROFILI
            ),
        ));
    }
    if let Err(neden) = girisi_dogrula(&giris) {
        return Err(proje_hatasi(
            "P004",
            &format!("Geçersiz giriş dosyası \"{}\": {}.", giris, neden),
            giris_satiri,
            "Giriş proje içinde kalan göreli bir .dil yolu olmalı; örnek: program.dil",
        ));
    }

    let bildirim = ProjeBildirimi {
        ad,
        surum,
        morfoloji,
        giris,
        yetkinlikler,
        ag_hedefleri,
        yerel_bagimliliklar,
        registry,
        uzak_bagimliliklar,
        veritabani,
        eposta_baglanti_degiskeni,
        gizli_anahtar_degiskeni,
        http_gizli_degiskenleri,
        http_test_guven_koku,
        eposta_test_guven_koku,
        web_oturumu,
        dinleyiciler,
        baglanti,
        cok_parcali_yukleme,
        eposta_ek_turleri,
        govde_siniri,
        dns,
        veri_koku_degiskeni,
        kamu_son_ekleri,
        dkim_anahtarlari,
        uygulama_parolasi_anahtarlari,
        dav,
        makine_anahtari_cozucusu,
    };
    dkim::ad_cakismasini_denetle(&bildirim, dkim_satiri)?;
    uygulama_parolasi::ad_cakismasini_denetle(&bildirim, up_satiri)?;
    Ok(bildirim)
}

impl ProjeBildirimi {
    pub fn yetkinlik_politikasi(&self) -> YetkinlikPolitikasi {
        YetkinlikPolitikasi::proje(self.yetkinlikler.clone(), self.ag_hedefleri.clone())
    }

    /// K-394: bildirim `veri-okuma` ya da `veri-yazma` açıyor mu.
    pub fn veri_yetkinligi_var(&self) -> bool {
        self.yetkinlikler.contains(&Yetkinlik::VeriOkuma)
            || self.yetkinlikler.contains(&Yetkinlik::VeriYazma)
    }
}

fn veritabani_bildirimini_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    yetkinlikler: &[String],
) -> Result<Option<VeritabaniBildirimi>, Tani> {
    let hedef = istege_bagli_sabit_metni_al(alanlar, "veritabanı_hedefi")?;
    let degisken = istege_bagli_sabit_metni_al(alanlar, "veritabanı_bağlantı_değişkeni")?;
    let gocler = istege_bagli_sabit_metni_al(alanlar, "veritabanı_göçleri")?;
    let istek_baglami = istege_bagli_sabit_metni_al(alanlar, "veritabanı_istek_bağlamı")?;
    let yetkili = yetkinlikler.iter().any(|y| y == "veritabanı");
    if !yetkili
        && hedef.is_none()
        && degisken.is_none()
        && gocler.is_none()
        && istek_baglami.is_none()
    {
        return Ok(None);
    }
    let Some((hedef, satir)) = hedef else {
        return Err(proje_hatasi(
            "P015",
            "`veritabanı` yetkinliği secretsiz hedef kimliği istiyor.",
            1,
            "Örnek: veritabanı_hedefi \"postgresql://127.0.0.1:5432/uygulama\" olsun",
        ));
    };
    if !yetkili {
        return Err(proje_hatasi(
            "P015",
            "Veritabanı ayarı var ama `veritabanı` yetkinliği açık değil.",
            satir,
            "Yetkinliklere \"veritabanı\" ekle veya üç veritabanı alanını kaldır.",
        ));
    }
    let hedef = VeritabaniHedefi::ayristir(&hedef).map_err(|neden| {
        proje_hatasi(
            "P015",
            &format!("Geçersiz veritabanı hedefi: {}.", neden),
            satir,
            "İlk profil yalnız secretsiz postgresql://localhost:5432/veritabani hedefidir.",
        )
    })?;
    let Some((baglanti_degiskeni, degisken_satiri)) = degisken else {
        return Err(proje_hatasi(
            "P015",
            "Veritabanı bağlantı ortam değişkeni eksik.",
            satir,
            "Örnek: veritabanı_bağlantı_değişkeni \"UYGULAMA_DATABASE_URL\" olsun",
        ));
    };
    let mut karakterler = baglanti_degiskeni.chars();
    if !karakterler
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        || !karakterler.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    {
        return Err(proje_hatasi(
            "P015",
            "Veritabanı bağlantı ortam değişkeni A-Z, 0-9 ve _ biçiminde olmalı.",
            degisken_satiri,
            "Sır değerini değil yalnız ortam değişkeninin adını yaz; örnek: UYGULAMA_DATABASE_URL.",
        ));
    }
    let Some((gocler, goc_satiri)) = gocler else {
        return Err(proje_hatasi(
            "P015",
            "Veritabanı migration klasörü eksik.",
            satir,
            "Örnek: veritabanı_göçleri \"göçler\" olsun",
        ));
    };
    if let Err(neden) = proje_icinde_goreli_yol(&gocler) {
        return Err(proje_hatasi(
            "P015",
            &format!("Geçersiz migration klasörü: {}.", neden),
            goc_satiri,
            "Migration klasörü proje kökünde kalan göreli bir yol olmalı.",
        ));
    }
    let istek_baglami_cozucusu = match istek_baglami {
        Some((cozucu, _)) if postgresql_islev_adi_gecerli(&cozucu) => Some(cozucu),
        Some((_, cozucu_satiri)) => {
            return Err(proje_hatasi(
                "P015",
                "Veritabanı istek bağlamı çözücüsü şema.işlev biçiminde olmalı.",
                cozucu_satiri,
                "Yalnız küçük ASCII harf, sayı ve _ kullan; örnek: platform.session_context.",
            ));
        }
        None => None,
    };
    Ok(Some(VeritabaniBildirimi {
        hedef,
        baglanti_degiskeni,
        gocler,
        istek_baglami_cozucusu,
    }))
}

fn postgresql_islev_adi_gecerli(ad: &str) -> bool {
    let mut parcalar = ad.split('.');
    let gecerli = |parca: &str| {
        let mut karakterler = parca.chars();
        karakterler
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
            && karakterler.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    matches!(
        (parcalar.next(), parcalar.next(), parcalar.next()),
        (Some(sema), Some(islev), None) if gecerli(sema) && gecerli(islev)
    )
}

fn istege_bagli_sabit_metni_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
) -> Result<Option<(String, usize)>, Tani> {
    let Some((ifade, satir)) = alanlar.remove(ad) else {
        return Ok(None);
    };
    match ifade.turu() {
        Ifade::MetinSabiti(deger) => Ok(Some((deger.clone(), satir))),
        _ => Err(proje_hatasi(
            "P001",
            &format!("\"{}\" alanı sabit Metin olmalı.", ad),
            satir,
            &format!("Örnek: {} \"...\" olsun", ad),
        )),
    }
}

fn proje_icinde_goreli_yol(yol: &str) -> Result<(), &'static str> {
    let yol = Path::new(yol);
    if yol.as_os_str().is_empty() || yol.is_absolute() {
        return Err("yol boş ya da mutlak olamaz");
    }
    if yol
        .components()
        .any(|bilesen| !matches!(bilesen, Component::Normal(_)))
    {
        return Err("yol . veya .. bileşeni taşıyamaz");
    }
    Ok(())
}

fn istege_bagli_metni_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
    varsayilan: &str,
) -> Result<(String, usize), Tani> {
    let Some((ifade, satir)) = alanlar.remove(ad) else {
        return Ok((varsayilan.to_string(), 1));
    };
    match ifade.turu() {
        Ifade::MetinSabiti(deger) => Ok((deger.clone(), satir)),
        _ => Err(proje_hatasi(
            "P001",
            &format!("\"{}\" alanı Metin olmalı.", ad),
            satir,
            &format!("Örnek: {} \"...\" olsun", ad),
        )),
    }
}

/// Yerel bağımlılık alanını resmî biçimde günceller. Önce eski bildirim,
/// sonra üretilen bildirim doğrulanır; hata varsa çağıran hiçbir şey yazmaz.
/// Yorumlar ve diğer alanlar korunur, yollar sıralanıp tekilleştirilir.
pub fn yerel_bagimliliklari_guncelle(kaynak: &str, yollar: &[String]) -> Result<String, Tani> {
    bildirimi_oku(kaynak)?;
    let mut yollar = yollar.to_vec();
    yollar.sort();
    yollar.dedup();
    for yol in &yollar {
        if let Err(neden) = bagimlilik_yolunu_dogrula(yol) {
            return Err(proje_hatasi(
                "P005",
                &format!("Geçersiz yerel bağımlılık yolu \"{}\": {}.", yol, neden),
                1,
                "Göreli bir proje klasörü yaz; örnek: ../ortak",
            ));
        }
    }

    let ifade = if yollar.is_empty() {
        "boş liste".to_string()
    } else {
        let ogeler = yollar
            .iter()
            .map(|yol| format!("\"{}\"", metni_kacir(yol)))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{} listesi", ogeler)
    };
    let yeni_satir = format!("yerel_bağımlılıklar {} olsun", ifade);
    let mut satirlar = Vec::new();
    let mut degisti = false;
    for satir in kaynak.lines() {
        let kirpilmis = satir.trim_start();
        if !kirpilmis.starts_with('#')
            && kirpilmis.split_whitespace().next() == Some("yerel_bağımlılıklar")
        {
            satirlar.push(yeni_satir.clone());
            degisti = true;
        } else {
            satirlar.push(satir.to_string());
        }
    }
    if !degisti {
        if satirlar.last().is_some_and(|satir| !satir.is_empty()) {
            satirlar.push(String::new());
        }
        satirlar.push(yeni_satir);
    }
    let aday = format!("{}\n", satirlar.join("\n"));
    bildirimi_oku(&aday)?;
    crate::bicimleyici::bicimle(&aday)
}

/// Exact uzak bağımlılıklarla registry root sabitlemesini tek aday bildirimde
/// günceller. Çağıran bu kaynakla bütün grafiği doğrulamadan diske yazmaz.
pub fn uzak_bagimliliklari_guncelle(
    kaynak: &str,
    registry: Option<&RegistryBildirimi>,
    bagimliliklar: &[UzakBagimlilik],
) -> Result<String, Tani> {
    bildirimi_oku(kaynak)?;
    let mut bagimliliklar = bagimliliklar.to_vec();
    bagimliliklar.sort();
    bagimliliklar.dedup();
    if !bagimliliklar.is_empty() && registry.is_none() {
        return Err(proje_hatasi(
            "P017",
            "Uzak bağımlılık registry root sabitlemesi olmadan güncellenemez.",
            1,
            "HTTPS registry origin'i, root sürümünü ve SHA-256 özetini birlikte bildir.",
        ));
    }

    let uzak_ifadesi = if bagimliliklar.is_empty() {
        "boş liste".to_string()
    } else {
        format!(
            "{} listesi",
            bagimliliklar
                .iter()
                .map(|bag| format!("\"{}@{}\"", metni_kacir(&bag.ad), bag.surum))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let mut yeniler = HashMap::new();
    yeniler.insert(
        "uzak_bağımlılıklar",
        Some(format!("uzak_bağımlılıklar {} olsun", uzak_ifadesi)),
    );
    match registry {
        Some(registry) => {
            yeniler.insert(
                "registry",
                Some(format!(
                    "registry \"{}\" olsun",
                    metni_kacir(&registry.origin)
                )),
            );
            yeniler.insert(
                "registry_kök_sürümü",
                Some(format!(
                    "registry_kök_sürümü \"{}\" olsun",
                    registry.kok_surumu
                )),
            );
            yeniler.insert(
                "registry_kök_özeti",
                Some(format!(
                    "registry_kök_özeti \"{}\" olsun",
                    registry.kok_sha256
                )),
            );
        }
        None => {
            yeniler.insert("registry", None);
            yeniler.insert("registry_kök_sürümü", None);
            yeniler.insert("registry_kök_özeti", None);
        }
    }

    let mut satirlar = Vec::new();
    let mut gorulen = BTreeSet::new();
    for satir in kaynak.lines() {
        let kirpilmis = satir.trim_start();
        let alan = kirpilmis.split_whitespace().next().unwrap_or("");
        if !kirpilmis.starts_with('#') {
            if let Some(yeni) = yeniler.get(alan) {
                if gorulen.insert(alan.to_string()) {
                    if let Some(yeni) = yeni {
                        satirlar.push(yeni.clone());
                    }
                }
                continue;
            }
        }
        satirlar.push(satir.to_string());
    }
    for alan in [
        "registry",
        "registry_kök_sürümü",
        "registry_kök_özeti",
        "uzak_bağımlılıklar",
    ] {
        if !gorulen.contains(alan) {
            if let Some(Some(yeni)) = yeniler.get(alan) {
                if satirlar.last().is_some_and(|satir| !satir.is_empty()) {
                    satirlar.push(String::new());
                }
                satirlar.push(yeni.clone());
            }
        }
    }
    let aday = format!("{}\n", satirlar.join("\n"));
    bildirimi_oku(&aday)?;
    crate::bicimleyici::bicimle(&aday)
}

fn gerekli_metni_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
) -> Result<(String, usize), Tani> {
    let (ifade, satir) = alanlar.remove(ad).ok_or_else(|| {
        proje_hatasi(
            "P002",
            &format!("Proje bildiriminde \"{}\" alanı eksik.", ad),
            1,
            &format!("{} \"...\" olsun satırını ekle.", ad),
        )
    })?;
    match ifade.turu() {
        Ifade::MetinSabiti(deger) => Ok((deger.clone(), satir)),
        _ => Err(proje_hatasi(
            "P001",
            &format!("\"{}\" alanı Metin olmalı.", ad),
            satir,
            &format!("Örnek: {} \"...\" olsun", ad),
        )),
    }
}

fn bagimliliklari_al(alanlar: &mut HashMap<String, (Ifade, usize)>) -> Result<Vec<String>, Tani> {
    let Some((ifade, satir)) = alanlar.remove("yerel_bağımlılıklar") else {
        return Ok(Vec::new());
    };
    let yollar = match ifade.turu() {
        Ifade::BosListe => Vec::new(),
        Ifade::ListeSabiti(ogeler) => ogeler
            .iter()
            .map(|oge| match oge.turu() {
                Ifade::MetinSabiti(yol) => Ok(yol.clone()),
                _ => Err(proje_hatasi(
                    "P005",
                    "Yerel bağımlılıkların her biri Metin yol olmalı.",
                    satir,
                    "Örnek: yerel_bağımlılıklar \"../ortak\", \"../grafik\" listesi olsun",
                )),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(proje_hatasi(
                "P005",
                "\"yerel_bağımlılıklar\" bir Metin listesi olmalı.",
                satir,
                "Örnek: yerel_bağımlılıklar \"../ortak\" listesi olsun",
            ));
        }
    };

    let mut gorulen = std::collections::HashSet::new();
    for yol in &yollar {
        if let Err(neden) = bagimlilik_yolunu_dogrula(yol) {
            return Err(proje_hatasi(
                "P005",
                &format!("Geçersiz yerel bağımlılık yolu \"{}\": {}.", yol, neden),
                satir,
                "Göreli bir proje klasörü yaz; örnek: ../ortak",
            ));
        }
        if !gorulen.insert(yol) {
            return Err(proje_hatasi(
                "P005",
                &format!("\"{}\" yerel bağımlılığı birden çok kez yazıldı.", yol),
                satir,
                "Her yerel proje yolunu yalnız bir kez yaz.",
            ));
        }
    }
    Ok(yollar)
}

fn uzak_bagimliliklari_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
) -> Result<Vec<UzakBagimlilik>, Tani> {
    let (yazimlar, satir) = metin_listesini_al(alanlar, "uzak_bağımlılıklar", "P017")?;
    let mut sonuc = Vec::new();
    let mut adlar = BTreeSet::new();
    for yazim in yazimlar {
        let bagimlilik = UzakBagimlilik::ayristir(&yazim).map_err(|neden| {
            proje_hatasi(
                "P017",
                &format!("Geçersiz exact uzak bağımlılık \"{}\": {}", yazim, neden),
                satir,
                "Uzak paketi ad@X.Y.Z biçiminde yaz; örnek: grafik@1.2.3",
            )
        })?;
        if !adlar.insert(bagimlilik.ad.clone()) {
            return Err(proje_hatasi(
                "P017",
                &format!(
                    "\"{}\" uzak paketi birden çok kez bildirildi.",
                    bagimlilik.ad
                ),
                satir,
                "Her paket adını yalnız bir exact sürümle bildir.",
            ));
        }
        sonuc.push(bagimlilik);
    }
    Ok(sonuc)
}

fn registry_bildirimini_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    zorunlu: bool,
) -> Result<Option<RegistryBildirimi>, Tani> {
    let origin = opsiyonel_metni_al(alanlar, "registry", "P017")?;
    let kok_surumu = opsiyonel_metni_al(alanlar, "registry_kök_sürümü", "P017")?;
    let kok_ozeti = opsiyonel_metni_al(alanlar, "registry_kök_özeti", "P017")?;
    if origin.is_none() && kok_surumu.is_none() && kok_ozeti.is_none() {
        if zorunlu {
            return Err(proje_hatasi(
                "P017",
                "Uzak bağımlılıklar registry origin'i ve root sabitlemesi istiyor.",
                1,
                "registry, registry_kök_sürümü ve registry_kök_özeti alanlarını birlikte ekle.",
            ));
        }
        return Ok(None);
    }
    let (origin, satir) = origin.ok_or_else(|| {
        proje_hatasi(
            "P017",
            "Registry yapılandırmasında `registry` alanı eksik.",
            1,
            "Üç registry alanını birlikte bildir.",
        )
    })?;
    let (kok_surumu, kok_satiri) = kok_surumu.ok_or_else(|| {
        proje_hatasi(
            "P017",
            "Registry yapılandırmasında `registry_kök_sürümü` eksik.",
            satir,
            "Pozitif ağ dışı root sürümünü Metin olarak yaz.",
        )
    })?;
    let (kok_sha256, ozet_satiri) = kok_ozeti.ok_or_else(|| {
        proje_hatasi(
            "P017",
            "Registry yapılandırmasında `registry_kök_özeti` eksik.",
            satir,
            "Ağ dışından doğruladığın sha256:<64 küçük hex> özetini yaz.",
        )
    })?;

    let kok_surumu = kok_surumu
        .parse::<u64>()
        .ok()
        .filter(|s| *s > 0 && s.to_string() == kok_surumu);
    let Some(kok_surumu) = kok_surumu else {
        return Err(proje_hatasi(
            "P017",
            "Registry root sürümü pozitif ondalık sayı olmalı.",
            kok_satiri,
            "Örnek: registry_kök_sürümü \"1\" olsun",
        ));
    };
    RegistryBildirimi::yeni(&origin, kok_surumu, &kok_sha256)
        .map(Some)
        .map_err(|neden| {
            proje_hatasi(
                "P017",
                &neden,
                if neden.contains("özet") {
                    ozet_satiri
                } else {
                    satir
                },
                if neden.contains("özet") {
                    "Root metadata byte'larının ağ dışından doğrulanan SHA-256 özetini yaz."
                } else {
                    "Yol taşımayan tam bir https:// origin ve pozitif root sürümü yaz."
                },
            )
        })
}

fn opsiyonel_metni_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
    kod: &str,
) -> Result<Option<(String, usize)>, Tani> {
    let Some((ifade, satir)) = alanlar.remove(ad) else {
        return Ok(None);
    };
    match ifade.turu() {
        Ifade::MetinSabiti(deger) => Ok(Some((deger.clone(), satir))),
        _ => Err(proje_hatasi(
            kod,
            &format!("\"{}\" alanı Metin olmalı.", ad),
            satir,
            &format!("Örnek: {} \"...\" olsun", ad),
        )),
    }
}

fn metin_listesini_al(
    alanlar: &mut HashMap<String, (Ifade, usize)>,
    ad: &str,
    kod: &str,
) -> Result<(Vec<String>, usize), Tani> {
    let Some((ifade, satir)) = alanlar.remove(ad) else {
        return Ok((Vec::new(), 1));
    };
    let yazimlar = match ifade.turu() {
        Ifade::BosListe => Vec::new(),
        Ifade::ListeSabiti(ogeler) => ogeler
            .iter()
            .map(|oge| match oge.turu() {
                Ifade::MetinSabiti(yazim) => Ok(yazim.clone()),
                _ => Err(proje_hatasi(
                    kod,
                    &format!("\"{}\" alanındaki her öğe Metin olmalı.", ad),
                    satir,
                    &format!("Örnek: {} \"değer\" listesi olsun", ad),
                )),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(proje_hatasi(
                kod,
                &format!("\"{}\" bir Metin listesi olmalı.", ad),
                satir,
                &format!("Örnek: {} boş liste olsun", ad),
            ));
        }
    };
    Ok((yazimlar, satir))
}

pub(crate) fn gecerli_surum(surum: &str) -> bool {
    let parcalar: Vec<&str> = surum.split('.').collect();
    parcalar.len() == 3
        && parcalar.iter().all(|p| {
            !p.is_empty()
                && p.chars().all(|k| k.is_ascii_digit())
                && (p == &"0" || !p.starts_with('0'))
                && p.parse::<u64>().is_ok()
        })
}

pub(crate) fn gecerli_paket_adi(ad: &str) -> bool {
    if ad.len() > 128 {
        return false;
    }
    // K-363: spec/07 "küçük harfli tek Türkçe/Latin tanımlayıcı" der; eski
    // `is_alphabetic` Kiril/Yunan homoglifini, CJK'yı, bağ harfini (ﬁ) ve
    // birleştirici imleri (U+0345) kabul ediyordu. Küme lexer alfabesidir.
    let kucuk_harf = |k: char| crate::sozcukleyici::harf_gecerli(k) && !k.is_uppercase();
    let mut harfler = ad.chars();
    matches!(harfler.next(), Some(k) if kucuk_harf(k) && !k.is_ascii_digit())
        && harfler.all(kucuk_harf)
}

/// K-366: tüketicinin (yerel bağımlılık P007, registry) paket adı reddinin
/// tek metni; `dil paketle` ve imzalı yayın doğrulaması aynı kuralı kullanır.
pub(crate) fn paket_adi_hatasi(ad: &str) -> Option<String> {
    (!gecerli_paket_adi(ad)).then(|| {
        format!(
            "\"{}\" paket adı kaynakta tek kelime olarak kullanılamaz.",
            ad
        )
    })
}

fn gecerli_sha256(ozet: &str) -> bool {
    ozet.strip_prefix("sha256:").is_some_and(|ham| {
        ham.len() == 64
            && ham
                .bytes()
                .all(|bayt| bayt.is_ascii_digit() || (b'a'..=b'f').contains(&bayt))
    })
}

fn girisi_dogrula(giris: &str) -> Result<(), &'static str> {
    if giris.is_empty() {
        return Err("yol boş");
    }
    if giris.contains(['\\', ':']) {
        return Err("platforma bağlı yol işareti kullanılamaz");
    }
    let yol = Path::new(giris);
    if yol.is_absolute() {
        return Err("mutlak yol kullanılamaz");
    }
    if yol.extension().and_then(|e| e.to_str()) != Some("dil") {
        return Err("uzantı .dil olmalı");
    }
    if yol.components().any(|b| !matches!(b, Component::Normal(_))) {
        return Err("yol proje dışına çıkamaz");
    }
    Ok(())
}

fn bagimlilik_yolunu_dogrula(yol: &str) -> Result<(), &'static str> {
    if yol.is_empty() || yol.chars().any(char::is_control) {
        return Err("yol boş ya da denetim karakterli");
    }
    if yol.contains(['\\', ':']) {
        return Err("platforma bağlı yol işareti kullanılamaz");
    }
    let yol = Path::new(yol);
    if yol.is_absolute() {
        return Err("mutlak yol kullanılamaz");
    }
    if yol
        .components()
        .any(|b| matches!(b, Component::RootDir | Component::Prefix(_)))
    {
        return Err("yol göreli olmalı");
    }
    if !yol
        .components()
        .any(|b| matches!(b, Component::Normal(_) | Component::ParentDir))
    {
        return Err("yol bir proje klasörü göstermeli");
    }
    Ok(())
}

/// `proje.dil` alan adları (K-381 bağlantı ayarları `baglanti::ALANLAR`'da).
fn bilinen_alan(ad: &str) -> bool {
    matches!(
        ad,
        "proje"
            | "sürüm"
            | "morfoloji"
            | "giriş"
            | "yetkinlikler"
            | "ağ_hedefleri"
            | "yerel_bağımlılıklar"
            | "registry"
            | "registry_kök_sürümü"
            | "registry_kök_özeti"
            | "uzak_bağımlılıklar"
            | "veritabanı_hedefi"
            | "veritabanı_bağlantı_değişkeni"
            | "veritabanı_göçleri"
            | "veritabanı_istek_bağlamı"
            | "e_posta_bağlantı_değişkeni"
            | "gizli_anahtar_değişkeni"
            | "http_gizli_değişkenleri"
            | "http_test_güven_kökü"
            | "e_posta_test_güven_kökü"
            | "oturum_ömrü_saniye"
            | "oturum_kayar"
            | "dinleyiciler"
            | "çok_parçalı_yükleme"
            | "e_posta_ek_türleri"
            | "dns_çözücü"
            | "dns_dnssec"
            | "veri_kökü"
            | "kamu_son_ekleri"
            | "kamu_son_ekleri_özeti"
            | "dkim_anahtarları"
            | "uygulama_parolası_anahtarları"
            | "dav_kimlik_çözücüsü"
            | "dav_kökeni"
            | "makine_anahtarı_çözücüsü"
    ) || baglanti::ALANLAR.contains(&ad)
        || govde_siniri::ALANLAR.contains(&ad)
}

fn metni_kacir(metin: &str) -> String {
    metin.replace('\\', "\\\\").replace('"', "\\\"")
}

fn cumle_satiri(cumle: &Cumle) -> usize {
    match cumle {
        Cumle::Yaz { satir, .. }
        | Cumle::Olsun { satir, .. }
        | Cumle::KezTekrarla { satir, .. }
        | Cumle::Gorunum { satir, .. }
        | Cumle::AralikDongusu { satir, .. }
        | Cumle::OlduguSurece { satir, .. }
        | Cumle::OlanaKadar { satir, .. }
        | Cumle::Ise { satir, .. }
        | Cumle::Artir { satir, .. }
        | Cumle::Azalt { satir, .. }
        | Cumle::Sor { satir, .. }
        | Cumle::Ekle { satir, .. }
        | Cumle::HerBiri { satir, .. }
        | Cumle::Gore { satir, .. }
        | Cumle::Kullan { satir, .. }
        | Cumle::Olmali { satir, .. }
        | Cumle::AlanAta { satir, .. }
        | Cumle::Dondur { satir, .. }
        | Cumle::HataDondur { satir, .. }
        | Cumle::BolVeAta { satir, .. }
        | Cumle::CagriCumlesi { satir, .. }
        | Cumle::ProgramiBitir { satir, .. }
        | Cumle::SunucuBaslat { satir, .. }
        | Cumle::IstekGeldiginde { satir, .. }
        | Cumle::BaglantiGeldiginde { satir, .. }
        | Cumle::BaglantiyaYaz { satir, .. }
        | Cumle::BaglantiyiKapat { satir }
        | Cumle::YanitGonder { satir, .. }
        | Cumle::YanitEtagi { satir, .. }
        | Cumle::Yonlendir { satir, .. }
        | Cumle::CerezYaz { satir, .. }
        | Cumle::Sil { satir, .. }
        | Cumle::CerezSil { satir, .. }
        | Cumle::RotaPolitikasi { satir, .. }
        | Cumle::RotaAlaniGerekli { satir, .. }
        | Cumle::OturumAc { satir, .. }
        | Cumle::OturumKapat { satir, .. }
        | Cumle::Eszamanli { satir, .. }
        | Cumle::HepsiniBekle { satir, .. }
        | Cumle::IcindeBlogu { satir, .. }
        | Cumle::IsikAyarla { satir, .. }
        | Cumle::Bekle { satir, .. }
        | Cumle::SozlukAta { satir, .. }
        | Cumle::DosyayaYaz { satir, .. } => *satir,
        Cumle::IslemTanimi(islem) => islem.satir,
        Cumle::YapiTanimi(yapi) => yapi.satir,
        Cumle::TestBlogu(test) => test.satir,
    }
}

fn proje_hatasi(kod: &str, mesaj: &str, satir: usize, oneri: &str) -> Tani {
    Tani::yeni(kod, mesaj.into(), satir, 1, 1).onerili(oneri.into())
}
