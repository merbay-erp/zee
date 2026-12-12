# zee proje çalışma kuralları

## Dokümantasyon tazelik kapısı

Her kod/grammar/araç/güvenlik davranışı işi, ilgili Markdown belgeleriyle aynı
toplu commit içinde tamamlanır. “Kod şimdi, belge sonra” kabul edilmez.

Her işin sonunda etki alanına göre şu dosyalar gözden geçirilir ve gerekenler
güncellenir:

- `spec/` — çalışan normatif davranış;
- `rfcs/` ve `rfcs/README.md` — kararın gerekçesi, kapsamı ve durumu;
- `adr/` ve `adr/README.md` — mimari/güvenlik sınırı;
- `docs/hata-katalogu.md` — yeni/değişen kullanıcı tanıları;
- `docs/surumler.md` — kullanıcıya görünen değişiklik ve göç yolu;
- `docs/v1-surum-kapilari.md` — kapı gerçeği ve eksik kanıt;
- `docs/master-plan.md` — gerçekleşen kapasite ile açık iş ayrımı;
- kök `README.md` ve öğretici rehberler — güncel özellik seviyesi/komutlar.

Bir dosyanın değişmemesi de bilinçli etki incelemesinin sonucu olmalıdır.
Gerçeklenmeyen özellik belgeyle tamamlanmış gösterilemez; kısmi gerçekleme
“açık” sınırıyla yazılır. İlgili karar, spec, olumlu/olumsuz test ve belgeler
birlikte yoksa iş tamamlanmış sayılmaz ve commit alınmaz.

`compiler/tests/katalog_testi.rs` kaynak tanılarıyla hata kataloğunu birebir;
`compiler/tests/dokuman_tazelik_testi.rs` RFC/ADR/spec indekslerini, yerel
Markdown bağlantılarını, `docs/kanit-haritasi-v1.tsv` kapsamını ve README canlı
sayı bloğunu doğrular. Test/golden/tanı/RFC/ADR/spec sayısı değişince kökten
elle arama yapılmaz; `cd compiler && cargo run --bin depo_sayilari -- --yaz`
çalıştırılır. Toplu commit öncesi katalog ve tazelik kapıları çalıştırılır.
Rust kaynakları ayrıca `cd compiler && cargo fmt --all -- --check` kapısından
geçer; kanonik biçim borcu kod değişikliğinden ayrı bırakılmaz.
Kalıcı benchmark tarihçesi yalnız temiz exact commit checkout'unda üretilir;
tam Git SHA, ayrı milestone, OS/CPU/RAM/Rust/release profili ve gerçek
örnek/ısınma semantiği olmadan `docs/performans-gecmisi-v2.tsv` değiştirilemez.
Test ekleyen ya da taşıyan iş, `cd compiler && cargo run --locked --bin
faz_test_matrisi -- --denetle --rapor target/faz-test-matrisi.md` kapısından
geçer. Her gerçek Cargo/libtest vakası tam bir birincil faz sahibi olmalı;
fuzz/conformance/regresyon, aşağı akış ve seçici düzeyi `ek_kapsam` ilişkisi
aynı değişiklikte güncel kalmalıdır. Ek kapsam dosya adından tahmin edilmez;
yalnız test grubunun gerçekten yürüttüğü diğer fazlar yazılır.

Performans davranışı veya sabit iş yükü değişikliği
`docs/performans-gecmisi-v2.tsv`, `docs/olcumler.md` ve ADR-045/049 etkisini aynı
committe inceler. Shared CI ölçümü gözlemseldir ve `--esik-yuzde` taşıyamaz;
hard eşik yalnız sabitlenmiş adanmış benchmark koşucusunda açıkça
etkinleştirilebilir. Yeni taban, exact kaynak commit'i, makine/araç zinciri ve
gerçek sample/warmup dağılımı incelenmeden izlenen tarihçeye yazılmaz.

Production Rust modülü veya iç bağımlılığı değişen iş
`compiler/tests/fixtures/katman-mimarisi-v1.tsv`, ADR-046 ve
`docs/katman-mimarisi.md` etkisini aynı committe inceler. Fixture yalnız
`cargo test --locked --test katman_mimarisi_testi` farkını susturmak için
yenilenmez: sorumluluk sahibi ve temel→adaptör yönü önce değerlendirilir.
Yeni/kayıp üst sahip, eklenen/kaldırılan exact kenar ve ters katman geçişi
committen önce kapıyı geçmelidir.

Production bağımlılık graph'ı ayrıca `bagimlilik_cevrimi_testi` kapısından
geçer. Yeni sahipler-arası SCC eklenemez. Zorunlu geçici istisna
`izinli-katman-cevrimleri-v1.tsv` içinde exact üyeler, ayrıntılı gerekçe,
ISO son tarih ve kaldırma K-işi olmadan kabul edilmez; kaybolan ya da süresi
dolan izin aynı committe temizlenir.

`compiler/src` altına `unsafe` ekleyen, kaldıran ya da taşıyan iş aynı committe
`compiler/tests/fixtures/unsafe-envanteri-v1.tsv` satırını sınıfı ve
açıklamasıyla günceller; her blok hemen üstünde `// SAFETY:` gerekçesi taşır
(K-463, `docs/unsafe-envanteri.md`). Gerekçesiz blok clippy kapısında,
kayıtsız kullanım `mimari_sinir_testi` içinde reddedilir.

GitHub workflow `uses:` satırları yerel action dışında yalnız 40 haneli
immutable commit SHA kullanır. Yeni/yükseltilen action aynı committe
`docs/github-actions-pinleri-v1.tsv` içindeki sürüm, SHA ve resmî kaynak
kaydını günceller; Dependabot PR'ı otomatik merge edilmez. Toplu committen
önce `tedarik_kapisi_testi` bu birebirliği denetler.

Her compiler bug düzeltmesi ayrıca `regression/<faz>/` altında tek arızaya
indirgenmiş bir `.dil` kaynağı ve `regression/v2.tsv` içinde K-kimliği,
`fixed_by`, mümkünse `introduced_by`, `guaranteed_since`, faz, kip, beklenen
tanı+kesin span, exit ve çıktı kaydı bırakır. Düzeltme commit'i önce alınır;
manifestin `fixed_by` alanı bu exact tam SHA'yı izleyen committe kaydeder. Bu kayıt olmadan
bug düzeltmesi tamamlanmış ya da commitlenebilir sayılmaz. Korpus sözleşmesi
`docs/semantic-regresyon-korpusu.md` ve ADR-044'tedir. Var olan vaka kimliği,
K-kimliği veya yolu silinmez/yeniden kullanılmaz; CI bunu Git tabanına karşı
`scripts/semantic-regresyon-korugu.sh` ile denetler.

`3d92d39c6c85a7c137291c951955f10a0862cae9` sonrasındaki her
`compiler/src` commit'i, başlığından bağımsız olarak
`docs/compiler-degisiklik-beyanlari-v1.tsv` içinde tam SHA, semantic sınıf ve
en az 40 karakterlik gerekçe taşır. `semantic-bugfix` exact `fixed_by` sahibi
regression vakasına; `semantic-change` var olan `spec/`, `rfcs/` veya `adr/`
kanıtına bağlanır. `maintenance` yalnız `kanıt=-` ve semantic davranışın neden
değişmediğini açıklayan gerekçeyle geçer. Kaynak commit'i önce, beyan ve
gerekiyorsa fixture/provenance commit'i sonra alınır; commit mesajı muafiyet
veya güvenlik sınırı değildir.

K-160A sonrasında aynı kaynak commit'i ayrıca
`docs/core-freeze-beyanlari-v1.tsv` içinde `maintenance`, `bugfix`, `security`,
`correctness` veya `dogfood-change` sınıfı taşır. `semantic-change` yalnız
kanıtlı dogfood, security veya correctness sınıfıyla geçebilir.
`dogfood-change`; ürün kimliği, K-işi, depo içi reproducer, etkilenen gerçek
proje dosyası, en az 40 karakterlik minimalite gerekçesi ve ADR/spec/RFC yolu
olmadan kabul edilmez. Toplu commit öncesi
`scripts/core-freeze-korugu.sh <taban>` çalıştırılır.

Fuzz workflow'u coverage korpusunu yalnız cache'te bırakamaz; her hedefin koşu
sonu korpusu `zee-fuzz-corpus-artifact-1` SHA-256/run/commit manifestiyle 90
günlük artefakta gider. İndirilen seed doğrulanıp küçültülmeden, stable
replay/regresyon kanıtı ve insan review'u olmadan `compiler/fuzz/corpus/`
altına alınmaz.

Release-candidate fuzz kapısı aynı kaynak commit'inde `lexer_parser`,
`morfoloji`, `http_istegi`, `dns_yaniti` (K-390), `dkim_imza_girdisi`, `dkim_anahtari` (K-419), `x509_spki` (K-411), `kodlama` (K-412), `psl` (K-418), `posta_akisi`, `postgresql_teli`, `tls_oturumu` (K-435) ve `wasm_abi` hedeflerini 30–60 dakika explicit
AddressSanitizer ile çalıştırır; crash, timeout veya sanitizer bulgusu kapıyı
kırar. Seçili saf çekirdek Miri testleri de geçmeli ve exact çevre/sonuç
`docs/fuzz-rc-gecmisi-v1.tsv` dosyasına aynı toplu committe eklenmelidir.

Rust gömme kullanıcılarına destek sözü yalnız `dil::api::v1` facade'ıdır.
Yeni export `public_api_testi` exact allowlist'i ve SemVer politikasıyla aynı
değişiklikte bilinçli açılır; internal kök modül işaretlenmeden public bırakılamaz.

Kalıp kelimesi, koşul yüklemi, CLI komutu, biçim/profil/ABI/API kaydı ve tanı
kodu K-167/ADR-064 uyumluluk yüzeyidir. Ekleme aynı committe
`compiler/tests/fixtures/dil-yuzeyi-v1.tsv` içinde `aktif` satırı ve giriş
sürümü taşır; kaldırma/yeniden adlandırma önce `docs/deprecation-kayitlari-v1.tsv`
içinde süreli `DEP-NNN` kaydı, kaldırma commit'inde fixture mezar taşı ve
tanı+öneriyi kanıtlayan regression vakası ister. Etiket sonrası Cargo sürümü
bir sonraki `-dev` serisine çekilir; `uyumluluk_testi` toplu commit kapısıdır.

`spec/` altında normatif madde (ZORUNLU/ZORUNDA/YASAK/TANIMLI/AÇIK işaretli
paragraf, liste öğesi ya da başlık) ekleyen, değiştiren veya kaldıran iş aynı
committe `docs/spec-madde-kaniti-v1.tsv` içinde exact `<dosya>::<işlev>`
kanıtını günceller ve `cd compiler && cargo run --locked --bin spec_drift --
--rapor-yaz` ile raporu yeniler; `--denetle` kayıtsız/bayat madde, kayıp test
işlevi ve bayat raporu reddeder (K-171/ADR-065). Kısmi madde açık gerekçe ister.

Güvenlik bulgusu, düzeltmesi ya da bilinçli güvenlik sınırı aynı committe
`docs/guvenlik-bulgulari-v1.tsv` içinde ardışık `GB-NNN` satırı taşır
(K-170/ADR-066). Açık bulgu yalnız orta/düşük olabilir ve hedef K-işi ister;
kritik/yüksek bulgu aynı dalgada kapanmadan CI ve sürüm etiketi geçmez.
`bash scripts/guvenlik-kapisi.sh --surekli` tedarik kapısıdır; etiket öncesi
`--surum-adayi` exact HEAD RC fuzz kanıtı, clippy ve tam test ister.

`dogfood/` altına eklenen her `.dil` kaynağı aynı committe `dogfood/korpus-v1.tsv`
içinde ürün, kaynak işi/dilimi, kip, beklenti ve exact çıktı/tanıyla kayıtlıdır
(K-172/ADR-067); korpus yalnız gerçek ürün sürtünmesinden büyür, tasarım örneği
golden'a, düzeltilmiş bug `regression/`e gider. Depo içi ürün (`kanit-ozeti`
K-164/ADR-072, `kelime-avi` K-179/ADR-074) tek `proje` vakasıyla kapsanır;
yeni üründe her sürtünme önce K-164 kataloğuyla karşılaştırılır, tekrar eden
sınıf K-164 kimliğiyle anılır ve iki üründe tekrar backlog tasarım maddesi olur; kayıt defteri ya da ürün kaynağı
değişince `cd compiler && cargo run --locked -- çalıştır ../dogfood/kanit-ozeti/kaynak/ana.dil`
ile `docs/kanit-ozeti.md` aynı committe yenilenir, bayat sayfa CI'ı durdurur.
Ürünün Rust/Go eşdeğerleri (K-165/ADR-073) aynı sayfayı bayt bayt üretmek
zorundadır; çıktı sözleşmesi değişen iş üçünü birlikte günceller ve
`scripts/dogfood-karsilastirma.sh` ile tarihçeye yeni satır yazar.

Sürüm ikilisi yalnız `scripts/surum-artefakti.sh` ile üretilir (K-168/ADR-068):
iki temiz klonda eş SHA-256 olmadan artefakt yoktur; SBOM, provenance ve imza
`surum_artefakti` ikilisinden gelir. Derleme bayrağı, toolchain ya da
bağımlılık değişen iş betiği ve SBOM/provenance beklentilerini aynı committe
inceler.

Derleyici ya da LSP'ye önbellek, kalıcı durum veya uzun ömürlü tampon ekleyen iş
`cargo run --locked --release --bin soak -- --sure-sn 1800` koşusunu yeniden
ister (K-173/ADR-069); tarihçe yalnız temiz ağaçtan exact SHA ile yazılır ve
ısınma sonrası RSS büyümesi %10 + 32 MiB'ı birlikte aşarsa iş tamamlanmış sayılmaz.

Editör açıklaması, hata kataloğu, golden örnek, karşı örnek, spec başlığı ya da
dil sürümü değişen iş aynı committe `python3 scripts/dil-referansi.py --yaz` ile
makine okunur referansı yeniler (K-442); bayat dosya CI'ı durdurur.

Tanı üreten ya da parser kurtarmasını değiştiren iş aynı committe
`cd compiler && cargo run --locked --bin tani_kalitesi -- --rapor-yaz` ile raporu
yeniler; `--denetle` sık hata sınıflarında öneri %100, işaret ≥ %90 ve gürültü
≤ 2/4 ister (K-166/ADR-070). İhlal yalnız gerekçeli ve K-işli istisnayla geçer.

Sürüm günü sırası `docs/surum-runbook.md`tedir (K-169/ADR-071); kurulum yalnız
`SHA256SUMS` doğrulamalı `scripts/kur.sh`/`kur.ps1`, kaldırma yalnız manifestli
`kaldir.sh`/`kaldir.ps1` ile yapılır. Artefakt dosya kümesi ya da betik
sözleşmesi değişen iş `kurulum_testi` ve tatbikat workflow'unu aynı committe
günceller.

## V1 öncesi iş sırası

K-160/K-160A/ADR-059 sonrasında core freeze makinece etkindir: **Yeni compiler özelliği
varsayılan olarak reddedilir; gerçek dogfood ihtiyacı kanıtlanmadıkça core
genişletilmez.** Dogfood bugfix ile security/correctness işi yapılabilir. API
kırılması gerçek ürün kanıtı; grammar değişikliği çok yüksek eşik ister. Ürün
ihtiyacı → minimal değişiklik → regression → ADR/spec zinciri aynı değişiklikte
kurulmadan merge edilmez.

Dogfood kaynaklı compiler değişikliğinde ürün `docs/dogfood-projeleri-v1.tsv`
kaydında etkin olmalı; exact harici provenance ve repo içi kanıt kökü
korunmalıdır. Freeze beyanındaki K-işi gerçek backlog/günlük kaydına, etkilenen
Zee dosyası kayıtlı ürün köküne ve karar belgesi K-işi ya da ürün kimliğine
bağlanır. Reproducer'ın ürün ihtiyacına gerçekten karşılık geldiği insan
review'unda ayrıca doğrulanır.

Bağlayıcı sıra `docs/oncelikli-backlog.md` içindedir. P0 compiler/dil omurgası
kapanmadan yeni dil özelliği varsayılan olarak öne alınmaz. Başlamış atomik bir
correctness/güvenlik dilimi önce kod+test+belgesiyle kapatılır; ardından sıradaki
iş B-001'den başlayarak backlog bağımlılıklarına göre alınır. Tamamlanan her
madde aynı committe backlog durumunu ve kapanma kanıtını günceller.

## Resmî site sürüm notları

Kullanıcıya görünen her dil/site değişikliği aynı işte `docs/surumler.md`
içine tarih, geliştirme/yayın durumu, davranış ve gerekiyorsa göç adımıyla
kaydedilir. Yeni kayıtlar üstte tutulur, geçmiş silinmez. Resmî site
`/belge/surumler/` sayfası bu tek kaynaktan üretilir. Site değişikliğinde
`dogfood/zeedili-com/README.md` yayın kapısı sırası izlenir;
`surum-notlarini-denetle.py --denetle` geçmeden dağıtım yapılmaz.
