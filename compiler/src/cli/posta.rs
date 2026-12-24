//! Native adaptörün posta ailesi (K-444, ADR-183): SMTP gönderimi, MIME ekleri,
//! kamu son ek listesi ve DKIM dosya özeti/imzası. Private CLI adapter.

use super::{dkim, gizli_degeri_oku, sir_hatasi, GercekIo, KaynakGirdisi, SirHatasi, TekSatir};
use dil::posta_ailesi::{MimeGonderim, PostaHatasi, PostaIo};

/// K-378: yerel (ağdan önce) ek reddinin iç öneki; kullanıcıya görünmez.
const YEREL_EK_REDDI: &str = "\u{0}yerel-ek:";

/// K-378: ağa çıkmadan verilen yerel ek reddi sır taşımayan sabit nedeniyle
/// ayrılır; SMTP/URL/kimlik hataları maskeli kalır (K-236).
fn mime_hatasini_maskele(hata: String) -> String {
    const MASKE: &str =
        "MIME e-posta gönderilemedi; sır içeren ayrıntılar gizlendi; otomatik tekrar yok";
    match hata.strip_prefix(YEREL_EK_REDDI) {
        Some(neden) => PostaHatasi::yeni("ek_reddi", "hazırlık", None).kodla(&format!(
            "{}{neden}); ağa çıkılmadı, otomatik tekrar yok",
            dil::eposta::MIME_EK_REDDI_ONEKI
        )),
        // K-545: taşıyıcının sınıfı korunur, metin maskeli kalır.
        None if PostaHatasi::coz(&hata).is_some() => PostaHatasi::gorunenle(hata, MASKE),
        // Ayar, yetkinlik ve bütçe hataları ağa çıkmadan verilir.
        None => hazirlik_hatasi(MASKE),
    }
}

/// K-545: ağa çıkmadan verilen ayar/yetkinlik/bütçe reddi.
fn hazirlik_hatasi(gorunen: &str) -> String {
    PostaHatasi::yeni("geçersiz", "hazırlık", None).kodla(gorunen)
}

/// K-390 B1b (ADR-177): süreçte tek proje; liste açılışta bir kez okunur,
/// exact SHA-256 tutmazsa ya da ayrıştırılamazsa süreç başlamaz (çıkış 2).
static KAMU_SON_EKLERI: std::sync::OnceLock<dil::kamu_son_ekleri::KamuSonEkleri> =
    std::sync::OnceLock::new();

pub(super) fn kamu_son_eklerini_yukle(girdi: &KaynakGirdisi) -> Result<(), String> {
    let Some(proje) = girdi.proje.as_ref() else {
        return Ok(());
    };
    let Some(bildirim) = proje.ana_bildirim().kamu_son_ekleri.clone() else {
        return Ok(());
    };
    let yol = proje.ana_kok().join(&bildirim.yol);
    let hata = |neden: String| format!("kamu_son_ekleri \"{}\": {neden}", bildirim.yol);
    let icerik = std::fs::read(&yol).map_err(|e| hata(format!("okunamadı ({})", e.kind())))?;
    let ozet: String = {
        use sha2::{Digest, Sha256};
        Sha256::digest(&icerik)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    if ozet != bildirim.ozet {
        return Err(hata(format!(
            "SHA-256 bildirilen özetle uyuşmuyor (dosyanın özeti {ozet})"
        )));
    }
    let liste = dil::kamu_son_ekleri::KamuSonEkleri::ayristir(&icerik).map_err(hata)?;
    let _ = KAMU_SON_EKLERI.set(liste);
    Ok(())
}

impl PostaIo for GercekIo {
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        KAMU_SON_EKLERI
            .get()
            .map(|liste| liste.kurumsal_alan(ad))
            .ok_or_else(|| "proje `kamu_son_ekleri` bildirmiyor".into())
    }

    fn eposta_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        let baslangic = std::time::Instant::now();
        let sonuc = (|| -> Result<i64, String> {
            self.politika.gerektir(dil::yetkinlik::Yetkinlik::Ag)?;
            let url = match baglanti {
                Some(url) => url.to_string(),
                None => {
                    let degisken = self.eposta_baglanti_degiskeni.clone().ok_or_else(|| {
                        "proje bildiriminde `e_posta_bağlantı_değişkeni` yok".to_string()
                    })?;
                    gizli_degeri_oku(&degisken, 65536, TekSatir)
                        .map_err(|h| sir_hatasi(h, &degisken, "SMTP bağlantı URL'sini taşımıyor"))?
                }
            };
            let mut ayar = dil::eposta::EpostaAyari::ayristir(&url)?;
            ayar.test_koku = self.eposta_test_koku.clone();
            let sema = if ayar.implicit_tls { "smtps" } else { "smtp" };
            let hedef = self
                .politika
                .ag_istegini_denetle(&format!("{}://{}:{}", sema, ayar.konak, ayar.kapi))?;
            let politika = self.politika.clone();
            let kimlik = dil::guvenlik::guvenli_belirtec_uret()?;
            let saniye = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|s| s.as_secs() as i64)
                .unwrap_or(0);
            let tarih = dil::eposta::rfc2822_tarih(saniye);
            dil::eposta::gonder(
                &ayar,
                &dil::eposta::Ileti {
                    alici,
                    konu,
                    govde,
                    kimlik: &kimlik[..32],
                    tarih: &tarih,
                },
                // K-371: 20 sn tavanı ve dış son tarihin kalanı; ortam/sır
                // hazırlığına giden süre aynı mutlak bütçeden düşülür.
                std::time::Duration::from_millis(
                    u64::try_from(zaman_asimi_ms).map_err(|_| "SMTP bütçesi geçersiz")?,
                )
                .checked_sub(baslangic.elapsed())
                .ok_or("SMTP bütçesi doldu")?,
                &|ip| politika.cozulmus_ipyi_denetle(ip),
            )?;
            let _ = hedef;
            Ok(1)
        })();
        // K-545: taşıyıcıya ulaşmadan verilen ret sınıflanır; görünen metin
        // yorumlayıcıda sabit maskeyle değişir.
        sonuc.map_err(|hata| {
            if PostaHatasi::coz(&hata).is_some() {
                hata
            } else {
                hazirlik_hatasi("")
            }
        })
    }

    fn eposta_mime_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        secenek: &MimeGonderim<'_>,
    ) -> Result<i64, String> {
        let baslangic = std::time::Instant::now();
        let sonuc = (|| {
            self.politika.gerektir(dil::yetkinlik::Yetkinlik::Ag)?;
            // K-378: ekler SMTP ayarından ve ağdan önce okunur; ret ölçülebilir.
            let izin = self.eposta_ek_izni.clone();
            let ekler = dil::eposta::mime::ekleri_izinle_oku(secenek.ekler, &izin, &mut |yol| {
                self.politika
                    .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
                let gercek = self.dosya_yolu(yol, false)?;
                if dil::yetkinlik::veri_yolu_mu(yol) {
                    return dil::guvenlik::veri_koku::okuma_icin_ac(&gercek, yol);
                }
                dil::eposta::mime::dosyayi_guvenle_ac(&gercek)
            })
            .map_err(|neden| format!("{YEREL_EK_REDDI}{neden}"))?;
            let url = match baglanti {
                Some(url) => url.to_string(),
                None => {
                    let ad = self
                        .eposta_baglanti_degiskeni
                        .as_ref()
                        .ok_or("SMTP ortam ayarı yok")?;
                    gizli_degeri_oku(ad, 65536, TekSatir).map_err(|h| match h {
                        SirHatasi::Yok => "SMTP ortam değeri yok".to_string(),
                        SirHatasi::Gecersiz(neden) => {
                            format!("SMTP gizli değeri okunamadı: {neden}")
                        }
                    })?
                }
            };
            let mut ayar = dil::eposta::EpostaAyari::ayristir(&url)?;
            ayar.test_koku = self.eposta_test_koku.clone();
            let sema = if ayar.implicit_tls { "smtps" } else { "smtp" };
            self.politika
                .ag_istegini_denetle(&format!("{sema}://{}:{}", ayar.konak, ayar.kapi))?;
            let ekler: Vec<_> = ekler
                .iter()
                .map(|ek| dil::eposta::mime::EkDosya {
                    ad: &ek.ad,
                    tur: ek.tur,
                    baytlar: &ek.baytlar,
                })
                .collect();
            let mime = dil::eposta::mime::MimeSecenekleri {
                yanit_adresi: (!secenek.yanit_adresi.is_empty()).then_some(secenek.yanit_adresi),
                html: (!secenek.html.is_empty()).then_some(secenek.html),
                ekler: &ekler,
            };
            let kimlik = dil::guvenlik::guvenli_belirtec_uret()?;
            let saniye = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|sure| sure.as_secs() as i64)
                .unwrap_or(0);
            let tarih = dil::eposta::rfc2822_tarih(saniye);
            let azami = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
                .eposta()
                .zaman_asimi_ms();
            let ms = u64::try_from(secenek.zaman_asimi_ms.min(azami))
                .map_err(|_| "MIME bütçesi geçersiz")?;
            let kalan = std::time::Duration::from_millis(ms)
                .checked_sub(baslangic.elapsed())
                .ok_or("MIME bütçesi doldu")?;
            let politika = self.politika.clone();
            dil::eposta::mime::gonder(
                &ayar,
                &dil::eposta::Ileti {
                    alici,
                    konu,
                    govde,
                    kimlik: &kimlik[..32],
                    tarih: &tarih,
                },
                &mime,
                kalan,
                &|ip| politika.cozulmus_ipyi_denetle(ip),
            )?;
            Ok(1)
        })();
        sonuc.map_err(mime_hatasini_maskele)
    }

    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        use std::io::{Seek, SeekFrom};
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        let kip = dil::dkim_kripto::GovdeKipi::ayristir(kip)
            .ok_or_else(|| "aralık: gövde kipi simple ya da relaxed olmalı".to_string())?;
        let mut dosya = self.okuma_icin_ac(yol)?;
        let boy = dosya
            .metadata()
            .map_err(|hata| format!("\"{yol}\" dosyası okunamadı: {}", hata.kind()))?
            .len();
        let bas = u64::try_from(bas)
            .ok()
            .filter(|bas| *bas <= boy)
            .ok_or_else(|| format!("aralık: gövde başı {bas} dosya boyunun ({boy}) dışında"))?;
        dosya
            .seek(SeekFrom::Start(bas))
            .map_err(|hata| format!("\"{yol}\" dosyası okunamadı: {}", hata.kind()))?;
        dil::dkim_kripto::govde_ozetini_akit(&mut dosya, kip, yol)
    }

    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        let depo = dkim::DKIM_ANAHTARLARI
            .get()
            .ok_or_else(|| "anahtar_bilinmiyor".to_string())?;
        depo.imzala(anahtar, algoritma, veri)
            .map_err(|hata| hata.turu().to_string())
    }
}

impl dil::kripto_ailesi::KriptoIo for GercekIo {
    fn rastgele_baytlar(&mut self, adet: usize) -> Result<String, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        dil::guvenlik::rastgele_baytlar(adet)
    }

    fn rastgele_sir(&mut self, adet: usize) -> Result<Vec<u8>, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        dil::guvenlik::rastgele_ham(adet)
    }
}
