# P36 — Üç platformdaki ortam testleri, 14 Aralık 2026

**37 vaka geçti, 0 başarısız, 0 eksik.** macOS'taki tam faz koşusunun
atladığı 37 test, ihtiyaç duydukları ortamlarda ayrı ayrı doğrulandı. Buradaki sayımın birimi
Cargo hedefi ve tam libtest adıdır. Bir testin alt adımları, tekrarları
ve çalıştırdığı hizmet sayıya eklenmez.

| Ortam | Vaka | Kapsam |
|---|---:|---|
| macOS 26.6.2 arm64 | 27 | 12 PostgreSQL/TLS, 1 göç, 2 PDF, 1 LSP, 2 metrik ve havuz, 9 diğer süreç ve hizmet testi |
| Linux 6.8.0-155-generic aarch64 | 4 | İşçi kapanışı, aygıtlar arası dosya taşıma, dispatcher ve HTTP hizmeti |
| Windows 11, 10.0.26200.9445, NTFS | 6 | Üç kalıcı dosya birim testi ve üç gerçek süreç regresyonu |

## Kaynak ve kanıt

Üç temiz kopyada kaynak `5f60c9b6890777cabc6ca00ebaf9cc977c49a1ce`, Git ağacı
`f7b45bdbcea78bcbdcf15800aa4942f2543ac4b3` ve Rust 1.93.1 kullanıldı. [Vaka listesi](p36-ignored-20261214.tsv)
her hedefi, seçiciyi, ortamı ve özet türünü gösterir. macOS'ta
`cargo test --locked --no-run --message-format=json` çıktısındaki test
ikilileri `--ignored --list --format terse` ile tarandı. Sıralı
`hedef<TAB>test<LF>` listesinin SHA-256 değeri
`b9c971ec91ed5d0fd503e82b27250b23f59a42338c21fe35e250cd5a587459d5`. Üç sonuç kümesinin bu listeyle birebir eşitliği
ve her vakanın bir kez sayıldığı denetlendi.

| Ortam | `dil` SHA-256 | Derleme |
|---|---|---|
| macOS | `e57b53b182bca75bb215fd72fa750b060551e171f95d6895d5cfb4358f3845c4` | release |
| Linux | `4cc40080416c3d479acef5f19d86de0f1ff2926b77b55e86140828686d3d1b81` | test, hata ayıklama simgeleri kapalı |
| Windows | `6b58e04def94fa77c09b751392c0bcab59fce882f6b9c03dd1163e65748d29fa` | test, x86_64-pc-windows-gnu, hata ayıklama simgeleri kapalı |

`gunluk` satırları libtest çıktısını içeren yerel koşu günlüğünün
SHA-256 değerini taşır. Birlikte çalışan PostgreSQL vakaları aynı
günlüğü paylaşır. Havuz testi, metrik testi içinden başlatılan ayrı
libtest sürecinde geçti. Windows'ta sonuçlar konuk ekranında okundu.
`paket` satırlarında konuğa aktarılan arşivin özeti vardır. Bu değer
Windows'ta kalan günlüklerin bütünlüğü hakkında bilgi vermez.

| Ek kanıt | SHA-256 |
|---|---|
| macOS sonuç denetimi | `82996e208a9dc799ed3e3cf34b71248c29bbe9586d713ef571b488ad14892d28` |
| Linux sonuç özeti | `87000fb185dc76f74ba095987eb34d9f8a98fa84ea1cb1cf4f2650cb187b6175` |
| Dispatcher kabul kaydı | `b7d15e5a109cfd19692a6b3e26e5b2bba5ddf362234d2a7f852c605c9ef91a19` |
| HTTP kabul kaydı | `1e82c766bb06679f8d7ad657aef561098619367914786893b8e32bde81c71de9` |
| Windows test arşivi | `cf2b89c4dce4fce1bb49aec9353b3cdc5e6f031ea82cd5b1863ae850c5cf1dbe` |

## Tekrar koşma

Cargo komutlarını her işletim sistemi için ayrı ve temiz kopyanın
`compiler/` dizininde çalıştırın. PostgreSQL verisi için geçici dizinler
kullanın. Araç dizini, sunucu ile istemciyi birlikte içermelidir.

1. macOS'ta `cargo build --locked --release --bin dil` ile başlayın.
   PostgreSQL 16.15'i geçici kümeler için hazırlayın.
   [TLS](../scripts/postgresql-tls-ci.py) ve
   [göç](../scripts/postgresql-goc-ci.py) koşucularına
   `--engine local --postgres-bin-dir <dizin>` verin. Kampanyada iki
   betiğin Cargo test çağrılarına da `--release` eklendi.
   Kalan hedefler `cargo test --locked --release --test <hedef> <test> -- --exact --ignored --nocapture`
   ile çalışır. Testlerin istediği mutlak çıktı yollarını ve
   PostgreSQL araç yolunu her çalıştırmada ayrı sağlayın.
   PDF ortamı Python 3.13.3, ReportLab 4.4.9, pypdf 6.10.0 ve Pillow
   12.3.0 kullandı. [PDF örneği](../golden/pdf-plugin/ana.dil) makbuzu
   standart girdiden okur. Önceki T054 reddi K-281 değişikliğiyle giderildi.
2. Linux'ta temiz bir kullanıcı oturumunda systemd, yerel PostgreSQL
   16.15 ve ayrı bir `/dev/shm` gerekir. İki regresyonu
   `cargo test --locked --test semantic_regresyon_korpusu_testi -- --exact <test> --nocapture`
   ile çalıştırın. Bu ikisi Linux'ta varsayılan olarak etkindir.
   İki hizmet testi için ayrıca `--ignored` kullanın.
   `ZEE_SERVICE_NATIVE_SHA`, `ZEE_SERVICE_NATIVE_BINARY_SHA256` ve
   `ZEE_SERVICE_NATIVE_PG_BIN` ile kaynağı, ikiliyi ve araç yolunu
   sabitleyin. Dispatcher ve HTTP için ayrı, yeni çıktı yolları verin.
3. Windows için `cargo-zigbuild test --no-run --target x86_64-pc-windows-gnu --locked --lib --test semantic_regresyon_korpusu_testi`
   ile iki test ikilisini ve CLI'ı üretin. Kaynak yollarını ve
   regresyon girdilerini erişilebilir tutun. NTFS üzerinde paket
   özetini doğruladıktan sonra her seçiciyi ilgili test ikilisinde
   `--exact <test> --nocapture` ile çalıştırın. Altı ayrı süreçte de
   1 başarı, 0 hata, 0 atlama ve çıkış 0 arandı.

### Ortam değişkenleri

Her çıktı yolu, yalnız koşucunun eriştiği bir üst dizinin altında henüz
oluşturulmamış mutlak bir yol olmalıdır. PostgreSQL sütunu 16.15
araçlarının bulunduğu dizini gösterir.

| Hedef | PostgreSQL araç yolu | Çıktı yolu |
|---|---|---|
| `job_dispatcher_testi` | `ZEE_JOB_DISPATCHER_PG_BIN` | `ZEE_JOB_DISPATCHER_NATIVE_OUT` |
| `modul_sql_testi` | `ZEE_MODULE_POSTGRES_BIN_DIR` | `ZEE_MODULE_SQL_NATIVE_OUT` |
| `native_effect_consumer_testi` | `ZEE_EFFECT_PG_BIN` | `ZEE_EFFECT_NATIVE_OUT` |
| `native_metrik_host_testi` | `ZEE_NATIVE_METRIK_PG_BIN` | `ZEE_NATIVE_METRIK_OUT` |
| `owned_web_kit_testi` | `ZEE_OWNED_WEB_KIT_PG_BIN` | — |
| `starter_content_testi` | `ZEE_STARTER_POSTGRES_BIN_DIR` | `ZEE_STARTER_NATIVE_OUT` |
| `sureli_hazirlik_testi` | `ZEE_K274_PG_BIN` | — |
| `web_test_koprusu_testi` | `ZEE_WEB_TEST_PG_BIN` | — |
| `service_fault_testi` | — | `ZEE_SERVICE_FAULT_OUT` |
| `mixed_revision_testi` | — | `ZEE_MIXED_REVISION_OUT` |
| `dispatcher_service_testi` | `ZEE_SERVICE_NATIVE_PG_BIN` | `ZEE_DISPATCH_SERVICE_NATIVE_OUT` |
| `http_service_testi` | `ZEE_SERVICE_NATIVE_PG_BIN` | `ZEE_HTTP_SERVICE_NATIVE_OUT` |

PDF ikilisi `ZEE_PDF_BACKEND_PYTHON`, web test köprüsü
`ZEE_WEB_TEST_PYTHON`, süreli hazırlık `ZEE_K274_CLEAN_DIL` ile
seçilen çalıştırılabilir dosyayı kullanır. `service_fault_testi` ve
`mixed_revision_testi` için `ZEE_NATIVE_WAVE_SHA` ile
`ZEE_NATIVE_WAVE_BINARY_SHA256` kaynak kimliği ve ikili özetiyle
eşleşmelidir. Metrik testi içindeki havuz vakasını ikinci kez saymayın.

## Linux'ta yeniden başlatmanın kanıtı

`9c3aa71f` üzerinde systemd 255.4 yardımcı süreçlere sinyal gönderirken
ilk deneme ve dört tekrarda EINVAL döndürdü. Bu denemeler ve ayrı tanı
çalışmaları yukarıdaki sayıya katılmadı. [K-283 koşucusu](http-service.md)
bu sürümde yalnız sahipli ana süreci sonlandırdı. Eski cgroup boşaldı,
`InvocationID` değişti ve `NRestarts` 0'dan 1'e çıktı. Yeni hazırlık
kaydından sonra iki işçi de HTTP 200 döndürdü. HTTP'nin yedi ve
dispatcher'ın dört iç adımı tamamlandı. İki geçici PostgreSQL kümesi
normal kapandı ve test birimleri kaldırıldı.

## Kapsam

[19 Kasım kaydı](p36-ignored-kampanyasi-20261119.md) kendi kaynağında
kalır. Bu kampanya seçilen kaynakta P36'nın yerel ortam testi eksiğini
kapatır. Uzak CI, bağımsız fiziksel cihaz, gerçek ürün kullanımı, sürüm
adayı fuzz ve Miri sonuçları ayrıca değerlendirilir. [Bellek ölçümünün](soak.md)
ayrı bir kaynak kimliği vardır.
