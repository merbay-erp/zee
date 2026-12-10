//! K-206: sonuç sahipliğini sınırla; transport hatasını ayrı tut.
use super::{hata, postgres_hatasi, verili_hata};
use crate::veritabani_modeli::{
    OkumaBicimi, VeritabaniHatasi, VeritabaniOkumaSonucu, VeritabaniSatiri,
};
use postgres::{
    fallible_iterator::FallibleIterator,
    types::{ToSql, Type},
    Client, Row,
};
mod json;

#[derive(Default)]
struct Toplayici {
    satir: usize,
    toplam: usize,
    sonuc: Vec<VeritabaniSatiri>,
    ilk_hata: Option<VeritabaniHatasi>,
}

impl Toplayici {
    fn kaydet(
        &mut self,
        donustur: impl FnOnce(&mut usize) -> Result<VeritabaniSatiri, VeritabaniHatasi>,
    ) {
        self.satir = self.satir.saturating_add(1);
        let sinir = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
            .veritabani()
            .satir();
        // Eski Vec algoritmasında toplam satır sınırı bütün hücre hatalarından önceydi.
        if self.satir == sinir.saturating_add(1) {
            self.ilk_hata = Some(hata("PostgreSQL sonucu 10.000 satır sınırını aşıyor"));
            self.sonuc.clear();
        } else if self.ilk_hata.is_none() {
            match donustur(&mut self.toplam) {
                Ok(alanlar) => self.sonuc.push(alanlar),
                Err(h) => {
                    self.ilk_hata = Some(h);
                    self.sonuc.clear();
                }
            }
        }
    }
    fn bitir(self) -> VeritabaniOkumaSonucu {
        match self.ilk_hata {
            Some(h) => Err(h),
            None => Ok(self.sonuc),
        }
    }
}

pub(super) fn oku(
    istemci: &mut Client,
    sorgu: &str,
    baglar: &[(&(dyn ToSql + Sync), Type)],
    bicim: OkumaBicimi,
) -> Result<VeritabaniOkumaSonucu, postgres::Error> {
    let mut akim = istemci.query_typed_raw(sorgu, baglar.iter().map(|(v, t)| (*v, t.clone())))?;
    let mut toplayici = Toplayici::default();
    // Limit/hücre hatasından sonra da tüket: sunucu hatası önceliği ve bağlantı sağlığı korunur.
    // Tek wire satırının sürücü tahsisi bu uygulama sonucu sınırına dahil değildir.
    while let Some(satir) = akim.next()? {
        toplayici.kaydet(|toplam| alanlar(&satir, toplam, bicim));
    }
    Ok(toplayici.bitir())
}

fn alanlar(
    satir: &Row,
    toplam: &mut usize,
    bicim: OkumaBicimi,
) -> Result<VeritabaniSatiri, VeritabaniHatasi> {
    let sinirlar = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.veritabani();
    if satir.len() > sinirlar.sutun() {
        return Err(hata("PostgreSQL sonucu 100 sütun sınırını aşıyor"));
    }
    let mut sonuc = Vec::with_capacity(satir.len());
    for (sira, sutun) in satir.columns().iter().enumerate() {
        let ad = sutun.name();
        let deger = match bicim {
            OkumaBicimi::Metin => metin_hucresi(satir, sira)?,
            OkumaBicimi::Json => json::hucre(satir, sira)?,
        };
        *toplam = toplam.saturating_add(ad.len() + deger.len());
        if *toplam > sinirlar.sonuc_bayti() {
            return Err(hata("PostgreSQL sonucu 16 MiB sınırını aşıyor"));
        }
        sonuc.push((ad.to_string(), deger));
    }
    Ok(sonuc)
}

fn sutun_hatasi(ad: &str, neden: &str) -> VeritabaniHatasi {
    verili_hata(
        format!("\"{ad}\" sütunu {neden}"),
        vec![("sutun".into(), ad.into())],
    )
}

fn surucu_hatasi(h: postgres::Error) -> VeritabaniHatasi {
    postgres_hatasi("PostgreSQL sonuç sütunu okunamadı", h)
}

fn metin_hucresi(satir: &Row, sira: usize) -> Result<String, VeritabaniHatasi> {
    let sutun = &satir.columns()[sira];
    if !matches!(
        *sutun.type_(),
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME
    ) {
        return Err(sutun_hatasi(
            sutun.name(),
            "Metin değil; sorguda açık ::text dönüşümü kullan",
        ));
    }
    let deger: Option<&str> = satir.try_get(sira).map_err(surucu_hatasi)?;
    deger.map(str::to_string).ok_or_else(|| {
        sutun_hatasi(
            sutun.name(),
            "NULL; sorguda COALESCE ile açık metin değeri seç",
        )
    })
}

#[cfg(test)]
mod testler;
