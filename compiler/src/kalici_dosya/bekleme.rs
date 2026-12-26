//! K-183/ADR-075 ve K-586: süreli, adil dosya kilidi beklemesi.

use super::{adim, platform, DosyaKilidi};
use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Aynı anda çekirdek kuyruğunda bloklanan yardımcı iş parçacığı tavanı.
/// Süresi dolan bekleyen, kilit bırakılana kadar iptal edilemez; tavan,
/// kilidin uzun tutulduğu durumda iş parçacığı birikmesini sınırlar.
const AZAMI_BEKLEYEN: usize = 64;
const YOKLAMA: Duration = Duration::from_millis(5);
static BEKLEYEN: AtomicUsize = AtomicUsize::new(0);

struct BekleyenPayi(&'static AtomicUsize);

impl BekleyenPayi {
    fn al(sayac: &'static AtomicUsize, tavan: usize) -> Option<Self> {
        sayac
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < tavan).then_some(n + 1)
            })
            .ok()
            .map(|_| Self(sayac))
    }
}

impl Drop for BekleyenPayi {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn sure_doldu() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        "zee dosya yazma kilidi 5 saniye içinde alınamadı",
    )
}

impl DosyaKilidi {
    /// K-183/ADR-075: bekleyen yazar 5 ms yoklamaz; çekirdeğin kilit
    /// kuyruğunda bloklanır. Yoklama, kilidi ardışık yeniden alan bir yazarın
    /// diğerini yavaş diskte 5 sn boyunca aç bırakmasına yol açıyordu (CI'da
    /// iki kez). Bloklayan çağrı yardımcı iş parçacığında yapılır ki spec/08'in
    /// 5 sn sınırı korunsun; süre dolarsa geç gelen kilit anında bırakılır.
    /// K-586: tavan doluysa aynı süre sınırıyla yoklanır, yeni parça açılmaz.
    pub(super) fn bekleyerek_al(dosya: File) -> io::Result<Self> {
        let sure = adim::kilit_bekleme();
        let Some(pay) = BekleyenPayi::al(&BEKLEYEN, AZAMI_BEKLEYEN) else {
            return Self::yoklayarak_al(dosya, sure);
        };
        let (gonder, al) = std::sync::mpsc::channel::<io::Result<File>>();
        std::thread::Builder::new()
            .name("zee-kilit-bekleyen".into())
            .spawn(move || {
                let _pay = pay;
                let sonuc = platform::kilitle_bloklayarak(&dosya).map(|()| dosya);
                if let Err(geri) = gonder.send(sonuc) {
                    if let Ok(dosya) = geri.0 {
                        platform::kilidi_birak(&dosya);
                    }
                }
            })?;
        match al.recv_timeout(sure) {
            Ok(Ok(dosya)) => Ok(Self::tutulan(dosya)),
            Ok(Err(hata)) => Err(hata),
            Err(_) => Err(sure_doldu()),
        }
    }

    fn yoklayarak_al(dosya: File, sure: Duration) -> io::Result<Self> {
        let bitis = Instant::now() + sure;
        loop {
            if platform::kilitlemeyi_dene(&dosya)? {
                return Ok(Self::tutulan(dosya));
            }
            let kalan = bitis.saturating_duration_since(Instant::now());
            if kalan.is_zero() {
                return Err(sure_doldu());
            }
            std::thread::sleep(kalan.min(YOKLAMA));
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn bekleyen_payi_tavani_asmaz_ve_birakilinca_geri_doner() {
        static SAYAC: AtomicUsize = AtomicUsize::new(0);
        let ilk = BekleyenPayi::al(&SAYAC, 2).unwrap();
        let _ikinci = BekleyenPayi::al(&SAYAC, 2).unwrap();
        assert!(BekleyenPayi::al(&SAYAC, 2).is_none());
        drop(ilk);
        assert!(BekleyenPayi::al(&SAYAC, 2).is_some());
    }

    #[test]
    fn tavan_doluyken_yoklama_sureyi_ve_kilidi_korur() {
        let klasor = super::super::tests::GeciciKlasor::yeni();
        let hedef = klasor.0.join("veri.txt");
        let tutan = DosyaKilidi::al(&hedef).unwrap();
        let yol = klasor.0.join(super::super::pencere::YAZMA_KILIDI_ADI);
        let ac = || File::options().read(true).write(true).open(&yol).unwrap();
        let hata = DosyaKilidi::yoklayarak_al(ac(), Duration::from_millis(30))
            .err()
            .unwrap();
        assert_eq!(hata.kind(), io::ErrorKind::TimedOut);
        drop(tutan);
        assert!(DosyaKilidi::yoklayarak_al(ac(), Duration::from_secs(1)).is_ok());
    }
}
