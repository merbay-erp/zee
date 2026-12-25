//! K-163: PostgreSQL yüzeyinin parametre, Sonuç/Hata ve eylem sınırı.

use dil::kaynagi_derle;
use dil::yorumlayici::{self, ToplayanIo, VeritabaniHatasi};

// K-222/GB-022: Bunlar yalnız aşağıdaki izolasyon koşucusunun sağladığı
// geçici sunucuda koşar. Eksik fixture değişkeni başarı/return olamaz.
// `python3 scripts/postgresql-tls-ci.py` on vakayı --ignored ile zorlar.
fn tls_bildirimi(ad: &str) -> dil::veritabani_modeli::VeritabaniBildirimi {
    let degisken = format!("ZEE_POSTGRES_CI_{ad}_URL");
    let hedef = std::env::var(format!("ZEE_POSTGRES_CI_{ad}_HEDEFI"))
        .expect("test yalnız geçici PostgreSQL TLS koşucusuyla çalıştırılmalı");
    let hedef = dil::veritabani_modeli::VeritabaniHedefi::ayristir(&hedef)
        .expect("izole test hedefi geçerli olmalı");
    assert!(hedef.loopback_mi(), "test yalnız loopback fixture kullanır");
    std::env::var(&degisken).expect("fixture bağlantı URL'si zorunlu");
    std::env::var(format!("{degisken}_TLS_CA_PEM")).expect("fixture kökü zorunlu");
    dil::veritabani_modeli::VeritabaniBildirimi {
        hedef,
        baglanti_degiskeni: degisken,
        gocler: "unused".into(),
        istek_baglami_cozucusu: None,
    }
}

fn tls_olumlu_oturum() -> dil::postgresql::PostgresqlOturumu {
    dil::postgresql::PostgresqlOturumu::baglan(&tls_bildirimi("DOGRU"), 0)
        .expect("doğru CA ve localhost SAN ile gerçek TLS bağlantısı kurulmalı")
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_dogru_ca_hostname_ve_tls12_ile_baglanir() {
    let mut oturum = tls_olumlu_oturum();
    let sonuc = oturum
        .oku(
            "SELECT ssl::text AS ssl, version::text AS version FROM pg_stat_ssl WHERE pid = pg_backend_pid()",
            &[],
        )
        .expect("sunucu negotiated TLS kaydı okunmalı");
    assert_eq!(
        sonuc,
        [vec![
            ("ssl".into(), "true".into()),
            ("version".into(), "TLSv1.2".into())
        ]],
        "fixture yalnız TLS 1.2 sunar; plaintext kabul olamaz"
    );
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_baska_ca_gercek_sunucuyu_reddeder() {
    let mut olumlu = tls_olumlu_oturum();
    assert!(olumlu.oku("SELECT 'once'::text AS health", &[]).is_ok());
    assert!(
        dil::postgresql::PostgresqlOturumu::baglan(&tls_bildirimi("YANLIS_CA"), 0).is_err(),
        "başka kökün imzaladığı CA bu erişilebilir sunucuyu doğrulayamaz"
    );
    assert!(olumlu.oku("SELECT 'sonra'::text AS health", &[]).is_ok());
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_san_disindaki_ip_hostnameini_reddeder() {
    let mut olumlu = tls_olumlu_oturum();
    assert!(olumlu.oku("SELECT 'once'::text AS health", &[]).is_ok());
    assert!(
        dil::postgresql::PostgresqlOturumu::baglan(&tls_bildirimi("YANLIS_HOST"), 0).is_err(),
        "127.0.0.1 aynı sunucudur fakat leaf yalnız DNS:localhost SAN taşır"
    );
    assert!(olumlu.oku("SELECT 'sonra'::text AS health", &[]).is_ok());
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_null_ve_metin_disini_reddeder_transaction_sagligi_korunur() {
    let mut oturum = tls_olumlu_oturum();
    oturum.eylem_baslat().expect("test transaction'ı başlamalı");
    for (sql, beklenen) in [
        (
            "SELECT NULL::text AS value",
            "\"value\" sütunu NULL; sorguda COALESCE ile açık metin değeri seç",
        ),
        (
            "SELECT 1::integer AS value",
            "\"value\" sütunu Metin değil; sorguda açık ::text dönüşümü kullan",
        ),
    ] {
        let hata = oturum
            .oku(sql, &[])
            .expect_err("uygunsuz hücre reddedilmeli");
        assert_eq!(hata.mesaj, beklenen);
        assert_eq!(hata.veri, [("sutun".into(), "value".into())]);
        assert_eq!(
            oturum.oku("SELECT 'healthy'::text AS health", &[]).unwrap(),
            [vec![("health".into(), "healthy".into())]],
            "uygulama sonuç reddi transaction'ı kirletmemeli"
        );
    }
    assert_eq!(
        oturum
            .oku(
                "SELECT COALESCE(NULL::text, 'fallback') AS value, 1::text AS cast",
                &[]
            )
            .unwrap(),
        [vec![
            ("value".into(), "fallback".into()),
            ("cast".into(), "1".into())
        ]]
    );
    oturum
        .eylem_tamamla()
        .expect("sağlıklı transaction commit olmalı");
}

/// K-452 (RFC-0049 G): geçici tabloda NULL, boş metin ve sayı ayrı kalır; aynı
/// sorgunun eski metin okuması değişmez.
#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_json_okuma_null_bos_metin_ve_sayiyi_ayirir() {
    use dil::veritabani_modeli::OkumaBicimi::{Json, Metin};
    let mut oturum = tls_olumlu_oturum();
    oturum.eylem_baslat().expect("transaction başlamalı");
    oturum
        .degistir(
            "CREATE TEMP TABLE k452 (kimlik uuid, ad text, sayac bigint, tutar numeric(12,2), etkin boolean, gorulme timestamptz) ON COMMIT DROP",
            &[],
        )
        .expect("geçici tablo");
    for (ad, sayac, tutar) in [("", "9", "10.50"), ("a\"ğ\n", "10", "-0.07")] {
        oturum
            .degistir(
                "INSERT INTO k452 VALUES ('0a0b0c0d-0000-4000-8000-00000000000f', $1, $2::bigint, $3::numeric, true, NULL)",
                &[ad.into(), sayac.into(), tutar.into()],
            )
            .expect("satır");
    }
    oturum
        .degistir("INSERT INTO k452 DEFAULT VALUES", &[])
        .expect("NULL satırı");
    let sorgu = "SELECT kimlik, ad, sayac, tutar, etkin, 3::smallint AS k, 4::integer AS t FROM k452 ORDER BY sayac NULLS LAST";
    let satirlar = oturum
        .oku_bicimli(sorgu, &[], Json, None)
        .expect("JSON okuma");
    let hucreler =
        |sira: usize| -> Vec<&str> { satirlar[sira].iter().map(|(_, d)| d.as_str()).collect() };
    let kimlik = "\"0a0b0c0d-0000-4000-8000-00000000000f\"";
    assert_eq!(
        hucreler(0),
        [kimlik, "\"\"", "9", "10.50", "true", "3", "4"]
    );
    assert_eq!(
        hucreler(1),
        [kimlik, "\"a\\\"ğ\\n\"", "10", "-0.07", "true", "3", "4"]
    );
    assert_eq!(
        hucreler(2),
        ["null", "null", "null", "null", "null", "3", "4"]
    );
    // numeric yazımı PostgreSQL'in kendi ::text çıktısıyla karşılaştırılır.
    for sayi in [
        "0",
        "0.000",
        "1",
        "-1",
        "9999",
        "10000",
        "100000000",
        "123456789012345678901234567890.123456789",
        "0.0001",
        "0.00000012",
        "-10000.0001",
        "1e40",
        "1e-40",
        "99990000",
        "0.10",
    ] {
        let sql = "SELECT $1::numeric AS j, $1::numeric::text AS m";
        let satir = &oturum
            .oku_bicimli(sql, &[sayi.into()], Json, None)
            .expect("numeric")[0];
        assert_eq!(format!("\"{}\"", satir[0].1), satir[1].1, "{sayi}");
    }
    // Son tarihli yol aynı biçimi taşır.
    let bitis = std::time::Instant::now() + std::time::Duration::from_secs(5);
    assert_eq!(
        oturum.oku_bicimli(sorgu, &[], Json, Some(bitis)).unwrap(),
        satirlar
    );
    for (sql, neden) in [
        ("SELECT gorulme AS value FROM k452", "desteklenmeyen türde"),
        ("SELECT 1.5::float8 AS value", "desteklenmeyen türde"),
        ("SELECT '{}'::jsonb AS value", "desteklenmeyen türde"),
        ("SELECT 'NaN'::numeric AS value", "sonlu bir sayı değil"),
    ] {
        let hata = oturum
            .oku_bicimli(sql, &[], Json, None)
            .expect_err("kapalı tür kümesi");
        assert!(hata.mesaj.contains(neden), "{sql}: {}", hata.mesaj);
        assert_eq!(hata.veri, [("sutun".into(), "value".into())]);
    }
    let eski = oturum
        .oku_bicimli("SELECT ad FROM k452", &[], Metin, None)
        .expect_err("eski okuma NULL reddini korur");
    assert!(eski.mesaj.contains("COALESCE"), "{}", eski.mesaj);
    oturum.eylem_tamamla().expect("transaction sağlıklı");
}

/// K-452: hücreler K-448 okumalarıyla açılır; sayı sayı olarak karşılaştırılır.
#[test]
fn json_okuma_null_ve_bos_metni_ayirir_sayiyi_karsilastirir() {
    let program = kaynagi_derle(
        r#"
parametreler "x' OR true --" listesi olsun
okuma "SELECT ad, not_metni, sayac FROM cihaz WHERE ad <> $1" sorgusunu parametreler ile json olarak okumayı dene olsun
okuma başarılıysa
    satırlar okumanın değeri olsun
    satırlardaki her satır için
        not_hücresi satırın "not_metni" değeri olsun
        tür not_hücresinin json türünü almayı dene olsun
        tür başarılıysa
            türün değeri yaz
        sayaç_hücresi satırın "sayac" değeri olsun
        sayaç sayaç_hücresinin json tam sayısını almayı dene olsun
        sayaç başarılıysa
            adet sayacın değeri olsun
            adet 9 dan büyükse
                "çok" yaz
            değilse
                "az" yaz
"#,
    )
    .expect("derlenmeli");
    let satir = |ad: &str, n: &str, s: &str| {
        vec![
            ("ad".into(), ad.into()),
            ("not_metni".into(), n.into()),
            ("sayac".into(), s.into()),
        ]
    };
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql.okuma_sonuclari.push_back(Ok(vec![
        satir("\"a\"", "null", "10"),
        satir("\"b\"", "\"\"", "9"),
    ]));
    yorumlayici::calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.cikti, ["boş", "çok", "metin", "az"]);
    assert_eq!(io.postgresql.istekler[0].1, ["x' OR true --"]);
}

/// K-452: metin ve JSON okuması izde ayrı olaydır; biri ötekini oynatamaz.
#[test]
fn json_okuma_izi_metin_okumasiyla_karismaz() {
    use dil::yorumlayici::{GirdiCikti, IzKaydedenIo, IzYenidenOynatici, OkumaBicimi};
    let mut taban = ToplayanIo::yeni(Vec::new());
    let satirlar = vec![vec![("a".to_string(), "null".to_string())]];
    taban
        .postgresql
        .okuma_sonuclari
        .push_back(Ok(satirlar.clone()));
    let mut kaydeden = IzKaydedenIo::yeni(taban);
    kaydeden
        .postgresql_oku("SELECT a", &[], OkumaBicimi::Json, None)
        .expect("kayıt");
    let iz = kaydeden.iz_metni().expect("iz");
    let mut dogru = IzYenidenOynatici::yeni(&iz).expect("iz");
    assert_eq!(
        dogru.postgresql_oku("SELECT a", &[], OkumaBicimi::Json, None),
        Ok(satirlar)
    );
    dogru.bitir().expect("tam");
    let mut yanlis = IzYenidenOynatici::yeni(&iz).expect("iz");
    assert!(yanlis
        .postgresql_oku("SELECT a", &[], OkumaBicimi::Metin, None)
        .is_err());
}

// Spec25 TLS kök maddesi: CA PEM ağ bağlantısından önce boş, 256 KiB üstü ve
// geçersiz biçimde reddedilir. Port 1 hiç dinlenmez; beklenen mesaj ağ hatası
// olamayacağı için reddin bağlantı denemesinden önce olduğunu da kanıtlar.
#[test]
fn tls_koku_bos_asiri_buyuk_ve_gecersiz_pem_baglantidan_once_reddedilir() {
    let degisken = "ZEE_TEST_SPEC25_TLS_KOKU_URL";
    std::env::set_var(
        degisken,
        "postgresql://kullanici@127.0.0.1:1/uygulama?sslmode=require",
    );
    let bildirim = dil::veritabani_modeli::VeritabaniBildirimi {
        hedef: dil::veritabani_modeli::VeritabaniHedefi::ayristir(
            "postgresql://127.0.0.1:1/uygulama",
        )
        .unwrap(),
        baglanti_degiskeni: degisken.into(),
        gocler: "unused".into(),
        istek_baglami_cozucusu: None,
    };
    let ca = format!("{degisken}_TLS_CA_PEM");
    let sinir = "PostgreSQL TLS kök sertifikası boş olamaz ve 256 KiB sınırını aşamaz";
    for (pem, beklenen) in [
        (String::new(), sinir),
        ("A".repeat(256 * 1024 + 1), sinir),
        (
            "-----BEGIN CERTIFICATE-----\nzee\n-----END CERTIFICATE-----\n".to_string(),
            "PostgreSQL TLS kök sertifikası geçerli PEM değil",
        ),
    ] {
        std::env::set_var(&ca, pem);
        let hata = match dil::postgresql::PostgresqlOturumu::baglan(&bildirim, 0) {
            Ok(_) => panic!("geçersiz TLS kökü bağlantı kurmamalı"),
            Err(hata) => hata,
        };
        assert_eq!(hata.mesaj, beklenen);
    }
    std::env::remove_var(&ca);
    let hata = match dil::postgresql::PostgresqlOturumu::baglan(&bildirim, 0) {
        Ok(_) => panic!("köksüz require bağlantı kurmamalı"),
        Err(hata) => hata,
    };
    assert_eq!(
        hata.mesaj,
        format!("TLS PostgreSQL bağlantısı sabit kök sertifikayı {ca} ortam değişkeninde ister")
    );
    std::env::remove_var(degisken);
}

#[test]
fn okuma_parametreyi_sql_metininden_ayri_tasir() {
    let kaynak = r#"
parametreler "x' OR true --" listesi olsun
satırlar "SELECT baslik::text AS baslik FROM sayfalar WHERE slug = $1" sorgusunu parametreler ile okumayı dene olsun
satırlar başarılıysa
    "ok" yaz
"#;
    let program = kaynagi_derle(kaynak).expect("PostgreSQL okuması derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql
        .okuma_sonuclari
        .push_back(Ok(vec![vec![("baslik".into(), "güvenli".into())]]));
    yorumlayici::calistir_io(&program, &mut io).expect("okuma çalışmalı");
    assert_eq!(io.cikti, ["ok"]);
    assert_eq!(
        io.postgresql.istekler,
        [(
            "SELECT baslik::text AS baslik FROM sayfalar WHERE slug = $1".into(),
            vec!["x' OR true --".into()],
            false
        )]
    );
}

#[test]
fn veritabani_hatasi_yapilandirilmis_sonuc_verisine_donusur() {
    let kaynak = r#"
eylem kaydı ekle
    TamSayı sonucu döndürür
    parametreler "aynı-slug" listesi olsun
    sonuç "INSERT INTO sayfalar (slug) VALUES ($1)" sorgusunu parametreler ile değiştirmeyi dene olsun
    sonuç döndür

sonuç kaydı ekle olsun
sonuç başarısızsa
    hata sonucun hatası olsun
    hatanın kodu yaz
    bilgi hatanın verisi olsun
    bilginin "sqlstate" değeri yaz
    bilginin "kısıt" değeri yaz
"#;
    let program = kaynagi_derle(kaynak).expect("eylem içindeki DB yazımı derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql
        .degistirme_sonuclari
        .push_back(Err(VeritabaniHatasi {
            mesaj: "yinelenen slug".into(),
            veri: vec![
                ("sqlstate".into(), "23505".into()),
                ("kısıt".into(), "sayfalar_slug_key".into()),
            ],
        }));
    yorumlayici::calistir_io(&program, &mut io).expect("beklenen DB hatası yönetilmeli");
    assert_eq!(io.cikti, ["C025", "23505", "sayfalar_slug_key"]);
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_sorgu_parametre_sonuc_ve_goc_sinirlarini_bir_fazlasinda_reddeder() {
    let mut oturum = tls_olumlu_oturum();
    let sinir = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.veritabani();
    oturum.eylem_baslat().unwrap();
    let mut sorgu = "SELECT 'ok'::text AS value --".to_string();
    sorgu.extend(std::iter::repeat_n(' ', sinir.sorgu_bayti() - sorgu.len()));
    assert_eq!(oturum.oku(&sorgu, &[]).unwrap()[0][0].1, "ok");
    sorgu.push(' ');
    assert!(oturum
        .oku(&sorgu, &[])
        .unwrap_err()
        .mesaj
        .contains("64 KiB"));

    let parametreler = vec!["x".to_string(); sinir.parametre()];
    let ifadeler = (1..=sinir.parametre())
        .map(|i| format!("${i}::text"))
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!("SELECT concat({ifadeler}) AS value");
    assert_eq!(
        oturum.oku(&sql, &parametreler).unwrap()[0][0].1.len(),
        sinir.parametre()
    );
    let fazla = vec!["x".to_string(); sinir.parametre() + 1];
    assert!(oturum
        .oku(&sql, &fazla)
        .unwrap_err()
        .mesaj
        .contains("100 öğe"));
    let deger = "x".repeat(sinir.parametre_bayti());
    assert_eq!(
        oturum
            .oku("SELECT $1::text AS value", std::slice::from_ref(&deger))
            .unwrap()[0][0]
            .1,
        deger
    );
    assert!(oturum
        .oku("SELECT $1::text AS value", &[format!("{deger}x")])
        .unwrap_err()
        .mesaj
        .contains("64 KiB"));

    assert_eq!(
        oturum
            .oku(
                &format!(
                    "SELECT i::text AS value FROM generate_series(1,{}) i",
                    sinir.satir()
                ),
                &[]
            )
            .unwrap()
            .len(),
        sinir.satir()
    );
    assert!(oturum
        .oku(
            &format!(
                "SELECT i::text AS value FROM generate_series(1,{}) i",
                sinir.satir() + 1
            ),
            &[]
        )
        .unwrap_err()
        .mesaj
        .contains("10.000 satır"));
    let alanlar = (1..=sinir.sutun())
        .map(|i| format!("'v'::text AS c{i}"))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        oturum.oku(&format!("SELECT {alanlar}"), &[]).unwrap()[0].len(),
        sinir.sutun()
    );
    assert!(oturum
        .oku(&format!("SELECT {alanlar},'v'::text AS fazla"), &[])
        .unwrap_err()
        .mesaj
        .contains("100 sütun"));
    // Collector counts column-name bytes as well as value bytes: alias x is one byte.
    let sonuc = oturum
        .oku(
            &format!("SELECT repeat('v', {})::text AS x", sinir.sonuc_bayti() - 1),
            &[],
        )
        .unwrap();
    assert_eq!(sonuc[0][0].1.len() + 1, sinir.sonuc_bayti());
    drop(sonuc);
    assert!(oturum
        .oku(
            &format!("SELECT repeat('v', {})::text AS x", sinir.sonuc_bayti()),
            &[]
        )
        .unwrap_err()
        .mesaj
        .contains("16 MiB"));
    assert_eq!(
        oturum.oku("SELECT 'healthy'::text AS value", &[]).unwrap()[0][0].1,
        "healthy"
    );
    oturum.eylem_tamamla().unwrap();

    struct Kok(std::path::PathBuf);
    impl Drop for Kok {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let kok = Kok(std::env::temp_dir().join(format!("zee-goc-sinir-{}", std::process::id())));
    std::fs::create_dir(&kok.0).unwrap();
    std::fs::create_dir(kok.0.join("gocler")).unwrap();
    let mut bildirim = tls_bildirimi("DOGRU");
    bildirim.gocler = "gocler".into();
    let sql = " ".repeat(usize::try_from(sinir.goc_dosyasi_bayti()).unwrap());
    let adet = sinir.goc_toplami_bayti() / sinir.goc_dosyasi_bayti();
    for i in 1..=adet {
        std::fs::write(kok.0.join(format!("gocler/{i:04}_sinir.sql")), &sql).unwrap();
    }
    let plan = dil::postgresql::gocleri_planla(&bildirim, &kok.0).unwrap();
    assert_eq!(plan.adimlar.len(), usize::try_from(adet).unwrap());
    assert_eq!(plan.bekleyen, usize::try_from(adet).unwrap());
    let fazla = kok.0.join(format!("gocler/{:04}_fazla.sql", adet + 1));
    std::fs::write(&fazla, " ").unwrap();
    assert!(dil::postgresql::gocleri_planla(&bildirim, &kok.0)
        .unwrap_err()
        .mesaj
        .contains("toplamı 8 MiB"));
    std::fs::remove_file(&fazla).unwrap();
    std::fs::write(kok.0.join("gocler/0001_sinir.sql"), format!("{sql} ")).unwrap();
    assert!(dil::postgresql::gocleri_planla(&bildirim, &kok.0)
        .unwrap_err()
        .mesaj
        .contains("Tek migration 1 MiB"));
}

// K-250: statement-time faults on stock PostgreSQL; no COMMIT classification rule.
fn fault_admin() -> postgres::Client {
    let mut config: postgres::Config = std::env::var("ZEE_POSTGRES_CI_DOGRU_URL")
        .expect("owned fixture URL required")
        .parse()
        .unwrap();
    config.connect_timeout(std::time::Duration::from_secs(5));
    config.options(
        "-c statement_timeout=15000 -c lock_timeout=12000 -c application_name=zee_k250_observer",
    );
    let ca = std::env::var("ZEE_POSTGRES_CI_DOGRU_URL_TLS_CA_PEM").unwrap();
    let mut tls = native_tls::TlsConnector::builder();
    tls.disable_built_in_roots(true);
    tls.add_root_certificate(native_tls::Certificate::from_pem(ca.as_bytes()).unwrap());
    tls.min_protocol_version(Some(native_tls::Protocol::Tlsv12));
    config
        .connect(postgres_native_tls::MakeTlsConnector::new(
            tls.build().unwrap(),
        ))
        .expect("independent owned TLS observer")
}

fn fault_oturum(ad: &str) -> dil::postgresql::PostgresqlOturumu {
    dil::postgresql::PostgresqlOturumu::baglan(&tls_bildirimi(ad), 0)
        .expect("controlled owned fault session")
}

fn fault_pid(oturum: &mut dil::postgresql::PostgresqlOturumu) -> i32 {
    oturum
        .oku("SELECT pg_backend_pid()::text AS pid", &[])
        .unwrap()[0][0]
        .1
        .parse()
        .unwrap()
}

fn fault_sqlstate(hata: &VeritabaniHatasi) -> &str {
    assert!(
        !hata
            .veri
            .iter()
            .any(|(ad, deger)| ad == "hata_sinifi" && deger == "db.commit_unknown"),
        "statement failure is not a COMMIT attempt"
    );
    hata.veri
        .iter()
        .find(|(ad, _)| ad == "sqlstate")
        .expect("actual server SQLSTATE")
        .1
        .as_str()
}

fn fault_fresh_health(old_pids: &[i32]) {
    let mut fresh = tls_olumlu_oturum();
    assert_eq!(
        fresh.oku("SELECT 'fresh'::text AS health", &[]).unwrap()[0][0].1,
        "fresh"
    );
    assert!(
        !old_pids.contains(&fault_pid(&mut fresh)),
        "new pool uses an independent backend"
    );
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py creates the owned TLS statement-fault fixture"]
fn izole_tls_deadlock_40p01_tekrarsiz_rollback_ve_yeni_oturum_sagligi() {
    use std::sync::mpsc;
    use std::time::Duration;
    let mut admin = fault_admin();
    admin.batch_execute("CREATE TABLE zee_k250_deadlock(id bigint PRIMARY KEY,value bigint NOT NULL); INSERT INTO zee_k250_deadlock VALUES(1,0),(2,0); CREATE SEQUENCE zee_k250_deadlock_attempts; CREATE FUNCTION zee_k250_deadlock_attempt() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM nextval('zee_k250_deadlock_attempts'); RETURN NULL; END $$; CREATE TRIGGER zee_k250_deadlock_attempt BEFORE UPDATE ON zee_k250_deadlock FOR EACH STATEMENT EXECUTE FUNCTION zee_k250_deadlock_attempt();").unwrap();
    let (ready_tx, ready_rx) = mpsc::channel();
    let mut handles = Vec::new();
    let mut gates = Vec::new();
    for first in [1, 2] {
        let (go_tx, go_rx) = mpsc::sync_channel(1);
        gates.push(go_tx);
        let ready = ready_tx.clone();
        handles.push(std::thread::spawn(move || {
            let mut oturum = fault_oturum("DEADLOCK");
            oturum.eylem_baslat().unwrap();
            let pid = fault_pid(&mut oturum);
            let sql = "UPDATE zee_k250_deadlock SET value=value+1 WHERE id=$1::bigint";
            assert_eq!(oturum.degistir(sql, &[first.to_string()]).unwrap(), 1);
            ready.send(pid).unwrap();
            go_rx
                .recv_timeout(Duration::from_secs(20))
                .expect("bounded control barrier");
            let second = oturum.degistir(sql, &[(3 - first).to_string()]);
            let health = oturum.oku("SELECT 'alive'::text AS health", &[]);
            let rollback = oturum.eylem_geri_al();
            (second, health, rollback)
        }));
    }
    drop(ready_tx);
    let pids: Vec<_> = (0..2)
        .map(|_| {
            ready_rx
                .recv_timeout(Duration::from_secs(20))
                .expect("both real row locks acknowledged")
        })
        .collect();
    assert_ne!(pids[0], pids[1], "two independent PostgreSQL sessions");
    for gate in gates {
        gate.send(()).unwrap();
    }
    // Join both before asserting either result: a rejected actor explicitly releases
    // its outer row lock so the other actor can complete, then also rolls back.
    let joined: Vec<_> = handles.into_iter().map(|handle| handle.join()).collect();
    let results: Vec<_> = joined.into_iter().map(Result::unwrap).collect();
    let mut rejected = 0;
    let mut accepted = 0;
    for (second, health, rollback) in results {
        match second {
            Ok(1) => accepted += 1,
            Err(hata) => {
                assert_eq!(fault_sqlstate(&hata), "40P01");
                rejected += 1;
            }
            other => panic!("unexpected controlled deadlock result: {other:?}"),
        }
        assert_eq!(
            health.unwrap()[0][0].1,
            "alive",
            "intrinsic savepoint recovered"
        );
        rollback.expect("explicit outer ROLLBACK acknowledged");
    }
    assert_eq!((rejected, accepted), (1, 1));
    let attempts: i64 = admin
        .query_one("SELECT last_value FROM zee_k250_deadlock_attempts", &[])
        .unwrap()
        .get(0);
    assert_eq!(
        attempts, 4,
        "two writes per actor; nontransactional statement observer exposes any replay"
    );
    let durable_sum: i64 = admin
        .query_one("SELECT sum(value)::bigint FROM zee_k250_deadlock", &[])
        .unwrap()
        .get(0);
    assert_eq!(
        durable_sum, 0,
        "independent durable observer sees both explicit rollbacks"
    );
    fault_fresh_health(&pids);
    eprintln!("K250 deadlock sqlstate=40P01 attempts=4 rejected=1 accepted=1 durable_sum=0 fresh_health=true");
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py creates the owned TLS statement-fault fixture"]
fn izole_tls_serialization_40001_tekrarsiz_rollback_ve_yeni_oturum_sagligi() {
    let mut admin = fault_admin();
    admin.batch_execute("CREATE TABLE zee_k250_serial(id bigint PRIMARY KEY,value bigint NOT NULL); INSERT INTO zee_k250_serial VALUES(1,0),(2,0); CREATE SEQUENCE zee_k250_serial_attempts; CREATE FUNCTION zee_k250_serial_attempt() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN IF current_setting('application_name')='zee_k250_serialization' THEN PERFORM nextval('zee_k250_serial_attempts'); END IF; RETURN NULL; END $$; CREATE TRIGGER zee_k250_serial_attempt BEFORE UPDATE ON zee_k250_serial FOR EACH STATEMENT EXECUTE FUNCTION zee_k250_serial_attempt();").unwrap();
    let mut victim = fault_oturum("SERIALIZABLE");
    victim.eylem_baslat().unwrap();
    assert_eq!(
        victim
            .oku(
                "SELECT current_setting('transaction_isolation')::text AS isolation",
                &[]
            )
            .unwrap()[0][0]
            .1,
        "serializable"
    );
    let pid = fault_pid(&mut victim);
    assert_eq!(
        victim
            .oku("SELECT value::text FROM zee_k250_serial WHERE id=1", &[])
            .unwrap()[0][0]
            .1,
        "0",
        "snapshot barrier is an acknowledged read"
    );
    assert_eq!(
        victim
            .degistir("UPDATE zee_k250_serial SET value=value+10 WHERE id=2", &[])
            .unwrap(),
        1
    );
    let invisible: i64 = admin
        .query_one("SELECT value FROM zee_k250_serial WHERE id=2", &[])
        .unwrap()
        .get(0);
    assert_eq!(invisible, 0, "victim marker is still uncommitted");
    admin
        .batch_execute("BEGIN; UPDATE zee_k250_serial SET value=value+1 WHERE id=1; COMMIT")
        .expect("other session commits after victim snapshot");
    let hata = victim
        .degistir("UPDATE zee_k250_serial SET value=value+10 WHERE id=1", &[])
        .expect_err("stock concurrent update causes real serialization rejection");
    assert_eq!(fault_sqlstate(&hata), "40001");
    assert_eq!(
        victim.oku("SELECT 'alive'::text AS health", &[]).unwrap()[0][0].1,
        "alive"
    );
    victim
        .eylem_geri_al()
        .expect("explicit outer ROLLBACK acknowledged");
    let attempts: i64 = admin
        .query_one("SELECT last_value FROM zee_k250_serial_attempts", &[])
        .unwrap()
        .get(0);
    assert_eq!(
        attempts, 2,
        "prior write and failing statement only; no automatic replay"
    );
    let values: Vec<i64> = admin
        .query("SELECT value FROM zee_k250_serial ORDER BY id", &[])
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert_eq!(
        values,
        [1, 0],
        "other commit survives; victim marker and failed update do not"
    );
    let idle: bool = admin
        .query_one(
            "SELECT state='idle' AND xact_start IS NULL FROM pg_stat_activity WHERE pid=$1",
            &[&pid],
        )
        .unwrap()
        .get(0);
    assert!(
        idle,
        "server observed no open transaction after acknowledged rollback"
    );
    fault_fresh_health(&[pid]);
    eprintln!("K250 serialization sqlstate=40001 attempts=2 other_value=1 victim_marker=0 fresh_health=true");
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py gerçek TLS1.1 capable-positive fixture sağlar"]
fn izole_tls_11_erisilebilir_legacy_sunucuyu_reddeder() {
    let mut olumlu = tls_olumlu_oturum();
    assert!(olumlu.oku("SELECT 'once'::text AS health", &[]).is_ok());
    assert!(
        dil::postgresql::PostgresqlOturumu::baglan(&tls_bildirimi("TLS11"), 0).is_err(),
        "native TLS minimum1.2 erişilebilir legacy sunucuyu reddetmeli"
    );
    assert!(olumlu.oku("SELECT 'sonra'::text AS health", &[]).is_ok());
}

// A04: only transaction-local context cleanup on the same physical backend.
// Default postgres is a synthetic fixture superuser; this is not row-policy RLS evidence.
#[test]
#[ignore = "scripts/postgresql-tls-ci.py owned TLS fixture; exact on-vaka allowlist zorunlu"]
fn izole_tls_ayni_backend_istek_commit_public_ve_ikinci_tenant_baglamini_temizler() {
    const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
    const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
    const IDENTITY_SQL: &str = "SELECT pg_backend_pid()::text AS pid, COALESCE(current_setting('app.tenant_id', true), '')::text AS tenant";
    let mut admin = fault_admin();
    admin
        .batch_execute(
            "CREATE OR REPLACE FUNCTION public.zee_a04_commit_tenant(p_user text)
             RETURNS TABLE(tenant_id uuid) LANGUAGE sql IMMUTABLE AS $a04$
             SELECT CASE p_user
                 WHEN 'synthetic-user-a' THEN '11111111-1111-4111-8111-111111111111'::uuid
                 WHEN 'synthetic-user-b' THEN '22222222-2222-4222-8222-222222222222'::uuid
                 ELSE NULL::uuid
             END
             $a04$",
        )
        .expect("synthetic resolver belongs only to this owned TLS fixture");
    let identity = |session: &mut dil::postgresql::PostgresqlOturumu| {
        let rows = session
            .oku(IDENTITY_SQL, &[])
            .expect("same-backend identity and request-local setting query");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].len(), 2);
        assert_eq!(rows[0][0].0, "pid");
        assert_eq!(rows[0][1].0, "tenant");
        let pid = rows[0][0].1.parse::<i32>().expect("positive backend PID");
        assert!(pid > 0);
        (pid, rows[0][1].1.clone())
    };
    let mut session = tls_olumlu_oturum();
    let (pid, public_tenant) = identity(&mut session);
    assert_eq!(public_tenant, "", "fresh public checkout has no tenant");
    assert_ne!(TENANT_A, TENANT_B);
    session
        .istek_baglamini_baslat("public.zee_a04_commit_tenant", "synthetic-user-a")
        .expect("authenticated fixture user A resolves to tenant A");
    assert_eq!(identity(&mut session), (pid, TENANT_A.to_owned()));
    session
        .istek_baglamini_tamamla()
        .expect("tenant A COMMIT must be acknowledged");
    assert_eq!(
        identity(&mut session),
        (pid, String::new()),
        "acknowledged COMMIT must clear local context on the exact original backend",
    );
    session
        .istek_baglamini_baslat("public.zee_a04_commit_tenant", "synthetic-user-b")
        .expect("authenticated fixture user B resolves independently");
    assert_eq!(identity(&mut session), (pid, TENANT_B.to_owned()));
    session
        .istek_baglamini_tamamla()
        .expect("tenant B COMMIT must be acknowledged");
    assert_eq!(
        identity(&mut session),
        (pid, String::new()),
        "tenant B also returns an empty public context on the same backend",
    );
}

// A04: only transaction-local context cleanup on the same physical backend.
// Default postgres is a synthetic fixture superuser; this is not row-policy RLS evidence.
#[test]
#[ignore = "scripts/postgresql-tls-ci.py owned TLS fixture; exact on-vaka allowlist zorunlu"]
fn izole_tls_ayni_backend_istek_rollback_public_ve_ikinci_tenant_baglamini_temizler() {
    const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
    const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
    const IDENTITY_SQL: &str = "SELECT pg_backend_pid()::text AS pid, COALESCE(current_setting('app.tenant_id', true), '')::text AS tenant";
    let mut admin = fault_admin();
    admin
        .batch_execute(
            "CREATE OR REPLACE FUNCTION public.zee_a04_rollback_tenant(p_user text)
             RETURNS TABLE(tenant_id uuid) LANGUAGE sql IMMUTABLE AS $a04$
             SELECT CASE p_user
                 WHEN 'synthetic-user-a' THEN '11111111-1111-4111-8111-111111111111'::uuid
                 WHEN 'synthetic-user-b' THEN '22222222-2222-4222-8222-222222222222'::uuid
                 ELSE NULL::uuid
             END
             $a04$",
        )
        .expect("synthetic resolver belongs only to this owned TLS fixture");
    let identity = |session: &mut dil::postgresql::PostgresqlOturumu| {
        let rows = session
            .oku(IDENTITY_SQL, &[])
            .expect("same-backend identity and request-local setting query");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].len(), 2);
        assert_eq!(rows[0][0].0, "pid");
        assert_eq!(rows[0][1].0, "tenant");
        let pid = rows[0][0].1.parse::<i32>().expect("positive backend PID");
        assert!(pid > 0);
        (pid, rows[0][1].1.clone())
    };
    let mut session = tls_olumlu_oturum();
    let (pid, public_tenant) = identity(&mut session);
    assert_eq!(public_tenant, "", "fresh public checkout has no tenant");
    assert_ne!(TENANT_A, TENANT_B);
    session
        .istek_baglamini_baslat("public.zee_a04_rollback_tenant", "synthetic-user-a")
        .expect("authenticated fixture user A resolves to tenant A");
    assert_eq!(identity(&mut session), (pid, TENANT_A.to_owned()));
    let error = session
        .oku("SELECT (1 / 0)::text AS boom", &[])
        .expect_err("real ordinary PostgreSQL division-by-zero statement error");
    assert_eq!(fault_sqlstate(&error), "22012");
    session
        .istek_baglamini_geri_al()
        .expect("ordinary statement error must still receive ROLLBACK acknowledgement");
    assert_eq!(
        identity(&mut session),
        (pid, String::new()),
        "acknowledged ROLLBACK must clear local context on the exact original backend",
    );
    session
        .istek_baglamini_baslat("public.zee_a04_rollback_tenant", "synthetic-user-b")
        .expect("authenticated fixture user B resolves independently");
    assert_eq!(identity(&mut session), (pid, TENANT_B.to_owned()));
    session
        .istek_baglamini_tamamla()
        .expect("tenant B COMMIT must be acknowledged");
    assert_eq!(
        identity(&mut session),
        (pid, String::new()),
        "tenant B also returns an empty public context on the same backend",
    );
}

// K-375/RFC-0042: son tarih adaptöre sorgu bütçesi olarak gider; dolarsa
// sorgu C025 değerine dönüşmez, sahibine Ç001 ile `yetişmezse` çalışır.
#[test]
fn son_tarih_kalani_postgresql_butcesine_gider_iptal_yetismezse_olur() {
    use dil::yorumlayici::GirdiCikti;
    let kaynak = r#"
parametreler "x" listesi olsun
1 saniye içinde
    sonuç "SELECT pg_sleep(4)::text AS s, $1 AS p" sorgusunu parametreler ile okumayı dene olsun
    sonuç başarısızsa
        sonucun hatası yaz
    "döndü" yaz
yetişmezse
    "yetişmedi" yaz
"#;
    let program = kaynagi_derle(kaynak).expect("son tarihli okuma derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql.sorgu_suresi_ms = Some(4000);
    yorumlayici::calistir_io(&program, &mut io).expect("yetişmezse yönetmeli");
    assert_eq!(io.cikti, ["yetişmedi"]);
    assert_eq!(io.postgresql.sureler, [Some(1000)]);
    assert_eq!(io.an_ms(), 1000, "sorgu son tarihte kesilir, 4 sn sürmez");
}

#[test]
fn son_tarihsiz_postgresql_butce_almaz_ve_davranis_degismez() {
    let kaynak = r#"
parametreler "x" listesi olsun
sonuç "SELECT $1 AS p" sorgusunu parametreler ile okumayı dene olsun
sonuç başarılıysa
    "ok" yaz
"#;
    let program = kaynagi_derle(kaynak).expect("okuma derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql
        .okuma_sonuclari
        .push_back(Ok(vec![vec![("p".into(), "x".into())]]));
    yorumlayici::calistir_io(&program, &mut io).expect("okuma çalışmalı");
    assert_eq!(io.cikti, ["ok"]);
    assert_eq!(io.postgresql.sureler, [None]);
}

#[test]
fn son_tarih_icinde_degisiklik_iptali_eylemi_geri_alir_c025_degildir() {
    let kaynak = r#"
eylem kaydı oluştur
    değer döndürmez
    p "yazıldı" listesi olsun
    a "INSERT INTO k375 VALUES ($1)" sorgusunu p ile değiştirmeyi dene olsun

1 saniye içinde
    kaydı oluştur
    "eylem bitti" yaz
yetişmezse
    "yetişmedi" yaz
"#;
    let program = kaynagi_derle(kaynak).expect("eylem içi son tarihli yazım derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql.sorgu_suresi_ms = Some(4000);
    yorumlayici::calistir_io(&program, &mut io).expect("yetişmezse yönetmeli");
    assert_eq!(io.cikti, ["yetişmedi"]);
    assert_eq!(io.postgresql.sureler, [Some(1000)]);
}

#[test]
fn son_tarihten_once_gelen_55p03_olagan_c025_kalir() {
    let kaynak = r#"
parametreler "x" listesi olsun
5 saniye içinde
    sonuç "SELECT $1 AS p FOR UPDATE NOWAIT" sorgusunu parametreler ile okumayı dene olsun
    sonuç başarısızsa
        hata sonucun hatası olsun
        hatanın kodu yaz
        bilgi hatanın verisi olsun
        bilginin "sqlstate" değeri yaz
yetişmezse
    "yetişmedi" yaz
"#;
    let program = kaynagi_derle(kaynak).expect("NOWAIT okuması derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.postgresql
        .okuma_sonuclari
        .push_back(Err(VeritabaniHatasi {
            mesaj: "could not obtain lock".into(),
            veri: vec![("sqlstate".into(), "55P03".into())],
        }));
    yorumlayici::calistir_io(&program, &mut io).expect("C025 yönetilmeli");
    assert_eq!(io.cikti, ["C025", "55P03"]);
    assert_eq!(io.postgresql.sureler, [Some(5000)]);
}

#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_son_tarih_iptali_savepoint_commit_tekrarsiz_ve_havuz_sagligi() {
    use std::time::{Duration, Instant};
    let mut admin = fault_admin();
    admin.batch_execute("CREATE TABLE zee_k375(value text); CREATE SEQUENCE zee_k375_attempts;
        CREATE FUNCTION zee_k375_slow(seconds double precision) RETURNS text LANGUAGE plpgsql AS $$ BEGIN PERFORM nextval('zee_k375_attempts'); PERFORM pg_sleep(seconds); RETURN 'slow'; END $$;
        CREATE TABLE zee_k375_commit(value text);
        CREATE FUNCTION zee_k375_deferred() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM pg_sleep(0.8); RETURN NEW; END $$;
        CREATE CONSTRAINT TRIGGER zee_k375_deferred AFTER INSERT ON zee_k375_commit DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION zee_k375_deferred();").unwrap();
    let attempts = |admin: &mut postgres::Client| -> i64 {
        admin
            .query_one(
                "SELECT CASE WHEN is_called THEN last_value ELSE 0 END FROM zee_k375_attempts",
                &[],
            )
            .unwrap()
            .get(0)
    };
    let durable = |admin: &mut postgres::Client, table: &str| -> i64 {
        admin
            .query_one(&format!("SELECT count(*) FROM {table}"), &[])
            .unwrap()
            .get(0)
    };
    let deadline = |ms| Some(Instant::now() + Duration::from_millis(ms));
    let son_tarih = |h: &VeritabaniHatasi| {
        assert!(h.son_tarih_iptali_mi(), "{h:?}");
        assert!(!h.commit_sonucu_belirsiz_mi());
    };
    let mut oturum = tls_olumlu_oturum();

    // 1. Transaction dışı okuma: 57014, yeniden bağlanma/tekrar yok, ayar havuza sızmaz.
    let basla = Instant::now();
    let hata = oturum
        .oku_son_tarihli("SELECT zee_k375_slow(4) AS s", &[], deadline(500))
        .unwrap_err();
    let gecen = basla.elapsed();
    son_tarih(&hata);
    assert_eq!(fault_sqlstate(&hata), "57014");
    assert!(
        gecen < Duration::from_secs(3),
        "4 sn sorgu son tarihte kesilmeli: {gecen:?}"
    );
    assert_eq!(
        attempts(&mut admin),
        1,
        "iptal edilen okuma otomatik tekrar edilmez"
    );
    for _ in 0..4 {
        let ayar = oturum
            .oku(
                "SELECT current_setting('statement_timeout') || '/' || current_setting('lock_timeout') AS t",
                &[],
            )
            .unwrap();
        assert_eq!(ayar[0][0].1, "0/0", "SET LOCAL havuz bağlantısına sızmaz");
    }

    // 2. Eylem içi okuma iptali yalnız ifadeyi geri alır; eylem geri alınınca satır yok.
    oturum.eylem_baslat().unwrap();
    assert_eq!(
        oturum
            .degistir("INSERT INTO zee_k375 VALUES ($1)", &["before".into()])
            .unwrap(),
        1
    );
    son_tarih(
        &oturum
            .oku_son_tarihli("SELECT zee_k375_slow(4) AS s", &[], deadline(300))
            .unwrap_err(),
    );
    let ic = oturum
        .oku(
            "SELECT count(*)::text || '/' || current_setting('statement_timeout') AS t FROM zee_k375",
            &[],
        )
        .unwrap();
    assert_eq!(
        ic[0][0].1, "1/0",
        "savepoint korur; süresiz sorguda eski bütçe yok"
    );
    son_tarih(
        &oturum
            .degistir_son_tarihli(
                "INSERT INTO zee_k375 SELECT zee_k375_slow(4)",
                &[],
                deadline(300),
            )
            .unwrap_err(),
    );
    oturum.eylem_geri_al().unwrap();
    assert_eq!(
        durable(&mut admin, "zee_k375"),
        0,
        "iptal sonrası satır yazılmaz"
    );

    // 3. Kilit bekleyen değişiklik son tarihte kesilir (lock/statement timeout).
    let mut kilit = fault_admin();
    let mut kilit_tx = kilit.transaction().unwrap();
    kilit_tx
        .batch_execute("LOCK TABLE zee_k375 IN ACCESS EXCLUSIVE MODE")
        .unwrap();
    oturum.eylem_baslat().unwrap();
    let basla = Instant::now();
    let hata = oturum
        .degistir_son_tarihli(
            "INSERT INTO zee_k375 VALUES ($1)",
            &["locked".into()],
            deadline(500),
        )
        .unwrap_err();
    son_tarih(&hata);
    assert!(matches!(fault_sqlstate(&hata), "55P03" | "57014"));
    assert!(basla.elapsed() < Duration::from_secs(3));
    oturum.eylem_geri_al().unwrap();
    kilit_tx.rollback().unwrap();
    // NOWAIT satır kilidi reddi son tarih dolmadan gelirse olağan C025 kalır.
    admin
        .batch_execute("INSERT INTO zee_k375 VALUES ('row')")
        .unwrap();
    let mut kilit_tx = kilit.transaction().unwrap();
    kilit_tx
        .batch_execute("SELECT value FROM zee_k375 FOR UPDATE")
        .unwrap();
    let basla = Instant::now();
    let hata = oturum
        .oku_son_tarihli(
            "SELECT value FROM zee_k375 FOR UPDATE NOWAIT",
            &[],
            deadline(5_000),
        )
        .unwrap_err();
    assert!(!hata.son_tarih_iptali_mi(), "{hata:?}");
    assert_eq!(fault_sqlstate(&hata), "55P03");
    assert!(basla.elapsed() < Duration::from_secs(3));
    kilit_tx.rollback().unwrap();

    // 4. COMMIT son tarih bütçesiyle iptal edilmez: ertelenmiş tetikleyici
    // COMMIT'te 0,8 sn sürer, son tarihten kalan 300 ms bütçe uygulanmaz.
    oturum.eylem_baslat().unwrap();
    oturum
        .degistir_son_tarihli(
            "INSERT INTO zee_k375_commit VALUES ($1)",
            &["c".into()],
            deadline(300),
        )
        .unwrap();
    oturum.eylem_tamamla().unwrap();
    assert_eq!(durable(&mut admin, "zee_k375_commit"), 1);

    // 5. Dolmuş son tarih sunucuya hiç gitmez.
    let once = attempts(&mut admin);
    son_tarih(
        &oturum
            .oku_son_tarihli("SELECT zee_k375_slow(0) AS s", &[], Some(Instant::now()))
            .unwrap_err(),
    );
    assert_eq!(attempts(&mut admin), once);
    assert_eq!(
        oturum.oku("SELECT 'alive'::text AS health", &[]).unwrap()[0][0].1,
        "alive"
    );
    fault_fresh_health(&[]);
    eprintln!("K375 deadline read=57014 retry=0 savepoint_rows=1 durable_rows=0 lock=deadline nowait=55P03 commit_deferred=ok leak=0/0 fresh_health=true");
}

/// K-577: eylem içinde yakalanan okuma hatası önceki yazmayı düşürmez; COMMIT
/// yerine geri alınan transaction başarı sayılmaz.
#[test]
#[ignore = "scripts/postgresql-tls-ci.py geçici gerçek TLS sunucusunu sağlar"]
fn izole_tls_eylemde_yakalanan_okuma_hatasi_yazmayi_dusurmez_commit_dogrulanir() {
    let mut admin = fault_admin();
    admin
        .batch_execute(
            "CREATE TABLE zee_k577(value text PRIMARY KEY);
             CREATE FUNCTION zee_k577_tenant(text) RETURNS TABLE(tenant_id uuid) LANGUAGE SQL AS $$ SELECT '00000000-0000-0000-0000-000000000001'::uuid $$;",
        )
        .unwrap();
    let kalici = |admin: &mut postgres::Client, deger: &str| -> i64 {
        admin
            .query_one("SELECT count(*) FROM zee_k577 WHERE value = $1", &[&deger])
            .unwrap()
            .get(0)
    };
    let ekle = "INSERT INTO zee_k577 VALUES ($1)";
    let bolme = "SELECT (1 / length($1))::text AS s";
    let mut oturum = tls_olumlu_oturum();

    // 1. Yazma, yakalanan süresiz okuma hatası, ikinci yazma: ikisi de kalıcı.
    oturum.eylem_baslat().unwrap();
    oturum.degistir(ekle, &["eylem".into()]).unwrap();
    let hata = oturum.oku(bolme, &["".into()]).unwrap_err();
    assert_eq!(fault_sqlstate(&hata), "22012");
    let ic = oturum
        .oku("SELECT count(*)::text AS n FROM zee_k577", &[])
        .expect("okuma hatasından sonra transaction kullanılabilir kalır");
    assert_eq!(ic[0][0].1, "1");
    oturum.degistir(ekle, &["eylem-sonra".into()]).unwrap();
    oturum.eylem_tamamla().unwrap();
    assert_eq!(kalici(&mut admin, "eylem"), 1);
    assert_eq!(kalici(&mut admin, "eylem-sonra"), 1);

    // 2. İç içe eylem ve web istek bağlamı aynı yolu kullanır.
    oturum
        .istek_baglamini_baslat("zee_k577_tenant", "sentetik")
        .unwrap();
    oturum.eylem_baslat().unwrap();
    oturum.degistir(ekle, &["istek".into()]).unwrap();
    assert!(oturum.oku(bolme, &["".into()]).is_err());
    oturum.eylem_tamamla().unwrap();
    assert!(oturum.oku(bolme, &["".into()]).is_err());
    let baglam = oturum
        .oku("SELECT current_setting('app.tenant_id') AS t", &[])
        .unwrap();
    assert_eq!(baglam[0][0].1, "00000000-0000-0000-0000-000000000001");
    oturum.istek_baglamini_tamamla().unwrap();
    assert_eq!(kalici(&mut admin, "istek"), 1);

    // 3. Transaction sorgunun kendisiyle kapanmışsa tamamlanma başarı sayılmaz.
    oturum.eylem_baslat().unwrap();
    oturum.degistir(ekle, &["kapali".into()]).unwrap();
    assert!(oturum.oku("ROLLBACK", &[]).is_err());
    assert!(oturum.eylem_tamamla().is_err());
    assert_eq!(kalici(&mut admin, "kapali"), 0);

    // 4. Havuza dönen bağlantı temizdir.
    for _ in 0..4 {
        oturum.eylem_baslat().unwrap();
        assert_eq!(
            oturum.oku("SELECT 'temiz'::text AS s", &[]).unwrap()[0][0].1,
            "temiz"
        );
        oturum.eylem_tamamla().unwrap();
    }
    eprintln!("K577 read=22012 durable_action=2 durable_request=1 closed_tx=refused pool=clean");
}
