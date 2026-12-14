//! K-404. Saat ileri geri oynasa da sıra yalnız ortak depodan gelir.
use super::*;

fn form(depo: &mut WebGuvenligi, onek: &str) {
    depo.istegi_baslat_kimlikle(None, "yerel", 10).unwrap();
    let (csrf, _) = depo.csrf_belirteci(10, || Ok(onek.into())).unwrap();
    depo.denetle(&RotaErisimi::HerkeseAcik, Some(&csrf), true, 10)
        .unwrap();
}

fn giris(depo: &mut WebGuvenligi, kullanici: &str, belirtec: &str) {
    depo.oturum_ac(kullanici.into(), "üye".into(), 10, || Ok(belirtec.into()))
        .unwrap();
}

#[test]
fn oturumsuz_sifirlama_bos_listede_bile_eski_girisi_keser_ve_otekini_korur() {
    let mut sifirla = WebGuvenligi::yeni();
    let mut bekleyen = sifirla.clone();
    let mut diger = sifirla.clone();
    let mut geciken_iptal = sifirla.clone();
    form(&mut geciken_iptal, "parola");
    geciken_iptal
        .kullanici_oturumlarini_iptal_et("ali")
        .unwrap();
    form(&mut bekleyen, "a");
    form(&mut diger, "b");
    giris(&mut bekleyen, "ali", "eski");
    giris(&mut diger, "veli", "diger");
    assert!(sifirla.kullanici_oturumlarini_iptal_et("ali").is_err());
    form(&mut sifirla, "c");
    assert!(sifirla.kullanici_oturumlarini_iptal_et("").is_err());
    assert!(sifirla
        .kullanici_oturumlarini_iptal_et(&"ç".repeat(513))
        .is_err());
    assert_eq!(sifirla.kullanici_oturumlarini_iptal_et("ali"), Ok(1));
    assert_eq!(sifirla.kullanici_oturumlarini_iptal_et("ali"), Ok(0));
    sifirla.istegi_tamamla(9).unwrap();
    assert!(bekleyen.istegi_tamamla(11).is_err());
    assert_eq!(bekleyen.oturum_bilgisi(11), None);
    assert!(geciken_iptal.istegi_tamamla(11).is_err());
    diger.istegi_tamamla(11).unwrap();
    assert!(sifirla
        .kullanici_oturumlarini_listele("ali", 11)
        .unwrap()
        .is_empty());
    assert_eq!(
        sifirla
            .kullanici_oturumlarini_listele("veli", 11)
            .unwrap()
            .len(),
        1
    );
    assert!(sifirla.kullanici_oturumlarini_iptal_et("veli").is_err());
}

#[test]
fn geri_alinan_sifirlama_nesli_ilerletmez_ve_daha_yeni_iptali_ezmez() {
    let mut depo = WebGuvenligi::yeni();
    form(&mut depo, "a");
    giris(&mut depo, "ali", "mevcut");
    depo.istegi_tamamla(10).unwrap();
    let mut giren = depo.clone();
    form(&mut giren, "b");
    giris(&mut giren, "ali", "bekleyen");
    form(&mut depo, "c");
    depo.kullanici_oturumlarini_iptal_et("ali").unwrap();
    depo.istegi_geri_al();
    form(&mut depo, "d");
    depo.kullanici_oturumlarini_iptal_et("ali").unwrap();
    giris(&mut depo, "ali", "donen");
    let commit = depo.istegi_tamamla(10).unwrap();
    let mut diger = depo.clone();
    form(&mut diger, "e");
    diger.kullanici_oturumlarini_iptal_et("veli").unwrap();
    diger.istegi_tamamla(10).unwrap();
    depo.commiti_geri_al(commit).unwrap();
    giren.istegi_tamamla(10).unwrap();
    let liste = giren.kullanici_oturumlarini_listele("ali", 10).unwrap();
    assert_eq!(liste.len(), 2);
    for belirtec in ["mevcut", "bekleyen"] {
        assert!(liste.iter().any(|o| o.kimlik == anahtar(belirtec)));
    }

    // Eski bir çıkışın telafisi daha sonra topluca iptal edilen oturumu diriltemez.
    depo.istegi_baslat_kimlikle(Some("mevcut"), "yerel", 10)
        .unwrap();
    depo.oturum_kapat();
    let cikis = depo.istegi_tamamla(10).unwrap();
    form(&mut giren, "f");
    giren.kullanici_oturumlarini_iptal_et("ali").unwrap();
    let eski = giren.istegi_tamamla(10).unwrap();
    form(&mut diger, "g");
    diger.kullanici_oturumlarini_iptal_et("ali").unwrap();
    diger.istegi_tamamla(10).unwrap();
    assert!(depo.commiti_geri_al(cikis).is_err());
    assert!(giren.commiti_geri_al(eski).is_err());
    assert!(depo
        .kullanici_oturumlarini_listele("ali", 10)
        .unwrap()
        .is_empty());
}

#[test]
fn nesil_siniri_ve_sayac_tasmasi_eski_istegi_acmaz() {
    let mut durum = DepoDurumu::default();
    let eski = (0..AZAMI_OTURUM_SAYISI)
        .map(|n| format!("hesap-{n}"))
        .collect();
    durum.nesilleri_ilerlet(&eski).unwrap();
    durum.degisiklik_sirasi = 1;
    durum.nesli_denetle("yeni", 0).unwrap();
    let yeni = BTreeSet::from(["yeni".to_string()]);
    let geri = durum.nesilleri_ilerlet(&yeni).unwrap().unwrap();
    assert_eq!(durum.nesiller.as_ref().unwrap().son.len(), 1);
    assert!(durum.nesli_denetle("hesap-1", 0).is_err());
    durum.nesli_denetle("hesap-1", 1).unwrap();
    assert!(durum.nesli_denetle("yeni", 1).is_err());
    durum.nesilleri_geri_al(&geri).unwrap();
    durum.nesli_denetle("yeni", 0).unwrap();
    assert!(durum.nesli_denetle("hesap-1", 0).is_err());
    durum.degisiklik_sirasi = u64::MAX;
    let onceki = durum.clone();
    assert!(durum.nesilleri_ilerlet(&yeni).is_err());
    assert_eq!(durum, onceki);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kalici_sifirlama_v1_gocu_geri_alma_yeniden_baslatma_ve_bozuk_nesil_reddi() {
    let yol = gecici_depo_yolu("k404");
    let mut depo = WebGuvenligi::kalici(&yol);
    form(&mut depo, "koru");
    giris(&mut depo, "diger", "korunan");
    depo.rate_limit_artir(RateLimitTuru::Giris, "parola", 10)
        .unwrap();
    depo.istegi_tamamla(10).unwrap();
    form(&mut depo, "ilk");
    let oku =
        || serde_json::from_slice::<serde_json::Value>(&std::fs::read(&yol).unwrap()).unwrap();
    let once = oku();
    assert_eq!(once["bicim_surumu"], 1);
    assert!(once.get("nesiller").is_none());
    depo.kullanici_oturumlarini_iptal_et("hesap").unwrap();
    let commit = depo.istegi_tamamla(10).unwrap();
    let sonra = oku();
    assert_eq!(sonra["bicim_surumu"], 2);
    assert_eq!(sonra["oranlar"], once["oranlar"]);
    assert_eq!(
        sonra["oturumlar"][anahtar("korunan")],
        once["oturumlar"][anahtar("korunan")]
    );
    assert_eq!(sonra["oturumlar"][anahtar("korunan")]["kullanici"], "diger");
    depo.commiti_geri_al(commit).unwrap();
    assert_eq!(oku()["bicim_surumu"], 1);

    let mut yeni = WebGuvenligi::kalici_bellek_oranli(&yol);
    form(&mut depo, "son");
    depo.kullanici_oturumlarini_iptal_et("hesap").unwrap();
    depo.istegi_tamamla(10).unwrap();
    let kayit = oku();
    assert!(!kayit.to_string().contains("hesap"));
    assert!(kayit["nesiller"]["son"][anahtar("hesap")].is_u64());
    yeni.istegi_baslat_kimlikle(Some("son"), "yerel", 11)
        .unwrap();
    giris(&mut yeni, "hesap", "gecerli");
    yeni.istegi_tamamla(11).unwrap();
    for bozuk in [
        serde_json::Value::Null,
        serde_json::json!({"taban":0, "son":{"eksik":1}}),
        serde_json::json!({"taban":0, "son":{(anahtar("hesap")):u64::MAX}}),
    ] {
        let mut degisen = kayit.clone();
        degisen["nesiller"] = bozuk;
        std::fs::write(&yol, serde_json::to_vec(&degisen).unwrap()).unwrap();
        yeni.istegi_baslat_kimlikle(None, "salt-anonim", 10)
            .unwrap();
        assert!(yeni
            .istegi_baslat_kimlikle(Some("gecerli"), "yerel", 10)
            .is_err());
    }
    gecici_depoyu_sil(&yol);
}

#[test]
fn kullanici_siniri_her_istekte_yenilenir_tahliye_gecikmis_girisi_acmaz() {
    let mut depo = WebGuvenligi::yeni();
    let mut bekleyen = depo.clone();
    form(&mut bekleyen, "eski");
    giris(&mut bekleyen, "0/0", "gecikmis");
    for donem in 0..3 {
        form(&mut depo, &format!("form-{donem}"));
        for sira in 0..AZAMI_OTURUM_SAYISI {
            let kullanici = format!("{donem}/{sira}");
            assert_eq!(depo.kullanici_oturumlarini_iptal_et(&kullanici), Ok(1));
        }
        assert_eq!(
            depo.kullanici_oturumlarini_iptal_et(&format!("{donem}/0")),
            Ok(0)
        );
        assert!(depo.kullanici_oturumlarini_iptal_et("yeni-hedef").is_err());
        depo.istegi_tamamla(10).unwrap();
        depo.depo
            .guncelle(|durum| {
                let kayitlar = &durum.nesiller.as_ref().unwrap().son;
                assert_eq!(kayitlar.len(), AZAMI_OTURUM_SAYISI);
                assert_eq!(kayitlar.contains_key(&anahtar("0/0")), donem == 0);
                Ok(())
            })
            .unwrap();
    }
    assert!(bekleyen.istegi_tamamla(10).is_err());
    form(&mut depo, "guncel");
    giris(&mut depo, "0/0", "duzgun");
    depo.istegi_tamamla(10).unwrap();
    assert_eq!(
        depo.kullanici_oturumlarini_listele("0/0", 10)
            .unwrap()
            .len(),
        1
    );
}
