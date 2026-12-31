use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// RFC-0047 E/F (ADR-182 dilim C): gerçek worker'da DAV istemci rotası.
/// `--web-proxy` profilinde DAV ayrı `dav_kökeni` origin'indedir; Basic +
/// uygulama parolası credential dosyasındaki HMAC anahtarıyla doğrulanır.
#[cfg(unix)]
pub fn dav_ham_istek(kapi: u16, host: &str, istek: &str) -> (String, Vec<u8>) {
    let adres = SocketAddr::from(([127, 0, 0, 1], kapi));
    let mut akis = TcpStream::connect_timeout(&adres, Duration::from_secs(5)).expect("bağlantı");
    akis.set_read_timeout(Some(Duration::from_secs(30)))
        .expect("okuma süresi");
    let (istek, govde) = istek.split_once("<GÖVDE>").unwrap_or((istek, ""));
    let (satir, ek) = istek.split_once('\n').unwrap_or((istek, ""));
    write!(
        akis,
        "{satir} HTTP/1.1\r\nHost: {host}\r\nForwarded: for=203.0.113.9;proto=https;host={host}\r\n{ek}Content-Length: {}\r\nConnection: close\r\n\r\n{govde}",
        govde.len()
    )
    .expect("istek");
    let mut ham = Vec::new();
    akis.read_to_end(&mut ham).expect("yanıt");
    let son = ham
        .windows(4)
        .position(|p| p == b"\r\n\r\n")
        .expect("başlık sonu")
        + 4;
    (
        String::from_utf8(ham[..son].to_vec()).expect("başlık"),
        ham[son..].to_vec(),
    )
}
