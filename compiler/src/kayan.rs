//! K-588 (RFC-0055 Dilim A, spec/32): IEEE 754 binary32/binary64 çekirdeği.
//!
//! `Ondalik`tan ayrıdır; iki genişlik arasında örtük köprü yoktur. Yuvarlama
//! en yakına, eşitlikte çiftedir; çarpma ile toplama birleştirilmez. `sayı
//! değil` üreten her işlem tek kanonik desen verir: donanımların ürettiği
//! işaret farklıdır ve bit eşitliğini bozardı.

use crate::ondalik::Ondalik;
use num_bigint::BigInt;

const NAN_64: u64 = 0x7ff8_0000_0000_0000;
const NAN_32: u32 = 0x7fc0_0000;
/// 2^63: i64 aralığının dışında kalan ilk artı değer; iki türde de tamdır.
const TAM_SAYI_UST: f64 = 9_223_372_036_854_775_808.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genislik {
    Iki32,
    Iki64,
}

impl Genislik {
    pub const fn tur_adi(self) -> &'static str {
        match self {
            Genislik::Iki32 => "Kayan32",
            Genislik::Iki64 => "Kayan64",
        }
    }

    /// Sabit ön sözcüğü: `kayan 3,14` ya da `kayan32 3,14`.
    pub const fn sabit_sozcugu(self) -> &'static str {
        match self {
            Genislik::Iki32 => "kayan32",
            Genislik::Iki64 => "kayan",
        }
    }
}

/// K-588: Kayan sabitinin kaynaktaki değeri. Yuvarlama denetleyicide ve
/// yorumlayıcıda aynı tek adımla yapılır; taşan sabit T073'tür.
#[derive(Debug, Clone, PartialEq)]
pub enum KayanYazimi {
    /// İşaretli onluk değer: `<rakamlar>e-<ölçek>`.
    Onluk(String),
    Sonsuz {
        eksi: bool,
    },
    SayiDegil,
}

/// Türetilen eşitlik IEEE eşitliğidir: `sayı değil` kendine eşit değildir,
/// `-0,0` ile `0,0` eşittir. Bu yüzden `Eq` ve `Hash` bilinçli olarak yoktur.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Kayan {
    K32(f32),
    K64(f64),
}

fn kanonik32(deger: f32) -> Kayan {
    Kayan::K32(if deger.is_nan() {
        f32::from_bits(NAN_32)
    } else {
        deger
    })
}

fn kanonik64(deger: f64) -> Kayan {
    Kayan::K64(if deger.is_nan() {
        f64::from_bits(NAN_64)
    } else {
        deger
    })
}

/// Aynı genişlikteki iki değere işlem uygular; karışık genişlik `None`dır.
macro_rules! ikili {
    ($sol:expr, $sag:expr, |$a:ident, $b:ident| $islem:expr) => {
        match ($sol, $sag) {
            (Kayan::K32($a), Kayan::K32($b)) => Some(kanonik32($islem)),
            (Kayan::K64($a), Kayan::K64($b)) => Some(kanonik64($islem)),
            _ => None,
        }
    };
}

/// IEEE 754-2019 `minimum`/`maximum` seçimi: `sayı değil` yayılır, eksi sıfır
/// artı sıfırdan küçüktür.
macro_rules! sec {
    ($a:ident, $b:ident, $once:tt, $eksi_ister:expr) => {
        if $a.is_nan() || $b.is_nan() {
            $a + $b
        } else if $a == $b {
            if $a.is_sign_negative() == $eksi_ister {
                $a
            } else {
                $b
            }
        } else if $a $once $b {
            $a
        } else {
            $b
        }
    };
}

impl Kayan {
    pub fn genislik(self) -> Genislik {
        match self {
            Kayan::K32(_) => Genislik::Iki32,
            Kayan::K64(_) => Genislik::Iki64,
        }
    }

    pub fn topla(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| a + b)
    }

    pub fn cikar(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| a - b)
    }

    pub fn carp(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| a * b)
    }

    /// Sıfıra bölme hata değildir: ±sonsuz ya da `sayı değil` verir.
    pub fn bol(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| a / b)
    }

    pub fn kucugu(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| sec!(a, b, <, true))
    }

    pub fn buyugu(self, diger: Self) -> Option<Self> {
        ikili!(self, diger, |a, b| sec!(a, b, >, false))
    }

    pub fn eksilisi(self) -> Self {
        match self {
            Kayan::K32(a) => kanonik32(-a),
            Kayan::K64(a) => kanonik64(-a),
        }
    }

    pub fn mutlak(self) -> Self {
        match self {
            Kayan::K32(a) => kanonik32(a.abs()),
            Kayan::K64(a) => kanonik64(a.abs()),
        }
    }

    pub fn sayi_degil_mi(self) -> bool {
        match self {
            Kayan::K32(a) => a.is_nan(),
            Kayan::K64(a) => a.is_nan(),
        }
    }

    pub fn sonlu_mu(self) -> bool {
        match self {
            Kayan::K32(a) => a.is_finite(),
            Kayan::K64(a) => a.is_finite(),
        }
    }

    /// `sayı değil` için yanlıştır (sahip kararı, ADR-195).
    pub fn isareti_eksi_mi(self) -> bool {
        !self.sayi_degil_mi()
            && match self {
                Kayan::K32(a) => a.is_sign_negative(),
                Kayan::K64(a) => a.is_sign_negative(),
            }
    }

    /// Onluk sabit ya da `Ondalık` metninden (`-12,5`) TEK yuvarlamayla.
    /// Büyük değer sonsuza taşar; eksi sıfırın işareti korunur.
    pub fn onluktan(metin: &str, genislik: Genislik) -> Option<Self> {
        let noktali = metin.replace(',', ".");
        match genislik {
            Genislik::Iki32 => noktali.parse().ok().map(Kayan::K32),
            Genislik::Iki64 => noktali.parse().ok().map(Kayan::K64),
        }
    }

    pub fn tam_sayidan(sayi: i64, genislik: Genislik) -> Self {
        match genislik {
            Genislik::Iki32 => Kayan::K32(sayi as f32),
            Genislik::Iki64 => Kayan::K64(sayi as f64),
        }
    }

    pub fn sonsuz(genislik: Genislik, eksi: bool) -> Self {
        let deger = match genislik {
            Genislik::Iki32 => Kayan::K32(f32::INFINITY),
            Genislik::Iki64 => Kayan::K64(f64::INFINITY),
        };
        if eksi {
            deger.eksilisi()
        } else {
            deger
        }
    }

    pub fn sayi_degil(genislik: Genislik) -> Self {
        match genislik {
            Genislik::Iki32 => kanonik32(f32::NAN),
            Genislik::Iki64 => kanonik64(f64::NAN),
        }
    }

    /// Kayan32 → Kayan64, kayıpsız. Kayan64 girdisi `None`dır.
    pub fn genisletilmisi(self) -> Option<Self> {
        match self {
            Kayan::K32(a) => Some(kanonik64(f64::from(a))),
            Kayan::K64(_) => None,
        }
    }

    /// Kayan64 → Kayan32, kayıplı. Kayan32 girdisi `None`dır.
    pub fn daraltilmisi(self) -> Option<Self> {
        match self {
            Kayan::K64(a) => Some(kanonik32(a as f32)),
            Kayan::K32(_) => None,
        }
    }

    /// Kesin onluk açılım; sonlu olmayan değer `None`dır.
    pub fn ondaliga(self) -> Option<Ondalik> {
        if !self.sonlu_mu() {
            return None;
        }
        // Kayan32'nin genişletilmesi kayıpsızdır; tek ayrıştırma yolu yeter.
        let bit = match self {
            Kayan::K32(a) => f64::from(a),
            Kayan::K64(a) => a,
        }
        .to_bits();
        let us_alani = ((bit >> 52) & 0x7ff) as i32;
        let kesir = bit & 0x000f_ffff_ffff_ffff;
        let (mut anlamli, mut us) = if us_alani == 0 {
            (kesir, -1074)
        } else {
            (kesir | (1 << 52), us_alani - 1075)
        };
        if anlamli == 0 {
            return Some(Ondalik::tam(0));
        }
        let sifir = anlamli.trailing_zeros();
        anlamli >>= sifir;
        us += sifir as i32;
        let mut govde = BigInt::from(anlamli);
        // m · 2^-k = m · 5^k / 10^k
        let olcek = if us >= 0 {
            govde <<= us.unsigned_abs();
            0
        } else {
            govde *= BigInt::from(5u8).pow(us.unsigned_abs());
            us.unsigned_abs()
        };
        if self.isareti_eksi_mi() {
            govde = -govde;
        }
        Some(Ondalik::yeni(govde, olcek))
    }

    /// Geri dönüşlü en kısa onluk; sonlu olmayan değer `None`dır.
    pub fn kisa_ondaligi(self) -> Option<Ondalik> {
        self.sonlu_mu()
            .then(|| Ondalik::metinden(&self.metne()))
            .flatten()
    }

    /// Sıfıra doğru kırpar; sonlu değilse ya da i64'e sığmıyorsa `None`dır.
    pub fn tam_kismi(self) -> Option<i64> {
        let deger = match self {
            Kayan::K32(a) => f64::from(a),
            Kayan::K64(a) => a,
        }
        .trunc();
        (-TAM_SAYI_UST..TAM_SAYI_UST)
            .contains(&deger)
            .then_some(deger as i64)
    }

    /// Türkçe virgüllü en kısa geri dönüşlü yazım; üs kullanılmaz.
    pub fn metne(self) -> String {
        if self.sayi_degil_mi() {
            return "sayı değil".into();
        }
        if !self.sonlu_mu() {
            return if self.isareti_eksi_mi() {
                "-sonsuz"
            } else {
                "sonsuz"
            }
            .into();
        }
        self.noktali().replace('.', ",")
    }

    /// Sonlu olmayan değerin JSON karşılığı yoktur.
    pub fn json_metni(self) -> Option<String> {
        self.sonlu_mu().then(|| self.noktali())
    }

    /// `Display` en kısa geri dönüşlü yazımı üs kullanmadan verir; yalnız
    /// tam değerlerde eksik kalan kesir hanesi eklenir.
    fn noktali(self) -> String {
        let mut metin = match self {
            Kayan::K32(a) => a.to_string(),
            Kayan::K64(a) => a.to_string(),
        };
        if !metin.contains('.') {
            metin.push_str(".0");
        }
        metin
    }
}

/// Bu iş parçacığında subnormal değerler sıfıra çevrilmiyorsa doğru. Kip
/// iş parçacığı başınadır; Zee kodu yürüten her iş parçacığı başta sorar.
pub fn subnormal_kipi_uygun() -> bool {
    use std::hint::black_box;
    // İlki alt taşmayı, ikincisi subnormal girdiyi sınar.
    let uretim = black_box(f64::MIN_POSITIVE) * black_box(0.5);
    let girdi = black_box(f64::from_bits(1)) * black_box(9_007_199_254_740_992.0);
    let uretim32 = black_box(f32::MIN_POSITIVE) * black_box(0.5);
    let girdi32 = black_box(f32::from_bits(1)) * black_box(16_777_216.0);
    // Bit deseniyle bakılır: kip açıkken karşılaştırma da subnormali sıfır sayar.
    uretim.to_bits() != 0
        && girdi.to_bits() != 0
        && uretim32.to_bits() != 0
        && girdi32.to_bits() != 0
}

#[cfg(test)]
mod testler {
    use super::*;

    fn k64(metin: &str) -> Kayan {
        Kayan::onluktan(metin, Genislik::Iki64).unwrap()
    }

    fn k32(metin: &str) -> Kayan {
        Kayan::onluktan(metin, Genislik::Iki32).unwrap()
    }

    fn bit(deger: Kayan) -> u64 {
        match deger {
            Kayan::K32(a) => u64::from(a.to_bits()),
            Kayan::K64(a) => a.to_bits(),
        }
    }

    #[test]
    fn dort_islem_ieee_vektorleriyle_bit_esittir() {
        let coz = |genislik: &str, bit: &str| match genislik {
            "32" => Kayan::K32(f32::from_bits(u32::from_str_radix(bit, 16).unwrap())),
            _ => Kayan::K64(f64::from_bits(u64::from_str_radix(bit, 16).unwrap())),
        };
        let mut sayi = 0;
        for satir in include_str!("../tests/fixtures/kayan-ieee-v1.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
            let alan: Vec<_> = satir.split('\t').collect();
            let (a, b) = (coz(alan[0], alan[2]), coz(alan[0], alan[3]));
            let bulunan = match alan[1] {
                "+" => a.topla(b),
                "-" => a.cikar(b),
                "*" => a.carp(b),
                _ => a.bol(b),
            };
            assert_eq!(bit(bulunan.unwrap()), bit(coz(alan[0], alan[4])), "{satir}");
            sayi += 1;
        }
        assert!(sayi > 500, "vektör sayısı: {sayi}");
    }

    /// Bağımsız kâhin: tam onluk aritmetik, sonra tek yuvarlama. Donanım
    /// işlemi hiç kullanılmadan aynı bitler çıkmalıdır.
    #[test]
    fn uretilmis_ciftler_tam_onluk_kahinle_bit_esittir() {
        let mut durum = 0x5a45_4531_2026_1226_u64;
        let mut rastgele = || {
            durum ^= durum << 13;
            durum ^= durum >> 7;
            durum ^= durum << 17;
            durum
        };
        let mut sayi = 0;
        for tur in 0..1_500 {
            for g in [Genislik::Iki32, Genislik::Iki64] {
                // Yakın üsler yuvarlamayı, serbest üsler taşma ve alt taşmayı sınar.
                let mut uret = || match g {
                    Genislik::Iki32 => {
                        let us = (rastgele() % if tur % 2 == 0 { 30 } else { 254 }) as u32;
                        let us = if tur % 2 == 0 { us + 112 } else { us };
                        Kayan::K32(f32::from_bits(
                            (rastgele() as u32 & 0x807f_ffff) | (us << 23),
                        ))
                    }
                    Genislik::Iki64 => {
                        let us = rastgele() % if tur % 2 == 0 { 60 } else { 2046 };
                        let us = if tur % 2 == 0 { us + 993 } else { us };
                        Kayan::K64(f64::from_bits(
                            (rastgele() & 0x800f_ffff_ffff_ffff) | (us << 52),
                        ))
                    }
                };
                let (a, b) = (uret(), uret());
                assert_eq!(Kayan::onluktan(&a.metne(), g).map(bit), Some(bit(a)));
                let (x, y) = (a.ondaliga().unwrap(), b.ondaliga().unwrap());
                for (kesin, bulunan) in [
                    (x.topla(&y), a.topla(b)),
                    (x.cikar(&y), a.cikar(b)),
                    (x.carp(&y).unwrap(), a.carp(b)),
                ] {
                    // Onluk sıfır işaret taşımaz; işaretli sıfır vektörlerdedir.
                    if kesin.sifir_mi() {
                        continue;
                    }
                    let beklenen = Kayan::onluktan(&kesin.metne(), g)
                        .unwrap_or_else(|| Kayan::sonsuz(g, kesin.negatif_mi()));
                    assert_eq!(bit(bulunan.unwrap()), bit(beklenen), "{a:?} {b:?}");
                    sayi += 1;
                }
            }
        }
        assert!(sayi > 8_000, "karşılaştırma sayısı: {sayi}");
    }

    #[test]
    fn genislikler_karismaz() {
        assert_eq!(k64("1,0").topla(k32("1,0")), None);
        assert_eq!(k32("1,0").genislik(), Genislik::Iki32);
        assert_eq!(k64("1,0").genisletilmisi(), None);
        assert_eq!(k32("1,0").daraltilmisi(), None);
    }

    #[test]
    fn sayi_degil_tek_desendir_ve_isareti_yoktur() {
        for g in [Genislik::Iki32, Genislik::Iki64] {
            let sifir = Kayan::tam_sayidan(0, g);
            let sonsuz = Kayan::sonsuz(g, false);
            let beklenen = match g {
                Genislik::Iki32 => u64::from(NAN_32),
                Genislik::Iki64 => NAN_64,
            };
            let yok = Kayan::sayi_degil(g);
            for deger in [
                sifir.bol(sifir).unwrap(),
                sonsuz.cikar(sonsuz).unwrap(),
                sifir.carp(sonsuz).unwrap(),
                yok,
                yok.eksilisi(),
                yok.mutlak(),
                yok.topla(sifir).unwrap(),
                yok.kucugu(sifir).unwrap(),
                sifir.buyugu(yok).unwrap(),
            ] {
                assert_eq!(bit(deger), beklenen);
                assert!(!deger.isareti_eksi_mi());
                assert_ne!(deger, deger);
            }
        }
    }

    #[test]
    fn isaretli_sifir_ve_sifira_bolme() {
        let eksi = k64("-0,0");
        let arti = k64("0,0");
        assert!(eksi.isareti_eksi_mi());
        assert_eq!(eksi, arti);
        assert_eq!(bit(eksi.kucugu(arti).unwrap()), bit(eksi));
        assert_eq!(bit(arti.kucugu(eksi).unwrap()), bit(eksi));
        assert_eq!(bit(eksi.buyugu(arti).unwrap()), bit(arti));
        assert_eq!(bit(arti.eksilisi()), bit(eksi));
        assert_eq!(k64("1,0").bol(eksi).unwrap().metne(), "-sonsuz");
        assert_eq!(eksi.metne(), "-0,0");
    }

    #[test]
    fn kayan32_onluktan_tek_kez_yuvarlanir() {
        // 1 + 2^-24 + 2^-60: Kayan64 üzerinden geçilirse son bit kaybolur.
        let metin = "1,000000059604644776257986737988403547205962240695953369140625";
        assert_eq!(bit(k32(metin)), 0x3f80_0001);
        assert_eq!(bit(k64(metin).daraltilmisi().unwrap()), 0x3f80_0000);
        assert_eq!(k32("16777217").metne(), "16777216,0");
        assert_eq!(
            Kayan::tam_sayidan(16_777_217, Genislik::Iki32),
            k32("16777216")
        );
    }

    #[test]
    fn kesin_acilim_ve_kisa_yazim_ayridir() {
        assert_eq!(k64("0,1").metne(), "0,1");
        assert_eq!(
            k64("0,1").topla(k64("0,2")).unwrap().metne(),
            "0,30000000000000004"
        );
        assert_eq!(
            k32("0,1").ondaliga().unwrap().metne(),
            "0,100000001490116119384765625"
        );
        assert_eq!(k32("0,1").kisa_ondaligi().unwrap().metne(), "0,1");
        assert_eq!(k64("-2,5").ondaliga().unwrap().metne(), "-2,5");
        assert_eq!(k64("-0,0").ondaliga().unwrap().metne(), "0,0");
        assert_eq!(Kayan::sonsuz(Genislik::Iki64, true).ondaliga(), None);
        assert_eq!(Kayan::sayi_degil(Genislik::Iki32).kisa_ondaligi(), None);
    }

    #[test]
    fn uc_degerler_kisa_yazimdan_ve_kesin_acilimdan_geri_doner() {
        for b in [
            1,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
        ] {
            let deger = Kayan::K64(f64::from_bits(b));
            assert_eq!(bit(k64(&deger.metne())), b);
            assert_eq!(bit(k64(&deger.ondaliga().unwrap().metne())), b);
        }
        for b in [1, 0x007f_ffff, 0x0080_0000, 0x7f7f_ffff] {
            let deger = Kayan::K32(f32::from_bits(b));
            assert_eq!(bit(k32(&deger.metne())), u64::from(b));
            assert_eq!(bit(k32(&deger.ondaliga().unwrap().metne())), u64::from(b));
        }
    }

    #[test]
    fn tam_kisim_kirpar_ve_siniri_asmaz() {
        assert_eq!(k64("-2,9").tam_kismi(), Some(-2));
        assert_eq!(k64("-9223372036854775808").tam_kismi(), Some(i64::MIN));
        assert_eq!(k64("9223372036854775807").tam_kismi(), None);
        assert_eq!(k32("9223372036854775807").tam_kismi(), None);
        assert_eq!(Kayan::sayi_degil(Genislik::Iki64).tam_kismi(), None);
        assert_eq!(Kayan::sonsuz(Genislik::Iki32, false).tam_kismi(), None);
    }

    #[test]
    fn json_sonlu_olmayani_yazmaz() {
        assert_eq!(k64("-1,5").json_metni().unwrap(), "-1.5");
        assert_eq!(k64("2").json_metni().unwrap(), "2.0");
        assert_eq!(Kayan::sonsuz(Genislik::Iki64, false).json_metni(), None);
    }

    #[test]
    fn subnormal_kipi_varsayilan_olarak_uygundur() {
        assert!(subnormal_kipi_uygun());
    }
}
