//! K-589 ve K-590: döngü ve soru adlarının türü, olay bloklarının sabit adresi.
use super::*;

/// Döngü adını bağlar. Gölgeleme olmadığı için dıştaki aynı ad güncellenir;
/// tür değişmezliği burada da geçerlidir (spec/03, T002).
pub(super) fn dongu_adini_bagla(
    ad: &str,
    tur: Tur,
    (satir, sutun, uzunluk): (usize, usize, usize),
    ortam: &mut SembolTablosu,
    baglam: &mut Baglam,
) -> Result<(), Tani> {
    if let Some(eski) = ortam.get(ad).filter(|eski| **eski != tur) {
        return Err(
            tur_degisimi(ad, eski, "döngü", tur, (satir, sutun, uzunluk)).onerili(format!(
                "Döngü adı dıştaki aynı adı günceller ve bir değerin türü sonradan değişemez. \
                 Döngüde ya da dıştaki \"{ad}\" değerinde başka bir ad kullan."
            )),
        );
    }
    let kimlik = ortam.insert(ad.to_string(), tur);
    let kaynak_araligi =
        crate::hir::HirKaynakAraligi::satir(satir).ok_or_else(|| hir_kaynak_hatasi(satir))?;
    sembol_yazimi_kaydet(baglam, kimlik, ad, kaynak_araligi);
    Ok(())
}

/// `diye sor` cevabı örtük "yanıt" adına Metin olarak bağlanır (K-007).
pub(super) fn soru_yanitini_bagla(satir: usize, ortam: &mut SembolTablosu) -> Result<(), Tani> {
    if let Some(eski) = ortam.get("yanıt").filter(|eski| **eski != Tur::Metin) {
        return Err(
            tur_degisimi("yanıt", eski, "soru", Tur::Metin, (satir, 1, 1)).onerili(
                "`diye sor` cevabı \"yanıt\" adına Metin olarak yazar ve bir değerin türü \
                 sonradan değişemez. Önceki \"yanıt\" değerine başka bir ad ver."
                    .into(),
            ),
        );
    }
    ortam.insert("yanıt".to_string(), Tur::Metin);
    Ok(())
}

fn tur_degisimi(
    ad: &str,
    eski: &Tur,
    veren: &str,
    yeni: Tur,
    (satir, sutun, uzunluk): (usize, usize, usize),
) -> Tani {
    Tani::yeni(
        "T002",
        format!(
            "\"{ad}\" daha önce {} olarak tanımlandı; {veren} ona {} veremez.",
            eski.adi(),
            yeni.adi()
        ),
        satir,
        sutun,
        uzunluk,
    )
}

/// Rota ve dinleyici blokları program başlarken, adlar bağlanmadan kaydedilir;
/// adres bu yüzden doğrudan yazılmış bir metindir (T034).
pub(super) fn sabit_adres_olmali(adres: &Ifade, ne: &str, satir: usize) -> Result<(), Tani> {
    match adres {
        Ifade::Kaynakli { ifade, .. } => sabit_adres_olmali(ifade, ne, satir),
        Ifade::MetinSabiti(_) => Ok(()),
        _ => Err(Tani::yeni(
            "T034",
            format!("{ne} tırnak içinde doğrudan yazılmalı; burada bir ad var."),
            satir,
            1,
            1,
        )
        .onerili(
            "Bu bloklar program başlarken, değerler hesaplanmadan kaydedilir. Metni yerine yaz: \
             `GET \"/kayitlar\" adresine istek geldiğinde`."
                .into(),
        )),
    }
}
