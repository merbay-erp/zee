//! K-210/ADR-083 handler'ı: parola özeti, TOTP, e-posta ve görsel küçültme
//! intrinsic'leri. HTTP/adaptör kararları IO trait'inde kalır; burada yalnız
//! değer/`Sonuç` kurulumu ve tanı kimlikleri vardır.

use super::*;

/// Web isteğinde giriş kovası reddi kullanıcı tanısı değildir: `Ç002` iç
/// nöbetçisi rotayı keser, istek döngüsü doğrulamayla aynı 429/503 yanıtını
/// yazar (spec/12 §5, K-365).
fn giris_orani_reddi(hata: &str, satir: usize) -> Option<Tani> {
    let durum = match hata {
        crate::web_guvenligi::GIRIS_ORAN_ASIMI => 429,
        crate::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK => 503,
        _ => return None,
    };
    Some(Tani::yeni("Ç002", durum.to_string(), satir, 1, 1))
}

/// Oran reddi dışındaki üretim hataları C028 tanısıdır.
fn parola_ozeti_hatasi(hata: &str, satir: usize) -> Tani {
    giris_orani_reddi(hata, satir).unwrap_or_else(|| {
        Tani::yeni(
            "C028",
            format!("Parola özeti üretilemedi: {}.", hata),
            satir,
            1,
            1,
        )
    })
}

/// K-451: yanlış kod ve kapalı yetkinlik C028 Sonucu, oran reddi kesmedir.
fn totp_adimi_sonucu(sonuc: Result<i64, String>, satir: usize) -> Result<Deger, Tani> {
    Ok(match sonuc {
        Ok(adim) => Deger::Sonuc {
            basarili: true,
            icerik: Box::new(Deger::TamSayi(adim)),
        },
        Err(hata) => {
            if let Some(ret) = giris_orani_reddi(&hata, satir) {
                return Err(ret);
            }
            Deger::hatali_sonuc("C028", hata, Vec::new())
        }
    })
}

pub(super) fn intrinsic_degerlendir(
    kimlik: &str,
    degerler: &[Deger],
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Deger, Tani> {
    son_tarihi_denetle(io, satir)?;
    match (kimlik, degerler) {
        (PAROLA_OZETI, [parola]) => io
            .parola_ozeti_uret(&metne_sinirli(parola, satir)?)
            .map(Deger::Metin)
            .map_err(|hata| parola_ozeti_hatasi(&hata, satir)),
        (RASTGELE_BAYTLAR, [Deger::TamSayi(adet)]) => rastgele_baytlar(io, *adet, satir),
        (RASTGELE_SIR, [Deger::TamSayi(adet)]) => super::sir::rastgele(io, *adet, satir),
        (TOTP_ANAHTARI, []) => io.totp_anahtari_uret().map(Deger::Metin).map_err(|hata| {
            Tani::yeni(
                "C028",
                format!("TOTP anahtarı üretilemedi: {}.", hata),
                satir,
                1,
                1,
            )
        }),
        (UYGULAMA_PAROLASI, []) => uygulama_parolasi(io, satir),
        (TOTP_DOGRULA, [kod, gizli]) => Ok(Deger::Mantiksal(
            io.totp_dogrula(&metne_sinirli(gizli, satir)?, &metne_sinirli(kod, satir)?),
        )),
        (TOTP_ADIMI, [kod, gizli]) => {
            let (gizli, kod) = (metne_sinirli(gizli, satir)?, metne_sinirli(kod, satir)?);
            totp_adimi_sonucu(io.totp_adimi(&gizli, &kod), satir)
        }
        (EPOSTA_GONDER, [alici, konu, govde]) => {
            let (alici, konu, govde) = (
                metne_sinirli(alici, satir)?,
                metne_sinirli(konu, satir)?,
                metne_sinirli(govde, satir)?,
            );
            let zaman_asimi_ms = eposta_butcesi(io, satir)?;
            let sonuc = io.eposta_gonder(None, &alici, &konu, &govde, zaman_asimi_ms);
            son_tarihi_denetle(io, satir)?;
            Ok(eposta_sonucu(sonuc, |_| {
                crate::posta_ailesi::GONDERIM_HATASI.into()
            }))
        }
        (EPOSTA_GONDER_BAGLANTILI, [alici, konu, govde, baglanti]) => {
            let (baglanti, alici, konu, govde) = (
                metne_sinirli(baglanti, satir)?,
                metne_sinirli(alici, satir)?,
                metne_sinirli(konu, satir)?,
                metne_sinirli(govde, satir)?,
            );
            let zaman_asimi_ms = eposta_butcesi(io, satir)?;
            let sonuc = io.eposta_gonder(Some(&baglanti), &alici, &konu, &govde, zaman_asimi_ms);
            son_tarihi_denetle(io, satir)?;
            Ok(eposta_sonucu(sonuc, |_| {
                crate::posta_ailesi::GONDERIM_HATASI.into()
            }))
        }
        (EPOSTA_MIME_GONDER, [alici, konu, govde, html, yanit, Deger::Liste(ekler), baglanti]) => {
            let ekler: Vec<String> = ekler
                .iter()
                .map(|ek| match ek {
                    Deger::Metin(yol) => Ok(yol.clone()),
                    _ => Err(ic_hata(satir)),
                })
                .collect::<Result<_, _>>()?;
            let baglanti = metne_sinirli(baglanti, satir)?;
            let zaman_asimi_ms = eposta_butcesi(io, satir)?;
            let sonuc = io.eposta_mime_gonder(
                (!baglanti.is_empty()).then_some(baglanti.as_str()),
                &metne_sinirli(alici, satir)?,
                &metne_sinirli(konu, satir)?,
                &metne_sinirli(govde, satir)?,
                &crate::posta_ailesi::MimeGonderim {
                    html: &metne_sinirli(html, satir)?,
                    yanit_adresi: &metne_sinirli(yanit, satir)?,
                    ekler: &ekler,
                    zaman_asimi_ms,
                },
            );
            son_tarihi_denetle(io, satir)?;
            // K-378: yerel ek reddi (sabit önek) ayrı görünür; diğer her hata maskeli.
            Ok(eposta_sonucu(sonuc, |gorunen| {
                if gorunen.starts_with(crate::posta_ailesi::MIME_EK_REDDI_ONEKI) {
                    gorunen.into()
                } else {
                    "MIME e-posta gönderilemedi; sır içeren ayrıntılar gizlendi; otomatik tekrar yok"
                        .into()
                }
            }))
        }
        (GIZLI_SIFRELE, [duz]) => io
            .gizli_sifrele(&metne_sinirli(duz, satir)?)
            .map(Deger::Metin)
            .map_err(|hata| {
                Tani::yeni(
                    "C028",
                    format!("Gizli değer şifrelenemedi: {}.", hata),
                    satir,
                    1,
                    1,
                )
            }),
        (GIZLI_COZ, [sifreli]) => Ok(match io.gizli_coz(&metne_sinirli(sifreli, satir)?) {
            Ok(duz) => Deger::Sonuc {
                basarili: true,
                icerik: Box::new(Deger::Metin(duz)),
            },
            Err(mesaj) => Deger::hatali_sonuc("C028", mesaj, Vec::new()),
        }),
        (GORSEL_KUCULT, [kaynak, hedef, Deger::TamSayi(azami)]) => {
            let sonuc = io.gorsel_kucult(
                &metne_sinirli(kaynak, satir)?,
                &metne_sinirli(hedef, satir)?,
                *azami,
            );
            Ok(match sonuc {
                Ok(deger) => basarili(deger),
                Err(mesaj) => Deger::hatali_sonuc("C013", mesaj, Vec::new()),
            })
        }
        _ => Err(ic_hata(satir)),
    }
}

/// K-232/K-371: düz metin ve ekli SMTP aynı bütçeyi kullanır: 20 sn tavanı
/// ile varsa dış son tarihin kalanının küçüğü (spec/09 iptal noktaları).
fn eposta_butcesi(io: &mut dyn GirdiCikti, satir: usize) -> Result<i64, Tani> {
    let azami = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .eposta()
        .zaman_asimi_ms();
    Ok(son_tarih_kalani(io, satir)?.map_or(azami, |(_, kalan)| kalan.min(azami)))
}

/// E-posta gönderimi `Sonuç` değeri: başarıda 1, hatada C029.
/// K-545: adaptör hatayı sınıflandırdıysa `verisi` `tür`, `aşama` ve kesin
/// retlerde `kod` taşır. Görünen metni `maske` belirler; sunucu metni,
/// adres ve kimlik bilgisi hata değerine girmez.
fn eposta_sonucu(sonuc: Result<i64, String>, maske: impl Fn(&str) -> String) -> Deger {
    match sonuc {
        Ok(deger) => basarili(deger),
        Err(ham) => match crate::posta_ailesi::PostaHatasi::coz(&ham) {
            Some((hata, gorunen)) => {
                let mut veri = vec![
                    ("tür".to_string(), Deger::Metin(hata.tur.into())),
                    ("aşama".to_string(), Deger::Metin(hata.asama.into())),
                ];
                if let Some(kod) = hata.kod {
                    // `verisi` Metin sözlüğüdür (spec/15); kod da Metin taşınır.
                    veri.push(("kod".to_string(), Deger::Metin(kod.to_string())));
                }
                Deger::hatali_sonuc("C029", maske(gorunen), veri)
            }
            None => Deger::hatali_sonuc("C029", maske(&ham), Vec::new()),
        },
    }
}

fn basarili(deger: i64) -> Deger {
    Deger::Sonuc {
        basarili: true,
        icerik: Box::new(Deger::TamSayi(deger)),
    }
}

/// RFC-0047 E (ADR-182 dilim B): `yeni uygulama parolası` sözlüğü.
fn uygulama_parolasi(io: &mut dyn GirdiCikti, satir: usize) -> Result<Deger, Tani> {
    let parola = io.uygulama_parolasi_uret().map_err(|hata| {
        Tani::yeni(
            "C028",
            format!("Uygulama parolası üretilemedi: {}.", hata),
            satir,
            1,
            1,
        )
    })?;
    Ok(Deger::Sozluk(vec![
        ("görünen".into(), Deger::Metin(parola.gorunen)),
        ("önek".into(), Deger::Metin(parola.onek)),
        ("özet".into(), Deger::Metin(parola.ozet)),
    ]))
}

/// K-460: `<n> rastgele bayt`. Boy 1–65 536; üreteç yanıt vermezse zayıf
/// kaynağa düşülmez, çalışma C028 ile durur.
fn rastgele_baytlar(io: &mut dyn GirdiCikti, adet: i64, satir: usize) -> Result<Deger, Tani> {
    let hata = |ileti: String| Tani::yeni("C028", ileti, satir, 1, 1);
    let adet = usize::try_from(adet)
        .ok()
        .filter(|adet| (1..=crate::kripto_ailesi::RASTGELE_BAYT_AZAMI).contains(adet))
        .ok_or_else(|| hata("Rastgele bayt sayısı 1 ile 65536 arasında olmalı.".into()))?;
    let onaltilik = io
        .rastgele_baytlar(adet)
        .map_err(|neden| hata(format!("Rastgele bayt üretilemedi: {neden}.")))?;
    match crate::kodlama::onaltilik_coz(&onaltilik, adet) {
        Ok(baytlar) if baytlar.len() == adet => Ok(Deger::Baytlar(baytlar)),
        _ => Err(hata(
            "Rastgele bayt üretilemedi: adaptör yanıtı bozuk.".into(),
        )),
    }
}
