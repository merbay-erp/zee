//! K-586: adres başına sınırlarda tek istemci sayılan adres kümesi.

use std::net::{IpAddr, Ipv6Addr};

/// IPv4 adresi kendisidir. IPv4 eşlemeli IPv6 adresi IPv4 karşılığıdır.
/// Öteki IPv6 adresleri /64 ön ekiyle temsil edilir: tek abone olağan
/// olarak bütün /64'ü alır ve her bağlantıda yeni adres kullanabilir.
pub fn adres_kumesi(adres: IpAddr) -> IpAddr {
    match adres.to_canonical() {
        IpAddr::V6(v6) => {
            let ust = u128::from(v6) & !u128::from(u64::MAX);
            IpAddr::V6(Ipv6Addr::from(ust))
        }
        v4 => v4,
    }
}

/// Metin adres için aynı küme; IP olmayan kimlik olduğu gibi döner.
pub fn metin_adres_kumesi(adres: &str) -> String {
    adres.parse::<IpAddr>().map_or_else(
        |_| adres.to_string(),
        |adres| adres_kumesi(adres).to_string(),
    )
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ipv6_64_tek_kume_ipv4_tek_adres_sayilir() {
        let k = metin_adres_kumesi;
        assert_eq!(k("2001:db8:1:2::1"), k("2001:db8:1:2:ffff:1:2:3"));
        assert_ne!(k("2001:db8:1:2::1"), k("2001:db8:1:3::1"));
        assert_ne!(k("203.0.113.1"), k("203.0.113.2"));
        assert_eq!(k("::ffff:203.0.113.1"), k("203.0.113.1"));
        assert_eq!(k("bilinmeyen"), "bilinmeyen");
    }
}
