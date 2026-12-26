//! K-405 makine uç noktası denetimi (T060/T061/T062, ADR-179).
//!
//! Makine ucu CSRF/Origin kapısından muaftır; bunun bedeli rotanın tarayıcı
//! kimliğine hiç ulaşamamasıdır. Oturum/CSRF/çerez yüzeyi önbelleklenebilir
//! rotayla (K-335) aynı izle, çağrılan işlemler dahil derlemede reddedilir.

use super::onbellek::{onbellekli_rotayi_denetle, OnbellekIzi};
use super::Bilgi;
use crate::agac::{Cumle, HttpYontemi, Ifade, IslemTuru, Program, RotaErisimi, RotaKipi};
use crate::tani::Tani;
use std::collections::HashMap;

fn makine_mi(govde: &[Cumle]) -> Option<(usize, RotaKipi)> {
    match govde.first() {
        Some(Cumle::RotaPolitikasi { kip, satir, .. }) if kip.makine_mi() => Some((*satir, *kip)),
        _ => None,
    }
}

fn ham_govde_tanisi(satir: usize) -> Tani {
    Tani::yeni(
        "T062",
        "`isteğin ham gövdesi` yalnız makine uç noktası rotasının kendi gövdesinde okunur.".into(),
        satir,
        1,
        1,
    )
    .onerili(
        "Gövdeyi rotada `gövde isteğin ham gövdesi olsun` ile al ve işleme argüman olarak geçir; rotanın ilk satırı `herkese açık makine uç noktası` olmalı."
            .into(),
    )
}

/// Rota başına K-335 önbellek (T056/T057) ve K-405 makine (T060/T061/T062)
/// kip denetimi; `rota` bir `IstekGeldiginde` cümlesidir.
pub(super) fn ozel_kipleri_denetle(
    rota: &Cumle,
    yontem: HttpYontemi,
    dogrudan: &OnbellekIzi,
    toplam: &OnbellekIzi,
) -> Result<(), Tani> {
    let Cumle::IstekGeldiginde {
        yol, onekli, govde, ..
    } = rota
    else {
        return Ok(());
    };
    uygulama_parolasi_yerini_denetle(yontem, govde, toplam)?;
    onbellekli_rotayi_denetle(yontem, govde, dogrudan, toplam)?;
    let Some((satir, kip)) = makine_mi(govde) else {
        // RFC-0047 (ADR-182 dilim D): DAV rotası da ham gövde okur.
        return match dogrudan.ham_govde() {
            Some(satir) if !super::dav::dav_rotasi(govde) => Err(ham_govde_tanisi(satir)),
            _ => Ok(()),
        };
    };
    let bicim = if yontem != HttpYontemi::Post {
        Some(format!(
            "{} rotası makine uç noktası olamaz; makine ucu yalnız POST rotasıdır.",
            yontem.yazimi()
        ))
    } else if *onekli || !matches!(yol.turu(), Ifade::MetinSabiti(_)) {
        Some("Makine uç noktasının yolu sabit, öneksiz bir metin olmalı.".to_string())
    } else {
        None
    };
    if let Some(mesaj) = bicim {
        return Err(Tani::yeni("T060", mesaj, satir, 1, 1).onerili(
            "Makine ucunu `POST \"/tam/yol\" isteği gelince` biçiminde sabit yollu ayrı bir rota yap."
                .into(),
        ));
    }
    // K-449: anahtarlı uçta `oturum` yalnız Bearer kararından dolar ve okunur.
    let dokunus = match kip {
        RotaKipi::MakineAnahtarli => OnbellekIzi::anahtarli_dokunus(dogrudan, toplam),
        _ => OnbellekIzi::oturum_dokunusu(dogrudan, toplam),
    };
    if let Some(dokunus) = dokunus {
        return Err(Tani::yeni(
            "T061",
            "Makine uç noktası oturum, CSRF belirteci ya da çerez kullanıyor; CSRF'siz rota tarayıcı kimliğine ulaşamaz."
                .into(),
            dokunus,
            1,
            1,
        )
        .onerili(
            "Oturuma bağlı işi ayrı, CSRF korumalı bir rotaya taşı; makine ucu yalnız isteğin kendisiyle çalışır."
                .into(),
        ));
    }
    Ok(())
}

fn cozucu_tanisi(mesaj: String, satir: usize) -> Tani {
    Tani::yeni("T070", mesaj, satir, 1, 1).onerili(
        "proje.dil içinde `makine_anahtarı_çözücüsü \"anahtar_coz\" olsun` yaz; işlem `özeti Metin olarak al` parametreli, salt okuma olmalı ve `özet`, `kimlik` Metin alanlı sözlük (kayıt yoksa boş sözlük) döndürmeli."
            .into(),
    )
}

/// K-449 (RFC-0049 C) proje kipi: `makine anahtarı gerekli` rotası varsa
/// çözücü bildirilmiş olmalı; çözücü tek parametreli, değer döndüren, salt
/// okuma bir `işlem`dir (T070).
pub(in crate::cozumleyici) fn anahtar_cozucusunu_denetle(
    program: &Program,
    cozucu: Option<&str>,
) -> Result<(), Tani> {
    let rota_satiri = program.cumleler.iter().find_map(|cumle| match cumle {
        Cumle::IstekGeldiginde { govde, .. } => makine_mi(govde)
            .filter(|(_, kip)| *kip == RotaKipi::MakineAnahtarli)
            .map(|(satir, _)| satir),
        _ => None,
    });
    let Some(ad) = cozucu else {
        return rota_satiri.map_or(Ok(()), |satir| {
            Err(cozucu_tanisi(
                "`makine anahtarı gerekli` rotası var ama proje `makine_anahtarı_çözücüsü` bildirmiyor.".into(),
                satir,
            ))
        });
    };
    let Some(islem) = program.islemler.get(ad) else {
        return Err(cozucu_tanisi(
            format!("Anahtar çözücü \"{ad}\" programda tanımlı bir işlem değil."),
            rota_satiri.unwrap_or(1),
        ));
    };
    let bicimli = islem.tur == IslemTuru::Islem
        && islem.parametreler.len() == 1
        && islem.donus_turu_yazimi.as_deref() != Some("DeğerDöndürmez");
    let dogrudan = islem_bilgileri(program, super::blok_bilgisi)?;
    let salt_okuma = super::etkileri_yay(&dogrudan)
        .get(ad)
        .is_none_or(|etki| !(etki.durum_yazma || etki.web || etki.geri_alinamaz));
    if bicimli && salt_okuma {
        return Ok(());
    }
    Err(cozucu_tanisi(
        format!("Anahtar çözücü \"{ad}\" tek parametreli, değer döndüren, salt okuma bir `işlem` olmalı."),
        islem.satir,
    ))
}

/// RFC-0047 E (ADR-182): `yeni uygulama parolası` yalnız oturumlu ya da
/// yetkili, durum değiştiren (CSRF korumalı) rotada — gövdesinde ya da
/// geçişli çağırdığı işlemde — üretilir (T063). Rota dışı kod (CLI) serbesttir.
fn uygulama_parolasi_yerini_denetle(
    yontem: HttpYontemi,
    govde: &[Cumle],
    toplam: &OnbellekIzi,
) -> Result<(), Tani> {
    let Some(satir) = toplam.uygulama_parolasi else {
        return Ok(());
    };
    let herkese_acik = !matches!(
        govde.first(),
        Some(Cumle::RotaPolitikasi {
            erisim: RotaErisimi::Oturumlu | RotaErisimi::Rol(_),
            ..
        })
    );
    if !herkese_acik && !yontem.guvenli() {
        return Ok(());
    }
    Err(Tani::yeni(
        "T063",
        format!(
            "`yeni uygulama parolası` {} rotasında üretilemez; parola yalnız oturumlu, durum değiştiren rotada üretilir.",
            if herkese_acik { "herkese açık" } else { yontem.yazimi() }
        ),
        satir,
        1,
        1,
    )
    .onerili(
        "Parolayı `\"kullanıcı\" yetkisi gerekli` ile başlayan bir POST rotasında üret (CSRF korumalı form); GET, herkese açık ve makine ucu rotası üretemez."
            .into(),
    ))
}

/// İşlemlerin doğrudan etki bilgisi. İşlem/eylem gövdeleri, rota dışı üst
/// düzey cümleler ve `test` blokları `isteğin ham gövdesi` okuyamaz (T062).
pub(super) fn islem_bilgileri(
    program: &Program,
    blok_bilgisi: fn(&[Cumle]) -> Bilgi,
) -> Result<HashMap<String, Bilgi>, Tani> {
    let dogrudan = program
        .islemler
        .iter()
        .map(|(ad, islem)| (ad.clone(), blok_bilgisi(&islem.govde)))
        .collect::<HashMap<_, _>>();
    let mut adlar = dogrudan.keys().collect::<Vec<_>>();
    adlar.sort();
    let islemde = adlar
        .into_iter()
        .find_map(|ad| dogrudan[ad].onbellek.ham_govde());
    let rota_disi = program
        .cumleler
        .iter()
        .filter(|cumle| !matches!(cumle, Cumle::IstekGeldiginde { .. }))
        .cloned()
        .collect::<Vec<_>>();
    let rota_disi = blok_bilgisi(&rota_disi).onbellek;
    let testte = || {
        let mut izler = program.testler.iter().map(|test| blok_bilgisi(&test.govde));
        izler.find_map(|bilgi| bilgi.onbellek.ham_govde())
    };
    match islemde.or_else(|| rota_disi.ham_govde()).or_else(testte) {
        Some(satir) => Err(ham_govde_tanisi(satir)),
        None => {
            let izler = dogrudan.values().map(|bilgi| &bilgi.onbellek);
            super::dav::rota_disi_izleri_denetle(izler.chain([&rota_disi]))?;
            Ok(dogrudan)
        }
    }
}
