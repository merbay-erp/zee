use super::*;

pub(super) fn oturum_yonetimini_degerlendir(
    kimlik: &str,
    degerler: &[Deger],
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Deger, Tani> {
    let [Deger::Metin(arguman)] = degerler else {
        return Err(ic_hata(satir));
    };
    son_tarihi_denetle(io, satir)?;
    let sonuc = if kimlik == WEB_OTURUMLARINI_LISTELE {
        io.kullanici_oturumlarini_listele(arguman).map(|satirlar| {
            Deger::Liste(
                satirlar
                    .into_iter()
                    .map(|satir| {
                        Deger::Sozluk(
                            satir
                                .into_iter()
                                .map(|(ad, deger)| (ad, Deger::Metin(deger)))
                                .collect(),
                        )
                    })
                    .collect(),
            )
        })
    } else {
        use crate::web_guvenligi::OturumIptali;
        let hedef = match kimlik {
            WEB_OTURUMLARINI_IPTAL_ET => OturumIptali::Kullanici(arguman),
            WEB_OTURUMUNU_IPTAL_ET => OturumIptali::Kimlik(arguman),
            _ => return Err(ic_hata(satir)),
        };
        io.oturum_iptal_et(hedef).map(Deger::TamSayi)
    };
    Ok(match sonuc {
        Ok(deger) => Deger::Sonuc {
            basarili: true,
            icerik: Box::new(deger),
        },
        Err(mesaj) => Deger::hatali_sonuc("C022", mesaj, Vec::new()),
    })
}

/// K-370: rota içindeki `csrf belirteci` ve `oturuma al` hatası. Oturum
/// deposunun yeni kaydı reddetmesi (kapasite, depo IO, kilit) kullanıcı/program
/// hatası değil kaynak durumudur: `Ç003` iç nöbetçisi istek döngüsünde commit
/// yoluyla aynı 503 yanıtına çevrilir. Web isteği dışında C022 kalır.
pub(in crate::yorumlayici) fn web_oturumu_tanisi(baslik: &str, hata: &str, satir: usize) -> Tani {
    match hata.strip_prefix(crate::web_guvenligi::OTURUM_DEPOSU_REDDI_ONEKI) {
        Some(neden) => Tani::yeni("Ç003", format!("{baslik}: {neden}."), satir, 1, 1),
        None => Tani::yeni("C022", format!("{baslik}: {hata}."), satir, 1, 1),
    }
}
