//! K-448 (RFC-0049): saf, katı ve sınırlı JSON okuma (RFC 8259).
//!
//! Her düğüm boşluksuz kanonik JSON metni olarak taşınır: nesne alanları
//! kaynak sırasında, sayılar yazıldığı gibi (hiçbir aşamada `f64` yok),
//! metinler en kısa kaçışla. Yinelenen alan adı her derinlikte, eşlenmemiş
//! UTF-16 vekili, ham denetim karakteri ve belge sonrası veri reddedilir.
//! Hata girdinin kendisini taşımaz; yalnız `tür` ve bayt konumu verir.

use super::KodlamaHatasi;
use std::collections::BTreeSet;

pub const AZAMI_JSON_BAYTI: usize = 1024 * 1024;
pub const AZAMI_JSON_DERINLIGI: usize = 64;
pub const AZAMI_JSON_DUGUMU: usize = 65_536;
/// Ondalığa çevrilen sayının azami yazım uzunluğu ve mutlak üssü.
const AZAMI_SAYI_HANESI: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonDugumu {
    Bos,
    Mantiksal(bool),
    /// RFC 8259 sayı yazımı, kaynaktaki hâliyle.
    Sayi(String),
    Metin(String),
    /// Öğelerin kanonik JSON metinleri.
    Dizi(Vec<String>),
    /// Alan adı (çözülmüş) ve değerin kanonik JSON metni.
    Nesne(Vec<(String, String)>),
}

impl JsonDugumu {
    pub const fn tur_adi(&self) -> &'static str {
        match self {
            Self::Bos => "boş",
            Self::Mantiksal(_) => "mantıksal",
            Self::Sayi(_) => "sayı",
            Self::Metin(_) => "metin",
            Self::Dizi(_) => "dizi",
            Self::Nesne(_) => "nesne",
        }
    }
}

/// Belgenin tamamını doğrular ve kök düğümü verir.
pub fn json_coz(belge: &str) -> Result<JsonDugumu, KodlamaHatasi> {
    if belge.len() > AZAMI_JSON_BAYTI {
        return Err(KodlamaHatasi::yeni(
            "boyut_aşımı",
            None,
            format!("JSON belgesi {AZAMI_JSON_BAYTI} bayt sınırını aşıyor"),
        ));
    }
    let mut okuyucu = Okuyucu {
        metin: belge,
        konum: 0,
        dugum: 0,
    };
    okuyucu.boslugu_atla();
    let kok = okuyucu.dugum(0)?;
    okuyucu.boslugu_atla();
    if okuyucu.konum != belge.len() {
        return Err(okuyucu.bicim("JSON belgesinden sonra fazladan veri var"));
    }
    Ok(kok)
}

/// JSON tam sayısını `i64`e çevirir; kesir ya da üs taşıyan yazım tam sayı
/// sayılmaz.
pub fn json_tam_sayisi(yazim: &str) -> Result<i64, KodlamaHatasi> {
    if yazim.contains(['.', 'e', 'E']) {
        return Err(KodlamaHatasi::yeni(
            "tür_uyuşmazlığı",
            None,
            "JSON sayısı tam sayı yazımında değil",
        ));
    }
    yazim.parse().map_err(|_| {
        KodlamaHatasi::yeni(
            "aralık",
            None,
            "JSON tam sayısı 64 bit TamSayı aralığının dışında",
        )
    })
}

/// JSON sayısını kayıpsız `(işaretli katsayı, ölçek)` çiftine ayırır.
pub fn json_ondalik_parcalari(yazim: &str) -> Result<(String, u32), KodlamaHatasi> {
    let aralik = || {
        KodlamaHatasi::yeni(
            "aralık",
            None,
            format!("JSON sayısı {AZAMI_SAYI_HANESI} hane ya da üs sınırını aşıyor"),
        )
    };
    if yazim.len() > AZAMI_SAYI_HANESI {
        return Err(aralik());
    }
    let (katsayi, us) = match yazim.split_once(['e', 'E']) {
        Some((katsayi, us)) => (katsayi, us.parse::<i32>().map_err(|_| aralik())?),
        None => (yazim, 0),
    };
    if us.unsigned_abs() as usize > AZAMI_SAYI_HANESI {
        return Err(aralik());
    }
    let (tam, kesir) = katsayi.split_once('.').unwrap_or((katsayi, ""));
    let mut govde = format!("{tam}{kesir}");
    let olcek = kesir.len() as i32 - us;
    if olcek < 0 {
        govde.extend(std::iter::repeat_n('0', olcek.unsigned_abs() as usize));
    }
    Ok((govde, olcek.max(0) as u32))
}

struct Okuyucu<'a> {
    metin: &'a str,
    konum: usize,
    dugum: usize,
}

impl Okuyucu<'_> {
    fn bicim(&self, mesaj: &str) -> KodlamaHatasi {
        KodlamaHatasi::yeni("biçim", Some(self.konum), mesaj)
    }

    fn bak(&self) -> Option<u8> {
        self.metin.as_bytes().get(self.konum).copied()
    }

    fn boslugu_atla(&mut self) {
        while matches!(self.bak(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.konum += 1;
        }
    }

    fn ye(&mut self, beklenen: u8) -> bool {
        let uydu = self.bak() == Some(beklenen);
        self.konum += usize::from(uydu);
        uydu
    }

    fn dugum(&mut self, derinlik: usize) -> Result<JsonDugumu, KodlamaHatasi> {
        self.dugum += 1;
        if self.dugum > AZAMI_JSON_DUGUMU {
            return Err(KodlamaHatasi::yeni(
                "düğüm_aşımı",
                Some(self.konum),
                format!("JSON belgesi {AZAMI_JSON_DUGUMU} değer sınırını aşıyor"),
            ));
        }
        match self.bak() {
            Some(b'{') => self.nesne(derinlik),
            Some(b'[') => self.dizi(derinlik),
            Some(b'"') => self.metin().map(JsonDugumu::Metin),
            Some(b'-' | b'0'..=b'9') => self.sayi().map(JsonDugumu::Sayi),
            Some(b't') => self.sabit("true", JsonDugumu::Mantiksal(true)),
            Some(b'f') => self.sabit("false", JsonDugumu::Mantiksal(false)),
            Some(b'n') => self.sabit("null", JsonDugumu::Bos),
            _ => Err(self.bicim("JSON değeri bekleniyordu")),
        }
    }

    /// Alt düğümü kanonik metin olarak verir.
    fn alt_metin(&mut self, derinlik: usize) -> Result<String, KodlamaHatasi> {
        Ok(json_yaz(&self.dugum(derinlik)?))
    }

    fn sabit(&mut self, yazim: &str, deger: JsonDugumu) -> Result<JsonDugumu, KodlamaHatasi> {
        if self.metin.as_bytes()[self.konum..].starts_with(yazim.as_bytes()) {
            self.konum += yazim.len();
            Ok(deger)
        } else {
            Err(self.bicim("JSON değeri bekleniyordu"))
        }
    }

    fn derinligi_denetle(&self, derinlik: usize) -> Result<(), KodlamaHatasi> {
        if derinlik >= AZAMI_JSON_DERINLIGI {
            return Err(KodlamaHatasi::yeni(
                "derinlik_aşımı",
                Some(self.konum),
                format!("JSON belgesi {AZAMI_JSON_DERINLIGI} iç içe düzey sınırını aşıyor"),
            ));
        }
        Ok(())
    }

    fn dizi(&mut self, derinlik: usize) -> Result<JsonDugumu, KodlamaHatasi> {
        self.derinligi_denetle(derinlik)?;
        self.konum += 1;
        let mut ogeler = Vec::new();
        self.boslugu_atla();
        if self.ye(b']') {
            return Ok(JsonDugumu::Dizi(ogeler));
        }
        loop {
            self.boslugu_atla();
            ogeler.push(self.alt_metin(derinlik + 1)?);
            self.boslugu_atla();
            if self.ye(b']') {
                return Ok(JsonDugumu::Dizi(ogeler));
            }
            if !self.ye(b',') {
                return Err(self.bicim("JSON dizisinde `,` ya da `]` bekleniyordu"));
            }
        }
    }

    fn nesne(&mut self, derinlik: usize) -> Result<JsonDugumu, KodlamaHatasi> {
        self.derinligi_denetle(derinlik)?;
        self.konum += 1;
        let mut alanlar = Vec::new();
        let mut adlar = BTreeSet::new();
        self.boslugu_atla();
        if self.ye(b'}') {
            return Ok(JsonDugumu::Nesne(alanlar));
        }
        loop {
            self.boslugu_atla();
            let ad_konumu = self.konum;
            if self.bak() != Some(b'"') {
                return Err(self.bicim("JSON nesnesinde tırnaklı alan adı bekleniyordu"));
            }
            let ad = self.metin()?;
            if !adlar.insert(ad.clone()) {
                return Err(KodlamaHatasi::yeni(
                    "yinelenen_alan",
                    Some(ad_konumu),
                    "JSON nesnesinde aynı alan adı iki kez yazılmış",
                ));
            }
            self.boslugu_atla();
            if !self.ye(b':') {
                return Err(self.bicim("JSON alan adından sonra `:` bekleniyordu"));
            }
            self.boslugu_atla();
            alanlar.push((ad, self.alt_metin(derinlik + 1)?));
            self.boslugu_atla();
            if self.ye(b'}') {
                return Ok(JsonDugumu::Nesne(alanlar));
            }
            if !self.ye(b',') {
                return Err(self.bicim("JSON nesnesinde `,` ya da `}` bekleniyordu"));
            }
        }
    }

    fn rakamlar(&mut self) -> Result<(), KodlamaHatasi> {
        if !matches!(self.bak(), Some(b'0'..=b'9')) {
            return Err(self.bicim("JSON sayısında rakam bekleniyordu"));
        }
        while matches!(self.bak(), Some(b'0'..=b'9')) {
            self.konum += 1;
        }
        Ok(())
    }

    fn sayi(&mut self) -> Result<String, KodlamaHatasi> {
        let bas = self.konum;
        self.ye(b'-');
        if self.ye(b'0') {
            if matches!(self.bak(), Some(b'0'..=b'9')) {
                return Err(self.bicim("JSON sayısı sıfırla başlayamaz"));
            }
        } else {
            self.rakamlar()?;
        }
        if self.ye(b'.') {
            self.rakamlar()?;
        }
        if matches!(self.bak(), Some(b'e' | b'E')) {
            self.konum += 1;
            if matches!(self.bak(), Some(b'+' | b'-')) {
                self.konum += 1;
            }
            self.rakamlar()?;
        }
        Ok(self.metin[bas..self.konum].to_string())
    }

    fn metin(&mut self) -> Result<String, KodlamaHatasi> {
        self.konum += 1;
        let mut sonuc = String::new();
        loop {
            let bas = self.konum;
            while !matches!(self.bak(), None | Some(b'"' | b'\\' | 0..=0x1F)) {
                self.konum += 1;
            }
            // Duruş baytları ASCII olduğundan dilim karakter sınırındadır.
            sonuc.push_str(&self.metin[bas..self.konum]);
            match self.bak() {
                Some(b'"') => {
                    self.konum += 1;
                    return Ok(sonuc);
                }
                Some(b'\\') => sonuc.push(self.kacis()?),
                Some(_) => {
                    return Err(self.bicim("JSON metninde kaçışsız denetim karakteri var"));
                }
                None => return Err(self.bicim("JSON metni kapanmadı")),
            }
        }
    }

    fn kacis(&mut self) -> Result<char, KodlamaHatasi> {
        let bas = self.konum;
        self.konum += 1;
        let harf = match self.bak() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.konum += 1;
                return self.unicode_kacisi(bas);
            }
            _ => return Err(self.bicim("JSON metninde bilinmeyen kaçış var")),
        };
        self.konum += 1;
        Ok(harf)
    }

    fn unicode_kacisi(&mut self, bas: usize) -> Result<char, KodlamaHatasi> {
        let vekil = || {
            KodlamaHatasi::yeni(
                "biçim",
                Some(bas),
                "JSON metninde eşlenmemiş UTF-16 vekili var",
            )
        };
        let ilk = self.dort_hane()?;
        if !(0xD800..=0xDBFF).contains(&ilk) {
            return char::from_u32(ilk).ok_or_else(vekil);
        }
        if !(self.ye(b'\\') && self.ye(b'u')) {
            return Err(vekil());
        }
        let ikinci = self.dort_hane()?;
        if !(0xDC00..=0xDFFF).contains(&ikinci) {
            return Err(vekil());
        }
        char::from_u32(0x10000 + ((ilk - 0xD800) << 10) + (ikinci - 0xDC00)).ok_or_else(vekil)
    }

    fn dort_hane(&mut self) -> Result<u32, KodlamaHatasi> {
        let mut deger = 0;
        for _ in 0..4 {
            let hane = self
                .bak()
                .and_then(|b| char::from(b).to_digit(16))
                .ok_or_else(|| self.bicim("JSON `\\u` kaçışı dört onaltılık hane ister"))?;
            deger = deger * 16 + hane;
            self.konum += 1;
        }
        Ok(deger)
    }
}

/// Düğümün boşluksuz kanonik JSON metni.
pub fn json_yaz(dugum: &JsonDugumu) -> String {
    let mut cikti = String::new();
    match dugum {
        JsonDugumu::Bos => cikti.push_str("null"),
        JsonDugumu::Mantiksal(deger) => cikti.push_str(if *deger { "true" } else { "false" }),
        JsonDugumu::Sayi(yazim) => cikti.push_str(yazim),
        JsonDugumu::Metin(metin) => metni_yaz(&mut cikti, metin),
        JsonDugumu::Dizi(ogeler) => {
            cikti.push('[');
            for (sira, oge) in ogeler.iter().enumerate() {
                if sira > 0 {
                    cikti.push(',');
                }
                cikti.push_str(oge);
            }
            cikti.push(']');
        }
        JsonDugumu::Nesne(alanlar) => {
            cikti.push('{');
            for (sira, (ad, deger)) in alanlar.iter().enumerate() {
                if sira > 0 {
                    cikti.push(',');
                }
                metni_yaz(&mut cikti, ad);
                cikti.push(':');
                cikti.push_str(deger);
            }
            cikti.push('}');
        }
    }
    cikti
}

fn metni_yaz(cikti: &mut String, metin: &str) {
    cikti.push('"');
    for harf in metin.chars() {
        match harf {
            '"' => cikti.push_str("\\\""),
            '\\' => cikti.push_str("\\\\"),
            '\n' => cikti.push_str("\\n"),
            '\r' => cikti.push_str("\\r"),
            '\t' => cikti.push_str("\\t"),
            // Kanonik metin kaynaktan uzun olamaz; iç düğüm hep yeniden okunur.
            '\u{8}' => cikti.push_str("\\b"),
            '\u{c}' => cikti.push_str("\\f"),
            c if c < ' ' => cikti.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => cikti.push(c),
        }
    }
    cikti.push('"');
}

#[cfg(test)]
mod testler;
