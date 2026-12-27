//! Dört işlem ve kalan: değer türüne göre tek dağıtım.

use super::*;

/// Genitif aritmetiğin sayısal çekirdeği: iki TamSayı → TamSayı (tam bölme);
/// Ondalık karışımı → keyfî hassasiyetli Ondalık. Sonlu bölüm tamdır; sonsuz
/// açılım yalnız Ondalık çekirdeğinin açık 34 anlamlı hane kuralıyla yuvarlanır.
pub(super) fn sayisal_islem(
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

    if let (Deger::Kayan(a), Deger::Kayan(b)) = (sol, sag) {
        return kayan::islem(islec, *a, *b).ok_or_else(|| ic_hata(satir));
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
            AritmetikIslec::Kucugu | AritmetikIslec::Buyugu => return Err(ic_hata(satir)),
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
        AritmetikIslec::Kalan | AritmetikIslec::Kucugu | AritmetikIslec::Buyugu => {
            return Err(ic_hata(satir))
        }
    };
    Ok(ondalik_degeri(sonuc))
}
