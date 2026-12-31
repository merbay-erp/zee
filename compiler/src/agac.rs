//! Soyut sözdizimi ağacı (AST).

mod koken;
mod oran_yollari;
pub(crate) use koken::rota_kokenlerini_isaretle;
pub use koken::{kaynak_kokenlerini_izle, KaynakKokenNobetcisi};
pub use oran_yollari::sabit_uc_nokta;

use std::collections::HashMap;
use std::num::NonZeroUsize;

use crate::kayan::Genislik;
use crate::kimlik::{IslemId, SymbolId, YapiId};

/// Derlenmiş program: üst düzey cümleler + ada göre işlem tanımları.
/// İşlem gövdeleri buraya kaldırılır (hoist); hem denetleyici hem yorumlayıcı
/// aynı kayıttan okur.
#[derive(Debug, Clone)]
pub struct Program {
    pub cumleler: Vec<Cumle>,
    pub islemler: HashMap<String, Islem>,
    /// Yapı tanımları; checker depolama konumundan ayrı `YapiId` dizini kurar.
    pub yapilar: Vec<Yapi>,
    /// `test "..."` blokları — `dil çalıştır` bunları atlar, `dil dene` koşar.
    pub testler: Vec<Test>,
}

/// `test "<açıklama>"` bloğu (K-025). Her test taze bir ortamda koşar.
#[derive(Debug, Clone)]
pub struct Test {
    pub ad: String,
    pub govde: Vec<Cumle>,
    pub satir: usize,
    /// Test bir birimden alındıysa o birimin kökeni; tanılar bu kökenle
    /// etiketlenir (K-164/ADR-072). Ana kaynağın testi `None`dır.
    pub koken: Option<String>,
}

/// "yapı Öğrenci" tanımı: alan adı + tür yazımı ("TamSayı", "Metin"...).
#[derive(Debug, Clone)]
pub struct Yapi {
    pub ad: String,
    pub alanlar: Vec<(String, String)>,
    pub satir: usize,
}

/// "işlem ortalamayı hesapla" tanımı. Ad çok kelimeli bir eylem cümlesidir.
#[derive(Debug, Clone)]
pub struct Islem {
    pub ad: String,
    pub parametreler: Vec<Parametre>,
    /// `işlem` saf/yardımcı hesaplamayı, `eylem` ise uygulamanın yeniden
    /// kullanılabilir ve işlem sınırı taşıyan iş kuralını tanımlar (K-087).
    pub tur: IslemTuru,
    /// Yükleyicinin kaynak sınırında işaretlediği görünürlük. Sözdizimi
    /// değildir; geçişli paketin işlemi üst paketçe örtük yeniden açılmaz.
    pub disari_acik: bool,
    /// K-086 açık dönüş sözleşmesi: `<Tür> döndürür`; değer dönmüyorsa
    /// `değer döndürmez`. Yerel başlangıç işlemlerinde yazılmayabilir.
    pub donus_turu_yazimi: Option<String>,
    pub donus_satiri: Option<usize>,
    pub govde: Vec<Cumle>,
    pub satir: usize,
    /// İşlem bir birim/paketten alındıysa tanımlandığı kaynağın kökeni.
    /// Gövdesinde doğan derleme ve çalışma tanıları bu kökenle etiketlenir;
    /// ana kaynağın işlemi `None`dır (K-164/ADR-072).
    pub koken: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslemTuru {
    Islem,
    Eylem,
}

/// Web adaptörünün kaynakta açıkça bağladığı HTTP yöntemi. `None` taşıyan
/// eski rotalar geriye uyum için yalnız GET sayılır (K-087).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpYontemi {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
    /// RFC-0047 A (ADR-182 dilim C): yalnız `dav istemcisi gerekli` rotasında.
    Propfind,
    Report,
    Mkcalendar,
    Proppatch,
    Mkcol,
}

/// Rota erişim sözleşmesi. Güvenli olmayan her rota bunu gövdesinin ilk
/// cümlesinde açıklar; "public" olma da sessiz varsayım değildir (K-088).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RotaErisimi {
    HerkeseAcik,
    Oturumlu,
    Rol(String),
}

/// K-335: `herkese açık önbelleklenebilir N saniye` için kabul edilen paylaşılan
/// önbellek ömrü aralığı (s-maxage). Üst sınır bir gündür.
pub const ROTA_ONBELLEK_ALT_SANIYE: u32 = 1;
pub const ROTA_ONBELLEK_UST_SANIYE: u32 = 86_400;

/// K-335/K-405: `herkese açık` politikasının özel biçimleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RotaKipi {
    #[default]
    Olagan,
    /// `herkese açık önbelleklenebilir N saniye` — paylaşılan önbellek ömrü (s-maxage).
    Onbellekli(u32),
    /// `herkese açık makine uç noktası` — CSRF/Origin, oturum ve çerez yüzeyi
    /// olmayan POST makine ucu (ADR-179).
    Makine,
    /// RFC-0047 F (ADR-182 dilim C): `dav istemcisi gerekli` — çerezsiz Basic +
    /// uygulama parolasıyla kimlikli, CSRF/Origin muafiyetli DAV istemci rotası.
    Dav,
    /// K-449 (RFC-0049 C): `makine anahtarı gerekli` — makine ucunun bütün
    /// kurallarını taşır, kimliği `Authorization: Bearer` ile rota öncesi çözer.
    MakineAnahtarli,
}

impl RotaKipi {
    /// Ham gövdeli, çerezsiz ve CSRF'siz POST makine ucu mu?
    pub const fn makine_mi(self) -> bool {
        matches!(self, Self::Makine | Self::MakineAnahtarli)
    }
}

/// K-405: makine uç noktası isteğinin ham gövde tavanı (bayt); aşım 413'tür.
pub const MAKINE_GOVDE_SINIRI: usize = 8 * 1024;

impl Program {
    /// K-405 (ADR-179): `herkese açık makine uç noktası` taşıyan POST
    /// rotalarının sabit, öneksiz yolları. Native adaptör istek gövdesini
    /// okumadan, yorumlayıcı formu ayrıştırmadan önce aynı kümeye bakar.
    pub fn makine_uc_noktasi_yollari(&self) -> std::collections::BTreeSet<String> {
        self.cumleler
            .iter()
            .filter_map(|cumle| match cumle {
                Cumle::IstekGeldiginde {
                    yontem: Some(HttpYontemi::Post),
                    yol,
                    onekli: false,
                    govde,
                    ..
                } if matches!(
                    govde.first(),
                    Some(Cumle::RotaPolitikasi { kip, .. }) if kip.makine_mi()
                ) =>
                {
                    match yol.turu() {
                        Ifade::MetinSabiti(yol) => Some(yol.clone()),
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect()
    }
}

/// RFC-0047: (yol, önekli, POST) kaydı. POST için yalnız açık DAV POST
/// bildirimi tarayıcı oturumu ve form işleme yolunu devre dışı bırakır.
pub struct DavYollari(Vec<(String, bool, bool)>);

impl DavYollari {
    pub fn bos_mu(&self) -> bool {
        self.0.is_empty()
    }

    pub fn eslesir(&self, yol: &str, yontem: &str) -> bool {
        let post = yontem == "POST";
        // COPY/MOVE tanınan DAV istekleridir, kayıtlı rota yöntemi değildir.
        // Yalnız eşleşen yolda DAV kökeni denetlenir, sonra 501 döner.
        (matches!(yontem, "OPTIONS" | "COPY" | "MOVE")
            || HttpYontemi::ayristir(yontem).is_some_and(HttpYontemi::dav_yontemi))
            && self.0.iter().any(|(kayitli, onekli, dav_post)| {
                (!post || *dav_post) && (yol == kayitli || (*onekli && yol.starts_with(kayitli)))
            })
    }
}

impl Program {
    /// Native adaptör ve yorumlayıcı gövdeyi okumadan aynı sınıfı seçer.
    pub fn dav_yollari(&self) -> DavYollari {
        let mut yollar: Vec<_> = self
            .cumleler
            .iter()
            .filter_map(|cumle| match cumle {
                Cumle::IstekGeldiginde {
                    yontem,
                    yol,
                    onekli,
                    govde,
                    ..
                } if matches!(
                    govde.first(),
                    Some(Cumle::RotaPolitikasi {
                        kip: RotaKipi::Dav,
                        ..
                    })
                ) =>
                {
                    match yol.turu() {
                        Ifade::MetinSabiti(yol) => {
                            Some((yol.clone(), *onekli, *yontem == Some(HttpYontemi::Post)))
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect();
        yollar.sort();
        yollar.dedup();
        DavYollari(yollar)
    }
}

impl HttpYontemi {
    pub fn ayristir(yazim: &str) -> Option<Self> {
        match yazim {
            "GET" => Some(Self::Get),
            "HEAD" => Some(Self::Head),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            "PROPFIND" => Some(Self::Propfind),
            "REPORT" => Some(Self::Report),
            "MKCALENDAR" => Some(Self::Mkcalendar),
            "PROPPATCH" => Some(Self::Proppatch),
            "MKCOL" => Some(Self::Mkcol),
            _ => None,
        }
    }

    pub fn yazimi(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Propfind => "PROPFIND",
            Self::Report => "REPORT",
            Self::Mkcalendar => "MKCALENDAR",
            Self::Proppatch => "PROPPATCH",
            Self::Mkcol => "MKCOL",
        }
    }

    /// Salt okuma yöntemleri (T045): GET, HEAD ve RFC-0047 PROPFIND/REPORT.
    pub fn guvenli(self) -> bool {
        matches!(self, Self::Get | Self::Head | Self::Propfind | Self::Report)
    }

    /// RFC-0047 (ADR-182 dilim C): `dav istemcisi gerekli` rotasının
    /// yazılabildiği yöntemler.
    pub fn dav_yontemi(self) -> bool {
        !matches!(self, Self::Patch)
    }

    /// RFC-0047 A (ADR-182): kapalı yöntem kaydı, `Allow` başlığının kanonik
    /// sırasıyla. Kayıtta olmayan yöntem yoldan bağımsız 501'dir.
    pub const KAYIT: [Self; 11] = [
        Self::Get,
        Self::Head,
        Self::Post,
        Self::Put,
        Self::Patch,
        Self::Delete,
        Self::Propfind,
        Self::Report,
        Self::Mkcalendar,
        Self::Proppatch,
        Self::Mkcol,
    ];

    /// RFC-0047 A (ADR-182): yol eşleşip yöntem eşleşmediğinde 405 yanıtının
    /// `Allow` değeri; yöntemler kanonik kayıt sırasıyla, tekrarsız. GET'e
    /// izin veren yol HEAD'i örtük destekler (RFC 9110 §9.3.2).
    pub fn allow_degeri(izinli: &[Self]) -> String {
        Self::KAYIT
            .iter()
            .filter(|yontem| {
                izinli.contains(yontem) || (**yontem == Self::Head && izinli.contains(&Self::Get))
            })
            .map(|yontem| yontem.yazimi())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// RFC-0047 C (ADR-182): `<ifade> metnini "<tür>" türünde <durum> durumuyla
/// gönder` için kapalı durum kümesi. Kaynakta görünen literal olmak zorundadır.
/// K-449 (RFC-0049 B) makine istemcisinin 401, 429 ve 503'ünü ekler.
pub const TURLU_YANIT_DURUMLARI: [u16; 12] =
    [200, 201, 207, 400, 401, 403, 404, 409, 412, 415, 429, 503];

/// İşlem parametresi. Başlangıç yüzeyi `sayıyı al`; açık API sözleşmesi
/// `sayıyı Ondalık olarak al` (K-083). Tür yazımı çözümleyicide doğrulanır.
#[derive(Debug, Clone)]
pub struct Parametre {
    pub ad: String,
    pub tur_yazimi: Option<String>,
    /// Çıkarımlı parametrenin nihai türü Ondalık taşıyorsa yazımı (K-581);
    /// çözümleyici doldurur, gelen TamSayı buna göre genişler.
    pub cikarilan_yazim: Option<&'static str>,
    pub satir: usize,
}

impl Parametre {
    pub(crate) fn yeni(ad: String, tur_yazimi: Option<String>, satir: usize) -> Self {
        Self {
            ad,
            tur_yazimi,
            cikarilan_yazim: None,
            satir,
        }
    }
}

/// Derleme öncesi bağlanan kaynağın türü (RFC-0009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KullanimTuru {
    /// Aynı kaynak klasöründeki `<ad>.dil` dosyası.
    Birim,
    /// Proje bildirimindeki doğrudan yerel bağımlılık.
    Paket,
    /// K-211: `<ad> rotalarını kullan` — birimin üst düzey rotaları bu satırın
    /// yerine, kendi sırasıyla katılır (rota birimleri; ana.dil bölme).
    Rota,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Islec {
    Buyuk,
    Kucuk,
    BuyukEsit,
    KucukEsit,
    Esit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AritmetikIslec {
    Topla,
    Cikar,
    Carp,
    Bol,
    /// Bölümden kalan (K-046): okul kuralı — kalan daima 0 ≤ kalan < |bölen|.
    Kalan,
    /// K-588: IEEE `minimum`/`maximum`; yalnız Kayan türlerde (spec/32).
    Kucugu,
    Buyugu,
}

/// Kaynak metinde tek satıra ait, sıfır olamayan kesin karakter aralığı.
///
/// AST ifadeleri bu değeri lexer tokenlarından alır. Sütun ve uzunluk Unicode
/// karakteri cinsindedir; byte konumu değildir. Böylece Türkçe adlarda tanı ve
/// LSP tüketicileri aynı kaynak ölçüsünü kullanır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AstKaynakAraligi {
    satir: NonZeroUsize,
    sutun: NonZeroUsize,
    uzunluk: NonZeroUsize,
}

impl AstKaynakAraligi {
    pub const fn yeni(satir: usize, sutun: usize, uzunluk: usize) -> Option<Self> {
        Some(Self {
            satir: match NonZeroUsize::new(satir) {
                Some(deger) => deger,
                None => return None,
            },
            sutun: match NonZeroUsize::new(sutun) {
                Some(deger) => deger,
                None => return None,
            },
            uzunluk: match NonZeroUsize::new(uzunluk) {
                Some(deger) => deger,
                None => return None,
            },
        })
    }

    pub const fn satir(self) -> usize {
        self.satir.get()
    }

    pub const fn sutun(self) -> usize {
        self.sutun.get()
    }

    pub const fn uzunluk(self) -> usize {
        self.uzunluk.get()
    }

    pub const fn uclu(self) -> (usize, usize, usize) {
        (self.satir(), self.sutun(), self.uzunluk())
    }
}

/// K-459: işaretsiz, büyük uçlu (ağ sırası) sabit genişlikli tamsayı biçimleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaytBicimi {
    U8,
    U16Be,
    U32Be,
}

impl BaytBicimi {
    pub const ADLAR: &'static str = "u8, u16be, u32be";

    pub fn addan(ad: &str) -> Option<Self> {
        match ad {
            "u8" => Some(Self::U8),
            "u16be" => Some(Self::U16Be),
            "u32be" => Some(Self::U32Be),
            _ => None,
        }
    }

    /// Biçimin bayt genişliği.
    pub fn boy(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::U16Be => 2,
            Self::U32Be => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Ifade {
    /// Parser'ın her semantic ifade düğümüne zorunlu olarak eklediği kesin
    /// kaynak zarfı. İç düğüm yalnız ifade türünü taşır; alt ifadelerin kendi
    /// bağımsız zarfları vardır.
    Kaynakli {
        ifade: Box<Ifade>,
        kaynak_araligi: AstKaynakAraligi,
    },
    MetinSabiti(String),
    SayiSabiti(i64),
    /// Ondalık sabit (RFC-0013): onluk tam değer, govde/10^olcek.
    OndalikSabiti {
        govde: String,
        olcek: u32,
    },
    /// `kayan 3,14` / `kayan32 sonsuz` (K-588, spec/32).
    KayanSabiti {
        yazim: crate::kayan::KayanYazimi,
        genislik: Genislik,
    },
    /// "doğru" / "yanlış" (master plan bölüm 7).
    MantiksalSabiti(bool),
    /// "1 ile 100 arasında rastgele sayı" — iki uç dahil.
    /// `metnin "," ile parçaları` → `Liste<Metin>` (K-053).
    Parcala {
        metin: Box<Ifade>,
        ayrac: Box<Ifade>,
    },
    /// `parçaların "-" ile birleşmişi` → Metin (K-053).
    ListeBirlestir {
        liste: Box<Ifade>,
        ayrac: Box<Ifade>,
    },
    /// `metnin "a" yerine "b" değişmişi` → Metin (K-053).
    Degistir {
        metin: Box<Ifade>,
        eski: Box<Ifade>,
        yeni: Box<Ifade>,
    },
    /// `metin "ab" ile başlıyorsa/bitiyorsa` (K-053); bitis=true → sonda.
    MetinSinari {
        metin: Box<Ifade>,
        parca: Box<Ifade>,
        bitis: bool,
    },
    Rastgele {
        alt: Box<Ifade>,
        ust: Box<Ifade>,
    },
    /// Kaynaktaki ham kelime; ad çözümleme ek ayıklamasıyla `cozulmus`ü doldurur.
    Degisken {
        ham: String,
        cozulmus: Option<String>,
        /// Checker'ın bağladığı semantic identity; parser çıktısında `None`.
        sembol_kimligi: Option<SymbolId>,
        satir: usize,
        sutun: usize,
        uzunluk: usize,
    },
    /// "ile" ile zincirlenmiş parçaların birleştirilmesi (K-004).
    Birlestir(Vec<Ifade>),
    Karsilastirma {
        sol: Box<Ifade>,
        sag: Box<Ifade>,
        islec: Islec,
    },
    /// "A ve B ve C" / "A veya B" — mantıksal zincir (K-027). `hepsi` true ise
    /// VE (kısa devre: ilk yanlışta durur), false ise VEYA (ilk doğruda durur).
    /// ve/veya karışımı parantezsiz belirsiz olduğundan ayrıştırıcıda hatadır.
    MantiksalZincir {
        hepsi: bool,
        parcalar: Vec<Ifade>,
    },
    /// "... değilse" olumsuzlaması: `x 5 e eşit değilse`, `bildi doğru değilse`.
    Degil(Box<Ifade>),
    /// "sayı çiftse" (doğruysa çift).
    Cift(Box<Ifade>),
    /// "sayı tekse".
    Tek(Box<Ifade>),
    /// "3, 7, 1, 9 listesi" (K-012). Öğeler tek türden olmalı.
    ListeSabiti(Vec<Ifade>),
    /// "boş liste".
    BosListe,
    /// Liste/metin özellikleri: "sayıların adedi", "cümlenin uzunluğu"...
    Ozellik {
        nesne: Box<Ifade>,
        ozellik: Ozellik,
    },
    /// "boş sözlük" — v0: Sözlük<Metin, TamSayı>.
    BosSozluk,
    /// "yaşların (anahtar) değeri" — sözlükten okuma (K-015).
    SozlukDegeri {
        sozluk: Box<Ifade>,
        anahtar: Box<Ifade>,
    },
    /// "harflerin 3. öğesi" / "harflerin sıra. öğesi" — 1 tabanlı sıra ile
    /// liste öğesinin kopyası (RFC-0029, K-386); aralık dışı C031. `dene`:
    /// "… öğesini almayı dene" → Sonuç<T>, aralık dışı `SIRA_DISI` Hata.
    ListeOgesi {
        liste: Box<Ifade>,
        sira: Box<Ifade>,
        dene: bool,
    },
    /// "yaşlarda (anahtar) varsa/yoksa" (K-015).
    SozlukteVar {
        sozluk: Box<Ifade>,
        anahtar: Box<Ifade>,
        olumsuz: bool,
    },
    /// "cümlenin büyük/küçük harflisi" — Türkçe kurallarla (İ/i, I/ı).
    MetinDonusum {
        nesne: Box<Ifade>,
        buyuk: bool,
    },
    /// "cümle (aranan) içeriyorsa".
    Icerir {
        metin: Box<Ifade>,
        aranan: Box<Ifade>,
    },
    /// "yok" sabiti — Seçenek türünün boş hali (K-017).
    YokSabiti,
    /// "X varsa/yoksa" — Seçenek dolu mu (K-017).
    SecenekVar {
        nesne: Box<Ifade>,
        olumsuz: bool,
    },
    /// "X in değeri" — Seçenek/Sonuç içindeki değer; boşken çalışma hatası.
    IcDeger(Box<Ifade>),
    /// "sonucun hatası" — Sonuç'un yapılandırılmış Hata değeri (K-091).
    SonucHatasi(Box<Ifade>),
    /// "X başarılıysa/başarısızsa" (K-018).
    SonucBasarili {
        nesne: Box<Ifade>,
        olumsuz: bool,
    },
    /// `"..." dosyasını okumayı dene` → Sonuç (K-018).
    DosyaOkumayiDene(Box<Ifade>),
    /// `"..." dosyasının satırları` → `Liste<Metin>`. Düz biçim: hata anında
    /// Türkçe çalışma hatası verir (Sonuç isteyen "dene" kullanır — K-018).
    DosyaSatirlari(Box<Ifade>),
    /// `"..." dosyasından okunan tablo` → Liste<Sözlük> (CSV; başlık satırı
    /// anahtar olur, hücreler v0'da TamSayı).
    TabloOku(Box<Ifade>),
    /// `"..." dosyasından okunan veri` → Sözlük<Metin, Metin> (düz JSON nesnesi).
    VeriOku(Box<Ifade>),
    /// `bugünün tarihi` → Tarih (saat kaynağı IO soyutlamasından gelir).
    BugununTarihi,
    /// `şu anın saati` → Saat.
    SuAninSaati,
    /// `bugünün 1 gün sonrası` → Tarih.
    GunSonrasi {
        tarih: Box<Ifade>,
        miktar: Box<Ifade>,
    },
    /// K-459 (RFC-0050 Dilim B): konumdan saf okuma; konum sıfır tabanlıdır,
    /// sınır dışı okuma C032 `eksik` Sonucudur. Argümanlar sırayla kaynak,
    /// konum ve (dilimde) bayt sayısıdır.
    ///
    /// - `bicim: Some` — `paketin K baytından u16be okumayı dene` → `Sonuç<TamSayı>`
    /// - `bicim: None` — `paketin K baytından N baytını okumayı dene` → `Sonuç<Baytlar>`
    BaytOkuma(Option<BaytBicimi>, Vec<Ifade>),
    /// `başlangıç ile bitiş arasındaki günler` → TamSayı, işaretli (K-057).
    GunFarki {
        birinci: Box<Ifade>,
        ikinci: Box<Ifade>,
    },
    /// `komut satırından gelenler` → `Liste<Metin>`.
    KomutArgumanlari,
    /// Süre sabiti: `5 saniye`, `yarım saniye`, `1,5 dakika` → milisaniye.
    SureSabiti {
        milisaniye: i64,
    },
    /// Kaynak yüzeyinin kararlı bir iç işleme indirilmiş biçimi (ADR-011).
    /// Alan bilgisi çekirdek AST varyantına değil merkezi intrinsic kaydına
    /// aittir; böylece yeni adaptörler AST şemasını büyütmez.
    Intrinsic {
        kimlik: String,
        argumanlar: Vec<Ifade>,
    },
    /// `cevabın durum kodu` → TamSayı.
    DurumKodu(Box<Ifade>),
    /// `cevabın gövdesi` → Metin.
    Govde(Box<Ifade>),
    /// `argümanlar boşsa` — liste/metin boş mu.
    BosMu {
        nesne: Box<Ifade>,
        olumsuz: bool,
    },
    /// Genitif aritmetik (K-008): "a ile b nin toplamı", "x in y ye bölümü".
    Aritmetik {
        islec: AritmetikIslec,
        sol: Box<Ifade>,
        sag: Box<Ifade>,
    },
    /// Metinden sayıya dönüşüm (K-009): "yanıtın sayısı".
    Sayisi(Box<Ifade>),
    /// Metinden ondalığa dönüşüm (RFC-0013): "yanıtın ondalığı".
    Ondaligi(Box<Ifade>),
    /// `yanıtın sayısını almayı dene` → Sonuç<TamSayı> (RFC-0008 §4.3).
    SayiyiDene(Box<Ifade>),
    /// `yanıtın ondalığını almayı dene` → Sonuç<Ondalık>.
    OndaligiDene(Box<Ifade>),
    /// "yeni Öğrenci" — alanları varsayılan değerli yeni yapı örneği (K-020).
    YeniYapi {
        yapi_adi: String,
        /// Checker'ın yapı dizininden bağladığı kimlik.
        yapi_kimligi: Option<YapiId>,
    },
    /// "ayşenin adı" — iyelik ekiyle alan okuma (K-020). `alan` ham yazımdır
    /// ("adı"); çözümleyici yapı tanımındaki yalın ada ("ad") çevirir.
    AlanErisim {
        nesne: Box<Ifade>,
        alan: String,
    },
    /// İşlem çağrısı (K-016, geçici sözdizimi): "notlar için ortalamayı hesapla",
    /// çok argüman: "a ve b ile selamla".
    IslemCagrisi {
        islem_adi: String,
        /// Checker'ın işlem dizininden bağladığı kimlik.
        islem_kimligi: Option<IslemId>,
        argumanlar: Vec<Ifade>,
        satir: usize,
    },
}

impl Ifade {
    pub fn kaynakli(ifade: Self, kaynak_araligi: AstKaynakAraligi) -> Self {
        Self::Kaynakli {
            ifade: Box::new(ifade),
            kaynak_araligi,
        }
    }

    /// Kaynak zarfını atlayarak semantic ifade türünü verir.
    pub fn turu(&self) -> &Self {
        match self {
            Self::Kaynakli { ifade, .. } => ifade.turu(),
            _ => self,
        }
    }

    /// Checker'ın semantic kimlik alanlarını yerinde bağlaması için zarfı
    /// koruyarak değiştirilebilir ifade türünü verir.
    pub(crate) fn turu_mut(&mut self) -> &mut Self {
        match self {
            Self::Kaynakli { ifade, .. } => ifade.turu_mut(),
            _ => self,
        }
    }

    /// Bu AST düğümünün doğrudan kesin kaynak zarfı. Raw v0 embedding
    /// ifadeleri `None` dönebilir; parser çıktısında invariant bunu yasaklar.
    pub const fn kaynak_araligi(&self) -> Option<AstKaynakAraligi> {
        match self {
            Self::Kaynakli { kaynak_araligi, .. } => Some(*kaynak_araligi),
            _ => None,
        }
    }

    pub(crate) const fn dogrudan_kaynakli_mi(&self) -> bool {
        matches!(self, Self::Kaynakli { .. })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ozellik {
    /// Liste: öğe sayısı.
    Adet,
    Ilk,
    Son,
    /// Metin: karakter sayısı ("cümlenin uzunluğu").
    Uzunluk,
    /// Metin: boşluklardan bölünmüş kelime listesi ("cümlenin kelimeleri").
    Kelimeler,
    /// Tarih: yıl bileşeni ("bugünün yılı").
    Yil,
    /// Ondalık: virgülden önceki kısım, sıfıra doğru kırpma ("tam kısmı").
    TamKisim,
    /// Ondalık: en yakın tam sayıya, yarımlar sıfırdan uzağa ("yuvarlanmışı").
    Yuvarlanmis,
    /// Metin: HTML'e gömülmeye güvenli kaçışlanmış kopya (K-051).
    HtmlGuvenli,
    /// Metin: baştaki/sondaki boşluklar atılmış kopya (K-053).
    Kirpilmis,
    /// Metin: tek karakterlik metinler listesi (K-053) — "harfleri".
    Harfler,
    /// Serileştirilebilir değerin JSON metni (K-054).
    JsonMetin,
    /// Liste: Türk alfabesi sırasıyla (ya da sayısal) sıralanmış kopya (K-056).
    Siralanmis,
    /// Liste: ters çevrilmiş kopya (K-056).
    Ters,
    /// Satır sözlükleri listesinin CSV metni (K-058).
    CsvMetin,
    /// Para gösterimi (K-065): daima iki ondalık hane — "1824,50".
    Kuruslu,
    /// Değerin resmî metin temsili (K-066) — `yaz` ile aynı biçim.
    Metni,
    /// Binlik ayraçlı para (K-075): "1.824,50" — Türk yazımı.
    BinlikliKuruslu,
    /// Yapılandırılmış Hata'nın kararlı etiketi (K-091).
    HataKodu,
    /// Yapılandırılmış Hata'nın insana dönük açıklaması (K-091).
    HataMesaji,
    /// Yapılandırılmış Hata'nın isteğe bağlı alt nedeni (K-091).
    HataNedeni,
    /// Yapılandırılmış Hata'nın Metin değerli bağlam sözlüğü (K-091).
    HataVerisi,
    /// Yapılandırılmış Hata'nın karar sınıfı; kod ve türden türetilir
    /// (K-462, RFC-0052).
    HataSinifi,
    /// Metin: UTF-8 baytlarının SHA-256 özeti, 64 küçük harf onaltılık
    /// ("metnin sha256 özeti"; K-389, RFC-0043 Dilim 1).
    Sha256Ozeti,
    /// Metin: UTF-8 oktet sayısı ("metnin utf8 bayt sayısı"; K-402, RFC-0043 Dilim 2).
    Utf8BaytSayisi,
    /// Metin: UTF-8 baytlarının dolgulu RFC 4648 base64'ü ("metnin base64 karşılığı").
    Base64Karsiligi,
    /// Metin: tek satır katı base64 çözümü, katı UTF-8 → `Sonuç<Metin>`, C032
    /// ("kodun base64 çözümünü almayı dene").
    Base64Cozumu,
    /// Tek harfli Metin: Unicode skaler değeri ("harfin kod noktası"); tek harf
    /// değilse C032 çalışma hatası.
    KodNoktasi,
    /// TamSayı: skaler değerin tek harfli Metin'i → `Sonuç<Metin>`, C032
    /// ("sayının kod noktası harfini almayı dene").
    KodNoktasiHarfi,
    /// Metin: satırlı MIME base64 gövdesinin karakter kümesiyle çözümü →
    /// `Sonuç<Metin>`, C032 ("gövdenin mime base64 çözümünü [latin5 olarak]
    /// almayı dene"; K-432, RFC-0048).
    MimeBase64Cozumu(KarakterKumesi),
    /// Metin: quoted-printable gövdenin karakter kümesiyle çözümü →
    /// `Sonuç<Metin>`, C032 ("gövdenin quoted_printable çözümünü almayı dene").
    QpCozumu(KarakterKumesi),
    /// Metin: UTF-8 baytlarının RFC 2045 quoted-printable'ı
    /// ("metnin quoted_printable karşılığı"; K-432).
    QpKarsiligi,
    /// Metin: JSON belgesinin saf, katı okunması → `Sonuç`, C016
    /// ("belgenin json alanlarını almayı dene"; K-448, RFC-0049).
    JsonOku(JsonOkuma),
    /// Metin: URL bileşeni yüzde kodlaması ("metnin url karşılığı"; K-448).
    UrlKarsiligi,
    /// Metin değişmezi: derleme anında denetlenen onaltılık `Baytlar`
    /// (`"0a ff" onaltılık baytları`, `boş baytlar`; RFC-0050, K-459).
    OnaltilikSabiti,
    /// Metin: UTF-8 oktetleri → `Baytlar` ("metnin utf8 baytları").
    Utf8Baytlari,
    /// Baytlar: oktet sayısı ("paketin bayt sayısı").
    BaytSayisi,
    /// Baytlar: küçük harfli, ayırıcısız onaltılık Metin ("paketin onaltılık karşılığı").
    OnaltilikKarsiligi,
    /// Baytlar: katı UTF-8 çözümü → `Sonuç<Metin>`, C032
    /// ("paketin utf8 metnini almayı dene").
    Utf8Metni,
    /// Metin: katı onaltılık çözüm → `Sonuç<Baytlar>`, C032
    /// ("kodun onaltılık baytlarını almayı dene").
    OnaltilikBaytlari,
    /// Metin: tek satır katı base64 çözümü → `Sonuç<Baytlar>`, C032
    /// ("kodun base64 baytlarını almayı dene").
    Base64Baytlari,
    /// Baytlar: SHA-256 özeti → 32 baytlık `Baytlar` ("paketin sha256 baytları").
    Sha256Baytlari,
    /// Baytlar: kopyası 1–255 baytlık `Sır` ("paketin sırrı"), RFC-0051.
    Sirri,
    /// Sır: içeriğin `Baytlar`a tek bilinçli çıkışı ("anahtarın ifşa edilmiş baytları").
    IfsaEdilmisBaytlari,
    /// TamSayı: işaretsiz büyük uçlu sabit genişlikli yazım → `Sonuç<Baytlar>`;
    /// aralık dışı değer C032 `aralık` ("boyun u32be baytlarını almayı dene").
    TamsayiBaytlari(BaytBicimi),
    /// Kayan: işaret biti çevrilmiş değer ("x in eksilisi"; K-588, spec/32).
    KayanEksilisi,
    /// Kayan: işaret biti silinmiş değer ("mutlak değeri").
    KayanMutlak,
    /// Ondalık, TamSayı ya da (32 için) Kayan64 → en yakın Kayan.
    KayanYaklasigi(Genislik),
    /// Kayan32 → Kayan64, kayıpsız ("genişletilmişi").
    KayanGenisletilmisi,
    /// Kayan: geri dönüşlü en kısa Ondalık ("kısa ondalığı"); C037.
    KayanKisaOndaligi,
    /// Kayan: sıfıra doğru kırpılmış TamSayı → `Sonuç` ("tam kısmını almayı dene").
    KayanTamKismiDene,
    KayanSayiDegilMi,
    KayanSonluMu,
    KayanIsaretiEksiMi,
}

/// K-448: JSON düğümünden istenen değer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonOkuma {
    /// `nesne`, `dizi`, `metin`, `sayı`, `mantıksal` ya da `boş`.
    Tur,
    Alanlar,
    Ogeler,
    Metin,
    TamSayi,
    Ondalik,
}

impl JsonOkuma {
    /// Kalıbın nesneye bağlanan son ad kelimesi (K-064 alan çözümü için).
    pub const fn kelimesi(self) -> &'static str {
        match self {
            Self::Tur => "türünü",
            Self::Alanlar => "alanlarını",
            Self::Ogeler => "öğelerini",
            Self::Metin => "metnini",
            Self::TamSayi => "sayısını",
            Self::Ondalik => "ondalığını",
        }
    }
}

/// K-432 (RFC-0048): bellek içi MIME çözümünün kapalı karakter kümesi;
/// kalıpta yazılmazsa UTF-8, yoksa `latin1|latin5|cp1254 olarak`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KarakterKumesi {
    Utf8,
    Latin1,
    Latin5,
    Cp1254,
}

#[derive(Debug, Clone)]
pub struct KosulKolu {
    pub kosul: Ifade,
    pub govde: Vec<Cumle>,
}

/// K-212: `<ad> görünüm olsun` bloğunun düğümleri. Metin ve öznitelik değerleri
/// varsayılan olarak HTML kaçışlıdır; yalnız `ham <ifade>` ham girer.
#[derive(Debug, Clone)]
pub enum GorunumDugumu {
    /// `etiket ad değer ad değer …` + girintili çocuklar.
    Oge {
        etiket: String,
        oznitelikler: Vec<(String, Ifade)>,
        cocuklar: Vec<GorunumDugumu>,
        satir: usize,
    },
    /// `"sabit"` ya da `metin <ifade>` — kaçışlı metin düğümü.
    Metin { ifade: Ifade, satir: usize },
    /// `ham <ifade>` — kaçışsız (önceden güvenli kılınmış parça).
    Ham { ifade: Ifade, satir: usize },
}

/// Görünüm ağacındaki bütün ifadeleri (öznitelik değerleri, metinler) sırayla verir.
pub fn gorunum_ifadeleri(dugumler: &[GorunumDugumu]) -> Vec<&Ifade> {
    let mut sonuc = Vec::new();
    for dugum in dugumler {
        match dugum {
            GorunumDugumu::Oge {
                oznitelikler,
                cocuklar,
                ..
            } => {
                sonuc.extend(oznitelikler.iter().map(|(_, ifade)| ifade));
                sonuc.extend(gorunum_ifadeleri(cocuklar));
            }
            GorunumDugumu::Metin { ifade, .. } | GorunumDugumu::Ham { ifade, .. } => {
                sonuc.push(ifade)
            }
        }
    }
    sonuc
}

/// Rotanın yazabildiği DAV yanıt başlıkları (kapalı liste).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DavYanitBasligi {
    ETag,
    /// RFC 6638 §8.3: zamanlama nesnesinin `ETag`'den bağımsız etiketi.
    ScheduleTag,
}

impl DavYanitBasligi {
    /// Başlık adının yanıttaki kanonik yazımı.
    pub fn yazimi(self) -> &'static str {
        match self {
            Self::ETag => "ETag",
            Self::ScheduleTag => "Schedule-Tag",
        }
    }

    pub(crate) fn ayristir(ad: &str) -> Option<Self> {
        [Self::ETag, Self::ScheduleTag]
            .into_iter()
            .find(|b| ad.eq_ignore_ascii_case(b.yazimi()))
    }
}

#[derive(Debug, Clone)]
pub enum Cumle {
    /// `<ifade> yaz`
    Yaz { deger: Ifade, satir: usize },
    /// `<ad> <ifade> olsun`
    Olsun {
        ad: String,
        deger: Ifade,
        satir: usize,
        sutun: usize,
        uzunluk: usize,
    },
    /// K-212: `<ad> görünüm olsun` + girintili HTML ağacı → Metin.
    Gorunum {
        ad: String,
        dugumler: Vec<GorunumDugumu>,
        satir: usize,
        sutun: usize,
        uzunluk: usize,
    },
    /// `<n> kez tekrarla` + blok
    KezTekrarla {
        adet: Ifade,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// `<a> den <b> e kadar her <ad> için` + blok (K-006)
    AralikDongusu {
        ad: String,
        bastan: Ifade,
        sona: Ifade,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// `<koşul> olduğu sürece` + blok
    OlduguSurece {
        kosul: Ifade,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// `<koşul> olana kadar tekrarla` + blok (K-006). Koşul her turdan ÖNCE
    /// sınanır; doğruysa döngü biter.
    OlanaKadar {
        kosul: Ifade,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// `... ise / değilse ... ise / değilse` zinciri (K-005)
    Ise {
        kollar: Vec<KosulKolu>,
        degilse: Option<Vec<Cumle>>,
        satir: usize,
    },
    /// `<ad-ekli> <ifade> artır`
    Artir {
        ifade: Ifade,
        miktar: Ifade,
        satir: usize,
    },
    /// `<ad-ekli> <ifade> azalt`
    Azalt {
        ifade: Ifade,
        miktar: Ifade,
        satir: usize,
    },
    /// `"..." diye sor` — son cevap örtük "yanıt" adına bağlanır (K-007).
    Sor { istem: Ifade, satir: usize },
    /// `sayılara 5 ekle` — listeye öğe ekler.
    Ekle {
        hedef: Ifade,
        deger: Ifade,
        satir: usize,
    },
    /// `her sayı için` — koleksiyon döngüsü. `kaynak` None ise örtük çoğul
    /// kuralı (K-013) uygulanır: çözümleyici "sayılar"ı bulup doldurur.
    HerBiri {
        ad: String,
        /// Döngü adının lexer konumu; örtük çoğul kaynağı aynı yazıma bağlar.
        ad_sutun: usize,
        ad_uzunluk: usize,
        kaynak: Option<Ifade>,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// `<konu> a göre` + `<değer> ise` kolları + isteğe bağlı `değilse` (K-021).
    Gore {
        konu: Ifade,
        kollar: Vec<(Ifade, Vec<Cumle>)>,
        degilse: Option<Vec<Cumle>>,
        satir: usize,
    },
    /// `işlem <ad>` tanımı — hoist ile Program.islemler'e taşınır.
    IslemTanimi(Islem),
    /// `yapı <Ad>` tanımı — hoist ile Program.yapilar'a taşınır.
    YapiTanimi(Yapi),
    /// `hesaplar birimini kullan` / `grafik paketini kullan` (RFC-0009) —
    /// derleme öncesi çözülür, hoist aşamasında düşürülür.
    Kullan {
        ad: String,
        tur: KullanimTuru,
        satir: usize,
    },
    /// `test "..."` bloğu — hoist ile Program.testler'e taşınır.
    TestBlogu(Test),
    /// `kare 16 ya eşit olmalı` — doğrulama (K-025). Koşul tutmazsa D001.
    Olmali { kosul: Ifade, satir: usize },
    /// RFC-0047 C (ADR-182 dilim D, K-498 eki): `yanıta "ETag" başlığını
    /// <ifade> olarak ekle` ya da `"Schedule-Tag"` — yalnız DAV rotası
    /// gövdesinde, başlık başına en çok bir kez (T069).
    YanitEtagi {
        baslik: DavYanitBasligi,
        deger: Ifade,
        satir: usize,
    },
    /// `ayşenin adı "Ayşe" olsun` — alan yazma (K-020).
    AlanAta {
        nesne: Ifade,
        alan: String,
        deger: Ifade,
        /// K-588: `yakın kayan 3,14 olsun` yazımının değer tanımı okuması.
        /// Nesne yapı değilse denetleyici cümleyi `Olsun`a çevirir.
        kayan_okumasi: Option<Box<Ifade>>,
        satir: usize,
    },
    /// `sonucu döndür` — yalnız işlem içinde geçerli. `sonuca_sarmala`
    /// çözümleyicide işaretlenir: işlemin birleşik dönüş türü Sonuç ise
    /// başarı dalları çalışma zamanında Sonuç'a sarılır (RFC-0008 §4.1).
    Dondur {
        deger: Ifade,
        sonuca_sarmala: bool,
        satir: usize,
    },
    /// `"sıfıra bölünmez" hatasını döndür` geriye uyumlu biçimidir.
    /// `"PAYDA_SIFIR" kodlu "..." hatasını <neden> nedeniyle <veri> verisiyle
    /// döndür` yapılandırılmış biçimidir (K-091).
    HataDondur {
        kod: Option<String>,
        mesaj: Ifade,
        neden: Option<Ifade>,
        veri: Option<Ifade>,
        satir: usize,
    },
    /// `sonucu toplamı sayıların adedine böl` — payı paydaya bölüp hedefe atar.
    BolVeAta {
        hedef: String,
        pay: Ifade,
        payda: Ifade,
        satir: usize,
    },
    /// Değer beklemeyen işlem çağrısı cümlesi: `"Ayşe" ve 10 ile selamla`.
    CagriCumlesi { cagri: Ifade, satir: usize },
    /// `programı bitir` — programı olağan biçimde sonlandırır (K-024).
    ProgramiBitir { kod: Option<Ifade>, satir: usize },
    /// `8080 kapısında sunucu başlat` (golden 25).
    SunucuBaslat { kapi: Ifade, satir: usize },
    /// `GET "/durum" adresine istek geldiğinde` + gövde — yöntemli adaptör.
    /// Yöntemsiz eski yazım yalnız GET'e bağlanır (K-087).
    /// onekli=true → yol bir ÖNEKtir: "/yazi/" önekli adrese... (K-055).
    IstekGeldiginde {
        /// Opt-in source coverage provenance; None outside that compile scope.
        koken: Option<String>,
        yontem: Option<HttpYontemi>,
        yol: Ifade,
        onekli: bool,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// K-381: `"smtp_v4" dinleyicisinde bağlantı geldiğinde` + gövde — adlı
    /// dinleyiciden kabul edilen her bağlantı için taze ortamda koşar.
    BaglantiGeldiginde {
        dinleyici: Ifade,
        /// UDP'de her datagram tek görevdir ve yük örtük `datagram` değeridir.
        datagram: bool,
        govde: Vec<Cumle>,
        satir: usize,
    },
    /// K-381: `bağlantıya "220 hazır" satırını yaz` (CRLF'yi runtime ekler);
    /// K-384 (ZM-F031): `bağlantıya "+ " parçasını yaz` (`satir_sonu` yanlış:
    /// satır sonu eklenmez).
    BaglantiyaYaz {
        deger: Ifade,
        satir_sonu: bool,
        satir: usize,
    },
    /// K-381: `bağlantıyı kapat`.
    BaglantiyiKapat { satir: usize },
    /// `"çalışıyor" yanıtını gönder` veya sabit `503 durumuyla gönder`.
    /// K-406: `takvim metnini "text/calendar" türünde gönder` — `tur` kapalı
    /// `icerik_turu` metin satırının exact MIME yazımıdır (durum her zaman 200).
    YanitGonder {
        deger: Ifade,
        durum: Option<u16>,
        tur: Option<String>,
        satir: usize,
    },
    /// `"/liste" adresine yönlendir` — 303 yönlendirmesi (K-051).
    Yonlendir { adres: Ifade, satir: usize },
    /// `"oturum" çerezine kimlik yaz` — yanıtla Set-Cookie gönderilir (K-052).
    CerezYaz {
        ad: Ifade,
        deger: Ifade,
        satir: usize,
    },
    /// `sayılardan 5 i sil` / `defterden "elma" yı sil` (K-059) — yoksa sessiz.
    Sil {
        kap: Ifade,
        deger: Ifade,
        satir: usize,
    },
    /// `"oturum" çerezini sil` — tarayıcıya Max-Age=0 gönderilir (K-073).
    CerezSil { ad: Ifade, satir: usize },
    /// `herkese açık` / `oturum gerekli` / `"rol" yetkisi gerekli`.
    /// K-335/K-405: `kip` açık politikanın önbellek ya da makine biçimidir.
    RotaPolitikasi {
        erisim: RotaErisimi,
        kip: RotaKipi,
        satir: usize,
    },
    /// `"alan" alanı gerekli` — eksik/boş form-sorgu değeri 400'dür.
    RotaAlaniGerekli { ad: String, satir: usize },
    /// `"Mustafa" kullanıcısını "yönetici" rolüyle oturuma al`.
    OturumAc {
        kullanici: Ifade,
        rol: Ifade,
        satir: usize,
    },
    /// `oturumu kapat` — sunucu kaydını iptal eder ve çerezi sonlandırır.
    OturumKapat { satir: usize },
    /// `eşzamanlı olarak` bloğu: görev bağlamaları (RFC-0011).
    Eszamanli {
        gorevler: Vec<(String, Ifade, usize)>,
        satir: usize,
    },
    /// `hepsini bekle` — görev sonuçları bundan sonra kullanılabilir.
    HepsiniBekle { satir: usize },
    /// `<süre> içinde` + gövde + `yetişmezse` (golden 27, RFC-0011 §3).
    IcindeBlogu {
        sure: Ifade,
        govde: Vec<Cumle>,
        yetismezse: Option<Vec<Cumle>>,
        satir: usize,
    },
    /// `kırmızı ışığı yak/söndür` (golden 29, simülatör).
    IsikAyarla {
        isik: String,
        yansin: bool,
        satir: usize,
    },
    /// `yarım saniye bekle`.
    Bekle { sure: Ifade, satir: usize },
    /// `yaşların "Ayşe" değeri 10 olsun` — sözlüğe yazma (K-015).
    SozlukAta {
        sozluk: Ifade,
        anahtar: Ifade,
        deger: Ifade,
        satir: usize,
    },
    /// `"X" dosyasına ... yaz/ekle` — hedefli yazma (K-019).
    /// `ekleme` true ise sona ekler, değilse dosyayı baştan yazar.
    DosyayaYaz {
        yol: Ifade,
        icerik: Ifade,
        ekleme: bool,
        satir: usize,
    },
}
