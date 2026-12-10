//! K-390 DNS kapısı (RFC-0044); trait yöntemini aynı politika ile açar.
macro_rules! yontemler {
    () => {
        fn dns_sorgula(
            &mut self,
            ad: &str,
            tur: crate::dns_teli::KayitTuru,
            ms: i64,
        ) -> crate::dns_teli::DnsSonucu {
            use crate::dns_teli::{DnsHataTuru, DnsHatasi};
            self.gerektir(Yetkinlik::Dns)
                .map_err(|m| DnsHatasi::yeni(DnsHataTuru::Ag, m))?;
            self.ic.dns_sorgula(ad, tur, ms)
        }
    };
}
pub(super) use yontemler;
