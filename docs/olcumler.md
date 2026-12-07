# Performans ölçüm arşivi

K-148/ADR-045 ile performans tek terminal medyanı olmaktan çıktı; K-152/
ADR-049 her satırı gerçek kaynak commit'ine ve tam koşu ortamına bağladı.
K-153/ADR-050, in-process engine süresiyle gerçek dillsp process cold-start'ını
ayırdı. K-154/ADR-051 tam-metin değişiklik maliyetini 2k/5k/10k/20k satır
eğrisine ve önceden sabitlenmiş p95 eşik raporuna bağladı. Release
koşucusu varsayılan 25 turdan ham örnek, min/max ve nearest-rank p50/p95
üretir; makine bağlamını `zee-performans-2` JSON'una, insan raporuna ve
incelenebilir `zee-performans-gecmisi-2` TSV'sine bağlar. İş yükleri koşucu
içinde sabittir; kapsam değişirse yeni sonuç eski sayıyla sessizce eşdeğer
sayılmaz ve bu belgede gerekçelenir.

## Güncel sözleşme

| Kimlik | Gözlenen sınır |
|---|---|
| `parse_gecikmesi` | 2.000 satırın lexer + parser geçişi |
| `typecheck_gecikmesi` | Hazır AST'de resolver/checker ve HIR kanıt toplama |
| `hir_olusturma` | 2.000 satır kaynak→bağlı typed-HIR tam ön ucu |
| `runtime_baslangici` | Önceden derlenmiş boş HIR'ın runtime dispatch'i |
| `yurutme_gecikmesi` | Önceden derlenmiş 100 bin turluk sayaç |
| `lsp_engine_initialize` | Aynı süreçte `Sunucu::yeni` + initialize işleme |
| `lsp_process_cold_start` | Process spawn → stdio framing → tam initialize capabilities yanıtı |
| `lsp_ac` | Initialize edilmiş sunucuda 2.000 satır `didOpen` |
| `lsp_degistir_2k` | Açık 2.000 satır belgede tam metin `didChange` |
| `lsp_degistir_5k` | Açık 5.000 satır belgede tam metin `didChange` (`--lsp-olcek`) |
| `lsp_degistir_10k` | Açık 10.000 satır belgede tam metin `didChange` (`--lsp-olcek`) |
| `lsp_degistir_20k` | Açık 20.000 satır belgede tam metin `didChange` (`--lsp-olcek`) |
| `tepe_bellek` | Unix sürecinin tepe resident set'i (KiB) |

`typecheck_gecikmesi`, checker'ın bugün typed-HIR kanıtını da ürettiğini
bilerek adlandırılır; saf tür çıkarım süresi iddiası değildir. Tepe bellek
süreç düzeyi ve kümülatiftir; alt-faz tahsis profili değildir. Zaman ölçümleri
iki ısınmadan sonra birbirinden bağımsız 25 örnektir. `tepe_bellek` ise bu
turların sonunda aynı koşucu sürecinden alınan **tek** `ru_maxrss` anlık
görüntüsüdür: `sample_count=1`, `warmup_count=0`,
`sampling_semantics=surec_tepe_anlik_goruntusu` taşır. p50=p95 olması 25 ayrı
RSS örneği alındığı anlamına gelmez.

## Provenance sözleşmesi

Her tarihçe satırı şu alanları eksiksiz taşır: benzersiz kayıt kimliği, tam 40
haneli `git_sha`, ayrı `milestone`, `git_dirty=false`, platform+OS sürümü,
CPU, fiziksel RAM baytı, Rust sürümü, `build_profile=release`, gerçek
`sample_count`, `warmup_count` ve `sampling_semantics`. Kısa SHA, K-numarasını
SHA yerine kullanma, bilinmeyen/boş ortam, sıfır RAM/örnek, debug profil veya
kirli çalışma ağacı fail-closed reddedilir. `--gecmis-cikti` ayrıca verilen
SHA'nın ölçülen `HEAD` ile aynı olmasını zorunlu tutar. Böylece tarihçedeki her
satır tekrar checkout edilebilir bir kaynak ağacı ve açıklanmış koşuya gider;
kirli yerel duman raporu JSON/Markdown'da açıkça `git_dirty=true` görünür ama
kalıcı tarihçeye giremez.

Yerel hızlı duman:

```bash
cd compiler
cargo build --locked --release --bin dillsp
cargo run --locked --release --bin olcum -- --hizli
```

İncelenecek tam kayıt ve karşılaştırma artefaktı:

```bash
cd compiler
cargo build --locked --release --bin dillsp
cargo run --locked --release --bin olcum -- \
  --tur 25 \
  --lsp-olcek \
  --gecmis ../docs/performans-gecmisi-v2.tsv \
  --json target/performans.json \
  --rapor target/performans.md \
  --gecmis-cikti target/performans-gecmisi.tsv \
  --kayit K-NNN-makine --git-sha GIT_SHA --milestone K-NNN \
  --dillsp target/release/dillsp
```

Yeni TSV doğrudan izlenen dosyanın üstüne yazılmaz. Ölçüm temiz ve exact
commit checkout'unda çalıştırılır. Makine/araç zinciri,
iş yükü ve dağılım incelendikten sonra yeni kayıt kod ve belgelerle aynı
committe eklenir. Şema; CRLF, eksik provenance, bilinmeyen birim/örnekleme,
sıfır örnek, p50>p95, RSS çoklu-örnek yanılsaması, yinelenen ölçüm ve aynı
kayıt içindeki metadata ayrışmasını reddeder.

Shared CI her Linux koşusunda JSON, Markdown ve birleşik TSV'yi job summary
ile 90 günlük artefakta koyar; **hard performans kapısı değildir**. Sabit
makineli adanmış bir koşucu kurulursa p95 sınırı bilinçli olarak örneğin
`--esik-yuzde 20` ile açılabilir. Aynı platformda karşılaştırılabilir geçmiş
yoksa eşikli koşu başarı sayılmaz.

## K-154 ilk ölçümündeki tarihsel tam-metin değişiklik sınırı

K-154 ölçüm kaynağındaki `didChange` yolu incremental değildi. Aşağıdaki
açıklama o tarihsel iş yüküne aittir; K-287/S3 token ve yaprak AST yeniden
kullanımına ilişkin sonraki ölçümler aşağıda ayrı kaydedilir. LSP, gelen tam metinle saklanan
belge `String`ini değiştirir; tanı yayını metni klonlar ve kaynağın tamamını
yeniden lexer → parser → birim/isim çözümleme → checker → typed-HIR kanıtı
hattından geçirir. Belge sürümleri arasında parse ağacı, semantic sonuç veya
HIR cache'i yaşamaz. Dolayısıyla ölçülen sınır yalnız JSON işleme ya da parser
değil, kullanıcının tanı sonucuna kadar beklediği tam ön uçtur.

`--lsp-olcek`, aynı dört satırlık sabit üretim bloğunu 2.000/5.000/10.000/
20.000 satıra genişletir. Her bağımsız örnek hazırlanırken initialize+didOpen
ölçüm dışında yapılır; saat tam-metin `didChange` çağrısından tanı bildirimi
hazır olana kadar çalışır. Rapor, ölçümden önce seçilmiş 250 ms, 500 ms ve
1 saniye çizgilerinin p95'te ilk aşıldığı boyutu ayrıca yazar. Bu çizgiler
şimdilik kapasite gözlemidir; shared CI hard performans kapısı değildir.

Exact temiz `59580cd0c0b2d66a1ff1f28e7e285bfa0858abab` uygulama
commit'inde Apple M4 Pro, macOS 26.6.2 (25G83), 24 GiB RAM, Rust 1.93.1 ve
release profilde iki ısınma ardından 25 örnek alındı:

| Satır | p50 | p95 |
|---:|---:|---:|
| 2.000 | 160,293 ms | 167,281 ms |
| 5.000 | 1.062,715 ms | 1.081,746 ms |
| 10.000 | 4.647,042 ms | 4.669,372 ms |
| 20.000 | 20.079,600 ms | 20.159,636 ms |

250 ms, 500 ms ve 1 saniye p95 çizgilerinin üçü de ilk kez **5.000 satırda**
aşılır. 2k→5k satır artışı 2,5 katken p95 maliyet 6,47 kat; 5k→10k iki
katken maliyet 4,32 kat; 10k→20k iki katken maliyet 4,32 kattır. Bu gözlem
mevcut tam-ön-uç yolunun belirgin süper-doğrusal davrandığını gösterir;
nedensel algoritma hükmü veya henüz optimizasyon değildir. K-154/B-062
kapanmıştır; K-155 semantic regresyon provenance'ını da kapattığı için
K-156 cache dışı fuzz corpus kalıcılığını da kapatmıştır. Bağlayıcı sıradaki
makine işi K-157 uzun fuzz kampanyasıdır.

## K-148 başlangıç tabanı — 2 Eylül 2026 · Apple M4 Pro, macOS arm64, Rust 1.93.1

Kanonik sayılar [makine-okunur tarihçededir](performans-gecmisi-v2.tsv).
Kaynak ağacı `df737f643c4ee9c8525ce7e972660230e75f5f45` (milestone K-148),
24 GiB RAM ve release profildir. Süreler iki ısınma ardından 25 örnektir; RSS
yukarıdaki tek süreç-tepe görüntüsü semantiğini taşır.

| Yüzey | p50 | p95 |
|---|---:|---:|
| lexer + parser | 1,776 ms | 2,152 ms |
| resolver/checker + HIR kanıtı | 157,654 ms | 168,605 ms |
| tam kaynak→typed-HIR | 159,668 ms | 165,212 ms |
| boş runtime başlangıcı | 125 ns | 1,292 µs |
| 100 bin tur yürütme | 22,010 ms | 22,772 ms |
| LSP engine initialize (eski `lsp_soguk`) | 541 ns | 584 ns |
| LSP `didOpen` | 159,480 ms | 165,116 ms |
| LSP `didChange` | 161,143 ms | 172,991 ms |
| süreç tepe RSS | 17.888 KiB | 17.888 KiB |

Bu ilk kayıt regresyon hükmü değil, sonraki exact-ortam gözlemlerinin
tabanıdır. Eşik kararı shared CI'dan değil, sabitlenmiş adanmış runner
dağılımından verilir.

## K-153 gerçek cold-start sınırı

Eski nanosaniye ölçekli kayıt process cold-start değildir; kimliği bu nedenle
`lsp_engine_initialize` olarak düzeltildi. Yeni `lsp_process_cold_start`, saati
gerçek `dillsp` process spawn'ından önce başlatır ve istemci stdout'tan tam
çerçeveli `id=1` capabilities yanıtını okuyunca durdurur. Süreç sonlandırma/
wait ölçüm penceresinin dışındadır. Mevcut LSP initialize sırasında workspace
taramaz; dolayısıyla bugün ayrı workspace-load metriği yoktur. Bu davranış
eklendiğinde process cold-start'a gizlenmeden ayrı ölçülecektir.

Gerçek yol ve Tier-1 entegrasyon testi hazırdır. İlk taban exact temiz
`a2693d6ec98d52b8e2e882b43ecaae682fcce48a` uygulama commit'inde Apple M4
Pro, 24 GiB RAM, macOS 26.6.2 (25G83), Rust 1.93.1 ve release profilde iki
ısınma ardından 25 örnekle alındı:

| LSP başlangıç yüzeyi | p50 | p95 |
|---|---:|---:|
| in-process engine initialize | 542 ns | 625 ns |
| gerçek process spawn→stdio→capabilities | 1,557 ms | 1,997 ms |

Bu fark hata değil, iki farklı sınırın kanıtıdır: process metriği kullanıcı
perspektifindeki işletim sistemi ve protokol maliyetini de içerir. K-153/
B-061 bu exact tarihçe kaydıyla kapalıdır.

## K-148 öncesi elle tutulmuş legacy kayıtlar

Aşağıdaki tablolar eski altı iş yükünün yalnız medyanını taşır. İş yükleri ve
istatistik şeması K-148 ile değiştiği için güncel yüzeylerle doğrudan trend
hesabına katılmaz; tarihsel mühendislik notu olarak korunur.

## v0.8.0 birikimi / K-092 — 1 Eylül 2026 · Apple M4 Pro, macOS 26.5, Rust 1.93.1

| Yük | Medyan | v0.6.0'a göre |
|---|---|---|
| derleme | 14,6 ms | +%8 |
| özyineleme | 39,8 ms | **+%121** |
| döngü | 12,3 ms | **+%116** |
| liste | 1,8 ms | **+%125** |
| ondalık | 6,8 ms | **+%467** |
| metin | 0,8 ms | **+%60** |

Okuma: K-087–K-092 birikimi yorumlayıcıya async/structured scheduler,
yapılandırılmış Hata ve keyfî hassasiyetli Ondalık çekirdeklerini ekledi.
Ondalık artışı K-092'nin bilinçli exact `BigInt` kapasite maliyetidir: 20 bin
işlem hâlâ 6,8 ms'de biter ve para/ölçüm doğruluğu için kabul edilmiştir.
TamSayı sıcak yolu K-092 içinde BigInt'ten ayrıldı; tabloda bu düzeltme
sonrasındaki değer vardır. Diğer >%50 sapmalar kapasite gerekçesiyle kalıcı
kabul edilmiş sayılmaz; v0.8 optimizasyon işinin ölçülü başlangıç noktasıdır.

## v0.6.0 — 1 Eylül 2026 · Apple M4 Pro, macOS 26.5, Rust 1.93.1

| Yük | Medyan | v0.4.0'a göre |
|---|---|---|
| derleme | 13,5 ms | — |
| özyineleme | 18,0 ms | −%5 |
| döngü | 5,7 ms | **−%14 (izleme kapandı)** |
| liste | 0,8 ms | — |
| ondalık | 1,2 ms | — |
| metin | 0,5 ms | — |

Okuma: v0.4.0'da izlemeye alınan döngü sapması kayboldu — v0.2 tabanının
bile altında. K-050..K-070 dalgaları çekirdek maliyeti büyütmedi.

## v0.4.0 — 1 Eylül 2026 · Apple M4 Pro, macOS 26.5, Rust 1.93.1

| Yük | Medyan | v0.2.0'a göre |
|---|---|---|
| derleme | 13,6 ms | +%10 |
| özyineleme | 19,0 ms | +%5 |
| döngü | 6,6 ms | +%12 |
| liste | 0,9 ms | — |
| ondalık | 1,2 ms | — |
| metin | 0,5 ms | — |

Okuma: iki sürümde eklenen büyük yüzey (web katmanı, metin dalgası,
sıralama, yapı listeleri) çekirdek maliyetleri bütçe (%50) içinde tuttu;
döngüdeki +%12, cümle eşlemesine eklenen yeni kollardan — izlenecek.

## v0.2.0 — 31 Ağustos 2026 · Apple M4 Pro, macOS 26.5, Rust 1.93.1

| Yük | Medyan | Açıklama |
|---|---|---|
| derleme | 12,4 ms | 2000 satırlık programın derlenmesi (yalnız denetim) |
| özyineleme | 18,1 ms | fibonacci(22) — ~28 bin çağrı |
| döngü | 5,9 ms | 100 bin turluk sayaç döngüsü |
| liste | 0,9 ms | 5 bin öğe ekle + gezerek topla |
| ondalık | 1,2 ms | 20 bin onluk toplama (0,1 adımlı) |
| metin | 0,5 ms | 2 bin birleştirme |

Okuma: "küçük projede anlık typecheck" hedefi (bölüm 22) bu ölçekte
sağlanıyor (2000 satır ≈ 12 ms). Ağaç-yürüyen yorumlayıcının (ADR-003)
çağrı maliyeti görünür durumda (~0,6 µs/çağrı) — native backend (ADR-005,
Faz 4) kararına veri birikiyor.

K-195 Windows MSVC dağıtımında statik CRT/explicit target release tarifi değişti. Bu profil için performans karşılaştırması henüz yoktur; mevcut tarihçe önceki exact kaynak/profil kanıtıdır. ADR-045/049 sabit workload ve temiz exact kaynak/ortam kuralları değişmez; yeni baseline veya eşik kaydı yazılmadı.

K-195 ilk Windows çift-klon koşusu eş-hash kapısında kaldı; artefakt
üretilmedi. Yeni MSVC linker tarifi `/Brepro` ve provenance
`targetRustflags` alanını birlikte günceller; exact tekrar kanıtı gerekir.
Eş olmayan byte'lar ayrı `yayinlanamaz-surum-farki` tanısında saklanır,
sürüm/kurulum kümesine girmez. Benchmark tarihçesine yeni satır yazılmadı.

K-196 linker/SDK kayıt dilimi hazırdır: release iki klonun gerçek link
komutunu, program path/hash/version ve SDK referanslarını provenance'a
bağlar. Unix `-v`, MSVC `/VERBOSE:LIB` tarifte görünür; Python 3 build kanıtı
aracıdır, runtime bağımlılığı değildir. Eksik kanıt yayımlanmadan reddedilir.
Exact üç platform üretim kanıtı açık; minimum OS/temiz Windows-macOS ve
bütün native C araçlarının kaydı tamamlanmış gösterilmez. Performans
baseline'ı/tarihçe satırı üretilmedi; ADR-045/049 kuralları korunur.

K-199 derleme etkisi: resmî release/offline compiler seçimi exact rustup
executable'ına bağlandı, ambient compiler cache wrapper'ları kapatıldı.
Cache wrapper kullanan çağıranda derleme süresi değişebilir; runtime
profile/iş yükü değişmez. ADR-045/049/history etkisi incelendi; exact
clean kaynak/makine/sample/warmup ölçümü alınmadan performans tarihçesine
yeni satır/baseline yazılmadı. Shared CI yalnız gözlemseldir, hard eşik yok.

K-200 native C macOS deployment bayrağı exact Rust default'una
eşitlendi (yerel SDK 27.0 minos yerine 11.0). Native code generation/
compatibility etkisi vardır; sabit dil iş yükü değişmez. ADR-045/049 ve
performans tarihçesi incelendi; yeni exact clean makine/sample/warmup
ölçümü alınmadan baseline/tarihçe satırı yazılmadı. Shared CI gözlemsel
kalır, hard eşik etkinleştirilmedi.

K-201 verbose Cargo/cc çıktısı ve native araç kimliği sorguları derleme
I/O ve gözlem maliyetini artırır; runtime profili/sabit iş yükü değişmez.
ADR-045/049 ve tarihçe etkisi incelendi; exact clean makine/sample/warmup
ölçümü olmadan benchmark baseline veya izlenen tarihçe satırı yazılmadı.

## K-207 ad ve kapsam maliyeti — exact ölçüm

Başarılı ad çözümlemesi hash üyeliğini kullanır; tam ad listesi yalnız
A001 önerisinde üretilir. Kapsam girişi sıra sınırıdır; çıkış yeni-ad
kaydındaki yalnız yerel adları siler. Dış atamalar ve SymbolId korunur.
26.624 ad oracle kararı, 4.096 iç içe kapsam oracle işlemi ve 728/728
faz kapısı geçti. Incremental parser veya LSP cache eklenmedi.

Aynı M4 Pro/macOS 26.6.2, 24 GiB, Rust 1.93.1 release ortamında,
25 gerçek örnek ve 2 ısınma; üç checkout da ölçümde temizdir:

| Satır | Taban 29be85b p95 | Ad çözümleme 94de420 p95 | Kapsam 9e80b69 p95 |
|---:|---:|---:|---:|
| 2.000 | 227,620 ms | 30,567 ms | 5,207 ms |
| 5.000 | 1.122,488 ms | 175,842 ms | 18,131 ms |
| 10.000 | 5.525,283 ms | 745,695 ms | 53,105 ms |
| 20.000 | 22.169,906 ms | 2.961,638 ms | 165,137 ms |

Ham örnekler/çevre: [taban](incelemeler/k207/before.json),
[ad sonrası](incelemeler/k207/after.json),
[kapsam sonrası](incelemeler/k207/scope-after.json). Otomatik exact TSV
satırları [tarihçededir](performans-gecmisi-v2.tsv); ayrı milestone ve
sample/warmup semantiği korunur. 20k yaklaşık 134 kat hızlandı ve bu
sabit iş yükünde 1 sn hedefi sağlandı. Genel platform/ürün SLA değildir.
Paylaşılan masaüstü gözlemidir; taban sırasında başka derleme ve kısa PG
sorguları çalıştı. Hard eşik yoktur. ADR-045/049 ölçüm sözleşmesi ve sabit
benchmark kaynağı değişmedi; performans tarihçesi etkisi incelendi.

Geçici derleme tamponu için temiz exact 9e80b692f9a0a37cdd8136783b42f2a0056f2478
üzerinde 1800 sn soak geçti: 264.343 golden/çalıştırma ve gerçek LSP döngüsü.
Isınma sonrası derleyici RSS medyanı 8.144→8.160 KiB, LSP 19.088→17.568 KiB;
%10 +32 MiB birlikte büyüme kapısı aşılmadı. [Rapor](incelemeler/k207/scope-soak.md),
[çevre](incelemeler/k207/scope-soak-environment.json),
[tarihçe](soak-gecmisi-v1.tsv). Kısa PG deneyleri/native TLS havuz testi
aynı masaüstünde ayrı süreçlerde yürüdü; karar process RSS üzerindedir.

**Kapsam optimizasyonu dilimi kapalı; K-207 KISMEN:** full didChange sürer,
incremental/cache kapasitesi açıktır. Tarihçe testi eski exact kayıtları
korur; toplam satır sayısı ilerlemeyi engelleyen sabit değildir.

## K-206 native sonuç belleği

Sabit benchmark iş yükü, olcum aracı ve ADR-045/049 eşik sözleşmesi
incelendi; PostgreSQL collector bu sabit workload'da değildir. Native
RSS deneyi ayrı izole kayıt olarak alınır; samples=1/warmup=0 gözlemi
kalıcı benchmark tabanı veya hard CI eşiğine çevrilmez. Driver'ın tek
wire satırı tahsisi uygulama sonucunun 16 MiB sözleşmesinin dışındadır.

K-206 akış toplama dilimi kapalı: source f2ba654, temiz beyan/ölçüm
6463a7f; 731/731 faz ve gerçek native oracle/transaction kabulü geçti.
64×1 MiB sonuçta native süreç RSS 128,77→23,81 MiB, tek 64 MiB satırda
136,77→72,72 MiB; üç vakada sonraki sorgu başarılıdır. Bir örnek/sıfır
ısınma gözlemi, genel RSS garantisi değildir. [Ham kanıt](incelemeler/k206/README.md).
**K-206 KISMEN:** tek wire satırı/driver sınırı ve GB-041 açık kalır.

K-214 geçmiş düzeltmesi: yukarıdaki kaynak referansları anonim dal kimliğine
eşlenmiştir. Ham ölçüm/log/ikili/provenance kayıtları ölçülen özgün SHA
kimliğini korur; bu eşleme yeni ölçüm veya yeni ikili kabulü değildir.

K-218 / ADR-089: explicit `--web-oran-deposu bellek` seçimi yalnız oran
durumunu süreç başına sınırlı Arc/Mutex deposuna taşır. Varsayılan dosya
backend'i ve kalıcı oturum/revoke paylaşımı sürer; ayrı worker/restart için
ortak proxy kotası gerekir. Soak sürücüsü her dönemde 32768 anahtar
doldurup süre dolumuyla temizler; yeni tampon derleyici RSS'ine dahildir.
Sabit benchmark korpusu ve eski performans tarihçesi değiştirilmedi.
Katman sahibi web_guvenligi'dir; bin_soak bu sahibe tek ileri kenar ekler.

K-218 yerel kabul: temiz exact 4e351d34de861425c8a35b6ad1ddda6cd3e42707
kaynağında tek worker 2638, iki worker 5079 istek/sn; aynı betikte eski
master boşta 54/54. M4 Pro/24 GiB/macOS26.6.2/Rust1.93.1/release, tek
tur/sıfır ısınma gözlemidir; yeni hard eşik/taban değildir. 1800 sn soak
32.768 anahtar çevrimini de kapsadı, iki süreç RSS büyümesi %0.
[Ham kanıt ve sınırlar](incelemeler/k218/README.md).

K-219 / ADR-090: kapasite/tahliye ürün yükü ayrı exact kanıtta incelenir; ADR-045/049 sabit benchmark girdisi ve performans-gecmisi-v2.tsv değiştirilmez. Soak her dönemde 32768 kayıt + 4096 tahliye çalıştırır; K-218 iş yüküyle aynı olduğu iddia edilmez. Sonuç [kanıt sayfasında](incelemeler/k219/README.md) kayıtlıdır.

K-220 / ADR-091 etki incelemesi: kaynak toolchain/flags/Cargo graph ve sabit benchmark korpusu değişmez; ADR-045/049 tarihçesine yeni taban yazılmaz. HTTP/JSON verileri çağrı ömürlüdür, immutable ortam listesi 16×64 adla sınırlıdır; yeni cache veya büyüyen kalıcı istemci tamponu yoktur. K-219 soak iş yükü ve eski sonuçlar korunur.

## K-207 — Güncel HTTP master ön incelemesi

[Exact gözlem](incelemeler/k207/http-master-20261014/README.md): temiz c743312 release kaynağında standart aynı-metin ölçümü 3 örnek/2 ısınma, gerçek son literal değişimi 5 örnek/2 ısınma ile yeniden ölçüldü; 20k gerçek stdio p95 165,731 ms. Yeni compiler optimizasyonu, artımlılık kapanışı veya kalıcı benchmark tabanı değildir. Ürün ana dosyası sayısı eksik üretilen katalog nedeniyle iki A010 taşır; hatasız tüm üretim projesi kabulüne çevrilmez. K-207 full didChange ve cache/artımlılık sınırı açık kalır.

## K-226 build kimliği etki incelemesi

Build JSON'u compile-time sabit metindir; response başlığına mevcut
güvenlik başlık tamponunda eklenir. Yeni cache/kalıcı durum veya büyüyen
tampon yoktur. LSP initialize ve HTTP response byte hacmi artar; önceki
exact SHA ölçümü yeni SHA adına taşınmaz. ADR-045/049 tabanı ve performans
tarihçesi korunur; yeni ölçüm yalnız temiz checkpointten exact çevre/örnek
semantiğiyle yazılabilir. İki-clone kabulü farklı bir kapıdır.

## K-237 SMTP tahsis sınırı etki incelemesi

K-237 küçük yanıt için de başlangıçta 16 KiB + 1 bayt String ayırır; eski küçük/geometrik tahsis değişir, sınırsız büyüme kapanır. Yanıt ömürlü tampon cache/kalıcı state değildir. Sabit `olcum` korpusu SMTP transport yürütmez; iş yükü/sample/warmup/toolchain ve immutable performans-gecmisi-v2.tsv aynı kalır. Byte/capacity sayacı benchmark/RSS örneği değildir; p95/RSS iyileşmesi veya yeni taban iddiası yoktur. Gelecek kayıt temiz exact SHA ve ADR-049 tam provenance ister ([ADR-100](../adr/100-smtp-yanit-okuma-siniri.md)).

K-238/ADR-101 yalnız TLS dependency kilit yamasıdır; sabit compiler/LSP
workload, örnek ve ısınma semantiği değişmez. TLS performansı ölçülmüş
sayılmaz; p95/RSS eşliği veya yeni taban iddiası yoktur. ADR-045/049 gereği
immutable tarihçe korunur; yeni kalıcı ölçüm temiz exact yama kaynağı ve
tam makine/Rust/release/sample provenance ister.

## K-255 — P19 gözlemsel checkpoint ölçümü

Temiz exact `021bff47839092706c7698d360ae5face9cd2a19`, Rust1.93.1,
release, macOS26.6.2/AppleM4Pro/24GiB; normal süre metrikleri25 gerçek örnek
ve2 ısınma, tepe RSS ayrı1/0 anlık görüntüdür. Sabit mevcut harness'in
[ham dağılımı](../docs/incelemeler/urunlesme-20261014/k255-lsp-olcum/measurement.json)
ve raporu saklanır. DidChange p95:2k7.490ms,5k18.227ms,10k53.784ms,
20k177.321ms. Kaynak klonu ölçüm öncesi/sonrası temizdir; çıktı klon dışına yazılır.

Yerel diğer derleme/test işleri eşzamanlıdır; gözlemsel checkpoint yeni
adanmış baseline ya da release eşiği değildir. Hard eşik uygulanmadı;
örnek/ısınma semantiği, fixture ve üretim LSP code değişmedi. Sentetik iş
yükünde cache ihtiyacı kanıtlanmadı; gerçek P08 ürün korpusu ve kullanıcı
200ms uçtan uca kabulü açık kalır. ADR-045/049 tedarik ve provenance sözleşmesi
aynıdır. Tarihçe yalnız bu actual run için yeni satır taşır, eski kayıtlar
silinmez. Sonraki kaynaklara bu checkpoint kabulü mal edilmez.

## K-257–K-260 performans ve kaynak etkisi incelemesi

K-257 opt-in request duration/counter ve actual pool observation durumunu sabit
22/8 diziler, doyumlu sayaçlar ve en çok512byte atomic-size nonblocking FIFO
snapshot ile ekler. K-259 kontrol/activation tamponları ve beklemeleri bounded;
K-258 logu PIPE_BUF/nonblocking, tick ve lease lifetime sınırlıdır. Busy/idle/wait
sayaçları veya1000 HTTP denemesi `olcum` bağımsız sample/warmup dağılımı değildir.
Sentetik1000 concurrency1/dört rollover kabulü p95/RSS iyileşmesi ya da genel SLA
kanıtı olarak yorumlanmaz; credential7+2 ve heartbeat35sn de benchmark değildir.

Sabit `olcum` fixture/sample/warmup semantiği bu dalgada değiştirilmedi. Yeni
makine/Rust/release/temiz exact kaynak ve raw dağılım kabulü olmadığından
`performans-gecmisi-v2.tsv` eski satırları ve baseline'ı korunur. Shared CI'da
`--esik-yuzde` kullanılmaz; yeni hard eşik açılmaz (ADR-045/049).
Native counter state ve uzun ömürlü CLI/runtime worker etki incelemesi yeni
exact source1800sn soak ister;900sn host işletim tatbikatı da ayrı bekler.
Önceki kaynak soak veya LSP177.321ms checkpoint'i yeni kaynak adına taşınmaz.

## K-287 editör adayı ölçümü

20.081 satır/40 gerçek dosyalı üretilen proje ayrı bir iş yüküdür. Tek açık
belgede5ısınma/20örnek ilk aday p95 233,586 ms, yaprak AST adayı273,285 ms;
HIR üyeliği doğrusal taramadan sıralı Vec+HashSet'e alınınca19,963 ms oldu.
Kirli aday sonuçları kalıcı benchmark tarihçesine yazılmadı; yeni clean exact
SHA/makine/örnek dağılımı ayrıca gerekir. Açık belge tanılarının otomatik
yenilenmesi sonrası1ve41açıkbelge ayrı ölçülür. ADR-045/049 hard eşik ve
shared CI gözlemsellik politikası aynı kalır; [ADR-145](../adr/145-artimli-editor-analizi-ve-lint.md)
uygulama ve açık artımlı HIR sınırını açıklar.

Açık tüketici tanılarının otomatik yayını eklendikten sonraki kirli aday
release tekrarında aynı20.081 satır/40 birim ve5ısınma/20örnekle tek açık
belge p95 19,754 ms (max19,926; ilk29,627),41 açık belge p95 126,164 ms
(max130,027; tüm belgelerin sırayla ilk açılışı2712,895 ms) gözlendi.
Ölçüm taze grafik/kilit/yükleme/tür analizi ve tanı serileştirmesini içerir;
editör taşıması, UI ve lint açık kipi kapsamaz. Ham başarısız ilk adaylar
korundu; kalıcı performans tarihçesine kirli kaynak sonucu yazılmadı.

### K-295/K-296 kabul yordamı etkisi

K-295 generated dispatcher unit'ini check-only yerine mevcut explicit çalışma
koluna bağlar; önceki S2 boş daemon çalışması performans kanıtı sayılmaz.
K-296 stale-gate kabulüne mevcut bounded, Build-validated HTTP probe'un
doğrudan gözlemini ekler; yeni latency/RSS/throughput eşiği veya production
Supervisor log sıklığı tanımlamaz. ADR-045/049 ve izlenen performans tarihçesi
etkisi incelendi: compiler Rust kaynağı, kanonik benchmark programları,
sample/warmup sözleşmesi ve hard eşik politikası değişmemiştir. Bu yüzden
`performans-gecmisi-v2.tsv` yenilenmez; yeni temiz kaynak ölçümü ayrı yapılır.

## S3 gözlemsel editör ve RSS kabulü

Temiz `66e4149e53451111d153f47283c219079a8d1cab`, Apple M4 Pro/24GiB/macOS26.6.2/Rust1.93.1 release;20.081satır/40birim,5ısınma+20ölçüm:1açıkbelge p95 19,208ms/max20,393,41açıkbelge p95 122,649ms/max125,044. P95 index18 ve max ham20örnekten yeniden hesaplandı. İlk açılış 29,895/2697,012ms;41belge değeri sıralı toplam açılıştır. Fuzz/build sonrası paylaşımlı makine gözlemidir;200ms hard gate, UI/transport/lint veya gerçek ürün SLA'sı değildir.

1800.859579sn soak360örnekte compiler20112→20144KiB,LSP17856→19456KiB; 60sn pencereler ve ısınma sonrası medyanlar bağımsız doğrulandı. ADR045/049 ve performans-gecmisi-v2.tsv incelendi; yeni sabit adanmış koşucu tabanı yazılmadı. [Kanıt](urunlesme-s3-kabul-20261015.md).

## S4 gerçek stdio gecikmesi ve RSS

Exact `4b7dd76ad5e10bdf1b16bded82b3ea20ad55a9e2`, kanonik release `dillsp`;
20.081 satır/40 birim, her kohortta yeni süreç, 5 ısınma+20 örnek. İlk
başarılı `os.write` ile son tam `publishDiagnostics` çerçevesinin okunması
arası ölçüldü; İstemci zamanlaması ve ara çerçeve ayrıştırması gözlemi etkiler; gönderim
öncesi JSON/framing hazırlığı ve son çerçevenin sonraki doğrulaması aralık dışıdır.
Ölçüm dışındaki static completion bariyeri önceki tanı kümesini tamamlar.

| Lint | Açık belge | p50 ms | p95 ms | Max ms |
|---|---:|---:|---:|---:|
| kapalı | 1 | 16,074 | 16,978 | 17,176 |
| kapalı | 41 | 99,957 | 101,454 | 101,509 |
| açık | 1 | 38,488 | 40,458 | 40,605 |
| açık | 41 | 210,934 | 223,698 | 225,407 |

Bu tarihsel S4 koşusunda lint açık/41 belge p95 223,698 ms ile 200 ms hedefi karşılanmadı; izleyen K-298 koşu çifti aşağıda ayrı kaydedilir.

P50=`sorted[9]`, p95=`sorted[18]`, max=`sorted[19]`; ham örneklerden
yeniden hesaplandı. OS/disk cache sıfırlanmadı; paylaşımlı makinenin diğer
yükü değerlendirilmedi. Açılış yayın süreleri toplamı cold-start değildir.
Bu gözlem UI/gerçek ürün/SLA veya 200 ms hard gate değildir. ADR-045/049
ve `performans-gecmisi-v2.tsv` incelendi; yeni sabit performans tabanı ya
da kanonik benchmark metriği yazılmadı. Bu koşu Cargo ignored testini
yürütmez. [S4 yerel kabulü](urunlesme-s4-kabul-20261015.md) ham ölçüm ve kaynak/ikili bağını taşır.

Soak 1800,946 sn/360 örnek: compiler 20112→20032 KiB, LSP 22496→20096 KiB. Isınma sonrası 60 sn
pencere medyanları; %10 ve 32 MiB birlikte aşılmadı. S3 ölçümleri kendi
kaynak kimliğiyle yukarıda korunur.

## K-298 — yeni temiz kaynakta aynı stdio iş yükü

16 Ekim fresh karşılaştırması eski `4b7dd76ad5e10bdf1b16bded82b3ea20ad55a9e2`
ve yeni `a57290f7a1c1fad07cda3f266b2a221f09aa6404` kaynaklarını kendi temiz exact ağaç ve kanonik release
ikili kimlikleriyle ölçtü. Aynı20.081 satır/40 birim, 1/41 belge×lint kapalı/açık,
her kohortta yeni süreç ve 5 saklanan ısınma/20 ölçüm kullanıldı. İki koşunun fixture
dosyaları ve ölçüm driver'ı eş; kaynak/ikili/araç zinciri bağı
[kabul raporundadır](urunlesme-k298-kabul-20261016.md).

| Lint | Belge | Önce p50/p95/max ms | K-298 p50/p95/max ms |
|---|---:|---|---|
| kapalı | 1 | 15,281333 / 16,024958 / 16,038833 | 14,936291 / 15,597958 / 15,768666 |
| kapalı | 41 | 96,558000 / 97,795333 / 98,900166 | 89,578375 / 91,896500 / 94,612625 |
| açık | 1 | 36,560084 / 37,885125 / 37,964250 | 36,136750 / 37,204458 / 37,387791 |
| açık | 41 | 202,703958 / 204,880125 / 205,722375 | 186,008333 / 189,885667 / 190,114958 |

Yeni dört p95 de 200 ms altında; en ağır kohortta 204,880125→189,885667 ms ile
%7,32 düşüş gözlendi. Max 190,114958 ms ayrı örnek istatistiğidir; genel üst sınır
vaadi değildir. Eski S4'ün 223,697750 ms'si bu fresh çiftin yüzde tabanı yapılmadı.
p50=`sorted[9]`,p95=`sorted[18]`,max=`sorted[19]`; bağımsız ham doğrulayıcının iki kaynak koşusu
kaynak başına 80 ölçüm/20 ısınma editini ve 63 dosya manifestini yeniden doğruladı.

Makine macOS 26.6.2 / Apple M4 Pro / 24 GiB, Rust 1.93.1, Python 3.13.3, shared;
OS/disk cache sıfırlanmadı. Sahipli ağır işler kapandıktan en az 60 saniye sonra iki
kaynak sırayla ölçüldü; diğer görevlerin yükü değerlendirilmedi. İlk başarılı
write→son tam tanı çerçevesi aralığı ve ölçüm dışı completion bariyeri değişmedi.
İstemci zamanlaması/ara ayrıştırma gözlemi etkiler; gönderim öncesi framing ve
son çerçevenin sonraki doğrulaması ölçüm dışıdır.

`threshold_ms=null`, `hard_200ms_gate_applied=false` ve observation-only korunur.
ADR-045/049 gereği `performans-gecmisi-v2.tsv` yeni adanmış taban almaz.
İki ek Cargo sahibinden eski in-process LSP koşusu delivery ile çakıştığı için
yalnız işlevsel kabul; onun 17,896750/103,663000 ms p95'i bu karşılaştırmaya
katılmaz. Aynı temiz SHA'da ikinci RSS koşusu 1801,116786 saniye, 360 ham örnek
ve compiler/LSP için ayrı ayrı 24.072 dönemle geçti. Isınma sonrası ilk/son
pencere üst medyanı compiler 20.112→20.016 KiB (büyüme sıfıra sınırlanınca %0),
LSP 19.776→20.800 KiB (+1024 KiB, yukarı yuvarlanmış %6). %10 ve 32 MiB'ı
birlikte aşma sınırı oluşmadı. Özgün controller exit0/reaped ve ek saat denetimi
geçti; ilk saat ayrışmalı koşu final sürekli kabulden ayrı tutuldu.
Aynı exact kaynak RC2 dört explicit ASan hedefinde 1801’er saniye, Miri2+1 ve
tam RC kapısında 131 Cargo grubu/998 başarılı/0 başarısız/25 atlanan ile geçti.
K-298 dar kabulü kapalıdır; son belge kapısı takip commit’inin koşuludur. Gerçek IDE işlev kabulü
UI gecikmesi değildir; P19 ürün/UI/HIR/genel SLA kapsamıyla kısmi kalır.

## K-336 — Çok işçi profili gözlemi

Yeni CLI profili (ADR-161) sabit `olcum` korpusunu, örnek/ısınma semantiğini
ve `performans-gecmisi-v2.tsv` tabanını değiştirmez. W2 kabulü ayrı gözlemsel
iş yüküyle ölçülür: [K-336 kanıtı](incelemeler/k336/README.md). Yönetici
sabit boyutlu yuva dizisi tutar; derleyici/LSP önbelleği ya da büyüyen tampon
eklenmediğinden ADR-069 soak koşusu gerekmez. Shared CI'da eşik yoktur.

## Yorumlayıcı kopya maliyeti — değişken ve sözlük okuması (7 Aralık 2026)

Canlı bir sitenin yerel `sample` profilinde ayırıcı + memmove + kopya öz
sürenin ~%40'ıydı; `deger_sinirini_denetle`/`ortama_yaz` %12,9 kapsayıcı.
[ADR-171 eki](../adr/171-heap-zarfi-iadesi.md) iki kopyayı daraltır: sözlük
değeri ve üyelik okuması düz değişken kaynağı ödünç alır; düz değişken
okuması, etkin zarf canlı her değeri saymışsa saklı değeri yeniden ölçmez.
Anlam, tanı ve C024 sınırı aynıdır.

Gözlemsel mikro ölçüm: aynı makinede `fc751a75` (önce) ve bu dalın kirli
ağacından (sonra) `cargo build --locked --release --bin dil`; her vaka 1
ısınma + 5 örnek, süreç başlatma dahil duvar saati medyanı (saniye). Her
program N öğeli kabı kurar, sonra 20.000 kez okur:
`sözlük` = `d tablonun "k5" değeri olsun`, `üyelik` = `tabloda "k5" varsa`,
`değişken` = `kopya liste olsun` (N öğeli liste).

| Vaka | N=10 | N=100 | N=1.000 | N=10.000 |
|---|---|---|---|---|
| sözlük önce | 0,027 | 0,070 | 0,496 | 4,815 |
| sözlük sonra | 0,018 | 0,017 | 0,020 | 0,114 |
| üyelik önce | 0,034 | 0,120 | 0,975 | 9,542 |
| üyelik sonra | 0,016 | 0,017 | 0,019 | 0,113 |
| değişken önce | 0,019 | 0,030 | 0,136 | 1,237 |
| değişken sonra | 0,018 | 0,028 | 0,121 | 1,065 |

Okuma maliyeti artık sözlük boyundan bağımsızdır; N=10.000'deki kalan süre
kabı kuran 10.000 doğrusal anahtar eklemesidir (arama `Vec` üzerinde
doğrusal kalır). Üyelik eskiden değişkeni iki kez kopyalıyordu. Değişken
okumasında kopya kalır (değer semantiği), yalnız ikinci ölçüm düşer
(N=10.000'de ~%14). Okuma başına ayrılan baytın kap boyundan bağımsızlığı
zamanlamadan ayrı olarak `sozluk_okuma_bellek_testi` sayan ayırıcısıyla
deterministik sınanır.

Depo aracı (`olcum`, aynı makine, kirli ağaç, sırayla): `yurutme_gecikmesi`
(100 bin turluk `toplamı 1 artır` sayacı) p50 `--hizli` 26,474→27,185 ms,
`--tur 11` 25,659→27,462 ms (ikinci sonra koşusu 27,360 ms). Bu iş yükü
değişen yolları (değişken ifadesi, sözlük okuması) yürütmez; aynı programın
2 milyon turluk CLI hâli dönüşümlü 9 örnekte 0,447→0,454 sn (+%1,6), değişken
okuyan 1 milyon turluk sayaç 0,585→0,574 sn verdi. Fark kod yerleşimi ya da
paylaşımlı makine gürültüsüyle ayrıştırılamadı; iyileşme ya da gerileme iddiası
yoktur, temiz exact koşuda yeniden bakılmalıdır. Diğer `olcum` satırları
(parse/typecheck/HIR/LSP) değişmeyen kodu ölçer.

ADR-045/049 etkisi: sabit `olcum` korpusu, örnek/ısınma semantiği, araç ve
eşik sözleşmesi değişmedi. Ölçüm kirli ağaçtan alındığı için
`performans-gecmisi-v2.tsv` yeni satır almadı; kalıcı kayıt ancak temiz exact
commit checkout'unda yazılır. Önbellek, kalıcı durum ya da uzun ömürlü tampon
eklenmediğinden ADR-069 soak koşusu gerekmez. Makine macOS / Apple M4 Pro,
shared; diğer yük değerlendirilmedi.
