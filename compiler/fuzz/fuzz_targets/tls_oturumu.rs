#![no_main]

use libfuzzer_sys::fuzz_target;

// Üretim adaptörünün kendisi: `dil` ikilisinin private modülü kaynaktan alınır.
#[allow(dead_code)]
#[path = "../../src/cli/ag_tls.rs"]
mod ag_tls;
#[path = "../../tests/ortak/tls_oturumu_kahini.rs"]
mod tls_oturumu_kahini;

extern "C" {
    fn signal(sinyal: i32, davranis: usize) -> usize;
}

/// Rust `main`i SIGPIPE'ı yok sayar, libFuzzer'ınki saymaz. `dil` ikilisiyle aynı
/// davranış kurulmazsa kopan sokete yazmak hata yerine süreci öldürür.
fn sigpipe_yok_say() {
    const SIGPIPE: i32 = 13;
    const SIG_IGN: usize = 1;
    // SAFETY: Linux ve macOS'ta sabit değerler; libFuzzer tek iş parçacığıyla başlatır.
    unsafe { signal(SIGPIPE, SIG_IGN) };
}

fuzz_target!(init: sigpipe_yok_say(), |baytlar: &[u8]| {
    // K-435: düşman uç ve aradaki saldırgan; el sıkışma sahte kimlikle
    // tamamlanamaz, teslim edilen düz metin gönderilenin öneki olmak zorunda.
    let _ = tls_oturumu_kahini::denetle(baytlar);
});
