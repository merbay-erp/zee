use super::*;

/// Gelen TamSayının genişleyeceği parametre türünün açık imzadaki yazımı.
fn ondalik_yazimi(tur: &Tur) -> Option<&'static str> {
    match tur {
        Tur::Ondalik => Some("Ondalık"),
        Tur::Liste(VeriTuru::Ondalik) => Some("Ondalık listesi"),
        Tur::Sozluk(SozlukDegerTuru::Ondalik) => Some("Ondalık sözlüğü"),
        Tur::Secenek(VeriTuru::Ondalik) => Some("Ondalık seçeneği"),
        Tur::Sonuc(VeriTuru::Ondalik) => Some("Ondalık sonucu"),
        _ => None,
    }
}

fn cagri_turu_uyumlu(parametre: &Tur, arguman: &Tur) -> bool {
    parametre == arguman
        || matches!((parametre, arguman), (Tur::Ondalik, Tur::TamSayi))
        || matches!(
            (parametre, arguman),
            (Tur::Liste(VeriTuru::Ondalik), Tur::Liste(VeriTuru::TamSayi))
        )
        || matches!(
            (parametre, arguman),
            (
                Tur::Sozluk(SozlukDegerTuru::Ondalik),
                Tur::Sozluk(SozlukDegerTuru::TamSayi)
            )
        )
        || matches!(
            (parametre, arguman),
            (
                Tur::Secenek(VeriTuru::Ondalik),
                Tur::Secenek(VeriTuru::TamSayi)
            )
        )
        || matches!(
            (parametre, arguman),
            (Tur::Sonuc(VeriTuru::Ondalik), Tur::Sonuc(VeriTuru::TamSayi))
        )
}

/// İşlem çağrısını denetler. Yerel çıkarımlı gövde, keşif geçişinin
/// bütün çağrılardan birleştirdiği nihai argüman türleriyle denetlenir.
///
/// ÖZYİNELEME (v0.2): denetimi süren bir işlem kendini (ya da karşılıklı
/// olarak birbirini) çağırabilir. Özyinelemeli çağrının türü, o ana dek
/// görülen dönüş dallarından çıkarılır — bu yüzden TEMEL DURUM ÖNCE yazılır
/// (T035): hem tür çıkarımı hem sonsuz döngüye karşı pedagojik korkuluk.
pub(super) fn cagri_denetle(
    ad: &str,
    arg_turleri: &[Tur],
    baglam: &mut Baglam,
    satir: usize,
) -> Result<Option<Tur>, Tani> {
    let islem_kimligi = baglam.islem_kimligi(ad).ok_or_else(|| {
        Tani::yeni(
            "T016",
            format!(
                "\"{}\" işleminin semantic kimliği bulunamadı — derleyici iç hatası olabilir, bildir.",
                ad
            ),
            satir,
            1,
            1,
        )
    })?;

    // K-121/B-007: keşif geçişinin bütün çağrılardan birleştirdiği
    // parametreler, asıl AST/HIR geçişinde gövde ilk kez denetlenirken kullanılır.
    let onceden_cikarilan_turler = baglam
        .imzalar
        .get(&islem_kimligi)
        .filter(|imza| !imza.govde_dogrulandi)
        .map(|imza| imza.parametre_turleri.clone());
    if onceden_cikarilan_turler.is_some() {
        baglam.imzalar.remove(&islem_kimligi);
    }

    if let Some(imza) = baglam.imzalar.get(&islem_kimligi) {
        if imza.parametre_turleri.len() != arg_turleri.len() {
            return Err(Tani::yeni(
                "T015",
                format!(
                    "\"{}\" {} parametre bekler, {} argüman verildi.",
                    ad,
                    imza.parametre_turleri.len(),
                    arg_turleri.len()
                ),
                satir,
                1,
                1,
            ));
        }
        // K-067: çağrıda genişleme — TamSayı argüman Ondalık parametreye,
        // Liste<TamSayı> argüman Liste<Ondalık> parametreye uyar (skaler
        // genişleme kuralının doğal uzantısı; ters yön yine bilinçli değil).
        let uyumlu = imza
            .parametre_turleri
            .iter()
            .zip(arg_turleri.iter())
            .all(|(param, arg)| cagri_turu_uyumlu(param, arg));
        if !uyumlu {
            // Keşif geçişinde birleşim sıra-bağımsızdır: sayısal skaler
            // ve kapsayıcıların dar/geniş çiftleri tek en geniş tipe ulaşır.
            let birlesik_turler = imza
                .parametre_turleri
                .iter()
                .zip(arg_turleri.iter())
                .map(|(param, arg)| cagri_turlerini_birlestir(param, arg))
                .collect::<Option<Vec<_>>>();
            let ozyinelemede = baglam
                .denetim_yigini
                .iter()
                .any(|kayit| kayit.kimlik == islem_kimligi);
            if let Some(birlesik_turler) = birlesik_turler
                .filter(|turler| *turler != imza.parametre_turleri && !ozyinelemede && !imza.acik)
            {
                baglam.imzalar.remove(&islem_kimligi);
                return cagri_denetle(ad, &birlesik_turler, baglam, satir);
            }
            return Err(Tani::yeni(
                "T017",
                format!(
                    "\"{}\" çağrısındaki argüman türleri işlemin imzasına uymuyor.",
                    ad
                ),
                satir,
                1,
                1,
            ));
        }
        return Ok(imza.donus);
    }

    // Özyinelemeli (ya da karşılıklı özyinelemeli) çağrı: denetim yığınında.
    if let Some(indeks) = baglam
        .denetim_yigini
        .iter()
        .position(|kayit| kayit.kimlik == islem_kimligi)
    {
        if baglam.denetim_yigini[indeks].parametre_turleri != arg_turleri {
            return Err(Tani::yeni(
                "T017",
                format!(
                    "\"{}\" özyinelemeli çağrısındaki argüman türleri ilk çağrıyla uyuşmuyor.",
                    ad
                ),
                satir,
                1,
                1,
            ));
        }
        let tahmin = donusleri_birlestir(ad, &baglam.denetim_yigini[indeks].donusler, satir)?;
        let tahmin = match tahmin {
            Some(tur) => tur,
            None => {
                return Err(Tani::yeni(
                    "T035",
                    format!(
                        "\"{}\" özyinelemeli çağrıdan ÖNCE en az bir dalda değer döndürmeli.",
                        ad
                    ),
                    satir,
                    1,
                    1,
                )
                .onerili(
                    "Temel durumu üste yaz: önce \"n 1 e eşitse\" gibi bir dalda döndür, \
                     sonra özyinelemeli adım. Bu, sonsuz döngüye karşı da ilk korkuluktur."
                        .into(),
                ));
            }
        };
        let kayit = &mut baglam.denetim_yigini[indeks];
        match kayit.verilen_ozyineleme {
            None => kayit.verilen_ozyineleme = Some(tahmin),
            Some(onceki) if onceki != tahmin => {
                return Err(Tani::yeni(
                    "T018",
                    format!(
                        "\"{}\" özyinelemeli kullanımları farklı türlere çıkıyor.",
                        ad
                    ),
                    satir,
                    1,
                    1,
                ));
            }
            _ => {}
        }
        return Ok(Some(tahmin));
    }

    let mut islem = baglam.islemler.remove(ad).ok_or_else(|| {
        Tani::yeni(
            "T016",
            format!(
                "\"{}\" işleminin kaydı bulunamadı — derleyici iç hatası olabilir, bildir.",
                ad
            ),
            satir,
            1,
            1,
        )
    })?;
    // Birimden gelen işlemin sözleşme ve gövde tanıları o birimin kökenini
    // taşır; ana kaynağın satırıyla karıştırılmaz (K-164/ADR-072).
    let islem_kokeni = islem.koken.clone();
    let kokenle = |tani: Tani| match &islem_kokeni {
        Some(koken) => tani.kokenle(koken),
        None => tani,
    };

    if islem.parametreler.len() != arg_turleri.len() {
        let beklenen = islem.parametreler.len();
        baglam.islemler.insert(ad.to_string(), islem);
        return Err(Tani::yeni(
            "T015",
            format!(
                "\"{}\" {} parametre bekler, {} argüman verildi.",
                ad,
                beklenen,
                arg_turleri.len()
            ),
            satir,
            1,
            1,
        ));
    }

    let acik_turler = match acik_parametre_turleri(&islem, baglam) {
        Ok(turler) => turler,
        Err(tani) => {
            baglam.islemler.insert(ad.to_string(), islem);
            return Err(kokenle(tani));
        }
    };
    let bildirilmis_donus = match bildirilmis_donus_turu(&islem, baglam) {
        Ok(donus) => donus,
        Err(tani) => {
            baglam.islemler.insert(ad.to_string(), islem);
            return Err(kokenle(tani));
        }
    };
    let donus_bildirim_satiri = islem.donus_satiri.unwrap_or(satir);
    let acik = acik_turler.is_some();
    let denetim_turleri = acik_turler
        .unwrap_or_else(|| onceden_cikarilan_turler.unwrap_or_else(|| arg_turleri.to_vec()));
    if !denetim_turleri
        .iter()
        .zip(arg_turleri.iter())
        .all(|(parametre, arguman)| cagri_turu_uyumlu(parametre, arguman))
    {
        let beklenen = denetim_turleri
            .iter()
            .map(Tur::adi)
            .collect::<Vec<_>>()
            .join(", ");
        let bulunan = arg_turleri
            .iter()
            .map(Tur::adi)
            .collect::<Vec<_>>()
            .join(", ");
        baglam.islemler.insert(ad.to_string(), islem);
        return Err(Tani::yeni(
            "T017",
            format!(
                "\"{}\" çağrısı açık işlem imzasına uymuyor: beklenen {}, bulunan {}.",
                ad, beklenen, bulunan
            ),
            satir,
            1,
            1,
        ));
    }

    let mut islem_ortami = SembolTablosu::yeni(baglam.islem_kapsami(islem_kimligi));
    for (param, tur) in islem.parametreler.iter().zip(denetim_turleri.iter()) {
        let kimlik = islem_ortami.insert(param.ad.clone(), *tur);
        islem_ortami.parametre_isaretle(&param.ad);
        let kaynak_araligi = crate::hir::HirKaynakAraligi::satir(param.satir)
            .ok_or_else(|| hir_kaynak_hatasi(param.satir))?;
        baglam.hir_sembol_adi_ekle(kimlik, param.ad.clone());
        baglam.hir_sembol_yazimi_ekle(kimlik, kaynak_araligi);
    }

    baglam.denetim_yigini.push(ImzaKaydi {
        kimlik: islem_kimligi,
        parametre_turleri: denetim_turleri.clone(),
        donusler: Vec::new(),
        verilen_ozyineleme: None,
    });
    let denetim = ayri_akista(baglam, |baglam| {
        blok_denetle(&mut islem.govde, &mut islem_ortami, baglam)
    })
    .map_err(kokenle);
    let kayit = baglam.denetim_yigini.pop().ok_or_else(|| {
        ic_tutarlilik_hatasi(
            format!("\"{}\" işleminin denetim kaydı kayboldu", ad),
            satir,
        )
    })?;
    // Gövde her durumda kayda geri konur; hata olsa bile kayıt tutarlı kalır.
    if denetim.is_ok() && kayit.donusler.contains(&Tur::HataDonusu) {
        donusleri_sarmala(&mut islem.govde);
    }
    let kesin_sonlanir = blok_kesin_sonlanir(&islem.govde);
    if !acik {
        for (parametre, tur) in islem.parametreler.iter_mut().zip(&denetim_turleri) {
            parametre.cikarilan_yazim = ondalik_yazimi(tur);
        }
    }
    baglam.islemler.insert(ad.to_string(), islem);
    denetim?;

    let donus = donusleri_birlestir(ad, &kayit.donusler, satir)?;

    if let Some(beklenen) = bildirilmis_donus {
        if donus != beklenen {
            let beklenen_adi = beklenen
                .map(|tur| tur.adi())
                .unwrap_or_else(|| "değer döndürmez".into());
            let bulunan_adi = donus
                .map(|tur| tur.adi())
                .unwrap_or_else(|| "değer döndürmez".into());
            return Err(Tani::yeni(
                "T041",
                format!(
                    "\"{}\" işlemi {} döndüreceğini bildiriyor; gövde {} üretiyor.",
                    ad, beklenen_adi, bulunan_adi
                ),
                donus_bildirim_satiri,
                1,
                1,
            )
            .onerili("Dönüş bildirimini ve bütün `döndür` dallarını aynı türde buluştur.".into()));
        }
        if beklenen.is_some() && !kesin_sonlanir {
            return Err(Tani::yeni(
                "T042",
                format!(
                    "\"{}\" işleminin bazı yolları değer döndürmeden bitebilir.",
                    ad
                ),
                donus_bildirim_satiri,
                1,
                1,
            )
            .onerili(
                "Her koşul/eşleştirme yolunda değer döndür veya en sona ortak bir `döndür` ekle."
                    .into(),
            ));
        }
    }

    // Özyinelemeli kullanıma verilen tür, son birleşimle çelişmemeli
    // (örn. temel durum TamSayı verip sonradan "yok döndür" eklemek).
    if let Some(verilen) = kayit.verilen_ozyineleme {
        if donus != Some(verilen) {
            return Err(Tani::yeni(
                "T018",
                format!(
                    "\"{}\" işleminde özyinelemeli kullanım {} sayılmıştı ama dönüş birleşimi {} çıktı.",
                    ad,
                    verilen.adi(),
                    donus.map(|d| d.adi()).unwrap_or_else(|| "dönüşsüz".into())
                ),
                satir,
                1,
                1,
            )
            .onerili(
                "yok/hatasını döndür dallarını özyinelemeli adımdan ÖNCE, temel durumla \
                 birlikte en üste yaz."
                    .into(),
            ));
        }
    }

    baglam.imzalar.insert(
        islem_kimligi,
        Imza {
            parametre_turleri: denetim_turleri,
            donus,
            govde_dogrulandi: true,
            acik,
        },
    );
    Ok(donus)
}
