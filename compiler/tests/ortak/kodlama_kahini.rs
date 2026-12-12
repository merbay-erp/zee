//! K-412 / RFC-0043: `kodlama` için sözleşme kâhini (yeni bağımlılık yok).
//!
//! Kâhin dış bir kitaplık değil, RFC 4648/2045 sözleşmesinin kendisinden
//! çıkan değişmezlerdir:
//!
//! - her bayt dizisi kodlanıp tek satır, MIME (76 + CRLF) ve satırlı
//!   biçimde katı çözülünce aynısına döner; çıktı boyu önceden hesaplanan
//!   boya eşittir;
//! - katı tek satır çözücünün kabul ettiği her metin, kodlayıcının o bayt
//!   için ürettiği tek kanonik yazımdır (ikinci yazım yok); MIME çözücüsü
//!   için aynı şey yalnız CR/LF/boşluk/sekme atıldıktan sonra geçerlidir;
//! - çözülen çıktı istenen tavanı aşmaz; quoted-printable çıktısı girdiden
//!   uzun olamaz; hata konumu girdi içindedir;
//! - `utf8_coz` standart kitaplıkla aynı kabul/ret ve hata konumunu verir;
//! - satırlı base64 penceresi, bütün çıktının aynı dilimine eşittir;
//! - K-432 bellek içi MIME gövde çözümü Latin-1 kümesinde dosya çözücüsünün
//!   baytlarına harf harf, UTF-8 kümesinde standart kitaplığa eşittir; tek
//!   baytlık kümeler her baytı tek harfe çevirir; QP kodlaması boyu önceden
//!   bilinen, satırı ≤ 76 olan ve geri çözülünce aynı metni veren tek
//!   yazımdır;
//! - K-448 kabul edilen JSON belgesinin kanonik metni girdiden uzun değildir
//!   ve okununca aynı düğümü verir; URL bileşeninin boyu önceden bilinir;
//! - K-459 onaltılık kodlama çözülünce aynı baytları verir, kabul edilen her
//!   onaltılık metin boşluklar atılınca kanonik yazımla harf duyarsız eşittir;
//!   konumlu bayt okuması güvenli dilimle aynı sonucu verir, sınır dışına
//!   erişmez ve tamsayı alanı baytların büyük uçlu değeridir.
//!
//! Aynı dosya `tests/kodlama_fuzz_testi.rs` ve
//! `fuzz/fuzz_targets/kodlama.rs` tarafından `#[path]` ile kullanılır.

use dil::kodlama::{self, KodlamaHatasi, AZAMI_PARCA_BAYTI};

/// Fuzz girdisinin baytları ham veri ve metin olarak birlikte sınanır.
pub fn denetle(baytlar: &[u8]) {
    gidis_donus(baytlar);
    let tavan = baytlar.first().map_or(0, |&b| usize::from(b));
    let metin = String::from_utf8_lossy(baytlar);
    kati_tek_satir(&metin, tavan);
    kati_tek_satir(&metin, AZAMI_PARCA_BAYTI);
    mime(&metin, tavan);
    qp(&metin, tavan);
    utf8(baytlar);
    pencere(baytlar);
    bellek(&metin, tavan);
    qp_kodla(&metin);
    json(&metin);
    url(&metin);
    onaltilik(baytlar, &metin, tavan);
    bayt_alani(baytlar);
}

fn kumeli(
    metin: &str,
    aktarim: kodlama::AktarimKodlamasi,
    kume: kodlama::KarakterKumesi,
) -> Option<String> {
    kodlama::mime_govdesini_coz(metin, aktarim, kume, usize::MAX).ok()
}

fn bellek(metin: &str, tavan: usize) {
    use kodlama::{AktarimKodlamasi as A, KarakterKumesi as K};
    for (aktarim, dosya) in [
        (
            A::MimeBase64,
            kodlama::base64_mime_coz(metin, usize::MAX).ok(),
        ),
        (A::QuotedPrintable, kodlama::qp_coz(metin, usize::MAX).ok()),
    ] {
        let latin1 = kumeli(metin, aktarim, K::Latin1);
        if let Some(baytlar) = &dosya {
            // CRLF'li girdide bellek kipi dosya kipinin baytlarını verir.
            let harfler: Vec<u8> = latin1
                .as_deref()
                .unwrap()
                .chars()
                .map(|c| c as u8)
                .collect();
            assert_eq!(&harfler, baytlar);
        }
        let Some(latin1) = latin1 else { continue };
        let baytlar: Vec<u8> = latin1.chars().map(|c| c as u8).collect();
        assert_eq!(
            kumeli(metin, aktarim, K::Utf8),
            std::str::from_utf8(&baytlar).ok().map(str::to_string)
        );
        for kume in [K::Latin5, K::Cp1254] {
            let m = kumeli(metin, aktarim, kume).unwrap();
            assert_eq!(m.chars().count(), baytlar.len());
        }
        match kodlama::mime_govdesini_coz(metin, aktarim, K::Latin1, tavan) {
            Ok(m) => assert!(m.len() <= tavan),
            Err(hata) => assert_eq!(hata.tur, "boyut_aşımı"),
        }
    }
}

fn qp_kodla(metin: &str) {
    let kod = kodlama::qp_kodla(metin);
    assert_eq!(kod.len(), kodlama::qp_kodla_boyu(metin));
    assert!(kod
        .split('\n')
        .all(|s| s.trim_end_matches('\r').len() <= 76));
    let geri = kumeli(
        &kod,
        kodlama::AktarimKodlamasi::QuotedPrintable,
        kodlama::KarakterKumesi::Utf8,
    )
    .expect("QP kodlaması geri çözülmeli");
    let beklenen = if metin.contains("\r\n") {
        metin.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        metin.to_string()
    };
    assert_eq!(geri, beklenen);
}

fn konum_girdide(hata: &KodlamaHatasi, uzunluk: usize) {
    if let Some(konum) = hata.konum {
        assert!(
            konum <= uzunluk as u64,
            "konum {konum} > {uzunluk}: {hata:?}"
        );
    }
}

fn gidis_donus(ham: &[u8]) {
    let kod = kodlama::base64_kodla(ham);
    assert_eq!(kod.len(), kodlama::base64_boyu(ham.len()));
    assert_eq!(kodlama::base64_coz(&kod, ham.len()).unwrap(), ham);
    if !ham.is_empty() {
        let hata = kodlama::base64_coz(&kod, ham.len() - 1).unwrap_err();
        assert_eq!(hata.tur, "boyut_aşımı");
    }
    let mime: String = kod
        .as_bytes()
        .chunks(76)
        .map(|s| format!("{}\r\n", std::str::from_utf8(s).unwrap()))
        .collect();
    assert_eq!(kodlama::base64_mime_coz(&mime, ham.len()).unwrap(), ham);
    let mut satirli = Vec::new();
    kodlama::base64_satirlari_kodla(ham, &mut satirli);
    assert_eq!(
        satirli.len() as u64,
        kodlama::base64_satirli_uzunluk(ham.len() as u64)
    );
    let satirli = String::from_utf8(satirli).unwrap();
    assert_eq!(kodlama::base64_mime_coz(&satirli, ham.len()).unwrap(), ham);
}

fn kati_tek_satir(metin: &str, tavan: usize) {
    match kodlama::base64_coz(metin, tavan) {
        Ok(baytlar) => {
            assert!(baytlar.len() <= tavan);
            assert_eq!(
                kodlama::base64_kodla(&baytlar),
                metin,
                "ikinci yazım kabul edildi"
            );
        }
        Err(hata) => konum_girdide(&hata, metin.len()),
    }
}

fn mime(metin: &str, tavan: usize) {
    match kodlama::base64_mime_coz(metin, tavan) {
        Ok(baytlar) => {
            assert!(baytlar.len() <= tavan);
            let sikisik: String = metin
                .chars()
                .filter(|c| !matches!(c, '\r' | '\n' | ' ' | '\t'))
                .collect();
            assert_eq!(kodlama::base64_kodla(&baytlar), sikisik);
        }
        Err(hata) => konum_girdide(&hata, metin.len()),
    }
}

fn qp(metin: &str, tavan: usize) {
    match kodlama::qp_coz(metin, tavan) {
        Ok(baytlar) => {
            assert!(baytlar.len() <= tavan);
            assert!(baytlar.len() <= metin.len());
        }
        Err(hata) => konum_girdide(&hata, metin.len()),
    }
}

fn utf8(baytlar: &[u8]) {
    let taban = baytlar.len() as u64 * 7;
    match (
        std::str::from_utf8(baytlar),
        kodlama::utf8_coz(baytlar.to_vec(), taban),
    ) {
        (Ok(beklenen), Ok(bulunan)) => assert_eq!(beklenen, bulunan),
        (Err(e), Err(hata)) => {
            assert_eq!(hata.tur, "utf8");
            assert_eq!(hata.konum, Some(taban + e.valid_up_to() as u64));
        }
        (beklenen, bulunan) => panic!("utf8 ayrılığı: {beklenen:?} / {bulunan:?}"),
    }
}

fn pencere(ham: &[u8]) {
    let mut tum = Vec::new();
    kodlama::base64_satirlari_kodla(ham, &mut tum);
    let b = ham.len() as u64;
    // Konum ve adet girdinin kendisinden; uç değerler de denenir.
    let konum = ham.get(1).map_or(0, |&x| u64::from(x) * 3) % (tum.len() as u64 + 3);
    let adet = ham.get(2).map_or(0, |&x| u64::from(x) * 5);
    for (konum, adet) in [(konum, adet), (0, u64::MAX), (u64::MAX, 1)] {
        let p = kodlama::base64_satir_penceresi(b, konum, adet);
        // Ham konum dosya içindedir ve satır başıdır; yalnız boş pencere
        // dosya sonuna (57'nin katı olmayabilir) sabitlenir (K-414).
        assert!(p.atla < 78 && p.ham_baslangic <= b, "{p:?} b={b}");
        assert!(
            p.ham_baslangic.is_multiple_of(57) || p.uzunluk == 0,
            "{p:?} b={b}"
        );
        let mut parca = Vec::new();
        kodlama::base64_satirlari_kodla(&ham[p.ham_baslangic as usize..], &mut parca);
        let bas = (p.atla as usize).min(parca.len());
        let son = (bas + p.uzunluk as usize).min(parca.len());
        let tum_bas = (konum.min(tum.len() as u64)) as usize;
        assert_eq!(&parca[bas..son], &tum[tum_bas..tum_bas + (son - bas)]);
        assert_eq!(son - bas, p.uzunluk as usize);
    }
}

fn json(metin: &str) {
    match kodlama::json_coz(metin) {
        Ok(dugum) => {
            let kanonik = kodlama::json_yaz(&dugum);
            assert!(kanonik.len() <= metin.len());
            assert_eq!(kodlama::json_coz(&kanonik).as_ref(), Ok(&dugum));
        }
        Err(hata) => assert!(hata.konum.is_none_or(|k| k <= metin.len() as u64)),
    }
}

fn url(metin: &str) {
    let kod = kodlama::url_bileseni_kodla(metin);
    assert_eq!(kod.len(), kodlama::url_bileseni_boyu(metin));
    assert!(kod
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"-._~%".contains(&b)));
}

fn onaltilik(ham: &[u8], metin: &str, tavan: usize) {
    let kod = kodlama::onaltilik_kodla(ham);
    assert_eq!(kod.len(), kodlama::onaltilik_boyu(ham.len()));
    assert_eq!(kodlama::onaltilik_coz(&kod, ham.len()).as_deref(), Ok(ham));
    match kodlama::onaltilik_coz(metin, tavan) {
        Ok(cozulen) => {
            assert!(cozulen.len() <= tavan);
            let bosluksuz: String = metin.chars().filter(|h| *h != ' ').collect();
            assert_eq!(
                kodlama::onaltilik_kodla(&cozulen),
                bosluksuz.to_ascii_lowercase()
            );
        }
        Err(hata) => konum_girdide(&hata, metin.len()),
    }
}

/// İlk iki bayt konumu ve adedi seçer (işaretli: negatifler de denenir).
fn bayt_alani(ham: &[u8]) {
    let konum = i64::from(ham.first().copied().unwrap_or(0) as i8);
    let adet = i64::from(ham.get(1).copied().unwrap_or(0) as i8);
    let beklenen = usize::try_from(konum)
        .ok()
        .zip(usize::try_from(adet).ok())
        .and_then(|(k, a)| ham.get(k..k.checked_add(a)?));
    match kodlama::bayt_dilimi(ham, konum, adet) {
        Ok(dilim) => assert_eq!(Some(dilim), beklenen),
        Err(hata) => {
            assert!(beklenen.is_none());
            konum_girdide(&hata, ham.len());
        }
    }
    for boy in [1usize, 2, 4] {
        let alan = usize::try_from(konum)
            .ok()
            .and_then(|k| ham.get(k..k.checked_add(boy)?));
        let okunan = kodlama::buyuk_uclu_tamsayi(ham, konum, boy).ok();
        let deger = alan.map(|a| a.iter().fold(0i64, |t, b| t * 256 + i64::from(*b)));
        assert_eq!(okunan, deger);
    }
    // Dilim C: yazım ya aralıktaki değerin büyük uçlu baytlarıdır (okuma onu
    // geri verir) ya da `aralık` hatasıdır; değer kırpılmaz.
    let mut ham_sayi = [0u8; 8];
    for (hedef, kaynak) in ham_sayi.iter_mut().zip(ham) {
        *hedef = *kaynak;
    }
    let sayi = i64::from_be_bytes(ham_sayi);
    for boy in [1usize, 2, 4] {
        let sigar = (0..1i64 << (8 * boy)).contains(&sayi);
        match kodlama::buyuk_uclu_baytlar(sayi, boy) {
            Ok(baytlar) => {
                assert!(sigar);
                assert_eq!(baytlar, sayi.to_be_bytes()[8 - boy..]);
                assert_eq!(kodlama::buyuk_uclu_tamsayi(&baytlar, 0, boy), Ok(sayi));
            }
            Err(hata) => {
                assert!(!sigar);
                assert_eq!((hata.tur, hata.konum), ("aralık", None));
            }
        }
    }
}
