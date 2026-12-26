//! K-588 (RFC-0055 Dilim A, spec/32): Kayan türlerin denetimi.
//!
//! Kayan hiçbir sayı türüyle örtük karışmaz (T072). Yeni kalıpların bir
//! bölümü bugün başka anlam taşıyan yazımlardır; anlam nesnenin türünden
//! seçilir ve yalnız nesne Kayan ise değişir (ADR-195).

use super::*;
use crate::agac::AritmetikIslec;
use crate::kayan::{Genislik, Kayan, KayanYazimi};

pub(super) fn sayi_mi(tur: &Tur) -> bool {
    tur.sayisal() || matches!(tur, Tur::Kayan(_))
}

/// Aynı kabın içindeki sayı türlerini karşılaştırılabilir kılar.
fn kap_ve_oge(tur: &Tur) -> (u8, Tur) {
    match tur {
        Tur::Liste(oge) => (1, oge.ture()),
        Tur::Secenek(oge) => (2, oge.ture()),
        Tur::Sonuc(oge) => (3, oge.ture()),
        baska => (0, *baska),
    }
}

/// Biri Kayan olan, farklı iki sayı türü T072'dir; başka çift etkilenmez.
pub(super) fn karisimi_reddet(hedef: &Tur, bulunan: &Tur, satir: usize) -> Result<(), Tani> {
    let ((kap, hedef_oge), (bulunan_kap, bulunan_oge)) = (kap_ve_oge(hedef), kap_ve_oge(bulunan));
    let kayan_var = matches!(hedef_oge, Tur::Kayan(_)) || matches!(bulunan_oge, Tur::Kayan(_));
    if kap != bulunan_kap
        || !kayan_var
        || hedef_oge == bulunan_oge
        || !sayi_mi(&hedef_oge)
        || !sayi_mi(&bulunan_oge)
    {
        return Ok(());
    }
    let donusum = match (hedef_oge, bulunan_oge) {
        (Tur::Kayan(Genislik::Iki64), Tur::Kayan(_)) => "değerin genişletilmişi",
        (Tur::Kayan(Genislik::Iki64), _) => "değerin kayan64 yaklaşığı",
        (Tur::Kayan(Genislik::Iki32), _) => "değerin kayan32 yaklaşığı",
        (Tur::Ondalik, _) => "değerin ondalığını almayı dene · değerin kısa ondalığı",
        _ => "değerin tam kısmını almayı dene",
    };
    Err(Tani::yeni(
        "T072",
        format!(
            "{} ile {} karıştırılamaz; Kayan türler örtük dönüşmez.",
            hedef.adi(),
            bulunan.adi()
        ),
        satir,
        1,
        1,
    )
    .onerili(format!(
        "{} değerini açıkça {} türüne çevir: {donusum}",
        bulunan_oge.adi(),
        hedef_oge.adi()
    )))
}

pub(super) fn ciftleri_reddet(hedef: &[Tur], bulunan: &[Tur], satir: usize) -> Result<(), Tani> {
    hedef
        .iter()
        .zip(bulunan)
        .try_for_each(|(hedef, bulunan)| karisimi_reddet(hedef, bulunan, satir))
}

/// Yuvarlanınca sonsuza taşan sabit T073'tür.
pub(super) fn sabit_turu(
    yazim: &KayanYazimi,
    genislik: Genislik,
    satir: usize,
) -> Result<Tur, Tani> {
    if let KayanYazimi::Onluk(metin) = yazim {
        let deger = Kayan::onluktan(metin, genislik)
            .ok_or_else(|| ic_tutarlilik_hatasi("Kayan sabiti okunamadı", satir))?;
        if !deger.sonlu_mu() {
            return Err(Tani::yeni(
                "T073",
                format!("Sabit {} aralığına sığmıyor.", genislik.tur_adi()),
                satir,
                1,
                1,
            )
            .onerili(format!(
                "Sonsuz isteniyorsa açıkça yaz: {0} sonsuz · {0} eksi sonsuz",
                genislik.sabit_sozcugu()
            )));
        }
    }
    Ok(Tur::Kayan(genislik))
}

/// İki işlenen de aynı Kayan türündense sonucun türü. `Kalan` buraya gelmez;
/// denetleyici onu yalnız TamSayıya bırakır (T008).
pub(super) fn aritmetik_turu(
    islec: &AritmetikIslec,
    sol: &Tur,
    sag: &Tur,
    satir: usize,
) -> Result<Option<Tur>, Tani> {
    if matches!(sol, Tur::Kayan(_)) && sol == sag {
        return Ok(Some(*sol));
    }
    if matches!(islec, AritmetikIslec::Kucugu | AritmetikIslec::Buyugu) {
        return Err(Tani::yeni(
            "T008",
            format!(
                "\"küçüğü\" ve \"büyüğü\" aynı türden iki Kayan ister; burada {} ile {} var.",
                sol.adi(),
                sag.adi()
            ),
            satir,
            1,
            1,
        ));
    }
    Ok(None)
}

/// Kayan özelliklerinin sonuç türü. Kayan ile ilgisiz özellikler `None`dır.
pub(super) fn ozellik_turu(
    ozellik: &Ozellik,
    tur: &Tur,
    satir: usize,
) -> Option<Result<Tur, Tani>> {
    let kayan = matches!(tur, Tur::Kayan(_));
    let sonuc = match ozellik {
        Ozellik::JsonMetin if kayan => Some(Tur::Metin),
        Ozellik::KayanEksilisi | Ozellik::KayanMutlak => kayan.then_some(*tur),
        Ozellik::KayanYaklasigi(genislik) => (tur.sayisal()
            || (*genislik == Genislik::Iki32 && *tur == Tur::Kayan(Genislik::Iki64)))
        .then_some(Tur::Kayan(*genislik)),
        Ozellik::KayanGenisletilmisi => {
            (*tur == Tur::Kayan(Genislik::Iki32)).then_some(Tur::Kayan(Genislik::Iki64))
        }
        Ozellik::KayanKisaOndaligi => kayan.then_some(Tur::Ondalik),
        Ozellik::KayanTamKismiDene => kayan.then_some(Tur::Sonuc(VeriTuru::TamSayi)),
        Ozellik::KayanSayiDegilMi | Ozellik::KayanSonluMu | Ozellik::KayanIsaretiEksiMi => {
            kayan.then_some(Tur::Mantiksal)
        }
        _ => return None,
    };
    Some(sonuc.ok_or_else(|| {
        Tani::yeni(
            "T014",
            format!("Bu özellik {} türüne uygulanamaz.", tur.adi()),
            satir,
            1,
            1,
        )
        .onerili(
            "eksilisi, mutlak değeri, işareti, kısa ondalığı ve \"tam kısmını almayı dene\" Kayan \
             ister; genişletilmişi Kayan32 ister; yaklaşığı Ondalık, TamSayı ya da (kayan32 için) \
             Kayan64 ister."
                .into(),
        )
    }))
}

/// Düz eşitlik `x y`: karşılaştırmanın yazılı yüklemi yoktur, kaynağı sağ
/// işlenende biter. `x sayı ya eşit` aynı ağacı kurar ama daha uzundur.
fn yuklemsiz_mi(karsilastirma: &Ifade, sag: &Ifade) -> bool {
    let son = |ifade: &Ifade| {
        ifade
            .kaynak_araligi()
            .map(|a| (a.satir(), a.sutun() + a.uzunluk()))
    };
    son(karsilastirma).is_some() && son(karsilastirma) == son(sag)
}

fn nesne_kayan_mi(
    nesne: &mut Ifade,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> bool {
    // Nesne hatası burada yutulur; olağan denetim aynı hatayı yeniden verir.
    matches!(
        ifade_denetle(nesne, ortam, baglam, satir),
        Ok(Tur::Kayan(_))
    )
}

/// Düz eşitlik biçimindeki sorguysa adı ve özelliği.
fn sorgu(ifade: &Ifade, olumsuz: bool) -> Option<Ozellik> {
    let Ifade::Karsilastirma {
        sag,
        islec: Islec::Esit,
        ..
    } = ifade.turu()
    else {
        return None;
    };
    let Ifade::Degisken { ham, .. } = sag.turu() else {
        return None;
    };
    let ozellik = match (ham.as_str(), olumsuz) {
        ("sayı", true) => Ozellik::KayanSayiDegilMi,
        ("sonluysa" | "sonlu", false) => Ozellik::KayanSonluMu,
        _ => return None,
    };
    yuklemsiz_mi(ifade, sag).then_some(ozellik)
}

/// Bugün başka anlam taşıyan yazımı, yalnız nesnesi Kayan ise spec/32
/// anlamına çevirir. Alt düğümler kutularıyla taşınır; kopyalamak HIR
/// kaydını yetim bırakırdı.
pub(super) fn kayan_okumasina_cevir(
    ifade: &mut Ifade,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<(), Tani> {
    kucuk_buyuge_cevir(ifade, ortam, baglam, satir);
    let Some(ozellik) = okuma_ozelligi(ifade, ortam, baglam, satir)? else {
        return Ok(());
    };
    let nesne = match std::mem::replace(ifade.turu_mut(), Ifade::BosListe) {
        Ifade::AlanErisim { nesne, .. } => nesne,
        Ifade::SozlukDegeri { sozluk, .. } => sozluk,
        Ifade::Karsilastirma { sol, .. } => sol,
        Ifade::Degil(mut ic) => match std::mem::replace(ic.turu_mut(), Ifade::BosListe) {
            Ifade::Karsilastirma { sol, .. } => sol,
            _ => return Err(ic_tutarlilik_hatasi("Kayan sorgusu kayboldu", satir)),
        },
        _ => return Err(ic_tutarlilik_hatasi("Kayan kalıbı kayboldu", satir)),
    };
    *ifade.turu_mut() = Ifade::Ozellik { nesne, ozellik };
    Ok(())
}

/// Sol işlenen Kayan ise sorgu okunur. Sorgu sözcüğü aynı zamanda görünür bir
/// Kayan değişkense iki okuma da geçerlidir ve biri seçilmez (A002).
fn sorguya_cevrilir(
    karsilastirma: &mut Ifade,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<bool, Tani> {
    let Ifade::Karsilastirma { sol, sag, .. } = karsilastirma.turu_mut() else {
        return Ok(false);
    };
    if !nesne_kayan_mi(sol, ortam, baglam, satir) {
        return Ok(false);
    }
    let Ifade::Degisken {
        ham,
        satir,
        sutun,
        uzunluk,
        ..
    } = sag.turu()
    else {
        return Ok(false);
    };
    // Ad burada bağlanmaz: çevrilen ifadede bu düğüm kalmaz.
    let Ok((ad, _)) = sembol_cozumle(ham, ortam, *satir, *sutun, *uzunluk) else {
        return Ok(true);
    };
    if !matches!(ortam.get(&ad), Some(Tur::Kayan(_))) {
        return Ok(true);
    }
    Err(Tani::yeni(
        "A002",
        format!(
            "\"{ham}\" burada hem \"{ad}\" değişkeni hem Kayan sorgusu olarak okunabilir. \
             Hangisini kastettiğin belirsiz."
        ),
        *satir,
        *sutun,
        *uzunluk,
    )
    .onerili(format!(
        "\"{ad}\" değişkenini yeniden adlandır; belirsizlik dilde hata sayılır."
    )))
}

/// `yakın kayan 3,14 olsun` alan ataması olarak ayrışır. Nesne görünür bir
/// yapı değilse cümle değer tanımıdır.
pub(super) fn alan_atamasini_coz(cumle: &mut Cumle, ortam: &SembolTablosu) {
    let Cumle::AlanAta {
        nesne,
        kayan_okumasi,
        satir,
        ..
    } = cumle
    else {
        return;
    };
    let Some(deger) = kayan_okumasi.take() else {
        return;
    };
    let Ifade::Degisken {
        ham,
        sutun,
        uzunluk,
        ..
    } = nesne.turu()
    else {
        return;
    };
    let yapi = sembol_cozumle(ham, ortam, *satir, *sutun, *uzunluk)
        .is_ok_and(|(ad, _)| matches!(ortam.get(&ad), Some(Tur::Yapi(_))));
    if !yapi {
        *cumle = Cumle::Olsun {
            ad: ham.clone(),
            deger: *deger,
            satir: *satir,
            sutun: *sutun,
            uzunluk: *uzunluk,
        };
    }
}

/// `x in ondalığını almayı dene`: Metin okunur ya da Kayan kesin açılır.
pub(super) fn ondaligi_dene_turu(tur: &Tur, satir: usize) -> Result<Tur, Tani> {
    // K-588: Kayan değerin kesin onluk açılımı aynı yazımla alınır.
    if *tur != Tur::Metin && !matches!(tur, Tur::Kayan(_)) {
        return Err(Tani::yeni(
            "T009",
            format!(
                "\"almayı dene\" kalıbı Metin ister; burada {} var.",
                tur.adi()
            ),
            satir,
            1,
            1,
        ));
    }
    Ok(Tur::Sonuc(VeriTuru::Ondalik))
}

/// Değerle arama Kayan listede açılmadı; `sayı değil` hiçbir öğeyle
/// eşleşmez ve silme sessizce boşa giderdi.
pub(super) fn degerle_silmeyi_reddet(kap: &Tur, satir: usize) -> Result<(), Tani> {
    let Tur::Liste(oge @ VeriTuru::Kayan(_)) = kap else {
        return Ok(());
    };
    Err(Tani::yeni(
        "T011",
        format!("{} listesinden değerle silme yapılamaz.", oge.adi()),
        satir,
        1,
        1,
    )
    .onerili("Kalacak öğeleri yeni bir listeye ekle.".into()))
}

/// `x i y ye böl`: iki TamSayı tam bölünür, Ondalık karışımı Ondalık verir;
/// Kayan yalnız kendi türüyle bölünür.
pub(super) fn bolum_turu(pay: Tur, payda: Tur, satir: usize) -> Result<Tur, Tani> {
    karisimi_reddet(&pay, &payda, satir)?;
    if matches!(pay, Tur::Kayan(_)) && pay == payda {
        return Ok(pay);
    }
    for tur in [pay, payda] {
        if !tur.sayisal() {
            return Err(Tani::yeni(
                "T008",
                format!("Bölme sayılar arasında yapılır; burada {} var.", tur.adi()),
                satir,
                1,
                1,
            ));
        }
    }
    Ok(if pay == Tur::Ondalik { pay } else { payda })
}

/// Bugünkü okuması olan yazımın Kayan karşılığı; nesne Kayan değilse `None`.
fn okuma_ozelligi(
    ifade: &mut Ifade,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<Option<Ozellik>, Tani> {
    match ifade.turu_mut() {
        Ifade::AlanErisim { nesne, alan } => {
            let ozellik = match alan.as_str() {
                "eksilisi" => Ozellik::KayanEksilisi,
                "genişletilmişi" => Ozellik::KayanGenisletilmisi,
                _ => return Ok(None),
            };
            Ok(nesne_kayan_mi(nesne, ortam, baglam, satir).then_some(ozellik))
        }
        Ifade::SozlukDegeri { sozluk, anahtar } => {
            let mutlak = matches!(anahtar.turu(), Ifade::Degisken { ham, .. } if ham == "mutlak");
            Ok((mutlak && nesne_kayan_mi(sozluk, ortam, baglam, satir))
                .then_some(Ozellik::KayanMutlak))
        }
        Ifade::Degil(ic) => sorgu_ozelligi(ic, true, ortam, baglam, satir),
        Ifade::Karsilastirma { .. } => sorgu_ozelligi(ifade, false, ortam, baglam, satir),
        _ => Ok(None),
    }
}

fn sorgu_ozelligi(
    ifade: &mut Ifade,
    olumsuz: bool,
    ortam: &SembolTablosu,
    baglam: &mut Baglam,
    satir: usize,
) -> Result<Option<Ozellik>, Tani> {
    let Some(ozellik) = sorgu(ifade, olumsuz) else {
        return Ok(None);
    };
    Ok(sorguya_cevrilir(ifade, ortam, baglam, satir)?.then_some(ozellik))
}

/// `a ile bedelin küçüğü`: nesne Kayan ise metin birleşimi değil aritmetiktir.
fn kucuk_buyuge_cevir(ifade: &mut Ifade, ortam: &SembolTablosu, baglam: &mut Baglam, satir: usize) {
    let Ifade::Birlestir(parcalar) = ifade.turu_mut() else {
        return;
    };
    let [_, son] = parcalar.as_mut_slice() else {
        return;
    };
    let Ifade::AlanErisim { nesne, alan } = son.turu_mut() else {
        return;
    };
    let islec = match alan.as_str() {
        "küçüğü" => AritmetikIslec::Kucugu,
        "büyüğü" => AritmetikIslec::Buyugu,
        _ => return,
    };
    if !nesne_kayan_mi(nesne, ortam, baglam, satir) {
        return;
    }
    let sag = std::mem::replace(nesne, Box::new(Ifade::BosListe));
    let sol = Box::new(parcalar.swap_remove(0));
    *ifade.turu_mut() = Ifade::Aritmetik { islec, sol, sag };
}

pub(super) fn donusu_reddet(
    beklenen: Option<Tur>,
    donus: Option<Tur>,
    satir: usize,
) -> Result<(), Tani> {
    match (beklenen, donus) {
        (Some(beklenen), Some(donus)) => karisimi_reddet(&beklenen, &donus, satir),
        _ => Ok(()),
    }
}
