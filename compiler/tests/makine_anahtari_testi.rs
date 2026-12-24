//! K-449 (RFC-0049 B/C): doğrulanmış `application/json` yanıtı ve
//! `makine anahtarı gerekli` (Bearer) rotası.

use dil::yorumlayici::{calistir_io, IzKaydedenIo, IzYenidenOynatici, ToplayanIo};
#[cfg(unix)]
use std::io::{Read, Write};

#[cfg(unix)]
#[path = "semantic_regresyon/native_web_kopma.rs"]
mod kopma;

const ANAHTAR: &str = "yGZ0c2VjcmV0LW1ha2luZS1hbmFodGFyaS0wMQ";
/// `printf ANAHTAR | shasum -a 256`; Zee gerçeklemesinden bağımsız değer.
const ANAHTAR_OZETI: &str = "b98efe981483e4e89a2322ab64a0ba625f77de0f12810c9d12ed4d9b82840ab1";
const YANLIS: &str = "yGZ0c2VjcmV0LW1ha2luZS1hbmFodGFyaS0wMg";

fn program_kaynagi() -> String {
    format!(
        r#"işlem anahtar_coz
    özeti Metin olarak al
    Metin sözlüğü döndürür
    bilgi boş sözlük olsun
    beklenen "{}" olsun
    özet beklenene eşitse
        bilginin "özet" değeri beklenen olsun
        bilginin "kimlik" değeri "istemci-7" olsun
        bilginin "kullanıcı" değeri "ajan \"A\"" olsun
    bilgiyi döndür

8080 kapısında sunucu başlat

POST "/makine" adresine istek geldiğinde
    makine anahtarı gerekli
    gövde isteğin ham gövdesi olsun
    gövde "bildirim" içeriyorsa
        "" yanıtını 202 durumuyla gönder
    değilse
        gövde "bozuk" içeriyorsa
            "{{\"gizli\": " metnini "application/json" türünde gönder
        değilse
            kim oturumun "kullanıcı" değeri olsun
            yanıt "{{\"kim\":" ile kimin json metni ile "}}" olsun
            yanıt metnini "application/json" türünde gönder
"#,
        ANAHTAR_OZETI
    )
}

fn yetki(anahtar: &str) -> Option<String> {
    Some(format!("Bearer {anahtar}"))
}

fn io(istekler: &[&str], yetkiler: Vec<Option<String>>) -> ToplayanIo {
    let mut io = ToplayanIo::yeni(Vec::new());
    io.makine_anahtari_cozucusu = Some("anahtar_coz".into());
    io.istekler = istekler
        .iter()
        .map(|govde| format!("POST /makine\nçerez \n{govde}"))
        .collect();
    io.makine_yetkileri = yetkiler.into();
    io
}

#[test]
fn gecerli_anahtar_json_alir_eksik_ve_yanlis_anahtar_401_olur() {
    let program = dil::kaynagi_derle(&program_kaynagi()).expect("derlenmeli");
    let mut io = io(
        &["{}", "{}", "{}", "{}", "bildirim"],
        vec![
            yetki(ANAHTAR),
            None,
            yetki(YANLIS),
            Some(format!("Basic {ANAHTAR}")),
            yetki(ANAHTAR),
        ],
    );
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari, [200, 401, 401, 401, 202]);
    assert_eq!(io.sunucu_yanitlari[0].1, r#"{"kim":"ajan \"A\""}"#);
    assert_eq!(io.sunucu_yanitlari[4].1, "");
    assert_eq!(io.turlu_yanitlar, ["application/json"]);
    assert!(io.yazilan_cerezler.is_empty());
}

#[test]
fn bozuk_json_gonderilmez_ve_500_govdesi_icerik_tasimaz() {
    let program = dil::kaynagi_derle(&program_kaynagi()).expect("derlenmeli");
    let mut io = io(&["bozuk", "{}"], vec![yetki(ANAHTAR), yetki(ANAHTAR)]);
    calistir_io(&program, &mut io).expect("sunucu sürmeli");
    assert_eq!(io.sunucu_durumlari, [500, 200]);
    assert!(!io.sunucu_yanitlari[0].1.contains("gizli"));
    assert_eq!(io.istek_tani_gunlugu[0].1, "C016");
}

#[test]
fn cozucu_bildirilmemisse_hicbir_anahtar_gecmez() {
    let program = dil::kaynagi_derle(&program_kaynagi()).expect("derlenmeli");
    let mut io = io(&["{}"], vec![yetki(ANAHTAR)]);
    io.makine_anahtari_cozucusu = None;
    calistir_io(&program, &mut io).expect("çalışmalı");
    assert_eq!(io.sunucu_durumlari, [401]);
}

#[test]
fn yinelenen_yanlis_anahtar_429_olur_baska_anahtar_etkilenmez() {
    let program = dil::kaynagi_derle(&program_kaynagi()).expect("derlenmeli");
    let mut yetkiler = vec![yetki(YANLIS); 11];
    yetkiler.push(yetki(ANAHTAR));
    let mut io = io(&["{}"; 12], yetkiler);
    calistir_io(&program, &mut io).expect("çalışmalı");
    let mut beklenen = vec![401; 10];
    beklenen.extend([429, 200]);
    assert_eq!(io.sunucu_durumlari, beklenen);
}

#[test]
fn io_izi_ham_anahtari_tasimaz_ve_ayni_yanitlarla_oynar() {
    let program = dil::kaynagi_derle(&program_kaynagi()).expect("derlenmeli");
    let mut kaydeden = IzKaydedenIo::yeni(io(
        &["{}", "{}", "{}"],
        vec![yetki(ANAHTAR), yetki(YANLIS), None],
    ));
    calistir_io(&program, &mut kaydeden).expect("çalışmalı");
    let iz = kaydeden.iz_metni().expect("iz");
    let hex = |m: &str| m.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    assert!(iz.contains("makine_anahtari"), "{iz}");
    for anahtar in [ANAHTAR, YANLIS] {
        assert!(!iz.contains(anahtar) && !iz.contains(&hex(anahtar)));
    }
    let mut oynatici = IzYenidenOynatici::yeni(&iz).expect("iz okunmalı");
    calistir_io(&program, &mut oynatici).expect("oynamalı");
    oynatici.bitir().expect("iz tükenmeli");
}

#[test]
fn statik_kurallar_makine_ucuyla_aynidir() {
    let kod = |kaynak: String| dil::kaynagi_derle(&kaynak).expect_err(&kaynak).kod;
    for rota in [
        "GET \"/m\" adresine",
        "PUT \"/m\" adresine",
        "POST \"/m/\" önekli adrese",
    ] {
        assert_eq!(
            kod(format!(
                "{rota} istek geldiğinde\n    makine anahtarı gerekli\n    \"x\" yanıtını gönder\n"
            )),
            "T060"
        );
    }
    for govde in [
        "    b csrf belirteci olsun\n",
        "    tema çerezlerin \"tema\" değeri olsun\n",
        "    \"ali\" kullanıcısını \"üye\" rolüyle oturuma al\n",
        "    \"tema\" çerezine \"koyu\" yaz\n",
    ] {
        assert_eq!(
            kod(format!("POST \"/m\" adresine istek geldiğinde\n    makine anahtarı gerekli\n{govde}    \"x\" yanıtını gönder\n")),
            "T061",
            "{govde}"
        );
    }
}

#[cfg(unix)]
struct Ortam {
    klasor: std::path::PathBuf,
}

#[cfg(unix)]
impl Ortam {
    fn yeni(ad: &str) -> Self {
        let klasor = std::env::temp_dir().join(format!("zee-k449-{ad}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&klasor);
        std::fs::create_dir_all(&klasor).expect("klasör");
        Self { klasor }
    }

    fn yaz(&self, cozucu: &str, ana: &str) {
        std::fs::write(
            self.klasor.join("proje.dil"),
            format!("proje \"makine\" olsun\nsürüm \"0.1.0\" olsun\ngiriş \"ana.dil\" olsun\nyetkinlikler \"ağ-sunucusu\" listesi olsun\nağ_hedefleri boş liste olsun\n{cozucu}"),
        )
        .expect("proje.dil");
        std::fs::write(self.klasor.join("ana.dil"), ana).expect("ana.dil");
    }

    fn denetle(&self) -> String {
        let cikti = std::process::Command::new(env!("CARGO_BIN_EXE_dil"))
            .arg("denetle")
            .arg(&self.klasor)
            .output()
            .expect("dil");
        String::from_utf8_lossy(&cikti.stdout).into_owned()
            + &String::from_utf8_lossy(&cikti.stderr)
    }
}

#[cfg(unix)]
impl Drop for Ortam {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.klasor);
    }
}

#[cfg(unix)]
const BILDIRIM: &str = "makine_anahtarı_çözücüsü \"anahtar_coz\" olsun\n";

#[cfg(unix)]
#[test]
fn proje_kipi_cozucuyu_t070_ile_denetler() {
    let ortam = Ortam::yeni("t070");
    let tam = program_kaynagi();
    ortam.yaz(BILDIRIM, &tam);
    let sonuc = ortam.denetle();
    assert!(sonuc.contains("temiz"), "{sonuc}");
    for (bildirim, ana) in [
        ("", tam.clone()),
        ("makine_anahtarı_çözücüsü \"yok\" olsun\n", tam.clone()),
        (
            BILDIRIM,
            tam.replace(
                "    özeti Metin olarak al\n",
                "    özeti Metin olarak al\n    eki Metin olarak al\n",
            ),
        ),
    ] {
        ortam.yaz(bildirim, &ana);
        let sonuc = ortam.denetle();
        assert!(sonuc.contains("T070"), "{bildirim}: {sonuc}");
    }
    ortam.yaz("makine_anahtarı_çözücüsü \"\" olsun\n", &tam);
    assert!(ortam.denetle().contains("P015"));
}

#[cfg(unix)]
fn gonder(kapi: u16, basliklar: &str, govde: &str) -> (u16, String, String) {
    let mut akis = std::net::TcpStream::connect(("127.0.0.1", kapi)).expect("bağlantı");
    akis.set_read_timeout(Some(std::time::Duration::from_secs(30)))
        .expect("süre");
    write!(
        akis,
        "POST /makine HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\nContent-Type: application/json\r\nConnection: close\r\n{basliklar}Content-Length: {}\r\n\r\n{govde}",
        govde.len()
    )
    .expect("istek");
    let mut yanit = String::new();
    akis.read_to_string(&mut yanit).expect("yanıt");
    let (bas, govde) = yanit.split_once("\r\n\r\n").expect("başlık sonu");
    let durum = bas[9..12].parse().expect("durum");
    (durum, format!("{bas}\r\n"), govde.to_string())
}

/// Kabul ölçütü: gerçek worker'da geçerli kimlik ayrıştırılabilir JSON alır;
/// eksik/yanlış/yinelenen kimlik 401; bildirim 202 ve boş gövde; ham anahtar
/// yanıtta, çerezde ve süreç günlüğünde görünmez.
#[cfg(unix)]
#[test]
fn gercek_worker_bearer_ve_json_yanitini_vekil_donusumu_olmadan_verir() {
    let ortam = Ortam::yeni("worker");
    ortam.yaz(BILDIRIM, &program_kaynagi());
    let gunluk = ortam.klasor.join("gunluk.txt");
    std::fs::write(&gunluk, "").expect("günlük");
    let kapi = kopma::bos_kapi();
    let mut surec = kopma::worker_baslat(&ortam.klasor, kapi, || {
        std::fs::OpenOptions::new()
            .append(true)
            .open(&gunluk)
            .expect("günlük")
            .into()
    });
    let dogru = format!("Authorization: Bearer {ANAHTAR}\r\n");
    let yanlis = format!("Authorization: Bearer {YANLIS}\r\n");
    let cerezli =
        format!("{dogru}Cookie: __Host-zee-oturum=sahte\r\nOrigin: https://kotu.example\r\n");
    let yanitlar = [
        (gonder(kapi, &dogru, "{}"), 200),
        (gonder(kapi, &cerezli, "{}"), 200),
        (gonder(kapi, "", "{}"), 401),
        (gonder(kapi, &yanlis, "{}"), 401),
        (gonder(kapi, &format!("{dogru}{dogru}"), "{}"), 401),
        (gonder(kapi, &dogru, "bildirim"), 202),
        (gonder(kapi, &dogru, "bozuk"), 500),
    ];
    let _ = surec.kill();
    let _ = surec.wait();
    for (sira, ((durum, bas, govde), beklenen)) in yanitlar.iter().enumerate() {
        assert_eq!(durum, beklenen, "{sira}: {bas}{govde}");
        assert!(!bas.contains("Set-Cookie"), "{sira}: {bas}");
        for gizli in [ANAHTAR, YANLIS, "gizli"] {
            assert!(!bas.contains(gizli) && !govde.contains(gizli), "{sira}");
        }
    }
    let ((_, bas, govde), _) = &yanitlar[0];
    assert!(bas.contains("Content-Type: application/json\r\n"), "{bas}");
    let json: serde_json::Value = serde_json::from_str(govde).expect("JSON");
    assert_eq!(json["kim"], "ajan \"A\"");
    let realm = "WWW-Authenticate: Bearer realm=\"https://panel.example\"";
    assert!(yanitlar[2].0 .1.contains(&format!("{realm}\r\n")));
    assert!(yanitlar[3]
        .0
         .1
        .contains(&format!("{realm}, error=\"invalid_token\"\r\n")));
    assert_eq!(yanitlar[5].0 .2, "");
    let gunluk = std::fs::read_to_string(&gunluk).expect("günlük");
    assert!(!gunluk.contains(ANAHTAR) && !gunluk.contains(YANLIS));
}

/// spec/26 (K-561): makine gövdesi form olarak açılmaz. İçinde ayrılmış alan
/// adı biçiminde metin geçen JSON reddedilmez ve rota sözlüğünde o ad oluşmaz;
/// sorgu ise her uçta form olarak açılır ve ayrılmış adı taşıyamaz.
#[cfg(unix)]
#[test]
fn gercek_worker_makine_govdesini_form_olarak_acmaz() {
    let ortam = Ortam::yeni("ayrilmis");
    let ana = program_kaynagi()
        + r#"
POST "/yanki" adresine istek geldiğinde
    makine anahtarı gerekli
    alan "yok" olsun
    istekte "yukleme_gecici_yolu" varsa
        alan "var" olsun
    yanıt alan ile "|" ile isteğin ham gövdesi olsun
    yanıt yanıtını gönder
"#;
    ortam.yaz(BILDIRIM, &ana);
    let kapi = kopma::bos_kapi();
    let mut surec = kopma::worker_baslat(&ortam.klasor, kapi, std::process::Stdio::null);
    let gonder = |hedef: &str, govde: &str| {
        let mut akis = std::net::TcpStream::connect(("127.0.0.1", kapi)).expect("bağlantı");
        akis.set_read_timeout(Some(std::time::Duration::from_secs(30)))
            .expect("süre");
        write!(
            akis,
            "POST {hedef} HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\nContent-Type: application/json\r\nConnection: close\r\nAuthorization: Bearer {ANAHTAR}\r\nContent-Length: {}\r\n\r\n{govde}",
            govde.len()
        )
        .expect("istek");
        let mut yanit = String::new();
        akis.read_to_string(&mut yanit).expect("yanıt");
        let (bas, govde) = yanit.split_once("\r\n\r\n").expect("başlık sonu");
        (bas[9..12].to_string(), govde.trim().to_string())
    };
    let govde = r#"{"not":"a&yukleme_gecici_yolu=korunan.txt&yukleme_bayti=7"}"#;
    let duz = "yukleme_gecici_yolu=korunan.txt";
    let yanitlar = [
        gonder("/yanki", govde),
        gonder("/yanki", duz),
        gonder("/yanki?yukleme_gecici_yolu=korunan.txt", govde),
        gonder("/yanki?yukleme%5Fbayti=7", "{}"),
    ];
    let _ = surec.kill();
    let _ = surec.wait();
    let red = "istek alan adı `yukleme_` ile başlayamaz".to_string();
    assert_eq!(
        yanitlar,
        [
            ("200".to_string(), format!("yok|{govde}")),
            ("200".to_string(), format!("yok|{duz}")),
            ("400".to_string(), red.clone()),
            ("400".to_string(), red),
        ]
    );
}
