# K-479 — Önceki sürüm, PostgreSQL ve hizmet kesintileri

14 Aralık 2026'da [ürünleşme planının](urunlesme-plani.md) P05, P31 ve P34
maddeleri için yerel sınamalar yapıldı. Kaynak, ayrı ve temiz bir klondaki
`7e5da7ba19200bb231de23cb75dca522db0c7485` idi. Ortam macOS 26.6.2 arm64,
Rust 1.93.1, Cargo dev profili, `CARGO_INCREMENTAL=0` ve
`CARGO_PROFILE_DEV_DEBUG=0` kullandı. `dil sürüm --json` çıktısı
`1.0.0-dev`, `development`, `dirty=false` ve aynı tam SHA'yı bildirdi.
İkilinin SHA-256 değeri
`f9203fcb00f2df8f3d306003972fdb0822f812f155e0d986567d8219411a02fd`.
Bu ikili yerel test derlemesidir. Kararlı sürümün imzalı paketi, uzak CI ve
gerçek ürün kurulumları ayrı kanıt gerektirir.

## P05 — İki gerçek derleyiciyle geçiş

15 Aralık'taki [K-493 deneyi](urunlesme-p08-kabul-20261019.md) iki imzalı
aday arasında kalıcı veri ve PostgreSQL yedeğinden geri dönüşü ayrıca
sınadı. Aşağıdaki sayılar önceki kaynak uyumluluğu deneyine aittir.

`v0.7.0` etiketi ayrı temiz klonda
`d08a947713ddc38d2163360c17d07fbffcb1213d` kaynağına çözüldü.
Aynı araç zinciriyle çevrimdışı, kilitli derlenen eski `dil` ikilisinin
SHA-256 değeri
`aa80d9dda3538e19af0b454ecfbc9a925ab4740354074e044b7b038eb3ed3ac2`.
[Önceki sürüm manifestindeki](../compiler/tests/fixtures/onceki-kucuk-surum-v07/manifest.json)
33 dosyanın Git nesne kimliği ve baytları eski klondaki `golden/` ile
eşleşti. İki ikiliye aynı eski dosyalar verildi.

| Deneme | Sonuç |
| --- | --- |
| Değişmemiş 33 kaynakta `denetle` | Eski ikili 33'ünü, yeni ikili 30'unu kabul etti. |
| `24-http-istemcisi.dil`, `27-zaman-asimi.dil` | İkisi de T054 ve çıkış 1 verdi. `denetle --izin ağ` ile ikisi de 0 döndü. Ağ çağrısı yürütülmedi. |
| `31-birimler.dil` | T039 ve çıkış 1 verdi. Geçici kopyada yalnız `hesap_araclari.dil` parametre ve dönüş türleri [K-086'ya](../spec/10-disari-acik-islem-sozlesmesi.md) göre açık yazılınca denetleme geçti, çalışma çıktısı eskisiyle eşleşti. |
| 15 saf program | İki ikilinin çıkışı ve birleştirilmiş çıktı baytları aynıydı. SHA-256 değerleri manifestle eşleşti. |
| `sürüm --ayar-semasi` | Eski ikili çıkış 0 ile düz metin, yeni ikili `zee-config-capability-1` JSON verdi. |

[K-279 koşucusu](../scripts/tests/onceki-kucuk-surum-test.py) iki izinli
tekrarın sonucunu ilk çıkış kodunun üzerine yazıyordu. Bu yüzden eski
makbuzdaki sıfırları saymak 32 kabul gösteriyordu. K-479 sonrasında
`exit` ilk sonucu, `migration_exit` izinli tekrarın sonucunu tutar.
[Cargo testi](../compiler/tests/onceki_kucuk_surum_testi.rs) değişen üç
dosyanın adını ve iki sonucu ayrı ayrı zorunlu kılar. Düzeltilen koşucu
yukarıdaki temiz ikiliyle 49 alt denetimi geçti. İki izinli tekrar ve
kimlik sorguları dahil toplam 54 komut yürütüldü. Ayrı beş bozuk girdi
denemesi derleyici başlatılmadan reddedildi.

Uyumluluk 6/6, komut satırı ayarları 13/13 ve desteklenen Rust API'si
3/3 geçti. Seçicinin imzalı yerel denemesinde 25/25 sentetik vaka geçti.
[Eski sürüme otomatik dönüş sınırı](onceki-kucuk-surum-korpusu.md) sürer.
Özel projelerin tümü ve gerçek yayın kanalı için eşdeğerlik ileri sürülmez.

## P31 — Geçici PostgreSQL kümeleri

[PostgreSQL TLS koşucusu](../scripts/postgresql-tls-ci.py) ve
[göç koşucusu](../scripts/postgresql-goc-ci.py) PostgreSQL 16.15
ile yalnız geri döngü adresinde kendi geçici kümelerini açıp kapattı.
Her iki raporda aynı tam kaynak SHA'sı, `source_clean=true` ve çıkış 0 var.

- Normal PostgreSQL testleri 9/9, TLS koşucusunun model denemeleri 15/15 geçti.
- Gerçek TLS denemeleri 12/12 geçti. Doğru CA ve sunucu adıyla TLS 1.2
  kabul edildi. Yanlış CA ve ad reddedildi. Bağımsız denetim istemcisi
  TLS 1.1 sunucusuna bağlanıp sertifikayı doğruladı, Zee bağlantıyı reddetti.
- Aynı 12 deneme içinde NULL ve metin dışı sonuçlar, kaynak sınırları,
  JSON boş değerleri, aynı PostgreSQL oturumunda commit ve rollback sonrası
  kiracı bağlamı temizliği, 40P01 ve 40001 çakışmaları, son tarih iptali
  ve havuz sağlığı sınandı.
- Göç denemesi 1/1 geçti. Durum, kuru çalışma, sağlama toplamı, rol ve
  atomik uygulama aynı senaryoda sınandı.
- Süreli hazırlık grubunda üç Cargo testi geçti. Gerçek PostgreSQL ile
  çalışan test 15 alt vakada küme, izleyici ve worker kapanışlarını doğruladı.

Gerçek sağlayıcı sertifika rotasyonu, üretim verisi, ürünün satır düzeyi
erişim kuralları ve sonucu belirsiz bir COMMIT için güvence çıkarılamaz.

## P34 — Worker kaybı ve DNS beklerken iptal

[Hizmet kesintisi kampanyasında](service-fault-wave.md) iki gerçek worker
ile iki deneme geçti. Bir worker kaybında diğeri temizlendi, ilgisiz
kontrol süreci etkilenmedi. İkinci denemede sağlıklı iki worker varken
eski hazır kaydı reddedildi. Kayıt içeriği ve değişiklik zamanı korundu.
Supervisor'ın 25, hazırlık grubunun 10 alt vakası ve SIGTERM sırasında
mevcut web işinin bitiş testi geçti. DNS süreç grubu 9/9, DNS sözleşmesi
11/11 geçti.

K-479 ile eklenen [iki DNS sınaması](../scripts/tests/service-fault-dns-test.py)
ayrıca yukarıdaki temiz ikiliyle geçti. Her vakada gerçek `dil` süreci
`ornek.test` için MX sorgusunu yerel test çözücüsüne gönderdi. İlkinde
UDP yanıtı beklenirken, ikincisinde kesik UDP yanıtından sonra aynı
sorgu TCP üzerinden bütünüyle alındığında sınama süreci kendine SIGTERM
gönderdi. [Hazırlık yardımcısı](../scripts/db-hazirlik.py) iptal bildirip
kendi çocuğunu durdurdu, çıkışını topladı ve iki çıktı borusunu kapattı.
Sorgu göndermeden çıkan bir programla yapılan olumsuz denemede iki test de
beklendiği gibi başarısız oldu.

Bu iki vaka [normal Cargo testinin](../compiler/tests/service_fault_testi.rs)
içinde zorunludur. Önceki worker raporuna DNS sonucu eklenmedi. Kanıt,
Zee DNS istemcisi beklerken dış sürecin iptalini kapsar. Sistem
`getaddrinfo` çağrısının süreç içinde iptali, canlı sağlayıcılar ve genel
hata matrisi açık kalır. P33 ve P30'un diğer bağımlılıkları ayrıca izlenir.

## Yeniden çalıştırma

Depo kökünden, temiz bir Unix klonunda ve yalnız sınama için ayrılmış
PostgreSQL 16.15 araç diziniyle çalıştırılır. `PG_BIN` dizini
`initdb`, `pg_ctl`, `postgres` ve `psql` içermelidir. `OUT` depo
dışında yeni bir dizin olmalıdır.

```bash
set -eu
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export ZEE_NATIVE_WAVE_SHA="$(git rev-parse HEAD)"
mkdir -m 700 "$OUT"
(
  cd compiler
  cargo test --locked --test onceki_kucuk_surum_testi --test uyumluluk_testi \
    --test cli_ayar_testi --test public_api_testi --test derleyici_secici_testi \
    --test postgresql_testi --test postgresql_tls_kapisi_testi \
    --test service_fault_testi --test worker_supervisor_testi --test web_drain_testi \
    --test dns_surec_testi --test dns_testi -- --test-threads=1
)
python3 -I -B scripts/postgresql-tls-ci.py --engine local --postgres-bin-dir "$PG_BIN"
python3 -I -B scripts/postgresql-goc-ci.py --engine local --postgres-bin-dir "$PG_BIN"
cd compiler
export ZEE_K274_CLEAN_DIL="$PWD/target/debug/dil" ZEE_K274_PG_BIN="$PG_BIN"
cargo test --locked --test sureli_hazirlik_testi -- --include-ignored --test-threads=1
export ZEE_NATIVE_WAVE_BINARY_SHA256="$(shasum -a 256 "$ZEE_K274_CLEAN_DIL" | awk '{print $1}')"
export ZEE_SERVICE_FAULT_OUT="$OUT/service"
cargo test --locked --test service_fault_testi service_fault_native -- --ignored --exact
```

Bu komutlar mevcut ikiliyle kayıtlı korpusu yeniden sınar. Doğrudan
iki derleyicili karşılaştırma ayrıca temiz `v0.7.0` klonunda
`cd compiler && cargo build --locked --bin dil` gerektirir. Eski
`golden/` dosyalarında iki ikilinin `denetle` sonucu karşılaştırılır.
Yalnız manifestteki 15 saf dosya ve belirtilen birim geçişi çalıştırılır.
