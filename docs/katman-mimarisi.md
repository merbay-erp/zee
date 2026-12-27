# Production katman ve bağımlılık yönü

K-149/ADR-046, fiziksel satır bütçesinin yanına gerçek modül bağımlılığı
kapısını koyar. Amaç yalnız küçük dosya değildir: parser semantic/runtime
ayrıntısını, checker runtime/adaptör ayrıntısını, runtime parser/checker/LSP
ayrıntısını ve LSP compiler iç geçişlerini doğrudan bilmemelidir.

## Katman yönü

K-226 `surum` temel sahibi yalnız deterministik build sabitleri/sunumudur;
CLI ve LSP temele bağımlanır. Host Git sorgusu build betiğindedir, çalışan
dil/lexer/checker katmanına girmez. ADR-093 ve exact fixture bu eklenen sahibi
ve iki kenarı kaydeder; internal module desteklenen api::v1 export değildir.

| Katman | Doğrudan bağımlanabileceği katmanlar |
|---|---|
| `temel` | `temel` |
| `model` | `temel`, `model` |
| `altyapi` | `temel`, `model`, `altyapi` |
| `sozdizimi` | `temel`, `model`, `altyapi`, `sozdizimi` |
| `semantik` | önceki dört katman + `semantik` |
| `proje` | temel→semantik + `proje` |
| `web` | temel/model/altyapı + proje + `web` |
| `runtime` | bütün ürün alt katmanları + `runtime` |
| `adapter` | ürün katmanlarının tamamı ve adaptörler |
| `muhendislik` | bütün katmanlar; ürün kodu buna bağımlanamaz |

Bu yön tek tek Rust dosyalarının sırasını değil sorumluluk seviyesini anlatır.
Aynı `proje` kümesindeki paket/registry/yayın koreografisi bu kararla
çevrimsiz ilan edilmez; mevcut doğrudan kenarlar ayrıca exact tabanda
görünürdür. Katmanlar arası ters kenar ise tabana yazılsa bile reddedilir.

## Makine-okunur sahiplik

[`katman-mimarisi-v1.tsv`](../compiler/tests/fixtures/katman-mimarisi-v1.tsv)
37 production sahibinin katmanını, bütün doğrudan iç bağımlılıklarını ve tek
cümlelik sorumluluğunu taşır. Kapsam şunların tamamıdır:

- `lib.rs`, bütün kök kitaplık modülleri ve alt modülleri;
- `main.rs` ile `cli/` tek `dil_cli` adaptörü;
- `dillsp` ürün adaptörü;
- depo sayısı, faz matrisi, işlev eğilimi ve performans gözlemi mühendislik
  ikilileri.

Yeni `.rs` dosyası mevcut üst sahibine girer. Yeni kök modül veya ikili yeni
sahip satırı ister. Test-only `testler.rs` dosyaları ile `#[cfg(test)]`
öğeleri production kenarı sayılmaz; hedefe özgü production kodlarının birleşik
kenarları ise bütün Tier-1 platformlar için korunur.

`katman_mimarisi_testi` Rust yorumlarını, iç içe blok yorumlarını, normal/byte/
raw metinleri ve karakter sabitlerini token akışından çıkarır; yaşam sürelerini
kodla karıştırmaz. `crate::`, `dil::`, toplu `use` ve doğrudan bilinen modül
yollarını toplar. `crate`/`dil` kökünü takma adla gizlemek reddir. Kök public
derleme, proje-yükleme ve runtime sembolleri kavramsal sahiplerine eşlenir;
bilinmeyen kök sembolü `lib` cephesine gider ve aşağı katmanda ters kenar olur.

Kapı üç ayrı drift'i durdurur:

1. kaynak ağacındaki sahiplerle fixture birebir değilse yeni/kayıp modül;
2. bulunan doğrudan kenarlar exact, sıralı bağımlılık tabanından farklıysa
   eklenen veya kaldırılan bağımlılık;
3. exact taban güncellense bile kaynak→hedef katmanı izinli yönde değilse
   ters katman bağımlılığı.

## Çevrim kapısı

K-150/ADR-047 exact graph üzerinde SCC hesabını ayrıca zorunlu yapar. Katman
yönünün izin vermesi çevrimi kabul ettirmez. Yeni sahipler-arası SCC reddedilir;
artık graph'ta bulunmayan allowlist kaydı da bayat izin olarak kapıyı kırar.

İlk incelemedeki `tani ↔ kaynak_sinirlari` çevrimi bağımlılıksız
`tani_politikasi` bütçesiyle; `cozumleyici ↔ hir` çevrimi ortak private
`semantic_model` tür sahibiyle kırıldı. `cozumleyici::Tur` public yolu yeniden
dışa aktarımla uyumludur, HIR artık checker sahibini tüketmez.

K-160/ADR-059 son kalan paket çevrimini gerçek sahiplik ayrımıyla kaldırdı:
`paket_modeli` davranışsız veri sözleşmesi, `paket` çözüm kararı, `registry`
taşıma/protokol, `artefakt_dogrulama` güven ve kurulum, `yayin` üst seviye
orkestrasyon sahibidir. Model production davranışına bağımlı değildir;
verification paket/registry/yayın sahibini çağırmaz; registry artefaktı
verification'a devreder; resolver taşıma ve imza ayrıntısını bilmez. Eski
`tedarik` cephesi K-167/ADR-064 ile kaldırıldı (DEP-004); kurulum katmanı
`artefakt_dogrulama/kurulum.rs` altındadır.

Güncel production graph'ta SCC sayısı ve
[`izinli-katman-cevrimleri-v1.tsv`](../compiler/tests/fixtures/izinli-katman-cevrimleri-v1.tsv)
izin sayısı sıfırdır. Yeni çevrim veya yeni izin CI'ı durdurur; C001
silinmiştir. Gelecekte zorunlu bir istisna doğarsa tanı kodlarıyla karışmayan
`SCC-NNN` kimliği kullanılır; tarihsel C001 kayıtları yeniden adlandırılmaz.

## K-410: `kodlama` temel katmanda

RFC-0043'ün tek iç base64 uygulaması `kodlama` hiçbir iç modüle bağımlı
olmayan saf bir ilkeldir; `altyapi`dan `temel` katmana alındı. Böylece
temel `guvenlik` (gizli değer `zee1:` biçimi) ve altyapı `eposta` (RFC
2047, MIME, AUTH PLAIN) kendi kopya kodlayıcı/çözücüleri yerine aynı katı
uygulamayı kullanır (`guvenlik → kodlama`, `eposta → kodlama`); CLI'nin CSP
özet kodlayıcısı da aynıdır. Katman kuralları (ADR-046) değişmedi; yeni SCC
ve ters kenar yoktur (ADR-046 K-410 eki).

## K-149'da temizlenen iki ters kenar

- FIPS 180-4 `sha256_hex`, paket modülünden temel `guvenlik` sahibine taşındı.
  Böylece morfoloji profil parmak izi artık `sozdizimi → proje/paket` ters
  bağımlılığı kurmaz; paket, registry, artefakt doğrulama, web ve IO izi aynı temel ilkeyi
  tüketir.
- Gregoryen gün↔tarih algoritması runtime'dan yeni temel `zaman` sahibine
  taşındı. Tedarik zinciri RFC 3339 zamanı için runtime'a bağımlanmaz;
  yorumlayıcı ve CLI aynı yardımcıyı kullanır. Eski
  `yorumlayici::gunlerden_tarih_utc` yolu geriye uyumlu yeniden dışa aktarılır.

Güncel graph ayrıca şu sınırları makinece gösterir: `ayristirici` semantic/HIR/
runtime'a; `cozumleyici` runtime/LSP'ye; `yorumlayici` lexer/parser/checker/LSP/
WASM'a; `lsp` lexer/parser/checker/runtime'a doğrudan bağımlı değildir.

## K-398 kenarı

`ayristirici → morfoloji` (ikisi de `sozdizimi`): parametre satırı bağlama
adını `morfoloji::baglama_koku` ve `kok_adaylari` ile seçer (ADR-175).
Morfoloji yalnız `guvenlik` temeline bağlıdır; yeni SCC yoktur, ters katman
geçişi yoktur.

## K-406 kenarı

`ayristirici → icerik_turu` (`sozdizimi` → `altyapi`): türlü metin yanıtının
(`… metnini "<tür>" türünde gönder`) tür literali derlemede kapalı içerik türü
kaydının metin alt kümesine karşı denetlenir (ADR-163 eki). `icerik_turu`
bağımlılıksız saf tablodur; yeni SCC ve ters katman geçişi yoktur.

## K-459 kenarı

`ayristirici → kodlama` (`sozdizimi` → `temel`): `"…" onaltılık baytları`
değişmezinin biçimi derlemede `kodlama::onaltilik_coz` ile denetlenir
(ADR-185). Çalışma anı aynı işlevi kullandığından değişmezin kuralı tek yerde
durur. `kodlama` bağımlılıksızdır; yeni SCC ve ters katman geçişi yoktur.

## K-450 sahibi

`http_sonucu` (`temel`) giden HTTP isteğinin yanıt ve hata sınıfı türlerini
taşır; `ag_istemcisi`, `yorumlayici` ve `dil_cli` ona, o yalnız `zaman`a
bağlıdır. Tür WASM derlemesinde de gerektiği için native `ag_istemcisi` içinde
duramaz. Yeni SCC ve ters katman geçişi yoktur.

## K-452 kenarı

`postgresql → kodlama` (`altyapi` → `temel`): JSON biçimli okuma hücreyi tek
kanonik JSON yazıcısıyla verir. Yeni SCC ve ters katman geçişi yoktur.

## K-444 sahibi

`posta_ailesi` altyapı katmanındadır ve yorumlayıcının posta altyapısına tek
kapısıdır. `yorumlayici → dkim_imza, dkim_kripto, eposta, kamu_son_ekleri`
kenarları `yorumlayici → posta_ailesi` olur; `dil_cli` ve `wasm_api` aynı trait'i
gerçekler. Ters kenar ya da çevrim yoktur (ADR-183).

## K-460 sahibi

`kripto_ailesi` altyapı katmanındadır: kriptografik rastgeleliğin IO arayüzü
(`KriptoIo`) ve boy tavanı buradadır. `GirdiCikti` bu aileyi üst trait olarak
taşır; `dil_cli` ve `wasm_api` aynı trait'i gerçekler, kenar yalnız
`kripto_ailesi → guvenlik` yönündedir. Saf ilkeller (özet, sabit zamanlı
karşılaştırma) IO değildir ve aileye girmez (ADR-189, ADR-183 kuralı).

## K-404 oturum iptalinin sahibi

`web_guvenligi` oturum nesillerini, toplu iptali ve telafiyi aynı depoda
yönetir. `cozumleyici/etki/yerlesik.rs` yalnız yerleşik işlem tablosundan
yazma etkisini alır. `GirdiCikti` tekil oturum ve kullanıcı hedeflerini
`OturumIptali` ile ayırır. İşlev sayısı ve sahipler arası kenarlar
değişmez. [ADR-079](../adr/079-erp-oturum-listeleme-ve-iptal.md).

## K-464: `main.rs` haritası ve satır bütçesi

`compiler/src/main.rs` 8.055 satırdır ve derleyicinin en büyük dosyasıdır.
Bölünmedi; önce büyümesi durduruldu:
`mimari_sinir_testi::kok_faz_dosyalari_yeniden_sismez` dosyayı 8.100 satırda
tutar. Yeni komut, yeni IO ailesi ya da yeni web yolu `cli/` altında kendi
dosyasına girer (bugün `main.rs` 24 alt modül bildirir).

12 Aralık 2026 haritası (satır aralıkları yaklaşık; taşıma sırası için):

| Aralık | İçerik | Taşıma adayı |
|---|---|---|
| 1–1.775 | modül bildirimleri, web kipi ve sabitleri, CLI seçenek denetimi, `morfoloji`/`denetle`/proje komutları | komutlar `cli/` altına |
| 1.776–2.082 | kaynak girdisi yükleme ve girdi hataları | `cli/girdi.rs` |
| 2.083–3.129 | `GercekIo` durumu ve yardımcı yöntemleri (web isteği, yanıt taslağı, çerez) | web sunucu çekirdeği |
| 3.130–4.366 | güvenlik başlıkları, istek gövdesi ayrıştırma, çok parçalı alıcı | web sunucu çekirdeği |
| 4.367–5.859 | `impl GirdiCikti for GercekIo`: dil işlemlerinin gerçek işletim sistemi karşılıkları | aile aile `cli/` (K-444'teki `PostaIo` örneği) |
| 5.863–6.221 | `çalıştır`/`dene` komut girişleri, DNS ve DKIM hazırlığı | komutlar |
| 6.222–8.055 | birim testleri (42 test) | sahibiyle birlikte taşınır |

Bilinçli sınır: bu kayıt bölme işi değildir. Taşıma davranış riski taşır
(web sunucu yolu süreç düzeyi testlerle korunur) ve her dilimi `maintenance`
beyanı ister; sıra `GirdiCikti` ailelerinden başlar çünkü K-444 o yolu
kanıtladı. Bütçe düşürülmeden dosya küçülmüş sayılmaz: taşıyan iş bütçeyi de
aynı committe indirir.

## Değişiklik protokolü

```bash
cd compiler
cargo test --locked --test katman_mimarisi_testi
cargo test --locked --test bagimlilik_cevrimi_testi
cargo run --locked --bin faz_test_matrisi -- --denetle \
  --rapor target/faz-test-matrisi.md
```

Bir bağımlılık farkında fixture körlemesine güncellenmez. Önce sorumluluğun
mevcut sahibinde kalıp kalmadığı, daha aşağı bir ortak ilkeye taşınıp
taşınamayacağı ve katman yönü değerlendirilir. Kabul edilen yeni kenar aynı
committe ADR/rehber etkisi ve ilgili davranış testleriyle girer. Kaldırılan
kenar da tabandan silinir; artık kullanılmayan bağımlılık gelecekteki kod için
sessiz izin olarak bırakılmaz.

Bu kapı Rust tip denetiminin veya semantic testlerin yerine geçmez. Makro ile
üretilmiş dinamik adları tam bir Rust semantic graph'ı olarak iddia etmez;
production kaynakta açık modül yollarının değişim kapısıdır. Tam faz matrisi,
Clippy, rustdoc, WASM ve ilgili RFC/spec kanıtları ayrıca zorunludur.

K-206 sonuç dönüşümü `postgresql/sonuc.rs` içinde aynı `postgresql`
sahibindedir. Transport/havuz katmanı saf modele yükselmez; yeni
üst sahip/bağımlılık kenarı/SCC yoktur. Fixture değişikliği gerekmedi.

### ürün E özelliklerinin ana kaynak hattı — K-213

[ADR-086](../adr/086-site-hatlarinin-birlestirilmesi.md) mevcut ürün E
parola üretimi/TOTP/SMTP, rota birimi, görünüm, görsel ve gizli değer
yüzeylerini K-208/K-209 bcrypt/IP ile aynı hatta toplar. Ürün kabulü
dosya kontrolüyle değil bütün proje `dil dene .` ile alınır. Ham ürün E
şablonu normal katalog üretimini ister. Exact source/CI kapanışı beklenir;
canlı dağıtım ve otomatik parola göçü bu işte yapılmaz.

K-215 etki incelemesi: SBOM path yama doğrulaması aynı sürüm mühendisliği
sahibindedir; yeni production sahibi veya ters temel→adaptör kenarı eklenmez.
Exact katman ve çevrim fixture'ları kapıyla doğrulanır.

K-218 / ADR-089: explicit `--web-oran-deposu bellek` seçimi yalnız oran
durumunu süreç başına sınırlı Arc/Mutex deposuna taşır. Varsayılan dosya
backend'i ve kalıcı oturum/revoke paylaşımı sürer; ayrı worker/restart için
ortak proxy kotası gerekir. Soak sürücüsü her dönemde 32768 anahtar
doldurup süre dolumuyla temizler; yeni tampon derleyici RSS'ine dahildir.
Sabit benchmark korpusu ve eski performans tarihçesi değiştirilmedi.
Katman sahibi web_guvenligi'dir; bin_soak bu sahibe tek ileri kenar ekler.

K-219 / ADR-090 etki incelemesi: bellek oran ayarı ve tahliye indeksi mevcut web_guvenligi sahibindedir; bin_dil ve bin_soak aynı ileri kenarları kullanır. Yeni kök modül, sahipler-arası kenar veya SCC eklenmez; fixture değişmez.

K-220 / ADR-091: yeni alt dosyalar parser, yorumlayici ve ag_istemcisi sahiplerinde kalır; proje metadata kendi sahibindedir. Mevcut ileri kenarlar korunur, yeni kök sahip veya ters katman geçişi yoktur. Fixture/SCC/public API aynı kaynak kapısında incelenir.

K-545 teslim sonucu sınıfı `eposta::sonuc` alt modülündedir ve var olan
`eposta` altyapı sahibinde kalır; `posta_ailesi` onu yeniden dışa verir.
Yeni exact kenar, üst sahip, ters kenar ya da facade export yoktur; fixture
değişmedi.

K-232 MIME ve readonly safe-open alt modülleri mevcut `eposta` altyapı
sahibindedir. Merkezi e-posta limitleri temel `kaynak_sinirlari` sahibindedir;
bilinçli tek yeni exact kenar `eposta → kaynak_sinirlari`, adaptör aşağı
yöndedir. Yeni üst sahip/ters kenar/owner SCC veya facade export yoktur.
Temel bütçe alt modülü `posta` adını taşır; `eposta` üst adaptör sahibiyle
module adı çakışması oluşturulmaz. Kapı/fixture ters temel kenarına izin
vermek için değiştirilmedi; public EpostaSinirlari ve bütçe değerleri aynıdır.

K-240: GET C018/deadline gövdesi mevcut HTTP handler’dadır; replay trait
uygulaması `yorumlayici/io_izi/iz_oynatici.rs` alt dosyasındadır. Aynı
yorumlayıcı owner, aynı değer/state ve temel→adaptör yönü korunur.

K-240 SMTP testleri ayrı native test dosyasına, DB/posta profil erişicileri
mevcut domain profil dosyalarına taşınır. Test isimleri/faz sahipliği, profil
değerleri, public yüzey ve üretim gövdeleri korunur; spec kanıtı yeni exact
test dosyasına taşınmıştır.

K-253: yeni private CLI `web_kapanis` adapter sahibi processwide SIGTERM
disposition ve listener poll yaşam döngüsünü taşır. `dil_cli -> web_kapanis`
exact kenarı bilinçli eklenir; helper yalnız std/libc kullanır, temel veya
semantic modelden adapter'a ters geçiş ve yeni SCC yoktur. Domain handler,
transaction ve desteklenen v1 facade sahipliği değişmez (ADR-113).

## K-257–K-260 production sahipliği incelemesi

Yeni private CLI `web_metrikleri` ve `web_listener` adaptör sahipleri eklendi.
Exact ileri kenarlar `dil_cli -> web_metrikleri`, `dil_cli -> web_listener` ve
`web_listener -> surum` olarak fixture'da bilinçli tanımlıdır. Metrik sahibi
std/libc ve sınırlı numeric state taşır; PostgreSQL havuzunun callback/observer
arayüzü sahiplik sınırıdır, `postgresql` temel/altyapıdan CLI adaptöre import
etmez. Snapshot/state() callback dışında havuz sahibinde örneklenir; CLI sınırlı
veri snapshotını tüketir. IO
havuz callback'ine girmez. Yeni `postgresql/havuz/metrik.rs` mevcut PostgreSQL
sahibinin alt dosyasıdır. `web_kapanis` K253 sahibinde kalır.

K258/K260 Python host/credential kompozisyonu Rust graph'a hayali kenar eklemez;
K246 exact Popen/group/WNOWAIT ve tek designated descriptor ownership korunur.
Desteklenen `dil::api::v1` export/grammar aynı kalır. Katman/SCC fixture'ı yalnız
snapshot susturmak için yenilenmez; kaynak graph, ters kenar ve public allowlist
aynı root dalgasında kapılardan geçer. Clean final gate olmadan yeni source
SCC/API kabulü tamamlanmış sayılmaz. K262 aynı base'deki correctness dokümanı
bu append ile birleştirilir; eski full-file içerikle overwrite yapılmaz.

## K-284/K-287 kaynak kapsamı ve editör sahipliği

Yeni `test_kapsami` runtime sahibi yalnız `agac,tani` tüketir. Yorumlayıcı
gerçek karar sonuçlarını bu sahibin opt-in thread-local gözlemine iletir;
kapsam sahibi yorumlayıcıya geri bağlanmaz. `dil_cli -> test_kapsami` rapor
yaşam döngüsüdür. CLI alt dosyaları yeni üst sahip sayılmaz.

Ortak isteğe bağlı köken `agac/koken` içindedir; AST coverage veya lint
adaptörlerine bağımlı değildir. Oturum cache'i `faz/oturum` içindedir; lexer
parser'a bağımlı yapılmadı. Yeni `hir -> tani` yalnız opt-in uyarı değeri
üretir. `lsp -> agac,bicimleyici,lib` kenarları köken, kanonik biçim ve
mevcut strict derleme geçidini paylaşır; `lib` LSP'ye dönmez.

HIR yazım üyeliği HashSet'i tek bağlama sırasında yaşar, sıralı Vec çıktısını
korur. Temel→adaptör geçişi veya yeni SCC yoktur. Katman fixture'ındaki
exact kenarlar bu sorumluluk incelemesiyle güncellenir; desteklenen
`dil::api::v1` export listesi genişletilmez.

K-284/K-287 birleşik kapısında dosya bütçeleri artırılmadı: LSP tanı yayını
ve overlay çözümü `lsp/analiz.rs`, dosya yazma değerlendirmesi
`yorumlayici/cumle/dosya.rs` alt sahiplerine taşındı. Üst sahipler, exact
katman kenarları ve yürütme sırası korunur; iki yeni alt dosya ayrıca
mimari boyut kapısına bağlıdır. Kanıt haritasının211belgesi ve165tanı
kimliği yeni13ADR/2spec ve A012/S047/S048 ekleriyle bilinçli güncellendi.

Kritik işlev incelemesinde `mesaj_isle` içindeki açma/değiştirme ortak
yayın yolu birleştirildi, biçim yanıtı eşitleme sahibine taşındı. CLI
`govde` içindeki birim-test/native-köprü sırası `dene_kopru_komutu`
yardımcısına ayrıldı. Genel büyüme payı artırılmadı; hata, bütçe ve
komut dispatch sırası aynı olumlu/olumsuz testlerle korunur.

K-363 iki exact kenar ekler: `proje -> sozcukleyici` ve `lsp -> sozcukleyici`.
Paket/birim adı (spec/07) ve LSP yeniden adlandırma yeni adı lexer'ın tek
`harf_gecerli` tanımlayıcı alfabesini kullanır; ikinci bir alfabe kopyası
drift riski taşıdığından reddedildi. `sozcukleyici` sözdizimi katmanıdır ve
yalnız `kaynak_sinirlari`/`tani`ya bağlıdır; çevrim oluşmaz. `paket` ve
`registry`nin `artefakt_dogrulama::gorunmez_bicim_imi` kullanımı var olan
kenarlardan geçer.

K-379 bir exact kenar ekler: `dil_cli -> sozcukleyici`. Web adaptörü CSP
için güvenilir satır içi betik özetlerini derlenen birimlerin dize
değişmezlerinden kurar; değişmez değeri parser'ın kullandığı aynı lexer
token'ından okunur (kaçış çözümünün ikinci kopyası reddedildi). Kenar
adaptörden sözdizimine aşağı yönlüdür; `sozcukleyici` adaptöre dönmez,
çevrim oluşmaz.

## K-588 sahibi

`kayan` (`temel`) IEEE 754 binary32 ve binary64 çekirdeğidir; IO, yetkinlik ve
tanı bilmez. Yalnız `ondalik`a bağlıdır, çünkü açık dönüşümler tam onluk açılım
ister; `ondalik` ona bağlı değildir. `agac`, `sozcukleyici`, `ayristirici`,
`semantic_model`, `cozumleyici` ve `yorumlayici` genişliği ve değeri buradan
alır. Yeni SCC ve ters katman geçişi yoktur.
