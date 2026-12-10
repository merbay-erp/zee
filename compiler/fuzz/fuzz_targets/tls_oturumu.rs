#![no_main]

use libfuzzer_sys::fuzz_target;

// Üretim adaptörünün kendisi: `dil` ikilisinin private modülü kaynaktan alınır.
#[allow(dead_code)]
#[path = "../../src/cli/ag_tls.rs"]
mod ag_tls;
#[path = "../../tests/ortak/tls_oturumu_kahini.rs"]
mod tls_oturumu_kahini;

fuzz_target!(|baytlar: &[u8]| {
    // K-435: düşman uç ve aradaki saldırgan; el sıkışma sahte kimlikle
    // tamamlanamaz, teslim edilen düz metin gönderilenin öneki olmak zorunda.
    let _ = tls_oturumu_kahini::denetle(baytlar);
});
