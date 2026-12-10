#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../tests/ortak/postgresql_teli_kahini.rs"]
mod postgresql_teli_kahini;

fuzz_target!(|baytlar: &[u8]| {
    // K-435: düşman PostgreSQL sunucusu; yamalı çerçeve okuyucusu referansla,
    // sürücü oturumu bellekte yürütülür (panik ve asılı kalma yok).
    let _ = postgresql_teli_kahini::denetle(baytlar);
});
