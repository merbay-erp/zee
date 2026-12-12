//! K-460 (RFC-0051 Dilim A): `Baytlar` üzerinde SHA-256, sabit zamanlı eşitlik
//! ve kriptografik rastgele bayt. Özet saftır (yetkinlik ve IO izi yok); eşitliğin gözlemlenen
//! sonucu değişmez, yalnız uygulaması erken çıkmaz.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, IzKaydedenIo, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-460 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect("K-460 programı çalışmalı");
    io.cikti
}

/// Onaltılık girdinin SHA-256'sını onaltılık olarak verir.
fn ozet(onaltilik: &str) -> String {
    calistir(&format!(
        "girdi \"{onaltilik}\" onaltılık baytları olsun\nözet girdinin sha256 baytları olsun\nözetin bayt sayısı yaz\nözetin onaltılık karşılığı yaz\n"
    ))
    .join("|")
}

#[test]
fn sha256_resmi_vektorleri_uretir() {
    // FIPS 180-4 / NIST örnekleri: boş girdi, "abc", 56 baytlık iki bloklu ileti.
    for (girdi, beklenen) in [
        (
            "",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            "616263",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            "6162636462636465636465666465666765666768666768696768696a68696a6b696a6b6c6a6b6c6d6b6c6d6e6c6d6e6f6d6e6f706e6f7071",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
    ] {
        assert_eq!(ozet(girdi), format!("32|{beklenen}"), "{girdi}");
    }
}

#[test]
fn sha256_ham_baytlari_ozetler_metni_degil() {
    // NUL ve geçersiz UTF-8 kayıpsız özetlenir; sonuç metnin onaltılık yazımının
    // özetinden farklıdır (ürünün taahhüdü ham baytlar üzerindedir).
    // SHA-256(00 ff): bağımsız araçla hesaplanmış değer.
    let ham = ozet("00ff");
    assert_eq!(
        ham,
        "32|06eb7d6a69ee19e5fbdf749018d3d2abfa04bcbd1365db312eb86dc7169389b8"
    );
    let metin = calistir("yazım \"00ff\" olsun\nyazımın sha256 özeti yaz\n");
    assert_ne!(ham[3..], metin[0]);

    // Metnin özeti ile UTF-8 baytlarının özeti aynı değerdir; biri onaltılık
    // Metin, öteki 32 baytlık Baytlar.
    let cikti = calistir(
        "metin \"çğ\" olsun\nbaytlar_hali metnin utf8 baytları olsun\nözet baytlar_halinin sha256 baytları olsun\nözetin onaltılık karşılığı yaz\nmetnin sha256 özeti yaz\n",
    );
    assert_eq!(cikti[0], cikti[1]);
}

#[test]
fn birlestirilmis_girdi_tek_seferde_ozetlenir() {
    // Ürünün taahhüdü: etiket ‖ açık ‖ nonce birleşiminin özeti.
    let cikti = calistir(
        "etiket \"x/\" olsun\nbaş etiketin utf8 baytları olsun\nbir \"0102\" onaltılık baytları olsun\niki \"0304\" onaltılık baytları olsun\ngirdi baş ile bir ile iki olsun\nözet girdinin sha256 baytları olsun\ntek \"782f01020304\" onaltılık baytları olsun\nbeklenen tekin sha256 baytları olsun\nözet beklenene eşitse\n    \"eşit\" yaz\n",
    );
    assert_eq!(cikti, ["eşit"]);
}

#[test]
fn esitlik_sonucu_degismez() {
    let cikti = calistir(
        "bir \"0102\" onaltılık baytları olsun\naynı \"0102\" onaltılık baytları olsun\nson \"0103\" onaltılık baytları olsun\nilk \"ff02\" onaltılık baytları olsun\nuzun \"010203\" onaltılık baytları olsun\nboşluk boş baytlar olsun\nbir aynıya eşitse\n    \"aynı\" yaz\nbir sona eşit değilse\n    \"son bayt\" yaz\nbir ilke eşit değilse\n    \"ilk bayt\" yaz\nbir uzuna eşit değilse\n    \"boy\" yaz\nboşluk boşluğa eşitse\n    \"boş\" yaz\nbir boşluğa eşit değilse\n    \"boş değil\" yaz\n",
    );
    assert_eq!(
        cikti,
        ["aynı", "son bayt", "ilk bayt", "boy", "boş", "boş değil"]
    );
}

#[test]
fn ozet_saf_yetkinliksiz_ve_iz_olay_yazmaz() {
    let saf = "girdi \"616263\" onaltılık baytları olsun\nözet girdinin sha256 baytları olsun\nözetin bayt sayısı yaz\n";
    let sabit = "\"32\" yaz\n";
    let iz = |kaynak: &str| {
        let program = kaynagi_derle(kaynak).expect("yetkinliksiz derlenmeli");
        let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
        yorumlayici::calistir_io(&program, &mut kaydeden).unwrap();
        kaydeden.iz_metni().unwrap()
    };
    assert_eq!(iz(saf), iz(sabit), "özet IO izine olay yazmamalı");
}

#[test]
fn derleme_tanilari() {
    // Özet yalnız Baytlar üzerindedir; Metin için `sha256 özeti` vardır.
    let hata = kaynagi_derle("metin \"a\" olsun\nözet metnin sha256 baytları olsun\n")
        .expect_err("Metin reddedilmeli");
    assert_eq!(hata.kod, "T014", "{hata:?}");
}

// --- Rastgele bayt (ADR-189) ---

fn rastgele_programi() -> dil::agac::Program {
    kaynagi_derle("değer 32 rastgele bayt olsun\ndeğerin onaltılık karşılığı yaz\n")
        .expect("rastgele bayt derlenmeli")
}

#[test]
fn rastgele_bayt_kriptografi_intrinsicine_iner() {
    use dil::agac::{Cumle, Ifade};
    use dil::intrinsic::{self, Yetkinlik, RASTGELE_BAYTLAR};
    let program = rastgele_programi();
    let Cumle::Olsun { deger, .. } = &program.cumleler[0] else {
        panic!("atama bekleniyordu")
    };
    let Ifade::Intrinsic { kimlik, argumanlar } = deger.turu() else {
        panic!("intrinsic bekleniyordu: {deger:?}")
    };
    assert_eq!(kimlik, RASTGELE_BAYTLAR);
    assert_eq!(argumanlar.len(), 1);
    assert_eq!(
        intrinsic::tanim(RASTGELE_BAYTLAR).expect("kayıt").yetkinlik,
        Yetkinlik::Kriptografi
    );
}

#[test]
fn rastgele_bayt_hermetik_profilde_deterministik_ve_boyu_dogrudur() {
    let kaynak = "bir 32 rastgele bayt olsun\niki 32 rastgele bayt olsun\nadet 5 olsun\nüç adet rastgele bayt olsun\nbirin bayt sayısı yaz\nüçün bayt sayısı yaz\nbir ikiye eşit değilse\n    \"farklı\" yaz\nbirin onaltılık karşılığı yaz\n";
    let ilk = calistir(kaynak);
    assert_eq!(&ilk[..3], ["32", "5", "farklı"]);
    assert_eq!(ilk[3].len(), 64);
    assert_eq!(ilk, calistir(kaynak), "zee-io-1: aynı program aynı baytlar");
}

#[test]
fn rastgele_bayt_boy_siniri_calisma_hatasidir() {
    for adet in ["0", "65537"] {
        let program = kaynagi_derle(&format!(
            "adet {adet} olsun\ndeğer adet rastgele bayt olsun\n"
        ))
        .expect("derlenmeli");
        let mut io = ToplayanIo::yeni(Vec::new());
        let hata = yorumlayici::calistir_io(&program, &mut io).expect_err("sınır dışı boy");
        assert_eq!(hata.kod, "C028", "{hata:?}");
        assert!(hata.mesaj.contains("1 ile 65536"), "{}", hata.mesaj);
    }
    let cikti =
        calistir("adet 65536 olsun\ndeğer adet rastgele bayt olsun\ndeğerin bayt sayısı yaz\n");
    assert_eq!(cikti, ["65536"]);
}

#[test]
fn rastgele_bayt_yetkinlik_kapaliyken_reddedilir() {
    use dil::yetkinlik::YetkinlikPolitikasi;
    use dil::yorumlayici::PolitikaliIo;
    let program = rastgele_programi();
    let mut io =
        PolitikaliIo::politikali(ToplayanIo::yeni(Vec::new()), YetkinlikPolitikasi::kapali());
    let hata = yorumlayici::calistir_io(&program, &mut io).expect_err("kapalı politika");
    assert_eq!(hata.kod, "C028", "{hata:?}");
}

#[test]
fn rastgele_bayt_ize_yazilir_ve_ayni_degerle_yeniden_oynar() {
    use dil::yorumlayici::IzYenidenOynatici;
    let program = rastgele_programi();
    let mut kaydeden = IzKaydedenIo::yeni(ToplayanIo::yeni(Vec::new()));
    yorumlayici::calistir_io(&program, &mut kaydeden).expect("kayıt");
    let iz = kaydeden.iz_metni().expect("iz");
    assert!(iz.contains("rastgele_baytlar"), "{iz}");
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz");
    yorumlayici::calistir_io(&program, &mut oynatici).expect("yeniden oynatma");
    oynatici.bitir().expect("iz tükenmeli");
}

#[test]
fn rastgele_bayt_derleme_tanilari() {
    let hata = kaynagi_derle("değer \"otuz\" rastgele bayt olsun\n").expect_err("Metin boy");
    assert_eq!(hata.kod, "T034", "{hata:?}");
}
