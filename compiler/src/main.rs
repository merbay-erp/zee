#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented
    )
)]

//! `dil` — resmi CLI (master plan bölüm 15).
//!
//! Komutlar Türkçedir: çalıştır, denetle, sürüm.

use dil::http_istegi::{baslik_sonunu_bul, govde_metni, HttpIstekBasligi};
use dil::kodlama::base64_kodla;
use dil::yetkinlik::AgHedefi;
use std::process::ExitCode;

#[path = "cli/ayar.rs"]
mod dil_ayar;

#[path = "cli/kapsam.rs"]
mod dil_kapsam;
#[path = "cli/web_test_kit.rs"]
mod dil_web_test;

#[path = "cli/adli_dinleyici.rs"]
mod adli_dinleyici;
#[cfg(unix)]
#[path = "cli/ag_baglantisi.rs"]
mod ag_baglantisi;
#[path = "cli/ag_izni.rs"]
mod ag_izni;
#[cfg(unix)]
#[path = "cli/ag_tls.rs"]
mod ag_tls;
#[path = "cli/cekirdek_dokumu.rs"]
mod cekirdek_dokumu;
#[path = "cli/dav_ucu.rs"]
mod dav_ucu;
#[path = "cli/registry.rs"]
mod dil_registry;
#[path = "cli/dkim.rs"]
mod dkim;
#[path = "cli/http_guven_koku.rs"]
mod http_guven_koku;
#[path = "cli/kosulmayan_testler.rs"]
mod kosulmayan_testler;
#[path = "cli/makine_ucu.rs"]
mod makine_ucu;
#[path = "cli/systemd_bildirim.rs"]
mod systemd_bildirim;
mod web_cok_parcali;
#[path = "cli/web_isci_grubu.rs"]
mod web_isci_grubu;
#[cfg(unix)]
mod web_kapanis;
mod web_listener;
mod web_metrikleri;
mod web_yukleme;
use dil::guvenlik::sir_dizini::{
    gizli_deger_oku as gizli_degeri_oku, SatirProfili::TekSatir, SirHatasi,
};
use web_metrikleri::WebTasima;

/// K-339: proje gizli değeri ortamda ya da systemd credential dizininde yoksa
/// eski ileti; kaynak geçersizse yalnız sabit neden (değer/yol yok).
fn sir_hatasi(hata: SirHatasi, degisken: &str, eksik: &str) -> String {
    match hata {
        SirHatasi::Yok => format!("{degisken} ortam değişkeni {eksik}"),
        SirHatasi::Gecersiz(neden) => format!("{degisken} gizli değeri okunamadı: {neden}"),
    }
}

const HTTP_ISTEK_OKUMA_SURESI: std::time::Duration = std::time::Duration::from_secs(
    dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .http()
        .istek_okuma_saniyesi(),
);
/// K-374: ham red yanıtından sonra okunmamış istek artığını boşaltma süresi.
/// Karşı uç loopback proxy'dir ve tamponlu gövdeyi milisaniyelerde boşaltır;
/// 2 sn okuma bütçesinin beşte biridir ve yalnız red yolunda harcanır.
const HTTP_ISTEK_ARTIGI_SURESI: std::time::Duration = std::time::Duration::from_secs(2);
/// K-374: boşaltmanın en çok okuyacağı bayt; meşru en büyük gövde (yükleme).
const HTTP_ISTEK_ARTIGI_BAYTI: usize = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
    .http()
    .yukleme_bayti();
/// K-332 eki: canlı `.parca`'nın son yazımından sonra yaşayabileceği en uzun
/// süre. `IstekYuklemesi` yanıt yazımı bitene dek düşmediğinden ömür: gövde
/// okuma son tarihi + rota çalıştırma bütçesi + en büyük yanıtın K-372 yazım
/// bütçesi (metin sınırı + 64 KiB başlık payı; `yanit_yazim_butcesi` ile aynı
/// formül) + K-374 istek artığı boşaltması. K-391: gövde okuma son tarihi
/// multipart'ta alınan bayta orantılıdır; en büyük gövde (16 MiB + 1 MiB
/// geniş form) 10 + 136 sn. 146 + 30 + 139 + 2 = 317 sn.
const CANLI_PARCA_AZAMI_SANIYE: u64 = {
    let sinirlar = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI;
    let http = sinirlar.http();
    let azami_yanit = (sinirlar.metin_bayti() + 64 * 1024) as u64;
    let azami_govde = (http.yukleme_bayti() + dil::proje::GENIS_GOVDE_UST) as u64;
    http.istek_okuma_saniyesi()
        + azami_govde.div_ceil(http.yanit_yazim_alt_hizi())
        + (http.calistirma_zaman_asimi_ms() as u64).div_ceil(1000)
        + http.istek_okuma_saniyesi()
        + azami_yanit.div_ceil(http.yanit_yazim_alt_hizi())
        + HTTP_ISTEK_ARTIGI_SURESI.as_secs()
};
// Yetim eşiği canlı ömrün en az dört katı olmalıdır (ömür zaten en kötü
// durumların toplamıdır; pay duvar saati düzeltmesine ve zamanlamaya karşı).
// Sınırlar büyürse derleme kırılır.
const _: () = assert!(web_yukleme::YETIM_PARCA_YASI.as_secs() >= 4 * CANLI_PARCA_AZAMI_SANIYE);
const WEB_BIND_IP: std::net::Ipv4Addr = std::net::Ipv4Addr::LOCALHOST;

#[derive(Clone, Debug, PartialEq, Eq)]
enum WebModu {
    Kapali,
    Deneysel,
    GuvenliProxy {
        origin: AgHedefi,
        worker_kapi: Option<u16>,
        oran_ayari: Option<dil::web_guvenligi::BellekOranAyari>,
        listener_profile: Option<web_listener::Profile>,
    },
}

fn bellek_oran_ayarini_ayikla(
    argumanlar: &mut Vec<String>,
    oran_bellekte: bool,
) -> Result<Option<dil::web_guvenligi::BellekOranAyari>, String> {
    let mut ayarlar = Vec::new();
    for bayrak in [
        "--web-oran-siniri",
        "--web-oran-kapasitesi",
        "--web-oran-doluluk",
    ] {
        let yerler = argumanlar
            .iter()
            .enumerate()
            .filter(|(_, a)| *a == bayrak)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        if yerler.len() > 1 {
            return Err(format!("{bayrak} birden çok kez verilemez"));
        }
        let deger = if let Some(yer) = yerler.first().copied() {
            if !oran_bellekte {
                return Err(format!(
                    "{bayrak} yalnız --web-oran-deposu bellek ile kullanılabilir"
                ));
            }
            let deger = argumanlar
                .get(yer + 1)
                .ok_or_else(|| format!("{bayrak} ardından değer ister"))?
                .clone();
            argumanlar.remove(yer + 1);
            argumanlar.remove(yer);
            Some(deger)
        } else {
            None
        };
        ayarlar.push(deger);
    }
    let sinirlar = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.web();
    if oran_bellekte {
        let sinir = ayarlar[0]
            .as_deref()
            .map(str::parse::<u32>)
            .transpose()
            .map_err(|_| "--web-oran-siniri pozitif tam sayı ister")?
            .unwrap_or(sinirlar.ucnokta_orani());
        let kapasite = ayarlar[1]
            .as_deref()
            .map(str::parse::<usize>)
            .transpose()
            .map_err(|_| "--web-oran-kapasitesi pozitif tam sayı ister")?
            .unwrap_or(sinirlar.oran_anahtari_sayisi());
        let doluluk = match ayarlar[2].as_deref() {
            None | Some("reddet") => dil::web_guvenligi::OranDoluluk::Reddet,
            Some("en-eski") => dil::web_guvenligi::OranDoluluk::EnEski,
            _ => return Err("--web-oran-doluluk reddet veya en-eski olmalı".into()),
        };
        Ok(Some(dil::web_guvenligi::BellekOranAyari::yeni(
            sinir, kapasite, doluluk,
        )?))
    } else {
        Ok(None)
    }
}

fn web_modunu_ayikla(argumanlar: &mut Vec<String>) -> Result<WebModu, String> {
    let profile = web_listener::Profile::extract(argumanlar)?;
    let mut mode = web_modunu_ayikla_temel(argumanlar)?;
    if let Some(profile) = profile {
        match &mut mode {
            WebModu::GuvenliProxy {
                worker_kapi: Some(_),
                oran_ayari: None,
                listener_profile,
                ..
            } => *listener_profile = Some(profile),
            _ => {
                return Err("native listener needs explicit proxy port and persistent quota".into())
            }
        }
    }
    Ok(mode)
}
fn web_modunu_ayikla_temel(argumanlar: &mut Vec<String>) -> Result<WebModu, String> {
    let oran_yerleri = argumanlar
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--web-oran-deposu")
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if oran_yerleri.len() > 1 {
        return Err("--web-oran-deposu birden çok kez verilemez".into());
    }
    let oran_bellekte = if let Some(yer) = oran_yerleri.first().copied() {
        if argumanlar.get(yer + 1).map(String::as_str) != Some("bellek") {
            return Err("--web-oran-deposu yalnız bellek değerini kabul eder".into());
        }
        argumanlar.remove(yer + 1);
        argumanlar.remove(yer);
        true
    } else {
        false
    };
    let oran_ayari = bellek_oran_ayarini_ayikla(argumanlar, oran_bellekte)?;
    let worker_yerleri = argumanlar
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--web-worker-port")
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if worker_yerleri.len() > 1 {
        return Err("--web-worker-port birden çok kez verilemez".into());
    }
    let worker_kapi = if let Some(yer) = worker_yerleri.first().copied() {
        let deger = argumanlar
            .get(yer + 1)
            .ok_or_else(|| "--web-worker-port ardından 1..65535 kapısı ister".to_string())?
            .parse::<u16>()
            .map_err(|_| "--web-worker-port 1..65535 arasında olmalı".to_string())?;
        if deger == 0 {
            return Err("--web-worker-port 1..65535 arasında olmalı".into());
        }
        argumanlar.remove(yer + 1);
        argumanlar.remove(yer);
        Some(deger)
    } else {
        None
    };
    let deneysel_yerleri = argumanlar
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--deneysel-web")
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    let proxy_yerleri = argumanlar
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--web-proxy" || *a == "--güvenli-web-proxy")
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if deneysel_yerleri.len() > 1 || proxy_yerleri.len() > 1 {
        return Err("web modu bayrağı birden çok kez verilemez".into());
    }
    let deneysel = deneysel_yerleri.first().copied();
    let proxy = proxy_yerleri.first().copied();
    if deneysel.is_some() && proxy.is_some() {
        return Err("--deneysel-web ile --web-proxy birlikte kullanılamaz".into());
    }
    if let Some(yer) = proxy {
        let origin = argumanlar
            .get(yer + 1)
            .ok_or_else(|| "--web-proxy ardından https:// origin'i ister".to_string())?
            .clone();
        argumanlar.remove(yer + 1);
        argumanlar.remove(yer);
        return AgHedefi::https_origininden(&origin).map(|origin| WebModu::GuvenliProxy {
            origin,
            worker_kapi,
            oran_ayari,
            listener_profile: None,
        });
    }
    if oran_bellekte {
        return Err("--web-oran-deposu yalnız --web-proxy ile kullanılabilir".into());
    }
    if worker_kapi.is_some() {
        return Err("--web-worker-port yalnız --web-proxy ile kullanılabilir".into());
    }
    if let Some(yer) = deneysel {
        argumanlar.remove(yer);
        Ok(WebModu::Deneysel)
    } else {
        Ok(WebModu::Kapali)
    }
}

fn main() -> ExitCode {
    // Derinlik sınırına (C019, 500) kadar özyineleme her platformda doğal
    // yığını taşırmamalı; Windows ana iş parçacığı 1 MB olduğundan iş
    // resmî yürütme yığınlı (K-178: 256 MiB rezervasyon) iş parçacığında
    // koşar (K-040).
    let is_parcacigi = match std::thread::Builder::new()
        .name("dil".into())
        .stack_size(dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.calistirma_yigin_bayti())
        .spawn(govde)
    {
        Ok(is_parcacigi) => is_parcacigi,
        Err(hata) => {
            eprintln!("dil çalışma iş parçacığı açılamadı: {}", hata);
            return ExitCode::FAILURE;
        }
    };
    match is_parcacigi.join() {
        Ok(kod) => kod,
        Err(_) => {
            eprintln!("dil çalışma iş parçacığı beklenmedik biçimde durdu.");
            ExitCode::FAILURE
        }
    }
}

/// SIGTERM ya da (K-336) yönetici kaybı yeni istek kabulünü durdurur.
#[cfg(unix)]
fn web_kapanisi_istendi(kapanis: &Option<web_kapanis::WebKapanis>) -> bool {
    let istendi =
        kapanis.as_ref().is_some_and(|k| k.istendi()) || web_isci_grubu::ebeveyn_kayboldu();
    if istendi {
        // K-376: yeni kabul durdu, boşaltma sürüyor (NOTIFY_SOCKET yoksa etkisiz).
        systemd_bildirim::durduruluyor();
    }
    istendi
}

/// K-336: `--web-isci-sayisi` yalnız güvenli proxy + açık worker portu ile
/// yönetici sürece dönüşür; Zee kaynağını yönetici değil işçiler yürütür.
fn isci_grubunu_yonet(ayar: web_isci_grubu::Ayar, web_modu: &WebModu, metrik: bool) -> ExitCode {
    let WebModu::GuvenliProxy {
        worker_kapi: Some(kapi),
        oran_ayari,
        listener_profile: None,
        ..
    } = web_modu
    else {
        eprintln!(
            "{} yalnız --web-proxy ve --web-worker-port ile kullanılabilir; native listener profiliyle birleşmez",
            web_isci_grubu::ISCI_BAYRAGI
        );
        return ExitCode::from(2);
    };
    if metrik {
        eprintln!(
            "{} ile --web-metrik-fd birlikte kullanılamaz",
            web_isci_grubu::ISCI_BAYRAGI
        );
        return ExitCode::from(2);
    }
    if oran_ayari.is_some() {
        eprintln!(
            "Uyarı: bellek oran deposu işçi başınadır; {} işçide etkin oran sınırı {} katına çıkar. Tek süreçle aynı oran davranışı varsayılan ortak depodadır.",
            ayar.isci, ayar.isci
        );
    }
    let mut cocuk_argumanlari: Vec<String> = std::env::args().skip(1).collect();
    if web_isci_grubu::ayikla(&mut cocuk_argumanlari).is_err() {
        return ExitCode::from(2);
    }
    web_isci_grubu::yonet(ayar, *kapi, cocuk_argumanlari)
}

fn metrik_fd_ayikla(args: &mut Vec<String>) -> Result<Option<i32>, String> {
    // Program arguments after the source belong to the application.
    let mut positions = Vec::new();
    let mut i = 1;
    while let Some(arg) = args.get(i) {
        match arg.as_str() {
            "--web-metrik-fd" => {
                positions.push(i);
                i += 2;
            }
            "--ayar"
            | "--profil"
            | "--web-listener-fd"
            | "--web-ready-fd"
            | "--web-activate-fd"
            | "--web-generation"
            | "--web-proxy"
            | "--güvenli-web-proxy"
            | "--web-worker-port"
            | "--web-oran-deposu"
            | "--web-oran-siniri"
            | "--web-oran-kapasitesi"
            | "--web-oran-doluluk"
            | "--web-isci-sayisi"
            | "--web-saglik-port"
            | "--kapsam"
            | "--web-suite"
            | "--web-suite-sha256"
            | "--web-fixtures"
            | "--test-python"
            | "--test-postgres-bin"
            | "--test-output" => i += 2,
            arg if arg.starts_with("--") => i += 1,
            _ => break,
        }
    }
    if positions.is_empty() {
        return Ok(None);
    }
    if positions.len() != 1 {
        return Err("--web-metrik-fd must be specified once".into());
    }
    let index = positions[0];
    let fd = args
        .get(index + 1)
        .and_then(|v| v.parse::<i32>().ok())
        .filter(|fd| (3..=255).contains(fd))
        .ok_or_else(|| "--web-metrik-fd requires a host-owned descriptor in 3..255".to_string())?;
    args.drain(index..index + 2);
    Ok(Some(fd))
}

type AracPlanlari = (
    Option<dil_web_test::Plan>,
    Option<dil_kapsam::Rapor>,
    Option<web_isci_grubu::Ayar>,
);

/// Test aracı, kapsam ve (K-336) web işçi grubu seçenekleri.
fn test_araclarini_ayikla(argumanlar: &mut Vec<String>) -> Result<AracPlanlari, String> {
    let isci_grubu = web_isci_grubu::hazirla(argumanlar)?;
    let native_test = dil_web_test::ayikla(argumanlar)?;
    let kapsam = dil_kapsam::ayikla(argumanlar)?;
    Ok((native_test, kapsam, isci_grubu))
}

fn govde() -> ExitCode {
    // K-376: NOTIFY_SOCKET yalnız ana süreçte kalır; işçilere sızmaz.
    systemd_bildirim::al();
    let mut argumanlar: Vec<String> = std::env::args().skip(1).collect();
    if web_listener::quiet_preflight(&argumanlar).is_err() {
        return ExitCode::from(2);
    }
    let metrik_fd = match metrik_fd_ayikla(&mut argumanlar) {
        Ok(fd) => fd,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if let Some(fd) = metrik_fd {
        if let Err(hata) = web_metrikleri::Sink::preflight(fd) {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
    }
    if let Err(hata) = dil_ayar::uygula(&mut argumanlar) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    if web_listener::quiet_preflight(&argumanlar).is_err() {
        return ExitCode::from(2);
    }
    let (native_test, kapsam, isci_grubu) = match test_araclarini_ayikla(&mut argumanlar) {
        Ok(planlar) => planlar,
        Err(hata) => {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
    };
    // Çocuk modu (K-047): --güvenli bayrağı komuttan bağımsız yakalanır.
    let guvenli = argumanlar
        .iter()
        .any(|a| a == "--güvenli" || a == "--guvenli");
    let web_modu = match web_modunu_ayikla(&mut argumanlar) {
        Ok(modu) => modu,
        Err(hata) => {
            eprintln!("{}", hata);
            return ExitCode::from(2);
        }
    };
    argumanlar.retain(|a| a != "--güvenli" && a != "--guvenli");
    if let Err(hata) = cli_seceneklerini_denetle(&mut argumanlar, guvenli) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    if web_modu != WebModu::Kapali
        && !matches!(
            argumanlar.first().map(String::as_str),
            Some("çalıştır" | "calistir")
        )
    {
        eprintln!("web modu bayrağı yalnız `dil çalıştır` ile kullanılabilir");
        return ExitCode::from(2);
    }
    if guvenli && web_modu != WebModu::Kapali {
        eprintln!("--güvenli çocuk modu web sunucusuyla birlikte kullanılamaz");
        return ExitCode::from(2);
    }

    let metrik = if let Some(fd) = metrik_fd {
        if !matches!(web_modu, WebModu::GuvenliProxy { .. })
            || !matches!(
                argumanlar.first().map(String::as_str),
                Some("çalıştır" | "calistir")
            )
        {
            eprintln!("--web-metrik-fd requires native web-proxy execution");
            return ExitCode::from(2);
        }
        match web_metrikleri::Sink::inherited(fd) {
            Ok(sink) => Some(sink),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        }
    } else {
        None
    };
    if let Some(ayar) = isci_grubu {
        return isci_grubunu_yonet(ayar, &web_modu, metrik.is_some());
    }
    match argumanlar.first().map(|s| s.as_str()) {
        Some("çalıştır") | Some("calistir") => {
            if guvenli {
                dosya_ile_kapsam(&argumanlar, kapsam, calistir_guvenli_komutu)
            } else {
                match web_modu {
                    WebModu::Kapali => dosya_ile_kapsam(&argumanlar, kapsam, calistir_komutu),
                    WebModu::Deneysel => {
                        dosya_ile_kapsam(&argumanlar, kapsam, calistir_deneysel_web_komutu)
                    }
                    WebModu::GuvenliProxy {
                        origin,
                        worker_kapi,
                        oran_ayari,
                        listener_profile,
                    } => dosya_ile_kapsam(&argumanlar, kapsam, |girdi| {
                        calistir_guvenli_web_komutu(
                            girdi,
                            origin,
                            worker_kapi,
                            oran_ayari,
                            metrik.clone(),
                            listener_profile,
                        )
                    }),
                }
            }
        }
        Some("denetle") => denetle_yolu(&argumanlar),
        Some("biçimle") | Some("bicimle") => bicimle_komutu(&argumanlar),
        Some("dene") => dosya_ile_kapsam(&argumanlar, kapsam, |girdi| {
            dene_kopru_komutu(girdi, native_test)
        }),
        Some("çıkar") | Some("cikar") => cikar_komutu(&argumanlar),
        Some("ekle") => ekle_komutu(&argumanlar),
        Some("kilitle") => dil_registry::kilitle_komutu(&argumanlar),
        Some("göçür") | Some("gocur") => gocur_komutu(&argumanlar),
        Some("anahtar") => anahtar_komutu(&argumanlar),
        Some("paketle") => paketle_komutu(&argumanlar),
        Some("paketler") => dil_registry::paketler_komutu(&argumanlar),
        Some("hata") => hata_komutu(&argumanlar),
        Some("belge") => belge_komutu(&argumanlar),
        Some("morfoloji") => morfoloji_komutu(&argumanlar),
        Some("iz") => io_izi_komutu(&argumanlar),
        Some("parola-özeti") | Some("parola-ozeti") => parola_ozeti_komutu(&argumanlar),
        Some("gizli-anahtar") => match dil::guvenlik::gizli::anahtar_uret() {
            Ok(anahtar) => {
                println!("{anahtar}");
                ExitCode::SUCCESS
            }
            Err(hata) => {
                eprintln!("Gizli anahtar üretilemedi: {hata}");
                ExitCode::FAILURE
            }
        },
        Some("yeni") => yeni_komutu(&argumanlar),
        Some("sürüm") | Some("surum") => {
            if argumanlar.iter().any(|a| a == "--ayar-semasi") {
                if argumanlar.len() != 2 {
                    eprintln!("--ayar-semasi tek başına sürüm yetenek sorgusudur");
                    return ExitCode::from(2);
                }
                println!("{}", dil_ayar::yetenek_json());
                return ExitCode::SUCCESS;
            }
            if argumanlar.iter().any(|a| a == "--json") {
                println!("{}", dil::surum::json());
                return ExitCode::SUCCESS;
            }
            println!(
                "dil {} — Türkçe programlama dili (bootstrap, Stage 0) — morfoloji {} — IO {}",
                dil::surum::metin(),
                dil::morfoloji::MORFOLOJI_PROFILI,
                dil::yorumlayici::DETERMINISTIK_IO_PROFILI,
            );
            ExitCode::SUCCESS
        }
        _ => {
            kullanim();
            ExitCode::from(2)
        }
    }
}

/// K-221: Bir seçenek kaynak yolu gibi yorumlanmaz. Çalıştırılan programın
/// kaynak yolundan sonraki argümanları ve iz kaydının program argümanları
/// uygulamaya aittir; burada derleyici seçeneği olarak tüketilmez.
fn cli_seceneklerini_denetle(argumanlar: &mut Vec<String>, guvenli: bool) -> Result<(), String> {
    // K-387: tek dosya kipinde dış ağ yalnız açık `--izin ağ` ile açılır.
    ag_izni::ayikla(argumanlar, guvenli)?;
    let komut = argumanlar.first().map(String::as_str).unwrap_or("");
    let (bayraklar, degerli): (&[&str], &[&str]) = match komut {
        "denetle" => (&["--json", "--lint"], &[]),
        "sürüm" | "surum" => (&["--json", "--ayar-semasi"], &[]),
        "biçimle" | "bicimle" => (&["--denetle"], &[]),
        "göçür" | "gocur" => (&["--durum", "--kuru", "--ileri-kayitlara-izin"], &[]),
        "paketle" => (&[], &["--anahtar", "--çıktı", "--cikti"]),
        "ekle" | "kilitle" | "paketler" => (
            &["--yenile", "--çevrimdışı", "--cevrimdisi"],
            &[
                "--registry",
                "--kök",
                "--kok",
                "--yanked-kabul",
                "--kritik-kabul",
            ],
        ),
        "parola-özeti" | "parola-ozeti" => (&["--stdin"], &[]),
        "morfoloji" => (&["--uyumluluk"], &[]),
        _ => (&[], &[]),
    };
    for (yer, arguman) in argumanlar.iter().enumerate() {
        if matches!(komut, "çalıştır" | "calistir") && yer > 1 {
            break;
        }
        if komut == "iz" && argumanlar.get(1).is_some_and(|a| a == "kaydet") && yer > 3 {
            break;
        }
        if yer > 0 && degerli.contains(&argumanlar[yer - 1].as_str()) {
            continue;
        }
        if arguman.starts_with("--")
            && !bayraklar.contains(&arguman.as_str())
            && !degerli.contains(&arguman.as_str())
        {
            return Err(format!(
                "Bilinmeyen seçenek: {arguman} (bu sürüm: {}).",
                env!("CARGO_PKG_VERSION")
            ));
        }
    }
    Ok(())
}

fn kullanim() {
    eprintln!("Türkçe programlama dili — resmi CLI\n");
    eprintln!("Kullanım:");
    eprintln!("  dil yeni <ad>              yeni proje klasörü oluşturur");
    eprintln!("  dil çalıştır <dosya|proje> programı çalıştırır");
    eprintln!("  dil çalıştır --güvenli ... çocuk modu: ağ kapalı, dosyalar klasörle sınırlı");
    eprintln!("  dil çalıştır --deneysel-web ... localhost web prototipine açıkça izin verir");
    eprintln!("  dil çalıştır --web-proxy https://host [--web-worker-port N] [--web-oran-deposu bellek] ... güvenli yerel TLS-proxy profili");
    eprintln!("  dil çalıştır --web-proxy https://host --web-worker-port P --web-isci-sayisi N [--web-saglik-port S] [--web-systemd-soketi] ... N işçili ortak dinleyici (Unix; systemd soketiyle kesintisiz yeniden başlatma)");
    eprintln!("    bellek ayarları: --web-oran-siniri 1..1000000 (60 sn), --web-oran-kapasitesi 1..32768, --web-oran-doluluk reddet|en-eski");
    eprintln!("  dil parola-özeti           parolayı gizli okuyup Argon2id PHC özeti üretir");
    eprintln!(
        "  dil gizli-anahtar          gizli değer şifrelemesi için 256 bit anahtar üretir (hex)"
    );
    eprintln!("  dil denetle <dosya|proje>  çalıştırmadan denetler (--json: makine çıktısı)");
    eprintln!("  dil dene <dosya|proje>     test bloklarını koşar");
    eprintln!("      dene/çalıştır: --kapsam /abs/fresh.json kaynak dal sonuçlarını izler");
    eprintln!("  dil biçimle [--denetle] <dosya|proje> biçimler; --denetle yazmadan biçim farkını denetler");
    eprintln!("  dil ekle <yerel-yol|ad@X.Y.Z> [proje] paketi doğrulayıp ekler ve kilitler");
    eprintln!("      ilk uzak paket: --registry https://... --kök 1@sha256:<özet>");
    eprintln!("  dil çıkar <paket> [proje]    kullanılmayan doğrudan paketi kaldırır");
    eprintln!("  dil kilitle [proje] [--çevrimdışı] bütün bağımlılıkları sabitler");
    eprintln!("  dil göçür [--durum|--kuru] [proje] migration uygular veya SQL yazmadan planlar");
    eprintln!(
        "  dil göçür --ileri-kayitlara-izin    A/B geri dönüşünde daha yeni kayıtları tolere eder"
    );
    eprintln!("  dil anahtar üret <dosya>    0600 izinli Ed25519 yayıncı anahtarı üretir");
    eprintln!("  dil paketle [proje] --anahtar <dosya> [--çıktı <klasör>]");
    eprintln!("  dil paketler [proje] [--yenile] doğrudan/geçişli grafiği gösterir");
    eprintln!("  dil hata <kod>             bir hata kodunu açıklar (örn. dil hata T001)");
    eprintln!(
        "  dil belge <birim>          bir birimin işlemlerini listeler (örn. dil belge matematik)"
    );
    eprintln!("  dil iz kaydet <iz> <program> [argümanlar] deterministik IO izi kaydeder");
    eprintln!("  dil iz oynat <iz> <program>              IO izini dış dünyasız oynatır");
    eprintln!("  dil morfoloji [kelime|--uyumluluk] profil, çözüm veya immutable kaydı gösterir");
    eprintln!("  dil sürüm [--json]         kaynak SHA/tarih/kanal ile sürümü gösterir");
    eprintln!("  dil sürüm --ayar-semasi    runtime config yeteneğini sorgular");
    eprintln!("  dil çalıştır <proje>       varsa proje kökündeki sürümlü zee.ayar okunur");
}

fn gocur_komutu(argumanlar: &[String]) -> ExitCode {
    let durum = argumanlar
        .iter()
        .filter(|a| a.as_str() == "--durum")
        .count();
    let kuru = argumanlar.iter().filter(|a| a.as_str() == "--kuru").count();
    // K-407: kip değil, uyuşmazlık toleransıdır; her kiple birlikte verilebilir.
    let ileri = argumanlar
        .iter()
        .filter(|a| a.as_str() == "--ileri-kayitlara-izin")
        .count();
    let yollar: Vec<&String> = argumanlar
        .iter()
        .skip(1)
        .filter(|a| !matches!(a.as_str(), "--durum" | "--kuru" | "--ileri-kayitlara-izin"))
        .collect();
    if durum + kuru > 1 || ileri > 1 || yollar.len() > 1 {
        eprintln!(
            "Kullanım: dil göçür [--durum|--kuru] [--ileri-kayitlara-izin] [proje]; kipler tekil ve ayrı olmalı"
        );
        return ExitCode::from(2);
    }
    let ileri_kayitlara_izin = ileri == 1;
    let yol = std::path::Path::new(yollar.first().map_or(".", |a| a.as_str()));
    let proje = match dil::paket::ProjeGrafigi::cozumle(yol) {
        Ok(proje) => proje,
        Err(hata) => {
            GirdiHatasi::from(hata).yazdir(false);
            return ExitCode::FAILURE;
        }
    };
    if let Err(hata) = proje.kilidi_denetle() {
        GirdiHatasi::from(hata).yazdir(false);
        return ExitCode::FAILURE;
    }
    let Some(bildirim) = &proje.ana_bildirim().veritabani else {
        eprintln!("P015: Proje PostgreSQL bildirimini taşımıyor.");
        return ExitCode::from(2);
    };
    if durum + kuru == 1 {
        return match dil::postgresql::gocleri_planla_secenekli(
            bildirim,
            proje.ana_kok(),
            ileri_kayitlara_izin,
        ) {
            Ok(plan) => goc_planini_yaz(plan, durum == 1),
            Err(hata) => {
                eprintln!("C026: Migration planı başarısız: {}", hata.mesaj);
                ExitCode::FAILURE
            }
        };
    }
    match dil::postgresql::gocleri_uygula_secenekli(bildirim, proje.ana_kok(), ileri_kayitlara_izin)
    {
        Ok(rapor) => {
            println!(
                "Migration tamamlandı: {} uygulandı, {} zaten günceldi.",
                rapor.uygulanan, rapor.atlanan
            );
            ileri_kayitlari_yaz(&rapor.ileri, true);
            ExitCode::SUCCESS
        }
        Err(hata) => {
            eprintln!("C026: Migration başarısız: {}", hata.mesaj);
            for (ad, deger) in hata.veri {
                eprintln!("  {}: {}", ad, deger);
            }
            ExitCode::FAILURE
        }
    }
}

/// `--durum` (bütün adımlar) ya da `--kuru` (yalnız bekleyen) planını SQL
/// yürütmeden yazar.
fn goc_planini_yaz(plan: dil::postgresql::GocPlani, durum: bool) -> ExitCode {
    println!(
        "Migration planı: {} uygulanmış, {} bekleyen; SQL uygulanmadı.",
        plan.uygulanmis, plan.bekleyen
    );
    for adim in plan.adimlar {
        if durum || !adim.uygulanmis {
            println!(
                "{}\t{}\t{}\t{}",
                adim.surum,
                if adim.uygulanmis {
                    "uygulanmış"
                } else {
                    "bekleyen"
                },
                adim.ad,
                adim.sha256
            );
        }
    }
    ileri_kayitlari_yaz(&plan.ileri, durum);
    ExitCode::SUCCESS
}

/// K-407: tolere edilen ileri kayıtlar özet satırı ve (istenirse) sürüm
/// başına `ileri` durumlu satırla yazılır; boşsa çıktı değişmez.
fn ileri_kayitlari_yaz(ileri: &[dil::postgresql::GocAdimi], satirlar: bool) {
    if ileri.is_empty() {
        return;
    }
    println!(
        "İleri kayıt: {} kayıt proje ağacındaki en yüksek sürümden yeni; SQL uygulanmadı, kayıtlar korunuyor.",
        ileri.len()
    );
    if satirlar {
        for adim in ileri {
            println!("{}\tileri\t{}\t{}", adim.surum, adim.ad, adim.sha256);
        }
    }
}

fn io_izi_komutu(argumanlar: &[String]) -> ExitCode {
    let (eylem, iz_yolu, kaynak_yolu) =
        match (argumanlar.get(1), argumanlar.get(2), argumanlar.get(3)) {
            (Some(eylem), Some(iz_yolu), Some(kaynak_yolu)) => {
                (eylem.as_str(), iz_yolu, kaynak_yolu)
            }
            _ => {
                eprintln!(
                    "Kullanım: dil iz kaydet <iz-dosyası> <dosya|proje> [program argümanları]"
                );
                eprintln!("          dil iz oynat <iz-dosyası> <dosya|proje>");
                return ExitCode::from(2);
            }
        };
    if !matches!(eylem, "kaydet" | "oynat") {
        eprintln!("İz eylemi `kaydet` veya `oynat` olmalı.");
        return ExitCode::from(2);
    }
    if eylem == "oynat" && argumanlar.len() > 4 {
        eprintln!("Replay program argümanlarını izden alır; `oynat` sonuna argüman eklenemez.");
        return ExitCode::from(2);
    }
    let girdi = match girdiyi_oku(std::path::Path::new(kaynak_yolu)) {
        Ok(girdi) => girdi,
        Err(hata) => {
            hata.yazdir(false);
            return hata.cikis_kodu();
        }
    };
    let iz_yolu = std::path::Path::new(iz_yolu);

    if eylem == "kaydet" {
        if std::fs::canonicalize(iz_yolu)
            .ok()
            .as_deref()
            .is_some_and(|iz| iz == std::path::Path::new(&girdi.koken))
        {
            eprintln!("IO izi kaynak program dosyasının üzerine yazılamaz.");
            return ExitCode::from(2);
        }
        eprintln!(
            "UYARI: IO izi program girdisi, dosya/ağ içeriği ve belirteç taşıyabilir; özel artefakt olarak sakla."
        );
        if let Err(hata) = dns_hazirla(&girdi).and_then(|()| dkim_hazirla(&girdi)) {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
        let program_argumanlari = argumanlar[4..].to_vec();
        let politika = girdi.politikasi();
        let taban = girdi.gercek_io(WebModu::Kapali, program_argumanlari, politika.clone());
        let guvenilir_betikler = taban.guvenilir_betikler.clone();
        let korumali = dil::yorumlayici::PolitikaliIo::politikali(taban, politika.clone());
        let mut io = dil::yorumlayici::IzKaydedenIo::yeni(korumali);
        let cikis = calistir_io_ile(&girdi, &politika, &mut io, Some(&guvenilir_betikler));
        let olay_sayisi = io.olay_sayisi();
        let iz = match io.iz_metni() {
            Ok(iz) => iz,
            Err(hata) => {
                eprintln!("IO izi yazılamadı: {}", hata);
                return ExitCode::FAILURE;
            }
        };
        if let Err(hata) = dil::kalici_dosya::atomik_ozel_yaz(iz_yolu, iz.as_bytes()) {
            eprintln!(
                "IO izi \"{}\" dosyasına yazılamadı: {}",
                iz_yolu.display(),
                hata
            );
            return ExitCode::FAILURE;
        }
        eprintln!(
            "IO izi kaydedildi: {} olay · {}",
            olay_sayisi,
            iz_yolu.display()
        );
        return cikis;
    }

    let boyut = match std::fs::metadata(iz_yolu) {
        Ok(metadata) => metadata.len(),
        Err(hata) => {
            eprintln!("IO izi \"{}\" okunamadı: {}", iz_yolu.display(), hata);
            return ExitCode::FAILURE;
        }
    };
    if boyut > dil::yorumlayici::AZAMI_IO_IZ_BAYTI as u64 {
        eprintln!(
            "IO izi {} MiB sınırını aşıyor.",
            dil::yorumlayici::AZAMI_IO_IZ_BAYTI / 1024 / 1024
        );
        return ExitCode::FAILURE;
    }
    let iz = match std::fs::read_to_string(iz_yolu) {
        Ok(iz) => iz,
        Err(hata) => {
            eprintln!("IO izi \"{}\" okunamadı: {}", iz_yolu.display(), hata);
            return ExitCode::FAILURE;
        }
    };
    let mut io = match dil::yorumlayici::IzYenidenOynatici::yeni(&iz) {
        Ok(io) => io,
        Err(hata) => {
            eprintln!("IO izi geçersiz: {}", hata);
            return ExitCode::FAILURE;
        }
    };
    // Oynatma gerçek ağa çıkmaz; kayıt anındaki tek dosya profiliyle aynı kalır.
    let cikis = calistir_io_ile(&girdi, &girdi.yan_etkisiz_politika(), &mut io, None);
    let cikti = std::mem::take(&mut io.cikti);
    if let Err(hata) = io.bitir() {
        eprintln!("IO replay uyuşmazlığı: {}", hata);
        return ExitCode::FAILURE;
    }
    for satir in cikti {
        println!("{}", satir);
    }
    cikis
}

fn morfoloji_komutu(argumanlar: &[String]) -> ExitCode {
    if argumanlar.len() > 2 {
        eprintln!("Kullanım: dil morfoloji [kelime|--uyumluluk]");
        return ExitCode::from(2);
    }
    let Some(kelime) = argumanlar.get(1) else {
        print!("{}", dil::morfoloji::profil_dokumu());
        return ExitCode::SUCCESS;
    };
    if kelime == "--uyumluluk" {
        print!("{}", dil::morfoloji::profil_uyumluluk_kaydi());
        return ExitCode::SUCCESS;
    }
    let cozumler = dil::morfoloji::cozumleri_bul(kelime);
    println!(
        "{} — morfoloji {}",
        kelime,
        dil::morfoloji::MORFOLOJI_PROFILI
    );
    if cozumler.is_empty() {
        println!("Ekli kök çözümü yok.");
    } else {
        for cozum in cozumler {
            let ekler = cozum
                .ekler
                .iter()
                .map(|ek| ek.adi())
                .collect::<Vec<_>>()
                .join(" + ");
            println!("- {} + {}", cozum.kok, ekler);
        }
    }
    ExitCode::SUCCESS
}

fn parola_ozeti_komutu(argumanlar: &[String]) -> ExitCode {
    let parola = match argumanlar.get(1).map(String::as_str) {
        None => {
            let ilk = match rpassword::prompt_password("Parola: ") {
                Ok(parola) => parola,
                Err(hata) => {
                    eprintln!("Parola okunamadı: {}", hata);
                    return ExitCode::FAILURE;
                }
            };
            let ikinci = match rpassword::prompt_password("Parola (yeniden): ") {
                Ok(parola) => parola,
                Err(hata) => {
                    eprintln!("Parola doğrulaması okunamadı: {}", hata);
                    return ExitCode::FAILURE;
                }
            };
            if ilk != ikinci {
                eprintln!("Parolalar eşleşmiyor.");
                return ExitCode::from(2);
            }
            ilk
        }
        Some("--stdin") if argumanlar.len() == 2 => {
            use std::io::Read;
            let mut girdi = String::new();
            let azami = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.dosya_okuma_bayti();
            if let Err(hata) = std::io::stdin()
                .take(azami.saturating_add(1) as u64)
                .read_to_string(&mut girdi)
            {
                eprintln!("Parola stdin'den okunamadı: {}", hata);
                return ExitCode::FAILURE;
            }
            if girdi.len() > azami {
                eprintln!(
                    "Parola stdin girdisi {} MiB sınırını aşıyor.",
                    azami / 1024 / 1024
                );
                return ExitCode::from(2);
            }
            girdi.trim_end_matches(['\r', '\n']).to_string()
        }
        _ => {
            eprintln!("Kullanım: dil parola-özeti [--stdin]");
            return ExitCode::from(2);
        }
    };
    if parola.is_empty() {
        eprintln!("Boş parola için özet üretilmez.");
        return ExitCode::from(2);
    }
    match dil::guvenlik::parola_ozeti_uret(&parola) {
        Ok(ozet) => {
            println!("{}", ozet);
            ExitCode::SUCCESS
        }
        Err(hata) => {
            eprintln!("{}", hata);
            ExitCode::FAILURE
        }
    }
}

/// Hata kataloğu ikiliye gömülüdür: çevrimdışı sınıfta da `dil hata T001` çalışır.
const HATA_KATALOGU: &str = include_str!("../../docs/hata-katalogu.md");

fn hata_komutu(argumanlar: &[String]) -> ExitCode {
    let kod = match argumanlar.get(1) {
        Some(kod) => kod.to_uppercase(),
        None => {
            eprintln!("Bir hata kodu belirtmelisin. Örnek: dil hata T001");
            return ExitCode::from(2);
        }
    };
    let onek = format!("| {} ", kod);
    for satir in HATA_KATALOGU.lines() {
        if satir.starts_with(&onek) {
            let hucreler: Vec<&str> = satir.split('|').map(str::trim).collect();
            // Biçim: | kod | ne oldu | çözüm |
            if hucreler.len() >= 4 {
                println!("HATA {}", kod);
                println!("\nNe oldu:\n{}", hucreler[2]);
                if hucreler[3] != "—" && !hucreler[3].is_empty() {
                    println!("\nÇözüm:\n{}", hucreler[3]);
                }
                return ExitCode::SUCCESS;
            }
        }
    }
    eprintln!(
        "\"{}\" katalogda bulunamadı. Tam katalog: docs/hata-katalogu.md",
        kod
    );
    ExitCode::FAILURE
}

/// Birim belgesi (RFC-0014 §8.2): işlem başlıkları + test sayısı.
/// Önce gömülü kitaplığa, yoksa çalışma klasöründeki dosyaya bakar.
fn belge_komutu(argumanlar: &[String]) -> ExitCode {
    let Some(ad) = argumanlar.get(1) else {
        eprintln!(
            "Bir birim adı belirtmelisin. Gömülü birimler: {}",
            dil::gomulu_birim_adlari().join(", ")
        );
        return ExitCode::from(2);
    };
    let (kaynak, koken) = match dil::gomulu_birim(ad) {
        Some(kaynak) => (kaynak.to_string(), "gömülü kitaplık"),
        None => match dil::kaynak_sinirlari::kaynak_dosyasi_oku(std::path::Path::new(&format!(
            "{}.dil",
            ad
        ))) {
            Ok(kaynak) => (kaynak, "bu klasör"),
            Err(_) => {
                eprintln!(
                    "\"{}\" birimi bulunamadı. Gömülü birimler: {}",
                    ad,
                    dil::gomulu_birim_adlari().join(", ")
                );
                return ExitCode::FAILURE;
            }
        },
    };
    println!("birim: {} ({})", ad, koken);
    print!("{}", dil::birim_ozeti(&kaynak));
    if koken == "gömülü kitaplık" {
        println!("Kaynağı oku: kitaplik/{}.dil — zee'yle yazılmıştır.", ad);
    }
    ExitCode::SUCCESS
}

fn yeni_komutu(argumanlar: &[String]) -> ExitCode {
    let ad = match argumanlar.get(1) {
        Some(ad) if !ad.is_empty() && !ad.contains(['/', '\\', '.']) => ad,
        _ => {
            eprintln!("Geçerli bir proje adı belirtmelisin. Örnek: dil yeni uzay-oyunum");
            return ExitCode::from(2);
        }
    };
    let klasor = std::path::Path::new(ad);
    if klasor.exists() {
        eprintln!("\"{}\" zaten var; üzerine yazılmadı.", ad);
        return ExitCode::FAILURE;
    }
    let program = format!(
        "# {} — ilk programın!\n# Çalıştır: dil çalıştır .\n# Testleri koş: dil dene .\n\n\"Merhaba! Bu {} projesi.\" yaz\n\n\"Adın ne?\" diye sor\n\"Hoş geldin \" ile yanıt yaz\n\ntest \"karşılama hazır\"\n    selam \"Hoş geldin\" olsun\n    selam \"Hoş geldin\" e eşit olmalı\n",
        ad, ad
    );
    let bildirim = format!(
        "# zee proje bildirimi — bu dosya da geçerli zee sözdizimidir.\n\nproje \"{}\" olsun\nsürüm \"0.1.0\" olsun\nmorfoloji \"{}\" olsun\ngiriş \"program.dil\" olsun\nyetkinlikler boş liste olsun\nağ_hedefleri boş liste olsun\nyerel_bağımlılıklar boş liste olsun\n",
        ad,
        dil::morfoloji::MORFOLOJI_PROFILI,
    );
    let beni_oku = format!(
        "# {}\n\nTürkçe programlama diliyle yazılmış bir proje. `proje.dil` giriş dosyasını, sürümü, morfoloji profilini, dış dünya yetkinliklerini ve yerel bağımlılıkları tanımlar; `proje.kilit` bağımlılık kararını sabitler. Ağ erişimi gerekiyorsa hem `ağ` yetkinliğini hem tam şema+host+port `ağ_hedefleri` listesini açıkça bildir.\n\n```bash\ndil çalıştır .\n```\n\n```bash\ndil dene .\n```\n\nDenetim: `dil denetle .` · Bütün projeyi biçimle: `dil biçimle .` · Bağımlılıkları sabitle: `dil kilitle .` · Hata açıklama: `dil hata <kod>`\n",
        ad
    );
    let git_yoksay =
        ".zee/\n.zee-yazma-kilidi\n*.zee-gecici-*\n*.zee-anahtar\n*.zee-io-izi\nhedef/\n";
    let sonuc = std::fs::create_dir(klasor)
        .and_then(|_| std::fs::write(klasor.join("program.dil"), program))
        .and_then(|_| std::fs::write(klasor.join("proje.dil"), bildirim))
        .and_then(|_| std::fs::write(klasor.join("BENIOKU.md"), beni_oku))
        .and_then(|_| std::fs::write(klasor.join(".gitignore"), git_yoksay));
    match sonuc {
        Ok(()) => match dil::paket::ProjeGrafigi::cozumle(klasor)
            .map_err(|hata| hata.tani.mesaj)
            .and_then(|grafik| grafik.kilidi_yaz())
        {
            Ok(()) => {
                println!("Oluşturuldu: {}/", ad);
                println!("Başlamak için: dil çalıştır {}", ad);
                ExitCode::SUCCESS
            }
            Err(hata) => {
                eprintln!("Proje kilidi oluşturulamadı: {}", hata);
                ExitCode::FAILURE
            }
        },
        Err(hata) => {
            eprintln!("Proje oluşturulamadı: {}", hata);
            ExitCode::FAILURE
        }
    }
}

fn denetle_yolu(argumanlar: &[String]) -> ExitCode {
    let json = argumanlar.iter().any(|a| a == "--json");
    let lint = argumanlar.iter().any(|a| a == "--lint");
    let _kokenler = dil::agac::kaynak_kokenlerini_izle(lint);
    let yol = match argumanlar.iter().skip(1).find(|a| !a.starts_with("--")) {
        Some(yol) => yol,
        None => {
            eprintln!("Bir .dil dosyası belirtmelisin. Örnek: dil denetle merhaba.dil");
            return ExitCode::from(2);
        }
    };
    let girdi = match girdiyi_oku(std::path::Path::new(yol)) {
        Ok(girdi) => girdi,
        Err(hata) => {
            hata.yazdir(json);
            return hata.cikis_kodu();
        }
    };
    let mut yukleyici = |istek: dil::BirimIstegi<'_>| girdi.birim_yukle(istek);
    // Denetim TÜM tanıları toplar (RFC-0010 §3.1) — çalıştır ilk hatada durur.
    let mut tanilar =
        dil::kaynagi_tanilari_kokenlerle(&girdi.kaynak, Some(&girdi.koken), &mut yukleyici);
    let mut uyarilar = Vec::new();
    if tanilar.is_empty() {
        let mut yukleyici = |istek: dil::BirimIstegi<'_>| girdi.birim_yukle(istek);
        if let Ok(program) =
            dil::kaynagi_fazli_derle_kokenlerle(&girdi.kaynak, Some(&girdi.koken), &mut yukleyici)
        {
            if let Err(tani) =
                dil::cozumleyici::yetkinlikleri_denetle(program.program(), &girdi.politikasi())
                    .and_then(|()| girdi.kimlik_cozuculerini_denetle(program.program()))
            {
                tanilar.push(tani);
            } else if lint {
                uyarilar = program.hir().uyarilari(Some(&girdi.koken));
            }
        }
    }
    if tanilar.is_empty() {
        if json {
            if lint {
                let govde: Vec<String> = uyarilar.iter().map(|t| t.json()).collect();
                println!(
                    "{{\"durum\":\"temiz\",\"tanilar\":[],\"uyarilar\":[{}]}}",
                    govde.join(",")
                );
            } else {
                println!("{{\"durum\":\"temiz\",\"tanilar\":[]}}");
            }
        } else {
            println!("Denetim temiz: sözdizimi ve türler geçerli.");
            for uyari in &uyarilar {
                eprint!(
                    "{}",
                    tani_raporu(uyari, &girdi.kaynak).replacen("HATA ", "UYARI ", 1)
                );
            }
        }
        ExitCode::SUCCESS
    } else {
        if json {
            let govde: Vec<String> = tanilar.iter().map(|t| t.json()).collect();
            println!("{{\"durum\":\"hata\",\"tanilar\":[{}]}}", govde.join(","));
        } else {
            for tani in &tanilar {
                eprint!("{}", tani_raporu(tani, &girdi.kaynak));
                eprintln!();
            }
            eprintln!("{} tanı bulundu.", tanilar.len());
        }
        ExitCode::FAILURE
    }
}

fn bicimle_komutu(argumanlar: &[String]) -> ExitCode {
    let mut yol = None;
    let mut denetle = false;
    for arguman in argumanlar.iter().skip(1) {
        if arguman == "--denetle" {
            denetle = true;
        } else if yol.is_none() {
            yol = Some(std::path::Path::new(arguman));
        } else {
            eprintln!("Biçimleme tek dosya veya proje ister. Kullanım: dil biçimle [--denetle] <dosya|proje>");
            return ExitCode::from(2);
        }
    }
    let Some(yol) = yol else {
        eprintln!(
            "Bir .dil dosyası veya proje klasörü belirtmelisin. Örnek: dil biçimle --denetle ."
        );
        return ExitCode::from(2);
    };

    if yol.is_dir() {
        return projeyi_bicimle(yol, denetle);
    }
    bir_dosyayi_bicimle(yol, denetle)
}

fn anahtar_komutu(argumanlar: &[String]) -> ExitCode {
    if argumanlar.len() != 3 || !matches!(argumanlar[1].as_str(), "üret" | "uret") {
        eprintln!("Kullanım: dil anahtar üret <dosya>");
        return ExitCode::from(2);
    }
    let yol = std::path::Path::new(&argumanlar[2]);
    match dil::artefakt_dogrulama::anahtar_uret(yol) {
        Ok(kimlik) => {
            println!("Yayıncı anahtarı üretildi: {}", yol.display());
            println!("Açık anahtar kimliği: {}", kimlik);
            println!("Özel anahtarı paylaşma; güvenli bir yedeğini ayrı yerde sakla.");
            ExitCode::SUCCESS
        }
        Err(hata) => {
            eprintln!("P012: Anahtar üretilemedi: {}", hata);
            ExitCode::FAILURE
        }
    }
}

fn paketle_komutu(argumanlar: &[String]) -> ExitCode {
    let mut proje: Option<&str> = None;
    let mut anahtar: Option<&str> = None;
    let mut cikti: Option<&str> = None;
    let mut i = 1;
    while i < argumanlar.len() {
        match argumanlar[i].as_str() {
            "--anahtar" => {
                let Some(deger) = argumanlar.get(i + 1) else {
                    eprintln!("--anahtar ardından özel anahtar dosyası ister.");
                    return ExitCode::from(2);
                };
                if anahtar.replace(deger).is_some() {
                    eprintln!("--anahtar birden çok kez verilemez.");
                    return ExitCode::from(2);
                }
                i += 2;
            }
            "--çıktı" | "--cikti" => {
                let Some(deger) = argumanlar.get(i + 1) else {
                    eprintln!("--çıktı ardından klasör ister.");
                    return ExitCode::from(2);
                };
                if cikti.replace(deger).is_some() {
                    eprintln!("--çıktı birden çok kez verilemez.");
                    return ExitCode::from(2);
                }
                i += 2;
            }
            bilinmeyen if bilinmeyen.starts_with('-') => {
                eprintln!("Bilinmeyen paketle seçeneği: {}", bilinmeyen);
                return ExitCode::from(2);
            }
            yol => {
                if proje.replace(yol).is_some() {
                    eprintln!("Kullanım: dil paketle [proje] --anahtar <dosya> [--çıktı <klasör>]");
                    return ExitCode::from(2);
                }
                i += 1;
            }
        }
    }
    let Some(anahtar) = anahtar else {
        eprintln!("Paket imzası için --anahtar <dosya> gerekli.");
        return ExitCode::from(2);
    };
    let proje = std::path::Path::new(proje.unwrap_or("."));
    let varsayilan_cikti = proje.join("hedef").join("paket");
    let cikti = cikti
        .map(std::path::PathBuf::from)
        .unwrap_or(varsayilan_cikti);
    match dil::yayin::paketle(proje, std::path::Path::new(anahtar), &cikti) {
        Ok(uretim) => {
            println!("Paketlendi: {}", uretim.paket.display());
            println!("SHA-256: {}", uretim.paket_ozeti);
            println!("SBOM: {}", uretim.sbom.display());
            println!("Provenance: {}", uretim.provenance.display());
            println!("İmzalı yayın: {}", uretim.yayin.display());
            println!("Yayıncı: {}", uretim.yayinci_anahtar_kimligi);
            ExitCode::SUCCESS
        }
        Err(hata) => {
            eprintln!("P012: Paketlenemedi: {}", hata);
            ExitCode::FAILURE
        }
    }
}

fn ekle_komutu(argumanlar: &[String]) -> ExitCode {
    let Some(paket_yolu) = argumanlar.get(1) else {
        eprintln!("Bir yerel yol veya exact paket belirtmelisin. Örnek: dil ekle hesap@1.2.3");
        return ExitCode::from(2);
    };
    if paket_yolu.contains('@') && !std::path::Path::new(paket_yolu).exists() {
        return dil_registry::uzak_ekle_komutu(argumanlar);
    }
    if argumanlar.len() > 3 {
        eprintln!("Kullanım: dil ekle <yerel-yol> [proje]");
        return ExitCode::from(2);
    }
    let proje_yolu = std::path::Path::new(argumanlar.get(2).map_or(".", String::as_str));
    let proje_koku = match std::fs::canonicalize(proje_yolu) {
        Ok(yol) if yol.is_dir() => yol,
        Ok(_) => {
            eprintln!("\"{}\" bir proje klasörü değil.", proje_yolu.display());
            return ExitCode::from(2);
        }
        Err(hata) => {
            eprintln!(
                "\"{}\" proje klasörü çözülemedi: {}",
                proje_yolu.display(),
                hata
            );
            return ExitCode::from(2);
        }
    };
    let paket_koku = match std::fs::canonicalize(paket_yolu) {
        Ok(yol) if yol.is_dir() => yol,
        Ok(_) => {
            eprintln!("\"{}\" bir paket klasörü değil.", paket_yolu);
            return ExitCode::from(2);
        }
        Err(hata) => {
            eprintln!("\"{}\" yerel paketi çözülemedi: {}", paket_yolu, hata);
            return ExitCode::from(2);
        }
    };

    let bildirim_yolu = proje_koku.join("proje.dil");
    let eski_kaynak = match dil::kaynak_sinirlari::kaynak_dosyasi_oku(&bildirim_yolu) {
        Ok(kaynak) => kaynak,
        Err(hata) => {
            eprintln!("\"{}\" okunamadı: {}", bildirim_yolu.display(), hata);
            return ExitCode::from(2);
        }
    };
    let bildirim = match dil::proje::bildirimi_oku(&eski_kaynak) {
        Ok(bildirim) => bildirim,
        Err(tani) => {
            GirdiHatasi::Tani {
                tani: Box::new(tani),
                kaynak: eski_kaynak,
                yol: bildirim_yolu,
            }
            .yazdir(false);
            return ExitCode::FAILURE;
        }
    };

    if proje_koku == paket_koku {
        let tani = dil::tani::Tani::yeni(
            "P007",
            "Bir proje kendisini yerel bağımlılık olarak ekleyemez.".into(),
            1,
            1,
            1,
        )
        .onerili("Paylaşılacak kodu ayrı bir zee projesine taşı.".into());
        eprint!("{}", tani_raporu(&tani, &eski_kaynak));
        return ExitCode::FAILURE;
    }

    let zaten_var = bildirim.yerel_bagimliliklar.iter().any(|yol| {
        std::fs::canonicalize(proje_koku.join(yol))
            .map(|kanonik| kanonik == paket_koku)
            .unwrap_or(false)
    });
    if zaten_var {
        let grafik = match dil::paket::ProjeGrafigi::cozumle(&proje_koku) {
            Ok(grafik) => grafik,
            Err(hata) => {
                GirdiHatasi::from(hata).yazdir(false);
                return ExitCode::FAILURE;
            }
        };
        return match grafik.kilidi_yaz() {
            Ok(()) => {
                println!(
                    "Paket zaten ekli; kilit yenilendi: {}",
                    paket_koku.display()
                );
                ExitCode::SUCCESS
            }
            Err(hata) => {
                eprintln!("{}", hata);
                ExitCode::from(2)
            }
        };
    }

    let goreli = dil::paket::goreli_yerel_yol(&proje_koku, &paket_koku);
    let mut yollar = bildirim.yerel_bagimliliklar;
    yollar.push(goreli.clone());
    let yeni_kaynak = match dil::proje::yerel_bagimliliklari_guncelle(&eski_kaynak, &yollar) {
        Ok(kaynak) => kaynak,
        Err(tani) => {
            eprint!("{}", tani_raporu(&tani, &eski_kaynak));
            return ExitCode::FAILURE;
        }
    };

    // Yeni grafik diske dokunmadan çözülür. Döngü, ad çakışması, bozuk paket
    // ya da güvensiz giriş varsa mevcut bildirim ve kilit aynen kalır.
    let grafik = match dil::paket::ProjeGrafigi::cozumle_bildirimle(&proje_koku, &yeni_kaynak) {
        Ok(grafik) => grafik,
        Err(hata) => {
            GirdiHatasi::from(hata).yazdir(false);
            return ExitCode::FAILURE;
        }
    };
    if let Err(hata) = proje_dosyalarini_guncelle(
        &proje_koku,
        &bildirim_yolu,
        &eski_kaynak,
        &yeni_kaynak,
        &grafik,
    ) {
        eprintln!("{}", hata);
        return ExitCode::from(2);
    }

    let paket_bildirimi = dil::kaynak_sinirlari::kaynak_dosyasi_oku(&paket_koku.join("proje.dil"))
        .ok()
        .and_then(|kaynak| dil::proje::bildirimi_oku(&kaynak).ok());
    match paket_bildirimi {
        Some(paket) => println!(
            "Eklendi: {} {} ({}) — proje.kilit güncellendi.",
            paket.ad, paket.surum, goreli
        ),
        None => println!("Eklendi: {} — proje.kilit güncellendi.", goreli),
    }
    ExitCode::SUCCESS
}

fn cikar_komutu(argumanlar: &[String]) -> ExitCode {
    let Some(paket_adi) = argumanlar.get(1) else {
        eprintln!("Kaldırılacak paket adını belirtmelisin. Örnek: dil çıkar hesap");
        return ExitCode::from(2);
    };
    if argumanlar.len() > 3 {
        eprintln!("Kullanım: dil çıkar <paket> [proje]");
        return ExitCode::from(2);
    }
    if let Some(kod) = dil_registry::uzak_cikar_komutu(argumanlar) {
        return kod;
    }
    let proje_yolu = std::path::Path::new(argumanlar.get(2).map_or(".", String::as_str));
    let proje_koku = match std::fs::canonicalize(proje_yolu) {
        Ok(yol) if yol.is_dir() => yol,
        Ok(_) => {
            eprintln!("\"{}\" bir proje klasörü değil.", proje_yolu.display());
            return ExitCode::from(2);
        }
        Err(hata) => {
            eprintln!(
                "\"{}\" proje klasörü çözülemedi: {}",
                proje_yolu.display(),
                hata
            );
            return ExitCode::from(2);
        }
    };
    let bildirim_yolu = proje_koku.join("proje.dil");
    let eski_kaynak = match dil::kaynak_sinirlari::kaynak_dosyasi_oku(&bildirim_yolu) {
        Ok(kaynak) => kaynak,
        Err(hata) => {
            eprintln!("\"{}\" okunamadı: {}", bildirim_yolu.display(), hata);
            return ExitCode::from(2);
        }
    };
    let bildirim = match dil::proje::bildirimi_oku(&eski_kaynak) {
        Ok(bildirim) => bildirim,
        Err(tani) => {
            eprint!("{}", tani_raporu(&tani, &eski_kaynak));
            return ExitCode::FAILURE;
        }
    };
    let grafik = match dil::paket::ProjeGrafigi::cozumle(&proje_koku) {
        Ok(grafik) => grafik,
        Err(hata) => {
            GirdiHatasi::from(hata).yazdir(false);
            return ExitCode::FAILURE;
        }
    };
    let Some(hedef_kok) = grafik
        .dogrudan_paket_koku(paket_adi)
        .map(std::path::Path::to_path_buf)
    else {
        eprintln!(
            "\"{}\" doğrudan yerel bağımlılıklar arasında yok.",
            paket_adi
        );
        return ExitCode::FAILURE;
    };
    if let Err(hata) = grafik.kaldirmayi_dogrula(paket_adi) {
        GirdiHatasi::from(hata).yazdir(false);
        return ExitCode::FAILURE;
    }

    let yollar = bildirim
        .yerel_bagimliliklar
        .into_iter()
        .filter(|yol| {
            std::fs::canonicalize(proje_koku.join(yol))
                .map(|kanonik| kanonik != hedef_kok)
                .unwrap_or(true)
        })
        .collect::<Vec<_>>();
    let yeni_kaynak = match dil::proje::yerel_bagimliliklari_guncelle(&eski_kaynak, &yollar) {
        Ok(kaynak) => kaynak,
        Err(tani) => {
            eprint!("{}", tani_raporu(&tani, &eski_kaynak));
            return ExitCode::FAILURE;
        }
    };
    let yeni_grafik = match dil::paket::ProjeGrafigi::cozumle_bildirimle(&proje_koku, &yeni_kaynak)
    {
        Ok(grafik) => grafik,
        Err(hata) => {
            GirdiHatasi::from(hata).yazdir(false);
            return ExitCode::FAILURE;
        }
    };
    if let Err(hata) = proje_dosyalarini_guncelle(
        &proje_koku,
        &bildirim_yolu,
        &eski_kaynak,
        &yeni_kaynak,
        &yeni_grafik,
    ) {
        eprintln!("{}", hata);
        return ExitCode::from(2);
    }
    println!("Çıkarıldı: {} — proje.kilit güncellendi.", paket_adi);
    ExitCode::SUCCESS
}

fn proje_dosyalarini_guncelle(
    _proje_koku: &std::path::Path,
    _bildirim_yolu: &std::path::Path,
    eski_kaynak: &str,
    yeni_kaynak: &str,
    grafik: &dil::paket::ProjeGrafigi,
) -> Result<(), String> {
    grafik.bildirim_ve_kilidi_yaz(eski_kaynak, yeni_kaynak)
}

fn bir_dosyayi_bicimle(yol: &std::path::Path, denetle: bool) -> ExitCode {
    let kaynak = match dil::kaynak_sinirlari::kaynak_dosyasi_oku(yol) {
        Ok(kaynak) => kaynak,
        Err(hata) => {
            eprintln!("\"{}\" dosyası okunamadı: {}", yol.display(), hata);
            return ExitCode::from(2);
        }
    };
    match dil::bicimleyici::bicimle(&kaynak) {
        Ok(bicimli) if bicimli == kaynak => {
            println!("Zaten biçimli: {}", yol.display());
            ExitCode::SUCCESS
        }
        Ok(_) if denetle => {
            eprintln!("Biçim farkı: {}", yol.display());
            ExitCode::FAILURE
        }
        Ok(bicimli) => match dil::kalici_dosya::atomik_yaz(yol, bicimli.as_bytes()) {
            Ok(()) => {
                println!("Biçimlendi: {}", yol.display());
                ExitCode::SUCCESS
            }
            Err(hata) => {
                eprintln!("\"{}\" dosyasına yazılamadı: {}", yol.display(), hata);
                ExitCode::from(2)
            }
        },
        Err(tani) => {
            eprint!("{}", tani_raporu(&tani, &kaynak));
            ExitCode::FAILURE
        }
    }
}

/// Projedeki bütün .dil kaynaklarını önce bellekte biçimler; tek bir kaynak
/// hatalıysa hiçbir dosyaya dokunmaz. Yazma sırası yol sırasıdır (K-077).
/// K-229 denetleme kipi aynı sıralı taramayı yazı açmadan tamamlar.
fn projeyi_bicimle(kok: &std::path::Path, denetle: bool) -> ExitCode {
    if let Err(hata) = girdiyi_oku(kok) {
        hata.yazdir(false);
        return hata.cikis_kodu();
    }
    let mut yollar = Vec::new();
    if let Err(hata) = dil_dosyalarini_topla(kok, &mut yollar) {
        eprintln!("Proje kaynakları listelenemedi: {}", hata);
        return ExitCode::from(2);
    }
    yollar.sort();

    let mut hazir = Vec::new();
    for yol in &yollar {
        let kaynak = match dil::kaynak_sinirlari::kaynak_dosyasi_oku(yol) {
            Ok(kaynak) => kaynak,
            Err(hata) => {
                eprintln!("\"{}\" dosyası okunamadı: {}", yol.display(), hata);
                return ExitCode::from(2);
            }
        };
        match dil::bicimleyici::bicimle(&kaynak) {
            Ok(bicimli) => hazir.push((yol, kaynak, bicimli)),
            Err(tani) => {
                eprintln!("Biçimlenemedi: {}", yol.display());
                eprint!("{}", tani_raporu(&tani, &kaynak));
                return ExitCode::FAILURE;
            }
        }
    }

    if denetle {
        let mut fark = 0usize;
        for (yol, kaynak, bicimli) in &hazir {
            if kaynak != bicimli {
                eprintln!("Biçim farkı: {}", yol.display());
                fark += 1;
            }
        }
        println!(
            "{} kaynak denetlendi; {} dosyada biçim farkı.",
            yollar.len(),
            fark
        );
        return if fark == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    let mut degisen = 0usize;
    for (yol, kaynak, bicimli) in hazir {
        if kaynak != bicimli {
            if let Err(hata) = dil::kalici_dosya::atomik_yaz(yol, bicimli.as_bytes()) {
                eprintln!("\"{}\" dosyasına yazılamadı: {}", yol.display(), hata);
                return ExitCode::from(2);
            }
            degisen += 1;
        }
    }
    println!(
        "{} kaynak denetlendi; {} dosya biçimlendi.",
        yollar.len(),
        degisen
    );
    ExitCode::SUCCESS
}

fn dil_dosyalarini_topla(
    klasor: &std::path::Path,
    sonuc: &mut Vec<std::path::PathBuf>,
) -> std::io::Result<()> {
    let mut girdiler: Vec<std::fs::DirEntry> =
        std::fs::read_dir(klasor)?.collect::<Result<_, _>>()?;
    girdiler.sort_by_key(|girdi| girdi.file_name());
    for girdi in girdiler {
        let tur = girdi.file_type()?;
        if tur.is_symlink() {
            continue;
        }
        let yol = girdi.path();
        if tur.is_dir() {
            let ad = girdi.file_name();
            let ad = ad.to_string_lossy();
            if ad.starts_with('.') || matches!(ad.as_ref(), "target" | "hedef") {
                continue;
            }
            dil_dosyalarini_topla(&yol, sonuc)?;
        } else if tur.is_file() && yol.extension().and_then(|uzanti| uzanti.to_str()) == Some("dil")
        {
            sonuc.push(yol);
        }
    }
    Ok(())
}

fn dosya_ile_kapsam<F>(
    argumanlar: &[String],
    kapsam: Option<dil_kapsam::Rapor>,
    komut: F,
) -> ExitCode
where
    F: FnOnce(&KaynakGirdisi) -> ExitCode,
{
    match argumanlar.get(1) {
        Some(yol) => match girdiyi_oku(std::path::Path::new(yol)) {
            Ok(mut girdi) => {
                girdi.kapsam = kapsam;
                komut(&girdi)
            }
            Err(hata) => {
                hata.yazdir(false);
                hata.cikis_kodu()
            }
        },
        None => {
            eprintln!("Bir .dil dosyası veya proje klasörü belirtmelisin. Örnek: dil çalıştır .");
            ExitCode::from(2)
        }
    }
}

struct KaynakGirdisi {
    /// K-387: tek dosya kipinde açık `--izin ağ` verildi mi.
    ag_izni: bool,
    kapsam: Option<dil_kapsam::Rapor>,
    kaynak: String,
    klasor: std::path::PathBuf,
    koken: String,
    proje: Option<dil::paket::ProjeGrafigi>,
}

impl KaynakGirdisi {
    fn politikasi(&self) -> dil::yetkinlik::YetkinlikPolitikasi {
        match &self.proje {
            Some(proje) => proje.ana_bildirim().yetkinlik_politikasi(),
            None if self.ag_izni => dil::yetkinlik::YetkinlikPolitikasi::gelistirici_agli(),
            None => dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
        }
    }

    /// `dene` ve IO izi oynatma gerçek ağa çıkmaz (toplayan/replay IO); K-387
    /// öncesi tek dosya profilini korur. Proje kipinde manifest aynen geçerlidir.
    fn yan_etkisiz_politika(&self) -> dil::yetkinlik::YetkinlikPolitikasi {
        match &self.proje {
            Some(proje) => proje.ana_bildirim().yetkinlik_politikasi(),
            None => dil::yetkinlik::YetkinlikPolitikasi::gelistirici_agli(),
        }
    }

    /// Proje kipinde DAV kimlik çözücüsü (T067, RFC-0047) ve makine anahtarı
    /// çözücüsü (T070, K-449).
    fn kimlik_cozuculerini_denetle(
        &self,
        program: &dil::agac::Program,
    ) -> Result<(), dil::tani::Tani> {
        match &self.proje {
            Some(proje) => dil::cozumleyici::dav_cozucusunu_denetle(
                program,
                proje.ana_bildirim().dav.kimlik_cozucusu.as_deref(),
            )
            .and_then(|()| {
                dil::cozumleyici::makine_cozucusunu_denetle(
                    program,
                    proje.ana_bildirim().makine_anahtari_cozucusu.as_deref(),
                )
            }),
            None => Ok(()),
        }
    }

    fn dinleyiciler(&self) -> &[dil::proje::DinleyiciBildirimi] {
        self.proje
            .as_ref()
            .map(|proje| proje.ana_bildirim().dinleyiciler.as_slice())
            .unwrap_or(&[])
    }

    fn dosya_siniri_koku(&self) -> &std::path::Path {
        self.proje
            .as_ref()
            .map(dil::paket::ProjeGrafigi::ana_kok)
            .unwrap_or(&self.klasor)
    }

    fn gercek_io(
        &self,
        web_modu: WebModu,
        argumanlar: Vec<String>,
        politika: dil::yetkinlik::YetkinlikPolitikasi,
    ) -> GercekIo {
        let mut io = GercekIo::yeni_argumanlarla(
            &self.klasor,
            self.dosya_siniri_koku(),
            web_modu,
            argumanlar,
            politika,
            self.proje
                .as_ref()
                .and_then(|proje| proje.ana_bildirim().veritabani.clone()),
            self.proje
                .as_ref()
                .and_then(|proje| proje.ana_bildirim().eposta_baglanti_degiskeni.clone()),
            self.proje
                .as_ref()
                .and_then(|proje| proje.ana_bildirim().gizli_anahtar_degiskeni.clone()),
        );
        io.http_gizli_degiskenleri = self
            .proje
            .as_ref()
            .map(|proje| proje.ana_bildirim().http_gizli_degiskenleri.clone())
            .unwrap_or_default();
        io.uygulama_parolasi_anahtarlari = self
            .proje
            .as_ref()
            .map(|proje| proje.ana_bildirim().uygulama_parolasi_anahtarlari.clone())
            .unwrap_or_default();
        if let Some(bildirim) = self.proje.as_ref().map(|p| p.ana_bildirim()) {
            io.makine_kimligi.cozucu = bildirim.makine_anahtari_cozucusu.clone();
            let dav = &bildirim.dav;
            io.dav_kimlik_cozucusu = dav.kimlik_cozucusu.clone();
            io.dav_kokeni = dav
                .koken
                .as_deref()
                .and_then(|koken| AgHedefi::https_origininden(koken).ok());
        }
        io.cok_parcali_yukleme = self
            .proje
            .as_ref()
            .is_some_and(|proje| proje.ana_bildirim().cok_parcali_yukleme);
        io.govde_siniri = self
            .proje
            .as_ref()
            .map(|proje| proje.ana_bildirim().govde_siniri.clone())
            .unwrap_or_default();
        io.dns = self
            .proje
            .as_ref()
            .and_then(|proje| proje.ana_bildirim().dns);
        io.veri_koku_degiskeni = self
            .proje
            .as_ref()
            .and_then(|proje| proje.ana_bildirim().veri_koku_degiskeni.clone());
        // Bildirim `proje` katmanında P019 ile doğrulandı; burada yalnız savunma.
        if let Some(adlar) = self
            .proje
            .as_ref()
            .and_then(|proje| proje.ana_bildirim().eposta_ek_turleri.as_ref())
        {
            io.eposta_ek_izni = dil::eposta::mime::EkIzni::adlardan(adlar).unwrap_or_default();
        }
        if let Some(ayar) = self.oturum_ayari() {
            io.web_guvenligi.oturum_ayarini_belirle(ayar);
        }
        // K-381: adlı dinleyici bildirimi olan projede bağlantı reaktörü.
        // K-397: `ağ_hedefleri` içinde tcp:// hedefi olan projede de (giden).
        #[cfg(unix)]
        if let Some(proje) = self.proje.as_ref() {
            let giden = io
                .politika
                .ag_hedefleri()
                .any(|hedef| hedef.semasi() == dil::yetkinlik::AgSemasi::Tcp);
            if giden || !proje.ana_bildirim().dinleyiciler.is_empty() {
                io.ag_baglanti = Some(ag_baglantisi::Reaktor::yeni(
                    proje.ana_bildirim().baglanti.clone(),
                    io.baslangic,
                    io.kok.clone(),
                ));
            }
        }
        io
    }

    /// K-330: proje bildirimindeki kimlikli oturum ayarı; gerçek runtime ve
    /// hermetik `dil dene` adaptörü aynı değeri kullanır (ADR-158 eki).
    fn oturum_ayari(&self) -> Option<dil::web_guvenligi::OturumAyari> {
        let bildirim = self.proje.as_ref()?.ana_bildirim().web_oturumu?;
        // Bildirim aralığı `proje` katmanında P015 ile denetlendi; burada yalnız savunma.
        dil::web_guvenligi::OturumAyari::yeni(bildirim.omur_saniye, bildirim.kayar).ok()
    }

    fn birim_yukle(&self, istek: dil::BirimIstegi<'_>) -> Result<dil::YuklenenBirim, String> {
        if let Some(proje) = &self.proje {
            return proje.yukle(istek);
        }
        if istek.tur == dil::agac::KullanimTuru::Paket {
            return Err(
                "paket kullanımı için proje.dil taşıyan bir proje klasörü çalıştırılmalı".into(),
            );
        }
        if istek.ad.contains(['/', '\\', '.']) {
            return Err("birim adı yol içeremez".into());
        }
        let isteyen = istek
            .isteyen
            .map(std::path::Path::new)
            .unwrap_or_else(|| std::path::Path::new(&self.koken));
        let klasor = isteyen.parent().unwrap_or(&self.klasor);
        let yol = klasor.join(format!("{}.dil", istek.ad));
        match std::fs::canonicalize(&yol).and_then(|kanonik| {
            dil::kaynak_sinirlari::kaynak_dosyasi_oku(&kanonik).map(|kaynak| (kanonik, kaynak))
        }) {
            Ok((kanonik, kaynak)) => Ok(dil::YuklenenBirim {
                kaynak,
                koken: kanonik.to_string_lossy().into_owned(),
            }),
            Err(hata) => dil::gomulu_birim(istek.ad)
                .map(|kaynak| dil::YuklenenBirim {
                    kaynak: kaynak.to_string(),
                    koken: format!("gömülü:{}", istek.ad),
                })
                .ok_or_else(|| {
                    format!(
                        "{} ({}); gömülü kitaplıkta da yok (var olanlar: {})",
                        hata,
                        yol.display(),
                        dil::gomulu_birim_adlari().join(", ")
                    )
                }),
        }
    }
}

/// Tanıyı raporlar; birim kökenli tanıda alıntı ana kaynaktan değil, okunabilen
/// birim dosyasından alınır (K-164/ADR-072). Gömülü birim ya da okunamayan
/// köken başlıkta adıyla anılır.
fn tani_raporu(tani: &dil::tani::Tani, ana_kaynak: &str) -> String {
    if let Some(koken) = &tani.koken {
        if let Ok(birim_kaynagi) = std::fs::read_to_string(koken) {
            return tani.raporla_birimle(&birim_kaynagi);
        }
    }
    tani.raporla(ana_kaynak)
}

enum GirdiHatasi {
    Mesaj(String),
    Tani {
        tani: Box<dil::tani::Tani>,
        kaynak: String,
        yol: std::path::PathBuf,
    },
}

impl GirdiHatasi {
    fn cikis_kodu(&self) -> ExitCode {
        match self {
            GirdiHatasi::Mesaj(_) => ExitCode::from(2),
            GirdiHatasi::Tani { .. } => ExitCode::FAILURE,
        }
    }

    fn yazdir(&self, json: bool) {
        match self {
            GirdiHatasi::Mesaj(mesaj) => eprintln!("{}", mesaj),
            GirdiHatasi::Tani {
                tani,
                kaynak: _,
                yol: _,
            } if json => {
                println!("{{\"durum\":\"hata\",\"tanilar\":[{}]}}", tani.json());
            }
            GirdiHatasi::Tani { tani, kaynak, yol } => {
                eprintln!("Proje çözülemedi: {}", yol.display());
                eprint!("{}", tani_raporu(tani, kaynak));
            }
        }
    }
}

impl From<dil::paket::ProjeYuklemeHatasi> for GirdiHatasi {
    fn from(hata: dil::paket::ProjeYuklemeHatasi) -> Self {
        GirdiHatasi::Tani {
            tani: hata.tani,
            kaynak: hata.kaynak,
            yol: hata.yol,
        }
    }
}

/// Bir .dil dosyasını ya da `proje.dil` taşıyan proje klasörünü girişe çözer.
/// Proje giriş yolu bildirimde doğrulandığı için proje kökünün dışına çıkamaz.
fn girdiyi_oku(yol: &std::path::Path) -> Result<KaynakGirdisi, GirdiHatasi> {
    if yol.is_dir() {
        let proje = dil::paket::ProjeGrafigi::cozumle(yol).map_err(GirdiHatasi::from)?;
        proje.kilidi_denetle().map_err(GirdiHatasi::from)?;
        let giris = proje.ana_giris().map_err(GirdiHatasi::Mesaj)?;
        let klasor = proje
            .ana_giris_yolu()
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(yol)
            .to_path_buf();
        if ag_izni::verildi() {
            return Err(GirdiHatasi::Mesaj(ag_izni::PROJE_RET.into()));
        }
        Ok(KaynakGirdisi {
            ag_izni: false,
            kapsam: None,
            kaynak: giris.kaynak,
            klasor,
            koken: giris.koken,
            proje: Some(proje),
        })
    } else {
        let kanonik = std::fs::canonicalize(yol).map_err(|hata| {
            GirdiHatasi::Mesaj(format!("\"{}\" dosyası okunamadı: {}", yol.display(), hata))
        })?;
        let kaynak = dil::kaynak_sinirlari::kaynak_dosyasi_oku(&kanonik).map_err(|hata| {
            GirdiHatasi::Mesaj(format!("\"{}\" dosyası okunamadı: {}", yol.display(), hata))
        })?;
        let klasor = kanonik
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_path_buf();
        Ok(KaynakGirdisi {
            ag_izni: ag_izni::verildi(),
            kapsam: None,
            kaynak,
            klasor,
            koken: kanonik.to_string_lossy().into_owned(),
            proje: None,
        })
    }
}

/// Gerçek ekran + klavye IO'su: istem yazılır, cevap stdin'den okunur.
/// Rastgelelik: sistem saatiyle tohumlanan sürümlü `zee-io-1` üreteci.
struct GercekIo {
    /// Sonraki yanıtla gönderilecek Set-Cookie başlıkları (K-052).
    bekleyen_cerezler: Vec<BekleyenCerez>,
    bekleyen_silinen_cerezler: Vec<String>,
    /// Göreli dosya yollarının kökü: giriş kaynağının klasörü (K-076).
    kok: std::path::PathBuf,
    rastgele: dil::yorumlayici::SurumluRastgele,
    argumanlar: Vec<String>,
    baslangic: std::time::Instant,
    /// Üretim sözleşmesi tamamlanmamış localhost TCP yüzeyine açık opt-in.
    web_modu: WebModu,
    dinleyici: Option<std::net::TcpListener>,
    #[cfg(unix)]
    native_control: Option<web_listener::Control>,
    #[cfg(unix)]
    native_taken: bool,
    /// K-360: dinleyici başka süreçlerle paylaşılır (native profil, işçi
    /// grubu); bu süreç kapatsa da backlog kardeşlere/yeni nesle kalır.
    #[cfg(unix)]
    paylasilan_dinleyici: bool,
    #[cfg(all(test, unix))]
    test_accept_term: bool,
    #[cfg(unix)]
    web_kapanis: Option<web_kapanis::WebKapanis>,
    bekleyen_akis: Option<web_metrikleri::Akis>,
    metrik: Option<std::sync::Arc<web_metrikleri::Sink>>,
    bekleyen_baglanti_izni: Option<dil::kaynak_sinirlari::BaglantiIzni>,
    /// K-332: bu isteğin binary yükleme geçici dosyası; istek tamamlanınca ya
    /// da geri alınınca düşer ve rotanın taşımadığı `.parca`'yı siler.
    bekleyen_yukleme: Option<web_yukleme::IstekYuklemesi>,
    /// K-332 eki: son yetim `.parca` süpürmesinin anı (açılışta ve aralıkla).
    son_parca_supurmesi: Option<std::time::Instant>,
    bekleyen_head: bool,
    /// Operatör günlüğü için son isteğin yöntemi ve hedefi (K-324).
    son_istek: Option<(String, String)>,
    /// İç içe eylemler için dosya savepoint'leri: yol → çağrı başındaki içerik.
    eylem_yedekleri: Vec<std::collections::HashMap<std::path::PathBuf, EylemDosyaYedegi>>,
    web_guvenligi: dil::web_guvenligi::WebGuvenligi,
    /// K-330: kayar kipte bu isteğin ham oturum çerezi; yanıtta Max-Age yenilenir.
    kayar_oturum_belirteci: Option<String>,
    web_istek_yedegi: Option<WebIstekYedegi>,
    bekleyen_web_yaniti: Option<WebYanitTaslagi>,
    /// K-335: eşleşen rotanın önbellek izni ve bu isteğin oturum yüzeyine
    /// dokunup dokunmadığı; ikisi de her istek başında sıfırlanır.
    yanit_onbellegi: Option<u32>,
    istek_oturuma_dokundu: bool,
    politika: dil::yetkinlik::YetkinlikPolitikasi,
    dosya_siniri_koku: std::path::PathBuf,
    veritabani_bildirimi: Option<dil::proje::VeritabaniBildirimi>,
    eposta_baglanti_degiskeni: Option<String>,
    gizli_anahtar_degiskeni: Option<String>,
    http_gizli_degiskenleri: Vec<String>,
    http_test_guven_koku: Option<dil::ag_istemcisi::TestGuvenKoku>,
    /// RFC-0047 E: `uygulama_parolası_anahtarları`; ilki etkin (ADR-182).
    uygulama_parolasi_anahtarlari: Vec<dil::proje::UygulamaParolasiAnahtari>,
    /// K-378: proje `çok_parçalı_yükleme doğru olsun` bildirimi.
    cok_parcali_yukleme: bool,
    /// K-391: proje boyut ayarları (aşım rotası, geniş gövde, SQL parametresi)
    /// ve bekleyen aşım yanıtının iletisi.
    govde_siniri: dil::proje::GovdeSiniriAyari,
    bekleyen_govde_asimi: Option<String>,
    /// K-381: adlı dinleyici bağlantı reaktörü (yalnız `dinleyiciler` bildirimli projede).
    #[cfg(unix)]
    ag_baglanti: Option<ag_baglantisi::Reaktor>,
    /// K-378: proje `e_posta_ek_türleri` kümesi; yoksa dört varsayılan.
    eposta_ek_izni: dil::eposta::mime::EkIzni,
    /// K-394: proje `veri_kökü` ortam/credential adı; `veri:` yolları bu
    /// kökte çözülür (RFC-0045). Yoksa `veri:` yolu reddedilir.
    veri_koku_degiskeni: Option<String>,
    postgresql: Option<dil::postgresql::PostgresqlOturumu>,
    postgresql_yazma_eylemleri: Vec<bool>,
    /// K-379: derlenen kaynak birimlerinin dize değişmezlerindeki satır içi
    /// betiklerin CSP özetleri; program derlendikten sonra bir kez dolar.
    guvenilir_betikler: GuvenilirBetikler,
    /// K-405: bu istek bir makine uç noktasına gidiyor (istek başında sıfırlanır).
    makine_istegi: bool,
    makine_kimligi: makine_ucu::MakineKimligi,
    /// RFC-0047 (ADR-182 dilim C): bu istek bir DAV istemci rotasına gidiyor;
    /// çözülmüş Basic kimliği (istek başında sıfırlanır).
    dav_istegi: Option<dav_ucu::DavIstegi>,
    /// `dav_kökeni` (üretim profilinde zorunlu ayrı origin) ve çözücü adı.
    dav_kokeni: Option<AgHedefi>,
    dav_kimlik_cozucusu: Option<String>,
    /// RFC-0047 dilim D: rotanın yazdığı ETag (yalnız 2xx yanıta girer).
    bekleyen_etag: Option<String>,
    /// K-390: `dns` yetkinliğinin bildirilmiş loopback çözücüsü.
    dns: Option<dil::dns_teli::DnsAyari>,
}

/// K-379: CSP `script-src` yalnız bu kümedeki `sha256-` özetlerine izin
/// verir. Küme dolmadıysa (derleme bitmeden) hiçbir satır içi betik izinli değildir.
/// K-405: aynı derleme sonrası kümeye makine uç noktası POST yolları da girer.
type GuvenilirBetikler = std::sync::Arc<DerlemeKumeleri>;

#[derive(Default)]
struct DerlemeKumeleri {
    betikler: std::sync::OnceLock<std::collections::BTreeSet<String>>,
    makine_yollari: std::sync::OnceLock<std::collections::BTreeSet<String>>,
    /// RFC-0047: `dav istemcisi gerekli` rotalarının (yol, önekli) kümesi.
    dav_yollari: std::sync::OnceLock<Vec<(String, bool)>>,
}

#[derive(Clone)]
struct BekleyenCerez {
    ad: String,
    deger: String,
    azami_omur_saniye: Option<i64>,
}

struct WebIstekYedegi {
    bekleyen_cerezler: Vec<BekleyenCerez>,
    bekleyen_silinen_cerezler: Vec<String>,
}

enum WebYanitTaslagi {
    Govde(String),
    Durum(u16, String),
    Yonlendirme(String),
    /// K-378: rotanın kayıtlı türle `attachment` olarak verdiği dosya.
    Dosya(DosyaYaniti),
    /// K-406: kayıtlı metin türüyle (Content-Type değeri) bellekteki gövde;
    /// RFC-0047 C (ADR-182): durum kapalı `TURLU_YANIT_DURUMLARI` kümesinde.
    Turlu(String, u16, String),
    /// RFC-0047 (ADR-182 dilim C): çalışma zamanının yazdığı ek başlıklı
    /// durum yanıtı (401 `WWW-Authenticate`, 429 `Retry-After`, OPTIONS
    /// `Allow` + `DAV`); ek başlıklar sabit ya da kayıt adlarından kurulur.
    Ozel(u16, String, String),
}

/// K-378: doğrulanmış, açık dosya tanıtıcısı ve çağrı anındaki uzunluğu.
/// Başlık değerlerini yalnız çalışma zamanı kurar (`icerik_turu`).
struct DosyaYaniti {
    dosya: std::fs::File,
    uzunluk: u64,
    icerik_turu: String,
    disposition: String,
}

/// Yanıt yazımının istek kapsamlı sonucu (W1). Socket kopması hata değil,
/// istemcinin yanıtı almadığı bilgisidir.
#[derive(Debug, PartialEq, Eq)]
enum YanitTeslimi {
    Yazildi,
    IstemciKoptu,
}

#[derive(Clone)]
struct EylemDosyaYedegi {
    onceki: Option<Vec<u8>>,
    /// Bu savepoint'in hedefte bıraktığını en son gördüğü bütün içerik.
    beklenen: Option<Vec<u8>>,
    /// K-346: savepoint'in iki yazımı arasında başka yazar hedefi değiştirdi;
    /// geri alma onun verisini ezmemek için C021 ile reddedilir.
    catisma: bool,
}

impl GercekIo {
    /// K-346: yazım ve önceki içerik aynı kilit penceresinden gelir. İlk
    /// dokunuş yedeği oradan alır; sonraki dokunuşta önceki içerik savepoint'in
    /// bıraktığından farklıysa araya başka yazar girmiştir.
    fn dosya_eylem_degisimi(
        &mut self,
        yol: &std::path::Path,
        degisim: dil::kalici_dosya::KilitliDegisim,
    ) {
        for yedek in &mut self.eylem_yedekleri {
            let kayit = yedek
                .entry(yol.to_path_buf())
                .or_insert_with(|| EylemDosyaYedegi {
                    onceki: degisim.onceki.clone(),
                    beklenen: degisim.onceki.clone(),
                    catisma: false,
                });
            if kayit.beklenen != degisim.onceki {
                kayit.catisma = true;
            }
            kayit.beklenen = degisim.sonraki.clone();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn yeni_argumanlarla(
        kok: &std::path::Path,
        dosya_siniri_koku: &std::path::Path,
        web_modu: WebModu,
        argumanlar: Vec<String>,
        politika: dil::yetkinlik::YetkinlikPolitikasi,
        veritabani_bildirimi: Option<dil::proje::VeritabaniBildirimi>,
        eposta_baglanti_degiskeni: Option<String>,
        gizli_anahtar_degiskeni: Option<String>,
    ) -> GercekIo {
        let tohum = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|s| s.as_nanos() as u64)
            .unwrap_or(0x5EED)
            | 1;
        let web_guvenligi = if matches!(&web_modu, WebModu::GuvenliProxy { .. }) {
            let yol = dosya_siniri_koku.join(".zee/web-durumu-v1.json");
            if let WebModu::GuvenliProxy {
                oran_ayari: Some(ayar),
                ..
            } = &web_modu
            {
                dil::web_guvenligi::WebGuvenligi::kalici_bellek_oran_ayarli(yol, *ayar)
            } else {
                dil::web_guvenligi::WebGuvenligi::kalici(yol)
            }
        } else {
            dil::web_guvenligi::WebGuvenligi::yeni()
        };
        GercekIo {
            bekleyen_cerezler: Vec::new(),
            bekleyen_silinen_cerezler: Vec::new(),
            kok: kok.to_path_buf(),
            rastgele: dil::yorumlayici::SurumluRastgele::yeni(tohum),
            argumanlar,
            baslangic: std::time::Instant::now(),
            web_modu,
            dinleyici: None,
            #[cfg(unix)]
            native_control: None,
            #[cfg(unix)]
            native_taken: false,
            #[cfg(unix)]
            paylasilan_dinleyici: false,
            #[cfg(all(test, unix))]
            test_accept_term: false,
            #[cfg(unix)]
            web_kapanis: None,
            bekleyen_akis: None,
            metrik: None,
            bekleyen_baglanti_izni: None,
            bekleyen_yukleme: None,
            son_parca_supurmesi: None,
            bekleyen_head: false,
            guvenilir_betikler: GuvenilirBetikler::default(),
            makine_istegi: false,
            makine_kimligi: Default::default(),
            dav_istegi: None,
            dav_kokeni: None,
            dav_kimlik_cozucusu: None,
            bekleyen_etag: None,
            son_istek: None,
            eylem_yedekleri: Vec::new(),
            web_guvenligi,
            kayar_oturum_belirteci: None,
            web_istek_yedegi: None,
            bekleyen_web_yaniti: None,
            yanit_onbellegi: None,
            istek_oturuma_dokundu: false,
            politika,
            dosya_siniri_koku: std::fs::canonicalize(dosya_siniri_koku)
                .unwrap_or_else(|_| dosya_siniri_koku.to_path_buf()),
            veritabani_bildirimi,
            eposta_baglanti_degiskeni,
            gizli_anahtar_degiskeni,
            http_gizli_degiskenleri: Vec::new(),
            http_test_guven_koku: None,
            uygulama_parolasi_anahtarlari: Vec::new(),
            cok_parcali_yukleme: false,
            govde_siniri: Default::default(),
            bekleyen_govde_asimi: None,
            #[cfg(unix)]
            ag_baglanti: None,
            eposta_ek_izni: Default::default(),
            veri_koku_degiskeni: None,
            postgresql: None,
            postgresql_yazma_eylemleri: Vec::new(),
            dns: None,
        }
    }

    fn postgresql_oturumunu_al(
        &mut self,
    ) -> Result<&mut dil::postgresql::PostgresqlOturumu, dil::yorumlayici::VeritabaniHatasi> {
        if self.postgresql.is_none() {
            let bildirim = self.veritabani_bildirimi.as_ref().ok_or_else(|| {
                dil::yorumlayici::VeritabaniHatasi {
                    mesaj: "Proje PostgreSQL bağlantı bildirimini taşımıyor".into(),
                    veri: Vec::new(),
                }
            })?;
            self.postgresql = Some(if let Some(sink) = &self.metrik {
                dil::postgresql::PostgresqlOturumu::baglan_gozlemli(
                    bildirim,
                    self.eylem_yedekleri.len(),
                    sink.pool_observer(),
                )?
            } else {
                dil::postgresql::PostgresqlOturumu::baglan(bildirim, self.eylem_yedekleri.len())?
            });
            if let Some(postgresql) = self.postgresql.as_mut() {
                postgresql.parametre_sinirini_ayarla(self.govde_siniri.sql_parametre_bayti);
            }
        }
        self.postgresql
            .as_mut()
            .ok_or_else(|| dil::yorumlayici::VeritabaniHatasi {
                mesaj: "PostgreSQL oturumu kurulamadı".into(),
                veri: Vec::new(),
            })
    }

    fn eylem_dosya_yedegini_geri_al(
        &mut self,
        yedek: std::collections::HashMap<std::path::PathBuf, EylemDosyaYedegi>,
    ) -> Result<(), String> {
        let mut girdiler = yedek.into_iter().collect::<Vec<_>>();
        // K-347: çakışma hiçbir yol değişmeden reddedilir; kısmi geri almada
        // içerik kaybolmasın diye geri koymalar silmelerden önce gelir
        // (taşımada kaynak hedef silinmeden önce döner).
        girdiler.sort_by(|(a, x), (b, y)| (x.onceki.is_none(), a).cmp(&(y.onceki.is_none(), b)));
        if let Some((yol, _)) = girdiler.iter().find(|(_, kayit)| kayit.catisma) {
            return Err(format!(
                "\"{}\" geri yüklenemedi: dosya eylem sırasında başka bir yazar tarafından değiştirildi; geri alma onun verisini ezmedi",
                yol.display()
            ));
        }
        for (yol, kayit) in girdiler {
            dil::kalici_dosya::atomik_karsilastir_ve_geri_al(
                &yol,
                kayit.beklenen.as_deref(),
                kayit.onceki.as_deref(),
            )
            .map_err(|hata| format!("\"{}\" geri yüklenemedi: {}", yol.display(), hata))?;
            for ust in &mut self.eylem_yedekleri {
                if let Some(ust_kayit) = ust.get_mut(&yol) {
                    ust_kayit.beklenen = kayit.onceki.clone();
                }
            }
        }
        Ok(())
    }

    /// K-394 (RFC-0045): `veri:` yolu bildirilen paylaşılan veri kökünde
    /// `O_NOFOLLOW` yürüyüşü ve ata değişmeziyle çözülür; proje dosya
    /// sınırından ve tek dosya kipinin serbest yolundan bağımsızdır.
    fn veri_yolu(
        &self,
        yol: &str,
        amac: dil::guvenlik::veri_koku::Amac,
    ) -> Result<Option<std::path::PathBuf>, String> {
        let Some(bilesenler) = dil::yetkinlik::veri_yolu_bilesenleri(yol) else {
            return Ok(None);
        };
        let bilesenler = bilesenler?;
        if self.politika.bildirimsiz() {
            return Err(format!(
                "\"{yol}\" veri kökü yolu yalnız proje kipinde, proje.dil `veri_kökü` bildirimiyle kullanılabilir"
            ));
        }
        let ad = self.veri_koku_degiskeni.as_deref().ok_or_else(|| {
            format!("\"{yol}\" veri kökü yolu; proje.dil `veri_kökü` bildirmiyor")
        })?;
        let kok = dil::guvenlik::veri_koku::VeriKoku::ortamdan(ad)?;
        kok.coz(yol, &bilesenler, amac).map(Some)
    }

    /// K-394: okunacak dosyayı açar. `veri:` yaprağı sembolik bağ izlenmeden,
    /// normal dosya ve tek hard-link olarak açılır; proje yolu eski davranışta.
    fn okuma_icin_ac(&self, yol: &str) -> Result<std::fs::File, String> {
        let gercek = self.dosya_yolu(yol, false)?;
        if dil::yetkinlik::veri_yolu_mu(yol) {
            return dil::guvenlik::veri_koku::okuma_icin_ac(&gercek, yol);
        }
        std::fs::File::open(&gercek)
            .map_err(|hata| format!("\"{}\" dosyası açılamadı: {}", yol, hata))
    }

    fn dosya_yolu(&self, yol: &str, yazma: bool) -> Result<std::path::PathBuf, String> {
        let amac = if yazma {
            dil::guvenlik::veri_koku::Amac::Yazma
        } else {
            dil::guvenlik::veri_koku::Amac::Okuma
        };
        if let Some(gercek) = self.veri_yolu(yol, amac)? {
            return Ok(gercek);
        }
        let istenen = std::path::Path::new(yol);
        let aday = if istenen.is_absolute() {
            istenen.to_path_buf()
        } else {
            self.kok.join(istenen)
        };
        if self.politika.dosya_siniri() == dil::yetkinlik::DosyaSiniri::HerYer {
            return Ok(aday);
        }
        if istenen.is_absolute()
            || istenen
                .components()
                .any(|bilesen| matches!(bilesen, std::path::Component::ParentDir))
        {
            return Err("proje dosya sınırı mutlak veya üst dizine çıkan yolu reddetti".into());
        }
        let denetlenecek = if yazma && !aday.exists() {
            aday.parent().unwrap_or(&self.kok)
        } else {
            aday.as_path()
        };
        let kanonik = std::fs::canonicalize(denetlenecek).map_err(|hata| {
            // K-382: yokluk güvenlik reddi değildir; neyin bulunmadığını ve
            // göreli yolun hangi klasörden çözüldüğünü (spec/07) söyler.
            if hata.kind() != std::io::ErrorKind::NotFound {
                return format!("dosya yolu güvenle çözülemedi: {}", hata);
            }
            match istenen
                .parent()
                .filter(|klasor| yazma && !klasor.as_os_str().is_empty())
            {
                Some(klasor) => format!(
                    "\"{}\" için hedef klasör \"{}\" yok; göreli yollar giriş dosyasının klasöründen çözülür, klasörü önce oluşturun",
                    yol,
                    klasor.display()
                ),
                None => format!(
                    "\"{}\" bulunamadı; göreli yollar giriş dosyasının klasöründen çözülür",
                    yol
                ),
            }
        })?;
        if !kanonik.starts_with(&self.dosya_siniri_koku) {
            return Err(
                "proje dosya sınırı sembolik bağ üzerinden kök dışına çıkışı reddetti".into(),
            );
        }
        Ok(aday)
    }

    fn guvenli_proxy_origin(&self) -> Option<&AgHedefi> {
        match &self.web_modu {
            WebModu::GuvenliProxy { origin, .. } => Some(origin),
            WebModu::Kapali | WebModu::Deneysel => None,
        }
    }

    fn web_worker_kapisi(&self) -> Option<u16> {
        match &self.web_modu {
            WebModu::GuvenliProxy { worker_kapi, .. } => *worker_kapi,
            WebModu::Kapali | WebModu::Deneysel => None,
        }
    }

    /// K-332 eki: süreç ölümünden kalan yaşlı `.parca` dosyalarını açılışta ve
    /// en sık `YETIM_SUPURME_ARALIGI`'nda bir süpürür; kilit gerekmez (ADR-061 eki).
    fn yetim_parcalari_supur(&mut self) {
        if self
            .son_parca_supurmesi
            .is_some_and(|an| an.elapsed() < web_yukleme::YETIM_SUPURME_ARALIGI)
        {
            return;
        }
        self.son_parca_supurmesi = Some(std::time::Instant::now());
        let silinen = web_yukleme::yetim_parcalari_supur(
            &self.kok,
            std::time::SystemTime::now(),
            web_yukleme::YETIM_PARCA_YASI,
        );
        if silinen > 0 {
            eprintln!(
                "zee-web süreç ölümünden kalan {silinen} yetim yükleme parçası süpürüldü (.zee/yuklemeler)"
            );
        }
    }

    fn oturum_cerez_adi(&self) -> &'static str {
        if self.guvenli_proxy_origin().is_some() {
            "__Host-zee-oturum"
        } else {
            "zee-oturum"
        }
    }

    fn oturum_cerezini_yaz(&mut self, yeni: dil::web_guvenligi::YeniOturum) {
        self.bekleyen_cerezler.push(BekleyenCerez {
            ad: self.oturum_cerez_adi().to_string(),
            deger: yeni.belirtec,
            azami_omur_saniye: Some(yeni.azami_omur_saniye),
        });
    }

    /// K-335: rota izni yalnız Set-Cookie'siz, oturuma dokunmamış GET/HEAD
    /// 200 yanıtında geçerlidir; izin ve dokunuş her istek başında sıfırlanır.
    fn onbellek_kararini_uygula(&mut self, basliklar: String, cerezler: &str) -> String {
        let izin = self.yanit_onbellegi.take().filter(|_| {
            cerezler.is_empty()
                && !std::mem::take(&mut self.istek_oturuma_dokundu)
                && matches!(
                    self.son_istek.as_ref().map(|(yontem, _)| yontem.as_str()),
                    Some("GET" | "HEAD")
                )
        });
        onbellek_basligini_uygula(basliklar, izin)
    }

    fn guvenlik_basliklari(&self) -> String {
        guvenlik_basliklari(self.guvenli_proxy_origin().is_some())
    }

    /// K-210 eki 3: gizli değer anahtarı yalnız proje bildirimindeki ortam değişkeninden gelir.
    fn gizli_anahtari(&self) -> Result<[u8; 32], String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        let degisken = self
            .gizli_anahtar_degiskeni
            .clone()
            .ok_or_else(|| "proje bildiriminde `gizli_anahtar_değişkeni` yok".to_string())?;
        let hex = gizli_degeri_oku(&degisken, 4096, TekSatir)
            .map_err(|h| sir_hatasi(h, &degisken, "gizli anahtarı taşımıyor"))?;
        dil::guvenlik::gizli::anahtar_coz(&hex)
    }

    fn cerez_basliklarini_al(&mut self) -> String {
        if self.makine_istegi || self.dav_istegi.is_some() {
            // K-405/RFC-0047: makine ucu ve DAV hiçbir koşulda Set-Cookie göndermez.
            self.bekleyen_cerezler.clear();
            self.bekleyen_silinen_cerezler.clear();
            self.kayar_oturum_belirteci = None;
            return String::new();
        }
        let secure = self.guvenli_proxy_origin().is_some();
        let mut sonuc = String::new();
        // Kayar yenileme: giriş/çıkış/iptal bu istekte süreyi sıfırladıysa
        // `kayar_cerez_omru` None döner; yeni oturum çerezi varsa o kazanır.
        if let (Some(belirtec), Some(omur)) = (
            self.kayar_oturum_belirteci.take(),
            self.web_guvenligi.kayar_cerez_omru(),
        ) {
            let ad = self.oturum_cerez_adi();
            if !self.bekleyen_cerezler.iter().any(|cerez| cerez.ad == ad)
                && !self
                    .bekleyen_silinen_cerezler
                    .iter()
                    .any(|silinen| silinen == ad)
            {
                self.bekleyen_cerezler.insert(
                    0,
                    BekleyenCerez {
                        ad: ad.to_string(),
                        deger: belirtec,
                        azami_omur_saniye: Some(omur),
                    },
                );
            }
        }
        for cerez in self.bekleyen_cerezler.drain(..) {
            sonuc.push_str(&format!(
                "Set-Cookie: {}={}; Path=/; HttpOnly; SameSite=Lax{}{}\r\n",
                cerez.ad,
                cerez.deger,
                cerez
                    .azami_omur_saniye
                    .map(|omur| format!("; Max-Age={}", omur))
                    .unwrap_or_default(),
                if secure { "; Secure" } else { "" }
            ));
        }
        for ad in self.bekleyen_silinen_cerezler.drain(..) {
            sonuc.push_str(&format!(
                "Set-Cookie: {}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax{}\r\n",
                ad,
                if secure { "; Secure" } else { "" }
            ));
        }
        sonuc
    }

    /// Yanıtı socket'e yazar. Socket yazım hatası (EPIPE, ECONNRESET, yazma
    /// zaman aşımı) istek kapsamlıdır (W1): operatöre tek satır yazılır,
    /// metrikte final write hatası sayılır ve `IstemciKoptu` döner; worker
    /// süreci bu yüzden SONLANMAZ. `Err` yalnız iç tutarlılık hatasıdır.
    fn web_yanit_taslagini_yaz(&mut self, taslak: WebYanitTaslagi) -> Result<YanitTeslimi, String> {
        let mut akis = self
            .bekleyen_akis
            .take()
            .ok_or_else(|| "yanıt bekleyen web bağlantısı yok".to_string())?;
        let _baglanti_izni = self.bekleyen_baglanti_izni.take();
        let head = std::mem::take(&mut self.bekleyen_head);
        let (taslak, asim) = govde_asimi_taslagi(self.bekleyen_govde_asimi.take(), taslak);
        let status = match &taslak {
            WebYanitTaslagi::Durum(status, _) | WebYanitTaslagi::Turlu(_, status, _) => *status,
            WebYanitTaslagi::Ozel(durum, ..) => *durum,
            WebYanitTaslagi::Yonlendirme(_) => 303,
            WebYanitTaslagi::Govde(_) if asim => 413,
            _ => 200,
        };
        let (baslik, govde) = match taslak {
            WebYanitTaslagi::Dosya(yanit) => return Ok(self.dosya_taslagini_yaz(akis, head, yanit)),
            WebYanitTaslagi::Govde(govde) => {
                let (tur, guvenlik_basliklari) = self.govde_turu_ve_basliklari(&govde);
                let cerezler = self.cerez_basliklarini_al();
                // K-391: aşım sayfasında `son_istek` özgün unsafe yöntemdir;
                // önbellek izni yalnız GET/HEAD'de geçer, no-store kalır.
                let guvenlik_basliklari =
                    self.onbellek_kararini_uygula(guvenlik_basliklari, &cerezler);
                let baslik = format!(
                    "HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\n{}{}Connection: close\r\n\r\n",
                    if asim { "413 Payload Too Large" } else { "200 OK" },
                    tur,
                    govde.len(),
                    cerezler,
                    guvenlik_basliklari
                );
                (baslik, govde)
            }
            WebYanitTaslagi::Turlu(tur, durum, govde) => {
                (self.turlu_yanit_basligi(&tur, durum, govde.len()), govde)
            }
            WebYanitTaslagi::Ozel(durum, ek, govde) => self.ozel_basligi(durum, &ek, govde),
            WebYanitTaslagi::Durum(204, _) => (self.bos_204_basligi(), String::new()),
            WebYanitTaslagi::Durum(durum, govde) => {
                let guvenlik_basliklari = self.guvenlik_basliklari();
                self.durum_cerezlerini_at();
                // Gövde `<` ile başlıyorsa HTML hata sayfasıdır (200 yanıtıyla aynı kural, K-210 eki).
                let tur = if govde.trim_start().starts_with('<') {
                    "text/html"
                } else {
                    "text/plain"
                };
                let baslik = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
                    durum,
                    http_durum_aciklamasi(durum),
                    tur,
                    govde.len(),
                    guvenlik_basliklari
                );
                (baslik, govde)
            }
            WebYanitTaslagi::Yonlendirme(adres) => {
                let guvenlik_basliklari = self.guvenlik_basliklari();
                let cerezler = self.cerez_basliklarini_al();
                let baslik = format!(
                    "HTTP/1.1 303 See Other\r\nLocation: {}\r\nContent-Length: 0\r\n{}{}Connection: close\r\n\r\n",
                    adres, cerezler, guvenlik_basliklari
                );
                (baslik, String::new())
            }
        };
        let mut yanit = self.etag_ekle(baslik, status).into_bytes();
        if !head {
            yanit.extend_from_slice(govde.as_bytes());
        }
        let result = yanit_butcesiyle_yaz(&mut akis, &yanit);
        akis.metrik_yanit(status, result.is_ok());
        if result.is_ok() && asim {
            istek_artigini_bosalt(&mut akis, HTTP_ISTEK_ARTIGI_SURESI, HTTP_ISTEK_ARTIGI_BAYTI);
        }
        match result {
            Ok(()) => Ok(YanitTeslimi::Yazildi),
            Err(hata) => Ok(self.istemci_kopmasini_gunlukle(status, &hata)),
        }
    }
    /// İstek gövdesini okur ve web isteğini (oturum, oran sınırı) başlatır.
    /// K-378: multipart yolunda oturum gövdeden önce yüklenir ki `_csrf`
    /// dosya baytı diske akmadan doğrulansın. Hata yanıtı gönderildiyse `None`.
    fn govdeyi_oku_ve_istegi_baslat(
        &mut self,
        akis: &mut web_metrikleri::Akis,
        baslik: &HttpIstekBasligi<'_>,
        ilk_govde: &[u8],
        es: std::net::SocketAddr,
        son_tarih: std::time::Instant,
        https: bool,
    ) -> Result<(String, Option<web_yukleme::IstekYuklemesi>, String), GovdeReddi> {
        let form_butcesi = self.form_butcesi(baslik);
        let oturum_cerez_adi = self.oturum_cerez_adi();
        // K-378: multipart yolunda oturum gövdeden önce yüklenir ki `_csrf`
        // dosya baytı diske akmadan doğrulansın; oturum çerezi yoksa gövde
        // hiç okunmaz (K-332 ön kapısının karşılığı).
        let cok_parcali = self.cok_parcali_yukleme && cok_parcali_istegi_mi(baslik);
        let on_cerez_satiri = if cok_parcali {
            if !oturum_cerezi_var(baslik, oturum_cerez_adi) {
                ham_http_hatasi_gonder(
                    akis,
                    403,
                    "CSRF doğrulaması için geçerli form oturumu yok",
                    false,
                    https,
                );
                return Err(GovdeReddi::Gonderildi);
            }
            Some(
                self.web_istegini_baslat(akis, baslik, es, https)
                    .ok_or(GovdeReddi::Gonderildi)?,
            )
        } else {
            None
        };
        let govde_sonucu = {
            let web_guvenligi = &mut self.web_guvenligi;
            let mut csrf_dogrula = |belirtec: &str| -> Result<(), (u16, &'static str)> {
                let an = web_duvar_saati_ms();
                web_guvenligi
                    .denetle(
                        &dil::agac::RotaErisimi::HerkeseAcik,
                        Some(belirtec),
                        true,
                        an,
                    )
                    .map_err(|red| {
                        let _ = web_guvenligi.rate_limit_artir(
                            dil::web_guvenligi::RateLimitTuru::Csrf,
                            "csrf",
                            an,
                        );
                        (red.durum, red.mesaj)
                    })
            };
            if cok_parcali {
                cok_parcali_istegini_oku(
                    akis,
                    &self.kok,
                    baslik,
                    ilk_govde,
                    son_tarih,
                    https,
                    &mut csrf_dogrula,
                    form_butcesi,
                )
            } else {
                istek_govdesini_oku(
                    akis,
                    &self.kok,
                    baslik,
                    ilk_govde,
                    son_tarih,
                    https,
                    oturum_cerez_adi,
                    form_butcesi,
                )
            }
        };
        if govde_sonucu.is_err() && cok_parcali {
            self.web_guvenligi.istegi_geri_al();
            self.web_istek_yedegi = None;
        }
        let (govde, yukleme) = govde_sonucu?;
        let cerez_satiri = match on_cerez_satiri {
            Some(satir) => satir,
            None => self
                .web_istegini_baslat(akis, baslik, es, https)
                .ok_or(GovdeReddi::Gonderildi)?,
        };
        Ok((govde, yukleme, cerez_satiri))
    }

    /// Gövdeyi okuyup yorumlayıcıya gidecek istek zarfını kurar: (ham istek,
    /// yükleme koruması, yorumlayıcı gövde bütçesi). Yanıt yazıldıysa `None`;
    /// K-391 gövde aşımında zarf `gövde_aşımı_rotası` GET isteğidir.
    fn istek_zarfini_kur(
        &mut self,
        akis: &mut web_metrikleri::Akis,
        baslik: &HttpIstekBasligi<'_>,
        ilk_govde: &[u8],
        es: std::net::SocketAddr,
        son_tarih: std::time::Instant,
        https: bool,
    ) -> Option<(String, Option<web_yukleme::IstekYuklemesi>, usize)> {
        if self.makine_istegi {
            return self.makine_zarfini_kur(akis, baslik, ilk_govde, es, son_tarih, https);
        }
        if self.dav_istegi.is_some() {
            return self.dav_zarfini_kur(akis, baslik, ilk_govde, es, son_tarih, https);
        }
        let form_butcesi = self.form_butcesi(baslik);
        match self.govdeyi_oku_ve_istegi_baslat(akis, baslik, ilk_govde, es, son_tarih, https) {
            Ok((govde, yukleme, cerez_satiri)) => {
                let (yontem, hedef) = (baslik.yontem(), baslik.hedef());
                let ham = format!("{yontem} {hedef}\n{cerez_satiri}{govde}");
                // K-391: multipart metin alanları yorumlayıcıya yeniden
                // kodlanmış form olarak gider (≤ 3 × bütçe + yükleme alanları).
                let cok_parcali = self.cok_parcali_yukleme && cok_parcali_istegi_mi(baslik);
                let sinir = if cok_parcali {
                    3 * form_butcesi + 8 * 1024
                } else {
                    form_butcesi
                };
                Some((ham, yukleme, sinir))
            }
            Err(GovdeReddi::Gonderildi) => None,
            Err(red) => {
                let ham = self.govde_asimi_istegi(akis, baslik, es, https, red)?;
                Some((ham, None, form_butcesi))
            }
        }
    }

    /// K-391 (ADR-168): isteğin urlencoded form ve multipart metin bütçesi;
    /// proje `geniş_gövde_rotaları` sorgusuz yolu başlıktan, gövde okunmadan
    /// eşleştirir (yorumlayıcının rota yolu karşılaştırmasıyla aynı ham yol).
    fn form_butcesi(&self, baslik: &HttpIstekBasligi<'_>) -> usize {
        let yol = baslik.hedef().split('?').next().unwrap_or_default();
        self.govde_siniri.form_butcesi(baslik.yontem(), yol)
    }

    /// K-391 (ADR-168): gövde boyutu yüzünden reddedilen güvenli olmayan
    /// isteği proje `gövde_aşımı_rotası` GET rotasına çevirir. Özgün rota
    /// çalışmaz (CSRF belirteci okunmamış gövdededir); aşım rotası gövdesiz,
    /// isteğin oturumuyla çalışır ve yanıtı 413 olarak yazılır. Rota yoksa ya
    /// da istek güvenli yöntemliyse ham 413 yazılır ve `None` döner.
    fn govde_asimi_istegi(
        &mut self,
        akis: &mut web_metrikleri::Akis,
        baslik: &HttpIstekBasligi<'_>,
        es: std::net::SocketAddr,
        https: bool,
        red: GovdeReddi,
    ) -> Option<String> {
        let yontem = baslik.yontem();
        let guvenli = yontem.eq_ignore_ascii_case("GET") || yontem.eq_ignore_ascii_case("HEAD");
        let (Some(rota), GovdeReddi::Asim { sinir, mesaj }, false) =
            (self.govde_siniri.asim_rotasi.clone(), &red, guvenli)
        else {
            red.ham_gonder(akis, yontem.eq_ignore_ascii_case("HEAD"), https);
            return None;
        };
        let (sinir, mesaj) = (*sinir, mesaj.clone());
        let cerez_satiri = self.web_istegini_baslat(akis, baslik, es, https)?;
        let yol = baslik.hedef().split('?').next().unwrap_or_default();
        self.bekleyen_govde_asimi = Some(mesaj);
        Some(format!(
            "GET {rota}?govde_asimi_yolu={}&govde_asimi_siniri={sinir}&govde_asimi_bayti={}\n{cerez_satiri}",
            form_kodla(yol),
            baslik.govde_uzunlugu()
        ))
    }

    /// 200 metin yanıtının türü ilk karakterden seçilir; yalnız `text/html`
    /// K-379 güvenilir betik özetli CSP alır.
    fn govde_turu_ve_basliklari(&self, govde: &str) -> (&'static str, String) {
        if govde.trim_start().starts_with('<') {
            let https = self.guvenli_proxy_origin().is_some();
            let basliklar =
                html_guvenlik_basliklari(https, govde, self.guvenilir_betikler.betikler.get());
            ("text/html", basliklar)
        } else {
            ("text/plain", self.guvenlik_basliklari())
        }
    }

    /// K-378: dosya yanıtını yazar; çerezler 200 yanıtıyla aynı, güvenlik
    /// başlıkları dosya sınıfına özgüdür.
    /// K-406: türlü metin yanıtı başlığı — dosya yanıtının başlık kümesi
    /// (nosniff, no-store, sandbox CSP, CORP); `Content-Disposition` yok, rota
    /// önbellek izni uygulanmaz, gövde dönüştürülmez.
    /// Durum/red yanıtı çerez taslağını ve kayar oturum yenilemesini atar.
    fn durum_cerezlerini_at(&mut self) {
        self.bekleyen_cerezler.clear();
        self.bekleyen_silinen_cerezler.clear();
        self.kayar_oturum_belirteci = None;
    }
    /// RFC-0047 A (ADR-182): 405 + kanonik `Allow`; çerez taslağı atılır.
    /// RFC-0047: ek başlıklı durum yanıtı (405 `Allow`, 401, 429, OPTIONS).
    fn ozel_basligi(&mut self, durum: u16, ek: &str, govde: String) -> (String, String) {
        let guvenlik_basliklari = self.guvenlik_basliklari();
        self.durum_cerezlerini_at();
        let baslik = format!(
            "HTTP/1.1 {durum} {}\r\n{ek}Content-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
            http_durum_aciklamasi(durum),
            govde.len(),
            guvenlik_basliklari
        );
        (baslik, govde)
    }
    /// RFC-0047 C (ADR-182): 204 gövde, `Content-Type` ve `Content-Length`
    /// taşımaz (RFC 9110 §6.4.1, §8.6); program gövdesi yazılmaz.
    fn bos_204_basligi(&mut self) -> String {
        let guvenlik_basliklari = self.guvenlik_basliklari();
        self.durum_cerezlerini_at();
        format!("HTTP/1.1 204 No Content\r\n{guvenlik_basliklari}Connection: close\r\n\r\n")
    }
    /// Rota yanıt taslağını bırakır: istek transaction'ı açıksa ilk taslak
    /// kazanır (commit/geri alma sonra yazar), değilse hemen yazılır.
    fn web_taslagini_birak(&mut self, taslak: WebYanitTaslagi) {
        if self.web_istek_yedegi.is_some() {
            if self.bekleyen_web_yaniti.is_none() {
                self.bekleyen_web_yaniti = Some(taslak);
            }
            return;
        }
        let _ = self.web_yanit_taslagini_yaz(taslak);
    }
    /// RFC-0047 C (ADR-182): durum satırı kapalı kümeden; başlık kümesi aynı.
    fn turlu_yanit_basligi(&mut self, icerik_turu: &str, durum: u16, uzunluk: usize) -> String {
        let guvenlik = dosya_guvenlik_basliklari(self.guvenli_proxy_origin().is_some());
        let cerezler = self.cerez_basliklarini_al();
        let aciklama = http_durum_aciklamasi(durum);
        format!(
            "HTTP/1.1 {durum} {aciklama}\r\nContent-Type: {icerik_turu}\r\nContent-Length: {uzunluk}\r\n{cerezler}{guvenlik}Connection: close\r\n\r\n"
        )
    }
    fn dosya_taslagini_yaz(
        &mut self,
        mut akis: web_metrikleri::Akis,
        head: bool,
        yanit: DosyaYaniti,
    ) -> YanitTeslimi {
        let guvenlik = dosya_guvenlik_basliklari(self.guvenli_proxy_origin().is_some());
        let cerezler = self.cerez_basliklarini_al();
        let baslik = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Disposition: {}\r\n{}{}Connection: close\r\n\r\n",
            yanit.icerik_turu, yanit.uzunluk, yanit.disposition, cerezler, guvenlik
        );
        let result = dosya_yanitini_akit(&mut akis, baslik.as_bytes(), yanit, head);
        akis.metrik_yanit(200, result.is_ok());
        match result {
            Ok(()) => YanitTeslimi::Yazildi,
            Err(hata) => self.istemci_kopmasini_gunlukle(200, &hata),
        }
    }
    /// W1/K-327: socket yazım hatası istek kapsamlıdır; operatöre tek satır.
    fn istemci_kopmasini_gunlukle(&self, durum: u16, hata: &std::io::Error) -> YanitTeslimi {
        let istek = self
            .son_istek
            .as_ref()
            .map(|(yontem, hedef)| (yontem.as_str(), hedef.as_str()));
        let satir = dil::yorumlayici::yanit_kopmasi_gunluk_satiri(durum, &hata.to_string(), istek);
        eprintln!("{satir}");
        YanitTeslimi::IstemciKoptu
    }
    /// İstemci kimliği, oturum ve uç nokta oran sınırı kapısı. Başarıda
    /// `çerez ...` satırını (boşsa boş metin) döndürür; hata yanıtı
    /// gönderildiyse web transaction taslağını geri alıp `None` döner.
    fn web_istegini_baslat(
        &mut self,
        akis: &mut impl WebTasima,
        baslik: &HttpIstekBasligi<'_>,
        es: std::net::SocketAddr,
        https: bool,
    ) -> Option<String> {
        let yontem = baslik.yontem();
        let hedef = baslik.hedef();
        let head = yontem.eq_ignore_ascii_case("HEAD");
        let istemci_kimligi = if let Some(origin) = self.beklenen_origin() {
            // RFC-0047: DAV Origin zorunluluğundan muaftır (yabancı Origin önce 403).
            let muaf = self.makine_istegi || self.dav_istegi.is_some();
            match guvenli_proxy_istegini_denetle(baslik, origin, yontem, muaf) {
                Ok(kimlik) => kimlik,
                Err((durum, mesaj)) => {
                    ham_http_hatasi_gonder(akis, durum, mesaj, head, true);
                    return None;
                }
            }
        } else {
            es.ip().to_string()
        };
        // Cookie başlığı "çerez ..." satırı olarak taşınır (K-052).
        let cerez_degerleri = baslik.baslik_degerleri("Cookie");
        if cerez_degerleri.len() > 1 {
            ham_http_hatasi_gonder(
                akis,
                400,
                "birden çok Cookie başlığı reddedildi",
                head,
                https,
            );
            return None;
        }
        // K-405: makine ucu çerezi hiç okumaz; oturum anonim, kayar yenileme yok.
        let cerez = match self.makine_istegi || self.dav_istegi.is_some() {
            true => "",
            false => cerez_degerleri.first().copied().unwrap_or_default(),
        };
        let oturum = cerez
            .split(';')
            .filter_map(|parca| parca.trim().split_once('='))
            .find_map(|(ad, deger)| (ad == self.oturum_cerez_adi()).then_some(deger.trim()));
        let an = web_duvar_saati_ms();
        self.web_istek_yedegi = Some(WebIstekYedegi {
            bekleyen_cerezler: self.bekleyen_cerezler.clone(),
            bekleyen_silinen_cerezler: self.bekleyen_silinen_cerezler.clone(),
        });
        self.bekleyen_web_yaniti = None;
        let baslatma = self
            .web_guvenligi
            .istegi_baslat_kimlikle(oturum, &istemci_kimligi, an);
        self.kayar_oturum_belirteci = self
            .web_guvenligi
            .kayar_cerez_omru()
            .and(oturum)
            .filter(|deger| dil::web_guvenligi::cerez_degeri_gecerli(deger))
            .map(str::to_string);
        if let Err(hata) = baslatma {
            ham_http_hatasi_gonder(
                akis,
                503,
                &format!("web güvenlik deposuna erişilemedi: {hata}"),
                head,
                https,
            );
            self.web_istek_yedegi = None;
            return None;
        }
        self.ucnokta_oran_siniri(akis, yontem, hedef, an, head, https)?;
        Some(if cerez.is_empty() {
            String::new()
        } else {
            format!("çerez {}\n", cerez)
        })
    }
    /// Uç nokta (yöntem + sorgusuz yol) oran sınırı kovası; makine ucu dahil
    /// her rota kendi kovasındadır. Red yanıtı yazıldıysa `None`.
    fn ucnokta_oran_siniri(
        &mut self,
        akis: &mut impl WebTasima,
        yontem: &str,
        hedef: &str,
        an: i64,
        head: bool,
        https: bool,
    ) -> Option<()> {
        let kapsam = format!(
            "{} {}",
            yontem.to_ascii_uppercase(),
            hedef.split('?').next().unwrap_or(hedef)
        );
        match self.web_guvenligi.rate_limit_artir(
            dil::web_guvenligi::RateLimitTuru::Ucnokta,
            &kapsam,
            an,
        ) {
            Ok(karar) if karar.izinli => {}
            Ok(_) => {
                if let Some(sink) = &self.metrik {
                    sink.rate_reject();
                }
                ham_http_hatasi_gonder(akis, 429, "uç nokta oran sınırı aşıldı", head, https);
                self.web_guvenligi.istegi_geri_al();
                self.web_istek_yedegi = None;
                return None;
            }
            Err(hata) => {
                ham_http_hatasi_gonder(
                    akis,
                    503,
                    &format!("oran sınırı deposuna erişilemedi: {hata}"),
                    head,
                    https,
                );
                self.web_guvenligi.istegi_geri_al();
                self.web_istek_yedegi = None;
                return None;
            }
        }
        Some(())
    }
}

fn guvenlik_basliklari(https: bool) -> String {
    let mut sonuc = String::from(
        "Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nPermissions-Policy: camera=(), microphone=(), geolocation=()\r\nContent-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'\r\n",
    );
    sonuc.push_str("X-Zee-Build: ");
    sonuc.push_str(dil::surum::json());
    sonuc.push_str("\r\n");
    if https {
        sonuc.push_str("Strict-Transport-Security: max-age=31536000\r\n");
    }
    sonuc
}

/// K-335: önbellek izni yalnız çağıranın Set-Cookie'siz, oturuma dokunmamış
/// 200 GET/HEAD yanıtı için `Some` geçirdiği durumda `no-store`u değiştirir.
/// `max-age=0` tarayıcı önbelleğini kapalı tutar; ömür yalnız paylaşılan
/// önbelleğe (CDN/ters vekil) `s-maxage` ile verilir.
fn onbellek_basligini_uygula(basliklar: String, saniye: Option<u32>) -> String {
    match saniye {
        Some(saniye) => basliklar.replacen(
            "Cache-Control: no-store\r\n",
            &format!("Cache-Control: public, max-age=0, s-maxage={saniye}\r\n"),
            1,
        ),
        None => basliklar,
    }
}

/// Bir HTML/dize parçasındaki öznitelik taşımayan satır içi `<script>`
/// gövdeleri. Tarayıcı gibi ilk `</script>` kapanışında biter; derleme
/// zamanı değişmez taraması ile yanıt gövdesi taraması aynı kuralı kullanır.
fn satir_ici_betikler(metin: &str) -> Vec<&str> {
    let mut betikler = Vec::new();
    let mut kalan = metin;
    while let Some(acilis) = kalan.find("<script>") {
        let script_sonrasi = &kalan[acilis + "<script>".len()..];
        let Some(kapanis) = script_sonrasi.find("</script>") else {
            break;
        };
        betikler.push(&script_sonrasi[..kapanis]);
        kalan = &script_sonrasi[kapanis + "</script>".len()..];
    }
    betikler
}

fn betik_ozeti(betik: &str) -> String {
    use sha2::{Digest, Sha256};
    base64_kodla(&Sha256::digest(betik.as_bytes()))
}

/// K-379: derlenen her kaynak birimindeki her dize değişmezinin (lexer'ın
/// kaçışları çözülmüş değeri) içinde tam duran satır içi betiklerin özetleri.
/// Çalışma zamanı değerleri (istek alanı, dosya, veritabanı, birleştirme
/// sonucu) ve `test` bloklarındaki değişmezler bu kümeye giremez; yansıyan
/// betik bu yüzden CSP iznini alamaz.
fn kaynak_betik_ozetleri<'a>(
    kaynaklar: impl IntoIterator<Item = &'a str>,
) -> std::collections::BTreeSet<String> {
    let mut ozetler = std::collections::BTreeSet::new();
    for kaynak in kaynaklar {
        // Derlenen birim sözcüklenebilmiştir; okunamayan bir kaynak izin vermez.
        let Ok(tokenlar) = dil::faz::KaynakMetni::yeni(kaynak).sozcukle() else {
            continue;
        };
        // `test` blokları (parser'daki gibi: derinlik 0'da satır başı `test`
        // kelimesi ve girintili gövdesi) yanıt üretmez; içlerindeki XSS
        // vektörü değişmezleri güvenilir sayılmaz.
        let mut derinlik = 0usize;
        let mut satir_basi = true;
        let mut test_blogu = false;
        for token in tokenlar.tokenlar() {
            use dil::sozcukleyici::TokenTur;
            match &token.tur {
                TokenTur::Girinti => derinlik += 1,
                TokenTur::Cikinti => derinlik = derinlik.saturating_sub(1),
                TokenTur::SatirSonu | TokenTur::DosyaSonu => {}
                tur => {
                    if satir_basi && derinlik == 0 {
                        test_blogu = matches!(tur, TokenTur::Kelime(kelime) if kelime == "test");
                    }
                    if let TokenTur::Metin(metin) = tur {
                        if !test_blogu {
                            ozetler.extend(satir_ici_betikler(metin).into_iter().map(betik_ozeti));
                        }
                    }
                }
            }
            satir_basi = matches!(
                token.tur,
                dil::sozcukleyici::TokenTur::SatirSonu
                    | dil::sozcukleyici::TokenTur::Girinti
                    | dil::sozcukleyici::TokenTur::Cikinti
            );
        }
    }
    ozetler
}

/// K-379: yalnız `guvenilir` kümesindeki (kaynak değişmezi) betik özetleri
/// `script-src`'ye girer; gövdedeki öteki satır içi betikler CSP ile engellenir.
/// İlk engellenen betikte operatöre içeriksiz tek bir uyarı yazılır.
fn html_guvenlik_basliklari(
    https: bool,
    govde: &str,
    guvenilir: Option<&std::collections::BTreeSet<String>>,
) -> String {
    static UYARILDI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let mut script_kaynaklari = String::from(" 'self'");
    let mut eklenen = std::collections::BTreeSet::new();
    for betik in satir_ici_betikler(govde) {
        let ozet = betik_ozeti(betik);
        if !guvenilir.is_some_and(|kume| kume.contains(&ozet)) {
            if !UYARILDI.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(
                    "UYARI K-379: yanıtta kaynak dize değişmezinden gelmeyen satır içi <script> var; CSP çalıştırmaz (betiği tek bir değişmeze ya da statik dosyaya taşıyın)."
                );
            }
            continue;
        }
        if eklenen.insert(ozet.clone()) {
            script_kaynaklari.push_str(" 'sha256-");
            script_kaynaklari.push_str(&ozet);
            script_kaynaklari.push('\'');
        }
    }

    let mut basliklar = guvenlik_basliklari(https);
    let eski = "Content-Security-Policy: default-src 'self';";
    let yeni = format!(
        "Content-Security-Policy: default-src 'self'; script-src{};",
        script_kaynaklari
    );
    basliklar = basliklar.replacen(eski, &yeni, 1);
    basliklar
}

fn tek_http_basligi<'a>(istek: &'a HttpIstekBasligi<'a>, ad: &str) -> Option<&'a str> {
    let degerler = istek.baslik_degerleri(ad);
    (degerler.len() == 1).then(|| degerler[0])
}

fn guvenilir_proxy_esi_mi(es: std::net::SocketAddr) -> bool {
    es.ip().is_loopback()
}

/// K-400: deneysel web'in reddettiği Host'a ve operatöre verilen öneri.
const DENEYSEL_HOST_RET: &str = "deneysel web yalnız localhost Host'una yanıt verir (localhost, *.localhost, 127.0.0.0/8, [::1]); yayın için `--web-proxy https://<alan> --web-worker-port <kapı>` kullanın";
const DENEYSEL_URETIM_ONERISI: &str = "üretim için `dil çalıştır --web-proxy https://<alan> --web-worker-port <kapı> [--web-isci-sayisi N --web-systemd-soketi]` kullanın";

/// K-400: Host otoritesi (isteğe bağlı kapıyla) loopback adı mı? `localhost`,
/// `*.localhost` (RFC 6761), noktalı ondalık 127.0.0.0/8 ve `[::1]` kabul;
/// başka her ad (DNS rebinding'de saldırganın alanı, tünelin public adı) ret.
fn deneysel_host_yerel_mi(host: &str) -> bool {
    fn kapi_gecerli(kapi: &str) -> bool {
        !kapi.is_empty()
            && kapi.len() <= 5
            && kapi.bytes().all(|b| b.is_ascii_digit())
            && kapi.parse::<u32>().is_ok_and(|k| (1..=65535).contains(&k))
    }
    if let Some(kalan) = host.strip_prefix('[') {
        let Some((ip, son)) = kalan.split_once(']') else {
            return false;
        };
        let kapi_uygun = son.is_empty() || son.strip_prefix(':').is_some_and(kapi_gecerli);
        return kapi_uygun
            && ip
                .parse::<std::net::Ipv6Addr>()
                .is_ok_and(|ip| ip.is_loopback());
    }
    let ad = match host.split_once(':') {
        Some((ad, kapi)) if kapi_gecerli(kapi) => ad,
        Some(_) => return false,
        None => host,
    };
    if let Ok(ip) = ad.parse::<std::net::Ipv4Addr>() {
        return ip.is_loopback();
    }
    let ad = ad.to_ascii_lowercase();
    let etiketler_gecerli = ad
        .split('.')
        .all(|e| !e.is_empty() && e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    etiketler_gecerli && (ad == "localhost" || ad.ends_with(".localhost"))
}

/// K-400: deneysel web isteği yalnız tek ve loopback Host'la kabul edilir.
fn deneysel_istegini_denetle(istek: &HttpIstekBasligi<'_>) -> Result<(), (u16, &'static str)> {
    let host = tek_http_basligi(istek, "Host").ok_or((400, "tek bir Host başlığı gerekli"))?;
    if deneysel_host_yerel_mi(host) {
        Ok(())
    } else {
        Err((421, DENEYSEL_HOST_RET))
    }
}

/// K-400: ilk Host reddinde süreç başına bir kez operatör uyarısı (Host
/// değeri saldırgan girdisidir, yazılmaz).
fn deneysel_host_reddini_gunlukle() {
    static UYARILDI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !UYARILDI.swap(true, std::sync::atomic::Ordering::Relaxed) {
        eprintln!(
            "UYARI: deneysel web localhost dışı Host taşıyan isteği 421 ile reddetti (DNS rebinding ya da proxy/tünel arkasında yayın denemesi); {DENEYSEL_URETIM_ONERISI}."
        );
    }
}

/// K-400: loopback dışı eşe verilen 403 iletisi kipe göre seçilir.
fn loopback_disi_es_mesaji(https: bool) -> &'static str {
    if https {
        "güvenilir proxy bağlantısı loopback üzerinden gelmeli"
    } else {
        "deneysel web yalnız loopback bağlantısı kabul eder"
    }
}

/// K-400: deneysel web isteği Host denetiminden geçmezse ham hata yanıtını
/// yazar ve `true` döner; çağıran bağlantıyı rotaya ulaştırmadan bırakır.
fn deneysel_istegi_reddet(
    akis: &mut impl WebTasima,
    baslik: &HttpIstekBasligi<'_>,
    https: bool,
) -> bool {
    let Err((durum, mesaj)) = deneysel_istegini_denetle(baslik) else {
        return false;
    };
    if durum == 421 {
        deneysel_host_reddini_gunlukle();
    }
    let head = baslik.yontem().eq_ignore_ascii_case("HEAD");
    ham_http_hatasi_gonder(akis, durum, mesaj, head, https);
    true
}

/// K-405: makine ucu (`makine`) Host/Forwarded/HTTPS kapısından geçer ama
/// Origin istemez; ortam kimlik bilgisi taşımadığı için CSRF etkisi yoktur.
fn guvenli_proxy_istegini_denetle(
    istek: &HttpIstekBasligi<'_>,
    origin: &AgHedefi,
    yontem: &str,
    makine: bool,
) -> Result<String, (u16, &'static str)> {
    let host = tek_http_basligi(istek, "Host").ok_or((400, "tek bir Host başlığı gerekli"))?;
    if AgHedefi::https_otoritesinden(host).as_ref() != Ok(origin) {
        return Err((400, "Host güvenli web origin'iyle eşleşmiyor"));
    }
    let forwarded_degerleri = istek.baslik_degerleri("Forwarded");
    let forwarded = match forwarded_degerleri.as_slice() {
        [] => return Err((426, "güvenilir Forwarded başlığı gerekli")),
        [deger] => *deger,
        _ => return Err((400, "Forwarded başlığı yinelenemez")),
    };
    if forwarded.contains(',') {
        return Err((400, "Forwarded yalnız tek güvenilir proxy halkası taşımalı"));
    }
    let mut istemci = None;
    let mut proto = None;
    let mut forwarded_host = None;
    for alan in forwarded.split(';') {
        let (ad, deger) = alan
            .trim()
            .split_once('=')
            .ok_or((400, "Forwarded parametresi geçersiz"))?;
        let hedef = if ad.eq_ignore_ascii_case("for") {
            &mut istemci
        } else if ad.eq_ignore_ascii_case("proto") {
            &mut proto
        } else if ad.eq_ignore_ascii_case("host") {
            &mut forwarded_host
        } else {
            continue;
        };
        if hedef.replace(deger.trim()).is_some() {
            return Err((400, "Forwarded parametresi yinelenemez"));
        }
    }
    if !proto.is_some_and(|deger| deger.eq_ignore_ascii_case("https")) {
        return Err((426, "güvenli web profili HTTPS gerektiriyor"));
    }
    let forwarded_host = forwarded_host.map(|host| host.trim_matches('"'));
    if forwarded_host
        .and_then(|host| AgHedefi::https_otoritesinden(host).ok())
        .as_ref()
        != Some(origin)
    {
        return Err((400, "Forwarded host güvenli web origin'iyle eşleşmiyor"));
    }
    let istemci = istemci.ok_or((400, "Forwarded for istemci kimliği gerekli"))?;
    let istemci = istemci.trim_matches('"');
    let istemci = istemci
        .strip_prefix('[')
        .and_then(|deger| deger.strip_suffix(']'))
        .unwrap_or(istemci);
    let istemci = istemci
        .parse::<std::net::IpAddr>()
        .map_err(|_| (400, "Forwarded for kanonik IP adresi olmalı"))?;
    let guvenli_yontem = makine
        || matches!(
            yontem.to_ascii_uppercase().as_str(),
            "GET" | "HEAD" | "OPTIONS"
        );
    if !guvenli_yontem {
        let gelen = tek_http_basligi(istek, "Origin")
            .ok_or((403, "durum değiştiren istek Origin başlığı istiyor"))?;
        if AgHedefi::https_origininden(gelen).as_ref() != Ok(origin) {
            return Err((403, "Origin güvenli web origin'iyle eşleşmiyor"));
        }
    }
    Ok(istemci.to_string())
}

fn ham_http_hatasi_gonder(
    akis: &mut impl WebTasima,
    durum: u16,
    mesaj: &str,
    head: bool,
    https: bool,
) {
    let aciklama = http_durum_aciklamasi(durum);
    let govde = mesaj.as_bytes();
    let basliklar = guvenlik_basliklari(https);
    let mut yanit = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n",
        durum,
        aciklama,
        govde.len(),
        basliklar
    )
    .into_bytes();
    if !head {
        yanit.extend_from_slice(govde);
    }
    let ok = yanit_butcesiyle_yaz(akis, &yanit).is_ok();
    akis.metrik_yanit(durum, ok);
    if ok {
        istek_artigini_bosalt(akis, HTTP_ISTEK_ARTIGI_SURESI, HTTP_ISTEK_ARTIGI_BAYTI);
    }
}

/// K-374: ham red yanıtı (413, 431, 400, 408, 403, 429, 503…) çoğu kez istek
/// gövdesi ya da başlığın kalanı okunmadan yazılır. Alım tamponunda okunmamış
/// bayt varken soket kapanırsa çekirdek FIN yerine RST gönderir ve istemci
/// henüz okumadığı yanıtı kaybeder (curl 000, tarayıcı "bağlantı sıfırlandı").
/// Bu yüzden yazma yönü kapatılır (yanıt + FIN istemciye gider), ardından
/// istemcinin gönderdikleri en çok `sure` boyunca ve `bayt` kadar okunup
/// atılır; EOF, hata, süre ya da bayt sınırında bağlantı kapanır. Bütçe
/// mutlaktır: veri damlatan istemci işçiyi `sure`den uzun tutamaz.
fn istek_artigini_bosalt(akis: &mut impl WebTasima, sure: std::time::Duration, bayt: usize) {
    if akis.yazmayi_kapat().is_err() || akis.set_nonblocking(false).is_err() {
        return;
    }
    let son_tarih = std::time::Instant::now() + sure;
    let mut kalan = bayt;
    let mut tampon = [0u8; 16 * 1024];
    while kalan > 0 {
        let sinir = kalan.min(tampon.len());
        match son_tarihli_soket_oku(akis, &mut tampon[..sinir], son_tarih) {
            Ok(0) | Err(_) => return,
            Ok(okunan) => kalan -= okunan,
        }
    }
}

/// K-391 (ADR-168): multipart gövdesinde gerçekten alınmış `okunan` baytın
/// kazandırdığı ek okuma süresi (`okunan / 128 KiB/s`, K-372 yazım tabanıyla
/// aynı hız). Taban 10 sn mutlak bütçeye eklenir; bayt damlatan istemci
/// pratikte süre kazanmaz, en büyük gövde (16 MiB + 1 MiB) ≤ 136 sn ekler.
fn kazanilmis_okuma_suresi(okunan: usize) -> std::time::Duration {
    let hiz = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .http()
        .yanit_yazim_alt_hizi();
    let us = (okunan as u128).saturating_mul(1_000_000) / u128::from(hiz);
    std::time::Duration::from_micros(u64::try_from(us).unwrap_or(u64::MAX))
}

/// K-391: multipart okuması; taban son tarihe o ana dek alınan baytın
/// kazandırdığı süre eklenir (damlatılan bayt pratikte süre kazanmaz).
fn kazanilmis_butceyle_oku(
    akis: &mut impl WebTasima,
    tampon: &mut [u8],
    son_tarih: std::time::Instant,
    okunan: usize,
) -> std::io::Result<usize> {
    son_tarihli_soket_oku(akis, tampon, son_tarih + kazanilmis_okuma_suresi(okunan))
}

/// K-372: `bayt` uzunluğundaki yanıtın yazılabileceği mutlak süre:
/// `istek_okuma_saniyesi` artı `yanit_yazim_alt_hizi` ile aktarım süresi.
fn yanit_yazim_butcesi(bayt: usize) -> std::time::Duration {
    let http = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.http();
    let aktarim_us =
        (bayt as u128).saturating_mul(1_000_000) / u128::from(http.yanit_yazim_alt_hizi());
    HTTP_ISTEK_OKUMA_SURESI
        + std::time::Duration::from_micros(u64::try_from(aktarim_us).unwrap_or(u64::MAX))
}

fn yanit_butcesiyle_yaz(akis: &mut impl WebTasima, veri: &[u8]) -> std::io::Result<()> {
    let son_tarih = std::time::Instant::now() + yanit_yazim_butcesi(veri.len());
    son_tarihli_yaz(akis, veri, son_tarih, HTTP_ISTEK_OKUMA_SURESI)
}

/// K-372: yanıtı mutlak `son_tarih` içinde yazar; ayrıca `ilerlemesiz`
/// boyunca tek bayt ilerlemezse keser (eski syscall başına socket zaman
/// aşımının karşılığı). Socket zaman aşımı kısmi ilerlemeyle yenilendiği ve
/// Darwin'de tek çağrı ilerledikçe süresini aşabildiği için yazım nonblocking
/// yapılır; `WouldBlock` beklemesi (Unix'te `poll`) son tarihe kırpılır.
/// Bağlantı yanıttan sonra kapandığından nonblocking kip geri alınmaz.
fn son_tarihli_yaz(
    akis: &mut impl WebTasima,
    mut veri: &[u8],
    son_tarih: std::time::Instant,
    ilerlemesiz: std::time::Duration,
) -> std::io::Result<()> {
    akis.set_nonblocking(true)?;
    let mut son_ilerleme = std::time::Instant::now();
    while !veri.is_empty() {
        match akis.write(veri) {
            Ok(0) => return Err(std::io::ErrorKind::WriteZero.into()),
            Ok(yazilan) => {
                veri = &veri[yazilan..];
                son_ilerleme = std::time::Instant::now();
                if !veri.is_empty() && son_ilerleme >= son_tarih {
                    return Err(yanit_butcesi_doldu());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                let simdi = std::time::Instant::now();
                let durgun_son = son_ilerleme + ilerlemesiz;
                if simdi >= son_tarih {
                    return Err(yanit_butcesi_doldu());
                }
                if simdi >= durgun_son {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        format!("yanıt yazımı {} sn ilerlemedi", ilerlemesiz.as_secs()),
                    ));
                }
                akis.yazilabilir_bekle(son_tarih.min(durgun_son) - simdi)?;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// K-378: yerel (ağdan önce) ek reddinin iç öneki; kullanıcıya görünmez.
const YEREL_EK_REDDI: &str = "\u{0}yerel-ek:";

/// K-378: ağa çıkmadan verilen yerel ek reddi sır taşımayan sabit nedeniyle
/// ayrılır; SMTP/URL/kimlik hataları maskeli kalır (K-236).
fn mime_hatasini_maskele(hata: String) -> String {
    match hata.strip_prefix(YEREL_EK_REDDI) {
        Some(neden) => format!(
            "{}{neden}); ağa çıkılmadı, otomatik tekrar yok",
            dil::eposta::MIME_EK_REDDI_ONEKI
        ),
        None => {
            "MIME e-posta gönderilemedi; sır içeren ayrıntılar gizlendi; otomatik tekrar yok".into()
        }
    }
}

/// K-378: dosya yanıtının güvenlik başlıkları. Kullanıcı kaynaklı dosya
/// origin'de belge/betik olarak yorumlanamaz: CSP `default-src 'none';
/// sandbox`, `Cross-Origin-Resource-Policy: same-origin`; `nosniff` ve
/// `no-store` ortak başlıklardan gelir.
fn dosya_guvenlik_basliklari(https: bool) -> String {
    let ortak = guvenlik_basliklari(https);
    let mut sonuc = String::with_capacity(ortak.len());
    for satir in ortak.split_inclusive("\r\n") {
        if satir.starts_with("Content-Security-Policy:") {
            sonuc.push_str("Content-Security-Policy: default-src 'none'; sandbox\r\n");
            sonuc.push_str("Cross-Origin-Resource-Policy: same-origin\r\n");
        } else {
            sonuc.push_str(satir);
        }
    }
    sonuc
}

/// K-378: başlığı ve dosyayı tek mutlak K-372 bütçesiyle (`10 sn + bayt /
/// 128 KiB/s`) 16 KiB parçalarla akıtır; gövde belleğe alınmaz. Dosya akış
/// sırasında kısalır ya da son parçada uzunluğu değişmiş görünürse yazım
/// kesilir: istemci eksik `Content-Length` görür, başarı sayılmaz.
fn dosya_yanitini_akit(
    akis: &mut impl WebTasima,
    baslik: &[u8],
    yanit: DosyaYaniti,
    head: bool,
) -> std::io::Result<()> {
    use std::io::Read;

    let govde = if head { 0 } else { yanit.uzunluk };
    let toplam = (baslik.len() as u64).saturating_add(govde);
    let son_tarih = std::time::Instant::now()
        + yanit_yazim_butcesi(usize::try_from(toplam).unwrap_or(usize::MAX));
    son_tarihli_yaz(akis, baslik, son_tarih, HTTP_ISTEK_OKUMA_SURESI)?;
    let DosyaYaniti { mut dosya, .. } = yanit;
    let mut kalan = govde;
    let mut tampon = vec![0u8; 16 * 1024];
    while kalan > 0 {
        let istenen = usize::try_from(kalan.min(tampon.len() as u64)).unwrap_or(tampon.len());
        let okunan = loop {
            match dosya.read(&mut tampon[..istenen]) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                sonuc => break sonuc?,
            }
        };
        if okunan == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "dosya yanıt sırasında kısaldı",
            ));
        }
        kalan -= okunan as u64;
        if kalan == 0 && dosya.metadata()?.len() != govde {
            return Err(std::io::Error::other("dosya yanıt sırasında değişti"));
        }
        son_tarihli_yaz(akis, &tampon[..okunan], son_tarih, HTTP_ISTEK_OKUMA_SURESI)?;
    }
    Ok(())
}

fn yanit_butcesi_doldu() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::TimedOut, "yanıt yazım bütçesi doldu")
}

fn http_durum_aciklamasi(durum: u16) -> &'static str {
    match durum {
        // RFC-0047 C (ADR-182): programın yazabildiği başarı ve DAV durumları.
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        207 => "Multi-Status",
        409 => "Conflict",
        412 => "Precondition Failed",
        415 => "Unsupported Media Type",
        501 => "Not Implemented",
        400 => "Bad Request",
        408 => "Request Timeout",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        421 => "Misdirected Request",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        426 => "Upgrade Required",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Error",
    }
}

fn son_tarihli_soket_oku(
    akis: &mut impl WebTasima,
    tampon: &mut [u8],
    son_tarih: std::time::Instant,
) -> std::io::Result<usize> {
    loop {
        let kalan = son_tarih
            .checked_duration_since(std::time::Instant::now())
            .filter(|sure| !sure.is_zero())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::TimedOut, "son tarih doldu"))?;
        akis.set_read_timeout(Some(kalan))?;
        match akis.read(tampon) {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            result => return result,
        }
    }
}

fn zaman_asimi_mi(hata: &std::io::Error) -> bool {
    matches!(
        hata.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    )
}

fn istek_zaman_asimi_gonder(akis: &mut impl WebTasima, https: bool) {
    ham_http_hatasi_gonder(
        akis,
        408,
        &format!(
            "istek {} saniyede tamamlanmadı",
            HTTP_ISTEK_OKUMA_SURESI.as_secs()
        ),
        false,
        https,
    );
}

/// İstek başlıklarını tek son tarih ve başlık byte sınırı içinde okur.
/// Başarıda okunan tamponu ve gövdenin başladığı konumu döndürür; hata yanıtı
/// gönderildiyse ya da bağlantı sessizce düştüyse `None` döner.
fn istek_basliklarini_oku(
    akis: &mut impl WebTasima,
    son_tarih: std::time::Instant,
    https: bool,
) -> Option<(Vec<u8>, usize)> {
    let baslik_siniri = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .http()
        .istek_baslik_bayti();
    let mut tampon = Vec::with_capacity(baslik_siniri);
    loop {
        match baslik_sonunu_bul(&tampon) {
            Ok(Some(yer)) => return Some((tampon, yer)),
            Ok(None) => {}
            Err(hata) => {
                ham_http_hatasi_gonder(akis, 400, &hata.to_string(), false, https);
                return None;
            }
        }
        if tampon.len() >= baslik_siniri {
            ham_http_hatasi_gonder(
                akis,
                431,
                &format!(
                    "istek başlıkları {} KiB sınırını aşıyor",
                    baslik_siniri / 1024
                ),
                false,
                https,
            );
            return None;
        }
        let mut parca = [0u8; 4096];
        let sinir = (baslik_siniri - tampon.len()).min(parca.len());
        match son_tarihli_soket_oku(akis, &mut parca[..sinir], son_tarih) {
            Ok(0) => return None,
            Ok(okunan) => tampon.extend_from_slice(&parca[..okunan]),
            Err(hata) if zaman_asimi_mi(&hata) => {
                istek_zaman_asimi_gonder(akis, https);
                return None;
            }
            Err(_) => return None,
        }
    }
}

/// İstek gövdesinin taşınma biçimi.
enum GovdeTuru {
    /// UTF-8 URL-form/metin, 64 KiB.
    Metin,
    /// spec/26 `application/octet-stream`, 16 MiB, diske akar.
    Ikili,
    /// K-378: proje bildirimiyle açılmış `multipart/form-data` (sınır).
    CokParcali(String),
}

/// K-391 (ADR-168): gövde aşımı rotasının yalnız 200 metin/HTML yanıtı 413
/// olarak gider; başka her yanıt düz 413 metnine döner. İkinci değer aşım
/// yanıtı mı (özgün gövde okunmadı: yazımdan sonra K-374 boşaltması).
fn govde_asimi_taslagi(asim: Option<String>, taslak: WebYanitTaslagi) -> (WebYanitTaslagi, bool) {
    match (asim, taslak) {
        (None, taslak) => (taslak, false),
        (Some(_), taslak @ WebYanitTaslagi::Govde(_)) => (taslak, true),
        (Some(mesaj), _) => (WebYanitTaslagi::Durum(413, mesaj), true),
    }
}

/// K-391 (ADR-168): gövde okumasının reddi. `Asim` gövde boyutu kaynaklı
/// 413'tür ve henüz yazılmamıştır: çağıran ham 413'ü ya da proje
/// `gövde_aşımı_rotası`nı seçer. `Gonderildi` yanıtı zaten yazmıştır.
#[derive(Debug)]
enum GovdeReddi {
    Gonderildi,
    Asim { sinir: usize, mesaj: String },
}

impl GovdeReddi {
    /// `Asim`ı ham 413 olarak yazar (aşım rotası yoksa).
    fn ham_gonder(self, akis: &mut impl WebTasima, head: bool, https: bool) {
        if let GovdeReddi::Asim { mesaj, .. } = self {
            ham_http_hatasi_gonder(akis, 413, &mesaj, head, https);
        }
    }
}

/// K-378: multipart yolu yalnız güvenli olmayan yöntemde ve tek
/// `multipart/form-data` Content-Type ile seçilir.
fn cok_parcali_istegi_mi(baslik: &HttpIstekBasligi<'_>) -> bool {
    let yontem = baslik.yontem();
    let turler = baslik.baslik_degerleri("Content-Type");
    !yontem.eq_ignore_ascii_case("GET")
        && !yontem.eq_ignore_ascii_case("HEAD")
        && turler.len() == 1
        && turler[0]
            .split(';')
            .next()
            .is_some_and(|tur| tur.trim().eq_ignore_ascii_case("multipart/form-data"))
}

/// Content-Type ve Content-Length zarfını doğrular. Başarıda gövdenin
/// taşınma biçimini ve beklenen byte sayısını döndürür. `cok_parcali`
/// yalnız proje `çok_parçalı_yükleme` bildirimiyle doğrudur (K-378).
fn govde_zarfini_denetle(
    akis: &mut impl WebTasima,
    baslik: &HttpIstekBasligi<'_>,
    ilk_govde_uzunlugu: usize,
    https: bool,
    cok_parcali: bool,
    form_butcesi: usize,
) -> Result<(GovdeTuru, usize), GovdeReddi> {
    let head = baslik.yontem().eq_ignore_ascii_case("HEAD");
    let icerik_turleri = baslik.baslik_degerleri("Content-Type");
    if icerik_turleri.len() > 1 {
        ham_http_hatasi_gonder(
            akis,
            400,
            "birden çok Content-Type başlığı reddedildi",
            false,
            https,
        );
        return Err(GovdeReddi::Gonderildi);
    }
    let binary_yukleme = icerik_turleri
        .first()
        .is_some_and(|deger| deger.eq_ignore_ascii_case("application/octet-stream"));
    let govde_turu = if binary_yukleme {
        GovdeTuru::Ikili
    } else if cok_parcali && cok_parcali_istegi_mi(baslik) {
        match web_cok_parcali::siniri_ayristir(icerik_turleri[0]) {
            Ok(Some(sinir)) => GovdeTuru::CokParcali(sinir),
            Ok(None) => GovdeTuru::Metin,
            Err(red) => {
                ham_http_hatasi_gonder(akis, red.durum, &red.mesaj, head, https);
                return Err(GovdeReddi::Gonderildi);
            }
        }
    } else {
        GovdeTuru::Metin
    };
    let http_siniri = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.http();
    let govde_siniri = match govde_turu {
        GovdeTuru::Ikili => http_siniri.yukleme_bayti(),
        // Dosya tavanı + metin alanları ve parça başlıkları için zarf payı.
        GovdeTuru::CokParcali(_) => http_siniri.yukleme_bayti() + form_butcesi,
        GovdeTuru::Metin => form_butcesi,
    };
    let beklenen = baslik.govde_uzunlugu();
    if beklenen > govde_siniri {
        return Err(GovdeReddi::Asim {
            sinir: govde_siniri,
            mesaj: format!("istek gövdesi {} KiB sınırını aşıyor", govde_siniri / 1024),
        });
    }
    if ilk_govde_uzunlugu > beklenen {
        ham_http_hatasi_gonder(
            akis,
            400,
            "Content-Length sonrasında fazladan istek baytı var",
            head,
            https,
        );
        return Err(GovdeReddi::Gonderildi);
    }
    Ok((govde_turu, beklenen))
}

/// K-332: güvenli olmayan yöntemdeki binary yükleme, gövde diske akmadan
/// önce CSRF başlığı ve oturum çerezi bakımından denetlenir. Yorumlayıcı bu
/// isteği her durumda 403 ile reddedeceği için (spec/16) 16 MiB'lık gövde
/// hiç okunmaz; asıl belirteç karşılaştırması rota denetiminde kalır.
fn yukleme_on_kapisi(
    baslik: &HttpIstekBasligi<'_>,
    oturum_cerez_adi: &str,
) -> Option<&'static str> {
    let yontem = baslik.yontem();
    if yontem.eq_ignore_ascii_case("GET") || yontem.eq_ignore_ascii_case("HEAD") {
        return None;
    }
    if tek_http_basligi(baslik, "X-Zee-CSRF").is_none_or(|deger| deger.trim().is_empty()) {
        return Some("CSRF belirteci eksik");
    }
    (!oturum_cerezi_var(baslik, oturum_cerez_adi))
        .then_some("CSRF doğrulaması için geçerli form oturumu yok")
}

fn oturum_cerezi_var(baslik: &HttpIstekBasligi<'_>, oturum_cerez_adi: &str) -> bool {
    baslik.baslik_degerleri("Cookie").iter().any(|cerez| {
        cerez
            .split(';')
            .filter_map(|parca| parca.trim().split_once('='))
            .any(|(ad, deger)| ad == oturum_cerez_adi && !deger.trim().is_empty())
    })
}

/// K-378: multipart gövdesinin `_csrf` alanını oturuma karşı doğrulayan kapı.
/// Başarısızlık (durum, ileti) döndürür.
type CsrfDogrulayici<'a> = &'a mut dyn FnMut(&str) -> Result<(), (u16, &'static str)>;

/// Form gövdesi için katı yüzde kodlama (yalnız unreserved düz kalır).
fn form_kodla(metin: &str) -> String {
    let mut sonuc = String::with_capacity(metin.len());
    for bayt in metin.bytes() {
        if bayt.is_ascii_alphanumeric() || matches!(bayt, b'-' | b'.' | b'_' | b'~') {
            sonuc.push(char::from(bayt));
        } else {
            sonuc.push_str(&format!("%{bayt:02X}"));
        }
    }
    sonuc
}

/// K-378: multipart olaylarını spec/26 yükleyicisine bağlar. `_csrf`
/// dosya parçasından önce gelip oturumla eşleşmezse dosya baytı diske hiç
/// yazılmaz (K-332 değişmezinin multipart karşılığı).
struct CokParcaliAlici<'a> {
    kok: &'a std::path::Path,
    csrf_dogrula: CsrfDogrulayici<'a>,
    alanlar: Vec<(String, String)>,
    akan: Option<web_yukleme::AkanYukleme>,
    bayt: usize,
    dosya: Option<web_cok_parcali::DosyaBilgisi>,
    sonuc: Option<(web_yukleme::YuklemeBilgisi, web_yukleme::IstekYuklemesi)>,
}

impl web_cok_parcali::Alici for CokParcaliAlici<'_> {
    fn alan(&mut self, ad: &str, deger: &str) -> Result<(), web_cok_parcali::Red> {
        self.alanlar.push((ad.to_string(), deger.to_string()));
        Ok(())
    }
    fn dosya_basladi(
        &mut self,
        bilgi: web_cok_parcali::DosyaBilgisi,
    ) -> Result<(), web_cok_parcali::Red> {
        let red = |durum, mesaj: &str| web_cok_parcali::Red {
            durum,
            mesaj: mesaj.to_string(),
        };
        let belirtec = self
            .alanlar
            .iter()
            .find(|(ad, _)| ad == "_csrf")
            .map(|(_, deger)| deger.clone())
            .filter(|deger| !deger.is_empty())
            .ok_or_else(|| red(403, "CSRF belirteci dosya parçasından önce gelmeli"))?;
        (self.csrf_dogrula)(&belirtec).map_err(|(durum, mesaj)| red(durum, mesaj))?;
        self.akan = Some(web_yukleme::AkanYukleme::yeni(self.kok).map_err(|hata| red(503, &hata))?);
        self.dosya = Some(bilgi);
        Ok(())
    }
    fn dosya_verisi(&mut self, veri: &[u8]) -> Result<(), web_cok_parcali::Red> {
        let sinir = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
            .http()
            .yukleme_bayti();
        self.bayt += veri.len();
        if self.bayt > sinir {
            return Err(web_cok_parcali::Red {
                durum: 413,
                mesaj: format!("yüklenen dosya {} KiB sınırını aşıyor", sinir / 1024),
            });
        }
        let akan = self
            .akan
            .as_mut()
            .ok_or_else(|| web_cok_parcali::Red::kotu("dosya parçası açık değil"))?;
        akan.yaz(veri).map_err(|hata| web_cok_parcali::Red {
            durum: 503,
            mesaj: hata,
        })
    }
    fn dosya_bitti(&mut self) -> Result<(), web_cok_parcali::Red> {
        let akan = self
            .akan
            .take()
            .ok_or_else(|| web_cok_parcali::Red::kotu("dosya parçası açık değil"))?;
        self.sonuc = Some(akan.tamamla().map_err(|hata| web_cok_parcali::Red {
            durum: 503,
            mesaj: hata,
        })?);
        Ok(())
    }
}

/// K-378: bildirimli projede multipart isteğin zarfını denetler ve gövdesini
/// okur. Çağıran `cok_parcali_istegi_mi` ile seçer ve oturumu önceden yükler.
#[allow(clippy::too_many_arguments)]
fn cok_parcali_istegini_oku(
    akis: &mut impl WebTasima,
    kok: &std::path::Path,
    baslik: &HttpIstekBasligi<'_>,
    ilk_govde: &[u8],
    son_tarih: std::time::Instant,
    https: bool,
    csrf_dogrula: CsrfDogrulayici<'_>,
    form_butcesi: usize,
) -> Result<(String, Option<web_yukleme::IstekYuklemesi>), GovdeReddi> {
    let (govde_turu, beklenen) =
        govde_zarfini_denetle(akis, baslik, ilk_govde.len(), https, true, form_butcesi)?;
    let GovdeTuru::CokParcali(sinir) = govde_turu else {
        ham_http_hatasi_gonder(
            akis,
            400,
            "multipart Content-Type bekleniyordu",
            false,
            https,
        );
        return Err(GovdeReddi::Gonderildi);
    };
    cok_parcali_govdeyi_oku(
        akis,
        kok,
        &sinir,
        ilk_govde,
        beklenen,
        son_tarih,
        https,
        csrf_dogrula,
        form_butcesi,
    )
}

/// K-378: multipart gövdesini tek geçişte okur; dosya `.parca`ya akar,
/// rotaya bugünkü form alanları + `yukleme_*` alanları olarak verilir.
#[allow(clippy::too_many_arguments)]
fn cok_parcali_govdeyi_oku(
    akis: &mut impl WebTasima,
    kok: &std::path::Path,
    sinir: &str,
    ilk_govde: &[u8],
    beklenen: usize,
    son_tarih: std::time::Instant,
    https: bool,
    csrf_dogrula: CsrfDogrulayici<'_>,
    form_butcesi: usize,
) -> Result<(String, Option<web_yukleme::IstekYuklemesi>), GovdeReddi> {
    let mut ayristirici = web_cok_parcali::Ayristirici::yeni(sinir, form_butcesi);
    let mut alici = CokParcaliAlici {
        kok,
        csrf_dogrula,
        alanlar: Vec::new(),
        akan: None,
        bayt: 0,
        dosya: None,
        sonuc: None,
    };
    let mut sonuc = ayristirici.besle(ilk_govde, &mut alici);
    let mut okunan_toplam = ilk_govde.len();
    while sonuc.is_ok() && okunan_toplam < beklenen {
        let mut parca = [0u8; 16 * 1024];
        let parca_siniri = (beklenen - okunan_toplam).min(parca.len());
        match kazanilmis_butceyle_oku(akis, &mut parca[..parca_siniri], son_tarih, okunan_toplam) {
            Ok(okunan) if okunan > 0 => {
                okunan_toplam += okunan;
                sonuc = ayristirici.besle(&parca[..okunan], &mut alici);
            }
            Err(hata) if zaman_asimi_mi(&hata) => {
                istek_zaman_asimi_gonder(akis, https);
                return Err(GovdeReddi::Gonderildi);
            }
            _ => {
                sonuc = Err(web_cok_parcali::Red::kotu(
                    "istek gövdesi Content-Length'ten kısa",
                ));
            }
        }
    }
    if let Err(red) = sonuc.and_then(|()| ayristirici.bitir(&mut alici)) {
        let yukleme_siniri = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
            .http()
            .yukleme_bayti();
        let dosya_asimi = alici.bayt > yukleme_siniri;
        // Kısmi ya da tamamlanmış `.parca` red yanıtının sınırlı boşaltmasından
        // (K-374) ve aşım rotasından önce silinir; istemci yanıtı gördüğünde
        // dosya yoktur.
        drop(alici);
        if red.durum == 413 {
            let sinir = if dosya_asimi {
                yukleme_siniri
            } else {
                form_butcesi
            };
            return Err(GovdeReddi::Asim {
                sinir,
                mesaj: red.mesaj,
            });
        }
        ham_http_hatasi_gonder(akis, red.durum, &red.mesaj, false, https);
        return Err(GovdeReddi::Gonderildi);
    }
    let mut govde = alici
        .alanlar
        .iter()
        .map(|(ad, deger)| format!("{}={}", form_kodla(ad), form_kodla(deger)))
        .collect::<Vec<_>>();
    // K-391: dosyasız form yalnız metin alanlarını taşır; CSRF'i rota
    // denetimi urlencoded formla aynı biçimde `_csrf` alanından doğrular.
    let (bilgi, koruma, dosya) = match (alici.sonuc, alici.dosya) {
        (Some((bilgi, koruma)), Some(dosya)) => (bilgi, koruma, dosya),
        (None, None) => return Ok((govde.join("&"), None)),
        _ => {
            ham_http_hatasi_gonder(
                akis,
                400,
                "multipart dosya parçası tamamlanmadı",
                false,
                https,
            );
            return Err(GovdeReddi::Gonderildi);
        }
    };
    govde.push(format!(
        "yukleme_gecici_yolu={}&yukleme_sha256={}&yukleme_bayti={}&yukleme_dosya_adi={}&yukleme_bildirilen_tur={}",
        form_kodla(&bilgi.goreli_yol),
        bilgi.sha256,
        bilgi.bayt,
        form_kodla(&dosya.dosya_adi),
        form_kodla(&dosya.bildirilen_tur)
    ));
    Ok((govde.join("&"), Some(koruma)))
}

/// Ön kapı reddinde 403 gönderir ve `Gonderildi` döner.
fn yukleme_on_kapisini_uygula(
    akis: &mut impl WebTasima,
    baslik: &HttpIstekBasligi<'_>,
    oturum_cerez_adi: &str,
    https: bool,
) -> Result<(), GovdeReddi> {
    match yukleme_on_kapisi(baslik, oturum_cerez_adi) {
        Some(mesaj) => {
            ham_http_hatasi_gonder(akis, 403, mesaj, false, https);
            Err(GovdeReddi::Gonderildi)
        }
        None => Ok(()),
    }
}

/// Gövdeyi Content-Length'e kadar aynı son tarihle okur. Binary yükleme
/// belleğe alınmadan diske akar ve rotaya yol/özet/boy alanları olarak
/// verilir; metin gövdesi exact UTF-8 olarak döner. Hata yanıtı
/// gönderildiyse `None` döner. Binary yüklemenin geçici dosyası dönen
/// korumaya aittir: istek bitince (koruma düşünce) silinir; akış yarıda
/// kalırsa (K-332) kısmi dosya bu fonksiyondan çıkarken silinir.
#[allow(clippy::too_many_arguments)]
fn istek_govdesini_oku(
    akis: &mut impl WebTasima,
    kok: &std::path::Path,
    baslik: &HttpIstekBasligi<'_>,
    ilk_govde: &[u8],
    son_tarih: std::time::Instant,
    https: bool,
    oturum_cerez_adi: &str,
    form_butcesi: usize,
) -> Result<(String, Option<web_yukleme::IstekYuklemesi>), GovdeReddi> {
    let (govde_turu, beklenen) =
        govde_zarfini_denetle(akis, baslik, ilk_govde.len(), https, false, form_butcesi)?;
    let binary_yukleme = matches!(govde_turu, GovdeTuru::Ikili);
    if binary_yukleme {
        yukleme_on_kapisini_uygula(akis, baslik, oturum_cerez_adi, https)?;
    }
    let mut yukleme = if binary_yukleme {
        match web_yukleme::AkanYukleme::yeni(kok)
            .and_then(|mut yukleme| yukleme.yaz(ilk_govde).map(|()| yukleme))
        {
            Ok(yukleme) => Some(yukleme),
            Err(hata) => {
                ham_http_hatasi_gonder(akis, 503, &hata, false, https);
                return Err(GovdeReddi::Gonderildi);
            }
        }
    } else {
        None
    };
    let mut govde_baytlari = if binary_yukleme {
        Vec::new()
    } else {
        ilk_govde.to_vec()
    };
    let mut okunan_toplam = ilk_govde.len();
    while okunan_toplam < beklenen {
        let mut parca = [0u8; 16 * 1024];
        let parca_siniri = (beklenen - okunan_toplam).min(parca.len());
        let okunan = match son_tarihli_soket_oku(akis, &mut parca[..parca_siniri], son_tarih) {
            Ok(okunan) if okunan > 0 => okunan,
            Err(hata) if zaman_asimi_mi(&hata) => {
                istek_zaman_asimi_gonder(akis, https);
                return Err(GovdeReddi::Gonderildi);
            }
            _ => {
                ham_http_hatasi_gonder(
                    akis,
                    400,
                    "istek gövdesi Content-Length'ten kısa",
                    false,
                    https,
                );
                return Err(GovdeReddi::Gonderildi);
            }
        };
        okunan_toplam += okunan;
        match &mut yukleme {
            Some(yukleme) => {
                if let Err(hata) = yukleme.yaz(&parca[..okunan]) {
                    ham_http_hatasi_gonder(akis, 503, &hata, false, https);
                    return Err(GovdeReddi::Gonderildi);
                }
            }
            None => govde_baytlari.extend_from_slice(&parca[..okunan]),
        }
    }
    match yukleme {
        Some(yukleme) => match yukleme.tamamla() {
            Ok((bilgi, koruma)) => {
                let csrf = tek_http_basligi(baslik, "X-Zee-CSRF").unwrap_or_default();
                Ok((
                    format!(
                        "_csrf={}&yukleme_gecici_yolu={}&yukleme_sha256={}&yukleme_bayti={}",
                        csrf, bilgi.goreli_yol, bilgi.sha256, bilgi.bayt
                    ),
                    Some(koruma),
                ))
            }
            Err(hata) => {
                ham_http_hatasi_gonder(akis, 503, &hata, false, https);
                Err(GovdeReddi::Gonderildi)
            }
        },
        None => match govde_metni(&govde_baytlari) {
            Ok(govde) => Ok((govde.to_string(), None)),
            Err(hata) => {
                ham_http_hatasi_gonder(
                    akis,
                    400,
                    &hata.to_string(),
                    baslik.yontem().eq_ignore_ascii_case("HEAD"),
                    https,
                );
                Err(GovdeReddi::Gonderildi)
            }
        },
    }
}

/// Varsayılan form bütçesiyle okur ve gövde aşımını ham 413 olarak yazar
/// (aşım rotasız davranış; birim testleri).
#[cfg(test)]
fn istek_govdesini_varsayilanla_oku(
    akis: &mut impl WebTasima,
    kok: &std::path::Path,
    baslik: &HttpIstekBasligi<'_>,
    ilk_govde: &[u8],
    son_tarih: std::time::Instant,
    https: bool,
    oturum_cerez_adi: &str,
) -> Option<(String, Option<web_yukleme::IstekYuklemesi>)> {
    let butce = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
        .http()
        .istek_govde_bayti();
    let sonuc = istek_govdesini_oku(
        akis,
        kok,
        baslik,
        ilk_govde,
        son_tarih,
        https,
        oturum_cerez_adi,
        butce,
    );
    sonuc.map_err(|red| red.ham_gonder(akis, false, https)).ok()
}

/// K-375: yorumlayıcının verdiği kalan son tarih (ms), çağrı anından itibaren
/// mutlak monoton bitişe çevrilir; bağlantı checkout'u da bu bütçeden düşer.
fn postgresql_bitisi(zaman_asimi_ms: Option<i64>) -> Option<std::time::Instant> {
    zaman_asimi_ms
        .map(|ms| std::time::Instant::now() + std::time::Duration::from_millis(ms.max(0) as u64))
}

fn web_duvar_saati_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|sure| sure.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

fn program_argumanlari() -> Vec<String> {
    let mut kaynak_goruldu = false;
    let mut proxy_originini_atla = false;
    std::env::args()
        .skip(2)
        .filter_map(|arguman| {
            if proxy_originini_atla {
                proxy_originini_atla = false;
                return None;
            }
            if (!kaynak_goruldu
                && matches!(
                    arguman.as_str(),
                    "--web-listener-fd"
                        | "--web-ready-fd"
                        | "--web-activate-fd"
                        | "--web-generation"
                        | "--web-metrik-fd"
                        | "--ayar"
                        | "--profil"
                        | "--kapsam"
                        | "--web-suite"
                        | "--web-suite-sha256"
                        | "--web-fixtures"
                        | "--test-python"
                        | "--test-postgres-bin"
                        | "--test-output"
                        | "--web-oran-deposu"
                        | "--web-oran-siniri"
                        | "--web-oran-kapasitesi"
                        | "--web-oran-doluluk"
                        | "--web-isci-sayisi"
                        | "--web-saglik-port"
                ))
                || arguman == "--web-proxy"
                || arguman == "--güvenli-web-proxy"
                || arguman == "--web-worker-port"
            {
                proxy_originini_atla = true;
                None
            } else if arguman == "--güvenli"
                || arguman == "--guvenli"
                || arguman == "--deneysel-web"
                || (!kaynak_goruldu && arguman == "--web-systemd-soketi")
            {
                None
            } else if kaynak_goruldu {
                Some(arguman)
            } else {
                kaynak_goruldu = true;
                None
            }
        })
        .collect()
}

/// K-401: `… dosyasının sha256 özetini almayı dene` akışla okuduğu en çok
/// bayt; çözerek yazma hedef tavanına hizalı (önce yükleme tavanı 16 MiB idi).
const DOSYA_OZETI_BAYTI: usize = 32 * 1024 * 1024;

/// K-395: `çözerek … yazmayı|eklemeyi dene` hedef dosyasının toplam tavanı
/// (K-389'da yükleme tavanıyla eşit 16 MiB idi; ADR-167 eki).
const COZEREK_YAZMA_HEDEF_BAYTI: u64 = 32 * 1024 * 1024;

/// K-422 (ADR-170 eki): `veri:` yolunun kalıcı yazımı tek-bağ kipinde
/// koşar; proje dosyası yazımı kipsizdir.
fn veri_kipinde<T>(veri: bool, calis: impl FnOnce() -> T) -> T {
    if veri {
        dil::kalici_dosya::tek_bag_kipinde(calis)
    } else {
        calis()
    }
}

impl dil::yorumlayici::GirdiCikti for GercekIo {
    fn yazdir(&mut self, satir: String) {
        println!("{}", satir);
    }
    fn sor(&mut self, istem: &str) -> Option<String> {
        use std::io::{BufRead, Write};
        println!("{}", istem);
        std::io::stdout().flush().ok();
        let mut cevap = String::new();
        match std::io::stdin().lock().read_line(&mut cevap) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(cevap.trim_end_matches(['\n', '\r']).to_string()),
        }
    }
    fn dosya_oku(&mut self, yol: &str) -> Result<String, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        if dil::yetkinlik::veri_yolu_mu(yol) {
            let dosya = self.okuma_icin_ac(yol)?;
            let azami = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.dosya_okuma_bayti();
            return dil::guvenlik::veri_koku::metin_oku(dosya, yol, azami)
                .map_err(|hata| format!("\"{}\" dosyası okunamadı: {}", yol, hata));
        }
        dil::kaynak_sinirlari::veri_dosyasi_oku(&self.dosya_yolu(yol, false)?)
            .map_err(|hata| format!("\"{}\" dosyası okunamadı: {}", yol, hata))
    }
    fn dosya_yaz(&mut self, yol: &str, satir: &str, ekleme: bool) -> Result<(), String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, true))?;
        if self
            .postgresql_yazma_eylemleri
            .iter()
            .any(|kullandi| *kullandi)
        {
            return Err(
                "aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez"
                    .into(),
            );
        }
        let gercek_yol = self.dosya_yolu(yol, true)?;
        let veri = dil::yetkinlik::veri_yolu_mu(yol);
        let yazim_hatasi = |hata| format!("\"{}\" dosyasına yazılamadı: {}", yol, hata);
        if self.eylem_yedekleri.is_empty() {
            return veri_kipinde(veri, || {
                dil::kalici_dosya::atomik_satir_yaz(&gercek_yol, satir, ekleme)
            })
            .map_err(yazim_hatasi);
        }
        let degisim = veri_kipinde(veri, || {
            dil::kalici_dosya::atomik_satir_yaz_izli(&gercek_yol, satir, ekleme)
        })
        .map_err(yazim_hatasi)?;
        self.dosya_eylem_degisimi(&gercek_yol, degisim);
        Ok(())
    }
    fn dosya_atomik_tasi(&mut self, kaynak: &str, hedef: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(kaynak, true))?;
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(hedef, true))?;
        if self
            .postgresql_yazma_eylemleri
            .iter()
            .any(|kullandi| *kullandi)
        {
            return Err("aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez".into());
        }
        let kaynak_yolu = self.dosya_yolu(kaynak, false)?;
        let hedef_yolu = self.dosya_yolu(hedef, true)?;
        if hedef_yolu.exists() {
            return Err(format!("\"{}\" hedef dosyası zaten var", hedef));
        }
        let tasima_hatasi = |hata: std::io::Error| match hata.kind() {
            std::io::ErrorKind::NotFound => {
                format!("\"{}\" kaynak dosyası okunamadı: {}", kaynak, hata)
            }
            _ => format!("dosya atomik taşınamadı: {}", hata),
        };
        // K-401: eylem dışında geri alma kaydı yoktur; taşıma içeriği okumaz,
        // 16 MiB veri okuma sınırına bağlı değildir (silmedeki izsiz yolun eşi).
        let veri = dil::yetkinlik::veri_yolu_mu(kaynak) || dil::yetkinlik::veri_yolu_mu(hedef);
        if self.eylem_yedekleri.is_empty() {
            return veri_kipinde(veri, || {
                dil::kalici_dosya::atomik_tasi(&kaynak_yolu, &hedef_yolu)
            })
            .map(|()| 1)
            .map_err(tasima_hatasi);
        }
        // K-347: içerik iki klasör kilidi altında, adlandırmayla aynı
        // pencerede yakalanır; kilit dışı yedek araya giren yazarı görmüyordu.
        let icerik = veri_kipinde(veri, || {
            dil::kalici_dosya::atomik_tasi_izli(&kaynak_yolu, &hedef_yolu)
        })
        .map_err(tasima_hatasi)?;
        let kaynak_degisimi = dil::kalici_dosya::KilitliDegisim {
            onceki: Some(icerik.clone()),
            sonraki: None,
        };
        self.dosya_eylem_degisimi(&kaynak_yolu, kaynak_degisimi);
        let hedef_degisimi = dil::kalici_dosya::KilitliDegisim {
            onceki: None,
            sonraki: Some(icerik),
        };
        self.dosya_eylem_degisimi(&hedef_yolu, hedef_degisimi);
        Ok(1)
    }
    fn dosya_sil(&mut self, yol: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, true))?;
        if self
            .postgresql_yazma_eylemleri
            .iter()
            .any(|kullandi| *kullandi)
        {
            return Err("aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez".into());
        }
        // Silme yokluğu da başarı sayar; bu yüzden var olmayan hedefin kendisini
        // kanonikleştirmek yerine yazma yolunda olduğu gibi mevcut üst dizini
        // doğrula. Var olan hedeflerde symlink/kök denetimi yine dosya_yolu
        // içinde uygulanır.
        let gercek_yol = self.dosya_yolu(yol, true)?;
        let veri = dil::yetkinlik::veri_yolu_mu(yol);
        let silme_hatasi = |hata| format!("\"{}\" dosyası silinemedi: {}", yol, hata);
        if self.eylem_yedekleri.is_empty() {
            return veri_kipinde(veri, || dil::kalici_dosya::atomik_sil(&gercek_yol))
                .map(i64::from)
                .map_err(silme_hatasi);
        }
        let degisim = veri_kipinde(veri, || dil::kalici_dosya::atomik_sil_izli(&gercek_yol))
            .map_err(silme_hatasi)?;
        let silindi = degisim.onceki.is_some();
        self.dosya_eylem_degisimi(&gercek_yol, degisim);
        Ok(i64::from(silindi))
    }
    fn dosyalari_listele(&mut self, dizin: &str) -> Result<Vec<String>, String> {
        if dil::yetkinlik::veri_yolu_mu(dizin) {
            // K-394 AÇIK: içerik adresli veri kökü kaydı veritabanında tutar.
            return Err(format!(
                "\"{dizin}\" veri kökünde dizin listeleme bu sürümde desteklenmez"
            ));
        }
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::DosyaOkuma)?;
        let gercek_dizin = self.dosya_yolu(dizin, false)?;
        let mut yollar = Vec::new();
        let girdiler = std::fs::read_dir(&gercek_dizin)
            .map_err(|hata| format!("\"{}\" dizini listelenemedi: {}", dizin, hata))?;
        for girdi in girdiler {
            let girdi = girdi.map_err(|hata| format!("dizin girdisi okunamadı: {}", hata))?;
            let tur = girdi
                .file_type()
                .map_err(|hata| format!("dizin girdisi türü okunamadı: {}", hata))?;
            if !tur.is_file() {
                continue;
            }
            let girdi_yolu = girdi.path();
            let goreli = girdi_yolu
                .strip_prefix(&self.kok)
                .map_err(|_| "listelenen dosya proje kaynak kökünün dışında kaldı".to_string())?;
            yollar.push(goreli.to_string_lossy().into_owned());
        }
        yollar.sort();
        Ok(yollar)
    }
    fn dosya_sha256(&mut self, yol: &str) -> Result<String, String> {
        use sha2::{Digest, Sha256};
        use std::io::Read;

        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        let mut dosya = self.okuma_icin_ac(yol)?;
        let mut ozet = Sha256::new();
        let mut toplam = 0usize;
        let sinir = DOSYA_OZETI_BAYTI;
        let mut parca = [0u8; 16 * 1024];
        loop {
            let okunan = dosya
                .read(&mut parca)
                .map_err(|hata| format!("\"{}\" dosyası okunamadı: {}", yol, hata))?;
            if okunan == 0 {
                break;
            }
            toplam = toplam.saturating_add(okunan);
            if toplam > sinir {
                return Err(format!(
                    "dosya {} MiB özet sınırını aşıyor",
                    sinir / 1024 / 1024
                ));
            }
            ozet.update(&parca[..okunan]);
        }
        let ozet = ozet.finalize();
        Ok(ozet.iter().map(|bayt| format!("{bayt:02x}")).collect())
    }
    fn dosya_ilk_baytlari(&mut self, yol: &str, adet: i64) -> Result<String, String> {
        use std::io::Read;

        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        // Yorumlayıcı aralığı IO'dan önce denetler; adaptör sınırı (K-333,
        // intrinsic::DOSYA_ILK_BAYT_SINIRI) ikinci kez fail-closed tutar.
        let adet = usize::try_from(adet)
            .ok()
            .filter(|adet| (1..=64).contains(adet))
            .ok_or_else(|| "okunacak bayt sayısı 1 ile 64 arasında olmalı".to_string())?;
        let dosya = self.okuma_icin_ac(yol)?;
        if !dosya
            .metadata()
            .map_err(|hata| format!("\"{}\" dosyası okunamadı: {}", yol, hata))?
            .is_file()
        {
            return Err(format!("\"{}\" normal dosya değil", yol));
        }
        let mut baytlar = Vec::with_capacity(adet);
        dosya
            .take(adet as u64)
            .read_to_end(&mut baytlar)
            .map_err(|hata| format!("\"{}\" dosyası okunamadı: {}", yol, hata))?;
        Ok(baytlar.iter().map(|bayt| format!("{bayt:02x}")).collect())
    }
    fn dosya_araligi_oku(&mut self, yol: &str, konum: i64, adet: i64) -> Result<Vec<u8>, String> {
        use std::io::{Read, Seek, SeekFrom};

        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        // K-389: yorumlayıcı aralığı IO'dan önce denetler; adaptör ikinci kez
        // fail-closed tutar (1 MiB, ADR-167).
        let konum = u64::try_from(konum).map_err(|_| "konum negatif olamaz".to_string())?;
        let adet = u64::try_from(adet)
            .ok()
            .filter(|adet| (1..=1024 * 1024).contains(adet))
            .ok_or_else(|| "okunacak bayt sayısı 1 ile 1048576 arasında olmalı".to_string())?;
        let okuma_hatasi =
            |hata: std::io::Error| format!("\"{}\" dosyası okunamadı: {}", yol, hata);
        let mut dosya = self.okuma_icin_ac(yol)?;
        let boy = dosya.metadata().map_err(okuma_hatasi)?;
        if !boy.is_file() {
            return Err(format!("\"{}\" normal dosya değil", yol));
        }
        let kalan = boy.len().saturating_sub(konum).min(adet);
        let mut baytlar = Vec::with_capacity(kalan as usize);
        dosya.seek(SeekFrom::Start(konum)).map_err(okuma_hatasi)?;
        dosya
            .take(adet)
            .read_to_end(&mut baytlar)
            .map_err(okuma_hatasi)?;
        Ok(baytlar)
    }
    fn dosyaya_bayt_yaz(
        &mut self,
        yol: &str,
        baytlar: &[u8],
        ekleme: bool,
    ) -> Result<(String, u64), String> {
        use sha2::{Digest, Sha256};

        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, true))?;
        if self
            .postgresql_yazma_eylemleri
            .iter()
            .any(|kullandi| *kullandi)
        {
            return Err("aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez".into());
        }
        let eylemde = !self.eylem_yedekleri.is_empty();
        if eylemde && ekleme {
            // K-389: akışlı ekleme bir çalışma dosyasıdır; geri alma için
            // her çağrıda bütün dosyayı yedeklemek yerine eylemde reddedilir.
            return Err(
                "çözerek eklemeyi dene eylem içinde kullanılamaz; ekleri eylem dışında biriktirip eylemde atomik taşıyın"
                    .into(),
            );
        }
        let gercek_yol = self.dosya_yolu(yol, true)?;
        let veri = dil::yetkinlik::veri_yolu_mu(yol);
        // K-395 (ADR-167 eki, GB satırı): hedef toplamı 32 MiB; 25 MB iletinin
        // tek ~18 MB eki sığar. Çağrı başına çözülen çıktı yine ≤ 1 MiB.
        let azami = COZEREK_YAZMA_HEDEF_BAYTI;
        let yazim_hatasi = |hata: std::io::Error| match hata.kind() {
            std::io::ErrorKind::AlreadyExists => format!("\"{}\" hedef dosyası zaten var", yol),
            _ => format!("\"{}\" dosyasına yazılamadı: {}", yol, hata),
        };
        let hex = |ozet: &[u8]| {
            ozet.iter()
                .map(|bayt| format!("{bayt:02x}"))
                .collect::<String>()
        };
        if !ekleme {
            if baytlar.len() as u64 > azami {
                return Err(format!(
                    "\"{}\" dosyasına yazılamadı: hedefin toplam boyutu {} MiB sınırını aşıyor",
                    yol,
                    azami / 1024 / 1024
                ));
            }
            veri_kipinde(veri, || {
                dil::kalici_dosya::yeni_dosyaya_yaz(&gercek_yol, baytlar)
            })
            .map_err(yazim_hatasi)?;
            if eylemde {
                // Hedef kilit altında yoktu: geri alma yeni dosyayı siler.
                self.dosya_eylem_degisimi(
                    &gercek_yol,
                    dil::kalici_dosya::KilitliDegisim {
                        onceki: None,
                        sonraki: Some(baytlar.to_vec()),
                    },
                );
            }
            return Ok((hex(&Sha256::digest(baytlar)), baytlar.len() as u64));
        }
        let icerik = veri_kipinde(veri, || {
            dil::kalici_dosya::sinirli_sona_ekle(&gercek_yol, baytlar, azami)
        })
        .map_err(yazim_hatasi)?;
        // Özet, kilit altında yayımlanan bütün içerikten hesaplanır.
        Ok((hex(&Sha256::digest(&icerik)), icerik.len() as u64))
    }
    fn dosya_ham_kopya(&mut self, kaynak: &str, hedef: &str) -> Result<i64, String> {
        use dil::yetkinlik::Yetkinlik;
        use std::io::Read;

        self.politika
            .gerektir(Yetkinlik::dosya_icin(kaynak, false))?;
        self.politika.gerektir(Yetkinlik::VeriYazma)?;
        if !dil::yetkinlik::veri_yolu_mu(hedef) {
            return Err("ham kopya hedefi veri: yolu olmalı".into());
        }
        if self
            .postgresql_yazma_eylemleri
            .iter()
            .any(|kullandi| *kullandi)
        {
            return Err("aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez".into());
        }
        let kaynak_yolu = self.dosya_yolu(kaynak, false)?;
        let hedef_yolu = self.dosya_yolu(hedef, true)?;
        let mut dosya = dil::guvenlik::veri_koku::okuma_icin_ac(&kaynak_yolu, kaynak)?;
        let boy = dosya
            .metadata()
            .map_err(|hata| format!("\"{kaynak}\" dosyası okunamadı: {hata}"))?
            .len();
        let yazim_hatasi = |hata| format!("\"{hedef}\" dosyasına yazılamadı: {hata}");
        if !self.eylem_yedekleri.is_empty() {
            let tavan = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.dosya_okuma_bayti();
            if boy > tavan as u64 {
                return Err("kaynak dosyası eylem ham kopya sınırını aşıyor".into());
            }
            // Geri alma için tam içerik tutulur. Yayımlama aynı ezmesiz yazıcıyı kullanır.
            let mut baytlar = Vec::with_capacity(boy as usize);
            dosya
                .take(boy + 1)
                .read_to_end(&mut baytlar)
                .map_err(|hata| format!("\"{kaynak}\" dosyası okunamadı: {hata}"))?;
            if baytlar.len() as u64 != boy {
                return Err("okuma sırasında kaynak dosya boyutu değişti".into());
            }
            let sonuc = dil::kalici_dosya::eylemde_ham_dosyayi_yaz(&baytlar, &hedef_yolu);
            let hedef_gorunur = match &sonuc {
                Ok(_) => true,
                Err(hata) => hata.hedef_gorunur,
            };
            if hedef_gorunur {
                self.dosya_eylem_degisimi(
                    &hedef_yolu,
                    dil::kalici_dosya::KilitliDegisim {
                        onceki: None,
                        sonraki: Some(baytlar),
                    },
                );
            }
            return sonuc
                .map(|bayt| bayt as i64)
                .map_err(|hata| yazim_hatasi(hata.hata));
        }
        dil::kalici_dosya::ham_dosyayi_yaz(&mut dosya, boy, &hedef_yolu)
            .map(|bayt| bayt as i64)
            .map_err(yazim_hatasi)
    }

    /// K-408 (ADR-172 eki): kaynak satırlı base64 olarak akışla hedefe eklenir;
    /// içerik Zee Metin'i olmaz. Kaynak ve hedef toplamı 32 MiB; aşımda,
    /// eylem içinde ya da yetkisiz yolda hiçbir bayt yazılmaz.
    fn dosyaya_base64_satirlari_ekle(&mut self, kaynak: &str, hedef: &str) -> Result<i64, String> {
        use dil::yetkinlik::Yetkinlik;
        let tavan = dil::kodlama::BASE64_SATIRLARI_TAVANI;
        self.politika
            .gerektir(Yetkinlik::dosya_icin(kaynak, false))?;
        self.politika.gerektir(Yetkinlik::dosya_icin(hedef, true))?;
        if !self.eylem_yedekleri.is_empty() {
            return Err(
                "base64 satırlarıyla eklemeyi dene eylem içinde kullanılamaz; gövdeyi eylem dışında kurup eylemde atomik taşıyın"
                    .into(),
            );
        }
        // Windows dizini açarken erişim hatası verir; tanı her platformda aynı
        // olsun diye açmadan önce de bakılır (açılan tanıtıcı yine denetlenir).
        let normal_degil = || format!("\"{kaynak}\" normal dosya değil");
        if std::fs::metadata(self.dosya_yolu(kaynak, false)?).is_ok_and(|b| !b.is_file()) {
            return Err(normal_degil());
        }
        let mut dosya = self.okuma_icin_ac(kaynak)?;
        let bilgi = dosya
            .metadata()
            .map_err(|hata| format!("\"{kaynak}\" dosyası okunamadı: {hata}"))?;
        if !bilgi.is_file() {
            return Err(normal_degil());
        }
        if bilgi.len() > tavan {
            return Err(format!(
                "\"{kaynak}\" kaynak dosyası 32 MiB base64 satırları tavanını aşıyor; hiçbir bayt yazılmadı"
            ));
        }
        let gercek = self.dosya_yolu(hedef, true)?;
        veri_kipinde(dil::yetkinlik::veri_yolu_mu(hedef), || {
            dil::kalici_dosya::base64_satirlari_sona_ekle(&mut dosya, bilgi.len(), &gercek, tavan)
        })
        .map(|yazilan| yazilan as i64)
        .map_err(|hata| format!("\"{hedef}\" dosyasına yazılamadı: {hata}"))
    }
    fn simdi(&mut self) -> (i64, u32, u32, u32, u32) {
        // v0: UTC. Yerel saat dilimi desteği stdlib Zaman modülüyle gelecek.
        let saniye = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|s| s.as_secs() as i64)
            .unwrap_or(0);
        let gunler = saniye.div_euclid(86400);
        let gun_ici = saniye.rem_euclid(86400);
        let (yil, ay, gun) = dil::zaman::gunlerden_tarih_utc(gunler);
        (
            yil,
            ay,
            gun,
            (gun_ici / 3600) as u32,
            ((gun_ici % 3600) / 60) as u32,
        )
    }
    fn argumanlar(&mut self) -> Vec<String> {
        self.argumanlar.clone()
    }
    fn http_getir(
        &mut self,
        url: &str,
        zaman_asimi_ms: Option<i64>,
    ) -> Result<(i64, String), String> {
        dil::ag_istemcisi::getir(url, zaman_asimi_ms, &self.politika)
    }
    fn http_istek(
        &mut self,
        url: &str,
        yontem: &str,
        basliklar: &[(String, String)],
        govde: &str,
        zaman_asimi_ms: i64,
    ) -> Result<dil::http_sonucu::HttpYaniti, dil::http_sonucu::HttpHatasi> {
        dil::ag_istemcisi::istek(
            url,
            yontem,
            basliklar,
            govde,
            zaman_asimi_ms,
            &self.politika,
            self.http_test_guven_koku.as_ref(),
        )
    }
    fn http_gizli_ortam(&mut self, ad: &str) -> Result<String, String> {
        if !self.http_gizli_degiskenleri.iter().any(|izin| izin == ad) {
            return Err("HTTP ortam adı izinli değil".into());
        }
        let deger = gizli_degeri_oku(ad, 65536, TekSatir).map_err(|h| match h {
            SirHatasi::Yok => "HTTP ortam değeri okunamadı".to_string(),
            SirHatasi::Gecersiz(neden) => format!("HTTP gizli değeri okunamadı: {neden}"),
        })?;
        if deger.len() > 65536 {
            return Err("HTTP ortam değeri sınırı aşıldı".into());
        }
        Ok(deger)
    }
    fn postgresql_oku(
        &mut self,
        sorgu: &str,
        parametreler: &[String],
        bicim: dil::yorumlayici::OkumaBicimi,
        zaman_asimi_ms: Option<i64>,
    ) -> Result<Vec<Vec<(String, String)>>, dil::yorumlayici::VeritabaniHatasi> {
        let bitis = postgresql_bitisi(zaman_asimi_ms);
        let db = self.postgresql_oturumunu_al()?;
        let result = db.oku_bicimli(sorgu, parametreler, bicim, bitis);
        db.metrik_ozetini_yayinla();
        result
    }
    fn postgresql_degistir(
        &mut self,
        sorgu: &str,
        parametreler: &[String],
        zaman_asimi_ms: Option<i64>,
    ) -> Result<i64, dil::yorumlayici::VeritabaniHatasi> {
        let bitis = postgresql_bitisi(zaman_asimi_ms);
        if self.postgresql_yazma_eylemleri.is_empty() {
            return Err(dil::yorumlayici::VeritabaniHatasi {
                mesaj: "PostgreSQL değişikliği açık bir eylem transaction'ı istiyor".into(),
                veri: Vec::new(),
            });
        }
        if self.eylem_yedekleri.iter().any(|yedek| !yedek.is_empty()) {
            return Err(dil::yorumlayici::VeritabaniHatasi {
                mesaj: "aynı eylem dosya ve PostgreSQL yazımını birlikte kullanamaz; dağıtık atomiklik sözü verilmez".into(),
                veri: Vec::new(),
            });
        }
        self.postgresql_yazma_eylemleri
            .iter_mut()
            .for_each(|kullandi| *kullandi = true);
        let db = self.postgresql_oturumunu_al()?;
        let result = db.degistir_son_tarihli(sorgu, parametreler, bitis);
        db.metrik_ozetini_yayinla();
        result
    }
    fn baglanti_dinleyicisi_kaydet(&mut self, ad: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::AgDinleyici)?;
        #[cfg(unix)]
        {
            self.ag_baglanti
                .as_mut()
                .ok_or_else(|| "proje.dil `dinleyiciler` bildirimi yok".to_string())?
                .kaydet(ad)
        }
        #[cfg(not(unix))]
        {
            let _ = ad;
            Err("bağlantı dinleyicisi Unix (systemd) ister".into())
        }
    }
    fn baglanti_olaylarini_bekle(
        &mut self,
        bekleyenler: &[u64],
        uyanma_an_ms: Option<i64>,
    ) -> Result<Vec<dil::yorumlayici::BaglantiOlayi>, String> {
        #[cfg(unix)]
        {
            self.ag_baglanti
                .as_mut()
                .ok_or_else(|| "bağlantı reaktörü yok".to_string())?
                .bekle(bekleyenler, uyanma_an_ms)
        }
        #[cfg(not(unix))]
        {
            let _ = (bekleyenler, uyanma_an_ms);
            Err("bağlantı reaktörü yok".into())
        }
    }
    fn baglanti_islemi(
        &mut self,
        kimlik: u64,
        islem: &dil::yorumlayici::BaglantiIslemi,
    ) -> dil::yorumlayici::BaglantiSonucu {
        // K-384: dosyadan aktarımda yol proje dosya sınırıyla çözülür ve
        // `dosya-okuma` yetkinliği ayrıca denetlenir.
        #[cfg(unix)]
        if let Some((yol, kodlu)) = dosya_aktarimi(islem) {
            let cozum = self
                .politika
                .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))
                .and_then(|_| self.dosya_yolu(yol, false));
            // K-394: `veri:` yaprağı reaktörde de bağ izlenmeden açılır.
            let veri = dil::yetkinlik::veri_yolu_mu(yol).then_some(yol.as_str());
            return match (cozum, self.ag_baglanti.as_mut()) {
                (Ok(gercek), Some(reaktor)) => reaktor.dosya_aktar(kimlik, &gercek, veri, kodlu),
                (Err(neden), _) => dil::yorumlayici::BaglantiSonucu::hata("dosya", neden),
                (_, None) => {
                    dil::yorumlayici::BaglantiSonucu::hata("kapandı", "bağlantı reaktörü yok")
                }
            };
        }
        #[cfg(unix)]
        if let dil::yorumlayici::BaglantiIslemi::GidenBaglan(adres, son) = islem {
            return match self.ag_baglanti.as_mut() {
                Some(reaktor) => reaktor.giden_baglan(&self.politika, adres, *son),
                None => dil::yorumlayici::BaglantiSonucu::hata(
                    "hedef_yasak",
                    "giden TCP yalnız proje.dil `ağ_hedefleri` içindeki tcp:// hedefiyle açılır",
                ),
            };
        }
        #[cfg(unix)]
        if let Some(reaktor) = self.ag_baglanti.as_mut() {
            return reaktor.islem(kimlik, islem);
        }
        let _ = (kimlik, islem);
        dil::yorumlayici::BaglantiSonucu::hata("kapandı", "bağlantı reaktörü yok")
    }
    fn baglanti_tanisini_gunlukle(&mut self, kimlik: u64, neden: &str) {
        #[cfg(unix)]
        if let Some(reaktor) = self.ag_baglanti.as_ref() {
            reaktor.gunlukle(kimlik, neden);
            return;
        }
        eprintln!("Zee bağlantı #{kimlik} kapandı: {neden}");
    }
    fn sunucu_kur(&mut self, kapi: i64) -> Result<(), String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::AgSunucusu)?;
        if self.web_modu == WebModu::Kapali {
            return Err("web yüzeyi kapalı; prototip için `--deneysel-web`, üretim için `--web-proxy https://host` kullan".into());
        }
        self.dav_kokenini_denetle()?;
        let gercek_kapi = self.web_worker_kapisi().map(i64::from).unwrap_or(kapi);
        #[cfg(unix)]
        let inherited = if let WebModu::GuvenliProxy {
            listener_profile: Some(profile),
            ..
        } = &self.web_modu
        {
            if self.native_taken {
                return Err("native listener already consumed".into());
            }
            let (listener, control) = web_listener::install(profile, gercek_kapi as u16)?;
            self.native_taken = true;
            self.native_control = Some(control);
            Some(listener)
        } else {
            None
        };
        #[cfg(not(unix))]
        let inherited: Option<std::net::TcpListener> = None;
        // K-336: yönetici sürecin devrettiği ortak dinleyici (yalnız güvenli proxy).
        #[cfg(unix)]
        let inherited = match (inherited, &self.web_modu) {
            (None, WebModu::GuvenliProxy { .. }) => web_isci_grubu::devralinan_dinleyici()
                .map(|fd| web_listener::adopt_group(fd, gercek_kapi as u16))
                .transpose()?,
            (inherited, _) => inherited,
        };
        #[cfg(unix)]
        {
            self.paylasilan_dinleyici = inherited.is_some();
        }
        let dinleyici = if let Some(listener) = inherited {
            listener
        } else {
            std::net::TcpListener::bind((WEB_BIND_IP, gercek_kapi as u16))
                .map_err(|e| e.to_string())?
        };
        #[cfg(unix)]
        {
            dinleyici.set_nonblocking(true).map_err(|e| e.to_string())?;
            if self.web_kapanis.is_none() {
                self.web_kapanis = Some(web_kapanis::WebKapanis::kur()?);
            }
        }
        match &self.web_modu {
            WebModu::Deneysel => println!("Sunucu dinliyor: http://127.0.0.1:{}", kapi),
            WebModu::GuvenliProxy { origin, .. } => println!(
                "Sunucu dinliyor: {} (yerel proxy hedefi http://127.0.0.1:{})",
                origin.yazimi(),
                gercek_kapi
            ),
            WebModu::Kapali => {
                return Err("web yüzeyi kapalıyken sunucu kurulamaz".into());
            }
        }
        self.dinleyici = Some(dinleyici);
        self.yetim_parcalari_supur();
        #[cfg(unix)]
        if let Some(control) = &mut self.native_control {
            control.announce()?;
        }
        web_isci_grubu::hazir_bildir();
        // K-376: açılış bitti, dinleyici(ler) hazır (NOTIFY_SOCKET yoksa etkisiz).
        systemd_bildirim::hazir();
        Ok(())
    }
    fn istek_al(&mut self) -> Option<String> {
        // K-332 yedeği: önceki isteğin yüklemesi hiçbir yolda kalmasın.
        self.bekleyen_yukleme = None;
        self.yetim_parcalari_supur();
        #[cfg(unix)]
        if let Some(control) = &mut self.native_control {
            if control
                .wait(|| web_kapanisi_istendi(&self.web_kapanis))
                .is_err()
            {
                self.dinleyici = None;
                return None;
            }
        }
        // K-391: önceki isteğin yazılmamış aşım işareti sonrakine taşınmaz.
        self.bekleyen_govde_asimi = None;
        self.makine_istegi = false;
        self.makine_kimligi.ozet = None;
        self.dav_istegi = None;
        self.bekleyen_etag = None;
        loop {
            #[cfg(unix)]
            if web_kapanisi_istendi(&self.web_kapanis) {
                // istek_al runs after the admitted handler/transaction/response.
                // Stop admission of the next request and release the listener.
                self.dinleyici = None;
                return None;
            }
            let (akis, es) = match self.dinleyici.as_ref()?.accept() {
                Ok(accepted) => accepted,
                #[cfg(unix)]
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    web_kapanis::bekle(self.dinleyici.as_ref()?).ok()?;
                    continue;
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return None,
            };
            #[cfg(all(test, unix))]
            if self.test_accept_term {
                self.test_accept_term = false;
                // Test-only forced race: real TERM after successful accept, before postcheck.
                unsafe {
                    libc::raise(libc::SIGTERM);
                }
            }
            #[cfg(unix)]
            if !self.paylasilan_dinleyici && web_kapanisi_istendi(&self.web_kapanis) {
                // Direct bind (K-253): a signal racing with nonblocking accept
                // must not admit a new handler; dropping this stream and the
                // only listener closes its backlog. A shared listener (native
                // profile, K-336/K-360 worker group) stays open in siblings, so
                // the accepted connection is admitted and served; the next
                // istek_al stops admission before draining.
                self.dinleyici = None;
                return None;
            }
            // Platforms differ in accepted socket nonblocking inheritance.
            if akis.set_nonblocking(false).is_err() {
                continue;
            }
            let mut akis = web_metrikleri::Akis::new(akis, self.metrik.clone());
            let https = self.guvenli_proxy_origin().is_some();
            // K-400: dinleyici yalnız loopback'e bağlıdır; eş denetimi iki kipte
            // de derinlemesine savunmadır (deneysel kipte başlıklar okunmadan).
            if !guvenilir_proxy_esi_mi(es) {
                let mesaj = loopback_disi_es_mesaji(https);
                ham_http_hatasi_gonder(&mut akis, 403, mesaj, false, https);
                continue;
            }
            let baglanti_izni = match dil::kaynak_sinirlari::baglanti_izni_al() {
                Ok(izin) => izin,
                Err(_) => {
                    ham_http_hatasi_gonder(
                        &mut akis,
                        503,
                        "sunucu eşzamanlı bağlantı sınırına ulaştı",
                        false,
                        https,
                    );
                    continue;
                }
            };
            let son_tarih = std::time::Instant::now() + HTTP_ISTEK_OKUMA_SURESI;
            if akis
                .set_write_timeout(Some(HTTP_ISTEK_OKUMA_SURESI))
                .is_err()
            {
                continue;
            }
            let Some((tampon, govde_basi)) = istek_basliklarini_oku(&mut akis, son_tarih, https)
            else {
                continue;
            };
            let baslik = match HttpIstekBasligi::ayristir(&tampon[..govde_basi]) {
                Ok(baslik) => baslik,
                Err(hata) => {
                    ham_http_hatasi_gonder(&mut akis, 400, &hata.to_string(), false, https);
                    continue;
                }
            };
            if self.web_modu == WebModu::Deneysel
                && deneysel_istegi_reddet(&mut akis, &baslik, https)
            {
                continue;
            }
            self.makine_istegi = self.makine_istegi_mi(&baslik);
            self.dav_istegi = self
                .dav_istegi_mi(&baslik)
                .then(dav_ucu::DavIstegi::default);
            let Some((ham, yukleme, yorum_siniri)) = self.istek_zarfini_kur(
                &mut akis,
                &baslik,
                &tampon[govde_basi..],
                es,
                son_tarih,
                https,
            ) else {
                continue;
            };
            self.bekleyen_akis = Some(akis);
            self.bekleyen_baglanti_izni = Some(baglanti_izni);
            self.bekleyen_yukleme = yukleme;
            self.bekleyen_head = baslik.yontem().eq_ignore_ascii_case("HEAD");
            self.son_istek = Some((baslik.yontem().to_string(), baslik.hedef().to_string()));
            (self.yanit_onbellegi, self.istek_oturuma_dokundu) = (None, false);
            if self.makine_istegi || self.dav_istegi.is_some() {
                return Some(ham);
            }
            let bilgi = self.web_guvenligi.oturum_bilgisi(web_duvar_saati_ms());
            let ham = dil::yorumlayici::dogrulanmis_oturumu_istege_ekle(&ham, bilgi.as_ref());
            return Some(dil::yorumlayici::govde_sinirini_istege_ekle(
                &ham,
                yorum_siniri,
            ));
        }
    }
    fn istek_islemini_tamamla(&mut self) -> Result<(), String> {
        // K-332: rotanın taşımadığı yükleme her çıkış yolunda bu çağrıyla
        // birlikte silinir (red, 404/405, rota hatası, tüketmeden dönüş).
        let _yukleme = self.bekleyen_yukleme.take();
        let Some(yedek) = self.web_istek_yedegi.take() else {
            return Ok(());
        };
        let Some(taslak) = self.bekleyen_web_yaniti.take() else {
            if let Some(postgresql) = self.postgresql.as_mut() {
                let sonuc = postgresql.istek_baglamini_geri_al();
                postgresql.metrik_ozetini_yayinla();
                if let Err(hata) = sonuc {
                    eprintln!(
                        "PostgreSQL istek transaction'ı geri alınamadı: {}",
                        hata.mesaj
                    );
                }
            }
            self.web_guvenligi.istegi_geri_al();
            self.bekleyen_cerezler = yedek.bekleyen_cerezler;
            self.bekleyen_silinen_cerezler = yedek.bekleyen_silinen_cerezler;
            self.bekleyen_akis = None;
            self.bekleyen_baglanti_izni = None;
            self.bekleyen_head = false;
            return Ok(());
        };
        let commit = match self.web_guvenligi.istegi_tamamla(web_duvar_saati_ms()) {
            Ok(commit) => commit,
            Err(hata) => {
                eprintln!("Web güvenlik durumu commit edilemedi: {hata}");
                self.web_guvenligi.istegi_geri_al();
                self.bekleyen_cerezler = yedek.bekleyen_cerezler;
                self.bekleyen_silinen_cerezler = yedek.bekleyen_silinen_cerezler;
                return self
                    .web_yanit_taslagini_yaz(WebYanitTaslagi::Durum(
                        503,
                        dil::web_guvenligi::WEB_GUVENLIK_DURUMU_KAYDEDILEMEDI.into(),
                    ))
                    .map(|_| ());
            }
        };
        if let Some(postgresql) = self.postgresql.as_mut() {
            let sonuc = postgresql.istek_baglamini_tamamla();
            postgresql.metrik_ozetini_yayinla();
            if let Err(hata) = sonuc {
                eprintln!(
                    "PostgreSQL istek transaction'ı tamamlanamadı: {}",
                    hata.mesaj
                );
                self.bekleyen_cerezler = yedek.bekleyen_cerezler;
                self.bekleyen_silinen_cerezler = yedek.bekleyen_silinen_cerezler;
                let geri_alma = self.web_guvenligi.commiti_geri_al(commit);
                let mesaj = if hata.commit_sonucu_belirsiz_mi() {
                    "veritabanı commit sonucu belirsiz; uzlaştırma gerekli"
                } else {
                    "veritabanı istek transaction'ı tamamlanamadı"
                };
                if let Err(geri_alma) = geri_alma {
                    eprintln!("Web oturum commit'i geri alınamadı: {geri_alma}");
                }
                return self
                    .web_yanit_taslagini_yaz(WebYanitTaslagi::Durum(503, mesaj.into()))
                    .map(|_| ());
            }
        }
        match self.web_yanit_taslagini_yaz(taslak)? {
            YanitTeslimi::Yazildi => Ok(()),
            // İstemci yanıtı almadı: oturum commit'i geri alınır, worker
            // sonraki isteği kabul eder (W1). Yalnız geri almanın kendisi
            // başarısızsa güvenlik durumu belirsizdir ve süreç C022 ile biter.
            YanitTeslimi::IstemciKoptu => {
                self.bekleyen_cerezler = yedek.bekleyen_cerezler;
                self.bekleyen_silinen_cerezler = yedek.bekleyen_silinen_cerezler;
                self.web_guvenligi
                    .commiti_geri_al(commit)
                    .map_err(|geri_alma| {
                        format!(
                            "istemci yanıt sırasında koptu; web oturum transaction'ı geri alınamadı: {geri_alma}"
                        )
                    })
            }
        }
    }
    fn istek_islemini_geri_al(&mut self) {
        self.bekleyen_yukleme = None;
        if let Some(postgresql) = self.postgresql.as_mut() {
            let sonuc = postgresql.istek_baglamini_geri_al();
            postgresql.metrik_ozetini_yayinla();
            if let Err(hata) = sonuc {
                eprintln!(
                    "PostgreSQL istek transaction'ı geri alınamadı: {}",
                    hata.mesaj
                );
            }
        }
        if let Some(yedek) = self.web_istek_yedegi.take() {
            self.web_guvenligi.istegi_geri_al();
            self.bekleyen_cerezler = yedek.bekleyen_cerezler;
            self.bekleyen_silinen_cerezler = yedek.bekleyen_silinen_cerezler;
        }
        self.bekleyen_web_yaniti = None;
    }
    fn cerez_yaz(&mut self, ad: &str, deger: &str) -> Result<(), String> {
        if !dil::web_guvenligi::cerez_adi_gecerli(ad)
            || !dil::web_guvenligi::cerez_degeri_gecerli(deger)
        {
            return Err("çerez adı/değeri HTTP başlığı için güvenli değil".into());
        }
        self.bekleyen_cerezler.push(BekleyenCerez {
            ad: ad.to_string(),
            deger: deger.to_string(),
            azami_omur_saniye: None,
        });
        Ok(())
    }
    fn cerez_sil(&mut self, ad: &str) -> Result<(), String> {
        if !dil::web_guvenligi::cerez_adi_gecerli(ad) {
            return Err("çerez adı HTTP başlığı için güvenli değil".into());
        }
        self.bekleyen_silinen_cerezler.push(ad.to_string());
        Ok(())
    }
    fn eylem_baslat(&mut self) -> Result<(), dil::yorumlayici::EylemHatasi> {
        if let Some(mut postgresql) = self.postgresql.take() {
            let sonuc = postgresql.eylem_baslat();
            postgresql.metrik_ozetini_yayinla();
            match sonuc {
                Ok(()) => self.postgresql = Some(postgresql),
                Err(hata) => return Err(dil::yorumlayici::EylemHatasi::genel(hata.mesaj)),
            }
        }
        self.eylem_yedekleri.push(std::collections::HashMap::new());
        self.postgresql_yazma_eylemleri.push(false);
        Ok(())
    }
    fn eylem_tamamla(&mut self) -> Result<(), dil::yorumlayici::EylemHatasi> {
        let postgresql_sonucu = if let Some(mut postgresql) = self.postgresql.take() {
            let sonuc = postgresql.eylem_tamamla();
            postgresql.metrik_ozetini_yayinla();
            match sonuc {
                Ok(()) => {
                    self.postgresql = Some(postgresql);
                    Ok(())
                }
                Err(hata) if hata.commit_sonucu_belirsiz_mi() => Err(
                    dil::yorumlayici::EylemHatasi::commit_sonucu_belirsiz(hata.mesaj),
                ),
                Err(hata) => Err(dil::yorumlayici::EylemHatasi::genel(hata.mesaj)),
            }
        } else {
            Ok(())
        };
        self.postgresql_yazma_eylemleri
            .pop()
            .ok_or_else(|| dil::yorumlayici::EylemHatasi::genel("açık eylem transaction'ı yok"))?;
        let yedek = self
            .eylem_yedekleri
            .pop()
            .ok_or_else(|| dil::yorumlayici::EylemHatasi::genel("açık eylem transaction'ı yok"))?;
        match postgresql_sonucu {
            Ok(()) => Ok(()),
            Err(hata) => match self.eylem_dosya_yedegini_geri_al(yedek) {
                Ok(()) => Err(hata),
                Err(geri_alma) => {
                    let mesaj = format!("{}; dosya eylemi geri alınamadı: {geri_alma}", hata.mesaj);
                    Err(match hata.sinif {
                        dil::yorumlayici::EylemHataSinifi::Genel => {
                            dil::yorumlayici::EylemHatasi::genel(mesaj)
                        }
                        dil::yorumlayici::EylemHataSinifi::CommitSonucuBelirsiz => {
                            dil::yorumlayici::EylemHatasi::commit_sonucu_belirsiz(mesaj)
                        }
                    })
                }
            },
        }
    }
    fn eylem_geri_al(&mut self) -> Result<(), dil::yorumlayici::EylemHatasi> {
        let postgresql_sonucu = if let Some(mut postgresql) = self.postgresql.take() {
            let sonuc = postgresql.eylem_geri_al();
            postgresql.metrik_ozetini_yayinla();
            match sonuc {
                Ok(()) => {
                    self.postgresql = Some(postgresql);
                    Ok(())
                }
                Err(hata) => Err(dil::yorumlayici::EylemHatasi::genel(hata.mesaj)),
            }
        } else {
            Ok(())
        };
        self.postgresql_yazma_eylemleri
            .pop()
            .ok_or_else(|| dil::yorumlayici::EylemHatasi::genel("açık eylem transaction'ı yok"))?;
        let yedek = self
            .eylem_yedekleri
            .pop()
            .ok_or_else(|| dil::yorumlayici::EylemHatasi::genel("açık eylem transaction'ı yok"))?;
        let dosya_sonucu = self.eylem_dosya_yedegini_geri_al(yedek);
        match (postgresql_sonucu, dosya_sonucu) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(hata), Ok(())) => Err(hata),
            (Ok(()), Err(hata)) => Err(dil::yorumlayici::EylemHatasi::genel(hata)),
            (Err(hata), Err(geri_alma)) => Err(dil::yorumlayici::EylemHatasi::genel(format!(
                "{}; dosya eylemi geri alınamadı: {geri_alma}",
                hata.mesaj
            ))),
        }
    }
    fn yanit_gonder(&mut self, yanit: &str) {
        if self.web_istek_yedegi.is_some() {
            if self.bekleyen_web_yaniti.is_none() {
                self.bekleyen_web_yaniti = Some(WebYanitTaslagi::Govde(yanit.to_string()));
            }
            return;
        }
        let _ = self.web_yanit_taslagini_yaz(WebYanitTaslagi::Govde(yanit.to_string()));
    }
    fn dosya_yaniti_gonder(&mut self, yol: &str, tur: &str, ad: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::AgSunucusu)?;
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        if self.web_istek_yedegi.is_none() {
            return Err("dosya yanıtı yalnız web isteği içinde gönderilebilir".into());
        }
        if self.bekleyen_web_yaniti.is_some() {
            return Err("bu isteğin yanıtı zaten belirlendi".into());
        }
        let kayit = dil::icerik_turu::web_dosya_turu(tur)
            .ok_or_else(|| format!("\"{tur}\" dosya yanıtı için kayıtlı içerik türü değil"))?;
        let disposition = dil::icerik_turu::ek_disposition(ad).map_err(str::to_string)?;
        let gercek_yol = self.dosya_yolu(yol, false)?;
        let dosya = if dil::yetkinlik::veri_yolu_mu(yol) {
            dil::guvenlik::veri_koku::okuma_icin_ac(&gercek_yol, yol)?
        } else {
            dil::eposta::mime::dosyayi_guvenle_ac(&gercek_yol)
                .map_err(|_| format!("\"{yol}\" normal dosya olarak güvenle açılamadı"))?
        };
        let uzunluk = dosya
            .metadata()
            .map_err(|hata| format!("\"{yol}\" dosyası okunamadı: {hata}"))?
            .len();
        if uzunluk > dil::icerik_turu::WEB_DOSYA_YANITI_BAYTI {
            return Err(format!(
                "\"{yol}\" dosya yanıtı {} MiB sınırını aşıyor",
                dil::icerik_turu::WEB_DOSYA_YANITI_BAYTI / (1024 * 1024)
            ));
        }
        self.bekleyen_web_yaniti = Some(WebYanitTaslagi::Dosya(DosyaYaniti {
            dosya,
            uzunluk,
            icerik_turu: dil::icerik_turu::baslik_degeri(kayit),
            disposition,
        }));
        i64::try_from(uzunluk).map_err(|_| "dosya uzunluğu taştı".into())
    }
    fn turlu_yanit_gonder(&mut self, tur: &str, yanit: &str) {
        // Ayrıştırıcı türü denetledi; çalışma zamanı kapalı kümeyi yeniden
        // uygular (iz/oynatıcı ya da gömme yolu): kayıt dışı tür 500'dür.
        self.turlu_durumlu_yanit_gonder(tur, 200, yanit);
    }
    fn turlu_durumlu_yanit_gonder(&mut self, tur: &str, durum: u16, yanit: &str) {
        // RFC-0047 C (ADR-182): tür ve durum kapalı kümeler; dışı 500'dür.
        let taslak = match dil::icerik_turu::web_metin_turu(tur)
            .filter(|_| dil::agac::TURLU_YANIT_DURUMLARI.contains(&durum))
        {
            Some(kayit) => WebYanitTaslagi::Turlu(
                dil::icerik_turu::baslik_degeri(kayit),
                durum,
                yanit.to_string(),
            ),
            None => WebYanitTaslagi::Durum(500, "istek işlenemedi; sunucu hatası".into()),
        };
        self.web_taslagini_birak(taslak);
    }
    fn yontem_reddi_gonder(&mut self, izinli: &str, yanit: &str) {
        // RFC-0047 A (ADR-182): 405 + kanonik `Allow`.
        let ek = format!("Allow: {izinli}\r\n");
        self.web_taslagini_birak(WebYanitTaslagi::Ozel(405, ek, yanit.to_string()));
    }
    fn dav_kimligi(&mut self) -> Option<dil::yorumlayici::DavKimligi> {
        self.dav_kimligi_ver()
    }
    fn dav_istek_basliklari(&mut self) -> Vec<(String, String)> {
        self.dav_basliklarini_ver()
    }
    fn etag_yaz(&mut self, etag: &str) -> Result<(), String> {
        // Değer yorumlayıcıda kapalı etagc kümesiyle doğrulandı (CR/LF yok).
        self.bekleyen_etag = Some(etag.to_string());
        Ok(())
    }
    fn dav_ozet_dogrula(&mut self, ozet: Option<&str>) -> bool {
        self.dav_ozetini_dogrula(ozet)
    }
    fn dav_kovasi(&mut self, kova: dil::yorumlayici::DavKova, anahtar: &str) -> Result<(), i64> {
        self.dav_kovasini_isle(kova, anahtar)
    }
    fn dav_kimlik_reddi_gonder(&mut self) {
        let ek = self.dav_realm_basligi();
        let govde = dil::yorumlayici::DAV_KIMLIK_REDDI.to_string();
        self.web_taslagini_birak(WebYanitTaslagi::Ozel(401, ek, govde));
    }
    fn makine_anahtari(&mut self) -> Option<dil::yorumlayici::MakineAnahtari> {
        self.makine_anahtarini_ver()
    }
    fn makine_kimlik_reddi_gonder(&mut self) {
        let ek = self.bearer_basligi();
        let govde = dil::yorumlayici::MAKINE_KIMLIK_REDDI.to_string();
        self.web_taslagini_birak(WebYanitTaslagi::Ozel(401, ek, govde));
    }
    fn dav_kova_reddi_gonder(&mut self, saniye: i64) {
        let ek = format!("Retry-After: {}\r\n", saniye.max(1));
        let govde = dil::yorumlayici::DAV_KOVA_REDDI.to_string();
        self.web_taslagini_birak(WebYanitTaslagi::Ozel(429, ek, govde));
    }
    fn secenekler_gonder(&mut self, izinli: &str) {
        let ek = format!("Allow: {izinli}\r\nDAV: calendar-access, addressbook\r\n");
        self.web_taslagini_birak(WebYanitTaslagi::Ozel(200, ek, String::new()));
    }
    fn durum_yaniti_gonder(&mut self, durum: u16, yanit: &str) {
        if self.web_istek_yedegi.is_some() {
            if self.bekleyen_web_yaniti.is_none() {
                self.bekleyen_web_yaniti = Some(WebYanitTaslagi::Durum(durum, yanit.to_string()));
            }
            return;
        }
        let _ = self.web_yanit_taslagini_yaz(WebYanitTaslagi::Durum(durum, yanit.to_string()));
    }
    fn istek_tanisini_gunlukle(&mut self, durum: u16, tani: &dil::tani::Tani) {
        let istek = self
            .son_istek
            .as_ref()
            .map(|(yontem, hedef)| (yontem.as_str(), hedef.as_str()));
        eprintln!(
            "{}",
            dil::yorumlayici::istek_tani_gunluk_satiri(durum, tani, istek)
        );
    }
    fn yonlendir_gonder(&mut self, adres: &str) -> Result<(), String> {
        if !dil::web_guvenligi::yerel_yonlendirme_gecerli(adres) {
            return Err(
                "yönlendirme yalnız CR/LF içermeyen yerel `/...` adresine yapılabilir".into(),
            );
        }
        if self.web_istek_yedegi.is_some() {
            if self.bekleyen_web_yaniti.is_none() {
                self.bekleyen_web_yaniti = Some(WebYanitTaslagi::Yonlendirme(adres.to_string()));
            }
            return Ok(());
        }
        self.web_yanit_taslagini_yaz(WebYanitTaslagi::Yonlendirme(adres.to_string()))
            .map(|_| ())
    }
    fn yanit_onbellegine_izin_ver(&mut self, saniye: u32) {
        self.yanit_onbellegi = Some(saniye);
    }
    fn rota_guvenligini_denetle(
        &mut self,
        erisim: &dil::agac::RotaErisimi,
        csrf: Option<&str>,
        csrf_gerekli: bool,
    ) -> Result<(), dil::web_guvenligi::WebReddi> {
        let an = web_duvar_saati_ms();
        if csrf_gerekli {
            let karar = self
                .web_guvenligi
                .rate_limit_artir(dil::web_guvenligi::RateLimitTuru::Csrf, "csrf", an)
                .map_err(|_| dil::web_guvenligi::WebReddi {
                    durum: 503,
                    mesaj: "CSRF oran sınırı deposuna erişilemedi",
                })?;
            if !karar.izinli {
                if let Some(sink) = &self.metrik {
                    sink.rate_reject();
                }
                return Err(dil::web_guvenligi::WebReddi {
                    durum: 429,
                    mesaj: "çok fazla CSRF doğrulama isteği",
                });
            }
        }
        self.web_guvenligi.denetle(erisim, csrf, csrf_gerekli, an)?;
        if !matches!(erisim, dil::agac::RotaErisimi::HerkeseAcik) {
            let cozucu = self
                .veritabani_bildirimi
                .as_ref()
                .and_then(|bildirim| bildirim.istek_baglami_cozucusu.clone());
            if let Some(cozucu) = cozucu {
                let kullanici = self
                    .web_guvenligi
                    .oturum_bilgisi(an)
                    .map(|bilgi| bilgi.kullanici)
                    .ok_or(dil::web_guvenligi::WebReddi {
                        durum: 401,
                        mesaj: "bu rota kimliği doğrulanmış oturum istiyor",
                    })?;
                self.postgresql_oturumunu_al()
                    .map_err(|_| dil::web_guvenligi::WebReddi {
                        durum: 503,
                        mesaj: "veritabanı tenant bağlantısı kurulamadı",
                    })?
                    .istek_baglamini_baslat(&cozucu, &kullanici)
                    .map_err(|_| dil::web_guvenligi::WebReddi {
                        durum: 503,
                        mesaj: "veritabanı tenant bağlamı kurulamadı",
                    })?;
            }
        }
        Ok(())
    }
    fn birincil_surec(&mut self) -> bool {
        let kok = self
            .web_worker_kapisi()
            .map(|_| self.dosya_siniri_koku.as_path());
        web_isci_grubu::birincil_mi(kok)
    }
    fn istemci_adresi(&mut self) -> String {
        if self.web_istek_yedegi.is_some() {
            self.web_guvenligi.istemci_adresi().to_string()
        } else {
            String::new()
        }
    }
    fn csrf_belirteci(&mut self) -> Result<String, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::WebOturumu)?;
        self.istek_oturuma_dokundu = true;
        let an = web_duvar_saati_ms();
        let (csrf, yeni) = self
            .web_guvenligi
            .csrf_belirteci(an, dil::guvenlik::guvenli_belirtec_uret)?;
        if let Some(yeni) = yeni {
            self.oturum_cerezini_yaz(yeni);
        }
        Ok(csrf)
    }
    fn oturum_ac(&mut self, kullanici: &str, rol: &str) -> Result<(), String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::WebOturumu)?;
        self.istek_oturuma_dokundu = true;
        let an = web_duvar_saati_ms();
        let yeni = self.web_guvenligi.oturum_ac(
            kullanici.to_string(),
            rol.to_string(),
            an,
            dil::guvenlik::guvenli_belirtec_uret,
        )?;
        self.oturum_cerezini_yaz(yeni);
        Ok(())
    }
    fn oturum_kapat(&mut self) -> Result<(), String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::WebOturumu)?;
        self.istek_oturuma_dokundu = true;
        self.web_guvenligi.oturum_kapat();
        self.bekleyen_silinen_cerezler
            .push(self.oturum_cerez_adi().to_string());
        Ok(())
    }
    fn kullanici_oturumlarini_listele(
        &mut self,
        kullanici: &str,
    ) -> Result<Vec<Vec<(String, String)>>, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::WebOturumu)?;
        self.istek_oturuma_dokundu = true;
        self.web_guvenligi
            .kullanici_oturumlarini_listele(kullanici, web_duvar_saati_ms())
            .map(|oturumlar| {
                oturumlar
                    .into_iter()
                    .map(dil::web_guvenligi::oturum_satiri)
                    .collect()
            })
    }
    fn oturum_kimligini_iptal_et(&mut self, kimlik: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::WebOturumu)?;
        self.istek_oturuma_dokundu = true;
        let mevcut = self
            .web_guvenligi
            .oturum_bilgisi(web_duvar_saati_ms())
            .is_some_and(|bilgi| bilgi.kimlik == kimlik);
        let adet = self.web_guvenligi.oturum_kimligini_iptal_et(kimlik)?;
        if mevcut && adet == 1 {
            self.bekleyen_silinen_cerezler
                .push(self.oturum_cerez_adi().to_string());
        }
        Ok(adet)
    }
    fn totp_anahtari_uret(&mut self) -> Result<String, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        dil::guvenlik::totp_anahtari_uret()
    }
    fn uygulama_parolasi_uret(
        &mut self,
    ) -> Result<dil::guvenlik::uygulama_parolasi::UretilenParola, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        // RFC-0047 E (ADR-182): etkin anahtar ilk bildirimdir; değer K-339
        // credential/ortam modeliyle okunur, şifreleme anahtarından türetilmez.
        let etkin = self
            .uygulama_parolasi_anahtarlari
            .first()
            .ok_or_else(|| "proje bildiriminde `uygulama_parolası_anahtarları` yok".to_string())?;
        let hex = gizli_degeri_oku(&etkin.credential, 4096, TekSatir).map_err(|h| {
            sir_hatasi(
                h,
                &etkin.credential,
                "uygulama parolası anahtarını taşımıyor",
            )
        })?;
        let anahtar = dil::guvenlik::gizli::anahtar_coz(&hex)?;
        let mut rastgele = [0u8; dil::guvenlik::uygulama_parolasi::RASTGELE_BAYT];
        getrandom::fill(&mut rastgele)
            .map_err(|hata| format!("işletim sistemi güvenli rastgelelik vermedi: {hata}"))?;
        dil::guvenlik::uygulama_parolasi::uret(&anahtar, &etkin.kimlik, &rastgele)
    }
    fn eposta_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        zaman_asimi_ms: i64,
    ) -> Result<i64, String> {
        let baslangic = std::time::Instant::now();
        self.politika.gerektir(dil::yetkinlik::Yetkinlik::Ag)?;
        let url = match baglanti {
            Some(url) => url.to_string(),
            None => {
                let degisken = self.eposta_baglanti_degiskeni.clone().ok_or_else(|| {
                    "proje bildiriminde `e_posta_bağlantı_değişkeni` yok".to_string()
                })?;
                gizli_degeri_oku(&degisken, 65536, TekSatir)
                    .map_err(|h| sir_hatasi(h, &degisken, "SMTP bağlantı URL'sini taşımıyor"))?
            }
        };
        let ayar = dil::eposta::EpostaAyari::ayristir(&url)?;
        let sema = if ayar.implicit_tls { "smtps" } else { "smtp" };
        let hedef = self
            .politika
            .ag_istegini_denetle(&format!("{}://{}:{}", sema, ayar.konak, ayar.kapi))?;
        let politika = self.politika.clone();
        let kimlik = dil::guvenlik::guvenli_belirtec_uret()?;
        let saniye = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|s| s.as_secs() as i64)
            .unwrap_or(0);
        let tarih = dil::eposta::rfc2822_tarih(saniye);
        dil::eposta::gonder(
            &ayar,
            &dil::eposta::Ileti {
                alici,
                konu,
                govde,
                kimlik: &kimlik[..32],
                tarih: &tarih,
            },
            // K-371: 20 sn tavanı ve dış son tarihin kalanı; ortam/sır
            // hazırlığına giden süre aynı mutlak bütçeden düşülür.
            std::time::Duration::from_millis(
                u64::try_from(zaman_asimi_ms).map_err(|_| "SMTP bütçesi geçersiz")?,
            )
            .checked_sub(baslangic.elapsed())
            .ok_or("SMTP bütçesi doldu")?,
            &|ip| politika.cozulmus_ipyi_denetle(ip),
        )?;
        let _ = hedef;
        Ok(1)
    }
    fn eposta_mime_gonder(
        &mut self,
        baglanti: Option<&str>,
        alici: &str,
        konu: &str,
        govde: &str,
        secenek: &dil::eposta::MimeGonderim<'_>,
    ) -> Result<i64, String> {
        let baslangic = std::time::Instant::now();
        let sonuc = (|| {
            self.politika.gerektir(dil::yetkinlik::Yetkinlik::Ag)?;
            // K-378: ekler SMTP ayarından ve ağdan önce okunur; ret ölçülebilir.
            let izin = self.eposta_ek_izni.clone();
            let ekler = dil::eposta::mime::ekleri_izinle_oku(secenek.ekler, &izin, &mut |yol| {
                self.politika
                    .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
                let gercek = self.dosya_yolu(yol, false)?;
                if dil::yetkinlik::veri_yolu_mu(yol) {
                    return dil::guvenlik::veri_koku::okuma_icin_ac(&gercek, yol);
                }
                dil::eposta::mime::dosyayi_guvenle_ac(&gercek)
            })
            .map_err(|neden| format!("{YEREL_EK_REDDI}{neden}"))?;
            let url = match baglanti {
                Some(url) => url.to_string(),
                None => {
                    let ad = self
                        .eposta_baglanti_degiskeni
                        .as_ref()
                        .ok_or("SMTP ortam ayarı yok")?;
                    gizli_degeri_oku(ad, 65536, TekSatir).map_err(|h| match h {
                        SirHatasi::Yok => "SMTP ortam değeri yok".to_string(),
                        SirHatasi::Gecersiz(neden) => {
                            format!("SMTP gizli değeri okunamadı: {neden}")
                        }
                    })?
                }
            };
            let ayar = dil::eposta::EpostaAyari::ayristir(&url)?;
            let sema = if ayar.implicit_tls { "smtps" } else { "smtp" };
            self.politika
                .ag_istegini_denetle(&format!("{sema}://{}:{}", ayar.konak, ayar.kapi))?;
            let ekler: Vec<_> = ekler
                .iter()
                .map(|ek| dil::eposta::mime::EkDosya {
                    ad: &ek.ad,
                    tur: ek.tur,
                    baytlar: &ek.baytlar,
                })
                .collect();
            let mime = dil::eposta::mime::MimeSecenekleri {
                yanit_adresi: (!secenek.yanit_adresi.is_empty()).then_some(secenek.yanit_adresi),
                html: (!secenek.html.is_empty()).then_some(secenek.html),
                ekler: &ekler,
            };
            let kimlik = dil::guvenlik::guvenli_belirtec_uret()?;
            let saniye = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|sure| sure.as_secs() as i64)
                .unwrap_or(0);
            let tarih = dil::eposta::rfc2822_tarih(saniye);
            let azami = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
                .eposta()
                .zaman_asimi_ms();
            let ms = u64::try_from(secenek.zaman_asimi_ms.min(azami))
                .map_err(|_| "MIME bütçesi geçersiz")?;
            let kalan = std::time::Duration::from_millis(ms)
                .checked_sub(baslangic.elapsed())
                .ok_or("MIME bütçesi doldu")?;
            let politika = self.politika.clone();
            dil::eposta::mime::gonder(
                &ayar,
                &dil::eposta::Ileti {
                    alici,
                    konu,
                    govde,
                    kimlik: &kimlik[..32],
                    tarih: &tarih,
                },
                &mime,
                kalan,
                &|ip| politika.cozulmus_ipyi_denetle(ip),
            )?;
            Ok(1)
        })();
        sonuc.map_err(mime_hatasini_maskele)
    }
    fn gizli_sifrele(&mut self, duz: &str) -> Result<String, String> {
        let anahtar = self.gizli_anahtari()?;
        let mut nonce = [0u8; 24];
        getrandom::fill(&mut nonce)
            .map_err(|hata| format!("işletim sistemi güvenli rastgelelik vermedi: {hata}"))?;
        dil::guvenlik::gizli::sifrele(&anahtar, &nonce, duz)
    }
    fn gizli_coz(&mut self, sifreli: &str) -> Result<String, String> {
        let anahtar = self.gizli_anahtari()?;
        dil::guvenlik::gizli::coz(&anahtar, sifreli)
    }
    fn gorsel_kucult(&mut self, kaynak: &str, hedef: &str, azami: i64) -> Result<i64, String> {
        if dil::yetkinlik::veri_yolu_mu(kaynak) || dil::yetkinlik::veri_yolu_mu(hedef) {
            // K-394 AÇIK: görsel dönüştürücü yol tabanlıdır; veri kökü dışı.
            return Err(
                "görsel küçültme veri kökü (`veri:`) yollarını bu sürümde desteklemez".into(),
            );
        }
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::DosyaYazma)?;
        let kaynak_yolu = self.dosya_yolu(kaynak, false)?;
        let hedef_yolu = self.dosya_yolu(hedef, true)?;
        let azami = u32::try_from(azami)
            .map_err(|_| "azami kenar 1..8192 piksel arasında olmalı".to_string())?;
        dil::gorsel::kucult(&kaynak_yolu, &hedef_yolu, azami)?;
        let bayt = std::fs::metadata(&hedef_yolu)
            .map_err(|hata| format!("hedef görsel okunamadı: {hata}"))?
            .len();
        Ok(i64::try_from(bayt).unwrap_or(i64::MAX))
    }
    /// K-368 (ZM-F021): aşım "yanlış kod" değildir; parola doğrulaması gibi
    /// kod denetlenmeden sabit 429/503 yanıtı.
    fn totp_dogrula(&mut self, gizli: &str, kod: &str) -> bool {
        let durum = match self.totp_adimi(gizli, kod) {
            Ok(_) => return true,
            Err(hata) if hata == dil::web_guvenligi::GIRIS_ORAN_ASIMI => 429,
            Err(hata) if hata == dil::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK => 503,
            Err(_) => return false,
        };
        let yanit = match durum {
            429 => dil::web_guvenligi::GIRIS_ORAN_ASIMI,
            _ => dil::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK,
        };
        self.durum_yaniti_gonder(durum, yanit);
        false
    }
    fn totp_adimi(&mut self, gizli: &str, kod: &str) -> Result<i64, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        if self.web_istek_yedegi.is_some() {
            let karar = self.web_guvenligi.rate_limit_artir(
                dil::web_guvenligi::RateLimitTuru::Giris,
                "totp",
                web_duvar_saati_ms(),
            );
            match karar {
                Ok(karar) if karar.izinli => {}
                Ok(_) => {
                    if let Some(sink) = &self.metrik {
                        sink.rate_reject();
                    }
                    return Err(dil::web_guvenligi::GIRIS_ORAN_ASIMI.into());
                }
                Err(_) => return Err(dil::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK.into()),
            }
        }
        let saniye = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|s| s.as_secs() as i64)
            .unwrap_or(0);
        dil::guvenlik::totp_adimi(gizli, kod, saniye)
            .ok_or_else(|| dil::guvenlik::TOTP_REDDI.into())
    }
    fn parola_ozeti_uret(&mut self, parola: &str) -> Result<String, String> {
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::Kriptografi)?;
        if self.web_istek_yedegi.is_some() {
            let karar = self.web_guvenligi.rate_limit_artir(
                dil::web_guvenligi::RateLimitTuru::Giris,
                "parola",
                web_duvar_saati_ms(),
            );
            match karar {
                Ok(karar) if karar.izinli => {}
                Ok(_) => {
                    if let Some(sink) = &self.metrik {
                        sink.rate_reject();
                    }
                    return Err(dil::web_guvenligi::GIRIS_ORAN_ASIMI.into());
                }
                Err(_) => return Err(dil::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK.into()),
            }
        }
        dil::guvenlik::parola_ozeti_uret(parola)
    }
    fn parola_dogrula(&mut self, parola: &str, ozet: &str) -> bool {
        if !self
            .politika
            .izin_verir(dil::yetkinlik::Yetkinlik::Kriptografi)
        {
            return false;
        }
        if self.web_istek_yedegi.is_none() {
            return dil::guvenlik::parola_dogrula(parola, ozet);
        }
        let karar = self.web_guvenligi.rate_limit_artir(
            dil::web_guvenligi::RateLimitTuru::Giris,
            "parola",
            web_duvar_saati_ms(),
        );
        match karar {
            Ok(karar) if karar.izinli => dil::guvenlik::parola_dogrula(parola, ozet),
            Ok(_) => {
                if let Some(sink) = &self.metrik {
                    sink.rate_reject();
                }
                self.durum_yaniti_gonder(429, dil::web_guvenligi::GIRIS_ORAN_ASIMI);
                false
            }
            Err(_) => {
                self.durum_yaniti_gonder(503, dil::web_guvenligi::GIRIS_ORAN_DEPOSU_YOK);
                false
            }
        }
    }
    fn sensor_acik_mi(&mut self, _ad: &str) -> bool {
        // Donanım bağlı değil: simülatörde sensörler kapalı okunur (bölüm 17).
        false
    }
    fn isik_ayarla(&mut self, ad: &str, yansin: bool) {
        if self.politika.izin_verir(dil::yetkinlik::Yetkinlik::Donanim) {
            println!("[ışık] {} {}", ad, if yansin { "yandı" } else { "söndü" });
        }
    }
    fn bekle_ms(&mut self, milisaniye: i64) {
        std::thread::sleep(std::time::Duration::from_millis(milisaniye.max(0) as u64));
    }
    fn an_ms(&mut self) -> i64 {
        self.baslangic.elapsed().as_millis() as i64
    }
    fn rastgele(&mut self, alt: i64, ust: i64) -> i64 {
        self.rastgele.aralikta(alt, ust)
    }
    fn kurumsal_alan(&mut self, ad: &str) -> Result<String, String> {
        KAMU_SON_EKLERI
            .get()
            .map(|liste| liste.kurumsal_alan(ad))
            .ok_or_else(|| "proje `kamu_son_ekleri` bildirmiyor".into())
    }
    fn dosya_dkim_govde_ozeti(&mut self, yol: &str, bas: i64, kip: &str) -> Result<String, String> {
        use std::io::{Seek, SeekFrom};
        self.politika
            .gerektir(dil::yetkinlik::Yetkinlik::dosya_icin(yol, false))?;
        let kip = dil::dkim_kripto::GovdeKipi::ayristir(kip)
            .ok_or_else(|| "aralık: gövde kipi simple ya da relaxed olmalı".to_string())?;
        let mut dosya = self.okuma_icin_ac(yol)?;
        let boy = dosya
            .metadata()
            .map_err(|hata| format!("\"{yol}\" dosyası okunamadı: {}", hata.kind()))?
            .len();
        let bas = u64::try_from(bas)
            .ok()
            .filter(|bas| *bas <= boy)
            .ok_or_else(|| format!("aralık: gövde başı {bas} dosya boyunun ({boy}) dışında"))?;
        dosya
            .seek(SeekFrom::Start(bas))
            .map_err(|hata| format!("\"{yol}\" dosyası okunamadı: {}", hata.kind()))?;
        dil::dkim_kripto::govde_ozetini_akit(&mut dosya, kip, yol)
    }
    fn dkim_imzala(
        &mut self,
        anahtar: &str,
        algoritma: &str,
        veri: &str,
    ) -> Result<String, String> {
        let depo = dkim::DKIM_ANAHTARLARI
            .get()
            .ok_or_else(|| "anahtar_bilinmiyor".to_string())?;
        depo.imzala(anahtar, algoritma, veri)
            .map_err(|hata| hata.turu().to_string())
    }

    fn dns_sorgula(
        &mut self,
        ad: &str,
        tur: dil::dns_teli::KayitTuru,
        zaman_asimi_ms: i64,
    ) -> Result<dil::dns_teli::Cozum, dil::dns_teli::DnsHatasi> {
        // K-390: politika katmanı `dns` yetkinliğini denetledi; çözücü yalnız
        // proje bildiriminden gelir (bildirimsiz akışta kapalı).
        let Some(ayar) = self.dns.as_ref() else {
            return Err(dil::dns_teli::DnsHatasi::yeni(
                dil::dns_teli::DnsHataTuru::Ag,
                "dns_çözücü bildirilmedi",
            ));
        };
        let azami = std::time::Duration::from_millis(zaman_asimi_ms.max(0) as u64);
        dil::dns_istemcisi::sorgula(ayar, ad, tur, azami)
    }
}

fn calistir_komutu(girdi: &KaynakGirdisi) -> ExitCode {
    calistir_gercek_io_ile(girdi, WebModu::Kapali, girdi.politikasi(), None)
}

/// K-082: localhost web prototipi üretim korkuluğunu yalnız açık opt-in'le geçer.
fn calistir_deneysel_web_komutu(girdi: &KaynakGirdisi) -> ExitCode {
    // K-400: systemd soket devri üretim yoludur; deneysel kip onu almaz ve
    // sessizce 127.0.0.1'e geri dönmek yerine açıkça reddeder. Adlı dinleyici
    // bildirimli projede devir K-376 doğrulamasına aittir.
    if girdi.dinleyiciler().is_empty()
        && (std::env::var_os("LISTEN_FDS").is_some() || std::env::var_os("LISTEN_PID").is_some())
    {
        eprintln!(
            "--deneysel-web systemd soket devri almaz; dinleyici yalnız 127.0.0.1'e bağlanır. {DENEYSEL_URETIM_ONERISI}"
        );
        return ExitCode::from(2);
    }
    eprintln!(
        "UYARI: deneysel web yüzeyi yalnız localhost eğitim/prototipi içindir; üretim güvenlik sözleşmesi değildir."
    );
    calistir_gercek_io_ile(girdi, WebModu::Deneysel, girdi.politikasi(), None)
}

fn calistir_guvenli_web_komutu(
    girdi: &KaynakGirdisi,
    origin: AgHedefi,
    worker_kapi: Option<u16>,
    oran_ayari: Option<dil::web_guvenligi::BellekOranAyari>,
    metrik: Option<std::sync::Arc<web_metrikleri::Sink>>,
    listener_profile: Option<web_listener::Profile>,
) -> ExitCode {
    eprintln!("Zee worker build: {}", dil::surum::json());
    eprintln!(
        "Güvenli web profili: yalnız 127.0.0.1 üzerindeki HTTPS reverse proxy güvenilir; origin {}.",
        origin.yazimi()
    );
    if let Some(ayar) = oran_ayari {
        if ayar.doluluk() == dil::web_guvenligi::OranDoluluk::EnEski {
            eprintln!("En eski uç nokta sayacı tahliye edilebilir: bu kota sıfırlanabilir; proxy ortak saldırı kotası zorunludur. Giriş/CSRF tahliye edilmez.");
        }
        eprintln!("Oran deposu süreç başına bellekte: restart kotayı sıfırlar; çok worker için proxy ortak saldırı kotası gerekir.");
    }
    calistir_gercek_io_ile(
        girdi,
        WebModu::GuvenliProxy {
            origin,
            worker_kapi,
            oran_ayari,
            listener_profile,
        },
        girdi.politikasi(),
        metrik,
    )
}

/// Çocuk modu (K-047): ağ/sunucu kapalı, dosyalar çalışma klasörüyle sınırlı.
fn calistir_guvenli_komutu(girdi: &KaynakGirdisi) -> ExitCode {
    if !girdi.dinleyiciler().is_empty() {
        eprintln!("--güvenli çocuk modu adlı dinleyici devralamaz; projenin `dinleyiciler` bildirimini kaldırın ya da --güvenli olmadan çalıştırın");
        return ExitCode::from(2);
    }
    calistir_gercek_io_ile(
        girdi,
        WebModu::Kapali,
        dil::yetkinlik::YetkinlikPolitikasi::cocuk(),
        None,
    )
}

fn calistir_gercek_io_ile(
    girdi: &KaynakGirdisi,
    web_modu: WebModu,
    politika: dil::yetkinlik::YetkinlikPolitikasi,
    metrik: Option<std::sync::Arc<web_metrikleri::Sink>>,
) -> ExitCode {
    // K-376: adlı dinleyici devri kaynak derlenip yürütülmeden önce doğrulanır.
    if let Err(hata) = adli_dinleyici::hazirla(girdi.dinleyiciler(), web_isci_grubu::isci_mi()) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    // K-440: ilk gizli değer okunmadan önce.
    if cekirdek_dokumu::gerekli_mi(girdi, &web_modu) {
        if let Err(hata) = cekirdek_dokumu::kapat() {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
    }
    // K-381 A2b: TLS kimliği yürütmeden önce yüklenir; hata çıkış 2 (anahtar içeriği yazılmaz).
    #[cfg(unix)]
    if let Some(tls) = girdi
        .proje
        .as_ref()
        .and_then(|p| p.ana_bildirim().baglanti.tls.as_ref())
    {
        if let Err(hata) = ag_tls::hazirla(tls) {
            eprintln!("bağlantı TLS'i: {hata}");
            return ExitCode::from(2);
        }
    }
    if let Err(hata) = dns_hazirla(girdi) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    if let Err(hata) = dkim_hazirla(girdi) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    if let Err(hata) = dav_ucu::uretim_anahtarlarini_sina(girdi, &web_modu) {
        eprintln!("{hata}");
        return ExitCode::from(2);
    }
    let test_koku = match http_guven_koku::yukle(girdi) {
        Ok(kok) => kok,
        Err(hata) => {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
    };
    let mut taban = girdi.gercek_io(web_modu, program_argumanlari(), politika.clone());
    taban.metrik = metrik;
    taban.http_test_guven_koku = test_koku;
    let guvenilir_betikler = taban.guvenilir_betikler.clone();
    let mut io = dil::yorumlayici::PolitikaliIo::politikali(taban, politika.clone());
    calistir_io_ile(girdi, &politika, &mut io, Some(&guvenilir_betikler))
}

/// K-390 (RFC-0044 B1): `dns_dnssec: "zorunlu"` bildiriminde çözücünün
/// doğruladığı kaynak yürütülmeden sınanır; sınanamazsa süreç başlamaz.
fn dns_hazirla(girdi: &KaynakGirdisi) -> Result<(), String> {
    let Some(ayar) = girdi.proje.as_ref().and_then(|p| p.ana_bildirim().dns) else {
        return Ok(());
    };
    kamu_son_eklerini_yukle(girdi)?;
    if ayar.dnssec == dil::dns_teli::DnssecKipi::Zorunlu {
        dil::dns_istemcisi::dnssec_sina(&ayar)
            .map_err(|hata| format!("dns_dnssec zorunlu: {hata}"))?;
    }
    Ok(())
}

/// K-397 B3 (ADR-174): `dkim_anahtarları` yürütmeden önce yüklenir; K-413
/// ile `dns` varsa yayımlanmış `p=` eşleşmesi anahtar başına denetlenir.
fn dkim_hazirla(girdi: &KaynakGirdisi) -> Result<(), String> {
    let Some(proje) = girdi.proje.as_ref() else {
        return Ok(());
    };
    // K-413: `dns` bildirimi yoksa yayımlanmış anahtar denetimi atlanır.
    let bildirim = proje.ana_bildirim();
    dkim::hazirla(&bildirim.dkim_anahtarlari, bildirim.dns.as_ref())
}

/// K-390 B1b (ADR-177): süreçte tek proje; liste açılışta bir kez okunur,
/// exact SHA-256 tutmazsa ya da ayrıştırılamazsa süreç başlamaz (çıkış 2).
static KAMU_SON_EKLERI: std::sync::OnceLock<dil::kamu_son_ekleri::KamuSonEkleri> =
    std::sync::OnceLock::new();

fn kamu_son_eklerini_yukle(girdi: &KaynakGirdisi) -> Result<(), String> {
    let Some(proje) = girdi.proje.as_ref() else {
        return Ok(());
    };
    let Some(bildirim) = proje.ana_bildirim().kamu_son_ekleri.clone() else {
        return Ok(());
    };
    let yol = proje.ana_kok().join(&bildirim.yol);
    let hata = |neden: String| format!("kamu_son_ekleri \"{}\": {neden}", bildirim.yol);
    let icerik = std::fs::read(&yol).map_err(|e| hata(format!("okunamadı ({})", e.kind())))?;
    let ozet: String = {
        use sha2::{Digest, Sha256};
        Sha256::digest(&icerik)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    if ozet != bildirim.ozet {
        return Err(hata(format!(
            "SHA-256 bildirilen özetle uyuşmuyor (dosyanın özeti {ozet})"
        )));
    }
    let liste = dil::kamu_son_ekleri::KamuSonEkleri::ayristir(&icerik).map_err(hata)?;
    let _ = KAMU_SON_EKLERI.set(liste);
    Ok(())
}

/// `guvenilir_betikler` verilirse (gerçek web adaptörü) program derlendikten
/// sonra ve ilk istekten önce derlenen birimlerin değişmez betik özetleriyle
/// bir kez doldurulur (K-379).
fn calistir_io_ile(
    girdi: &KaynakGirdisi,
    politika: &dil::yetkinlik::YetkinlikPolitikasi,
    io: &mut dyn dil::yorumlayici::GirdiCikti,
    guvenilir_betikler: Option<&GuvenilirBetikler>,
) -> ExitCode {
    let _derleme_kapsami = dil::test_kapsami::derleme_baslat(girdi.kapsam.is_some());
    let mut kaynaklar = if girdi.kapsam.is_some() {
        Some(std::collections::BTreeMap::new())
    } else {
        None
    };
    if let Some(m) = &mut kaynaklar {
        if let Err(hata) = dil_kapsam::kaynak_ekle(m, &girdi.koken, &girdi.kaynak) {
            eprintln!("{hata}");
            return ExitCode::FAILURE;
        }
    }
    let mut birim_kaynaklari = Vec::new();
    let mut yukleyici = |istek: dil::BirimIstegi<'_>| {
        let birim = girdi.birim_yukle(istek)?;
        if let Some(m) = &mut kaynaklar {
            dil_kapsam::kaynak_ekle(m, &birim.koken, &birim.kaynak)?;
        }
        if guvenilir_betikler.is_some() {
            birim_kaynaklari.push(birim.kaynak.clone());
        }
        Ok(birim)
    };
    let program =
        match dil::kaynagi_derle_kokenlerle(&girdi.kaynak, Some(&girdi.koken), &mut yukleyici) {
            Ok(program) => program,
            Err(tani) => {
                eprint!("{}", tani_raporu(&tani, &girdi.kaynak));
                return ExitCode::FAILURE;
            }
        };
    if let Some(kume) = guvenilir_betikler {
        let ozetler = kaynak_betik_ozetleri(
            std::iter::once(girdi.kaynak.as_str())
                .chain(birim_kaynaklari.iter().map(String::as_str)),
        );
        let _ = kume.betikler.set(ozetler);
        let _ = kume.makine_yollari.set(program.makine_uc_noktasi_yollari());
        let _ = kume.dav_yollari.set(program.dav_yollari());
    }
    if let Err(tani) = dil::cozumleyici::yetkinlikleri_denetle(&program, politika)
        .and_then(|()| girdi.kimlik_cozuculerini_denetle(&program))
    {
        eprint!("{}", tani_raporu(&tani, &girdi.kaynak));
        return ExitCode::FAILURE;
    }
    let nobetci = match kaynaklar {
        Some(m) => match dil::test_kapsami::baslat(&program, &girdi.koken, m) {
            Ok(n) => Some(n),
            Err(h) => {
                eprintln!("{h}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let sonuc = dil::yorumlayici::calistir_io_kodla(&program, io);
    if let (Some(n), Some(r)) = (nobetci, girdi.kapsam.as_ref()) {
        if let Err(hata) = n
            .bitir(sonuc.as_ref().is_ok_and(|code| *code == 0))
            .and_then(|v| r.yaz(v))
        {
            eprintln!("{hata}");
            return ExitCode::FAILURE;
        }
    }
    match sonuc {
        // K-069: `programı N ile bitir` süreç çıkış kodu olur (0–255).
        Ok(kod) => ExitCode::from(kod.clamp(0, 255) as u8),
        Err(tani) => {
            eprint!("{}", tani_raporu(&tani, &girdi.kaynak));
            ExitCode::FAILURE
        }
    }
}

fn dene_kopru_komutu(girdi: &KaynakGirdisi, native_test: Option<dil_web_test::Plan>) -> ExitCode {
    let sonuc = dene_komutu(girdi);
    if let Some(plan) = native_test {
        if let Err(hata) = plan.calistir(
            sonuc == ExitCode::SUCCESS,
            &girdi.kaynak,
            &girdi.koken,
            girdi.kapsam.as_ref().and_then(dil_kapsam::Rapor::ozet),
        ) {
            eprintln!("{hata}");
            return ExitCode::from(2);
        }
    }
    sonuc
}

fn dene_komutu(girdi: &KaynakGirdisi) -> ExitCode {
    let _derleme_kapsami = dil::test_kapsami::derleme_baslat(girdi.kapsam.is_some());
    let mut kaynaklar = if girdi.kapsam.is_some() {
        Some(std::collections::BTreeMap::new())
    } else {
        None
    };
    if let Some(m) = &mut kaynaklar {
        if let Err(hata) = dil_kapsam::kaynak_ekle(m, &girdi.koken, &girdi.kaynak) {
            eprintln!("{hata}");
            return ExitCode::FAILURE;
        }
    }
    let mut yuklenenler = std::collections::BTreeSet::from([girdi.koken.clone().into()]);
    let mut yukleyici = |istek: dil::BirimIstegi<'_>| {
        let birim = girdi.birim_yukle(istek)?;
        if let Some(m) = &mut kaynaklar {
            dil_kapsam::kaynak_ekle(m, &birim.koken, &birim.kaynak)?;
        }
        yuklenenler.insert(birim.koken.clone().into());
        Ok(birim)
    };
    let program =
        match dil::kaynagi_derle_kokenlerle(&girdi.kaynak, Some(&girdi.koken), &mut yukleyici) {
            Ok(program) => program,
            Err(tani) => {
                eprint!("{}", tani_raporu(&tani, &girdi.kaynak));
                return ExitCode::FAILURE;
            }
        };
    if let Some(proje) = &girdi.proje {
        kosulmayan_testler::uyar(proje.ana_kok(), &yuklenenler);
    }
    // `dene` toplayan IO ile koşar, gerçek ağa çıkmaz (K-387 öncesi profil).
    if let Err(tani) =
        dil::cozumleyici::yetkinlikleri_denetle(&program, &girdi.yan_etkisiz_politika())
            .and_then(|()| girdi.kimlik_cozuculerini_denetle(&program))
    {
        eprint!("{}", tani_raporu(&tani, &girdi.kaynak));
        return ExitCode::FAILURE;
    }
    let nobetci = match kaynaklar {
        Some(m) => match dil::test_kapsami::baslat(&program, &girdi.koken, m) {
            Ok(n) => Some(n),
            Err(h) => {
                eprintln!("{h}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let sonuclar = dil::programi_dene_oturum_ayariyla(&program, girdi.oturum_ayari());
    if let (Some(n), Some(r)) = (nobetci, girdi.kapsam.as_ref()) {
        if let Err(hata) = n
            .bitir(sonuclar.iter().all(|s| s.hata.is_none()))
            .and_then(|v| r.yaz(v))
        {
            eprintln!("{hata}");
            return ExitCode::FAILURE;
        }
    }
    if sonuclar.is_empty() {
        println!("Bu dosyada test yok. Test eklemek için: test \"açıklama\"");
        return ExitCode::SUCCESS;
    }
    let mut gecen = 0usize;
    for sonuc in &sonuclar {
        match &sonuc.hata {
            None => {
                println!("✓ {}", sonuc.ad);
                gecen += 1;
            }
            Some(tani) => {
                println!("✗ {}", sonuc.ad);
                eprint!("{}", tani_raporu(tani, &girdi.kaynak));
            }
        }
    }
    let kalan = sonuclar.len() - gecen;
    println!(
        "\n{} test: {} geçti, {} kaldı",
        sonuclar.len(),
        gecen,
        kalan
    );
    if kalan == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// K-384/K-396: dosyadan bağlantıya aktarımın Zee yolu ve (base64 ise)
/// kodlanmış çıktı penceresi; satırlı aralıksız biçim tüm çıktıdır.
#[cfg(unix)]
fn dosya_aktarimi(
    islem: &dil::yorumlayici::BaglantiIslemi,
) -> Option<(&String, Option<(u64, u64)>)> {
    match islem {
        dil::yorumlayici::BaglantiIslemi::DosyaAktar(yol) => Some((yol, None)),
        dil::yorumlayici::BaglantiIslemi::Base64Aktar { yol, aralik } => {
            Some((yol, Some(aralik.unwrap_or((0, u64::MAX)))))
        }
        _ => None,
    }
}

#[cfg(test)]
mod web_profili_testleri {
    use super::*;
    use dil::yorumlayici::GirdiCikti;
    use std::io::{Read, Write};

    fn proxy_istegini_denetle(
        ham: &str,
        origin: &AgHedefi,
        yontem: &str,
    ) -> Result<String, (u16, &'static str)> {
        let baslik = HttpIstekBasligi::ayristir(ham.as_bytes()).unwrap();
        guvenli_proxy_istegini_denetle(&baslik, origin, yontem, false)
    }

    #[test]
    fn guvenli_origin_ortak_ag_hedefiyle_kanoniklenir() {
        let origin = AgHedefi::https_origininden("https://PANEL.Example:8443").expect("origin");
        assert_eq!(origin.otoritesi(), "panel.example:8443");
        assert_eq!(origin.yazimi(), "https://panel.example:8443");
        let ipv6 = AgHedefi::https_origininden("https://[2001:db8::1]:8443").expect("IPv6 origin");
        assert_eq!(ipv6.otoritesi(), "[2001:db8::1]:8443");
        for gecersiz in [
            "http://panel.example",
            "https://panel.example/yol",
            "https://kisi@panel.example",
            "https://panel_example",
            "https://[2001:db8::1",
            "https://panel.example:+443",
            "https://panel.example:0",
            "https://panel.example:65536",
        ] {
            assert!(AgHedefi::https_origininden(gecersiz).is_err(), "{gecersiz}");
        }
    }

    #[test]
    fn web_modu_bayragi_tekrarlanamaz_ve_origin_argumandan_ayiklanir() {
        let mut argumanlar = vec![
            "çalıştır".into(),
            "--web-proxy".into(),
            "https://panel.example".into(),
            "uygulama.dil".into(),
        ];
        assert!(matches!(
            web_modunu_ayikla(&mut argumanlar),
            Ok(WebModu::GuvenliProxy { .. })
        ));
        assert_eq!(argumanlar, vec!["çalıştır", "uygulama.dil"]);

        let mut tekrar = vec![
            "çalıştır".into(),
            "--deneysel-web".into(),
            "--deneysel-web".into(),
            "uygulama.dil".into(),
        ];
        assert!(web_modunu_ayikla(&mut tekrar).is_err());

        let mut worker = vec![
            "çalıştır".into(),
            "--web-worker-port".into(),
            "18092".into(),
            "--web-proxy".into(),
            "https://panel.example".into(),
            "uygulama.dil".into(),
        ];
        assert!(matches!(
            web_modunu_ayikla(&mut worker),
            Ok(WebModu::GuvenliProxy {
                worker_kapi: Some(18092),
                ..
            })
        ));
        assert_eq!(worker, vec!["çalıştır", "uygulama.dil"]);
    }

    #[test]
    fn bellek_oran_cli_yalniz_explicit_proxy_ile_ve_tek_degerle_acilir() {
        for bayraklar in [
            vec!["--web-oran-deposu"],
            vec!["--web-oran-deposu", "dosya"],
            vec!["--web-oran-deposu", "bellek"],
            vec!["--deneysel-web", "--web-oran-deposu", "bellek"],
            vec![
                "--web-proxy",
                "https://panel.example",
                "--web-oran-deposu",
                "bellek",
                "--web-oran-deposu",
                "bellek",
            ],
        ] {
            let mut args = bayraklar.into_iter().map(str::to_string).collect();
            assert!(web_modunu_ayikla(&mut args).is_err());
        }
        let mut args = [
            "çalıştır",
            "--web-oran-deposu",
            "bellek",
            "--web-proxy",
            "https://panel.example",
            "ana.dil",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        assert!(matches!(
            web_modunu_ayikla(&mut args),
            Ok(WebModu::GuvenliProxy {
                oran_ayari: Some(_),
                ..
            })
        ));
        assert_eq!(args, ["çalıştır", "ana.dil"]);
    }

    #[test]
    fn bellek_oran_ayarlari_sinirli_tekil_ve_proxyye_ozgudur() {
        for (bayrak, deger) in [
            ("--web-oran-siniri", "0"),
            ("--web-oran-siniri", "1000001"),
            ("--web-oran-siniri", "4294967296"),
            ("--web-oran-siniri", "-1"),
            ("--web-oran-kapasitesi", "0"),
            ("--web-oran-kapasitesi", "32769"),
            ("--web-oran-kapasitesi", "999999999999999999999999"),
            ("--web-oran-doluluk", "sınırsız"),
        ] {
            let mut args = [
                "--web-proxy",
                "https://panel.example",
                "--web-oran-deposu",
                "bellek",
                bayrak,
                deger,
            ]
            .into_iter()
            .map(str::to_string)
            .collect();
            assert!(web_modunu_ayikla(&mut args).is_err(), "{bayrak}={deger}");
        }
        for bayrak in [
            "--web-oran-siniri",
            "--web-oran-kapasitesi",
            "--web-oran-doluluk",
        ] {
            let deger = if bayrak == "--web-oran-doluluk" {
                "en-eski"
            } else {
                "1"
            };
            for ekler in [
                vec![bayrak, deger],
                vec!["--deneysel-web", bayrak, deger],
                vec!["--web-proxy", "https://panel.example", bayrak, deger],
                vec![
                    "--web-proxy",
                    "https://panel.example",
                    "--web-oran-deposu",
                    "bellek",
                    bayrak,
                ],
                vec![
                    "--web-proxy",
                    "https://panel.example",
                    "--web-oran-deposu",
                    "bellek",
                    bayrak,
                    deger,
                    bayrak,
                    deger,
                ],
            ] {
                let mut args = ekler.into_iter().map(str::to_string).collect();
                assert!(web_modunu_ayikla(&mut args).is_err());
            }
        }
        let mut args = [
            "çalıştır",
            "--web-oran-doluluk",
            "en-eski",
            "--web-oran-kapasitesi",
            "32",
            "--web-oran-siniri",
            "7",
            "--web-oran-deposu",
            "bellek",
            "--web-proxy",
            "https://panel.example",
            "ana.dil",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let WebModu::GuvenliProxy {
            oran_ayari: Some(ayar),
            ..
        } = web_modunu_ayikla(&mut args).unwrap()
        else {
            panic!("proxy ayarı beklenir")
        };
        assert_eq!(
            ayar,
            dil::web_guvenligi::BellekOranAyari::yeni(
                7,
                32,
                dil::web_guvenligi::OranDoluluk::EnEski
            )
            .unwrap()
        );
        assert_eq!(args, ["çalıştır", "ana.dil"]);
    }

    #[test]
    fn proxy_host_proto_ve_unsafe_origini_birlikte_dogrular() {
        let origin = AgHedefi::https_origininden("https://panel.example").unwrap();
        let get = "GET / HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(get, &origin, "GET").unwrap(),
            "203.0.113.7"
        );

        let post = "POST /kaydet HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=2001:db8::7;proto=https;host=panel.example\r\nOrigin: https://panel.example\r\n\r\n";
        assert!(proxy_istegini_denetle(post, &origin, "POST").is_ok());

        let originsiz =
            "POST /kaydet HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(originsiz, &origin, "POST")
                .unwrap_err()
                .0,
            403
        );
        let sahte_proto =
            "GET / HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=http;host=panel.example\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(sahte_proto, &origin, "GET")
                .unwrap_err()
                .0,
            426
        );
        let cift_host = "GET / HTTP/1.1\r\nHost: panel.example\r\nHost: saldirgan.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(cift_host, &origin, "GET")
                .unwrap_err()
                .0,
            400
        );
        let sahte_zincir = "GET / HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=198.51.100.1;proto=https;host=panel.example, for=127.0.0.1\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(sahte_zincir, &origin, "GET")
                .unwrap_err()
                .0,
            400
        );
        let xff_tek_basina = "GET / HTTP/1.1\r\nHost: panel.example\r\nX-Forwarded-For: 203.0.113.7\r\nX-Forwarded-Proto: https\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(xff_tek_basina, &origin, "GET")
                .unwrap_err()
                .0,
            426
        );
        let cift_forwarded = "GET / HTTP/1.1\r\nHost: panel.example\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example\r\nForwarded: for=198.51.100.2;proto=https;host=panel.example\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(cift_forwarded, &origin, "GET")
                .unwrap_err()
                .0,
            400
        );

        let kanonik_esdeger = "POST /kaydet HTTP/1.1\r\nHost: PANEL.EXAMPLE:443\r\nForwarded: for=203.0.113.7;proto=HTTPS;host=panel.example:443\r\nOrigin: https://PANEL.EXAMPLE:443/\r\n\r\n";
        assert!(proxy_istegini_denetle(kanonik_esdeger, &origin, "POST").is_ok());
        let yanlis_kapi = "GET / HTTP/1.1\r\nHost: panel.example:8443\r\nForwarded: for=203.0.113.7;proto=https;host=panel.example:8443\r\n\r\n";
        assert_eq!(
            proxy_istegini_denetle(yanlis_kapi, &origin, "GET")
                .unwrap_err()
                .0,
            400
        );

        let ipv6 = AgHedefi::https_origininden("https://[2001:db8::1]:8443").unwrap();
        let ipv6_istegi = "POST /kaydet HTTP/1.1\r\nHost: [2001:0DB8:0:0::1]:8443\r\nForwarded: for=203.0.113.7;proto=https;host=\"[2001:0db8:0:0::1]:8443\"\r\nOrigin: https://[2001:0DB8:0:0::1]:8443\r\n\r\n";
        assert!(proxy_istegini_denetle(ipv6_istegi, &ipv6, "POST").is_ok());
    }

    #[test]
    fn onbellek_izni_yalniz_no_store_satirini_public_s_maxage_yapar() {
        let varsayilan = guvenlik_basliklari(true);
        assert_eq!(
            onbellek_basligini_uygula(varsayilan.clone(), None),
            varsayilan
        );
        let izinli = onbellek_basligini_uygula(varsayilan.clone(), Some(300));
        assert!(izinli.starts_with("Cache-Control: public, max-age=0, s-maxage=300\r\n"));
        assert!(!izinli.contains("no-store"));
        assert_eq!(
            izinli.replace("public, max-age=0, s-maxage=300", "no-store"),
            varsayilan,
            "yalnız Cache-Control değişir; nosniff/CSP/HSTS korunur"
        );
    }

    /// K-400 (spec/12 §5a): deneysel web Host'u yalnız loopback adıdır.
    #[test]
    fn deneysel_web_yalniz_loopback_host_adini_kabul_eder() {
        for host in [
            "localhost",
            "LocalHost:8126",
            "app.localhost",
            "a-b.c.localhost:3000",
            "127.0.0.1",
            "127.0.0.1:8126",
            "127.9.8.7:80",
            "[::1]",
            "[::1]:8126",
            "localhost:65535",
        ] {
            assert!(deneysel_host_yerel_mi(host), "{host}");
        }
        for host in [
            "",
            "panel.example",
            "localhost.example",
            "xlocalhost",
            ".localhost",
            "a..localhost",
            "localhost.",
            "127.0.0.1.nip.io",
            "evil.example:8126",
            "localhost:0",
            "localhost:65536",
            "localhost:",
            "localhost:80:80",
            "localhost:+80",
            "0.0.0.0",
            "10.0.0.1",
            "192.168.1.10:8126",
            "127.1",
            "2130706433",
            "[::]",
            "[::ffff:127.0.0.1]",
            "[2001:db8::1]:80",
            "[::1",
            "[::1]x",
            "local host",
        ] {
            assert!(!deneysel_host_yerel_mi(host), "{host}");
        }
    }

    /// K-400: istek düzeyinde tek Host şartı, yabancı Host 421 + üretim önerisi.
    #[test]
    fn deneysel_istek_denetimi_host_eksikse_400_yabanci_hostta_421_doner() {
        let denetle = |ham: &str| {
            let baslik = HttpIstekBasligi::ayristir(ham.as_bytes()).unwrap();
            deneysel_istegini_denetle(&baslik)
        };
        assert!(denetle(
            "GET / HTTP/1.1\r\nHost: 127.0.0.1:8126\r\nX-Forwarded-For: 192.0.2.9\r\n\r\n"
        )
        .is_ok());
        assert!(denetle("GET / HTTP/1.1\r\nHost: localhost:3000\r\n\r\n").is_ok());
        assert_eq!(denetle("GET / HTTP/1.1\r\n\r\n").unwrap_err().0, 400);
        assert_eq!(
            denetle("GET / HTTP/1.1\r\nHost: localhost\r\nHost: localhost\r\n\r\n")
                .unwrap_err()
                .0,
            400
        );
        let (durum, mesaj) =
            denetle("GET / HTTP/1.1\r\nHost: rebind.example:8126\r\n\r\n").unwrap_err();
        assert_eq!(durum, 421);
        assert!(mesaj.contains("--web-proxy https://"), "{mesaj}");
        assert!(mesaj.contains("--web-worker-port"), "{mesaj}");
        assert_eq!(http_durum_aciklamasi(421), "Misdirected Request");
    }

    /// K-400: deneysel kip üretim dinleyici bayraklarıyla birleşmez.
    #[test]
    fn deneysel_web_uretim_dinleyici_bayraklariyla_birlesmez() {
        for ek in [
            &["--web-worker-port", "18091"][..],
            &["--web-oran-deposu", "bellek"][..],
            &["--web-proxy", "https://panel.example"][..],
        ] {
            let mut a: Vec<String> = ["çalıştır", "--deneysel-web"]
                .into_iter()
                .chain(ek.iter().copied())
                .chain(["uygulama.dil"])
                .map(String::from)
                .collect();
            assert!(web_modunu_ayikla(&mut a).is_err(), "{ek:?}");
        }
    }

    #[test]
    fn guvenilir_proxy_yalniz_loopback_bind_ve_es_kabul_eder() {
        assert!(WEB_BIND_IP.is_loopback());
        for es in ["127.0.0.1:443", "[::1]:443"] {
            assert!(guvenilir_proxy_esi_mi(es.parse().unwrap()), "{es}");
        }
        for es in ["192.0.2.1:443", "[2001:db8::1]:443"] {
            assert!(!guvenilir_proxy_esi_mi(es.parse().unwrap()), "{es}");
        }
    }

    #[test]
    fn https_profili_hsts_ve_tarayici_korkuluklarini_tasir() {
        let basliklar = guvenlik_basliklari(true);
        assert!(basliklar.contains("Strict-Transport-Security"));
        assert!(basliklar.contains("Permissions-Policy: camera=(), microphone=(), geolocation=()"));
        assert!(basliklar.contains("Content-Security-Policy"));
        assert!(basliklar.contains("X-Content-Type-Options: nosniff"));
        assert!(!guvenlik_basliklari(false).contains("Strict-Transport-Security"));
    }

    #[test]
    fn html_scriptleri_icerige_bagli_csp_ozetiyle_calisir() {
        let guvenilir = kaynak_betik_ozetleri([
            "x \"<!doctype html><script>console.log('zee')</script>\" olsun",
        ]);
        let basliklar = html_guvenlik_basliklari(
            false,
            "<!doctype html><script>console.log('zee')</script>",
            Some(&guvenilir),
        );
        assert!(basliklar
            .contains("script-src 'self' 'sha256-8VHn0UwRo0MmaR7ebsXpVTH6AA4wJBSlghouXTG/w50='"));
        let csp = basliklar
            .lines()
            .find(|satir| satir.starts_with("Content-Security-Policy:"))
            .expect("CSP başlığı");
        let script_src = csp
            .split(';')
            .find(|parca| parca.trim_start().starts_with("script-src "))
            .expect("script-src yönergesi");
        assert!(!script_src.contains("'unsafe-inline'"));
    }

    /// K-379: yanıt gövdesinde yansıyan betik kaynak değişmezi değilse CSP
    /// özetini alamaz; derleme öncesi (boş küme) hiçbir satır içi betik izinli değildir.
    #[test]
    fn yansiyan_betik_csp_ozeti_alamaz() {
        let kaynak = "GET \"/\" adresine istek geldiğinde\n    q isteğin \"q\" değeri olsun\n    \"<p>\" ile q ile \"</p><script>document.title='zee'</script>\" yanıtını gönder\n";
        let guvenilir = kaynak_betik_ozetleri([kaynak]);
        let govde = "<p><script>alert(1)</script></p><script>document.title='zee'</script>";
        let basliklar = html_guvenlik_basliklari(true, govde, Some(&guvenilir));
        let csp = basliklar
            .lines()
            .find(|satir| satir.starts_with("Content-Security-Policy:"))
            .expect("CSP başlığı");
        assert!(csp.contains(&format!("'sha256-{}'", betik_ozeti("document.title='zee'"))));
        assert!(!csp.contains(&betik_ozeti("alert(1)")), "{csp}");
        let bos = html_guvenlik_basliklari(true, govde, None);
        assert!(bos.contains("script-src 'self';"), "{bos}");
    }

    /// K-379: değişmez kaçışları lexer'ın çözdüğü değerle özetlenir; birleştirme
    /// sonucu ya da yorum içindeki betik güvenilir sayılmaz.
    #[test]
    fn kaynak_betik_ozetleri_yalniz_tek_degismezi_sayar() {
        let kaynak = "# \"<script>yorum()</script>\"\nx \"<script>a(\\\"b\\\")</script><script>ikinci()</script>\" olsun\ny \"<script>par\" ile \"ca()</script>\" olsun\n";
        let ozetler = kaynak_betik_ozetleri([kaynak]);
        assert!(ozetler.contains(&betik_ozeti("a(\"b\")")), "{ozetler:?}");
        assert!(ozetler.contains(&betik_ozeti("ikinci()")));
        assert!(!ozetler.contains(&betik_ozeti("parca()")));
        assert!(!ozetler.contains(&betik_ozeti("yorum()")));
        assert_eq!(ozetler.len(), 2);
    }

    /// K-379 eki: `test` bloğundaki (iç içe girintili satırlar dahil) betik
    /// değişmezi güvenilir değildir; bloktan sonraki üst düzey değişmez güvenilir.
    #[test]
    fn test_blogundaki_betik_degismezi_guvenilmez() {
        let kaynak = "test \"xss kaçışı\"\n    girdi \"<script>alert(1)</script>\" olsun\n    eğer doğru ise\n        x \"<script>ic()</script>\" olsun\n\nGET \"/\" adresine istek geldiğinde\n    \"<script>rota()</script>\" yanıtını gönder\n";
        let ozetler = kaynak_betik_ozetleri([kaynak]);
        assert!(!ozetler.contains(&betik_ozeti("alert(1)")), "{ozetler:?}");
        assert!(!ozetler.contains(&betik_ozeti("ic()")));
        assert!(ozetler.contains(&betik_ozeti("rota()")));
        assert_eq!(ozetler.len(), 1);
    }

    /// K-410: kaldırılan eski `main.rs::base64_kodla` (3761bcb4) referans kopyası.
    fn eski_base64_kodla(girdi: &[u8]) -> String {
        const ALFABE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut sonuc = String::with_capacity(girdi.len().div_ceil(3) * 4);
        for parca in girdi.chunks(3) {
            let a = parca[0];
            let b = parca.get(1).copied().unwrap_or(0);
            let c = parca.get(2).copied().unwrap_or(0);
            sonuc.push(ALFABE[(a >> 2) as usize] as char);
            sonuc.push(ALFABE[(((a & 0x03) << 4) | (b >> 4)) as usize] as char);
            sonuc.push(if parca.len() > 1 {
                ALFABE[(((b & 0x0f) << 2) | (c >> 6)) as usize] as char
            } else {
                '='
            });
            sonuc.push(if parca.len() > 2 {
                ALFABE[(c & 0x3f) as usize] as char
            } else {
                '='
            });
        }
        sonuc
    }

    #[test]
    fn k410_ortak_kodlayici_eski_csp_kodlayicisiyla_bayt_bayt_ayni() {
        let mut durum = 0x9e37_79b9u32;
        for boy in 0..=300usize {
            let veri: Vec<u8> = (0..boy)
                .map(|_| {
                    durum ^= durum << 13;
                    durum ^= durum >> 17;
                    durum ^= durum << 5;
                    (durum >> 24) as u8
                })
                .collect();
            assert_eq!(base64_kodla(&veri), eski_base64_kodla(&veri), "{boy}");
        }
    }

    #[test]
    fn base64_kodlama_rfc_4648_ve_padding_kurallarina_uyar() {
        assert_eq!(base64_kodla(b""), "");
        assert_eq!(base64_kodla(b"f"), "Zg==");
        assert_eq!(base64_kodla(b"fo"), "Zm8=");
        assert_eq!(base64_kodla(b"foo"), "Zm9v");
    }

    /// K-378: dosya yanıtı belleğe alınmadan parçalarla akar; başlık + gövde
    /// bayt bayt yazılır, HEAD gövdesizdir ve akış sırasında kısalan dosya
    /// eksik `Content-Length` ile hata olur (istemci başarı görmez).
    #[test]
    fn dosya_yaniti_parcali_akar_head_govdesiz_kisalan_dosya_kesilir() {
        struct Yazici(Vec<u8>);
        impl Read for Yazici {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Ok(0)
            }
        }
        impl Write for Yazici {
            fn write(&mut self, baytlar: &[u8]) -> std::io::Result<usize> {
                // Kısmi yazım: döngünün ilerleme yolunu da sınar.
                let n = baytlar.len().min(7_001);
                self.0.extend_from_slice(&baytlar[..n]);
                Ok(n)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        impl WebTasima for Yazici {
            fn set_read_timeout(&self, _: Option<std::time::Duration>) -> std::io::Result<()> {
                Ok(())
            }
            fn set_nonblocking(&self, _: bool) -> std::io::Result<()> {
                Ok(())
            }
            fn yazmayi_kapat(&self) -> std::io::Result<()> {
                Ok(())
            }
            fn yazilabilir_bekle(&self, _: std::time::Duration) -> std::io::Result<()> {
                Ok(())
            }
        }
        let klasor = std::env::temp_dir().join(format!("zee-k378-akis-{}", std::process::id()));
        std::fs::create_dir_all(&klasor).expect("klasör");
        let yol = klasor.join("ikili.bin");
        let icerik: Vec<u8> = (0..70_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&yol, &icerik).expect("dosya");
        let yanit = |uzunluk| DosyaYaniti {
            dosya: std::fs::File::open(&yol).expect("aç"),
            uzunluk,
            icerik_turu: "application/zip".into(),
            disposition: "attachment".into(),
        };
        let mut akis = Yazici(Vec::new());
        dosya_yanitini_akit(
            &mut akis,
            b"BASLIK\r\n\r\n",
            yanit(icerik.len() as u64),
            false,
        )
        .expect("tam akış");
        assert_eq!(&akis.0[..10], b"BASLIK\r\n\r\n");
        assert_eq!(&akis.0[10..], &icerik[..]);

        let mut akis = Yazici(Vec::new());
        dosya_yanitini_akit(&mut akis, b"H", yanit(icerik.len() as u64), true).expect("HEAD");
        assert_eq!(akis.0, b"H");

        let mut akis = Yazici(Vec::new());
        let hata = dosya_yanitini_akit(&mut akis, b"H", yanit(icerik.len() as u64 + 5), false)
            .expect_err("kısalan dosya başarı sayılmaz");
        assert_eq!(hata.kind(), std::io::ErrorKind::UnexpectedEof);
        assert_eq!(akis.0.len(), 1 + icerik.len(), "gövde eksik kalır");

        let mut akis = Yazici(Vec::new());
        let hata = dosya_yanitini_akit(&mut akis, b"H", yanit(icerik.len() as u64 - 5), false)
            .expect_err("son parçada uzunluk değişimi başarı sayılmaz");
        assert!(hata.to_string().contains("değişti"), "{hata}");
        assert!(akis.0.len() < 1 + icerik.len());

        let basliklar = dosya_guvenlik_basliklari(true);
        assert!(basliklar.contains("Content-Security-Policy: default-src 'none'; sandbox\r\n"));
        assert!(basliklar.contains("Cross-Origin-Resource-Policy: same-origin\r\n"));
        assert!(basliklar.contains("X-Content-Type-Options: nosniff\r\n"));
        assert!(basliklar.contains("Cache-Control: no-store\r\n"));
        assert_eq!(basliklar.matches("Content-Security-Policy:").count(), 1);
        let _ = std::fs::remove_dir_all(&klasor);
    }

    #[test]
    fn binary_yukleme_x_zee_csrf_basligini_tasir_ve_cift_content_type_400_olur() {
        let kok = std::env::temp_dir().join(format!("zee-yukleme-{}", std::process::id()));
        std::fs::create_dir_all(&kok).unwrap();
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let son_tarih = || std::time::Instant::now() + std::time::Duration::from_secs(5);

        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        istemci
            .write_all(
                b"POST /yukle HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
                  Cookie: zee-oturum=o1\r\nX-Zee-CSRF: belirtec-42\r\nContent-Length: 5\r\n\r\nhello",
            )
            .unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        let (tampon, govde_basi) = istek_basliklarini_oku(&mut sunucu, son_tarih(), false).unwrap();
        let baslik = HttpIstekBasligi::ayristir(&tampon[..govde_basi]).unwrap();
        let (govde, koruma) = istek_govdesini_varsayilanla_oku(
            &mut sunucu,
            &kok,
            &baslik,
            &tampon[govde_basi..],
            son_tarih(),
            false,
            "zee-oturum",
        )
        .expect("binary gövde rota alanlarına dönüşmeli");
        let alanlar = govde
            .split('&')
            .filter_map(|parca| parca.split_once('='))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(alanlar["_csrf"], "belirtec-42");
        assert_eq!(alanlar["yukleme_bayti"], "5");
        assert_eq!(
            alanlar["yukleme_sha256"],
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert!(alanlar["yukleme_gecici_yolu"].starts_with(".zee/yuklemeler/"));
        assert_eq!(
            std::fs::read(kok.join(alanlar["yukleme_gecici_yolu"])).unwrap(),
            b"hello"
        );
        // K-332: istek bitince (koruma düşünce) tüketilmeyen yükleme silinir.
        drop(koruma);
        assert!(!kok.join(alanlar["yukleme_gecici_yolu"]).exists());

        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        istemci
            .write_all(
                b"POST /yukle HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
                  Content-Type: text/plain\r\nX-Zee-CSRF: b\r\nContent-Length: 1\r\n\r\nx",
            )
            .unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        let (tampon, govde_basi) = istek_basliklarini_oku(&mut sunucu, son_tarih(), false).unwrap();
        let baslik = HttpIstekBasligi::ayristir(&tampon[..govde_basi]).unwrap();
        assert!(istek_govdesini_varsayilanla_oku(
            &mut sunucu,
            &kok,
            &baslik,
            &tampon[govde_basi..],
            son_tarih(),
            false,
            "zee-oturum",
        )
        .is_none());
        drop(sunucu);
        let mut yanit = String::new();
        std::io::Read::read_to_string(&mut istemci, &mut yanit).unwrap();
        assert!(yanit.starts_with("HTTP/1.1 400"), "{yanit}");
        assert!(yanit.contains("birden çok Content-Type"));
        let _ = std::fs::remove_dir_all(&kok);
    }

    /// K-332: CSRF başlığı ya da oturum çerezi olmayan güvenli olmayan binary
    /// yükleme gövde okunmadan 403 alır; akış yarıda kalırsa kısmi `.parca`
    /// silinir. GET gövdesi ön kapıya takılmaz.
    #[test]
    fn reddedilen_binary_yukleme_parca_birakmaz() {
        let kok = std::env::temp_dir().join(format!("zee-k332-on-kapi-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kok);
        std::fs::create_dir_all(&kok).unwrap();
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let son_tarih = || std::time::Instant::now() + std::time::Duration::from_secs(5);
        let parca_sayisi = || {
            std::fs::read_dir(kok.join(".zee/yuklemeler"))
                .map(|dizin| dizin.count())
                .unwrap_or(0)
        };
        let dene = |istek: &[u8], kapat: bool| {
            let mut istemci = std::net::TcpStream::connect(adres).unwrap();
            istemci.write_all(istek).unwrap();
            if kapat {
                istemci.shutdown(std::net::Shutdown::Write).unwrap();
            }
            let (mut sunucu, _) = dinleyici.accept().unwrap();
            let (tampon, govde_basi) =
                istek_basliklarini_oku(&mut sunucu, son_tarih(), false).unwrap();
            let baslik = HttpIstekBasligi::ayristir(&tampon[..govde_basi]).unwrap();
            let sonuc = istek_govdesini_varsayilanla_oku(
                &mut sunucu,
                &kok,
                &baslik,
                &tampon[govde_basi..],
                son_tarih(),
                false,
                "zee-oturum",
            );
            drop(sunucu);
            let mut yanit = String::new();
            let _ = std::io::Read::read_to_string(&mut istemci, &mut yanit);
            (sonuc.map(|(_, koruma)| koruma), yanit)
        };

        for (istek, beklenen) in [
            (
                &b"POST /y HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
                   Cookie: zee-oturum=o1\r\nContent-Length: 4096\r\n\r\n"[..],
                "CSRF belirteci eksik",
            ),
            (
                &b"PUT /y HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
                   X-Zee-CSRF: b\r\nCookie: baska=1\r\nContent-Length: 4096\r\n\r\n"[..],
                "geçerli form oturumu yok",
            ),
        ] {
            let (koruma, yanit) = dene(istek, false);
            assert!(koruma.is_none());
            assert!(yanit.starts_with("HTTP/1.1 403"), "{yanit}");
            assert!(yanit.contains(beklenen), "{yanit}");
            assert_eq!(parca_sayisi(), 0, "gövde diske akmamalı");
        }

        // Ön kapıyı geçen ama gövdesi kısa kalan akış kısmi dosyayı siler.
        let (koruma, yanit) = dene(
            b"POST /y HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
              X-Zee-CSRF: b\r\nCookie: zee-oturum=o1\r\nContent-Length: 4096\r\n\r\nyarim",
            true,
        );
        assert!(koruma.is_none());
        assert!(yanit.starts_with("HTTP/1.1 400"), "{yanit}");
        assert_eq!(parca_sayisi(), 0, "kısmi .parca kalmamalı");

        // Güvenli yöntem ön kapıya takılmaz; yükleme korumaya bağlanır.
        let (koruma, _) = dene(
            b"GET /y HTTP/1.1\r\nHost: x\r\nContent-Type: application/octet-stream\r\n\
              Content-Length: 3\r\n\r\nabc",
            false,
        );
        let koruma = koruma.expect("GET gövdesi okunur").expect("binary koruma");
        assert_eq!(parca_sayisi(), 1);
        drop(koruma);
        assert_eq!(parca_sayisi(), 0);
        let _ = std::fs::remove_dir_all(&kok);
    }

    #[test]
    fn proxy_profili_host_cerezini_tam_niteliklerle_ve_domainsiz_yazar() {
        let kok = std::env::temp_dir().join(format!("zee-cerez-{}", std::process::id()));
        std::fs::create_dir_all(&kok).unwrap();
        let mut io = GercekIo::yeni_argumanlarla(
            &kok,
            &kok,
            WebModu::GuvenliProxy {
                origin: AgHedefi::https_origininden("https://panel.example").unwrap(),
                worker_kapi: None,
                oran_ayari: None,
                listener_profile: None,
            },
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        assert_eq!(io.oturum_cerez_adi(), "__Host-zee-oturum");
        io.bekleyen_cerezler.push(BekleyenCerez {
            ad: io.oturum_cerez_adi().to_string(),
            deger: "belirtec".into(),
            azami_omur_saniye: Some(1800),
        });
        io.bekleyen_silinen_cerezler
            .push("__Host-zee-oturum".into());
        let basliklar = io.cerez_basliklarini_al();
        let satirlar = basliklar.lines().collect::<Vec<_>>();
        assert_eq!(
            satirlar[0],
            "Set-Cookie: __Host-zee-oturum=belirtec; Path=/; HttpOnly; SameSite=Lax; Max-Age=1800; Secure"
        );
        assert_eq!(
            satirlar[1],
            "Set-Cookie: __Host-zee-oturum=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax; Secure"
        );
        assert!(!basliklar.contains("Domain="));

        let mut deneysel = GercekIo::yeni_argumanlarla(
            &kok,
            &kok,
            WebModu::Deneysel,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        assert_eq!(deneysel.oturum_cerez_adi(), "zee-oturum");
        deneysel.bekleyen_cerezler.push(BekleyenCerez {
            ad: "zee-oturum".into(),
            deger: "b".into(),
            azami_omur_saniye: None,
        });
        assert_eq!(
            deneysel.cerez_basliklarini_al().trim_end(),
            "Set-Cookie: zee-oturum=b; Path=/; HttpOnly; SameSite=Lax"
        );
        let _ = std::fs::remove_dir_all(&kok);
    }

    #[test]
    fn soket_okumasi_mutlak_son_tarihi_gecemez() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        sunucu.write_all(b"x").unwrap();
        let gecmis = std::time::Instant::now()
            .checked_sub(std::time::Duration::from_millis(1))
            .unwrap();
        let mut bayt = [0u8; 1];
        let hata = son_tarihli_soket_oku(&mut istemci, &mut bayt, gecmis).unwrap_err();
        assert_eq!(hata.kind(), std::io::ErrorKind::TimedOut);
    }

    /// K-372: yazım sınamaları için her `write` çağrısında en çok `adim`
    /// bayt kabul eden, araya `bos_tur` kadar WouldBlock koyan taşıma.
    struct DamlaAkisi {
        adim: usize,
        bos_tur: usize,
        sayac: usize,
        yazilan: Vec<u8>,
        nonblocking: std::cell::Cell<bool>,
    }
    impl DamlaAkisi {
        fn yeni(adim: usize, bos_tur: usize) -> Self {
            Self {
                adim,
                bos_tur,
                sayac: 0,
                yazilan: Vec::new(),
                nonblocking: std::cell::Cell::new(false),
            }
        }
    }
    impl Read for DamlaAkisi {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Ok(0)
        }
    }
    impl Write for DamlaAkisi {
        fn write(&mut self, baytlar: &[u8]) -> std::io::Result<usize> {
            assert!(self.nonblocking.get(), "yanıt yazımı nonblocking olmalı");
            self.sayac += 1;
            if self.adim == 0 || !self.sayac.is_multiple_of(self.bos_tur + 1) {
                return Err(std::io::ErrorKind::WouldBlock.into());
            }
            let n = baytlar.len().min(self.adim);
            self.yazilan.extend_from_slice(&baytlar[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl WebTasima for DamlaAkisi {
        fn set_read_timeout(&self, _: Option<std::time::Duration>) -> std::io::Result<()> {
            Ok(())
        }
        fn set_nonblocking(&self, deger: bool) -> std::io::Result<()> {
            self.nonblocking.set(deger);
            Ok(())
        }
        fn yazmayi_kapat(&self) -> std::io::Result<()> {
            Ok(())
        }
        fn yazilabilir_bekle(&self, en_cok: std::time::Duration) -> std::io::Result<()> {
            std::thread::sleep(en_cok.min(std::time::Duration::from_micros(200)));
            Ok(())
        }
    }

    #[test]
    fn yanit_yazim_butcesi_taban_ve_alt_hizdan_olusur() {
        let saniye = std::time::Duration::from_secs;
        assert_eq!(yanit_yazim_butcesi(0), saniye(10));
        assert_eq!(yanit_yazim_butcesi(128 * 1024), saniye(11));
        assert_eq!(yanit_yazim_butcesi(2 * 1024 * 1024), saniye(26));
        // Metin üst sınırı (16 MiB) yanıtı en çok 138 sn yazılabilir.
        assert_eq!(yanit_yazim_butcesi(16 * 1024 * 1024), saniye(138));
    }

    /// K-391: multipart okuma bütçesi yalnız alınan baytla büyür; damlatılan
    /// bayt pratikte süre kazandırmaz, en büyük gövde 136 sn ekler.
    #[test]
    fn kazanilmis_okuma_suresi_alinan_bayta_orantilidir() {
        let saniye = std::time::Duration::from_secs;
        assert_eq!(kazanilmis_okuma_suresi(0), saniye(0));
        assert_eq!(kazanilmis_okuma_suresi(128 * 1024), saniye(1));
        assert!(kazanilmis_okuma_suresi(1) < std::time::Duration::from_micros(8));
        assert!(kazanilmis_okuma_suresi(1000) < std::time::Duration::from_millis(8));
        assert_eq!(kazanilmis_okuma_suresi(17 * 1024 * 1024), saniye(136));
    }

    /// K-332 eki: canlı `.parca` ömrü derleme zamanı sabiti, yanıt yazımının
    /// gerçek K-372 bütçesini (en büyük yanıt için) ve K-374 boşaltmasını
    /// kapsar; yazım bütçesi formülü değişirse yetim eşiği güvencesi bayatlamaz.
    #[test]
    fn canli_parca_omru_yanit_yazim_butcesini_kapsar() {
        let sinirlar = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI;
        let http = sinirlar.http();
        let gereken = HTTP_ISTEK_OKUMA_SURESI
            + std::time::Duration::from_millis(http.calistirma_zaman_asimi_ms() as u64)
            + yanit_yazim_butcesi(sinirlar.metin_bayti() + 64 * 1024)
            + HTTP_ISTEK_ARTIGI_SURESI
            + kazanilmis_okuma_suresi(http.yukleme_bayti() + dil::proje::GENIS_GOVDE_UST);
        assert!(std::time::Duration::from_secs(CANLI_PARCA_AZAMI_SANIYE) >= gereken);
        assert_eq!(CANLI_PARCA_AZAMI_SANIYE, 317);
        assert!(web_yukleme::YETIM_PARCA_YASI >= 4 * gereken);
    }

    /// K-372: her çağrıda ilerleyen (syscall zaman aşımına hiç düşmeyen)
    /// yavaş okuyucu mutlak son tarihte kesilir; yanıtın tamamı yazılmaz.
    #[test]
    fn surekli_ilerleyen_yavas_okuyucu_mutlak_son_tarihte_kesilir() {
        let mut akis = DamlaAkisi::yeni(1, 1);
        let veri = vec![b'x'; 1 << 20];
        let baslangic = std::time::Instant::now();
        let son_tarih = baslangic + std::time::Duration::from_millis(150);
        let hata = son_tarihli_yaz(
            &mut akis,
            &veri,
            son_tarih,
            std::time::Duration::from_secs(10),
        )
        .unwrap_err();
        let gecen = baslangic.elapsed();
        assert_eq!(hata.kind(), std::io::ErrorKind::TimedOut);
        assert_eq!(hata.to_string(), "yanıt yazım bütçesi doldu");
        assert!(!akis.yazilan.is_empty() && akis.yazilan.len() < veri.len());
        assert!(gecen >= std::time::Duration::from_millis(150), "{gecen:?}");
        assert!(gecen < std::time::Duration::from_secs(2), "{gecen:?}");
    }

    /// K-372: hiç ilerlemeyen okuyucu bütçe dolmadan ilerlemesizlik
    /// süresinde kesilir (eski syscall başına zaman aşımının karşılığı).
    #[test]
    fn ilerlemeyen_okuyucu_ilerlemesizlik_suresinde_kesilir() {
        let mut akis = DamlaAkisi::yeni(0, 0);
        let baslangic = std::time::Instant::now();
        let son_tarih = baslangic + std::time::Duration::from_secs(30);
        let hata = son_tarihli_yaz(
            &mut akis,
            b"HTTP/1.1 200 OK\r\n\r\n",
            son_tarih,
            std::time::Duration::from_millis(100),
        )
        .unwrap_err();
        let gecen = baslangic.elapsed();
        assert_eq!(hata.kind(), std::io::ErrorKind::TimedOut);
        assert!(hata.to_string().contains("ilerlemedi"), "{hata}");
        assert!(gecen >= std::time::Duration::from_millis(100), "{gecen:?}");
        assert!(gecen < std::time::Duration::from_secs(2), "{gecen:?}");
    }

    /// K-372: bütçe içinde biten yazım verinin tamamını sırasıyla yazar;
    /// WouldBlock ve Interrupted hata sayılmaz.
    #[test]
    fn butce_icindeki_yazim_tam_ve_sirali_biter() {
        // Az tur: sahte bekleme gerçek uykudur; CI yavaşlığında da 10 sn'yi aşmaz.
        let mut akis = DamlaAkisi::yeni(7, 1);
        let veri: Vec<u8> = (0..=255u8).cycle().take(500).collect();
        let son_tarih = std::time::Instant::now() + std::time::Duration::from_secs(10);
        son_tarihli_yaz(
            &mut akis,
            &veri,
            son_tarih,
            std::time::Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(akis.yazilan, veri);
    }

    /// K-372: gerçek soket üzerinde okunmayan büyük yanıt son tarihten sonra
    /// sürmez. Windows çekirdeği nonblocking gönderimi bütünüyle
    /// tamponlayabilir (`Ok`); hata varsa yalnız zaman aşımıdır.
    #[test]
    fn okunmayan_gercek_soket_yazimi_son_tarihte_biter() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let _istemci = std::net::TcpStream::connect(adres).unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        let veri = vec![b'x'; 64 << 20];
        let baslangic = std::time::Instant::now();
        let son_tarih = baslangic + std::time::Duration::from_millis(300);
        let sonuc = son_tarihli_yaz(
            &mut sunucu,
            &veri,
            son_tarih,
            std::time::Duration::from_secs(10),
        );
        let gecen = baslangic.elapsed();
        match sonuc {
            Err(hata) => assert_eq!(hata.kind(), std::io::ErrorKind::TimedOut),
            Ok(()) if cfg!(windows) => {}
            Ok(()) => panic!("Unix çekirdeği 64 MiB'ı okunmadan tamponlamaz"),
        }
        assert!(gecen < std::time::Duration::from_secs(3), "{gecen:?}");
    }

    /// K-374: gövdesi okunmadan reddedilen istekte istemci yanıtı ve FIN'i
    /// alır (RST değil); boşaltma istemci kapatınca bütçeyi beklemeden biter.
    /// Gövde ayrı iş parçacığında yazılır: soket tamponu küçük platformda
    /// (Windows) okunmayan 70 KB yazımı testi kilitlemez.
    #[test]
    fn erken_red_okunmamis_govdeyle_yaniti_istemciye_ulastirir() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        let mut gonderen = istemci.try_clone().unwrap();
        let gonderici = std::thread::spawn(move || {
            let _ = gonderen.write_all(b"POST / HTTP/1.1\r\nContent-Length: 70000\r\n\r\n");
            let _ = gonderen.write_all(&vec![b'x'; 70_000]);
        });
        // Sunucu yalnız başlığın bir kısmını okur; gövde alım tamponunda kalır.
        let mut parca = [0u8; 16];
        sunucu.read_exact(&mut parca).unwrap();
        let yazici = std::thread::spawn(move || {
            ham_http_hatasi_gonder(&mut sunucu, 413, "büyük", false, false);
        });
        istemci
            .set_read_timeout(Some(std::time::Duration::from_secs(30)))
            .unwrap();
        let mut yanit = Vec::new();
        istemci.read_to_end(&mut yanit).unwrap();
        assert!(yanit.starts_with(b"HTTP/1.1 413 Payload Too Large"));
        assert!(yanit.ends_with(b"\r\n\r\nb\xc3\xbcy\xc3\xbck"));
        gonderici.join().unwrap();
        istemci.shutdown(std::net::Shutdown::Write).unwrap();
        let kapanis = std::time::Instant::now();
        yazici.join().unwrap();
        // EOF boşaltmayı bitirir; bütçe dolmasını (2 sn) beklemez.
        assert!(kapanis.elapsed() < HTTP_ISTEK_ARTIGI_SURESI);
    }

    /// K-374: kapatmayıp bayt damlatan istemci boşaltma süresinde, sınırsız
    /// gönderen istemci bayt sınırında bırakılır; işçi bütçeden uzun tutulmaz.
    #[test]
    fn istek_artigi_bosaltmasi_sure_ve_bayt_sinirinda_biter() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let istemci = std::net::TcpStream::connect(adres).unwrap();
        let (mut sunucu, _) = dinleyici.accept().unwrap();
        let dur = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let durdur = dur.clone();
        let mut damla = istemci.try_clone().unwrap();
        let damlatici = std::thread::spawn(move || {
            while !durdur.load(std::sync::atomic::Ordering::Relaxed) {
                if damla.write_all(b"x").is_err() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        });
        let baslangic = std::time::Instant::now();
        istek_artigini_bosalt(
            &mut sunucu,
            std::time::Duration::from_millis(300),
            usize::MAX,
        );
        let gecen = baslangic.elapsed();
        // Alt sınır platform zamanlayıcı ayrıntısına pay bırakır; üst sınır
        // CI yüküne dayanıklıdır (sınırsız boşaltma damlatıcıyla hiç bitmez).
        assert!(gecen >= std::time::Duration::from_millis(250), "{gecen:?}");
        assert!(gecen < std::time::Duration::from_secs(10), "{gecen:?}");
        dur.store(true, std::sync::atomic::Ordering::Relaxed);
        damlatici.join().unwrap();

        let (mut sunucu, mut istemci) = {
            let istemci = std::net::TcpStream::connect(adres).unwrap();
            (dinleyici.accept().unwrap().0, istemci)
        };
        // Bayt sınırı süreden önce biter: istemci kapatmaz, 30 sn'lik
        // bütçe dolmadan 1 KiB'ta dönülür. 8 KiB her platform tamponuna sığar.
        istemci.write_all(&vec![b'y'; 8 * 1024]).unwrap();
        let baslangic = std::time::Instant::now();
        istek_artigini_bosalt(&mut sunucu, std::time::Duration::from_secs(30), 1024);
        let gecen = baslangic.elapsed();
        assert!(gecen < std::time::Duration::from_secs(10), "{gecen:?}");
    }

    /// K-362 / GB-109: native okuyucu başlık sınırı exact baytta keser.
    /// Tam sınırda biten başlık kabul edilir; bir bayt fazlası ayrıştırıcıya
    /// ulaşmadan 431 alır. Bağımsız kâhin (`http_kahini_testi`) aynı boyuttaki
    /// başlığı iki tarafta da aynı çözer; sınırın sahibi bu okuyucudur.
    #[test]
    fn istek_baslik_siniri_exact_baytta_431_verir() {
        struct BellekAkisi {
            girdi: std::io::Cursor<Vec<u8>>,
            cikti: Vec<u8>,
            // K-374: red yanıtından sonra boşaltma artığı okur; ayrıştırıcının
            // okuduğu konum yazma yönü kapatılırken kaydedilir.
            kapanis_konumu: std::cell::Cell<Option<u64>>,
        }
        impl Read for BellekAkisi {
            fn read(&mut self, tampon: &mut [u8]) -> std::io::Result<usize> {
                self.girdi.read(tampon)
            }
        }
        impl Write for BellekAkisi {
            fn write(&mut self, baytlar: &[u8]) -> std::io::Result<usize> {
                self.cikti.write(baytlar)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        impl WebTasima for BellekAkisi {
            fn set_read_timeout(&self, _: Option<std::time::Duration>) -> std::io::Result<()> {
                Ok(())
            }
            fn set_nonblocking(&self, _: bool) -> std::io::Result<()> {
                Ok(())
            }
            fn yazmayi_kapat(&self) -> std::io::Result<()> {
                self.kapanis_konumu.set(Some(self.girdi.position()));
                Ok(())
            }
            fn yazilabilir_bekle(&self, _: std::time::Duration) -> std::io::Result<()> {
                Ok(())
            }
        }
        let sinir = dil::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI
            .http()
            .istek_baslik_bayti();
        let son_tarih = std::time::Instant::now() + std::time::Duration::from_secs(5);
        for (uzunluk, kabul) in [(sinir, true), (sinir + 1, false)] {
            let mut istek = b"GET / HTTP/1.1\r\nX: ".to_vec();
            istek.resize(uzunluk - 4, b'a');
            istek.extend_from_slice(b"\r\n\r\n");
            let mut akis = BellekAkisi {
                girdi: std::io::Cursor::new(istek),
                cikti: Vec::new(),
                kapanis_konumu: std::cell::Cell::new(None),
            };
            let sonuc = istek_basliklarini_oku(&mut akis, son_tarih, false);
            let yanit = String::from_utf8_lossy(&akis.cikti).into_owned();
            if kabul {
                let (tampon, govde_basi) = sonuc.expect("sınırdaki başlık kabul edilir");
                assert_eq!(govde_basi, sinir);
                assert!(HttpIstekBasligi::ayristir(&tampon[..govde_basi]).is_ok());
                assert!(yanit.is_empty(), "{yanit}");
            } else {
                assert!(sonuc.is_none(), "sınır aşımı ayrıştırıcıya ulaşmaz");
                assert!(yanit.starts_with("HTTP/1.1 431"), "{yanit}");
                assert_eq!(
                    akis.kapanis_konumu.get(),
                    Some(sinir as u64),
                    "sınırdan fazla okunmaz"
                );
            }
        }
    }

    /// K-382: göreli yol giriş dosyasının klasöründen çözülür (spec/07), sınır
    /// proje köküdür; yokluk "güvenle çözülemedi" değil, eksik hedef klasörü ya
    /// da bulunamayan dosyayı adıyla söyler. Diğer redler değişmez.
    #[test]
    fn proje_dosya_yolu_kok_ve_yokluk_iletisi() {
        let proje = std::env::temp_dir().join(format!(
            "zee-k382-kok-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let giris = proje.join("kaynak");
        std::fs::create_dir_all(&giris).unwrap();
        std::fs::create_dir_all(proje.join("depo")).unwrap();
        let politika = dil::yetkinlik::YetkinlikPolitikasi::proje(
            [
                dil::yetkinlik::Yetkinlik::DosyaOkuma,
                dil::yetkinlik::Yetkinlik::DosyaYazma,
            ]
            .into_iter()
            .collect(),
            Default::default(),
        );
        let io = GercekIo::yeni_argumanlarla(
            &giris,
            &proje,
            WebModu::Kapali,
            Vec::new(),
            politika,
            None,
            None,
            None,
        );

        assert_eq!(io.dosya_yolu("a.txt", true).unwrap(), giris.join("a.txt"));
        let yazma = io.dosya_yolu("depo/ekler/x.txt", true).unwrap_err();
        assert_eq!(
            yazma,
            "\"depo/ekler/x.txt\" için hedef klasör \"depo/ekler\" yok; göreli yollar giriş dosyasının klasöründen çözülür, klasörü önce oluşturun"
        );
        let okuma = io.dosya_yolu("yok.txt", false).unwrap_err();
        assert_eq!(
            okuma,
            "\"yok.txt\" bulunamadı; göreli yollar giriş dosyasının klasöründen çözülür"
        );
        assert_eq!(
            io.dosya_yolu("../depo/x.txt", true).unwrap_err(),
            "proje dosya sınırı mutlak veya üst dizine çıkan yolu reddetti"
        );
        // Proje kökündeki klasöre giriş klasöründen bağla ulaşmak sınır içidir.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(proje.join("depo"), giris.join("depo")).unwrap();
            assert_eq!(
                io.dosya_yolu("depo/x.txt", true).unwrap(),
                giris.join("depo/x.txt")
            );
        }
        let _ = std::fs::remove_dir_all(&proje);
    }

    /// K-346: eylemin iki yazımı arasına başka bir süreç eklerse geri alma,
    /// eylem başı yedeğini geri koyup o satırı silmez; C021 ile reddedilir.
    #[test]
    fn eylem_geri_almasi_araya_giren_yazarin_eklemesini_ezmez() {
        let klasor = std::env::temp_dir().join(format!(
            "zee-k346-eylem-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&klasor).unwrap();
        let hedef = klasor.join("ortak.txt");
        let yol = hedef.to_str().unwrap().to_string();
        let mut io = GercekIo::yeni_argumanlarla(
            &klasor,
            &klasor,
            WebModu::Kapali,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        std::fs::write(&hedef, "ilk\n").unwrap();

        io.eylem_baslat().unwrap();
        io.dosya_yaz(&yol, "a-1", true).unwrap();
        dil::kalici_dosya::atomik_satir_yaz(&hedef, "b-1", true).unwrap();
        io.dosya_yaz(&yol, "a-2", true).unwrap();
        let hata = io.eylem_geri_al().unwrap_err();
        assert!(hata.mesaj.contains("başka bir yazar"), "{}", hata.mesaj);
        assert_eq!(
            std::fs::read_to_string(&hedef).unwrap(),
            "ilk\na-1\nb-1\na-2\n"
        );

        // Araya kimse girmezse geri alma eylem başındaki içeriği geri koyar.
        io.eylem_baslat().unwrap();
        io.dosya_yaz(&yol, "a-3", true).unwrap();
        io.dosya_sil(&yol).unwrap();
        io.eylem_geri_al().unwrap();
        assert_eq!(
            std::fs::read_to_string(&hedef).unwrap(),
            "ilk\na-1\nb-1\na-2\n"
        );
        let _ = std::fs::remove_dir_all(&klasor);
    }

    /// K-347: eylem kaynağa dokunduktan sonra araya başka bir yazar girer,
    /// ardından eylem kaynağı taşırsa geri alma yazarın satırını silmez.
    /// Kilit dışı yedek bu satırı hiç görmüyor; geri alma hedefi silip kaynağa
    /// bayat eylem başı içeriğini koyuyordu.
    #[test]
    fn eylem_tasimasi_araya_giren_yazarin_satirini_geri_almada_silmez() {
        let klasor = std::env::temp_dir().join(format!(
            "zee-k347-tasima-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&klasor).unwrap();
        let kaynak = klasor.join("kaynak.txt");
        let hedef = klasor.join("hedef.txt");
        let mut io = GercekIo::yeni_argumanlarla(
            &klasor,
            &klasor,
            WebModu::Kapali,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        std::fs::write(&kaynak, "ilk\n").unwrap();

        io.eylem_baslat().unwrap();
        io.dosya_yaz("kaynak.txt", "a-1", true).unwrap();
        dil::kalici_dosya::atomik_satir_yaz(&kaynak, "b-1", true).unwrap();
        assert_eq!(io.dosya_atomik_tasi("kaynak.txt", "hedef.txt").unwrap(), 1);
        let hata = io.eylem_geri_al().unwrap_err();
        assert!(hata.mesaj.contains("başka bir yazar"), "{}", hata.mesaj);
        // Çakışmada hiçbir yol değiştirilmez: yazarın satırı hedefte kalır.
        assert!(!kaynak.exists());
        assert_eq!(std::fs::read_to_string(&hedef).unwrap(), "ilk\na-1\nb-1\n");

        // Araya kimse girmezse taşıma geri alınır, kaynak kilit altında
        // yakalanan bütün içeriğe döner.
        std::fs::rename(&hedef, &kaynak).unwrap();
        io.eylem_baslat().unwrap();
        io.dosya_yaz("kaynak.txt", "a-2", true).unwrap();
        io.dosya_atomik_tasi("kaynak.txt", "hedef.txt").unwrap();
        io.eylem_geri_al().unwrap();
        assert!(!hedef.exists());
        assert_eq!(std::fs::read_to_string(&kaynak).unwrap(), "ilk\na-1\nb-1\n");
        let _ = std::fs::remove_dir_all(&klasor);
    }

    #[test]
    fn gercek_web_yaniti_commit_oncesi_yayimlanmaz_rollback_oturumu_siler() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        let (sunucu, _) = dinleyici.accept().unwrap();
        istemci
            .set_read_timeout(Some(std::time::Duration::from_millis(20)))
            .unwrap();
        let mut io = GercekIo::yeni_argumanlarla(
            std::path::Path::new("."),
            std::path::Path::new("."),
            WebModu::Deneysel,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        io.bekleyen_akis = Some(sunucu.into());
        io.web_istek_yedegi = Some(WebIstekYedegi {
            bekleyen_cerezler: Vec::new(),
            bekleyen_silinen_cerezler: Vec::new(),
        });
        io.oturum_ac("Mustafa", "yönetici").unwrap();
        io.yanit_gonder("erken başarı");

        let mut bayt = [0u8; 1];
        let hata = istemci.read(&mut bayt).unwrap_err();
        assert!(matches!(
            hata.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
        ));
        io.istek_islemini_geri_al();
        assert_eq!(io.web_guvenligi.oturum_sayisi().unwrap(), 0);
        assert!(io.bekleyen_cerezler.is_empty());
        io.durum_yaniti_gonder(504, "zaman aşımı");

        istemci.set_read_timeout(None).unwrap();
        let mut yanit = String::new();
        istemci.read_to_string(&mut yanit).unwrap();
        assert!(yanit.starts_with("HTTP/1.1 504 Gateway Timeout"));
        assert!(yanit.ends_with("zaman aşımı"));
        assert!(!yanit.contains("erken başarı"));
    }

    /// K-362 / GB-109: kalıcı oturum commit'i başarısızsa (kalıcı katman
    /// `Err` döndürür — kütüphane kesit testleri her yazım adımının hatasının
    /// bu `Err`e dönüştüğünü ve `Ok`un klasör eşzamanlamasından sonra
    /// geldiğini kanıtlar) istemciye başarı gövdesi ve oturum çerezi gitmez;
    /// tek yanıt 503'tür.
    #[test]
    fn kalici_oturum_commiti_dusunce_basari_yaniti_ve_cerez_gitmez() {
        let klasor = std::env::temp_dir().join(format!(
            "zee-k362-commit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let depo = klasor.join(".zee/web-durumu-v1.json");
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut istemci = std::net::TcpStream::connect(dinleyici.local_addr().unwrap()).unwrap();
        let (sunucu, _) = dinleyici.accept().unwrap();
        let mut io = GercekIo::yeni_argumanlarla(
            std::path::Path::new("."),
            std::path::Path::new("."),
            WebModu::Deneysel,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        io.web_guvenligi = dil::web_guvenligi::WebGuvenligi::kalici(&depo);
        io.bekleyen_akis = Some(sunucu.into());
        io.web_istek_yedegi = Some(WebIstekYedegi {
            bekleyen_cerezler: Vec::new(),
            bekleyen_silinen_cerezler: Vec::new(),
        });
        io.oturum_ac("Mustafa", "yönetici").unwrap();
        io.yanit_gonder("giriş başarılı");
        // Commit anında kalıcı katman düşer (bozuk durum fail-closed `Err`).
        std::fs::write(&depo, b"{bozuk").unwrap();
        assert_eq!(io.istek_islemini_tamamla(), Ok(()));

        let mut yanit = String::new();
        istemci.read_to_string(&mut yanit).unwrap();
        assert!(yanit.starts_with("HTTP/1.1 503"), "{yanit}");
        assert!(yanit.contains("güvenle kaydedilemedi"), "{yanit}");
        assert!(!yanit.contains("giriş başarılı"), "{yanit}");
        assert!(
            !yanit.to_ascii_lowercase().contains("set-cookie"),
            "{yanit}"
        );
        let _ = std::fs::remove_dir_all(&klasor);
    }

    #[test]
    fn web_yaniti_yazilamazsa_oturum_commit_edilmez() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let istemci = std::net::TcpStream::connect(adres).unwrap();
        let (sunucu, _) = dinleyici.accept().unwrap();
        sunucu.shutdown(std::net::Shutdown::Both).unwrap();
        drop(istemci);
        let mut io = GercekIo::yeni_argumanlarla(
            std::path::Path::new("."),
            std::path::Path::new("."),
            WebModu::Deneysel,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        let observed = web_metrikleri::Sink::counters_only_for_test();
        io.bekleyen_akis = Some(web_metrikleri::Akis::new(sunucu, Some(observed.clone())));
        io.web_istek_yedegi = Some(WebIstekYedegi {
            bekleyen_cerezler: Vec::new(),
            bekleyen_silinen_cerezler: Vec::new(),
        });
        io.oturum_ac("Mustafa", "yönetici").unwrap();
        io.yanit_gonder("başarı");

        // W1/K-327: socket kopması istek kapsamlıdır; worker'ı bitiren Err yok.
        assert_eq!(io.istek_islemini_tamamla(), Ok(()));
        assert!(io.bekleyen_akis.is_none() && io.bekleyen_baglanti_izni.is_none());
        let metadata = observed.request_test_state();
        assert_eq!(metadata[1], 1);
        assert_eq!(metadata[3], 1);
        assert_eq!(metadata[6], 1);
        assert_eq!(io.web_guvenligi.oturum_sayisi().unwrap(), 0);
        assert!(io.bekleyen_cerezler.is_empty());

        let gecici = std::env::temp_dir().join(format!(
            "zee-web-commit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&gecici).unwrap();
        let origin = AgHedefi::https_origininden("https://panel.example").unwrap();
        let mut io = GercekIo::yeni_argumanlarla(
            &gecici,
            &gecici,
            WebModu::GuvenliProxy {
                origin,
                worker_kapi: None,
                oran_ayari: None,
                listener_profile: None,
            },
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        io.web_guvenligi
            .istegi_baslat_kimlikle(None, "192.0.2.1", web_duvar_saati_ms())
            .unwrap();
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let mut istemci = std::net::TcpStream::connect(adres).unwrap();
        let (sunucu, _) = dinleyici.accept().unwrap();
        let observed = web_metrikleri::Sink::counters_only_for_test();
        io.bekleyen_akis = Some(web_metrikleri::Akis::new(sunucu, Some(observed.clone())));
        io.web_istek_yedegi = Some(WebIstekYedegi {
            bekleyen_cerezler: Vec::new(),
            bekleyen_silinen_cerezler: Vec::new(),
        });
        io.oturum_ac("Mustafa", "yönetici").unwrap();
        io.yanit_gonder("commit edilmemeli");
        std::fs::write(gecici.join(".zee/web-durumu-v1.json"), b"{bozuk").unwrap();
        io.istek_islemini_tamamla()
            .expect("depo commit hatası kontrollü 503 olmalı");
        let mut yanit = String::new();
        istemci.read_to_string(&mut yanit).unwrap();
        assert!(yanit.starts_with("HTTP/1.1 503 Service Unavailable"));
        assert!(!yanit.contains("commit edilmemeli"));
        let metadata = observed.request_test_state();
        assert_eq!(metadata[1], 1);
        assert_eq!(metadata[19], 1);
        assert_eq!(metadata[6], 0);
        assert_eq!(metadata[3], 0);
        std::fs::remove_dir_all(&gecici).unwrap();
    }

    #[test]
    fn http_istemcisi_acik_yerel_ag_izniyle_varsayilan_sureyi_kullanir() {
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let adres = dinleyici.local_addr().unwrap();
        let sunucu = std::thread::spawn(move || {
            let (mut akis, _) = dinleyici.accept().unwrap();
            // İstemci başlığını bütünüyle tüketmeden kapanmak macOS'ta okunmamış
            // baytlar yüzünden RST üretip başarılı yanıtı kararsızlaştırabilir.
            let mut istek = Vec::new();
            let mut parca = [0u8; 256];
            while !istek.windows(4).any(|pencere| pencere == b"\r\n\r\n") {
                let okunan = std::io::Read::read(&mut akis, &mut parca).unwrap();
                assert!(okunan > 0, "HTTP isteği başlık sonundan önce kapandı");
                istek.extend_from_slice(&parca[..okunan]);
            }
            akis.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nmerhaba",
            )
            .unwrap();
        });
        let url = format!("http://{}/", adres);
        let politika = dil::yetkinlik::YetkinlikPolitikasi::proje(
            [
                dil::yetkinlik::Yetkinlik::Ag,
                dil::yetkinlik::Yetkinlik::YerelAg,
            ]
            .into_iter()
            .collect(),
            [dil::yetkinlik::AgHedefi::bildirimden(&url).unwrap()]
                .into_iter()
                .collect(),
        );
        let mut io = GercekIo::yeni_argumanlarla(
            std::path::Path::new("."),
            std::path::Path::new("."),
            WebModu::Kapali,
            Vec::new(),
            politika,
            None,
            None,
            None,
        );
        let (durum, govde) = io
            .http_getir(&url, None)
            .expect("varsayılan deadline ile yanıt");
        assert_eq!(durum, 200);
        assert_eq!(govde, "merhaba");
        sunucu.join().unwrap();
    }

    #[test]
    fn worker_yanit_basligi_cli_ile_ayni_build_jsonunu_tasir() {
        use std::io::Read;
        let gecici = std::env::temp_dir().join(format!("zee-worker-build-{}", std::process::id()));
        std::fs::create_dir_all(&gecici).unwrap();
        let mut io = GercekIo::yeni_argumanlarla(
            &gecici,
            &gecici,
            WebModu::Kapali,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        let dinleyici = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut istemci = std::net::TcpStream::connect(dinleyici.local_addr().unwrap()).unwrap();
        let (sunucu, _) = dinleyici.accept().unwrap();
        io.bekleyen_akis = Some(sunucu.into());
        io.web_yanit_taslagini_yaz(WebYanitTaslagi::Govde("canlı".into()))
            .unwrap();
        let mut yanit = String::new();
        istemci.read_to_string(&mut yanit).unwrap();
        assert!(yanit.contains(&format!("X-Zee-Build: {}\r\n", dil::surum::json())));
        assert!(yanit.ends_with("\r\n\r\ncanlı"));
        std::fs::remove_dir_all(gecici).unwrap();
    }
    /// K-360: grup işçisi ortak dinleyiciyi kapatamaz (kardeşler/yeni nesil
    /// dinler); kabul ile SIGTERM denetimi arasına düşen bağlantı
    /// düşürülürse istek kaybolur. Kabul edilen akış tamamlanmalı, sonraki
    /// `istek_al` kabulü durdurmalı ve ortak dinleyici açık kalmalıdır.
    #[cfg(unix)]
    #[test]
    fn grup_iscisi_kabul_sonrasi_term_istegi_tamamlar() {
        if std::env::var_os("ZEE_K360_RACE_CHILD").is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "web_profili_testleri::grup_iscisi_kabul_sonrasi_term_istegi_tamamlar",
                    "--nocapture",
                ])
                .env("ZEE_K360_RACE_CHILD", "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(String::from_utf8_lossy(&result.stdout)
                .contains("k360-postaccept-TERM: group=completed200 shared=open"));
            return;
        }
        use dil::yorumlayici::GirdiCikti;
        use std::{
            io::{Read, Write},
            os::fd::AsRawFd,
        };
        let root =
            std::env::temp_dir().join(format!("zee-k360-group-accept-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        web_isci_grubu::test_devralinan_dinleyici_ver(unsafe { libc::dup(listener.as_raw_fd()) });
        let mode = WebModu::GuvenliProxy {
            origin: AgHedefi::https_origininden("https://fixture.example").unwrap(),
            worker_kapi: Some(address.port()),
            oran_ayari: None,
            listener_profile: None,
        };
        let mut io = GercekIo::yeni_argumanlarla(
            &root,
            &root,
            mode,
            Vec::new(),
            dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
            None,
            None,
            None,
        );
        io.sunucu_kur(address.port().into()).unwrap();
        let mut client = std::net::TcpStream::connect(address).unwrap();
        client
            .set_read_timeout(Some(std::time::Duration::from_secs(2)))
            .unwrap();
        client.write_all(b"GET /hazir HTTP/1.1\r\nHost: fixture.example\r\nForwarded: for=127.0.0.1;proto=https;host=fixture.example\r\nConnection: close\r\n\r\n").unwrap();
        // Kabul başarılı olduktan sonra, denetimden önce gerçek SIGTERM.
        io.test_accept_term = true;
        assert!(
            io.istek_al().is_some(),
            "kabul edilen grup isteği düşürüldü"
        );
        io.web_yanit_taslagini_yaz(WebYanitTaslagi::Govde("admitted".into()))
            .unwrap();
        assert!(
            io.istek_al().is_none(),
            "SIGTERM sonrası yeni kabul durmalı"
        );
        drop(io);
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 200 ") && response.ends_with("admitted"));
        // Ortak dinleyici (yöneticinin ve kardeş işçilerin kopyası) açık kalır.
        let sonraki = std::net::TcpStream::connect(address).unwrap();
        listener.set_nonblocking(true).unwrap();
        let (sonraki_sunucu, _) = loop {
            match listener.accept() {
                Ok(kabul) => break kabul,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    web_kapanis::bekle(&listener).unwrap();
                }
                Err(e) => panic!("{e}"),
            }
        };
        drop((sonraki, sonraki_sunucu));
        std::fs::remove_dir_all(&root).unwrap();
        println!("k360-postaccept-TERM: group=completed200 shared=open");
    }
    #[cfg(unix)]
    #[test]
    fn inherited_accept_basarisindan_sonra_term_akis_tamamlanir() {
        if std::env::var_os("ZEE_K259_RACE_CHILD").is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "web_profili_testleri::inherited_accept_basarisindan_sonra_term_akis_tamamlanir", "--nocapture"])
                .env("ZEE_K259_RACE_CHILD", "1").output().unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(String::from_utf8_lossy(&result.stdout)
                .contains("forced-postaccept-TERM: direct=closed inherited=completed200"));
            return;
        }
        use dil::yorumlayici::GirdiCikti;
        use std::{
            io::{Read, Write},
            os::fd::{AsRawFd, FromRawFd},
        };
        let root =
            std::env::temp_dir().join(format!("zee-native-accept-race-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for inherited in [false, true] {
            let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let address = listener.local_addr().unwrap();
            let mut ready = [0; 2];
            let mut activate = [0; 2];
            assert_eq!(unsafe { libc::pipe(ready.as_mut_ptr()) }, 0);
            assert_eq!(unsafe { libc::pipe(activate.as_mut_ptr()) }, 0);
            let profile = if inherited {
                Some(web_listener::Profile {
                    listener: unsafe { libc::dup(listener.as_raw_fd()) },
                    ready: ready[1],
                    activate: activate[0],
                    generation: "a".repeat(32),
                    metric: None,
                    port: address.port(),
                })
            } else {
                None
            };
            let mode = WebModu::GuvenliProxy {
                origin: AgHedefi::https_origininden("https://fixture.example").unwrap(),
                worker_kapi: Some(address.port()),
                oran_ayari: None,
                listener_profile: profile,
            };
            let mut io = GercekIo::yeni_argumanlarla(
                &root,
                &root,
                mode,
                Vec::new(),
                dil::yetkinlik::YetkinlikPolitikasi::gelistirici(),
                None,
                None,
                None,
            );
            if inherited {
                io.sunucu_kur(address.port().into()).unwrap();
                let mut record = String::new();
                unsafe { std::fs::File::from_raw_fd(ready[0]) }
                    .read_to_string(&mut record)
                    .unwrap();
                assert!(record.contains("zee-native-listener-ready-1"));
                let mut writer = unsafe { std::fs::File::from_raw_fd(activate[1]) };
                writer
                    .write_all(format!("ACTIVATE {}\n", "a".repeat(32)).as_bytes())
                    .unwrap();
                drop(writer);
            } else {
                for fd in [ready[0], ready[1], activate[0], activate[1]] {
                    unsafe {
                        libc::close(fd);
                    }
                }
                io.dinleyici = Some(listener.try_clone().unwrap());
                io.web_kapanis = Some(web_kapanis::WebKapanis::kur().unwrap());
            }
            let mut client = std::net::TcpStream::connect(address).unwrap();
            client
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            client.write_all(b"GET /hazir HTTP/1.1\r\nHost: fixture.example\r\nForwarded: for=127.0.0.1;proto=https;host=fixture.example\r\nConnection: close\r\n\r\n").unwrap();
            io.test_accept_term = true;
            let admitted = io.istek_al();
            assert_eq!(admitted.is_some(), inherited);
            if inherited {
                io.web_yanit_taslagini_yaz(WebYanitTaslagi::Govde("admitted".into()))
                    .unwrap();
                assert!(io.istek_al().is_none());
            }
            drop(io);
            let mut response = String::new();
            let read = client.read_to_string(&mut response);
            if inherited {
                read.unwrap();
                assert!(response.starts_with("HTTP/1.1 200 ") && response.ends_with("admitted"));
            } else {
                assert!(!response.starts_with("HTTP/1.1 200 "));
            }
            assert_eq!(listener.local_addr().unwrap(), address);
        }
        std::fs::remove_dir_all(&root).unwrap();
        println!("forced-postaccept-TERM: direct=closed inherited=completed200");
    }
}
