# Fuzz release-candidate kapısı

**Güncel adayın durumu** [master kabul kaydı](k508-master.md) ve
[kararlı sürüm tablosunda](kararli-v1-kanitlari.md) izlenir. Önceki
sürümlerin sonuçları kendi kaynaklarına aittir. [Kanıt devri](rc-kanit-devri.md)
sırasında her kaydı ait olduğu commit ile karşılaştırın.

K-157/ADR-056, günlük beş dakikalık fuzz smoke ile release-candidate soak
kanıtını ayırır. `.github/workflows/fuzz-rc.yml` haftalık ve elle başlatılan
koşuda on üç hedefi paralel, hedef başına 3.600 saniye AddressSanitizer altında
çalıştırır. `dns_yaniti` (K-390/ADR-169) 24 Kasım 2026'da eklendi; bu tarihten
önceki RC kayıtları dört hedeflidir. `dkim_imza_girdisi` (ADR-174) ve `x509_spki`
(ADR-173) K-411 ile, `kodlama` (RFC-0043, ADR-167; ZeeMail'de ağdan gelen
MIME/QP/AUTH girdisinin katı çözücüleri) K-412 ile 26 Kasım 2026'da eklendi.
`psl` (K-418, RFC-0044 B1b, ADR-177; kamu son ek listesi ve kurumsal alan,
`max_len` 16384) ve `dkim_anahtari` (K-419, RFC-0044 B2b, ADR-177; DNS'ten gelen
DKIM `p=` açık anahtar DER okuyucusu, `max_len` 4097) 27 Kasım 2026'da önce
gecelik `fuzz.yml`'ye, aynı gün kullanıcı kararıyla RC kapısına alındı; iki
hedef 27 Kasım gecelik koşusunda (`4669726a`) yeşildi. `posta_akisi`,
`postgresql_teli` (`max_len` 16384) ve `tls_oturumu` (`max_len` 4096) 10 Aralık
2026'da K-435 ile iki matrise birlikte eklendi; `v1.0.0-rc.3` adayının kaynağı
on hedeflidir. RC matrisi gecelik
matrisle hedef ve `max_len` bakımından birebir aynıdır (`fuzz_korpusu_testi`).

### Tarihsel kayıtlar hangi kurala göre doğrulanır

Hedef listesi geriye dönük uygulanmaz. Her RC kanıtı, **kendi exact kaynak
commit'indeki** `scripts/guvenlik-kapisi.sh` ve `scripts/rc-kaniti.py` ile
doğrulanır; etiket kapısı da aday checkout'unda koşar. Bu yüzden
`docs/fuzz-rc-gecmisi-v1.tsv` içindeki dört, yedi ve sekiz hedefli satırlar
(ör. `106d939c` sekiz hedefli kampanyası ve o SHA'ya dayanan `v1.0.0-rc.2`
adayı) olduğu gibi geçerli tarihsel kanıttır; on ve on üç hedef kuralları yalnız kendi değişikliklerini içeren
commit'lerden sonraki adaylara uygulanır.

Dış paketlerde kural sürümü paketin içinde açıktır: on üç hedefli üretici
`campaign-proof.json`'a `schema: zee-local-asan-miri-campaign-3`,
`target_policy: zee-rc-fuzz-hedefleri-13` ve sıralı `target_set` yazar;
doğrulayıcı üçünü exact ister. Alanı olmayan `zee-local-asan-miri-campaign-1`
paketi (sekiz ve daha az hedef) ve on hedefli `campaign-2` paketi yeni doğrulayıcıda yeniden yargılanmaz, ayrı bir
iletiyle reddedilir: o paket yalnız kendi kaynak commit'inin doğrulayıcısıyla
geçerlidir. Paket zaten exact kaynak SHA'sına bağlı olduğundan başka bir
commit'in adayı yerine geçemez.

Yerel kanonik üretici en çok iki hedefi aynı anda koşar; on üç hedef × 1.800 sn
yaklaşık yedi tur, yani derleme ve Miri dahil 3,5–4 saat sürer.

## Geçme koşulu

- `lexer_parser`, `morfoloji`, `http_istegi`, `dns_yaniti`, `dkim_imza_girdisi`,
  `dkim_anahtari`, `x509_spki`, `kodlama`, `psl`, `posta_akisi`,
  `postgresql_teli`, `tls_oturumu`, `wasm_abi` aynı Git commit'inde
  30–60 dakika çalışmış olmalı;
- on üç exit kodu da sıfır, crash/sanitizer bulgusu ve tek-girdi timeout'u sıfır
  olmalı;
- log, sonuç TSV'si, K-156 SHA-256 korpus manifesti ve varsa crash girdisi 90
  günlük hedef artefaktında bulunmalı;
- `ondalik::testler::` ve `zaman::testler::` sabit nightly Miri altında yeşil
  olmalı.

Bir hedefin kırmızı olması diğer matrix hedeflerini iptal etmez; fakat RC
kapısının tamamını kırmızı yapar. Eski başka bir commit'in yeşili yeni adayın
yerine kullanılamaz.

## Yerel tekrar

Kaynak korpusun doğrudan büyümesini önlemek için önce geçici bir klasöre
kopyala, sonra explicit sanitizer ve zaman bütçesiyle çalıştır:

```sh
cd compiler
mkdir -p target/fuzz-rc/lexer_parser/corpus
cp -R fuzz/corpus/lexer_parser/. target/fuzz-rc/lexer_parser/corpus/
cargo +nightly-2026-08-31 fuzz run --sanitizer address \
  lexer_parser target/fuzz-rc/lexer_parser/corpus -- \
  -dict=fuzz/dictionaries/zee.dict -max_total_time=1800 \
  -max_len=65536 -timeout=5 -print_final_stats=1
```

Diğer hedeflerin exact `max_len` değerleri workflow matrix'inde ve
[fuzz rehberinde](fuzzing.md) tek tek görünür. Kampanya korpusu K-156
doğrulama+`cmin`+stable replay+review akışı olmadan repoya alınmaz.

## Sonuç kaydı

Kanonik append-only kayıt [fuzz RC tarihçesidir](fuzz-rc-gecmisi-v1.tsv).
`actual_seconds` libFuzzer final süresi, `executions` yürütülen girdi sayısıdır.
`crashes=0`, süreç exit'i ve artefakt logu birlikte değerlendirilir; yalnız
yüksek yürütme sayısı güvenlik kanıtı değildir.

## Tarihsel kampanya kayıtları

Aşağıdaki sonuçlar kaydedildikleri tarihteki protokole aittir. Bir
başlıktaki “güncel” ifadesi o kaydın tarihini belirtir. Yeni bir
adayın kabulünde eski özetleri kullanmayın.

## İlk doğrulanmış taban

3 Eylül 2026'da `b75072beac1a54125f7cd76c51965accc4d9526f` üzerinde dört
hedefin her biri 1.801 saniye AddressSanitizer altında çalıştı. Toplam
136.789.564 girdi yürütüldü; crash, timeout ve sanitizer bulgusu sıfırdı.
`lexer_parser`, `morfoloji`, `http_istegi`, `wasm_abi` sırasıyla 13.034.402,
19.622.858, 85.659.451 ve 18.472.853 yürütme yaptı. Seçili ondalık ve zaman
Miri testleri 3/3 geçti. Donanım ve araç zincirinin exact kaydı tarihçe
dosyasındadır; bu taban farklı bir commit'in RC kanıtı yerine kullanılamaz.

## İlk yedi hedefli kampanya (26 Kasım 2026, K-417)

`b3b9d752c417b2f4db63cfdfb4cf5d65a448408c` üzerinde iki koşu yapıldı:
yerel kanonik üretici (`scripts/rc-kampanyasi.py`, macOS arm64, hedef başına
1.800 sn) ve GitHub `fuzz-rc` koşusu 45838195765 (ubuntu-26.04, hedef başına
3.600 sn). Altı hedef ve iki Miri grubu iki ortamda da yeşil. `dkim_imza_girdisi`
iki ortamda da **kaldı**. Neden kâhin hatası, ürün kodu değil (K-417):
`tests/ortak/dkim_ozellikleri.rs` girdinin `b=` ile bitmesini istiyordu.
RFC 6376 §3.2 adla `=` arasında FWS'ye izin verir (`b\t=`) ve
`imza_girdisini_denetle` bunu doğru kabul eder.

- GitHub crash: 430 bayt, 57. saniye, SHA-256
  `9d3cf17d25536afd3e48b1614beba2e70fb5d302b72f0b29037cae7d269cb8bc`.
- Yerel crash: 382 bayt, SHA-256
  `d45d9358b405c11d0ae9554d05f0163c41a9e800413409dae411ca6f9c6e14a6`.
- Yerel `dkim` satırındaki süre süreç süresidir; libFuzzer crash'te final
  süre basmaz.

Kırmızı satırlar tarihçede olduğu gibi kalır. GitHub satırlarında CPU modeli
ve RAM `-` yazılıdır; koşu günlüğü bunları kaydetmez. RC kapısı exact SHA'da
bütün hedefleri ister (`scripts/guvenlik-kapisi.sh`), bu yüzden bu commit
RC adayı olamaz. K-417 ve K-412 birleşince yeni master'da sekiz hedef birlikte yeniden
koşulur.

## İlk sekiz hedefli yeşil kampanya (26 Kasım 2026)

K-417 ve K-412 birleştikten sonra `9c003fff7c5d496eb32b5c8fa634dea2e043d99a`
üzerinde sekiz hedef birlikte koşuldu. Yerel kanonik üretici sonucu
`passed-local-technical-campaign`: hedef başına 1.801 sn, toplam 65.479.628
yürütme. GitHub `fuzz-rc` koşusu 45867659484 de yeşil: hedef başına 3.601 sn,
toplam 3.586.383.968 yürütme. İki ortamda da crash, timeout ve sanitizer bulgusu
sıfır. İki Miri grubu (3 test) iki ortamda da geçti. `dkim_imza_girdisi`
K-417 tohumuyla temiz. Bu SHA için `scripts/guvenlik-kapisi.sh` RC fuzz adımı
sekiz hedefte de karşılanır. Kapının clippy, tam test ve koruk adımları ayrıca
koşulur; bu kayıt sürüm etiketi değildir.

## Sekiz hedefli yeniden koşu (27 Kasım 2026)

Master `90e14b2c`'den ilerlediği için kampanya güncel HEAD
`7ff829ad6e09f866b27c4ae68be679c00dd77088` üzerinde yeniden koşuldu; `fuzz-rc`
iş akışı exact SHA girdisi almaz, yalnız master'da koşar. Yerel kanonik üretici
sonucu `passed-local-technical-campaign`: hedef başına 1.801 sn, toplam
64.188.073 yürütme, kaynak kampanya boyunca temiz ve değişmedi. GitHub
`fuzz-rc` koşusu 45945292581 de yeşil (9/9 iş): hedef başına 3.601 sn, toplam
2.067.613.199 yürütme. İki ortamda da crash, timeout ve sanitizer bulgusu sıfır;
iki Miri grubu (3 test) geçti. Bu SHA için `scripts/guvenlik-kapisi.sh` RC fuzz
adımı sekiz hedefte karşılanır. K-418 `psl` hedefi bu SHA'dan sonra yalnız
gecelik fuzz'a eklendi; RC kapısı hâlâ sekiz hedeflidir. Clippy, tam test ve
koruk adımları ayrıca koşulur; bu kayıt sürüm etiketi değildir.

## Sekiz hedefli yeniden koşu, `106d939c` (27 Kasım 2026)

Master yine ilerlediği için (K-418 #138 ve K-419 #140, ikincisi `compiler/src`
değiştirdi) kampanya `106d939cf6ff8a64d01873fabae3f88afd327726` üzerinde yeniden
koşuldu. Yerel kanonik üretici sonucu `passed-local-technical-campaign`: hedef
başına 1.801 sn, toplam 63.203.536 yürütme, kaynak kampanya boyunca temiz ve
değişmedi. GitHub `fuzz-rc` koşusu 45961432810 de yeşil (9/9 iş): hedef başına
3.601 sn, toplam 2.570.107.847 yürütme. İki ortamda da crash, timeout ve
sanitizer bulgusu sıfır; iki Miri grubu (3 test) geçti. Bu SHA için
`scripts/guvenlik-kapisi.sh` RC fuzz adımı sekiz hedefte karşılanır. K-418 `psl`
ve K-419 `dkim_anahtari` hedefleri yalnız gecelik fuzz'dadır; RC kapısı hâlâ
sekiz hedeflidir. Clippy, tam test ve koruk adımları ayrıca koşulur; bu kayıt
sürüm etiketi değildir.

## RC kapısı on hedefe çıktı (27 Kasım 2026)

`psl` ve `dkim_anahtari` RC kapısına alındı (`fuzz-rc.yml` matrisi,
`scripts/rc-kampanyasi.py`, `scripts/rc-kaniti.py`, `scripts/guvenlik-kapisi.sh`).
Bu değişiklikten sonraki ilk RC adayı on hedefin hepsini aynı exact SHA'da ister;
bu kayıt yazılırken on hedefli bir RC kampanyası henüz koşulmadı. Yukarıdaki
sekiz hedefli satırlar tarihsel kalır.

## İlk on hedefli kampanya, `804c67e2` (9–10 Aralık 2026, K-434)

`804c67e2ac419e984c8178abcac7eafd655ec708` üzerinde üç koşu yapıldı:

- GitHub `fuzz-rc` koşusu 48303482518 yeşil (11/11 iş): hedef başına 3.601 sn,
  toplam 3.388.093.017 yürütme, iki Miri grubu geçti.
- İlk yerel kampanya (9 Aralık) **kaldı**. Makine koşu sırasında uykuya geçti;
  libFuzzer duvar saatiyle ölçtüğü için `lexer_parser`, `dns_yaniti`,
  `dkim_anahtari` ve `psl` 366–498 saniyelik `slow-unit` dosyası yazdı. Çökme
  ve sanitizer bulgusu yok; dört girdi yeniden çalıştırıldığında 2–4 ms sürdü.
  Üretici her artefaktı ret saydığı için sonuç geçerli kanıt sayılmadı;
  satırlar tarihçede `kaldi` olarak durur.
- Uyku engellenerek yinelenen yerel kampanya (10 Aralık) sonucu
  `passed-local-technical-campaign`: hedef başına 1.801 sn, toplam
  79.424.350 yürütme, çökme, zaman aşımı ve sanitizer bulgusu yok; iki Miri
  grubu (3 test) geçti.

Yerel kampanya boyunca makine şarjda ve uyanık kalmalıdır (macOS:
`caffeinate -dims`; kapak kapanırsa yine uyuyabilir).

Bu SHA v1.0.0-rc.3 kaynağı **olmadı**: runbook'un 1. adımındaki çevrimdışı
playground yenilemesi ve sürüm notu dondurmadan önce yapılmamıştı. İkisi yeni
kaynakta tamamlanır ve on hedef orada yeniden koşulur; bu kayıt o kaynağın
kanıtı yerine geçmez.

## On hedefli kampanya, `63be6e21` — v1.0.0-rc.3 kaynağı (10 Aralık 2026)

`63be6e2115070e6c5d6316cc5677821f508cae11` üzerinde yerel kampanyanın sonucu
`passed-local-technical-campaign`: hedef başına 1.801 sn, toplam 75.990.432
yürütme, kaynak boyunca temiz. GitHub `fuzz-rc` koşusu 48507106683 yeşil (11/11
iş): hedef başına 3.601 sn, toplam 3.574.807.742 yürütme. İki ortamda da çökme,
zaman aşımı ve sanitizer bulgusu yok; iki Miri grubu (3 test) geçti.

`--surum-adayi` kapısı iki kez koştu. İlki **geçersizdir**: başka dalın derlemesi
aynı Cargo hedef klasörünü kullandığı için ikili o dalın kaynak kimliğini taşıdı ve
`build_kimligi_testi` kaldı. İkincisi boş klasörle koştu ve geçti; ikilinin
`source_sha` değeri adayla aynıdır. Aday kapısı başka worktree ile hedef klasör
paylaşmaz.

Yayımlanan `dil` ve `dillsp` özetleri üç platformda `surum-adayi` (48538991070) ile
`kurulum-tatbikati` (48538991086) arasında birebir aynıdır. Yerel macOS iki-klon
derlemesi kendi içinde eş, CI ikilisinden farklıdır (yerel SDK 27.2). Olası neden
SDK/bağlayıcı farkıdır; ayrıca incelenmedi. Yayından indirilen paketle yerel kurulum
bu kayıtta yapılmadı.

## On üç hedefli kampanya, `df5b2059` — v1.0.0-rc.4 kaynağı (12–13 Aralık 2026)

`df5b20594d8a23ed993bacff8951586b09437b4c` üzerinde yerel kampanyanın sonucu
`passed-local-technical-campaign`: on üç hedef, hedef başına 1.801 sn, toplam
111.217.624 yürütme, kaynak boyunca temiz. GitHub `fuzz-rc` koşusu 49006143998
yeşil (14/14 iş): hedef başına 3.601 sn, toplam 3.801.885.292 yürütme. İki
ortamda da çökme, zaman aşımı ve sanitizer bulgusu yok; iki Miri grubu (3 test)
geçti.

`--surum-adayi` kapısı iki kez koştu. İlkinde tam testte tek vaka kaldı:
`native_isci_saglik_mirasi_regresyonu_gercek_yonetici_ile_korunur` (32 işçili
gerçek süreç testi; beklenen çıkış 0, gelen 1). Aynı test hemen ardından tek
başına beş kez geçti; düşüş sırasında makinede başka bir sistem servisi yüksek
işlemci kullanıyordu. Olası neden yük altında zamanlamadır; kök neden
incelenmedi. 13 Aralık incelemesinde testin bir grupta 60 sn içinde 32
canlı işçiyi doğrulayamadığı görüldü. Sekiz yükleyici süreç altında altı tam
koşuda hata yinelenmedi. [14 Aralık deneylerinde](semantic-regresyon-korpusu.md)
başlatma arızası ve sağlık portunun gözlenememesi aynı sonucu verdi.
Özgün hata günlüğü bu iki durumu ayırmaya yetmiyor. Test o günden beri eksik grupta yönetici günlüğünü yazar. İkinci koşu aynı kaynakta, yalnız ilk koşunun ürettiği hedef
klasörüyle geçti (1812 geçti, 0 kaldı, 37 yok sayıldı); ikilinin `source_sha`
değeri adayla aynıdır. Hedef klasörü başka worktree ile paylaşılmadı.

Yayımlanan `dil` ve `dillsp` özetleri üç platformda `surum-adayi` (49084991969) ile
`kurulum-tatbikati` (49084991968) arasında birebir aynıdır. `soak` etikette elle
başlatıldı (49085033595). Yerel iki-klon karşılaştırması ve yayından indirilen
paketle yerel kurulum bu kayıtta yapılmadı.

## On üç hedefli kampanya, `3fe51d56` — v1.0.0-rc.5 kaynağı (14 Aralık 2026)

[Kaynak](https://github.com/merbay-erp/zee/commit/3fe51d56b6f2f1deda571fe2d45a457c6a1ca090)
iki ortamda da değişmedi. [Hedef başına ölçümler](fuzz-rc-gecmisi-v1.tsv)
13 yerel ve 13 GitHub kaydı içerir. Her iki ortamda da AddressSanitizer
açıktı. Çökme, zaman aşımı veya sanitizer bulgusu yoktu. Miri her ortamda
ondalık için iki, zaman için bir testi atlama olmadan tamamladı.

| Ortam | Hedef başına süre | Yürütme |
|---|---:|---:|
| macOS 26.6.2 arm64, iki paralel hedef | 1.801 sn | 111.244.850 |
| [Ubuntu 26.04.1 x64, 14/14 iş](https://github.com/merbay-erp/zee/actions/runs/49276775541) | 3.601 sn | 2.599.963.395 |

GitHub'ın 13 korpus manifesti ve günlükleri doğrulandı. Korpus girdileri
depoya aktarılmadı. [Dış paketin](rc-kaniti.md) manifest SHA-256 değeri
`f0d9775b17b12c53f8a0ec3778875cce819f5bee7029df2ef01acd4145e2c58f`.
Paket, tam kapının başında ve sonunda aynı temiz kaynağa karşı doğrulandı.

**Tam kapının üç koşusu.** İlkinde 1.869 test geçti, iki adlı dinleyici
testi 60 saniyede `READY=1` alamadı. İşletim sistemi hatası ve çocuk
günlüğü korunmadığından nedeni belirlenemedi. Aynı test ikilisinin
15 tekrarında beş vakanın tamamı geçti. İkinci tam koşuda 1.870 test
geçti. K-428, `ileti.bin` yazarken `ENOENT` aldı. Bu hata test hazırlığı
sırasında oluştu. [Dizin yarışını tekrarlayan deney](semantic-regresyon-korpusu.md)
ilk düşüşün kaydından ayrı tutulur.

Üçüncü koşuda `RUST_TEST_THREADS=1` ile `--surum-adayi` geçti.
Tam pakette 1.871 başarılı, 0 başarısız ve her üç koşuda da 37 olağan
atlama var. Hiçbir seçici çıkarılmadı. [Faz matrisi](faz-test-matrisi.md)
22 fazda aynı sonucu verdi. K-476 test düzeltmeleri kanıt kaydına aittir.
Etiket bu düzeltmeleri içermez. [Bellek deneyi](soak.md) de aynı sürüm
kaynağında yapıldı.

### rc.5 paket ve kurulum karşılaştırması

[Yayın işi](https://github.com/merbay-erp/zee/actions/runs/49326620061)
üç platformda ikişer temiz klondan eş özetler üretti. Üç arşivin dış
özetleri, yayıncı imzası, ikili özetleri, kaynak kimliği, SBOM ve derleme
kayıtları doğrulandı. [İlk tatbikatta](https://github.com/merbay-erp/zee/actions/runs/49326619945)
Linux ve Windows geçti. GitHub üç denemede macOS makinesi atayamadı.
[Aynı etiketteki yeni tatbikat](https://github.com/merbay-erp/zee/actions/runs/49336862696)
üç platformda geçti. Tatbikattaki altı ikilinin SHA-256 değerleri
[yayımlanan dosyalarla](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)
birebir eşleşti. Yerel macOS arm64 kurulumunda da imzalı paketin
`dil` ve `dillsp` dosyaları doğrulandı. İki aracın bildirdiği kaynak aynıydı.

**Ayrı makinelerde yeniden derleme.** Yerel SDK 27.2 ve 26.5 ile yapılan
ikişer temiz derleme kendi içinde aynı sonucu verdi. Yerel dosyaların
tam özetleri yayımlananlardan farklıydı. GitHub ile aynı SDK 26.5, Apple
Clang 21.0.0 (2100.1.1.101), ld 1267.0 ve Rust 1.93.1 ile karşılaştırmada
fark `dil` için 47, `dillsp` için 48 bayttı. Yalnız Mach-O `LC_UUID`
alanı ve bunu içeren ilk 4 KiB sayfanın CodeDirectory özeti farklıydı.
Her iki dosya çiftinde de kalan baytlar eşleşti ve sayfa özetleri doğrulandı.
Makineler arası tam dosya eşliği açık kalır.

## K-265 explicit dış RC kanıtı

[Dış kanıt sözleşmesi](rc-kaniti.md) ve [ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md)
paketi temiz kaynak S'ye bağlar. Geçersiz dış pakette kapı durur.
Tarihçeye sonradan eklenen kayıt S'nin kimliğini korur. Arşiv commit'i
E kendi kabulünü gerektirir. Kısa entegrasyon testleri RC kabulü sağlamaz.

## S3 yerel kabul kanıtı

[Exact S3 kabulü ve açık sınırlar](urunlesme-s3-kabul-20261015.md) gerçek canonical/native/IDE ve ortak kapıları bağlar; genel ürün/platform/yayın kabulü değildir.

## S4 kaynak kabulü

[S4 ayrı kaynak kaydı](urunlesme-s4-kabul-20261015.md) `4b7dd76ad5e10bdf1b16bded82b3ea20ad55a9e2`
üzerindeki güncel yerel kanıtı ve açık sınırları gösterir. Önceki S3 sonuçları
tarihsel kalır; genel ürün/platform/yayın veya tam P19 kabulü değildir.
