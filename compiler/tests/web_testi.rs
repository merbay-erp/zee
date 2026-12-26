//! Web dalgası (K-051): örtük "istek" sözlüğü (sorgu + form), yönlendirme,
//! html güvenlisi. Hepsi hermetik — sahte istek kuyruğuyla.

use dil::agac::RotaErisimi;
use dil::web_guvenligi::OturumIptali;
use dil::yorumlayici::{calistir_io, istek_parcala, EylemHatasi, GirdiCikti, ToplayanIo};

fn sunucuyla(kaynak: &str, istekler: Vec<&str>) -> ToplayanIo {
    let csrf_gerekli = istekler.iter().any(|istek| unsafe_istek(istek));
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    let (oturum, csrf) = if csrf_gerekli {
        io.istekler.push_back("GET /__test-csrf".into());
        assert!(io.istek_al().is_some());
        let csrf = io.csrf_belirteci().expect("CSRF oturumu");
        let (_, oturum) = io.yazilan_cerezler[0].clone();
        io.yanit_gonder("");
        io.istek_islemini_tamamla().unwrap();
        io.sunucu_yanitlari.clear();
        io.sunucu_durumlari.clear();
        io.yazilan_cerezler.clear();
        io.guvenli_cerezler.clear();
        (oturum, csrf)
    } else {
        (String::new(), String::new())
    };
    let mut kuyruk = Vec::new();
    kuyruk.extend(istekler.into_iter().map(|istek| {
        if unsafe_istek(istek) {
            csrfli_istek_ile(istek, &oturum, &csrf)
        } else {
            istek.to_string()
        }
    }));
    io.istekler = kuyruk.into();
    calistir_io(&program, &mut io).expect("çalışmalı");
    io
}

#[test]
fn sabit_http_durumlu_yanit_readinessi_503_yaparken_liveness_200_kalir() {
    let kaynak = r#"
8080 kapısında sunucu başlat

GET "/hazir" adresine istek geldiğinde
    "hazır değil" yanıtını 503 durumuyla gönder

GET "/canli" adresine istek geldiğinde
    "ayakta" yanıtını gönder
"#;
    let io = sunucuyla(kaynak, vec!["GET /hazir", "GET /canli"]);
    assert_eq!(io.sunucu_durumlari, [503, 200]);
    assert_eq!(io.sunucu_yanitlari[0].1, "hazır değil");
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
}

#[test]
fn http_durumlu_yanit_sabit_100_599_araligini_ister() {
    for bozuk in [
        "\"hata\" yanıtını 99 durumuyla gönder",
        "\"hata\" yanıtını 600 durumuyla gönder",
        "kod 503 olsun\n\"hata\" yanıtını kod durumuyla gönder",
    ] {
        let hata = dil::kaynagi_derle(bozuk).expect_err("geçersiz durum reddedilmeli");
        assert_eq!(hata.kod, "S037", "{bozuk}");
    }
}

fn csrfli_bos_io() -> (ToplayanIo, String, String) {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler.push_back("GET /__test-csrf".into());
    assert!(io.istek_al().is_some());
    let csrf = io.csrf_belirteci().expect("CSRF oturumu");
    let (_, oturum) = io.yazilan_cerezler[0].clone();
    io.yanit_gonder("");
    io.istek_islemini_tamamla().expect("oturum commit'i");
    io.sunucu_yanitlari.clear();
    io.sunucu_durumlari.clear();
    io.yazilan_cerezler.clear();
    io.guvenli_cerezler.clear();
    (io, oturum, csrf)
}

#[test]
fn eylem_transaction_hatasi_503_olur_ve_sonraki_istekler_calisir() {
    let kaynak = r#"
8080 kapısında sunucu başlat

eylem kaydet
    değer döndürmez
    "sayac.txt" dosyasına "eylem-gövdesi" ekle

POST "/kaydet" adresine istek geldiğinde
    herkese açık
    kaydet
    "kaydedildi" yanıtını gönder

GET "/saglik" adresine istek geldiğinde
    "ayakta" yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).expect("web programı derlenmeli");
    let (mut io, oturum, csrf) = csrfli_bos_io();

    let post = csrfli_istek_ile("POST /kaydet", &oturum, &csrf);
    io.istekler.push_back(post.clone());
    io.istekler.push_back("GET /saglik".into());
    io.istekler.push_back(post);
    io.eylem_baslat_sonuclari
        .push_back(Err("bağlantı kaybedildi".into()));

    calistir_io(&program, &mut io).expect("worker transaction hatasından sonra yaşamalı");
    assert_eq!(io.sunucu_durumlari, [503, 200, 200]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "işlem tamamlanamadı; otomatik tekrar yok"
    );
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
    assert_eq!(io.sunucu_yanitlari[2].1, "kaydedildi");
    assert_eq!(
        io.dosyalar.get("sayac.txt").map(String::as_str),
        Some("eylem-gövdesi\n")
    );
}

#[test]
fn dosya_yazma_hatasi_503_olur_ve_sonraki_istekler_calisir() {
    let kaynak = r#"
8080 kapısında sunucu başlat

eylem kaydet
    değer döndürmez
    "medya.txt" dosyasına "içerik" yaz

POST "/kaydet" adresine istek geldiğinde
    herkese açık
    kaydet
    "kaydedildi" yanıtını gönder

GET "/saglik" adresine istek geldiğinde
    "ayakta" yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).expect("web programı derlenmeli");
    let (mut io, oturum, csrf) = csrfli_bos_io();

    let post = csrfli_istek_ile("POST /kaydet", &oturum, &csrf);
    io.istekler.push_back(post.clone());
    io.istekler.push_back("GET /saglik".into());
    io.istekler.push_back(post);
    io.dosya_yaz_sonuclari
        .push_back(Err("disk kullanılamıyor".into()));

    calistir_io(&program, &mut io).expect("worker dosya hatasından sonra yaşamalı");
    assert_eq!(io.sunucu_durumlari, [503, 200, 200]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "dosya kaydı tamamlanamadı; otomatik tekrar yok"
    );
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
    assert_eq!(io.sunucu_yanitlari[2].1, "kaydedildi");
    assert_eq!(
        io.dosyalar.get("medya.txt").map(String::as_str),
        Some("içerik\n"),
        "başarısız istek otomatik tekrarlanmamalı; yalnız sonraki bağımsız istek yazmalı"
    );
}

#[test]
fn commit_sonucu_belirsizse_retry_yapilmaz_worker_ve_sonraki_istek_yasar() {
    let kaynak = r#"
8080 kapısında sunucu başlat

eylem kaydet
    değer döndürmez
    "sayac.txt" dosyasına "eylem-gövdesi" ekle

POST "/kaydet" adresine istek geldiğinde
    herkese açık
    kaydet
    "kaydedildi" yanıtını gönder

GET "/saglik" adresine istek geldiğinde
    "ayakta" yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).expect("web programı derlenmeli");
    let (mut io, oturum, csrf) = csrfli_bos_io();

    let post = csrfli_istek_ile("POST /kaydet", &oturum, &csrf);
    io.istekler.push_back(post.clone());
    io.istekler.push_back("GET /saglik".into());
    io.istekler.push_back(post);
    io.eylem_tamamla_sonuclari
        .push_back(Err(EylemHatasi::commit_sonucu_belirsiz(
            "COMMIT cevabı alınamadı",
        )));

    calistir_io(&program, &mut io).expect("worker belirsiz COMMIT sonucundan sonra yaşamalı");
    assert_eq!(io.sunucu_durumlari, [503, 200, 200]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "işlem sonucu belirsiz; otomatik tekrar yok; uzlaştırma gerekli"
    );
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
    assert_eq!(io.sunucu_yanitlari[2].1, "kaydedildi");
    assert_eq!(
        io.dosyalar.get("sayac.txt").map(String::as_str),
        Some("eylem-gövdesi\n"),
        "ilk eylem otomatik tekrarlanmamalı, ikinci bağımsız eylem tam bir kez yazmalı"
    );
}

#[test]
fn commit_sonucu_belirsiz_cli_yolunda_c027_olur() {
    let kaynak = r#"
eylem kaydet
    değer döndürmez
    "sayac.txt" dosyasına "bir" ekle

kaydet
"#;
    let program = dil::kaynagi_derle(kaynak).expect("program derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.eylem_tamamla_sonuclari
        .push_back(Err(EylemHatasi::commit_sonucu_belirsiz(
            "COMMIT cevabı alınamadı",
        )));

    let tani = calistir_io(&program, &mut io).expect_err("belirsizlik yayılmalı");
    assert_eq!(tani.kod, "C027");
    assert!(tani.mesaj.contains("COMMIT cevabı alınamadı"));
    assert!(!io.dosyalar.contains_key("sayac.txt"));
}

fn unsafe_istek(istek: &str) -> bool {
    matches!(
        istek.split_whitespace().next(),
        Some("POST" | "PUT" | "PATCH" | "DELETE")
    )
}

/// ToplayanIo'nun hermetik belirteç üreticisi ilk anonim oturumda 1'i
/// oturum kimliği, 2'yi CSRF olarak 64 haneli hex'e çevirir.
fn csrfli_istek(istek: &str) -> String {
    let oturum = format!("{:064x}", 1);
    let csrf = format!("{:064x}", 2);
    csrfli_istek_ile(istek, &oturum, &csrf)
}

fn csrfli_istek_ile(istek: &str, oturum: &str, csrf: &str) -> String {
    let mut satirlar = istek.lines();
    let ilk = satirlar.next().unwrap_or(istek);
    let mut cerezler = Vec::new();
    let mut govde = Vec::new();
    for satir in satirlar {
        if let Some(cerez) = satir.strip_prefix("çerez ") {
            cerezler.push(cerez.to_string());
        } else {
            govde.push(satir.to_string());
        }
    }
    cerezler.push(format!("__Host-zee-oturum={}", oturum));
    let mut govde = govde.join("\n");
    if !govde.is_empty() {
        govde.push('&');
    }
    govde.push_str(&format!("_csrf={}", csrf));
    format!("{}\nçerez {}\n{}", ilk, cerezler.join("; "), govde)
}

#[test]
fn istek_parcala_sorgu_ve_govde() {
    let (yontem, yol, veriler) =
        istek_parcala("POST /kaydet?k=1\nad=Zeynep+Eliz&not=%C3%A7ok%20iyi")
            .expect("geçerli form çözülmeli");
    assert_eq!((yontem.as_str(), yol.as_str()), ("POST", "/kaydet"));
    let bul = |a: &str| {
        veriler
            .iter()
            .find(|(ad, _)| ad == a)
            .map(|(_, d)| d.as_str())
    };
    assert_eq!(bul("k"), Some("1"));
    assert_eq!(bul("ad"), Some("Zeynep Eliz"));
    assert_eq!(bul("not"), Some("çok iyi"));
    assert_eq!(bul("yöntem"), Some("POST"));
    assert_eq!(bul("yol"), Some("/kaydet"));

    let (yontem, yol, _) = istek_parcala("/durum").expect("yalın GET çözülmeli");
    assert_eq!((yontem.as_str(), yol.as_str()), ("GET", "/durum"));
}

#[test]
fn bozuk_yuzde_kodlamasi_ve_utf8_formu_400_ile_reddedilir() {
    for istek in [
        "GET /form?ad=%",
        "GET /form?ad=%A",
        "GET /form?ad=%GG",
        "GET /form?%GG=deger",
        "GET /form?ad=%C3%28",
        "GET /form?ad=%FF",
        "POST /form\nad=%GG",
        // K-516: yüzde çözümünden doğan NUL ham NUL gibi reddedilir.
        "GET /form?ad=a%00b",
        "GET /form?a%00d=deger",
        "GET /form?ad=%00",
        "POST /form\nad=a%00b",
        "PUT /form\nad=a%00b",
    ] {
        let (durum, _) = istek_parcala(istek).expect_err("bozuk form kabul edilmemeli");
        assert_eq!(durum, 400, "{istek}");
    }

    let kaynak = "\
8080 kapısında sunucu başlat
GET \"/form\" adresine istek geldiğinde
    \"rota çalıştı\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /form?ad=%GG"]);
    assert_eq!(io.sunucu_durumlari, vec![400]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "istek formunda geçersiz yüzde kodlaması"
    );

    let io = sunucuyla(kaynak, vec!["GET /form?ad=a%00b"]);
    assert_eq!(io.sunucu_durumlari, vec![400]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "istek formu NUL karakteri taşıyamaz"
    );
    // `%2500` çözümü "%00" metnidir; ikinci kez çözülmez.
    let (_, _, veriler) = istek_parcala("GET /form?ad=%2500").expect("yazılı kaçış geçerli");
    assert!(veriler
        .iter()
        .any(|(ad, deger)| ad == "ad" && deger == "%00"));
}

#[test]
fn toplayan_io_anonim_oturumu_sonraki_istege_tasir() {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler.push_back("GET /form".into());
    assert!(io.istek_al().is_some());
    let csrf = io.csrf_belirteci().expect("CSRF");
    let (_, oturum) = io.yazilan_cerezler[0].clone();
    io.yanit_gonder("");
    io.istek_islemini_tamamla().unwrap();
    io.istekler.push_back(format!(
        "POST /kaydet\nçerez __Host-zee-oturum={}\n_csrf={}",
        oturum, csrf
    ));
    assert!(io.istek_al().is_some());
    assert!(io
        .rota_guvenligini_denetle(&RotaErisimi::HerkeseAcik, Some(&csrf), true)
        .is_ok());
    io.istek_islemini_tamamla().unwrap();
}

#[test]
fn csrf_form_rotasindan_durum_degistiren_rotaya_tasinir() {
    let kaynak = "\
8080 kapısında sunucu başlat
GET \"/form\" adresine istek geldiğinde
    csrf belirteci yanıtını gönder
POST \"/kaydet\" adresine istek geldiğinde
    herkese açık
    \"tamam\" yanıtını gönder
";
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec!["GET /form".to_string(), csrfli_istek("POST /kaydet")].into();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari, vec![200, 200]);
    assert_eq!(io.sunucu_yanitlari[1].1, "tamam");
}

#[test]
fn unsafe_rota_politikasiz_derlenmez_ve_onsoz_sirasi_sabittir() {
    let politikasiz = "\
POST \"/kaydet\" adresine istek geldiğinde
    \"tamam\" yanıtını gönder
";
    assert_eq!(
        dil::kaynagi_derle(politikasiz).expect_err("T049").kod,
        "T049"
    );

    let gec = "\
POST \"/kaydet\" adresine istek geldiğinde
    \"hazır\" yaz
    herkese açık
    \"tamam\" yanıtını gönder
";
    assert_eq!(dil::kaynagi_derle(gec).expect_err("T050").kod, "T050");
}

#[test]
fn csrf_ve_zorunlu_alan_kapilari_403_400_ve_200_ayirir() {
    let kaynak = "\
8080 kapısında sunucu başlat
POST \"/kaydet\" adresine istek geldiğinde
    herkese açık
    \"ad\" alanı gerekli
    \"tamam\" yanıtını gönder
";
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler.push_back("GET /form".into());
    io.istek_al();
    let csrf = io.csrf_belirteci().expect("csrf");
    let (_, oturum) = io.yazilan_cerezler[0].clone();
    io.yanit_gonder("");
    io.istek_islemini_tamamla().unwrap();
    io.sunucu_yanitlari.clear();
    io.sunucu_durumlari.clear();
    io.istekler = vec![
        "POST /kaydet\nad=Zeynep".to_string(),
        format!(
            "POST /kaydet\nçerez __Host-zee-oturum={}\nad=Zeynep",
            oturum
        ),
        csrfli_istek_ile("POST /kaydet\nad=Zeynep", &oturum, "sahte"),
        csrfli_istek_ile("POST /kaydet", &oturum, &csrf),
        csrfli_istek_ile("POST /kaydet\nad=Zeynep", &oturum, &csrf),
    ]
    .into();
    calistir_io(&program, &mut io).expect("sunucu sürmeli");
    assert_eq!(io.sunucu_durumlari, vec![403, 403, 403, 400, 200]);
    assert!(io.sunucu_yanitlari[3].1.contains("zorunlu istek alanı"));
    assert_eq!(io.sunucu_yanitlari[4].1, "tamam");
}

#[test]
fn yonlendirme_baslik_enjeksiyonu_c022_ile_reddedilir() {
    let kaynak = "\
8080 kapısında sunucu başlat
GET \"/git\" adresine istek geldiğinde
    hedef isteğin \"hedef\" değeri olsun
    hedef adresine yönlendir
";
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec!["GET /git?hedef=%2Fiyi%0D%0AX-Sahte%3A+evet".to_string()].into();
    // K-324: ret doğru ama artık yalnız o isteği bitirir; sunucu kapanmaz.
    calistir_io(&program, &mut io).expect("enjeksiyon reddi sunucuyu kapatmamalı");
    assert_eq!(io.sunucu_durumlari, vec![500]);
    assert_eq!(io.sunucu_yanitlari[0].1, "istek işlenemedi; sunucu hatası");
    assert!(!io.sunucu_yanitlari[0].1.contains("X-Sahte"));
    assert_eq!(io.istek_tani_gunlugu, vec![(500, "C022".to_string(), 4)]);
}

#[test]
fn sorgu_verisi_rotada_okunur() {
    let kaynak = "\
8080 kapısında sunucu başlat

\"/selamla\" adresine istek geldiğinde
    ad isteğin \"ad\" değeri olsun
    \"Merhaba \" ile ad yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["/selamla?ad=Zeynep"]);
    assert_eq!(
        io.sunucu_yanitlari,
        vec![("/selamla".into(), "Merhaba Zeynep".into())]
    );
}

#[test]
fn form_govdesi_post_ile_gelir() {
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/kaydet\" adresine istek geldiğinde
    herkese açık
    istekte \"not\" varsa
        \"alındı: \" ile isteğin \"not\" değeri yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["POST /kaydet\nnot=s%C3%BCt+al"]);
    assert_eq!(io.sunucu_yanitlari[0].1, "alındı: süt al");
}

#[test]
fn yonlendirme_kaydedilir() {
    let kaynak = "\
8080 kapısında sunucu başlat

\"/eski\" adresine istek geldiğinde
    \"/yeni\" adresine yönlendir
";
    let io = sunucuyla(kaynak, vec!["/eski"]);
    assert_eq!(
        io.sunucu_yanitlari,
        vec![("/eski".into(), "→ /yeni".into())]
    );
}

#[test]
fn html_guvenlisi_kacislar() {
    let kaynak = "\
tehlikeli \"<script>alert(1)</script> & \\\"tırnak\\\"\" olsun
tehlikelinin html güvenlisi yaz
";
    let cikti = dil::kaynagi_calistir(kaynak).expect("çalışmalı");
    assert_eq!(
        cikti,
        vec!["&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;tırnak&quot;"]
    );
}

#[test]
fn yonlendirme_bicim_hatasi_s041() {
    let hata = dil::kaynagi_calistir("\"/x\" yönlendir\n").expect_err("S041");
    assert_eq!(hata.kod, "S041");
}

#[test]
fn istek_sozlugu_yalniz_rotada_var() {
    // Rota dışında "istek" tanımsızdır (A001) — örtük ad sızmaz.
    let hata = dil::kaynagi_calistir("isteğin \"a\" değeri yaz\n").expect_err("A001");
    assert_eq!(hata.kod, "A001");
}

#[test]
fn panel_not_defteri_tam_dongu() {
    // GERÇEK uygulama akışı, hermetik: listele → form → kaydet → yönlendir →
    // yeni not listede (sahte dosya sistemi koşu boyunca yaşar).
    let kaynak = std::fs::read_to_string("../projeler/panel-not-defteri.dil").expect("okunmalı");
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec![
        "/".to_string(),
        "/yonet-gizli123".to_string(),
        csrfli_istek("POST /kaydet-gizli123\nnot=S%C3%BCt+al+%3Cb%3E"),
        "/".to_string(),
    ]
    .into();
    calistir_io(&program, &mut io).expect("çalışmalı");

    assert_eq!(io.sunucu_yanitlari.len(), 4);
    assert!(
        io.sunucu_yanitlari[0].1.contains("İlk notun"),
        "başlangıç notu listede olmalı"
    );
    assert!(io.sunucu_yanitlari[1].1.contains("<form method=post"));
    assert_eq!(
        io.sunucu_yanitlari[2].1, "→ /",
        "kaydet sonrası ana sayfaya yönlendirme"
    );
    let son_liste = &io.sunucu_yanitlari[3].1;
    assert!(
        son_liste.contains("Süt al &lt;b&gt;"),
        "not kaçışlanmış görünmeli: {}",
        son_liste
    );
    assert!(!son_liste.contains("<b>"), "ham HTML sızmamalı");
}

#[test]
fn girisli_panel_oturum_dongusu() {
    // Tam güvenlik akışı: 401 → form/anonim CSRF → yanlış parola →
    // girişte session rotation → rol kapısı → korumalı yazma.
    let kaynak = std::fs::read_to_string("../projeler/girisli-panel.dil").expect("okunmalı");
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec![
        "/yonet".to_string(),
        "/giris".to_string(),
        csrfli_istek("POST /giris-yap\nparola=yanlis"),
        csrfli_istek("POST /giris-yap\nparola=zee2026"),
    ]
    .into();
    calistir_io(&program, &mut io).expect("ilk tur çalışmalı");

    assert_eq!(io.sunucu_durumlari[0], 401);
    assert!(io.sunucu_yanitlari[1].1.contains("name=_csrf"));
    assert_eq!(
        io.sunucu_yanitlari[2].1, "→ /giris",
        "yanlış parola girişe atmalı"
    );
    assert_eq!(
        io.sunucu_yanitlari[3].1, "→ /yonet",
        "doğru parola yönetime almalı"
    );
    assert_eq!(io.yazilan_cerezler.len(), 2, "anonim ve giriş oturumları");
    let (cerez_adi, kimlik) = io.yazilan_cerezler[1].clone();
    assert_eq!(cerez_adi, "__Host-zee-oturum");
    assert_ne!(io.yazilan_cerezler[0].1, kimlik, "session rotation");
    let guvenli = &io.guvenli_cerezler[1];
    assert!(guvenli.secure && guvenli.http_only);
    assert_eq!(guvenli.same_site, "Lax");
    assert_eq!(guvenli.yol, "/");
    assert_eq!(guvenli.azami_omur_saniye, 30 * 60);
    let csrf = format!("{:064x}", 4);

    // Aynı sunucu tarafı oturum deposuyla ikinci istek grubu.
    io.istekler = vec![
        format!("/yonet\nçerez __Host-zee-oturum={}", kimlik),
        csrfli_istek_ile("POST /kaydet\nnot=Gizli+plan", &kimlik, &csrf),
        "/".to_string(),
        csrfli_istek_ile("POST /kaydet\nnot=Korsan", "sahte999", &csrf),
    ]
    .into();
    calistir_io(&program, &mut io).expect("ikinci tur çalışmalı");
    assert!(
        io.sunucu_yanitlari[4].1.contains("<form"),
        "geçerli çerez formu açmalı"
    );
    assert_eq!(
        io.sunucu_yanitlari[5].1, "→ /",
        "kaydet ana sayfaya dönmeli"
    );
    assert!(
        io.sunucu_yanitlari[6].1.contains("Gizli plan"),
        "not listede olmalı"
    );
    assert_eq!(io.sunucu_durumlari[7], 403, "sahte çerez reddedilmeli");

    io.istekler = vec![
        csrfli_istek_ile("POST /cikis", &kimlik, &csrf),
        format!("/yonet\nçerez __Host-zee-oturum={}", kimlik),
    ]
    .into();
    calistir_io(&program, &mut io).expect("çıkış turu");
    assert_eq!(io.sunucu_yanitlari[8].1, "→ /");
    assert_eq!(io.sunucu_durumlari[9], 401, "eski oturum iptal edilmeli");
    assert_eq!(io.guvenli_cerezler.last().unwrap().azami_omur_saniye, 0);
}

/// K-330/ADR-158 eki: hermetik adaptör proje oturum ayarını gerçek runtime ile
/// aynı uygular. Kayar kipte kimlikli istek ömrü `şimdi + N`e taşır ve çerezi
/// yeniler; mutlak kipte erişim ömrü uzatmaz, N dolunca 401 olur.
#[test]
fn hermetik_adaptor_proje_oturum_omrunu_kayar_ve_mutlak_uygular() {
    use dil::web_guvenligi::OturumAyari;
    let program = dil::kaynagi_derle(
        r#"
8080 kapısında sunucu başlat

POST "/gir" adresine istek geldiğinde
    herkese açık
    "m" kullanıcısını "k" rolüyle oturuma al
    "girdi" yanıtını gönder

GET "/cari" adresine istek geldiğinde
    oturum gerekli
    "cari" yanıtını gönder
"#,
    )
    .expect("derlenmeli");
    let tur = |io: &mut ToplayanIo, istek: String| -> u16 {
        io.istekler = vec![istek].into();
        calistir_io(&program, io).expect("tur çalışmalı");
        *io.sunucu_durumlari.last().unwrap()
    };
    let giris = |ayar: Option<OturumAyari>| {
        let mut io = ToplayanIo::yeni(Vec::new());
        if let Some(ayar) = ayar {
            io.oturum_ayarini_belirle(ayar);
        }
        io.istekler.push_back("GET /__test-csrf".into());
        assert!(io.istek_al().is_some());
        let csrf = io.csrf_belirteci().expect("CSRF oturumu");
        let (_, anonim) = io.yazilan_cerezler[0].clone();
        io.yanit_gonder("");
        io.istek_islemini_tamamla().expect("anonim oturum commit'i");
        assert_eq!(
            tur(&mut io, csrfli_istek_ile("POST /gir", &anonim, &csrf)),
            200
        );
        let cerez = io.guvenli_cerezler.last().unwrap().clone();
        (io, cerez)
    };
    let cari = |kimlik: &str| format!("GET /cari\nçerez __Host-zee-oturum={kimlik}");

    // Ayarsız: varsayılan 30 dakika mutlak.
    let (_, cerez) = giris(None);
    assert_eq!(cerez.azami_omur_saniye, 30 * 60);

    // Kayar: her kimlikli istek 300 sn'yi yeniden başlatır; boşta 300 sn bitirir.
    let (mut io, cerez) = giris(Some(OturumAyari::yeni(300, true).unwrap()));
    assert_eq!(cerez.azami_omur_saniye, 300);
    for _ in 0..3 {
        io.bekle_ms(200_000);
        let onceki = io.guvenli_cerezler.len();
        assert_eq!(
            tur(&mut io, cari(&cerez.deger)),
            200,
            "kayar oturum yaşamalı"
        );
        assert_eq!(io.guvenli_cerezler.len(), onceki + 1, "çerez yenilenmeli");
        let yeni = io.guvenli_cerezler.last().unwrap();
        assert_eq!(yeni.deger, cerez.deger, "kayar yeni belirteç üretmez");
        assert_eq!(yeni.azami_omur_saniye, 300);
    }
    io.bekle_ms(301_000);
    assert_eq!(
        tur(&mut io, cari(&cerez.deger)),
        401,
        "boşta kalan oturum biter"
    );

    // Mutlak: erişim ömrü uzatmaz, çerez yenilenmez; oluşturmadan 300 sn sonra 401.
    let (mut io, cerez) = giris(Some(OturumAyari::yeni(300, false).unwrap()));
    assert_eq!(cerez.azami_omur_saniye, 300);
    io.bekle_ms(200_000);
    let onceki = io.guvenli_cerezler.len();
    assert_eq!(tur(&mut io, cari(&cerez.deger)), 200);
    assert_eq!(
        io.guvenli_cerezler.len(),
        onceki,
        "mutlak kip çerez yenilemez"
    );
    io.bekle_ms(101_000);
    assert_eq!(tur(&mut io, cari(&cerez.deger)), 401, "mutlak ömür uzamaz");
}

#[test]
fn dogrulanmis_oturum_kullanici_ve_rolu_rota_ortamina_tasir() {
    let kaynak = r#"
8080 kapısında sunucu başlat

POST "/giris" adresine istek geldiğinde
    herkese açık
    "9f4bd2c8-4bd4-4b69-9f73-17a5df2a8a20" kullanıcısını "yönetici" rolüyle oturuma al
    "/kim" adresine yönlendir

GET "/kim" adresine istek geldiğinde
    "yönetici" yetkisi gerekli
    kimlik oturumun "kimlik" değeri olsun
    kullanıcı oturumun "kullanıcı" değeri olsun
    rol oturumun "rol" değeri olsun
    oluşturulma oturumun "oluşturulma_ms" değeri olsun
    kimlik ile "|" ile kullanıcı ile "|" ile rol ile "|" ile oluşturulma yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).expect("oturum sözlüğü derlenmeli");
    let (mut io, anonim, csrf) = csrfli_bos_io();
    io.istekler
        .push_back(csrfli_istek_ile("POST /giris", &anonim, &csrf));
    calistir_io(&program, &mut io).expect("giriş çalışmalı");
    let (_, kimlik) = io.yazilan_cerezler.last().cloned().expect("yeni oturum");

    io.istekler.push_back(format!(
        "GET /kim\nçerez __Host-zee-oturum={}; __zee_ic_oturum_kimligi=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa; __zee_ic_oturum_kullanicisi=sahte; __zee_ic_oturum_rolu=sahte; __zee_ic_oturum_olusturma_ms=-1; __zee_ic_oturum_son_erisim_ms=-1; __zee_ic_oturum_son_gecerlilik_ms=-1",
        kimlik
    ));
    calistir_io(&program, &mut io).expect("korumalı rota çalışmalı");
    let yanit = &io.sunucu_yanitlari.last().unwrap().1;
    let alanlar = yanit.split('|').collect::<Vec<_>>();
    assert_eq!(alanlar.len(), 4);
    assert_eq!(alanlar[0].len(), 64);
    assert_ne!(alanlar[0], kimlik, "ham belirteç uygulamaya açılmamalı");
    assert_eq!(alanlar[1], "9f4bd2c8-4bd4-4b69-9f73-17a5df2a8a20");
    assert_eq!(alanlar[2], "yönetici");
    assert_eq!(alanlar[3], "0");
}

#[test]
fn web_oturumu_listeleme_ve_iptal_intrinsicleri_derlenir() {
    let kaynak = r#"
kullanıcı "mustafa" olsun
oturumlar kullanıcı ile web oturumlarını listelemeyi dene olsun
kimlik "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" olsun
iptal kimlik ile web oturumunu iptal etmeyi dene olsun
"tamam" yaz
"#;
    dil::kaynagi_derle(kaynak).expect("web oturumu yönetim yüzeyi derlenmeli");
}

#[test]
fn oturum_sozlugu_rota_disina_sizmaz() {
    let hata = dil::kaynagi_derle("oturumun \"kullanıcı\" değerini yaz\n")
        .expect_err("örtük oturum sözlüğü yalnız rotada olmalı");
    assert_eq!(hata.kod, "A001");
}

#[test]
fn onekli_rota_kuyrugu_yakalar() {
    // K-055: "/yazi/" önekli adrese... — kimlik, yol metninden çıkarılır.
    let kaynak = "\
8080 kapısında sunucu başlat

\"/yazi/\" önekli adrese istek geldiğinde
    yol isteğin \"yol\" değeri olsun
    kimlik yolun \"/yazi/\" yerine \"\" değişmişi olsun
    \"yazı no: \" ile kimlik yanıtını gönder

\"/\" adresine istek geldiğinde
    \"ana sayfa\" yanıtını gönder
";
    let io = {
        let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
        let mut io = ToplayanIo::yeni(Vec::new());
        io.istekler = vec!["/yazi/42".to_string(), "/".to_string()].into();
        calistir_io(&program, &mut io).expect("çalışmalı");
        io
    };
    assert_eq!(io.sunucu_yanitlari[0].1, "yazı no: 42");
    assert_eq!(io.sunucu_yanitlari[1].1, "ana sayfa");
}

#[test]
fn girisli_panel_not_siler() {
    // K-059 pratiği: dosya-satırı silme SAF ZEE (süz + birleştir + yaz).
    let kaynak = std::fs::read_to_string("../projeler/girisli-panel.dil").expect("okunmalı");
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec![
        "/giris".to_string(),
        csrfli_istek("POST /giris-yap\nparola=zee2026"),
    ]
    .into();
    calistir_io(&program, &mut io).expect("giriş turu");
    let (_, kimlik) = io.yazilan_cerezler[1].clone();
    let csrf = format!("{:064x}", 4);

    io.sunucu_yanitlari.clear();
    io.sunucu_durumlari.clear();
    io.istekler = vec![
        csrfli_istek_ile("POST /kaydet\nnot=Silinecek", &kimlik, &csrf),
        csrfli_istek_ile("POST /kaydet\nnot=Kalacak", &kimlik, &csrf),
        format!("/sil?not=Silinecek\nçerez oturum={}", kimlik),
        "/".to_string(),
        csrfli_istek_ile("POST /sil\nnot=Silinecek", &kimlik, &csrf),
        "/".to_string(),
    ]
    .into();
    calistir_io(&program, &mut io).expect("silme turu");
    let get_sonrasi = &io.sunucu_yanitlari[3].1;
    assert!(
        get_sonrasi.contains("Silinecek"),
        "GET durum değiştirmemeli: {}",
        get_sonrasi
    );
    let son = &io.sunucu_yanitlari[5].1;
    assert!(son.contains("Kalacak"), "{}", son);
    assert!(
        !son.contains("Silinecek"),
        "silinen not listede kalmamalı: {}",
        son
    );
}

#[test]
fn cerez_silme_kaydedilir() {
    // K-073: çıkış gerçek silme başlığı üretir.
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/cikis\" adresine istek geldiğinde
    herkese açık
    \"oturum\" çerezini sil
    \"/\" adresine yönlendir
";
    let io = sunucuyla(kaynak, vec!["POST /cikis"]);
    assert_eq!(
        io.yazilan_cerezler,
        vec![("oturum".into(), "×silindi".into())]
    );
    assert_eq!(io.sunucu_yanitlari[0].1, "→ /");
}

#[test]
fn eylem_ayni_is_kuralini_cli_ve_webden_calistirir() {
    let kaynak = "\
eylem notu kaydet
    notu Metin olarak al
    değer döndürmez
    \"notlar.txt\" dosyasına notu ekle

\"CLI notu\" ile notu kaydet
8080 kapısında sunucu başlat

POST \"/notlar\" adresine istek geldiğinde
    herkese açık
    not isteğin \"not\" değeri olsun
    not ile notu kaydet
    \"kaydedildi\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["POST /notlar\nnot=Web+notu"]);
    assert_eq!(
        io.dosyalar["notlar.txt"], "CLI notu\nWeb notu\n",
        "durum={:?}, yanıt={:?}",
        io.sunucu_durumlari, io.sunucu_yanitlari
    );
    assert_eq!(io.sunucu_yanitlari[0].1, "kaydedildi");
}

#[test]
fn eylem_acik_imza_ister() {
    let kaynak = "\
eylem notu kaydet
    notu al
    \"notlar.txt\" dosyasına notu ekle
";
    let hata = dil::kaynagi_derle(kaynak).expect_err("T043 bekleniyor");
    assert_eq!(hata.kod, "T043");
}

#[test]
fn get_dogrudan_ve_dolayli_yazmayi_reddeder() {
    let dogrudan = "\
GET \"/sil\" adresine istek geldiğinde
    \"durum.txt\" dosyasına \"değişti\" yaz
";
    assert_eq!(dil::kaynagi_derle(dogrudan).expect_err("T045").kod, "T045");

    let dolayli = "\
eylem durumu değiştir
    değer döndürmez
    \"durum.txt\" dosyasına \"değişti\" yaz

GET \"/sil\" adresine istek geldiğinde
    durumu değiştir
";
    assert_eq!(dil::kaynagi_derle(dolayli).expect_err("T045").kod, "T045");
}

#[test]
fn yazan_post_rotasi_mutlaka_eylem_cagirir() {
    let kaynak = "\
POST \"/notlar\" adresine istek geldiğinde
    herkese açık
    \"notlar.txt\" dosyasına \"doğrudan\" ekle
";
    assert_eq!(dil::kaynagi_derle(kaynak).expect_err("T046").kod, "T046");
}

#[test]
fn eylem_http_adaptorune_baglanamaz() {
    let kaynak = "\
eylem yanıt ver
    değer döndürmez
    \"olmaz\" yanıtını gönder
";
    assert_eq!(dil::kaynagi_derle(kaynak).expect_err("T044").kod, "T044");
}

#[test]
fn eylem_geri_alinamayan_ciktiyi_tasimaz() {
    let kaynak = "\
eylem raporu üret
    değer döndürmez
    \"yarım çıktı\" yaz
";
    assert_eq!(dil::kaynagi_derle(kaynak).expect_err("T048").kod, "T048");
}

#[test]
fn yanlis_yontem_405_olmayan_yol_404_doner() {
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/notlar\" adresine istek geldiğinde
    herkese açık
    \"tamam\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /notlar", "GET /yok"]);
    assert_eq!(io.sunucu_durumlari, vec![405, 404]);
    // RFC-0047 A (ADR-182): 405 yolun yöntemlerini `Allow` ile bildirir.
    assert_eq!(io.izinli_yontemler, ["POST"]);
    assert!(io.sunucu_yanitlari[0].1.contains("HTTP yöntemini"));
    assert!(io.sunucu_yanitlari[1].1.contains("aranan sayfa yok"));
}

#[test]
fn fazla_govde_ve_alan_413_doner() {
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/al\" adresine istek geldiğinde
    herkese açık
    \"tamam\" yanıtını gönder
";
    let buyuk = format!("POST /al\nveri={}", "x".repeat(64 * 1024 + 1));
    let alanlar = (0..101)
        .map(|i| format!("a{}=1", i))
        .collect::<Vec<_>>()
        .join("&");
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = vec![buyuk, format!("POST /al\n{}", alanlar)].into();
    calistir_io(&program, &mut io).expect("sunucu sürmeli");
    assert_eq!(io.sunucu_durumlari, vec![413, 413]);
}

#[test]
fn put_patch_delete_govdeleri_cozulur() {
    let kaynak = "\
8080 kapısında sunucu başlat

PUT \"/put\" adresine istek geldiğinde
    herkese açık
    isteğin \"değer\" değeri yanıtını gönder
PATCH \"/patch\" adresine istek geldiğinde
    herkese açık
    isteğin \"değer\" değeri yanıtını gönder
DELETE \"/delete\" adresine istek geldiğinde
    herkese açık
    isteğin \"değer\" değeri yanıtını gönder
";
    let io = sunucuyla(
        kaynak,
        vec![
            "PUT /put\ndeğer=bir",
            "PATCH /patch\ndeğer=iki",
            "DELETE /delete\ndeğer=üç",
        ],
    );
    assert_eq!(
        io.sunucu_yanitlari
            .iter()
            .map(|(_, govde)| govde.as_str())
            .collect::<Vec<_>>(),
        vec!["bir", "iki", "üç"]
    );
}

#[test]
fn istek_son_tarihi_504_doner() {
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/yavaş\" adresine istek geldiğinde
    31 saniye bekle
    \"geç kaldı\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /yavaş"]);
    assert_eq!(io.sunucu_durumlari, vec![504]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "istek 30 saniyelik son tarihini aştı"
    );
}

#[test]
fn zaman_asimi_tamponlu_yaniti_cerezi_ve_oturum_mutasyonunu_birlikte_geri_alir() {
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/gec\" adresine istek geldiğinde
    herkese açık
    \"Mustafa\" kullanıcısını \"yönetici\" rolüyle oturuma al
    31 saniye bekle
    \"geç başarı\" yanıtını gönder

GET \"/korumali\" adresine istek geldiğinde
    oturum gerekli
    \"oturum sızdı\" yanıtını gönder
";
    let sızmış_kimlik = format!("{:064x}", 3);
    let ikinci = format!("GET /korumali\nçerez __Host-zee-oturum={}", sızmış_kimlik);
    let io = sunucuyla(kaynak, vec!["POST /gec", &ikinci]);

    assert_eq!(io.sunucu_durumlari, vec![504, 401]);
    assert_eq!(
        io.sunucu_yanitlari[0].1, "istek 30 saniyelik son tarihini aştı",
        "zaman aşımı yanıtı sabit 504 olmalı (K-403: yanıt rotayı bitirdiğinden bekleme yanıttan önce)"
    );
    assert!(
        io.yazilan_cerezler.is_empty(),
        "geri alınan girişin çerezi sonraki yanıta sızmamalı"
    );
}

#[test]
fn rota_hatasi_tamponlu_yaniti_cerezi_ve_oturum_mutasyonunu_geri_alir() {
    let kaynak = "\
8080 kapısında sunucu başlat

POST \"/bozuk\" adresine istek geldiğinde
    herkese açık
    \"Mustafa\" kullanıcısını \"yönetici\" rolüyle oturuma al
    erken \"erken.txt\" dosyasını \"text/plain\" türünde \"e.txt\" adıyla ek olarak göndermeyi dene olsun
    sonuç 1 in 0 a bölümü olsun

GET \"/korumali\" adresine istek geldiğinde
    oturum gerekli
    \"oturum sızdı\" yanıtını gönder
";
    // K-403: `yanıtını gönder` artık rotayı bitirdiğinden tamponlanmış yanıt
    // sonrası hata, rotayı bitirmeyen dosya yanıtı (`Sonuç`) ile kurulur.
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dosyalar
        .insert("erken.txt".into(), "erken başarı".into());
    io.istekler.push_back("GET /__test-csrf".into());
    assert!(io.istek_al().is_some());
    let csrf = io.csrf_belirteci().expect("CSRF oturumu");
    let (_, anonim) = io.yazilan_cerezler[0].clone();
    io.yanit_gonder("");
    io.istek_islemini_tamamla().unwrap();
    io.sunucu_yanitlari.clear();
    io.sunucu_durumlari.clear();
    io.yazilan_cerezler.clear();
    io.guvenli_cerezler.clear();

    io.istekler
        .push_back(csrfli_istek_ile("POST /bozuk", &anonim, &csrf));
    let sızmış_kimlik = format!("{:064x}", 3);
    io.istekler.push_back(format!(
        "GET /korumali\nçerez __Host-zee-oturum={}",
        sızmış_kimlik
    ));
    // K-324: rota hatası istek-yereldir; aynı worker sonraki isteği alır.
    calistir_io(&program, &mut io).expect("sunucu rota hatasında sürmeli");
    assert!(io.yazilan_cerezler.is_empty());
    assert_eq!(io.sunucu_durumlari, vec![500, 401]);
    assert_eq!(io.sunucu_yanitlari[0].1, "istek işlenemedi; sunucu hatası");
    assert!(!io.sunucu_yanitlari[0].1.contains("erken başarı"));
    assert_eq!(io.istek_tani_gunlugu, vec![(500, "C003".to_string(), 7)]);
}

#[test]
fn eylem_calisma_hatasinda_tum_dosyalari_geri_alir() {
    let kaynak = "\
eylem bozuk kaydet
    değer döndürmez
    \"bir.txt\" dosyasına \"bir\" yaz
    \"iki.txt\" dosyasına \"iki\" yaz
    sonuç 1 in 0 a bölümü olsun

bozuk kaydet
";
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    let hata = calistir_io(&program, &mut io).expect_err("çalışma hatası");
    assert_eq!(hata.kod, "C003");
    assert!(io.dosyalar.is_empty(), "yarım yazma görünmemeli");
}

#[test]
fn basarisiz_sonuc_ic_savepointi_geri_alir() {
    let kaynak = "\
eylem iç adımı dene
    Metin sonucu döndürür
    \"gunluk.txt\" dosyasına \"iç\" ekle
    başarılı yanlış olsun
    başarılı ise
        \"beklenmeyen başarı\" döndür
    değilse
        \"beklenen hata\" hatasını döndür

eylem dış adımı çalıştır
    değer döndürmez
    \"gunluk.txt\" dosyasına \"önce\" ekle
    sonuç iç adımı dene olsun
    \"gunluk.txt\" dosyasına \"sonra\" ekle

dış adımı çalıştır
";
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    calistir_io(&program, &mut io).expect("dış eylem tamamlanmalı");
    assert_eq!(io.dosyalar["gunluk.txt"], "önce\nsonra\n");
}

#[test]
fn ayni_yontem_ve_yol_iki_kez_baglanamaz() {
    let kaynak = "\
GET \"/x\" adresine istek geldiğinde
    \"bir\" yanıtını gönder
GET \"/x\" adresine istek geldiğinde
    \"iki\" yanıtını gönder
";
    assert_eq!(dil::kaynagi_derle(kaynak).expect_err("T047").kod, "T047");
}

#[test]
fn istemci_adresi_web_disinda_bostur_ve_islem_etkisi_korunur() {
    let program = dil::kaynagi_derle("istemci adresi yaz\n").unwrap();
    let mut io = ToplayanIo::yeni(Vec::new());
    calistir_io(&program, &mut io).unwrap();
    assert_eq!(io.cikti, [""]);
    let error =
        dil::kaynagi_derle("eylem denetimYaz\n    Metin döndürür\n    istemci adresi döndür\n")
            .unwrap_err();
    assert_eq!(error.kod, "T044");
}

#[test]
fn istek_heap_butcesi_asimi_503_olur_ve_worker_temiz_butceyle_yasar() {
    // Her istek ayrı bütçe alır: tek isteğin C024'ü yalnız o isteği bitirir.
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/agir\" adresine istek geldiğinde
    yük \"x\" olsun
    20 kez tekrarla
        yük yük ile yük olsun
    depo boş liste olsun
    70 kez tekrarla
        depoya yükü ekle
    \"bitmemeliydi\" yanıtını gönder

GET \"/saglik\" adresine istek geldiğinde
    yük \"x\" olsun
    20 kez tekrarla
        yük yük ile yük olsun
    depo boş liste olsun
    40 kez tekrarla
        depoya yükü ekle
    \"ayakta\" yanıtını gönder
";
    let io = sunucuyla(
        kaynak,
        vec!["GET /agir", "GET /saglik", "GET /agir", "GET /saglik"],
    );
    assert_eq!(io.sunucu_durumlari, vec![503, 200, 503, 200]);
    assert_eq!(
        io.sunucu_yanitlari[0].1,
        "istek güvenli kaynak bütçesini aştı; otomatik tekrar yok"
    );
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
}

#[test]
fn istek_adim_butcesi_asimi_503_olur_ve_worker_yasar() {
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/sonsuz\" adresine istek geldiğinde
    i 0 olsun
    i 1 den küçük olduğu sürece
        i 0 olsun
    \"bitmemeliydi\" yanıtını gönder

GET \"/saglik\" adresine istek geldiğinde
    \"ayakta\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /sonsuz", "GET /saglik"]);
    assert_eq!(io.sunucu_durumlari, vec![503, 200]);
    assert_eq!(io.sunucu_yanitlari[1].1, "ayakta");
}

#[test]
fn dongude_metin_birlestiren_html_sayfasi_heap_butcesine_takilmaz() {
    // 5000 satır × ~116 bayt: eski muhasebe her turu yeni kopya sayıp O(n²)
    // tüketiyordu ve sayfa C024 ile düşüyordu.
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/liste\" adresine istek geldiğinde
    html \"\" olsun
    5000 kez tekrarla
        html html ile \"<tr><td>kayıt</td><td>örnek açıklama metni</td><td>12,50</td><td>tamam</td><td>2026-10-20</td><td>-</td></tr>\" olsun
    html yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /liste"]);
    assert_eq!(io.sunucu_durumlari, vec![200]);
    assert!(io.sunucu_yanitlari[0].1.len() > 5000 * 100);
}

#[test]
fn rota_calisma_hatalari_500_olur_ve_worker_yasar() {
    // K-324/ADR-157: C000 dışı her rota tanısı yalnız o isteği bitirir.
    let kaynak = "\
8080 kapısında sunucu başlat

işlem düş
    sayıyı al
    sayı 0 a eşitse
        0 döndür
    kalan sayı ile 1 in farkı olsun
    sonuç kalan için düş olsun
    toplam sonuç ile 1 in toplamı olsun
    toplamı döndür

GET \"/bol\" adresine istek geldiğinde
    sonuç 1 in 0 a bölümü olsun
    \"bitmemeliydi\" yanıtını gönder

GET \"/sayi\" adresine istek geldiğinde
    girdi isteğin \"n\" değeri olsun
    sayı girdinin sayısı olsun
    \"bitmemeliydi\" yanıtını gönder

GET \"/derin\" adresine istek geldiğinde
    x 600 için düş olsun
    \"bitmemeliydi\" yanıtını gönder

GET \"/dogrula\" adresine istek geldiğinde
    1 2 ye eşit olmalı
    \"bitmemeliydi\" yanıtını gönder

GET \"/saglik\" adresine istek geldiğinde
    \"ayakta\" yanıtını gönder
";
    // C019 debug derlemede resmî yürütme yığınını ister (K-178).
    let io = std::thread::Builder::new()
        .stack_size(dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.calistirma_yigin_bayti())
        .spawn(move || {
            sunucuyla(
                kaynak,
                vec![
                    "GET /bol",
                    "GET /sayi?n=abc",
                    "GET /derin",
                    "GET /dogrula",
                    "GET /saglik",
                ],
            )
        })
        .expect("yürütme iş parçacığı")
        .join()
        .expect("yürütme tamamlanmalı");
    assert_eq!(io.sunucu_durumlari, vec![500, 500, 500, 500, 200]);
    for (_, yanit) in &io.sunucu_yanitlari[..4] {
        assert_eq!(yanit, "istek işlenemedi; sunucu hatası");
    }
    assert_eq!(io.sunucu_yanitlari[4].1, "ayakta");
    let kodlar: Vec<&str> = io
        .istek_tani_gunlugu
        .iter()
        .map(|(durum, kod, _)| {
            assert_eq!(*durum, 500);
            kod.as_str()
        })
        .collect();
    assert_eq!(kodlar, vec!["C003", "C004", "C019", "D001"]);
}

#[test]
fn istek_duzeyi_503_ve_504_operator_gunlugune_duser() {
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/sonsuz\" adresine istek geldiğinde
    i 0 olsun
    i 1 den küçük olduğu sürece
        i 0 olsun
    \"bitmemeliydi\" yanıtını gönder

GET \"/yavaş\" adresine istek geldiğinde
    31 saniye bekle
    \"geç kaldı\" yanıtını gönder
";
    let io = sunucuyla(kaynak, vec!["GET /sonsuz", "GET /yavaş"]);
    assert_eq!(io.sunucu_durumlari, vec![503, 504]);
    let kodlar: Vec<(u16, &str)> = io
        .istek_tani_gunlugu
        .iter()
        .map(|(durum, kod, _)| (*durum, kod.as_str()))
        .collect();
    assert_eq!(kodlar, vec![(503, "C023"), (504, "Ç001")]);
}

#[test]
fn istek_hatasi_yaniti_ret_kumesi_yalniz_ic_tutarliliktir() {
    use dil::yorumlayici::istek_hatasi_yaniti;
    assert_eq!(istek_hatasi_yaniti("C000"), None);
    assert_eq!(istek_hatasi_yaniti("Ç000"), None);
    for kod in ["C013", "C021", "C023", "C024", "C027"] {
        assert_eq!(
            istek_hatasi_yaniti(kod).map(|(durum, _)| durum),
            Some(503),
            "{kod}"
        );
    }
    for kod in [
        "C003", "C004", "C010", "C018", "C019", "C020", "C022", "C025", "D001",
    ] {
        assert_eq!(
            istek_hatasi_yaniti(kod),
            Some((500, "istek işlenemedi; sunucu hatası")),
            "{kod}"
        );
    }
}

#[test]
fn operator_gunluk_satiri_sorgusuz_tek_satir_ve_kacislidir() {
    use dil::tani::Tani;
    use dil::yorumlayici::istek_tani_gunluk_satiri;
    let tani = Tani::yeni(
        "C004",
        "\"x\r\nzee-web sahte\" sayıya çevrilemedi".to_string(),
        9,
        1,
        1,
    );
    let satir = istek_tani_gunluk_satiri(500, &tani, Some(("GET", "/sayi\r\nX: y?n=gizli#parca")));
    assert_eq!(
        satir,
        "zee-web istek-hatası durum=500 kod=C004 satır=9 yöntem=GET \
         yol=\"/sayi\\r\\nX: y\" mesaj=\"\\\"x\\r\\nzee-web sahte\\\" sayıya çevrilemedi\""
    );
    assert!(!satir.contains('\n') && !satir.contains('\r') && !satir.contains("gizli"));

    let uzun = Tani::yeni("C024", "ş".repeat(5000), 1, 1, 1);
    let kirpik = istek_tani_gunluk_satiri(503, &uzun, None);
    assert!(kirpik.len() <= 4096 && kirpik.ends_with("…\""));
    assert!(!kirpik.contains("yöntem="));
}

/// K-335: `herkese açık önbelleklenebilir N saniye` yalnız GET/HEAD'de ve
/// oturum/CSRF/çerez yüzeyine (çağrılan işlem dahil) dokunmayan rotada derlenir.
#[test]
fn onbelleklenebilir_rota_yalniz_oturumsuz_get_head_rotasinda_derlenir() {
    let gecerli = "\
8080 kapısında sunucu başlat
GET \"/\" adresine istek geldiğinde
    herkese açık önbelleklenebilir 300 saniye
    \"merhaba\" yanıtını gönder
HEAD \"/\" adresine istek geldiğinde
    herkese açık önbelleklenebilir 86400 saniye
    \"merhaba\" yanıtını gönder
";
    assert!(dil::kaynagi_derle(gecerli).is_ok());

    let kod = |kaynak: &str| dil::kaynagi_derle(kaynak).expect_err("tanı").kod;
    for yontem in ["POST", "PUT", "PATCH", "DELETE"] {
        let kaynak = format!(
            "{yontem} \"/k\" adresine istek geldiğinde\n    herkese açık önbelleklenebilir 60 saniye\n    \"tamam\" yanıtını gönder\n"
        );
        assert_eq!(kod(&kaynak), "T056", "{yontem}");
    }
    for govde in [
        "    b csrf belirteci olsun\n    b yanıtını gönder\n",
        "    ad oturumun \"kullanıcı\" değeri olsun\n    ad yanıtını gönder\n",
        "    tema çerezlerin \"tema\" değeri olsun\n    tema yanıtını gönder\n",
        "    s belirteç ver olsun\n    s yanıtını gönder\n",
    ] {
        let kaynak = format!(
            "işlem belirteç ver\n    csrf belirteci döndür\n\nGET \"/k\" adresine istek geldiğinde\n    herkese açık önbelleklenebilir 60 saniye\n{govde}"
        );
        assert_eq!(kod(&kaynak), "T057", "{govde}");
    }
    // Çağrılan işlemin `oturum` adlı yereli istek oturumu değildir.
    let yerel = "\
işlem selam ver
    oturum \"misafir\" olsun
    oturumu döndür
GET \"/s\" adresine istek geldiğinde
    herkese açık önbelleklenebilir 60 saniye
    s selam ver olsun
    s yanıtını gönder
";
    assert!(dil::kaynagi_derle(yerel).is_ok());
    for bozuk in [
        "herkese açık önbelleklenebilir 0 saniye",
        "herkese açık önbelleklenebilir 86401 saniye",
        "herkese açık önbelleklenebilir saniye",
        "herkese açık önbelleklenebilir 5 dakika",
    ] {
        let kaynak = format!(
            "GET \"/k\" adresine istek geldiğinde\n    {bozuk}\n    \"x\" yanıtını gönder\n"
        );
        assert_eq!(kod(&kaynak), "S043", "{bozuk}");
    }
}

/// K-335: önbellek izni yalnız eşleşen önbelleklenebilir rota için adaptöre
/// iletilir; sıradan rota ve eşleşmeyen istek izin üretmez.
#[test]
fn onbellek_izni_yalniz_eslesen_onbelleklenebilir_rotada_adaptore_gider() {
    let io = sunucuyla(
        "\
8080 kapısında sunucu başlat
GET \"/acik\" adresine istek geldiğinde
    herkese açık önbelleklenebilir 120 saniye
    \"herkese\" yanıtını gönder
GET \"/duz\" adresine istek geldiğinde
    \"düz\" yanıtını gönder
",
        vec!["GET /acik", "GET /duz", "GET /yok", "GET /acik?sayfa=2"],
    );
    assert_eq!(io.sunucu_durumlari, vec![200, 200, 404, 200]);
    assert_eq!(io.onbellek_izinleri, vec![120, 120]);
}

/// K-404 (GB, ZeeMail dış inceleme): parola değişiminden sonra kullanıcının
/// ÖTEKİ oturumları dil değişikliği olmadan kapatılır. Desen yalnız K-188
/// listeleme/iptal ve `oturuma al` döndürmesini kullanır: aynı kullanıcının
/// diğer oturumları 401 olur, başka kullanıcı etkilenmez, geçerli oturum
/// istenirse yeni belirteçle döndürülür (eski belirteç de 401).
#[test]
fn parola_degisiminde_oteki_oturumlar_mevcut_yuzeyle_kapatilir() {
    let kaynak = r#"
8080 kapısında sunucu başlat

POST "/giris-ali" adresine istek geldiğinde
    herkese açık
    "ali" kullanıcısını "üye" rolüyle oturuma al
    "tamam" yanıtını gönder

POST "/giris-veli" adresine istek geldiğinde
    herkese açık
    "veli" kullanıcısını "üye" rolüyle oturuma al
    "tamam" yanıtını gönder

GET "/form" adresine istek geldiğinde
    csrf belirteci yanıtını gönder

GET "/kim" adresine istek geldiğinde
    oturum gerekli
    oturumun "kullanıcı" değeri yanıtını gönder

POST "/parola" adresine istek geldiğinde
    oturum gerekli
    kullanıcı oturumun "kullanıcı" değeri olsun
    rol oturumun "rol" değeri olsun
    mevcut oturumun "kimlik" değeri olsun
    sonuç kullanıcı ile web oturumlarını listelemeyi dene olsun
    sonuç başarılıysa
        girdiler sonucun değeri olsun
        her girdi için
            kimlik girdinin "kimlik" değeri olsun
            kimlik mevcut a eşit değilse
                iptal kimlik ile web oturumunu iptal etmeyi dene olsun
        kullanıcı kullanıcısını rol rolüyle oturuma al
        "döndürüldü" yanıtını gönder
    değilse
        "oturumlar kapatılamadı" yanıtını 503 durumuyla gönder

POST "/parola-hata" adresine istek geldiğinde
    oturum gerekli
    kullanıcı oturumun "kullanıcı" değeri olsun
    mevcut oturumun "kimlik" değeri olsun
    sonuç kullanıcı ile web oturumlarını listelemeyi dene olsun
    sonuç başarılıysa
        girdiler sonucun değeri olsun
        her girdi için
            kimlik girdinin "kimlik" değeri olsun
            kimlik mevcut a eşit değilse
                iptal kimlik ile web oturumunu iptal etmeyi dene olsun
    sayılar 1, 2 listesi olsun
    taşan sayıların 5. öğesi olsun
    "ulaşılmaz" yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).expect("öteki oturumları kapatma deseni derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    let tur = |io: &mut ToplayanIo, istek: String| -> (u16, String) {
        io.istekler.push_back(istek);
        calistir_io(&program, io).expect("istek çalışmalı");
        let durum = *io.sunucu_durumlari.last().unwrap();
        (durum, io.sunucu_yanitlari.last().unwrap().1.clone())
    };
    let son_cerez = |io: &ToplayanIo| io.yazilan_cerezler.last().unwrap().1.clone();
    // Her giriş taze anonim form oturumundan yapılır (giriş anonimi iptal eder).
    let giris = |io: &mut ToplayanIo, yol: &str| -> String {
        let (durum, csrf) = tur(io, "GET /form".into());
        assert_eq!(durum, 200);
        let anonim = son_cerez(io);
        let (durum, _) = tur(io, csrfli_istek_ile(&format!("POST {yol}"), &anonim, &csrf));
        assert_eq!(durum, 200, "{yol}");
        son_cerez(io)
    };
    let ali_1 = giris(&mut io, "/giris-ali");
    let ali_2 = giris(&mut io, "/giris-ali");
    let ali_3 = giris(&mut io, "/giris-ali");
    let veli = giris(&mut io, "/giris-veli");
    let kim = |io: &mut ToplayanIo, belirtec: &str| -> u16 {
        tur(io, format!("GET /kim\nçerez __Host-zee-oturum={belirtec}")).0
    };
    for b in [&ali_1, &ali_2, &ali_3, &veli] {
        assert_eq!(kim(&mut io, b), 200, "başlangıçta dört oturum geçerli");
    }

    // Olumsuz: iptallerden sonra rota hatası → istek taslağı geri alınır,
    // hiçbir oturum kapanmaz (yarım parola değişimi oturum bırakmaz).
    let (_, csrf_1) = tur(
        &mut io,
        format!("GET /form\nçerez __Host-zee-oturum={ali_1}"),
    );
    let (durum, _) = tur(
        &mut io,
        csrfli_istek_ile("POST /parola-hata", &ali_1, &csrf_1),
    );
    assert_eq!(durum, 500, "rota hatası 500");
    for b in [&ali_1, &ali_2, &ali_3, &veli] {
        assert_eq!(kim(&mut io, b), 200, "geri alınan iptal uygulanmamalı");
    }

    // ali_2 parolasını değiştirir.
    let (_, csrf_2) = tur(
        &mut io,
        format!("GET /form\nçerez __Host-zee-oturum={ali_2}"),
    );
    let (durum, govde) = tur(&mut io, csrfli_istek_ile("POST /parola", &ali_2, &csrf_2));
    assert_eq!((durum, govde.as_str()), (200, "döndürüldü"));
    let yeni = son_cerez(&io);
    assert_ne!(yeni, ali_2, "geçerli oturum yeni belirteçle döndürülmeli");
    let guvenli = io.guvenli_cerezler.last().unwrap();
    assert!(guvenli.secure && guvenli.http_only && guvenli.azami_omur_saniye > 0);

    assert_eq!(kim(&mut io, &ali_1), 401, "öteki oturum kapanmalı");
    assert_eq!(kim(&mut io, &ali_3), 401, "öteki oturum kapanmalı");
    assert_eq!(
        kim(&mut io, &ali_2),
        401,
        "döndürülen eski belirteç geçersiz"
    );
    assert_eq!(kim(&mut io, &yeni), 200, "geçerli kullanıcı oturumda kalır");
    assert_eq!(
        kim(&mut io, &veli),
        200,
        "başka kullanıcının oturumu etkilenmez"
    );
    assert_eq!(
        tur(&mut io, format!("GET /kim\nçerez __Host-zee-oturum={yeni}")).1,
        "ali"
    );

    // İkinci değişim: yalnız tek oturum kaldığında desen idempotenttir.
    let (_, csrf_y) = tur(
        &mut io,
        format!("GET /form\nçerez __Host-zee-oturum={yeni}"),
    );
    let (durum, _) = tur(&mut io, csrfli_istek_ile("POST /parola", &yeni, &csrf_y));
    assert_eq!(durum, 200);
    let son = son_cerez(&io);
    assert_eq!(kim(&mut io, &son), 200);
    assert_eq!(kim(&mut io, &yeni), 401);
    assert_eq!(kim(&mut io, &veli), 200);
}

const MAKINE_KAYNAGI: &str = "\
8080 kapısında sunucu başlat
POST \"/autodiscover/autodiscover.xml\" adresine istek geldiğinde
    herkese açık makine uç noktası
    gövde isteğin ham gövdesi olsun
    gövde \"EMailAddress\" içeriyorsa
        gövde yanıtını gönder
    değilse
        \"eksik\" yanıtını 400 durumuyla gönder
POST \"/form\" adresine istek geldiğinde
    herkese açık
    \"form\" yanıtını gönder
";

/// K-405 (ADR-179): makine uç noktası yalnız `herkese açık` ile, POST ve
/// sabit öneksiz yolda derlenir; oturum/CSRF/çerez yüzeyi (çağrılan işlem
/// dahil) T061, ham gövdenin makine rotası dışında okunması T062'dir.
#[test]
fn makine_uc_noktasi_yalniz_kimliksiz_sabit_post_rotasinda_derlenir() {
    assert!(dil::kaynagi_derle(MAKINE_KAYNAGI).is_ok());
    let kod = |kaynak: &str| dil::kaynagi_derle(kaynak).expect_err("tanı").kod;
    for bozuk in [
        "makine uç noktası",
        "oturum gerekli makine uç noktası",
        "\"yönetici\" yetkisi gerekli makine uç noktası",
        "herkese açık önbelleklenebilir makine uç noktası",
    ] {
        let kaynak = format!(
            "POST \"/m\" adresine istek geldiğinde\n    {bozuk}\n    \"x\" yanıtını gönder\n"
        );
        assert_eq!(kod(&kaynak), "S050", "{bozuk}");
    }
    for rota in [
        "GET \"/m\" adresine",
        "PUT \"/m\" adresine",
        "DELETE \"/m\" adresine",
        "POST \"/m/\" önekli adrese",
    ] {
        let kaynak = format!(
            "{rota} istek geldiğinde\n    herkese açık makine uç noktası\n    \"x\" yanıtını gönder\n"
        );
        assert_eq!(kod(&kaynak), "T060", "{rota}");
    }
    for govde in [
        "    b csrf belirteci olsun\n    b yanıtını gönder\n",
        "    ad oturumun \"kullanıcı\" değeri olsun\n    ad yanıtını gönder\n",
        "    tema çerezlerin \"tema\" değeri olsun\n    tema yanıtını gönder\n",
        "    \"ali\" kullanıcısını \"üye\" rolüyle oturuma al\n    \"x\" yanıtını gönder\n",
        "    oturumu kapat\n    \"x\" yanıtını gönder\n",
        "    \"tema\" çerezine \"koyu\" yaz\n    \"x\" yanıtını gönder\n",
        "    s belirteç ver olsun\n    s yanıtını gönder\n",
    ] {
        let kaynak = format!(
            "işlem belirteç ver\n    csrf belirteci döndür\n\nPOST \"/m\" adresine istek geldiğinde\n    herkese açık makine uç noktası\n{govde}"
        );
        assert_eq!(kod(&kaynak), "T061", "{govde}");
    }
    for kaynak in [
        "POST \"/f\" adresine istek geldiğinde\n    herkese açık\n    g isteğin ham gövdesi olsun\n    g yanıtını gönder\n",
        "işlem gövde al\n    isteğin ham gövdesi döndür\n\nPOST \"/m\" adresine istek geldiğinde\n    herkese açık makine uç noktası\n    g gövde al olsun\n    g yanıtını gönder\n",
        "g isteğin ham gövdesi olsun\ng yaz\n",
    ] {
        assert_eq!(kod(kaynak), "T062", "{kaynak}");
    }
}

/// K-405: makine ucu CSRF'siz çalışır, gövdeyi form olarak ayrıştırmaz,
/// çerez satırını (iç oturum alanları dahil) atar ve 8 KiB sınırını korur;
/// sıradan POST rotası CSRF'siz 403 kalır.
#[test]
fn makine_uc_noktasi_csrfsiz_ham_govde_alir_siradan_post_degismez() {
    let program = dil::kaynagi_derle(MAKINE_KAYNAGI).expect("derlenmeli");
    let xml = "<?xml version=\"1.0\"?><Autodiscover><Request>\
               <EMailAddress>ali@ornek.test</EMailAddress></Request></Autodiscover>";
    let ampersand = format!("{}<EMailAddress>%zz{}</EMailAddress>", "&".repeat(150), "x");
    let tavan = format!("<EMailAddress>{}</EMailAddress>", "a".repeat(8192 - 29));
    assert_eq!(tavan.len(), 8192);
    let istekler = vec![
        format!("POST /autodiscover/autodiscover.xml\n{xml}"),
        format!(
            "POST /autodiscover/autodiscover.xml\nçerez __zee_ic_oturum_kimligi=bozuk; a=1\n{xml}"
        ),
        format!("POST /autodiscover/autodiscover.xml?x=1\nçerez \n{ampersand}"),
        format!("POST /autodiscover/autodiscover.xml\nçerez \n{tavan}"),
        format!("POST /autodiscover/autodiscover.xml\nçerez \n{tavan}a"),
        "POST /autodiscover/autodiscover.xml\nçerez \n<Bos/>".to_string(),
        "POST /form\n_csrf=yok".to_string(),
        "GET /autodiscover/autodiscover.xml".to_string(),
    ];
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler = istekler.into();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(
        io.sunucu_durumlari,
        vec![200, 200, 200, 200, 413, 400, 403, 405]
    );
    assert_eq!(io.sunucu_yanitlari[0].1, xml);
    assert_eq!(io.sunucu_yanitlari[1].1, xml);
    assert_eq!(io.sunucu_yanitlari[2].1, ampersand);
    assert_eq!(io.sunucu_yanitlari[3].1, tavan);
    assert!(io.yazilan_cerezler.is_empty());
}

/// K-421 (RFC 9110 §9.3.2): GET'e izin veren rota HEAD'i örtük destekler;
/// açık HEAD rotası önceliklidir; GET'siz yolda ve POST rotasında HEAD 405,
/// `Allow` GET varsa HEAD'i de anar.
#[test]
fn head_get_rotasinda_ortuk_200_allow_head_icerir() {
    let kaynak = "\
8080 kapısında sunucu başlat

GET \"/\" adresine istek geldiğinde
    herkese açık
    \"ana sayfa\" yanıtını gönder

\"/eski\" adresine istek geldiğinde
    \"eski yazım\" yanıtını gönder

GET \"/statik/\" önekli adrese istek geldiğinde
    herkese açık
    \"dosya\" yanıtını gönder

GET \"/acik\" adresine istek geldiğinde
    herkese açık
    \"get gövdesi\" yanıtını gönder

HEAD \"/acik\" adresine istek geldiğinde
    herkese açık
    \"\" yanıtını 204 durumuyla gönder

POST \"/form\" adresine istek geldiğinde
    herkese açık
    \"tamam\" yanıtını gönder

PUT \"/kayit\" adresine istek geldiğinde
    herkese açık
    \"tamam\" yanıtını gönder

DELETE \"/kayit\" adresine istek geldiğinde
    herkese açık
    \"silindi\" yanıtını gönder
";
    let io = sunucuyla(
        kaynak,
        vec![
            "HEAD /",
            "HEAD /eski",
            "HEAD /statik/a.css",
            "HEAD /acik",
            "HEAD /form",
            "HEAD /kayit",
            "POST /",
        ],
    );
    assert_eq!(io.sunucu_durumlari, vec![200, 200, 200, 204, 405, 405, 405]);
    assert_eq!(io.sunucu_yanitlari[0].1, "ana sayfa", "GET rotası koşar");
    assert_eq!(io.sunucu_yanitlari[2].1, "dosya");
    assert_eq!(io.izinli_yontemler, ["POST", "PUT, DELETE", "GET, HEAD"]);
}

/// RFC-0047 E/F (ADR-182 dilim C): DAV istemci rotası — çözücü, sabit zamanlı
/// özet, ASCII katlanmış kullanıcı adı, salt okuma kapsamı, kovalar ve
/// otomatik OPTIONS; hermetik adaptörde (`dene` anahtarı).
fn dav_programi() -> (String, String, String) {
    use dil::guvenlik::uygulama_parolasi::uret;
    let yazar = uret(&[0x5a; 32], "dene", &[1; 25]).expect("parola");
    let okur = uret(&[0x5a; 32], "dene", &[2; 25]).expect("parola");
    let kaynak = format!(
        "\
işlem kimlik_coz
    kullanıcıyı Metin olarak al
    öneki Metin olarak al
    Metin sözlüğü döndürür
    bilgi boş sözlük olsun
    yazar_önek \"{yo}\" olsun
    okur_önek \"{oo}\" olsun
    önek yazar_öneke eşitse
        bilginin \"özet\" değeri \"{yz}\" olsun
        bilginin \"kullanıcı\" değeri \"Ali@Ornek.Test\" olsun
        bilginin \"rol\" değeri \"kullanıcı\" olsun
        bilginin \"kapsam\" değeri \"tam\" olsun
        bilginin \"kimlik\" değeri \"cihaz-1\" olsun
    önek okur_öneke eşitse
        bilginin \"özet\" değeri \"{oz}\" olsun
        bilginin \"kullanıcı\" değeri \"ali@ornek.test\" olsun
        bilginin \"rol\" değeri \"kullanıcı\" olsun
        bilginin \"kapsam\" değeri \"salt_okuma\" olsun
        bilginin \"kimlik\" değeri \"cihaz-2\" olsun
    bilgiyi döndür

8080 kapısında sunucu başlat

PROPFIND \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    kim oturumun \"kullanıcı\" değeri ile \" \" ile oturumun \"kimlik_türü\" değeri olsun
    kim metnini \"application/xml\" türünde 207 durumuyla gönder

PUT \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    \"\" yanıtını 201 durumuyla gönder
",
        yo = yazar.onek,
        oo = okur.onek,
        yz = yazar.ozet,
        oz = okur.ozet
    );
    (kaynak, yazar.gorunen, okur.gorunen)
}

#[test]
fn dav_istemci_rotasi_kimlik_kapsam_ve_secenekler_hermetik() {
    let (kaynak, yazar, okur) = dav_programi();
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    io.istekler = [
        "PROPFIND /dav/takvim/",
        "PROPFIND /dav/takvim/",
        "PROPFIND /dav/takvim/",
        "PROPFIND /dav/takvim/",
        "PUT /dav/takvim/a.ics\nçerez \nBEGIN:VCALENDAR",
        "PUT /dav/takvim/a.ics\nçerez \nBEGIN:VCALENDAR",
        "OPTIONS /dav/takvim/",
        "OPTIONS /baska",
    ]
    .map(String::from)
    .into();
    io.dav_basliklari = [vec![("Depth".to_string(), "1".to_string())]].into();
    io.dav_basic = [
        // Büyük harfli kullanıcı adı ASCII katlanır; kanonik ad çözücüden.
        Some(format!("ALI@ornek.test:{yazar}")),
        None,
        Some("ali@ornek.test:hesap-parolasi".into()),
        Some(format!("veli@ornek.test:{yazar}")),
        Some(format!("ali@ornek.test:{yazar}")),
        Some(format!("ali@ornek.test:{okur}")),
    ]
    .into();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(
        io.sunucu_durumlari,
        [207, 401, 401, 401, 201, 403, 200, 501],
        "{:?}",
        io.sunucu_yanitlari
    );
    assert_eq!(io.sunucu_yanitlari[0].1, "Ali@Ornek.Test uygulama_parolası");
    assert_eq!(
        io.dav_kararlari,
        [
            "401 WWW-Authenticate: Basic",
            "401 WWW-Authenticate: Basic",
            "401 WWW-Authenticate: Basic",
            "200 Allow: PUT, PROPFIND, OPTIONS"
        ]
    );
    // Çerez ve CSRF hiç yazılmaz.
    assert!(io.yazilan_cerezler.is_empty());
}

/// spec/26 (K-561): DAV gövdesi form olarak açılmaz; içinde ayrılmış alan adı
/// biçiminde metin geçen gövde rotaya bütün gelir ve sözlükte o ad oluşmaz.
#[test]
fn dav_govdesi_form_olarak_acilmaz_ayrilmis_ad_olusmaz() {
    let (mut kaynak, yazar, _) = dav_programi();
    kaynak.push_str(
        "
POST \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    alan \"yok\" olsun
    istekte \"yukleme_gecici_yolu\" varsa
        alan \"var\" olsun
    yanıt alan ile \"|\" ile isteğin ham gövdesi olsun
    yanıt metnini \"text/plain\" türünde 200 durumuyla gönder
",
    );
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let govde = "BEGIN:VCALENDAR&yukleme_gecici_yolu=korunan.txt&yukleme_bayti=7";
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    io.istekler = [format!("POST /dav/takvim/gelen\nçerez \n{govde}")].into();
    io.dav_basic = [Some(format!("ali@ornek.test:{yazar}"))].into();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari, [200], "{:?}", io.sunucu_yanitlari);
    assert_eq!(io.sunucu_yanitlari[0].1, format!("yok|{govde}"));
}

/// K-364 / ZM-ZEE-04. Aynı ürün girdisi normal ve gerçek adaptörde çalışır.
#[test]
fn dav_koleksiyon_ve_zamanlama_kimlik_sahip_kapsam_ve_govde() {
    let (mut kaynak, yazar, okur) = dav_programi();
    kaynak.push_str(include_str!(
        "../../dogfood/urun-h/korpus/zm-zee-04-dav-yazma.dil"
    ));
    let program = dil::kaynagi_derle(&kaynak).expect("ürün rotaları");
    let belirsiz = dil::kaynagi_derle(&kaynak.replace("\"tam\"", "\"bilinmeyen\"")).unwrap();
    for (yontem, yol, durum, sinir, bos) in [
        ("MKCALENDAR", "takvim", 201, 256 * 1024, 201),
        ("MKCOL", "rehber", 201, 256 * 1024, 201),
        ("PROPPATCH", "ozellik", 207, 256 * 1024, 400),
        ("POST", "giden", 200, 1024 * 1024, 400),
    ] {
        let istek = |kim: &str, govde: &str| format!("{yontem} /dav/{yol}/{kim}/\nçerez \n{govde}");
        let kendi = |govde: &str| istek("Ali@Ornek.Test", govde);
        let tam = Some(format!("ali@ornek.test:{yazar}"));
        let mut io = ToplayanIo::yeni(Vec::new());
        io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
        io.istekler = [
            kendi("A=+%0A&ç"),
            kendi("x"),
            istek("ali@ornek.test", "x"),
            istek("baska", "x"),
            format!("{yontem} /dav/{yol}/baska/?y%6Fl=/dav/{yol}/Ali@Ornek.Test/&y%C3%B6ntem=GET\nçerez \nx"),
            kendi(""),
            kendi(&"x".repeat(sinir + 1)),
        ].into();
        io.dav_basic = [
            tam.clone(),
            None,
            Some(format!("ali@ornek.test:{okur}")),
            tam.clone(),
            tam.clone(),
            tam.clone(),
        ]
        .into();
        calistir_io(&program, &mut io).expect(yontem);
        assert_eq!(
            io.sunucu_durumlari,
            [durum, 401, 403, 403, 403, bos, 413],
            "{yontem}: {:?}",
            io.sunucu_yanitlari
        );
        assert_eq!(io.sunucu_yanitlari[0].1, "A=+%0A&ç");
        assert_eq!(io.sunucu_yanitlari[3].1, "sahip uyuşmuyor");
        assert_eq!(io.sunucu_yanitlari[4].1, "sahip uyuşmuyor");
        assert!(io.yazilan_cerezler.is_empty());
        let mut io = ToplayanIo::yeni(Vec::new());
        io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
        io.istekler = [kendi("x")].into();
        io.dav_basic = [tam].into();
        calistir_io(&belirsiz, &mut io).expect(yontem);
        assert_eq!(io.sunucu_durumlari, [403], "{yontem}");
    }
}

#[test]
fn dav_basarisiz_kimlik_kovasi_onuncu_denemeden_sonra_429() {
    let (kaynak, yazar, _) = dav_programi();
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    io.istekler = std::iter::repeat_n("PROPFIND /dav/".to_string(), 12).collect();
    io.dav_basic = (0..11)
        .map(|_| Some("ali@ornek.test:zua1-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".to_string()))
        .chain([Some(format!("ali@ornek.test:{yazar}"))])
        .collect();
    calistir_io(&program, &mut io).expect("çalışmalı");
    let mut beklenen = vec![401; 10];
    // 11. yanlış deneme kovayı aşar; 12. doğru parola bile çözücüye ulaşmaz.
    beklenen.extend([429, 429]);
    assert_eq!(io.sunucu_durumlari, beklenen);
    assert!(io
        .dav_kararlari
        .last()
        .is_some_and(|k| k.starts_with("429")));
}

#[test]
fn dav_sinifi_statik_kapilari_t064_t065_t066_ve_t063() {
    let rota = |onsoz: &str, yontem: &str, govde: &str| {
        format!("8080 kapısında sunucu başlat\n\n{yontem} \"/dav/\" önekli adrese istek geldiğinde\n    {onsoz}\n{govde}    \"x\" yanıtını gönder\n")
    };
    for (onsoz, yontem) in [
        ("herkese açık", "PROPFIND"),
        ("herkese açık", "MKCALENDAR"),
        ("herkese açık", "MKCOL"),
        ("herkese açık", "PROPPATCH"),
        ("herkese açık makine uç noktası", "REPORT"),
        ("\"kullanıcı\" yetkisi gerekli", "PROPFIND"),
    ] {
        let hata = dil::kaynagi_derle(&rota(onsoz, yontem, "")).expect_err(onsoz);
        assert_eq!(hata.kod, "T064", "{onsoz} {yontem}: {}", hata.mesaj);
    }
    let hata = dil::kaynagi_derle(&rota("dav istemcisi gerekli", "PATCH", "")).expect_err("PATCH");
    assert_eq!(hata.kod, "T065");
    let dav_post = rota("dav istemcisi gerekli", "POST", "");
    for (yol, kip) in [
        ("\"/dav/giden\" adresine", "herkese açık"),
        ("\"/\" önekli adrese", "herkese açık"),
        ("\"/dav/makine\" adresine", "herkese açık makine uç noktası"),
    ] {
        let cakisan = format!(
            "{dav_post}\nPOST {yol} istek geldiğinde\n    {kip}\n    \"x\" yanıtını gönder\n"
        );
        let hata = dil::kaynagi_derle(&cakisan).expect_err(yol);
        assert_eq!(hata.kod, "T065", "{yol}: {}", hata.mesaj);
    }
    let ayri = format!("{dav_post}\nPOST \"/web\" adresine istek geldiğinde\n    herkese açık\n    \"x\" yanıtını gönder\n");
    dil::kaynagi_derle(&ayri).expect("ayrık POST yolları");
    for dokunus in [
        "    \"a\" çerezine \"b\" yaz\n",
        "    \"ali\" kullanıcısını \"kullanıcı\" rolüyle oturuma al\n",
        "    belirteç csrf belirteci olsun\n",
    ] {
        let hata =
            dil::kaynagi_derle(&rota("dav istemcisi gerekli", "PUT", dokunus)).expect_err(dokunus);
        assert_eq!(hata.kod, "T066", "{dokunus}: {}", hata.mesaj);
    }
    let hata = dil::kaynagi_derle(&rota(
        "dav istemcisi gerekli",
        "PUT",
        "    p yeni uygulama parolası olsun\n",
    ))
    .expect_err("T063");
    assert_eq!(hata.kod, "T063");
    for yontem in [
        "GET",
        "HEAD",
        "PROPFIND",
        "REPORT",
        "PUT",
        "DELETE",
        "POST",
        "MKCOL",
        "MKCALENDAR",
        "PROPPATCH",
    ] {
        dil::kaynagi_derle(&rota("dav istemcisi gerekli", yontem, ""))
            .unwrap_or_else(|h| panic!("{yontem}: {h:?}"));
    }
}

/// RFC-0047 §8: DAV kimlik kararı IO izinde kullanıcı adı, önek ve sonuç
/// olarak durur; gizli kısım ve görünen parola ize girmez; iz aynı yanıtlarla
/// yeniden oynar.
#[test]
fn dav_kimlik_karari_io_izinde_gizlisiz_kaydedilir_ve_oynar() {
    use dil::yorumlayici::{IzKaydedenIo, IzYenidenOynatici};
    let (kaynak, yazar, _) = dav_programi();
    let program = dil::kaynagi_derle(&kaynak).expect("derlenmeli");
    let mut taban = ToplayanIo::yeni(Vec::new());
    taban.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    taban.istekler = ["PROPFIND /dav/a/", "PROPFIND /dav/a/", "OPTIONS /dav/a/"]
        .map(String::from)
        .into();
    taban.dav_basic = [
        Some(format!("ali@ornek.test:{yazar}")),
        Some("ali@ornek.test:yanlis".into()),
    ]
    .into();
    let mut kaydeden = IzKaydedenIo::yeni(taban);
    calistir_io(&program, &mut kaydeden).expect("çalışmalı");
    let iz = kaydeden.iz_metni().expect("iz");
    let hex = |m: &str| m.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let (onek, gizli) = dil::guvenlik::uygulama_parolasi::parolayi_coz(&yazar).expect("biçim");
    assert!(
        iz.contains("dav_kimligi") && iz.contains("dav_kovasi"),
        "{iz}"
    );
    assert!(iz.contains(&hex(&onek)), "önek izde");
    assert!(!iz.contains(&hex(&gizli)), "gizli kısım ize girmez");
    assert!(!iz.contains(&hex(&yazar)), "görünen parola ize girmez");
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz okunmalı");
    calistir_io(&program, &mut oynatici).expect("oynamalı");
    oynatici.bitir().expect("iz tükenmeli");
}

/// RFC-0047 B/C/D (ADR-182 dilim D): DAV rotasında başlık okuma, ham gövde
/// ve ETag; hermetik adaptör.
fn dav_d_programi() -> (dil::agac::Program, String) {
    use dil::guvenlik::uygulama_parolasi::uret;
    let p = uret(&[0x5a; 32], "dene", &[1; 25]).expect("parola");
    let kaynak = format!(
        "\
işlem kimlik_coz
    kullanıcıyı Metin olarak al
    öneki Metin olarak al
    Metin sözlüğü döndürür
    bilgi boş sözlük olsun
    bilginin \"özet\" değeri \"{ozet}\" olsun
    bilginin \"kullanıcı\" değeri \"ali\" olsun
    bilginin \"rol\" değeri \"kullanıcı\" olsun
    bilginin \"kapsam\" değeri \"tam\" olsun
    bilginin \"kimlik\" değeri \"c1\" olsun
    bilgiyi döndür

8080 kapısında sunucu başlat

PROPFIND \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    derinlik isteğin \"Depth\" başlığı olsun
    derinlik metnini \"application/xml\" türünde 207 durumuyla gönder

REPORT \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    derinlik isteğin \"Depth\" başlığı olsun
    gövde isteğin ham gövdesi olsun
    derinlik ile \"|\" ile gövde metnini \"application/xml\" türünde 207 durumuyla gönder

PUT \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    koşul isteğin \"If-Match\" başlığı olsun
    olmasın isteğin \"if-none-match\" başlığı olsun
    takvim isteğin ham gövdesi olsun
    etiket isteğin \"yol\" değeri olsun
    yanıta \"ETag\" başlığını \"\\\"v1\\\"\" olarak ekle
    koşulun adedi ile \"/\" ile olmasının adedi ile \"/\" ile takvim yanıtını 201 durumuyla gönder

DELETE \"/dav/kotu\" adresine istek geldiğinde
    dav istemcisi gerekli
    yanıta \"ETag\" başlığını \"W/\\\"zayif\\\"\" olarak ekle
    \"\" yanıtını 204 durumuyla gönder
",
        ozet = p.ozet
    );
    (dil::kaynagi_derle(&kaynak).expect("derlenmeli"), p.gorunen)
}

#[test]
fn dav_baslik_ham_govde_ve_etag_hermetik() {
    let (program, parola) = dav_d_programi();
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    let istekler = [
        ("PROPFIND /dav/a/", vec![("Depth", "0")]),
        ("PROPFIND /dav/a/", vec![("Depth", "Infinity")]),
        ("PROPFIND /dav/a/", vec![]),
        ("PROPFIND /dav/a/", vec![("Depth", "1"), ("Depth", "0")]),
        ("PROPFIND /dav/a/", vec![("Depth", "2")]),
        ("REPORT /dav/a/\nçerez \n<q/>", vec![]),
        (
            "PUT /dav/a.ics\nçerez \nBEGIN\r\nX",
            vec![("If-Match", "\"v0\", W/\"v1\""), ("If-None-Match", "*")],
        ),
        ("PUT /dav/a.ics\nçerez \nX", vec![("If-Match", "v0")]),
        ("DELETE /dav/kotu", vec![]),
    ];
    io.istekler = istekler.iter().map(|(i, _)| i.to_string()).collect();
    io.dav_basliklari = istekler
        .iter()
        .map(|(_, b)| {
            b.iter()
                .map(|(a, d)| (a.to_string(), d.to_string()))
                .collect()
        })
        .collect();
    io.dav_basic = istekler
        .iter()
        .map(|_| Some(format!("ali:{parola}")))
        .collect();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(
        io.sunucu_durumlari,
        [207, 403, 403, 400, 400, 207, 201, 400, 500],
        "{:?}",
        io.sunucu_yanitlari
    );
    assert_eq!(io.sunucu_yanitlari[0].1, "0");
    assert!(io.sunucu_yanitlari[1].1.contains("propfind-finite-depth"));
    assert_eq!(io.sunucu_yanitlari[5].1, "0|<q/>", "REPORT eksik Depth 0");
    assert_eq!(
        io.sunucu_yanitlari[6].1, "2/1/BEGIN\r\nX",
        "gövde bayt bayt"
    );
    assert_eq!(io.etagler, ["\"v1\""], "zayıf ETag başlığa girmez");
}

/// K-498 (RFC 6638 §8): zamanlama başlıklarını okuyan ve yazan rota.
fn dav_zamanlama_programi() -> (dil::agac::Program, String) {
    let (_, parola) = dav_d_programi();
    let p = dil::guvenlik::uygulama_parolasi::uret(&[0x5a; 32], "dene", &[1; 25]).expect("parola");
    let kaynak = format!(
        "\
işlem kimlik_coz
    kullanıcıyı Metin olarak al
    öneki Metin olarak al
    Metin sözlüğü döndürür
    bilgi boş sözlük olsun
    bilginin \"özet\" değeri \"{ozet}\" olsun
    bilginin \"kullanıcı\" değeri \"ali\" olsun
    bilginin \"rol\" değeri \"kullanıcı\" olsun
    bilginin \"kapsam\" değeri \"tam\" olsun
    bilginin \"kimlik\" değeri \"c1\" olsun
    bilgiyi döndür

8080 kapısında sunucu başlat

PUT \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    koşul isteğin \"If-Schedule-Tag-Match\" başlığı olsun
    güncel \"\\\"z1\\\"\" olsun
    koşul boş değilse ve koşul güncele eşit değilse
        \"\" yanıtını 412 durumuyla gönder
    yanıta \"ETag\" başlığını \"\\\"v2\\\"\" olarak ekle
    yanıta \"schedule-tag\" başlığını güncel olarak ekle
    \"[\" ile koşul ile \"]\" yanıtını 201 durumuyla gönder

DELETE \"/dav/\" önekli adrese istek geldiğinde
    dav istemcisi gerekli
    yanıt_iste isteğin \"Schedule-Reply\" başlığı olsun
    \"[\" ile yanıt_iste ile \"]\" yanıtını 200 durumuyla gönder

MKCOL \"/dav/kotu\" adresine istek geldiğinde
    dav istemcisi gerekli
    yanıta \"Schedule-Tag\" başlığını \"W/\\\"zayif\\\"\" olarak ekle
    \"\" yanıtını 201 durumuyla gönder
",
        ozet = p.ozet
    );
    (dil::kaynagi_derle(&kaynak).expect("derlenmeli"), parola)
}

#[test]
fn k498_zamanlama_basliklari_ve_schedule_tag_hermetik() {
    let (program, parola) = dav_zamanlama_programi();
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    let put = "PUT /dav/a.ics\nçerez \nBEGIN";
    let sil = "DELETE /dav/a.ics";
    type Vaka<'a> = (&'a str, &'a [(&'a str, &'a str)], u16, Option<&'a str>);
    let vakalar: [Vaka; 13] = [
        (put, &[], 201, Some("[]")),
        (
            put,
            &[("If-Schedule-Tag-Match", "\"z1\"")],
            201,
            Some("[\"z1\"]"),
        ),
        (put, &[("If-Schedule-Tag-Match", "\"z0\"")], 412, None),
        (put, &[("If-Schedule-Tag-Match", "*")], 400, None),
        (put, &[("If-Schedule-Tag-Match", "W/\"z1\"")], 400, None),
        (
            put,
            &[("If-Schedule-Tag-Match", "\"z1\", \"z2\"")],
            400,
            None,
        ),
        (
            put,
            &[
                ("If-Schedule-Tag-Match", "\"z1\""),
                ("if-schedule-tag-match", "\"z1\""),
            ],
            400,
            None,
        ),
        (sil, &[], 200, Some("[]")),
        (sil, &[("Schedule-Reply", "T")], 200, Some("[T]")),
        (sil, &[("Schedule-Reply", "f")], 200, Some("[F]")),
        (sil, &[("Schedule-Reply", "hayir")], 400, None),
        (
            sil,
            &[("Schedule-Reply", "T"), ("Schedule-Reply", "F")],
            400,
            None,
        ),
        ("MKCOL /dav/kotu", &[], 500, None),
    ];
    for (istek, basliklar, _, _) in vakalar {
        io.istekler.push_back(istek.into());
        io.dav_basliklari.push_back(
            basliklar
                .iter()
                .map(|(ad, deger)| (ad.to_string(), deger.to_string()))
                .collect(),
        );
        io.dav_basic.push_back(Some(format!("ali:{parola}")));
    }
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari.len(), vakalar.len());
    for (i, (istek, basliklar, durum, govde)) in vakalar.into_iter().enumerate() {
        assert_eq!(io.sunucu_durumlari[i], durum, "{istek} {basliklar:?}");
        if let Some(govde) = govde {
            assert_eq!(io.sunucu_yanitlari[i].1, govde, "{istek} {basliklar:?}");
        }
    }
    assert_eq!(io.etagler, ["\"v2\"", "\"v2\""]);
    assert_eq!(
        io.zamanlama_etiketleri,
        ["\"z1\"", "\"z1\""],
        "yalnız kabul edilen PUT yazar, zayıf etiket başlığa girmez"
    );
}

#[test]
fn k498_schedule_tag_io_izinde_oynar() {
    use dil::yorumlayici::{IzKaydedenIo, IzYenidenOynatici};
    let (program, parola) = dav_zamanlama_programi();
    let mut taban = ToplayanIo::yeni(Vec::new());
    taban.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    taban.istekler = ["PUT /dav/a.ics\nçerez \nBEGIN".to_string()].into();
    taban.dav_basliklari = [vec![(
        "If-Schedule-Tag-Match".to_string(),
        "\"z1\"".to_string(),
    )]]
    .into();
    taban.dav_basic = [Some(format!("ali:{parola}"))].into();
    let mut kaydeden = IzKaydedenIo::yeni(taban);
    calistir_io(&program, &mut kaydeden).expect("çalışmalı");
    let iz = kaydeden.iz_metni().expect("iz");
    assert!(
        iz.contains("etag_yaz") && iz.contains("zamanlama_etiketi_yaz"),
        "{iz}"
    );
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz");
    calistir_io(&program, &mut oynatici).expect("oynamalı");
    oynatici.bitir().expect("iz tükenmeli");
}

#[test]
fn k498_schedule_tag_ve_zamanlama_okumasi_statik_kapilari() {
    let rota = |onsoz: &str, govde: &str| {
        let kaynak = format!("8080 kapısında sunucu başlat\n\nPUT \"/dav/\" önekli adrese istek geldiğinde\n    {onsoz}\n{govde}    \"x\" yanıtını 201 durumuyla gönder\n");
        dil::kaynagi_derle(&kaynak).map(|_| ())
    };
    let kod = |sonuc: Result<(), dil::tani::Tani>| sonuc.map_err(|t| t.kod);
    let tag = "    yanıta \"Schedule-Tag\" başlığını \"\\\"a\\\"\" olarak ekle\n";
    let etag = "    yanıta \"ETag\" başlığını \"\\\"b\\\"\" olarak ekle\n";
    let dav = "dav istemcisi gerekli";
    // İki başlık birbirinden bağımsız sayılır; her biri bir kez yazılır.
    assert_eq!(kod(rota(dav, &format!("{etag}{tag}"))), Ok(()));
    let iki = rota(dav, &format!("{tag}{etag}{tag}")).unwrap_err();
    assert_eq!(iki.kod, "T069");
    assert!(iki.mesaj.contains("Schedule-Tag"), "{}", iki.mesaj);
    let disari = rota("herkese açık", tag).unwrap_err();
    assert_eq!(disari.kod, "T069");
    assert!(disari.mesaj.contains("Schedule-Tag"), "{}", disari.mesaj);
    for ad in ["If-Schedule-Tag-Match", "Schedule-Reply"] {
        let oku = format!("    d isteğin \"{ad}\" başlığı olsun\n");
        assert_eq!(kod(rota(dav, &oku)), Ok(()), "{ad}");
        assert_eq!(kod(rota("herkese açık", &oku)), Err("T068".into()), "{ad}");
    }
    // Bu dilimde açılmayan zamanlama başlıkları kapalı listede kalır.
    for ad in ["Destination", "Overwrite", "Schedule-Tag"] {
        let oku = format!("    d isteğin \"{ad}\" başlığı olsun\n");
        assert_eq!(kod(rota(dav, &oku)), Err("S051".into()), "{ad}");
    }
}

#[test]
fn dav_ham_govde_yontem_kurallari_hermetik() {
    let (program, parola) = dav_d_programi();
    let mut io = ToplayanIo::yeni(Vec::new());
    io.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    let buyuk = format!("PUT /dav/a.ics\nçerez \n{}", "x".repeat(1024 * 1024 + 1));
    io.istekler = [
        "DELETE /dav/kotu\nçerez \ngövde".to_string(),
        "PUT /dav/a.ics".to_string(),
        "REPORT /dav/a/".to_string(),
        buyuk,
    ]
    .into();
    io.dav_basic = (0..4).map(|_| Some(format!("ali:{parola}"))).collect();
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari, [400, 400, 400, 413]);
}

#[test]
fn dav_baslik_ve_etag_statik_kapilari() {
    let derle = |k: &str| dil::kaynagi_derle(k).map(|_| ()).map_err(|t| t.kod);
    let rota = |onsoz: &str, govde: &str| {
        format!("8080 kapısında sunucu başlat\n\nPUT \"/dav/\" önekli adrese istek geldiğinde\n    {onsoz}\n{govde}    \"x\" yanıtını 201 durumuyla gönder\n")
    };
    // Okunamayan ad, güven başlıkları ve hesaplanmış ad.
    for (ifade, kod) in [
        ("isteğin \"Prefer\" başlığı", "S051"),
        ("isteğin ad başlığı", "S051"),
        ("isteğin \"Authorization\" başlığı", "S052"),
        ("isteğin \"cookie\" başlığı", "S052"),
        ("isteğin \"Origin\" başlığı", "S052"),
    ] {
        let govde = format!("    ad \"Depth\" olsun\n    b {ifade} olsun\n");
        assert_eq!(
            derle(&rota("dav istemcisi gerekli", &govde)),
            Err(kod.into()),
            "{ifade}"
        );
    }
    assert_eq!(
        derle(&rota(
            "dav istemcisi gerekli",
            "    yanıta \"Location\" başlığını \"/x\" olarak ekle\n"
        )),
        Err("S053".into())
    );
    // DAV dışında başlık okuma ve ETag; işlemde; iki ETag.
    assert_eq!(
        derle(&rota(
            "herkese açık",
            "    d isteğin \"Depth\" başlığı olsun\n"
        )),
        Err("T068".into())
    );
    assert_eq!(
        derle("işlem d al\n    değer döndürür\n    isteğin \"Depth\" başlığı döndür\n\nd al yaz\n"),
        Err("T068".into())
    );
    assert_eq!(
        derle(&rota(
            "herkese açık",
            "    yanıta \"ETag\" başlığını \"\\\"a\\\"\" olarak ekle\n"
        )),
        Err("T069".into())
    );
    assert_eq!(
        derle(&rota(
            "dav istemcisi gerekli",
            "    yanıta \"ETag\" başlığını \"\\\"a\\\"\" olarak ekle\n    yanıta \"ETag\" başlığını \"\\\"b\\\"\" olarak ekle\n"
        )),
        Err("T069".into())
    );
    // Ham gövde DAV rotasında serbest, oturumlu rotada T062 kalır.
    assert_eq!(
        derle(&rota(
            "dav istemcisi gerekli",
            "    g isteğin ham gövdesi olsun\n"
        )),
        Ok(())
    );
    assert_eq!(
        derle(&rota(
            "\"kullanıcı\" yetkisi gerekli",
            "    g isteğin ham gövdesi olsun\n"
        )),
        Err("T062".into())
    );
}

#[test]
fn dav_baslik_ve_etag_io_izinde_oynar() {
    use dil::yorumlayici::{IzKaydedenIo, IzYenidenOynatici};
    let (program, parola) = dav_d_programi();
    let mut taban = ToplayanIo::yeni(Vec::new());
    taban.dav_kimlik_cozucusu = Some("kimlik_coz".into());
    taban.istekler = ["PUT /dav/a.ics\nçerez \nBEGIN".to_string()].into();
    taban.dav_basliklari = [vec![("If-Match".to_string(), "*".to_string())]].into();
    taban.dav_basic = [Some(format!("ali:{parola}"))].into();
    let mut kaydeden = IzKaydedenIo::yeni(taban);
    calistir_io(&program, &mut kaydeden).expect("çalışmalı");
    let iz = kaydeden.iz_metni().expect("iz");
    assert!(
        iz.contains("etag_yaz") && iz.contains("dav_istek_basliklari"),
        "{iz}"
    );
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz");
    calistir_io(&program, &mut oynatici).expect("oynamalı");
    oynatici.bitir().expect("iz tükenmeli");
}

#[test]
fn k404_toplu_iptal_guvenli_yontemde_ve_yetkisiz_kullanilamaz() {
    use dil::yetkinlik::{Yetkinlik, YetkinlikPolitikasi};
    use dil::yorumlayici::PolitikaliIo;
    let iptal = r#"iptal "ali" ile web oturumlarını iptal etmeyi dene olsun"#;
    let program = dil::kaynagi_derle(iptal).unwrap();
    let politika = YetkinlikPolitikasi::proje([Yetkinlik::AgSunucusu].into(), Default::default());
    let hata = dil::cozumleyici::yetkinlikleri_denetle(&program, &politika).unwrap_err();
    assert_eq!(hata.kod, "T054");
    assert!(hata.mesaj.contains("web-oturumu"), "{}", hata.mesaj);
    assert_eq!(
        dil::kaynagi_derle(&iptal.replace("\"ali\"", "1"))
            .unwrap_err()
            .kod,
        "T034"
    );
    for yontem in ["GET", "HEAD"] {
        let kaynak = format!("{yontem} \"/iptal\" adresine istek geldiğinde\n    {iptal}\n");
        assert_eq!(dil::kaynagi_derle(&kaynak).unwrap_err().kod, "T045");
    }
    let mut io = PolitikaliIo::politikali(ToplayanIo::yeni(Vec::new()), politika);
    assert!(io.oturum_iptal_et(OturumIptali::Kullanici("ali")).is_err());
}

#[test]
fn k404_toplu_iptal_izinde_hesap_yerine_ozet_tasinir() {
    use dil::yorumlayici::{IzKaydedenIo, IzYenidenOynatici};
    let mut io = ToplayanIo::yeni(Vec::new());
    io.istekler.push_back("GET /form".into());
    io.istek_al().unwrap();
    let csrf = io.csrf_belirteci().unwrap();
    let cerez = io.yazilan_cerezler[0].1.clone();
    io.yanit_gonder("form");
    io.istek_islemini_tamamla().unwrap();
    io.istekler
        .push_back(csrfli_istek_ile("POST /iptal", &cerez, &csrf));
    io.istek_al().unwrap();
    io.rota_guvenligini_denetle(&RotaErisimi::HerkeseAcik, Some(&csrf), true)
        .unwrap();
    let hesap = "hesap@ornek.test";
    let mut kayit = IzKaydedenIo::yeni(io);
    assert_eq!(kayit.oturum_iptal_et(OturumIptali::Kullanici(hesap)), Ok(1));
    assert_eq!(kayit.oturum_iptal_et(OturumIptali::Kullanici(hesap)), Ok(0));
    let iz = kayit.iz_metni().unwrap();
    let hex = |m: &str| m.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let ozet = hex("06ba1210abb511c592a90ba82ed91dfcf91683a40986184cddebc66a0db4a99a");
    assert!(!iz.contains(&hex(hesap)));
    assert!(iz.contains(&ozet));
    let mut tekrar = IzYenidenOynatici::yeni(&iz).unwrap();
    assert_eq!(
        tekrar.oturum_iptal_et(OturumIptali::Kullanici(hesap)),
        Ok(1)
    );
    assert_eq!(
        tekrar.oturum_iptal_et(OturumIptali::Kullanici(hesap)),
        Ok(0)
    );
    tekrar.bitir().unwrap();
    assert!(IzYenidenOynatici::yeni(&iz.replace(&ozet, &hex(hesap))).is_err());
    let mut yanlis = IzYenidenOynatici::yeni(&iz).unwrap();
    assert!(yanlis
        .oturum_iptal_et(OturumIptali::Kullanici("diger"))
        .is_err());
}

#[test]
fn k404_istek_hatasinda_geri_alir_basarida_tek_cerez_ve_yeni_csrf_verir() {
    let kaynak = r#"
8080 kapısında sunucu başlat
GET "/form" adresine istek geldiğinde
    csrf belirteci yanıtını gönder
GET "/kim" adresine istek geldiğinde
    oturum gerekli
    oturumun "kullanıcı" değeri yanıtını gönder
POST "/giris" adresine istek geldiğinde
    herkese açık
    "ali" kullanıcısını "üye" rolüyle oturuma al
    "tamam" yanıtını gönder
POST "/yenile" adresine istek geldiğinde
    oturum gerekli
    kullanıcı oturumun "kullanıcı" değeri olsun
    iptal kullanıcı ile web oturumlarını iptal etmeyi dene olsun
    iptal başarılıysa
        kullanıcı kullanıcısını "üye" rolüyle oturuma al
        "tamam" yanıtını gönder
    "hata" yanıtını 503 durumuyla gönder
POST "/hata" adresine istek geldiğinde
    oturum gerekli
    iptal "ali" ile web oturumlarını iptal etmeyi dene olsun
    sayılar 1, 2 listesi olsun
    taşan sayıların 5. öğesi olsun
    "ulaşılmaz" yanıtını gönder
POST "/kapat" adresine istek geldiğinde
    oturum gerekli
    iptal "ali" ile web oturumlarını iptal etmeyi dene olsun
    "tamam" yanıtını gönder
"#;
    let program = dil::kaynagi_derle(kaynak).unwrap();
    let mut io = ToplayanIo::yeni(Vec::new());
    let tur = |io: &mut ToplayanIo, istek: String| {
        io.istekler.push_back(istek);
        calistir_io(&program, io).unwrap();
        (
            *io.sunucu_durumlari.last().unwrap(),
            io.sunucu_yanitlari.last().unwrap().1.clone(),
        )
    };
    let form = |cerez: &str| format!("GET /form\nçerez __Host-zee-oturum={cerez}");
    let kim = |cerez: &str| format!("GET /kim\nçerez __Host-zee-oturum={cerez}");
    let (_, csrf) = tur(&mut io, "GET /form".into());
    let anonim = io.yazilan_cerezler.last().unwrap().1.clone();
    assert_eq!(
        tur(&mut io, csrfli_istek_ile("POST /giris", &anonim, &csrf)).0,
        200
    );
    let eski = io.yazilan_cerezler.last().unwrap().1.clone();
    let (_, onceki) = tur(&mut io, form(&eski));
    let sayi = io.yazilan_cerezler.len();
    assert_eq!(
        tur(&mut io, csrfli_istek_ile("POST /hata", &eski, &onceki)).0,
        500
    );
    assert_eq!(io.yazilan_cerezler.len(), sayi);
    assert_eq!(tur(&mut io, kim(&eski)).0, 200);
    assert_eq!(
        tur(&mut io, csrfli_istek_ile("POST /yenile", &eski, &onceki)).0,
        200
    );
    assert_eq!(io.yazilan_cerezler.len(), sayi + 1);
    let yeni = io.yazilan_cerezler.last().unwrap().1.clone();
    assert_ne!(eski, yeni);
    assert_eq!(tur(&mut io, kim(&eski)).0, 401);
    assert_eq!(tur(&mut io, kim(&yeni)).0, 200);
    let (_, sonraki) = tur(&mut io, form(&yeni));
    assert_ne!(onceki, sonraki);
    assert_eq!(
        tur(&mut io, csrfli_istek_ile("POST /kapat", &yeni, &onceki)).0,
        403
    );
    assert_eq!(
        tur(&mut io, csrfli_istek_ile("POST /kapat", &yeni, &sonraki)).0,
        200
    );
    assert_eq!(io.guvenli_cerezler.last().unwrap().azami_omur_saniye, 0);
    assert_eq!(tur(&mut io, kim(&yeni)).0, 401);
}
