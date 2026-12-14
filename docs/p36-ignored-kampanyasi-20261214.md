# P36 — Üç platformdaki ortam testleri, 14 Aralık 2026

## K-487 · 51266b8a üzerinde 37/37

**37 ortam testinin tamamı aynı kaynakta geçti.**
`51266b8ab5efe96433e848f2650e9f4d506c3a23` kaynağında
(ağaç `7c58a2f8aae440165eb5074d79e404518747676f`) macOS'taki 22 fazda
1.871 test geçti, 0 test başarısız oldu ve 37 test atlandı.
Atlanan hedef ve tam libtest adları ilk kampanyadaki 37 seçiciyle
birebir eşleşti. [Vaka listesinin](p36-ignored-20261214.tsv) son 37 satırı
bu kaynağa aittir. Her hedef ve test çifti bir kez sayılır.

| Ortam | Sonuç | Kanıt |
|---|---:|---|
| macOS 26.6.2 arm64 | 27/27 | Temiz `release` derlemesi. Metrik testinin ayrı başlattığı havuz testi dahil. |
| Linux 6.8.0-155-generic aarch64 | 4/4 | İlk koşuda iki regresyon, dispatcher ve HTTP geçti. Dispatcher 4/4, HTTP 7/7 alt adımı tamamladı. |
| [Windows CI](https://github.com/merbay-erp/zee/actions/runs/49377414362/job/151966495235) | 6/6 | Üç kalıcı dosya testi ve üç süreç regresyonu faz matrisinden sonra tam adlarıyla tekrar çalıştı. |

Linux'ta yeniden başlatma sırasında eski cgroup boşaldı, `InvocationID`
değişti ve `NRestarts` 0'dan 1'e çıktı. Önceki `0102f076` denemesindeki
HTTP hatasının nedeni belirlenemedi. Windows'un altı `rapor` satırı
arşivdeki aynı `p36-windows.json` dosyasının SHA-256 değerini taşır.
Bu sonuç fiziksel Windows cihazında kurulum ve kaldırma kabulünü kapsamaz.

| 51266b8a kaydı | SHA-256 |
|---|---|
| macOS faz raporu | `3cf385ad6a5fbf3b51e68e77fefcdf25953dd23bf772b8c92b3232f27d55de1f` |
| macOS `dil` | `4820b5e59cb8cd7fb9e7f208083d2a970815698ee483522989cd2ed458d387ba` |
| macOS 27 testin sonuç listesi | `e3590b32168593e69ac7221b3465c070cfffd956fabdc012c27a012e3c8baa43` |
| Linux `dil` | `87f596cf3afaa2bb5c44202b781fe686c864adb1bcce9f4d9295be7fe58de689` |
| Linux sonuç özeti | `a8e7fd894cc11881bf64e5bedb001c4d0f46acef7c5b86bd6ae4076879bf7161` |
| [Windows faz arşivi](https://github.com/merbay-erp/zee/actions/runs/49377414362/artifacts/16804100562) | `f1c43400a3a953901d0e9653fe5ec0d90426ea3049d84ab1997130dc7f6129b0` |
| Windows `p36-windows.json` | `7f28e309b1927fe3094c9d4df29b15ced621e3b5ec53cd171bc67b49f147f7ef` |
| Bu kaynağın 37 satırlık TSV kaydı | `43c9d38e8d67257d1d7b7020cef99acb5b589505564f020faa4844d30f5a2997` |

Son satırdaki özet için TSV başlığının başındaki `# ` işaretini kaldırın.
Başlığın altına yalnız bu kaynağın satırlarını dosya sırasıyla alın.
UTF-8 ve LF kullanın, son satırı da LF ile bitirin.

## K-474 · İlk kampanya

**`5f60c9b6` üzerinde 37 vaka geçti, 0 başarısız, 0 eksik.** macOS'taki tam faz koşusunun
atladığı 37 test, ihtiyaç duydukları ortamlarda ayrı ayrı doğrulandı. Buradaki sayımın birimi
Cargo hedefi ve tam libtest adıdır. Bir testin alt adımları, tekrarları
ve çalıştırdığı hizmet sayıya eklenmez.

| Ortam | Vaka | Kapsam |
|---|---:|---|
| macOS 26.6.2 arm64 | 27 | 12 PostgreSQL/TLS, 1 göç, 2 PDF, 1 LSP, 2 metrik ve havuz, 9 diğer süreç ve hizmet testi |
| Linux 6.8.0-155-generic aarch64 | 4 | İşçi kapanışı, aygıtlar arası dosya taşıma, dispatcher ve HTTP hizmeti |
| Windows 11, 10.0.26200.9445, NTFS | 6 | Üç kalıcı dosya birim testi ve üç gerçek süreç regresyonu |

### Kaynak ve kanıt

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

## K-487 · 0102f076 üzerinde tekrar

Temiz `0102f0761118e25b9cc770623aa21d6301bc0343` kaynağında
(ağaç `549a8d8e987e2dde51eef96d229cb0d3f67924c3`) macOS tam koşusu
1.871 başarı, 0 hata ve 37 atlama verdi. Atlanan 37 testin hedef ve tam
libtest adları ilk kampanyayla birebir eşleşti. [Vaka listesinde](p36-ignored-20261214.tsv)
`git_sha` ile ayrılan yeni 31 satır yalnızca tekil olarak doğrulanan
27 macOS ve 4 Linux sonucunu içerir.

- **macOS 26.6.2 arm64** üzerinde 16 test ikilisinde 27/27 geçti.
  `release` profilindeki `dil` SHA-256 değeri
  `f2e30910291348fc9e0271bb590217b402474d7fd71c63c94f7d556ecfda2c93`.
- **Linux 6.8.0-155-generic aarch64** üzerinde ilk koşuda 3/4 geçti.
  HTTP hizmeti 4/7 adımda kaldı. Sinyal gönderimi başarılıydı ancak
  yeniden başlatma gözlemi kayda girmedi. İlk hatanın nedeni belirlenemedi.
  Aynı ikiliyle bağımsız ikinci tam koşuda 4/4 geçti. Dispatcher 4/4,
  HTTP 7/7 adımı tamamladı. Eski cgroup boşaldı, `InvocationID` değişti,
  `NRestarts` 0'dan 1'e çıktı. TSV ikinci tam koşunun günlük özetlerini taşır.
  İki ayrı HTTP tanı denemesi de 7/7 geçti ve toplama eklenmedi.
  `dil` SHA-256 değeri
  `bc4e304354e6dc43031ce313d153230b9979e8fd56f5f05081b73dfaeb072485`.
- **Windows CI** [işi](https://github.com/merbay-erp/zee/actions/runs/49371233272/job/151944299308)
  1.660 başarı, 0 hata ve 69 atlama ile geçti. [Kalıcı dosyanın](../compiler/src/kalici_dosya/adim.rs)
  üç birim testi ve [üç süreç regresyonu](../compiler/tests/semantic_regresyon_korpusu_testi.rs)
  yalnız Windows dışındaki sistemlerde atlanır. İki dosya ilk kampanyadan
  beri değişmedi. [Faz eşlemesinde](../compiler/tests/fixtures/faz-test-matrisi-v1.tsv)
  birim testleri `io` (258/280), süreç testleri `semantic_regresyon` (49/64)
  kapsamındadır. CI raporu faz toplamlarını verir. Bu kaynakta Windows
  için altı tekil sonuç ve fiziksel cihaz kabulü ayrıca doğrulanmalıdır.

| K-487 kaydı | SHA-256 |
|---|---|
| macOS tam test günlüğü | `e6358336065adf4da9692f781177a1cd2fd9874f8957731777779a1ac0a985a4` |
| macOS 27 testin sonuç listesi | `b3b3c4280bfd3211c9c9d312372655f9882f4addf31a25cea0a76cc88885dd8e` |
| macOS sonuç denetimi | `3e2d2974b4c81e223a83dd83645605c461d417cbfdc4104ce1da3603ddc201f7` |
| Linux ilk koşu özeti | `9aa281e6419752dfcf474009ac048bf44c1b4ee79421b4ea5809d064771a1e8d` |
| Linux ikinci koşu özeti | `7255ca20ddb1fd10ff468d04fb5b960fb2a3db7c9f66a0f20f4a557e27386c9e` |
| Windows faz arşivi `16800562282` | `a0b05a6d71752a1e6686f482f48e0d132990632c80898ec9d5857955cb138cb0` |
| Windows faz raporu | `fa2754a5989a21654e053c7d3ccd60675f4bc1d2560cedb0a89e4e11fb505eb0` |

## Windows koşularının doğrulanması

[Windows adımı](../.github/workflows/ci.yml) faz matrisinin ardından
[ilk kampanyanın](p36-ignored-20261214.tsv) altı Windows seçicisini yeniden
çalıştırır. `python3 -I -B scripts/p36-windows.py` komutu, iki Cargo hedefinde
üçer farklı tam ad arar. Her hedefte başarılı çıkış ve beklenen üç `ok`
satırı birlikte gerekir. [Denetim testleri](../scripts/tests/p36-windows-test.py)
eksik, atlanan, yinelenen ve farklı adları sınar. Altı vaka da geçerse
`faz-test-matrisi-windows-latest` arşivindeki `p36-windows.json` dosyasına
koşunun kendi Git SHA'sı ve adlar yazılır. Sonuçlar faz sayısına eklenmez.
Daha eski bir commit'in kaydı veya P29 cihaz kabulü için kullanılamaz.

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

## İlk kampanyada Linux hizmetinin yeniden başlatılması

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
kalır. İlk kampanyada `5f60c9b6` üzerinde üç yerel ortamda 37/37 geçti.
`0102f076` için 31 tekil sonuç ve Windows faz toplamları kayıtlıdır.
`51266b8a` üzerinde 37/37 tekil sonuç, Windows için CI kanıtını içerir.
Fiziksel cihaz, gerçek ürün kullanımı, sürüm adayı fuzz ve Miri sonuçları
ayrı değerlendirilir. [Bellek ölçümünün](soak.md)
ayrı bir kaynak kimliği vardır.
