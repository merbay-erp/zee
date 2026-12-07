//! Değişken okuması ile sözlük değeri/üyelik okuması. Kaynak düz bir
//! değişkense değer ortamdan ödünç alınır; yalnız seçilen öğe kopyalanır
//! (spec/17 değer semantiği). Anlam, tanı kodu ve değerlendirme sırası aynıdır.

use super::*;
use std::borrow::Cow;

/// Değişkenin değeri. Etkin zarf canlı değerleri saymışsa ödünç verilir
/// (saklı değer zaten zarfta tüketilmiştir); aksi hâlde eski yol birebir
/// korunur: kopya alınır ve C024 için yeniden ölçülür.
pub(super) fn degisken_degeri<'o>(
    ifade: &Ifade,
    cozulmus: Option<&str>,
    ham: &str,
    ortam: &'o HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    satir: usize,
) -> Result<Cow<'o, Deger>, Tani> {
    let ad = program
        .sembol_adi(ifade, cozulmus)
        .ok_or_else(|| ic_hata(satir))?;
    let deger = ortam.get(&ad).ok_or_else(|| {
        Tani::yeni(
            "C001",
            format!("\"{}\" için değer bulunamadı.", ham),
            satir,
            1,
            1,
        )
    })?;
    if canli_degerler_sayili() {
        return Ok(Cow::Borrowed(deger));
    }
    let kopya = deger.clone();
    deger_sinirini_denetle(&kopya, satir)?;
    Ok(Cow::Owned(kopya))
}

/// Kap ifadesi: düz değişken ödünç alınır, diğer ifadeler değerlendirilir.
async fn kap_degeri<'o>(
    kap: &Ifade,
    ortam: &'o HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<Cow<'o, Deger>, Tani> {
    match kap.turu() {
        Ifade::Degisken { cozulmus, ham, .. } => {
            degisken_degeri(kap, cozulmus.as_deref(), ham, ortam, program, satir)
        }
        _ => Ok(Cow::Owned(
            degerlendir_async(kap, ortam, program, io, derinlik, satir).await?,
        )),
    }
}

/// `X'in "k" değeri`: yalnız bulunan öğe kopyalanır.
#[allow(clippy::too_many_arguments)]
pub(super) async fn deger(
    sozluk: &Ifade,
    anahtar: &Ifade,
    ortam: &HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<Deger, Tani> {
    let kap = kap_degeri(sozluk, ortam, program, io, derinlik, satir).await?;
    let Deger::Sozluk(girdiler) = kap.as_ref() else {
        return Err(ic_hata(satir));
    };
    let anahtar = match degerlendir_async(anahtar, ortam, program, io, derinlik, satir).await? {
        Deger::Metin(m) => m,
        _ => return Err(ic_hata(satir)),
    };
    girdiler
        .iter()
        .find(|(a, _)| *a == anahtar)
        .map(|(_, d)| d.clone())
        .ok_or_else(|| {
            Tani::yeni(
                "C010",
                format!("Sözlükte \"{}\" anahtarı yok.", anahtar),
                satir,
                1,
                1,
            )
            .onerili("Önce \"sözlükte <anahtar> varsa\" ile kontrol et.".into())
        })
}

/// `X'te "k" varsa` (sözlük anahtarı ya da K-058 liste üyeliği).
#[allow(clippy::too_many_arguments)]
pub(super) async fn var_mi(
    sozluk: &Ifade,
    anahtar: &Ifade,
    olumsuz: bool,
    ortam: &HashMap<String, Deger>,
    program: CalistirmaProgrami<'_>,
    io: &mut dyn GirdiCikti,
    derinlik: usize,
    satir: usize,
) -> Result<Deger, Tani> {
    if let Ifade::Degisken { cozulmus, ham, .. } = sozluk.turu() {
        // Değişken okuması yan etkisizdir: eski yolun ikinci değerlendirmesi
        // aynı değeri ve aynı tanıyı verirdi; tek ödünç okuma yeterlidir.
        let kap = degisken_degeri(sozluk, cozulmus.as_deref(), ham, ortam, program, satir)?;
        return match kap.as_ref() {
            Deger::Liste(ogeler) => {
                let aranan =
                    degerlendir_async(anahtar, ortam, program, io, derinlik, satir).await?;
                let var = ogeler.iter().any(|o| degerler_esit(o, &aranan));
                Ok(Deger::Mantiksal(var != olumsuz))
            }
            Deger::Sozluk(girdiler) => {
                let anahtar =
                    match degerlendir_async(anahtar, ortam, program, io, derinlik, satir).await? {
                        Deger::Metin(m) => m,
                        _ => return Err(ic_hata(satir)),
                    };
                let var = girdiler.iter().any(|(a, _)| *a == anahtar);
                Ok(Deger::Mantiksal(var != olumsuz))
            }
            _ => Err(ic_hata(satir)),
        };
    }
    {
        // K-058: liste üyeliği — aynı yüzey.
        let kap = degerlendir_async(sozluk, ortam, program, io, derinlik, satir).await?;
        if let Deger::Liste(ogeler) = kap {
            let aranan = degerlendir_async(anahtar, ortam, program, io, derinlik, satir).await?;
            let var = ogeler.iter().any(|o| degerler_esit(o, &aranan));
            return Ok(Deger::Mantiksal(var != olumsuz));
        }
    }
    let girdiler = match degerlendir_async(sozluk, ortam, program, io, derinlik, satir).await? {
        Deger::Sozluk(girdiler) => girdiler,
        _ => return Err(ic_hata(satir)),
    };
    let anahtar = match degerlendir_async(anahtar, ortam, program, io, derinlik, satir).await? {
        Deger::Metin(m) => m,
        _ => return Err(ic_hata(satir)),
    };
    let var = girdiler.iter().any(|(a, _)| *a == anahtar);
    Ok(Deger::Mantiksal(var != olumsuz))
}
