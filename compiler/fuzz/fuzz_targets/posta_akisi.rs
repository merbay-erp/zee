#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../tests/ortak/posta_akisi_kahini.rs"]
mod posta_akisi_kahini;

fuzz_target!(|baytlar: &[u8]| {
    // K-435: SMTP/IMAP satır, DATA nokta bloğu ve literal akışı; parça sınırı
    // sonucu değiştiremez, referans okuyucudan ayrılık paniktir.
    posta_akisi_kahini::denetle(baytlar);
});
