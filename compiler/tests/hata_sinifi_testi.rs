//! K-462 (RFC-0052, ADR-194, spec/15 §3a): `hatanın sınıfı` — `kod` ve
//! `tür`den türetilen kapalı karar alanı. Sınıf saklanmaz; var olan çıktılar
//! değişmez. Tablonun kaynakla eşliği `yorumlayici::hata_sinifi` birim
//! testlerindedir; burada dil yüzeyi ve gerçek hatalar sınanır.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, ToplayanIo};

fn calistir(kaynak: &str) -> Vec<String> {
    let program = kaynagi_derle(kaynak).expect("K-462 kaynağı derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    yorumlayici::calistir_io(&program, &mut io).expect("K-462 programı çalışmalı");
    io.cikti
}

const MUHUR: &str = "ham \"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f\" onaltılık baytları olsun\nanahtar hamın sırrı olsun\nnonce \"000000070000000000000001\" onaltılık baytları olsun\nüst \"0a0b0c0d\" onaltılık baytları olsun\nyük \"ekran\" utf8 baytları olsun\nmühürlü anahtar nonce üst yük ile chacha20 mühürlemeyi dene olsun\nmühürlü başarılıysa\n    mühür mühürlünün değeri olsun\n    başka \"0a0b0c0e\" onaltılık baytları olsun\n    oynanmış anahtar nonce başka mühür ile chacha20 açmayı dene olsun\n    oynanmış başarısızsa\n        ret oynanmışın hatası olsun\n        retin sınıfı yaz\n";

#[test]
fn gercek_hatalar_siniflanir() {
    let cikti = calistir(
        "bozuk \"zz\" onaltılık baytlarını almayı dene olsun\nbozuk başarısızsa\n    hata bozuğun hatası olsun\n    hatanın sınıfı yaz\nbüyük \"AAAA\" base64 baytlarını almayı dene olsun\nsayı \"12x\" sayısını almayı dene olsun\nsayı başarısızsa\n    sorun sayının hatası olsun\n    sorunun sınıfı yaz\n",
    );
    assert_eq!(cikti, ["kalıcı", "kalıcı"]);
    assert_eq!(calistir(MUHUR), ["güvenlik"]);
}

#[test]
fn programin_kendi_hatasi_belirsizdir() {
    let cikti = calistir(
        "işlem kuyruğa yaz\n    boş_yeri TamSayı olarak al\n    Metin sonucu döndürür\n\n    boş_yer 0 dan büyükse\n        \"yazıldı\" döndür\n    \"C030\" kodlu \"dolu\" hatasını döndür\n\ndolu 0 ile kuyruğa yaz olsun\ndolu başarısızsa\n    hata dolunun hatası olsun\n    hatanın sınıfı yaz\n",
    );
    // Program derleyicinin kodunu taklit etse de `tür` taşımayan C030
    // tabloda yoktur; sessizce "geçici" sayılmaz.
    assert_eq!(cikti, ["belirsiz"]);
}

#[test]
fn sinif_karsilastirilir_ve_var_olan_ciktilar_degismez() {
    let cikti = calistir(
        "bozuk \"zz\" onaltılık baytlarını almayı dene olsun\nbozuk başarısızsa\n    hata bozuğun hatası olsun\n    sınıf hatanın sınıfı olsun\n    sınıf \"kalıcı\" ya eşitse\n        \"vazgeç\" yaz\n    hatanın kodu yaz\n    hatanın verisi yaz\n    hatanın json metni yaz\n",
    );
    assert_eq!(cikti[0], "vazgeç");
    assert_eq!(cikti[1], "C032");
    for satir in &cikti[2..] {
        assert!(!satir.contains("sınıf"), "sınıf saklanmamalı: {satir}");
        assert!(!satir.contains("kalıcı"), "sınıf saklanmamalı: {satir}");
    }
}

#[test]
fn yapi_alani_sinif_etkilenmez() {
    let cikti = calistir(
        "yapı Öğrenci\n    sınıf Metin\n\nayşe yeni Öğrenci olsun\nayşenin sınıfı \"5-A\" olsun\nayşenin sınıfı yaz\n",
    );
    assert_eq!(cikti, ["5-A"]);
}

#[test]
fn hata_olmayan_degerde_tur_tanisi() {
    let tani =
        kaynagi_derle("ad \"Ayşe\" olsun\nadın sınıfı yaz\n").expect_err("Metin'in sınıfı yoktur");
    assert_eq!(tani.kod, "T014", "{tani:?}");
}
