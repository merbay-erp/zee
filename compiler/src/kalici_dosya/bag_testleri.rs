//! K-586: hedef adındaki kopuk sembolik bağ ve geçici dosya izni.

use super::tests::GeciciKlasor;
use super::*;
use std::os::unix::fs::{symlink, PermissionsExt};

fn izin(dosya: &File) -> u32 {
    dosya.metadata().unwrap().permissions().mode() & 0o777
}

#[test]
fn tasima_kopuk_bagli_hedefi_ezmez() {
    let gecici = GeciciKlasor::yeni();
    let (kaynak, hedef) = (gecici.0.join("kaynak"), gecici.0.join("hedef"));
    let dis = gecici.0.join("yok");
    std::fs::write(&kaynak, "veri").unwrap();
    symlink(&dis, &hedef).unwrap();
    let hata = atomik_tasi(&kaynak, &hedef).unwrap_err();
    assert_eq!(hata.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read_to_string(&kaynak).unwrap(), "veri");
    assert_eq!(std::fs::read_link(&hedef).unwrap(), dis);
}

#[test]
fn var_olan_dosyanin_gecicisi_icerikten_once_dar_izinlidir() {
    let gecici = GeciciKlasor::yeni();
    let hedef = gecici.0.join("ozel");
    std::fs::write(&hedef, "eski").unwrap();
    std::fs::set_permissions(&hedef, std::fs::Permissions::from_mode(0o640)).unwrap();
    let yaz = |dosya: &mut File| {
        assert_eq!(izin(dosya), 0o600);
        dosya.write_all(b"yeni")
    };
    cozulmus::atomik_akisla_yaz(&hedef, yaz, atomik_degistir).unwrap();
    assert_eq!(izin(&File::open(&hedef).unwrap()), 0o640);
    assert_eq!(std::fs::read(&hedef).unwrap(), b"yeni");
}

#[test]
fn yeni_dosya_surecin_olagan_iznini_korur() {
    let gecici = GeciciKlasor::yeni();
    let (olagan, hedef) = (gecici.0.join("olagan"), gecici.0.join("yeni"));
    let beklenen = izin(&File::create(olagan).unwrap());
    atomik_yaz(&hedef, b"veri").unwrap();
    assert_eq!(izin(&File::open(&hedef).unwrap()), beklenen);
}
