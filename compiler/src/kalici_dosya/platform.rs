//! Süreçler arası dosya kilidi ve atomik değiştirme için platform katmanı
//! (K-183/ADR-075 ile `kalici_dosya.rs` mimari satır bütçesine sığmak için
//! ayrıldı). Unix `flock`, Windows `LockFileEx`/`ReplaceFileW`, diğerleri
//! desteklenmez.

#[cfg(unix)]
mod uygulama {
    use std::fs::{self, File, OpenOptions};
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::Path;

    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;
    const LOCK_UN: i32 = 8;

    extern "C" {
        fn flock(fd: i32, islem: i32) -> i32;
    }

    /// Paylaşılan setgid dizinde önceki yazar kilidi 0644 açmış olabilir.
    /// Yerel Unix flock için mevcut normal dosyanın okuma tanıtıcısı yeterli.
    /// Koşullardan biri tutmazsa ya da okuma açılışı da başarısızsa özgün
    /// izin hatası döner (hata türü değişmez).
    pub fn paylasilan_kilidi_ac(klasor: &Path, yol: &Path, hata: io::Error) -> io::Result<File> {
        if hata.kind() != io::ErrorKind::PermissionDenied {
            return Err(hata);
        }
        const SETGID_GRUP_YAZMA_VE_GECIS: u32 = 0o2030;
        let Ok(klasor_bilgisi) = fs::metadata(klasor) else {
            return Err(hata);
        };
        if klasor_bilgisi.mode() & SETGID_GRUP_YAZMA_VE_GECIS != SETGID_GRUP_YAZMA_VE_GECIS {
            return Err(hata);
        }
        let Ok(dosya) = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK | libc::O_NOCTTY)
            .open(yol)
        else {
            return Err(hata);
        };
        let bilgi = dosya.metadata()?;
        if !bilgi.is_file() || bilgi.nlink() != 1 || bilgi.gid() != klasor_bilgisi.gid() {
            return Err(hata);
        }
        Ok(dosya)
    }

    pub fn kilitlemeyi_dene(dosya: &File) -> io::Result<bool> {
        // SAFETY: geçerli File tanıtıcısı verilir; flock işaretçi kullanmaz.
        let sonuc = unsafe { flock(dosya.as_raw_fd(), LOCK_EX | LOCK_NB) };
        if sonuc == 0 {
            return Ok(true);
        }
        let hata = io::Error::last_os_error();
        if hata.kind() == io::ErrorKind::WouldBlock {
            Ok(false)
        } else {
            Err(hata)
        }
    }

    /// Çekirdek kuyruğunda bloklayarak alır; EINTR'de yeniden dener (K-183).
    pub fn kilitle_bloklayarak(dosya: &File) -> io::Result<()> {
        loop {
            // SAFETY: geçerli File tanıtıcısı verilir; flock işaretçi kullanmaz.
            if unsafe { flock(dosya.as_raw_fd(), LOCK_EX) } == 0 {
                return Ok(());
            }
            let hata = io::Error::last_os_error();
            if hata.kind() != io::ErrorKind::Interrupted {
                return Err(hata);
            }
        }
    }

    pub fn kilidi_birak(dosya: &File) {
        // SAFETY: kilitlemedeki aynı geçerli File tanıtıcısı kullanılır.
        let _ = unsafe { flock(dosya.as_raw_fd(), LOCK_UN) };
    }
}

#[cfg(windows)]
mod uygulama {
    use std::ffi::c_void;
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};

    use super::super::adim::{baglamla, nokta, sar, Adim};

    type Handle = *mut c_void;

    #[repr(C)]
    struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        olay: Handle,
    }

    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x00000001;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x00000002;
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x00000001;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x00000008;
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const ERROR_PATH_NOT_FOUND: i32 = 3;
    const ERROR_LOCK_VIOLATION: i32 = 33;
    const ERROR_UNABLE_TO_MOVE_REPLACEMENT_2: i32 = 1177;

    #[link(name = "kernel32")]
    extern "system" {
        fn LockFileEx(
            dosya: Handle,
            bayraklar: u32,
            ayrilmis: u32,
            dusuk: u32,
            yuksek: u32,
            ortusen: *mut Overlapped,
        ) -> i32;
        fn UnlockFileEx(
            dosya: Handle,
            ayrilmis: u32,
            dusuk: u32,
            yuksek: u32,
            ortusen: *mut Overlapped,
        ) -> i32;
        fn MoveFileExW(eski: *const u16, yeni: *const u16, bayraklar: u32) -> i32;
        fn ReplaceFileW(
            degistirilen: *const u16,
            yeni: *const u16,
            yedek: *const u16,
            bayraklar: u32,
            dislanan: *mut c_void,
            ayrilmis: *mut c_void,
        ) -> i32;
    }

    fn ortusen() -> Overlapped {
        Overlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            offset_high: 0,
            olay: std::ptr::null_mut(),
        }
    }

    pub fn kilitlemeyi_dene(dosya: &File) -> io::Result<bool> {
        let mut bilgi = ortusen();
        // SAFETY: File yaşamda, OVERLAPPED çağrı boyunca geçerli ve ayrılmış
        // alanlar Win32 sözleşmesine uygun sıfırdır.
        let sonuc = unsafe {
            LockFileEx(
                dosya.as_raw_handle() as Handle,
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                u32::MAX,
                u32::MAX,
                &mut bilgi,
            )
        };
        if sonuc != 0 {
            return Ok(true);
        }
        let hata = io::Error::last_os_error();
        if hata.raw_os_error() == Some(ERROR_LOCK_VIOLATION)
            || hata.kind() == io::ErrorKind::WouldBlock
        {
            Ok(false)
        } else {
            Err(hata)
        }
    }

    /// FAIL_IMMEDIATELY olmadan bloklayarak alır; Windows bekleyenleri
    /// kendi kuyruğunda uyandırır (K-183).
    pub fn kilitle_bloklayarak(dosya: &File) -> io::Result<()> {
        let mut bilgi = ortusen();
        // SAFETY: File yaşamda, OVERLAPPED çağrı boyunca geçerli ve sıfırlı.
        let sonuc = unsafe {
            LockFileEx(
                dosya.as_raw_handle() as Handle,
                LOCKFILE_EXCLUSIVE_LOCK,
                0,
                u32::MAX,
                u32::MAX,
                &mut bilgi,
            )
        };
        if sonuc != 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub fn kilidi_birak(dosya: &File) {
        let mut bilgi = ortusen();
        // SAFETY: Kilit için kullanılan aynı File ve geçerli OVERLAPPED.
        let _ = unsafe {
            UnlockFileEx(
                dosya.as_raw_handle() as Handle,
                0,
                u32::MAX,
                u32::MAX,
                &mut bilgi,
            )
        };
    }

    /// K-351: her sistem çağrısının hatası adımıyla (`ReplaceFileW`,
    /// `MoveFileExW`, yedek geri alma) döner; `io::ErrorKind` korunur.
    pub fn atomik_degistir(gecici: &Path, hedef: &Path) -> io::Result<()> {
        let eski = genis_yol(gecici).map_err(sar(Adim::ReplaceFileW))?;
        let yeni = genis_yol(hedef).map_err(sar(Adim::ReplaceFileW))?;
        let mut yedek_adi = gecici.as_os_str().to_os_string();
        yedek_adi.push(crate::kaynak_sinirlari::degistirme_penceresi::yarim_degistirme::YEDEK_EKI);
        let yedek = PathBuf::from(yedek_adi);
        if yedek.exists() {
            return Err(baglamla(
                Adim::ReplaceFileW,
                io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "benzersiz Windows metadata kurtarma yedeği oluşturulamadı",
                ),
            ));
        }
        let yedek_genis = genis_yol(&yedek).map_err(sar(Adim::ReplaceFileW))?;
        // ReplaceFileW var olan hedefin DACL, security attributes, şifreleme,
        // sıkıştırma ve named stream metadata'sını taşır. Merge hatalarını
        // yoksayan hiçbir bayrak verilmez; yedek nadir kısmi-hata durumunda
        // eski inode'u geri getirebilmek içindir.
        let hata = match nokta(Adim::ReplaceFileW) {
            Err(hata) => hata,
            // SAFETY: Diziler NUL ile sonlandırılmış ve çağrı boyunca yaşamda.
            Ok(()) => match unsafe {
                ReplaceFileW(
                    yeni.as_ptr(),
                    eski.as_ptr(),
                    yedek_genis.as_ptr(),
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            } {
                0 => io::Error::last_os_error(),
                _ => {
                    yedegi_sil(&yedek);
                    return Ok(());
                }
            },
        };
        let bulunamadi = matches!(
            hata.raw_os_error(),
            Some(ERROR_FILE_NOT_FOUND) | Some(ERROR_PATH_NOT_FOUND)
        );
        let hedef_var = std::fs::symlink_metadata(hedef).is_ok();
        // K-351: yedek varsa ReplaceFileW eski hedefi yedeğe taşıyıp sonra
        // düşmüştür (1177 ya da kısmi ilerleyip 2/3). Eski bütün yedektedir;
        // silinmez, hedef yoksa yedekten geri kurulur. Hedef de varsa yedek
        // artıktır ve sonraki kilit alımında temizlenir.
        if yedek.exists()
            && (bulunamadi || hata.raw_os_error() == Some(ERROR_UNABLE_TO_MOVE_REPLACEMENT_2))
        {
            if !hedef_var {
                eskiyi_geri_kur(&yedek_genis, &yeni, &yedek, &hata)?;
            }
            return Err(baglamla(Adim::ReplaceFileW, hata));
        }
        // K-351: ilk yerleştirme yalnız hedef gerçekten yokken. Hedef varken
        // gelen 2/3 metadata merge'siz MoveFileExW ile ezilmez.
        if !bulunamadi || hedef_var {
            return Err(baglamla(Adim::ReplaceFileW, hata));
        }
        // Hedef henüz yoksa metadata taşıma gerekmez; ilk yerleştirme yine
        // aynı hacimde atomik ve write-through MoveFileExW ile yapılır;
        // arada beliren hedef ezilmez (REPLACE_EXISTING yok).
        nokta(Adim::MoveFileExW).map_err(sar(Adim::MoveFileExW))?;
        ezmeden_adlandir(gecici, hedef).map_err(|tasima| {
            // Önceki ReplaceFileW kodu da metinde kalır: NotFound iki
            // çağrıdan hangisinin olduğu ayırt edilir.
            baglamla(
                Adim::MoveFileExW,
                io::Error::new(
                    tasima.kind(),
                    format!("{tasima} (önceki ReplaceFileW: {hata})"),
                ),
            )
        })
    }

    /// İlk yerleştirme ve K-570 taşıması yalnız boş bir ada yapılır.
    pub fn ezmeden_adlandir(eski: &Path, yeni: &Path) -> io::Result<()> {
        let eski = genis_yol(eski)?;
        let yeni = genis_yol(yeni)?;
        // SAFETY: genis_yol iki yolu da NUL ile sonlandırır. Tamponlar çağrı boyunca canlıdır.
        let sonuc = unsafe { MoveFileExW(eski.as_ptr(), yeni.as_ptr(), MOVEFILE_WRITE_THROUGH) };
        if sonuc == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Eski bütünü yedekten hedefe atomik write-through taşımayla geri kurar.
    /// Başarısızsa yedek yerinde kalır; sonraki kilit alımı kurtarır (K-348).
    fn eskiyi_geri_kur(
        yedek_genis: &[u16],
        hedef_genis: &[u16],
        yedek: &Path,
        hata: &io::Error,
    ) -> io::Result<()> {
        // SAFETY: NUL sonlu yollar geçerli ve çağrı boyunca yaşamda.
        let geri_alindi = nokta(Adim::YedekGeriAlma).is_ok()
            && unsafe {
                MoveFileExW(
                    yedek_genis.as_ptr(),
                    hedef_genis.as_ptr(),
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )
            } != 0;
        if geri_alindi {
            return Ok(());
        }
        Err(baglamla(
            Adim::YedekGeriAlma,
            io::Error::other(format!(
                "Windows replace başarısız oldu ({hata}); eski dosya `{}` yedeğinde kaldı: {}",
                yedek.display(),
                io::Error::last_os_error()
            )),
        ))
    }

    /// K-351: hedef zaten yeni bütündür; yedeğin silinememesi (ör. dış süreç
    /// paylaşımsız açık tutuyor) yazımı hata yapmaz. Artık yedek, sonraki
    /// yazımın ya da silmenin kilidi altında temizlenir (`yasam_dongusu`).
    fn yedegi_sil(yedek: &Path) {
        let _ = nokta(Adim::YedekSilme).and_then(|()| std::fs::remove_file(yedek));
    }

    fn genis_yol(yol: &Path) -> io::Result<Vec<u16>> {
        let mut genis = yol.as_os_str().encode_wide().collect::<Vec<_>>();
        if genis.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "dosya yolu NUL içeremez",
            ));
        }
        genis.push(0);
        Ok(genis)
    }
}

#[cfg(not(any(unix, windows)))]
mod uygulama {
    use std::fs::File;
    use std::io;

    pub fn kilitlemeyi_dene(_dosya: &File) -> io::Result<bool> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "bu platformda süreçler arası dosya kilidi desteklenmiyor",
        ))
    }

    pub fn kilitle_bloklayarak(_dosya: &File) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "bu platformda süreçler arası dosya kilidi desteklenmiyor",
        ))
    }

    pub fn kilidi_birak(_dosya: &File) {}
}

pub(super) use uygulama::*;

/// K-394/K-422/K-425: yazma kilidini açar. Unix'te okuma-yazma açılışı izin
/// hatası verirse setgid paylaşılan dizinde mevcut kilit salt okuma
/// tanıtıcısıyla açılır (`flock` tanıtıcı kipinden bağımsızdır). Açılış
/// bloklamaz (`O_NONBLOCK`); FIFO/aygıt/dizin kilit sayılmaz.
pub(super) fn kilit_dosyasini_ac(
    secenek: &std::fs::OpenOptions,
    klasor: &std::path::Path,
    yol: &std::path::Path,
) -> std::io::Result<std::fs::File> {
    #[cfg(unix)]
    let dosya = match secenek.open(yol) {
        Ok(dosya) => dosya,
        Err(hata) => uygulama::paylasilan_kilidi_ac(klasor, yol, hata)?,
    };
    #[cfg(not(unix))]
    let dosya = {
        let _ = klasor;
        secenek.open(yol)?
    };
    if !dosya.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "yazma kilidi normal dosya olmalı",
        ));
    }
    Ok(dosya)
}

/// K-425: paylaşılan kilit açılışının kip/sahiplik koşulları. Okuma geri
/// dönüşü doğrudan sentetik izin hatasıyla çağrılır; böylece root (CI
/// konteyneri) altında da koşullar sınanır.
#[cfg(all(test, unix))]
mod testler {
    use super::uygulama::{kilidi_birak, kilitlemeyi_dene, paylasilan_kilidi_ac};
    use std::fs::{self, Permissions};
    use std::io;
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
    use std::path::PathBuf;

    struct Dizin(PathBuf);
    impl Drop for Dizin {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, Permissions::from_mode(0o700));
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn dizin(ad: &str, kip: u32) -> Dizin {
        let zaman = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let yol =
            std::env::temp_dir().join(format!("zee-k425-{ad}-{}-{zaman}", std::process::id()));
        fs::create_dir_all(&yol).unwrap();
        fs::set_permissions(&yol, Permissions::from_mode(kip)).unwrap();
        Dizin(yol)
    }

    fn red() -> io::Error {
        io::Error::from(io::ErrorKind::PermissionDenied)
    }

    #[test]
    fn setgid_dizinde_salt_okunur_kilit_ayni_inode_ile_kilitlenir() {
        let d = dizin("kabul", 0o2770);
        assert_eq!(fs::metadata(&d.0).unwrap().mode() & 0o2000, 0o2000);
        let kilit = d.0.join(".zee-yazma-kilidi");
        fs::write(&kilit, []).unwrap();
        fs::set_permissions(&kilit, Permissions::from_mode(0o440)).unwrap();
        let dosya = paylasilan_kilidi_ac(&d.0, &kilit, red()).unwrap();
        assert_eq!(
            dosya.metadata().unwrap().ino(),
            fs::metadata(&kilit).unwrap().ino()
        );
        assert!(kilitlemeyi_dene(&dosya).unwrap());
        // Aynı inode'un ikinci tanıtıcısı (öteki hizmet) kilidi alamaz.
        let ikinci = paylasilan_kilidi_ac(&d.0, &kilit, red()).unwrap();
        assert!(!kilitlemeyi_dene(&ikinci).unwrap());
        kilidi_birak(&dosya);
        assert!(kilitlemeyi_dene(&ikinci).unwrap());
        assert_eq!(fs::metadata(&kilit).unwrap().mode() & 0o777, 0o440);
    }

    #[test]
    fn kosul_tutmazsa_ozgun_hata_doner() {
        // İzin dışı hata aynen geçer.
        let d = dizin("tur", 0o2770);
        let kilit = d.0.join(".zee-yazma-kilidi");
        let hata = paylasilan_kilidi_ac(&d.0, &kilit, io::Error::from(io::ErrorKind::NotFound));
        assert_eq!(hata.unwrap_err().kind(), io::ErrorKind::NotFound);
        // Kilit yoksa okuma açılışı yapılamaz; izin hatası korunur.
        let hata = paylasilan_kilidi_ac(&d.0, &kilit, red()).unwrap_err();
        assert_eq!(hata.kind(), io::ErrorKind::PermissionDenied);

        // Setgid olmayan ya da grup yazma/geçiş izni vermeyen dizin.
        for kip in [0o770, 0o2750, 0o2760] {
            let d = dizin("kip", 0o700);
            let kilit = d.0.join(".zee-yazma-kilidi");
            fs::write(&kilit, []).unwrap();
            fs::set_permissions(&d.0, Permissions::from_mode(kip)).unwrap();
            let hata = paylasilan_kilidi_ac(&d.0, &kilit, red()).unwrap_err();
            assert_eq!(hata.kind(), io::ErrorKind::PermissionDenied, "{kip:o}");
        }

        // Sert bağlı kilit ve sembolik bağ kilit sayılmaz.
        let d = dizin("bag", 0o2770);
        let dis = d.0.join("dis");
        fs::write(&dis, b"koru").unwrap();
        let kilit = d.0.join(".zee-yazma-kilidi");
        fs::hard_link(&dis, &kilit).unwrap();
        assert!(paylasilan_kilidi_ac(&d.0, &kilit, red()).is_err());
        fs::remove_file(&kilit).unwrap();
        symlink(&dis, &kilit).unwrap();
        assert!(paylasilan_kilidi_ac(&d.0, &kilit, red()).is_err());
        assert_eq!(fs::read(&dis).unwrap(), b"koru");
    }

    #[test]
    fn grup_kimligi_dizinden_farkli_kilit_reddedilir() {
        let d = dizin("grup", 0o2770);
        let kilit = d.0.join(".zee-yazma-kilidi");
        fs::write(&kilit, []).unwrap();
        let gid = fs::metadata(&d.0).unwrap().gid();
        let baska = if gid == 0 { 1 } else { 0 };
        // Başka gruba devretmek yalnız ayrıcalıklı süreçte olur; root
        // olmayan koşuda bu adım açıkça atlanır (kip denetimleri yukarıda).
        if std::os::unix::fs::chown(&kilit, None, Some(baska)).is_err() {
            eprintln!("K-425: grup devri ayrıcalık ister; gid uyuşmazlığı adımı atlandı");
            return;
        }
        let hata = paylasilan_kilidi_ac(&d.0, &kilit, red()).unwrap_err();
        assert_eq!(hata.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn fifo_ve_dizin_kilit_sayilmaz_ve_acilis_bloklamaz() {
        let d = dizin("fifo", 0o2770);
        let kilit = d.0.join(".zee-yazma-kilidi");
        let c = std::ffi::CString::new(kilit.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: NUL sonlu geçerli yol.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o660) }, 0);
        let mut secenek = fs::OpenOptions::new();
        secenek.create(true).truncate(false).read(true).write(true);
        std::os::unix::fs::OpenOptionsExt::custom_flags(
            &mut secenek,
            libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK,
        );
        let hata = super::kilit_dosyasini_ac(&secenek, &d.0, &kilit).unwrap_err();
        assert_eq!(hata.kind(), io::ErrorKind::InvalidInput);
        assert!(paylasilan_kilidi_ac(&d.0, &kilit, red()).is_err());
        fs::remove_file(&kilit).unwrap();
        fs::create_dir(&kilit).unwrap();
        assert!(super::kilit_dosyasini_ac(&secenek, &d.0, &kilit).is_err());
    }
}
