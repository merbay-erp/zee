//! K-376: devralınmış UDP soketinde her yük ayrı bir görevdir.
//! Görev yalnız aynı soketten, tek kez, asıl gönderene yanıt verebilir.
use super::*;
use dil::ag_satiri::{datagram_yanit_siniri, DATAGRAM_UST};
use dil::kaynak_sinirlari::adres_kumesi;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;

/// Yük görevle taşınır. Görev sona erince adres de bırakılır.
pub(super) struct Yanit {
    soket: Arc<UdpSocket>,
    es: SocketAddr,
    kalan: Option<usize>,
}

impl Reaktor {
    pub(super) fn kabul_siniri_dolu(&self, uzak: IpAddr) -> bool {
        let acik = self.baglantilar.values().filter(|b| !b.giden_mi).count()
            + self.kapananlar.len()
            + self.datagramlar.len();
        // K-586: IPv6 istemcisi adres değil /64 kümesi olarak sayılır.
        let kume = adres_kumesi(uzak);
        let ayni = self
            .baglantilar
            .values()
            .filter(|b| adres_kumesi(b.uzak) == kume)
            .count()
            + self
                .datagramlar
                .values()
                .filter(|d| adres_kumesi(d.es.ip()) == kume)
                .count();
        acik >= self.ayar.sinir || ayni >= self.ayar.uzak_adres_siniri
    }

    pub(super) fn datagram_al(&mut self, sira: usize, olaylar: &mut Vec<BaglantiOlayi>) {
        let (ad, Dinleyici::Udp(soket)) = &self.dinleyiciler[sira] else {
            return;
        };
        let Ok(yerel) = soket.local_addr() else {
            return;
        };
        let sinir = self.ayar.satir_siniri.min(DATAGRAM_UST);
        // Fazladan tek bayt, sınırda tam paketi kesilmiş olandan ayırır.
        // Bir uyanışta dinleyici başına yalnız bir datagram al.
        let mut yuk = vec![0; sinir + 1];
        let Ok((n, es)) = soket.recv_from(&mut yuk) else {
            return;
        };
        let Some(kalan) = datagram_yanit_siniri(es, n, sinir) else {
            return;
        };
        if self.kabul_siniri_dolu(es.ip()) {
            return;
        }
        yuk.truncate(n);
        let kimlik = self.sonraki;
        self.sonraki += 1;
        self.datagramlar.insert(
            kimlik,
            Yanit {
                soket: Arc::clone(soket),
                es,
                kalan: Some(kalan),
            },
        );
        olaylar.push(BaglantiOlayi::Datagram(
            YeniBaglanti {
                kimlik,
                dinleyici: ad.clone(),
                uzak_adres: uzak_yazimi(es.ip()),
                uzak_kapi: es.port(),
                yerel_kapi: yerel.port(),
                tls: false,
            },
            yuk,
        ));
    }

    pub(super) fn datagram_islemi(
        &mut self,
        kimlik: u64,
        islem: &BaglantiIslemi,
    ) -> BaglantiSonucu {
        if matches!(islem, BaglantiIslemi::Kapat) {
            self.datagramlar.remove(&kimlik);
            return BaglantiSonucu::Tamam(0);
        }
        let Some(yanit) = self.datagramlar.get_mut(&kimlik) else {
            return BaglantiSonucu::hata("kapandı", "datagram bulunamadı");
        };
        let yuk = match islem.datagram_yaniti(&mut yanit.kalan) {
            Ok(yuk) => yuk,
            Err(hata) => return hata,
        };
        // Kısmi gönderim veya engellenme ikinci bir paket üretemez.
        match yanit.soket.send_to(yuk, yanit.es) {
            Ok(n) if n == yuk.len() => BaglantiSonucu::Tamam(n as i64),
            _ => BaglantiSonucu::hata("yazılamadı", "UDP yanıtı tek pakette gönderilemedi"),
        }
    }
}
