//! K-432 (RFC-0048, ADR-167 eki): bellekteki MIME gövdesinin aktarım
//! kodlamasını ve karakter kümesini tek çağrıda çözer; ters yönde UTF-8
//! metni quoted-printable'a kodlar. Saf ve IO'suzdur; aktarım çözümü K-389
//! katı çözücülerini kullanır, yalnız bellek içi metnin LF satır sonları da
//! kabul edilir.
//!
//! Karakter kümeleri kapalıdır: UTF-8 (katı, onarım yok), ISO-8859-1
//! (bayt = kod noktası), ISO-8859-9 (Latin-1'den altı Türkçe konum) ve
//! Windows-1254 (ISO-8859-9 + 0x80–0x9F WHATWG tablosu). Tek baytlık kümeler
//! toplamdır; her bayt bir harfe karşılık gelir.

use super::{base64_mime_coz, boyut_asimi, qp_coz_kipli, utf8_coz, KodlamaHatasi};

/// RFC 2045 §6 aktarım kodlaması.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AktarimKodlamasi {
    /// RFC 2045 §6.8: CR/LF/boşluk/sekme atlanır, katı alfabe ve dolgu.
    MimeBase64,
    /// RFC 2045 §6.7: CRLF ya da LF satır sonu, katı `=XY`.
    QuotedPrintable,
}

/// Çözülen baytların karakter kümesi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KarakterKumesi {
    Utf8,
    Latin1,
    Latin5,
    Cp1254,
}

/// Windows-1254 0x80–0x9F (WHATWG index-windows-1254); tanımsız konumlar
/// WHATWG gibi aynı değerli C1 kontrol harfidir.
const CP1254_C1: [u16; 32] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x008D, 0x008E, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x009E, 0x0178,
];

fn tek_bayt_harfi(bayt: u8, kume: KarakterKumesi) -> char {
    let kod = match (kume, bayt) {
        (KarakterKumesi::Cp1254, 0x80..=0x9F) => u32::from(CP1254_C1[usize::from(bayt - 0x80)]),
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xD0) => 0x011E,
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xDD) => 0x0130,
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xDE) => 0x015E,
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xF0) => 0x011F,
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xFD) => 0x0131,
        (KarakterKumesi::Latin5 | KarakterKumesi::Cp1254, 0xFE) => 0x015F,
        _ => u32::from(bayt),
    };
    char::from_u32(kod).unwrap_or(char::REPLACEMENT_CHARACTER)
}

/// Baytları karakter kümesiyle `Metin`e çevirir. UTF-8 katıdır (`utf8` +
/// çözülmüş bayt konumu); tek baytlık kümelerde çıktı boyu ayırmadan önce
/// hesaplanıp `azami` ile denetlenir.
pub fn karakter_kumesiyle_coz(
    baytlar: Vec<u8>,
    kume: KarakterKumesi,
    azami: usize,
) -> Result<String, KodlamaHatasi> {
    if kume == KarakterKumesi::Utf8 {
        return utf8_coz(baytlar, 0).map_err(|hata| KodlamaHatasi {
            mesaj: "çözülen baytlar geçerli UTF-8 metin değil".into(),
            ..hata
        });
    }
    let boy: usize = baytlar
        .iter()
        .map(|&b| tek_bayt_harfi(b, kume).len_utf8())
        .sum();
    if boy > azami {
        return Err(boyut_asimi(azami));
    }
    let mut metin = String::with_capacity(boy);
    metin.extend(baytlar.iter().map(|&b| tek_bayt_harfi(b, kume)));
    Ok(metin)
}

/// MIME gövdesini aktarım kodlamasından ve karakter kümesinden çözer; ara
/// bayt dizisi ve sonuç metni en çok `azami` bayttır.
pub fn mime_govdesini_coz(
    govde: &str,
    kodlama: AktarimKodlamasi,
    kume: KarakterKumesi,
    azami: usize,
) -> Result<String, KodlamaHatasi> {
    let baytlar = match kodlama {
        AktarimKodlamasi::MimeBase64 => base64_mime_coz(govde, azami)?,
        AktarimKodlamasi::QuotedPrintable => qp_coz_kipli(govde, azami, true)?,
    };
    karakter_kumesiyle_coz(baytlar, kume, azami)
}

/// Metnin UTF-8 baytlarını quoted-printable'a kodlar (RFC 2045 §6.7):
/// 33–126 (`=` hariç) aynen, satır sonundaki boşluk/sekme ve diğer her bayt
/// büyük harf `=XY`; kodlanmış satır en çok 76 karakter (yumuşak satır sonu
/// `=` dahil). Girdide CRLF varsa bütün satır sonları CRLF, yoksa LF yazılır;
/// çıplak CR `=0D` olur. Toplamdır; boy ayırmadan önce `qp_kodla_boyu` ile
/// bilinir.
pub fn qp_kodla(metin: &str) -> String {
    let mut cikti = Vec::with_capacity(qp_kodla_boyu(metin));
    qp_kodla_yaz(metin, &mut |parca| cikti.extend_from_slice(parca));
    // Çıktı yalnız ASCII baytlardır.
    String::from_utf8(cikti).unwrap_or_default()
}

/// `qp_kodla` çıktısının bayt boyu (ayırmadan önce bütçe denetimi için).
pub fn qp_kodla_boyu(metin: &str) -> usize {
    let mut boy = 0usize;
    qp_kodla_yaz(metin, &mut |parca| boy = boy.saturating_add(parca.len()));
    boy
}

const QP_SATIR_ICERIGI: usize = 75;

fn qp_kodla_yaz(metin: &str, yaz: &mut dyn FnMut(&[u8])) {
    let son_ek: &[u8] = if metin.contains("\r\n") {
        b"\r\n"
    } else {
        b"\n"
    };
    let baytlar = metin.as_bytes();
    let mut satirlar: Vec<&[u8]> = Vec::new();
    let mut bas = 0usize;
    for (i, &b) in baytlar.iter().enumerate() {
        if b == b'\n' {
            let son = if i > bas && baytlar[i - 1] == b'\r' {
                i - 1
            } else {
                i
            };
            satirlar.push(&baytlar[bas..son]);
            bas = i + 1;
        }
    }
    satirlar.push(&baytlar[bas..]);
    for (sira, satir) in satirlar.iter().enumerate() {
        if sira > 0 {
            yaz(son_ek);
        }
        let mut sutun = 0usize;
        for (i, &b) in satir.iter().enumerate() {
            let duz = ((33..=126).contains(&b) && b != b'=')
                || (matches!(b, b' ' | b'\t') && i + 1 < satir.len());
            let kacis;
            let parca: &[u8] = if duz {
                std::slice::from_ref(&satir[i])
            } else {
                const ONALTILIK: &[u8; 16] = b"0123456789ABCDEF";
                kacis = [
                    b'=',
                    ONALTILIK[usize::from(b >> 4)],
                    ONALTILIK[usize::from(b & 15)],
                ];
                &kacis
            };
            if sutun + parca.len() > QP_SATIR_ICERIGI {
                yaz(b"=");
                yaz(son_ek);
                sutun = 0;
            }
            yaz(parca);
            sutun += parca.len();
        }
    }
}

#[cfg(test)]
mod testler;
