//! spec/17 değer semantiği: düz değişkenden sözlük değeri ve üyelik okuması
//! kabın tamamını KOPYALAMAZ; yalnız bulunan öğe kopyalanır.
//!
//! Zamanlama yerine deterministik kanıt (liste_sira_bellek_testi gibi): bu
//! test ikilisinin global ayırıcısı ayrılan baytları sayar. Aynı programın 1
//! ve 1001 okumalı iki hâli arasındaki fark, okuma başına kap boyundan
//! bağımsız küçük bir sabit olmalıdır. Kap kopyası okuma başına ≥ n × girdi
//! boyu ayırırdı; okuma başına sabit (async çerçeve, döngü yuvası) birkaç KiB
//! olduğundan eşik kap kopyasının onda biridir. Dosyada tek test vardır;
//! başka iş parçacığı sayacı kirletmez.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct SayanAyirici;

static AYRILAN: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every method forwards to `System` with unchanged arguments, so the allocator
// contract holds exactly as it does for `System`; the counter is a relaxed atomic add.
unsafe impl GlobalAlloc for SayanAyirici {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        AYRILAN.fetch_add(layout.size(), Ordering::Relaxed);
        // SAFETY: forwards the caller's layout unchanged to the system allocator; the GlobalAlloc
        // contract is the caller's.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: pointer and layout come from this allocator's own alloc/realloc, as GlobalAlloc
        // requires of the caller.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, yeni: usize) -> *mut u8 {
        AYRILAN.fetch_add(yeni, Ordering::Relaxed);
        // SAFETY: pointer, layout and new size are forwarded unchanged; the GlobalAlloc contract
        // is the caller's.
        unsafe { System.realloc(ptr, layout, yeni) }
    }
}

#[global_allocator]
static AYIRICI: SayanAyirici = SayanAyirici;

const N: usize = 5_000;

fn program(okuma_satiri: &str, okuma: usize) -> String {
    format!(
        "tablo boş sözlük olsun\nsayılar boş liste olsun\n1 den {N} e kadar her i için\n    \
         anahtar \"k\" ile i olsun\n    tablonun anahtar değeri i olsun\n    sayılara i ekle\n\
         toplam 0 olsun\n1 den {okuma:05} e kadar her j için\n    {okuma_satiri}\ntoplam yaz\n"
    )
}

fn ayrilan_bayt(kaynak: &str) -> usize {
    let program = dil::kaynagi_derle(kaynak).expect("derlenmeli");
    let mut io = dil::yorumlayici::ToplayanIo::yeni(Vec::new());
    let once = AYRILAN.load(Ordering::Relaxed);
    dil::yorumlayici::calistir_io_kodla(&program, &mut io).expect("çalışmalı");
    let sonra = AYRILAN.load(Ordering::Relaxed);
    assert_eq!(io.cikti.len(), 1);
    sonra - once
}

#[test]
fn degiskenden_sozluk_okumasi_kap_boyundan_bagimsiz_bellek_ayirir() {
    let girdi = std::mem::size_of::<(String, dil::yorumlayici::Deger)>();
    let oge = std::mem::size_of::<dil::yorumlayici::Deger>();
    for (okuma_satiri, kap_kopyasi) in [
        ("toplamı tablonun \"k1\" değeriyle artır", N * girdi),
        ("tabloda \"k1\" varsa\n        toplamı 1 artır", N * girdi),
        ("sayılarda 1 varsa\n        toplamı 1 artır", N * oge),
    ] {
        let tek = ayrilan_bayt(&program(okuma_satiri, 1));
        let bin = ayrilan_bayt(&program(okuma_satiri, 1001));
        let okuma_basina = bin.saturating_sub(tek) / 1000;
        assert!(
            okuma_basina * 10 < kap_kopyasi,
            "{okuma_satiri}: okuma başına {okuma_basina} bayt; kap kopyası {kap_kopyasi} bayt olurdu"
        );
    }
}
