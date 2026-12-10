//! K-456: CLI'nin tek stdout yazım yolu. `print!`/`println!` bu dosyadaki
//! makrolarla gölgelenir (alt modül `use super::cikti` ister); okuyanı
//! kapanmış boru (`dil … | head`) Rust panik metni basmaz. Yazılamayan çıktı
//! yığını sessizce çözer (kaynaklar kapanır), `main` çıkış 1 verir. Private
//! CLI adapter.

use std::any::Any;
use std::io::{ErrorKind, Write};

/// Yığın çözülürken taşınan neden; panik değildir, panik kancası koşmaz.
struct CiktiYazilamadi(std::io::Error);

macro_rules! print {
    ($($arg:tt)*) => { cikti::yaz(format_args!($($arg)*)) };
}

macro_rules! println {
    () => { cikti::yaz(format_args!("\n")) };
    ($($arg:tt)*) => { cikti::yaz(format_args!("{}\n", format_args!($($arg)*))) };
}

pub(super) fn yaz(metin: std::fmt::Arguments<'_>) {
    if let Err(hata) = std::io::stdout().lock().write_fmt(metin) {
        std::panic::resume_unwind(Box::new(CiktiYazilamadi(hata)));
    }
}

/// İş parçacığının bitiş nedeni için stderr iletisi. Kapanmış boruda ileti
/// yoktur: okuyan taraf yeterince okumuştur.
pub(super) fn durma_iletisi(neden: &(dyn Any + Send)) -> Option<String> {
    match neden.downcast_ref::<CiktiYazilamadi>() {
        Some(CiktiYazilamadi(hata)) if hata.kind() == ErrorKind::BrokenPipe => None,
        Some(CiktiYazilamadi(hata)) => Some(format!("Çıktı yazılamadı: {hata}")),
        None => Some("dil çalışma iş parçacığı beklenmedik biçimde durdu.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yalniz_kapanmis_boru_iletisizdir() {
        let neden = |tur: ErrorKind| CiktiYazilamadi(tur.into());
        assert_eq!(durma_iletisi(&neden(ErrorKind::BrokenPipe)), None);
        let dolu = durma_iletisi(&neden(ErrorKind::StorageFull)).expect("ileti");
        assert!(dolu.starts_with("Çıktı yazılamadı: "), "{dolu}");
        let panik = durma_iletisi(&"başka neden").expect("ileti");
        assert!(panik.contains("beklenmedik"), "{panik}");
    }
}
