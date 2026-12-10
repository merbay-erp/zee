//! K-435: oturum fuzz hedeflerinin (`posta_akisi`, `postgresql_teli`,
//! `tls_oturumu`) korpusu stable'da aynı kâhinlerle yeniden oynatılır; her
//! tohum deterministik bozulur ve tohumların gerçekten derine indiği denetlenir.

#[path = "ortak/posta_akisi_kahini.rs"]
mod posta_akisi_kahini;
#[path = "ortak/postgresql_teli_kahini.rs"]
mod postgresql_teli_kahini;

// Üretim adaptörünün kendisi; `dil` ikilisinin private modülüdür.
#[cfg(unix)]
#[allow(dead_code)]
#[path = "../src/cli/ag_tls.rs"]
mod ag_tls;
#[cfg(unix)]
#[path = "ortak/tls_oturumu_kahini.rs"]
mod tls_oturumu_kahini;

fn korpus(hedef: &str) -> Vec<(String, Vec<u8>)> {
    let kok = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fuzz/corpus")
        .join(hedef);
    let mut tohumlar: Vec<_> = std::fs::read_dir(&kok)
        .unwrap()
        .map(|g| g.unwrap().path())
        .map(|yol| {
            let ad = yol.file_name().unwrap().to_string_lossy().into_owned();
            (ad, std::fs::read(yol).unwrap())
        })
        .collect();
    tohumlar.sort();
    tohumlar
}

/// Tohumun `adet` deterministik bozulmuşu (xorshift64).
fn bozulmuslar(tohum: &[u8], adet: usize) -> impl Iterator<Item = Vec<u8>> + '_ {
    let mut durum = 0x2545_f491_4f6c_dd1d_u64 ^ tohum.len() as u64;
    (0..adet).map(move |_| {
        let mut bozuk = tohum.to_vec();
        for _ in 0..1 + durum % 3 {
            durum ^= durum << 13;
            durum ^= durum >> 7;
            durum ^= durum << 17;
            let yer = (durum >> 24) as usize % bozuk.len().max(1);
            match durum % 5 {
                0 => bozuk.truncate(yer),
                1 => bozuk.insert(yer, b"\r\n.\0"[(durum >> 8) as usize % 4]),
                2 => {
                    let parca = bozuk[yer..].to_vec();
                    bozuk.extend_from_slice(&parca[..parca.len().min(64)]);
                }
                _ if !bozuk.is_empty() => bozuk[yer] ^= (durum >> 8) as u8 | 1,
                _ => {}
            }
        }
        bozuk
    })
}

#[test]
fn posta_akisi_korpusu_referans_okuyucuyla_tutar() {
    let tohumlar = korpus("posta_akisi");
    assert!(tohumlar.len() >= 6, "korpus tohumu eksik");
    for (_, tohum) in &tohumlar {
        posta_akisi_kahini::denetle(tohum);
        for bozuk in bozulmuslar(tohum, 5000) {
            posta_akisi_kahini::denetle(&bozuk);
        }
    }
}

#[test]
fn postgresql_teli_korpusu_referansla_tutar_ve_asili_kalmaz() {
    use postgresql_teli_kahini::{denetle, Asama};
    let tohumlar = korpus("postgresql_teli");
    assert!(tohumlar.len() >= 10, "korpus tohumu eksik");
    let metin = |s: &str| Some(s.to_string());
    let secim = Asama::Satirlar(vec![vec![metin("çay"), None], vec![metin(""), metin("x")]]);
    let bilinmeyen = Asama::Satirlar(vec![vec![None]]);
    for (ad, tohum) in &tohumlar {
        let asama = denetle(tohum);
        let beklenen = match ad.as_str() {
            "secim.bin" | "secim-parcali.bin" | "md5.bin" | "bildirim.bin" => &secim,
            "sasl.bin" => &Asama::ElSikismaReddi,
            // Tanınmayan tür ek katalog sorgusu açmaz; değer Metin okunmaz.
            "bilinmeyen-tur.bin" | "bilinmeyen-tur-parcali.bin" => &bilinmeyen,
            _ => &Asama::SorguReddi,
        };
        assert_eq!(&asama, beklenen, "{ad}");
        for bozuk in bozulmuslar(tohum, 2000) {
            denetle(&bozuk);
        }
    }
}

#[cfg(unix)]
#[test]
fn tls_oturumu_korpusu_sahte_uc_ve_bozulmayi_reddeder() {
    use tls_oturumu_kahini::{denetle, Asama};
    let tohumlar = korpus("tls_oturumu");
    assert!(tohumlar.len() >= 11, "korpus tohumu eksik");
    for (ad, tohum) in &tohumlar {
        let beklenen = match ad.split('-').next() {
            Some("ham") => Asama::HamRet,
            Some("bozuk") => Asama::BozukRet,
            _ => Asama::Tamam,
        };
        assert_eq!(denetle(tohum), Some(beklenen), "{ad}");
        for bozuk in bozulmuslar(tohum, 60) {
            denetle(&bozuk);
        }
    }
}

/// K-437: yamalı protokol, sürücünün yerelde çözemediği her tür kimliğini
/// `unknown` bildirir; liste `postgres-types` ile birebirdir. Ayrılırsa sürücü
/// dış yanıt kuyruktayken katalog sorgusu açar ve oturum kilitlenebilir.
#[test]
fn postgresql_tur_kimlikleri_yerelde_cozulur() {
    use postgres::fallible_iterator::FallibleIterator;
    use postgres::types::Type;
    use postgres_protocol::message::backend::Message;
    for oid in (0..=70_000).chain([i32::MAX as u32, u32::MAX]) {
        let mut govde = b"\0\x01a\0\0\0\0\0\0\0".to_vec();
        govde.extend_from_slice(&oid.to_be_bytes());
        govde.extend_from_slice(b"\xff\xff\xff\xff\xff\xff\0\0");
        let mut tampon = bytes::BytesMut::from(&b"T"[..]);
        tampon.extend_from_slice(&(govde.len() as u32 + 4).to_be_bytes());
        tampon.extend_from_slice(&govde);
        let Ok(Some(Message::RowDescription(satir))) = Message::parse(&mut tampon) else {
            panic!("RowDescription okunmalı");
        };
        let alan = satir.fields().next().unwrap().expect("tek sütun");
        let beklenen = Type::from_oid(oid).map_or(Type::UNKNOWN.oid(), |t| t.oid());
        assert_eq!(alan.type_oid(), beklenen, "tür kimliği {oid}");
    }
}
