//! K-608: ayrık DAV kökeni ve OPTIONS ilanı yalnız native HTTP işçisinde gözlenir.
use super::dav_http::dav_ham_istek;
use super::native_web_kopma_fixture::{bos_kapi, dinleyene_dek_baslat, PROXY};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

const BILDIRIM: &str = r#"proje "dav" olsun
sürüm "0.1.0" olsun
giriş "ana.dil" olsun
yetkinlikler "ağ-sunucusu", "kriptografi" listesi olsun
ağ_hedefleri boş liste olsun
uygulama_parolası_anahtarları "k1 ZEE_K608_DAV" listesi olsun
dav_kimlik_çözücüsü "kimlik_coz" olsun
dav_kökeni "https://dav.example" olsun
"#;

struct Proje(PathBuf);

impl Drop for Proje {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Isci(Child);

impl Drop for Isci {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn durum(baslik: &str) -> &str {
    baslik
        .strip_prefix("HTTP/1.1 ")
        .and_then(|satir| satir.split_whitespace().next())
        .expect("HTTP durum kodu")
}

fn secenekler(kapi: u16, yol: &str) -> String {
    let (baslik, _) = dav_ham_istek(kapi, "dav.example", &format!("OPTIONS /dav/{yol}/ali/"));
    let degerler = baslik
        .lines()
        .filter_map(|satir| satir.split_once(':'))
        .filter(|(ad, _)| ad.eq_ignore_ascii_case("DAV"))
        .map(|(_, deger)| deger.trim())
        .collect::<Vec<_>>();
    format!("{yol} {} {}", durum(&baslik), degerler.join(" | "))
}

pub fn calistir(ad: &str, kaynak: &str) -> (i64, Vec<String>) {
    let kapi = bos_kapi();
    let gecici = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(gecici).expect("Cargo geçici dizini");
    let kok = gecici.join(format!("zee-k608-{}-{kapi}", std::process::id()));
    std::fs::create_dir(&kok).expect("yeni DAV projesi");
    let proje = Proje(kok);
    std::fs::write(proje.0.join("ana.dil"), kaynak).expect("DAV kaynağı");
    std::fs::write(proje.0.join("proje.dil"), BILDIRIM).expect("DAV bildirimi");
    let mut isci = Isci(dinleyene_dek_baslat(|| {
        let mut komut = Command::new(env!("CARGO_BIN_EXE_dil"));
        komut
            .args([
                "çalıştır",
                "--web-proxy",
                PROXY,
                "--web-worker-port",
                &kapi.to_string(),
            ])
            .arg(&proje.0)
            .env_remove("CREDENTIALS_DIRECTORY")
            .env("ZEE_K608_DAV", "ab".repeat(32));
        komut
    }));
    let cikti = match ad {
        "dav-copy-move-kokeni" => ["COPY", "MOVE"]
            .into_iter()
            .map(|yontem| {
                let (baslik, _) =
                    dav_ham_istek(kapi, "dav.example", &format!("{yontem} /dav/a.ics"));
                format!("{yontem} {}", durum(&baslik))
            })
            .collect(),
        "dav-options-zamanlama" => vec![secenekler(kapi, "giden"), secenekler(kapi, "rehber")],
        _ => panic!("bilinmeyen DAV vakası: {ad}"),
    };
    let cikis = i64::from(isci.0.try_wait().expect("DAV işçisi durumu").is_some());
    (cikis, cikti)
}
