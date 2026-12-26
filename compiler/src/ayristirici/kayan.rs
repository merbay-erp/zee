//! K-588 (RFC-0055 Dilim A, spec/32): Kayan sabitleri ve kalıpları.
//!
//! `kayan` ve `kayan32` ayrılmış sözcük değildir. Sabit yazımı yalnız bugünkü
//! okuma reddedilince tek değere birleştirilir; bugün geçerli bir cümlenin
//! anlamı değişmez.

use super::*;
use crate::kayan::{Genislik, KayanYazimi};

fn kelime(tokenlar: &[Token], sira: usize) -> Option<&str> {
    match tokenlar.get(sira).map(|t| &t.tur) {
        Some(TokenTur::Kelime(k)) => Some(k.as_str()),
        _ => None,
    }
}

/// Dilimin başındaki sabit yazımı ve kapladığı token sayısı.
fn sabit_yazimi(tokenlar: &[Token]) -> Option<(KayanYazimi, Genislik, usize)> {
    let genislik = match kelime(tokenlar, 0)? {
        "kayan" => Genislik::Iki64,
        "kayan32" => Genislik::Iki32,
        _ => return None,
    };
    let sayi = tokenlar.get(1)?;
    let (yazim, adet) = match &sayi.tur {
        TokenTur::TamSayi(s) => {
            let isaret = if sayi.eksi && *s == 0 { "-" } else { "" };
            (KayanYazimi::Onluk(format!("{isaret}{s}e-0")), 2)
        }
        TokenTur::Ondalik { govde, olcek } => {
            let isaret = if sayi.eksi && govde == "0" { "-" } else { "" };
            (KayanYazimi::Onluk(format!("{isaret}{govde}e-{olcek}")), 2)
        }
        TokenTur::Kelime(k) if k == "sonsuz" => (KayanYazimi::Sonsuz { eksi: false }, 2),
        TokenTur::Kelime(k) if k == "eksi" && kelime(tokenlar, 2) == Some("sonsuz") => {
            (KayanYazimi::Sonsuz { eksi: true }, 3)
        }
        TokenTur::Kelime(k) if k == "sayı" && kelime(tokenlar, 2) == Some("değil") => {
            (KayanYazimi::SayiDegil, 3)
        }
        _ => return None,
    };
    Some((yazim, genislik, adet))
}

/// Satırdaki bütün sabit yazımlarını tek tokene indirir; hiç yoksa `None`.
fn birlestir(tokenlar: &[Token]) -> Option<Vec<Token>> {
    let mut sonuc = Vec::with_capacity(tokenlar.len());
    let mut sira = 0;
    while let Some(ilk) = tokenlar.get(sira) {
        let mut token = ilk.clone();
        let mut adet = 1;
        if let Some((yazim, genislik, kaplanan)) = sabit_yazimi(&tokenlar[sira..]) {
            let son = &tokenlar[sira + kaplanan - 1];
            token.uzunluk = (son.sutun + son.uzunluk).saturating_sub(ilk.sutun);
            token.tur = TokenTur::KayanSabiti { yazim, genislik };
            adet = kaplanan;
        }
        sonuc.push(token);
        sira += adet;
    }
    (sonuc.len() < tokenlar.len()).then_some(sonuc)
}

/// Bölgeyi önce bugünkü anlamıyla, reddedilirse Kayan sabitleriyle okur.
pub(super) fn kayanla_oku<T>(
    tokenlar: &[Token],
    oku: impl Fn(&[Token]) -> Result<T, Tani>,
) -> Result<T, Tani> {
    oku(tokenlar).or_else(|tani| match birlestir(tokenlar) {
        Some(yeni) => oku(&yeni),
        None => Err(tani),
    })
}

/// Dilimin TAMAMI tek sabit yazımıysa ifadesi.
pub(super) fn tek_sabit(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    match birlestir(tokenlar).as_deref() {
        Some([tek]) => tekil_ifade(tek.clone()).map(Some),
        _ => Ok(None),
    }
}

impl Ayristirici {
    /// K-588 (spec/32): `kayan` ayrılmış sözcük değildir. Cümle önce bugünkü
    /// anlamıyla okunur; yalnız kendi satırında reddedilirse `kayan 3,14`
    /// çiftleri tek değer sayılarak bir kez daha okunur. İç bloğun hatası
    /// yeniden okuma başlatmaz, bu yüzden iş derinlikle katlanmaz.
    pub(super) fn cumle_ayristir(&mut self) -> Result<Cumle, Tani> {
        let (konum, derinlik, tani_sayisi) = (self.konum, self.derinlik, self.tanilar.len());
        let satir = self.bak().satir;
        let tani = match self.cumle_ayristir_ic() {
            Err(tani) if tani.satir == satir => tani,
            sonuc => return sonuc,
        };
        // Bu adla biten bir işlem yoksa satır Kayan sorgusudur.
        let sorgu = tani.kod == "S004" && self.kayan_sorgusu_mu(konum);
        let yeni_konum = self.kayan_sabitlerini_birlestir(konum);
        if yeni_konum.is_none() && !sorgu {
            return Err(tani);
        }
        self.konum = yeni_konum.unwrap_or(konum);
        self.derinlik = derinlik;
        self.tanilar.truncate(tani_sayisi);
        if sorgu {
            let satir_tokenlari = self.satir_oku();
            return self.ise_ayristir(satir_tokenlari, satir);
        }
        self.cumle_ayristir_ic()
    }

    fn kayan_sorgusu_mu(&self, konum: usize) -> bool {
        self.tokenlar[konum..]
            .iter()
            .take_while(|t| !matches!(t.tur, TokenTur::SatirSonu | TokenTur::DosyaSonu))
            .last()
            .is_some_and(
                |t| matches!(&t.tur, TokenTur::Kelime(k) if k == "sonluysa" || k == "eksiyse"),
            )
    }

    /// `konum`dan satır sonuna kadar olan sabitleri birleştirir ve okumanın
    /// yeniden başlayacağı konumu verir. Kısalan satır sona yaslanır; böylece
    /// dosyanın kalanı kaydırılmaz ve maliyet satır boyuyla sınırlıdır.
    pub(super) fn kayan_sabitlerini_birlestir(&mut self, konum: usize) -> Option<usize> {
        let boy = self.tokenlar[konum..]
            .iter()
            .take_while(|t| !matches!(t.tur, TokenTur::SatirSonu | TokenTur::DosyaSonu))
            .count();
        let yeni = birlestir(&self.tokenlar[konum..konum + boy])?;
        let bas = konum + boy - yeni.len();
        for (yuva, token) in self.tokenlar[bas..].iter_mut().zip(yeni) {
            *yuva = token;
        }
        Some(bas)
    }
}

fn ozellik(token: &Token, ozellik: Ozellik) -> Result<Option<Ifade>, Tani> {
    Ok(Some(Ifade::Ozellik {
        nesne: Box::new(tekil_ifade(token.clone())?),
        ozellik,
    }))
}

/// Bugün hiçbir anlamı olmayan adlı kalıplar. `x in eksilisi`,
/// `genişletilmişi` ve `mutlak değeri` bugün alan ya da sözlük okumasıdır;
/// onları nesnenin türüne bakan denetleyici çevirir.
pub(super) fn yapili_kalip(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let k = |sira| kelime(tokenlar, sira);
    match tokenlar.len() {
        2 => {
            // "xin" gibi kısa adlar alan okumasına hiç girmez (tamlayan_ekli).
            let kisa_ad = k(0).is_some_and(|ad| {
                !tamlayan_ekli(ad) && TAMLAYAN_EKLER.iter().any(|ek| ad.ends_with(ek))
            });
            if !kisa_ad && !matches!(tokenlar[0].tur, TokenTur::KayanSabiti { .. }) {
                return Ok(None);
            }
            match k(1) {
                Some("eksilisi") => ozellik(&tokenlar[0], Ozellik::KayanEksilisi),
                Some("genişletilmişi") => ozellik(&tokenlar[0], Ozellik::KayanGenisletilmisi),
                _ => Ok(None),
            }
        }
        3 => match (k(1), k(2)) {
            (Some("kayan64"), Some("yaklaşığı")) => {
                ozellik(&tokenlar[0], Ozellik::KayanYaklasigi(Genislik::Iki64))
            }
            (Some("kayan32"), Some("yaklaşığı")) => {
                ozellik(&tokenlar[0], Ozellik::KayanYaklasigi(Genislik::Iki32))
            }
            (Some("kısa"), Some("ondalığı")) => {
                ozellik(&tokenlar[0], Ozellik::KayanKisaOndaligi)
            }
            _ => Ok(None),
        },
        5 if (k(1), k(2), k(3), k(4))
            == (Some("tam"), Some("kısmını"), Some("almayı"), Some("dene")) =>
        {
            ozellik(&tokenlar[0], Ozellik::KayanTamKismiDene)
        }
        _ => Ok(None),
    }
}

/// `x in işareti eksiyse`; `x sonluysa` ve `x sayı değilse` bugünkü düz
/// eşitlik olarak ayrışır ve denetleyicide çevrilir.
pub(super) fn kosul_kalibi(tokenlar: &[Token]) -> Result<Option<Ifade>, Tani> {
    let k = |sira| kelime(tokenlar, sira);
    if tokenlar.len() == 3 && k(1) == Some("işareti") && matches!(k(2), Some("eksiyse" | "eksi")) {
        return ozellik(&tokenlar[0], Ozellik::KayanIsaretiEksiMi);
    }
    Ok(None)
}

/// `a ile b nin küçüğü` / `büyüğü`.
///
/// Bitişik ekli yazım (`a ile bedelin küçüğü`) bugün `a` ile yapı alanının
/// metin birleşimidir. `kesin` değilken bu yazım `ile` bölünmesine bırakılır;
/// denetleyici Kayan nesnede kalıba çevirir. Bölünmenin zaten hata olduğu
/// bölgede (`kesin`) kalıp doğrudan kurulur.
pub(super) fn kucuk_buyuk(
    tokenlar: &[Token],
    kesin: bool,
    islemler: &[String],
) -> Result<Option<Ifade>, Tani> {
    let n = tokenlar.len();
    let k = |sira| kelime(tokenlar, sira);
    let islec = match n.checked_sub(1).and_then(k) {
        Some("küçüğü") => AritmetikIslec::Kucugu,
        Some("büyüğü") => AritmetikIslec::Buyugu,
        _ => return Ok(None),
    };
    let ayrik_ek = n >= 5
        && k(n - 4) == Some("ile")
        && k(n - 2).is_some_and(|ek| TAMLAYAN_EKLER.contains(&ek));
    let (ile, sag) = if ayrik_ek {
        (n - 4, n - 3)
    } else if n >= 4 && k(n - 3) == Some("ile") {
        if !kesin && k(n - 2).is_some_and(tamlayan_ekli) {
            return Ok(None);
        }
        (n - 3, n - 2)
    } else {
        return Ok(None);
    };
    let sol = bolge_ifadesi(&tokenlar[..ile], tokenlar[0].satir, islemler)?;
    let sag = tekil_ifade(tokenlar[sag].clone())?;
    Ok(Some(Ifade::Aritmetik {
        islec,
        sol: Box::new(sol),
        sag: Box::new(sag),
    }))
}
