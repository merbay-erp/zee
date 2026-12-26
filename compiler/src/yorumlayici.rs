//! Ağaç-yürüyen yorumlayıcı (ADR-003: ilk execution modeli).
//!
//! Tür denetiminden geçmiş programı çalıştırır. Çıktı satır listesi olarak
//! döner; CLI bunu ekrana basar, testler doğrudan karşılaştırır.

mod anlasma;
mod baglanti;
mod baytlar;
mod sir;
pub use sir::SirDegeri;
mod cumle;
mod dav_istegi;
mod dav_kimlik;
mod dns;
mod dosya;
mod eylem_hatasi;
mod hata_sinifi;
mod hir_gecisi;
mod http_istek;
mod ifade;
mod io_izi;
mod io_izi_veritabani;
mod io_izi_web;
mod io_profili;
mod istek_gunlugu;
mod istek_siniri;
mod kaynak;
mod kendine_ekleme;
mod kimlik_iletisim;
mod kodlanmis_dosya;
mod makine_istegi;
mod makine_kimlik;
mod metin;
mod metin_kodlama;
mod paylasilan_io;
mod posta;
mod rota_sonu;
mod siralama;
mod toplayan_baglanti;
mod toplayan_io;
mod toplayan_posta;
mod veritabani;
mod web_istek;
mod yetkinlik;
mod yetkinlik_hatasi;
mod yontem_reddi;

pub use self::baglanti::{
    BaglantiIslemi, BaglantiOlayi, BaglantiSonucu, TlsIstemciKaydi, YeniBaglanti,
    BOSALTMA_SURESI_MS,
};
use self::cumle::blok_calistir_async;
pub use self::dav_istegi::govde_siniri as dav_govde_siniri;
pub use self::dav_kimlik::{DavKimligi, DavKova, DAV_KIMLIK_REDDI, DAV_KOVA_REDDI};
use self::eylem_hatasi::tani as transaction_hatasi;
pub use self::eylem_hatasi::{EylemHataSinifi, EylemHatasi};
use self::hir_gecisi::CalistirmaProgrami;
pub use self::hir_gecisi::{
    calistir_baglanmis, calistir_baglanmis_io, calistir_baglanmis_io_kodla, test_calistir_baglanmis,
};
use self::ifade::degerlendir_async;
pub use self::io_izi::{IzKaydedenIo, IzYenidenOynatici, AZAMI_IO_IZ_BAYTI, AZAMI_IO_IZ_OLAYI};
pub use self::io_profili::{SurumluRastgele, DETERMINISTIK_IO_PROFILI};
pub use self::istek_gunlugu::{istek_tani_gunluk_satiri, yanit_kopmasi_gunluk_satiri};
pub use self::istek_siniri::govde_sinirini_istege_ekle;
use self::istek_siniri::{istek_sinirlarini_denetle, IC_GOVDE_SINIRI};
use self::kaynak::*;
use self::kendine_ekleme::kendine_metin_ekle;
pub use self::makine_kimlik::{bearer_ozeti, MakineAnahtari, MAKINE_KIMLIK_REDDI};
use self::metin::{csv_yaz, dogrulama_detayi, json_yaz, metne_sinirli};
use self::siralama::deger_sirasi;
pub use self::toplayan_baglanti::{SahteBaglanti, ToplayanBaglanti};
pub use self::toplayan_io::{GuvenliCerezKaydi, ToplayanIo};
pub use self::veritabani::ToplayanVeritabani;
pub use self::web_istek::istek_hatasi_yaniti;
use self::web_istek::web_istegini_calistir;
pub use self::yetkinlik::{GuvenliIo, PolitikaliIo};
/// Hermetik adaptörün kabul ettiği proje oturum ayarı (K-330); `dil dene` girişi.
pub use crate::web_guvenligi::OturumAyari;

use crate::agac::{
    AritmetikIslec, Cumle, DavYanitBasligi, HttpYontemi, Ifade, Islec, IslemTuru, Ozellik, Program,
    RotaErisimi, RotaKipi,
};
use crate::dns_teli::{DnsSonucu, KayitTuru};
use crate::intrinsic::{
    self, CHACHA20_AC, CHACHA20_MUHURLE, CSRF_BELIRTECI, DOSYALARI_LISTELE, DOSYA_ATOMIK_TASI,
    DOSYA_BASE64_SATIRLARI_EKLE, DOSYA_ILK_BAYTLAR, DOSYA_ILK_BAYT_SINIRI, DOSYA_SHA256, DOSYA_SIL,
    EPOSTA_GONDER, EPOSTA_GONDER_BAGLANTILI, EPOSTA_MIME_GONDER, GIZLI_COZ, GIZLI_SIFRELE,
    GORSEL_KUCULT, HKDF_SIR, HTTP_GETIR, ISTEMCI_ADRESI, PAROLA_DOGRULA, PAROLA_OZETI,
    POSTGRESQL_DEGISTIR, POSTGRESQL_JSON_OKU, POSTGRESQL_OKU, RASTGELE_BAYTLAR, RASTGELE_SIR,
    SENSOR_ACIK_MI, SIR_DILIMI, TOTP_ADIMI, TOTP_ANAHTARI, TOTP_DOGRULA, UYGULAMA_PAROLASI,
    WEB_BIRINCIL_SUREC, WEB_DOSYA_YANITI, WEB_OTURUMLARINI_IPTAL_ET, WEB_OTURUMLARINI_LISTELE,
    WEB_OTURUMUNU_IPTAL_ET, X25519_ACIK_ANAHTAR, X25519_ORTAK_SIR,
};
use crate::kripto_ailesi::KriptoIo;
use crate::ondalik::Ondalik;
use crate::posta_ailesi::PostaIo;
use crate::tani::Tani;
use crate::web_guvenligi::{WebGuvenligi, WebReddi, YeniOturum};
pub use crate::zaman::gunlerden_tarih_utc;
use crate::zaman::{gun_ekle, gun_farki};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

/// Girdi/çıktı ve rastgelelik soyutlaması: testler deterministik kuyruk
/// kullanır, CLI gerçek klavye/ekran ve gerçek rastgelelik.
/// (ad, değer) çiftleri — istek verileri ve çerezler bu biçimde taşınır.
pub type AdDegerler = Vec<(String, String)>;

/// Ham web isteğinin yöntem, yol ve alanlara ayrılmış iç sonucu.
pub type IstekParcalari = (String, String, AdDegerler);

/// Web isteği ayrıştırmasının HTTP durum kodu ve kararlı kısa açıklaması.
pub type IstekParcalamaHatasi = (u16, &'static str);

const IC_OTURUM_KULLANICISI: &str = "__zee_ic_oturum_kullanicisi";
const IC_OTURUM_ROLU: &str = "__zee_ic_oturum_rolu";
const IC_OTURUM_KIMLIGI: &str = "__zee_ic_oturum_kimligi";
const IC_OTURUM_OLUSTURMA_MS: &str = "__zee_ic_oturum_olusturma_ms";
const IC_OTURUM_SON_ERISIM_MS: &str = "__zee_ic_oturum_son_erisim_ms";
const IC_OTURUM_SON_GECERLILIK_MS: &str = "__zee_ic_oturum_son_gecerlilik_ms";

/// PostgreSQL adaptörünün dilde yapılandırılmış `Hata`ya çevrilen sonucu.
pub use crate::veritabani_modeli::{OkumaBicimi, VeritabaniHatasi};

/// Ham istek metnini çözer (K-051). Biçim: "YÖNTEM yol?sorgu\ngövde" ya da
/// yalnız "/yol" (= GET). Bozuk form kodlaması 400 sınıfı hatadır.
pub fn istek_parcala(ham: &str) -> Result<IstekParcalari, IstekParcalamaHatasi> {
    let (yontem, yol, veriler, _) = istek_parcala_cerezli(ham)?;
    Ok((yontem, yol, veriler))
}

pub const AZAMI_ISTEK_GOVDESI: usize = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .http()
    .istek_govde_bayti();
pub const AZAMI_ISTEK_ALANI: usize = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .http()
    .istek_alani();

pub(super) fn istek_zarfi_parcala(ham: &str) -> (&str, &str, &str) {
    let (ilk_satir, kalan) = ham.split_once('\n').unwrap_or((ham, ""));
    let (cerez_satiri, govde) = match kalan.strip_prefix("çerez ") {
        Some(devam) => match devam.split_once('\n') {
            Some((c, g)) => (c, g),
            None => (devam, ""),
        },
        None => ("", kalan),
    };
    (ilk_satir, cerez_satiri, govde)
}

fn cerezleri_parcala(cerez_satiri: &str) -> AdDegerler {
    let mut cerezler: Vec<(String, String)> = Vec::new();
    for cift in cerez_satiri.split(';') {
        let cift = cift.trim();
        if cift.is_empty() {
            continue;
        }
        let (ad, deger) = cift.split_once('=').unwrap_or((cift, ""));
        cerezler.push((ad.trim().to_string(), deger.trim().to_string()));
    }
    cerezler
}

/// Host adaptörünün doğruladığı oturum kimliğini iç istek zarfına ekler.
/// İstemcinin aynı iç adlarla yolladığı çerezler önce atılır; uygulama yalnız
/// runtime'ın oturum deposundan gelen kullanıcı/rol çiftini görebilir.
pub fn dogrulanmis_oturumu_istege_ekle(
    ham: &str,
    bilgi: Option<&crate::web_guvenligi::OturumBilgisi>,
) -> String {
    let (ilk_satir, cerez_satiri, govde) = istek_zarfi_parcala(ham);
    let mut cerezler = cerezleri_parcala(cerez_satiri);
    cerezler.retain(|(ad, _)| !ad.starts_with("__zee_ic_oturum_") && ad != IC_GOVDE_SINIRI);
    if let Some(bilgi) = bilgi {
        cerezler.push((IC_OTURUM_KIMLIGI.into(), bilgi.kimlik.clone()));
        cerezler.push((
            IC_OTURUM_KULLANICISI.into(),
            crate::kodlama::url_bileseni_kodla(&bilgi.kullanici),
        ));
        cerezler.push((
            IC_OTURUM_ROLU.into(),
            crate::kodlama::url_bileseni_kodla(&bilgi.rol),
        ));
        cerezler.push((
            IC_OTURUM_OLUSTURMA_MS.into(),
            bilgi.olusturma_ms.to_string(),
        ));
        cerezler.push((
            IC_OTURUM_SON_ERISIM_MS.into(),
            bilgi.son_erisim_ms.to_string(),
        ));
        cerezler.push((
            IC_OTURUM_SON_GECERLILIK_MS.into(),
            bilgi.son_gecerlilik_ms.to_string(),
        ));
    }
    let cerez_satiri = cerezler
        .into_iter()
        .map(|(ad, deger)| format!("{ad}={deger}"))
        .collect::<Vec<_>>()
        .join("; ");
    if cerez_satiri.is_empty() {
        if govde.is_empty() {
            ilk_satir.to_string()
        } else if govde.starts_with("çerez ") {
            // K-514: çerez satırı yokken gövde ikinci satırdan başlar. Gövdenin
            // kendisi `çerez ` ile başlıyorsa boş çerez satırı açıkça yazılır;
            // yoksa gövde satırı sonraki ayrıştırmada çerez satırı sayılır ve
            // istemci iç oturum adlarını kendisi yazabilir.
            format!("{ilk_satir}\nçerez \n{govde}")
        } else {
            format!("{ilk_satir}\n{govde}")
        }
    } else {
        format!("{ilk_satir}\nçerez {cerez_satiri}\n{govde}")
    }
}

fn oturum_cerezlerini_ayir(
    cerezler: AdDegerler,
) -> Result<(AdDegerler, AdDegerler), IstekParcalamaHatasi> {
    let mut uygulama_cerezleri = Vec::new();
    let mut oturum = Vec::new();
    let mut ic_alan_sayisi = 0usize;
    for (ad, deger) in cerezler {
        let uygulama_adi = match ad.as_str() {
            IC_OTURUM_KIMLIGI => "kimlik",
            IC_OTURUM_KULLANICISI => "kullanıcı",
            IC_OTURUM_ROLU => "rol",
            IC_OTURUM_OLUSTURMA_MS => "oluşturulma_ms",
            IC_OTURUM_SON_ERISIM_MS => "son_erişim_ms",
            IC_OTURUM_SON_GECERLILIK_MS => "son_geçerlilik_ms",
            IC_GOVDE_SINIRI => continue,
            _ => {
                if ad.starts_with("__zee_ic_oturum_") {
                    return Err((400, "bilinmeyen iç oturum bilgisi"));
                }
                uygulama_cerezleri.push((ad, deger));
                continue;
            }
        };
        if oturum.iter().any(|(mevcut, _)| mevcut == uygulama_adi) {
            return Err((400, "iç oturum bilgisi yinelenemez"));
        }
        let cozulmus = url_coz(&deger)?.to_string();
        if uygulama_adi == "kimlik"
            && (cozulmus.len() != 64
                || !cozulmus
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        {
            return Err((400, "iç oturum kimliği geçersiz"));
        }
        if matches!(
            uygulama_adi,
            "oluşturulma_ms" | "son_erişim_ms" | "son_geçerlilik_ms"
        ) && cozulmus.parse::<i64>().is_err()
        {
            return Err((400, "iç oturum zamanı geçersiz"));
        }
        ic_alan_sayisi += 1;
        oturum.push((uygulama_adi.into(), cozulmus));
    }
    if ic_alan_sayisi != 0 && ic_alan_sayisi != 6 {
        return Err((400, "iç oturum bilgisi eksik"));
    }
    Ok((uygulama_cerezleri, oturum))
}

/// istek_parcala + çerezler (K-052). İkinci satır "çerez a=1; b=2" ise
/// Cookie başlığıdır; kalan satırlar gövdedir.
pub fn istek_parcala_cerezli(
    ham: &str,
) -> Result<(String, String, AdDegerler, AdDegerler), (u16, &'static str)> {
    let (ilk_satir, cerez_satiri, govde) = istek_zarfi_parcala(ham);
    let cerezler = cerezleri_parcala(cerez_satiri);
    let (yontem, yol, veriler) = istek_govdesiyle(ilk_satir, govde)?;
    Ok((yontem, yol, veriler, cerezler))
}

fn istek_govdesiyle(ilk_satir: &str, govde: &str) -> Result<IstekParcalari, IstekParcalamaHatasi> {
    let (yontem, hedef) = match ilk_satir.split_once(' ') {
        Some((y, h)) => (y.to_uppercase(), h.trim()),
        None => ("GET".to_string(), ilk_satir.trim()),
    };
    let (yol, sorgu) = hedef.split_once('?').unwrap_or((hedef, ""));
    let mut veriler: Vec<(String, String)> = Vec::new();
    veriler.push(("yol".into(), yol.to_string()));
    veriler.push(("yöntem".into(), yontem.clone()));
    let govde_kullanilir = matches!(yontem.as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
    for kaynak in [sorgu, if govde_kullanilir { govde.trim() } else { "" }] {
        for (ad, deger) in form_ciftleri(kaynak) {
            let ad = url_coz(ad)?;
            let deger = url_coz(deger)?;
            match veriler.iter_mut().find(|(v_ad, _)| *v_ad == ad) {
                Some((_, v)) => *v = deger,
                None => veriler.push((ad, deger)),
            }
        }
    }
    Ok((yontem, yol.to_string(), veriler))
}

/// Form dizgisinin (sorgu ya da gövde) ham ad/değer çiftleri; rota sözlüğü
/// yalnız bu ayırıcıdan kurulur.
fn form_ciftleri(kaynak: &str) -> impl Iterator<Item = (&str, &str)> {
    let dolu = kaynak.split('&').filter(|cift| !cift.is_empty());
    dolu.map(|cift| cift.split_once('=').unwrap_or((cift, "")))
}

/// spec/26 (K-561): form dizgisi, rota sözlüğüne yazılacağı biçimde çözülmüş
/// adı ayrılmış önekle başlayan bir alan taşıyor mu. Çözülemeyen ad burada
/// sayılmaz; aynı dizgi sözlük kurulurken 400 alır.
pub fn istek_formunda_ayrilmis_alan(kaynak: &str) -> bool {
    form_ciftleri(kaynak.trim())
        .filter_map(|(ad, _)| url_coz(ad).ok())
        .any(|ad| crate::kodlama::ayrilmis_alan_adi(&ad))
}

/// Yüzde-kodlamayı ve formdaki artıyı strict UTF-8 olarak çözer. Ham NUL HTTP
/// katmanında reddedilir; `%00` çözümünden doğan NUL burada aynı 400'ü alır.
fn url_coz(metin: &str) -> Result<String, (u16, &'static str)> {
    let mut baytlar: Vec<u8> = Vec::with_capacity(metin.len());
    let ham = metin.as_bytes();
    let mut sira = 0;
    while sira < ham.len() {
        let b = ham[sira];
        match b {
            b'+' => baytlar.push(b' '),
            b'%' => {
                let Some((&yuksek, &dusuk)) = ham.get(sira + 1).zip(ham.get(sira + 2)) else {
                    return Err((400, "istek formunda geçersiz yüzde kodlaması"));
                };
                let Some(yuksek) = (yuksek as char).to_digit(16) else {
                    return Err((400, "istek formunda geçersiz yüzde kodlaması"));
                };
                let Some(dusuk) = (dusuk as char).to_digit(16) else {
                    return Err((400, "istek formunda geçersiz yüzde kodlaması"));
                };
                baytlar.push((yuksek * 16 + dusuk) as u8);
                sira += 2;
            }
            b => baytlar.push(b),
        }
        sira += 1;
    }
    if baytlar.contains(&0) {
        return Err((400, "istek formu NUL karakteri taşıyamaz"));
    }
    String::from_utf8(baytlar).map_err(|_| (400, "istek formu geçerli UTF-8 olmalı"))
}

/// Üyelik eşitliği (K-058): sayı/metin/mantıksal değerler.
fn degerler_esit(a: &Deger, b: &Deger) -> bool {
    match (a, b) {
        (Deger::TamSayi(x), Deger::TamSayi(y)) => x == y,
        (Deger::Metin(x), Deger::Metin(y)) => x == y,
        (Deger::Mantiksal(x), Deger::Mantiksal(y)) => x == y,
        (Deger::Ondalik(_), _) | (_, Deger::Ondalik(_)) => match (sayisal_ac(a), sayisal_ac(b)) {
            (Some(sol), Some(sag)) => sol.karsilastir(&sag).is_eq(),
            _ => false,
        },
        _ => false,
    }
}

/// Programın dış dünyası. Posta ve DKIM işlevleri `PostaIo`, kriptografik
/// rastgelelik `KriptoIo` ailesindedir (ADR-183, ADR-189).
pub trait GirdiCikti: PostaIo + KriptoIo {
    fn yazdir(&mut self, satir: String);
    /// İstem gösterilir, bir satır cevap beklenir. `None` = girdi tükendi.
    fn sor(&mut self, istem: &str) -> Option<String>;
    /// [alt, ust] aralığında (uçlar dahil) rastgele sayı.
    fn rastgele(&mut self, alt: i64, ust: i64) -> i64;
    /// Dosya içeriğini okur; hata durumunda Türkçe hata metni döner.
    fn dosya_oku(&mut self, yol: &str) -> Result<String, String>;
    /// Bir satırı dosyaya yazar (ekleme=false: baştan yaz; true: sona ekle).
    fn dosya_yaz(&mut self, yol: &str, satir: &str, ekleme: bool) -> Result<(), String>;
    /// Dosyayı aynı dosya sistemi içinde tek görünürlük adımıyla yayımlar.
    fn dosya_atomik_tasi(&mut self, _kaynak: &str, _hedef: &str) -> Result<i64, String> {
        Err("IO adaptörü atomik dosya taşımayı desteklemiyor".into())
    }
    /// Dosyayı siler; bulunmayan dosya idempotent olarak sıfır döndürür.
    fn dosya_sil(&mut self, _yol: &str) -> Result<i64, String> {
        Err("IO adaptörü dosya silmeyi desteklemiyor".into())
    }
    /// Dizindeki normal dosyaların göreli, sıralı yollarını verir.
    fn dosyalari_listele(&mut self, _dizin: &str) -> Result<Vec<String>, String> {
        Err("IO adaptörü dosya listelemeyi desteklemiyor".into())
    }
    /// Dosyayı akış halinde okuyup küçük harfli SHA-256 döndürür.
    fn dosya_sha256(&mut self, _yol: &str) -> Result<String, String> {
        Err("IO adaptörü dosya özetlemeyi desteklemiyor".into())
    }
    /// K-331: dosyanın ilk `adet` (1..=64) baytını küçük harf onaltılık verir;
    /// dosya daha kısaysa olan kadarını.
    fn dosya_ilk_baytlari(&mut self, _yol: &str, _adet: i64) -> Result<String, String> {
        Err("IO adaptörü dosya imzası okumayı desteklemiyor".into())
    }
    /// K-389: dosyanın `konum` baytından en çok `adet` baytı; dosya sonunda
    /// olan kadarı (konum dosya sonundaysa boş). Aralık yorumlayıcıda denetlenir.
    fn dosya_araligi_oku(
        &mut self,
        _yol: &str,
        _konum: i64,
        _adet: i64,
    ) -> Result<Vec<u8>, String> {
        Err("IO adaptörü aralıklı dosya okumayı desteklemiyor".into())
    }
    /// K-389: çözülmüş baytları yeni dosyaya no-clobber yazar (`ekleme`
    /// yanlışsa) ya da sona ekler; hedefin SHA-256'sı ve toplam bayt sayısı.
    fn dosyaya_bayt_yaz(
        &mut self,
        _yol: &str,
        _baytlar: &[u8],
        _ekleme: bool,
    ) -> Result<(String, u64), String> {
        Err("IO adaptörü çözerek dosyaya yazmayı desteklemiyor".into())
    }
    /// K-408: `kaynak`ın RFC 2045 satırlı base64 kodlamasını akışla `hedef`in
    /// sonuna ekler (spec/08 ekleme atomikliği); yazılan bayt sayısı. Kaynak
    /// en çok 32 MiB, hedef toplamı en çok 32 MiB; aşımda hiç bayt yazılmaz.
    fn dosyaya_base64_satirlari_ekle(
        &mut self,
        _kaynak: &str,
        _hedef: &str,
    ) -> Result<i64, String> {
        Err("IO adaptörü base64 satırlarıyla dosyaya eklemeyi desteklemiyor".into())
    }
    /// Kaynaktan yeni veri dosyasına ham bayt akışı. Hedefin içeriği ize yazılmaz.
    fn dosya_ham_kopya(&mut self, _kaynak: &str, _hedef: &str) -> Result<i64, String> {
        Err("IO adaptörü ham dosya kopyalamayı desteklemiyor".into())
    }
    /// Şimdiki zaman: (yıl, ay, gün, saat, dakika). v0'da UTC.
    fn simdi(&mut self) -> (i64, u32, u32, u32, u32);
    /// Komut satırı argümanları (programa aktarılanlar).
    fn argumanlar(&mut self) -> Vec<String>;
    /// HTTP GET: (durum kodu, gövde). Son tarih içindeyse kalan süre verilir.
    /// GercekIo v0 yalnız http:// destekler.
    fn http_getir(
        &mut self,
        url: &str,
        zaman_asimi_ms: Option<i64>,
    ) -> Result<(i64, String), String>;
    /// K-220: başlıklı GET/POST. Transport hatası başarısız Sonuç olur.
    fn http_istek(
        &mut self,
        _url: &str,
        _yontem: &str,
        _basliklar: &[(String, String)],
        _govde: &str,
        _zaman_asimi_ms: i64,
    ) -> Result<crate::http_sonucu::HttpYaniti, crate::http_sonucu::HttpHatasi> {
        Err(crate::http_sonucu::HttpHatasi::IstekReddi)
    }
    /// Yalnız proje sahibinin izin verdiği HTTP ortam adları okunabilir.
    fn http_gizli_ortam(&mut self, _ad: &str) -> Result<String, String> {
        Err("HTTP gizli ortam erişimi desteklenmiyor".into())
    }
    /// Tek ifadeli, extended-query protokolünde ayrı TEXT parametreleriyle
    /// yürütülen PostgreSQL okuması. Sonuç sütunları v1'de non-null metindir.
    /// `zaman_asimi_ms`, etkin son tarihin kalanıdır (K-375/RFC-0042); `None`
    /// iken adaptör ek ayar ya da round trip yapmaz. IO izi bu bütçeyi kaydetmez.
    fn postgresql_oku(
        &mut self,
        _sorgu: &str,
        _parametreler: &[String],
        _bicim: OkumaBicimi,
        _zaman_asimi_ms: Option<i64>,
    ) -> Result<Vec<Vec<(String, String)>>, VeritabaniHatasi> {
        Err(veritabani::desteklenmeyen())
    }
    /// PostgreSQL değişikliği; etkilenen satır sayısını verir ve yalnız eylem
    /// transaction'ı içinde kullanılabilir. Son tarih bütçesi okumayla aynıdır.
    fn postgresql_degistir(
        &mut self,
        _sorgu: &str,
        _parametreler: &[String],
        _zaman_asimi_ms: Option<i64>,
    ) -> Result<i64, VeritabaniHatasi> {
        Err(veritabani::desteklenmeyen())
    }
    /// Sunucu dinlemesini kurar (golden 25).
    fn sunucu_kur(&mut self, kapi: i64) -> Result<(), String>;
    /// Sıradaki isteğin yolunu verir; None = sunucu kapanıyor.
    /// Başarılı dönüş adaptörde yeni bir istek transaction'ı açar.
    fn istek_al(&mut self) -> Option<String>;
    /// İstek gövdesi başarıyla bitti: oturum/çerez değişiklikleriyle tamponlu
    /// yanıtı birlikte görünür kılar.
    fn istek_islemini_tamamla(&mut self) -> Result<(), String> {
        Ok(())
    }
    /// İstek gövdesi iptal/hata ile bitti: oturum/çerez değişiklikleriyle
    /// tamponlu yanıtı birlikte bırakır. Soket adaptörün hata yanıtına açıktır.
    fn istek_islemini_geri_al(&mut self) {}
    /// Son isteğe yanıt gönderir.
    fn yanit_gonder(&mut self, yanit: &str);
    /// K-378: son isteğe proje içindeki dosyayı kayıtlı `tur` (web dosya
    /// sınıfı) ve doğrulanmış `ad` ile `attachment` yanıtı olarak gönderir;
    /// başarıda gönderilecek bayt sayısı. Ret yanıt yazılmadan döner.
    fn dosya_yaniti_gonder(&mut self, _yol: &str, _tur: &str, _ad: &str) -> Result<i64, String> {
        Err("IO adaptörü dosya yanıtını desteklemiyor".into())
    }
    /// K-381: `"<ad>" dinleyicisinde bağlantı geldiğinde` kaydı. Ad devralınan
    /// dinleyicilerden biri olmalıdır; başarıda bağlantı ömrü (ms) döner.
    fn baglanti_dinleyicisi_kaydet(&mut self, _ad: &str, _datagram: bool) -> Result<i64, String> {
        Err("bu çalıştırma adlı dinleyici bağlantısı desteklemiyor (proje.dil `dinleyiciler` + systemd soket devri gerekir)".into())
    }
    /// K-381: yeni bağlantı, bekleyen bağlantıların hazırlığı, SIGTERM ya da
    /// `uyanma_an_ms` anı gelene kadar bekler.
    fn baglanti_olaylarini_bekle(
        &mut self,
        _bekleyenler: &[u64],
        _uyanma_an_ms: Option<i64>,
    ) -> Result<Vec<BaglantiOlayi>, String> {
        Err("IO adaptörü bağlantı beklemesini desteklemiyor".into())
    }
    /// K-381: o anki bağlantı üzerinde engellemeyen işlem.
    fn baglanti_islemi(&mut self, _kimlik: u64, _islem: &BaglantiIslemi) -> BaglantiSonucu {
        BaglantiSonucu::hata("kapandı", "IO adaptörü bağlantı işlemini desteklemiyor")
    }
    /// K-381: bağlantı görevi tanıyla bitti; neden yalnız operatör günlüğüne.
    fn baglanti_tanisini_gunlukle(&mut self, _kimlik: u64, _neden: &str) {}
    /// K-406 (ADR-163 eki): son isteğe bellekteki metni kapalı `icerik_turu`
    /// metin satırlarından `tur` ile 200 yanıtı olarak gönderir; başlıkları
    /// (nosniff, no-store, sandbox CSP, CORP) dosya yanıtıyla aynı kurar,
    /// `Content-Disposition` yazmaz ve gövdeyi bayt bayt değiştirmez.
    /// Desteklemeyen adaptör türü düşürüp HTML koklamasına açılmaz: varsayılan
    /// fail-closed 500 durum yanıtıdır.
    fn turlu_yanit_gonder(&mut self, _tur: &str, _yanit: &str) {
        self.durum_yaniti_gonder(500, "istek işlenemedi; sunucu hatası");
    }
    /// RFC-0047 C (ADR-182): türlü metin yanıtının durumlu kardeşi. Tür
    /// K-406 metin satırı, durum `TURLU_YANIT_DURUMLARI` kümesindedir;
    /// başlıklar türlü yanıtla aynıdır. Varsayılan fail-closed 500'dür.
    fn turlu_durumlu_yanit_gonder(&mut self, _tur: &str, _durum: u16, _yanit: &str) {
        self.durum_yaniti_gonder(500, "istek işlenemedi; sunucu hatası");
    }
    /// RFC-0047 A (ADR-182): yol eşleşti, yöntem eşleşmedi. `izinli`, o yol
    /// için tanımlı yöntemlerin kanonik `Allow` değeridir (RFC 9110
    /// §15.5.6). Başlık yazamayan adaptör yine 405 durum yanıtı verir.
    fn yontem_reddi_gonder(&mut self, _izinli: &str, yanit: &str) {
        self.durum_yaniti_gonder(405, yanit);
    }
    /// RFC-0047 (ADR-182 dilim C): DAV isteğinin çözülmüş Basic kimliği.
    /// Gizli kısım adaptörde kalır. Varsayılan adaptörde kimlik yoktur (401).
    fn dav_kimligi(&mut self) -> Option<DavKimligi> {
        None
    }
    /// Bu isteğin gizli kısmını kayıttaki özetle sabit zamanlı karşılaştırır;
    /// `None` aynı maliyette sahte karşılaştırmadır. Varsayılan fail-closed.
    fn dav_ozet_dogrula(&mut self, _ozet: Option<&str>) -> bool {
        false
    }
    /// K-449 (RFC-0049 C): `Authorization: Bearer` anahtarının özeti; ham
    /// anahtar adaptörde kalır. Adaptör desteklemiyorsa kimlik yoktur (401).
    fn makine_anahtari(&mut self) -> Option<MakineAnahtari> {
        None
    }
    /// 401 + `WWW-Authenticate: Bearer`; başlık yazamayan adaptör 401 verir.
    fn makine_kimlik_reddi_gonder(&mut self) {
        self.durum_yaniti_gonder(401, MAKINE_KIMLIK_REDDI);
    }
    /// DAV oran kovası; `Err` yeniden deneme saniyesidir.
    fn dav_kovasi(&mut self, _kova: DavKova, _anahtar: &str) -> Result<(), i64> {
        Ok(())
    }
    /// 401 + `WWW-Authenticate: Basic`; başlık yazamayan adaptör 401 verir.
    fn dav_kimlik_reddi_gonder(&mut self) {
        self.durum_yaniti_gonder(401, DAV_KIMLIK_REDDI);
    }
    /// 429 + `Retry-After`; başlık yazamayan adaptör 429 verir.
    fn dav_kova_reddi_gonder(&mut self, _saniye: i64) {
        self.durum_yaniti_gonder(429, DAV_KOVA_REDDI);
    }
    /// RFC-0047 C (ADR-182 dilim D, K-498 eki): sonraki 2xx yanıta `ETag` ya
    /// da ondan bağımsız `Schedule-Tag` başlığı.
    fn yanit_etiketi_yaz(&mut self, _baslik: DavYanitBasligi, _etiket: &str) -> Result<(), String> {
        Err("bu IO adaptörü yanıt başlığı yazamaz".into())
    }
    /// RFC-0047 B (ADR-182 dilim D, K-498 eki): DAV isteğinin `Depth`,
    /// `If-Match`, `If-None-Match`, `If-Schedule-Tag-Match`, `Schedule-Reply`
    /// başlıkları (ham, alındığı sırayla; doğrulama
    /// yorumlayıcıdadır).
    fn dav_istek_basliklari(&mut self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// DAV öneki altında OPTIONS: 200 + `Allow` + `DAV`.
    fn secenekler_gonder(&mut self, _izinli: &str) {
        self.durum_yaniti_gonder(200, "");
    }
    /// Protokol hataları için açık HTTP durumlu yanıt. Eski IO adaptörleri
    /// gövdeyi yine de gösterebilsin diye güvenli bir varsayılanı vardır.
    fn durum_yaniti_gonder(&mut self, _durum: u16, yanit: &str) {
        self.yanit_gonder(yanit);
    }
    /// Rota tanısı istek düzeyinde yanıta çevrildiğinde yalnız operatör için
    /// çağrılır (K-324/ADR-157). İstemciye ve programa görünmez; IO izine
    /// girmez. Varsayılan adaptör hiçbir şey yapmaz.
    fn istek_tanisini_gunlukle(&mut self, _durum: u16, _tani: &Tani) {}
    /// 303 yönlendirmesi gönderir (K-051).
    fn yonlendir_gonder(&mut self, adres: &str) -> Result<(), String>;
    /// Sonraki yanıta Set-Cookie iliştirir (K-052).
    fn cerez_yaz(&mut self, ad: &str, deger: &str) -> Result<(), String>;
    /// Sonraki yanıtla çerezi tarayıcıdan siler (Max-Age=0, K-073).
    fn cerez_sil(&mut self, ad: &str) -> Result<(), String>;
    /// K-335: eşleşen rota `herkese açık önbelleklenebilir N saniye` taşıyor.
    /// Adaptör yalnız Set-Cookie'siz 200 GET/HEAD yanıtında `public` yazar;
    /// varsayılan adaptör izni yok sayar ve `no-store` kalır.
    fn yanit_onbellegine_izin_ver(&mut self, _saniye: u32) {}
    /// Rota önsözünün kimlik/yetki ve unsafe-method CSRF kapısı (K-088).
    fn rota_guvenligini_denetle(
        &mut self,
        _erisim: &RotaErisimi,
        _csrf: Option<&str>,
        _csrf_gerekli: bool,
    ) -> Result<(), WebReddi> {
        Err(WebReddi {
            durum: 503,
            mesaj: "IO adaptörü web güvenlik profilini desteklemiyor",
        })
    }
    /// Canonical host-supplied request IP; empty outside an HTTP request.
    fn istemci_adresi(&mut self) -> String {
        String::new()
    }
    /// K-337: açılış işinin sahibi. Tek süreçte doğru; yalnız çok işçi
    /// grubunun ikincil/yeniden başlatılan işçisinde host yanlış verir.
    fn birincil_surec(&mut self) -> bool {
        true
    }
    fn csrf_belirteci(&mut self) -> Result<String, String> {
        Err("IO adaptörü CSRF oturumu desteklemiyor".into())
    }
    fn oturum_ac(&mut self, _kullanici: &str, _rol: &str) -> Result<(), String> {
        Err("IO adaptörü güvenli oturum desteklemiyor".into())
    }
    fn oturum_kapat(&mut self) -> Result<(), String> {
        Err("IO adaptörü güvenli oturum desteklemiyor".into())
    }
    fn kullanici_oturumlarini_listele(
        &mut self,
        _kullanici: &str,
    ) -> Result<Vec<Vec<(String, String)>>, String> {
        Err("IO adaptörü web oturumu listelemeyi desteklemiyor".into())
    }
    fn oturum_iptal_et(
        &mut self,
        _hedef: crate::web_guvenligi::OturumIptali<'_>,
    ) -> Result<i64, String> {
        Err("IO adaptörü web oturumu iptalini desteklemiyor".into())
    }
    fn parola_dogrula(&mut self, _parola: &str, _ozet: &str) -> bool {
        false
    }
    /// K-210: Argon2id PHC parola özeti üretir. Varsayılan adaptör üretmez.
    fn parola_ozeti_uret(&mut self, _parola: &str) -> Result<String, String> {
        Err("IO adaptörü parola özeti üretmiyor".into())
    }
    /// K-210: Base32 TOTP gizli anahtarı üretir.
    fn totp_anahtari_uret(&mut self) -> Result<String, String> {
        Err("IO adaptörü TOTP anahtarı üretmiyor".into())
    }
    /// RFC-0047 E (ADR-182 dilim B): etkin HMAC anahtarıyla cihaz başına
    /// uygulama parolası üretir. Varsayılan adaptör üretmez.
    fn uygulama_parolasi_uret(
        &mut self,
    ) -> Result<crate::guvenlik::uygulama_parolasi::UretilenParola, String> {
        Err("IO adaptörü uygulama parolası üretmiyor".into())
    }
    /// K-210: adaptörün saatiyle RFC 6238 TOTP kodunu ±1 adım doğrular.
    fn totp_dogrula(&mut self, _gizli: &str, _kod: &str) -> bool {
        false
    }
    /// K-451: doğrulanan kodun RFC 6238 zaman adımı; aynı saat, pencere ve kova.
    fn totp_adimi(&mut self, _gizli: &str, _kod: &str) -> Result<i64, String> {
        Err("IO adaptörü TOTP kodu doğrulamıyor".into())
    }
    /// K-210: görseli azami kenara küçültüp hedefe yazar; başarıda yazılan bayt sayısı.
    fn gorsel_kucult(&mut self, _kaynak: &str, _hedef: &str, _azami: i64) -> Result<i64, String> {
        Err("IO adaptörü görsel küçültmüyor".into())
    }
    /// K-210 eki 3: gizli değeri adaptörün anahtarıyla şifreler (`zee1:` metni).
    fn gizli_sifrele(&mut self, _duz: &str) -> Result<String, String> {
        Err("IO adaptörü gizli değer şifrelemiyor".into())
    }
    /// K-210 eki 3: `zee1:` metnini çözer; anahtar farklı ya da veri bozuksa Err.
    fn gizli_coz(&mut self, _sifreli: &str) -> Result<String, String> {
        Err("IO adaptörü gizli değer çözmüyor".into())
    }
    /// Her `eylem` çağrısı bir transaction/savepoint sınırıdır. Adaptör,
    /// desteklediği kalıcı kaynakları başarıda tamamlar, hata dönüşünde geri alır.
    fn eylem_baslat(&mut self) -> Result<(), EylemHatasi> {
        Err("IO adaptörü eylem transaction'ını desteklemiyor".into())
    }
    fn eylem_tamamla(&mut self) -> Result<(), EylemHatasi> {
        Err("IO adaptörü eylem transaction'ını desteklemiyor".into())
    }
    fn eylem_geri_al(&mut self) -> Result<(), EylemHatasi> {
        Err("IO adaptörü eylem transaction'ını desteklemiyor".into())
    }
    /// Sensör durumu (IoT simülatörü): "kapı" açık mı?
    fn sensor_acik_mi(&mut self, ad: &str) -> bool;
    /// Işık eyleyicisi (IoT simülatörü).
    fn isik_ayarla(&mut self, ad: &str, yansin: bool);
    /// Bekleme (GercekIo gerçekten uyur; testlerde sessiz).
    fn bekle_ms(&mut self, milisaniye: i64);
    /// Tekdüze artan an ölçümü (zaman aşımı hesabı, milisaniye).
    fn an_ms(&mut self) -> i64;
    /// K-390: loopback çözücüye tek DNS sorgusu (spec/31 §1; süre izde yok).
    fn dns_sorgula(&mut self, _ad: &str, _tur: KayitTuru, _ms: i64) -> DnsSonucu {
        crate::dns_teli::desteklenmeyen()
    }
}

/// Eşzamanlı görev geleceklerinin aynı gerçek IO'yu sırayla kullanmasını sağlar.
/// `RefCell` yalnız tek iş parçacıklı scheduler içinde ödünç denetimidir; aynı
/// anda yalnız poll edilen görev IO'ya erişebilir.
#[derive(Clone)]
struct PaylasilanIo<'a> {
    ic: Rc<RefCell<&'a mut dyn GirdiCikti>>,
}

#[derive(Debug, Clone)]
pub struct HataDegeri {
    // Yalnız sınıf erişimi için. Kullanıcı aynı kodu ve veriyi üretebilir.
    program_uretti: bool,
    pub kod: String,
    pub mesaj: String,
    pub neden: Option<Box<HataDegeri>>,
    pub veri: Vec<(String, Deger)>,
}

// K-472: Eşitlik spec/15'teki dört alana bağlı kalır.
impl PartialEq for HataDegeri {
    fn eq(&self, diger: &Self) -> bool {
        self.kod == diger.kod
            && self.mesaj == diger.mesaj
            && self.neden == diger.neden
            && self.veri == diger.veri
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Deger {
    TamSayi(i64),
    /// Onluk tam değer: keyfî uzunlukta katsayı/ölçek; hep normalize saklanır.
    /// Box, büyük çekirdeğin çalışma zamanı değer çerçevesini şişirmesini önler.
    Ondalik(Box<Ondalik>),
    Metin(String),
    Mantiksal(bool),
    Liste(Vec<Deger>),
    /// Ekleme sırası korunur (deterministik gezinme).
    Sozluk(Vec<(String, Deger)>),
    /// Seçenek'in boş hali; dolu hali değerin kendisidir.
    Yok,
    /// Sonuç: başarılıysa değer, değilse yapılandırılmış Hata taşır.
    Sonuc {
        basarili: bool,
        icerik: Box<Deger>,
    },
    /// Kod, insana dönük mesaj, isteğe bağlı neden zinciri ve bağlam verisi.
    Hata(Box<HataDegeri>),
    /// Yapı örneği: yalın alan adı → değer (tanım sırasıyla).
    Yapi(Vec<(String, Deger)>),
    Tarih {
        yil: i64,
        ay: u32,
        gun: u32,
    },
    Saat {
        saat: u32,
        dakika: u32,
    },
    /// Milisaniye cinsinden süre.
    Sure {
        milisaniye: i64,
    },
    /// HTTP yanıtı: durum kodu + gövde.
    AgYaniti {
        durum: i64,
        govde: String,
    },
    /// Değişmez oktet dizisi (RFC-0050, K-459); değer metni içeriği göstermez.
    Baytlar(Vec<u8>),
    /// Anahtar malzemesi (RFC-0051, K-460): düşerken sıfırlanır, metne dönmez.
    Sir(SirDegeri),
}

const AY_ADLARI: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
    "Kasım", "Aralık",
];

impl Deger {
    /// Çalışma zamanının ürettiği hata. Programdaki yeni hatayı HataDondur kurar.
    fn hatali_sonuc(kod: &str, mesaj: impl Into<String>, veri: Vec<(String, Deger)>) -> Self {
        let hata = HataDegeri {
            program_uretti: false,
            kod: kod.into(),
            mesaj: mesaj.into(),
            neden: None,
            veri,
        };
        Self::Sonuc {
            basarili: false,
            icerik: Box::new(Self::Hata(Box::new(hata))),
        }
    }
}

fn ondalik_degeri(ondalik: Ondalik) -> Deger {
    Deger::Ondalik(Box::new(ondalik))
}

fn tasma(satir: usize) -> Tani {
    Tani::yeni(
        "C002",
        "İşlem sonucu sayı sınırını aştı.".into(),
        satir,
        1,
        1,
    )
}

/// Sayısal değeri kayıpsız ortak Ondalık çekirdeğine açar.
fn sayisal_ac(deger: &Deger) -> Option<Ondalik> {
    match deger {
        Deger::TamSayi(v) => Some(Ondalik::tam(*v)),
        Deger::Ondalik(ondalik) => Some((**ondalik).clone()),
        _ => None,
    }
}

/// Türkçe kurallarla büyük harfe çevirme: i→İ, ı→I (A07 anti-örneğindeki tuzak).
fn turkce_buyuk(metin: &str) -> String {
    metin
        .chars()
        .flat_map(|k| match k {
            'i' => vec!['İ'],
            'ı' => vec!['I'],
            _ => k.to_uppercase().collect(),
        })
        .collect()
}

/// Türkçe kurallarla küçük harfe çevirme: İ→i, I→ı.
fn turkce_kucuk(metin: &str) -> String {
    metin
        .chars()
        .flat_map(|k| match k {
            'İ' => vec!['i'],
            'I' => vec!['ı'],
            _ => k.to_lowercase().collect(),
        })
        .collect()
}

pub fn calistir(program: &Program) -> Result<Vec<String>, Tani> {
    let mut io = ToplayanIo::yeni(Vec::new());
    calistir_io(program, &mut io)?;
    Ok(io.cikti)
}

pub fn calistir_io(program: &Program, io: &mut dyn GirdiCikti) -> Result<(), Tani> {
    calistir_io_kodla(program, io).map(|_| ())
}

/// calistir_io + çıkış kodu (K-069): "programı 1 ile bitir" → Ok(1);
/// olağan bitiş → Ok(0). CLI süreç çıkış kodunu buradan alır.
pub fn calistir_io_kodla(program: &Program, io: &mut dyn GirdiCikti) -> Result<i64, Tani> {
    calistir_program_kodla(CalistirmaProgrami::Ham(program), io)
}

/// K-397: her program koşusu kendi giden bağlantı kapsamında başlar ve
/// biterken o koşuda açılıp kapatılmamış giden bağlantıları kapatır (aynı
/// thread'de art arda koşan `dene`/LSP/test programları birbirinin
/// bağlantısını görmez).
fn calistir_program_kodla(
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
) -> Result<i64, Tani> {
    let onceki = baglanti::giden_kapsamini_ac();
    let sonuc = calistir_program_kodla_ic(program, io);
    baglanti::giden_kapsamini_kapat(io, onceki);
    sonuc
}

fn calistir_program_kodla_ic(
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
) -> Result<i64, Tani> {
    let _butce = CalistirmaButcesiNobetcisi::yeni();
    let kodu = |tani: &Tani| tani.mesaj.parse::<i64>().unwrap_or(0);
    let istegi_tamamla = |io: &mut dyn GirdiCikti| {
        io.istek_islemini_tamamla().map_err(|hata| {
            Tani::yeni(
                "C022",
                format!("Web isteği tamamlanamadı: {}.", hata),
                1,
                1,
                1,
            )
        })
    };
    let mut ortam: HashMap<String, Deger> = HashMap::new();
    match blok_calistir(&program.program().cumleler, &mut ortam, program, io, 0) {
        // "programı bitir" olağan bir sonlanmadır (Ç000 iç nöbetçisi).
        Err(tani) if tani.kod == "Ç000" => return Ok(kodu(&tani)),
        // K-370: web isteği dışında oturum deposu reddi kullanıcı tanısıdır.
        Err(mut tani) if tani.kod == "Ç003" => {
            tani.kod = "C022".into();
            return Err(tani);
        }
        Err(tani) => return Err(tani),
        Ok(_) => {}
    }

    // K-381: bağlantı blokları kaydedildiyse bağlantı scheduler'ına geç.
    if ortam.contains_key("(bağlantı)") {
        return baglanti::baglantilari_sun(program, &ortam, io);
    }
    // Sunucu kurulduysa dinlemeye geç (golden 25): kayıtlı "geldiğinde"
    // gövdeleri istek başına taze ortamda koşulur.
    if ortam.contains_key("(sunucu)") {
        while let Some(ham) = io.istek_al() {
            match web_istegini_calistir(program, &ortam, io, &ham) {
                Ok(Some(cikis_kodu)) => {
                    istegi_tamamla(io)?;
                    return Ok(cikis_kodu);
                }
                Ok(None) => istegi_tamamla(io)?,
                Err(tani) if tani.kod == "Ç001" => {
                    io.istek_islemini_geri_al();
                    let zaman_asimi = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
                        .http()
                        .calistirma_zaman_asimi_ms();
                    io.istek_tanisini_gunlukle(504, &tani);
                    io.durum_yaniti_gonder(
                        504,
                        &format!("istek {} saniyelik son tarihini aştı", zaman_asimi / 1000),
                    );
                }
                Err(tani) if tani.kod == "Ç003" => {
                    // Oturum deposu yeni kaydı kabul etmedi (K-370): commit
                    // yolundaki gibi geri alınır ve sabit 503 gönderilir;
                    // neden yalnız operatör günlüğüne düşer.
                    io.istek_islemini_geri_al();
                    io.istek_tanisini_gunlukle(503, &tani);
                    io.durum_yaniti_gonder(
                        503,
                        crate::web_guvenligi::WEB_GUVENLIK_DURUMU_KAYDEDILEMEDI,
                    );
                }
                Err(tani) if tani.kod == "Ç002" => {
                    // Giriş kovası reddi (K-365): rota mutation'ı geri alınır,
                    // parola doğrulamasıyla aynı sabit gövde gönderilir.
                    io.istek_islemini_geri_al();
                    if tani.mesaj == "503" {
                        io.durum_yaniti_gonder(503, crate::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK);
                    } else {
                        io.durum_yaniti_gonder(429, crate::web_guvenligi::GIRIS_ORAN_ASIMI);
                    }
                }
                Err(tani) => {
                    io.istek_islemini_geri_al();
                    let Some((durum, mesaj)) = web_istek::istek_hatasi_yaniti(&tani.kod) else {
                        return Err(tani);
                    };
                    io.istek_tanisini_gunlukle(durum, &tani);
                    io.durum_yaniti_gonder(durum, mesaj);
                }
            }
        }
    }
    Ok(0)
}

/// Tek bir testi taze ortamda koşar; ilk doğrulama/çalışma hatasında durur.
pub fn test_calistir(
    program: &Program,
    test: &crate::agac::Test,
    io: &mut dyn GirdiCikti,
) -> Result<(), Tani> {
    let _butce = CalistirmaButcesiNobetcisi::yeni();
    let mut ortam: HashMap<String, Deger> = HashMap::new();
    match blok_calistir(
        &test.govde,
        &mut ortam,
        CalistirmaProgrami::Ham(program),
        io,
        0,
    ) {
        Err(tani) if tani.kod == "Ç000" => Ok(()),
        sonuc => sonuc.map(|_| ()),
    }
}

/// Blok çalıştırmanın sonucu: normal akış mı, "döndür" ile erken çıkış mı.
pub enum Akis {
    Devam,
    Don(Deger),
}

#[derive(Clone, Copy)]
struct SonTarih {
    kimlik: u64,
    an_ms: i64,
}

thread_local! {
    static SON_TARIHLER: std::cell::RefCell<Vec<SonTarih>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// Yalnız scheduler bir görev future'ını poll ederken doludur. `bekle`
    /// bu kanala süreyi bırakıp Pending döner; scheduler zamanı ilerletir.
    static GOREV_BEKLEME_SINYALI: RefCell<Option<Rc<Cell<Option<i64>>>>> =
        const { RefCell::new(None) };
    static CALISTIRMA_BUTCESI: RefCell<Option<CalistirmaButcesi>> =
        const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
struct CalistirmaButcesi {
    kalan_adim: usize,
    kalan_heap_bayti: usize,
    cikti_bayti: usize,
    cikti_olayi: usize,
    /// Ortamdaki her canlı değer bu zarfta tüketilmiş mi (K-393 ölçü ≤
    /// tüketim)? Bağlantı birimi yenilemesi canlı değerleri yeniden saymadığı
    /// için orada `false` olur ve değişken okuması eski tam ölçüme döner.
    canli_degerler_sayili: bool,
}

impl CalistirmaButcesi {
    fn yeni() -> Self {
        let sinirlar = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI;
        Self {
            kalan_adim: sinirlar.calistirma_adimi(),
            kalan_heap_bayti: sinirlar.calisma_heap_bayti(),
            cikti_bayti: 0,
            cikti_olayi: 0,
            canli_degerler_sayili: true,
        }
    }

    /// Bağlantı birimi sınırı: canlı değerler yeni zarfa sayılmaz (spec/24).
    fn birim_icin_yeni() -> Self {
        Self {
            canli_degerler_sayili: false,
            ..Self::yeni()
        }
    }
}

struct CalistirmaButcesiNobetcisi {
    onceki: Option<CalistirmaButcesi>,
}

impl CalistirmaButcesiNobetcisi {
    fn yeni() -> Self {
        let onceki =
            CALISTIRMA_BUTCESI.with(|yuva| yuva.borrow_mut().replace(CalistirmaButcesi::yeni()));
        Self { onceki }
    }
}

impl Drop for CalistirmaButcesiNobetcisi {
    fn drop(&mut self) {
        CALISTIRMA_BUTCESI.with(|yuva| *yuva.borrow_mut() = self.onceki.take());
    }
}

/// Bağlantı birimi sınırı (spec/24): canlı değerler yeni zarfa sayılmaz.
fn calistirma_butcesini_yenile() {
    CALISTIRMA_BUTCESI.with(|yuva| *yuva.borrow_mut() = Some(CalistirmaButcesi::birim_icin_yeni()));
}

/// K-430 (ZM-F057): dosyaya alınmış `bayt` baytlık blok/literal birimi.
/// Adım bütçesi blok boyuyla doğrusal büyür; heap ve çıktı bütçesi tabandır.
fn calistirma_butcesini_blokla_yenile(bayt: u64) {
    let mut butce = CalistirmaButcesi::birim_icin_yeni();
    butce.kalan_adim = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.blok_birimi_adimi(bayt);
    CALISTIRMA_BUTCESI.with(|yuva| *yuva.borrow_mut() = Some(butce));
}

/// K-471: bağlantıya başarıyla yazılan bayt adım bütçesine pay ekler; heap
/// ve çıktı bütçesi değişmez, adım tabanı aşılmaz.
fn calistirma_adimina_yazma_payi_ekle(bayt: i64) {
    let bayt = u64::try_from(bayt).unwrap_or(0);
    CALISTIRMA_BUTCESI.with(|yuva| {
        if let Some(butce) = yuva.borrow_mut().as_mut() {
            butce.kalan_adim = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
                .yazma_sonrasi_adim(butce.kalan_adim, bayt);
        }
    });
}

pub(super) fn calistirma_adimi_tuket(satir: usize) -> Result<(), Tani> {
    CALISTIRMA_BUTCESI.with(|yuva| {
        let mut yuva = yuva.borrow_mut();
        let Some(butce) = yuva.as_mut() else {
            return Ok(());
        };
        butce.kalan_adim = butce.kalan_adim.checked_sub(1).ok_or_else(|| {
            kaynak_siniri_tanisi(
                satir,
                "Program güvenli profil çalışma adımı sınırını aştı.",
                "Döngünün sonlanma koşulunu düzelt veya işi daha küçük parçalara böl.",
            )
        })?;
        Ok(())
    })
}

pub(super) fn cikti_butcesini_tuket(metin: &str, satir: usize) -> Result<(), Tani> {
    CALISTIRMA_BUTCESI.with(|yuva| {
        let mut yuva = yuva.borrow_mut();
        let Some(butce) = yuva.as_mut() else {
            return Ok(());
        };
        let sinirlar = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI;
        let yeni_bayt = butce
            .cikti_bayti
            .checked_add(metin.len().saturating_add(1))
            .ok_or_else(|| {
                kaynak_siniri_tanisi(
                    satir,
                    "Program çıktısı sayı sınırını aştı.",
                    "Daha küçük çıktı üret.",
                )
            })?;
        let yeni_olay = butce.cikti_olayi.saturating_add(1);
        if yeni_bayt > sinirlar.cikti_bayti() || yeni_olay > sinirlar.cikti_olayi() {
            return Err(kaynak_siniri_tanisi(
                satir,
                "Program güvenli profil çıktı bütçesini aştı.",
                "Döngü çıktısını azalt; büyük veriyi ekrana basmak yerine parçalara ayır.",
            ));
        }
        butce.cikti_bayti = yeni_bayt;
        butce.cikti_olayi = yeni_olay;
        Ok(())
    })
}

pub(super) fn koleksiyon_sinirini_denetle(sayi: usize, satir: usize) -> Result<(), Tani> {
    let azami = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.koleksiyon_ogesi();
    if sayi <= azami {
        return Ok(());
    }
    Err(kaynak_siniri_tanisi(
        satir,
        &format!(
            "Koleksiyon {} öğe; güvenli profil {} öğe sınırını aşıyor.",
            sayi, azami
        ),
        "Listeyi veya sözlüğü daha küçük parçalara böl.",
    ))
}

pub(super) fn gorev_sinirini_denetle(sayi: usize, satir: usize) -> Result<(), Tani> {
    let azami = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.eszamanli_gorev();
    if sayi <= azami {
        return Ok(());
    }
    Err(kaynak_siniri_tanisi(
        satir,
        &format!(
            "Eşzamanlı grup {} görev; güvenli profil {} görev sınırını aşıyor.",
            sayi, azami
        ),
        "Görevleri sonlu gruplara ayır ve her gruptan sonra `hepsini bekle` kullan.",
    ))
}

fn kaynak_siniri_tanisi(satir: usize, mesaj: &str, oneri: &str) -> Tani {
    Tani::yeni("C023", mesaj.into(), satir, 1, 1).onerili(oneri.into())
}

static SON_TARIH_KIMLIGI: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

struct SonTarihNobetcisi {
    kimlik: u64,
}

impl SonTarihNobetcisi {
    fn yeni(an_ms: i64) -> Self {
        let kimlik = SON_TARIH_KIMLIGI.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        SON_TARIHLER.with(|son_tarihler| {
            son_tarihler.borrow_mut().push(SonTarih { kimlik, an_ms });
        });
        Self { kimlik }
    }
}

impl Drop for SonTarihNobetcisi {
    fn drop(&mut self) {
        SON_TARIHLER.with(|son_tarihler| {
            let mut son_tarihler = son_tarihler.borrow_mut();
            if let Some(yer) = son_tarihler
                .iter()
                .rposition(|son| son.kimlik == self.kimlik)
            {
                son_tarihler.remove(yer);
            }
        });
    }
}

fn etkin_son_tarih() -> Option<SonTarih> {
    SON_TARIHLER.with(|son_tarihler| {
        son_tarihler
            .borrow()
            .iter()
            .min_by_key(|son| son.an_ms)
            .copied()
    })
}

fn son_tarih_tanisi(son: SonTarih, satir: usize) -> Tani {
    // Ç001 yalnız runtime içi iptal nöbetçisidir; onu kendi `içinde` bloğu
    // yakalar. Kullanıcıya kataloglu bir hata olarak sızmamalıdır.
    Tani::yeni("Ç001", son.kimlik.to_string(), satir, 1, 1)
}

fn son_tarih_kalani(
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Option<(SonTarih, i64)>, Tani> {
    let Some(son) = etkin_son_tarih() else {
        return Ok(None);
    };
    let kalan = son.an_ms.saturating_sub(io.an_ms());
    if kalan <= 0 {
        Err(son_tarih_tanisi(son, satir))
    } else {
        Ok(Some((son, kalan)))
    }
}

fn son_tarihi_denetle(io: &mut dyn GirdiCikti, satir: usize) -> Result<(), Tani> {
    son_tarih_kalani(io, satir).map(|_| ())
}

fn bu_son_tarihin_iptali(tani: &Tani, kimlik: u64) -> bool {
    tani.kod == "Ç001" && tani.mesaj.parse::<u64>() == Ok(kimlik)
}

struct BosUyandirici;

impl Wake for BosUyandirici {
    fn wake(self: Arc<Self>) {}
}

fn bos_uyandirici() -> Waker {
    Waker::from(Arc::new(BosUyandirici))
}

/// Üst düzey yorumlama Pending üretmez; Pending yalnız görev scheduler'ının
/// sahip olduğu future'larda anlamlıdır.
fn hazir_calistir<T>(
    mut gelecek: Pin<Box<dyn Future<Output = Result<T, Tani>> + '_>>,
) -> Result<T, Tani> {
    let uyandirici = bos_uyandirici();
    let mut baglam = Context::from_waker(&uyandirici);
    match gelecek.as_mut().poll(&mut baglam) {
        Poll::Ready(sonuc) => sonuc,
        Poll::Pending => Err(ic_hata(1)),
    }
}

struct GorevBeklemeNoktasi {
    milisaniye: i64,
    sinyal_verildi: bool,
}

impl Future for GorevBeklemeNoktasi {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _baglam: &mut Context<'_>) -> Poll<Self::Output> {
        if self.sinyal_verildi {
            return Poll::Ready(());
        }
        let bulundu = GOREV_BEKLEME_SINYALI.with(|yuva| {
            let yuva = yuva.borrow();
            if let Some(sinyal) = yuva.as_ref() {
                sinyal.set(Some(self.milisaniye.max(0)));
                true
            } else {
                false
            }
        });
        if bulundu {
            self.sinyal_verildi = true;
            Poll::Pending
        } else {
            // Bu future yalnız görev içinde kurulmalıdır.
            Poll::Ready(())
        }
    }
}

fn gorevde_miyiz() -> bool {
    GOREV_BEKLEME_SINYALI.with(|yuva| yuva.borrow().is_some())
}

async fn gorev_bekleme_noktasi(milisaniye: i64) {
    GorevBeklemeNoktasi {
        milisaniye,
        sinyal_verildi: false,
    }
    .await;
}

struct BekleyenGorev<'a> {
    ad: String,
    ifade: &'a Ifade,
    satir: usize,
    ortam: HashMap<String, Deger>,
}

type GorevGelecegi<'a> = Pin<Box<dyn Future<Output = Result<Deger, Tani>> + 'a>>;

struct GorevCalismasi<'a> {
    ad: String,
    satir: usize,
    gelecek: Option<GorevGelecegi<'a>>,
    sinyal: Rc<Cell<Option<i64>>>,
    uyanma_ani: Option<i64>,
    son_tarihler: Vec<SonTarih>,
    sonuc: Option<Deger>,
    /// K-397: görevin bağlantı yuvası (başta üst görevinki); görev kendi
    /// açtığı giden bağlantıyı bitişte kapatır.
    baglanti: Option<u64>,
}

/// K-397: görevin kendi açtığı (üstten gelmeyen) giden bağlantıyı kapatır.
fn gidenleri_kapat(
    gorevler: &mut [GorevCalismasi<'_>],
    ust_baglanti: Option<u64>,
    io: &RefCell<&mut dyn GirdiCikti>,
) {
    for gorev in gorevler {
        if let Some(kimlik) = gorev.baglanti.take() {
            if Some(kimlik) != ust_baglanti {
                baglanti::gideni_kapat(&mut **io.borrow_mut(), kimlik);
            }
        }
    }
}

/// Kaynak sırasını bağlayıcı zamanlama sırası yapar. Her turda hazır görevler
/// birer kez poll edilir; hiçbiri hazır değilse saat en yakın beklemeye kadar
/// tek adımda ilerler. Aynı anda yalnız bir görev çalıştığı için data race yoktur.
async fn gorevleri_calistir<'a>(
    gorevler: Vec<BekleyenGorev<'a>>,
    program: CalistirmaProgrami<'a>,
    io: &'a mut dyn GirdiCikti,
    derinlik: usize,
) -> Result<Vec<(String, Deger)>, Tani> {
    let ortak = Rc::new(RefCell::new(io));
    let ana_son_tarihler = SON_TARIHLER.with(|yuva| std::mem::take(&mut *yuva.borrow_mut()));
    let ana_sinyal = GOREV_BEKLEME_SINYALI.with(|yuva| yuva.borrow_mut().take());
    let ust_baglanti = baglanti::gorevin_baglantisi();

    let mut calismalar = gorevler
        .into_iter()
        .map(|gorev| {
            let mut gorev_io = PaylasilanIo {
                ic: Rc::clone(&ortak),
            };
            let ifade = gorev.ifade;
            let ortam = gorev.ortam;
            let satir = gorev.satir;
            let gelecek = Box::pin(async move {
                degerlendir_async(ifade, &ortam, program, &mut gorev_io, derinlik, satir).await
            });
            GorevCalismasi {
                ad: gorev.ad,
                satir,
                gelecek: Some(gelecek),
                sinyal: Rc::new(Cell::new(None)),
                uyanma_ani: None,
                son_tarihler: ana_son_tarihler.clone(),
                sonuc: None,
                baglanti: ust_baglanti,
            }
        })
        .collect::<Vec<_>>();

    let uyandirici = bos_uyandirici();
    let mut poll_baglami = Context::from_waker(&uyandirici);
    let mut simdi = ortak.borrow_mut().an_ms();
    let sonuc = (async {
        loop {
            let mut ilerledi = false;
            for sira in 0..calismalar.len() {
                let hazir = calismalar[sira].gelecek.is_some()
                    && calismalar[sira].uyanma_ani.is_none_or(|an| an <= simdi);
                if !hazir {
                    continue;
                }
                ilerledi = true;
                calismalar[sira].uyanma_ani = None;
                calismalar[sira].sinyal.set(None);

                SON_TARIHLER.with(|yuva| {
                    *yuva.borrow_mut() = std::mem::take(&mut calismalar[sira].son_tarihler);
                });
                GOREV_BEKLEME_SINYALI.with(|yuva| {
                    *yuva.borrow_mut() = Some(Rc::clone(&calismalar[sira].sinyal));
                });
                // K-381: iç görevler bağlantı scheduler noktası değildir.
                let baglanti_io = baglanti::io_sinyalini_al();
                baglanti::gecerli_baglantiyi_degistir(calismalar[sira].baglanti);
                let poll = match calismalar[sira].gelecek.as_mut() {
                    Some(gelecek) => gelecek.as_mut().poll(&mut poll_baglami),
                    None => return Err(ic_hata(calismalar[sira].satir)),
                };
                calismalar[sira].baglanti = baglanti::gecerli_baglantiyi_degistir(ust_baglanti);
                baglanti::io_sinyalini_geri_koy(baglanti_io);
                GOREV_BEKLEME_SINYALI.with(|yuva| {
                    *yuva.borrow_mut() = ana_sinyal.clone();
                });
                SON_TARIHLER.with(|yuva| {
                    calismalar[sira].son_tarihler = std::mem::take(&mut *yuva.borrow_mut());
                });
                // Atomik bir host çağrısı ya da iç görev grubu saati ilerletmiş
                // olabilir; kardeşlerin uyanma anları gerçek tekdüze saatle kalır.
                simdi = simdi.max(ortak.borrow_mut().an_ms());

                match poll {
                    Poll::Ready(Ok(deger)) => {
                        calismalar[sira].gelecek = None;
                        calismalar[sira].sonuc = Some(deger);
                        gidenleri_kapat(&mut calismalar[sira..=sira], ust_baglanti, &ortak);
                    }
                    Poll::Ready(Err(mut tani)) => {
                        gidenleri_kapat(&mut calismalar, ust_baglanti, &ortak);
                        let iptal_edilenler = calismalar
                            .iter()
                            .enumerate()
                            .filter(|(i, g)| *i != sira && g.gelecek.is_some())
                            .map(|(_, g)| g.ad.as_str())
                            .collect::<Vec<_>>();
                        let iptal = if iptal_edilenler.is_empty() {
                            String::new()
                        } else {
                            format!(
                                " Kardeş görevler iptal edildi: {}.",
                                iptal_edilenler.join(", ")
                            )
                        };
                        // Ç000 çıkış kodunu, Ç001 deadline sahibini, Ç002 giriş
                        // reddi durumunu, Ç003 oturum deposu nedenini taşır; iç akış nöbetçilerini
                        // metinsel olarak sarmalama.
                        if !tani.kod.starts_with('Ç') {
                            tani.mesaj = format!(
                                "\"{}\" görevi başarısız oldu.{} {}",
                                calismalar[sira].ad, iptal, tani.mesaj
                            );
                        }
                        return Err(tani);
                    }
                    Poll::Pending => {
                        let sure = calismalar[sira].sinyal.take().ok_or_else(|| {
                            Tani::yeni(
                                "C000",
                                format!(
                                    "\"{}\" görevi bekleme nedeni bildirmeden durdu.",
                                    calismalar[sira].ad
                                ),
                                calismalar[sira].satir,
                                1,
                                1,
                            )
                        })?;
                        calismalar[sira].uyanma_ani = Some(simdi.saturating_add(sure));
                    }
                }
            }

            if calismalar.iter().all(|g| g.gelecek.is_none()) {
                let mut sonuclar = Vec::with_capacity(calismalar.len());
                for gorev in &mut calismalar {
                    let sonuc = gorev.sonuc.take().ok_or_else(|| ic_hata(gorev.satir))?;
                    sonuclar.push((gorev.ad.clone(), sonuc));
                }
                return Ok(sonuclar);
            }

            let en_yakin = calismalar
                .iter()
                .filter_map(|g| g.uyanma_ani)
                .min()
                .ok_or_else(|| ic_hata(1))?;
            if en_yakin > simdi {
                let gecis = en_yakin.saturating_sub(simdi);
                if ana_sinyal.is_some() {
                    // İç görev ağacının beklemesi üst scheduler'a çıkar; böylece
                    // amca/teyze görevler de çocuklar uyurken ilerleyebilir.
                    gorev_bekleme_noktasi(gecis).await;
                    simdi = en_yakin.max(ortak.borrow_mut().an_ms());
                } else {
                    ortak.borrow_mut().bekle_ms(gecis);
                    simdi = en_yakin;
                }
            } else if !ilerledi {
                return Err(ic_hata(1));
            }
        }
    })
    .await;

    GOREV_BEKLEME_SINYALI.with(|yuva| *yuva.borrow_mut() = ana_sinyal);
    SON_TARIHLER.with(|yuva| *yuva.borrow_mut() = ana_son_tarihler);
    sonuc
}

/// Blok kapsamı (RFC-0004): gövdede doğan adlar gövde bitince düşer;
/// dıştaki ada atama kalıcıdır. Çözümleyicideki kuralın birebir aynısı.
fn kapsam_baslat(ortam: &HashMap<String, Deger>) -> std::collections::HashSet<String> {
    ortam.keys().cloned().collect()
}

/// K-393: kapsamda doğup düşen adların zarf payı iade edilir.
fn kapsam_bitir(ortam: &mut HashMap<String, Deger>, kapsam: &std::collections::HashSet<String>) {
    let mut iade = 0usize;
    ortam.retain(|ad, deger| {
        let kalir = kapsam.contains(ad);
        if !kalir {
            iade = iade.saturating_add(ortam_girdisi_iade_bayti(ad, deger));
        }
        kalir
    });
    heap_butcesini_iade_et(iade);
}

/// K-093 değer-sonuç gezme imleci: turun son döngü değerini kaynak listenin
/// aynı sırasına kopyalar. Kaynağın biçimi denetleyicide T053 ile sabitlenir;
/// bu yüzden sıra kayması ya da başka bir listeye sessiz yazma mümkün değildir.
/// K-393: kopya zarftan tüketilir, yerinden çıkan eski öğe iade edilir.
fn gezme_ogesini_geri_yaz(
    ortam: &mut HashMap<String, Deger>,
    kaynak_adi: Option<&str>,
    dongu_adi: &str,
    sira: usize,
    satir: usize,
) -> Result<(), Tani> {
    let Some(kaynak_adi) = kaynak_adi else {
        return Ok(());
    };
    let Some(guncel) = ortam.get(dongu_adi).cloned() else {
        return Ok(());
    };
    if let Some(Deger::Liste(ogeler)) = ortam.get_mut(kaynak_adi) {
        if let Some(yer) = ogeler.get_mut(sira) {
            heap_butcesini_tuket(deger_olcusu(&guncel, satir)?, satir)?;
            let eski = std::mem::replace(yer, guncel);
            heap_butcesini_iade_et(deger_iade_bayti(&eski));
        }
    }
    Ok(())
}

fn blok_calistir(
    cumleler: &[Cumle],
    ortam: &mut HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    cikti: &mut dyn GirdiCikti,
    derinlik: usize,
) -> Result<Akis, Tani> {
    hazir_calistir(blok_calistir_async(
        cumleler, ortam, program, cikti, derinlik,
    ))
}

/// İşlemi taze bir ortamda çalıştırır; "döndür" değeri varsa onu verir.
async fn islem_cagir(
    cagri: &Ifade,
    kaynak_adi: &str,
    argumanlar: Vec<Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<Option<Deger>, Tani> {
    // Özyineleme korkuluğu (v0.2): Rust yığını taşmadan Türkçe tanı ver.
    // Sınır, tarayıcı motorlarının ~1 MB'lik çağrı yığınına bile payla sığmalı (K-040).
    let azami_derinlik = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.cagri_derinligi();
    if derinlik > azami_derinlik {
        return Err(Tani::yeni(
            "C019",
            format!(
                "\"{}\" çağrı derinliği {} sınırını aştı: temel durum hiç yakalanmıyor olabilir.",
                kaynak_adi, azami_derinlik
            ),
            satir,
            1,
            1,
        )
        .onerili("Özyinelemeli adımın her seferinde temel duruma yaklaştığından emin ol.".into()));
    }
    let islem = program
        .islem(cagri, kaynak_adi)
        .ok_or_else(|| ic_hata(satir))?;
    let ad = islem.ad.as_str();
    let eylem = islem.tur == IslemTuru::Eylem;
    let mut yerel: HashMap<String, Deger> = HashMap::new();
    for (param, deger) in islem.parametreler.iter().zip(argumanlar) {
        let yazim = param.tur_yazimi.as_deref().or(param.cikarilan_yazim);
        let deger = parametre_degerini_genislet(deger, yazim);
        ortama_yaz(&mut yerel, &param.ad, deger, satir)?;
    }
    if eylem {
        son_tarihi_denetle(io, satir)?;
        io.eylem_baslat()
            .map_err(|hata| transaction_hatasi(ad, "başlatılamadı", &hata, satir))?;
    }
    // Eylem transaction'ı tek bir scheduler dilimidir. Böylece iki görevin
    // savepoint'leri iç içe geçmez; başarı/geri alma her zaman doğru sahibindir.
    let askidaki_gorev_sinyali = if eylem {
        GOREV_BEKLEME_SINYALI.with(|yuva| yuva.borrow_mut().take())
    } else {
        None
    };
    let sonuc = blok_calistir_async(&islem.govde, &mut yerel, program, io, derinlik)
        .await
        .map_err(|tani| match &islem.koken {
            Some(koken) => tani.kokenle(koken),
            None => tani,
        });
    // K-393: çerçeve düşer; parametre ve yerel adların zarf payı iade edilir.
    // Dönüş değeri yereldeki değerin kopyasıdır ve çağıranın yazımında tüketilir.
    heap_butcesini_iade_et(ortam_iade_bayti(&yerel));
    drop(yerel);
    if eylem {
        GOREV_BEKLEME_SINYALI.with(|yuva| *yuva.borrow_mut() = askidaki_gorev_sinyali);
    }
    if !eylem {
        return match sonuc? {
            Akis::Don(deger) => Ok(Some(deger)),
            Akis::Devam => Ok(None),
        };
    }

    match sonuc {
        Ok(Akis::Don(
            deger @ Deger::Sonuc {
                basarili: false, ..
            },
        )) => {
            io.eylem_geri_al()
                .map_err(|hata| transaction_hatasi(ad, "geri alınamadı", &hata, satir))?;
            Ok(Some(deger))
        }
        Ok(akis) => {
            io.eylem_tamamla()
                .map_err(|hata| transaction_hatasi(ad, "tamamlanamadı", &hata, satir))?;
            match akis {
                Akis::Don(deger) => Ok(Some(deger)),
                Akis::Devam => Ok(None),
            }
        }
        Err(tani) => {
            io.eylem_geri_al()
                .map_err(|hata| transaction_hatasi(ad, "geri alınamadı", &hata, satir))?;
            Err(tani)
        }
    }
}

/// Ondalık parametreye gelen TamSayıyı runtime'da da genişletir; statik
/// tür ile gerçek değer ayrışmaz. Kapsayıcılarda aynı kural özyinelemelidir.
fn parametre_degerini_genislet(deger: Deger, tur_yazimi: Option<&str>) -> Deger {
    let Some(yazim) = tur_yazimi else {
        return deger;
    };
    match (yazim, deger) {
        ("Ondalık", Deger::TamSayi(sayi)) => ondalik_degeri(Ondalik::tam(sayi)),
        ("Ondalık listesi", Deger::Liste(ogeler)) => Deger::Liste(
            ogeler
                .into_iter()
                .map(|oge| parametre_degerini_genislet(oge, Some("Ondalık")))
                .collect(),
        ),
        ("Ondalık sözlüğü", Deger::Sozluk(girdiler)) => Deger::Sozluk(
            girdiler
                .into_iter()
                .map(|(ad, deger)| (ad, parametre_degerini_genislet(deger, Some("Ondalık"))))
                .collect(),
        ),
        ("Ondalık seçeneği", Deger::Yok) => Deger::Yok,
        ("Ondalık seçeneği", deger) => parametre_degerini_genislet(deger, Some("Ondalık")),
        ("Ondalık sonucu", Deger::Sonuc { basarili, icerik }) if basarili => Deger::Sonuc {
            basarili,
            icerik: Box::new(parametre_degerini_genislet(*icerik, Some("Ondalık"))),
        },
        (_, deger) => deger,
    }
}

/// Genitif aritmetiğin sayısal çekirdeği: iki TamSayı → TamSayı (tam bölme);
/// Ondalık karışımı → keyfî hassasiyetli Ondalık. Sonlu bölüm tamdır; sonsuz
/// açılım yalnız Ondalık çekirdeğinin açık 34 anlamlı hane kuralıyla yuvarlanır.
fn sayisal_islem(
    islec: &AritmetikIslec,
    sol: &Deger,
    sag: &Deger,
    satir: usize,
) -> Result<Deger, Tani> {
    // Süre + Süre (checker yalnız topla/çıkar bırakır).
    if let (Deger::Sure { milisaniye: a }, Deger::Sure { milisaniye: b }) = (sol, sag) {
        let sonuc = match islec {
            AritmetikIslec::Topla => a.checked_add(*b),
            AritmetikIslec::Cikar => a.checked_sub(*b),
            _ => return Err(ic_hata(satir)),
        }
        .ok_or_else(|| tasma(satir))?;
        return Ok(Deger::Sure { milisaniye: sonuc });
    }

    // TamSayı sıcak yolu BigInt kurmaz; keyfî çekirdek yalnız Ondalık gerçekten
    // işleme girdiğinde devreye girer.
    if let (Deger::TamSayi(a), Deger::TamSayi(b)) = (sol, sag) {
        if matches!(islec, AritmetikIslec::Bol | AritmetikIslec::Kalan) && *b == 0 {
            return Err(
                Tani::yeni("C003", "Sıfıra bölme yapılamaz.".into(), satir, 1, 1)
                    .onerili("Bölmeden önce bölenin sıfır olup olmadığını kontrol et.".into()),
            );
        }
        let sonuc = match islec {
            AritmetikIslec::Topla => a.checked_add(*b),
            AritmetikIslec::Cikar => a.checked_sub(*b),
            AritmetikIslec::Carp => a.checked_mul(*b),
            AritmetikIslec::Bol => a.checked_div(*b),
            // K-046: okul kuralı — kalan daima negatif değildir.
            AritmetikIslec::Kalan => a.checked_rem_euclid(*b),
        }
        .ok_or_else(|| tasma(satir))?;
        return Ok(Deger::TamSayi(sonuc));
    }

    let a = sayisal_ac(sol).ok_or_else(|| ic_hata(satir))?;
    let b = sayisal_ac(sag).ok_or_else(|| ic_hata(satir))?;
    if matches!(islec, AritmetikIslec::Bol | AritmetikIslec::Kalan) && b.sifir_mi() {
        return Err(
            Tani::yeni("C003", "Sıfıra bölme yapılamaz.".into(), satir, 1, 1)
                .onerili("Bölmeden önce bölenin sıfır olup olmadığını kontrol et.".into()),
        );
    }

    let sonuc = match islec {
        AritmetikIslec::Topla => a.topla(&b),
        AritmetikIslec::Cikar => a.cikar(&b),
        AritmetikIslec::Carp => a.carp(&b).ok_or_else(|| tasma(satir))?,
        AritmetikIslec::Bol => a.bol(&b).ok_or_else(|| tasma(satir))?,
        // Denetleyici kalanı Ondalık'a hiç bırakmaz (K-046, T008).
        AritmetikIslec::Kalan => return Err(ic_hata(satir)),
    };
    Ok(ondalik_degeri(sonuc))
}

#[allow(clippy::too_many_arguments)] // iç yürütme yardımcı; bağlam nesnesi v0.3'te
async fn guncelle(
    hedef: &Ifade,
    miktar: &Ifade,
    ortam: &mut HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
    yon: i64,
) -> Result<(), Tani> {
    let ham_ad = match hedef.turu() {
        Ifade::Degisken { cozulmus, .. } => cozulmus.as_deref(),
        _ => None,
    };
    let ad = program
        .sembol_adi(hedef, ham_ad)
        .ok_or_else(|| ic_hata(satir))?;
    let miktar = degerlendir_async(miktar, ortam, program, io, derinlik, satir).await?;
    let eski = ortam.get(&ad).cloned().ok_or_else(|| ic_hata(satir))?;
    let islec = if yon > 0 {
        AritmetikIslec::Topla
    } else {
        AritmetikIslec::Cikar
    };
    let yeni = sayisal_islem(&islec, &eski, &miktar, satir)?;
    ortama_yaz(ortam, &ad, yeni, satir)?;
    Ok(())
}

fn degerlendir(
    ifade: &Ifade,
    ortam: &HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<Deger, Tani> {
    hazir_calistir(degerlendir_async(
        ifade, ortam, program, io, derinlik, satir,
    ))
}

fn tam_sayi(deger: Deger, satir: usize) -> Result<i64, Tani> {
    match deger {
        Deger::TamSayi(s) => Ok(s),
        _ => Err(ic_hata(satir)),
    }
}

fn mantiksal(deger: Deger, satir: usize) -> Result<bool, Tani> {
    match deger {
        Deger::Mantiksal(b) => Ok(b),
        _ => Err(ic_hata(satir)),
    }
}

/// CSV ayrıştırma (v0): ilk satır başlıklar, hücreler TamSayı.
/// Ayırıcı virgüldür; hücre içi tırnaklama v0'da desteklenmez.
fn csv_ayristir(icerik: &str, satir: usize) -> Result<Deger, Tani> {
    let mut satirlar = icerik.lines().filter(|s| !s.trim().is_empty());
    let basliklar: Vec<String> = match satirlar.next() {
        Some(baslik) => baslik.split(',').map(|b| b.trim().to_string()).collect(),
        None => {
            return Err(Tani::yeni("C015", "CSV dosyası boş.".into(), satir, 1, 1));
        }
    };
    let mut tablo = Vec::new();
    for (indeks, veri_satiri) in satirlar.enumerate() {
        let hucreler: Vec<&str> = veri_satiri.split(',').map(str::trim).collect();
        if hucreler.len() != basliklar.len() {
            return Err(Tani::yeni(
                "C015",
                format!(
                    "CSV {}. veri satırında {} hücre var; başlıkta {} sütun tanımlı.",
                    indeks + 1,
                    hucreler.len(),
                    basliklar.len()
                ),
                satir,
                1,
                1,
            ));
        }
        let mut kayit = Vec::new();
        for (baslik, hucre) in basliklar.iter().zip(hucreler) {
            // K-062: hücreler Metin okunur — gerçek tablolar isim taşır;
            // sayı gerekirse `değerin sayısı` ile bilinçli çevrilir.
            kayit.push((baslik.clone(), Deger::Metin(hucre.to_string())));
        }
        tablo.push(Deger::Sozluk(kayit));
    }
    Ok(Deger::Liste(tablo))
}

/// Düz JSON nesnesi ayrıştırma (v0): {"anahtar": "metin", ...}.
/// İç içe nesne/dizi ve metin dışı değerler v0'da desteklenmez.
fn json_nesnesi_ayristir(icerik: &str, satir: usize) -> Result<Deger, Tani> {
    let hata = |mesaj: String| Tani::yeni("C016", mesaj, satir, 1, 1);
    let mut karakterler = icerik.chars().peekable();

    fn bosluk_atla(k: &mut std::iter::Peekable<std::str::Chars>) {
        while matches!(k.peek(), Some(' ' | '\n' | '\r' | '\t')) {
            k.next();
        }
    }
    fn metin_oku(k: &mut std::iter::Peekable<std::str::Chars>) -> Result<String, String> {
        if k.next() != Some('"') {
            return Err("tırnak bekleniyordu".into());
        }
        let mut metin = String::new();
        loop {
            match k.next() {
                Some('"') => return Ok(metin),
                Some('\\') => match k.next() {
                    Some('"') => metin.push('"'),
                    Some('\\') => metin.push('\\'),
                    Some('n') => metin.push('\n'),
                    Some('t') => metin.push('\t'),
                    _ => return Err("bilinmeyen kaçış".into()),
                },
                Some(c) => metin.push(c),
                None => return Err("metin kapanmadı".into()),
            }
        }
    }

    bosluk_atla(&mut karakterler);
    if karakterler.next() != Some('{') {
        return Err(hata(
            "JSON verisi \"{\" ile başlamalı (v0: düz nesne).".into(),
        ));
    }
    let mut girdiler = Vec::new();
    loop {
        bosluk_atla(&mut karakterler);
        if karakterler.peek() == Some(&'}') {
            karakterler.next();
            break;
        }
        let anahtar = metin_oku(&mut karakterler)
            .map_err(|m| hata(format!("JSON anahtarı okunamadı: {}.", m)))?;
        bosluk_atla(&mut karakterler);
        if karakterler.next() != Some(':') {
            return Err(hata(format!(
                "\"{}\" anahtarından sonra \":\" bekleniyor.",
                anahtar
            )));
        }
        bosluk_atla(&mut karakterler);
        // K-063: sayı/true/false/null değerleri de METİN olarak gelir (CSV
        // felsefesi): sayı gerekirse `değerin sayısı` ile bilinçli çevrilir.
        // Ondalık nokta, dilin virgülüne çevrilir; true/false → doğru/yanlış.
        let deger = if karakterler.peek() == Some(&'"') {
            metin_oku(&mut karakterler)
                .map_err(|m| hata(format!("JSON değeri okunamadı: {}.", m)))?
        } else {
            let mut ham = String::new();
            while matches!(
                karakterler.peek(),
                Some(k) if !matches!(k, ',' | '}' | ' ' | '\n' | '\r' | '\t')
            ) {
                if let Some(karakter) = karakterler.next() {
                    ham.push(karakter);
                }
            }
            match ham.as_str() {
                "" => {
                    return Err(hata(format!(
                        "\"{}\" anahtarının değeri okunamadı.",
                        anahtar
                    )))
                }
                "true" => "doğru".to_string(),
                "false" => "yanlış".to_string(),
                "null" => String::new(),
                sayi if sayi
                    .chars()
                    .all(|k| k.is_ascii_digit() || k == '-' || k == '.') =>
                {
                    sayi.replace('.', ",")
                }
                _ => {
                    return Err(hata(format!(
                        "\"{}\" anahtarının değeri anlaşılamadı (iç içe nesne/dizi v0'da yok).",
                        anahtar
                    )))
                }
            }
        };
        girdiler.push((anahtar, Deger::Metin(deger)));
        bosluk_atla(&mut karakterler);
        match karakterler.next() {
            Some(',') => continue,
            Some('}') => break,
            _ => return Err(hata("JSON nesnesinde \",\" ya da \"}\" bekleniyor.".into())),
        }
    }
    Ok(Deger::Sozluk(girdiler))
}

/// Tür denetiminden geçmiş programda görünmemesi gereken durum.
/// K-582: bazı yollarda değer döndüren işlem, değeri beklenirken gövdesinin
/// sonuna ulaştı. Çıkarımlı dönüşte derleme bunu reddetmez.
fn degersiz_bitis_tanisi(ad: &str, satir: usize) -> Tani {
    Tani::yeni(
        "C036",
        format!("\"{ad}\" bu çağrıda değer döndürmeden bitti; burada değeri bekleniyor."),
        satir,
        1,
        1,
    )
    .onerili("Her koşul yolunda değer döndür ya da işlemin sonuna ortak bir `döndür` ekle.".into())
}

fn ic_hata(satir: usize) -> Tani {
    Tani::yeni(
        "C000",
        "İç tutarlılık hatası: tür denetiminden geçen program çalışırken bozuldu. \
         Bu bir derleyici hatasıdır, lütfen bildir."
            .into(),
        satir,
        1,
        1,
    )
}
