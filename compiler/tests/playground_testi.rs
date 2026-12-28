//! Playground çekirdeği (wasm_api) — doğal derlemede aynı determinizm.

use dil::wasm_api::playgroundda_calistir;
use std::sync::{Mutex, MutexGuard};

static ABI_TEST_KILIDI: Mutex<()> = Mutex::new(());

fn abi_test_kilidi() -> MutexGuard<'static, ()> {
    match ABI_TEST_KILIDI.lock() {
        Ok(kilit) => kilit,
        Err(zehirli) => zehirli.into_inner(),
    }
}

fn abi_girdisi(baytlar: &[u8]) -> (*mut u8, usize) {
    if baytlar.is_empty() {
        return (std::ptr::null_mut(), 0);
    }
    let ptr = dil::wasm_api::dil_bellek_ayir(baytlar.len());
    assert!(!ptr.is_null(), "ABI girdi tamponu ayrılmalı");
    // SAFETY: ABI tam `baytlar.len()` büyüklüğünde canlı tampon döndürdü;
    // kaynak ve hedef çakışmıyor.
    unsafe { std::ptr::copy_nonoverlapping(baytlar.as_ptr(), ptr, baytlar.len()) };
    (ptr, baytlar.len())
}

fn abi_sonucunu_oku_ve_birak(ptr: *mut u8) -> String {
    assert!(!ptr.is_null(), "ABI sonuç tamponu ayırabilmeli");
    let toplam = dil::wasm_api::dil_sonuc_tamponu_uzunlugu(ptr);
    assert!(toplam >= 4, "sonuç kaydı başlığı kapsamalı");
    // SAFETY: sorgu pointer'ın canlı sonuç tamponu olduğunu ve exact toplam
    // boyunu doğruladı; tampon bu okuma boyunca bırakılmıyor.
    let baytlar = unsafe { std::slice::from_raw_parts(ptr, toplam) };
    let govde_uzunlugu = u32::from_le_bytes(baytlar[..4].try_into().expect("dört bayt")) as usize;
    assert_eq!(govde_uzunlugu, toplam - 4);
    let sonuc = std::str::from_utf8(&baytlar[4..])
        .expect("ABI her zaman UTF-8 sonuç üretmeli")
        .to_string();
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(ptr, toplam),
        dil::wasm_api::DIL_ABI_BASARILI
    );
    sonuc
}

#[test]
fn merhaba_calisir() {
    let cikti = playgroundda_calistir("\"Dünyaya merhaba\" yaz\n", "", 42);
    assert_eq!(cikti, "Dünyaya merhaba");
}

#[test]
fn girdiler_satir_satir() {
    let kaynak = "\"Adın ne?\" diye sor\n\"Merhaba \" ile yanıt yaz\n";
    let cikti = playgroundda_calistir(kaynak, "Zeynep", 1);
    assert_eq!(cikti, "Adın ne?\nMerhaba Zeynep");
}

#[test]
fn playground_kaynagi_derlemeden_once_kendi_butcesinde_reddeder() {
    let sinir = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .playground()
        .kaynak_bayti();
    let sinirda = " ".repeat(sinir);
    assert_eq!(playgroundda_calistir(&sinirda, "", 1), "");
    let kaynak = format!("{sinirda} ");
    assert_eq!(
        playgroundda_calistir(&kaynak, "", 1),
        format!(
            "PLAYGROUND SINIR HATASI: kaynak {} bayt; sınır {} bayt.",
            sinir + 1,
            sinir
        )
    );
}

#[test]
fn playground_soru_girdisini_satir_toplamadan_once_sinirlar() {
    let sinirlar = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.playground();
    let sinirda_bayt = "a".repeat(sinirlar.girdi_bayti());
    assert_eq!(
        playgroundda_calistir("\"sınırda\" yaz\n", &sinirda_bayt, 1),
        "sınırda"
    );
    let cok_bayt = "a".repeat(sinirlar.girdi_bayti() + 1);
    assert!(playgroundda_calistir("\"çalışmamalı\" yaz\n", &cok_bayt, 1)
        .starts_with("PLAYGROUND SINIR HATASI: soru girdisi 1048577 bayt;"));

    let sinirda = "\n".repeat(sinirlar.girdi_satiri());
    assert_eq!(
        playgroundda_calistir("\"sınırda\" yaz\n", &sinirda, 1),
        "sınırda"
    );
    let cok_satir = "\n".repeat(sinirlar.girdi_satiri() + 1);
    assert!(
        playgroundda_calistir("\"çalışmamalı\" yaz\n", &cok_satir, 1)
            .starts_with("PLAYGROUND SINIR HATASI: soru girdisi 4097 satır;")
    );
}

#[test]
fn hata_raporu_turkce() {
    let cikti = playgroundda_calistir("bilinmeyeni yaz\n", "", 1);
    assert!(cikti.contains("HATA A001"), "{}", cikti);
    assert!(cikti.contains("dil hata A001"));
}

#[test]
fn testler_de_kosulur() {
    let kaynak = "test \"bir birdir\"\n    1 1 e eşit olmalı\n\n\"selam\" yaz\n";
    let cikti = playgroundda_calistir(kaynak, "", 1);
    assert!(cikti.contains("selam"));
    assert!(cikti.contains("testler: 1 / 1 geçti"), "{}", cikti);
}

#[test]
fn tohum_deterministik() {
    let kaynak = "x 1 ile 100 arasında rastgele sayı olsun\nx yaz\n";
    let a = playgroundda_calistir(kaynak, "", 7);
    let b = playgroundda_calistir(kaynak, "", 7);
    let c = playgroundda_calistir(kaynak, "", 8);
    assert_eq!(a, b, "aynı tohum aynı sonuç");
    assert_ne!(a, c, "farklı tohum farklı sonuç (olasılıkla)");
}

#[test]
fn son_tarih_sanal_beklemeleri_biriktirir() {
    let kaynak = "\
5 saniye içinde
    3 saniye bekle
    3 saniye bekle
    \"bu çıktı yasak\" yaz
yetişmezse
    \"süresinde iptal\" yaz
";
    let cikti = playgroundda_calistir(kaynak, "", 1);
    assert_eq!(cikti, "süresinde iptal");
}

#[test]
fn scheduler_playgroundda_da_ayni_izi_verir() {
    let kaynak = "\
işlem yavaşı yap
    \"yavaş başladı\" yaz
    2 saniye bekle
    \"yavaş bitti\" yaz
    2 döndür
işlem hızlandır
    \"hızlı başladı\" yaz
    1 saniye bekle
    \"hızlı bitti\" yaz
    1 döndür
eşzamanlı olarak
    yavaş yavaşı yap
    hızlı hızlandır
hepsini bekle
";
    let cikti = playgroundda_calistir(kaynak, "", 1);
    assert_eq!(
        cikti,
        "yavaş başladı\nhızlı başladı\nhızlı bitti\nyavaş bitti"
    );
}

/// K-531: host hata durumunu metinden çıkarmaz; ABI durum kodu ve tanı
/// başlangıcı verir. Dönen üçlü: (durum, tanı başlangıcı, metin).
fn abi_calistir_durumlu(kaynak: &str) -> (u32, usize, String) {
    let (ptr, uzunluk) = abi_girdisi(kaynak.as_bytes());
    let sonuc = dil::wasm_api::dil_calistir(ptr, uzunluk, std::ptr::null(), 0, 5);
    let durum = dil::wasm_api::dil_sonuc_durumu(sonuc);
    let tani = dil::wasm_api::dil_sonuc_tani_baslangici(sonuc);
    let metin = abi_sonucunu_oku_ve_birak(sonuc);
    assert_eq!(
        dil::wasm_api::dil_sonuc_durumu(sonuc),
        dil::wasm_api::DIL_SONUC_BILINMIYOR,
        "bırakılan tamponun durumu okunamaz"
    );
    assert_eq!(dil::wasm_api::dil_sonuc_tani_baslangici(sonuc), 0);
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(ptr, uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );
    (durum, tani, metin)
}

#[test]
fn cabi_sonuc_durumu_metinden_bagimsizdir() {
    let _kilit = abi_test_kilidi();
    // Program çıktısı tanıya benzese de koşu başarılıdır.
    let (durum, tani, metin) = abi_calistir_durumlu("\"HATA değil, örnek metin\" yaz\n");
    assert_eq!(durum, dil::wasm_api::DIL_SONUC_BASARILI);
    assert_eq!(metin, "HATA değil, örnek metin");
    assert_eq!(tani, metin.len(), "tanı yoksa başlangıç gövde sonudur");

    // Derleme tanısı: gövdenin tamamı tanıdır.
    let (durum, tani, metin) = abi_calistir_durumlu("bilinmeyeni yaz\n");
    assert_eq!(durum, dil::wasm_api::DIL_SONUC_TANI);
    assert_eq!(tani, 0);
    assert!(metin.starts_with("HATA A001"), "{metin}");

    // Çalışma zamanı tanısı: önceki program çıktısı tanıdan ayrılır.
    let bolme = include_str!("../../regression/runtime/sifira-bolme.dil");
    let (durum, tani, metin) =
        abi_calistir_durumlu(&format!("\"HATA A001 gibi görünen çıktı\" yaz\n{bolme}"));
    assert_eq!(durum, dil::wasm_api::DIL_SONUC_TANI);
    assert_eq!(&metin[..tani], "HATA A001 gibi görünen çıktı\n");
    assert!(metin[tani..].starts_with("HATA C003"), "{metin}");

    // ABI reddi ve girdi tamponu.
    let asiri = dil::wasm_api::dil_playground_kaynak_bayti() + 1;
    let ptr = dil::wasm_api::dil_bellek_ayir(asiri);
    assert!(!ptr.is_null());
    let sonuc = dil::wasm_api::dil_calistir(ptr, asiri, std::ptr::null(), 0, 5);
    assert_eq!(
        dil::wasm_api::dil_sonuc_durumu(sonuc),
        dil::wasm_api::DIL_SONUC_ABI_HATASI
    );
    assert_eq!(dil::wasm_api::dil_sonuc_tani_baslangici(sonuc), 0);
    assert_eq!(
        dil::wasm_api::dil_sonuc_durumu(ptr),
        dil::wasm_api::DIL_SONUC_BILINMIYOR,
        "girdi tamponu sonuç durumu taşımaz"
    );
    assert!(abi_sonucunu_oku_ve_birak(sonuc).starts_with("WASM ABI HATASI:"));
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(ptr, asiri),
        dil::wasm_api::DIL_ABI_BASARILI
    );
    assert_eq!(
        dil::wasm_api::dil_sonuc_durumu(std::ptr::null()),
        dil::wasm_api::DIL_SONUC_BILINMIYOR
    );

    // Hostlar durumu koddan okur; çıktı metninde "HATA" aramaz.
    for yol in [
        "playground/sablon.html",
        "dogfood/zeedili-com/static/zee-motor.js",
    ] {
        let host = depo_metni(yol);
        assert!(host.contains("dil_sonuc_durumu"), "{yol}");
        assert!(host.contains("dil_sonuc_tani_baslangici"), "{yol}");
        assert!(!host.contains("includes(\"HATA \")"), "{yol}");
        assert!(!host.contains("(HATA |WASM ABI HATASI:"), "{yol}");
    }
}

#[test]
fn cabi_katmani_gidis_donus() {
    let _kilit = abi_test_kilidi();
    assert_eq!(
        dil::wasm_api::dil_abi_surumu(),
        dil::wasm_api::DIL_ABI_SURUMU
    );
    let kaynak = "\"merhaba\" yaz\n".as_bytes();
    let (kaynak_ptr, kaynak_uzunluk) = abi_girdisi(kaynak);
    let sonuc = dil::wasm_api::dil_calistir(kaynak_ptr, kaynak_uzunluk, std::ptr::null(), 0, 5);
    assert_eq!(abi_sonucunu_oku_ve_birak(sonuc), "merhaba");
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(kaynak_ptr, kaynak_uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );
}

#[test]
fn cabi_playground_limitlerini_hosta_bildirir_ve_kopyalamadan_reddeder() {
    let _kilit = abi_test_kilidi();
    let sinirlar = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.playground();
    assert_eq!(
        dil::wasm_api::dil_playground_kaynak_bayti(),
        sinirlar.kaynak_bayti()
    );
    assert_eq!(
        dil::wasm_api::dil_playground_girdi_bayti(),
        sinirlar.girdi_bayti()
    );
    assert_eq!(
        dil::wasm_api::dil_playground_girdi_satiri(),
        sinirlar.girdi_satiri()
    );

    for (kaynak_mi, uzunluk) in [
        (true, sinirlar.kaynak_bayti() + 1),
        (false, sinirlar.girdi_bayti() + 1),
    ] {
        let ptr = dil::wasm_api::dil_bellek_ayir(uzunluk);
        assert!(!ptr.is_null());
        let sonuc = if kaynak_mi {
            dil::wasm_api::dil_calistir(ptr, uzunluk, std::ptr::null(), 0, 1)
        } else {
            dil::wasm_api::dil_calistir(std::ptr::null(), 0, ptr, uzunluk, 1)
        };
        assert!(abi_sonucunu_oku_ve_birak(sonuc).contains("playground tür bütçesini aşıyor"));
        assert_eq!(
            dil::wasm_api::dil_bellek_birak(ptr, uzunluk),
            dil::wasm_api::DIL_ABI_BASARILI
        );
    }
}

#[test]
fn cabi_kayit_disi_pointer_uzunluk_ve_tasmayi_reddeder() {
    let _kilit = abi_test_kilidi();
    assert!(dil::wasm_api::dil_bellek_ayir(0).is_null());
    assert!(dil::wasm_api::dil_bellek_ayir(usize::MAX).is_null());

    for (ptr, uzunluk) in [
        (std::ptr::null(), 1),
        (std::ptr::dangling::<u8>(), usize::MAX),
        (usize::MAX as *const u8, 1),
    ] {
        let sonuc = dil::wasm_api::dil_calistir(ptr, uzunluk, std::ptr::null(), 0, 1);
        assert!(abi_sonucunu_oku_ve_birak(sonuc).starts_with("WASM ABI HATASI: kaynak:"));
    }

    let (ptr, uzunluk) = abi_girdisi(b"\"guvenli\" yaz\n");
    let yanlis = dil::wasm_api::dil_calistir(ptr, uzunluk + 1, std::ptr::null(), 0, 1);
    assert!(abi_sonucunu_oku_ve_birak(yanlis).contains("birebir eşleşmiyor"));
    let ic_pointer =
        dil::wasm_api::dil_calistir(ptr.wrapping_add(1), uzunluk - 1, std::ptr::null(), 0, 1);
    assert!(abi_sonucunu_oku_ve_birak(ic_pointer).contains("canlı bir tampon değil"));
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(ptr, uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );
}

#[test]
fn cabi_gecersiz_utf8i_sessizce_bos_metne_cevirmez() {
    let _kilit = abi_test_kilidi();
    let (kaynak_ptr, kaynak_uzunluk) = abi_girdisi(&[0xff, 0xfe]);
    let sonuc = dil::wasm_api::dil_calistir(kaynak_ptr, kaynak_uzunluk, std::ptr::null(), 0, 1);
    assert_eq!(
        abi_sonucunu_oku_ve_birak(sonuc),
        "WASM ABI HATASI: kaynak geçerli UTF-8 değil"
    );
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(kaynak_ptr, kaynak_uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );

    let (girdi_ptr, girdi_uzunluk) = abi_girdisi(&[b'a', 0x80]);
    let sonuc = dil::wasm_api::dil_calistir(std::ptr::null(), 0, girdi_ptr, girdi_uzunluk, 1);
    assert_eq!(
        abi_sonucunu_oku_ve_birak(sonuc),
        "WASM ABI HATASI: girdi geçerli UTF-8 değil"
    );
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(girdi_ptr, girdi_uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );
}

#[test]
fn cabi_yanlis_ve_cift_birakmada_sahipligi_korur() {
    let _kilit = abi_test_kilidi();
    let (ptr, uzunluk) = abi_girdisi(b"abc");
    assert_eq!(dil::wasm_api::dil_sonuc_tamponu_uzunlugu(ptr), 0);
    assert_eq!(dil::wasm_api::dil_bellek_birak(ptr, uzunluk + 1), 0);
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(ptr, uzunluk),
        dil::wasm_api::DIL_ABI_BASARILI
    );
    assert_eq!(dil::wasm_api::dil_bellek_birak(ptr, uzunluk), 0);
    assert_eq!(
        dil::wasm_api::dil_bellek_birak(std::ptr::null_mut(), 0),
        dil::wasm_api::DIL_ABI_BASARILI
    );
    assert_eq!(dil::wasm_api::dil_bellek_birak(std::ptr::null_mut(), 1), 0);

    assert!(dil::wasm_api::dil_bellek_ayir(16 * 1024 * 1024 + 5).is_null());
    let tamponlar: Vec<_> = (0..8)
        .map(|_| {
            let ptr = dil::wasm_api::dil_bellek_ayir(1);
            assert!(!ptr.is_null());
            ptr
        })
        .collect();
    assert!(dil::wasm_api::dil_bellek_ayir(1).is_null());
    for ptr in tamponlar {
        assert_eq!(
            dil::wasm_api::dil_bellek_birak(ptr, 1),
            dil::wasm_api::DIL_ABI_BASARILI
        );
    }
}

#[test]
fn cabi_bozuk_cagridan_sonra_tekrar_kullanilabilir() {
    let _kilit = abi_test_kilidi();
    for sira in 0..64 {
        let sonuc = if sira % 2 == 0 {
            dil::wasm_api::dil_calistir(
                std::ptr::dangling::<u8>(),
                sira + 1,
                std::ptr::null(),
                0,
                7,
            )
        } else {
            let (ptr, uzunluk) = abi_girdisi(b"\"ayakta\" yaz\n");
            let sonuc = dil::wasm_api::dil_calistir(ptr, uzunluk, std::ptr::null(), 0, 7);
            assert_eq!(
                dil::wasm_api::dil_bellek_birak(ptr, uzunluk),
                dil::wasm_api::DIL_ABI_BASARILI
            );
            sonuc
        };
        let metin = abi_sonucunu_oku_ve_birak(sonuc);
        if sira % 2 == 0 {
            assert!(metin.starts_with("WASM ABI HATASI:"));
        } else {
            assert_eq!(metin, "ayakta");
        }
    }
}

// K-429: çevrimdışı playground'un gömülü derleyicisi. K-214 tarihçe yeniden
// yazımı metin değişimini base64 içine de uyguladı; `atob` reddetti ve sayfa
// hiç açılmadı. Üretilmiş dosya burada katı base64, wasm başlığı, şablon
// birebirliği ve canlı site wasm'ıyla aynı ABI sürümü yönünden denetlenir.

fn depo_dosyasi(yol: &str) -> Vec<u8> {
    let tam = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(yol);
    std::fs::read(&tam).unwrap_or_else(|hata| panic!("{} okunamadı: {hata}", tam.display()))
}

fn depo_metni(yol: &str) -> String {
    String::from_utf8(depo_dosyasi(yol)).unwrap_or_else(|_| panic!("{yol} UTF-8 değil"))
}

/// RFC 4648 standart alfabe; satır sonu, boşluk ve URL-güvenli alfabe yok.
fn kati_base64_coz(metin: &str) -> Result<Vec<u8>, String> {
    let baytlar = metin.as_bytes();
    if baytlar.is_empty() || !baytlar.len().is_multiple_of(4) {
        return Err(format!("uzunluk 4'ün katı değil: {}", baytlar.len()));
    }
    let deger = |b: u8| -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some(u32::from(b - b'A')),
            b'a'..=b'z' => Some(u32::from(b - b'a') + 26),
            b'0'..=b'9' => Some(u32::from(b - b'0') + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let dolgu = baytlar.iter().rev().take_while(|&&b| b == b'=').count();
    if dolgu > 2 {
        return Err("en çok iki '=' dolgusu olabilir".into());
    }
    let govde = &baytlar[..baytlar.len() - dolgu];
    if let Some(konum) = govde.iter().position(|&b| deger(b).is_none()) {
        let son = (konum + 12).min(metin.len());
        let bas = konum.saturating_sub(12);
        return Err(format!(
            "geçersiz karakter, bayt {konum}: {:?}",
            String::from_utf8_lossy(&baytlar[bas..son])
        ));
    }
    let mut cikti = Vec::with_capacity(baytlar.len() / 4 * 3);
    for parca in baytlar.chunks(4) {
        let mut toplam = 0u32;
        let mut gecerli = 0;
        for &b in parca {
            toplam <<= 6;
            if b != b'=' {
                toplam |= deger(b).unwrap_or(0);
                gecerli += 1;
            }
        }
        let tam = [(toplam >> 16) as u8, (toplam >> 8) as u8, toplam as u8];
        cikti.extend_from_slice(&tam[..gecerli - 1]);
    }
    Ok(cikti)
}

fn leb_u32(baytlar: &[u8], i: &mut usize) -> u32 {
    let mut sonuc = 0u32;
    let mut kaydir = 0;
    loop {
        let b = baytlar[*i];
        *i += 1;
        sonuc |= u32::from(b & 0x7f) << kaydir;
        if b & 0x80 == 0 {
            return sonuc;
        }
        kaydir += 7;
        assert!(kaydir < 35, "LEB128 u32 taşması");
    }
}

fn wasm_adi(baytlar: &[u8], i: &mut usize) -> String {
    let uzunluk = leb_u32(baytlar, i) as usize;
    let ad = String::from_utf8(baytlar[*i..*i + uzunluk].to_vec()).expect("wasm adı UTF-8");
    *i += uzunluk;
    ad
}

fn wasm_sinirlari(baytlar: &[u8], i: &mut usize) {
    let bayrak = baytlar[*i];
    *i += 1;
    leb_u32(baytlar, i);
    if bayrak & 1 != 0 {
        leb_u32(baytlar, i);
    }
}

/// Fonksiyon export'larını ve `dil_abi_surumu` gövdesinin döndürdüğü sabiti çıkarır.
fn wasm_abi_ozeti(wasm: &[u8]) -> (std::collections::BTreeSet<String>, i32) {
    assert!(
        wasm.starts_with(b"\0asm\x01\0\0\0"),
        "wasm sihirli baytı/sürümü yok: {:02x?}",
        &wasm[..wasm.len().min(8)]
    );
    let mut i = 8;
    let mut ice_alinan_fonksiyon = 0u32;
    let mut disa_aktarimlar = std::collections::BTreeMap::new();
    let mut govdeler = Vec::new();
    while i < wasm.len() {
        let kimlik = wasm[i];
        i += 1;
        let boyut = leb_u32(wasm, &mut i) as usize;
        let bolum = &wasm[i..i + boyut];
        i += boyut;
        let mut j = 0;
        match kimlik {
            2 => {
                for _ in 0..leb_u32(bolum, &mut j) {
                    wasm_adi(bolum, &mut j);
                    wasm_adi(bolum, &mut j);
                    let tur = bolum[j];
                    j += 1;
                    match tur {
                        0 => {
                            leb_u32(bolum, &mut j);
                            ice_alinan_fonksiyon += 1;
                        }
                        1 => {
                            j += 1;
                            wasm_sinirlari(bolum, &mut j);
                        }
                        2 => wasm_sinirlari(bolum, &mut j),
                        3 => j += 2,
                        diger => panic!("bilinmeyen import türü {diger}"),
                    }
                }
            }
            7 => {
                for _ in 0..leb_u32(bolum, &mut j) {
                    let ad = wasm_adi(bolum, &mut j);
                    let tur = bolum[j];
                    j += 1;
                    disa_aktarimlar.insert(ad, (tur, leb_u32(bolum, &mut j)));
                }
            }
            10 => {
                for _ in 0..leb_u32(bolum, &mut j) {
                    let uzunluk = leb_u32(bolum, &mut j) as usize;
                    govdeler.push(&bolum[j..j + uzunluk]);
                    j += uzunluk;
                }
            }
            _ => {}
        }
    }
    let (tur, indeks) = disa_aktarimlar["dil_abi_surumu"];
    assert_eq!(tur, 0, "dil_abi_surumu fonksiyon olarak dışa aktarılmalı");
    let govde = govdeler[(indeks - ice_alinan_fonksiyon) as usize];
    // Yerel yok; `i32.const N; end`. N küçük pozitif sabittir (tek bayt sLEB128).
    assert!(
        govde.len() == 4
            && govde[0] == 0
            && govde[1] == 0x41
            && govde[2] < 0x40
            && govde[3] == 0x0b,
        "dil_abi_surumu gövdesi beklenen sabit dönüş değil: {govde:02x?}"
    );
    (disa_aktarimlar.into_keys().collect(), i32::from(govde[2]))
}

#[test]
fn cevrimdisi_playground_gomulu_wasmi_gecerli_ve_site_abisiyle_uyumlu() {
    let html = depo_metni("playground/zee-playground.html");
    let b64 = html
        .split_once("const WASM_B64 = \"")
        .and_then(|(_, kalan)| kalan.split_once('"'))
        .expect("zee-playground.html içinde WASM_B64 literal'i")
        .0;
    let gomulu = kati_base64_coz(b64).unwrap_or_else(|hata| {
        panic!("WASM_B64 geçerli standart base64 değil ({hata}); tarayıcı atob reddeder")
    });
    let (gomulu_aktarimlar, gomulu_abi) = wasm_abi_ozeti(&gomulu);

    let sablon = depo_metni("playground/sablon.html");
    let (sablon_bas, sablon_kalan) = sablon.split_once("__SURUM__").expect("şablonda __SURUM__");
    let (sablon_orta, sablon_son) = sablon_kalan
        .split_once("__WASM_B64__")
        .expect("şablonda __WASM_B64__");
    let bayat = "zee-playground.html güncel sablon.html'den üretilmemiş (playground/olustur.sh)";
    let (surum, kalan) = html
        .strip_prefix(sablon_bas)
        .and_then(|kalan| kalan.split_once(sablon_orta))
        .expect(bayat);
    assert_eq!(kalan.strip_suffix(sablon_son), Some(b64), "{bayat}");
    assert_eq!(
        surum,
        env!("CARGO_PKG_VERSION"),
        "çevrimdışı playground bayat: playground/olustur.sh ile yeniden üretin"
    );

    let site = depo_dosyasi("dogfood/zeedili-com/static/playground/dil.wasm");
    let (site_aktarimlar, site_abi) = wasm_abi_ozeti(&site);

    let beklenen = dil::wasm_api::DIL_ABI_SURUMU as i32;
    assert_eq!(gomulu_abi, beklenen, "gömülü wasm ABI sürümü");
    assert_eq!(site_abi, beklenen, "canlı site wasm ABI sürümü");
    let host_kosulu = format!("wasm.dil_abi_surumu() !== {beklenen}");
    assert!(sablon.contains(&host_kosulu), "şablon host ABI sürümü");
    let motor = depo_metni("dogfood/zeedili-com/static/zee-motor.js");
    assert!(
        motor.contains(&format!("exports.dil_abi_surumu() !== {beklenen}")),
        "site motoru host ABI sürümü"
    );

    // K-599: adres içerik özetini taşır; eski derleyici önbellekten gelmez.
    let ozet = depo_metni("dogfood/zeedili-com/static/playground/dil.wasm.sha256");
    assert!(
        motor.contains(&format!("dil.wasm?v={}'", &ozet[..16])),
        "site motorunun WASM adresi güncel ikilinin özetini taşımalı"
    );
    for host in [&sablon, &motor] {
        assert!(host.contains("BigInt(metin)"), "tohum metinden okunmalı");
    }

    let liste = sablon
        .split_once("gerekliDisAktarimlar = [")
        .and_then(|(_, k)| k.split_once("];"))
        .expect("şablonda gerekli export listesi")
        .0;
    let gerekli: Vec<&str> = liste
        .split(',')
        .map(|ad| ad.trim().trim_matches('"'))
        .filter(|ad| !ad.is_empty())
        .collect();
    assert!(
        gerekli.len() >= 11,
        "gerekli export listesi eksik: {gerekli:?}"
    );
    for ad in &gerekli {
        assert!(
            gomulu_aktarimlar.contains(*ad),
            "gömülü wasm export'u eksik: {ad}"
        );
        assert!(
            site_aktarimlar.contains(*ad),
            "site wasm export'u eksik: {ad}"
        );
    }
}

#[test]
fn kati_base64_cozucu_bozuk_ve_gecerli_girdiyi_ayirir() {
    assert_eq!(kati_base64_coz("AGFzbQ==").unwrap(), b"\0asm");
    assert_eq!(kati_base64_coz("AGFzbQE=").unwrap(), b"\0asm\x01");
    assert_eq!(kati_base64_coz("AGFzbQEA").unwrap(), b"\0asm\x01\0");
    for bozuk in [
        "",
        "AGFzbQ=",
        "AGFz bQ==",
        "AGFzb\u{fc}==",
        "AGFz-Q==",
        "A===",
        "AG=zbQ==",
    ] {
        assert!(kati_base64_coz(bozuk).is_err(), "{bozuk:?} reddedilmeli");
    }
}
