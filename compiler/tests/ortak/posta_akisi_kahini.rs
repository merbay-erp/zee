//! K-435: SMTP/IMAP satır ve blok akışının bağımsız kâhini. Üretim okuyucusu
//! parça parça beslenir; referans bütün akışı baştan, ayrı yazılmış kurallarla
//! okur. Parça sınırı sonucu değiştiremez, blok sonrası ilk bayt komuttur.

use dil::ag_satiri::{self, BlokHatasi, BlokOkuyucu, SatirHatasi, SatirOkuyucu};

/// Akıştan okunan tek olay.
#[derive(Debug, PartialEq, Eq)]
enum Olay {
    Satir(Result<String, SatirHatasi>),
    Blok(Result<Vec<u8>, BlokHatasi>),
}

/// Başarılı satırın ardından gelen okuma kipi (ürün protokollerinin kalıbı).
enum Kip {
    Satir,
    Nokta,
    Bayt(usize),
}

fn sonraki_kip(satir: &str) -> Kip {
    if satir.eq_ignore_ascii_case("DATA") {
        return Kip::Nokta;
    }
    satir
        .strip_suffix('}')
        .and_then(|s| s.rsplit_once('{'))
        .and_then(|(_, n)| n.parse::<usize>().ok())
        .filter(|n| *n <= 4096)
        .map_or(Kip::Satir, Kip::Bayt)
}

/// Referans satır: LF'ye kadar olan parça. `(olay, tüketilen, belirsiz)`;
/// sınırdan sonra gelen bozuk satır sonunda parça sınırına göre hem `Uzun`
/// hem `SatirSonu` doğrudur (ikisi de ret, ikisi de aynı yerde toparlanır).
fn referans_satir(akis: &[u8], sinir: usize) -> Option<(Olay, usize, bool)> {
    let lf = akis.iter().position(|b| *b == b'\n')?;
    let parca = &akis[..lf];
    let ilk = parca.iter().position(|b| *b == b'\r').unwrap_or(lf);
    let uzun = ilk > sinir - 2;
    let sonuc = if ilk + 1 != lf {
        Err(SatirHatasi::SatirSonu)
    } else if uzun {
        Err(SatirHatasi::Uzun)
    } else {
        match std::str::from_utf8(&parca[..ilk]) {
            Ok(m) if !m.chars().any(|c| c != '\t' && c.is_ascii_control()) => Ok(m.to_string()),
            _ => Err(SatirHatasi::Kodlama),
        }
    };
    let belirsiz = uzun && sonuc == Err(SatirHatasi::SatirSonu);
    Some((Olay::Satir(sonuc), lf + 1, belirsiz))
}

/// Referans nokta bloğu: sonlandırıcı yalnız birebir `CRLF . CRLF`.
fn referans_nokta(akis: &[u8], sinir: usize) -> Option<(Olay, usize)> {
    let son = if akis.starts_with(b".\r\n") {
        0
    } else {
        akis.windows(5).position(|p| p == b"\r\n.\r\n")? + 2
    };
    let mut cikti = Vec::new();
    let mut kalan = &akis[..son];
    let mut satir_basi = true;
    let sonuc = loop {
        let (parca, adet): (&[u8], usize) = match kalan {
            [] => break Ok(cikti),
            [b'\r', b'\n', ..] => (b"\r\n", 2),
            [b'\r' | b'\n', ..] => break Err(BlokHatasi::SatirSonu),
            [b'.', ..] if satir_basi => (b"", 1),
            _ => (&kalan[..1], 1),
        };
        satir_basi = adet == 2;
        cikti.extend_from_slice(parca);
        if cikti.len() > sinir {
            break Err(BlokHatasi::BoyutAsimi);
        }
        kalan = &kalan[adet..];
    };
    Some((Olay::Blok(sonuc), son + 3))
}

struct Surucu<'a> {
    akis: &'a [u8],
    verilen: usize,
    parcalar: [usize; 4],
    sira: usize,
    okuyucu: SatirOkuyucu,
    satir_siniri: usize,
}

impl Surucu<'_> {
    /// Reaktör gibi: gelen tampon üst sınırını aşmadan bir parça besler.
    fn besle(&mut self) -> bool {
        let kalan = self.akis.len() - self.verilen;
        let adet = self.parcalar[self.sira % 4]
            .min(kalan)
            .min(self.okuyucu.bos_alan());
        self.sira += 1;
        let parca = &self.akis[self.verilen..self.verilen + adet];
        self.okuyucu.besle(parca);
        self.verilen += adet;
        assert!(
            self.okuyucu.tamponlu_bayt() <= self.satir_siniri + ag_satiri::OKUMA_PARCASI,
            "gelen tampon üst sınırı aşıldı"
        );
        assert!(adet > 0 || kalan == 0, "dolu tampon ilerlemiyor");
        adet > 0
    }

    fn satir(&mut self) -> Option<Result<String, SatirHatasi>> {
        loop {
            if let Some(sonuc) = self.okuyucu.siradaki() {
                return Some(sonuc);
            }
            if !self.besle() {
                return None;
            }
        }
    }

    fn blok(&mut self, mut blok: BlokOkuyucu) -> Option<Result<Vec<u8>, BlokHatasi>> {
        let mut cikti = Vec::new();
        loop {
            let adet = blok.besle(self.okuyucu.tampon(), &mut cikti);
            self.okuyucu.tuket_bayt(adet);
            assert_eq!(blok.yazilan(), cikti.len() as u64);
            if blok.bitti() {
                return Some(blok.hata().map_or(Ok(cikti), Err));
            }
            if !self.besle() {
                return None;
            }
        }
    }
}

/// İlk altı bayt: satır sınırı, blok sınırı, dört parça boyu. Kalanı akıştır.
pub fn denetle(baytlar: &[u8]) {
    let Some((ayar, akis)) = baytlar.split_at_checked(6) else {
        return;
    };
    let satir_siniri = ag_satiri::SATIR_SINIRI_ALT + usize::from(ayar[0]) * 8;
    let blok_siniri = usize::from(ayar[1]) * 16;
    let parca = |b: u8| if b == 255 { 4096 } else { usize::from(b) + 1 };
    let mut surucu = Surucu {
        akis,
        verilen: 0,
        parcalar: [
            parca(ayar[2]),
            parca(ayar[3]),
            parca(ayar[4]),
            parca(ayar[5]),
        ],
        sira: 0,
        okuyucu: SatirOkuyucu::yeni(satir_siniri),
        satir_siniri,
    };
    let mut imlec = 0;
    let mut kip = Kip::Satir;
    loop {
        let kalan = &akis[imlec..];
        let (beklenen, belirsiz, gelen) = match kip {
            Kip::Satir => {
                let gelen = surucu.satir().map(Olay::Satir);
                let Some((olay, adet, belirsiz)) = referans_satir(kalan, satir_siniri) else {
                    // LF yok: yalnız ret verilebilir, satır asla.
                    assert!(
                        !matches!(gelen, Some(Olay::Satir(Ok(_)))),
                        "LF'siz satır kabul edildi"
                    );
                    return;
                };
                imlec += adet;
                (olay, belirsiz, gelen)
            }
            Kip::Nokta => {
                let gelen = surucu
                    .blok(BlokOkuyucu::nokta(blok_siniri as u64))
                    .map(Olay::Blok);
                let Some((olay, adet)) = referans_nokta(kalan, blok_siniri) else {
                    assert!(gelen.is_none(), "sonlandırıcısız blok bitti: {gelen:?}");
                    return;
                };
                imlec += adet;
                (olay, false, gelen)
            }
            Kip::Bayt(adet) => {
                let gelen = surucu.blok(BlokOkuyucu::bayt(adet as u64)).map(Olay::Blok);
                let Some(icerik) = kalan.get(..adet) else {
                    assert!(gelen.is_none(), "eksik literal tamamlandı");
                    return;
                };
                imlec += adet;
                (Olay::Blok(Ok(icerik.to_vec())), false, gelen)
            }
        };
        let gelen = gelen.expect("referans olay buldu, okuyucu bekliyor");
        if !(belirsiz && gelen == Olay::Satir(Err(SatirHatasi::Uzun))) {
            assert_eq!(gelen, beklenen, "satır/blok akışı referanstan ayrıldı");
        }
        kip = Kip::Satir;
        if let Olay::Satir(Ok(satir)) = &gelen {
            // STARTTLS denetiminin dayanağı: tüketilmeyen bayt kaybolmaz.
            assert_eq!(surucu.okuyucu.tamponlu_bayt(), surucu.verilen - imlec);
            let giden = ag_satiri::giden_satir(satir, satir_siniri).expect("okunan satır yazılır");
            assert_eq!(giden, [satir.as_bytes(), b"\r\n"].concat());
            kip = sonraki_kip(satir);
        }
    }
}
