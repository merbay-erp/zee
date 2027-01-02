# zee — V1 öncesi öncelikli mühendislik backlog'u

## K-563 · 29 Aralık 2026 · Dolu oran tablosunda yeni anahtar

**Kapandı.** [ADR-090](../adr/090-web-oran-ayarlari.md) uyarınca
varsayılan ret canlı kotaları korur. [İki işçi testi](../compiler/tests/web_cok_surec_testi.rs)
dosyada ve bellekte yeni istemciye ve ikinci sabit rotaya 503 verildiğini,
sorgu değişince son hakkın kullanılabildiğini ve sonraki isteğin 429 aldığını
denetler. Dosya testi 32.768 kayıt arasından süresi dolan tek kaydın yerini
yeni anahtarın aldığını da sınar. K-586 kapsamı ve eşikler değişmedi.

`34ce25af` kaynağındaki tam Cargo koşusunda atlanan
[38 testin tamamı](p36-ignored-kampanyasi-20261229.md) ayrı koşularda geçti.
macOS’ta 28, Linux’ta 4 ve Windows’ta 6 test doğrulandı.

## K-610 · 2 Ocak 2027 · Her blok bütün adları kopyalıyordu

Yorumlayıcı bir bloğa girerken o an görünen bütün adların kümesini
kopyalıyor, çıkarken bütün ortamı tarıyordu. Boş sayılabilecek bir `eşitse`
bile programdaki ad sayısıyla orantılı iş yapıyordu. Çözümleyicide aynı
kusur K-207 ile kapanmıştı.

Ortam artık adların doğuş sırasını tutar. Blok girişi bu sıranın boyunu
alır, çıkışı yalnız ondan sonra doğan adları düşürür. Görünürlük, dış ada
atamanın kalıcılığı, K-393 iadesi ve tanılar değişmez; eski ad kümesi kuralı
8.192 adımlık sınamada ölçüt olarak kullanılır. Kanıt:
`yorumlayici::ortam::testler`; [ADR-171 eki](../adr/171-heap-zarfi-iadesi.md).

Ölçüm (macOS arm64, release, aynı tabandan derlenen iki ikili, dönüşümlü 11
koşunun ortancası; 14.000 tur, tur başına beş `eşitse` bloğu, çıktı aynı):

| Programdaki ek ad | Önce | Sonra | Bloksuz aynı program |
|---|---|---|---|
| 5 | 74 ms | 41 ms | 21 ms |
| 35 | 166 ms | 40 ms | 21 ms |
| 70 | 273 ms | 40 ms | 21 ms |

Tek makinede yerel gözlemdir; performans tabanı değildir.

## K-608 · 29 Aralık 2026 · DAV kökeni ve zamanlama ilanı

**Yerel düzeltme.** Geçerli DAV kökeninde COPY ve MOVE 501 döner. Zamanlama
POST'u ile eşleşen yolda OPTIONS o yeteneği bildirir. [Karar](../adr/182-dav-istemci-rotasi-ilk-dilim.md)
ve [gerçek işçi sınaması](../compiler/tests/dosya_yaniti_testi.rs) yanlış
kökeni, normal formu ve hedefli isteği de kapsar. Taşıma ve kopyalama
uygulaması kapsam dışında.

## K-607 · 29 Aralık 2026 · Site bölümleri kaydırırken geç görünüyordu

**Kapandı.** Site 29 Aralık 2026'da yayımlandı ve canlı sayfada ölçüldü. K-606'nın belirme etkisi öğeleri
ekrana girene kadar saydam ya da kırpılmış tutuyordu. Tekerlekle kaydırma ölçümünde 217
karenin 200'ünde ekranda gizli içerik vardı; düzeltmeden sonra üç sayfa ve üç hızda sıfır.
Etki artık yalnız `transform` kullanır ve ekranda görünmüş öğeyi oynatmaz. Derleyici
değişmedi.

## K-570 · 29 Aralık 2026 · Dosya taşıma sırasında hedefin dolması

**Kapandı.** Hedef adını son anda alan yazarın dosyası ve taşımanın kaynağı
korunur. [ADR-061](../adr/061-binary-yukleme-sahipligi.md) ve
[spec 26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md) son adımı
tanımlar. İki dosya testi doğrudan taşıma ve EXDEV yolunda adlandırmadan
hemen önce hedefi doldurur. [Regresyon](../regression/runtime/son-adimda-dolu-hedef.dil)
C013 kodunu ve iki dosyanın içeriğini doğrular.


## K-565 · 29 Aralık 2026 · Dosya aktarımında son parçanın boyu

**Kapandı.** Ham ve satırlı Base64 aktarımı tek turda en çok 256 KiB
çıktı ekler. CLI birim testleri son parçayı ve sonraki turdaki devamı,
[regresyon vakası](../regression/runtime/aktarim-dilimi.dil) iki toplamı
korur. IPv6 öneki K-586 kapsamında sınanmıştı.


## K-566 · 28 Aralık 2026 · Ondalık metin büyüklüğü 32 bitte eksik sayılıyordu

**Düzeltildi, yayımlanmadı.** Ondalık hane hesabı bölmeden önce geniş
tamsayı kullanır. `ondalik_hane_siniri_ara_carpimda_doymaz` eski 32 bit
eşiğinin iki yanını ve en büyük bit sayısını denetler.
[Yorumlayıcı sınaması](../compiler/src/yorumlayici/metin/testler.rs)
metin, JSON, kuruşlu ve binlikli kuruşlu yazımları küçük değerle ve 16 MiB
sınırında doğrular. Üst sınır 16.777.217 bayt olduğunda her gösterim
çıktı vermeden C024 üretir. WASM32 üzerinde ABI v3 ve 11 sınır denetimi
geçti. [Regresyon örneği](../regression/runtime/ondalik-hane-siniri.dil)
bütçe altındaki büyük bir katsayının JSON ve para gösterimlerinin
uzunluklarını korur. Düzeltme `regression/v2.tsv` içinde
`ondalik-hane-siniri` kimliğiyle kayıtlıdır.

## K-603 · 28 Aralık 2026 · Ortak derleme klasörü bir sınamayı yanlış düşürüyordu

**Kapandı.** `CARGO_TARGET_DIR` verildiğinde Rust eşdeğeri başka klasöre
derleniyor, `rust_esdegeri_zee_sayfasini_bayt_bayt_uretir` ikiliyi kendi
klasöründe arayıp düşüyordu. Hedef klasör artık komutta açıkça verilir.

## K-602 · 28 Aralık 2026 · CI yayın paketini doğrulayarak kuramıyordu

**Kapandı.** `dil-kur` her zaman kaynaktan derlediği için, kullanılan ikili
yayın kaydındaki özetle karşılaştırılamıyordu. İsteğe bağlı paket kipi özeti
çağıran depodan alır ve paketi açmadan önce doğrular. Kanıt:
`yayin_paketi_sabit_ozeti_tutmadan_kurulmaz`. Açık: kip gerçek bir Linux x64
işinde ilk kullanan depoda sınanacak; yayın imzası bu yolda ayrıca denetlenmez.

## K-601 · 28 Aralık 2026 · Ürünleşme planının yayın satırı eski kalmıştı

**Kapandı.** P30 kararlı yayını hâlâ engelli gösteriyordu; v1.0.5'ten beri beş
kararlı sürüm yayımlandı. Satır güncel durumu başta söyler, tarihsel metin
yerinde durur. P27, P29 ve dış güvenlik incelemesi açık kalır.

## K-606 · 29 Aralık 2026 · Sitenin Selçuklu çini tasarımı

**Kapandı.** Site 29 Aralık 2026'da yayımlandı ve canlı sayfada ölçüldü. Kurucu, zeedili.com için motifleri
koruyan, daha hareketli ve çağdaş bir tasarım istedi. Kapak ve başlık bantları
`static/devinim.js` içindeki tek WebGL gölgelendiricisiyle çizilir; dış kitaplık ve yeni
CSP izni yoktur. On bir sayfa altı görünür alanda taşma ve yatay kayma vermez. Hareketi
azalt tercihi, betiksiz görünüm ve WebGL'siz yedek desen ayrıca denendi. Derleyici,
WASM, dil belirtimi ve örnek kodlar değişmedi; mimari karar gerekmez.

## K-600 · 28 Aralık 2026 · Ayrık yazılmış "İ" yanlış küçülüyordu

**Kapandı.** `I` + U+0307, `i` yerine `ı` + U+0307 oluyordu. `küçük harflisi`
artık Unicode'un Türkçe koşullarını uygular (spec/04). Harf sıralaması ve büyük
harfe çevirme değişmedi. Kanıt: `ayrik_yazilan_noktali_i_kucultulunce_i_olur` ve
`regression/runtime/ayrik-noktali-i-kucuk-harf.dil`.

## K-599 · 28 Aralık 2026 · Deneme alanı büyük tohumu yuvarlıyordu

**Kapandı.** İki playground da tohumu Number üzerinden okuyor, 2^53'ün üstünde
başka bir tohumun sonucunu gösteriyordu. Tohum artık metinden u64 olarak okunur,
geçersizi reddedilir. Aynı incelemede çıktı: `force-cache` ve değişmeyen adres
yüzünden eski ziyaretçi eski derleyicide kalabiliyordu; adres artık ikilinin
özetini taşır. Kanıt: `playground-test.mjs` gerçek WASM ile, `playground_testi`.

## K-598 · 28 Aralık 2026 · Fazla girintili satırlar sessizce atlanıyordu

**Kapandı.** Hata kurtarma yolu ortada hata yokken de çalışıyor, hiçbir satırın
açmadığı girintili bölge tanısız düşüyordu (K-113'ten beri). Bölge artık S005
verir; önceki satır zaten hatalıysa ikinci tanı üretilmez (spec/02). Kanıt:
`parser_kurtarma_testi` ve `regression/parser/` altında üç vaka (GB-248).

## K-597 · 27 Aralık 2026 · Sınama artıkları ve yanıt süresi

**Kapandı.** `ozel_ikili` kopyaları koşu sonunda silinmiyor, her tam takım
geçici klasörde yer bırakıyordu; artık sahibi düşünce silinir. İki işçili
sınamaların istemcisi yanıtı 60 saniye bekler ve düşerse isteği, geçen süreyi ve
okunan baytı yazar. Windows'ta bir kez görülen `k404_giris_once_biterse…`
düşüşünün nedeni **kanıtlanmadı**: yeniden görülürse bu kayıt yavaşlık ile
takılmayı ayırır. Derleyici ve dil davranışı değişmedi.

Sitedeki ve çevrimdışı deneme alanının ikilisi K-558, K-589 ve K-590'dan önceki
kaynaktan kalmıştı; ikisi de yeniden üretildi. Site ikilisinin kaynağı artık
`playground-kaynak.txt` içinde kayıtlıdır ve eskiyse site dağıtımı durur.

## K-558 · 27 Aralık 2026 · Yeniden atama daraltmayı düşürmüyordu

**Kapandı.** `varsa`/`başarılıysa`/`başarısızsa` dalında yeniden atanan adın eski
kontrolü geçerli sayılıyor, denetimden geçen program C008/C009 verebiliyordu.
Yeniden atama daraltmayı düşürür; korumasız erişim T036'dır (spec/04). Kanıt:
`daraltma-yeniden-atama` vakası ve `daraltma_testi`.

## K-594 · 27 Aralık 2026 · Site dağıtımının aktarım klasörü

**Kapandı (K-594).** `dagit.sh` ve `yayina-al.sh` aktarımı bilinen adlı `/tmp`
klasörü yerine her koşuda yeni açılan, yalnız dağıtım kullanıcısına açık bir
klasöre yapar ve sonunda siler. Kanıt: `scripts/tests/zeedili-dagitim-test.py`
(34 sınama). Derleyici ve dil davranışı değişmedi.

## K-592 · 27 Aralık 2026 · v1.3.0 yayımlandı

**Kapandı.** `v1.3.0` (`7e2964ef`) [yayımlandı](https://github.com/merbay-erp/zee/releases/tag/v1.3.0); yayın değişmezdir ve
yayın sonrası doğrulama geçti. Kanıt [kararlı V1 kaydındadır](kararli-v1-kanitlari.md).
Geliştirme hattı aynı değişiklikte `1.4.0-dev` serisine döndü (ADR-064).

## K-590 · 26 Aralık 2026 · Döngü ve soru adının türü

**Düzeltildi, yayımlanmadı.** Döngü adı ve `diye sor` cevabının `yanıt` adı,
dıştaki aynı adın türünü denetimsiz değiştiriyordu; gövde çalışmayınca program
C000 veriyordu. Artık T002'dir. Kanıt: `dongu-adi-turu`, `aralik-adi-turu` ve
`soru-yaniti-turu` vakaları. `v1.3.0`a girmez.

## K-589 · 26 Aralık 2026 · Adla verilen rota adresi

**Düzeltildi, yayımlanmadı.** Rota adresi ya da dinleyici adı adla verilince
program derleniyor, istek C001 ile 500 alıyordu. Artık T034'tür. Kanıt:
`adla-rota-adresi` vakası. `v1.3.0`a girmez.

## K-587 · 26 Aralık 2026 · v1.3.0 hazırlığı

**Kapandı (K-592).** Sahip kararıyla sıradaki kararlı sürüm `v1.3.0`dır. K-498 ile DAV
rotasına zamanlama başlıkları eklendiği için yama değil küçük sürüm seçildi
([public API politikası](public-api-politikasi.md)). K-581, K-582, K-584 ve
K-586 düzeltmeleri de girer. K-581 bazı programların çıktısını değiştirir; göç
adımı [sürüm notundadır](surumler.md). Yerel arka uç bu sürümde yoktur. Kaynak
ağacı `1.3.0-dev`den 1.3.0'a çekilir; yayından sonra `1.4.0-dev` serisine geçer.
RC kampanyası ve kapı, prova, etiket yetkisi, üç sistem raporu ve yayın onayı
yeni kaynakta baştan alınır.

Sahip 26 Aralık 2026'da K-502, K-494, K-499 ve K-503 kapsamını `v1.3.0` için
aynen onayladı. Riskler açık kalır; muafiyetler başarılı test sayılmaz.

## K-586 · 26 Aralık 2026 · İstek ve dosya sınırları

**Kapandı.** Dört dayanıklılık düzeltmesi: uç nokta oran sayacı, adres başına bağlantı
sınırı, geri alınamayan PostgreSQL isteği ve dosya yazımı.
Kanıt: `kopuk-bagli-hedefe-tasima` ve `ipv6-istemci-kumesi-siniri` vakaları,
birim sınamaları ve gerçek PostgreSQL kapısı (GB-245).

## K-584 · 26 Aralık 2026 · Ondalık bölmenin süresi

**Kapandı.** Ondalık bölme hızlandı; sonuç aynıdır. Kanıt: birim sınaması
4.000 bölmeyi bölmenin yalın tanımıyla karşılaştırır.

## K-582 · 26 Aralık 2026 · Denetimden geçen üç program C000 veriyordu

**Kapandı.** (1) Bazı yollarda değer döndüren işlem değer dönmeden bitince,
değeri bekleniyorsa C036 verir; sahip kararıyla derleme bunu reddetmez.
(2) Sabit hedefli `artır`/`azalt` T006'dır. (3) `test` bloğunda `isteğin ham
gövdesi` T062'dir. Kanıt: `regression/v2.tsv` içindeki üç vaka.

## K-581 · 26 Aralık 2026 · Çıkarımlı Ondalık parametre genişlemiyordu

**Kapandı.** spec/04'e göre nihai türü Ondalık olan çıkarımlı parametreye gelen
TamSayı yürütmede de genişler. Kanıt: `cikarimli-ondalik-parametre` vakası.

## K-585 · 26 Aralık 2026 · v1.2.1 yayımlandı

**Kapandı.** `v1.2.1` (`040310ba`) [yayımlandı](https://github.com/merbay-erp/zee/releases/tag/v1.2.1); yayın değişmezdir ve
yayın sonrası doğrulama geçti. Kanıt [kararlı V1 kaydındadır](kararli-v1-kanitlari.md).
Geliştirme hattı aynı değişiklikte `1.3.0-dev` serisine döndü (ADR-064).

## K-580 · 25 Aralık 2026 · v1.2.1 hazırlığı

**Kapandı (K-585).** Sahip kararıyla sıradaki kararlı sürüm yama sürümü `v1.2.1`dir.
Gerekçe K-577 doğruluk (GB-242) ve K-578 güvenlik (GB-243) düzeltmeleridir;
`v1.0.5`, `v1.1.0` ve `v1.2.0` etkilenir. K-572 tarih taşması düzeltmesi de
girer. `v1.2.0`dan sonra yeni dil ya da API yüzeyi eklenmediği için yama sürümü
seçildi ([public API politikası](public-api-politikasi.md)). Kaynak ağacı
`1.3.0-dev`den 1.2.1'e çekilir; yayından sonra `1.3.0-dev` serisine döner. Dil
davranışı bu değişiklikle değişmez. RC kampanyası ve kapı, prova, etiket
yetkisi, üç sistem raporu ve yayın onayı yeni kaynakta baştan alınır.

Sahip 25 Aralık 2026'da K-502, K-494, K-499 ve K-503 kapsamını `v1.2.1` için
aynen onayladı. Riskler açık kalır; muafiyetler başarılı test sayılmaz.

## K-578 · 25 Aralık 2026 · ASCII dışı kamu son eki kuralları

**Kapandı.** Ürün H bulgusu (GB-243). Kamu son eki listesindeki U-label
satırlar atlanıyordu; bu eklerin altındaki farklı alanlar aynı kurumsal alana
düşebiliyordu. Kural etiketleri artık A-label'a çevrilir
([spec/31](../spec/31-dns-ve-posta-kimlik-dogrulama.md),
[ADR-177](../adr/177-kamu-son-ekleri-ve-dkim-dogrulama-ilkeli.md)). Resmî
listenin 459 ASCII dışı kuralı bağımsız bir kodlayıcıyla karşılaştırıldı, fark
yoktur. Kanıt: `kurumsal-alan-ascii-disi-son-ek` vakası ve ayrı yazılmış kâhin.
Yeni sözdizimi, tanı, bağımlılık ya da API yoktur.

## K-577 · 25 Aralık 2026 · Eylem transaction'ı gerçekten tamamlanır

**Kapandı.** Ürün H bulgusu (GB-242). Açık PostgreSQL transaction'ında
süresiz okuma sorgu savepoint'i taşımıyordu; yakalanan okuma hatası transaction'ı
iptal durumunda bırakıyor, PostgreSQL de COMMIT'i hata vermeden geri almaya
çeviriyordu. Artık transaction içindeki her ifade kendi savepoint'ini taşır ve
COMMIT yalnız sağlıklı transaction'da çalışır
([spec/25](../spec/25-postgresql-veri-erisimi.md),
[ADR-060](../adr/060-postgresql-adaptor-siniri.md)). Web istek bağlamı aynı yolu
kullanır. Kanıt: `eylemde-yakalanan-okuma-hatasi` ve
`iptal-edilen-transaction-tamamlanamaz` vakaları, gerçek PostgreSQL kapısının
[on üçüncü vakası](postgresql-tls-ci.md). Yeni sözdizimi, tanı ya da API yoktur.

## K-572 · 25 Aralık 2026 · Tarih hesabında taşma C002 verir

**Kapandı.** `gün sonrası` ve `arasındaki günler` çok büyük değerlerde `i64`
sınırını denetlemiyordu. Sürüm ikilisi hata vermeden yanlış tarih ya da sayı
yazıyor, hata ayıklama ikilisi panikliyordu. Üç taşma yeri vardı: tarihe
eklenen gün toplamı, takvim dönüşümünün dönem kayması ve iki tarih farkı.
Hesap artık `zaman::gun_ekle` ve `zaman::gun_farki` içinde denetlenir; sonuç
sığmazsa program [spec/06](../spec/06-hata-modeli.md) uyarınca C002 ile durur.
Sığan bütün değerlerde sonuç aynıdır. Kanıt: `gun-sonrasi-toplam-tasmasi`,
`gun-sonrasi-takvim-tasmasi` ve `gun-farki-tasmasi` vakaları ile `zaman` sınır
testi. Yeni sözdizimi, tanı ya da API yoktur.

## K-576 · 25 Aralık 2026 · v1.2.0 yayımlandı

**Kapandı.** `v1.2.0` (`bda81a34`) [yayımlandı](https://github.com/merbay-erp/zee/releases/tag/v1.2.0); yayın değişmezdir ve
yayın sonrası doğrulama geçti. Kanıt [kararlı V1 kaydındadır](kararli-v1-kanitlari.md).
Geliştirme hattı aynı değişiklikte `1.3.0-dev` serisine geçti (ADR-064).
Üretim koşusu macOS makinesi verilmediği için üç deneme sürdü; kaynakta
kusur bulunmadı. **Açık kalan:** CI'da tek işin yinelenmesi master kabulünü
durduruyor; ölçüm raporunun deneme numarası koşununkinden geride kalıyor.
Kabul betiği ya da runbook bu durumu ele almalı.

## K-562 · 25 Aralık 2026 · v1.2.0 hazırlığı

**Kapandı (K-576).** Sahip kararıyla sıradaki kararlı sürüm `v1.2.0`dır. İlk gerekçe
K-561 güvenlik düzeltmesidir (GB-241); `v1.0.5` ve `v1.1.0` etkilenir.
`v1.1.0`dan sonra yeni yüzeyler de eklendi (K-545, K-546, K-548, K-552);
[public API politikası](public-api-politikasi.md) gereği sürüm yama değil
küçük sürümdür. Bu değişiklik yalnız kaynak ağacını 1.2.0'a çeker; dil
davranışı değişmez. Kalan adımlar yeni kaynakta baştan alınır: RC kampanyası
ve kapı, prova, etiket yetkisi, üç sistem raporu ve yayın onayı. Etiket ve
yayın onayı sahibindir.

Sahip 25 Aralık 2026'da K-502, K-494, K-499 ve K-503 kapsamını `v1.2.0` için
aynen onayladı. Riskler açık kalır; muafiyetler başarılı test sayılmaz.

## K-561 · 24 Aralık 2026 · Ayrılmış yükleme alanları her giriş yolunda

**KAPANDI (yerel dal).** İç inceleme bulgusu (GB-241): ayrılmış yükleme
alanları çok parçalı olmayan gövdelerde ve sorguda istemci girdisinden
ayrılmıyordu; denetim yalnız çok parçalı formun metin alanlarındaydı.
`v1.0.5` ve `v1.1.0` kaynağı aynı davranışı taşır.

[spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md) kuralı
sabitler: `yukleme_` önekli adları yalnız çalışma zamanı yazar. Denetim
ayrıştırılmış addadır: rota sözlüğünü kuran ayırıcı (`form_ciftleri` ve
`url_coz`) ile aynı kod çifti böler ve adı çözer
(`yorumlayici::istek_formunda_ayrilmis_alan`); ham metin aranmaz. Sorgu her
uçta, gövde yalnız form olarak açıldığı web yolunda, çok parçalı metin alanı
ayrıştırıcıda aynı ada sorulur. Makine ve DAV gövdesi form olarak açılmadığı
için denetlenmez. İhlal rotaya ulaşmadan 400 alır.

Binary yüklemede CSRF başlığı iç forma kodlanarak yazılır. Gerekçe: başlık
değeri iç form dizgisine olduğu gibi ekleniyordu, bu yüzden `&` taşıyan bir
değer çalışma zamanının yazdığı gövdeye yeni alan ekleyebiliyordu. Değişen
davranış: değer artık tek bir `_csrf` alanında kalır ve belirteçle eşleşmediği
için 403 alır. Kodlanan değer sözlük kurulurken aynı metne çözülür; doğru
belirteci gönderen istemci etkilenmez.

Kanıt: `form_yukleme_testi` (`ayrilmis_` önekli iki test, gerçek ikili, on
bir ret vakası, harf duyarlılığı, değer tarafı ve olumlu yükleme),
`makine_anahtari_testi` (gerçek ikili, makine gövdesi ve sorgusu),
`web_testi` (DAV gövdesi) ve `ayrilmis-yukleme-alani`
[regresyon vakası](semantic-regresyon-korpusu.md). Vaka düzeltme öncesi
kaynaktan derlenen ikiliyle ölçüldü: `200 form-govdesi`, `503 sorgu`,
`korunan taşındı`; beklenen `400`, `400`, `korunan yerinde`. Var olan
yükleme testleri değişmeden geçer. Yeni kalıp, tanı kodu ya da bağımlılık
yoktur.

Web rotasının metin gövdesi bildirilen tür ne olursa olsun form olarak
açılmayı sürdürür; bu davranış ayrı açık maddededir (aşağıda). DAV ucu gerçek ikiliyle değil yorumlayıcı düzeyinde sınandı. Yayımlanmış
sürümlere düzeltme sürümü kararı sahiptedir. Yalnız macOS'ta koşuldu.

## 25 Aralık 2026 · Web gövdesinin bildirilen türe göre açılması

**AÇIK; numara verilmedi.** Web rotasının metin gövdesi `Content-Type`
değerine bakılmadan form olarak açılır; JSON ya da düz metin türüyle gelen
gövde de rota sözlüğüne alan yazabilir. K-561 bu davranışı değiştirmez,
yalnız ayrılmış adları reddeder. Rota sözlüğünü yalnız form türlerinden
kurmak var olan web rotalarının davranışını değiştirir; ayrı karar, uyum
notu ve test ister.

## K-555 · 24 Aralık 2026 · v1.1.0 yayımlandı

**Kapandı.** `v1.1.0` (`f90941df`) [yayımlandı](https://github.com/merbay-erp/zee/releases/tag/v1.1.0); yayın değişmezdir ve
yayın sonrası doğrulama geçti. Kanıt [kararlı V1 kaydındadır](kararli-v1-kanitlari.md).
Geliştirme hattı aynı değişiklikte `1.2.0-dev` serisine geçti (ADR-064).
Üretim koşusu macOS makinesi verilmediği için dört deneme sürdü; kaynakta
kusur bulunmadı.

## K-552 · 24 Aralık 2026 · SMTP için sınama güven kökü (ürün L)

**KAPANDI (yerel dal).** Sahip kararı (24 Aralık 2026): ayrı iş olarak açıldı
ve aynı gün uygulandı. K-546 HTTPS ret nedenlerini gerçek ikiliyle kanıtladı;
SMTP tarafında aynı kanıt yazılamıyordu, çünkü gönderici yalnız işletim
sistemi köklerine güveniyor ve her sınama sertifikasını aynı nedenle
reddediyordu.

`proje.dil` alanı `e_posta_test_güven_kökü "<SMTP hedefi> <PEM yolu>"` tek
loopback hedefinde işletim sistemi köklerinin yerine geçer (spec/23, RFC-0056
eki). Kök yalnız şeması, adı ve kapısı bildirimle aynı olan ve loopback adrese
çözülen bağlantıda kullanılır; başka her hedefte yok sayılır. Doğrulama
kapatılmaz; HTTP ve PostgreSQL etkilenmez. Yeni kalıp, tanı kodu ya da
bağımlılık yoktur.

Kanıt: `smtp_teslim_sonucu_testi` (beş `sinama_koku_` testi, gerçek ikili,
üç ileti kalıbı): bildirilen kökle ileti gönderilir; yanlış adlı ve süresi
dolmuş yaprak, bildirilmemiş ya da ilgisiz kök ve başka şema, ad ya da kapıya
bildirilmiş kök `aşama` `tls` ile reddedilir; loopback dışı, bildirilmemiş
hedef ve özel anahtar taşıyan dosya süreci başlatmaz. `eposta::test_koku`
birim testleri: loopback dışına çözülen adreste kök yok sayılır.

Açık: e-posta hatası sertifika nedenini taşımaz; K-546'daki kapalı `neden`
kümesinin C029'a açılması ayrı karardır. Sınama kümesinin geçerli yaprakları
31 Aralık 2027'de biter (macOS 397 günden uzun ömürlü yaprağı reddeder) ve
yenilenmelidir. Yalnız macOS'ta koşuldu.

## K-548 · 24 Aralık 2026 · Zorunlu STARTTLS seçeneği (ürün L)

**KAPANDI (yerel dal).** Ürün L'nin yerel denemesinde `smtp://` adresi,
STARTTLS duyurmayan loopback sunucusunda şifresiz devam etti; bu spec/23'teki
loopback istisnasıdır, loopback dışında yükseltme zaten zorunludur (yerel ağ
adresinde ölçüldü: sunucu yalnız `EHLO` aldı). İstisnayı kapatmak isteyen
program için `?starttls=required` eklendi; verilmezse davranış aynıdır.
Kanıt: `smtp_teslim_sonucu_testi` (duyuru yok, 454, kopma, güvenilmeyen
sertifika; üç ileti kalıbı; şifresiz kanalda yalnız `EHLO`/`STARTTLS`
görülür), `eposta` birim testleri (ayrıştırma, başarılı yükseltme).
Süresi dolmuş sertifikayla uçtan uca vaka K-552 ile eklendi.

Güvenilmeyen sertifika vakasında Windows'ta istemci reddi CI koşusuyla
ölçüldü (PR #252, commit 0a1b3a91, Windows işi yeşil): istemci tanısı tam
eşitlikle `güvenlik`, tür `tls`, aşama `tls`. Windows istemcisi sertifikayı
el sıkışma bittikten sonra doğrular ve bağlantıyı o noktada keser. Test bu
yüzden sunucu tarafında el sıkışmanın başarısızlığını değil, şifreli
kanaldan tek bayt gelmediğini sınar.

## K-547 · 24 Aralık 2026 · Ürün L'nin açık kalan istekleri

**AÇIK; sahip kararı bekler.** Ürün L'nin görev belgesindeki dört başlıktan
K-545 ve K-546 dışında kalanlar. Hiçbiri bu dalda uygulanmadı.

| İstek | Bugünkü durum | Neden açık |
|---|---|---|
| Kararlı ileti kimliği | Her gönderim yeni `Message-ID` üretir | Yeni kalıp ister (RFC-0056 Dilim B); freeze altında dilbilgisi eşiği |
| Güvenilir kökten statik dosya (JS, CSS, SVG, WOFF2) | Türlü metin yanıtı bu türlerde `S037` verir | İçerik türü kaydı betik ve SVG'yi bilinçli dışlar (ADR-163); önbellek, ETag, sıkıştırma ve kök sınırı ayrı RFC ister |
| Yerel oran sınırı tanısı | Giriş kovası 429 yanıtı `Retry-After` taşır (K-533) | K-544; ADR-089 değişikliği sahip kararı |
| Yerleşik zamanlayıcı ve XML okuyucu | Ürün işletim sistemi zamanlayıcısı ve PostgreSQL `XMLTABLE` kullanıyor | Ürün belgesi bunları isteğe bağlı sayıyor; kanıtlı sürtünme yok |
| Sunucunun göndermediği ara sertifika | Ret doğru; `neden` `bilinmeyen_yayıncı` (K-546, depo içi testle kanıtlı) | AIA ile getirme ya da platform doğrulayıcısı güvenlik kararı ve yeni bağımlılık |

## K-546 · 24 Aralık 2026 · HTTPS reddinin alt nedeni (ürün L)

**Kapandı; sunucu zinciri konusu ürün tarafında kapandı.** Ürün L'nin kur
işçisi resmî bülten adresinde yalnız `tls` görüyor, nedenini ayıramıyordu.
`HTTP isteğini dene` hatası `tür` `tls` iken kapalı kümeden `neden` taşır;
klasik GET aynı nedeni C018 metninin sonuna ekler (spec/23, RFC-0049 eki).
Doğrulama, güven kökleri ve bağımlılıklar değişmedi.

Ölçüm (24 Aralık 2026): bülten sunucusu sabah yalnız yaprak sertifikayı
gönderiyordu ve ret doğruydu; öğleden itibaren üç sertifikalık tam zinciri
gönderiyor. Aynı gün hem bu dal hem eski kurulu sürüm iki GET yolundan 200
aldı. Dilde değişiklik gerekmeden çözüldü; ürünün yedek yolu kaldırılabilir.

Kanıt: `http_test_koku_testi` (bilinmeyen yayıncı, ad uyuşmazlığı, klasik
GET metni), `ag_istemcisi` birim testi. Zincir retleri depo içi testle
kanıtlı: `compiler/tests/fixtures/http-tls-zincir/` kümesiyle (kök, ara,
yaprak) gerçek ikili tam zincirde 200, gönderilmeyen ara sertifikada ve
güvenilmeyen kökte `bilinmeyen_yayıncı`, yanlış adda `ad_uyuşmuyor`, süresi
dolmuşta `süresi_dolmuş`, başlamamışta `henüz_geçerli_değil` alır; klasik GET
test kökünü kullanmaz (yedi `zincir_` testi). İstemci CRL/OCSP sorgulamadığı
için iptal uçtan uca sınanamaz; eşleme birim düzeyindedir. Küme 1 Aralık
2046'da yenilenmelidir; sır tarayıcısı kaydı beş dosyayla genişledi
(GB-239). SMTP tarafındaki yanlış adlı ve süresi dolmuş sertifika vakaları
K-552 ile eklendi. Sunucunun
göndermediği ara sertifikayı tamamlamak (AIA ya da platform doğrulayıcısı)
kapsam dışıdır ve ayrı güvenlik kararı ister.

**Açık (Windows kapsamı).** HTTPS sınama sunucusu Windows'ta zincir
göndermiyor; iki zincir vakası (tam zincirde 200, yanlış adda
`ad_uyuşmuyor`) Windows'ta yok sayılıyor, Linux ve macOS'ta koşuyor. Öteki
beş `zincir_` vakası üç platformda koşar. İstemci kodu platformdan
bağımsızdır; eksik olan yalnız Windows'taki ölçümdür. Kapatma yolu sınama
sunucusunu zincir gönderebilen bir arka uca taşımaktır. Gerekçe ve kaynak
satırları `compiler/tests/fixtures/http-tls-zincir/README.md` içindedir.

## K-588 · 26 Aralık 2026 · Kayan nokta türleri (RFC-0055 Dilim A, ürün M)

**Dilim A geliştirme hattında; birleştirme v1.3.0 sonrasına bağlı.** Ürün M dogfood kaydına alındı
([köken](../dogfood/urun-m/KOKEN.md)). Eğitim adımında ağırlığın hane sayısı
her adımda yaklaşık üç katına çıkıyor; ürün ağırlığı elle yuvarlıyor.
[RFC-0055](../rfcs/0055-sayisal-altyapi.md) Dilim A buna sabit genişlikli
`Kayan32` ve `Kayan64` türleriyle yanıt verir.

Kanıt: `dogfood/urun-m/korpus/` (üç vaka), `kayan_testi`, `src/kayan.rs` birim
testleri (773 IEEE vektörü ve onluk kâhin), [spec/32](../spec/32-ikilik-kayan-nokta.md),
[ADR-195](../adr/195-ikilik-kayan-nokta.md).

Açık: Linux ve Windows'ta bit eşitliği CI'da görülmedi. C038 kararı
sınandı; kipi gerçekten açık süreç, `unsafe` istediği için sınanmadı. Kayan listede değerle arama ve silme kapalı.
Ürün kendi kodunu taşımadı. Dilim B ve sonrası başlamadı. v1.3.0 kapsamına
girmez.

## K-545 · 24 Aralık 2026 · SMTP teslim sonucu (ürün L)

**Dilim A kapandı; Dilim B açık.** Ürün L dogfood kayıt defterine alındı
([köken](../dogfood/urun-l/KOKEN.md)). Posta işçisi geçici reddi, kalıcı
reddi ve yanıtsız kopmayı ayıramıyordu ([RFC-0056](../rfcs/0056-smtp-teslim-sonucu.md)).
C029 hatası artık `tür`, `aşama` ve kesin retlerde `kod` taşır; hata metni
değişmedi. `hatanın sınıfı` kalıcı reddi `kalıcı`, belirsiz teslimi
`belirsiz` verir (önceden hepsi `geçici`ydi).

Kanıt: `smtp_teslim_sonucu_testi` (13 vaka, gerçek ikili ve loopback
sunucu), `smtp_hata_maskelemesi_testi`, `dogfood/urun-l/korpus/`.

Açık: kararlı ileti kimliği (Dilim B, yeni kalıp); ağa çıkmadan verilen
retlerin tek `geçersiz` türünde kalması; ürünün işçisini yeni alanlara
uyarlaması ve kendi deposundaki kabulü. Gerçek bir posta sağlayıcısıyla
deneme yapılmadı. Bu sürümle `v1.1.0` kapsamına girmez.

## K-543 · 24 Aralık 2026 · v1.1.0 hazırlığı

**Kapandı (K-555).** Sahip kararıyla sıradaki kararlı sürüm `v1.1.0`dır. `v1.0.5`ten
sonra üç yüzey eklendi (`dil dene --sıkı`, `dil_sonuc_durumu`,
`dil_sonuc_tani_baslangici`); [public API politikası](public-api-politikasi.md)
gereği sürüm yama değil küçük sürümdür. Bu değişiklik yalnız kaynak ağacını
1.1.0'a çeker; dil davranışı değişmez. Kalan adımlar yeni kaynakta baştan
alınır: RC kampanyası ve kapı, prova, etiket yetkisi, üç sistem raporu ve
yayın onayı. Etiket ve yayın onayı sahibindir.

Sahip 24 Aralık 2026'da K-494, K-499 ve K-503 kapsamını `v1.1.0` için aynen
onayladı. Riskler açık kalır; muafiyetler başarılı test sayılmaz.

## K-518 · 21 Aralık 2026 · İlk kararlı sürüm v1.0.3

**Yayımlanmadı; yerini sonraki sürüm kararı aldı.** `v1.0.2` paketleri GitHub'ın
macOS makinesi vermemesi yüzünden tamamlanmadı; kaynakta kusur bulunmadı.
İlk kararlı sürüm `v1.0.3`tür; K-494, K-499 ve K-503 aynı kapsamla
geçerlidir. Riskler açık kalır; muafiyetler başarılı test sayılmaz.
Kampanya, kapı, prova, etiket yetkisi, üç P29 raporu ve yayın onayı yeni
kaynakta baştan alınır.

## K-526 · 23 Aralık 2026 · v1.0.5 bağımsız inceleme iş listesi

**Açık.** `v1.0.5` kaynağı (`3972f2bf`) bağımsız incelendi. Yeni kritik açık
bildirilmedi; bulgular bir sonraki yayın için önceliktir. Kanıt sınıfı
incelemenin kendi beyanıdır: D doğrudan deney, M yalıtılmış sahte ortam, K kaynak
ya da belge gözlemi, Ö öneri. "Doğrulandı" sütunu bu depoda kaynağın okunduğunu
söyler; düzeltmenin kanıtı değildir.

| Kimlik | Sınıf | Konu | Doğrulandı | İş | Durum |
|---|---|---|---|---|---|
| AUD-005 | D/K | Sitede başlık rozeti, yapısal veri ve kurulum metni eski sürümü gösteriyor | evet | K-527 | bu değişiklikte |
| AUD-001 | M | Yayın yazısı kabul edilip yanıt eski durumu dönerse iş kırmızı bitiyor | evet | K-528 | kapandı |
| AUD-004 | D | İmza doğrulama `xxd` yokken ön denetimsiz düşüyor | evet | K-529 | kapandı |
| AUD-003 | M | VS Code eklentisi süreç çıkışında bekleyen istekleri kapatmıyor | evet | K-530 | kapandı |
| AUD-008 | M | Eklenti her tanıyı hata şiddetiyle gösteriyor | evet | K-530 | kapandı |
| AUD-009 | M/K | Eklenti biçimleme sağlayıcısı kaydetmiyor; tamamlama türü hep anahtar sözcük | evet | K-530 | kapandı |
| AUD-010 | K | Eklenti güvenilmeyen çalışma alanında `dil.lspYolu` ayarını kullanıyor | evet | K-530 | kapandı |
| AUD-019 | K | Eklenti 0.1.0; hazır VSIX ve sürüm uyum matrisi yok | hayır | K-541 | kısmen; VSIX ve matris var, gerçek VS Code kabulü açık |
| AUD-011 | M | Playground hata durumunu çıktı metninden çıkarıyor | evet | K-531 | kapandı |
| AUD-002 | D | Testsiz dosya ve bağlı olmayan test başarı kodu veriyor (K-443 sözleşmesi) | evet | K-532 | kapandı; isteğe bağlı sıkı kip |
| AUD-027 | D/K | Linux güvenlik önkoşulu eksikken test raporu ortam ile ürün hatasını ayırmıyor | evet | K-538 | kapandı; bağımsız Linux kabulü açık |
| AUD-006 | K | Dosya yetkinliği, kimlik izi ve yayın atomikliği için bağımsız inceleme | hayır | - | açık; insan işi |
| AUD-007 | K | Kurulumda güç kaybı sonrası uzlaştırma ve geri dönüş kabulü | hayır | K-542 | kısmen; Unix uzlaştırması var, yükseltme/geri dönüş ve Windows açık |
| AUD-012 | D | Git'siz kaynaktan derlemede köken `unknown` ile `dirty=false` birlikte | evet | K-534 | kapandı |
| AUD-013 | K | İmza yalnız iki ikiliyi kapsıyor; tek adımlı dış doğrulama yok | hayır | K-540 | kısmen; tek adım var, imza kapsamı değişmedi |
| AUD-014 | K | `main.rs` çok büyük | hayır | K-537 | sıra dışı; kusur değil, ayrı bakım işi |
| AUD-015 | K | Bağımlılık ve yama zincirinin hedef başına envanteri | hayır | K-539 | kısmen; envanter var, advisory anlık görüntüsü ve OS paketleri açık |
| AUD-016 | K | Linux paketi sistem kitaplıklarına dinamik bağlı; asgari dağıtım belgesi | evet | K-535 | kapandı |
| AUD-017 | K | Gerçek kullanıcı oturumları | hayır | - | açık; insan işi, simüle edilmez |
| AUD-018 | K | Açık paket kayıt sunucusu yok | hayır | K-537 | sıra dışı; yeni ürün yüzeyi, tasarım kararı ister |
| AUD-020 | K | Ad çözümlemede önce birebir eşleşme kuralı spec'te örtük | evet | K-534 | kapandı |
| AUD-021 | K | Atıf dosyası ve İngilizce hızlı başlangıç yok | evet | K-536 | kapandı; DOI ve rapor dizini açık |
| AUD-022 | Ö | Hata ayıklayıcı ve profil aracı | hayır | K-537 | sıra dışı; core freeze altında yeni özellik |
| AUD-023 | Ö | Sayısal kabiliyet | - | - | ayrı tasarım taslağında |
| AUD-024 | Ö | Native/WASM backend ve self-hosting | - | - | K-193 sırası değişmez |
| AUD-025 | Ö | Tür parametresi ya da protokol arayüzü | - | - | core freeze altında |
| AUD-026 | Ö | Ürünlerde sistem düzeyi kabul seti | - | - | ürün tarafında |

Sıra: K-527, K-528 ve K-529, K-530, K-531, K-532. İş kimliği olmayan satırlar
sıraya alınmadı.

## K-542 · 23 Aralık 2026 · Yarıda kesilen kurulumun uzlaştırılması (AUD-007)

**Kısmen kapandı.** `scripts/kur.sh` kurulumu `kurulum-v1.yarim` günlüğüyle
çerçeveler; günlük ilk açılır, son silinir ve yayımlanacak ikilileri
özetleriyle taşır. Kesilen kurulumdan sonra yeni kurulum başlamaz;
`kur.sh --uzlastir` yarım kalanı yalnız özeti tutan kendi dosyalarını silerek
geri alır ya da tamamlanmış kurulumun artıklarını temizler. Her kesitte durum
bellidir: kurulu sürüm yok ya da yeni sürüm tam. Kanıt:
`kurulum_testi::yarida_kesilen_kurulum_her_kesitte_uzlastirilir` gerçek
SIGKILL ile beş kesim noktasını, yabancı dosyayı, yaşayan süreci ve yanlış
hedefi dener; sözleşme [sürüm runbook'unda](surum-runbook.md). **Açık:**
yerinde yükseltme ve eski sürüme dönüş (betik üzerine yazmaz; tek etkin sürüm
göstergesi yoktur); Windows `kur.ps1` eşdeğeri; gerçek güç kesintisi ve
`fsync` dayanıklılığı; ürün verisi ve veritabanı geri dönüşünün ayrı kabulü.
Bunlar kurulum düzenini değiştirir ya da gerçek makine denemesi ister.

## K-541 · 23 Aralık 2026 · Tekrarlanabilir VSIX ve sürüm uyum tablosu (AUD-019)

**Kısmen kapandı.** `scripts/vsix-uret.py` eklentinin VSIX paketini yalnız
Python standart kitaplığıyla, kapalı dosya listesinden ve bayt bayt
tekrarlanabilir üretir; yanına SHA-256 dosyası yazar.
`scripts/tests/vsix-uret-test.py` iki üretimin eşitliğini, içeriğin kaynakla
aynı olduğunu, manifest kimliğini ve çalışma zamanı dosyalarının pakette
bulunduğunu CI'da denetler. Uyum tablosu
[editors/vscode/README.md](../editors/vscode/README.md#sürüm-uyumu): eklenti
0.2.0, `dillsp` 1.0.5 macOS yayın ikilisi ve `master` ile denendi. **Açık:**
paket gerçek VS Code'a kurulup denenmedi (bu makinede VS Code yok); ikinci bir
LSP istemcisi denenmedi; paket imzalı değil, sürüm arşivlerine girmiyor ve
Marketplace'te yayımlı değil. Yayın kararı sahibindir.

## K-540 · 23 Aralık 2026 · Tek adımlı sürüm doğrulaması (AUD-013)

**Kısmen kapandı.** `scripts/surum-dogrula.py` indirilen sürüm klasöründe önce
sabit yayıncı anahtarının imzasını ve ikili özetlerini, sonra `GIT_SHA`,
provenance ve SBOM kayıtlarının imzalı özetlerle ve birbirleriyle
tutarlılığını denetler; her kopuk bağ ayrı nedenle reddedilir. Gerçek
`v1.0.5` Linux klasöründe geçti. Kanıt:
`yayin_imzasi_testi::tek_adimli_dogrulama_sbom_ve_provenance_bagini_denetler`
(bir olumlu, dokuz olumsuz vaka). **Açık:** imza hâlâ yalnız `SHA256SUMS`
dosyasını, o da yalnız iki ikiliyi kapsar; SBOM, provenance ve kaynak arşivi
imzalı değildir. İmza kapsamını genişletmek yayın hattını ve artefakt
sözleşmesini değiştirir, ayrı karardır. Windows için PowerShell eşdeğeri yok.

## K-539 · 23 Aralık 2026 · Hedef başına bağımlılık envanteri (AUD-015)

**Kısmen kapandı.** `scripts/bagimlilik-envanteri.py`, `Cargo.lock` çözümünü
üç yayın hedefi için ayrı okur ve
[docs/bagimlilik-envanteri-v1.tsv](bagimlilik-envanteri-v1.tsv) dosyasını
üretir: paket, sürüm, kaynak (crates.io ya da yerel yama), lisans ve hedef
başına çalışma zamanı ya da yalnız derleme. CI bayat envanteri reddeder.
İşletim sistemi kitaplıkları [sürüm runbook'unda](surum-runbook.md#sistem-gereksinimleri).
**Açık:** advisory veritabanının özet ve zaman damgalı anlık görüntüsü; yamalı
bağımlılık için bağımsız fuzz/oracle; işletim sistemi paket sürümlerinin
makinece envanteri; eski sürüm güvenlik politikası. Proc-macro paketleri
normal kenarla geldiği için çalışma zamanı sütunu üst sınırdır.

## K-538 · 23 Aralık 2026 · Ortam önkoşulu ürün hatasından ayrı raporlanır (AUD-027)

**Kapandı; bağımsız Linux kabulü açık.** `scripts/ortam-onkosulu.py` Linux'ta
`fs.protected_hardlinks` değerini ürünün kuralıyla aynı tabloyla
sınıflandırır (sağlandı, sağlanmadı, bilinmiyor) ve JSON rapor yazar.
Sağlanmadıysa "ORTAM UYUMSUZLUĞU (ürün hatası değil)" iletisi ve çıkış kodu 3
ile durur; CI bu adımı test matrisinden önce koşar. Araç ayar değiştirmez,
test atlamaz. Kanıt: `scripts/tests/ortam-onkosulu-test.py`. **Açık:**
koruması kapalı gerçek bir Linux ortamında uçtan uca deneme yapılmadı;
inceleme raporundaki dokuz test o ortamda yine düşer, yalnız nedeni koşunun
başında ayrı söylenir.

## K-537 · 23 Aralık 2026 · İnceleme listesinin kalanı: iş sırası

**Açık.** K-526 tablosunda kalan maddeler dört dalgada işlenir; her dalga tek
değişiklikte kod, test ve belgesiyle kapanır.

1. Dalga 1 (kapandı): AUD-012 ve AUD-020 (K-534), AUD-016 (K-535), AUD-021
   (K-536).
2. Dalga 2 (kapandı; K-538, K-539): AUD-027 ortam önkoşulu ile ürün hatasını ayıran test raporu;
   AUD-015 hedef başına bağımlılık envanteri.
3. Dalga 3 (kapandı; K-540, K-541): AUD-019 VSIX üretimi ve sürüm uyum matrisi; AUD-013 tek adımlı dış
   doğrulama.
4. Dalga 4 (kapandı; K-542): AUD-007 kurulumda yarıda kesilme sonrası uzlaştırma.

Sıraya alınmayanlar: AUD-006 ve AUD-017 insan işidir ve simüle edilmez.
AUD-014 kusur değil, ayrı bakım işidir. AUD-018 ve AUD-022 yeni ürün
yüzeyidir; core freeze altında tasarım kararı olmadan başlanmaz. AUD-023–026
K-526 tablosundaki kararlarla izlenir.

## K-536 · 23 Aralık 2026 · Atıf dosyası ve İngilizce hızlı başlangıç (AUD-021)

**Kapandı; DOI ve dış rapor dizini açık.** Kökte `CITATION.cff` (sürüm, tarih
ve commit özetiyle) ve [docs/quickstart-en.md](quickstart-en.md) eklendi; ana
rehber Türkçe kalır. **Açık:** kalıcı tanımlayıcı (DOI) alınmadı; dış inceleme
raporları için köken dizini yazılmadı.

## K-535 · 23 Aralık 2026 · Linux sistem gereksinimleri ve eksik kitaplık tanısı (AUD-016)

**Kapandı; glibc sürüm denetimi açık.** `v1.0.5` Linux ikililerinin gerçek
kitaplık bağımlılıkları [sürüm runbook'una](surum-runbook.md#sistem-gereksinimleri)
yazıldı (`dil` için glibc ≥ 2.39 ve OpenSSL 3). `kur.sh` eksik kitaplığı
kurulumdan önce adıyla bildirir ve hiçbir dosya yayımlamaz; kanıt
`kurulum_testi::eksik_sistem_kitapligi_kurulumdan_once_adiyla_reddedilir`.
**Açık:** kitaplık var ama glibc eskiyse hata ilk çalıştırmada görülür;
kurulum bunu önceden ölçmez. Temiz eski dağıtımda deneme yapılmadı.

## K-534 · 23 Aralık 2026 · Doğrulanmamış kaynak temiz sayılmaz; birebir ad kuralı (AUD-012, AUD-020)

**Kapandı.** Çalışma ağacı durumu okunamayan derleme `dirty=true` taşır
([spec/27](../spec/27-uyumluluk-ve-surumleme.md)); kayıt şeması değişmedi.
Ad çözümlemede önce birebir ad, sonra ek ayıklama sırası
[spec/03](../spec/03-adlar-ve-kapsam.md)'e açık yazıldı; davranış değişmedi.
Kanıt: `build_kimligi_testi::okunamayan_kaynak_durumu_temiz_sayilmaz`,
`golden_testi::birebir_ad_ek_ayiklamadan_once_cozulur`. Git'siz gerçek derleme
bu değişiklikte yeniden koşulmadı; kural birim düzeyinde sınandı.

## K-533 · 23 Aralık 2026 · Giriş kovası 429 yanıtında Retry-After

**Kapandı; ayrı özet sınırı açık.** Kaynak: ürün H'nin toplu hesap açma
işi. Giriş kovası aşımının 429 yanıtı (parola doğrulama, parola özeti üretimi,
TOTP) kalan pencereyi `Retry-After` ile bildirir
([spec/12](../spec/12-web-guvenlik-profili.md)); kanıt gerçek sunucuyla
`web_cok_surec_testi::giris_kovasi_reddi_retry_after_tasir`.

**Açık (sahip kararı):** parola özeti *üretimi* giriş doğrulamasıyla aynı
kovayı paylaşır (istemci başına 300 saniyede 5). Toplu hesap açma bu yüzden
yavaştır ve aynı adresten web girişini de reddettirir. Üretim için ayrı ve
daha geniş bir sınır ya da kimliği doğrulanmış makine ucu için ayrı profil
güvenlik sınırını değiştirir; karar verilmeden uygulanmaz.

## K-532 · 23 Aralık 2026 · İsteğe bağlı sıkı test kipi (AUD-002)

**Kapandı; makine okunur test sonucu açık.** `dil dene --sıkı`, hiç test
koşmadıysa ya da projede koşulmayan test kaldıysa çıkış kodu 1 verir
([spec/07](../spec/07-birimler.md)). Varsayılan kip K-443 sözleşmesini
korur. Sahip kararıyla core freeze altında `correctness` sınıfında alındı:
yeni kalıp, tür ya da tanı kodu yoktur. **Açık:** keşfedilen, koşulan,
atlanan ve ulaşılmayan testleri kimlik bazında veren JSON sonuç ve beklenen
test manifesti; `--kapsam` raporu testsiz koşuda hâlâ `complete=true` yazar.

## K-531 · 23 Aralık 2026 · Playground hata durumu (AUD-011)

**Kapandı; fiziksel tarayıcı kabulü açık.** Çevrimdışı playground ve site
motoru hata durumunu artık çıktı metninden çıkarmaz; derleyicinin bildirdiği
durum kodunu ve tanı başlangıcını okur
([ADR-039 K-531](../adr/039-hasim-hosta-karsi-wasm-c-abi.md),
[host sözleşmesi](wasm-c-abi.md)). ABI v3'e iki dışa aktarım eklendi; sürüm ve
sonuç biçimi değişmedi. `playground_testi` ve `scripts/wasm-abi-denetle.mjs`
tanıya benzeyen olağan çıktıyı, derleme tanısını, çıktıdan sonra gelen çalışma
tanısını ve ABI reddini sınar.

## K-530 · 23 Aralık 2026 · VS Code eklentisi (AUD-003, 008, 009, 010)

**Kapandı; gerçek editör kabulü ve paket açık.** Süreç yaşam döngüsü ayrı bir
istemciye taşındı (`editors/vscode/istemci.js`): `initialize` yanıtından önce
belge gönderilmez, her bekleyen istek yanıt, süre aşımı, iptal ya da süreç
bitişiyle tam bir kez kapanır, beklenmeyen çıkışta sınırlı yeniden başlatma ve
belge yeniden gönderimi vardır, `exit` yalnız `shutdown` yanıtından sonra
gider. Tanı şiddeti ve tamamlama türü sunucunun değerinden eşlenir; biçimleme
sağlayıcısı kayıtlıdır. Güvenilmeyen çalışma alanında `dil.lspYolu` yalnız
kullanıcı ayarından okunur. On altı sahte süreç testi ve gerçek `dillsp` ile
bir uçtan uca test CI'da koşar. **Açık (AUD-019):** gerçek VS Code Extension
Host kabulü. VSIX paketi ve sürüm uyum matrisi K-541 ile geldi.

## K-528 · 23 Aralık 2026 · Yayın yazısı okumayla uzlaşır (AUD-001)

**Kapandı; canlı prova açık.** Görünür kılma yazısının yanıtında yalnız kendi
kaydımız olduğu denetlenir; görünürlük ve değişmezlik sınırlı okumadan
beklenir ([ADR-156 K-528](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Kısmi yanıt, tümüyle eski yanıt, yabancı yanıt ve süre aşımı
`scripts/tests/yayin-islemi-test.py` içinde sınanır; her senaryoda yazı bir
kez gönderilir. **Açık:** atılabilir depoda gerçek değişmez yayın provası ve
yayın işinin güvenli yinelenmesi (K-523).

## K-529 · 23 Aralık 2026 · İmza doğrulama ek araç istemez (AUD-004)

**Kapandı.** Betik `xxd` kullanmaz; Bash ve OpenSSL 3 yeterlidir. Olumlu ve
olumsuz imza testleri `yayin_imzasi_testi` içinde koşar. **Açık:** Windows'ta uçtan uca
indirme ve doğrulama kabulü.

## K-527 · 23 Aralık 2026 · Site kararlı sürümü gösterir (AUD-005)

**Kapandı.** Başlık rozeti, yapısal verideki sürüm ve indirme adresi `v1.0.5`
oldu. Kurulum sayfasındaki "sürüm adayı", "V1 öncesi not" ve "1.0.0 için"
ifadeleri kararlı sürüme göre yazıldı; açıklama metni de öyle. Tarihsel haber
kayıtları değişmedi. Site testleri yeni değerleri kilitler.

## K-525 · 22 Aralık 2026 · v1.0.5 yayımlandı

**Kapandı.** `v1.0.5` (`3972f2bf`) [yayımlandı](https://github.com/merbay-erp/zee/releases/tag/v1.0.5); yayın değişmezdir ve
yayın sonrası doğrulama geçti. Kanıt [kararlı V1 kaydındadır](kararli-v1-kanitlari.md).
Geliştirme hattı aynı değişiklikte `1.1.0-dev` serisine geçti (ADR-064).
Sırada: RUSTSEC-2026-0486 için rustix yükseltmesi ve yayın işinin güvenli yinelenmesi (K-523 açık maddesi).

## K-524 · 22 Aralık 2026 · İlk kararlı sürüm v1.0.5

**Kapandı (K-525).** Sahip kararı uygulandı. `v1.0.4` mühürlendi ve üç sistem
raporu teslim edildi, ama yayın işi ilk adımında durdu (K-523); kaynakta kusur
bulunmadı. İlk kararlı sürüm `v1.0.5`tir; K-494, K-499 ve K-503 aynı kapsamla
geçerlidir. Bütün kabuller yeni kaynakta baştan alınır.

## K-523 · 22 Aralık 2026 · Yayın listesi gecikmesi

**Canlı yayında çalıştı (K-525).** Yayın işi yeni
taslağı ve yüklenen dosyaları listede sınırlı süre bekler; yabancı kayıtta
beklemez ([ADR-156 K-523](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
**Açık:** yayın işinin güvenli yinelenmesi. Önceki kararları taşıyan kayıt ve
makbuz zinciri tasarımı ile canlı prova ister; `v1.0.5` sonrasına bırakıldı.

## K-522 · 21 Aralık 2026 · İlk kararlı sürüm v1.0.4

**Yayımlanmadı; yerini sonraki sürüm kararı aldı.** `v1.0.3` paketleri üretildi ama
mühürlenemedi (K-521); kaynakta kusur bulunmadı. İlk kararlı sürüm `v1.0.4`tür;
K-494, K-499 ve K-503 aynı kapsamla geçerlidir. Riskler açık kalır. Kampanya,
kapı, prova, etiket yetkisi, üç P29 raporu ve yayın onayı yeni kaynakta
baştan alınır.

## K-521 · 21 Aralık 2026 · Yinelenen denemede onay kaydı

**Kod ve testler tamam; canlı üretimde henüz denenmedi.** `v1.0.3` üretimi
macOS kesintisinden sonra yinelendi, bütün işler geçti, ama mühürleme
GitHub'ın önceki denemenin onayını göstermemesi yüzünden durdu. Etiket izni
artık ilk denemenin `yetki` işinden taşınır; yayın işinin yinelenmesi
(`TOPARLA`) kapatıldı ([ADR-156 K-521](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Yeni test eski kodda canlıdaki iletiyle düşer. **Açık:** yinelenebilir
yayın için önceki kararı değişmez kayda bağlayan tasarım ve canlı prova.

## K-520 · 21 Aralık 2026 · Soket devri testinde 3 numaralı tanımlayıcı

**Kapandı; yalnız test yardımcısı değişti.** Tam test koşusunda systemd
soket devri vakası bir kez düştü. Dinleyici test sürecinde zaten 3 numaralı
tanımlayıcı olduğunda `dup2(3, 3)` işlemsizdir ve `FD_CLOEXEC` kalır; soket
yöneticiye geçmez. Yardımcı artık bayrağı açıkça temizler. Durumu zorlayan
vaka düzeltmeden önce aynı iletiyle düşer. Ürün davranışı değişmedi;
gerçek systemd devri bu yolu kullanmaz.

## K-519 · 21 Aralık 2026 · Yarıda kesilen üretimin yinelenmesi

**Kod ve testler tamam; canlı üretimde henüz denenmedi.** GitHub'ın makine
vermediği iki iş yüzünden sağlam bir etiket yayınsız kaldı. Üretim artık
yalnız iptal edilen iş için ve paketleme başlamadan yinelenebilir.
Başarısız iş, başlamış paketleme, ikinci küme ve altıncı deneme reddedilir
([ADR-156 K-519](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Kanıt: `yayin-omru-test.py`, `yayin-kabul-test.py` ve `yayin_imzasi_testi`.

## K-517 · 21 Aralık 2026 · İlk kararlı sürüm v1.0.2

**Yayımlanmadı; yerini sonraki sürüm kararı aldı.** `v1.0.1` etiketinin üç
sistem denemesi geçti, ama etiketten sonra master'a birleştirme yapıldığı
için yayın işinin güncel master koşulu sağlanamaz. Etiket yayınsız kalır.
İlk kararlı sürüm `v1.0.2`dir; K-494, K-499 ve K-503 aynı kapsamla
geçerlidir. Riskler açık kalır; muafiyetler başarılı test sayılmaz.
Kampanya, kapı, prova, etiket yetkisi, üç P29 raporu ve yayın onayı yeni
kaynakta baştan alınır. Etiketten yayına kadar master'a birleştirme
yapılmaz ([sürüm günü sırası](surum-runbook.md)).

## K-516 · 21 Aralık 2026 · Yüzde kodlu NUL

**Kapalı.** Ürün H'nin bayt fuzz'ı (GB-235): ham NUL reddedilirken `%00`
çözümünden doğan U+0000 sorgu ve form alanına geçiyordu. İncelemede çok
parçalı formun metin alanının ham NUL'u da geçirdiği görüldü.
[ADR-054 eki](../adr/054-strict-form-url-kodlamasi.md) iki yolda da
400 ister. `yuzde-kodlu-nul` [regresyon vakası](semantic-regresyon-korpusu.md)
düzeltme öncesi düşer. JSON metnindeki `\u0000` kapsam dışıdır ve
ölçülmedi. `v1.0.1` etiketinin kaynağı etkilenir.

## K-515 · 20 Aralık 2026 · İlk kararlı sürüm v1.0.1

**Yayımlanmadı; yerini sonraki sürüm kararı aldı.** `v1.0.0` etiketi
`f56784c6` kaynağına gönderildi, paketleri üretildi ve yayın onayı
verilmedi: aynı gün gelen iç inceleme iki yüksek bulgu (GB-233, GB-234)
gösterdi. Etiket değiştirilemez ve silinemez; yayınsız kalır. İlk
kararlı sürüm `v1.0.1`dir. Proje sahibi 20 Aralık 2026'da K-494, K-499
ve K-503 kararlarının aynı kapsamla `v1.0.1` için geçerli olduğunu
bildirdi. Riskler açık kalır; muafiyetler başarılı test sayılmaz.
`v1.0.1` için RC kampanyası, dış paket, sürüm adayı kapısı, koruma
provası, bağımsız master kabulü, etiket yetkisi, üç P29 raporu ve yayın
onayı yeni kaynakta baştan alınır.

## K-514 · 20 Aralık 2026 · Gövdeyle iç oturum alanı

**Kapalı.** İç inceleme bulgusu (GB-234): `Cookie` başlığı olmayan
oturumsuz istekte gövde satırı iç zarfta çerez satırı konumuna
geçebiliyor, herkese açık rota sahte `oturum` sözlüğü görebiliyordu.
Politikalı rotalar etkilenmiyordu. [RFC-0017 eki](../rfcs/0017-web-oturum-ve-csrf.md)
gövdenin çerez satırı olamayacağını sabitler.
`govdeyle-ic-oturum` [regresyon vakası](semantic-regresyon-korpusu.md)
düzeltme öncesi düşer. `v1.0.0` etiketinin kaynağı etkilenir; etiket
yayımlanmadı, kararlı sürüm `v1.0.1` olarak hazırlanır.

## K-513 · 20 Aralık 2026 · Satır okumasında sıra verme

**Kapalı.** İç inceleme bulgusu (GB-233): satırları kesintisiz gönderen
kimliksiz tek bağlantı aynı süreçteki öbür bağlantıları ve yeni
kabulleri durdurabiliyordu. [ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)
satır ve bayt okumasına 64 okumalık dilim getirir.
`satir-seli-sirasi` [regresyon vakası](semantic-regresyon-korpusu.md)
düzeltme öncesi düşer. Sınama macOS arm64'te yapıldı; Linux sonucu CI'a
bağlıdır. Gerçek ağ ve üretim yükü ölçülmedi. Bu commit yeni bir kaynak
oluşturur: `f56784c6` için alınan RC kampanyası ve kabuller bu kaynağa
taşınamaz.

## K-512 · 19 Aralık 2026 · Parametre tavanını aşan veritabanı yazmasında günlük izi

**Açık · v1.0.0 sonrası.** Ürün H gözlemi: `veritabanı_parametre_sınırı`
tavanını aşan parametreli `değiştirmeyi dene` çağrısı veritabanına
gitmeden başarısız oluyor ve sunucu günlüğünde iz bırakmıyor. Hata
değeri programa dönüyor; eksik olan işletmecinin göreceği tanı satırı.
Ürün kendi bildirimini düzeltti. Gözlem bu depoda yeniden üretilmedi.
İş, derleyici kaynağını değiştireceği için v1.0.0 adayına alınmadı.
Başlamadan önce depo içi yeniden üretim ve günlük satırının kapsamı
(parametre değeri yazılmadan) kararlaştırılır.

## K-511 · 19 Aralık 2026 · Zamanlayıcı hazırlık testi umask'tan bağımsız

**Düzeltme tamamlandı.** [RC kanıt adımları](rc-kaniti.md) sürüm kapısını
`umask 077` altında başlatır. `finite-timer-test.py` içindeki ret
sınaması 0755 izinli dizini `mkdir` kipiyle oluşturduğu için bu kabukta
dizin 0700 oluyor, ret gerçekleşmiyor ve kapı tek testte düşüyordu.
Test izni artık `chmod` ile açıkça verir. Denetlenen kural, test sayısı
ve kapı adımları değişmedi. `umask 022` ve `077` altında 39 test geçer.

## K-510 · 18 Aralık 2026 · TLS blok okumasında dilim sonu

**Düzeltme ve yerel regresyon tamamlandı.** Ürün H'nin bulgusu: TLS
üzerinde boyu 256 KiB'in bir katını birkaç KiB'a kadar aşan blokta
görev, artan baytlar TLS katmanında hazır beklerken soket olayına
takılıyordu. [ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)
dilim sonunu veri beklemesinden ayırır. `tls-blok-dilim-siniri`
[regresyon vakası](semantic-regresyon-korpusu.md) düzeltme öncesi dört
gövde boyunda düşer, sonrası geçer. Sınama macOS arm64'te yapıldı; Linux
sonucu CI'a bağlıdır. Bu commit yeni bir kaynak oluşturur: önceki
kaynağın RC kampanyası ve kabulleri bu kaynağa taşınamaz. Kararlı etiket
ve yayın için NO-GO sürüyor.

## K-509 · 17 Aralık 2026 · Bash 3.2'de başarısız denetimde durma

**Düzeltme ve yerel regresyon tamamlandı.** [GB-232](guvenlik-bulgulari-v1.tsv)
kapsamındaki 11 araç zinciri ve dört kurulum denetimi açık hata çıkışı
kullanıyor. [Regresyon testi](../scripts/tests/bash-durus-test.py) her koşulda
hem çıkış kodunu hem sonraki komuta ulaşılıp ulaşılmadığını denetler.
18 Aralık'ta kurulumun iki komut bloğu, hata mesajlarıyla birlikte
4 geçerli ve 16 geçersiz örnekte her iki Bash kipinde sınandı.
K-508'in canlı kabulü ve kararlı yayın için NO-GO sürüyor.

## K-508 · 16 Aralık 2026 · Yayın yaşam döngüsü

**P0 · Mekanizmalar ve yalıtılmış testler tamamlandı. Canlı kabul açık.**
[Dokuz kabul koşulu](yayin-kabulu.md) V1-P1-25 kapsamındadır.
17 Aralık'ta değişmez yayınlar etkinleştirildi ve [PR #224 kabulü](k508-master.md)
geçti. İlk [imzacı olayını](rc-imzacilari-v1.json) taşıyan master'da
depo değişkenini ve anahtar eşliğini doğrula. Altı iş, dört ZIP, yeni
koruma provası, bağımsız kabul ve gerçek dış RC sonucunu aynı SHA'ya
bağla. Üç nihai paket, P29 raporları ve sahibin son kararı bekleniyor.
Kararlı etiket ve yayın için NO-GO sürüyor.

## K-507 · 16 Aralık 2026 · Kararlı yayın kapıları

**P0 · Yayın engelli (BLOCKED).** [Paket üretimi ve yayın](yayin-kabulu.md)
ayrıldı. Yeni etiketin gönderilmesi tek başına yayın yetkisi vermez.
Aynı kaynak ve paket kümesi için RC kabulü, üç P29 raporu ve proje
sahibinin son onayı birlikte aranır. Yayın öncesi denetimden geçen
arşivler yeniden oluşturulmadan yüklenir.

**GB-230 kapandı.** GitHub ortamı ve etiket korumaları yönetici erişimiyle
ve ayrı koruma uygulamasıyla [gerçek Actions işinde](https://github.com/merbay-erp/zee/actions/runs/49747716193/job/153251285479)
doğrulandı. K-507 incelemesinde belirlenen yedi konu K-508 ile zorunlu kapıya alındı.
[Nihai kaynak ve paket kabulleri](kararli-v1-kanitlari.md) açık.

## K-506 · 15 Aralık 2026 · Salt okunur Windows kurulum kaynağı

**Düzeltme ve rc.5 denemesi tamamlandı.** Windows kurucusu kaynak
dosyaya dokunmadan doğrulanmış hazırlık kopyasını yazılabilir bırakıyor.
[Windows 10 denemesinde](urunlesme-p29-cihaz-kabul.md) imzalı rc.5
kuruldu, program ve LSP çalıştı, iki ikili ve manifest kaldırıldı.
Proje sahibi bu ortamı geçici kullanıcı ilkesiyle kabul etti.
Önceki ilke geri yüklendi. Nihai paket ayrıca sınanacak.

## K-505 · 15 Aralık 2026 · Windows 10 kurulum hatası

**İlk hatanın nedeni doğrulandı.** [P29 olay kayıtlarında](urunlesme-p29-cihaz-kabul.md)
PowerShell betik ilkesi `kur.ps1` çağrısını engelledi. Aynı istemcide
değerlendirme süresi de dolmuştu. Lisans etkinleştirildikten sonra
aynı makinedeki deneme K-506 ile tamamlandı.

## K-504 · 15 Aralık 2026 · Beta kurulum ve geri dönüş deneyi

**Bu kaynakta tamamlandı.** [3cc3a95c kanıtı](kararli-v1-kanitlari.md)
kaynak yedeğinin geri yüklenmesini, iki temiz derlemeyi, macOS'ta
rc.5 → beta → rc.5 geçişini ve iki anonim projede veri göçünü kapsar.
İki turun her birinde toplam üç yedek geri yüklendi. Nihai paketler kendi
kaynaklarında doğrulanacak.

## K-503 · 15 Aralık 2026 · Yalnız v1.0.0 için risk kabulü

**Karar kaydedildi.** [Kapsam ve kalan riskler](kararli-v1-kanitlari.md)
GB-229'da izleniyor. Bağımsız güvenlik ve kriptografi incelemeleri,
GB-109 ve GB-131'in kapanması, ürün ve sağlayıcı kabulleri bu sürümün
yayınını bekletmez. Teknik takip sürer. K-497 ve K-498 açık kalır.

## K-502 · 15 Aralık 2026 · Asgari sistem kararı

**Hedefler belirlendi.** [P29](urunlesme-p29-cihaz-kabul.md) için
Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10 22H2 x64 istemci.
Windows 10 kurulum ve kaldırma denemesi bu aşamada açıktı. K-506 ile
rc.5 için doğrulandı. Nihai paketlerin kabulü ayrıca bekleniyor.

## K-501 · 15 Aralık 2026 · İmzalı adayın iki ek CI denemesi

**Tamamlandı.** [rc.5 paketleri](urunlesme-p29-cihaz-kabul.md) Ubuntu
24.04 ve macOS 15.8.3'te imza, kurulum, program, LSP ve kaldırma
kontrollerinden geçti. Sonuçlar yalnız imzalı adayın kaynağını kapsar.

## K-500 · 15 Aralık 2026 · 1.0.0 kaynağının hazırlanması

**Hazırlanıyor.** Ana paket, fuzz bağımlılığı, iki kilit dosyası,
dil referansı ve çevrimdışı playground aynı sürümü izler. Etiketsiz
derleme `beta` kanalındadır. [Açık kabuller](kararli-v1-kanitlari.md)
tamamlanana kadar kararlı etiket ve yayın bekler. Nihai kaynakta
[sürüm kapıları](surum-runbook.md) yeniden doğrulanır.

## K-499 · 15 Aralık 2026 · K-333 sonrasındaki gözlem kararı

**Karar kaydedildi.** Proje sahibi v1.0.0 için yeni dört haftalık gözlem
istemedi. [135 commit'lik dönem ve sonraki 21 commit](urunlesme-p28-k481.md)
ayrı kayıtlardır. Uyumluluk ve çekirdek değişikliği denetimleri sürer.

## K-497 · 15 Aralık 2026 · Posta aktarımında aralıklı bekleme

**Açık.** Ürün H ekibinin macOS, PostgreSQL 16.11, Python 3.13 standart
istemcileri ve rc.5 (`3fe51d56`) ile sentetik veride bildirdiği iki tam
turda 262.144 bayt kabul edildi. 262.145 bayt için IMAP APPEND
`NO [TOOBIG]`, SMTP Submission `552` döndü. Bu sınır uygulamaya aittir.

- Ayrı bir turda APPEND yanıtı 180 saniye içinde gelmedi.
- Başka bir turda 26 vakadan sonra `smtplib` son DATA yanıtını beklerken
  `SMTPServerDisconnected` verdi. O sırada bir saniyelik örnekte
  `Reaktor::bekle` içinde `poll` görüldü ve iki TCP kuyruğu da boştu.
  Sonraki tekrar geçti. Bir saniyelik örnek tek çağrının süresini vermez.

[Blok sözleşmesinde](../spec/12-web-guvenlik-profili.md) 256 KiB bir
zamanlayıcı turunun işlem bütçesidir. [Blok okuyucu](../compiler/src/cli/ag_baglantisi.rs)
önce tamamlanmayı sınar. Tam 262.144 baytlık bir literal bu noktada
bitebilir. DATA'nın satır başı nokta işlemi ve sonlandırıcısı nedeniyle
aynı içerik boyutu farklı sayıda giriş baytı tüketebilir.
Bitmemiş blok tur sınırına ulaşınca yeni okumadan beklemeye geçer.
[TLS kanalı](../compiler/src/cli/ag_tls.rs) sonraki okumada önce kendi
tamponuna bakar. Soket kuyruğu boşken bu tamponun durumu ölçülmedi.
İki olayın aynı nedene bağlı olduğu gösterilmedi.

Yerel `d7f798b7` kaynağında üç süreç testi (büyük yanıt, dosya aktarımı,
iki literal sonrası komut) ve TLS üzerinden belleğe ham IMAP okuması
geçti. İki [test](../compiler/tests/ag_baglantisi_surec_testi.rs)
[dosyası](../compiler/tests/ag_baglantisi_tls_testi.rs) ve iki kanal
kaynağı rc.5 ile eş. Bu dört test, 256 KiB çevresinde TLS üzerinden
dosyaya alınan APPEND ve DATA akışını birlikte sınamıyor.

Kapanış için aynı kaynakta, aynı boyutlarda ve iki protokolde aktarım
evresini, tüketilen baytları, tur sonundaki çözülmüş veri miktarını ve
sonraki uyanma nedenini içerik kaydetmeden karşılaştır. Son yanıt,
süre ve bir sonraki komutun durumunu ayrı doğrula. P30 değerlendirmesinde
tek başarılı tekrarı düzeltme kanıtı sayma.

## K-496 · 15 Aralık 2026 · Alt sistemler ve yayın paketleri

**Kısmen tamamlandı.** [Üç sistem denemesi](urunlesme-p29-cihaz-kabul.md)
ve [beş kurulum raporu](surum-runbook.md) için araçlar hazır. CLI ile
LSP aynı kaynak, sürüm ve kanalı bildirmeli. Yükleme öncesi 21 dosya
ve arşiv listesi doğrulanıyor. İmzalı rc.5 için Ubuntu 24.04.5 ve macOS
26.6.2 denemeleri geçti. Windows 10 22H2 x64 masaüstünde imza ve
doğrudan CLI/LSP çalışması doğrulandı. PowerShell kurulum aşamasında
1 ile çıktı. Windows'ta kurulum ve kaldırma,
nihai kaynak ve kararlı dağıtımın sonuçları ayrıca kaydedilecek.

## K-494 · 15 Aralık 2026 · v1.0.0 kabul kararı

**Karar kaydedildi.** [K-494](kararli-v1-kanitlari.md) ile P27 kapsamındaki
10 öğrenci ve 5 profesyonel oturumu ile P29'un fiziksel Windows kabulü
v1.0.0 yayınını bekletmez. B-001 ve B-002 araştırma olarak açık kalır.
Önceki kayıtlar kendi tarihlerindeki kapsamı gösterir. Windows CI, minimum
sistemler, son paketler, ürün ve güvenlik denetimleri sürer.

## K-490–K-493 · 15 Aralık 2026 · Oturum ve sürüm kanıtları

| İş | Tamamlanan doğrulama | Açık sınır |
|---|---|---|
| K-490 | [Oturum testi](../dogfood/zeedili-com/scripts/oturum-test.mjs) yerel yıl geçişi, devam ve bozuk kaydı dört saat diliminde sınadı. | B-001 ve B-002 gerçek katılımcıları bekliyor. |
| K-491 | [Sürüm geçişi](surum-runbook.md) yalıtılmış kopyada, [RC paketi](rc-kaniti.md) sentetik verilerle ve [imza denetimi](tekrar-uretilebilir-surum.md) üç rc.5 paketinde sınandı. | Kararlı kaynağın gerçek kampanyası ve imzalı paketleri bekleniyor. |
| K-492 | [Anonim sayım](usability-kiti.md) ve [özet](usability-sonuclari/ozet-sablonu.md) K-016, K-093 ve K-180 ölçütleriyle karşılaştırıldı. | 15 sentetik form karar kanıtı sağlamaz. |
| K-493 | [Kalıcı veri deneyi](urunlesme-p08-kabul-20261019.md) iki ayrı PostgreSQL kümesinde 16 çağrı ve üç geri yüklemeyle tekrarlandı. | Canlı ürün ve sağlayıcı onayı bekleniyor. |

## K-477–K-489 · 14 Aralık 2026 · Kararlı V1 hazırlığı

[Karar ve ölçüm kapsamı](kararli-v1-kanitlari.md) · [Plan kaydı](urunlesme-plan-v1.tsv)

| İş | Tamamlanan doğrulama | Açık sınır |
|---|---|---|
| K-477 | [Onam ve kör oturum](usability-kiti.md), 15 sentetik akış | B-001/B-002 için gerçek 10+5, karar ve inceleme |
| K-478 | [rc.5 cihaz deneyi](urunlesme-p29-cihaz-kabul.md) ve yedi araç testi | Windows fiziksel kabulü, en düşük OS |
| K-479 | [Ham çıkış, geçiş, PostgreSQL ve kesinti sınaması](urunlesme-k479-yerel-kabul-20261214.md) | Ürün geri dönüşü ve tüm sağlayıcı arızaları |
| K-480 | rc.5 için eş ZIP, bundle ile geri yükleme ve yedi CI durumu | Kararlı etiketin kaynağı |
| K-481 | [K-174 tarihsel pencere](urunlesme-p28-k481.md), 135 commit | K-499 ile v1.0.0 için yeni süre aranmaz |
| K-482 | GB-219 ürün geçişi, yerel teslim 14/14, IMAP ve bağlantı 9/9 | İnternet, DNSSEC ve gerçek sağlayıcı |
| K-483 | [Sıkı hizmet profili](../adr/193-isletim-sistemi-izolasyonu.md), iki gerçek Ubuntu hizmeti geçti, GB-217 bu kapsamda kapandı | Süreç içi yalıtım, macOS ve Windows |
| K-484 | [Yayın sırası](surum-runbook.md), rc.5 paket ve tatbikat eşliği, olumsuz veri testleri | Değişen akışın gerçek etiket koşusu |
| K-485 | [Kararlı kanal](../adr/093-deterministik-build-kimligi.md) ve sürüm eşliği, izole Git sınamaları | Nihai sürüm kabulü |
| K-486 | [P05 ve P08 kaynak uyumluluğu](urunlesme-p08-kabul-20261019.md), altı pakette rc.4, rc.5 ve rc.4 tekrarında 343/343 | Kalıcı veri ve canlı geri dönüş |
| K-487 | [Ortam testleri](p36-ignored-kampanyasi-20261214.md) 51266b8a üzerinde macOS 27/27, Linux 4/4 ve Windows 6/6 | Önceki 0102f076 kaynağında ilk HTTP hatasının nedeni |
| K-488 | [Gizlilik taraması](../adr/087-acik-depo-urun-gizliligi.md) aynı satırın eşleşmelerini yalnız tarama içinde yeniden kullanır. Uzun satır ve konum testleri geçti. | GB-131 için GitHub teyidi |
| K-489 | [rc.5 Windows](urunlesme-p29-cihaz-kabul.md) Nano Server ve Server Core provaları, altı ikili için [ayrı geliştirme tatbikatı](kararli-v1-kanitlari.md) | Fiziksel Windows ve en düşük desteklenen sistemler |

> `a57290f7a1c1fad07cda3f266b2a221f09aa6404` için [K-298 yerel kabulü](urunlesme-k298-kabul-20261016.md) dört stdio kohortunda gözlemsel p95 200 ms hedefini, macOS teslim/kurulum, ordinary UTF-16 ve dar IDE işlev kabulünü kaydeder. Aynı SHA'da ikinci RSS ve dört ASan/Miri3/tam RC kapısı geçti; K-298 dar kabulü kapalı, P19 kısmi kalır. Belge takip commit’i gerçek dış son kapı makbuzuna bağlıdır. [S4](urunlesme-s4-kabul-20261015.md) ve [S3](urunlesme-s3-kabul-20261015.md) kendi kaynaklarında tarihseldir; ürün, insan, fiziksel platform ve yayın kapıları açıktır.

Bu belge 1 Eylül 2026 ayrıntılı incelemesi ile 2 Eylül'deki ikinci ve üçüncü
dış incelemelerin depo içindeki kalıcı, sıralı iş karşılığıdır. Yeni dil
özelliği P0 omurga işleri kapanmadan öne
alınmaz. Bir madde yalnız kodla değil; gerekiyorsa RFC/ADR, normatif spec,
olumlu/olumsuz test, sürüm notu ve v1 kapısı birlikte güncellendiğinde kapanır
(ADR-010 ve kök [AGENTS.md](../AGENTS.md)).

Durumlar: **SIRADA** · **AÇIK** · **KISMEN** · **KAPALI**.

## Uygulama sırası

1. Tamamlanan önkoşul: K-095 registry metadata güveni (378 test).
2. B-001/K-096 ve B-002/K-093 araştırmaları v1.0.0 için muaf (K-494).
3. Tamamlanan compiler omurgası: B-003/K-097, B-004/K-098, B-005/K-099,
   B-006/K-100, B-010/K-101, B-018/K-102 ve B-019/K-103–K-104 (413 test).
4. Güvenlik incelemesi: K-105 ağ deadline/bellek, K-106 process içi oturum
   kotası ve K-107 LSP tek-girdi sınırını kapattı (426 test).
5. K-108/ADR-020 her semantic HIR düğümünde kaynak aralığını zorunlu yaptı;
   B-020 kapandı (427 test).
6. K-109/ADR-021 production panic audit'inde 46 noktayı temizleyip dört crate
   köküne kalıcı lint kapısı koydu; B-014 kapandı (429 test).
7. K-110/ADR-022 lexer/parser'a kalıcı saldırı korpusu, deterministik UTF-8
   üretimi ve gecelik libFuzzer hattı kurdu; B-015 kapandı (432 test).
8. K-111 morfoloji üret→çöz uzayını, bütün-aday A002 kararını, NFC/NFD
   sınırını ve gecelik mutation hattını büyüttü; B-016 kapandı (435 test).
9. K-112/ADR-023 parser AST ve bağlı typed-HIR arasındaki yürütülebilir
   invariant kapısını kurdu; B-017 kapandı (440 test).
10. K-113/ADR-024 parser kurtarmasını cümle+dengeli girinti sınırlarına,
    çoklu tanıyı kaynak sırası+20 kayıt bütçesine bağladı; B-021 kapandı
    (447 test).
11. K-114/ADR-025 tanı kodu↔anlam bağını 148 kayıtlı sürüm fixture'ı ve üç
    yeniden kullanılamaz mezar taşıyla sabitledi; B-022 kapandı (448 test).
12. K-115/RFC-0022/ADR-026 bütün runtime IO çağrılarını sürümlü kanonik
    trace/replay protokolüne ve `dil iz kaydet/oynat` CLI'ına bağladı; B-027
    kapandı (455 test).
13. K-116/RFC-0023/ADR-027 tohum→dizi algoritmasını, tam i64 aralığını,
    sanal saati ve hermetik adaptör gözlemlerini `zee-io-1` profiline bağladı;
    B-028 kapandı (460 test).
14. K-117/ADR-028 `.zep` yollarını NFC'ye kanonikledi; Tier-1 işletim sistemi
    fixture'ı ve 80 vakalık kalıcı saldırı korpusuyla B-030/B-031 kapandı
    (463 test).
15. K-118/ADR-010 revizyonu 71 RFC/ADR/spec belgesini test dosyalarına bağladı;
    README canlı sayılarını depo ağacından üreten araçla B-043/B-044 kapandı
    (465 test).
16. K-119 tam parser token izini 33 golden programın dağınık-boşluk
    varyantında eşitleyip iki tarafı ayrıştırarak B-042'yi kapattı (467 test).
17. K-120 definition/rename'i `SymbolId`/`IslemId`/`YapiId` typed-HIR
    dizinlerine geçirerek B-041'i kapattı (475 test).
18. K-121 iki fazlı yerel çağrı kısıtı birleşimiyle B-007'yi kapattı
    (481 test).
19. K-122 `zee-tr-1` davranışını SHA-256 semantic kayıt + Git-geçmişli CI
    koruğuyla immutable yaptı; B-008 kapandı (482 test).
20. K-123 kök `conformance/` alanındaki JSON Schema, 27 çözüm/karar ve 21
    üretim vakasıyla B-009'u kapattı (483 test).
21. K-124 `zee-esz-1` JSON Schema ve 10 kaynak+gözlem vakasıyla B-011'i
    kapattı (484 test).
22. K-125/ADR-029 örtük Ondalık↔binary float FFI eşlemesini yasaklayıp
    B-012'yi kapattı (485 test).
23. K-126/ADR-030 bütün yaprak ve bileşik AST ifadelerine kesin kaynak zarfı
    yayıp HIR, tanı ve LSP tüketimini bağladı; B-050 kapandı (490 test).
24. K-127/RFC-0024/ADR-031 proje+paket yetkinliklerini compile/runtime
    kapısına, native istemciyi rustls HTTPS + origin/DNS/IP/redirect
    korkuluklarına bağladı; B-023/B-049 kapandı (501 test).
25. K-128/ADR-032 atomik replace'i Linux/macOS mode+uid+gid+ACL/xattr ve
    Windows DACL/security/named-stream korumasına bağladı; taşınamayan metadata
    fail-closed kaldı ve B-048 kapandı (506 test).
26. K-129/RFC-0025/ADR-033 ortak `KaynakSinirlari` profilini kurdu; kaynak,
    token, proje toplamı, çalışma adımı, çıktı, koleksiyon, görev, dosya okuma
    ve LSP toplam bellek/yanıt dilimini merkezîleştirdi. B-025 heap-byte ve
    bağlantı muhasebesi için kısmen açıktır (513 test).
27. K-130 aynı profile 16 MiB bütçeli metin üretimini, yaklaşık 64 MiB
    muhafazakâr saklanan değer zarfını, görev ortamı klonlarını ve 64
    süreç-geneli inbound+outbound bağlantı iznini bağladı. B-025 eski domain
    sabitlerinin tek tipe göçü için kısmen açıktır (517 test).
28. K-131 HTTP/ağ, web oturumu, IO izi, LSP, paket/registry, tanı, atomik
    metadata ve kilit sürelerinin eski yerel sayılarını davranış değiştirmeden
    ortak profilin domain görünümlerine taşıdı. Mimari sahiplik testiyle B-025
    yalnız LSP outbound yanıtının sonuç büyümeden bütçelenmesi için kısmen
    açıktır (518 test).
29. K-132 bütün LSP outbound gövdelerini tahsis sırasında 8 MiB'ta kesen
    sınırlı JSON yazıcısına taşıdı. Rename düzenlemeleri ve diagnostics tek tek
    akar; taşma kimlikli istekte `-32001`, bildirimde sınırlı `logMessage`
    üretir. Geçerli JSON ve mimari bütçe regresyonlarıyla B-025/V1-P0-31
    kapandı (521 test).
30. K-133 B-026'nın ilk audit dilimini kapattı: çıktı, girdi, dosya, web,
    oturum, eyleyici ve rastgelelik etkilerinin hemen önünde son tarihi yeniden
    denetler. Görev HTTP öncesi sıra verdikten sonra kalan süreyi yeniden
    hesaplar; dolmuş istek adaptöre hiç girmez (523 test).
31. K-134 web istek yaşam döngüsünü transaction'a bağladı. Oturum ve çerez
    mutation'larıyla ilk HTTP yanıtı başarıda birlikte commit edilir; timeout,
    runtime hatası, yanıtsız rota veya socket yazma hatasında birlikte geri
    alınır. Gerçek TCP ve hermetik regresyonlarla B-026 kapandı (527 test).
32. K-135 B-029'un taşıma/cache/kalıcılık dilimini kapattı. HTTPS-only statik
    ayna, redirect/proxy ve private-IP korkulukları; ardışık root taşıması;
    CAS korumalı atomik monoton durum; tam metadata+yayın doğrulamasından sonra
    salt-okunur SHA-256 nesne deposu ve çevrimdışı hit/miss çalışır (533 test).
33. K-136 exact `ad@X.Y.Z` bağımlılığı HTTPS origin + ağ dışı root pinli
    `proje.dil` alanlarına, `proje.kilit` v3 kimliğine ve açık ağ kullanan
    `ekle/kilitle/paketler --yenile` CLI zincirine bağladı. Normal derleme/LSP
    proje-local doğrulanmış cache'den ağsız çalışır; `.zep` kaynakları atomik,
    exact doğrulanan ve salt-okunur kurulur. P017 ve uçtan uca gerçek imzalı
    registry ve duyuru-kümesi politika regresyonuyla V1-P1-07/B-029 kapandı
    (539 test).
34. K-137/ADR-034 `Depo` sınırını, production'da kalıcı ortak oturum ve oran
    deposunu, tek-hop kanonik `Forwarded` kimliğini ve process başına tek
    worker/N süreç modelini kurdu. İki gerçek CLI sürecinde login, restart,
    çapraz logout ve ortak altıncı-deneme 429 kanıtıyla B-046 kapandı
    (547 test).
35. K-138/ADR-035 JSON-RPC sınırını protokol-kesin yaptı. RFC 8259 sayı
    durum makinesi sayıyı float'a çevirmeden kayıpsız lexeme taşır; duplicate
    alan reddi, `-32700/-32600/-32601/-32602`, UTF-8 hata devamı ve bildirim
    sessizliği ayrı regresyonlarla B-051'i kapattı (556 test).
36. K-139/ADR-036 CLI'a özel `GuvenliOrigin` tipini kaldırdı. `--web-proxy`,
    `Host`, `Forwarded host` ve unsafe `Origin`, outbound allowlist ile aynı
    `AgHedefi` DNS/IPv6/port parser'ını kullanır. Production listener sabit
    loopback bind'i ve kabul edilen loopback peer'i birlikte doğrular; B-052
    kapandı (558 test).
37. K-140/ADR-037 HTTP request-line, header ve gövdeyi tek byte parser'ında
    yalnız CRLF, origin-form, HTTP/1.0/1.1, tek kurallı Content-Length ve exact
    UTF-8 gövde profiline bağladı. TE, obs-fold, NUL, kayıplı dönüşüm ve fazla/
    eksik framing kalıcı korpus ile ayrı libFuzzer hedefinde reddedilir; B-053
    kapandı (566 test).
38. K-141/ADR-038 sabit `cargo-deny` ile compiler+fuzz RustSec/lisans/ban/
    kaynak denetimini, kilitsiz CI fallback yasağını ve iki üretimli SHA-256
    manifestli gerçek offline vendor derlemesini kurarak B-054'ü kapattı
    (570 test).
39. K-142/ADR-039 playground köprüsünü sürümlü ABI v2'ye taşıdı. Kayıtlı
    başlangıç pointer'ı+exact boy, strict UTF-8, sorgulanabilir sonuç kaydı,
    yanlış/çift bırakmada durum koruması, native+gerçek wasm32 host testi ve
    ayrı libFuzzer hedefiyle B-055 kapandı (575 test).
40. K-143/ADR-040 playground kaynak ve soru girdisini merkezî fakat ayrı
    8 MiB kaynak, 1 MiB/4.096 satır soru bütçesine bağladı. ABI v3 limitleri
    hosta bildirir; Rust kopya/satır tablosundan, tarayıcı UTF-8 byte dizisi ve
    WASM tahsisinden önce reddeder. B-056 kapandı (579 test).
41. K-144/ADR-041, 48 kritik üretim işlevini sabit Clippy ölçüsü ve incelenmiş
    tabana bağladı. Yeni/kayıp işlev, biriken satır/karmaşıklık büyümesi ve
    bayat Markdown raporu CI'ı durdurur; B-035 kapandı (585 test).
42. K-145/ADR-042, 53 dosyadaki 349 fark bloklu biçim borcunu sabit
    `rustfmt` ile tek mekanik dilimde temizledi; üç platformlu
    `cargo fmt --all -- --check` kapısını açtı ve B-037'yi kapattı.
43. K-146/ADR-043 bütün gerçek Cargo/libtest vakalarını 21 birincil faza
    sahipledi. Sahipsiz/yinelenen test ve bayat matris fail-closed; her Tier-1
    işi test/pass/fail/ignored/süre ile regression, fuzz ve conformance bağını
    ayrı summary+artefakt olarak raporlar. B-038 kapandı.
44. K-147/ADR-044 parser, checker, typed HIR, runtime, morphology,
    concurrency ve security altındaki 17 minimal `.dil` vakayı K-kimliği,
    faz, kip, kesin tanı spanı, exit ve stdout beklentisiyle manifestledi.
    Ağaç birebirliği/minimality ve ayrı faz raporuyla B-039 kapandı.
45. K-148/ADR-045 dokuz parse/checker/HIR/runtime/yürütme/LSP/bellek yüzeyini
    25 turluk ham örnek, p50/p95, JSON, Markdown ve sürümlü TSV tarihçesine
    bağladı. Shared CI yalnız summary+90 günlük artefakt üretir; hard eşik
    ancak sabit adanmış runner'da açıkça etkinleşir. B-040 kapandı (603 test).
46. K-149/ADR-046 bütün production Rust ağacını bugün 38 üst sahibe, exact doğrudan
    kenar tabanına ve izinli katman yönüne bağladı. Yeni/kayıp modül,
    eklenen/kaldırılan kenar ve ters katman geçişi fail-closed'dur. Morfoloji→
    paket SHA-256 ve tedarik→runtime takvim terslikleri temel sahiplere
    taşındı; B-057 kapandı (607 test).
47. K-150/ADR-047 exact production graph'ına SCC kapısı koydu. Tanı↔kaynak
    bütçesi ve checker↔HIR çevrimleri bağımsız temel/model sahipleriyle
    kırıldı. Tek kalan paket/registry/tedarik SCC'si K-160 kaldırma işi ve
    1 Ekim 2026 son tarihli gerekçeli geçici izindir; açıklamasız çevrim
    sıfırdır. B-058 kapandı.
48. K-151/ADR-048 bütün GitHub Actions kullanımlarını immutable commit SHA'ya,
    sürümlü exact pin kaydına ve haftalık fakat otomatik birleşmeyen Dependabot
    güncelleme akışına bağladı. Workflow token'ları salt-okunur, checkout
    kimliği kalıcı değildir; B-059 kapandı.
49. K-152/ADR-049 her benchmark satırını gerçek tam Git SHA, ayrı milestone,
    temiz çalışma ağacı, OS/CPU/RAM/Rust/release ve ölçüm başına gerçek
    örnek/ısınma semantiğine bağladı. RSS'in tek süreç-tepe görüntüsü olduğu
    artık makine-okunurdur; B-060 kapandı.
50. K-153/ADR-050'nin uygulama dilimi eski engine ölçümünü
    `lsp_engine_initialize` diye doğru adlandırdı; gerçek dillsp process
    spawn→stdio framing→tam capabilities yanıtını ayrı
    `lsp_process_cold_start` olarak ölçüyor. Tier-1 gerçek ikili testi ve CI
    kablosu hazırdır. Exact temiz `a2693d6…` uygulama commit'indeki 25 örnek
    process p50 1,557 ms/p95 1,997 ms tabanını verdi; B-061/K-153 kapandı.
51. K-154/ADR-051'in uygulama dilimi 2k/5k/10k/20k satır tam-metin
    `didChange` eğrisini, p95 250/500/1000 ms ilk-aşım raporunu ve bugünkü tam
    belge→lexer/parser→resolver/checker→typed-HIR invalidation sınırını
    görünür yaptı. Exact temiz `59580cd…` uygulama commit'indeki 25 örnek
    2k/5k/10k/20k p95'i sırasıyla 167,281 ms / 1.081,746 ms / 4.669,372 ms /
    20.159,636 ms ölçtü; üç eşik de ilk kez 5k'da aşılır. Optimizasyon
    yapılmadı; B-062 kapandı.
52. K-155/ADR-052, 17 semantic regresyonu exact `fixed_by`, kanıtlıysa
    `introduced_by` ve `guaranteed_since=0.8.0-dev` alanlı v2 manifeste
    taşıdı. Tarihsel introduced commit'ler reproducer olmadan tahmin edilmedi.
    Git koruğu yayımlanmış provenance'ı korur. K-155A/ADR-053 başlık regex'ini
    kaldırdı; sabit başlangıçtan sonraki her compiler kaynak commit'i mesajdan
    bağımsız beyan taşır ve bugfix exact fixture ister. Geçici gerçek Git deposu
    red/kabul/yeniden-yazım yollarını uçtan uca kanıtlar; B-063/B-064 kapandı.
53. K-176/ADR-054 sorgu ve form alanlarında eksik/kuralsız `%xx` ile çözüm
    sonrası geçersiz UTF-8'i rota çalışmadan 400'e çeviren strict uygulamayı
    ekledi. `web` kipli kalıcı fixture exact `32247c7…` uygulama SHA'sına ve
    compiler semantic bugfix beyanına bağlıdır; B-065 kapandı.
64. K-165/ADR-073 aynı aracı Rust ve Go ile bayt bayt eşdeğer yazıp kaynak
    satırı, test, derleme/çalışma süresi, tepe RSS ve sürtünme sayısını exact
    SHA tarihçesine bağladı; Zee'nin kaybettiği yerler belgede açık.
63. K-164/ADR-072 ikinci gerçek ürünü farklı iş yükünde kurdu: `kanit-ozeti`
    dokuz kayıt defterinden `docs/kanit-ozeti.md` üretir (10 birim/19 test,
    bayt bayt tazelik kapısı). On altı sürtünmeden ikisi compiler düzeltmesi
    (elmas birim içe alımı, birim kökenli tanı), on biri korpus çifti oldu.
62. K-169/ADR-071 kurulum-kaldırma sözleşmesini ve sürüm runbook'unu kurdu:
    `SHA256SUMS` doğrulamalı kur, manifestli ve no-clobber kaldır betikleri
    (bash + PowerShell), gerçek ikililerle Unix entegrasyon testi, üç platform
    tatbikat workflow'u ve sürüm günü sırası.
61. K-166/ADR-070 tanı kalitesi kapısını kurdu: golden'a 11 acemi hatası
    mutasyonu, sınıf başına öneri/işaret/gürültü ölçütü; S007 öneri, gövde
    dışı parametre satırı S004 ve A001/A007 tekrar ayıklaması ilk altı ihlali
    sıfırladı; insan verisi gelene kadar “en sık” korpus frekansıdır.
60. K-173/ADR-069 uzun soak kapısını kurdu: golden derleme + yürütme döngüsü ile
    gerçek `dillsp` didChange döngüsü süre bütçesince koşar, iki sürecin RSS'i
    örneklenir, ısınma sonrası büyüme %10 ve 32 MiB'ı birlikte aşarsa kalır;
    tarihçe temiz ağaçtan exact SHA ile yazılır, haftalık workflow 30 dk koşar.
59. K-168/ADR-068 sürüm ikilisini tekrar üretilebilir yaptı: iki bağımsız temiz
    klonda sabit toolchain + `--remap-path-prefix` + `SOURCE_DATE_EPOCH` ile eş
    SHA-256 zorunlu; SPDX SBOM, SLSA provenance ve Ed25519 imza deterministik
    üretilir/doğrulanır; `surum-adayi` workflow'u `v*` etiketinde koşar.
58. K-172/ADR-067 dogfood korpusunu kurdu: `dogfood/` altındaki her `.dil`
    ürün slug'ı, K-işi/dilimi, kip, beklenti ve exact çıktı/tanıyla manifestte;
    ilk taban 4 gereksinim aynası ve F007/F012/F030/F032 ret+çözüm çiftleri
    ürün politikasıyla derlenip hermetik koşar. Eksik F030–F032 günlük
    dilimleri yazıldı; GB-020/GB-021 gerçek adaptör birim testleriyle kapandı.
57. K-170/ADR-066 güvenlik kanıtını tek kapıda birleştirdi: ardışık `GB-NNN`
    bulgu kaydı (15 kapalı, 4 kabul edilen sınır, 3 açık düşük/orta), açık
    kritik/yüksek sıfır kuralı, `tedarik` workflow'unda sürekli kip ve etiket
    öncesi exact HEAD RC fuzz + clippy + tam test isteyen sürüm adayı kipi;
    kök `SECURITY.md` bildirim kanalını ve önem sözlüğünü tanımlar.
56. K-171/ADR-065 spec altındaki 169 normatif maddeyi parmak-izi kimliğiyle
    exact `<dosya>::<işlev>` test kanıtına bağladı; 151 kanıtlı, 16 gerekçeli
    kısmi ve 2 açık madde deterministik raporda görünür, kayıtsız/bayat madde
    ve kayıp test işlevi CI'ı durdurur. Kısmi liste K-166/K-172 girdisidir.
55. K-167/RFC-0028/ADR-064 kalıp kelimesi, koşul yüklemi, CLI komutu, biçim,
    profil, ABI, API ve tanı yüzeyini giriş sürümlü tek envantere, kaldırmayı
    ardışık `DEP-NNN` kaydı + bir alt sürüm serisi süre + göç yoluna bağladı.
    Cargo sürümü `0.8.0-dev` serisine çekildi; `dil::tedarik` DEP-004 ile
    kaldırılıp B-072 kapandı. K-177 önce CI görmemiş 126 commit için bütün
    kapıları yerelde koşup kritik işlev eğilim kırığını bölmeyle kapattı.
54. K-156/ADR-055 dört gecelik hedefin koşu sonu coverage korpusunu cache'ten
    bağımsız, SHA-256 seed manifestli ve kaynak commit+run provenance'lı 90
    günlük artefakta taşır. Doğrulayıcı Linux/macOS hash yollarını ve
    manifest↔ağaç birebirliğini gerçek geçerli/bozuk artefaktla sınar; repo
    seed'i `cmin`+stable replay+insan review'u ister. B-066 kapandı.

## P0 — V1 öncesi dil ve derleyici omurgası

- **B-001 · KISMEN (v1.0.0 için muaf, K-494) — K-016 işlem çağrısı sözdizimini
  kesinleştir.** Serbest üretim, kör A/B/C kartları, dengeli sıra, anonim form
  ve alt grup+teknik karar eşikleri
  [karar paketinde](k016-cagri-karar-paketi.md) önden bağlandı. Gerçek 10 çocuk
  + 5 profesyonel verisi gelmeden tek yüzey seçilmiş veya iş kapanmış sayılmaz.
- **B-002 · AÇIK (v1.0.0 için muaf, K-494) — K-093 gezme zihinsel modelini kullanıcıyla doğrula.**
  Değer-sonuç imleci makine tarafında tamamdır; V1-P1-05 için 10 öğrenci +
  5 profesyonel eşiği [usability kitinde](usability-kiti.md) bekler.
- **B-003 · KAPALI (K-097) — expression grammar büyüme mimarisini
  kararlaştır.** Primary → erişim/postfix → çağrı → aritmetik → birleştirme →
  karşılaştırma → boolean sırası, tam bölge tüketimi ve yeni yüzey uzatma
  protokolü RFC-0021/spec-20/ADR-002'de bağlandı. Sekiz bağımsız conformance
  testi güçlü birleşimleri, işlem-adı kuyruğunun postfix'i gölgelememesini,
  tam sıfır-argüman çağrısını, en uzun çağrıyı ve fail-closed sınırları korur;
  fiziksel fonksiyon/modül parçalama B-005/K-099'da davranış korunarak bitti.
- **B-004 · KAPALI (K-098) — domain özelliklerini core AST'den ayır.**
  HTTP, sensör, CSRF ve parola yüzeyleri kaynak yazımı değişmeden tek generic
  `Intrinsic { kimlik, argumanlar }` düğümüne indirildi. Tür imzası,
  yetkinlik ve etki ADR-011'deki merkezi kayıtta birleşti; kapalı sensör koşulu
  genel olumsuzlamayı kullanır. Yedi lowering/imza testi ve mevcut davranış
  korpusuyla V1-P0-09 kapandı. Fiziksel handler ayrımı B-005/K-099'da
  tamamlandı; proje/paket izin politikası B-023/K-127 ile kapandı.
- **B-005 · KAPALI (K-099) — mega fonksiyon büyümesini durdur.** Parser
  cümle/ifade; checker cümle/ifade/çağrı; runtime cümle/ifade handler'larına
  ayrıldı. Kök dosyalar sırasıyla 2709→1160, 3067→963 ve 3181→1965 satıra
  indi. ADR-012 ve [faz rehberi](derleyici-faz-sinirlari.md) sahipliği bağlar;
  üç mimari test handler'ların köke dönmesini ve ilanlı satır bütçelerinin
  sessizce aşılmasını engeller. Kullanıcı yüzeyi ve davranış değişmedi.
- **B-006 · KAPALI (K-100) — type checker'ı katmanlaştır.** Checker kökü
  yalnız 143 satırlık geçiş orkestrasyonu ve public yeniden dışa aktarım
  taşır. Türler, bağlam, sembol, akış, çağrı, public sözleşme,
  etki/yetkinlik ve dönüş/control-flow tek sahipli modüllere ayrıldı. Eski
  `eylem.rs` davranışı checker'ın `etki` katmanına alındı; public
  `Tur`/`VeriTuru`/`SozlukDegerTuru`/`ad_cozumle` API'si korundu. ADR-013,
  [katman rehberi](checker-katmanlari.md) ve beş mimari test yeniden birleşmeyi
  durdurur; kaynak semantiği değişmedi ve V1-P0-11 kapandı.
- **B-007 · KAPALI (K-121) — yerel çağrı kaynaklı inference'ı sıra bağımsız yap.**
  Checker kopya AST'de erişilebilir ana/test çağrılarını keşfeder; her
  `IslemId` ve parametre konumu için eşit/sayısal-kapsayıcı kısıtları
  birleştirir. Asıl AST, tanı ve typed HIR yalnız nihai imzayla bir kez
  üretilir. Skaler, liste, çok parametre ve iç içe çağrı grafiğinin iki
  sırası, iç blok kurtarması ve birleşmeyen T017 çifti altı regresyonda
  sabittir. Ayrıntı
  [çağrı çıkarımı rehberindedir](cagri-cikarimi.md).
- **B-008 · KAPALI (K-122) — `zee-tr-1` profilini immutable koru.** Profil
  dökümü, 11 ham sınır yüzeyi ve 4.096 kökün 53.248 üretim+çözüm vektörü
  kanonik SHA-256 kaydına iner. Davranış değişirse test, yayımlanmış fixture
  güncellenir/silinirse Git tabanlı CI koruğu kırılır. Yeni davranış yalnız
  yeni `zee-tr-N` kimliği ve yeni fixture ile eklenebilir. Bakım protokolü
  [profil uyumluluk rehberindedir](morfoloji-profil-uyumlulugu.md).
- **B-009 · KAPALI (K-123) — morfoloji conformance korpusunu compiler'dan
  bağımsızlaştır.** Depo kökündeki sürümlü JSON Schema ve `zee-tr-1.json`;
  profil/ek tablosunu, 27 yüzey→sıralı kök+ek→kapsam kararı ile 21
  kök+ek→kanonik/geçersiz üretimi taşır. Rust testi veriyi yalnız tüketir;
  ikinci compiler iç adlara bağlı değildir. Korpus+şema K-122 tarih koruğunda
  immutable'dır. Ayrıntı [conformance rehberindedir](morfoloji-conformance.md).
- **B-010 · KAPALI (K-101) — semantic ID modelini kur.** `YapiId`, `IslemId`
  ve `SymbolId` newtype'ları eklendi. `Tur::Yapi` artık depolama indeksi değil
  kimlik taşır; yapı erişimi ayrı kimlik→konum dizinindedir. İşlem imzaları ve
  özyineleme yığını `IslemId`, sembol tablosu ad→(`SymbolId`, tür) kullanır.
  Checker `Degisken`/`YeniYapi`/`IslemCagrisi` bağlarını AST'ye yazar. ADR-014,
  [rehber](semantic-kimlik-modeli.md), üç davranış ve bir mimari testle
  V1-P0-12 kapandı. Faz tipleri B-018/K-102, typed HIR ve bağlı runtime tüketimi
  B-019/K-103–K-104 ile tamamlandı.
- **B-011 · KAPALI (K-124) — gözlenebilir concurrency determinizmini V1
  garantisi yap.** `zee-esz-1` profili kaynak sıralı poll/uyanış, ortam
  snapshot'ı, örtüşen sanal süre, sonuç bağlama, iç görev ağacı, ortak IO,
  hata/son tarih/çıkış iptali ve atomik eylemi 10 derleyiciden bağımsız
  kaynak+gözlem vakasına bağlar. Gelecekte çok çekirdekli runtime yalnız çıktı,
  süre, dosya etkisi ve sonlanma kodunu birebir koruyan iç optimizasyon olabilir.
  JSON Schema+korpus genel Git-tarih conformance koruğunda immutable'dır;
  ayrıntı [eşzamanlılık conformance rehberindedir](eszamanlilik-conformance.md).
- **B-012 · KAPALI (K-125/ADR-029) — Ondalık↔binary float dönüşümünü yalnız
  açık ve kayıplı yap.** Eski `GerçekSayı↔double` taslak eşlemesi kaldırıldı.
  `Tur`/`Deger` binary float taşımaz; Stage 0 FFI yüzeyi sunmaz. Gelecekteki
  `float`/`double` köprüsü deklarasyon+çağrıda görünür `kayıplı` işareti,
  `Sonuç` ve açık IEEE 754 yuvarlama/özel-değer sözleşmesi olmadan eklenemez.
  Mimari regresyon exact Ondalık değerini ve RFC/ADR tazeliğini korur;
  V1-P0-28 kapandı (485 test).

## P1 — Compiler sağlamlığı

- **B-013 · KAPALI (K-096 hazırlığı) — stale v0 parser yorumlarını temizle.**
  `Ayristirici::islem_adlari` artık dosya/birim başlıklarının ön-tarandığını,
  tanım sırasından bağımsız çağrı ve karşılıklı özyinelemeyi doğru açıklar;
  tarihsel karar günlüğü eski davranışı açıkça tarihsel diye korur.
- **B-014 · KAPALI (K-109) — production `unwrap/expect` audit'i.** 46
  production `unwrap`/`expect`/`panic!`/`unreachable!` noktası kaldırıldı.
  Kullanıcı/bozuk AST/IO durumları T016, C000, `Result` veya açık CLI hatasına
  iner; scheduler process'i düşürmez. `lib`, `dil`, `dillsp` ve `olcum`
  crate'leri test dışı derlemede bu dört kalıbın yanında `todo!` ve
  `unimplemented!`ı da Clippy `deny` ile reddeder. `SymbolId`nin iki 32-bit
  kapasite assertion'ı ayrı `usize` bileşenlerle kaldırıldı. ADR-021,
  [uygulama rehberi](production-panic-politikasi.md) ve iki regresyonla
  V1-P0-19 kapandı; toplam 429 test yeşildir.
- **B-015 · KAPALI (K-110) — lexer/parser fuzzing.** `&str` libFuzzer hedefi
  başarılı lexer çıktısını hem normal hem hata-kurtarmalı parser'dan geçirir.
  Sekiz başlangıç girdisi ve mutation sözlüğü Unicode/homoglyph, emoji,
  combining im, CRLF, girinti, metin kaçışı, dev sayı, virgül ve blokları
  kapsar. Her ana testte korpusun yanında 4.096 deterministik UTF-8 bileşimi
  ve 64 KiB uç girdiler yürür. Sabit nightly+cargo-fuzz gece işi korpusu cache
  ile büyütür, crash girdisini artifact yapar. İlk yerel smoke 1.048.287
  girdiyi crash/panic olmadan tamamladı. ADR-022, [fuzz rehberi](fuzzing.md)
  ve üç regresyonla V1-P0-20 kapandı; toplam 432 test yeşildir. K-156/B-066
  daha sonra bütün coverage korpusunu cache dışı provenance'lı artefakta aldı.
- **B-016 · KAPALI (K-111) — morfoloji property/fuzz testini büyüt.** Profilin
  bütün geçerli tek/iki katman zincirleri 4.096 deterministik kökte üret→çöz
  değişmezini korur. Üretilmiş 2.048 yüzey bütün adayları kapsama alınarak
  sınandı; çoklu aday daima A002'dir. `ğ/ö/ş/â/İ` NFC biçimleri kabul, NFD
  ayrıştırmaları S029'dur. Byte girdiden geçerli kök üreten ayrı libFuzzer
  hedefi gecelik korpus büyütür; ilk smoke 527.966 girdiyi ihlalsiz tamamladı.
  [Doğrulama rehberi](morfoloji-dogrulama.md) ve üç yeni regresyonla
  V1-P0-21 kapandı; toplam 435 test yeşildir.
- **B-017 · KAPALI (K-112) — AST/HIR invariant doğrulayıcı ekle.** Parser
  AST'sinde çözülmüş ad/semantic ID/checker işareti yasaktır. Bağlanmış
  programda her AST ifadesi tek ve benzersiz `HirDugumId`, açık tür, kaynak
  aralığı ve varyantla uyumlu semantic bağ taşır; HIR tablosunda yetim kayıt
  kalamaz. Debug/test faz geçişleri ihlali yapısal yol taşıyan C000'e çevirir.
  Özellik→alan dönüşümündeki klon kaynaklı gerçek bir yetim HIR kaydı bulunup
  alt kutuyu taşıyan güvenli dönüşümle düzeltildi. ADR-023,
  [invariant rehberi](ast-hir-invariantleri.md), üç integration ve iki unit
  regresyonuyla V1-P0-22 kapandı; toplam 440 test yeşildir.
- **B-018 · KAPALI (K-102) — compiler faz sınırlarını kodda görünür yap.**
  `KaynakMetni → TokenAkisi → AyristirilmisAst → BaglanmamisProgram →
  BaglanmisProgram → interpreter` hattı gerçek API türleri oldu. Standart
  denetle/çalıştır/dene yolu yalnız başarılı checker'ın ürettiği bağlı
  programdan geçer; raw `Program` yüzeyi v0 embedding adaptörüdür. ADR-015,
  [faz rehberi](derleyici-faz-modeli.md), iki davranış, bir mimari ve bir
  compile-fail testi V1-P0-13'ü kapattı. Resolution+tür bugün birleşik checker
  geçişidir; Typed HIR B-019/K-103–K-104 ile sonradan tamamlandı.
- **B-019 · KAPALI (K-103/K-104) — typed HIR tasarla.** Başarılı checker
  artık her denetlenmiş ifade için `HirDugumId`, açık `Tur` ve varsa
  `SymbolId`/`IslemId`/`YapiId` bağı üretir; `BaglanmisProgram` zorunlu
  `HirProgram` sahibidir. ADR-016, [HIR rehberi](typed-hir-modeli.md), iki
  üretim davranışı, iki kaynak-adı bozma regresyonu ve iki mimari testle faz
  sahipliği kanıtlandı. Standart çalıştırma ve `dene` hattı
  `CalistirmaProgrami::Hir` kullanır; değişken, işlem ve yapı kararları kaynak
  AST adından değil yalnız `HirBagi`ndan gelir. Raw `Program` yolu v0 embedding
  uyumluluğudur. V1-P0-14 kapandı.
- **B-020 · KAPALI (K-108) — her semantic node'da source span garanti et.**
  Her `HirIfadeBilgisi` kurucuda zorunlu `HirKaynakAraligi` alır; alan
  `Option` değildir ve `NonZeroUsize` bileşenleri sıfır/konumsuz kaydı
  engeller. Lexer konumu korunmuş değişken `Kesin { satir, sutun, uzunluk }`,
  diğer mevcut AST ifadeleri sahte sütun uydurmayan `Satir { satir }` zarfı
  taşır. ADR-020, kesin değişken + bileşik ifade davranış kanıtı ve mimari
  sahiplik testiyle V1-P0-18'in kaynak-kökeni dilimini kapattı; bu tarihsel
  satır-zarfı geçişi K-126/B-050 ile bütün ifadelerde kesinleştirildi.
- **B-021 · KAPALI (K-113) — LSP odaklı error recovery planı.** Hatalı cümle
  satır sonunda, yalnız ona ait alt ağaç dengeli girinti çıkışında
  senkronlanır. Sağlam kardeş aynı blokta kalır; parser derinliği sonraki üst
  tanıma sızmaz. Yapı alanı, `göre` kolu, eşzamanlı görev ve devam kolları
  sonraki geçerli satırı korur. CLI/LSP tanıları kaynak konumunda kararlı ve
  belge başına en çok 20 kayıttır. ADR-024,
  [kurtarma rehberi](parser-hata-kurtarma.md), altı parser ve bir LSP
  regresyonuyla V1-P0-23 kapandı; toplam 447 test yeşildir.
- **B-022 · KAPALI (K-114) — diagnostic code stability kapısını güçlendir.**
  Kaynak↔katalog birebirliğine ek olarak katalog↔sürüm fixture'ı 145 etkin ve
  3 ayrılmış kodun durumunu, aile uyumlu tekil semantik anahtarını ve kanonik
  anlamını korur. Anlam değişikliği yeni kod ister; emekli kod mezar taşı
  olarak kalır. ADR-025, [tanı kimliği rehberi](tani-kimligi.md) ve bağımsız
  fixture regresyonuyla V1-P0-24 kapandı; toplam 448 test yeşildir.
- **B-050 · KAPALI (K-126/ADR-030) — kesin source span'i bütün AST
  ifadelerine yay.** Parser'ın her yaprak ve bileşik ifadesi sıfır olamayan
  `AstKaynakAraligi` taşıyan tek bir `Ifade::Kaynakli` zarfındadır; çocuklar
  kendi token bölgelerini ayrıca korur. Checker aralığı HIR'a birebir aktarır,
  invariant eksik/iç içe zarfı ve AST↔HIR uyuşmazlığını reddeder. Eski `1:1`
  ifade tanıları gerçek düğüme yükselir; LSP işlem/yapı adını yalnız kesin
  semantic ifade içinde seçer. Örtük çoğul kaynak bile döngü adı tokenına
  bağlanır. Bileşik+yaprak, tanı, spansiz AST, örtük kaynak ve aynı yazımlı
  çağrı argümanı regresyonlarıyla toplam 490 test yeşildir.

## P1 — Runtime ve güvenlik

- **B-023 · KAPALI (K-127) — web/sensör/HTTP'yi capability modeline bağla.**
  Sekiz kararlı yetkinlik proje bildiriminden compile taramasına, genel
  `PolitikaliIo` runtime kapısına ve gerçek native adaptöre tek modelle akar.
  Testler ve çağrılmayan işlemler gizlenemez; paket ana projenin izin/hedef
  kümesini aşarsa P015, kaynak kullanımı izni aşarsa kesin aralıkta T054'tür.
  Proje dosyası kök/canonical symlink sınırı taşır. RFC-0024/spec-23 ve
  [rehber](yetkinlik-ve-ag-guvenligi.md) ile kapandı.
- **B-024 · KAPALI İLKE + GERÇEKLEME (K-127) — HTTPS/TLS'yi elle yazma.**
  Native outbound, exact sabitlenmiş `ureq 3.4.0` + rustls backend'indedir;
  Zee kriptografi/TLS gerçeklemeye dönüşmez.
- **B-025 · KAPALI (K-105/K-129/K-130/K-131/K-132) — ortak `KaynakSinirlari`
  modeli.** K-129
  değişmez tek profilde 8 MiB kaynak, 1 milyon token, 4.096/128 MiB proje
  kaynağı, mevcut C019/500 çağrı derinliği, 10 milyon çalışma adımı, 1 milyon
  koleksiyon öğesi, 1.024 görev, 16 MiB/100 bin çıktı olayı, 16 MiB dosya
  okuma ve LSP 256 belge/128 MiB/8 MiB outbound sınırını bağladı. S045/C023
  aşımı host panic veya sessiz truncate yerine kontrollü tanıdır. K-105'in ağ
  deadline/body zarfı korunur. K-130 tek metni 16 MiB'ta bütçeli üretir;
  ortam/koleksiyon yazımı ile görev klonunu iade edilmeyen yaklaşık 64 MiB
  saklama zarfına, inbound+outbound ağı 64 süreç-geneli RAII iznine bağlar.
  C024 değer/metin aşımının ayrı append-only kimliğidir. K-131 HTTP/ağ, web
  oturumu, IO izi, LSP, paket/registry, tanı, atomik metadata ve kilit
  sürelerindeki bütün eski sayısal sahipleri davranış değiştirmeden domain
  görünümlerine taşıdı. K-132 LSP'nin bütün outbound yollarını ortak 8 MiB
  bütçeli yazıcıdan üretir; JSON kaçışı, zarf, diagnostics ve rename
  düzenlemeleri her append öncesi ölçülür. Dev ara `Vec<String>`/`join` yoktur;
  aşım kimlikli istekte `-32001`, bildirimde bounded `logMessage` olur.
- **B-026 · KAPALI (K-133/K-134) — cancellation-safety audit'i.** Temp dosya,
  kilit, son tarih ve çalışma bütçesi nöbetçileri `Drop` ile sahipli temizlenir;
  eylem transaction'ı hata halinde rollback eder. K-133 çıktı/girdi, dosya,
  sunucu, yanıt/yönlendirme/çerez/oturum, eyleyici, CSRF, parola, rastgelelik
  ve eylem başlangıcına tam yan etki öncesi deadline kapısı koydu. Görev HTTP
  öncesi scheduler'a sıra verdikten sonra eski kalan süreyi kullanmaz; dolmuş
  dosya/HTTP etkisinin hiç başlamadığı sanal saat regresyonları vardır. K-134
  rota seçimi ve gövde yürütmesini ayrı `web_istek` sahibine aldı; oturum,
  çerez ve ilk yanıt request transaction'ında tamponlanır. Başarıda yanıt
  socket'e yazılınca birlikte commit olur. Deadline/runtime hatası, yanıtsız
  rota veya socket yazma hatası session/cookie/yanıtı birlikte geri alır;
  kısmi TCP yazımı bağlantı kapanışı ve doğru `Content-Length` ile başarı
  sayılamaz.
- **B-027 · KAPALI (K-115) — deterministik IO trace/replay biçimi tasarla.**
  Bütün `GirdiCikti` çağrıları işlem, argüman, sonuç ve kesintisiz sırayla
  şema-1 kanonik izine girer. 64 MiB/100.000 olay/4.096 alan sınırı ve kapalı
  işlem şeması yürütme öncesi doğrulanır; replay dış etki uygulamaz, argüman
  farkı veya artan olayda fail-closed durur. `dil iz kaydet/oynat`, RFC-0022,
  ADR-026, [IO izi rehberi](io-izi.md) ve yedi regresyonla V1-P0-25 kapandı;
  toplam 455 test yeşildir.
- **B-028 · KAPALI (K-116) — saat/rastgele semantiğini sürümle.**
  `zee-io-1`; tohum karışımı+xorshift64* conformance vektörünü, yansız ve tam
  i64 uçları-dahil eşlemeyi, takvim/tekdüze saat ayrımını, sanal bekleme ve
  geriye-gitmeme kuralını, FIFO rastgele/girdi fallback'lerini ve görünür
  sahte dosya/ağ/sensör davranışını bağlar. RFC-0023, ADR-027,
  [spec/22](../spec/22-deterministik-io-profili.md),
  [profil rehberi](deterministik-io-profili.md) ve beş conformance testiyle
  V1-P0-26 kapandı; toplam 460 test yeşildir.
- **B-046 · KAPALI (K-106/K-137, ADR-018/034) — web oturum deposunu sınırlı
  ve ölçeklenebilir yap.** 4096 toplam/1024 anonim kota ile kaymayan mutlak
  10/30 dakika ömür iki adaptörde korunur. `--web-proxy`, proje kökündeki
  CAS-korumalı kalıcı ortak depoda login/revoke/expiry ile endpoint,
  CSRF ve Argon2id oran pencerelerini atomik tutar. Yalnız canlı oran
  kayıtlarıyla doluluk fail-closed'dur. Güvenilir proxy tek-hop `Forwarded`
  içindeki kanonik IP'yi kurar; XFF kimlik değildir. İki gerçek CLI süreci,
  restart, çapraz logout ve dağıtılmış altıncı parola denemesinin Argon2id
  öncesi 429 olmasıyla sözleşme kanıtlıdır. V1 concurrency modeli aynı depoyu
  paylaşan N ayrı tek-worker süreçtir; çok-hostlu harici backend ileriki
  deployment işidir.
- **B-047 · KAPALI (K-107) — LSP çerçeve ve JSON girdisini sertleştir.** Tek
  çerçeve 8 KiB başlık/8 MiB gövde; JSON 128 iç içelik/100 bin düğüm sınırı
  taşır. `Content-Length` tahsis öncesi ve tekil doğrulanır. Yanlış/eksik
  surrogate, tek düşük surrogate ve kaçışsız U+0000..U+001F reddedilir.
  ADR-019 ve yedi olumsuz/sınır testi V1-P0-17'yi kapattı. Toplam açık belge
  belleği ve outbound çıktı bütçesi K-129/B-025 ile ayrıca sınırlıdır.
- **B-048 · KAPALI (K-128) — atomik replace metadata sözleşmesini tamamla.**
  Normal dosyanın Linux/macOS mode+uid+gid'si korunur. Linux görünür xattr'ı
  (ACL/security label dâhil) kaynak bütçeli descriptor kopyasıyla, macOS
  ACL+xattr'ı `fcopyfile` ile taşır. Windows hata-yoksaymasız `ReplaceFileW`
  ve kurtarma yedeğiyle DACL/security resource/named stream'i korur. Symlink,
  taşınamayan metadata ve Tier-1 dışı Unix replace'i fail-closed'dur.
  RFC-0016/ADR-032/spec-08 ve platform-koşullu beş regresyon davranışı bağlar.
- **B-049 · KAPALI (K-127) — outbound ağ güven profilini kapat.** Exact
  şema+host+port allowlist'i, DNS sonrası bütün-IP kontrolü, varsayılan public
  HTTPS, ayrıca onaylı private/loopback+düz HTTP, her profilde kapalı metadata/
  link-local ve IANA public olmayan özel-kullanım/geçiş önekleri, sıfır
  redirect/proxy, 30 saniye ve 64 KiB+8 MiB zarfı tek istemcide uygulanır.
  RFC-0024/ADR-031/spec-23 ve loopback/redirect/SSRF/body-limit regresyonları
  davranışı bağlar.
- **B-051 · KAPALI (K-138/ADR-035) — LSP JSON-RPC ayrıştırmasını
  protokol-kesin yap.** RFC 8259 sayı durum makinesi geçerli lexeme'i binary
  float'a çevirmeden saklar; baştaki sıfır/eksik kesir-üs ve `NaN/Infinity`
  reddedilir. Çözülmüş Unicode adı duplicate olan alan parse aşamasında
  kapanır. UTF-8/sözdizimi `-32700`, geçerli JSON içindeki bozuk tek-nesne
  zarf `-32600`, bilinmeyen yöntem `-32601`, bozuk yöntem parametresi
  `-32602`dir. Kimliksiz bildirime response yoktur; sayısal kimlik kayıpsız
  döner. RFC sayı differential korpusu, escaped duplicate, standart hata ve
  ardışık framing ve mimari sahiplik testleri toplam envanteri 556'ya çıkardı.
- **B-052 · KAPALI (K-139/ADR-036) — web proxy origin'ini tek kanonik tipe
  geçir.** CLI'a özel `GuvenliOrigin` kaldırıldı; `--web-proxy`, `Host`,
  `Forwarded host` ve unsafe `Origin` outbound allowlist ile aynı `AgHedefi`
  parser'ından geçer. Büyük/küçük DNS adı, varsayılan `:443`, köşeli ayraçlı
  IPv6 ve 1–65535 port tek fail-closed kurala bağlıdır. Listener sabit
  `127.0.0.1`e bind eder ve socket peer'inin loopback olduğunu ayrıca
  doğrular. Olumlu/olumsuz origin ve mimari sahiplik regresyonları envanteri
  558 teste çıkardı.
- **B-053 · KAPALI (K-140/ADR-037) — HTTP istek ayrıştırıcısını byte tabanlı
  ve fuzz kanıtlı yap.** `http_istegi.rs` request-line/header CRLF, bare-LF/CR,
  obs-fold, NUL, absolute/authority/asterisk-form, fragment, geçersiz UTF-8,
  TE, duplicate/kuralsız CL ve exact olmayan gövdeyi fail-closed ayırır. Gövde
  limiti doğrulanmış CL sonrasında tahsis edilir; kayıplı UTF-8 kaldırılmıştır.
  Yedi protokol, bir mimari sahiplik testi, beş kalıcı seed ve ayrı ham-byte
  libFuzzer hedefi envanteri 566 teste çıkardı.

## P1 — Paketleme ve supply chain

- **B-029 · KAPALI (K-136) — registry protokolünü önce normatifleştir.** RFC-0020,
  spec/18 ve spec/19 wire/imza/expiry'yi koddan önce bağladı; K-095 metadata
  doğrulayıcısı çalışır. K-135 limitli HTTPS/statik taşıma, ardışık root,
  atomik kalıcı sürüm+özet durumu, doğrulama-sonrası salt-okunur SHA-256 cache,
  bozuk cache reddi ve çevrimdışı hit/miss'i gerçekledi. K-136 exact bağımlılığı
  `proje.dil`, `proje.kilit` v3, gerekçeli yanked/kritik politika kayıtları,
  proje-local atomik kaynak kurulumu ve çevrimiçi/çevrimdışı CLI'a bağladı.
  Kritik kabul güncel duyuru kümesine bağlıdır; yeni duyuru eski gerekçeyi
  devralamaz.
  Normal derleme ve LSP sessiz ağ açmaz; gerçek imzalı uçtan uca regresyon
  cache bozulmasını da P016 ile fail-closed doğrular.
- **B-030 · KAPALI (K-117) — platformlar arası kanonik paket testi.** Üretici
  dosya sistemi bileşenlerini NFC'ye çevirir, çakışmayı reddeder; tüketici
  yalnız kanonik NFC yolu kabul eder. Türkçe Unicode dosya adlı sabit `.zep`
  fixture'ı aynı testle Linux/macOS/Windows CI'da byte-byte doğrulanır.
- **B-031 · KAPALI (K-117) — adversarial archive korpusunu büyüt.** Unicode
  17.0 UTS #39 ayraç/nokta/iki nokta benzerleri ve görünmez bidi denetleyicileri
  dahil 80 kalıcı yol vakası ayrı TSV korpusundadır. Traversal, symlink,
  duplicate/sıra, fazladan byte ve limit yapısal testleriyle birlikte ADR-028,
  [spec/18](../spec/18-paket-yayini.md) ve
  [conformance rehberi](zep-conformance.md) V1-P1-08'i kapatır.
- **B-032 · KAPALI — lockfile formatını sürümle.** `proje.kilit` K-136 ile
  `kilit_sürümü 3` taşır; sürüm 2 yalnız eski yerel grafiğin tarihsel biçimidir.
  Sonraki formatlar açık migration/yeniden üretim testi istemelidir.

## P2 — Tooling ve bakım

- **B-033 · KAPALI (temiz arşiv bakımı) — archive hijyeni.** Kök ignore
  politikası `target`, fuzz artifact/coverage, `__MACOSX`, profiler verisi ve
  yerel ZIP'leri açıkça dışlar. `scripts/temiz-kaynak-arsivi.sh` çalışma
  klasörünü değil yalnız izlenen `HEAD` ağacını paketler ve yasaklı girdiyi
  çıktı üzerinde yeniden tarar.
- **B-034 · KAPALI (temiz arşiv bakımı) — tekrar üretilebilir compiler source
  snapshot komutu.** Sabit commit zamanı kullanan `git archive`, kaynak/test/
  Cargo/belge/golden/conformance ve CI dahil bütün izlenen ağacı alır; kökte
  sıralı dosya SHA-256 manifesti ve yanında ZIP SHA-256 özeti üretir. Aynı
  `HEAD` byte-byte aynı arşivdir; build cache hiçbir koşulda pakete giremez.
- **B-035 · KAPALI (K-144/ADR-041) — function size/complexity trend
  bütçesi.** Sabit Rust/Clippy zinciri üretim `lib`+`dil` işlevlerini ölçer;
  80 satır/12 bilişsel karmaşıklık izlemeye giriş, tasarım hükmü değildir.
  İlk 48 kayıt incelenmiş TSV tabanındadır. Tabanın %10 satır (+8..+24) veya
  %20 karmaşıklık (+2..+5) payını aşmak, yeni/kayıp kritik işlev ve bayat
  [eğilim raporu](islev-egilimi.md) fail-closed inceleme ister. Düşüş tabanı
  otomatik sıfırlamaz; `--force-warn` kaynak içi lint susturmasını atlatır.
- **B-036 · KAPALI — Clippy `-D warnings` kapısı.** CI ve yerel toplu doğrulama
  bunu uygular; release işlerinde korunur.
- **B-037 · KAPALI (K-145/ADR-042) — `cargo fmt --check` kapısı.** 53 Rust
  dosyasındaki 349 eski fark bloğu tek davranışsız toplu biçim diliminde
  temizlendi. Sabit Rust 1.93.1 `rustfmt` bileşeni ve üç platformlu
  `cargo fmt --all -- --check` CI kapısı yeni borcu reddeder. Faz satır
  bütçeleri ve K-144 eğilim tabanı yalnız kanonik biçim ölçüsüne bir kez
  yeniden kalibre edildi; semantik karar değişmedi.
- **B-038 · KAPALI (K-146/ADR-043) — faza özgü test matrisi.** Gerçek Cargo
  JSON artefaktları ve libtest envanteri lexer, parser, AST, resolver, tür,
  typed HIR, morfoloji, runtime, IO, concurrency, web/security, HTTP, package,
  registry, supply-chain, LSP, WASM, CLI, project, end-to-end ve mühendislik
  kapılarına tam birincil sahiplik verir. Sahipsiz/yinelenen test, boş seçici,
  kayıp ilişki yolu ve bayat [kanonik matris](faz-test-matrisi.md)
  CI'ı kapatır. Her Tier-1 platformu kendi `cfg` envanterini ayrı çalıştırır;
  pass/fail/ignored, duvar süresi, regression, fuzz ve conformance bağını job
  summary ile indirilebilir artefakta yazar. Süre performans eşiği değildir.
- **B-039 · KAPALI (K-147/ADR-044) — semantic regression corpus.** Parser,
  checker, typed HIR, runtime, morphology, concurrency ve security için 17
  tarihsel bug minimal `.dil` fixture'ıdır. Sürümlü TSV her vakayı K-kimliği,
  birincil faz, kip, kesin tanı spanı, exit ve sıralı stdout ile sahipler;
  ağaçta sahipsiz/yinelenen dosya, bozuk metadata veya 4 KiB/32 dolu satır
  minimality aşımı fail-closed'dur. Typed-HIR runtime çıkış kodunu kaybetmeyen
  API ile success/fail gözlemleri aynı koşucuda doğrulanır. Yeni compiler bug
  düzeltmesi fixture+satır olmadan tamamlanamaz; ayrıntı
  [korpus rehberindedir](semantic-regresyon-korpusu.md).
- **B-040 · KAPALI (K-148/ADR-045; K-152/ADR-049 revizyonu) — performans baseline arşivi.** Release
  koşucusu iki ısınma+25 turla parse, resolver/checker+HIR kanıtı, tam
  kaynak→typed-HIR, runtime başlangıcı, 100 bin tur yürütme, LSP
  cold/open/change ve Unix tepe RSS için ham örnek, min/max ve nearest-rank
  p50/p95 üretir. V2 JSON/TSV; exact Git SHA, ayrı milestone, temiz ağaç,
  OS/CPU/RAM/Rust/release ve ölçüm başına gerçek sample/warmup semantiğini
  korur; bozuk/yinelenen tarihçe fail-closed'dur. RSS tek süreç-tepe
  görüntüsüdür. Linux CI summary+90 günlük artefakt üretir fakat
  gürültülü shared runner'da hard gate yoktur. `--esik-yuzde` yalnız
  sabitlenmiş adanmış benchmark koşucusunda bilinçli seçenektir. Ayrıntı
  [ölçüm rehberindedir](olcumler.md).
- **B-054 · KAPALI (K-141/ADR-038) — dependency advisory/lisans/tekrar üretim
  kapısı.** Sabit `cargo-deny 0.20.2`, güncel RustSec'i compiler ve fuzz
  grafiğinde push/PR+günlük tarar; izinli SPDX kümesi, bilinmeyen registry/Git,
  wildcard ve duplicate politikası `-D warnings` ile fail-closed'dur. İki exact
  duplicate istisnası teknik gerekçe taşır, advisory ignore boştur. Bütün CI
  Cargo komutları `--locked` kullanır; iki lock yalnız crates.io+SHA-256 taşır.
  İki bağımsız `--versioned-dirs` vendor ağacı sıralı yol+dosya özetiyle aynı
  çıkmak ve boş Cargo home'da compiler+fuzz `--offline --locked` derlenmek
  zorundadır. Compiler/fuzz `publish = false` kalır; bu kapı bekleyen Zee ürün
  lisansını kendiliğinden seçmez.
- **B-055 · KAPALI (K-142/ADR-039) — WASM C ABI'sini hasım çağırana karşı
  kanıtla.** ABI v2 yalnız kayıtlı başlangıç pointer'ı ve exact boyu sahipli
  kopyaya alır; null/iç/kayıt dışı pointer, taşkın boy, sonuç→girdi ve invalid
  UTF-8 çekirdekten önce görünür reddir. Sonuç toplamı kayıttan sorgulanır;
  yanlış/çift bırakma sahipliği düşürmez. Sekiz tampon/64 MiB genel zarf,
  native saldırı matrisi, gerçek wasm32 Node hostu, dört K-142 byte seed ve
  1.745.134 çağrılık ayrı libFuzzer kampanyası yeşildir. Ayrıntı
  [güncel ABI rehberindedir](wasm-c-abi.md).
- **B-056 · KAPALI (K-143/ADR-040) — playground girdisine bağımsız ön-tahsis
  bütçesi koy.** Merkezî profil kaynak için 8 MiB, soru girdisi için
  1 MiB/4.096 satır belirler. Native köprü byte/satır sınırını `Vec<String>`
  öncesinde; ABI v3 byte sınırını kayıtlı tamponu kopyalamadan uygular.
  Tarayıcı limitleri WASM'den okur, UTF-8 boyunu tahsissiz hesaplar ve
  `encodeInto` ile exact tampona yazar. Sınır/bir-fazlası native+gerçek wasm32
  Node regresyonu ve kaynak+soru kipli beş seed'li fuzzer ile korunur; ilk
  kampanya 61 saniyede 1.709.869 çağrıyı ihlalsiz tamamladı.
- **B-057 · KAPALI (K-149/ADR-046) — production katman yönünü makinece
  koru.** 35 üst sahip; temel, model, altyapı, sözdizimi, semantik, proje,
  web, runtime, adaptör ve mühendislik katmanlarına atanır. Sürümlü TSV exact
  doğrudan bağımlılıkları ve tek cümlelik sorumluluğu taşır. Kaynak tarayıcı
  yorum/metin/test kodunu ayırır; hedefe özgü production yollarını birleşik
  korur. Yeni/kayıp sahip, eklenen veya artık kullanılmayan kenar ve izin dışı
  katman geçişi fail-closed'dur. Morfoloji SHA-256 için pakete, tedarik tarih
  dönüşümü için runtime'a artık bağımlanmaz; ortak ilkeller `guvenlik` ve
  `zaman` temel sahiplerindedir. Ayrıntı [katman rehberindedir](katman-mimarisi.md).
- **B-058 · KAPALI (K-150/ADR-047) — production dependency cycle kapısı.**
  Exact graph sahipler-arası SCC için denetlenir. `tani_politikasi`, tanı ile
  merkezî kaynak profili arasındaki bütçeyi bağımlılıksız taşır;
  `semantic_model`, checker ile HIR'ın ortak tür sahibidir. Böylece ilk üç
  SCC'den ikisi kaldırıldı. Paket/registry/tedarik SCC'si yalnız exact üyeli,
  ayrıntılı gerekçeli, K-160 sahipli ve 1 Ekim 2026 son tarihli C001 iznidir.
  Yeni SCC, bayat allowlist ve süre aşımı fail-closed'dur.
- **B-059 · KAPALI (K-151/ADR-048) — GitHub Actions supply-chain pinleme.**
  Üç workflow'taki bütün üçüncü taraf `uses:` değerleri resmî ref'lerden
  doğrulanmış 40 haneli commit SHA'dır. `github-actions-pinleri-v1.tsv`
  action/sürüm/SHA/kaynak kaydını kullanımla birebir tutar; yeni workflow da
  sabit dosya listesi yerine dizin taramasıyla aynı kapıya girer. Haftalık
  Dependabot güncelleme PR'ı açar ama otomatik merge edilmez. Checkout
  credentials kalıcı değildir ve workflow token'ları `contents: read` ile
  sınırlıdır.
- **B-060 · KAPALI (K-152/ADR-049) — Benchmark provenance.** Tarihçe v2 her
  satırda exact 40 haneli Git SHA, ayrı milestone, temiz Git ağacı,
  platform+OS, CPU, fiziksel RAM, Rust, release profili ve gerçek
  sample/warmup/örnekleme alanlarını zorunlu tutar. `--gecmis-cikti` HEAD'den
  farklı SHA veya kirli ağaçta fail-closed'dur. Sekiz süre metriği bağımsız
  turları; RSS yalnız bir örnek, sıfır ısınma ve süreç-tepe anlık görüntüsünü
  bildirir. İlk K-148 sayıları değiştirilmeden exact üretici commit'ine göçtü.
- **B-061 · KAPALI (K-153/ADR-050) — Gerçek LSP cold-start.** In-process
  engine initialize ile process spawn+stdio+capabilities yanıtı ayrı kimliktir.
  Gerçek `olcum`→`dillsp` entegrasyon testi ve release CI ölçümü hazırdır;
  mevcut LSP workspace yüklemediği için hayalî workspace metriği yoktur.
  Exact temiz `a2693d6…` uygulama commit'indeki 25 örnek process p50
  1,557 ms/p95 1,997 ms; engine p50 542 ns/p95 625 ns tabanını verdi.
- **B-062 · KAPALI (K-154/ADR-051) — LSP incremental analysis hazırlığı.**
  Koşucu 2k/5k/10k/20k tam-metin `didChange` p50/p95 eğrisini açık
  `--lsp-olcek` ile üretir; CI bunu JSON/Markdown/TSV artefaktına katar ve
  rapor önceden sabit 250/500/1000 ms çizgilerinin ilk p95 aşımını bulur.
  Mevcut invalidation sınırı tam belge saklama+klonlama ve tam lexer/parser/
  resolver/checker/typed-HIR yeniden kurulumudur; incremental cache yoktur.
  Optimizasyon kapsam dışıdır. Exact temiz `59580cd…` uygulama commit'inde
  25 örnekli p95 eğrisi 167,281 ms / 1.081,746 ms / 4.669,372 ms /
  20.159,636 ms'dir; 250/500/1000 ms eşiklerinin üçü de ilk kez 5k'da aşılır.
- **B-063 · KAPALI (K-155/ADR-052) — Semantic regression provenance.** Her
  `regression/v2.tsv` vakası gerçek tam `fixed_by`, varsa tam
  `introduced_by`, `0.8.0-dev` garanti serisi, K-kimliği, faz ve gözlenebilir
  sonucu birlikte taşır. İlk 17 tarihsel vakanın introduced commit'i düzeltme
  anında minimal reproducer bulunmadığından tahmin edilmez ve `-` kalır;
  sonradan yalnız kanıtlı ata SHA'ya tek yönlü zenginleştirilebilir. Koruk v1
  tabanını okuyarak v2 göçünü korur; yayımlanmış kimlik/fixed/garanti yeniden
  yazılamaz. İlk commit-başlığı sezgisi K-155A ile yürürlükten kaldırılmıştır.
- **B-064 · KAPALI (K-155A/ADR-053) — Mesajdan bağımsız compiler semantic
  değişiklik beyanı.** `1c73298…` sonrasındaki her `compiler/src` commit'i tam
  SHA ile tekil `semantic-bugfix`, `semantic-change` veya `maintenance` beyanı
  taşır. Bugfix exact fixture, semantic değişiklik normatif belge, maintenance
  en az 40 karakterlik açık gerekçe ister. Geçici gerçek Git deposu, düzeltme
  kelimesi taşımayan commit'in dahi beyansız geçemediğini kanıtlar.
- **B-065 · KAPALI (K-176/ADR-054) — Strict form URL kodlaması.** Eksik veya
  hexadecimal olmayan `%xx` ve çözüm sonrası geçersiz UTF-8 artık rota öncesi
  400'dür; kayıplı dönüşüm kaldırılmıştır. Hedefli web testi ile `web` kipli
  kalıcı fixture çalışır; `fixed_by=32247c7…` aynı exact SHA'yı compiler
  değişiklik beyanında taşır.
- **B-066 · KAPALI (K-156/ADR-055) — Fuzz corpus kalıcılığı.** Lexer/parser,
  morfoloji, HTTP ve WASM ABI hedeflerinin koşu sonu coverage korpusu,
  başarı/başarısızlıktan bağımsız 90 günlük artefakta yüklenir. Manifest kaynak
  commit, run/attempt, araç sürümleri ve her seed'in göreli yolu+SHA-256'sını
  taşır. Cache yalnız hızlandırmadır; repoya terfi doğrulama, `cmin`, stable
  replay ve insan review'u ister.
- **B-041 · KAPALI (K-120) — LSP'yi SymbolId/HIR'a bağla.** Definition ve
  rename yalnız başarılı checker'ın `SymbolId`/`IslemId`/`YapiId` typed-HIR
  bağından hedef seçer. HIR ilk tanım, yeniden atama ve okuma aralıklarını
  aynı sembol kimliğinde toplar; iki bloktaki aynı yazım ayrıdır. Morfoloji
  kimlik seçiminden sonra yalnız seçilen sembolün yüzeylerini giydirir; çok
  kelimeli işlem adı tek varlıktır. A002/derleme hatasında metin tahmini yoktur.
  Dış birim tanımı yerel başlık gibi doğrulanmadıkça eksik tek-dosya rename
  üretilmez. [Semantic gezinme rehberi](lsp-semantic-gezinme.md), bir HIR ve
  yedi yeni LSP regresyonuyla kapsam, yeniden atama, işlem/yapı ve fail-closed
  sınırı korunur.
- **B-042 · KAPALI (K-119) — formatter parse-equivalence property.** C011
  güvencesi artık `SatirSonu`, `Girinti`, `Cikinti` ve `DosyaSonu` dahil tam
  parser token izini byte-konumlarından bağımsız kıyaslar. Sayısal 33 golden
  programın metin/yorumları koruyan deterministik dağınık-boşluk varyantı
  biçimlenir; önce/sonra izi eşit ve iki parser geçişi de başarılı olmak
  zorundadır. İdempotence ve proje/kitaplık resmî biçim kapıları korunur.
- **B-043 · KAPALI (K-118) — spec↔code kanıt haritası.** Bugünkü 25 RFC, 50
  ADR ve 24 spec bölümü `docs/kanit-haritasi-v1.tsv` içinde `kanitli/kismi/taslak`
  durumu, yürütülebilir test yolları ve açık kapsam notuyla birebir izlenir.
  Tazelik testi eksik/yinelenen belgeyi, olmayan ya da test taşımayan kanıt
  dosyasını ve testsiz tamamlanmış satırı reddeder.
- **B-044 · KAPALI (K-118) — hareketli README sayılarını tek kaynaktan üret.**
  `depo_sayilari`; golden, Rust+doctest, tanı kimliği, RFC durumları, ADR ve
  spec sayılarını gerçek dosyalardan çıkarır. `--yaz` README bloğunu atomik
  üretir, `--denetle` byte farkını CI hatası yapar; bakım sözleşmesi
  [depo bütünlüğü rehberindedir](depo-butunlugu.md).
- **B-045 · KAPALI İLKE — self-hosting'e erken atlama.** P0 omurga ve semantik
  V1 yaklaşmadan Rust bootstrap'tan ikinci compiler'a borç kopyalanmaz.
- **B-067 · KAPALI (K-157) — uzun fuzz RC kapısı.** Dört hedef aynı kaynak
  commit'inde 30'ar dakika explicit AddressSanitizer altında toplam
  136.789.564 girdi yürüttü; crash, timeout ve sanitizer bulgusu sıfırdır.
  Seçili ondalık/zaman Miri testleri 3/3 geçti. Haftalık/elle CI 60 dakika,
  90 günlük log+sonuç+korpus provenance artefaktı ve append-only tarihçe ister.
  ADR-056 ve [RC fuzz rehberi](fuzz-rc.md) bağlayıcıdır.
- **B-068 · KAPALI (K-158) — gerçek blast radius.** Matris v2, tam bir
  birincil faz sahipliğini korurken exact test seçicisine isteğe bağlı çoklu
  `ek_kapsam` bağlar. Geçersiz bağlar fail-closed reddedilir; rapor birincil
  test, çapraz gerçek kanıt ve mimari aşağı akışı ayrı gösterir. ADR-057
  bağlayıcıdır.
- **B-069 · KAPALI (K-159) — public/internal API sınırı.** Desteklenen Rust
  gömme sözleşmesi exact `dil::api::v1` facade'ıdır. Kök legacy modüller
  `doc(hidden)` internal sınıfındadır; smoke, exact export allowlist'i ve yeni
  kök modül sızıntısı test kapısıdır. ADR-058 ve public API politikası bağlayıcıdır.
- **B-070 · KAPALI (K-160) — paket sahipliği ve sıfır SCC.** Davranışsız
  `paket_modeli`, resolver, registry taşıması, `artefakt_dogrulama` güveni ve
  `yayin` orkestrasyonu fiziksel sahiplerdir. Registry artefaktı doğrulamaya
  devreder; resolver taşıma/imza ayrıntısını bilmez. Production SCC ve izin
  sayısı sıfırdır; ADR-059 bağlayıcıdır ve CORE FREEZE etkindir.
- **B-071 · KAPALI (K-160A) — executable CORE FREEZE.** Her yeni compiler
  kaynak commit'i semantic beyanına ek olarak freeze sınıfı taşır. Feature
  yalnız dogfood/security/correctness kanıtıyla; `dogfood-change` ise ürün,
  K-işi, reproducer, etkilenen proje, minimalite ve ADR/spec/RFC'nin tamamıyla
  geçer. Geçici Git testi maintenance kaçışını ve beyan yeniden yazımını
  reddeder; CI koruğu çalıştırır.
- **B-072 · KAPALI (K-167) — eski `tedarik` cephesinin ömrü.** Depo içi ve
  bilinen dış tüketicisi sıfır, ADR-058 ile zaten internal sınıfındaydı;
  DEP-004 kaydıyla kaldırıldı, kurulum katmanı `artefakt_dogrulama` sahibine
  taşındı ve production sahip sayısı 37 oldu. ADR-064 bağlayıcıdır.
- **B-073 · KAPALI — freeze kanıt referans bütünlüğü.** Append-only dogfood
  ürün kaydı tekil slug, repo içi kanıt kökü, exact harici ürün commit'i ve
  active/retired durumu taşır. Freeze kapısı K-işinin backlog/günlükte varlığını,
  etkilenen `.dil` yolunun etkin ürün kökü altında oluşunu ve karar belgesinin
  K-işi ya da ürün kimliğine açık referansını doğrular. Geçici Git testi
  kayıtsız ürün/işi, kök dışı dosyayı ve alakasız kararı reddeder. Reproducer'ın
  ihtiyaca semantik uygunluğu insan review'unda kalır; CI bunu kanıtladığını
  iddia etmez.

## Bir sonraki somut kapı

B-001 ve B-002 araştırmaları için önceden ilan edilen eşikler korunur.
K-494 uyarınca v1.0.0 yayını bunları beklemez. Makine hattında K-153 gerçek
process→stdio LSP cold-start yolunu exact 25 örnekli tabanla kapattı.
K-154 tam-metin değişim ölçek eğrisini ve invalidation sınırını exact tabanla,
K-155 semantic regresyon provenance zincirini v2 manifeste taşıdı; K-155A
mesajdan bağımsız fail-closed beyan kapısını kurdu; K-176 strict form decode'u,
K-156 cache dışı fuzz korpus kalıcılığını, K-157 dört hedefte toplam
136.789.564 yürütmeli uzun AddressSanitizer kampanyasını ve 3/3 Miri kanıtını
kapattı. K-158 seçici düzeyi çoklu kapsam ve gerçek blast-radius raporunu
kapattı. K-159 sürümlü facade ve SemVer sınırını, K-160 paket sahipliği
ayrımını ve son SCC'yi kapattı. CORE FREEZE sonrasında sıradaki kanıt hattı
K-160A executable freeze kapısını da kapattı. K-163 ilk gerçek Zee ürünü,
`legacy-panel` deposundaki temiz `codex/k-163-legacy-panel` dalında başladı.
`43171b9 → cef5ae3` hattındaki 495 satır Zee; duyuru, yönetici oturumu/rol,
CSRF CRUD, JSON site ayarları ve slug doğrulamalı taslak/yayında sayfa yaşam
döngüsünü taşır. 7/7 hermetik test ile gerçek TCP içerik+ayar+sayfa provası
geçmiştir. Dördüncü dilim 492 Zee satırında yerel PostgreSQL/migration,
parameterized bind, 23505 ve rollback kanıtını ekledi. F030, 970 Zee LOC/4
modül/10 testte binary upload/hash, publish,
tombstone/silme ve restart orphan uzlaştırmasını gerçek PG16.11 ile kapattı.
F031 production TLS ve kontrollü havuzu pinned CA/hostname, 4 bağlantılık
exhaustion, stale recovery, idle/lifetime ve shutdown saha kanıtıyla kapattı.
F032 ürün hattını 1037 gerçek Zee LOC/5 modül/12 teste taşıdı; DB-down
readiness 503 olurken liveness 200 kaldı ve backend dönüşünde aynı worker
readiness 200'e döndü. 1000+ skor kartında LSP full-change p95 41,416 ms,
dogfood commit'i başına dokunulan dosya medyanı 5,5'tir. Exact final ürün
kanıtı `bb8e1ac` commit'indedir; K-163 kapalıdır. Managed-provider ve
çok-worker toplam bütçe K-169/K-173; multipart/içerik güvenliği K-170
hattında açık kalır. K-177 uzak CI görmemiş 126 commit için bütün kapıları
yerelde koşup tek kırık olan kritik işlev eğilimini bölmeyle kapattı. K-167
uyumluluk sözünü RFC-0028/ADR-064/spec-27 ile yürütülebilir yaptı ve B-072'yi
kapattı. K-171 spec maddelerini exact test işlevine bağlayıp 16 gerçek kanıt
boşluğunu adlandırdı. K-170 güvenlik kanıtını tek kapıda birleştirip açık
kritik/yüksek bulgu sıfırını makinece zorunlu kıldı. K-172 dogfood korpusunu
kurup iki güvenlik test boşluğunu kapattı. K-168 sürüm ikilisini iki temiz
klonda eş özetle, SBOM/provenance/imzayla üretilebilir yaptı. K-173 uzun soak
kapısını ve ilk 30 dakikalık sızıntısız tabanı kaydetti. K-166 tanı kalitesini
ölçülebilir yapıp ilk altı ihlali kapattı. K-169 kurulum/kaldırma sözleşmesini
ve runbook'u kurdu. K-164 ikinci gerçek ürünü farklı iş yükünde (kanıt özeti
aracı) yazıp elmas birim içe alımı ve birim kökenli tanı kusurlarını kapattı;
K-165 aynı aracı Rust/Go ile bayt bayt eşdeğer yazıp veri temelli karşılaştırdı.
Üçüncü incelemenin makine ve ikinci ürün hattı burada bitti. Ardından K-178
yürütme yığınını ölçüp derinlik sözünü resmî yığında test etti; K-179 üçüncü
ürünle (kelime avı) sürtünme tekrarını ölçtü ve K-180 sıra erişimini RFC-0029
taslağı olarak açtı; repo public olunca K-182 ilk gerçek Tier-1 koşularının
(CRLF, cargo uplift, ReplaceFileW okuyucu, Windows lint'leri) bulgularını
kapattı ve `dil`/tedarik/tatbikat/fuzz/soak beş workflow'u üç platformda
yeşile çekti; K-183 kalıcı kilit açlığını adil beklemeyle (ADR-075) kapattı.
K-161 ve K-162 oturumları v1.0.0 için muaf tutuldu. İnsan verisi
gelmeden yeni sözdizimi seçilmez veya B-001/B-002 tamamlanmış gösterilmez.
K-174 gözlem kararı ile K-175 yayın değerlendirmesi ayrıca izlenir.

## 2 Eylül 2026 üçüncü dış inceleme — savunulabilir V1 yol haritası

Bu sıra “kusursuzluk” iddiası değil; bilinen mimari borç bırakmayan,
ölçülebilir kapılardan geçen V1 hedefidir. Önceki işlerle örtüşen maddeler
tamamlanmış sayılmaz; burada istenen ek kanıt ayrıca üretilir.

| Kayıt | Durum | Bağlayıcı çıktı |
|---|---|---|
| K-150 | **KAPALI** | SCC kapısı ve ilk iki kırılmış çevrim; son geçici izin K-160'ta kaldırıldı |
| K-151 | **KAPALI** | Bütün workflow action'ları immutable SHA + kontrollü yenileme |
| K-152 | **KAPALI** | Gerçek Git SHA/milestone ve tam benchmark provenance şeması |
| K-153 | **KAPALI** | Engine/process ayrımı, gerçek ikili testi ve exact 25 örnek taban |
| K-154 | **KAPALI** | 2k/5k/10k/20k full-change eğrisi, invalidation sınırı ve üç ilk-aşım eşiği |
| K-155 | **KAPALI** | V2 manifestte exact `fixed_by`, kanıtlı `introduced_by` ve garanti sürümü |
| K-155A | **KAPALI** | Her compiler kaynak commit'inde mesajdan bağımsız semantic beyan; bugfixte exact fixture |
| K-176 | **KAPALI** | Strict `%xx`/UTF-8 form reddi, rota-öncesi 400 ve exact SHA'lı web regression fixture'ı |
| K-156 | **KAPALI** | Her hedefte SHA-256/run/commit provenance'lı 90 günlük korpus artefaktı ve review'lü seed terfisi |
| K-157 | **KAPALI** | Dört hedefte 30 dk, toplam 136.789.564 yürütme; sıfır crash/timeout/ASan ve 3/3 Miri |
| K-158 | **KAPALI** | Exact seçicide opsiyonel çoklu `ek_kapsam`; birincil/çapraz/aşağı-akış blast radius |
| K-159 | **KAPALI** | Exact `dil::api::v1` allowlist, internal kök sınıfı ve SemVer politikası |
| K-160 | **KAPALI — CORE FREEZE** | Saf paket modeli, resolver, registry, verification ve yayın sahipliği; production SCC/izin sıfır |
| K-160A | **KAPALI — EXECUTABLE FREEZE** | Exact commit sınıfı; dogfood feature için ürün+iş+reproducer+proje+minimalite+karar |
| K-161 | **İNSAN KANITI** | B-001/K-016 için 10 öğrenci/çocuk + 5 profesyonel kör oturum |
| K-162 | **İNSAN KANITI** | B-002/K-093 morphology/scope/call/error zihinsel model oturumu |
| K-163 | **KAPALI** | legacy panel 1037 Zee LOC/5 modül/12 testte gerçek PG16.11, TLS/bounded pool, binary saga, failure reconciliation ve F032 liveness/readiness zincirini geçti. Bakım skor kartı LSP p95 41,416 ms ve dosya medyanı 5,5 ile kapalı; exact ürün `bb8e1ac` |
| K-164 | **KAPALI** | ADR-072 `dogfood/kanit-ozeti`: toplu veri işleme (TSV → Markdown) ikinci ürünü, 10 birim/19 test, `docs/kanit-ozeti.md` bayt bayt tazelik kapısı; 16 sürtünme (F001–F016), elmas birim içe alımı ve birim kökenli tanı düzeltmesi, korpus `proje` kipi ve 22 yeni vaka |
| K-165 | **KAPALI** | ADR-073: aynı araç Rust ve Go ile bayt bayt eşdeğer; satır/test/derleme/çalışma/RSS/sürtünme exact SHA tarihçesinde (`docs/dogfood-karsilastirma-v1.tsv`), `dogfood_karsilastirma_testi` CI'da |
| K-166 | **KAPALI** | ADR-070 `tani_kalitesi`: 244 vaka/14 sınıf mutasyon korpusu; S007 öneri, gövde dışı parametre S004 ve A001/A007 tek tanı düzeltmeleriyle 6 ihlal → 0; öneri %100, işaret ≥ %90, gürültü ≤ 2/4 CI'da |
| K-167 | **KAPALI** | RFC-0028/ADR-064/spec-27: sekiz dondurulmuş yüzey envanteri, süreli `DEP-NNN` deprecation kaydı, `-dev` sürüm kimliği ve B-072 kaldırması `uyumluluk_testi` ile CI'da |
| K-168 | **KAPALI** | ADR-068 `surum-artefakti.sh` + `surum_artefakti`: iki temiz klonda eş SHA-256, SPDX SBOM, SLSA provenance, `zee-surum-imza-v1`; `surum-adayi` workflow'u etikette koşar |
| K-169 | **KAPALI** | ADR-071 `kur.sh`/`kur.ps1` + `kaldir.sh`/`kaldir.ps1` (SHA256SUMS doğrulama, manifest, no-clobber), `kurulum_testi`, üç platform `kurulum-tatbikati` workflow'u ve `docs/surum-runbook.md` |
| K-170 | **KAPALI** | ADR-066 `guvenlik-kapisi.sh` + `GB-NNN` bulgu kaydı + SECURITY.md: 17 kapalı/4 kabul/1 açık orta, açık kritik/yüksek sıfır; sürüm adayı kipi exact HEAD RC fuzz + clippy + tam test ister |
| K-171 | **KAPALI** | ADR-065 `spec_drift`: 169 normatif spec maddesi parmak-izi kimliği + exact test işlevi; 151 kanıtlı/16 kısmi/2 açık deterministik raporla CI'da; RFC/ADR belge düzeyinde kalır |
| K-172 | **KAPALI** | ADR-067 `dogfood/korpus-v1.tsv`: 10 vaka (4 gereksinim aynası + F007/F012/F030/F032 ret/çözüm çiftleri) ürün politikasıyla CI'da; manifest dışı dogfood kaynağı reddedilir; GB-020/021 kapandı |
| K-173 | **KAPALI** | ADR-069 `soak`: derleyici döngüsü + gerçek `dillsp`, 5 sn RSS örneği, ısınma sonrası %10+32 MiB çift eşik, exact SHA tarihçesi ve haftalık workflow |
| K-174 | **Tarihsel pencere KAPALI (K-481)** | [14 Ekim–11 Kasım](urunlesme-p28-k481.md) arasında 135 commit aynı kalıp, koşul ve komutları taşıdı. K-333 sonrası yüzey değişti. K-499 ile v1.0.0 için yeni dört hafta aranmaz. K-161/K-162 verisi değişiklik isterse gözlem yeniden başlar. |
| K-175 | **AÇIK** | İki proje, üç platform ve imzalı, tekrar üretilebilir V1 adayı. v1.0.0 için K-494 geçerli. |
| K-178 | **KAPALI** | Ölçüm: yorumlayıcı çerçevesi debug ~194 KiB/düzey, release ~11 KiB/düzey (macOS arm64 = Linux aarch64). Eski 32 MiB yığın debug CLI'yı 167. düzeyde doğal taşmayla düşürüyordu; resmî yığın 256 MiB rezervasyon oldu, regresyon koşucusu ve derinlik testleri resmî yığında; `derinlik-499-resmi-yiginda` vakası ve bütçe testi kapıda |
| K-179 | **KAPALI** | ADR-074 `dogfood/kelime-avi`: üçüncü ürün (etkileşimli CLI oyunu, 3 birim/7 test, `kelime_avi_testi` hermetik); sürtünme tekrarı ölçüldü — 2 yeni (F001 iyelikli döngü adı A003, F003 `metnin satırları` T028), 4 tekrar (F010 ×3 yer, F009, F013, F011), 5 kılavuzla önlenen; compiler değişikliği yok
| K-180 | **KAPALI → K-386** | Liste sıra ile öğe erişimi iki bağımsız üründe (K-164/F010, K-179) beş yerde sayaç döngüsüne zorladı; 21 Kasım 2026 üçüncü ürün ürün H aynı sayaç yardımcısını yazdı (K-355/F002); bağımsız karşılaştırma raporu ikili aramayı O(n log n) buldu. 24 Kasım 2026 Mustafa kararı: "freeze içinde açılmaz" kaydı dört ürün kanıtıyla `dogfood-change` istisnasına çevrildi; RFC-0029 kabul edildi ve K-386 ile uygulandı (ADR-166). F001/F013 iyelik zinciri `zee-tr-2` morfoloji adayına eklendi; RFC-0029 taslağı sorunu, adayları (`listenin sıra. öğesi`, 1 tabanlı, aralık dışı çalışma hatası + `almayı dene`) ve seçim ölçütlerini önden bağladı |
| K-182 | **KAPALI** | İlk gerçek uzak Tier-1 koşusu (`b172957`, repo public): Windows autocrlf `.md`/`.tsv` dosyalarını CRLF indirip bayt karşılaştırmalı faz matrisini bozdu (`* text=auto eol=lf`); ubuntu `olcum` eksik provenance alanını söylemiyordu (alan adı + uname yedeği); kalıcı rate-limit testi 100 fsync'li yazmayı 5 sn kilit sınırına sıkıştırıyordu (4×5). Tatbikat üç platformda ve tedarik yeşil. Ek (28.11.2026, test bakımı): 4×5 de Windows CI'da (run 46011821639) 5 sn'yi aştı — kuyruktaki yazar önündeki üç fsync'li yazımı bekler; yalnız bu testin yazar iş parçacıklarında kilit bütçesi 60 sn (test kancası), 20 artışın hepsi başarılı ve izinli sayı tam eşik iddiası aynı; 5 sn sözü `kalici_dosya` kilit testlerinde. Yerel 96 eşzamanlı süreç yükünde 5 sn bütçe 43/96 aynı imzayla düştü, düzeltmeli 192/192 |
| K-184 | **KAPALI** | Public depo güvenliği: özel IO izi yazımı, platform izin/ACL testleri, SECURITY belgesi, Gitleaks geçmiş/ağaç CI taraması. ADR-026 ve güvenlik kayıtları GB-024/025. |
| K-186 | **KAPALI** | ADR-077: Zee ERP korumalı rotalarında doğrulanmış kullanıcı → security-definer resolver → transaction-local `app.tenant_id`; aynı leased bağlantı, iç eylemlerde savepoint, hata/timeout rollback ve public rotada sıfır tenant bağlamı. |
| K-187 | **KAPALI** | ADR-078: Migration transaction yasağı yalnız üst seviye SQL tokenlarında uygulanır; PL/pgSQL/dollar-quoted gövde, string, quoted identifier ve yorumlar yanlış C026 üretmez. |
| K-188 | **KAPALI** | ADR-079/GB-028: Zee ERP için güvenli özet kimlikli oturum metadata listesi ve transaction kapsamlı tekil iptal; ortak kalıcı depoda worker/restart revoke, mevcut oturumda çerez silme, ham bearer/CSRF sızıntısı yok. K-174 syntax freeze 30 Eylül–28 Ekim olarak yeniden başladı. |
| K-189 | **KAPALI** | Native HTML inline scriptleri içerik SHA-256 CSP kaynağına bağlandı; `unsafe-inline` açılmadan dinamik ERP kabuğu çalışır, exact başlık testi ve freeze beyanı vardır. |
| K-183 | **KAPALI** | ADR-075: bekleyen yazar 5 ms yoklamak yerine yardımcı iş parçacığında bloklayan `flock`/`LockFileEx` ile çekirdek kuyruğuna girer; 5 sn sözü ve C013 aynı. `iki_yazar_satir_kaybetmez` 2×40'a döndü, `kilidi_ardisik_yeniden_alan_yazar_bekleyeni_ac_birakmaz` 120 ardışık ekleme altında tek eklemeyi 2 sn içinde ister; platform katmanı `kalici_dosya/platform.rs` |

| K-210 | **KAPALI** | ADR-083 `dogfood/urun-e`: dördüncü ürün (zee ile ilk müşteri sitesi, adminpanelzee çatalı). legacy panel+ürün E'de tekrar eden dört eksik dile alındı: `parolanın argon2 özeti`, `yeni totp anahtarı` / `kod gizli anahtarıyla doğrulanıyorsa`, `alıcı konu gövde ile ileti göndermeyi dene` (SMTP, geri alınamaz etki, `e_posta_bağlantı_değişkeni`, smtp/smtps ağ hedefi), `kaynak görselini hedef dosyasına N piksele küçültmeyi dene` (`image` crate). K-174 yüzey kaydı ürün sahibi kararıyla güncellendi; C028/C029 tanıları; `urun_e_yetkinlik_testi` 8 test |

## Önceki kanıt: 2 Eylül 2026 ikinci dış inceleme ayrımı

- **Doğrulandı ve K-129/K-130/K-131/K-132 ile kapandı:** B-025 kaynak/token,
  proje toplamı, bounded stdin/dosya okuması, heap/metin/çıktı, koleksiyon,
  görev, LSP toplamı/outbound ve süreç-geneli bağlantı sayısı. Eski sabit göçü
  bitti; LSP'nin 8 MiB reddi JSON kurulurken uygulanır.
- **Doğrulandı ve K-133/K-134 ile kapandı:** B-026 cancellation; etki öncesi
  deadline, görev HTTP tazeliği ve web session/cookie/yanıt transaction'ı.
- **Kapatıldı:** B-029'un taşıma/cache/kalıcı rollback/offline dilimi K-135,
  exact manifest/kilit v3/CLI ve kaynak kurulumu K-136 ile tamamlandı.
  B-046 ortak kalıcı oturum/rate-limit, kanonik proxy kimliği ve N tek-worker
  süreç modeli K-137/ADR-034 ile kapandı. B-051 kesin JSON-RPC ayrıştırması
  K-138/ADR-035 ile kapandı. B-052 origin tekilleştirme ve loopback peer sınırı
  K-139/ADR-036 ile kapandı. B-053 byte HTTP+fuzz sınırı K-140/ADR-037 ile,
  B-054 advisory/lisans/lock/offline-vendor sınırı K-141/ADR-038 ile,
  B-055 sürümlü kayıtlı WASM C ABI sınırı K-142/ADR-039 ile, B-056 playground
  ön-tahsis bütçesi K-143/ADR-040 ile, B-035 kritik işlev boyutu/karmaşıklık
  eğilim kapısı K-144/ADR-041 ile, kanonik Rust biçim kapısı K-145/ADR-042 ile,
  tam sahipli faz test matrisi K-146/ADR-043 ile, 17 vakalı kalıcı semantic
  regression korpusu K-147/ADR-044 ile, p50/p95 performans tarihçesi ve trend
  artefaktları K-148/ADR-045 ile, production modül/kenar/katman yönü
  K-149/ADR-046 ile kapandı. İkinci incelemenin makine backlog'u burada bitti;
  üçüncü inceleme K-150–K-175 sırasını ekledi. B-001 ve B-002 gerçek usability
  verisini bekler.
  B-033/B-034 temiz snapshot hattı ayrıca kapalıdır.
- **Mevcut repoda zaten kapalı:** çağrı derinliği C019/500 ve ayrı regresyonu;
  atomik metadata `unsafe` bloklarının her birindeki `SAFETY` gerekçesi; kök
  `.gitignore`; üç platformlu `.github/workflows/ci.yml`; tekil P2 başlığı.
- **Arşiv kaynaklı bulgu:** CI dosyasının yokluğu, `target`, `__MACOSX` ve
  `.DS_Store` sızıntısı gerçek Git ağacından değil, incelemeye gönderilen ZIP
  üretiminden kaynaklanır. Bu nedenle bulgu silinmedi; B-033/B-034 altında
  üretim hattı problemi olarak tutuldu.

## 12 Ekim 2026 — Derleme ve bağımlılık hattı

İnsan kanıtı B-001/B-002 ve K-174 penceresi değişmez. Yeni compiler özelliği
CORE FREEZE ve ürün kanıtı olmadan açılmaz. Bu hat araç/dağıtım doğruluğuyla başlar.

| Kayıt | Durum | Çıktı ve bağımlılık |
|---|---|---|
| K-191 | **KAPALI** | Derleme/bağımlılık envanteri; release HEAD pini, host/rustc/sysroot/build aynı toolchain, offline vendor çalışma ağacı pini; olumlu/olumsuz shell giriş regresyonları ve CI kablosu |
| K-192 | **KISMEN** | Exact `30dcfae` kaynağında üç platform kur/program/LSP/kaldır tatbikatı geçti; raporlar ve hash'ler kalıcı defterde. Linux ikilileri Rust araçları bulunmayan, ağsız/read-only Ubuntu 24.04, Debian 12 ve AlmaLinux 9.8 (glibc 2.34) userland container'larında program+LSP testini geçti. Kanonik uzak exact kaynak erişimi doğrulandı; temiz fiziksel Windows/macOS, minimum OS ve tüm native C araçları açık; linker driver/SDK kaydı K-196 ile kapalı. [Platform kanıtı](derleme-platform-kaniti-v1.tsv) |
| K-193 | **AÇIK** | K-192 ve mevcut V1/ürün kapıları sonrası: ürün kanıtlı native/WASM backend değerlendirmesi ve semantik eşdeğerlik ölçütleri; kod üretimi henüz yok |
| K-203 | **KAPALI** | ADR-081 `dogfood/zeedili-com`: 597 Zee LOC/4 birim/9 test; on SEO sayfası, gerçek WASM C ABI v3 derleyicili `/playground/` çalışma alanı, altı çalışan örnek, düzenleyici+girdi+tohum+çıktı/tanı+indirme+yerel paylaşım, F003 ile kod-öncelikli dil platformu tasarımı (ana sayfada aynı WASM ile çalışan deneme kutusu, yüklem-odaklı vurgu, açık/koyu tema, 22 çalıştırılabilir örneğin tamamı gerçek derleyicide yeşil, `blob/main` 404 bağlantıları `master`a düzeltildi), robots/sitemap/JSON-LD, resmî standalone Zee sembolü + kurumsal palet + favicon/PWA ailesi, güvenli Nginx/systemd üretim topolojisi ve sunucu A worker dağıtımı tamam. Kaynak kodu cihazdan çıkmaz; WASM SHA/ABI kapılıdır. Stok/AI görseli ile `Zee ERP` yazı kilidi/sloganı dil ürününe taşınmadı. 7 Ekim 2026: https://zeedili.com public yayında — Cloudflare proxy'li A kayıtları (sunucu A 80/443 yalnız Cloudflare'e açık), DNS-01 Let's Encrypt sertifikası, `scripts/canli-dogrula.sh` ile 14 uç 200, 308/301 yönlendirme, WASM MIME ve CSP kanıtı; compiler değişmedi. F005 (12 Ekim): kimlik resmî antrasit+altın zee logosuna, kağıt/turkuaz/mercan paletine ve aynı-origin OFL yazı tiplerine taşındı; `/playground/` 15 derslik “30 dakikada Zee” akışı oldu, 15/15 ders gerçek WASM derleyicide beklenen çıktıyı verdi. |

Kapsam ve yeniden üretim komutları [derleme envanterindedir](derleme-ve-bagimliliklar.md).

### K-194 — Kurulum hata geri alma (K-192 sırasında bulunan correctness dilimi)

**KAPALI — üç platform kanıtlı.** İkinci checksum reddinde ilk
ikili hedefte manifestsiz kalıyordu. Unix/Windows betikleri önce bütün kopyaları
geçici alanda doğrular, sonra no-clobber yayımlar ve hata halinde kendi
kurduğu dosyaları geri alır. Unix gerçek ikili testi bozuk/eksik/mevcut ikinci
hedef, yinelenen kayıt, ikinci yayınlama hatası ve kırık bağ reddini geçti.
GB-032 kaynak metadata manifest enjeksiyonu da exact SHA/yol doğrulaması ve
yabancı dosyalı regresyonla kapandı. Aynı ana test Windows'ta gerçek PowerShell betiklerine açıldı ve uzak ana
CI'da geçti; `30dcfae` kaynağındaki `38238657801` üç platform tatbikatı
kur/çalışma ortamı/kaldır akışını geçti. GB-031 kapandı; ADR-071. Bu atomik correctness
bulgusu K-192 dağıtım kanıtı ve K-193 backend işinden önce kapatılır.

### K-195 — Windows statik CRT ve çift-klon dağıtımı

**KAPALI — üç platform exact kaynak kanıtlı.** K-192 gerçek DLL envanteri
VCRUNTIME140 bağımlılığını gösterdi. MSVC release statik CRT/explicit target
ve `/Brepro` linker tarifiyle üretilir; Windows da iki temiz klonda eş hash
ister. `c7e3d04adf27905ade8b622d24bd76762123d2dc` kaynağındaki
[38244549913 tatbikatı](https://github.com/itwise-bilisim/zee/actions/runs/38244549913)
üç platformda geçti. Windows CRT importu yok; kur/program/LSP/kaldır ve iki
ikili eş hash başarılı. Ham runtime/provenance ve kaynak/job/artifact
özetleri [platform defterindedir](derleme-platform-kaniti-v1.tsv); ADR-068.
İlk Windows eş-hash reddi tarihsel kanıtta korunur; başarısız ikili yayınlanmaz.
Göreli çıktı yolu `5a4e81f` yerel tam provasını geçti. Shell fixture retleri
macOS Bash 3.2.57 ve Linux Bash 5.2.37'de doğrulandı. Temiz Windows/macOS,
minimum OS ve linker/SDK provenance K-192 içinde ayrı açık kalır.

### K-196 — Gerçek linker/SDK derleme kaydı (K-192 dilimi)

**KAPALI — exact üç platform üretim kanıtı depoda.**
İki klonun Rust 1.93.1 link izinden dil/dillsp için çağrılan program,
çözülen araç yolu, araç byte SHA-256 ve sürümü kaydedilir. Unix linker
verbose, Windows `/VERBOSE:LIB` SDK referanslarını görünür kılar. Ham gerçek
komut ve build SDK gözlemleri provenance `buildEnvironment` alanına girer;
eksik/bozuk kayıt release yayımlamadan reddedilir. Kapanma: exact kaynakta
iki-klon eş-hash ve dört link kaydı üç platformda doğrulanmış olmalı;
macOS SDKSettings/Windows Kits sürüm referansları ayrıca gözden geçirilir.
Tüm native C build-script araçları ve minimum OS desteği bu kayıt değildir;
K-192 açık sınırları korunur. ADR-068.

### K-197 — Temiz Windows container runtime kanıtı (K-192 dilimi)

**KAPALI — exact Nano Server runtime kanıtı depoda.**
K-195 statik CRT release byte'ları exact kaynak ve SHA256SUMS ile yürütmeden
önce doğrulanır; Nano Server LTSC 2025 immutable amd64 digest'inde yalnız
iki ikili ve merhaba kaynağı read-only mount edilir. ContainerUser/network
none, sınırlandırılmış system PATH, program ve gerçek LSP initialize/
shutdown/exit kanıtı istenir. Release ve prova kaynağı ayrı SHA'larla
kaydedilir. Windows process isolation host kernel'ini paylaşır; bu tüm
IO özellikleri, desktop/minimum Windows veya temiz fiziksel macOS kanıtı
değildir. Kapanma: exact kaynak/hash/image/host/prova kimliği olan gerçek
başarılı ham rapor depoya alınmış olmalı. ADR-068/GB-034.

K-197 kapanma: release `c7e3d04adf27905ade8b622d24bd76762123d2dc`,
prova `27c0fa9f566855c433e58607c3ecc9e66804059f`; run 38253777857/job
114826470199 geçti. Program/LSP, immutable Nano Server 10.0.26100.33438,
prova aracı byte hash ve release ikili hash'leri ayrıca eşleştirildi.
[Defter](temiz-windows-platform-kaniti-v1.tsv) ve [ham rapor](temiz-windows-runtime-kaniti-2026-10-12.json)
kalıcıdır. Kurulum/kaldırma bu container provasının kapsamında değildir;
K-192 fiziksel Windows/macOS, minimum OS ve bütün IO sınırları açıktır.

K-196 kapanma: exact `b1530641a3f902047b57ad6e7c0c004ec5f1c420`
run 38252942210 üç platformda iki temiz klon eş hash ve kur/program/LSP/
kaldır kapısını geçti. Linux GCC 13.3.0; macOS Apple Clang 21.0.0 ve SDK
26.5; Windows linker FileVersion 14.51.36260.0 ve SDK 10.0.26100.0 dört
kayıtta doğrulandı. İndirilen ikili byte'ları runtime hash'leriyle eşleşir;
ham provenance/runtime JSON ve artifact/job/hash defteri kalıcıdır. İlk
Windows çıktı biçimi/help sorgusu retleri geçmiş olarak korunur.

### K-198 — Temiz Windows kurulum/kaldırma kanıtı (K-192 dilimi)

**KAPALI — exact stock Server Core kurulum/kaldırma kanıtı depoda.**
K-197 yalnız hazır byte program/LSP kanıtıdır. K-198 stock Server Core
LTSC 2025 exact digest üzerinde aynı ContainerUser container'ında Türkçe
boşluklu kurulum, manifest exact path/hash/source doğrulaması, program/LSP
ve kaldırma sonrası iki ikili+manifest yokluğu ister. Installer/helper
byte hash'leri ve release/prova source kimlikleri raporlanır; yalnız bu
provanın UUID container'ı sonunda kaldırılır. Network none/read-only bind,
host kernel ve geçici root sınırı korunur. Kapanma: başarılı exact image/
source/kurulum/kaldırma ham raporu ve kimlik/hash defteri. Desktop/minimum
Windows ve fiziksel macOS K-192'de ayrıca açık. ADR-068/GB-035.

K-198 kapanma: release b153064, prova 33176cf; run 38255788989/job
114833388588 stock Server Core 10.0.26100.33438'de geçti. ContainerUser
Türkçe boşluklu dizinde exact manifest ile kurdu, program/LSP geçti,
kaldırma sonunda iki ikili+manifest yok; yalnız prova container'ı silindi.
[Ham rapor](temiz-windows-kurulum-kaniti-2026-10-12.json),
[defter](temiz-windows-platform-kaniti-v1.tsv); source/prova/helper/installer
hash'leri bağımsız eşleştirildi. Fiziksel/desktop/minimum OS ve tüm IO ayrı.

### K-199 — Cargo compiler/wrapper pin sınırı

**KAPALI — exact üç platform gerçek Cargo pin kanıtı depoda.**
K-191 helper yalnız RUSTUP_TOOLCHAIN seçiyordu. Gerçek yerel küçük Cargo
derlemesinde helper rustc 1.93.1 bildirirken RUSTC=1.97.1 yolu gerçek
derleyiciyi değiştirdi. Artık rustup which exact executable yolu/sürümü
denetlenir, RUSTC bu yola bağlanır, RUSTC_WRAPPER ve WORKSPACE_WRAPPER
boş değerle Cargo config/ENV wrapper seçimini kapatır. Unix/Windows path
semantiği, yanlış resolved path/sürüm retleri ve poisoned Cargo config/
env altında gerçek Cargo/build-script/ikili testi birlikte kanıtlanır.
Bu diğer Cargo profil/linker/CC/AR ayarlarının tam envanteri değildir.
Kapanma: exact kaynakta üç platform gerçek küçük Cargo pin raporu/hash
defteri ve giriş regresyonları. ADR-068/GB-036.

K-199 kapanma: exact 22ea2b8/run 38259341995 üç platformda geçti.
Poisoned compiler/wrapper ENV + Cargo home config altında gerçek Cargo/
build-script/ikili Rust 1.93.1 kullandı; source tree temiz, wrapper
alanları boş, helper/prova/pin byte hash'leri kaynakla eşleşir.
[Defter](rustc-pin-platform-kaniti-v1.tsv) ve raw fixture kayıtları kalıcı.
Tam Zee release veya tüm Cargo profil/linker/native C ayarları bu probe
kapsamı değildir; sonraki release normal iki-klon kapısından geçer.

### K-200 — macOS native C/Rust deployment uyumu

**KAPALI — exact üç platform iki-klon release tatbikatı geçti.**
Locked cc 1.4.4/Ring build izinde C `-mmacosx-version-min=27.0` ve
object minos 27.0 iken Rust final Mach-O minos 11.0 çıktı. Resmî release
Rust default deployment hedefini caller ENV dışında sorgular, C/Rust
MACOSX_DEPLOYMENT_TARGET'ını ortak seçer. İki klon native build-script .o
başlığı/hash'i incelenir; üst minos/yanlış platform/eksik toplam kanıt
release'i reddeder. Başlıksız assembly ayrı sınırdır. Yerel sonrası 24/24
nesne minos 11.0 ve Rust'sız PATH program/LSP geçti. Kapanma: exact üç
platform iki-klon tatbikatı ve macOS a/b native başlık kayıtları kalıcı.
Kaynak `44fba404c79762aff1698a07978c79ea069a59df`, run 38263264133;
macOS a/b ayrı ayrı 24/24 nesne minos 11.0. Ham provenance/runtime
ve artefakt hash/job kayıtları `derleme-platform-kaniti-v1.tsv` içindedir.
Gerçek macOS 11/desktop/minimum OS ve tüm C alt süreç envanteri değildir.
ADR-068/GB-037.

### K-201 — Native build-script araç çağrıları (K-192 dilimi)

**KAPALI — exact üç platform iki-klon release kanıtı depoda.**
Release iki temiz klonda `cargo build -vv` ve `CC_ENABLE_DEBUG_OUTPUT=1`
ile locked cc 1.4.4 driver komutlarını toplar. C compile ve archive çağrısı
ikisinde de bulunmadan artefakt yayımlanmaz. Her çağrı paket sahibi,
program/argüman ve çözülen dosya path/SHA-256 kimliğini taşır; sürüm
sorgusu başarısızsa `unavailable` açık kaydı vardır, sürüm uydurulmaz.
Komut metni shell olarak yürütülmez. Windows cl/lib sürümü FileVersionInfo
ile, destekleyen Unix araçları --version ile sorgulanır. Native çağrılar
`buildEnvironment.clones.{a,b}.nativeTools` alanındadır.
Bu cc driver kapsamıdır; driver iç süreçleri, pkg-config/vcpkg, tüm
Cargo build-script alt süreçleri ve minimum OS ayrı açık kalır. ADR-068/GB-038.

### K-202 — Ana GitHub deposu ve CI yönü

**KAPALI — kurucu talimatı, remote ve Actions ayarı doğrulandı.**
Ana depo merbay-erp/zee; enterprise itwise-bilisim/zee yalnız aynadır.
Enterprise repository Actions enabled=false, aktif koşu yok. SBOM ve
provenance aynı exact kaynak SHA ile merbay URI kullanır; eski run/job
kanıtları tarihsel olarak korunur. Metadata regresyonu yeni kaynağı
birebir denetler; compiler dil semantiği değişmez. ADR-068/GB-039.

K-201 kapanma: [merbay run 38349601833](https://github.com/merbay-erp/zee/actions/runs/38349601833),
exact 25b6882; Linux a/b 41'er, macOS a/b 36'şar cc driver çağrısı.
MSVC cl/lib FileVersionInfo ve Linux gcc/ar sürüm/hash kayıtları kalıcı;
Apple ar sürüm sorgusu unavailable olarak korunur. Bu dar cc driver
kapsamında kapandı; tam native subprocess ve minimum OS K-192'de açıktır.

### K-204 — Sır taraması tarihsel yanlış pozitif doğruluğu

**KAPALI — exact geçmiş satırları ve yeni anahtar reddi doğrulandı.**
K-202 kamuya açık belge ifadesi dört generic-api-key eşleşmesi üretti.
Immutable commit/dosya/kural/satır + kaynak SHA-256 kayıt doğrulaması,
bozuk/wildcard/tekrar/bayat hash retleri ve sentetik anahtar exit 1 testi
eklendi. Geçmiş/çalışma ağacı taraması temizdir; geniş allowlist yoktur.
K-202 beyan sonrası bayat kanıt özeti yeniden üretildi; kaynak beyanı
47, core freeze beyanı 43 oldu. ADR-066/GB-040.
K-203 ve ADR-081 site PR #6'ya ayrılmıştır; GB-049 çakışması birleşme
sırasında ikinci dalda ardışık kayıt+türetilen belge güncellemesi ister.

### K-205 — 27 maddelik dış inceleme ve adversarial kanıt eşlemesi

**KISMEN — ilk kaynak/karar/test eşlemesi hazır; hedefli denetim sürüyor.**
[13 Ekim eşleme tablosu](dis-inceleme-2026-10-13.md) ZEE-001..027 için
gerçek özellik eksikliği, bilinçli sınır, tarihsel ölçüm ve henüz
doğrulanmamış riski ayırır. Yazarın önerdiği öncelikler resmi sıra
yerine geçirilmedi. Kontroller varlığı bütün saldırı yollarının kapandığı
anlamına gelmez. Yeni güvenlik bulgusu reproducer/etki/GB kaydı ister.

### K-206 — PostgreSQL sonuç belleği ve hata matrisi incelemesi

**KISMEN — akış toplama, exact native kabul ve RSS kaydı kapalı;
tek wire satırı sınırı açık.**
16 MiB uygulama sonucu driver/wire bellek sınırı diye sunulamaz. İzole
sunucu ve özel geçici veriyle çok satır, tek büyük satır, timeout, retry,
transaction/savepoint ve sonraki bağlantı sağlığı birlikte ölçülür.
Mevcut veritabanlarına müdahale edilmez; ZEE-016/ZEE-018.

### K-207 — Ad çözümleme maliyeti ve büyük dosya LSP

**KISMEN — ad/kapsam optimizasyonu ve exact ölçüm/soak kapalı;
incremental/cache kapasitesi açık.**
Ad çözümleme her başvuruda bütün adları clone/sort ediyor. Exact-ad
önceliği ve morfoloji kök eşlemeleri hash üyeliğiyle sorgulanabilir;
A001/A002 tam mesaj/span/öneri ve sıralama korunmalıdır. Dil yüzeyi,
cache/persistent state ya da incremental parser eklenmez. K-154/ADR-013
ve ADR-045/049 etkisi birlikte incelenir; 20k <1 sn yalnız hedeftir.

K-207 ilk dilim ölçümü kapalı: source 7827d8c/beyan+ölçüm 94de420, temiz
taban 29be85b; 20k p95 22.169,906 → 2.961,638 ms, yaklaşık 7,5 kat.
727/727 faz ve 26.624 oracle kararı aynı gözlemi kanıtladı. Raw sample
ve exact tarihçe [ölçümlerde](olcumler.md). **K-207 KISMEN:** kapsam
ilk ölçümde checkpoint maliyeti ve 20k <1 sn hedefi açıktı. İkinci
dilim kapanışı aşağıdadır; incremental/cache kapasitesi açık kalır.

### K-207 ikinci dilim — kapsam checkpoint

Kapsam girişi bütün adların HashSet kopyası yerine monotonic tanım sıra
sınırını alır. Sembol tablosunun geçici yeni-ad journal'ı scope çıkışında
yalnız o sınırdan sonra doğan adları kaldırır. Dış ada atama ve SymbolId
kimliği kalıcıdır; silinen kimlik sayacı geri sarılmaz. Nested scope,
atama, yerel silme ve kimlik yeniden kullanmama testi mevcut kapsam/
semantic/golden testlerini tamamlar. Sorumluluk cozumleyici sahibindedir;
yeni modül/kenar ve ters katman geçişi yoktur.

Journal derleme başına düşer, LSP belge/cache alanına taşınmaz.
K-173/ADR-069 yeni geçici tampon kapısı aşağıdaki exact koşuda geçti.
Dil/tanı/API/profil ve blokta doğan adın görünürlüğü değişmez.

K-207 kapsam dilimi kapalı: temiz exact 9e80b69 release/25 örnek/2 ısınma
20k LSP p95 165,137 ms; aynı exact kaynakta 1800 sn/264.343 döngü soak
geçti. Derleyici RSS medyanı 8.144→8.160 KiB, LSP 19.088→17.568 KiB.
Ham örnek/çevre ve tarihçe [ölçümlerde](olcumler.md). 728/728 faz,
26.624 ad oracle ve 4.096 kapsam işlemi oracle karşılaştırması geçti.
K-207 KISMEN; full didChange ve incremental/cache kapasitesi açıktır.

## K-206 akışla sonuç toplama

Native okuma `query_typed_raw` ile satır satır ilerler. Boyut kontrolü
borrowed metin üzerinde String kopyasından önce yapılır; hata sonrası
birikmiş çıktı bırakılır ve kalan satırlar kopyalanmadan tüketilir.
Sunucu/transport hatası bütün uygulama hatalarından, toplam satır sınırı
ilk hücre hatasından önce gelir. Satır/sütun sırası, tekrar eden sütun
adları, TEXT bind, NULL/tür hatası ve structured hata verisi değişmez.
Yalnız transport hatası, transaction dışında kapalı bağlantıda mevcut
tek read retry yoluna gider; uygulama sonucu hatası retry tetiklemez.
Yazma/savepoint/commit kodu ve API yüzeyi değişmez.

Sonuç sahipliği `postgresql/sonuc.rs`, transport/pool eski sahibindedir;
production owner ve temel→adaptör yönü değişmedi. Katman fixture ve
ADR-046 incelendi: yeni sahip/kenar/SCC yoktur. Yeni bağımlılık, cache,
compiler/LSP uzun ömürlü tampon eklenmedi. Per-query birikim önce de
vardı; ömrü uzatılmadı, sürücüdeki tüm satır Vec'i kaldırıldı.

**KISMEN:** tek wire satırının driver tahsisi uygulama sınırından önce
gerçekleşir. GB-041 orta/açık kalır; bütün süreç için 16 MiB veya kesin
RSS bütçesi sözü yoktur. Exact native kabul/RSS kaydı aşağıdaki kapanışta saklıdır. Saf collector testleri ve eski 4a4fd0d Vec oracle'ı mevcut
hata/sonuç gözlemini denetler; gerçek DB testi izole loopback opt-in'dir.

K-206 akış toplama dilimi kapalı: source f2ba654, temiz beyan/ölçüm
6463a7f; 731/731 faz ve gerçek native oracle/transaction kabulü geçti.
64×1 MiB sonuçta native süreç RSS 128,77→23,81 MiB, tek 64 MiB satırda
136,77→72,72 MiB; üç vakada sonraki sorgu başarılıdır. Bir örnek/sıfır
ısınma gözlemi, genel RSS garantisi değildir. [Ham kanıt](incelemeler/k206/README.md).
**K-206 KISMEN:** tek wire satırı/driver sınırı ve GB-041 açık kalır.

K-206 tedarik hazırlığı: upstream protokol Rust src byte'ları değişmeden
local patch kimliği compiler/fuzz lock ve doğrulanmış SPDX kaynak/tree
hash ile kaydedildi. GB-042 kapalı; GB-041/erken wire sınırı açık.
Offline vendor ve iki-clone release kabulü kapanış öncesi beklenir.

K-206 path patch iki-clone kabulünde reddedildi; yalnız kaynak kimliği
exact ana repo Git SHA pinine çevrildi. Protokol davranışı değişmedi.
SBOM yerel + Git blob tree hash eşitliği ve exact lock source ister;
v2 kayıt etkin, v1 tarihsel. Yeniden offline/release kanıtı beklenir.

K-206 dependency kimliği dilimi kapalı: source 9dae3e6, temiz beyan/
ikili üretimi ab8e97e. 735/735 faz, git pin/blob/tree SBOM, offline vendor
163 paket ve iki temiz klonda eş dil/dillsp SHA-256 geçti. Yerel macOS
kabulüdür; [ham kanıt](incelemeler/k206/source-identity/README.md).
Path kaynaklı başarısız iki-clone koşusu da saklanır. Protokol src byte'ları
upstream ile aynıdır; GB-041/32 MiB erken wire guard hâlâ açık kalır.

K-206 erken header kabul tasarımı: iki ayrı backend parser'ı kapsayan
typed 32 MiB aday yama bağımsız geçici crate'te 34/34 testle doğrulandı.
Aktif dependency pin değişmedi; üretimde mesaj sınırı etkin değildir.
Transaction durum temizliği, read retry engeli ve exact immutable kaynak
entegrasyonu açık; GB-041 kapatılmadı. [Kabul tasarımı](incelemeler/k206/frame-guard/README.md).

K-206 aday protokol kabulü clean c68af0f üzerinde kapandı: iki parser'da
34/34 bağımsız lib test, native 5 vaka, typed io cause ve kopan transaction
yazısının kalıcı olmaması doğrulandı. Ham JSON/log [kayıttadır](incelemeler/k206/frame-guard/README.md).
Bu yalnız adayın kabulüdür; aktif pin, Zee session/retry/RLS cleanup
entegrasyonu ve GB-041 açık kalır. Compiler fazı 735/735 geçti.

K-206 wire entegrasyonu: compiler/fuzz protokolü exact 1ffdb584 .2 kaynağına
pinlidir. İki parser'da 32 MiB length reddi, typed C025 verisi, read retry
engeli ve geçersiz transaction/request-local cleanup uygulanır. Gönderilmiş
COMMIT sonrası bağlantı kaybı C027 olarak korunur. Native loopback kabulü
okuma, büyük Notice üreten write, nested/RLS ve deferred COMMIT'i kapsar.
GB-041 bu kaynakta uygulandı; exact temiz kaynak, vendor/iki-clone ve
sürekli kapı kabulü henüz beklenir. Global RSS sözü verilmez.

K-206 wire security dilimi kapandı: source 7836b73, clean beyan/kanıt
a4e1045; native 13 vaka, 736/736 faz, offline vendor 163 ve iki-clone
release geçti. GB-041 kapalı; global RSS garantisi ve sürekli geniş
fault-proxy matrisi değildir. Exact ham kanıt
[buradadır](incelemeler/k206/frame-guard/README.md).

## K-208/K-209 — Zee çekirdek legacy giriş ve audit IP

Gerçek ürün talebi ve exact köken dogfood/zee-cekirdek altında korunur.
K-208 bcrypt $2a/$2b/$2y yalnız doğrulama (maliyet 4–14, 72 UTF-8 byte
sınırı), K-209 trusted `istemci adresi` Metin ifadesidir. Node vektör,
real worker proxy/socket/IPv6/spoofed XFF, CLI boş değer ve replay testleri
mevcuttur. RFC-0030 geçici kabul/ADR-082; yeni özet Argon2id kalır.
Ürün upgrade/migration/audit saklama işini kendi tarafında yapar.
K-174 syntax gözlem penceresi gerçek K-209 grammar değişikliği nedeniyle
2026-10-13–2026-11-10 olarak yeniden başladı; B-001/B-002 açık.
Tam faz, source beyanı ve vendor/release kapanışı beklenir.

K-208/K-209 kapandı: feature source 2c355ef, clean beyan/ikili kanıt
daaa3ea. 742/742 faz, Node crypto ve gerçek HTTP/CLI/trace kabulü,
167 paket offline vendor ve iki-clone binary eşitliği geçti.
[Ham kayıt](incelemeler/k208/README.md) yerel macOS kanıtıdır; V1
usability/RC/signed release ve sunucu dağıtımı değildir.

## K-213 — ürün E ve master kaynak hattının birleştirilmesi

**KAPALI:** K-210/ADR-083, K-211/ADR-084, K-212/ADR-085 ürün E dalından
kaynak geçmişi korunarak aynı derleyicide birleştirildi. Source e09493e,
exact beyan/clean kabul 0531432. Beş bütün proje 242/242, 769/769 faz,
187 paket offline vendor, macOS arm64 iki-clone ve legacy zee1 ciphertext
uyumluluğu kanıtlıdır. ADR-086 kayıt eşlemesini, HIR/trace regresyonlarını
ve ham ürün E şablonunun katalog üretim sınırını taşır. Otomatik parola göçü,
canlı sunucu yükseltmesi ve K-192 minimum OS kanıtı ayrı açık işlerdir.

K-213 clean source kabulü: source e09493e, beyan/ikili/test 0531432;
769/769 faz, beş bütün proje 242/242, 187 paket offline vendor ve
macOS arm64 iki-clone eşliği geçti. Exact [kayıt](incelemeler/k213/README.md).
İlk Linux CI'ın test Git kimliği bağımlılığı düzeltildi; son uzak CI
kapanışı beklenir. Canlı dağıtım ve otomatik parola göçü açık kalır.

Son kod/test kanıt HEAD'i `2ef362818bf0dc6b8cf4a9951d8ef2a25303a152`: Linux,
macOS, Windows, tedarik ve sır taramasının 10 kontrolü geçti.
`dil` koşuları 38392031371/38392039728, `tedarik` 38392031424/38392039739.
Önceki Linux hatası tarihsel kalır; source e09493e değişmedi.

## K-214 — Açık depoda ürün gizliliği

Anonim içerik, bugünkü kaynak geçmişi ve exact-SHA beyanlarının yeniden
yazılması, müşteri/altyapı hash kapısı ve destek taslağı aynı dilimdedir.
Önceki geçişler kullanıcı kararı, GitHub PR refs temizliği destek teyidi
bekler. Depo kullanıcı onayı olmadan açılmaz. ADR-087 ve
[K-214 kaydı](incelemeler/k214/README.md) bu sınırı taşır.

K-214 makine dilimi **KAPALI**: 51 kaynak SHA eşlemesi, anonim
PR/dogfood kanıtı ve güvenilir master'dan çalışan CI kapısı; exact
290fa52 için altı uzak kontrol yeşil. Önceki geçiş kararı K-215 kapsamında
verildi; GitHub PR refs silinme teyidi ve yeniden açılış onayı **AÇIK** (GB-046).

## K-215 — Önceki geçişlerin anonimleşmesi ve path yama

Durum: **DEVAM — yerel makine dilimi tamam, uzak CI ve dış teyit açık**.
Kullanıcı K-214 önceki geçiş dökümünün temizliğini onayladı.
Kapsam: tüm yayımlanmış dal/etiket geçmişi, istisnasız CI, exact kaynak SHA
beyanları, path PostgreSQL yaması ve doğru SBOM. Kanıt:
[K-215 kaydı](incelemeler/k215/README.md). Özel ürün `ci/site-dil` pini
korunur. 18 yayımlanmış ref'in 406 commit geçmişi sıfır eşleşmeyle tarandı;
exact-SHA geçişi ana depoya gitti, 771/771 yerel test ve iki temiz klon
ikili eşitliği geçti. Uzak altı iş hesap ödemesi/harcama limiti nedeniyle
başlayamadı (0 test adımı); Linux/Windows/uzak kapı kanıtı açık kalır.
GB-046 GitHub PR refs/cache teyidi ve yeniden açılış onayı açıktır.

**13.12.2026 eki:** depo 19.10.2026'da temiz geçmişle yeniden açıldı (K-314, P32); eski PR refs/cache
yeni depoya geçmedi ve destek yanıtı gerekmez. GB-046 kapandı; `SECURITY.md` açık depo ve özel bildirim
formuyla düzeltildi. Sonraki tarihçe yeniden yazımının ref/önbellek teyidi K-334'te açıktır.

## K-216 — Git2 / Gitsrv CI

Durum: **DEVAM**. Kullanıcı koşuların Git2/Gitsrv üzerinden yapılmasını
istedi. Git2 gizli kalır; GitHub ana kaynak ve Enterprise ayna Actions'ı
kapalıdır. Linux kapıları ve seçili ref/ephemeral token sınırı ADR-088
ile kayıtlı; ilk exact uzak koşu #20'de 770/771 test geçti. Tek başarısızlık,
özgün ölçüm SHA'sının anonim geçmişteki kaynak soyunu doğrulama kontrolüdür.
K-214/K-215 exact eşlemesi ve HEAD atası şartıyla düzeltildi; eski ölçüm
verisi değişmez, eski kaynak nesnesi geri alınmaz. Yeni hermetik olumlu/
olumsuz vaka ve gerçek Go aracıyla uzak tekrar sonucu beklenir. Windows runtime
kanıtı yerine çapraz veya Linux test sonucu konmaz.

## K-217 — Tek merkez ve dal incelemesi

Ürün talebi §2: site temiz içerik, issue formları, özel Forgejo MSVC
çapraz akışı ve incelenmiş action pinleri ana hatta uygulanır. Snapshot
compiler/CLI genişlemesi core freeze kanıt zinciri olmadığı için kapatılır.
Dal yedekleri özel; uzak silmeler ve Gitsrv #24 CI teyidi tamamlandı.
[Dal kararları](incelemeler/k217/README.md). Dil/spec/tanı/API değişmez.

## K-218 — Oran sınırı sıcak yolunu kalıcı dosyadan ayır

Durum: **TAMAM — yerel ürün yükü, exact 1800 sn soak ve Gitsrv #24 sürekli CI kabulü geçti**. Sayaçların bellek içi/
PostgreSQL durumu; açık süreç sınırı, oturum/revoke korunumu, atomiklik,
boyut/expiry ve gerçek performans kanıtı aynı dilimde ele alınır.

K-218 kabul dilimi: gerçek zee-cekirdek 100 kartlık yük reproducer'ı, explicit
CLI bellek backend'i, atomik/süre/kapasite/iki-süreç testleri ve ADR-089/RFC-0031.
Exact 1800 sn soak ve gerçek ürün yük kabulü [K-218 kanıtında](incelemeler/k218/README.md); Gitsrv sürekli CI tamamlandı; Windows runtime ve sürüm adayı kapıları ayrı açıktır. §3/2 doluluk/kota,
§3/3 HTTP POST, §3/4 HTML temizleyici ve §3/5 LSP artımlılık açık kalır.

## K-219 — Oran sınırı ayarı ve korunmuş doluluk

Durum: **TAMAM — 786/786 yerel faz, exact 1800 sn soak, gerçek ürün yükü ve Gitsrv #26 geçti**. Ürün §3/2: bellek backend’i için
uç nokta eşiği, sınırlı kapasite ve explicit en-eski pencere tahliyesi.
Giriş/CSRF canlı kotası korunur; tümü korunmuş dolulukta 503 sınırı sürer.
[ADR-090](../adr/090-web-oran-ayarlari.md), RFC-0032, olumlu/olumsuz CLI,
clone/churn ve gerçek 100 kart worker testi aynı dilimdedir.
Exact 1800 sn soak, tam faz ve Gitsrv kapanışı [kanıt sayfasında](incelemeler/k219/README.md).
§3/3 HTTP POST K-220 ile kapandı; §3/4 HTML temizleyici ürün sahibinin yeni kanıtıyla ertelendi. §3/5 artımlılık
K-207’de açık kalır. Eski çok saniyeli süreler güncel master’da tekrarlanmadı;
[gerçek düzenleme ve ürün gözlemi](incelemeler/k207/http-master-20261014/README.md)
yeni optimizasyon veya artımlılık kapanışı değildir.

## K-220 — Ürün HTTP POST ve başlıklar

Durum: **KAPALI (dil makine kabulü)**. Ürün §3/3 ve 2d57060 exact talebi;
POST /iletisim-gonder Turnstile, ikincil Bearer portal bildirimi.
ADR-091 / RFC-0033; sınırlı native HTTPS GET/POST, Metin sözlüğü Sonucu,
explicit proje ortam listesi, iz kapatma ve kanonik HTTP JSON helper.
Olumlu/olumsuz dil, gerçek ürün helper ve localhost TLS testleri aynı dilimde.
801/801 yerel faz, güvenlik ve Gitsrv #29 sonucu [kanıtta](incelemeler/k220/README.md) kapandı. Sunucu/ürün rotası yükseltmesi ürün tarafındadır.
§3/4 HTML temizleyici ürün sahibinin yeni kanıtıyla ertelendi; §3/5 artımlılık
K-207’de açık kalır. Eski çok saniyeli süreler güncel master’da tekrarlanmadı;
[gerçek düzenleme ve ürün gözlemi](incelemeler/k207/http-master-20261014/README.md)
yeni optimizasyon veya artımlılık kapanışı değildir.

## İnceleme §3/4 — HTML temizleyici ertelendi

14 Ekim 2026 ürün sahibinin güncel talebi: `cekirdek/kaynak/alanlar.dil` richtext alanı düz metindir; `guvenliParagraflar` satırları `html güvenlisi` ile kaçışlayıp sabit etiketler üretir. Ürün tarafının beş veritabanı taramasında HTML etiketli kayıt 0 olarak bildirilmiştir; AI içerik kaynağı yoktur. Mevcut satır içi biçim eksikliği ürün işlemiyle giderilebilir, bugün yeni dil yüzeyi açılmaz. Gerçek HTML içe aktarma kaynağı gelirse dosya kanıtıyla yeniden değerlendirilir. Sıradaki inceleme maddesi §3/5 LSP yeniden analiz maliyetidir.

## K-221 — Ürünleşme A6 bilinmeyen CLI seçeneği

Durum: uygulama ve yerel kabul; exact kaynak/provenance kayıtları tamamlandı.
A6(1) minimal correctness: bilinmeyen `--` seçenek yol değildir, exit 2
ve etkin sürümle reddedilir. Program argümanları korunur.
[ADR-092](../adr/092-cli-bilinmeyen-secenek-reddi.md).
A6(2) runtime config ayrı açık kapsamdır; K-174 grameri değişmez.

## K-222 — Hermetik PostgreSQL TLS ve NULL kabulü

Yerel Docker PG16.15 ve native PG14.18 dört dedicated vaka sıfır atlamayla
geçti; GB-022 kapandı. Aktif Forgejo CI kablosu eklendi, yeni exact uzak
CI kabulü henüz yok. [Koşucu ve sınırlar](postgresql-tls-ci.md).
Default tam faz dört ignored testi ayrı gösterir; dedicated kapı 4/4 ister.

## K-223 — Mevcut dilde girişte parola yükseltme ve form kabulü

Anonim ürün helper/CAS ve Turnstile form kabulü mevcut primitive'lerle
sınanır. Ek native PostgreSQL 16.15 kampanyası 7/7, sıfır atlamayla
gerçek CAS/row-lock yarışı, rollback ve commit görünürlüğünü kanıtladı.
[Native koşucu](parola-goc-ci.md) CI'a bağlandı; temiz exact checkpoint ve
yeni uzak CI kabulü ayrıca kaydedilir. C027 ağ-fault/live ürün/staging açıktır.
[Rehash](../dogfood/zee-cekirdek/parola-goc/README.md).

## K-224 — Pilot destek ve kaynak kanıtı

Kullanıcı lisansı bekletti, sınırlı pilot desteği seçti. Kaynak/ZIP exact
eşlik raporu, private depo/GB-046 sınırı ve site kaynak metni tutarlıdır.
Destek taslağı gönderilmedi; site değişikliği dağıtılmadı.
[Onaylı iş matrisi](urunlesme-plani.md).

## K-225 — Beş doğrudan spec kanıt boşluğu

UTF-8 ret, S005 girinti, T015 çağrı sayısı, C005 girdi bitişi ve
parametresiz public T039 ret/olumlu yolları mevcut test hedeflerinde
doğrudan kanıtlandı. Production davranışı veya grammar değişmedi.

## K-226 — Deterministik compiler build kimliği

A1 SemVer/SHA/source UTC tarih/kanal/dirty JSON; CLI/LSP/worker aynı kayıt.
[ADR-093](../adr/093-deterministik-build-kimligi.md). Yeni grammar yok;
asıl dil iki-clone release ve yeni exact uzak CI kabulü ayrı kapıdır.

## K-227 — Minimal ürün modül kompozisyonu

Yerel paket + host rota adapteri mevcut `rotalarını kullan` ile metin
ankrajı olmadan kur/kaldır kabulünü taşır; 2/2 CLI/proje kabulü.
[Exact anonim köken](../dogfood/zee-cekirdek/modul-kompozisyonu/README.md).
Genel modül yöneticisi, namespace/version-range/menu/content/göç açık kalır.

## K-230 — Güncel dış inceleme izlenebilirliği

[27/27 güncel tablo](dis-inceleme-2026-10-13.md) tarihi kaynak ile committed
K-221 ve kayıtlı yerel K-222/K-226 kanıtını ayırır. PGGB041/LSP kapanan
alt kapsamlar yeniden açılmaz; tam adversarial audit K-205'te açık kalır.

## K-229 — Biçimleyici CI denetimi

C2 --denetle dosya/proje modunda yazmadan exit0/1 verir; eksik kullanım
exit2. [ADR-094](../adr/094-bicimleyici-yazmadan-denetim.md). Lint, cache,
artımlı LSP ve JetBrains dağıtım hattı ayrı açık kalır.

## K-228 — PostgreSQL göç planı

`göçür --durum|--kuru` source/version/ad/hash/status karşılaştırır;
metadata tablo yokken oluşturmaz. [ADR-095](../adr/095-postgresql-goc-plani.md).
Native owner/runtime rol, checksum/kayıp dosya, rollback ve concurrent
apply kabulü dedicated kapıda sınanır; eski Python ürün betiği ayrı açık.

## K-235 — Spec kanıtı: DB kaynak sınırları ve sürüm eşliği

Production davranışı değiştirilmeden gerçek TLS PostgreSQL tam eşik/bir fazla
kampanyası ve var olan K-226 CLI/LSP/SBOM direct eşlik kanıtı iki kısmi
maddeyi kapatır. Dedicated kapı 5/5 ister; platform, edition, provider,
TLS1.1 ve süreç sözleşmesi boşlukları açık kalır.

## K-234 — Sürümlü runtime ayarları

`zee.ayar` mevcut çocuk/web/proxy/oran host ayarlarını taşır; unknown security
ret, ordinary no-op uyarı ve CLI precedence 17 yeni testle sınanır.
[Profil ve eski-sürüm sınırı](zee-ayar.md). Önceki küçük sürüm/full ürün
rollback ve fiziksel Windows kabulü açık; yeni grammar yok.

## K-232 — PDF/görsel ekiyle SMTP MIME

Gerçek cd5d12f B2 talebi tek typed intrinsic ve native readonly dosya/SMTP
adaptörüyle karşılanır. [ADR-096](../adr/096-ekli-eposta-ve-mime.md),
[RFC-0034](../rfcs/0034-ekli-eposta.md), [anonim ürün](../dogfood/zee-cekirdek/mime/README.md).
12 integration/16 native e-posta kabulü; queue/3retry/live M365/Gmail/ürün
katalog kabulü ve physical Windows açık. GB-058 aday FIFO riski kapandı.

## K-233 — Yerel exact compiler seçimi

[İmzalı katalog ve proje pini](derleyici-secici.md) pilot araçtır; 25 offline
kabul/ret gerçek Ed25519 doğrulayıcıyla sınanır. İki sentetik release ve
gerçek debug kopyası production iki-klon/release kanıtı değildir. Full
rustup/PATH shim/proje.kilit birleşimi, gerçek publisher ve Windows açık.

## K-236 — SMTP AUTH hata sızıntısı

GB-060 yüksek bulgusu native AUTH535 echo ve gerçek CLI kabulüyle kapandı.
[ADR-099](../adr/099-smtp-hata-maskelemesi.md): eski plain kalıpların C029
hata ayrıntısı sabit maskeye eşlenir; wire/deadline/failure akışı ve retry
olmaması korunur. Üç hedefli test ve [gerçek SMTP reproducer](../regression/security/smtp-auth-echo-sir.dil)
aynı kaynağı sınar. Exact fixed_by/compiler/freeze beyanı kaynak commit’ini
izleyen provenance kaydına bağlanır; inherited yanıt DoS K-237 ayrı iştir.

## K-237 — SMTP yanıt okumasında tahsisten önce sınır

**KAPALI — yerel güvenlik/correctness kabulü.** [ADR-100](../adr/100-smtp-yanit-okuma-siniri.md)/GB-061: mevcut 16 KiB bütçe kalan+1 Take ve 16 KiB + 1 bayt kapasiteli tek yanıt tamponuyla LF/EOF öncesinde zorlanır. Beş actualhelper ve gerçek loopback corpus kabulü; eski gövdeyle 1 MiB byte/deadline negatif ve restore pozitif kanıtı vardır. K-236 maskesi aynı; grammar/API/dependency/kalıcı state yoktur. Exact source/fixed_by beyanı takip kaydı, uzak CI/live/RSS/plain toplam deadline sınırı ayrıdır.

## K-238 — rustls advisory güvenlik yaması

Compiler ve fuzz lock'ları `ureq 3.4.0` üzerinden `rustls 0.23.46`ya
birlikte yükseltilir; RUSTSEC-2026-0346/0347/0348/0349 için ignore yok.
[ADR-101](../adr/101-rustls-advisory-yamasi.md)/GB-062 gerçek feature-tree
ve erişilebilirlik sınırını ayırır. Manifest/production source/grammar/API
değişmez. İki deny, offline vendor ve HTTP/tedarik kabulü yeni exact lock'a
aittir; eski iki-klon/CI sonucu yeni release kabulü değildir.

## K-239 — Özel CI bağlantıları ve kaynak kökeni temizliği

GB-063 kapanışı yalnız izole iş serisini ve inceleme raporunu etkiler;
başlangıç ağacı/ana kullanıcı checkout’u korunur. Exact
[SHA eşlemesi](incelemeler/urunlesme-20261014/sanitized-sha-map.tsv)
compiler/freeze/regression/TLS kaynak kayıtlarıyla birlikte tutulur.
Özgün eski checkpoint kanıtları tarihsel kalır, yeni temiz kaynak kabulü
ayrıca alınır. GitHub destek teyidi ve public yayın kapıları açıktır.

## K-240 — Mevcut handler sorumluluklarının ayrılması

GET yürütmesi HTTP handler’a, IO replay trait uygulaması aynı sahibin
alt dosyasına taşınır. 900/1250 satır sınırları yükseltilmez; mevcut
semantik/tanı/deadline/trace/state korunur. Katman/SCC/API ve olumlu/olumsuz
IO testleri değişikliğin kabulüdür; yeni cache veya dil özelliği yoktur.

K-240 SMTP testleri ayrı native test dosyasına, DB/posta profil erişicileri
mevcut domain profil dosyalarına taşınır. Test isimleri/faz sahipliği, profil
değerleri, public yüzey ve üretim gövdeleri korunur; spec kanıtı yeni exact
test dosyasına taşınmıştır.

K-238–K-240 son temiz teknik checkpoint'i a2b8557'dir;
[teslim raporu](urunlesme-sonucu-20261014.md) faz/dedicated native/
iki-klon ve sürekli güvenlik kabulünü exact kaynakla kaydeder. Bu son
belge commit'i yeni compiler işi açmaz; P08 ve kalan ürün kapasitesi,
insan/platform/uzak CI/lisans/RC sınırları açık tutulur.

## K-241 — Sürüm üretiminde kaynak klonu ve ikili kimliği

Son doğrudan ikili denetimi a2b8557 sürüm çıktısında `dirty: true` buldu;
üreticinin logu checkout'u derlemeden önce kirletiyordu. Log/ortam raporu
klon dışına taşınır; önce/sonra temizlik ve her gerçek ikilide exact
SHA/temiz kimlik kapısı eklenir. ADR-102/GB-064 ile olumlu/olumsuz shell
ve yeniden kanonik iki-klon kabulü birlikte kapanır. Dil anlamı veya
build.rs koruması değiştirilmez; yeni yayın/RC iddiası yoktur.

K-241 yerel teknik kapanışı exact
`2e970e47d59e2408eff836cdacef9bd0fe0b3028` ile kanıtlıdır:
faz 887/893 (6 dedicated atlama), ayrı native 5/1/7, sürekli güvenlik ve
istisnasız yeni sır taraması; kanonik a/b/çıktı exact SHA, `dirty: false`
ve dil/LSP eş hash. [Son teslim](urunlesme-sonucu-20261014.md) bu kapıları
bağlar. Yeni yayın, tüm platform veya tam ürün kabulü çıkarılmaz.

## K-242 — Native COMMIT yanıtı ve devam etmeme kanıtı

**KAPALI — yerel native kanıt.** Temiz `316a313` kaynağında 11/11, sıfır
atlama geçti. Mevcut C027 politikası korunur; SQLSTATE veya ErrorResponse üzerinden genel
rollback allowlist açılmaz. [ADR-103](../adr/103-native-commit-belirsizligi-kaniti.md)/GB-065:
yedi TLS vaka yanında owned loopback dört kontrol/fault vakası, bir COMMIT
ve SQL attempt sayacı, SMTP devamı ve bağımsız durable sonuç birlikte
denetlenir. Normal Cargo strict skor kartı ve gerçek fake-wire negatiflerini
atlamasız çalıştırır. Native exact kaynak kapanışı [devam raporunda](urunlesme-devam-20261014.md)
ayrıca kaydedilir; canlı ürün/uzak CI/RC sınırı açıktır. Compiler değişikliği yoktur.

## K-243 — Kaynak ZIP snapshot ve çıktı sınırı

**KAPALI — yerel araç kabulü.** [ADR-104](../adr/104-exact-kaynak-arsivi-siniri.md)/GB-066:
başlangıç SHA tek kez sabitlenir; canonical depo çıktı sınırı, UTF8 NUL
liste, staging ve yayın öncesi hash/comment/manifest eşliği normal Cargo
içindeki gerçek izole Git olumluları/olumsuzlarıyla sınanır. Python3 stdlib
yerel araç gereğidir. İki sidecar atomikliği veya uzak CI kabulü çıkarılmaz.

## K-244 — Windows kaldırmada literal yol

**KAPALI — yerel PowerShell araç kabulü.** GB-067: eski kaldırıcı, gerçek
Mac PowerShell senaryosunda `bin[1]` yerine aynı hashli yabancı `bin1`
dosyalarını sildi. Bütün yol işlemleri LiteralPath yapıldı; altı izole
pozitif/negatif kurulum-kaldırma senaryosu geçti. Mevcut Cargo vakasının
Windows dalı ve tatbikat workflow'u native fixture'ı zorunlu yürütür.
Resmî geçici 7.5.11 macOS runtime kanıtı Windows/minOS veya yeni uzak CI
kabulü değildir; source exact son kabul [devam raporundadır](urunlesme-devam-20261014.md).
[ADR-071](../adr/071-kurulum-kaldirma-sozlesmesi.md) receipt/checksum/Zorla
sözleşmesi korunur; yeni dil özelliği veya sistem kurulumu yoktur.

## K-248 — LSP dosya URI UTF-8 correctness

**KAPALI.** Kaynak düzeltmesi, olumlu/olumsuz testler, exact source/provenance
ve temiz c67a69e faz/stdio regresyon kabulü tamamlandı. [ADR-108](../adr/108-lsp-uri-utf8-yolu.md) gerçek
stdio Türkçe klasör arızasına minimal byte çözümünü ve iki satırlık native
regresyonu bağlar. P08, insan/platform/RC kabulü bu işten kapanmaz.

## K-245 — P25 credential host pilotu

**KISMİ.** [ADR-105](../adr/105-credential-host-koprusu.md) mevcut env
yüzeyine POSIX dosya köprüsü ekler;14 native dahil actual vaka hazırdır,
temiz c67a69e host14 kabulü tamamlandı. Windows/systemd/canlı ürün ve file-native
sır inheritance sınırı P25 için açıktır. File-native native okuma K-339'da
kapandı; gerçek systemd unit kabulü ve Windows açıktır.

## K-246 — P13 worker host pilotu

**KISMİ.** K-246/P13 (ADR-106/GB-069) worker host identity+ayrı readiness ve sahipli
cleanup pilotudur; public launcher cleanup bug'ı temiz c67a69e üzerinde 25-vaka kabulüyle kapandı.
Tam request drain/reload/metrics ve P14 socket devir açıktır.

## K-247 — P09 kalıcı SQL queue prototipi

**KISMİ.** K-247/P09 (ADR-107/GB-070) dar idempotent SQL queue helper'ıdır;11 native
PG crash/COMMIT observer ve16 validator temiz c67a69e kabulündedir. Canlı ürün adoptionı, SMTPretry ve full P08 açık kalır.

## K-249 — P21/C4 TR–EN plain slot pilotu

**KISMİ.** [ADR-109](../adr/109-tr-en-plain-slot-yardimcisi.md): mevcut
görünüm ve sözlükle dört Zee testi/yedi nativeCLI escaping/ret senaryosu.
Python3.9/3.13 temiz c67a69e kabulü tamamlandı. Genel
layout/i18n/list/detail/router ve gerçek ürün/P08 açık kalır.

K-245–K-249 [temiz pilot kabulü](urunlesme-pilot-k245-k249.md)
`c67a69e6ed9c24c4a540a55eeaaa986a348a2de3` üzerinde 895/901 faz,
0 başarısız/6 dedicated atlama; ayrıca 28 PostgreSQL, credential14,
supervisor25 ve iki Python sürümünde TR–EN7+4 ile kanıtlıdır. İki temiz
klondan Mac ARM64 ikilileri eş ve dirty=false; yeni sır istisnası yoktur.
Lisans/insan/fiziksel/tam ürün/uzak CI/RC kapıları ve genel P09/P13/P14/
P21/P25 kapsamı açık kalır. Takip belge commit'i test kaynağı değildir.

## K-252 — SMTP mutlak süre correctness

**Correctness dilimi kapalı.** Kaynak `c0f79aded235266f75cda1bda9244d766d8a32cc`, exact regression fixed_by ve semantic/core-freeze takip kaydı 021bff4'tür. [Temiz ortak kabul](incelemeler/urunlesme-20261014/common-021bff4/README.md) normal fazdaki gerçek native slow-trickle testlerini ve sürekli kapıları doğrular. [ADR-110](../adr/110-smtp-mutlak-sure-butcesi.md) mevcut MIME deadline sarmalayıcısını plain yolla paylaşır; DNS iptali vaat edilmez.

## K-250 — PostgreSQL statement fault kanıtı

[ADR-111](../adr/111-postgresql-statement-fault-kaniti.md): gerçek 40P01 ve
40001, no-retry sayaçları, outer rollback onayı ve bağımsız durable observer
iki native vakayla sınanır. Dedicated TLS kapısı yedi vakadır; COMMIT
belirsizliği ADR-103/C027 olarak kalır. Çalışma ağacı native7/strict9 geçti;
021bff4 [temiz exact ortak kabul](incelemeler/urunlesme-20261014/common-021bff4/README.md) tamamlandı; provider/full fault matrisi açık.

## K-251 — DB ve göç hazırlık probu

[ADR-112](../adr/112-db-goc-hazirlik-probu.md), mevcut CLI ile uygulama
sahipli tek seferlik DB+migration gate üretir. Native13/strict10 yerel aday
kabulü vardır; compiler özelliği yoktur. DB/worker nesli değişince yeniden
prob gerekir; continuous/TTL, request metrics/drain/config reload ve P14
socket devri açık kalır. 021bff4 [exact ortak temiz kabul](incelemeler/urunlesme-20261014/common-021bff4/README.md) tamamlandı; gerçek ürün/platform adoptionı ayrıca gereklidir.

## K-253 — Native Unix graceful shutdown

[ADR-113](../adr/113-native-web-sigterm-drain.md), gerçek B5 ürün ihtiyacını
anonim native listener reproducer'ına bağlar. Yeni grammar/CLI/API yoktur;
SIGTERM mevcut admitted handler'ı bitirir, yeni admission durur ve idle
listener kapanır. Supervisor default5s korunur, max60s/explicit55s fırsatı
vardır; dış grace sonunda KILL/cleanup sürer. Native4/guard3 ve eski host25
stage kanıtıdır; exact kaynak/beyan ve final soak1800s kabulü ayrıca gerekir.
Bu semantic-change/dogfood-change'dir; bug fixed_by kaydı icat edilmez.
Metrics, Windows signal drain, tüm backlog/P14 socket/overlap ve adoption açıktır.

## K-255 — P19 mevcut LSP ölçümü

**Yerel ölçüm dilimi kapalı.** Temiz021bff4 release25örnek/2ısınma
LSP2k–20k p95 7.490/18.227/53.784/177.321ms;
[actual raw proof](incelemeler/urunlesme-20261014/k255-lsp-olcum/measurement.json)
ve immutable tarihçe eklendi. Komşu yerel işler varken gözlemseldir, hard eşik
ve yeni baseline yoktur. Gerçek ürün200ms/cache/lint/JetBrains ve P19bütünü açık.

## K-254 — Ayrı SQL kira sahibi heartbeat

[ADR-114](../adr/114-ayri-sql-kira-heartbeat.md): mevcut SQL-only job satırı
handler'da kilitliyken ayrı lease satırı yenilenir. Lease30s/toplam120s/24renew;
immutable0002 geçişi, old-generation fencing ve mixedv1/v2 ret sınırı vardır.
Dedicated21 native+24validator stage kabulündedir; final exactclean ayrı.
Dispatcher/cron/SMTP non-idempotent etkiler ve gerçek katalog adoptionı açık.

## K-256 — TLS1.1 capable-positive kontrol

[ADR-115](../adr/115-tls11-capable-positive-kontrol.md): owned verifiedTLS1.1
positive connection+server gözlemi sonrasında native ret, dedicated8/strict14.
Yeni compiler özelliği/tanı yoktur; legacy cipher policy test contextiyle
sınırlıdır. Provider/full matrix/Windows/uzakCI ve final exactclean kabul ayrı.

## K-262 — Mevcut web oran CLI argüman kayması

Temiz17b preexisting CLI bug kanıtlıdır: mevcut dört değerli oran seçeneği kaynak öncesi tüketilmediğinde APP_ARG yerine bellek görünür. K-262 dar kaynak öncesi skip onarımı, kaynak sonrası oran argümanları ve eski globalproxy sınırını korur. Yeni flag/grammar/export yoktur. Dar bugfix KAPALIDIR: kaynak commit `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179`, olumlu/olumsuz gerçek CLI testleri, ADR-121 ve `regression/v2.tsv` içindeki `web-oran-program-argumani` exact fixed_by kaydı semantic-bugfix/core-freeze correctness zincirini tamamlar. Final exact RC ve birleşik özellik kabul kapıları AÇIKTIR; bu kayıt sürüm veya ürün adoption kapanışı değildir.

## K-257–K-260 — Native ürünleşme aday dalgası

**KISMİ — dar kod kapasitesi ve yerel aday kabulü.** [ADR-116](../adr/116-native-owned-metrics-pipe.md),
[ADR-117](../adr/117-sinirli-sql-dispatcher.md), [ADR-118](../adr/118-native-listener-nesil-hazirligi.md)
ve [ADR-119](../adr/119-credential-native-metrics-capability.md) kabulü sınırlı
profiller içindir; P09/P13/P14/P25 ürün benimsemesi kapanmış değildir.

- K-257/P13: native request ve actual PostgreSQL pool sahibi sayaçları, bounded
  içeriksiz FIFO snapshot ve iki worker/restart toplamı; dedicated8 kabulü.
  Probe gecikmesi request/DB metriği diye sunulmaz. Telemetry best effort'tür.
- K-258/P09: [sabit SQL niyet dispatcher'ı](job-dispatcher.md), separate lease
  heartbeat üzerine K246 grup/WNOWAIT ve K245 credential reader kompozisyonu;
  native11. 1..100 tick pilotu, calendar/daemon/cron ve SMTP/PDF etkisi değildir.
- K-259/P14: [owned native listening socket](native-listener.md), fresh nonce/PID/
  BuildJSON ve generation receipt ile ACTIVATE öncesi accept kapalı; successful
  accept sonrası TERM'de stream tamamlanır. Native17+FD16; ortak JSON kota/revoke
  restart/overlap'ta korunur. Default direct bind K253 davranışını korur.
- K-260/P13/P25: credential launcher yalnız designated nonblocking write-only
  metric FD'yi aktarır;7+2 vaka. Listener/ready/activate veya arbitrary descriptor
  transferi yoktur; default close_fds sınırı korunur.

Bu dalga yerel çalışma ağacı/adayı kabulüdür. Listener17/FD16, metrik8 dedicated,
credential7 model/subprocess+2 native ve dispatcher11 sayıları ayrı kampanyalara
aittir; Cargo/libtest toplamına eklenmez. Listener birleşim kanıtı pinlenmiş
`2caa26e55e50bf35b4220e4f6d16ac7273f337159243b6e97c8f2443581adbf8` ikilisinin
actual BuildJSON'unda `17b29da1b8321fe6dcc4d34bd2027c4c969bf406` tabanı ve
`dirty=true` taşır. Bu kimlik temiz kaynak kabulü değildir. Final exact temiz
ortak faz/native, 900 sn host tatbikatı, 1800 sn soak, dört hedef explicit ASAN
RC/Miri, imza/kurulum ve fiziksel platform kanıtı henüz bu yeni kaynağa alınmadı.
Önceki d42f147 temiz kabulü kendi tarihsel kaynağında kalır.

B-001'den başlayan bağlayıcı sıra değişmez. Gerçek katalog scheduling/SMTP retry,
continuous DB readiness/TTL, güvenlik ayarını gerçekten yeniden okuyan config
reload, 900 sn/systemd/Windows, farklı app revision'larının atomik dağıtımı,
canlı ürün/anonim tam P08 korpusu açık kalır. Lisans, gerçek usability, fiziksel
minOS, GitHub yanıtı, uzak CI ve RC/release kapıları ayrıca açıktır.39 plan
satırı bu dalga yüzünden tamamlanmış sayılmaz. K262 rate/argv correctness işi
ayrı kaydıyla birleştirilir; bu bölüm onun regression kapanışını üstlenmez.

Güncel ek sınır: K263 owned-host cleanup dar düzeltmesi ac077e31 ile commitlendi; yukarıdaki yerel
aday makbuzları birleşik finalclean özellik kabulü değildir.
K262 dar source/argv düzeltmesi 7c56518c ve exact provenance4d8edeb2 ile kapalıdır; ortak özellik kabulü açıktır.

Kanonik güvenlik sırası: atomik K-263 owned-host cleanup düzeltmesi GB-077 ile `ac077e31e761e401eedc5140a8035fd02f2a19ba` kaynak commitinde tamamlandı; K-262 dar CLI bugfix `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179` ve exact provenance `4d8edeb2a9f4453d2f28481ecd550bf8ba5f2032` ile kapandı. Ortak temiz özellik kabulü ayrıca beklenmektedir. Kaynak `54a8d6dc0efb060ae5644b37546da40ad03ee035` ile commitlenen özellik dilimlerinin kayıtları K-257/GB-078, K-258/GB-079, K-259/GB-080 ve K-260/GB-081’dir; ADR-116–119 numaraları korunur. Önceki immutable dış-stage makbuzlarının geçici GB etiketleri tarihsel kanıttır, kanonik yeni kayıt kimliği değildir. Finalclean/900sn host/1800sn soak/RC kabulü bu revizyonda ileri sürülmez.

## K-263 — Sahipli supervisor EPERM geçişi

K-263/ADR122/GB077 dar host correctness adayıdır: gerçek sahipli worker EPERM/WNOWAITNone geçişi artık tek mutlakgrace deadline içinde heldleader üzerinde gözlenir. Persistent ambiguity/returncode-set/ECHILD failclosed, canlı descendant temizliği ve foreigngroup sınırı korunur. Ayrı8 lifecycle testi +Cargo wrapper1 mevcutworker25 sayısını değiştirmez. Compiler source/API/grammar, performans/soak ve K262/featurewave kapsamı değişmez. Dar host source commit ac077e31e761e401eedc5140a8035fd02f2a19ba ve 905/914 faz kapısı tamamlandı; birleşik özellik finalclean gate AÇIKTIR; tamamlanmış release/adoption iddiası yoktur.

## K-264 — Kritik işlevlerde dar sorumluluk incelemesi

[ADR-123](../adr/123-kritik-islev-secici-taban-incelemesi.md) dört yeni kayıt ve yalnız govde tabanını gerekçeli kabul eder. Bütün diğer satır değerleri/eski kimlik/global paylar korunur; gerçek islev_egilimi denetimi64 kayıtla geçmiştir. Kaynak davranışı değişmez; fullclean/RC/soak/ürün kapıları ayrı açıktır. Mevcut olmayan parser/MIME kapsamı varmış gibi gösterilmez.

K-259 ilk adayın geç EOF admission arızası GB-080 içinde aynı ilk özellik diliminde düzeltildi: kalan poll bütçesi ve EOF sonrası deadline/sinyal kontrolü; ayrı normal Cargo gerçek worker1 HTTP byte0/terminal0/owned cleanup doğruladı. Native17 ve quietFD16 ayrı sayılardır; finalclean RC/soak kabulü açık kalır.

K-257–260 birleşim adayında seri tam faz 924/936 geçti, başarısız0/atlanan12; kaynak+belge93 dosya koşu boyunca aynı hashte kaldı. Ayrı fmt/clippy, katalog1+tazelik6, spec214 ve işlev64 kapıları geçti; sırtaraması/sürekli güvenlik temizdir. İlk başarısız koşu (paralel Cargo binary-pin değişimi ve korpus ürün politikası receipt yetkisi eksikliği) dış immutable kayıtta korunur. Bu sonuç finalclean, dedicated DB/native, 900sn host,1800sn soak veya RC kabulü değildir.

K-257–260 kaynak commit `54a8d6dc0efb060ae5644b37546da40ad03ee035` öncesi tam faz926/938 geçti, başarısız0/atlanan12; dondurulan97 kaynak+belge aynı kaldı. K-259 minimal `native-listener-late-eof` vakası introduced_by=- ve exact fixed_by bu SHA ile takip provenance dalgasında kaydedilir; gerçek Unix replay ayrı nonempty testtedir, Unix dışı native vaka açıkça ignored kalır. Semantic-change/dogfood-change beyanları K-259/ADR-118 ve gerçek B5/B6 provenance zincirine bağlanır. Bu kaynak/provenance kapanışı finalclean/native900/soak1800/RC veya ürün adoption kapanışı değildir.

## K-265 — Exact kaynak dış RC kanıtı

[ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) sourceS/historyE self-reference doğruluk boşluğunu explicit dış immutable paketle ele alır; kaynak eşdeğerliği/bypass yoktur. İzole25 sentetik protokol+9 kısa ownedprocess test dilimi, tam4ASAN2Miri/rawhash/initialsourcecorpus/erkenHEADpin/streamingdizinbütçesi negatiflerini kapsar. K-265 kaynak commit’i `1367ce1a7d0281d8a7f3d9307021afbc452da15f` ile kayıtlıdır: kaynak öncesi tam faz928/940 geçti, başarısız0/atlanan12; son EOF boşluğu düzeltmesi sonrası25 protokol testi yeniden geçti. Final gerçek cleanS uzunASAN/Miri kampanyası,900/1800/release/ürün adoption kapıları açıktır. Kullanıcı AGENTS değiştirilmez, exactsourceS ve append-only arşivE ayrımı açık tutulur.

## K-267 — Typed credential/native listener bileşimi

[ADR-125](../adr/125-credential-native-listener-kompozisyonu.md) mevcut D3/P25 ve B5/B6 ürün ihtiyacını dar Unix host profilinde birleştirir. Credential okumadan all-or-none FD/rol/socket/port/argv doğrulaması, native child tarafından devralınmayan ayrı startup FIFO ile PID/generation/binary kimliği ve varsayılan noinherit korunur. İki normal Cargo vakası model/subprocess5 ile gerçek native crypto/overlap/metrics/admission/cleanup5 kampanyalarını ayırır; alt-senaryolar eşsiz toplam diye sayılmaz. İzole dirty d53 kısa aday kanıtı final temiz kaynak kabulü değildir. P25 bütünü, Windows/systemd/file-native sır aktarımı, canlı benimseme ve 900/1800/RC kapıları açıktır. GB-083 bilinçli capability sınırını kaydeder; yeni grammar/compiler/public Rust API eklenmez.

## K-268–K-270 — Sonlu timer, başlangıç projeleri ve yerel araçlar

K-268/ADR-126/GB-084 sonlu timer37 hazırlığı; K-269/ADR-127/GB-085 kopyalanabilir site/panel2 mevcut CLI/HTTP pilotu; K-270/ADR-128/GB-086 yerel import/proje launcher14 ve korunmuş selector25. Yeni üç normal Cargo vakası gerçek alt-senaryolarıyla ayrı sayılır. Native Linux/systemd/SQL timer, gerçek kullanıcı/live ürün, production publisher/platform ve final temiz kaynak kampanyaları açık; P09/P23/P07 kısmi kalır. Yeni compiler/src/grammar/facade/dependency veya spec normatif madde yoktur; spec214 ve önceki source54/c86 maintenance/provenance, K267 kayıtları korunur.

[Timer](../docs/sonlu-dispatcher-timer.md), [başlangıç](../sablonlar/README.md), [yerel araç](../docs/derleyici-yerel.md).

## K-271–K-274 — dar ürünleşme dilimleri

- **K-271/P22, ADR-129/GB-087:** mevcut native CLI/HTTP ve fresh PG fixture kiti;
  normal hazırlık20, ayrı explicit ignored actual4. Public injection/coverage/P08 açık.
- **K-272/P21, ADR-130/GB-088:** sabit typed tam TR/EN liste–detay golden9HTTP/5Zee;
  eski7HTTP/4Zee korunur. Genel layout/i18n/gerçek ürün kabulü açık.
- **K-273/P20, ADR-131/GB-089:** yalnız yeni owned scaffold modül metadata/route,
  journal, EX/SH ve offline marker sınırı; actual23. SQL archive bytes yürütülmez;
  DB lifecycle/CRUD/extensionpoint/ürün benimsenmesi açık.
- **K-274/P13, ADR-132/GB-090:** opt-in TTL, finite DB watch ve mevcut config
  atomic replace/HUP; normal models16/native5, dedicated PG15 eski13dahil.
  Continuousservice/systemd900s/platform ve final1800/RC açık.

Bu dört dar uygulama ve kısa dış kanıt ortak kaynakta bağlandı; root Cargo,
üretilecek raporlar ve serial frozen fullphase toplu commit öncesi kapılardır.
Bağlayıcı backlog sırası, önceki exact source/provenance ve geniş P-* açık işleri
bu kayıttan dolayı tamamlanmış sayılmaz.

## K-275 — P11/B3 sabit host PDF backend

K-275/ADR-133/GB-091 sabit owned PDF host profili: mevcut Zee JSON örneği, exact ReportLab4.4.9/pypdf6.10.0/Pillow12.3.0, stdlib8 normal ve hostbackend8 explicitignored ayrımı. Sabit kaynak/font/notice, bounded job/output ve nofollow roller korunur. Finalclean S native emitter+backend8 ortak kohortu ayrı zorunludur; tarihsel dirty kanıt temiz S sayılmaz. P11/B3 Zee içinden invocation/resmi signedplugin, ürün/adoption/P08/platform ve proje lisansı açıktır; full900/1800/RC/soak/kurulum kabulü ileri sürülmez. [Rehber](pdf-katalog-host.md).

### K-276–278: Linux taşıyıcı hazırlığı, native dış etki ve editör şablonu

K-276/[ADR-134](../adr/134-linux-ozel-paket-tasiyicisi.md) özel inert Linux taşıyıcı hazırlığıdır: normal wrapper
12 preflight +9 carrier model/negatifi yürütür. ELF header doğrulaması Linux
ABI/çalıştırma kanıtı değildir. İki temiz klon kanonik teslimi, final kaynak S
üzerinde gerçek .deb build/install/remove/user-prefix activation/container
kabulü ve yayıncı/lisans/imza/apt repository ayrı açıktır. Namespace/image
manifest önkoşulu tamamlanmış Zee container kabulüne dönüştürülmez.

K-277/[ADR-135](../adr/135-sabit-native-dis-etki-tuketicisi.md), mevcut SQL-only dispatcher'dan ayrı fixed owned
loopback native SQL→MIME SMTP→ack profilidir. Effect-start latch bilinen committed
olmadan SMTP başlatılmaz; owner/token/generation/lease korunur. Yalnız kanıtlı
pre-effect SQL reddi, sıfır send invocation ile toplam3/1–2sn backoff yapabilir.
C029/DATA/ackCOMMIT belirsizliği guard+exit3/manual incelemedir; SMTP otomatik
replay/exactly-once sözü yoktur. Bilinen completion sonrası görünür guard unlink
fakat final fsync hatası ayrı exit4'tür; olmayan guard yeni admission'ı engelliyor
denmez. Normal hazırlık8 ve explicit ignored native11 ayrı kapılardır. Kaynak
harness yalnız dört pinli fixture dosyasını kopyalar; ek SQL/.dil/FIFO alınmaz.
Tarihsel dirty aday kanıtı finalclean değildir. Gerçek B1/B2 katalog, sağlayıcı
Gmail/M365, K-275 PDF üretimiyle ürün entegrasyonu ve tam P09/P08 açıktır.

K-278/[ADR-136](../adr/136-jetbrains-yerel-lsp-sablonu.md) mevcut K-270 launcher'ını kullanan POSIX LSP4IJ veri
şablonudur; TextMate mevcut VS Code bundle'ından gelir. Npm bağımlılığı olmayan
elle yazılmış VS Code istemcisi için owned `dillsp` mutlak yolu açıkça seçilir;
IDE macro/tokenizer/kurulum/etkileşim/Windows kabulü henüz açık kalır. Şablon
installer/download/yeni grammar/capability/cache veya gerçek IDE kabulü eklemez.
[PDF/SMTP'den ayrı editör rehberi](../editors/jetbrains/README.md) bu sınırı korur.

### K-279: gerçek önceki küçük sürüm korpusu ve açık göç

[ADR-137](../adr/137-onceki-kucuk-surum-korpusu.md) gerçek v0.7.0 exact
`d08a947713ddc38d2163360c17d07fbffcb1213d` kaynağındaki33 golden girdisini
değişmeyen blob/SHA ile korur.32 directcheck eşliği ve15 saf runtime çıktısı
gerçek eski/yeni CLI'da sınandı; birim örneği K-086 publictype sözleşmesi için
yalnız birimde iki annotation satırıyla göç ister. Ham33 kaynak gizlice
yenilenmez. Normal iki Rust vakası49 modernCLI altkontrol+5 erken bootstrap
reddini yürütür;54 libtest veya gerçek anonim ürün/P08 kanıtı sayılmaz.

Eski CLI config capability JSON sunmadığı için mevcut BuildJSON/selector
reddi korunur; yeni `zee.ayar` için otomatik legacy rollback açılmaz. Native
çalışma altkümesi effect-free'dir; ağ/web/dosya/saat/rastgele/async/hardware
runtime örnekleri çalıştırılmaz. Sabit33 kaynakta provenance olarak duran bu örnekler
compiler bugfix/dogfood veya minOS/platform kabulü değildir.

Linux'ta e76 retained leader cleanup ölçümü komut başına yaklaşık3.001s'dir.
52 sınırlı komutun yaklaşık156s toplam bakım yükü için yalnız test harness
aggregate bütçesi120→240s seçildi; her native çağrı8s, owned cleanup/deadline/
capture, kaynak/output oracles ve production SLA/perf eşikleri değişmedi.
Bağımsız Mac49+5 replay ayrı; gerçek tam Linux ve temiz finalS kabulü ayrıca
gerekir. Tam P04/P05, ürün/kanal/platform/adoption açık kalır. [Rehber](onceki-kucuk-surum-korpusu.md).

K-271–K-279 commit öncesi birleşik kapısı (15 Ekim 2026): tam faz matrisi
**943/959 geçti, 0 başarısız, 16 explicit ignored**; faz süreleri toplamı
429.100 saniyedir. Koşu boyunca 1.477 kaynak/belge/fixture dosyası aynı hash'te
kaldı. Fmt, tüm hedeflerde Clippy, işlev64, spec214, katalog/tazelik,
katman/SCC/public API/uyumluluk/tedarik, gerçek Zee–Rust–Go çıktı eşliği,
sürekli güvenlik, semantic/core-freeze ve kanonik sır taraması geçti.
Üç yeni Rust test sarmalayıcısındaki sabit platform assertion'ı açık Unix
koşullu gövde ve desteklenmeyen platform panic'iyle kanonik biçime taşındı;
Unix vakaları ve üretim compiler davranışı değişmedi. İlk Clippy retleri
ayrı dış kayıtta korunur. Normal fazdaki16 dedicated atlama temiz kaynak
kampanyasında ayrıca yürütülmelidir; bu sonuç final temiz kaynak/native,
900 saniye işletim, 1800 saniye soak, ASan/Miri, paket/kurulum veya gerçek
ürün/platform/IDE/insan kabulü değildir. Yeni compiler/src, grammar, spec
normu, public Rust API veya production bağımlılık değişikliği yoktur.

## 15 Ekim 2026 — temiz S yerel kanıt güncellemesi

K-250–K-279 dar teknik profilleri ve K-265 exactS RC kapısı [15 Ekim S raporu](urunlesme-final-kabul-20261015.md) ile kaydedilir. Temiz S üzerinde dört ASAN hedefi ayrı ayrı1801sn geçti; lexer_parser7.117.460, morfoloji8.265.144, http_istegi11.194.063 ve wasm_abi9.011.299 yürütme kaydedildi. İki seçili Miri grubunda toplam3test(ondalık2,zaman1) geçti. Kanonik export/check ve aynı S güvenlik kapısı510.198758sn exit0 ile geçti; kapının118 Cargo/libtest grubunda943passed/0failed/16ignored vardır. GB082 yalnız bu exactS yerel protokol ve kanıt kapısı için kapalıdır; E kaynakS gibi kabul edilmez. K-276actualLinuxdar kabulü ve finiteSQLtimer, bütün teknik/ürün işlerinin tamamlanması değildir. P08/adoption/human/platform ve IDEcompletion/orderlyshutdown açık; yeni compilerözelliği için mevcut freeze kuralları aynıdır.

[RC sonuç makbuzu](incelemeler/urunlesme-20261014/final-8b49113/rc/FINAL-RESULT.json), [aynı-S kapı makbuzunun türetilmiş temsili](incelemeler/urunlesme-20261014/final-8b49113/rc/POST-GATE-RECEIPT.derived.json), [bağımsız kök incelemesi](incelemeler/urunlesme-20261014/final-8b49113/rc/root-independent-review.json).


### K-280: JetBrains tamamlama ve normal çıkış

15 Ekim 2026 owned IntelliJ IDEA2025.3.1/LSP4IJ0.21.0 POSIX profilinde
mevcut S8b49113 launcher ile gerçek completion isteği7, `sayi 7 ols` →
`sayi 7 olsun` uygulaması ve ardından boş LSP tanısı doğrulandı. Trace ayarı
uygulanırken shutdown5/yanıt/exit ayrıca görüldü. Normal Quit/Confirm Exit
sonrasında original süreç sahibi exit0 ve kapalı/toplanmış grubu kaydetti;
zorunlu sonlandırma gerekmedi. Son Quit protokol konsolu dışa aktarılmadı;
popup görünürlüğü ayrıca kanıtlanmadı. Önceki retler korunur. Dar IDE
etkileşim eksikliği kapalı; Windows/eklenti yayın kanalı/incremental/lint/
20k satır200ms ve tam P19 açık. [ADR-138](../adr/138-jetbrains-tamamlama-ve-duzenli-kapanis.md),
[kabul kaydı](incelemeler/urunlesme-20261014/k280-jetbrains/ACCEPTANCE.json).
Yeni kaynak dalgası bu S kanıtını kendi derleyici kabulü sayamaz.

## K-281–K-294 — 15 Ekim ikinci teknik dalga

**K-283 · 14 Aralık 2026.** Linux üzerinde HTTP hizmetini yeniden
başlatma sınaması, systemd 255'te ana süreç kaybını tetikler. Önceki
cgroup'un boşalması, yeni çalıştırma kimliği, sayaçta tek artış ve
iki işçiden yeniden alınan sağlıklı yanıtlar birlikte aranır.
[Karar](../adr/140-surekli-http-user-service.md).

**K-281, 14 Aralık 2026.** PDF örneğinin makbuz okuması K-448'in
yerel JSON kalıbına taşındı. Ağ izni istemeden başarı, belirsiz durum,
eksik, yanlış türde, yinelenen ve bozuk alanlar standart
`pdf_plugin_testi` içinde sınanır. [İmzalı kabul](pdf-plugin-host.md)
ayrı Python ve sabit kitaplık sürümlerini gerektirir.

Durum: dar yerel S3 teknik kabulü kapandı; C1/P33 araç retleri ve
ürün/insan/platform/kanal sınırları açıktır.
[İş bazında sonuç ve açık kapılar](urunlesme-ikinci-dalga-20261015.md) bağlayıcıdır.
K-284/C5 ve K-287/C2 exact cd5d12f0008620819e6167af5146e83503fd2b38
zee-cekirdek talebinin minimal araç yüzeyleridir; grammar genişletilmez.
K-294 mevcut control-FD correctness düzeltmesi, kaynak SHA + regression
follow-up olmadan kapanamaz. K-288 ve K-293 araç retleri nedeniyle açıktır.

K-294 kaynak/provenance takibi: `382beed1d01440f6f9df28b5ac7a111fbe1f75ee`
exact `fixed_by` ile `native-metric-stdio-alias` minimal regresyonuna
bağlandı. Gerçek owned host ile nonempty native korpus testi dahil dokuz
semantic regresyon testi geçti; compiler/core-freeze beyanları kaydedildi.
Bu paragraf S3 öncesi takip kanıtıdır. GB-110 kapanışı ve actual temiz
RC/Miri/soak/native/JetBrains zinciri [S3 teknik kabulü](urunlesme-s3-kabul-20261015.md) raporundadır.

## K-295/K-296 — S2 kabulünün ardından yeni kaynak gereği

S2 `e35b617095e6a9d00915794d6adee90842238a5f` final kabul değildir.
macOS iki-klon paketi, canonical stdio probe'ları, TR/EN, signed-PDF9, SQL9,
starter14, kapsam, bridge4/19HTTP+negatif6 ve mixed-revision9 kanıtı korunur.
Linux dispatcher0/4 ve fault stale-gate oracle başarısızlığı K-295/K-296 olarak
ayrıldı. İlk worker-loss geçti; her iki başarısız native koşunun cleanup'ı temizdir.
S2 ASan/soak kampanyaları sahipli cancel-file ile erken kapatılmış, outer
handle'lar reaped olarak kaydedilmiştir; 30 dakika/1800 saniye kabulü sayılmaz.
Bu bölüm S3 öncesi aday kaydını korur; iki düzeltmenin actual temiz
ortak/native/RC/Miri/soak ve JetBrains kabulü [S3 teknik kabulü](urunlesme-s3-kabul-20261015.md) raporundadır. Compiler/grammar/tanı/yüzey/API/katman/bağımlılık
değişmedi; C1/P33 araç retleri ve insan/platform/ürün kabulü açık kalır.

## K-295 — daemon unit'in explicit yürütme düzeltmesi

S2 `e35b617095e6a9d00915794d6adee90842238a5f` gerçek Linux koşusunda
daemon ExecStart yalnız --config taşıdığı için check-only kipinde exit0 dönmüş,
hiç SQL tick başlamamıştır (0/4; cleanup_errors boş, owned_units_released true).
Üretilen daemon artık explicit --run, OnCalendar hizmeti yalnız --once taşır.
Doğrudan CLI varsayılan preflight ve render'ın servis başlatmama sınırı değişmez.
Eski unit dosyaları yeniden --render ile üretilmelidir. Exact S2 kaynağına karşı
yeni regresyon kırmızı, düzeltmeyle hazırlık22 yeşildir; S3 gerçek Linux dört vaka kabulü geçti. Host correctness düzeltmesidir; compiler bug/grammar/tanı/API değişmez.

## K-296 — deduplikasyonlu state olayı yerine gerçek liveness oracle

S2 release kabulünde worker-loss vakası geçti; stale-gate vakası aynı ready=false
durumunda yeni state olayı beklediği için kırıldı. Supervisor state'i yalnız
readiness değişince yayımlar; üretim davranışı korunur. Native koşucu iki worker'ın
Build kimliği doğrulanmış HTTP200 liveness'ını doğrudan owned Supervisor probe
ile gözler. Startup reddi, hiç ready=true olayı olmaması, eski gate bayt/mtime
değişmezliği ve bütün owned handle kapanışları birlikte zorunlu kalır. Yalnız
test oracle düzeltilmiştir; native DNS veya production lifecycle genişlemez.
S3 gerçek native iki vaka kabulü geçti.

## S3 — ikinci dalga temiz kaynak kabulü

Kaynak `66e4149e53451111d153f47283c219079a8d1cab` üzerinde ikinci dalganın native senaryoları, macOS/Linux için iki temiz klondan teslim ve sekizer kurulum testi, gerçek JetBrains tamamlama/biçimlendirme/tanı/kapanış akışı, 1.800 saniyelik soak, 1 ve 41 açık belge ölçümü, dört ASan hedefi ve seçili Miri testleri geçti. Kanonik kanıt dışa aktarımı ve denetimi ile aynı kaynakta güvenlik kapısı geçti: tam Cargo koşusunda 989 başarılı, 0 başarısız, 25 varsayılan dışı vaka. Bu 25 vaka ayrıca çalıştırılan kampanyalara eşlendi; alt senaryolar Cargo toplamına eklenmez. GB-110 exact regression/native26/RC zinciriyle kapalıdır.

[S3 teknik kabulü](urunlesme-s3-kabul-20261015.md), sonuçları ve önceki başarısız denemeleri ayrı kaydeder. E commitleri belge ve kanıtları kaydeder. C1/K-288 ve P33/K-293 araç retleri; artımlı HIR/type, gerçek ürün/provenance/adoption, insan/takvim, fiziksel Windows/minOS ve yayın/lisans/destek kapıları açıktır. Bu kayıt tam V1 ya da public signed release kabulü değildir.

## K-297 — ordinary LSP UTF-16 konum düzeltmesi

S3 raporundaki BMP dışı karakter sonrası hover/definition/rename ve tanı
konumu sınırı [ADR-153](../adr/153-lsp-utf16-konum-siniri.md) ile ele alındı.
İç kaynak aralıkları korunur, dönüşüm yalnız LSP sınırındadır. Yeni
olumlu/olumsuz LF/CRLF testleri ve minimal lsp-utf16 regression kipi eklendi;
exact kaynak `5b910fccad8e694fd26fabb58e1cc39adbfd65ea` ve `bmp-disi-konum`
fixed_by kaydıyla dar K-297 kapandı. Son tam faz 996 başarılı, 0 başarısız,
25 varsayılan dışı vaka; [kabul kaydı](lsp-utf16-kabul-20261015.md). Yeni cache,
grammar veya feature yoktur. S3 kanıtı tarihsel kaynağında kalır. İzleyen
[S4 yerel kabulü](urunlesme-s4-kabul-20261015.md) aynı yeni kaynakta ayrı RC/soak/IDE ve stdio
gecikme gözlemini kaydeder; artımlı HIR/type, gerçek ürün/UI/SLA ve tam P19/V1 açıktır.

Dış girdiler [kullanıcı teslim listesinde](urunlesme-kullanici-girdileri.md)
ayrıldı. Beş tam proje hazır değil, fiziksel cihaz yok; bu kapılar bekliyor.

## K-298 — P19 bildirim ömürlü açık metin dizini bakımı

**KAPALI — dar bakım/ölçüm, teslim/kurulum, UTF-16/IDE, ikinci RSS ve RC kabulü geçti.** Son belge kapısının gerçek dış makbuzu toplu commit önkoşuludur; genel P19 kısmi kalır.
Compiler bakım commit'i `bb4ed951ce5e8e9c1c21d2c58f75cd4ef51d6c59`; semantic/core-freeze `maintenance`
beyanlarını taşıyan kabul kaynağı `a57290f7a1c1fad07cda3f266b2a221f09aa6404`.
Bildirim ömürlü gerçek yol/tutarlı ödünç metin dizini yinelenen
kanonikleştirmeyi azaltır; alias çelişkisi, disk/paket/kilit kontrolü ve tanı
sırası korunur. Yeni kalıcı cache veya HIR/type kapasitesi eklenmez. Üç alias,
iki lint kipi ve sonraki bildirimde Unix symlink yenilenmesi iki dar testle
korunur. Kaynak hazırlık fazı 998/0/25 ve clippy geçti; bayat üretilmiş rapor
nedeniyle ilk toplam makbuz failed olarak saklandı, kalan kapılar ve provenance
ayrı geçti. Bu kaynak hazırlık sayısı ile aşağıdaki actual RC sonucu ayrı koşulardır; toplanmaz.

[Actual kabul](urunlesme-k298-kabul-20261016.md) dört stdio kohortunun p95'ini 200 ms altında,
en ağırını 189,885667 ms ölçtü; fresh eski kaynak 204,880125 ms'ye göre
%7,32 düşüş gözlendi. Shared ölçüm hard gate değildir. macOS teslim/kurulum8,
ordinary UTF-16 stdio10 ve küratörlü gerçek IDE işlev kabulü ayrı makbuzludur;
IDE shutdown trace'i yakalanmadı, iki normal Quit/exit0/reap doğrulandı.

[ADR-145](../adr/145-artimli-editor-analizi-ve-lint.md) ve [ölçümler](olcumler.md)
aynı dar kapsamı taşır. Eski S4 RC/soak makbuzları bu kaynağa aktarılmaz.
Aynı temiz SHA'da ikinci RSS koşusu 1801,116786 saniye/360 örnekle geçti: compiler büyümesi %0, LSP +1024 KiB ve yukarı yuvarlanmış %6; birleşik eşik aşılmadı. İlk saat ayrışmalı koşu kendi durumuyla korunur. Aynı kaynak RC2 dört explicit ASan hedefinde 1801’er saniye ve toplam 33.017.247 çalıştırma, Miri2+1, kanonik export/check ve tam RC güvenlik kapısıyla geçti: 131 Cargo grubunda 998 başarılı/0 başarısız/25 atlanan. Kampanya ve son kapı normal exit0/reaped; ek saat denetimi passed/0 sorun. Küçük arşiv 137 dosya/2.101.349 baytla bağlıdır; takip belge commit’i ayrıca gerçek dış son kapı makbuzunu gerektirir.
Gerçek ürün/UI, artımlı HIR/tür, platform ve tam P19; C1/K-288 ve P33/K-293
retleri ayrıca açık kalır.

## K-299 — Kabul koşucularında erken iptal ve kısmi setup temizliği

**dar kaynak/native/arşiv kapsamı kapalı; toplu commit öncesi son belge kapısı gerekli — stdlib PDF9/service10 ayrı; kaynak
`8178920e03fed782a817d1864b8280fcb80812a3`: temiz C2 native2 iki Cargo sahibiyle geçti: signed PDF9 ve service-fault2; alt vakalar Cargo owner sayısına eklenmez; C2 öncesi gate4: 13 adım geçti; tam faz 998/1023 geçti, 0 başarısız, 25 atlanan.** PDF kabul betiği ilk owned komuttan önce handler kurar;
setup/keygen finally kapsamına alınır, fresh held dirfd'deki iki exact sentetik
key temizlenir. Başarısız nested host komutunun grace'i10 saniye olur. Service
prepare handler-before-H.run, kısmi Fixture temizliği ve cleanup sırasında iptal
bayrağının korunması aynı dar işi tamamlar. Üretim host zaten cooperative'dir;
compiler/Supervisor/lifecycle veya native oracle değişmez.

[ADR-141](../adr/141-imzali-pdf-stdio-host.md), [ADR-150](../adr/150-native-worker-fault-ve-kontrollu-resolver.md),
[GB-111 ve actual kabul kaydı](kabul-kosuculari-yasam-dongusu-20261016.md)
aynı kaynak dilimini bağlar. Beş yeni Python iç vaka yeni Cargo owner değildir.
C2 source/tree/BuildJSON/binary/hash/özgün-owner kapanışı ve bağımsız inceleme
kaydının sonucu: Birleşik bağımsız inceleme C2 kaynak/gate4/security2/commit/native2 zincirini doğruladı; küçük public arşiv hashleri doğrulandı; toplu commit öncesi son belge kapısı ayrıca gerekli; GB-111: kapalı; toplu commit öncesi son belge kapısı gerekli.
İlk gate1 996/1023, 2 başarısız, 25 atlanan; gate2 997/1023, 1 başarısız,
25 atlanan geçmişte korunur. K-298 RC/soak/IDE/stdio kanıtı kendi kaynağında
kalır; ürün/FFI/DNS/fault, C1/P33 ve dış kabul açıklarını kapatmaz.

## K-300 — Mixed-revision kabul koşucusunda kök ve iptal doğruluğu

**Dar kaynak/native kabulü KAPALI — GB-112 kapalı; son11 belge kapısı
takip commit'inin önkoşuludur.** Hazırlık13 geçti. C3
`549dbe66a775db17875b47c67948245a6a8fbf60` üzerinde mevcut tek Cargo sahibiyle
dokuz native vaka/dört dalga/160 HTTP200; sıfır 5xx/retry/body mismatch/failure
ve özgün owner exit0/reaped kabulü geçti. C3 öncesi kaynak kapısı13, tam
faz998/0/25, Clippy ve sürekli güvenlik geçti; ilk ADR durum etiketi metadata
başarısızlığı korunur. Rust kökü kanonikleştirildi; ilk çocuk komutundan önce
handler, finally kapsamındaki kısmi setup/host sahipliği ve cleanup iptalinin
başarısız sonuçta korunması tamamlandı.

[ADR-149 revizyonu](../adr/149-mixed-revision-owned-wave.md) ve
[koşucu rehberi](mixed-revision-wave.md) native9/dört dalga/160 istek doğrulama koşullarını
korur. Yeni Python alt vakaları mevcut Cargo sahibindedir; yeni Rust sahibi
veya compiler özelliği yoktur. Tarihsel S3 ve ayrı K-299 C2 sonuçları yeni kabul
sayılmaz. P14 ve genel ürün/platform/SLA kapıları kısmi; C1/P33 kapsamı ayrı kalır.

## K-301 — Worker inflight kesilme testinde giriş ve tam yanıt kanıtı

**TAMAMLANDI — dar test doğruluğu; son 11 belge/güvenlik kapısı kayıt
commit'inin önkoşuludur.** K-300 atomik kapanışından sonra mevcut testte
TCP yazımı/kısa uyku yerine exact handler giriş işareti, tek yanıt parçası
yerine mutlak süre/16 KiB sınırında EOF/reset sonuna kadar yanıt doğrulaması
uygulandı. V3 opt-in fixture normal `web-oturumu`, CSRF GET/çerez/form POST
akışını kullanır; `herkese açık` POST rotası yazımı `eylem girişi kaydet`
üzerinden yapar, CSRF atlanmaz.

İlk GET fixture'ı T045 ile reddedildi; worker1 ve diagnostic-1 başarısızlığı
korunur. V2 diagnostic-2 geçti, worker2 yalnız inflight vakada başarısız oldu
(25 test/1 hata); assertion ayrıntısı yoktur. Eksik CSRF/çerez kaynak/spec
incelemesidir; gözlenmiş HTTP403 veya işaret yokluğu iddiası değildir.
İki başarısız koşu kendi sonucu ile korunur. V3 worker3 tek Cargo sahibi
1/0/0 (78,28 saniye), wrapper doğrulaması 25/0/0 ile geçti; özgün controller
exit0/reap ile kapandı. Ayrı V3 mock karşılaştırması 10 senaryo/20 yöntemdir;
HTTP/CSRF yardımcısı mock'tur, gerçek yardımcı worker3 kabulünde sınandı.

[ADR-106](../adr/106-worker-host-yasam-dongusu.md) ve
[worker rehberi](worker-supervisor.md) kapsamı taşır. Varsayılan fixture AST'si,
25 Python metodu ve tek Cargo sahibi korunur; test eklenmedi/taşınmadı.
Üretim compiler/host/worker değişmez. K-300'ün 998/0/25 tam fazı K-301 kabulü
sayılmaz. Genel P34/native DNS/tam fault/drain/SLA kapıları açık kalır;
bu yerel test düzeltmesi için yeni kullanıcı girdisi gerekmez.

## K-302 — Yerel PG runtime ve mevcut TLS/göç kabulü

**Dar yerel kabul tamamlandı:** temiz `e6322dbc0424a54f777a7b14f65d78712cfced1a` için özel PG16.15
runtime ve mevcut TLS8/göç1 kabulü geçti; 9/25 explicit ignored vaka bu
kaynakta ayrıca yürütüldü. Production ve test sayısı değişmez. P31'in yerel
kanıtı tazelendi; P36'nın kalan vakaları, uzak CI ve gerçek ürün kabulü
ayrı kalır. Son belge/güvenlik kapısı kayıt commit’inin önkoşuludur; sonuç ortak raporun dış makbuzundan izlenir.
[Sonuç ve kaynak](urunlesme-k298-kabul-20261016.md),
[teknik sınır](postgresql-tls-ci.md).

## K-303 — Mevcut PostgreSQL pool sahibinin dar kabulü

**Dar pool kabulü geçti; kayıt commit’i son 11 belge/güvenlik kapısına bağlı.**
Temiz `47812bfe8312d5a5a439931bf49a079a7b0b22db` üzerinde mevcut pool
Cargo sahibi 1/0/0 verdi. Ham 16 metrik anlık görüntüsü dört kira, beşinci
bekleyen, iade/toparlanma ve tek timeout sayacını doğruladı. PG16.15/TLS1.2
kümesi normal SIGINT/exit0/reap ile kapandı; özel geçici kök kaldırıldı.
Test eklenmedi/taşınmadı: mevcut 25 ignored sahibin yalnız biri bu kaynakta
ayrıca yürütüldü. K-302’nin `e6322db` üzerindeki dokuz sahibi bu sayıya
eklenmez; native metrik tüketicisinin sekiz iç vakası ve genel P36 açık
kapsamı korunur. [Kaynak ve makbuz](urunlesme-k298-kabul-20261016.md),
[teknik sınır](postgresql-tls-ci.md).

## K-304 — Owned web kabulünde geç iptal sonucu

**TAMAMLANDI — GB-113 dar kaynak/native kapsamıyla kapalı.** Cleanup/proof
ve son need kontrolünde gözlenen iptal/deadline yanlış passed sonucuna
dönüşmez. Özgün kaynağın ilk altı karşı örneği ve V1 son need iki hatası
korunur; V2 sekiz olumsuz alt vaka ve normal kontrolü iki mock metotta geçti.
Bu mock gerçek OS sinyal/PG/HTTP kabulü değildir.

Tam22 hazırlık ve kaynak öncesi15 kapı: tam faz 998/1023 geçti, 0 başarısız, 25 atlanan; Clippy ve sürekli güvenlik dahil 15 adım 1030,946 sn.
Temiz `abdc5cf36b4d55021df5edad08cee3a7ad953ebd` üzerinde direct native4 ayrıca geçti:
tek Cargo sahibi 1 başarılı/0 başarısız/0 atlanan, dört vaka, 19 HTTP ve 6 SQL gözlemi; iki ayrı PG kümesi Özgün dış controller exit0/reaped, 22,077 sn. Dört vakada worker/PG grupları ve son command grupları boş; üç dış komut exit0/reaped. Özel PG dizini kaldırılması veya çocuk başına normal PG çıkışı bağımsız gözlem olarak ileri sürülmez.
Son 11 belge/güvenlik kapısı kayıt commit önkoşuludur; gerçek sonuç E/k304-final-gates-1/PROOF.json ve k304-final-gates-controller-1.json ile izlenir.

Mevcut Cargo sahipleri korunur. Ayrı `dene`/source-coverage sahibi
çalıştırılmış sayılmaz; P22/P36 ve ürün/platform kapsamı kısmi kalır.
[Kit sınırı](owned-web-test-kiti.md), [karar](../adr/129-owned-native-web-test-kiti.md),
[exact makbuzlar](urunlesme-k298-kabul-20261016.md).


## K-305 — Bridge admission negatiflerinde iptal sahipliği

**TAMAMLANDI — GB-114 dar kaynak/bridge kabulüyle kapalı.** Negatif harness'in
ilk child öncesi flag-only SIGTERM/INT handlerı, original Popen/WNOWAIT cleanup'ı
ve gözlenen iptal/terminal süre sınırının final proof/çıkışta korunması
sağlandı. Selector init tek başına kanıtlı kaçak değildir; production
Rust/kit/Supervisor davranışı değişmedi.

Hazırlık kaydı: Kontrollü hazırlıkta 15 Python metodu ve 27 senaryo geçti; eski sürümde 17 yapısal eksik, iki cleanup hatasında eksik makbuz ve bir terminal süre aşımında yanlış passed ayrıldı. Özgün dış owner eski exit1 ve yeni exit0 ile reaped; gerçek çocuk, OS sinyal teslimi, PG veya ağ kabulü değildir. `K305-PREPARATION.json`
SHA-256: `e445af8d0a82448488bd72d47e1360bba990751db0354f91061a93603c4918b1`.

Mevcut normal CLI sahibi Unix hazırlığını taşır; iki Rust sahibi korunur.
Tam kaynak/faz/Clippy/güvenlik: 15/15 geçti; faz 998/1023 başarılı, 0 başarısız ve 25 ignored; faz komutu 839,411 sn, toplam 1045,134 sn; Clippy ve sürekli güvenlik geçti, 194 kaynak pini korundu, özgün dış owner exit0/reaped.
Temiz `40788a3d0a9f0d43083130bb0f062871861787db` (tree `9c1ea8dffa61d91f5946eff32a9c4cf1c124759e`) üzerinde mevcut bridge
Cargo1, unit kaynak kapsamı (ürün paydası14), native4 ve admission6 geçti:
Beş kaynak kapsamı raporu ham edge kayıtlarından yeniden hesaplandı: unit ürün 4/14; site_snapshot 0/12, panel_session_csrf 8/16, db_committed_and_request_rollback 3/6 ve db_fresh_case_isolation 0/6. Her raporda test paydası0 uygulanamaz; complete=true rapor bütünlüğüdür, yüzde100 kapsam değildir ve farklı raporların paydaları toplanmaz. Mevcut tek Cargo sahibi 1 başarılı/0 başarısız/0 ignored (4,63 sn); dört native senaryo, 19 HTTP isteği, altı SQL gözlemi ve iki ayrı fresh PG kümesi doğrulandı; native sürücü 20,169 sn, dış owner 21,076 sn.
Altı gerçek CLI admission negatifi geçti; installed=true, cancelled=false ve owned_groups_closed=true. Handler restoration ayrı kontrollü hazırlık kanıtıdır; gerçek OS iptal teslimi gözlemi ileri sürülmez. Özgün Popen/WNOWAIT süreç sahipliği ve boş worker/PG/komut grubu makbuzları doğrulandı; dış owner exit0/reaped. Her PG child için bağımsız normal SIGINT/exit veya private runtime dizini kaldırma gözlemi ileri sürülmez; 205 kaynak ve 17 runtime pini korundu
Bağımsız inceleme yedi özgün makbuzu, ham günlükleri, 12 public dosyayı ve beş kapsam raporunu doğruladı; E/k305-final-audits-1/INDEPENDENT-REVIEW.json SHA256=421facd52cc777ae0d34a480a3e971b2df6a6c63789eba64b05bcfb40d622d6e

Son 11 belge/güvenlik kapısı kayıt commit önkoşuludur; gerçek sonuç E/k305-final-gates-1/PROOF.json ve E/k305-final-gates-controller-1.json ile izlenir. Bu metin kapı sonucu yerine geçmez.
Hazırlık alt vakaları Cargo toplamına katılmaz; S3/C8 ve RC/soak/IDE sonuçları
aktarılmaz. Unit/worker kapsamları birleştirilmez. P22/P36 ve ürün/platform
kısmi kalır; C1/P33 reddi korunur.
[Rehber](dene-native-web-koprusu.md), [karar](../adr/144-dene-native-web-test-koprusu.md),
[ortak rapor](urunlesme-k298-kabul-20261016.md).

## K-306 — Linux kabul koşucusu; dar kapsamda kapalı

Kaynak doğrulaması, ikinci denemenin geçen 12 komutu ile yalnız EOF boşluk düzeltmesinden sonra yeniden geçen beş komuta dayanır; 15 kapının bütünü yeniden çalışmış gösterilmez. Temiz `7d5e4b0` kaynak commit’i ve exact ağaç kayıtlıdır. Kontrollü hazırlık Campaign16 ve PG18 yöntem/31 senaryoda geçti. Dış sahiplik hazırlığında core17, CLI9 ve runner5 modeli geçti; bu sayılar Cargo/native vaka toplamına eklenmez.

Fresh yeni kaynakta iki mevcut Cargo sahibi üzerinden dispatcher4 ve HTTP7 geçti; 102 komutluk bootstrap48/build18/dispatcher18/HTTP18 zinciri ve özgün owner kapanışı doğrulandı. Yalnız bu exact kaynakta2/25 mevcut ignoredCargo sahibi ve dispatcher4+HTTP7native geçti;tamfaz998/0/25 ayrı;kalan23ignoredCargo-vakasıbuAttempt8kampanyasındaçalışmadı. Native11 iç vaka Cargo toplamına eklenmez; C12 kontrollü modelleri yeni Rust/native toplamına katılmaz. Tarihsel RC/soak/IDE, fiziksel platform ve ürün kabulü bu kaynağa aktarılmaz. Foreground PostgreSQL normal SIGINT/exit0/reaped; iki kabul rolünün sahipli unit/path temizliği, manager running son durumu, guest/host bütün özgün sahiplerin reap sonucu ve VM normal exit0 kapanışı doğrulandı; fallback kullanılmadı, host runtime kaldırıldı. Gerçek source15/clean commit ve attempt8 source/native/owner/raw zinciri bağımsız review ile issues=[] olarak doğrulandı; frozen kabulün exact11 öncül kayıt ve public artifact seti eşleşti. Yeni kaynak tam15 kapısı geçti (1136,782 sn); gerçek tam faz 998/1023 geçti, 0 başarısız, 25 ignored. C12 12 tarihsel + 5 yeniden komut birleşimi bu yeni tam15 sonuçtan ayrıdır. Temiz kaynak commit’i 42ca6817c010e97cb6dd5ff73cb7f7cd970984aa, tree 5585785367353af22dd35b539b50ce4233dbbac2; kaynakgate4 tested overlay ve sourcecommit3/özgün owner makbuzları eşleşti, kaynak341 pini ve production175 sınırı korundu. K-306/GB-115 dar kapanışı yalnız bu exact belge kümesinin son11 kapısı ve tested-overlay temiz kayıt commit’i makbuzlarıyla geçerlidir: E/k306-final-gates-1/PROOF.json, E/k306-final-gates-controller-1.json, E/k306-final-commit-1.json ve E/k306-final-commit-controller-1.json. Bu metin kendi başına kapı veya commit kanıtı değildir.

İlk katalog/tazelik reddi ve ikinci koşunun EOF boşluk reddi makbuzları korunur; kapsam/threshold gevşetilmedi. GB-115 düşük/kapali. Tarihsel S3 ile K-298–K-305 sonuçları kendi kaynaklarında kalır; farklı SHA sonuçları toplanmaz. P09/P13/P36 kısmi, P37 sürekli; ürün/sağlayıcı benimsenmesi, genel exactly-once ve fiziksel platform U2 açık kalır. C1/P33 reddedilmiş kapsamı yeniden denenmez. B-001/B-002 dış girdileri ve core freeze korunur; yeni compiler kapasitesi açılmaz. [ortak kabul raporu](urunlesme-k298-kabul-20261016.md).

## K-307 — SQL kabul harness’i ve foreground sahibi: dar kapsamda kapalı

Fresh exact ikinci kaynakta mevcut tek ignored Cargo sahibi1 başarılı/0 başarısız/0 ignored ve dokuz SQL native vaka geçti; frozen kaynak/native/özgün owner/raw zinciri bağımsız doğrulandı.

Tarihsel ilk sticky dilimde baseline10, ayrı inert13 ve birleşik23 geçti; exact AST fakeTERM/fakecluster.close karşı örneği tek beklenen failure/exit1/reaped kaldı. Gerçek OS/PG sızıntısı gözlemi değildir. Foreground takip2 standalone23 ve birleşik ordinary24 de kendi özgün owner0/reaped/errors[]/cancelled[] makbuzlarıyla geçti. Birleşik24 önceki23+tek nested foreground23 hazırlık yöntemidir;47, yeni Cargo sahibi veya native vaka toplamı değildir.

**İlk kaynak diliminin gerçek ayrı kanıtı:** Tam15 kaynak kapısı ve tam faz998/0/25 geçti; temiz kaynak `216d7e1a2d3012d8bef7f55030d42d83045b3fff`, tree `002ca4938767884b12b0cb395e94142059eedfbd`. Kaynakgate1/commit1 ve özgün owner makbuzları kendi kaynaklarında korunur; bu ilk kaynak kabulü SQL foreground takip2 native9 veya ikinci kaynak kapısı yerine geçmez.

Beş test-harness kaynağı SQL tüketicisini `OwnedLocalCluster` foreground özgün Popen sahibi ve `SqlPgCampaign` adapter’ına bağlar. Ayrı yapışkan iptal ledger’ı, cleanup sırasında H maskesi/garantili restore, korumalı handler kurulumu, tüm handler restore, ExitStack sonrası passed ve publication iptal/deadline/failure kontrolleri korunur. Cleanup90 kabul600 sınırını uzatmaz. Readiness/data-directory/version pinleri ve özgün probe/PG nesneleri korunur; belirsiz sahip veya private root kimliği değişiminde kök silinmez ve sonradan benimsenmez. Dokuz SQL oracle, pending/unknown no-replay ve DB+FS atomik değil sınırı aynı kalır.

`ZEE_MODULE_SQL_NATIVE_OUT` yalnız internal ignored testin taze mutlak çıktı yolu seçimidir; yokluğunda mevcut0700 geçici dizin varsayılanı korunur. Ürün CLI/API kapasitesi açılmaz.

**Yeni exact ikinci kaynak:** `9df1b4abb52372dce86c92255392032b6fa08574`; tree `e7de0cfc2dce9e9c271979cc963c9629c49263e8`. Yeni exact ikinci kaynak tam15 kapısı geçti (1118.889 sn); gerçek tam faz998/1023 geçti,0 başarısız,25 ignored. İlk216d7 kaynak15 sonucu bu sonuca eklenmez. Temiz ikinci kaynak 9df1b4abb52372dce86c92255392032b6fa08574, tree e7de0cfc2dce9e9c271979cc963c9629c49263e8; sourcegate2 tested17 overlay ve sourcecommit2 özgün owner makbuzları eşleşti; kaynak344/production175 korundu.

**Fresh SQL native kabulü:** Fresh exact ikinci kaynakta mevcut tek ignored Cargo sahibi1 başarılı/0 başarısız/0 ignored ve dokuz SQL native vaka geçti; frozen kaynak/native/özgün owner/raw zinciri bağımsız doğrulandı. SQL/HTTP/DDL/down-up/pending/unknown no-replay oracleları değişmedi. İki genel şema, parametreli CRUD/hostile veri, bağımsız readonly gözlem, HTTP/host kilidi, gerçek down-archive-up, kalıcı pending/reconcile ve collision rollback dokuz mevcut vakada doğrulandı; DB+FS atomikliği iddiası yok. Gerçek Rust sürüm günlüğü macOS aarch64-apple-darwin/rustc1.93.1; aynı foreground PG16.15 profili doğrulandı. Aynı kaynak release ikili/typed build JSON ve explicit Cargo/Rust/Python/git4 tool pini, public PG/runtime17 pini başlangıç/son denetiminde korundu. Foreground PostgreSQL aynı özgün Popen nesnesiyle normal SIGINT/observed_exit=exit=0/reaped; readiness kimliği ve tüm özgün probe sahipleri kapandı, fallback yok, private kök kaldırıldı. Native sürücü 60.761 sn, harness 3.672 sn; özgün dış owner0/reaped/errors[]/cancelled[]. Root native audit ve bağımsız peer issues=[]; frozen exact9 öncül kayıt ve sıralı public artifact seti gerçek hash/baytlarla eşleşti.

Yalnız yeni exact ikinci kaynakta mevcut tek ignored Cargo sahibi/SQL9 dar kabulü sayılabilir; diğer24/25 ignored Cargo bu kampanyada çalışmadı. Python kontrollü yöntemler ve farklı SHA’ların sonuçları Rust/native toplamına eklenmez. Diğer dört PG tüketicisi açık; SQL dar diliminin kabulü tüm beş PG sahibinin kapanışı değildir. P20 kısmi ve39 plan statüsü korunur; ürün/adoption/platform ve C1/K288/P33/K293 retleri açık kalır. RC/soak/IDE/diğer fiziksel platform/ürün sonuçları bu kaynağa aktarılmaz.

Bilinçli etki incelemesi: production Rust175/bağımlılık/katman, grammar/API/ABI, normatif spec/RFC, kullanıcı tanısı/katalog kodu, sabit performans iş yükü veya compiler/LSP kalıcı durum değişmez.

**Kapanışın koşulu:** K307/GB116 dar kapanışı yalnız exact belge overlay son11 kapısı ve sonraki tested-overlay temiz kayıt commit’i ile iki özgün owner makbuzuna bağlıdır; bu metin kendi başına kapı/commit kanıtı değildir. Dar kapanış yalnız bu exact belge overlay’inin son11 kapısı ve o test edilmiş overlay’i kaydeden sonraki temiz commit/özgün owner makbuzlarıyla geçerlidir. Bu metin kendi commit SHA’sını üretmez veya kendi başına kapı/commit kanıtı sayılmaz.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-gates-2/PROOF.json` | `374b2c08411e4a56950b03c8f927d3c8002743920bfb0862aa1776de84af5a86` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-gates-controller-2.json` | `9656b67c69241742721c657f2a1ed0c92d0ba7604057b896245293b97e4f4251` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-commit-2.json` | `877b4ba036b9d35a4f0275b2709925e4a6841682e2bd7c6c67087835435eb226` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-commit-controller-2.json` | `e647bf72ae26de16717a6b8aa5d1c71ff56e4282c3aa8c4da11d19c3c5364584` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-native-sql9-1/PROOF.json` | `b62fd8cf03bfd4d14fb0453e06ef1a1f0c83abddbf94464928acb0b34b13b98b` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-native-sql9-controller-1.json` | `4496e9ea5bf4812782d756f7f5ce80c86944c7c44a84b97f08879a0e7a62c012` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-native-sql9-1/native/proof.json` | `3dac8e6964993a3b4dcbe8ef36e6aae8ad3832be2e7424b735a143898abece32` |
| root_native_audit | `/private/tmp/zee-k300/K307-NATIVE-ROOT-AUDIT-1.json` | `de1632e288fa29940c29ad3e9bd785ad9013abf44f511448dd5aa31605a263cd` |
| native_peer_review | `/private/tmp/zee-k300/K307-NATIVE-PEER-REVIEW-1.json` | `1020a23986c7a998acedaf99d0efa6289bc0a395b8fa7ce81e00f019ff5ff961` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-frozen-acceptance-1.json` | `e542370e8d951ec0921e268412aeee459eca371645d4d69bca4ed9819293fb1a` |
| source_pins | `/private/tmp/zee-k300/k307-source-followup-pins.json` | `42cab50fc8be5935dc2ac71c115b7e7ef8a011dc5f67887543a6881ca6c97aad` |
| template_record_application_ready_documents | `/private/tmp/zee-k300/K307-FOREGROUND-FOLLOWUP-DOCS-APPLICATION-READY-1.json` | `ba40001b8cd92e20a2026c980b080fc74d0a995c12187148263a1720b4a65b55` |
| template_record_application17 | `/private/tmp/zee-k300/K307-FOREGROUND-FOLLOWUP-APPLICATION-1.json` | `8cee65e19ae75e8057755690ed9b58178818fc7e52381c51378de1c93c1abcde` |
| template_record_application_independent | `/private/tmp/zee-k300/K307-FOREGROUND-FOLLOWUP-APPLICATION-INDEPENDENT-REVIEW-1.json` | `8c353ca282c03e5c1af32d0718d8b685390a0d5a70139901fd11c70934370628` |
| template_record_source1_commit_root_audit | `/private/tmp/zee-k300/K307-SOURCE-COMMIT-ROOT-AUDIT-1.json` | `f8397d4f59a1c72f1d963b0bd3b7d1e0cf4f1e6eb7ac0e8f0df73ceac38971fb` |
| template_record_source1_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-commit-1.json` | `7cd3434d0de144d09249128262025ad082a0c3d46228b175fc64c0ba597a5b86` |
| template_record_source1_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-gates-1/PROOF.json` | `1db8c354449b0d96fa0209afd3b8761f00b142c31b6f082b6c86e1ec73d266a1` |
| template_record_first_source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-commit-controller-1.json` | `6536aa77e7b1f65a2a817de4ef61761c270f5149b6ff3b9c3a0ef4de298205c9` |
| template_record_first_source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k307-source-gates-controller-1.json` | `20e9306f6251a5a938a2990002877ee12f0bf8b20024e84087f06b5bdc4a35a6` |

**Kalan yerel işler:** Backlog bağımlılık sırasındaki diğer dört PG tüketicisinin özgün foreground sahiplik/iptal kabulü ve ayrı açık teknik işler sürer; genel P20, ürün/adoption, fiziksel platform ve dış girdiler açık kalır.

## K-311 — effect harness lifecycle: dar kapsamda kapalı

K-311 / GB-120 dar kapsamda kapalı: effect native kabul harness’inin kalan özgün kaynak cleanup denemeleri, ilk hata kimliği, yapışkan iptal/publication ve plaintext PG sahipliği dar dilimi. Exact kaynak ea535fad3dbd4beb2dd7cd7e3b217c041686e89b tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/effect11/60need frozen kabulü; özgün plaintext PG/readiness/retained cleanup kanıtlandı, tüm inner host0 iddiası yok.

Child-free1 expectedFAIL, eski baseline8, ayrı lifecycle27/PG18, aynı yöntemleri içeren selected45 ve eski8+tek wrapper ordinary9 kendi kontrollü kayıtlarında korunur; nested sayılar Cargo/native toplamı değildir. Native11/60need/source14/plaintext loopback196608/no-replay korunur; bu teknik kabul ürün/provider exactly-once sözü değildir.

Bu dar effect kapanışı gerçekten tamamlanınca beş-harness PG takip kuyruğunda açık tüketici kalmaz; genelP09 ve39 plan statüsü, ürün/sağlayıcı/insan/fiziksel platform/dış girdiler değişmez. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her kabul kendi exact başarılı deneme kayıtlarıyla izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belge kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. Ayrıntılar [ADR-135](../adr/135-sabit-native-dis-etki-tuketicisi.md) ve [ortak raporda](urunlesme-k298-kabul-20261016.md).

## K-310 — metrics harness cleanup ve özgün PG/FD sahibi: dar kapsamda kapalı

K-310 / GB-119 dar kapsamda kapalı: Metrics native kabul harness cleanup/ilk hata, yapışkan iptal/publication ve özgün PG/worker/FD sahipliği dar dilimi. Exact kaynak 1130569460203049374e16146a955e208da9dd16 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta metrics8/29 require ve iki ayrı ignored Cargo sahibi frozen kabulü; özgün PG/readiness/FD/cleanup ve beş direct worker/two alias2 doğrulandı. Baseline15, child-free tek beklenen failure ve kontrollü standalone52/combined16 ayrı kapsamda korunur. Yalnız bu dar metrics kabulü gerçekten tamamlandığında effect tek açık PG tüketicisi kalır; genelP13 kısmi ve39plan statüsü mevcut değerlerindedir.

**Gerçek kaynak kabulü:** Exact kaynak 1130569460203049374e16146a955e208da9dd16, tree 98898300e2a5e1ecf8c77c88171dd12c3b69a2e0; tam15 kaynak kapısı 1220.731sn ve temiz tested-source commit/özgün owners doğrulandı. Aynı kaynak koşusunun tam faz998/1023 sonucu0 başarısız/25ignored ve22faz olarak frozen validator ile doğrulandı. K310 source4+OPENdocs11 atomik uygulama zinciriyle bağlıdır. Baseline15, standalone52(genericPG18+metrics34), ordinary16(eski15+tek52wrapper) ve native-driver pure28 ayrı kontrollü hazırlıklardır; Cargo/native toplamına eklenmez. Proposal1→2 yalnız Rust biçim değişikliğidir; Python model baytları değişmedi. Tarihsel ilk kaynak15 koşusu ilk12 komutu geçti; faz998/1023,0 başarısız/25ignored ayrı kayıttadır.13.diff-check native harness line540 dört trailing space nedeniyle exit2 verdi;14.secret-scan/15.security-continuous çalışmadı, özgün dış owner exit1/reaped oldu. Bu başarısız koşu kaynak kabulü değildir. Proposal2→3 yalnız bu dört whitespace baytını kaldırdı; native harness fullAST aynı, diğer iki Python/Rust/production175/shared helper değişmedi. P3 controlled modelleri ve başarılı yeni kaynak15/cleancommit yalnız kendi actual makbuzlarıyla değerlendirilir; önceki başarısız deneme kabul diye taşınmaz. İkinci kaynak15 denemesi ilk13 komutu geçti; phase22/998/1023/0failed/25ignored,clippy ve diff-check0 tarihsel ayrı sonuçlardır.14.secret-scan1 nedeniyle koşu başarısızdı,15.security-continuous çalışmadı; özgün dış owner1/reaped oldu. Public16 dosyalık redakte teşhisteki tek generic-api-key816 literal gerçek scripts/native-metrics.py public SHA256 kimliğiyle eşti, credential değildi. Proposal3→4 yalnız preflight named METRICS_SOURCE_SHA globali ve aynı selected hash verifier referansıdır; literalpublichash, native b5fd, diğer kaynaklar/production175/H/PG6e5 değişmez. P4 standalone52/.395sn ve combined16/.441sn özgün owner0/reaped kontrollü sonuçları actualpeer3 kayıtlarıyla ayrıdır, Cargo/native toplamı değildir. Erken default8.30.1/emptyignore taraması16proposed publicdosyada0bulgu verdi; taranan report öncekiNULLDRAFTnote idi, FILLEDnote/fullR/source15 kabulü değildir. Başarılı freshsource3 yalnız kendi tam15/cleancommit/owner makbuzlarıyla değerlendirilir; başarısız source1/source2 kabul diye taşınmaz.

**Gerçek metrics8 ve distinct nested libpool kabulü:** Yalnız bu exact kaynakta canonical ignored metrics Cargo sahibi ve onun çağırdığı mevcut exact ignored release lib pool Cargo sahibi geçti: iki ayrı Cargo sahibi, sekiz metrics gözlemi/29 require; native sürücü 159.862sn. Kaynak350/production175, consumed15+iki unchanged shared helper, iç11 sahipli komut/20 açık safe log ve public raw envanter frozen/root/peer ile bağlandı. Nested release pool120s ve TLSv1.2/local-loopback trust/sslmode=require+CA profili korundu. Aynı kaynak envanterindeki25ignored içinden bu iki sahibi çalıştı; kalan23 bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback ve özgün readiness probe kapanışı doğrulandı. Beş doğrudan worker özgün owner ile reaped; alias ve stderr-alias için beklenen exit2 doğrulandı, tüm worker/host için normal0 sonucu türetilmedi. FD/component kapanışı, private root kaldırılması, sticky cancellation ve ayrı tek-seferlik cleanup90 sınırı doğrulandı; toplam600 ve nested120 sınırları genişletilmedi. Private credential/CA/key/DSN/PHC/env/argv bytes veya hash’leri public kanıt değildir. Metrics mevcut public kapsamı beş direct native worker içerir; bunların ikisi alias beklenen ret yoludur; alias retleri dahil bütün worker/host/component için normal0 sonucu varsayılmaz. Özgün owner/reaped/PG/readiness/FD oracleları yalnız gerçek public makbuzlarının kapsamıyla değerlendirilir.

**Tarihsel kontrollü hazırlık:** Gerçek child-free exact finally karşı örneği1test/0.003sn tek beklenen failure/exit1/reaped olarak doğrulandı; static14b25 ve actualpeer8401 kayıtları exacteski8cb/finallyb757 baytlarına bağlıdır. Yalnız owner.close fake olayı görüldü; gerçek OS/FD/PG sızıntısı veya disktePASS gözlenmedi. Mevcut değişmeyen ordinary metrics baseline15 gerçek15test/0.002sn PASS/exit0/reaped/errors[]/cancelled[] verdi. Bu eski baseline kabulüdür; ayrı focused52/combined16 kontrollü yöntemler, kaynak15 veya metrics8/nestedlib native sonucu değildir. Standalone preflight52 yöntemi (korunan genericPG18+metrics34) gerçek0.424sn PASS/exit0/reaped/errors[]/cancelled[] verdi; özgün watcher0.526857375sn, ilk koşu. Bu kontrollü fake-boundary model sonucudur; gerçek PG veya metrics8/nestedlib native kabulü değildir. Birleşik ordinary16 yöntemi (korunan15+tek nested52 preflight wrapper) gerçek0.540sn PASS/exit0/reaped/errors[]/cancelled[] verdi; özgün watcher0.601194875sn, ilk koşu. İçteki52 yeniden toplamlanıp68Cargo/native testi sayılmaz; mevcut Rust ordinary sahibi aynı kalır. Dört kaynak/test dosyası P2 hazırlığında pinlidir: scripts/tests/native-metrics-test.py SHA256=ac4c84f9a2f9948883715f4c96c0bda70f5a02d6194e3bd493e270a66d8159a0 bytes=36531; scripts/tests/native-metrics-model-test.py SHA256=a7233ef5c711fdfb46697a584f663d41473709e311e360ba0c8dc25e99c1d1a3 bytes=5329; scripts/tests/metrics-pg-owner-preflight-test.py SHA256=0db506b67b448b34fcbf990f1fb8c3396e906940e11b65e3f6011abb3183ebcf bytes=52402; compiler/tests/native_metrik_host_testi.rs SHA256=0a8277ceb3908dfd19b50cef7a4140de078adc424c1e33ccd728ce1027f1fc99 bytes=4933. P1 staticpeer e537f73d ve actualmodelpeer 7f418546997cef115a41c75387b4f1957bb432a9c88fd43199029b70e0a56cbc; P2 yalnız Rust biçim delta review dda334664c824bff97336239dee51fb4936bbd91c42927db5090bed3eae1e95c. Kaynak/test/bu OPEN belgeler aynı atomik uygulama dilimidir; bu pinler tek başına kaynak15, temiz commit veya native kabulü değildir. Dört kaynak/test dosyası ve52/16 kontrollü sonuç pinlidir; source pin toplamı yalnız ayrıca doğrulanmış tam manifestten bağlanır, burada tahmin edilmez. Mevcut15 ordinary yöntemi ve mevcut Rust Cargo sahibi korunur; tek yeni nested preflight wrapper ile Rust beklentisi gerçek combined16 sonucuna bağlıdır. Gerçek değişmeyen baseline15/0.002sn PASS/exit0/reaped ayrı kayıttadır; standalone52/combined16 kontrollü kabulü veya native sonucu ile toplanmaz. Python model yöntemleri native vaka veya Cargo sahibi toplamına eklenmez.

Child-free exact eski finally fake owner.close karşı örneği tek beklenen failure/exit1/reaped olarak tarihsel kalır: kalan fake child/FD/PG/proof callback denemeleri atlanmıştı; gerçek OS/FD/PG sızıntısı veya diskte kalmış PASS gözlemi değildi. Değişmeyen ordinary baseline15/.002sn, standalone52=genericPG18+metrics34/.424sn ve combined16=korunan15+tek nested52 wrapper/.540sn ayrı kapsamlarıdır. Bunlar68 Cargo/native test değildir. P2 yalnız Rust biçim değişikliğidir; Python3 P1 ile bitexact, actual model kanıtı aynıdır.

Mevcut metrics8 gözlemi ve29require assertion;200/200/429/404/426/200 response/DB oracleı, actual4lease/5.waiter/timeout/recovery, bounded backpressure/noSIGPIPE, stdout/stderr alias sessiz ret, iki worker rollup ve credential designated metadata kompozisyonu korunur. Metrics TLSv1.2 sunucu/local+loopback-trust HBA/kendi CA ve client sslmode=require profili korunur; job35sn/scopedCOMMIT veya effect plaintext196608 profili taşınmaz. Shared native-pg-owner.py exact6e5f helper değişmez.

Outer mevcut ignored `native_metrik_http_pg_ve_fd_sahipligi` ile nested mevcut ignored `postgresql::havuz::testler::izole_pg_pool_metrikleri_wait_timeout_ve_donus_gercek_sinirlar` aynı actual source üzerinde iki distinct Cargo sahibidir;8gözlem8Cargo testi değildir. Nested release `--lib/--exact/--ignored` seçicisinin120sn bütçesi korunur. Yalnız gerçek aynı-kaynak ignored envanteri25 ve iki sahibin ayrı başarılı sonuçları doğrulandığında2/25 ve kalan23bu kampanyada çalışmadı denebilir; başka kaynak/faz sonuçları toplanmaz. Prebuild/no-run native kabulü değildir.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-3/PROOF.json` | `dc35cc4d5631aade4c08d8c6ca8e7008cabc666cd073a841e5d6e210ecb6ae81` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-controller-3.json` | `7b0062fd897f8429077116d769b7346f5a986c47cb85313a58b762b1a9c6ceff` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-commit-1.json` | `25da4ddfd0ca81e82f1c5fd4c7fd69d96ab19f9e7120b4230b7970b4ca81349d` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-commit-controller-1.json` | `47bb522fa812a9077d6a4c3ea99225b16a1a6ed48c049c18c2c3ef641dd26219` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-1/PROOF.json` | `2021432ed37dac8f01f1a2a5ae9a3e41a7da1ddb623d081c762ed3bb3ef0064b` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-controller-1.json` | `69ab8a04a3993e61faa63a433c9f36683d996dfa111a0b638f33644cc6be09fc` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-1/native/proof.json` | `5a5231335ee084f9ea39bc3a32b91027ed50889ff3574b58a16e9f3402fe8e94` |
| root_native_audit | `/private/tmp/zee-k300/K310-NATIVE-ROOT-AUDIT-1.json` | `8fd5d7e89398830f8f374c20c36763ce9f11d85934e8711c824a23903719fef1` |
| native_peer_review | `/private/tmp/zee-k300/K310-NATIVE-PEER-REVIEW-1.json` | `f6992c6a02820299d5f11c495859f1b186c79d6455b8f6ae8652444f54c13c99` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-frozen-acceptance-1.json` | `2874488d10c7b6777d1261345996eb4e5547bc3da911f8dda65413de24ef1820` |
| source_pins | `/private/tmp/zee-k300/k310-source-pins-v3.json` | `8fd3c5f281eb8e7f347d74040a07a3bc642185816458a43eabe5b31dbb8399ba` |
| closure_template | `/private/tmp/zee-k300/K310-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `99540f4b2aefe94f10e5199c690bc1da0aa646971e6d6b5dcf7bdf7d3892a176` |
| closure_template_review | `/private/tmp/zee-k300/K310-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `f44e16a514962ed3b78563ff895cb16dd79d707a0e8172260931138c1a808bd5` |
| K310-METRICS-PROPOSAL2-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL2-INDEPENDENT-STATIC-REVIEW-1.json` | `dda334664c824bff97336239dee51fb4936bbd91c42927db5090bed3eae1e95c` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-1.json` | `7f418546997cef115a41c75387b4f1957bb432a9c88fd43199029b70e0a56cbc` |
| METRICS-NATIVE-CLEANUP-ACTUAL-COUNTEREXAMPLE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/METRICS-NATIVE-CLEANUP-ACTUAL-COUNTEREXAMPLE-INDEPENDENT-REVIEW-1.json` | `8401a089c646f72b53c6c591f035b6d69bb7225f389552d59ae8ee1556d22ae1` |
| K310-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `57b58279f1a29c35faa431eb8b797227b5b8b075a0b59fc3dd01f0c0d3d79329` |
| K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `a658e5a764a1caf0d2f9c1cb9017f89c23e9d940f1d6753fcd693bf1a4741ffc` |
| K310-METRICS-PROPOSAL3-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL3-INDEPENDENT-STATIC-REVIEW-1.json` | `59e7f4e8570b24c2d42fd05a30baa1c81b0c5319e54a899a9c3a12a0ca1f0399` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-2.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-2.json` | `c9cca289dc45b62ac2e1daed5da9e1d7cf3992346874abb7ce614c868dc6b664` |
| K310-P3-ACTUAL-MODELS-ROOT-REVIEW-1.json | `/private/tmp/zee-k300/K310-P3-ACTUAL-MODELS-ROOT-REVIEW-1.json` | `6f824c817464d9220e85965a8dd552c62c59eeae69202343552d0bcd160935a7` |
| K310-SOURCE15-ATTEMPT1-ROOT-FAILURE-AUDIT-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT1-ROOT-FAILURE-AUDIT-1.json` | `841d1b2eabbe7190eabdb0f58dae1ef05af5fb8e0d4db905edbdaf94f6bcabed` |
| K310-SOURCE15-ATTEMPT1-FAILURE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT1-FAILURE-INDEPENDENT-REVIEW-1.json` | `61e70c39523d33d94a8494b858162ab26015aeae29c1fcc03a3fbbb5cf6f8dab` |
| K310-FORMAT-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json` | `45bfbeb76b117f96216497fc06ed1d38c5e4649b33fb7c8a70fe9e84ba1ae430` |
| K310-FORMAT-FOLLOWUP-APPLICATION-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-APPLICATION-1.json` | `a2c8254541f0dee63b32ecb6b015503a81e2b6f749ff477ad14ab6d1c5e7289d` |
| K310-FORMAT-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `f350605fd3de178679675c2dbfb1fc72f3800628752ee930d9396d463449b214` |
| k310-metrics-proposal-4/PREPARATION.json | `/private/tmp/zee-k300/k310-metrics-proposal-4/PREPARATION.json` | `a6ffdebd90d9f2edc7b8b1a16cedf41425cb2f99fb2a197217d36a8f5d739dec` |
| K310-METRICS-PROPOSAL4-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL4-INDEPENDENT-STATIC-REVIEW-1.json` | `5b9576f7a48e1a1adc20129fba7aa491d6ffb625753bc34e2d6cc6320f86fdbf` |
| K310-MODEL-FIXTURE-PREPARATION-3.json | `/private/tmp/zee-k300/K310-MODEL-FIXTURE-PREPARATION-3.json` | `b625c646bc8bdd429d9d06cc1989a58050a78bb0110fbb598526c11347bef57f` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-3.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-3.json` | `2f8e05bcf0c5fed4441cc9700445fa37894d043e79bdf679bdef6b6d923d7b5f` |
| K310-P4-EARLY-REDACTED-SCAN-1.json | `/private/tmp/zee-k300/K310-P4-EARLY-REDACTED-SCAN-1.json` | `e0a985151ee0891f0f4afb5885d77bfd5ffdbc64cf04d02386e01a104b2efd49` |
| K310-SOURCE-ATTEMPT2-PUBLIC-HASH-FOLLOWUP-DOCUMENT-FILLED-PREPARATION-2.json | `/private/tmp/zee-k300/K310-SOURCE-ATTEMPT2-PUBLIC-HASH-FOLLOWUP-DOCUMENT-FILLED-PREPARATION-2.json` | `2edffa553e26b9f71f8cee30691901b40b473374eef72abd499a9db25ae7d137` |
| K310-PUBLIC-HASH-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json` | `09a117ead29ccd53b4b65bbae0f212800d105bb0e39ee6092abd662e0d916a80` |
| K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-1.json` | `c7040a7157dfe007fa6daef0bbe0d2b4440d8505f3b5b3ce4019407ca70e5a49` |
| K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `64698561b962971d15d9755c00c1bacf8d578096ffe670e3fb89aab20944d044` |
| K310-SOURCE15-ATTEMPT2-ROOT-FAILURE-AUDIT-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT2-ROOT-FAILURE-AUDIT-1.json` | `b2bff5608af534f36b29ca865854f57a56abba2cd98b48b7376872f4a262923e` |
| K310-SOURCE15-ATTEMPT2-FAILURE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT2-FAILURE-INDEPENDENT-REVIEW-1.json` | `5ec4d3f3b78e948ae9e061b3802a646be36bbab711d68fa9c50bed2eaaf067e7` |
| K310-EARLY-SOURCE-PREFLIGHT-ROOT-AUDIT-1.json | `/private/tmp/zee-k300/K310-EARLY-SOURCE-PREFLIGHT-ROOT-AUDIT-1.json` | `83fc9f318014ce0c76ee81ee68fc0c7c57f53890f3255e4a151be95b45e662c1` |
| K310-EARLY-SOURCE-PREFLIGHT-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-EARLY-SOURCE-PREFLIGHT-ACTUAL-INDEPENDENT-REVIEW-1.json` | `7b9f7e7d2925eb3e9fc386f33cf00fbf053e9ff3991e47bb4f173dcb4264e478` |
| k310-public-hash-followup-controller-1.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-public-hash-followup-controller-1.json` | `2c5f28d75d75380707d0ac86e789df080d15331178c919fd5b6578916ffea634` |
| k310-source-attempt2-failed-PROOF.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-2/PROOF.json` | `e20d431d6befffe569e3aeb4b14fae41d585eac425c3add8bd95e720d015f0e3` |
| k310-source-gates-controller-2.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-controller-2.json` | `15c379b19dd921174c9bf6a19f60d4dc7ec92902d71b5941363d052aa3958697` |
| k310-early-source-preflight-1-PROOF.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-early-source-preflight-1/PROOF.json` | `d4d62003530b9bf03464e14d306b5f88b7841e175cea56e1f6e6e644c20b476f` |
| k310-early-source-preflight-controller-1.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-early-source-preflight-controller-1.json` | `b9a4cd385609f7fed41325e096f0a80e18d6b2af03fa4a94486fa63d58815d50` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `a658e5a764a1caf0d2f9c1cb9017f89c23e9d940f1d6753fcd693bf1a4741ffc` |

Bu yalnız dar metrics dilimidir; gerçek kapanıştan sonra effect tek açık PG tüketicisi ve diğer açık teknik işler sürer.39plan statüsü korunur; P09/P13/P20/P23/P36 kısmi/P37sürekli, GB046/109 açık, GB115–118 kendi exact kaynaklarında kapalı geçmişi ve ürün/adoption/provider/fiziksel platform/dış proje/RCsoakIDE/C1K288P33K293 ret sınırları değişmez.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans ve compiler/LSP kalıcı durum değişmez. Ürün komutları/protokol/counter/göç yolu aynı olduğundan docs/native-metrics.md, ADR119/152 ve mevcut kaynak-pinli rehberler bilinçli unchanged tutulur; ADR116 dar harness sınırını taşır. PHC/parola/cookie/request/cert/key/DSN/credential özel baytları veya hash’leri public kayda alınmaz. Yalnız explicit public artifact role envanteri bağlanır; private runtime taranmaz, eski PID/kök/port benimsenmez.

## K-309 — job dispatcher harness cleanup ve özgün PG sahibi: dar kapsamda kapalı

K-309 / GB-118 dar kapsamda kapalı: Job SQL dispatcher native kabul harness cleanup/sticky iptal/publication ve özgün foreground PG sahipliği dar dilimi. Exact kaynak d3d6a9044f1646871954e0933fe1fe43ecd5ac96 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/job11 frozen kabulü; özgün PG/readiness/cleanup ve yalnız ilk vaka iki host0 gözlemi doğrulandı. Baseline2, child-free tek beklenen failure ve kontrollü standalone44/ordinary3 ayrı kapsamda korunur. Diğer metrics/effect iki PG tüketicisi açık; genel P09 kısmi ve39plan statüsü mevcut değerlerindedir.

**Gerçek kaynak kabulü:** Exact kaynak d3d6a9044f1646871954e0933fe1fe43ecd5ac96, tree 1f055acaa194c9eb47c51f25c74f85cf8803b273; tam15 kaynak kapısı 1248.429sn ve temiz tested-source commit/özgün owners doğrulandı. Tam faz998/1023 geçti,0 başarısız,25ignored kendi kaynak koşusudur. K309 source4+OPENdocs11 gerçek atomik uygulama ve bağımsız makbuzlarıyla bağlıdır. Standalone44(genericPG18+job26), ordinary3(oldmask2+tek44wrapper), baseline2 ve native-driver pure15 hazırlığı ayrı kapsamlardır; Cargo/native toplamına eklenmez. İlk combined3 fixture1 eksik üç public import bağımlılığı nedeniyle2maskfailure/exit1/reaped kaldı; fixture2 kopyaları tamamlandı, Proposal3 baytları değişmedi; kaynak/native kusuru olarak gösterilmez.

**Gerçek native11 kabulü:** Yalnız bu exact kaynakta canonical tek ignored Cargo sahibi/mevcut job11 geçti; native sürücü 111.174sn. Kaynak348/production175,11case/32assertion/35s handler ve bağımsız heartbeat, TLSrequire ile scoped plaintextCOMMIT/no-replay ayrımı, fixture20 ve dokuz safe tool/raw kaydı frozen/root/peer ile bağlandı. PHC bahanesiyle gizli/atlanan komut boşluğu kabul edilmez; kalan24 ignored Cargo vakası bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback ve readiness özgün probe kapanışı doğrulandı; private runtime kaldırıldı, özgün dış owner0/reaped/errors[]/cancelled[] ve sahipli cleanup sınırları korundu. Host normal0/reaped/stderr0 makbuzları yalnız ilk vakadaki iki canonical-host-actor gözlemidir; tüm worker/host/component için bağımsız normal0 sonucu değildir. Public host0/reaped/stderr0 makbuzları yalnız ilk vakadaki iki canonical-host-actor gözlemini kapsar; tüm worker/host/component için bağımsız normal0 sonucu iddia edilmez. Diğer özgün sahipler için kapanış/reaped oracleları kendi kapsamındadır.

**Tarihsel kontrollü hazırlık:** Proposal3 dört harness/test kaynağı bağımsız static incelemede doğrulandı: korumalı handler kurulumu/restore, sticky iptal/ilk hata, bağımsız cleanup ve publication, özgün foreground PG/readiness adapter’ı. Mevcut11native vaka/32require assertion/35s heartbeat döngüsü ve TLSrequire/scopedCOMMIT ayrımı korundu. Bu kaynak/test/OPEN belge dilimi aynı atomik uygulama kapsamındadır; tam kaynak veya native kabul sonucu değildir. Gerçek standalone preflight44 (genericPG18+job-specific26) PASS/exit0/reaped, unittest0.331sn; yalnız inert sahiplik/cleanup/iptal/publication modelleridir, gerçek PG/native11 değildir. Değişmeyen mask baseline2/.099sn ayrı tarihsel kabul olarak korunur. Gerçek fixture2 combined ordinary3 PASS/exit0/reaped, unittest0.511sn: eski mask2+tek nested44 wrapper. İlk fixture1 koşusu3test/2maskfailure/exit1/reaped kaldı; root üç public production import bağımlılığını fixture’a ekledi, Proposal3 baytları değişmedi. Bu eksik fixture hazırlığı kaynak/native kusuru veya OS/PG sızıntısı değildir.44/3 sayıları toplanıp Cargo/native vaka yapılmaz. Exact Proposal3 `/private/tmp/zee-k300/k309-job-proposal-3/PREPARATION.json` SHA256 `2096a3744a2989830b6833748b7382dfd9f290a77fcd793f0139a2df250e6cbe`; static peer `29eed668c09d318f258d78a167df9525c6cc50a9af41161465ac475d91ee3070`; actual controlled peer `22ee3e73afa325c3aa2b5caacad725ac32d5f859ef42b6cf0c70029296268559`; fixture2 `a7c866f4914d02db9b17b4b118a66bee6e9d78c48ac4b16844c84c3b33b8e309`. Dört source pini: `scripts/tests/job-dispatcher-native-test.py`=`ef6a3ab8f990c3148a09d3234fe8b8075b9fd12083742059139df2599be5f49d`, `scripts/tests/job-dispatcher-mask-test.py`=`92357774ae9a09d55a366d844a33711564df5a924c237bdb9051135529a4b21a`, `scripts/tests/job-pg-owner-preflight-test.py`=`158af9ca7f2a97d4499c36c3af5ed5befc73380195da98bdf30d1a76b80d630f`, `compiler/tests/job_dispatcher_testi.rs`=`bda79d9307573127ee62eff6931b5dad363bbf4f2b6c3c73052d00c5f8d5a3d1`. Baseline/odaklı saf modeller/ordinary wrapper/native11 ayrı kanıt kapsamlarıdır; Python yöntemleri Cargo veya native vaka toplamına eklenmez.

Child-free exact AST fake probe.close karşı örneği tek beklenen failure/exit1/reaped olarak tarihsel kalır: cluster.close ve proof.write callback denemeleri atlanmıştı; gerçek OS/PG sızıntısı veya diskte kalmış PASS gözlemi değildi. Baseline mask2 ayrı kabul olarak korunur.

Mevcut11 case kimliği/32require/35s sabit handler, en az6bağımsız heartbeat ve eski30s süresinin aşılması korunur. CLI TLSrequire/ownedCA sınırı ile yalnız owned loopback host-component COMMIT fault fixture’ındaki plaintext profil ayrıdır; unknown COMMIT/sinyal/timeout replay/fail yazımı üretmez. Fixture20 ve privacy-safe public tool kaydı sırası/tam envanter kontrolü ayrı exact source/native sözleşmesine bağlıdır; PHC gizliliği gerekçesiyle gizli/atlanan komut boşluğu veya ham credential verisi kabul edilmez.

Yalnız bu exact kaynakta mevcut tek ignored Cargo sahibi/job11 sonucu kullanılabilir; kalan24 ignored Cargo vakası bu kampanyada çalışmış sayılmaz. K306 dispatcher4/HTTP7, K307 SQL9, K308 starter14 ve tarihsel job11 sonuçları kendi kaynaklarında kalır.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-gates-1/PROOF.json` | `0391ffe6ed48eb5cfa4bb87cb4eb3520a4cdb0b4fdb40bfc43cdeacf95a71d3f` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-gates-controller-1.json` | `2b719cbf8871dd4adbaf6f68256718b985843334b7368ea6ee277b8159aeeec6` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-commit-1.json` | `d6a0fc6a1dbf6011901434eedc7f375e470bf5ecb5033f5222f2cd558f39d8b9` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-commit-controller-1.json` | `9b85a6a205d8aa03d5b566b0f787fdb5365dda87bd9f42819a5c0b626e932614` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-1/PROOF.json` | `c1a13da0dee5cdd49b1924ae5f85d47fca56c59bed26eac5a884b68e53a01e44` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-controller-1.json` | `39b250307822f60c7a22a030862201e541fc3fec9ec3e66e45e861fbdf00cc4f` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-1/native/proof.json` | `4892c0280317d206eac97ad2abe1491ecaa05cdd2bfc8875fe2bffcecaf387a0` |
| root_native_audit | `/private/tmp/zee-k300/K309-NATIVE-ROOT-AUDIT-1.json` | `4cfeb107b94d7cc62b877c74cffd622f13624d67795dda45bae4db95e112efe5` |
| native_peer_review | `/private/tmp/zee-k300/K309-NATIVE-PEER-REVIEW-1.json` | `f03d38cccc6bdb4e3b6446ef7818a03c484bc6ad9045a77da0d7f90a9b5b2dd1` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-frozen-acceptance-1.json` | `957b1bc09c54be91331d5eab10233f3fd3b410564e17a293cc3d4ab268a46714` |
| source_pins | `/private/tmp/zee-k300/k309-source-pins.json` | `e772138605af3354e93791740260897bad62a8d0ce13c7790101f2674eaf5f0c` |
| closure_template | `/private/tmp/zee-k300/K309-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `534d93dc60ae2739b4746ff1a08a3c7c800f9d32c8056438890ea1f8367dbe43` |
| closure_template_review | `/private/tmp/zee-k300/K309-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `72feb8424e1a7dac1a316585264da93cf8cb15f93fe424e2e0291b94b3fe34c2` |
| K309-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K309-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `eea7ebd5b15cee1dea16846f2ffacc5a7220e5d56a3bd817c75e18a29e670653` |
| K309-JOB-PROPOSAL3-ACTUAL-MODELS-INDEPENDENT-REVIEW-2.json | `/private/tmp/zee-k300/K309-JOB-PROPOSAL3-ACTUAL-MODELS-INDEPENDENT-REVIEW-2.json` | `22ee3e73afa325c3aa2b5caacad725ac32d5f859ef42b6cf0c70029296268559` |
| K309-NATIVE-JOB11-DRIVER-INDEPENDENT-STATIC-REVIEW-3.json | `/private/tmp/zee-k300/K309-NATIVE-JOB11-DRIVER-INDEPENDENT-STATIC-REVIEW-3.json` | `7af1483c3d4a857c4d021d791f8ab6c50bfb867edc0fb4776e307a32ae7fd985` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K309-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `9a9f30bd151ae85feafb77688d656a56ed6cc656fd992c06018a6554f1926dcf` |

Bu yalnız job diliminin dar kapanışıdır; metrics/effect iki PG tüketicisi açık kalır.39plan statüsü korunur; P09/P13/P20/P23/P36 kısmi/P37sürekli ve ürün/adoption/provider/fiziksel platform/dış proje/RCsoakIDE/C1K288P33K293 ret sınırları değişmez.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans ve compiler/LSP kalıcı durum değişmez. Ürün komutları/göç yolu değişmediğinden `docs/job-dispatcher.md`, ADR-114/126/139 ve mevcut kaynak-pinli rehberler bilinçli unchanged tutulur; ADR-117 dar harness güvenlik sınırını ve mevcut SQL-only pilot durumunu taşır. PHC/parola/cookie/request/cert/key/DSN/credential özel baytları veya hash’leri public kayda alınmaz; private runtime veya eski PID/kök aranmaz ve benimsenmez.

## K-308 — starter harness iptali ve özgün PG sahibi: dar kapsamda kapalı

K-308 / GB-117 dar kapsamda kapalı: Starter kabul harness sticky iptal/publication ve özgün foreground PG sahipliği dar dilimi. Exact kaynak 05e12f748503339ac18e92dabbe498c49437131e tam15/temiz commit makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/starter14 frozen9 ve özgün PG/readiness/host/dış owner kabulü doğrulandı. Diğer üç PG tüketicisi açık; P23 kısmi ve 39 plan statüsü kendi mevcut değerlerinde korunur.

**Gerçek kaynak kabulü:** Exact kaynak 05e12f748503339ac18e92dabbe498c49437131e, tree b7f024e38f43bfb92714aa8db210ccc32bf79d49; tam15 kaynak kapısı 1146.264sn ve temiz tested-source commit/özgün owners doğrulandı. Faz998/1023 geçti,0 başarısız,25ignored kendi tam kaynak koşusudur. İlk app1 değişiklik/makbuz öncesi manifest-local-shadow TypeError/exit1/reaped olarak korundu; üç localname düzeltmesinden sonra app2 source4+OPENdocs11 gerçek uygulandı. FakeFD16, native sürücü pure18 ve integration35 ayrı hazırlık sonuçlarıdır; native/Cargo toplamına eklenmez.

**Gerçek native14 kabulü:** Yalnız bu exact kaynakta canonical tek ignored Cargo sahibi/mevcut starter14 geçti; native sürücü 67.326sn. Kaynak346/production175, özgün native14 oracleları, typed release build ve exact tools/runtime pinleri frozen9/root/peer public raw kanıtlarıyla doğrulandı; kalan24 ignored Cargo vakası bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback, readiness özgün probe kapanışı ve ayrı host front_terminal exit0/reaped/stderr0 doğrulandı; private runtime kaldırıldı. Ayrı dış original owner0/reaped/errors[]/cancelled[]; iç nativechild normal0 bağımsız makbuzu iddia edilmez. Host’un iç native child cleanup’ı mevcut kaynakta H.stop_owned sınırıdır; bağımsız per-worker normal0 public makbuzu veya yeni worker hook kabulü iddia edilmez. Mevcut starter14 SQL/HTTPS/kimlik/medya/pending oracleları korunur. Tarihsel S3 native14, K307 SQL9 ve K306 dispatcher4/HTTP7 kendi exact kaynaklarında kalır. Yalnız bu yeni exact kaynakta bir ignored Cargo sahibi/starter14 native kabulü kullanılabilir; kalan24 ignored Cargo vakası bu kampanyada çalışmış sayılmaz.

**Tarihsel kontrollü kanıt:** Proposal5 dört test-harness kaynak dosyası bağımsız statik incelemede doğrulandı: sticky ledger/korumalı handler/publication, foreground StarterPgCampaign ve private-root cleanup; native14 kayıt adları/eski assertion çokluğu/özgün host Popen ve ordinary8 korundu. Bu kaynak/test/belge dilimi aynı atomik uygulama kapsamındadır; temiz kaynak veya native kabul sonucu değildir. Gerçek P5 focused18 PASS/exit0/reaped, unittest0.153sn; ayrı PG preflight23 PASS/exit0/reaped (0.224sn). PG23 helper/consumer/preflight baytları P4=P5 olduğundan özgün ilk makbuz korunur, tekrar koşulmuş sayılmaz. İlk focused18 ve combined27 koşuları birer selector TypeError/exit1/reaped olarak tarihsel kalır; bu model seçimi hatası native/runtime/OS sızıntısı değildir. Gerçek P5 fixture2 birleşik ordinary27 PASS/exit0/reaped, unittest0.499sn; yapı old8+focused18+tek nested PG23 wrapper’dır. Public fixture10 kaynak kopyası exact doğrulandı. Üç kabul özgün dış owner errors[]/cancelled[] makbuzlarına bağlıdır;18/23/27 sonuçları toplanıp Cargo/native vaka veya mevcut14’ün yeniden kabulü sayılmaz. Exact Proposal5 `/private/tmp/zee-k300/k308-starter-proposal-5/PREPARATION.json` SHA-256 `cddda1f8bbcd3973fb045fa974c7a6aa927f3e485f2416d2882272f29b585b33`; bağımsız static peer `75b005a3e0e01ad4a073970a49643fc2b66e8f2cce970669cc33448bb48522f8`; actual-results peer `836b53ceb61ec95286b37e358c7d94de9ebf3be754e8ddd24ef73902c260aa4f`; selector düzeltme kaydı `6a9511ec68a6e9f8f702bb7bb865e443cdf22212e2c99a60ebe3252101c68589`. Dört source pini: `scripts/tests/starter-content-native.py`=`3dcb1da978a82ec9e2710d0d6de5e432a5c5fc2f4ce385c0ad79736fe3cbab50`, `scripts/tests/starter-content-test.py`=`93e7e23625eaf6a2732bcc99bdd86506e5e56a4d4238ba332d242e672cf1c80a`, `scripts/tests/starter-pg-owner-preflight-test.py`=`fd8c3d2b7e7c40feed710c93e410e3ce64f97535cf9a4213f43785acd70e4abe`, `compiler/tests/starter_content_testi.rs`=`d3471b0d129816c1e9c941409796172bb156a03fb905f53f979e9bb8d760d9d4`. Bu kayıtlar actual kaynak/test baytları ve bağımsız root/peer inceleme/özgün owner makbuzlarıyla bağlıdır. Ordinary baseline8, odaklı inert yöntemler ve birleşik ordinary wrapper sonucu ayrı kapsamdır; model sayıları Cargo/native sayısına eklenmez.

Shared `native-pg-owner.py` exact6e5f korunur. `ZEE_STARTER_NATIVE_OUT` yalnız internal ignored testin taze mutlak output seçimi olup ürün CLI/API kapasitesi açmaz;0700 geçici-root varsayılanı korunur.

PHC/parola/cookie/request/cert/key/DSN özel baytları veya bunların hash’leri public kanıta yazılmaz. Public proof/progress/loglar yalnız izinli yaşam döngüsü/sonuç metadata’sıdır; eski private runtime/kök/PID/credential aranmaz veya benimsenmez. Mevcut route/PHC/session/CSRF/media güvenlik oracleları dar test-harness düzeltmesiyle gevşetilmez.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-gates-1/PROOF.json` | `4ce1698419f7d3aecdc2e13cbfdefaa159689e2d42e3acd79cdafae2e18471d8` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-gates-controller-1.json` | `a6f7950a3753c76839caaa818a9c9bcdda06101f65c3d33929ae89d9af732bb7` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-commit-1.json` | `d68bd9fd28a9bacafcdd5955b8c292ec99b3f0bc8b83c632de44c4c1e59abe29` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-commit-controller-1.json` | `df9be65ff3cd523f08a93617a973c679f1a4746be8e8489146951eb9b681bb97` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-1/PROOF.json` | `feb09e70e89b9946e30331c7ae3b044da0c77f9c5f48ce05c1ff0c18b376d558` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-controller-1.json` | `08471af35cade3240e94f09028f37ea98b7f4389dc29afc973b77ca49fa41138` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-1/native/proof.json` | `1b67d601d6f3fa2eb54c78a89c6041b2e7f8cf1ee5d5ac0629ebc7bbba1ca8d9` |
| root_native_audit | `/private/tmp/zee-k300/K308-NATIVE-ROOT-AUDIT-1.json` | `0fe921fc2c1994bae56773a1185a4fa6ca961a966ca502afc07e9de46d183b7b` |
| native_peer_review | `/private/tmp/zee-k300/K308-NATIVE-PEER-REVIEW-1.json` | `2acfbd8dba35ea13371407b288078f3df5c3277f33c83d11119b2dab2852c856` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-frozen-acceptance-1.json` | `9e7538a35c86a142bfe7de6892a490994c748a908e9ba3094967ba0ca4b5a1a4` |
| source_pins | `/private/tmp/zee-k300/k308-source-pins.json` | `2808178e2ebe9af8af556a7b3fc685d3005d23dd0eab763126dedeff2e762180` |
| closure_template | `/private/tmp/zee-k300/K308-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `e29d24881a61b806bb46eb16456d928c6cedaa9a293251fee8526e99d3595c08` |
| closure_template_review | `/private/tmp/zee-k300/K308-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `e97aca7c28c26b83623c12b714d575b7e5f681c465762982bbed39ff1d67cca8` |
| K308-ATOMIC-APPLICATION2-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-ATOMIC-APPLICATION2-ACTUAL-INDEPENDENT-REVIEW-1.json` | `f4668a08a0614528d8add1ed04570f76d7864b3ec82d3f6acd49f0f14306a2e1` |
| K308-CONTROLLED-RESULTS-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-CONTROLLED-RESULTS-INDEPENDENT-REVIEW-1.json` | `836b53ceb61ec95286b37e358c7d94de9ebf3be754e8ddd24ef73902c260aa4f` |
| K308-ATOMIC-LOCAL-SHADOW-CORRECTION-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-ATOMIC-LOCAL-SHADOW-CORRECTION-INDEPENDENT-REVIEW-1.json` | `81641b09dd35f20c1017cadadea211abac7a6a06402e026cd820a029c706e784` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K308-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `94dba2a083f1f565de1ce69c83a683ec0d5027466be7faaa74b25628e0e7a328` |

Diğer üç PG tüketicisi, P20/P23 kısmi ve diğer açık ürün/insan/platform/dış girdiler, RC/soak/IDE ve C1/K288/P33/K293 ret sınırları korunur; 39 plan statüsü değişmez. Yeni compiler özelliği yoktur.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans iş yükü ve compiler/LSP kalıcı durum değişmez. Native tüketilen `docs/versioned/0.8/icerik-paneli.md` ürün komutları değişmediğinden bilinçli unchanged tutulur; kapanışta source-pinli rehber baytları değiştirilerek native kanıtı bayatlatılmaz. ADR-148 ve bu dar durum kayıtları atomik belge kapsamını taşır.

## K-312 — UTF-16, NFC ve morfolojili rename birleşik kabulü

**Durum: KAPALI — dar test kapsamı.**
A03 hazırlığı mevcut test grubuna dört ordinary vaka olarak alındı.
Bağımsız istemci oracle'ı editleri UTF-16 birimleriyle uygular; iki emoji
sonrası ekli kullanım ve LF/CRLF birlikte sınanır. NFD yeni ad ve kaynak,
surrogate ortası konum ve çoklu değişiklik paketinin atomik reddi korunur.
Production compiler değişmedi; P19 genel ürün/IDE/platform kabulü kısmi.
[Kanıt ve kapsam](v1-teknik-kapanis-20261017.md).

K-312 toplu kapanış: Kanonik faz 1002 geçti / 0 kaldı / 25 atlandı; Cargo all-targets 1001 geçti / 0 kaldı / 25 atlandı ve ayrı doctest 1/1 geçti. Katalog+tazelik 7/7 ve rustfmt geçti. [Makine kaydı](incelemeler/v1-teknik-20261017/k312/sonuc.json).

## K-313 — Aynı PostgreSQL backend'inde tenant bağlamı temizliği

**Durum: KAPALI — dar test ve koşucu kapsamı.**
A04 iki yeni explicit ignored TLS vakasıyla COMMIT ve ROLLBACK ardından
aynı backend PID'sinde public bağlamın boşalmasını ve ikinci tenant'ın
bağımsız bağlanmasını doğrular. Varsayılan sentetik fixture superuser'ı
kullanılır; row-policy/RLS veya gerçek ürün tenant kabulü değildir.
Kanonik TLS koşucusu exact 10 vaka ister; 15 kontrol modeli eksik/eski
sekiz-vaka sonucunu reddeder. Production compiler değişmez.

K-313: native hazırlık 10/10, kontrol modeli 15/15; kanonik faz 1002 geçti / 0 kaldı / 27 atlandı. Clippy all-targets -D warnings geçti. Temiz commit native tekrarı ve ürün/RC kapıları ayrı açık. [Makine kaydı](incelemeler/v1-teknik-20261017/k313/sonuc.json).

## K-314 — Lisans MIT ve açık depo

**Durum: KAPALI.** Kod MIT ([ADR-154](../adr/154-mit-lisansi.md)); kök `LICENSE`,
Cargo ve VS Code paket bildirimleri, `lisans_mit_ve_paket_bildirimleri_tutarli`
testi. Depo temiz geçmişle yeniden açık; P32 kapalı.

## K-315 — P08 anonim beş site ve çekirdek korpusu

**Durum: KAPALI.** [Kabul kaydı](urunlesme-p08-kabul-20261019.md): üretim
commit'lerinden anonim tam paketler, sözlük 0 / gitleaks 0, 2746606 pinli
derleyiciyle macOS ve Linux'ta `denetle` exit 0, `dene` 343/343, süre ve RSS.

## K-316 — Marka politikası

**Durum: KAPALI.** [Marka politikası](marka-politikasi.md) ve
[ADR-155](../adr/155-marka-politikasi.md); P39 marka kısmı.

## K-317 — Yayıncı anahtarı ve imzalı yayın kanalı

**Durum: KAPALI — kanal; ilk gerçek yayın P30.** Sabit
[yayıncı anahtarı](yayinci-anahtari-v1.txt), üç platformlu `surum-adayi`,
imzayı doğrulamadan yayınlamayan `yayinla` işi, OpenSSL ile
`scripts/imza-dogrula.sh`, `yayin_imzasi_testi`. Windows temiz klon uzun yol.

## K-318 — E-postada gömülü görsel (cid)

**Durum: KAPALI.** K-232 kalıbında HTML `cid:<ad>` başvurulu görsel ek
`multipart/related` içinde gömülür ([RFC-0034 eki](../rfcs/0034-ekli-eposta.md)).
Anonim üretici `dogfood/zee-cekirdek/mime/gomulu-logo.dil`; semantic ve
core-freeze beyanları 2746606 için eklendi.

## K-319 — Açık depo CI ortamı

**Durum: KAPALI.** Açık depo `dil` CI 69a6d8fe'de Linux, macOS ve Windows'ta
yeşil. Python 3.13.3 pini; Linux native kampanyalarına özel tek bağlantılı ikili;
worker-supervisor zombi lider düzeltmesi; Windows `zee.ayar` sürücü öneki ve
`@unix` faz seçicileri; Playground kapsam bağımlılığı. `surum-adayi` aynı
commit'te üç platform imzalı ([kanıt](urunlesme-p125-imzali-surum-20261019.md)).
`lifecycle_core.py` Linux zombi lider kalıbı 18.11.2026'da kapandı: v1 soy
kaydı korunarak ayrı v2 kaydıyla zincirlendi, Linux'ta kanıtlandı (eski çekirdek
3,0 sn bekliyordu, yeni 0,02 sn). Açık kalan: `acik-depo`/`tedarik` iş
akışlarında eski geçmiş bulguları (geçmiş yeniden yazılmaz).

## K-320 — Kullanılabilirlik oturum yürütücüsü

**Durum: KAPALI — araç; P27 katılımcı verisi bekler.**
`dogfood/zeedili-com/static/oturum/` yürütücü ve onam formu; kit ve
katılımcı şablonu uyumlu.

## K-321 — P29 macOS fiziksel cihaz kabulü

**Durum: KAPALI — macOS; fiziksel Windows açık.** Fiziksel Mac (arm64, macOS
26.6.2) temiz oturumda imzalı aday: imza, kur, program, LSP, kaldır geçti.
Gatekeeper karantina ve LibreSSL bulguları düzeltildi
([kayıt](urunlesme-p29-macos-fiziksel-20261019.md)).

## K-322 — V1 sürüm adayı (v1.0.0-rc.1)

**Durum: SÜRÜYOR — aday yayımlandı, son V1 kapıları açık.** Proje sahibi
kararıyla imzalı üç platform ön-sürüm; derleyici `1.0.0-dev`. Etiket aaf9aa88,
RC kapısı ve yayın kanıtı: [kayıt](surum-v1.0.0-rc.1-kaniti.md). O tarihte P27, P28,
P29 Windows ve kısmi ürün kapıları açıktı. Güncel kapsam K-494'te.

## K-433 — serde_json RustSec yükseltmesi

**Durum: KAPALI.** 6 Aralık'ta yayımlanan RUSTSEC-2026-0649 (RawValue,
`Map<String, Value>` üzerinden çözülürken JSON doğrulamasını atlıyordu) ve
RUSTSEC-2026-0650 (`$serde_json::private::RawValue` anahtarlı girdi 128
derinlik sınırını atlayıp `Value` ayrıştırmasında yığın taşmasına yol
açabiliyordu) cargo-deny advisories adımını master dahil bütün dallarda kırdı.
compiler ve fuzz kilitlerinde serde_json 1.0.151 → 1.0.157, `Cargo.toml` alt
sınırı 1.0.157; başka paket değişmedi, ignore yok. Etki: güvenilmeyen JSON
yalnız native HTTP istemcisinin yanıt sözlüğünde `Value` olarak ayrıştırılır;
zee RawValue kullanmaz, serde_json `raw_value`/`arbitrary_precision`
özellikleri kapalıdır, bu yüzden özel anahtar sıradan dizedir ve derinlik
sınırı geçerlidir. Yerel reproducer 1.0.151 default özelliklerle danışma
yükünü (400/2000 katman) çökmeden, düz derin diziyi sınırla reddetti;
`raw_value` açıkken aynı yük süreci düşürdü. Sömürülebilir değildi (GB-198,
düşük, ADR-038). `docs/incelemeler/k206` arşiv kilitleri tarihsel kanıttır,
değiştirilmedi. Kanıt: `cargo deny --locked check -D warnings` (compiler ve
fuzz), `guvenlik-kapisi.sh --surekli`, `tedarik` iş akışı.

## K-432 — Bellek içi MIME gövde çözümü ve QP kodlama (RFC-0048, ZM-F057 sonrası)

**Durum: KAPALI.** Ürün H (üretim posta sunucusu) gelen gövdeyi saf Zee ile
bayt bayt çözüyordu (ürün c729a6d `kodlamalar.dil`/`mime.dil`); K-430
kopmayı bitirdi ama 531 KB QP gövdenin kabulü ≈45 sn, 458 KB base64 ≈70 sn
CPU sürüyordu — gönderen denetiminde hizmet reddi yolu. Proje sahibi kararı
(5 Aralık 2026), freeze sınıfı `dogfood-change`. Üç saf `Ozellik` kalıbı:
`<gövde>nin mime base64 çözümünü [<küme> olarak] almayı dene`,
`<gövde>nin quoted_printable çözümünü [<küme> olarak] almayı dene`
(Sonuç<Metin>; küme `latin1`/`latin5`/`cp1254`, yazılmazsa katı UTF-8) ve
`<metin>in quoted_printable karşılığı`. K-389 katı çözücüleri yeniden
kullanılır; QP'ye LF satır sonlu bellek kipi eklendi, dosya kipi değişmedi.
Sınır spec/24 metin bütçesi, aşım yakalanabilir C032 `boyut_aşımı`; adım
çağrı başına. Yeni tür, yetkinlik, tanı kodu ve crate yok; bilinmeyen küme
S015 önerili. Ölçüm (`dogfood/urun-h/govde-cozumu/olc.py`, M4 Pro, release,
aynı gövde): 176 KB QP 9,76 → 0,010 sn; 531 KB QP 29,60 → 0,010 sn;
458 KB base64 30,89 → 0,020 sn; UTF-8 bayt + SHA-256 eşit.

Kanıt: `compiler/tests/bellek_ici_kodlama_testi.rs` (9 vaka),
`compiler/src/kodlama/bellek/testler.rs` (5 vaka), K-412 kâhinine bellek
kipi/QP kodlama değişmezleri (`tests/ortak/kodlama_kahini.rs`), dogfood
`zm-f057-bellek-ici-govde` ve `zm-f057-govde-cozumu-olcumu` (eski/yeni
eşitlik testleri), spec/26 §Bellekteki MIME gövdesi, ADR-167 K-432 eki,
GB-197, K-167 dört kalıp kelimesi. Açık: onarımlı UTF-8, başka kümeler,
RFC 2047 başlık çözümü, bellekte satırlı base64 kodlama; ürünün geçişi
ürün deposunda.

## K-425 — Paylaşılan setgid dizinde mevcut yazma kilidi (ZM-F053)

**Durum: KAPALI.** Ürün H'de MX ve gönderim hizmetleri (farklı UID, ortak
grup) aynı setgid ek dizinine yazar. İlk hizmet `.zee-yazma-kilidi`'ni 0644
oluşturunca ikinci hizmetin okuma-yazma açılışı EACCES → C013 aldı, ekli
iletiler 452 ile döndü; ürünün 0660 geçici önlemi kilit yeniden
oluşturulunca etkisizdi. K-422/K-426/K-427 bu durumu karşılamıyordu.
Düzeltme: izin hatasından sonra yalnız setgid + grup yazma/geçiş izinli
dizinde, normal, tek sert bağlı ve dizinle aynı gid'li mevcut kilit salt
okuma tanıtıcısıyla (`O_NOFOLLOW|O_NONBLOCK|O_NOCTTY`) açılır, aynı inode'da
`flock` alınır; koşul tutmazsa özgün hata döner. Kilit açılışı artık her
kipte bloklamaz, normal dosya olmayan kilit reddedilir.

Kanıt: `compiler/src/kalici_dosya/platform.rs` testleri (kabul, kip, sert
bağ, sembolik bağ, FIFO/dizin, gid; root altında da),
`regression/runtime/paylasilan-dizin-kilidi.dil`
(`native-paylasilan-dizin-kilidi`; ayrıcalıklı süreçte açıkça atlanır).
ADR-075 eki, spec/08, GB-196.
## K-431 — Yank'lenen pin-project-lite yükseltmesi

**Durum: KAPALI.** 2 Aralık'ta pin-project-lite 0.2.17 ve 0.2.18 yank'lendi
(üst akış 0.2.19 notu: makro ayrıştırıcısı `project_replace` ile
`PinnedDrop`'u birlikte, cfg ile kapatılmış `PinnedDrop` yanında elle
yazılmış `Drop`'u kabul ediyordu; drop garantisi/denetim atlatma sınıfı
soundness hatası, RustSec duyurusu yok). cargo-deny `yanked` denetimi
advisories adımını master dahil bütün dallarda kırdı. compiler ve fuzz
kilitlerinde yalnız `cargo update -p pin-project-lite --precise 0.2.19`;
başka paket değişmedi, ignore yok. Paket yalnız geçişli (tokio,
futures-util → postgres istemcisi) ve zee kaynağından makroya girdi yoktur;
0.2.19 aynı bağımlılık ağacını derlediğinden reddedilen sözdizimi
kullanılmıyordu. Bu nedenle güvenlik bulgusu (GB) açılmadı. SBOM/provenance
`surum-artefakti` tarafından kilitten üretilir; izlenen beklenti dosyası
yok (`docs/incelemeler/k206` arşiv kilit/SBOM'ları tarihsel kanıttır,
değiştirilmedi). Kanıt: `cargo deny --locked check -D warnings` (compiler
ve fuzz), `tedarik_kapisi_testi`, `guvenlik-kapisi.sh --surekli`.

## K-424 — Çok alanlı DKIM anahtar sınırı (ZM-F050)

**Durum: KAPALI.** Ürün H çok kiracılı kurulumda her alan için ayrı
`dkim_anahtarları` öğesi ve ayrı credential bildirir; 16 öğe tavanı 17.
alanda P015 veriyordu (`dogfood/urun-h/zm-f050-dkim-16-ustu/`). Proje
sahibinin "RFC-0047 sonrası aç" kararıyla (RFC-0047 A–D master'da) tavan
128'e çıktı: 100 etkin alan + 28 döndürme kaydı. 129 kayıt P015 ile
reddedilir; alan+seçici ve credential tekilliği, yanlış alan eşlemesinde
C034 ve anahtar baytı taşımayan tanılar aynen kalır. `dns` yetkinliğinde
açılış TXT denetimi en çok 16 eşzamanlı sorguyla gruplanır (sorgu başına
5 sn; 128 anahtarda en kötü ~40 sn), sonuçlar bildirim sırasıyla
değerlendirilir. Yeni grammar, tanı kodu, CLI ya da bağımlılık yok.

Kanıt: `compiler/tests/dkim_imza_testi.rs::dkim_cok_kiracili_anahtar_listesi_ve_ust_sinir`
(1, 16, 17, 100, 128 kabul; 129 P015),
`compiler/tests/dkim_imza_testi.rs::gercek_surec_yuz_alanin_anahtarini_ayri_yukler`
(100 Ed25519 anahtarlı gerçek süreç; çapraz alan C034), dogfood korpusu
`zm-f050-dkim-16-ustu` başarılı. ADR-174 eki, spec/31 §4, GB-195. Ürünün
anahtar üretimi, DNS yayılımı ve döndürme sırası ürün işletim adımıdır.

## K-430 — Blok biriminin adım bütçesi blok boyuyla ölçeklenir (ZM-F057)

**Durum: KAPALI.** Ürün H (üretim posta sunucusu): SMTP `DATA` nokta bloğu
dosyaya alındıktan sonra ileti saf Zee ile bayt bayt çözülürken
(quoted-printable/base64 + UTF-8) ~40–50 KB kodlanmış Türkçe HTML gövdede
`C023 satır 1` ile bağlantı kapanıyor, gönderen her denemede düşüyordu
(53 KB QP ve 45 KB base64 koptu; 33 KB 8bit ve 55 KB ASCII geçti). Kök
neden: K-388 blok başarısında bütçeyi sabit 10 M adımla yeniliyordu; çözüm
işi girdi boyuna doğrusal. Başarılı nokta/bayt bloğu birimi artık
`10 M + 1024 × bayt` adım alır (`KaynakSinirlari::blok_bayti_adimi`);
heap/çıktı, başarısız blok, satır okuması ve web isteği değişmez. Kanıt:
`compiler/tests/ag_baglantisi_surec_testi.rs` iki gerçek süreç vakası
(~880 KB QP Türkçe gövde düzeltme öncesi C023 ile kırmızı, sonrası `250`;
küçük blok sonrası sonsuz döngü C023), `kaynak_sinirlari::testler`,
spec/12 ve spec/24 yeni ZORUNLU maddeler, ADR-165/ADR-033 ekleri, GB-194,
`regression/runtime/blok-birimi-adim-butcesi.dil`. Açık madde K-432
(RFC-0048) ile kapandı: yerleşik bellek içi QP/base64 → Metin çözücüsü.

## K-429 — Çevrimdışı playground gömülü wasm'ının bozulması

**Durum: KAPALI.** `playground/zee-playground.html` içindeki `WASM_B64`
dizisinde 12 yerde 3'er geçersiz karakter vardı; `atob` reddettiği için
v1.0.0-rc.2 ve master'da çevrimdışı playground açılmıyordu (canlı site ayrı
`dil.wasm` kullandığı için sağlamdı). Kök neden K-214/K-215 tarihçe
anonimleştirmesinin metin değişimi: NUL içermeyen her blob'a uygulandı,
base64'teki rastlantısal kısa terim eşleşmeleri anonim etiketle değişti;
K-039'dan K-143'e her sürümde bozulma vardır. Dosya güncel master'dan
yeniden üretildi (aynı kaynakta iki derleme bayt bayt eş). Açık depo
denetleyicisi katı çözülen ve `\0asm` ile başlayan `WASM_B64` literal'ini
ikili dosya gibi metin saymaz (rastgele 2,4 MB base64'te kısa terim
eşleşmesi 5 örnekte 4); başka her literal ve satırın kalanı taranır
(GB-193). Kanıt: `compiler/tests/playground_testi.rs::cevrimdisi_playground_gomulu_wasmi_gecerli_ve_site_abisiyle_uyumlu`
(bozuk dosyada bayt 191540'ta kırmızı), `scripts/tests/acik-depo-test.py`.
Derleyici değişmediğinden regression/beyan kaydı yok.

## K-428 — Yanıt beklerken giden bağlantı çıktısının boşaltılması (ZM-F056)

**Durum: KAPALI.** Ürün H (üretim posta sunucusu, Ubuntu 24.04, MX RTT ~180 ms):
STARTTLS sonrası DATA'da ~880 KB ileti satır yazımı ve satırlı base64
aktarımıyla gönderilirken yazım yarıda kalıyor, süreç yalnız `POLLIN`
bekliyor, beş dakika sonra `baglanti_koptu 354` görülüyordu. Kök neden:
yazma/aktarım son parça sokete sığmasa da döner; yanıt okunurken
scheduler'sız engelleyici bekleme yazılabilirlik istemiyor ve boşaltmıyordu
(rustls kaydı ya da düz giden tampon kalıcı olarak kullanıcı alanında).
Bekleyen çıktı varken her bekleme yolu POLLOUT da ister, hazırlıkta önce
boşaltır; yalnız yazılabilirlik okuma görevini uyandırmaz, süreler aynı.
Kanıt: `compiler/tests/giden_baglanti_surec_testi.rs` üç gerçek süreç
vakası (STARTTLS ~8 MB base64 düzeltme öncesi `zaman_aşımı` ile kırmızı,
düz TCP, alıcı ortada kapatınca hızlı hata), spec/12 yeni ZORUNLU madde,
ADR-173 eki, `regression/runtime/giden-tls-geri-basinc-bosaltma.dil`.

## K-423 — ZeeMail ham SMTP verisinin veri köküne akıtılması

Dil yüzeyi ve Linux/macOS dosya sınırı [ADR-170](../adr/170-paylasilan-veri-koku.md)
ve spec/26'dadır. Yerel gerçek süreç sınaması ham baytları, no-clobber
davranışını, yol ve boyut retlerini doğruladı. Ürün RSS kabulü ve dağıtım
kapıları ayrıdır. Kaynak iş ZM-F052. Güvenlik sınırı GB-191. K-422
birleştirmesinde (30 Kasım) ham kopya veri kökü tek-bağ kipine bağlandı:
kip yazıcıda kendiliğinden açılır, sert bağlı kaynak ya da yazma kilidi
C013 ile reddedilir (`veri_koku_ham_kopya_kendiliginden_tek_bag_kipinde_kosar`).

## K-427 — curve25519-dalek RustSec yükseltmesi

**Durum: KAPALI.** 30 Kasım'da yayımlanan RUSTSEC-2026-0620 (curve25519-dalek
5.0.0: AVX-512 arka ucunda saldırganın seçtiği noktayla skaler çarpım yanlış
sonuç verebilir) güvenlik kapısının advisories adımını master dahil bütün
dallarda kırıyordu. zee AVX-512 arka ucunu etkinleştirmez; compiler ve fuzz
kilitlerinde curve25519-dalek 5.1.0, ignore yok (GB-190, ADR-038). Kanıt:
`guvenlik-kapisi.sh --surekli`, `tedarik` iş akışı.

## K-422 — Veri kökü: `protected_hardlinks` okunamazsa koruma bilinmiyor, yazımlar tek-bağ kipinde

**Durum: KAPALI.** Ürün H (ZM-F051): Ubuntu 22.04'te
`/proc/sys/fs/protected_hardlinks` `0600 root`; ayrıcalıksız hizmet EACCES
alınca veri kökü "okunamadı (/proc bağlı değil)" C013'üyle reddediliyor, ekli
gelen ileti saklanamıyordu (452). Okuma hatası artık ayrılır: `0` ve `/proc`
yokluğu ayrı iletiyle ret, izin yokluğu koruma bilinmiyor kipinde kabul.
Güvence: `veri:` yazımları değerden bağımsız tek-bağ kipinde koşar; kilit,
mevcut içerik, metadata, eylem/taşıma/silme izi ve EXDEV kopyası
tanıtıcıda tek sert bağ ister (RFC-0045 macOS kalan riski de kapandı).
Kanıt: `compiler/src/guvenlik/veri_koku/testler.rs` (beş yeni test, `/proc`
yerine enjekte okuma), `compiler/tests/veri_koku_testi.rs::sert_bagli_veri_yapragi_yazim_yollarinda_aklanamaz`,
`regression/security/veri-koku-sert-bag-ekleme.dil`. ADR-170 eki, spec/07,
GB-189.

## K-421 — HEAD isteği GET rotasını örtük kullanır

**Durum: KAPALI.** RFC-0047 dilim A (#149) yayıldıktan sonra GET-only
rotalara HEAD 405 + `Allow: GET` aldı (önceki sürümde de `Allow`'suz 405);
sağlık denetimleri düştü, filo geri alındı. RFC 9110 §9.3.2 uyarınca açık
HEAD rotası olmayan yolda HEAD artık GET rotasıyla eşleşir, gövde yazılmaz,
`Allow` GET varken HEAD'i anar; GET'siz yolda HEAD 405 kalır. Kanıt:
`compiler/tests/web_testi.rs::head_get_rotasinda_ortuk_200_allow_head_icerir`,
`compiler/tests/dosya_yaniti_testi.rs::head_get_rotasinda_gercek_surecte_200_govdesiz`,
`regression/security/head-get-ortuk.dil`. GB-185 eki.

## K-476 — Paralel TLS testlerini ayır ve dinleyici hatalarını kaydet

**Kapalı, 14 Aralık 2026.** [İki STARTTLS testinin](semantic-regresyon-korpusu.md)
ortak dizin yarışı yeniden üretildi. Her test kendi oluşturduğu dizini
kullanıyor. Bağlantı kurmayan istemciyle iki test 30 saniyede beklenen
kabul hatasını verdi. Olağan paralel koşuda iki vaka altı turda geçti.

[Adlı dinleyici testi](../compiler/tests/adli_dinleyici_testi.rs) artık
bildirim hatasının işletim sistemi kodunu kaydediyor. Başarısızlıkta
çocuğun durumunu denetliyor, çalışan grubu durduruyor, süreci topluyor
ve standart hatanın ilk 8.192 baytını gösteriyor. Kontrollü erken çıkış
ve bildirimsiz bekleme iki ayrı durum olarak gözlendi. İki süreç de
toplandı. Olağan beş vaka geçti. İlk bildirim hatasının nedeni açık.
Bu değişiklikler testlerle sınırlı ve rc.5 etiketinden ayrı tutulur.

## K-475 — V1 beşinci sürüm adayı (v1.0.0-rc.5)

**Kapalı, 14 Aralık 2026.** [Ön sürüm](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)
`3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` kaynağından yayımlandı.
[ASan, Miri ve tam sürüm kapısı](fuzz-rc.md) ile [bellek denetimleri](soak.md)
geçti. İlk iki tam deneme ve K-476 takip işi ayrı kaydedildi.
[Üç platformun tatbikatı](https://github.com/merbay-erp/zee/actions/runs/49336862696)
ve imzalı macOS paketinden yerel kurulum doğrulandı.

K-144 incelemesinde dokuz işlevin
sorumlulukları ayrıldı. [İşlev raporu](islev-egilimi.md) mevcut taban ve
eşiklerle güncellendi. K-345 için [iki denetimli hata](semantic-regresyon-korpusu.md)
aynı tarihsel belirtinin farklı nedenlerle oluşabildiğini gösterdi.

[Sürüm notları](surumler.md) ve çevrimdışı oyun alanı yenilendi.
[Sürüm sırasındaki](surum-runbook.md) kaynak ve kanıt ayrımı korunuyor.

## K-474 — Faz matrisi boyunca aynı derlemeyi kullan

**Kapalı.** [ADR-043](../adr/043-faza-ozgu-test-matrisi.md) uyarınca matris
kendi hedefinde derlenir. Aynı dizindeki ikinci koşu kilidi bekler. HEAD
değişimi sonucu geçersiz kılar. `faz_test_matrisi` birim testleri ayrı hedefi,
kilidin yaşam süresini ve kaynak uyuşmazlığı reddini denetler. Test kanıtı
[koşu sözleşmesinde](faz-test-matrisi.md) tarif edilir.

**14 Aralık 2026, yerel doğrulama.** `5f60c9b6` kaynağında 22 fazın
tamamı geçti. macOS'ta 1.871 başarı ve sıfır hata kaydedildi.
[37 ortam testi](p36-ignored-kampanyasi-20261214.md) aynı kaynakta
macOS, Linux ve Windows üzerinde sınandı. P36'nın bu kaynak için
yerel çalıştırma eksiği kapandı. Matris sürerken başka bir hedefte
Cargo envanteri çıkarıldı ve Clippy çalıştı. Matris kaynak kimliğini
korudu.

## K-473 — İkili literal ve sonraki komut (K-459 Dilim D, ZM-ZEE-02)

**Durum: KAPALI.** [Ürün H örneği](../dogfood/urun-h/imap-ham-baytlar/ana.dil)
2–8192 baytlık gönderiyi bir tam okumayla alır. Sonraki komutu korur,
özetini hesaplar ve dosya açmadan yanıtlar. [Eski örnek](../dogfood/urun-h/imap-literal-baytlari/README.md)
beş dosya işlemini ve çakışma durumunda yarım yanıta metin eklememe
kuralını sınamaya devam eder.

[RFC-0053](../rfcs/0053-sinirli-bayt-gc.md) ve spec/26 dört kalıbı kapsar.
`ag_baglantisi_surec_testi` TCP, iki istemci, boyut, EOF ve süreyi,
`ag_baglantisi_tls_testi` TLS 1.2/1.3'ü, CLI yazıcı testi kısa yazmayı,
`ag_blok_testi` bölünmüş akışı ve içeriksiz izi, `kodlanmis_dosya_testi`
1 MiB pencereyi, hedef ve izinleri doğrular. ADR-165/167 ekleri ve GB-221.
Ürün deposundaki geçiş ve ölçüm ayrıca izlenir.

## K-472 — Program hatasının çalışma zamanı koduyla çakışması

**Durum: KAPALI.** K-462'nin uygulaması, programın ürettiği `C029` ve
`C025` hatalarına `geçici`, `C030` ve `tür=kapandı` çiftine `kapanış`
veriyordu. Yorumlayıcı artık hatanın kökenini sınıf tablosundan önce kontrol
eder. Yeni program hatası `belirsiz` kalır. Aynen yayılan hata ve sarılan
neden kendi sınıfını korur. Freeze sınıfı `bugfix`. Kanıtlar spec/15 §3a,
ADR-194, `hata_sinifi_testi` ve `yorumlayici::hata_sinifi::testler`.
Geliştirme serisi 1.0.0-dev, rc.4'te bu erişim yoktur.

## K-471 — Yazılan bayt adım bütçesine pay verir (ZM-AUD-16)

**Durum: KAPALI.** Ürün H: bir milyon
iletilik kutuda ileti başına sekiz satıra yakın başlık yanıtı tek komutta
`C023` ile kesiliyordu; ürün işi süreli okumayla bölerek dolanıyordu.
Başarılı satır/parça yazması artık yazılan bayt başına 8 adımı kalan adım
bütçesine geri verir; taban aşılmaz, heap ve çıktı bütçesi yenilenmez, dosya
aktarımı ve sıfır baytlık yazma pay almaz. Proje sahibi 12 Aralık 2026'da
onayladı; freeze sınıfı `dogfood-change` (ürün H). Kanıt:
`baglanti_butce_yenileme_testi` (pay olmadan kırmızı, payla yeşil; iki
olumsuz vaka), `kaynak_sinirlari::testler`, spec/12 ve spec/24 ZORUNLU
maddeler, ADR-165 eki, GB-218. Gerçek soket vakası 13 Aralık'ta eklendi:
`ag_baglantisi_surec_testi::buyuk_yanit_gercek_sokette_geri_basincla_kesilmeden_yazilir`
gerçek süreçte istemcinin okumayı üç saniye geciktirdiği TCP yanıtını
sınar. 13 Aralık'ta pay sıfırlandığında 416.666. satırda `C023` görüldü.
14 Aralık'ta denetim sıkılaştırıldı. Artık 600.000 satırın tümü CRLF dahil
sırayla eşleşmeli, tek bitiş satırının hemen ardından EOF gelmelidir.
`buyuk_yanit_denetimi_bozuk_eksik_ve_fazla_satirlari_reddeder` bozuk önek,
yanlış UID, hatalı satır sonu, eksik satır ve bitişten sonraki ek veri gibi
durumları aynı okuyucuyla sınar. GB-218 depo içi kanıtla kapandı.
Çekirdek tamponunun dolma anı ölçülmedi. Ürün H'nin kendi ortamındaki
ölçümü henüz gelmedi. K-471, v1.0.0-rc.4 kaynağında yoktur.

**ZM-ZEE-05 merkezde kapalı (14 Aralık).** İsteğe bağlı
`bağlantı_yazma_süresi` TCP ve TLS çıkışında soketin ilerlemesini izler.
Yazmayı sürdüremeyen eşin yuvası boşalır. Kardeş bağlantı hizmet alır.
[Ürün H küçültmesi](../dogfood/urun-h/KOKEN.md) ile gerçek TCP üzerinde
release profilinde üç milyon satır, tek bitiş satırı ve EOF doğrulandı.
`5f60c9b6` koşusunda 117.777.805 baytlık yanıtın SHA-256 özeti
`17ac44242d7b9d39d41df31c29eb61a505e04da48c1ef560703a161874a10906`
bağımsız hesapla eşleşti. Diğer bağlantı NOOP yanıtını aldı.
`ag_baglantisi_surec_testi`, `ag_baglantisi_tls_testi` ve
`ag_baglantisi::testler` içindeki `yazma_suresi_` testleri, P020, spec/12
§9, ADR-165 ve GB-224 bu genişletmeyi kapsıyor. Ürün ekibinin kendi
kurulumunda ölçüm yapması ve geçici okumayı kaldırması açık.

## K-470 — Çözülemeyen birim için kök neden notu

**Durum: KAPALI.** Freeze sınıfı `bugfix`; K-467'nin açık bıraktığı parça
(kaynak: ürün J iskeleti). Birim çözülemediğinde ana dosyanın tanıları
bastırılmaz; her birinin önerisine `Not: "<birim>" çözülemedi; bu tanı onun
sonucu olabilir. Önce oradaki hatayı düzelt.` eklenir. Birimin kendi tanısı
ve hatasız derleme değişmez. v1.0.0-rc.4 kaynağında yoktur.

Kanıt: `birim_testi::cozulemeyen_birim_ana_dosya_tanisina_not_dusurur`,
spec/07 maddesi.

## K-469 — V1 dördüncü sürüm adayı (v1.0.0-rc.4)

**Durum: KAPALI — `v1.0.0-rc.4` 13 Aralık 2026'da yayımlandı (ön-sürüm).**
Proje sahibi 12 Aralık 2026'da yeni sürümü onayladı. Etiket kaynağı
`df5b20594d8a23ed993bacff8951586b09437b4c`. Kanıt: on üç ASan hedefi ve iki
Miri grubu yerelde ve GitHub `fuzz-rc` koşusunda (49006143998) temiz;
`guvenlik-kapisi.sh --surum-adayi` aynı kaynakta geçti (ikinci koşu; tam test
1812/0/37; RC paketi `8a6f4c31`); `surum-adayi` (49084991969) ve
`kurulum-tatbikati` (49084991968) üç platformda yeşil, ikili özetleri birebir
aynı. Açık: ilk kapı koşusunda düşen süreç testi yük altında zaman duyarlı
görünüyor, kök neden incelenmedi; yayından indirilen paketle yerel kurulum
yapılmadı. **13.12 eki:** test bir grupta 60 sn içinde 32 canlı işçiyi
doğrulayamadı (test 60 sn'yi aştı; iki grup olağan sürdü). Kapı çakışması
elendi (ayrılmış ve kilitli kapı aralığı). Sekiz işlemci yükleyici süreç
altında tam test ikilisi altı kez koşuldu, yinelenmedi; kök neden
**belirlenemedi**. Yönetici stderr'i atıldığı için o koşudan kanıt yok; test
artık eksik grupta sağlık gövdesini, yönetici durumunu ve stderr kuyruğunu
yazar. Yayındaki Linux paketi indirildi, paket özeti `ZEE-PAKETLERI.sha256`
ile eşleşti; içindeki `dil` on altı üretim sitesinde çalışıyor (kurulum
betiğiyle değil, doğrudan ikiliyle). Son `v1.0.0` için P27, P29, bağımsız güvenlik incelemesi ve kısmi
ürün kapıları açık kalır.

**14 Aralık eki.** İmzalı macOS arm64 paketinin CLI ve LSP ikilileri
kurulum manifestiyle eşleşti. CLI sürüm yanıtı ve LSP başlatma yanıtı
aynı `df5b2059` kaynağını bildirdi. [Yenilenen işçi sınaması](semantic-regresyon-korpusu.md)
ile rc.4 arızası tekrar üretilemedi. İlk kesintinin nedeni açık kaldı.

## K-468 — Aynı paket bir derlemede bir kez çözülür

**Durum: KAPALI.** Freeze sınıfı `maintenance`; kaynak: ürün H'nin tek
dosyayı modüllere bölme denemesi (12 Aralık 2026). Yerel paket, onu kullanan
her dosya için baştan sözcüklenip ayrıştırılıyordu; başlangıç süresi paketi
kullanan dosya sayısıyla çarpılıyordu. Derleme süresince yaşayan bir
önbellek (köken → kaynak metni + çözüm) paketi bir kez çözer, ötekiler
kopyasını alır. Kaynak metni eşleşmezse önbellek kullanılmaz. Program,
tanılar ve döngü denetimi aynıdır; süreçler arası ya da LSP oturumları arası
kalıcı durum yoktur.

Yalnız paketler saklanır: bütün birimleri saklayan ilk deneme tepe belleği
kullanan dosya sayısıyla büyütüyordu (aynı sentetik yükte 35 → 100 MB).

Yerel gözlem (yayın ikilisi, aynı makine, üçer koşu; tarihçe değildir):
1.500 işlevli paketi 20 dosyanın kullandığı sentetik projede `çalıştır`
0,64 sn → 0,14 sn (bir kullanan: 0,06 sn); tepe bellek 34–35 MB, değişmedi.
Ürün H'nin beş modüllü düzeninde aynı yönde gözlem alındı. Bu sayılar K-466
ile birliktedir; K-466 tek başına aynı projede 0,64 sn'de kalır.

Kanıt: `birim_testi::ayni_paket_bir_derlemede_bir_kez_cozulur` (paketin iç
birimi yükleyiciden bir kez istenir; önbellek kapatılınca üç kez), bütün
test takımı, ADR-069 soak koşusu (1.800 sn; derleyici RSS medyanı
20.416 → 20.576 KiB, `dillsp` 19.440 → 19.312 KiB; geçti).

## K-467 — Birim tanısı çağıran dosyanın tanısından önce

**Durum: KAPALI (sıra); yan tanının bastırılması AÇIK.** Freeze sınıfı
`bugfix`; kaynak: ürün J iskeleti (12 Aralık 2026). `denetle` tanıları
dosya ayrımı yapmadan satır numarasına göre sıralıyordu. İçe alınan birimde
tek sözdizimi hatası varken çağıran dosyanın çağrı satırı da S015 üretiyor
ve satır numarası küçükse asıl hatadan önce basılıyordu; ürün ekibi ilk
tanıyı okuyup yanlış nedeni aradı. Birim tanıları artık önce gelir; tanı
kümesi ve her tanının içeriği değişmez.

Kanıt: `regression/checker/birim-tanisi-once.dil` (yeni `birim-tanilari`
kipi: birim yükler, bütün tanıların sırasını kaydeder).

Açık: çağıran dosyadaki yan tanı hâlâ basılır ve nedenini (birim
çözülemedi) söylemez. Bastırmak ya da açıklamak tanı sözleşmesini
değiştirir; ayrı karar ister.
## K-466 — Çağrı adayı eşleşmesinde gereksiz sıralama

**Durum: KAPALI (sabit çarpan); doğrusal tarama AÇIK.** Freeze sınıfı
`maintenance`. Ayrıştırıcı her çağrı ifadesinde görünür bütün işlem adlarını
yeniden sıralayıp tek tek deniyordu; tek dosyada işlev sayısı iki katına
çıkınca `denetle` süresi dört katına çıkıyordu. Artık yalnız son kelimesi
bölgenin son belirteciyle aynı olan adlar aday olur; öteki adlar zaten
eşleşemezdi ve sıralama kararlı olduğundan sonuç aynıdır.

Yerel gözlem (debug ikili, aynı makine, tek koşu; tarihçe değildir): tek
dosyada 1.000 / 2.000 işlev için `denetle` 3,6 / 13,8 sn → 0,46 / 1,33 sn.

Kanıt: `golden_testi::islem_adi_eslesmesi_en_uzun_adi_ve_kelime_sinirini_korur`
(en uzun ad önceliği ve kelime sınırı), bütün test takımı.

Açık: eleme hâlâ ifade başına bütün adları dolaşır (ucuz karşılaştırma);
6.000 işlevli tek dosya 8,8 sn sürer. Son kelimeye göre dizin ayrı iştir ve
gerçek üründe ölçülmüş ihtiyaç ister.

## K-465 — İşletim sistemi izolasyonu değerlendirmesi

**Durum KAPALI.** Karar K-465, Linux dağıtım kanıtı K-483. Kaynak: rekabet
planı uzlaştırması SEC-03 (12 Aralık 2026). Kod yok.
[ADR-193](../adr/193-isletim-sistemi-izolasyonu.md): çalışma zamanı kendi
sürecine seccomp/Landlock/macOS/Windows sandbox'ı kurmaz; işletim sistemi
izolasyonu dağıtımın (systemd) işidir; çalışma zamanı sıkı hizmet profiliyle
uyumlu kalır. Yeniden açma koşulu ADR'dedir.

K-483 ile web ve bağlantı hizmetlerinin proje içinde yalnız `.zee`
dizinine yazabildiği ve süreç kısıtlarının etkin olduğu Ubuntu CI'da
doğrulandı. macOS ve Windows izolasyon yolu açık.

## K-464 — `main.rs` haritası ve satır bütçesi

**Durum: KAPALI (bütçe ve harita); bölme AÇIK.** Kaynak: rekabet planı
uzlaştırması ARCH-01/02 (12 Aralık 2026). `compiler/src/main.rs` 8.055
satırdı ve bütçesi yoktu. Bütçe 8.100 satır olarak kapıya bağlandı; bölüm
haritası ve taşıma sırası
[docs/katman-mimarisi.md](katman-mimarisi.md) içindedir. Kaynak değişmedi.

Kanıt: `mimari_sinir_testi::kok_faz_dosyalari_yeniden_sismez`.

Açık: dosyanın bölünmesi. Her dilim ayrı `maintenance` işidir; taşıyan iş
bütçeyi aynı committe indirir.

Aynı dalgada (TOOL-02) LSP iptal davranışı teste bağlandı: sunucu istekleri
sırayla ve eşzamanlı yanıtladığından `$/cancelRequest` bildirimi sessizce
yutulur, oturum sürer (`lsp_testi::iptal_bildirimi_sessizce_yutulur_ve_oturum_surer`).
Gerçek iptal (uzun analizi yarıda kesme) yoktur; açık sınırdır.
## K-463 — `unsafe` envanteri ve gerekçe kapısı

**Durum: KAPALI.** Kaynak: rekabet planı uzlaştırması SEC-04 (12 Aralık
2026). Freeze sınıfı `maintenance`. `compiler/src` altında 22 dosyada 146
`unsafe` kullanımı vardı; 47 blokta (39 kaynak, 8 test) gerekçe yorumu ya
yoktu ya da bloğun hemen üstünde değildi. Gerekçeler yazıldı;
`clippy::undocumented_unsafe_blocks` zorunlu kılındı; dosya başına exact sayı
`compiler/tests/fixtures/unsafe-envanteri-v1.tsv` kaydına bağlandı. Davranış
değişmedi (yalnız yorum, lint ayarı, test).

Kanıt: `mimari_sinir_testi::unsafe_envanteri_kaynakla_birebirdir`, CI clippy
(üç platform), [docs/unsafe-envanteri.md](unsafe-envanteri.md).

Bilinçli sınır: Miri kapsamı genişletilmedi; kullanımların tamamı işletim
sistemi çağrısıdır ve Miri bunları yürütemez.

## K-462 — Hata sınıfları (RFC-0052)

**Durum: KAPALI (erişim ve tablo); kaba sınıflar AÇIK.** Proje sahibi 12 Aralık 2026'da uygulamayı onayladı; `hatanın sınıfı` gerçeklendi (ADR-194, spec/15 §3a). Freeze sınıfı `dogfood-change` (ürün J). Sınıf saklanmaz, `kod` ve `tür`den türetilir; tabloda olmayan çift ve programın kendi hatası `belirsiz`dir. Kanıt: `hata_sinifi_testi`, `yorumlayici::hata_sinifi` birim testleri (enum yazımları ve kodlama sabitleri kaynaktan taranır), `dogfood/urun-j/korpus/j015-hata-sinifi-karari.dil`. Açık: C030 `kapandı`, C033 `ağ` ve C029 kod düzeyinde kaba kalır; C030/C035 sabitleri kapı testinde taranmaz; ürün H aynası yeniden yazılmadı. v1.0.0-rc.4 kaynağında yoktur.

Önceki durum (taslak): Yakalanabilir hatalar `kod` ve çoğu alanda `tür`
taşıyor; "yeniden denemek anlamlı mı" bilgisi hiçbir hatada yok ve `tür`
adları alanlar arasında tutarsız. Sürtünme iki üründe görüldü: ürün H aynası
okuma hatasının `tür`ünü iç içe koşullarla sayıyor ve bağlanma hatalarının
hepsine aynı geçici durum kodunu veriyor; ürün J'nin uçları hatadan sonra dört karardan birini
veriyor. [RFC-0052](../rfcs/0052-hata-siniflari.md) var olan `kod` ve `tür`
değişmeden kapalı kümeden tek bir sınıf (`geçici`, `kalıcı`, `sınır`,
`güvenlik`, `kapanış`) ve `hatanın sınıfı` erişimini önerir.

Ürün kanıtının desteklemediği işler açılmaz: işletim sistemi düzeyi
ayrımlar, `tür` adlarının birleştirilmesi, hata sayaçları, örneklemeli log.

Açık: uygulama kararı proje sahibinde (core freeze; ürün J'nin bugünkü Zee
kodu hata verisine bakmıyor, ürün H ekibi değişikliği istemedi). Kapanma
kanıtı RFC'nin kabul ölçütündedir.

## K-461 — Döngüden erken dönüş gezme payını iade eder

**Durum: KAPALI.** Kaynak: ürün J'nin bayt ölçümü (12 Aralık 2026). Freeze
sınıfı `bugfix` (semantic-bugfix). spec/24 gezme kopyasının payının iş
bitince iade edildiğini söyler (K-393); `her … için` gövdesinden `döndür` ile
çıkışta iade atlanıyordu. Listede eleman arayan küçük bir işlem her çağrıda
listenin payını sızdırıyor, gerçek bellek sabitken (ürün ölçümünde 9–17 MiB)
64 MiB zarf tükenip C024 üretiliyordu.

| Senaryo | Önce | Sonra |
|---|---|---|
| 8 öğelik listede erken dönüşle arama, 262 bin çağrı | C024 | çalışır |
| ~1 MiB listede ilk öğeyi döndüren işlem, 200 çağrı | C024 | `1024` |
| aynı işlem eşleşme bulmadan döngüyü bitirirse | çalışır | çalışır |
| canlı biriktirme (K-393 vakaları) | C024 | C024 |

Düzeltme: gezme payı, kapsam nasıl biterse bitsin (olağan son, erken dönüş,
hata) düşerken iade eden bir nöbetçiye bağlandı. Güvenlik değişmezi değişmedi:
iade yalnız tüketilen payı geri verir, kalan zarf başlangıcı aşamaz (GB-211).

Kanıt: `kaynak_sinirlari_testi::dongudan_erken_donus_gezme_payini_iade_eder`,
`regression/runtime/heap-zarfi-dongu-erken-donus.dil`.
## K-460 — Kripto ilkelleri (RFC-0051)

**Durum: KAPALI** (12 Aralık 2026; Dilim A–C uygulandı). Ürün J uçtan uca anahtar kurulumunun Zee referans ucunu
yazıyor; Zee'de X25519, HKDF-SHA256, ChaCha20-Poly1305, `Baytlar` üzerinde
SHA-256, kriptografik rastgele bayt, sabit zamanlı karşılaştırma ve anahtar
malzemesi için sır değeri yoktu. [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
dilim A–C; ürün kanıtı 12 Aralık 2026'da geldi. İlkel yazılmaz, denetlenmiş
sağlayıcı sarılır.

Kapanan (Dilim A ilk parça, ADR-188, GB-212): `<baytlar>ın sha256 baytları`
(32 baytlık `Baytlar`; saf) ve `Baytlar` eşitliğinin sabit zamanlı
uygulanması (`subtle`; ağaca yeni paket girmedi). Kanıt: `kripto_testi`
(FIPS 180-4 vektörleri, ham bayt/metin ayrımı, saflık, T014), ürün aynası
`dogfood/urun-j/korpus/j010-taahhut.dil`.

Kapanan (rastgele bayt, ADR-189, GB-213): `<n> rastgele bayt` (işletim
sistemi üreteci, `kriptografi` yetkinliği, boy 1–65 536, hata C028; hermetik
profilde deterministik, iz olayı `rastgele_baytlar`). Kanıt: `kripto_testi`
rastgele testleri, `dogfood/urun-j/korpus/j011-kurulum-rastgelesi.dil`.

Kapanan (sır değeri, ADR-190, GB-214): `Sır` türü, `<n> rastgele sır`,
`<baytlar>ın sırrı`, `<sır>ın ifşa edilmiş baytları`; düşerken sıfırlama,
sabit zamanlı eşitlik, T071, kapsayıcı yasağı, içeriksiz iz olayı. Kanıt:
`sir_testi`, `dogfood/urun-j/korpus/j012-oturum-sirri.dil`. Dilim A tamam.

Kapanan (Dilim B, ADR-191, GB-215): X25519 açık anahtarı ve ortak sırrı
(RFC 7748), HKDF-SHA256 (RFC 5869), sır dilimi, `Sonuç<Sır>` taşıyıcısı,
C035; sağlayıcı `curve25519-dalek` ve `hmac` + `sha2` (yeni paket yok).
Kanıt: `anlasma_testi`, `guvenlik::anlasma` RFC vektörleri,
`dogfood/urun-j/korpus/j013-anahtar-kurulumu.dil`.

Kapanan (Dilim C, ADR-192, GB-216): ChaCha20-Poly1305 mühürleme ve açma
(RFC 8439), tek adlı doğrulama hatası (C035 `tür: doğrulama`); sağlayıcı
zaten doğrudan bağımlılık olan `chacha20poly1305`. Kanıt: `muhur_testi`,
`guvenlik::muhur` RFC vektörü, `dogfood/urun-j/korpus/j014-cerceve-muhru.dil`.

Kalan sınırlar bilinçlidir ve yeni ürün kanıtı gelmeden açılmaz: nonce
tekrarını önleyen durumlu akış, akışlı mühürleme, başka eğri/özet/şifre,
bağımsız kripto denetimi (v1.0.0 öncesi dış denetim kapsamında).

## K-459 — Sınırlı baytlar ve ikili paket okuma/yazma (RFC-0050)

**Durum: KISMİ.** Ürün J ikili bir protokol konuşmak istiyor; Zee'de ham bayt
değer türü, sınırlı okuyucu ve sabit genişlikli tamsayı kodlaması yoktu.
Ürün kanıtı 12 Aralık 2026'da geldi (F007). **Dilim A uygulandı:** `Baytlar`
değer türü, katı onaltılık/base64/UTF-8 çözümü, tür yönlü `ile` birleştirmesi,
içeriği göstermeyen değer metni ve 16 MiB tavanı
([ADR-185](../adr/185-baytlar-deger-turu.md), spec/26, GB-208). Kanıt:
`baytlar_testi`, `dogfood/urun-j/korpus/j007-*`.

**Dilim B uygulandı:** konumlu, sınır denetimli `u8`/`u16be`/`u32be` alan ve
dilim okuması ([ADR-186](../adr/186-konumlu-bayt-okuma.md), GB-209). Ürün
alanları mutlak konumdan okuduğu için durum tutan okuyucu açılmadı. Kanıt:
`baytlar_testi`, `kodlama` kâhini, `dogfood/urun-j/korpus/j008-*`.

**Dilim C uygulandı:** aralık denetimli `u8`/`u16be`/`u32be` tamsayı yazımı ve
`Baytlar` için yerinde büyüme
([ADR-187](../adr/187-tamsayi-yazimi-ve-yerinde-buyume.md), GB-210). Uzunluk
önekli yazım açılmadı. Kanıt: `baytlar_testi`, `kodlama` kâhini,
`dogfood/urun-j/korpus/j009-*`.

**Dilim D uygulandı.** Bağlantı ve dosyayla `Baytlar` alışverişi K-473 ve [RFC-0053](../rfcs/0053-sinirli-bayt-gc.md) kapsamında çalışır.

Açık: Ürünün
gerçek çerçeveleriyle eski/yeni yolun süre, tahsis ve bellek ölçümü (ürün
deposunda). Ürünün gerçek vektörlerinin birebir koşusu ürün deposunda
yapılır; açık depoda yalnız yer tutuculu ayna durur.

## K-458 — Açık depo kapısının PR tetikleyicisi

**Durum: KAPALI.** GitHub `pull_request_target` olayını açık depoda varsayılan
olarak engellediği için `acik-depo` PR koşusu 4 Aralık 2026'dan beri
başlamıyordu; fork PR'ı zorunlu `urun-gizliligi` kontrolünü hiç alamazdı.
Tetikleyici `pull_request` oldu, anahtar sınırı aynı (GB-207,
[ADR-087](../adr/087-acik-depo-urun-gizliligi.md)). Kanıt:
`guvenlik_kapisi_testi`.

## K-457 — Günlük fuzz işi korpus paketlerken süre sınırını aşıyor

**Durum: KISMİ.** 6–10 Aralık 2026 günlük koşularının beşi de `cancelled`
bitti. 9 ve 10 Aralık koşuları incelendi: fuzz adımları bulgusuz tamamlandı,
`wasm_abi` ve 10 Aralık'ta `lexer_parser` 15 dakikalık sınırı paketleme ve
yüklemede aştı. Dosya başına açılan özet süreci toplu `sha256sum` oldu; manifest
eski döngüyle bayt bayt aynıdır. İş sınırı 25 dakikadır. Kapanma kanıtı: bütün
hedefleri `success` olan ilk günlük koşu.

## K-456 — Kapanmış stdout'ta panik metni

**Durum: KAPALI.** K-435 SIGPIPE incelemesinde görüldü: stdout'un okuyan ucu
kapalıyken `dil sürüm --json` Rust panik metni basıp 1 ile çıkıyordu
(v1.0.0-rc.3). CLI'nin `print!`/`println!` çağrıları artık tek yazım yolundan
(`compiler/src/cli/cikti.rs`) geçer: kapanmış boruda stderr boş, çıkış 1; dolu
disk gibi nedenlerde `Çıktı yazılamadı` iletisi. Kanıt: spec/05 "Kapanan
çıktı", `regression/cli/kapali-stdout.dil` (`native-kapali-stdout`).

## K-455 — Masaüstü yetenekleri ve taşıma profilleri tablosu

**Durum: KAPALI.** Ürün J raporu; yalnız belge. Kaynak envanterinde ekran, girdi,
ses, kamera ve masaüstü oturumu API'si, istemci sertifikası, WebSocket ve yamux
yoktur; [tablo](platform-ve-tasima-destegi.md) bunu açıkça yazar. Yeni yüzey
açılmadı.

## K-454 — Tekrarlanabilir yerel uygulama paketi

**Durum: KAPALI.** Ürün J raporu. [Yol](yerel-uygulama-paketi.md), örnek proje,
paketleyici ve iki platform ailesinin kur/kaldır betikleri yazıldı. Kanıt:
`compiler/tests/uygulama_paketi_testi.rs` (macOS, Linux ve Windows
CI'ında gerçek ikili) ve `248dd543` sürüm ikilisiyle üç platformda geçen
[`kurulum-tatbikati`](https://github.com/merbay-erp/zee/actions/runs/48615118914).

## K-453 — Platform kasasından gizli değer

**Durum: KAPALI.** Ürün J raporu. [Başlatıcılar](platform-kasasi.md) dil yüzeyi
açmadan K-339 ad modelini kullanır. Kanıt:
`compiler/tests/platform_kasasi_testi.rs` (macOS'ta gerçek anahtar zinciri,
Windows CI'ında gerçek kimlik bilgisi kaydı), GB-206.

## K-452 — JSON biçimli PostgreSQL okuması (RFC-0049 G)

**Durum: KAPALI.** Ürün J kanıtı; freeze sınıfı `dogfood-change`. Kanıt:
`compiler/tests/postgresql_testi.rs` (gerçek PostgreSQL 16 vakası dahil),
`compiler/src/postgresql/sonuc/json.rs`, spec/25, ADR-060 eki. Zaman ve `json`
türleri açılmadı.

## K-451 — Doğrulanan TOTP kodunun zaman adımı (RFC-0049 F)

**Durum: KAPALI.** Ürün J kanıtı; freeze sınıfı `dogfood-change`. Kanıt:
`compiler/tests/totp_adimi_testi.rs`, `dogfood/urun-j/korpus/j005-totp-adimi.dil`,
spec/12 §5, ADR-083 eki, GB-205. RFC-0049 G ayrı iştir.

## K-450 — HTTPS test güven kökü, hata sınıfı ve Retry-After (RFC-0049 D, E)

**Durum: KAPALI.** Ürün J kanıtı; freeze sınıfı `dogfood-change`. Kanıt:
`compiler/tests/http_test_koku_testi.rs` (gerçek `dil çalıştır` ve yerel TLS
sunucusu), `compiler/src/http_sonucu.rs`, spec/23, ADR-091 eki, GB-204.
RFC-0049 F ve G ayrı işlerdir.

## K-449 — JSON yanıtı ve Bearer anahtarlı makine ucu (RFC-0049 B, C)

**Durum: KAPALI.** Ürün J kanıtı; freeze sınıfı `dogfood-change`. Kanıt:
`compiler/tests/makine_anahtari_testi.rs` (gerçek worker, hermetik adaptör, IO
izi), `dogfood/urun-j`, spec/11, spec/12, ADR-184, GB-203. RFC-0049 D–G ayrı
işlerdir.

## K-448 — Yetkinliksiz JSON okuma ve URL bileşeni (RFC-0049 A)

**Durum: KAPALI.** Ürün J kanıtı; freeze sınıfı `dogfood-change`. Kanıt:
`compiler/tests/json_okuma_testi.rs`, `compiler/src/kodlama/json/testler.rs`
(`serde_json` ile karşılaştırmalı), `dogfood/urun-j`, spec/26, GB-202. RFC-0049
B–G dilimleri ayrı işlerdir.

## K-447 — Uzun ömürlü web süreci ölçümü

**Durum: KAPALI.** Kaynak: dış inceleme ZEE-A06. [Ölçüm](incelemeler/k447/README.md)
`248dd543` release ikilisiyle alındı: işçi sayısıyla ölçekleme, işçi başına
~10 MiB, 30 dakikada 38,5 milyon istekte hata ve bellek büyümesi yok. Boş
bağlantıların işçiyi tutması belgelenen sınırdır. Gözlemsel; eşik yok.
Açık: ayrı istemci makinesi ve gerçek ağla ölçüm.

## K-446 — tokio 1.53.3 (RUSTSEC-2026-0386)

**Durum: KAPALI.** GB-201. Uyarılı `AsyncFd` kurucuları kullanılmıyordu; sürüm
savunma derinliği için yükseltildi, kapıya muafiyet eklenmedi.

## K-445 — Standart kitaplık: tekrar eden iki yardımcı

**Durum: KAPALI.** `açıklamasız satırları seç` ve `anahtarlarını sırala`
kitaplıkta, iki üründe kullanımda. Yeni işlem eşiği: en az iki üründe tekrar.

## K-444 — Çalışma zamanı ve alan modüllerinin sınırı

**Durum: KISMEN.** [ADR-183](../adr/183-calisma-zamani-alan-sinirlari.md): tek
crate içinde aile aile taşıma. Posta/DKIM dilimi bitti (`posta_ailesi`,
`cli/posta.rs`); davranış değişmedi. Açık: kalan ailelerin yapılıp yapılmayacağı
proje sahibinin kararıdır.

## K-443 — Paket yazarı rehberi ve koşulmayan test uyarısı

**Durum: KAPALI.** [Rehber](paket-yazma.md) yazma, sınama, kullanma ve imzalama
adımlarını gerçek komutlarla verir; `dil dene` koşulmayan testleri bildirir.
Açık: herkese açık registry ve metadata üretim aracı (ayrı karar), dışarıdan
bir geliştiricinin rehberi yardımsız izlemesi.

## K-442 — Makine okunur dil referansı

**Durum: KAPALI.** [Markdown](zee-dil-referansi.md) ve
[JSON](zee-dil-referansi.json) referansı `scripts/dil-referansi.py` ile
kaynaklardan üretilir; CI güncelliği denetler. Referansın üretilen kod
başarısına etkisi ölçülmedi.

## K-440, K-441 — Çekirdek dökümü ve yamalı bağımlılık denetimi

**Durum: KAPALI.** Anahtar taşıyan süreç çökme dökümü bırakmaz; GB-174 ve
GB-177 gerekçeli kabule geçti. Yamalı `postgres-protocol` üst sürümü her
güvenlik kapısında RustSec ile, günlük koşuda yeni sürüme karşı denetlenir
(GB-200, [bakım adımları](tedarik-zinciri.md#yamalı-bağımlılık-bakımı-k-441)).

## K-438, K-439 — Açılışta anahtar denetimi ve parametre adı önerisi

**Durum: KAPALI.** Ürün geri bildiriminin iki maddesi. Üretim profili eksik ya
da biçimsiz uygulama parolası anahtarıyla başlamaz (çıkış 2); iyelikli
parametre adında A001 çalışan yazımı gösterir. Kanıt: `dosya_yaniti_testi`
(gerçek `dil` süreci) ve `parametre_baglama_adi_testi`.

## K-437 — Tanınmayan PostgreSQL türünde kilitlenme

**Durum: KAPALI.** K-435 bulgusu, GB-199. Enum gibi yerelde bilinmeyen türde
sütun seçen çok parçalı okuma sonsuza dek bekliyordu; artık sonucun boyundan
bağımsız olarak "Metin değil" hatası döner ([ADR-060](../adr/060-postgresql-adaptor-siniri.md)).
Kanıt: `regression/runtime/postgresql-ozel-tur-kilidi.dil` (gerçek `dil`
süreci), `oturum_fuzz_testi` ve gerçek PostgreSQL 16 denemesi.

## K-435 — Oturum fuzz hedefleri: posta akışı, PostgreSQL teli, TLS oturumu

**Durum: SÜRÜYOR.** Üç hedef, tohum korpusu ve stable yeniden oynatma hazır
([rehber](fuzzing.md)); ilk bulgu K-437 ile kapandı. Hedefler
günlük koşuya ve RC kapısına birlikte girdi (on üç hedef). 10 Aralık
2026 yerel ASan denemesi (macOS arm64, hedef başına 15 dakika) bulgusuz:
`posta_akisi` 3.862.854, `postgresql_teli` 13.761.482, `tls_oturumu` 1.863.686
koşu. `tls_oturumu`nun ilk denemesi SIGPIPE ile yarıda kaldı ve sayılmadı; hedef
sinyali artık `dil` ikilisi gibi yok sayar. Kalan: ilk temiz günlük koşu. Kapsam dışı: soket reaktörünün
zamanlama davranışı (gerçek süreç testlerinde) ve veritabanı TLS'i (native-tls).

## K-436 — Sürüm/araç zinciri kimliği ve kullanıcı README'si

**Durum: KAPALI.** Kaynak: 10 Aralık 2026 dış incelemesi, ZEE-A01 ve ZEE-A02.
README 0.8.0-dev/v0.7.0 diyordu; gerçek 1.0.0-dev ve v1.0.0-rc.2. Karşılaştırma
betiği depo kökünden koştuğu için 24 Kasım'dan beri sabit 1.93.1 yerine
makinenin varsayılan 1.98.1 sürümüyle ölçtü; betik artık sabit zinciri zorlar,
eski satırlar değişmez. README'deki iç kabul kayıtları aynen
[kabul geçmişine](kabul-gecmisi.md) taşındı. README sürümü,
sabit Rust zinciri ve son yayımlanmış etiket `dokuman_tazelik_testi` ile
kaynağa eşlenir. Sabit zincirle ilk karşılaştırma satırı `00f72efb` üzerindedir;
ölçüm sırasında makinede başka süreçler de çalışıyordu, sayılar gözlemseldir.

## K-434 — V1 üçüncü sürüm adayı (v1.0.0-rc.3)

**Durum: SÜRÜYOR — aday yayımlandı (10 Aralık 2026), son V1 kapıları açık.**
Proje sahibi onayıyla etiket `63be6e2115070e6c5d6316cc5677821f508cae11`;
derleyici `1.0.0-dev`. Aynı temiz kaynakta on ASan hedefi, iki Miri grubu ve
`guvenlik-kapisi.sh --surum-adayi` geçti (RC paketi `d1632795…2307`, tam test
1644/0/36). `surum-adayi` 48538991070 üç platform imzalı ön-sürümü yayımladı;
`kurulum-tatbikati` 48538991086 yeşil. İlk deneme kaynağı `804c67e2` aday
olmadı; geçersiz ilk kapı koşusuyla birlikte [kayıtta](fuzz-rc.md). Son `v1.0.0`
için P27, P29, bağımsız güvenlik incelemesi ve kısmi ürün kapıları açık.

## K-420 — V1 ikinci sürüm adayı (v1.0.0-rc.2)

**Durum: SÜRÜYOR — aday yayımlandı (27 Kasım 2026), son V1 kapıları açık.**
Proje sahibi kararıyla (27.11, "hepsini sırayla yap") etiket
`106d939cf6ff8a64d01873fabae3f88afd327726`; derleyici `1.0.0-dev`. Aynı
temiz kaynakta `guvenlik-kapisi.sh --surum-adayi` dış RC kanıt paketiyle
(`385cb0b5…77a1`, sekiz ASan hedefi + iki Miri grubu; ADR-124) geçti,
tam test 1583/0/36; `tani_kalitesi`, `spec_drift`, `faz_test_matrisi`,
`islev_egilimi` temiz. `surum-adayi` 46011821702 üç platform imzalı
paketleri GitHub ön-sürümü olarak yayımladı; kurulum tatbikatı, tedarik ve
açık depo yeşil. Etiket üzerindeki `dil` koşusunda Windows
`kalici_rate_limit_paralel_artisla_esigi_deldirmez` yavaş diskte 5 sn
yazma kilidine takıldı (aynı kaynak master'da yeşil); başarısız iş yeniden
koşuldu. Sürüm notu [docs/surumler.md](surumler.md). Son `v1.0.0` için P27,
P29 ve kısmi ürün kapıları açık. Sonraki RC adayı on hedefli RC kapısını
(K-418/K-419) aynı SHA'da ister.

## K-323 — İstek başına kaynak yalıtımı ve doğrusal metin birikimi

**Durum: KAPALI.** Harici bir web ürününde saha bulgusu: rotada C023/C024
worker'ı düşürüyordu → istek düzeyinde 503, worker yaşar (spec/24, GB-121).
`x x ile y olsun` yerinde büyür, heap zarfından yalnız kapasite artışı düşer
(ADR-033 iade-yok korunur); C024 önerisi liste + `birleşmişi`. Kanıt
`web_testi`, `kaynak_sinirlari_testi`, regression `istek-butcesi-yalitimi` ve
`kendine-metin-ekleme-dogrusal`.

## K-324 — Web rotasında istek-yerel hata sınırı ve operatör günlüğü

**Durum: KAPALI.** RFC-0035/ADR-157: rotada C000 dışı her tanı istek-yerel
(taslak geri alınır; 503/504 aynı, diğerleri sabit gövdeli 500), worker yaşar
(GB-122); istek düzeyi tanılar iç `GirdiCikti::istek_tanisini_gunlukle` ile
kaçışlanmış tek stderr satırına düşer, IO izine girmez (GB-123). Kanıt
`web_testi`, `web_cok_surec_testi`, `io_izi_testi`, regression
`rota-hatasi-yalitimi`.

## K-326 — 14–17 Ekim belge geçmişinin anonimleştirilmesi

**Durum: KAPALI.** Açık depo kapısının tam tarihçede bulduğu 11 konum
(sunucu adı, sunucu kök dizini örnek yolları) tek geçişli yeniden yazımla güncel anonim
karşılıklarına çevrildi; regression/beyan SHA'ları yeni soya bağlandı,
ölçüm kayıtları özgün SHA'yı eşlemeyle korur (GB-124, ADR-087). Kanıt:
[K-326 kaydı](incelemeler/k326/README.md), `acik-depo-test.py`,
`dogfood_karsilastirma_testi`.
## K-327 — Yanıt yazımı sırasında istemci kopması worker'ı düşürmez

**Durum: KAPALI.** ADR-157 eki: zee-cekirdek talebi W1 (P0). Büyük yanıtın
yazımında RST/EPIPE C022 ile worker'ı sonlandırıyordu (GB-126). Yazım hatası
artık istek kapsamlı: çerez/oturum commit'i geri alınır, tek stderr satırı
(`zee-web istemci yanıt sırasında koptu: …`), `final_write_errors` metriği,
bağlantı izni iade, worker sonraki isteği alır. Kanıt `web_cok_surec_testi`
(2 MiB + RST, 100 ardışık kopma, izin/RSS sızıntısı yok), regression
`yanit-yazimi-kopmasi` (`native-web-kopma`). Talepteki W2 (süreç içi
eşzamanlılık), W3 (rota önbellek başlığı) ve W4 (açılışta tek sefer) ayrı
karar/PR'larla kapandı: W2 K-336'da, W4 K-337'de (ADR-161), W3 K-335'te
(ADR-160).

## K-328 — rustls-webpki/webpki-roots RustSec yükseltmesi

**Durum: KAPALI.** 20 Ekim'de yayımlanan RUSTSEC-2026-0382 (rustls-webpki
0.103.15) ve RUSTSEC-2026-0381 (webpki-roots 1.0.9) güvenlik kapısının
advisories adımını kırıyordu. Compiler ve fuzz kilitlerinde rustls-webpki
0.103.16, webpki-roots 1.0.10; ignore yok (GB-125, ADR-038). Kanıt:
`guvenlik-kapisi.sh --surekli`, `offline-vendor-denetle.sh`.
## K-329 — Ayrı bağlama noktaları arasında atomik taşıma (EXDEV)

**Durum: KAPALI.** ADR-061 eki: zee-cekirdek talebi W5 (P1). `atomik_tasi`
yalnız `rename` kullandığından systemd `ReadWritePaths=` ile ayrı bind mount
edilen `.zee/yuklemeler` → `medya` taşımaları EXDEV ile C013 veriyordu.
Rename `CrossesDevices` döndürürse hedef klasöründe geçici kopya + metadata +
fsync, aynı klasörde atomik adlandırma, klasör fsync, en son kaynak silme;
hata yolunda yarım dosya ya da çift kopya kalmaz. Açılış öz-sınaması
gerekçeyle reddedildi. Kanıt: `kalici_dosya::yasam_dongusu` birim testleri
(EXDEV enjeksiyonu, Linux `/dev/shm` gerçek sınır), regression
`aygitlar-arasi-tasima` (`native-dosya-exdev`).

## K-330 — Proje başına oturum ömrü ve kayar yenileme

**Durum: KAPALI.** ADR-158: ürün G (mini ERP, `dogfood/urun-g`) talebi.
Kimlikli oturum mutlak 30 dakikada bitiyordu. `proje.dil`
`oturum_ömrü_saniye` (300–2592000 sn) ve `oturum_kayar` alanları eklendi;
kayar kipte her kimlikli istek geçerliliği `şimdi + ömür`e taşır ve çerez
Max-Age'ini yeniler, oluşturmadan 30 günlük mutlak tavan aşılmaz, anonim
oturum ve çıkış değişmez (GB-128). Kalıcı ortak depo restart/çok worker
paylaşımını zaten sağlıyordu; düzeltme gerekmedi. Kanıt: `web_guvenligi`
birim testleri, `proje_testi`, `web_cok_surec_testi::kayar_oturum_*`.
Hermetik `dil dene` adaptörü de proje ayarını uygular (18 Kasım 2026,
ADR-158 eki): `proje_testi::dene_hermetik_adaptoru_proje_oturum_omrunu_uygular`,
`web_testi::hermetik_adaptor_proje_oturum_omrunu_kayar_ve_mutlak_uygular`.

## K-331 — ctutils RustSec yükseltmesi

**Durum: KAPALI.** 28 Ekim'de yayımlanan RUSTSEC-2026-0385 (ctutils 0.4.2:
sabit zamanlı olmayan maske üretimi ve `u128` karşılaştırmaları) güvenlik
kapısının advisories adımını master dahil bütün dallarda kırıyordu. Compiler
ve fuzz kilitlerinde ctutils 0.4.6; ignore yok (GB-127, ADR-038). Kanıt:
`guvenlik-kapisi.sh --surekli`, `tedarik` iş akışı.

## K-332 — Reddedilen binary yüklemenin geçici dosyası

**Durum: KAPALI.** ADR-061 eki, GB-129 (yüksek). zee-cekirdek 1.18.0 açık CV
rotası sınamasında CSRF'siz octet-stream isteğinin 403 aldığı hâlde tam
gövdeli `.parca` bıraktığı görüldü; doğrulamada 404, sahte oturum, kısa gövde
ve taşımayan rota da dosya bırakıyordu. Geçici dosya artık isteğe ait Drop
korumasıyla istek sonunda silinir; `GET`/`HEAD` dışındaki yükleme CSRF
başlığı ve oturum çerezi olmadan gövde okunmadan 403 alır. Kanıt:
`web_yukleme`/`main.rs` birim testleri, regression
`reddedilen-yukleme-parcasi` (`native-web-yukleme`). Süreç istek ortasında
ölünce kalan yetim `.parca` artık runtime'ca süpürülür (18 Kasım 2026,
ADR-061 eki, GB-132): açılışta ve en sık 5 dakikada bir yalnız runtime adlı,
15 dakikadan eski dosyalar; canlı yükleme yaşla, kilitsiz korunur. Kanıt:
`web_yukleme` birim testleri, regression `yetim-yukleme-parcasi`.

## K-333 — Yüklenen dosyanın ilk baytlarını okuma (içerik imzası)

**Durum: KAPALI.** ADR-159/RFC-0036: zee-cekirdek (exact `e8beb39`)
oturumsuz CV yükleme rotası imzayı kabul anında denetleyemiyordu; dilde ikili
bayt okunamıyordu. `yol dosyasının ilk N baytını onaltılık okumayı dene` →
`Metin sonucu` (küçük harf, 1 ≤ N ≤ 64, dosya kısaysa olan kadar,
`dosya-okuma`, sha256 ile aynı yol sınırı, C013, IO izi
`dosya_ilk_baytlari`). İçerik türü döndüren alternatif tür listesini dilin
sözü yapacağı için reddedildi (GB-130). Kanıt: `proje_testi::dosya_imzasi_*`,
`dosya_yasam_dongusu_testi::ilk_baytlar_*`, `io_izi_testi`, dogfood
`zee-cekirdek/dosya-imzasi`. Açık: ürün rotasının bağlanması ve
`basvuru_e2e.sh` 415 adımı ürün tarafında; tam gövdeli CSRF reddinin `.parca`
bırakması K-332'de kapandı.

## K-334 — Açık depo kapısı HMAC ve iz temizliği

**Durum: AÇIK (aşama 1 ve tarihçe yeniden yazımı tamam; GitHub destek teyidi bekler).** ADR-087 eki, GB-131: 17.11.2026 dış taraması
tuzsuz SHA-256 politika listesini sözlükle çözdü. Aşama 1: politika v2
anahtarlı HMAC-SHA256 (`ZEE_ACIK_DEPO_ANAHTARI` sırrı, depo dışı özel liste,
`key_id`, fork PR'ında açık ATLANDI), iç koşucu/önizleme adları ve canlı
envanter cümleleri genelleştirildi, noreply yazar kuralı. Kanıt:
`scripts/tests/acik-depo-test.py` 18 vaka, `guvenlik_kapisi_testi`. Aşama 2:
275 commit yeni SHA aldı ([K-334 kaydı](incelemeler/k334/README.md),
eşleme `docs/incelemeler/k334/sha-esleme-v1.tsv`). Açık: GitHub PR
ref/önbellek destek teyidi.

## K-336 — Resmî çok işçi web profili (zee-cekirdek W2)

**Durum: KAPALI.** ADR-161/RFC-0038: işçi istekleri sıralı işliyordu; ürün
ölçeği elle açılan ayrı portlu süreçlerle alıyordu. `dil çalıştır --web-proxy …
--web-worker-port P --web-isci-sayisi N [--web-saglik-port S]` yönetici süreci
`127.0.0.1:P`'yi bir kez bağlar ve N işçiye devreder (pre-fork; SO_REUSEPORT,
relay ve süreç içi iş parçacığı yok). Çöken işçi yeniden başlar, SIGTERM
boşaltılarak iletilir, yönetici kaybolursa işçiler çıkar, loopback
`/saglik`. Windows'ta çıkış 2 (açık sınır). Kanıt:
`web_cok_surec_testi::isci_grubu_*` (tek süreçle aynı 21 adımlık
oturum/CSRF/oran dizisi, yönetici SIGKILL, geçersiz birleşimler),
`web_isci_grubu::tests`, ölçüm [K-336](incelemeler/k336/README.md) (4 işçi,
eşzamanlılık 4 / tek istek ≥ 3,5×). GB-133.

## K-348 — Windows'ta yarım kalmış atomik değiştirme

**Durum: KAPALI.** ADR-032 eki, GB-139. `ReplaceFileW` iki adımlıdır; yazar arada
ölürse hedef yok, eski bütün `.<ad>.zee-gecici-*.zee-yedek`te kalıyordu
(Windows CI'da öldürülen yazarların 16/400'ü). Okuyucu dosyayı bulamıyor,
sonraki ekleme önceki satırları siliyordu (K-346 çok süreç regresyonu
Windows'ta aralıklı `ortak.txt` yok ile düştü). Yazma kilidini alan her işlem
hedef yoksa en yeni yedeği geri koyar, eş geçici ve bayat yedekleri siler;
kilitsiz okuyucu yedeği paylaşımlı kilitle okur; silme bayat yedekleri
temizler. Kanıt: regression `coken-degistirme-kurtarma`
(`native-coken-degistirme`, Windows), `kalici_dosya::yasam_dongusu::tests`,
`kaynak_sinirlari::yarim_degistirme::tests`, Windows CI 600 öldürme turu
(kurtarılamayan 0) ve K-346 regresyonu 25 tekrar. Açık sınır: zee dışı silme
ile ikinci adım sonrası ölen yazarın bayat yedeği aynı anda.

## K-355 — Ürün H (e-posta sunucusu) dogfood kaydı

**Durum: KAPALI.** `docs/dogfood-projeleri-v1.tsv` `urun-h` satırı (exact
harici köken `91fcfc76a81f08b7551bf0e78c35c972d376e695`) ve depo içi kanıt
kökü [`dogfood/urun-h`](../dogfood/urun-h/README.md): dört korpus vakası
(S036 dinleyici, S040 `\r` kaçışı, yerel ayarlı `MAİL`, ürünün elle ASCII
katlama çözümü). Ürünün on sürtünmesi K-164 kataloğuyla karşılaştırıldı
(K-355/F001–F010, karar günlüğü); dört yeni, altı tekrar; gerçek compiler
hatası yok, compiler değişikliği yok. RFC-0039 freeze kapısının 1–2.
adımını karşılar; alt RFC'ler bu kökü kanıt olarak anar.

## K-356 — Metin kaçış kümesi (`\t`, `\r`)

**Durum: AÇIK (tasarım).** Kaçış kümesi `\"`, `\\`, `\n` (K-036); eksik kaçış
üç üründe tekrar etti: K-164/F011 ve K-179 `\t` (ham sekme ya da `|` ayracı),
K-355/F004 `\r` (çıplak CR denetimi). Sözcükleyici değişikliği olduğu için
syntax freeze sonrası RFC adayı; ağ girdisinde CR reddi ayrıca RFC-0039
katman A çalışma zamanı değişmezidir.

## K-357 — Listede `içermeli` doğrulaması

**Durum: AÇIK (tasarım).** `içermeli` test doğrulaması listede T022 verir;
iki üründe tekrar (K-164/F004, K-355/F005). Ürünler listeyi tek metne
birleştirip arıyor. Freeze sonrası RFC adayı.

## K-358 — Boş koleksiyon değerinin türü

**Durum: AÇIK (tasarım).** Türü somutlaşmamış boş koleksiyon açık imzalı
işleme verilemiyor (T017): boş sözlük K-164/F005, boş liste argümanı
K-355/F008. Boş senaryo testi yazılamıyor; ürünler tek öğeli değerle
geçiştiriyor. Freeze sonrası RFC adayı (spec/04 K-045 sınırı).

## K-359 — Örtük çoğul döngü kaynağı

**Durum: AÇIK (tasarım).** `her X için` kaynağı yalnız `X`'in örtük çoğulu
(`Xler`) adıyla aranır (A003); üç üründe ad seçimini zorladı (K-164/F015,
K-179/F001, K-355/F007). Açık kaynaklı döngü biçimi ya da `zee-tr-2`
çoğul türetimi freeze sonrası RFC adayıdır.

## K-398 — Parametre bağlama adı sözlük köküne bağlanır (ZM-F030, ADR-175)

**Durum: KAPALI (25 Kasım 2026).** Kaynak: etkin dogfood ürünü `urun-h`
(ZeeMail) sürtünmesi ZM-F030, iki kez bildirildi (23 ve 24 Kasım; ürün commit
`a180e0c`, `imap/kaynak/ana.dil` `kalıbı` yerine `deseni`); aynı sınıf
`kanit-ozeti` K-164/F006 olarak korpustaydı. Kullanıcı onayı 25 Kasım 07:55,
önerilen düşük riskli yol: profil çıktısı değil bağlama adı seçimi değişir.
Freeze sınıfı `dogfood-change`.

**Karar ([ADR-175](../adr/175-parametre-baglama-adi-sozluk-koku.md),
[spec/03](../spec/03-adlar-ve-kapsam.md)).** `kalıbı al` → `kalıp`,
`belirteci` → `belirteç`, `eşiği` → `eşik`, `adedi` → `adet`, `içeriği` →
`içerik`, `ucu` → `uç`, `metni` → `metin`: `morfoloji::baglama_koku`
sözlüksüz kurallarla kökü türetir, ayrıştırıcı onu yalnız yazımın `zee-tr-1`
aday kümesindeyse seçer. Profil, aday kümesi ve uyumluluk kaydı değişmez.
Eski yumuşamış yazım (`kalıb`, `kalıb … olsun`) yalnız parametre için aynı
sembole çözülür; sözlük köküne farklı türde atama önerili T002, kökle yeniden
atanmış parametreye eski yazımla başvuru A002.

Ölçüm: ZM-F030'un yedi adı ve 50 benzer adın aday kümesi; 1 773 dosyalık
korpusun (depo + 21 yerel proje + ZeeMail) 19 450 parametre satırının 752'si
(53 ad) yeni köke bağlanır; eski/yeni `dil denetle` farkı yalnız F006 (A001 → başarı).

Kanıt: `parametre_baglama_adi_testi.rs` (yedi olumlu/olumsuz vaka, profil
parmak izi), regression `checker/parametre-sozluk-koku` ve
`checker/parametre-eski-yazim-belirsiz`, dogfood `zm-f030-yumusak-parametre`
(urun-h) ve F006 beklentisi (kanit-ozeti).

Açık: iki adımlı geri çevrim (`kaybı`, `kaydı`), `l`/`m` sonlu ünlü düşmesi
(`şekli`, `ismi`), `kt`/`fs`/`hs` kümeleri ve iyelik+belirtme çakışması
(`ip_adresini`); sözlük ya da `zee-tr-2` ister.

## K-419 — `dkim_anahtari` fuzz hedefi ve RSA bileşen denetimi (RFC-0044 B2b, ADR-177, GB-184)

**Durum: KAPALI (27 Kasım 2026).** Kaynak: K-390 "Açık (bu PR'da
kapanmıyor)" satırındaki "DKIM anahtarı fuzz hedefi" maddesi; GB-174 açık
cümlesi, ADR-177 ve spec/31 §3 AÇIK maddesi. K-418 incelemesi K-411
`x509_spki` hedefinin yalnız `ag_satiri::x509::spki_dilimi`'ni yürüttüğünü,
DKIM `p=` anahtarını okuyan `dkim_kripto::AcikAnahtar` / `rsa_acik_anahtari`
DER okuyucusunu (`der_oge`) hiçbir hedefin kapsamadığını doğrulamıştı. Freeze
sınıfı security sertleştirmesi + bugfix; dil yüzeyi, grammar, tanı kodu, CLI
ve dil::api::v1 değişmedi, yeni bağımlılık yok.

Hedef `compiler/fuzz/fuzz_targets/dkim_anahtari.rs`: ilk bayt algoritma ve
kip seçer (ham DER `ayristir` / `p=` metni `base64ten`). Kâhin
`compiler/tests/ortak/dkim_anahtari_kahini.rs`: ayrı yazılmış X.690 referans
okuyucusu ve ring 0.17.14'ün RSA anahtar kabulüyle kabul/ret, ret türü,
`anahtar_biti` ve saklanan PKCS#1 baytları birebir; kabul edilen RSA 1024–4096
bit, SPKI ve çıplak biçim eşdeğer, sahte imza paniksiz `fail`; Ed25519 yalnız
32 bayt. Kararlı oynatma `compiler/tests/dkim_anahtari_fuzz_testi.rs` (24
tohum + 6.000 bozulmuş girdi). Günlük `fuzz.yml` matrisinde (`azami_girdi`
4097); korpus artefakt doğrulayıcısı hedefi tanır.

**Bulgu (GB-184, düşük):** okuyucu açık üssü yalnız boş olmamakla, modülü
yalnız pozitif en kısa INTEGER olmakla sınıyordu; ring'in çözemediği
kanonik olmayan/negatif/sıfır/1/çift/2^33 − 1 üstü üs ve çift modül geçerli
anahtar sayılıyor, doğru imza sessizce `doğrulandı=yanlış` dönüyordu (spec/31
§3: çözülemeyen anahtar `anahtar_bozuk`). Düzeltme `rsa_acik_anahtari`'da ring
kabulüyle aynı bileşen denetimi; regresyon `dkim-anahtari-kanonik-olmayan-us`,
`posta_kimligi_testi::ring_disi_rsa_bileseni_c034_anahtar_bozuk_reddidir`,
`dkim_kripto::testler::rsa_bilesenleri_ring_kabulune_uyar`. spec/31 §3
ZORUNLU maddesi bileşen kuralını açıkça yazar.

**RC kapısında (27 Kasım 2026):** kullanıcı kararıyla `dkim_anahtari` RC fuzz
kapısına alındı (AGENTS.md RC listesi, `guvenlik-kapisi.sh`, `fuzz-rc.yml`,
`rc-kampanyasi.py`, `rc-kaniti.py`; `max_len` 4097, gecelik matrisle aynı);
27 Kasım gecelik koşusunda (`4669726a`) yeşildi. Kapı `psl` ile birlikte on
hedefe çıktı; dış pakette kural sürümü `zee-local-asan-miri-campaign-2` /
`zee-rc-fuzz-hedefleri-10`, eski sekiz hedefli kanıtlar kendi kaynak
commit'lerinin kapısıyla geçerli kalır (ADR-177 RC eki, `docs/fuzz-rc.md`).
On hedefli RC kampanyası bu değişiklikte koşulmadı; sonraki RC adayında koşulur.

## K-418 — `psl` fuzz hedefi (RFC-0044 B1b, ADR-177)

**Durum: KAPALI (27 Kasım 2026).** Kaynak: K-390 "Açık (bu PR'da
kapanmıyor)" satırındaki "`psl`/DKIM anahtarı fuzz hedefleri" maddesinin
PSL kısmı; GB-174 açık cümlesi. Freeze sınıfı security sertleştirmesi; dil
yüzeyi, grammar, tanı ve CLI değişmedi, compiler/src değişmedi, yeni
bağımlılık yok. Güvenilmez girdi e-posta başlığından gelen
`<ad> alanının kurumsal alanı` adıdır (DMARC hizalaması). Hedef ilk baytla
kip seçer (örnek publicsuffix.org listesi ya da girdideki küçük liste);
kâhin `compiler/tests/ortak/psl_kahini.rs`: etiket etiket yürüyen ayrı
yazılmış referansla ayrıştırma kabulü, kural/yok sayılan satır sayısı ve
kurumsal alan eşitliği; spec/31 §2 değişmezleri (sonuç boş ya da
olağanlaştırılmış adın nokta sınırındaki küçük harfli soneki, geçersiz ad →
boş, eşgüçlülük, harf ve tek son nokta bağımsızlığı). Kararlı oynatma
`compiler/tests/kamu_son_ekleri_fuzz_testi.rs` (10 tohum + 3.000 üretilmiş
girdi). Günlük `fuzz.yml` matrisinde (`azami_girdi` 16384); korpus
artefakt doğrulayıcısı hedefi tanır.

**RC kapısında (27 Kasım 2026):** kullanıcı kararıyla `psl` RC fuzz kapısına
alındı (`max_len` 16384, gecelik matrisle aynı); ayrıntı ve tarihsel kural
K-419 kapanış notundadır.

**DKIM anahtarı tarafı açık kalır (doğrulandı):** K-411 `x509_spki` hedefi
TLS uç sertifikasından SPKI çıkaran `ag_satiri::x509::spki_dilimi`
yürüyücüsünü kapsar; DKIM `p=` anahtarını okuyan
`dkim_kripto::AcikAnahtar::ayristir` / `rsa_acik_anahtari` ayrı bir DER
okuyucusudur (`der_oge`) ve hiçbir fuzz hedefi onu yürütmez (yalnız 20.000
bozulmuş SPKI birim testi). Bu nedenle K-390'daki "DKIM anahtarı fuzz
hedefi" maddesi açık kalır (sonradan K-419 ile kapandı).

## K-412 — `kodlama` fuzz hedefi RC kapısında (RFC-0043, ADR-167)

**Durum: KAPALI (26 Kasım 2026).** Kaynak: kullanıcı isteği; RFC-0043
Dilim 1 uygulama sırası madde 2 ve Dilim 1/2 açık kalemi. RC fuzz
kapısının sekizinci hedefi (merkez kararı: ZeeMail'de ağdan gelen
MIME/QP/AUTH girdisinin çözücüleri). Yeni bağımlılık yok; kâhin sözleşme
değişmezleridir (`compiler/tests/ortak/kodlama_kahini.rs`): tek satır/MIME/
satırlı gidiş-dönüş, katı çözücüde tek kanonik yazım, tavan, QP büyümemesi,
`utf8_coz` ↔ std, satırlı pencere ↔ dilim. Stable replay
`compiler/tests/kodlama_fuzz_testi.rs` (9 tohum + 1.200 üretilmiş girdi).
compiler/src değişmedi.

İlk bulgu: satırlı pencere değişmezi K-396 hatasını yakaladı (b ≡ 55, 56
mod 57, K ≥ T) → ayrı iş K-414 (GB-183); K-412 dalı K-414'ün üstündedir.
RC kampanyası (30–60 dk ASan, nightly) bu işte koşulmadı; sonraki RC
adayında sekiz hedefle koşulur (27 Kasım 2026'dan beri kapı on hedeflidir,
bkz. K-419).

## K-415 — `dil dkim-denetle` işletim komutu (aday)

**Durum: BEKLİYOR — aday; gerçek ürün ihtiyacı yok.** Kaynak: ADR-174 açık
maddesi "`dil dkim-denetle` adayı". ZeeMail 26 Kasım 2026 yanıtı: "sürtünme
değil, kolaylık; öncelik vermeyin". Core freeze altında yeni CLI komutu
(K-167 uyumluluk yüzeyi) dogfood ihtiyacı olmadan açılmaz; kullanıcı kararı
(26.11.2026) backlog'a aday olarak yazmaktır.

Tasarım notu (açılırsa):
- `dil dkim-denetle [proje]` kaynak yürütmeden `dkim_anahtarları`
  anahtarlarını yükler ve K-413'ün `dns_kaydini_denetle` mantığını çağırır.
- Anahtar başına durum satırı basar: `eşleşti`, `uyuşmuyor`, `iptal`,
  `kayıt_yok`, `denetlenemedi`, `dns_yok`.
- DNS'e konacak `<s>._domainkey.<d>. IN TXT` kaydını en çok 255 baytlık
  parçalarla basar. RSA'da `p=` SPKI'dir; özel anahtar ve credential yolu
  basılmaz.
- Çıkış kodları: 0 hepsi eşleşti ya da `dns` yok; 1 uyuşmuyor/iptal;
  3 kayıt yok ya da denetlenemedi; 2 kullanım/yükleme hatası. spec/31'de
  normatif tablo olarak yazılır.

## K-413 — Açılışta yayımlanmış DKIM anahtarı denetimi (ADR-174 §9)

**Durum: KAPALI (26 Kasım 2026).** Kaynak: kullanıcı isteği; ADR-174 açık
maddesi, RFC-0044 B3 "Açılış denetimi". Freeze sınıfı `correctness`
(bildirilen ve yayımlanan anahtarın uyuşmaması teslimde sessiz DKIM fail ve
DMARC reddi). `dkim_anahtarları` + `dns` varsa açılışta her anahtarın
`<s>._domainkey.<d>` TXT kaydı sorulur; uyuşmazlık ve iptal yalnız o anahtarı
devre dışı bırakır (imza C034 `anahtar_dns_uyuşmuyor` / `anahtar_iptal`,
süreç çalışır; ZeeMail çok kiracılı DoS geri bildirimi), kayıt yokluğu ve DNS
hatası uyarı. Yeni proje alanı, tanı kodu ve kalıp yok.
Kanıt: `dkim_imza.rs` (anahtar kaydı ayrıştırma ve eşleme birimi),
`dkim_imza_testi.rs` (gerçek süreç + loopback sahte çözücü: Ed25519 ve RSA
SPKI `p=` eşleşmesi, uyuşmazlık, iptal, kayıt yok, SERVFAIL; iki anahtarlı
depoda yalnız uyuşmayanın devre dışı kalması).
## K-411 — `dkim_imza_girdisi` ve `x509_spki` fuzz hedefleri RC kapısında (ADR-174, ADR-173)

**Durum: KAPALI (26 Kasım 2026).** Kaynak: kullanıcı isteği; ADR-174
(K-397 Dilim 2) aday fuzz hedefi. RC fuzz kapısının altıncı hedefi; kanonik
gövde özetleyicisi ve imza kâhini denetimi her RC adayında 30–60 dakika
AddressSanitizer altında. Kâhin değişmezlerdir (parça sınırı ve LF/CRLF
bağımsızlığı, kâhin denetiminin tutarlılığı); ortak denetim
`compiler/tests/ortak/dkim_ozellikleri.rs`, stable korpus replay
`dkim_imza_testi.rs` (tohum başına 2.000 bozulmuş girdi). compiler/src
değişmedi.

İkinci hedef `x509_spki` (ADR-173, K-397 Dilim 1): TLS uç sertifikasından SPKI
çıkaran sınırlı DER yürüyücüsü, ayrı yazılmış referans DER okuyucusuyla
diferansiyel (`compiler/tests/ortak/x509_ozellikleri.rs`); korpus openssl
üretimi RSA/Ed25519 sertifikaları ve bozuk DER tohumları; stable replay
`giden_baglanti_testi.rs` (tohum başına 3.000 bozulmuş girdi, gerçek
sertifikada openssl `-pubkey` eşliği). RC kapısı yedi hedefli.
İlk yedi hedefli RC koşusu `b3b9d752`te yapıldı, `dkim_imza_girdisi` kâhin
hatasıyla kaldı (K-417).

## K-417 — RC fuzz bulgusu: `dkim_imza_girdisi` kâhininde FWS'li son `b=`

**Durum: KAPALI (26 Kasım 2026); sekiz hedefli RC koşusu `9c003fff`te
yeşil (yerel ve GitHub 45867659484).** Kaynak: `b3b9d752` üzerinde ilk yedi hedefli RC kampanyası
(K-411). GitHub `fuzz-rc` koşusu 45838195765'te `dkim_imza_girdisi`
57 saniyede `tests/ortak/dkim_ozellikleri.rs:47` iddiasında panik verdi:
kâhin girdinin `b=` ile bitmesini istiyordu, fuzzer `…; b\t=` üretti.
RFC 6376 §3.2 `tag-spec = [FWS] tag-name [FWS] "=" …` uyarınca adla `=`
arasında FWS geçerlidir ve `imza_girdisini_denetle` bunu doğru kabul eder;
hata ürün kodunda değil kâhindedir. compiler/src değişmedi, güvenlik
bulgusu değildir (GB yok).

Düzeltme: kâhin son `;` sonrası etiketin adının `b`, değerinin boş
olmasını (LF katlaması ve WSP atılarak) denetler. 430 baytlık crash girdisi
(SHA-256 `9d3cf17d…69cb8bc`) elle 91 bayta küçültülüp
`compiler/fuzz/corpus/dkim_imza_girdisi/son-b-fws.txt` tohumu olarak
eklendi. Kanıt: `dkim_imza_testi.rs::kahin_son_b_etiketinde_fws_kabul_eder`
(tohum, `b\t=`/`b \t= `/`b\n\t=` kabul, `bx=`/`b=x` ret, eski iddianın
tohumda kırıldığı) ve korpus replay. RC tarihçesine `b3b9d752` için yerel
ve GitHub satırları kırmızı `dkim` satırıyla birlikte yazıldı. RC kapısı
exact SHA'da bütün hedefleri ister (`scripts/guvenlik-kapisi.sh`; K-412 ile sekiz);
yalnız `dkim_imza_girdisi`'nin yeniden koşusu yetmez.

## K-416 — Gerçek alıcıda DKIM/DMARC kanıt yöntemi (RFC-0044 B3 kabul 2)

**Durum: yöntem KAPALI (26 Kasım 2026); kanıt satırı AÇIK (operatör
adımı).** Kaynak: kullanıcı isteği. [Runbook](dkim-alici-kaniti.md):
anahtar ve TXT kaydı elle (K-415 aday), yayım ve gönderim operatörde, ham
`.eml` özel depoda. `scripts/dkim-alici-kaniti.py` (stdlib, `-I`, ağsız)
alıcının en üstteki `Authentication-Results` başlığından dkim/spf/dmarc ve
hizalamayı okur, anonim satır üretir (`<kurum-alanı>`, `<seçici>`,
`.eml` SHA-256, zee SHA). Satır alan, adres, IP ve Received taşımaz.
Kayıt defteri [`dkim-alici-kanitlari-v1.tsv`](dkim-alici-kanitlari-v1.tsv)
boş başlar. Kanıt: `scripts/tests/dkim-alici-kaniti-test.py` (6 sentetik
`.eml` vakası, CI ubuntu). compiler/src değişmedi.

## K-397 — Giden TCP ve istemci STARTTLS; RFC-0044 B4a (ADR-173) ve B3 DKIM imzası (ADR-174)

**STARTTLS beklemesi kapalı (14 Aralık, GB-220).** Zincir sınırı
aşıldığında istemci TLS uyarısından sonra TCP bağlantısını kapatır.
`native_giden_zincir_siniri_esin_zaman_asimini_beklemez` yerel eşin
bağlantıyı önce kapatıp hatayı gizlemesini önler.

**Durum: Dilim 1 KAPALI (B4a, 25 Kasım 2026); Dilim 2 KAPALI (B3 DKIM imza ilkeli, ADR-174, 25 Kasım 2026).**
Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) `zeemail/disteslim` hizmeti;
ZeeOS'ta 25 kapısına çıkış yalnız bu hizmete açıktır, teslim motoru (SMTP
istemci durum makinesi, MX sırası, yeniden deneme, MTA-STS/DANE/TLS-RPT
kararı, DSN) Zee'dedir. Freeze sınıfı `dogfood-change`; gramer değişmedi,
iki contextual Sonuç kalıbı eklendi.

Dilim 1: `ağ_hedefleri` `tcp://<konak>:<kapı>` tam hedefi ve yalnız 25
kapısında `tcp://*:25` jokeri (yalnız public IP), `https://mta-sts.*` (443,
sabit `/.well-known/mta-sts.txt`, public IP). `"<ana>:<kapı>" adresine
bağlanmayı dene` tek çözümleme + fail-closed IP denetimi + denetlenen adrese
sabitleme; başarılı bağlantı görevin bağlantısıdır ve A2/A2c kalıpları onun
üzerinde çalışır (artık `ağ` ile de derlenir). Görev başına tek giden
bağlantı, süreçte 16, bağlanma ≤ 30 sn. `bağlantıda TLS istemcisi
başlatmayı dene "<ad>" ile` rustls istemcisi; PKIX sonucu `doğrulandı` /
`doğrulama_hatası` ile açık, SPKI/sertifika/zincir SHA-256'ları DANE için.
GB-172.

Kanıt: `yetkinlik/giden.rs` (7 birim: joker biçimi, SSRF aralıkları
`yerel-ağ` açıkken, kapı, tek çözümleme, karışık yanıt, mta-sts jokeri),
`ag_satiri/x509.rs` (3 birim: SPKI, bozuk/kesik/kanonik olmayan DER,
5000 rastgele çevirme), `giden_baglanti_testi.rs` (11 hermetik: SMTP
oturumu, açık doğrulama hatası ve yanlış SNI, SSRF, yeniden bağlama,
görev/dinleyici kuralı, yanıt enjeksiyonu, geçersiz SNI, T054, politika
sarmalayıcısı, IO izi replay'i, eşzamanlı görevler),
`giden_baglanti_surec_testi.rs` (5 gerçek süreç: rustls sunucusuna geçerli
zincir + SPKI openssl eşliği, yanlış SNI/kendinden imzalı/süresi dolmuş,
kök yokken bilinmeyen yayıncı, joker yerel adrese soket açmaz, düz bağlantıda
parça/aktarım/süreli okuma).

Dilim 2: `dkim_anahtarları "<alan> <seçici> <algoritma> <credential>"`
bildirimi (`kriptografi`, en çok 16, başka gizli adla çakışma P015);
anahtar açılışta K-339 ile okunur (PKCS#8 PEM, RSA 2048–4096 ya da Ed25519,
hata çıkış 2, tanı yalnız alan+seçici). `VERİ verisi için AD özel
anahtarıyla A olarak imzalamayı dene` → `b=`; imza kâhini önlemi (son alan
boş `b=`'li DKIM-Signature, `v=1`, `bh=`, `h=from`, `l=` yok, tek From ve
`d=` hizası, `i=`, `d=`/`s=`/`a=` bildirimle birebir) yorumlayıcıda ve
adaptörde. Tek kripto yüzeyi `ring` (`dkim_kripto` + `dkim_imza`); IO izi
`dkim_imzala` (ad, algoritma, girdi SHA-256'sı). ZM-F042 (ZeeMail 850d86b),
GB-177.
ZM-F046 (merkez kararı B): `YOL dosyasının BAŞ baytından KİP kipinde dkim
gövde özetini almayı dene` (akışlı simple/relaxed gövde kanonikleştirmesi
host'ta, LF/CRLF, 32 MiB, `veri:`/dosya yol kuralları; ZeeMail d6705f1,
gözlem cb047c5: 256 KiB üstü gövde).

Dilim 2 kanıtı: `dkim_imza.rs` (5 birim: etiketler, kâhin girdileri, tırnak/
yorumlu From, Ed25519 depo eşlemesi, bozuk PEM), `dkim_imza_testi.rs`
(8: Ed25519 imzası K-390 doğrulayıcısı ve openssl ile, RSA 2048/4096
openssl ile, 1024/4608 bit ret, kâhin C034, yetkinlik, IO izinde anahtar/girdi
yok + anahtarsız replay, proje bildirimi P015, gerçek süreç açılış yüklemesi
ve çıkış 2, credential dizini tercihi ve ortam çakışması; gövde özetinde
RFC 6376 kipleri, boş gövde, sondaki boş satırlar, WSP sıkıştırma, LF/CRLF
ve Metin ilkesi eşdeğerliği, baş ofseti, kip/CR/32 MiB reddi, yetkinlik, iz
ve gerçek süreçte 400 KB ham CRLF ileti) ve `dkim_kripto` kanonikleştirme
birimleri.

K-411 ile `x509_spki` ve `dkim_imza_girdisi` RC kapısına alındı
(26 Kasım 2026, ortak özellik denetimi `tests/ortak/dkim_ozellikleri.rs`,
korpus oynatma `dkim_imza_testi.rs`). Açılıştaki DNS `p=` eşlemesi K-413
ile tamamlandı (ADR-174 §9). Gerçek internette DANE/MTA-STS teslimi ve
`dkim=pass` kanıtı açık.

**B4b/B4c ürün göçü ve yerel kabul kapalı (Ürün H, 14 Aralık, GB-219).** Örtük MX için
K-390'daki yanıt bilgisi gerekir. [Ürün H örneği](../dogfood/urun-h/korpus/zm-r006-bos-mx.dil)
birbiriyle eşleşmeyen aday ve `enforce` ilkesi kullanır. AD'siz boş MX
ve doğrulanmış TLSA birlikte geldiğinde STS denetimi sürer, örnek
`STS ertele` yazar. Doğrulanmış NODATA halinde aynı ad için doğrulanmış
TLSA da varsa DANE denetimine geçer. NXDOMAIN, Null MX ve başka hedef
için aday seçmez. Kanıt `dns_surec_testi::dogrulanmis_tlsa_tek_basina_mx_kaniti_olmaz`.
[K-482](kararli-v1-kanitlari.md) ürün göçü ve 14 yerel teslim vakasını doğruladı. İnternet üzerinden teslim ve dış DNSSEC kanıtı açık. Kabul koşulları [RFC-0044 B4](../rfcs/0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md).

**B4c çapa yolu kapalı (ürün H, 14 Aralık, GB-223).** [ADR-173](../adr/173-giden-tcp-ve-istemci-starttls.md)
ile STARTTLS artık `dane_ta_sha256` ve `dane_ta_spki_sha256` alanlarında
yalnız istenen MX adı için doğrulanmış yolları döndürüyor.
[Ürün H örneği](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil) TLSA
`2 0 1` ve `2 1 1` eşleşmesini denetler. `giden_baglanti_surec_testi`
yerel test CA'sı, aracı, ilgisiz ve yetkisiz CA, yanlış ad, süresi dolmuş
yaprak, kopuk yol ve doğrulanmamış DNS yanıtlarında sonucu ve sokete
yazılan veriyi sınar. Eşleşme yokken yeni komut gönderilmez.
[Zincir sınırı](../regression/runtime/giden-tls-zincir-siniri.dil) aşılırsa
istemci eşin zaman aşımını beklemeden TLS hatası döndürür.
Gerçek ürünün teslimi ve yeniden deneme ilkesi açık.

## K-390 — DNS stub çözücü ve gelen posta doğrulaması (RFC-0044 B1, B2)

**Durum: AÇIK — B1a KAPALI (24 Kasım 2026), B1b + B2b KAPALI (25 Kasım
2026); B2a/B2c/B2d dil yüzeyi gerekmeden KAPALI (27 Kasım 2026, ürün Zee'de
çözdü); B2e açık.** Kaynak:
etkin dogfood ürünü `urun-h` (ZeeMail) güvenlik kapsamı (oltalama/BEC/MITM)
ve korpus ZM-R006/ZM-R007 (ürün commit `7f7b1fe`). Merkez kararı 23 Kasım
2026 "Sırayla aç". Freeze sınıfı `dogfood-change`; iki PR: B1 (DNS) ve B2
(A-R temizliği, SPF, DKIM doğrulama, DMARC, PSL).

**B1a kararı ([ADR-169](../adr/169-dns-stub-cozucu-ve-tel-bicimi-siniri.md),
[spec/31 §1](../spec/31-dns-ve-posta-kimlik-dogrulama.md)).** Yeni `dns`
yetkinliği + `dns_çözücü` (yalnız loopback) + `dns_dnssec "zorunlu"|"bilgi"`
(P015; `zorunlu` açılışta kök SOA AD=1 sınar, aksi çıkış 2). Yüzey ürün
reproducer'ının biçimi: `AD için MX|TXT|TLSA|adres kayıtlarını sorgulamayı
dene` → kayıt başına satırlı `Sonuç<Metin sözlük listesi>`; NXDOMAIN/NODATA
boş liste, geçici hata C033 (`tür`). Üretimde yeni crate yok: kendi sınırlı
`dns_teli` ayrıştırıcımız (unsafe yok, 64/128 kayıt, işaretçi yalnız geriye
≤ 16, TXT/TLSA ≤ 4 KiB, CNAME ≤ 8); `hickory-proto` yalnız dev/fuzz kâhini
(Zee ⊆ hickory, 40.000 bozulmuş paket); yeni `dns_yaniti` fuzz hedefi RC
kapısında. Stub: getrandom kimlik + rastgele kapı, eşleşmeyen paket atılır,
TC→TCP, 5 sn / son tarih kalanı, önbellek yok. IO izi `dns_sorgula`. GB-166.

Kanıt: `dns_teli.rs` birim testleri (sınırlar, SERVFAIL hiçbir yolda boş
değil, CNAME döngüsü), `dns_kahin_testi.rs`, `dns_testi.rs` (hermetik
çözücü, yetkinlik, P015, IO izi replay), `dns_surec_testi.rs` (gerçek `dil`
süreci + sahte UDP/TCP çözücü: eşleşmeyen paket, TC→TCP, SERVFAIL/bozuk/65
kayıt, zaman aşımı, `zorunlu` açılış sınaması), dogfood
`zm-r006-mx-sorgusu-yok` (K-390 öncesi S015).

**B1 → B4 MX yanıtı kapalı (K-397, 14 Aralık).** `AD için MX yanıtını almayı dene`
aynı sorgudan durum, doğrulama bilgisi, kanonik ad ve kayıtları verir.
NODATA (`kayıt_yok`) örtük MX adayıdır. NXDOMAIN (`alan_yok`) ve Null MX
(`0 .`) bu adayı üretmez. Liste sorgusunun boyu, C033 hataları ve
`dns_sorgula` izi korunur. Kanıtlar
`dns_testi::mx_yaniti_tek_sorguda_durum_dogrulama_kanonik_ad_ve_kayitlari_verir`,
`dns_surec_testi::bos_mx_durumu_ve_ad_biti_cozumde_kalir_zee_listesi_bostur`
ve `dns_testi::bos_mx_izi_durum_ve_dogrulamayi_birlikte_korur`.

B1'de `dil dene` statik bölge dosyası, gerçek unbound entegrasyon koşusu,
PTR, U-label ve sonraki RC için `dns_yaniti` 30–60 dk kampanyası açık.

**B1b + B2b kararı ([ADR-177](../adr/177-kamu-son-ekleri-ve-dkim-dogrulama-ilkeli.md),
[spec/31 §2–§3](../spec/31-dns-ve-posta-kimlik-dogrulama.md)).** Merkez kararı
(b) dogfood-minimal. PSL derleyiciye gömülü değil: `kamu_son_ekleri` +
`kamu_son_ekleri_özeti` (yalnız `dns` ile, P015), açılışta exact SHA-256,
aksi çıkış 2. `<ad> alanının kurumsal alanı` → Metin (geçersiz ad / kamu
son eki → ""), IO izi `kurumsal_alan`. DKIM doğrulama ilkeli
`<b> dkim imzasını <veri> verisi için <p> anahtarıyla <a> olarak doğrulamayı
dene` → `doğrulandı`/`algoritma`/`anahtar_biti`; rsa-sha256 (1024–4096,
SPKI/PKCS#1) ve ed25519-sha256 ring ile (rustls'in kilitli aynı sürümü, yeni
crate yok); rsa-sha1, kısa/uzun/iptal/bozuk anahtar, bozuk imza ve veride CR
yeni C034 `tür`. Kanonikleştirme Zee'de; Zee'de `\r` olmadığından veri LF'si
imza girdisinde CRLF; `<x> gövdesinin dkim gövde özeti` aynı kuralla CRLF'li
kanonik gövdenin SHA-256'sını `bh=` biçiminde (base64) verir (merkez kararı). Tek kripto yüzeyi `dkim_kripto` (K-397
imza tarafı aynı modüle). GB-174.

Kanıt: `kamu_son_ekleri.rs` (publicsuffix.org vektörleri, geçersiz ad, bozuk
kural, 20 000 rastgele ad), `dkim_kripto.rs` (algoritma, DER, LF→CRLF,
ed25519-dalek diferansiyel, 20 000 bozulmuş SPKI), `posta_kimligi_testi.rs`
(openssl 4.1 RSA 1024/2048/4096 SPKI+PKCS#1 ve Ed25519 vektörleri, 1023/4104
bit, rsa-sha1, C034 türleri, RFC 6376 gövde özeti vektörleri, kurumsal alan, yetkinlik, IO izi replay,
P015, gerçek süreçte özet uyuşmazlığı çıkış 2), dogfood
`zm-f043-dkim-dogrulama-yok` (K-390 B2b öncesi S015). Ürün kanıtı: ZeeMail
`uctan-uca-dkim.sh` 11/11 (dil dalı `df41636`; RSA-2048/1024 ve Ed25519
imzası Gelen'e; bozuk bh=/b=, iptal p=, olmayan seçici, rsa-sha1, imzasız
taklit 550 5.7.1; DMARC p=reject).

Açık (bu PR'da kapanmıyor, K-390 sonrası): `dil dene` PSL
yüklemesi, IDN kuralları, DMARCbis. `psl` fuzz hedefi K-418, DKIM anahtarı
(`p=` DER, `dkim_kripto`) fuzz hedefi K-419 ile kapandı (27 Kasım 2026;
günlük koşu, RC kapısı ayrı karar; K-419'un ilk bulgusu GB-184); K-411
`x509_spki` DKIM anahtar okuyucusunu kapsamaz (TLS sertifika yürüyücüsüdür).
**B2a/B2c/B2d (27 Kasım 2026).** Ürün H (commit `a39356d`) başlık
ayrıştırma + kendi authserv-id'li A-R/ARC-A-R temizliğini (RFC 8601 §5),
SPF `check_host`'u RFC 7208 §4.6.4 sınırlarıyla (10 DNS terimi, 2 void
lookup) ve DMARC hizalama + `sp`/kurumsal alan politika aramasını saf Zee'de
gerçekledi; B1a `dns` ve B1b `kurumsal alanı` ilkelleri yetti. Core freeze
gereği bu üç aşama için compiler yüzeyi açılmaz (RFC-0044 "B2a/B2c/B2d —
ürün Zee'de çözdü"). İkinci üründe tekrar ederse K-164 kuralıyla yeniden
değerlendirilir. Kalan: B2e (ARC kriptosu; ürün ihtiyacı kanıtlanmadı).
## K-386 — Liste sıra erişimi (RFC-0029, K-180)

**Durum: KAPALI.** Kaynak: K-180 dört ürün kanıtı (kanıt özeti K-164/F010,
kelime avı K-179, ürün H K-355/F002, bağımsız karşılaştırma raporundaki
ikili arama). 24 Kasım 2026 merkez kararı (Mustafa): syntax freeze içinde
`dogfood-change` istisnası. Karar ADR-166, RFC-0029 kabul/uygulandı.

Gerçekleşen: `<liste>nin <sıra>. öğesi` (1 tabanlı öğe kopyası) ve
`<liste>nin <sıra>. öğesini almayı dene` (`Sonuç<T>`, `SIRA_DISI`).
Sözcükleyicide dar sıra eki tokeni (yalnız bitişik nokta + boşluk + `öğe…`;
öteki noktalar S001, eski programların token dizisi aynı). Yeni tanılar
S049 (kalıp dışı sıra eki; yazma girişiminde gezme yazması önerisi), T058
(sıra TamSayı değil / nesne liste değil / öğe türü belirsiz), T059 (sabit
sıra < 1), C031 (aralık dışı; sıra ve adet). `harfler[0]` S001'i artık sıra
erişimini önerir. Yorumlayıcı liste adını ödünç alır, yalnız öğeyi kopyalar
(O(1)). İndeksle yazma bilinçli olarak açılmadı (ürün kanıtı yok; T053 ve
`olsun` ad konumu genişlemesi). Morfoloji değişmedi (yeni ek yok).

Ürünler: kanıt özeti `bilgiye çevir`/`çiftleri birleştir` iç içe sayaçtan
kurtuldu; kelime avı `sıradaki harfi al` ve `sıradaki kelimeyi al`
yardımcıları silindi, skor alanı `parçaların 2. öğesi`. Çıktılar bayt bayt
aynı (ürün kaynağı değişikliği sayfayı değiştirmedi, Zee/Rust/Go bayt bayt eş; K-165 Rust/Go eşdeğerleri
değişmedi). Korpus `f010-sira-erisimi-cozumu` (K-172).

Kanıt: `compiler/tests/liste_sira_erisimi_testi.rs` (ilk/son/orta, 0/n+1/
negatif, boş liste, iç içe liste ve yapı kopyası, T053 ile gezme, S049/S001,
biçimleyici, test bloğu), `compiler/tests/liste_sira_bellek_testi.rs` (sayan
ayırıcıyla O(1) kopya), `golden/34-liste-sira-erisimi.dil`, spec/01, spec/17,
spec/20; `scripts/liste-sira-olcumu.py` ölçümü (n 400 kat → ikili arama
süresi 1,7 kat; sayaçla n iki kat → süre 2,2 kat).

Açık: hesaplanan sıra ifadesi ve iyelik zinciri (`tablonun 2. öğesinin 3.
öğesi`, `zee-tr-2`), sıra ile yazma, listeyi işlem argümanı olarak geçerken
O(n) değer kopyası (kopya-üzerine-yazma ayrı performans işi), K-161/K-162
K-180 kartının insan verisiyle geriye dönük doğrulanması.

## K-391 — İstek boyut sınırları ve gövde aşımı rotası (ADR-168)

**Durum: KAPALI (Dilim 1 ve Dilim 2).** Kaynak: etkin dogfood ürünü
`urun-h` (ZeeMail) sürtünmeleri ZM-F037 ve ZM-F036. Web gövdesi 64 KiB
(spec/11 §5) ve urlencoded form Türkçe harfi altı bayta şişirdiğinden
25 000 harflik Türkçe-yoğun ileti rota çalışmadan 413 alıyor, kullanıcı
taslağı kaybedebiliyordu (ürün 30 000 harf sınırı koydu); K-378 multipart
yolu metin alanını 8 KiB ile sınırlıyor ve dosya parçası istiyordu. Tek SQL
parametresi 64 KiB (ürün gövdeyi 20 000 harflik parçalara bölüyor). Freeze
sınıfı `dogfood-change`; gramer değişmedi, yeni kalıp yok.

Dilim 1 (ADR-168 madde 1, 2, 6): `çok_parçalı_yükleme` projesinde multipart
metin alanları sıradan form alanıdır — dosya parçası isteğe bağlı, alan
başına 8 KiB yerine metin toplamı form bütçesi (64 KiB), aşım 413. Yeni
`proje.dil` alanı `gövde_aşımı_rotası "/yol"`: gövde boyutu 413'ü (zarf ya da
akış içi) salt okuma GET rotasının sayfasıyla 413 + no-store olarak döner;
özgün rota çalışmaz; ardından K-374 boşaltması. Yorumlayıcının ikinci gövde
denetimi native bütçeyi iç `__zee_ic_govde_siniri` çereziyle alır (varsayılan
bütçede istek zarfı bayt bayt aynı; IO izi/replay tutarlı). Tanı P022,
dil yüzeyi `govde-asimi-rotasi-v1`, GB-164.

Kanıt: `web_cok_parcali.rs::dosyasiz_form_ve_turkce_yogun_metin_alani_kabul`,
`…::metin_butcesi_alanlar_toplaminda_413`,
`govde_siniri_testi.rs` (gerçek `dil` web süreci: 25 000 harf multipart
kabul ve bayt bayt aynı; aynı ileti urlencoded 413 ve 64 KiB iletisi aynı;
aşım sayfası 413 + text/html + no-store, okunmamış gövdeye rağmen yanıt
ulaşır; 404 veren aşım rotası düz 413), `proje_testi.rs::govde_asimi_rotasi_bildirimi_mutlak_sorgusuz_yol_ister`,
dogfood `urun-h-ileti-boyutu` (`dogfood/urun-h/ileti-boyutu/`).

Dilim 2 (ADR-168 madde 3, 4, 5; ayrı PR, KAPALI): rota bazlı gövde sınırı
(`geniş_gövde_rotaları` + `geniş_gövde_sınırı`, 65 537–1 MiB, önek/tam yol,
yalnız unsafe yöntem), multipart'ta alınan bayta orantılı okuma bütçesi
(`10 sn + okunan / 128 KiB/s`, ≤ 146 sn) ve yetim `.parca` eşiği 15 → 30 dk
(canlı ömür 181 → 317 sn), `veritabanı_parametre_sınırı` (tek parametre
≤ 4 MiB, toplam 6 400 KiB). GB-165, dil yüzeyi `genis-govde-rotalari-v1`,
`veritabani-parametre-siniri-v1`. Kanıt: `govde_siniri_testi.rs::genis_govde_rotasi_yalniz_eslesen_yolda_tavani_yukseltir`,
`…::yavas_buyuk_yukleme_orantili_butceyle_kabul_damlatma_408` (2,5 MiB
~200 KiB/s ile ~12,8 sn'de kabul; bütçe kapalıyken 10. saniyede kesildi;
300 ms'de bir bayt damlatma 408), `main.rs::kazanilmis_okuma_suresi_alinan_bayta_orantilidir`,
`postgresql.rs::…::parametre_tavani_varsayilan_ve_proje_yukseltmesi_toplamla_sinirli`,
`proje_testi.rs` iki P022 vakası.

Açık: hermetik `dil dene` adaptöründe aşım rotası ve rota bazlı bütçe; ikili
(`application/octet-stream`) yolun orantılı bütçesi; 4 MiB üstü/akışlı SQL
metni; sunucu tarafı taslak kaydı (ürün); gerçek PostgreSQL'de 1 MiB
parametre ölçümü (birim testi sunucuya gitmeden önceki tavanı sınar).

## K-388 — Bağlantı görevinde protokol birimi sınırında bütçe yenileme (ZM-F035)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) ZM-F035;
freeze sınıfı `correctness`, compiler beyanı `semantic-bugfix`. Uzun IMAP
IDLE oturumu ve kötü satırlara yanıt veren SMTP döngüsü, canlı değer birkaç
KiB iken C024 ile kapanıyordu. Kök neden: spec/24 zarfı iade edilmez ve
bağlantı görevi bütçeyi yalnız başarılı okumada yeniliyordu (K-381); süreli
okumanın `zaman_aşımı` dönüşü ve girdi tüketen retler aynı zarfı oturum
boyunca taşıyordu.

Gerçekleşen: protokol birimi sınırı = girdi tüketen ya da süresini dolduran
her okuma dönüşü (başarı, `zaman_aşımı`, `satır_uzun`, `satır_sonu`,
`kodlama`, nokta bloğunda `boyut_aşımı`); her sınırda adım/çıktı/heap
bütçesi taze. Anında dönen `kapandı`/`kapanıyor`/`geçersiz`/`tls`, okumadan
dönen `boyut_aşımı`, yazma ve `bekle` yenilemez. Tek birimde 64 MiB zarf
aynen geçerli (C024). Web istek bütçesi değişmedi.

Kanıt: `compiler/tests/baglanti_butce_yenileme_testi.rs` (3 olumlu, 3
olumsuz), regression `regression/runtime/baglanti-idle-butce-yenileme.dil`
(yeni hermetik `baglanti` kipi), spec/12 §9 ve spec/24 normatif madde,
ADR-033 ve ADR-165 ekleri, GB-162 (DoS değerlendirmesi), soak 1800 sn.

Açık: birim içinde atılan geçici değer iadesi yok (RFC-0043 seçenek b);
ZeeMail'in 1 MB+ `DATA` gövdesini ve 260 KB `FETCH` yanıtını tek birimde
Zee metni olarak işlemesi bu düzeltmeyle de C024'tür — dosya tutamağıyla
aralıklı işleme RFC-0043 Dilim 1'e bağlıdır. Birimler arası yaşayan
değerler yeni bütçeye yeniden sayılmaz.

Ayrı not (K-işi açılmadı, değerlendirme bekliyor): ZeeMail aynı ölçümde
spec/25 tek PostgreSQL parametresinin 64 KiB sınırına takıldı (64 KB
üstü gövde `451`). Sınır bilinçli güvenlik değeridir (K-235); büyük gövde
dosya tutamağında tutulup veritabanına yol/özet yazılmalıdır. Sınırın
gevşetilmesi ya da `bytea`/akış parametresi ayrı K-işi ve spec/25 kararı
ister; bu işte değiştirilmedi. (Sonra K-391 Dilim 2: isteğe bağlı
`veritabanı_parametre_sınırı` ≤ 4 MiB, toplam 6 400 KiB; ADR-168.)

## K-383 — Bayt/kodlama/özet ile DNS, posta kimlik doğrulama ve teslim güvenliği RFC taslakları

**Durum: AÇIK (taslak).** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail;
ZM-F023 bayt↔metin, ZM-F024 bellekte SHA-256, ZM-F025 PSL ve 23 Kasım 2026
motor güvenlik kapsamı). bd8d44f kaynağıyla doğrulandı: `Bayt` türü yok
(`Metin` = Rust `String`), `uzunluğu` harf sayar, base64 yalnız üç iç
yardımcı, SHA-256 yalnız dosya/tutamak üzerinde; DNS yalnız sistem
çözücüsüyle A/AAAA, MX/TXT/TLSA/DNSSEC/PSL yok; SPF/DKIM/DMARC/ARC,
`Authentication-Results`, DKIM imzası, MX teslimi, MTA-STS/DANE/TLS-RPT yok.
Ağaçta: `ring 0.17.14` (RSA/Ed25519), `sha2`, `base64 0.23.1` (geçişli),
`flate2` (geçişli); DNS crate'i yok.
[RFC-0043](../rfcs/0043-bayt-kodlama-ve-ozet-yuzeyi.md): saf, yetkinliksiz,
kodlama adı yazılı kalıplar; çözme `Sonuç`, katı RFC 4648/UTF-8; tür kararı
kodlanmış `Metin` + dosya tutamağı (yeni tür ertelendi); yeni crate yok.
[RFC-0044](../rfcs/0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md):
B1 tel biçimi crate'i + loopback doğrulayıcı çözücüye stub (`AD` biti yalnız
loopback'ten; `SERVFAIL` asla "yok" değil), sürümlü PSL veri dosyası;
B2 tek başlık ayrıştırıcı, SPF/DKIM/ARC host değerlendiricileri + DMARC
politikası Zee'de, sahte A-R silme; B3 credential'dan anahtar, alan eşleşmeli
imza, çoklu seçiciyle döndürme; B4 `smtp-teslim` önkoşulu, DANE > MTA-STS
(TOFU önbelleği) > fırsatçı TLS, TLS-RPT. Önerilen sıra: RFC-0043 → B1a →
B1b → B2a (A-R temizliği, güvenlik önceliği) → B2b–d → B3 → B2e → B4a–d.
Ek (24 Kasım 2026, ZM-F034): A2c blok dosyaları ürün tarafında
ayrıştırılamıyor (ekler webmail'e çıkmıyor, ekli gönderim `554`, `APPEND`
64 KB). Mevcut `dosyasını okumayı dene` 16 MiB katı UTF-8 ve CRLF korur ama
8bit içerikte başarısız, aralık okuyamaz ve içeriği IO izine yazar; spec/08
yazımı yalnız satır + `\n`. RFC-0043'ün önerilen ilk dilimi bu yüzden:
aralıklı metin/base64 okuma, base64/QP çözerek no-clobber bayt yazma (+akışlı
ekleme), bellekte SHA-256; iz içeriksiz. Sonraki küçük iş: `message/rfc822`
dosya yanıtı türü. RFC-0039 ilke 1 ve katman E'ye RFC-0044 çapraz notu
düşüldü (kabul ayrı). Ürün ölçümü (ZM-F035): bağlantı görevi oturum
boyunca tek, iade edilmeyen 64 MiB heap zarfı taşıdığı için 1 MB `DATA`
bile C024; Dilim 1'in önkoşulu bağlantıda bütçenin protokol birimi
sınırında yenilenmesidir (ayrı correctness K-işi, spec/24). K-388 bunu
bağlantı okuma dönüşleri için kapattı; tek komut içindeki dosya aralığı
okuması sınır değildir, Dilim 1 için ayrı karar gerekir (RFC-0043 açık
soru 10).
Core freeze altında kod, spec, test, tanı ve dil yüzeyi değişikliği yok;
her aşama ayrı `dogfood-change` K-işi ve depo içi reproducer ister. V1 kapısı
değildir.

## K-380 — Çağrılan işlem çağıranın akış bilgisini görmez (T053/T036)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmesi.
`her harf için` gövdesinden çağrılan işlem kendi kapsamında `harfler` adlı
bir yerel liste kurunca (doğrudan, geçişli ya da kendi gezmesiyle) dış döngü
için yanlış T053 veriliyordu. Ürün geçici olarak farklı ad kullanıyordu.
Freeze sınıfı `correctness` (semantic-bugfix).

Kök neden: işlem gövdesi ilk çağrıda çağıranın `Baglam`ı içinde denetlenir
(`cagri.rs`); yeni `SembolTablosu` açılıyor ama ad anahtarlı akış kümeleri
(`gezilen_koleksiyonlar`, `dolu_secenekler`, `basarili_sonuclar`,
`basarisiz_sonuclar`) çağıranınkiyle paylaşılıyordu. Değer semantiğinde
(spec/17) çağrılan işlem çağıranın koleksiyonunu göremez; denetim gerçek
sembol yerine yüzey adını eşliyordu. Aynı sızıntı daraltmada ters yönde
ağırdı: çağıranın `bulunan varsa` dalı callee'nin aynı adlı yerelini korumalı
sayıp T036'yı kaçırıyordu (çalışma zamanı C008), callee'nin kendi `varsa`
dalı bitince de çağıranın daraltmasını silip yanlış T036 veriyordu.

Düzeltme: `akis::ayri_akista` işlem gövdesi denetimi boyunca dört kümeyi
boşaltır ve sonra geri koyar. Gezilen kaynağı işlem sonucuyla yeniden bağlamak
ya da ona eklemek T053 kalır; aynı kapsamdaki doğrudan değişiklik kuralları
aynı.

| Senaryo | Önce | Sonra |
|---|---|---|
| döngüde çağrılan işlemin yerel `harfler` listesi | T053 | çalışır |
| geçişli çağrı (işlem → işlem → yerel `harfler`) | T053 | çalışır |
| çağrılan işlem kendi `harfler`ini gezer | T053 | çalışır |
| `harfler harfler için listeyi büyüt olsun` döngüde | T053 | T053 |
| `harflere harf için harfi ver ekle` döngüde | T053 | T053 |
| çağıranın `varsa` dalında callee yerelini korumasız açma | C008 (çalışma zamanı) | T036 |
| callee kendi `varsa` dalını bitirdikten sonra çağıranın erişimi | T036 (yanlış) | çalışır |

Kanıt: `koleksiyon_testi.rs::cagrilan_islemin_ayni_adli_yereli_gezilen_kaynak_degildir`,
`gezilen_kaynagi_islem_sonucuyla_degistirmek_t053_kalir`,
`daraltma_testi.rs::cagiranin_daraltmasi_cagrilan_isleme_sizmaz`,
`cagri_sonrasi_cagiranin_daraltmasi_korunur`; regression
`cagri-gezme-ad-sizintisi` (run) ve `cagri-daraltma-sizintisi` (compile
T036); spec/17 ve spec/04 K-380 maddeleri. Yerel tüketicilerde `dil denetle`
önce/sonra farksız; ürün kaynağında ad geri değiştirilince eski derleyici
T053, yeni derleyici temiz.

Ayrı hata (bu işte düzeltilmedi, K-392 ile KAPANDI): türsüz parametreli ve
hiç çağrılmayan bir işlem, programın geri kalanı geçerliyken
`C000 bağlanmış HIR değişmezi bozuldu … çözülmüş adı yok` iç hatası verir.

## K-414 — Satırlı base64 penceresi toplam ötesinde dosya sonunu aşıyordu (GB-183)

**Durum:** kapalı (26 Kasım 2026). K-412 `kodlama` fuzz kâhininin bulgusu
(K-396 hatası, `introduced_by` ab34540). Ham boyu b ≡ 55, 56 (mod 57) olan
dosyada `… base64 satırlarının K baytından N baytını bağlantıya aktarmayı
dene` K ≥ T için hermetik tarafta dilim paniği, gerçek sunucuda u64
taşması (debug panik, release sarma; çıktı yok) veriyordu. spec/12 §9
A2d zaten 0 bayt der; davranış spec'e döndü.

Düzeltme: `kodlama::base64_satir_penceresi` ham başlangıcı `min(b)`;
`cli/ag_baglantisi.rs` çıkarması `saturating_sub` (ikinci savunma hattı).
Sınıf `semantic-bugfix` + freeze `security`; GB-183 (orta).

Kanıt: regresyon `regression/runtime/base64-pencere-toplam-otesi.dil`;
`ag_blok_testi::base64_aktarim_son_satiri_tam_kisa_dosyada_toplam_otesi_bos`
(b mod 57 ∈ {0, 1, 55, 56}, K = T, T+1, T+500);
`kodlama::testler::satir_penceresi_sinirlari_dosya_icinde_ve_dilimle_esit`.

## K-410 — İç base64 yardımcılarının tek katı uygulamada birleştirilmesi (ADR-083 eki)

**Durum:** kapalı (26 Kasım 2026). RFC-0043 Dilim 2'nin açık bakım
kalemi; Mustafa kararı. Derleyicide dört kopya base64 vardı: `kodlama.rs`
(RFC-0043), `eposta.rs::base64` (RFC 2047, MIME, AUTH PLAIN),
`main.rs::base64_kodla` (CSP betik özeti) ve `guvenlik/gizli.rs`
`base64_yaz`/`base64_oku` (`zee1:` gizli değer). Üç kopya kaldırıldı;
hepsi `kodlama::base64_kodla` ve `kodlama::base64_coz` kullanır.

Kodlama çıktısı bayt bayt aynıdır. Tek davranış farkı (Mustafa kararı,
güvenlik sıkılaştırması): gizli değer çözümü kanonik olmayan dolgu bitli
ikinci yazımı ve ortada dolgulu birleşik dörtlüleri artık reddeder (spec/23 §Gizli değer biçimi, ADR-083 eki,
GB-182). `kodlama` bağımlılıksız ilkel olarak `temel` katmana alındı
(`guvenlik → kodlama`, `eposta → kodlama`; katman fixture'ı ve
`docs/katman-mimarisi.md`). Yeni Zee yüzeyi, tanı ya da bağımlılık yok.

Kanıt: eşdeğerlik testleri (eski üç kodlayıcı test içinde referans, 0–300
bayt bayt bayt eşit: `k410_*` `eposta`, `main.rs`, `gizli`);
regresyon `gizli-kanonik-olmayan-dolgu` (`…tls=` çözülür, `…tlt=` ret);
`guvenlik::gizli::testler::base64_dongusu_ve_kanonik_olmayan_kodlama_reddi`
(gidiş-dönüş, kanonik olmayan yazım, satır sonu ve kısa gövde reddi);
mevcut `eposta` RFC 2047/MIME/AUTH testleri ve `main.rs` RFC 4648
vektörleri ortak kodlayıcıyla geçer; `katman_mimarisi_testi`.
## K-408 — Satırlı base64'ü dosyaya akışla ekleme (ADR-172 eki, ZM-F049)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) sürtünmesi
ZM-F049: giden iletiler DKIM ile imzalanıyor (K-397 Dilim 2) ama ekli
iletinin gövdesi hiçbir yerde bütün olarak durmuyordu; ek parçaları yalnız
SMTP'ye akarken (`bağlantıya aktarmayı dene`) oluşuyordu. ADR-174 §8 dosyadan
`bh=` alınamadığından ekli dış ileti imzasız gidiyordu. Freeze sınıfı
`dogfood-change`; yeni tür, anahtar kelime, kalıp kelimesi, koşul grameri ya
da tanı kodu yok; bir intrinsic ve bir IO izi olayı.

Karar (ADR-172 eki, RFC-0039 A2d eki, spec/26): `<kaynak> dosyasını base64
satırlarıyla <hedef> dosyasına eklemeyi dene` → `Sonuç<TamSayı>` (T = e +
2·⌈e/76⌉). K-396 kodlayıcısı; çıktı bağlantı çıktısıyla bayt bayt aynı.
Akışlı (Metin yok, zarf yok); spec/08 kilitli atomik ekleme (önek korunur,
geçici dosya + fsync + rename). Kaynak 32 MiB, hedef toplamı 32 MiB; aşım,
eylem, normal dosya olmayan yol ve okuma sırasında boyu değişen kaynak hiç
bayt yayımlamadan C013. Kaynak `dosya-okuma`/`veri-okuma`, hedef
`dosya-yazma`/`veri-yazma`. İz yalnız yol ve bayt sayısı. Katman kenarı
`kalici_dosya → kodlama`. GB-181 (geçici numara; merkez kesinleştirir).

Kanıt: `compiler/tests/base64_satirlari_ekle_testi.rs` (8 vaka),
`compiler/tests/ag_baglantisi_surec_testi.rs`
`base64_satirlari_dosyaya_ekleme_baglanti_aktarimiyla_bayt_bayt_ayni`,
`kalici_dosya::cozulmus` birim testi; dogfood `zm-f049-ekli-govde-dosyada`;
K-167 iki API satırı.

Açık: quoted-printable ve aralıklı dosya hedefi bilinçli dışarıda; ZeeMail
uçtan uca (ekli ileti imzası ve alıcı doğrulaması) ürün tarafında.

## K-405 — Makine uç noktası: CSRF'siz, kimliksiz POST rotası (ADR-179)

**Durum: KAPALI (26 Kasım 2026).** Kaynak: etkin dogfood ürünü `urun-h`
(ZeeMail) sürtünmesi ZM-F047; klasik masaüstü Outlook
`POST /autodiscover/autodiscover.xml` gönderir, her POST `_csrf` istediği ve
ham gövde okunamadığı için elle kuruluma düşüyordu. Merkez onayı 26.11
(güvenlik sınırlarıyla). Freeze sınıfı `dogfood-change`. RFC-0046 (tehdit
modeli), ADR-179, GB-180.

Karar: `herkese açık makine uç noktası` politika biçimi (S050), yalnız POST
ve sabit öneksiz yol (T060), rota ve geçişli çağrılarda oturum/çerez/CSRF
yüzeyi derlemede yasak (T061), `isteğin ham gövdesi` yalnız bu rotada
(T062). Adaptör Origin/CSRF aramaz, Cookie okumaz, Set-Cookie yazmaz;
XML/JSON dışı 415, 8 KiB üstü 413. Oran sınırı rotanın kendi kovasında.

Kanıt: `compiler/tests/web_testi.rs` (iki vaka), `compiler/tests/web_cok_surec_testi.rs`
`makine_uc_noktasi_origin_csrf_cerezsiz_calisir_413_415_verir`,
`compiler/src/cli/makine_ucu.rs` birim testi; dogfood `urun-h-outlook-autodiscover`.
Kullanıcıya göre üretilen `application/xml` yanıtı K-406 türlü metin
yanıtıyla yazılabilir. Açık: kimlikli DAV muafiyeti (RFC-0040 #5(c)), harfe duyarsız yol.

## K-407 — `dil göçür` ileri kayıt toleransı (ADR-181)

**Durum: KAPALI (26 Kasım 2026).** Kaynak: etkin dogfood ürünü `urun-i`
(ZeeOS) A/B kök güncellemesi: yeni dilim daha yeni bir göçü uyguladıktan
sonra eski dilime geri dönüşte göç birimi "proje ağacında yok" C026 ile
düşüyordu. Kullanıcı kararı: ileri şema toleransı, açık bayrakla. Freeze
sınıfı `dogfood-change`.

Karar: `--ileri-kayitlara-izin` yalnız "ağaçtaki her göç aynı ad/özetle
uygulanmış, fazla kayıtlar ağaçtaki en yüksek sürümden büyük" şeklini kabul
eder; SQL yürütmez, kaydı değiştirmez, ileri kayıtları raporlar. Değişmiş
ad/özet, en yüksek sürüm altındaki kayıp dosya, ileri kayıt varken bekleyen
göç ve bayraksız çağrı C026 kalır. Aşağı göç/kayıt temizliği AÇIK.

Kanıt: `compiler/src/postgresql.rs` üç saf plan testi, gerçek PostgreSQL 16
dedicated kapısı (`scripts/postgresql-goc-ci.py`, 1/1; `dogfood/urun-i`
defter aynasının a–d adımları dahil), `compiler/tests/cli_goc_plani_testi.rs`;
spec/25 K-407 maddesi.

## K-406 — Türlü metin yanıtı: `X metnini "<tür>" türünde gönder` (ADR-163 eki)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) sürtünmesi
ZM-F048 (ürün `b75db4c`); merkez onayı 26.11.2026 09:05, küçük yüzey.
Freeze sınıfı `dogfood-change` (semantic-change). GB-179.

Sürtünme: takvim yayını (`GET /takvim/yayin.ics?k=<belirteç>`) bellekte
kurulan iCalendar metnidir; bellekteki metin yanıtı yalnız `text/html` /
`text/plain`, `text/calendar` ise yalnız dosya yanıtındaydı ve GET rotası dosya
yazamaz (T045). Karar: yanıt cümlesinin kardeş biçimi, tür kapalı
`icerik_turu` kaydının metin satırlarından (`text/plain`, `text/csv`,
`text/calendar`, `application/xml`) kaynakta görünen literal; aksi S037.
Başlıklar dosya yanıtıyla aynı (nosniff, no-store, sandbox CSP, CORP),
`Content-Disposition` yok; gövde bayt bayt (CRLF için yeni sözdizimi yok,
CR K-402 kod noktası yüzeyinden). Rotayı bitirir (K-403), eylemde T044.
Yeni kalıp kelimesi yalnız `metnini`; tanı kodu, AST değer türü, bağımlılık
ve `dil::api::v1` yok.

Kanıt: `compiler/tests/dosya_yaniti_testi.rs` (4 vaka: gerçek TCP başlık +
ham CRLF/LF/CR gövde + HEAD, S037 kapalı küme, hermetik adaptör + IO izi
şeması, lint S047), `icerik_turu.rs::web_metin_turu_yalniz_metin_satirlarini_acar`;
dogfood `urun-h/takvim-yayini/`. Açık: `attachment` biçimi ve abonelik
istemcilerinin (Outlook, Google) gerçek davranış ölçümü (insan).

## K-404 — Parola değişiminde öteki oturumları kapatma

**Durum KAPALI, ortak oturum deposu (14 Aralık 2026).** Ürün H'nin
25 Kasım tarihli ilk ihtiyacı (GB-175) K-188 listeleme ve tekil iptal
döngüsüyle karşılanmıştı. İlk desenin kanıtı
`web_testi::parola_degisiminde_oteki_oturumlar_mevcut_yuzeyle_kapatilir`
korunuyor. [Ürün yolları](../dogfood/urun-h/KOKEN.md) bu desenin henüz
kaydedilmemiş eski bir girişi göremediğini gösterdi.

GB-225 kapsamında `kullanıcı ile web oturumlarını iptal etmeyi dene`
hedefi açıkça bildirir. Girişin istek başındaki sırası aynı ortak
kilit altında denetlenir. İptal o anda kayıtlı oturumları siler.
Ardından `oturuma al` çağrısı geçerli cihazı döndürür. Parola
sıfırlamasında tümü kapatılabilir.
[ADR-079](../adr/079-erp-oturum-listeleme-ve-iptal.md),
[spec/12](../spec/12-web-guvenlik-profili.md) ve
[geçiş adımları](web-production-profili.md) kapsamı belirler.

`web_cok_surec_testi` içindeki iki `k404_` vakası gerçek Argon2 ile iki
işçide her iki sırayı, 503'te çerez yokluğunu, önce yazılmış oturumun
iptalini, yeni girişi ve diğer kullanıcıyı doğrular. `web_testi` erişim
kapılarını, çerez ve CSRF döndürmeyi, geri almayı ve izi sınar.
`web_guvenligi::tests::parola` boş liste, sınır, sayaç taşması, iç biçim
geçişi ve koşullu geri almayı kapsar. Açık kalan ürün işi ZeeMail
rotalarına aktarım, PostgreSQL ile eşgüdüm ve canlı kabul sınamasıdır.

## K-403 — Yanıt ve yönlendirme rota gövdesini bitirir (ADR-178)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) dış
güvenlik incelemesi; bulgu 23.11.2026'da "Yüksek", 25.11'de yinelendi.
Freeze sınıfı `security` (semantic-bugfix). GB-176.

Hata: rota gövdesinde `yönlendir`/`yanıtını gönder` akışı bitirmiyordu;
`yetkili değilse` → yönlendirme koruması fail-open çalışıyor, korumadan
sonraki mutation/eylem/çıktı koşuyordu. Karar (ADR-178): yanıt taslağını
belirleyen yanıt/yönlendirme rota gövdesini bitirir (işlem, döngü, iç blok
dahil; Ç004 iç nöbetçisi, Ç000 emsali). Rota dışı ve dosya yanıtı değişmez.
Lint: rota içinde kesin yanıttan sonraki cümle önerili S047.

Ölçüm: 1 199 tekil yerel `.dil` (filo, zee-cekirdek, ZeeMail, dogfood)
içinde 6 895 yanıt cümlesinin 37'sinden sonra kod koşuyordu; görünür yanıt
hiçbirinde değişmez. 1 267 hedefte eski/yeni `dil denetle --lint --json`
farkı 0 (yeni tanı ya da S047 yok).

Kanıt: `compiler/tests/rota_sonu_testi.rs` (3 vaka), `compiler/tests/lint_testi.rs`
(rota S047, koruma kalıbında uyarı yok, işlemde tahmin yok); regression
`yonlendirme-rota-sonu`, `islemde-yanit-rota-sonu` (`web`; önce 500).

## K-400 — Web üretim sözleşmesi: deneysel web yalnız localhost (ADR-176)

**Durum: KAPALI.** Kaynak: bağımsız inceleme ve merkez backlog'u ("deneysel
web yalnız localhost" üretim sözleşmesi olmalı); kullanıcı onayı 25.11.2026.
Freeze sınıfı `security` (semantic-change, kanıt ADR-176).

İnceleme: `--deneysel-web` sabit `127.0.0.1`'e bağlanıyordu, adres seçen
yüzey yoktu; native listener, işçi grubu ve systemd devri yalnız proxy
kipindeydi. Açık bulgu (GB-173): deneysel kip `Host`'u denetlemiyordu (DNS
rebinding, public Host'lu tünel arkasında sessiz yayın) ve systemd soket
devrini yok sayıyordu. Filo süreç denetimi (salt okuma): üretimdeki hiçbir
Zee web süreci `--deneysel-web` kullanmıyor; hepsi `--web-proxy` ile.

Düzeltme: deneysel kipte tek Host ve loopback adı (localhost, *.localhost,
127.0.0.0/8, [::1]; kapı serbest), aksi 421 + üretim bayrağı önerisi ve tek
seferlik Host'suz operatör uyarısı; loopback dışı eş iki kipte 403;
bildirimsiz projede `LISTEN_FDS`/`LISTEN_PID` ile deneysel kip çıkış 2.
`X-Forwarded-*` reddedilmez (resmî sitenin yerel ön kapısı gönderir), kimlik
de sayılmaz. spec/12 §5a altı normatif madde (biri AÇIK: Host'u loopback
yazan yerel proxy ayırt edilemez). Yeni CLI bayrağı, tanı kodu, grammar ya da
API yok.

| Senaryo | Önce | Sonra |
|---|---|---|
| Host `localhost:<kapı>`, `127.0.0.1`, `x.localhost`, `[::1]` | 200 | 200 |
| Host `rebind.example` (DNS rebinding) / tünelin public adı | 200, rota çalışır | 421, rota çalışmaz |
| Host yok ya da iki Host | 200 | 400 |
| `LISTEN_FDS`/`LISTEN_PID` + `--deneysel-web` | devir yok sayılır | çıkış 2, üretim önerisi |
| `X-Forwarded-For` + Host `127.0.0.1` | 200, kimlik soket IP | aynı |

Kanıt: `compiler/src/main.rs` (Host ayrıştırma olumlu/olumsuz, istek düzeyi
400/421, bayrak birleşimleri), `compiler/tests/web_cok_surec_testi.rs`
(gerçek soket 421 gövdesi/başlıkları, tek uyarı, systemd devri çıkış 2).

## K-392 — Çağrılmayan çıkarımlı işlem gövdesi C000 iç hatası vermez

**Durum: KAPALI.** Kaynak: K-380 incelemesinde bulunan açık hata. Freeze
sınıfı `correctness` (semantic-bugfix). Reproducer `işlem birini ver` /
`sayıyı al` / `sayıyı döndür` + `1 yaz`: debug derlemede `çalıştır`/`dene`
C000 (`bağlanmış HIR değişmezi bozuldu … çözülmüş adı yok`); `denetle` ve
release ikili temizdi (değişmez doğrulayıcı yalnız `debug_assertions`
altında koşar).

Kök neden: çıkarımlı parametre türü yalnız erişilebilir çağrı kısıtlarından
gelir (K-121, spec/04); hiç çağrılmayan işlemin türü olmadığı için checker
gövdesini bilinçli olarak bağlamaz. Bağlanmış HIR değişmez doğrulayıcısı ise
`program.işlemler` içindeki her gövdeden çözülmüş ad/SymbolId bekliyordu.
Sıfır parametreli ve açık imzalı işlemler çağrısız da denetlendiği için
etkilenmez.

Düzeltme: checker HIR bilgisine gövdesi doğrulanan işlemlerin kümesini
(`Imza::govde_dogrulandi`) taşır; doğrulayıcı denetlenmemiş gövdeyi parser
AST kurallarıyla doğrular (çözülmüş ad/SymbolId taşımamak ZORUNDA). Davranış,
tanı ve çalışma zamanı değişmez; çağrılan gövdeler bağlı HIR kurallarıyla
denetlenmeye devam eder.

| Senaryo | Önce (debug) | Sonra |
|---|---|---|
| çağrılmayan türsüz işlem | C000 | çalışır |
| çağrılmayan özyinelemeli türsüz işlem | C000 | çalışır |
| çağrılmayan işlem → çağrılmayan türsüz işlem zinciri | C000 | çalışır |
| çağrılmayan türsüz gövdede tanımsız ad | C000 | çalışır (gövde denetlenmez) |
| aynı gövde testten çağrılınca | A001 | A001 |
| çağrılmayan açık imzalı / sıfır parametreli işlem | çalışır | çalışır |
| yalnız testten çağrılan türsüz işlem | çalışır | çalışır |

Kanıt: `invariant_testi.rs::cagrilmayan_cikarimli_islem_govdesi_parser_astsi_olarak_kalir`,
`cagrilmayan_cikarimli_govde_hatasi_ilk_cagriyla_raporlanir`; regression
`hir/cagrilmayan-cikarimli-islem` (run); spec/04 K-392 maddesi. Yerel
tüketicilerde `dil denetle` önce/sonra farksız.

Açık (V1 sonrası tasarım, bu işte değil): çağrısız çıkarımlı gövdedeki ad/tür
hatası ilk çağrıya dek görünmez; uyarı/lint ayrı karar ister.

## K-384 — Bağlantıda blok okuma ve bayt-kesin akış (RFC-0039 A2c)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail); 23 Kasım
2026 merkez kararı “Sırayla aç”, “hiç durmadan geliştir”. SMTP (19/19) ve
IMAP (imaplib 36/36) K-381 ile gerçek TCP'de çalışınca kalan sürtünmeler:
`DATA` gövdesi ve IMAP `APPEND` literal'i satır akışına sığmıyor;
ZM-F031 (satır sonusuz `+ ` yazma, bayt-kesin `{n}` okuma; Zee metninde
`\r` kaçışı yok, S040); ZM-F032 (IDLE yeni iletiyi boşta süresi dolmadan
fark edemiyor); işlemde örtük `bağlantı` A001 ve `… yanıtı yaz`/`… yanıt
satırlarını gönder` adlarının yerleşik `yaz`/S037 ile çakışması. Freeze
sınıfı `dogfood-change`, karar ADR-165 A2c eki.

Gerçekleşen: `bağlantıdan nokta bloğunu dosyaya almayı dene` ve
`bağlantıdan <n> baytı dosyaya almayı dene` → `Sonuç<Sözlük>` (`yol`,
`sha256`, `bayt`); saf `ag_satiri::BlokOkuyucu` (yalnız birebir CRLF.CRLF,
nokta doldurma, çıplak CR/LF smuggling reddi ve sonlandırıcıya kadar
tüketme, sınır); `0600` `.parca` dosyası `.zee/baglanti-bloklari` altında,
SHA-256 aynı akışta, `fsync`, yarım dosya her hatada silinir, taşınmayan
dosya sonraki blokta/bağlantı sonunda silinir, yetim süpürmesi
`bağlantı_ömrü` + 15 dk; `bağlantı_blok_sınırı` (P020); mutlak
`boşta + bayt/64 KiB/sn` bütçesi, yarıda kalan blok okuma yönünü kapatır.
`bağlantıdan <n> bayt okumayı dene` (Metin), `bağlantıya X parçasını yaz`
/ `… yazmayı dene` (satır sonusuz), `bağlantıya <yol> dosyasını aktarmayı
dene` (`dosya-okuma`, geri basınç, kısalan dosyada kırık bağlantı),
`bağlantıdan satır okumayı <n> saniye içinde dene` (boşta süresini aşamaz;
zaman aşımı oturumu bitirmez, yarım satır korunur). A001/S037'ye ad seçimi
ve örtük `bağlantı` kapsamı ipucu (kod ve davranış aynı). IO izi ve
hermetik adaptör yeni işlemleri taşır.

Kanıt: `compiler/tests/ag_blok_testi.rs` (13 hermetik vaka),
`compiler/tests/ag_baglantisi_surec_testi.rs` (4 yeni gerçek TCP vakası:
900 KiB DATA, 0600 dosya ve SHA-256, pipelining, smuggling, 1.1 MB sınır,
dosyanın sonraki blokta ve bağlantı sonunda silinmesi; damla damla DATA ve
okuma yönünün kapanması, blok ortasında kopma; `+ ` iki bayt, 70000 baytlık
ikili literal, parola baytları ve geri aktarım; IDLE 1 sn yoklaması ve yarım
satır), `ag_satiri` birim testleri, `proje_testi` P020, gerçek systemd 255
ölçümü (bağlantı koşusuna kısa DATA, smuggling 554 ve IDLE yoklaması;
koşu sonunda blok dizini boş). spec/12 §9 A2c, RFC-0039 A2c, ADR-165 eki,
GB-159, `dogfood/urun-h/baglanti-yankisi/`.

Açık: bağlantılar arası uyandırma (IDLE'ı yeni iletiyle uyandırma; RFC-0039
adım 5), blok dosyasına yazımın senkron dilimi (Katman C), kısmi literal
getirme ve dosya aralığı aktarımı.

## K-381 — Adlı dinleyici bağlantı yüzeyi (RFC-0039 A2a)

**Durum: KAPALI (A2a, A2b).** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail);
23 Kasım 2026 merkez kararı “Sırayla aç”, adım 2. Ürün SMTP durum
makinesini yalnız stdio aracıyla sınayabiliyordu (F010) ve dinleyici
kalıbı S036 veriyordu (F009); K-376 soketleri devralıp tutuyor ama Zee
koduna vermiyordu. Freeze sınıfı `dogfood-change`, karar ADR-165.

Tasarım: RFC-0039 Aşama A2 tamamlandı ve A2a (düz TCP satır akışı +
sınırlar + bağlantı scheduler'ı), A2b (sunucu TLS'i/STARTTLS), A2c (blok
okuma) dilimlerine bölündü; açık sorular (poll reaktörü, yalıtılmış bağlantı
kapsamı, `ring`, yeniden yüklemesiz sertifika yenileme) kapandı.

A2a (kapalı): `"<ad>" dinleyicisinde bağlantı geldiğinde` bloğu,
`bağlantıdan satır okumayı dene` (Sonuç<Metin>), `bağlantıya X satırını
yaz` / `… yazmayı dene` (Sonuç<TamSayı>), `bağlantıyı kapat`; C030 `tür`
verisi; `ağ-dinleyici` yetkinliği; P020 bağlantı ayarları; saf
`dil::ag_satiri` (CRLF, çıplak CR/LF, uzunluk, kodlama), `libc` `poll(2)`
reaktörü (`cli/ag_baglantisi.rs`: sınırlar, kibar ret, 64 KiB geri basınç,
mutlak boşta süresi, SIGTERM boşaltması, READY/STOPPING), yorumlayıcıda
bağlantı scheduler'ı (görev başına son tarih/bütçe, yalıtılmış hata), IO
izi ve hermetik adaptör. Web sunucusu ve bildirimsiz projeler değişmez.

Kanıt: `compiler/tests/ag_baglantisi_testi.rs` (12 hermetik vaka),
`compiler/tests/ag_baglantisi_surec_testi.rs` (7 gerçek süreç/TCP vakası:
uçtan uca + pipelining, eşzamanlılık ve kibar ret, slowloris, SIGTERM,
geri basınç, okumayan istemci, T054/çıkış 2), `ag_satiri` birim testleri,
`proje_testi` P020, io izi kodlama testi; gerçek systemd 255
(`scripts/systemd-adli-soket-olcumu.py` bağlantı koşusu: `Type=notify`,
UID 1000, CapEff 0, `~@privileged @resources` + MemoryDenyWriteExecute,
IPv4/IPv6 SMTP oturumu, `systemctl stop` ile `421 … kapanıyor`, çıkış 0).
spec/12 §9, spec/23, ADR-165, GB-157, `dogfood/urun-h/baglanti-yankisi/`,
[docs/adli-dinleyici-devri.md](adli-dinleyici-devri.md).

A2b (kapalı): P021 TLS kimliği (`tls_sertifika_değişkeni`,
`tls_anahtar_değişkeni`, `tls_dinleyicileri`; K-339 credential modeli,
açılışta doğrulama, çıkış 2), `rustls`+`ring` sabit politika (TLS 1.3/1.2,
ECDHE + AEAD), implicit TLS el sıkışması görev öncesi, `bağlantıda TLS
başlatmayı dene` → Sonuç<Metin>; STARTTLS anında tamponda düz metin varsa
yükseltme yok + kapanış (CVE-2011-0411). Kanıt:
`compiler/tests/ag_baglantisi_tls_testi.rs` (implicit TLS 1.3, STARTTLS
1.3/1.2, enjeksiyon, TLS 1.1/CBC reddi, kimlik/credential), hermetik
STARTTLS vakaları, `proje_testi` P021; GB-158.

Açık: (A2c K-384'te kapandı)
çok işçi grubuna adla aktarım, `dil dene` içinden betiklenmiş bağlantı,
binlerce boşta oturumun RSS ölçümü, bağlantı içindeki senkron DB/dosya
çağrıları (Katman C).

## K-402 — RFC-0043 Dilim 2: bellekteki metin ↔ bayt (ADR-167 eki)

**Durum:** kapalı (25 Kasım 2026). Kaynak `urun-h` ZeeMail sürtünmesi
**ZM-F023** (ürün commit'i `23af030`): ürün bayt sayımı, kod noktası ↔
harf ve base64'ü saf Zee'de U+0000–04FF kod tablosuyla yapıyor; tablo
dışındaki harf IMAP literal `{n}` sayımında 1 bayt sayılıyor (oturum kayar),
RFC 2047 konusu ve AUTH PLAIN parolası U+FFFD'ye, giden emojili konu `?`'e
dönüyor (taklit konu denetimi kör). Reproducer'lar `zm-r004`,
`zm-f023-imap-literal-oktet`, `zm-f023-rfc2047-emoji`, `zm-f023-auth-plain`
(değişiklik öncesi S015). Freeze sınıfı `dogfood-change`; yeni tür, grammar
kuralı, yetkinlik ya da tanı kodu yok.

Karar (ADR-167 K-402 eki, spec/26 §Bellekteki metin ↔ bayt): beş saf
özellik — `utf8 bayt sayısı`, `base64 karşılığı`, `base64 çözümünü almayı
dene` (tek satır, katı RFC 4648, CR/LF/boşluk alfabe dışı, ≤ 1 MiB, katı
UTF-8), `kod noktası` (tek harf dışı C032 çalışma hatası), `kod noktası
harfini almayı dene` (vekil/aralık dışı C032 `kod_noktası`). RFC-0043 kabul;
Dilim 1 ve 2 uygulandı. GB-178.

Kanıt: `compiler/tests/metin_kodlama_testi.rs` (10 vaka),
`compiler/src/kodlama.rs::tek_satir_base64_gomulu_boslugu_reddeder`;
dogfood `zm-r004-uzunluk-oktet-saymaz` (`1|2`) ve üç `zm-f023-*` vakası.

Açık: onaltılık ↔ metin/base64 ve `base64url` (ürün kaydı yok; DKIM K-390
host yüzeyinde); `kodlama` fuzz hedefi. (İç base64 yardımcılarının
birleştirilmesi K-410 ile kapandı.)
## K-396 — Bağlantıya satırlı base64 aktarımı ve kodlanmış aralık (RFC-0039 A2d, ADR-172)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmesi ZM-F040
(IMAP istemcileri veri kökündeki ekleri `BODY[n]` ile alamıyor; 57 baytlık
`base64 okumayı dene` döngüsü 16 MB ekte 29,6 sn sürüp C024 ile kesiliyor).
Freeze sınıfı `dogfood-change`; yeni tür, anahtar kelime, koşul grameri ya da
tanı kodu yok; iki kalıp kelimesi (`satırlarıyla`, `satırlarının`) ve iki
intrinsic.

Karar (RFC-0039 A2d, ADR-172): `<yol> dosyasını base64 satırlarıyla
bağlantıya aktarmayı dene` ve `<yol> dosyasının base64 satırlarının <konum>
baytından <adet> baytını bağlantıya aktarmayı dene` → `Sonuç<TamSayı>`.
RFC 2045 satırları (76 + CRLF, son satır dahil); T = e + 2·⌈e/76⌉,
e = 4·⌈b/3⌉ normatif (spec/12 §9). Aralık kodlanmış akış üzerinde, sonda
kırpılır, negatif `geçersiz`. Akışlı (Metin yok, zarf yok), A2c geri basınç
ve süre bütçesi; kaynak yol `dosya-okuma`/`veri-okuma` merkezî denetimi.
Kaynak dosya tavanı 32 MiB (K-395 yazma tavanıyla hizalı; merkez kararı
25 Kasım, ZeeMail 25 MB iletide ~18 MB ek): tam 32 MiB geçer, +1 bayt hiç
bayt yazılmadan `boyut_aşımı`. RFC-0039'a bağlandı (güvenlik sınırı bağlantı akışı), saf kodlayıcı
RFC-0043 Dilim 1 `kodlama` modülünde. GB-171.

Kanıt: `compiler/tests/ag_blok_testi.rs` (5 yeni vaka: bağımsız başvuru
kodlayıcıyla 0/1/2/3/57/58/114/1000/70000 bayt ve formül, 12 aralık kenarı,
negatif/yok/blok sınırı, T034 ve iz replay), `compiler/tests/ag_baglantisi_surec_testi.rs`
(5 yeni vaka: 32 MiB tavan geçer/+1 bayt reddi, 16 MiB + 5 baytlık ikili ek gerçek TCP'de bayt bayt ve
0,87 sn, aralık, kaçış ve yokluk, yetkinlik yok T054, `veri:` kökü ve
`veri:../` reddi, kopan karşı taraf `yazılamadı`), `kodlama::testler`
(satır kodlayıcı ve pencere her kenarda dilim eşitliği); dogfood
`urun-h-imap-govde-base64`; K-167 iki kalıp ve iki API satırı.

Açık: ham dosya baytlarının kısmi aktarımı (`BODY[]<o.n>` ham); RFC-0043
Dilim 2 ile iç base64 yardımcılarının birleşmesi.

## K-401 — Dosya özeti/dosya yanıtı 32 MiB ve izsiz atomik taşıma (ADR-167 eki)

K-395 devamı (aynı kullanıcı kararı, aşağıdaki K-395 kaydı). Çalışma adı K-395b; ilk iki commit mesajı bu adı kullanır.

**Durum:** kapalı (25 Kasım 2026). Kaynak `urun-h` ZeeMail sürtünmesi
**ZM-F044** (ürün commit'i `eda6b33`): K-395 sonrasında 19 MiB'lık ek
çözülerek yazılabildi ama taşıma, özet ve dosya yanıtı 16 MiB'ta kaldı.
Aynı kullanıcı kararının (25 MB iletideki ek uçtan uca) devamı.

Karar (ADR-167 eki): özet ve dosya yanıtı 32 MiB (tam sınır kabul, +1 bayt
C013; yanıt akışlı, bellek tepesi büyümez). Hata: eylem dışındaki taşıma da
içeriği 16 MiB veri okuma sınırıyla okuyordu; eylem dışında izsiz taşıma,
eylem içinde izli yol ve 16 MiB kalır. Yükleme 16 MiB. K-396 aktarım tavanı
kendi PR'ında. GB-169.

Kanıt: `compiler/tests/kodlanmis_dosya_testi.rs`
`eylem_disi_tasima_buyuk_dosyayi_okumadan_tasir_eylem_ici_sinirli`,
`dosya_ozeti_tavani_32_mib_tam_sinirda`; `compiler/tests/dosya_yaniti_testi.rs`
`dosya_yaniti_32_mib_tam_sinirda_akar_bellek_tepesi_buyumez` ve 32 MiB+1 ret;
regression `buyuk-dosya-izsiz-tasima` (`native-buyuk-dosya-tasima`).

## K-394 — Paylaşılan veri kökü: `veri_kökü`, `veri:` öneki, `veri-okuma`/`veri-yazma` (RFC-0045, ADR-170)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmesi ZM-F038
(ekleri yazan SMTP/gönderim/IMAP hizmetleri ile sunan web ayrı proje
kökleri; proje dosya sınırı paylaşılan depoyu engelliyor, ek görünür uyarı
ve `554` ile kalıyor). K-382 `veri_kökü` takip önerisinin ikinci gerçek
tüketicisi. Freeze sınıfı `dogfood-change`; yeni kalıp, tür ya da grammar
kuralı yok.

Karar (RFC-0045 kabul, ADR-170): `proje.dil` `veri_kökü "AD" olsun` kökün
mutlak yolunu taşıyan ortam değişkeni / systemd credential adını bildirir;
program `veri:` önekiyle adlandırır; okuma `veri-okuma`, yazma
`veri-yazma` ister (P023 tutarlılık). Kök ve ara klasörler `openat(O_NOFOLLOW)`
yürüyüşü, ata değişmezi (yaprağın üst klasörü dışındaki klasörler başkasınca
yazılamaz), yaprak bağ olamaz, okuma `O_NOFOLLOW|O_NONBLOCK` tanıtıcıdan tek
hard-link, Linux `protected_hardlinks` zorunlu. Uygulamada spec/08 iç
okumalarının yaprak bağını izlediği ve eş yazarın çift değiştirmeyle kök dışı
içeriği kopyalatabildiği bulundu; kilit dosyası ve iç okumalar `O_NOFOLLOW`
oldu. Tek dosya/`--güvenli` kipi `veri:` reddeder; `dil dene` metin anahtarı.
GB-168.

Kanıt: `compiler/tests/veri_koku_testi.rs` (11 vaka; iki proje aynı kökü
paylaşır, salt okur web eki bayt-kesin sunar, bağ/hard-link 404, yazma
yetkisiz, eksik/güvensiz kök, kaçış, ata klasörü, tek dosya, bildirimsiz
proje, P023, işlem ailesi, `dene`), `compiler/src/guvenlik/veri_koku/testler.rs`
(9 vaka; okuyucu ve yazar yarışı, deterministik çift değiştirme); dogfood
`urun-h-paylasilan-depo-alici`, `urun-h-paylasilan-depo-web`; K-167
`veri-koku-v1`, `veri-yolu-oneki-v1`, `yetkinlik-veri-okuma`,
`yetkinlik-veri-yazma`, P023.

Açık: (1) veri kökünde dizin listeleme; (2) görsel küçültme; (3) bağlantı
blok dosyası ve `.zee/yuklemeler`in doğrudan veri kökünde açılması;
(4) Windows; (5) tanıtıcı tabanlı spec/08 ile ata değişmezinin gevşetilmesi;
(6) macOS'ta yazar iç okuması için hard-link kalan riski.

## K-395 — Çözerek yazma/ekleme hedef tavanı 32 MiB (ADR-167 eki)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmesi ZM-F039
(ürün commit'i `8ee2514`): 25 MB'lık iletinin ~18 MB'lık tek base64 eki
16 MiB hedef tavanına sığmıyordu. Ürün eki kendi `ekdeposu` paketiyle
(satıra hizalı pencereler) dil değişikliği olmadan çözüyor; Mustafa kararıyla
(24 Kasım 2026) kapsam yalnız tavana daraltıldı. Önerilen dosyadan dosyaya
çözme ve bayt arama yüzeyleri açılmadı (RFC-0043 Dilim 2 kalanı, taslak).
Freeze sınıfı `dogfood-change`; yeni kalıp, tür, tanı ya da fixture satırı yok.

Karar (ADR-167 eki): hedef toplamı 32 MiB; tam sınır kabul, +1 bayt C013 ve
hedef değişmez. Ekleme var olan hedefi genel 16 MiB okuma sınırı yerine aynı
tavanla okur (bulunan arıza: yalnız sabit yükseltilseydi 16 MiB üstü hedefe
ekleme okuma sınırına çarpıyordu). Yükleme, dosya yanıtı, özet 16 MiB. GB-167.

Kanıt: `compiler/tests/kodlanmis_dosya_testi.rs`
`eklemeyi_dene_hedef_tavani_32_mib_tam_sinirda` (tam 32 MiB kabul, +1 bayt
ret, 16 MiB ötesi ekleme) ve `no_clobber_tavan_yol_gecisi_ve_eylem_reddi_hedefi_bozmaz`
(32 MiB tavanı); etkilenen ürün kesiti `dogfood/urun-h/ek-cikarma/ana.dil`.

Açık: 16 MiB üstü dosya yanıtı/özet; dosyadan dosyaya akışlı çözme ve bayt
arama (kullanıcı isterse yerel `yedek/k395-tam-yuzey` dalındaki hazırlıktan);
C024 kümülatif zarfı (K-393).

## K-389 — RFC-0043 Dilim 1: dosya ↔ kodlanmış içerik ve bellekte SHA-256 (ADR-167)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmeleri
ZM-F034 (A2c blok dosyası `Metin` olarak geri okunamıyor, base64/QP ek
gövdesi bayt olarak yazılamıyor: gelen ekler webmail'e çıkmıyor, ekli
gönderim `554`, büyük `APPEND` 64 KB) ve ZM-F024 (bellekte SHA-256 yok;
DKIM `bh=`). Freeze sınıfı `dogfood-change`; yeni tür ya da grammar kuralı
yok, mevcut iyelik/`dene` kalıp ailesi genişledi.

Karar (ADR-167, RFC-0043 Dilim 1 kabul): `… baytından n baytını metin
olarak|base64 okumayı dene` (≤ 1 MiB, katı UTF-8, dosya içi `konum`),
`… base64|quoted_printable çözerek … dosyasına yazmayı|eklemeyi dene`
(önce saf çözüm, sonra no-clobber atomik yazım ya da spec/08 atomik ekleme;
16 MiB hedef tavanı; `yol`/`sha256`/`bayt` tutamağı → RFC-0041 dosya
yanıtı/SMTP eki), `metnin sha256 özeti` (saf). Yeni C032 (`tür`+`konum`);
dosya/aralık/no-clobber/tavan/eylem arızaları C013. IO izi içeriksiz
(`dosya_araligi_oku`, `dosyaya_bayt_yaz`); başarılı aralıklı okuma replay'de
fail-closed. `yazmayı dene` eylem savepoint'ine kayıtlı, `eklemeyi dene`
eylemde ret. GB-163.

Kanıt: `compiler/tests/kodlanmis_dosya_testi.rs` (11 vaka; 2,5 MB ikili ek
MIME iletisinden bayt-kesin çıkarılır, ek dosya yanıtıyla indirilir),
`kodlama.rs` ve `kalici_dosya/cozulmus.rs` birim testleri; dogfood
`urun-h-ek-cikarma`, `zm-r004-uzunluk-oktet-saymaz`, `zm-r005-bellekte-sha256`;
K-167 kalıp/API/iz/tanı satırları.

Açık: (1) RFC-0043 Dilim 2 (ZM-F023: UTF-8 bayt sayısı, metin↔base64/
onaltılık, kod noktası, base64url) ve üç iç base64 yardımcısının
birleştirilmesi. (2) 16 MiB'tan büyük ekler (yükleme/özet/dosya yanıtı
tavanıyla birlikte değişir). (3) İçerik-adresli iz yan dosyasıyla aralıklı
okumanın replay'i. (4) `kodlama` fuzz hedefi. (5) `message/rfc822` dosya
yanıtı türü (RFC-0043 "sonraki küçük iş"; 25 Kasım 2026: ürün kaydı yok,
yalnız yeni ZM kaydıyla açılır, K-399 taslağı birleştirilmeden bekler).

## K-387 — Tek dosya kipinde dış ağ varsayılan kapalı (ADR-031 eki)

**Durum: KAPALI.** Kaynak: bağımsız zee/Python/Go/Rust karşılaştırma raporu
(bd8d44f) ve dış incelemesi. "Ağ erişimi varsayılan kapalı" iddiası yalnız
proje kipinde doğruydu: bildirimsiz tek dosya profili `ağ`ı örtük açıp public
HTTPS/SMTPS outbound'a izin veriyordu (g04 yoklaması: proje T054, tek dosya
gerçek istek). Freeze sınıfı `security`; yeni kalıp, grammar, tanı kodu ve
IO izi şeması yok. GB-161.

Karar (ADR-031 eki): `YetkinlikPolitikasi::gelistirici()` artık `ağ`sız;
`--izin ağ` (yalnız dosya işleneninden önce; `dil çalıştır`, `dil denetle`,
`dil iz kaydet`) eski sınırı `gelistirici_agli()` ile açar. Proje kipinde,
`--güvenli` ile, başka değerle ya da tekrarla çıkış 2. `dene` ve `iz oynat`
gerçek ağa çıkmadığından eski profili korur. T054 önerisi tek dosya kipinde
bayrağı gösterir. Uyarılı geçiş reddedildi: ~/IdeaProjects taramasında
proje dışı ağ kullanan 1519 dosyanın hiçbiri tek dosya kipinde koşmuyor
(yalnız site projesine gömülen çekirdek modül parçaları proje dışında).

Kanıt: `compiler/tests/tek_dosya_ag_izni_testi.rs` (profil, CLI çalıştır/
denetle, işlenen sonrası argüman, ret vakaları, `dene`/`iz` korunması),
`cli/ag_izni.rs::testler`, regression `cli/tek-dosya-ag-izni.dil`, spec/23
§"Tek dosya kipinde dış ağ — K-387", K-167 `profil cli-ag-izni`.

Açık: tek dosya kipinde dosya okuma/yazma ve yerel web sunucusu bilinçli
olarak açık kalır (geriye uyumlu geliştirici profili); bunların varsayılanı
ayrı karar ister.

## K-385 — İstemci yapılandırma dosya türleri (ADR-163 eki)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (ZeeMail) sürtünmesi
ZM-F033. Webmail Thunderbird autoconfig XML'ini ve Apple yapılandırma
profilini sunamıyordu: K-378 dosya sınıfında `application/xml` ve
`application/x-apple-aspen-config` yoktu (XML rotası C013 → 404, profil
`application/octet-stream` iniyor, iOS Safari kurulum akışını başlatmıyor).
Freeze sınıfı `dogfood-change`; yeni kalıp, tanı, alan ya da başlık yok.

Karar (ADR-163 eki, birincil kaynak ölçümüyle): iki satır yalnız web dosya
sınıfına girdi; `text/xml` değil `application/xml` (RFC 7303 önerisi;
Thunderbird iki yazımı eşit kabul eder, `text/*` satırlarının `charset`
eki XML bildirimini ezerdi); `charset` eklenmez; `attachment` korunur,
`inline` açılmadı (Thunderbird XHR'ı `Content-Disposition` okumaz, Apple tür
ve uzantıya bakar). Sandbox CSP, `nosniff`, CORP, `no-store` aynı. GB-160.

Kanıt: `icerik_turu.rs::web_turu_yalniz_exact_kucuk_harf_ve_parametresiz_eslesir`,
`dosya_yaniti_testi.rs::dosya_yaniti_autoconfig_xml_ve_apple_profili_kayitli_turle_gider`
(gerçek `dil` web süreci; XXE taşıyan XML ve UTF-8 olmayan profil bayt bayt
akar, başlıklar exact), olumsuz vakalar `text/xml`, `application/xslt+xml`,
parametreli profil türü; K-167 `bicim icerik-turu.xml|mobileconfig`;
dogfood `urun-h-istemci-yapilandirma` (`dogfood/urun-h/istemci-yapilandirma/`).

Açık: (1) Outlook POX Autodiscover POST ister; `_csrf` ve `--web-proxy`
`Origin` kuralı 403 verir — dar CSRF muafiyeti RFC-0040 #5(c) ile tek model,
ayrı iş (kimliksiz yarısı K-405/ADR-179 ile KAPANDI). (2) HTML standardı yanıt CSP'sindeki `sandbox`'ı gezinme
bayraklarına katıp `allow-downloads` olmadan `attachment` indirmesini
engelleyebilir; Chromium/WebKit bugün uygulamıyor. Bütün dosya yanıtlarını
etkileyen `sandbox allow-downloads` önerisi ayrı iştir. (3) iOS cihazda
profil kurulumunun insan ölçümü (simülatör erişimi bu oturumda verilmedi).

## K-378 — İkili dosya yanıtı, multipart yükleme ve SMTP ek türleri (RFC-0041)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h`
web arayüzü (ZeeMail, ZM-F022); 23 Kasım 2026 merkez kararı “Sırayla aç”,
adım 1. RFC-0041 kabul, karar ADR-163, freeze sınıfı `dogfood-change`.

Katman A (kapalı): `<yol> dosyasını <tür> türünde <ad> adıyla ek olarak
göndermeyi dene` → `TamSayı sonucu`; ortak kapalı `icerik_turu` kaydı (12
satır; HTML/SVG/betik/makro yok), yalnız `attachment` + RFC 6266/8187 ad
kodlaması, nosniff + no-store + sandbox CSP + CORP, 16 MiB, K-372 bütçesi,
16 KiB akış, kısalan dosyada kesme, C013 Sonuç, IO izi ve hermetik adaptör.
Kanıt: `compiler/tests/dosya_yaniti_testi.rs`, `icerik_turu::tests`,
`web_profili_testleri::dosya_yaniti_parcali_akar_head_govdesiz_kisalan_dosya_kesilir`,
`dogfood/urun-h/ek-akisi/`. spec/11 §4 “Dosya yanıtı”, GB-154.

Katman B (kapalı): `proje.dil` `çok_parçalı_yükleme doğru olsun`
(web-oturumu, P015/P001); tek geçişli sınırlı ayrıştırıcı `web_cok_parcali`
(≤ 8 parça, tek dosya, 8 KiB başlık/alan, strict boundary, CTE/katlama/
bilinmeyen başlık 400); oturum gövdeden önce yüklenir, `_csrf` dosyadan önce
ve eşleşmeli — aksi hâlde dosya baytı diske akmadan 403; dosya spec/26
`.parca` modeline akar, red öncesi silinir; `yukleme_dosya_adi`,
`yukleme_bildirilen_tur`. Kanıt: `compiler/tests/form_yukleme_testi.rs`
(yavaş gönderim ortasında `.parca` yokluğu), `web_cok_parcali::tests`,
`proje_testi`, `dogfood/urun-h/ek-akisi/`. spec/26 “Multipart form
yüklemesi”, GB-155.

Katman C (kapalı): `proje.dil` `e_posta_ek_türleri` (P019, ağsız P015) tam
küme; ortak kaydın 11 SMTP adayı, makro/yürütülebilir/betik yapısal yasak;
OOXML/zip imza ve metin UTF-8 denetimi; profil `zee-smtp-mime-1` değişmez;
yerel ek reddi SMTP ayarından ve ağdan önce, sabit önekli ölçülebilir C029
metniyle (K-236 maskesi diğer hatalar için aynen). Kanıt:
`compiler/tests/smtp_ek_turu_testi.rs` (gerçek SMTP fixture docx/csv, yerel
ret bağlantısız), `eposta::mime::tests`, `proje_testi`,
`dogfood/urun-h/ek-akisi/smtp-ek.dil`. spec/23 “Proje ek türü kaydı”, GB-156.

Açık (sonraki): `inline`, `ETag`/`Range`, orantılı okuma bütçesi, çok dosya,
literal ek listesi için `dil denetle` uyarısı, antivirüs (ürün/operatör).

Ek (28.11.2026, test bakımı; ürün davranışı değişmedi): olumlu akışta
`.parca` varlığı ilk yarıdan sonra sabit 400 ms uykuyla ölçülüyordu; Windows
CI'da (run 46065807908) sunucu ilk yarıyı o sürede diske akıtamadı
(`ara` 0). Olumlu vaka artık `.parca` görünene kadar yoklar (tavan 20 sn);
CSRF red vakalarının yokluk penceresi 400 ms aynı. Yerel 32 eşzamanlı süreç
yükünde eski test 31/96 aynı imzayla düştü, yenisi 96/96.
## K-379 — Satır içi betik CSP özeti yalnız kaynak değişmezinden

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (K-355) güvenlik
denetiminin kritik bulgusu. Gerçek web adaptörü `text/html` yanıt
gövdesindeki öznitelikiz her `<script>` bloğunu özetleyip CSP
`script-src`'ye ekliyordu; tek bir kaçışsız yansımada saldırgan betiği de
izinli oluyordu. Yeniden üretim (yerel Darwin, release, `--web-proxy` ve
`--deneysel-web`, Chromium):

| Senaryo | Önce | Sonra |
|---|---|---|
| `?q=<script>alert(1)</script>` yansıması | özet CSP'de, betik çalıştı | özet yok, CSP ihlali |
| Değişmez `<script>document.title='zee'</script>` | izinli | izinli |
| Resmî site 12 rota | CSP referansı | birebir aynı |
| Yerel ERP UI birimleri (23 değişmez betik) | 22 özet | birebir aynı 22 özet |
| Yalnız değişmezlerden parça parça kurulan betik | izinli | engelli + tek uyarı |
| `test` bloğunda değişmez `alert(1)` + aynı yansıma | izinli | engelli |

Minimal kapsam (core freeze `security`): güvenilir küme derleme sonrası ana
kaynak ve yüklenen birimlerin dize değişmezlerinden (gerçek lexer) kurulur;
yanıtta yalnız bu özetler; küme yokken hiçbir satır içi betik. Yeni grammar,
kalıp, CLI, tanı, `dil::api::v1` ya da bağımlılık yok. Nonce, değer köken
izi ve parça birleştirme reddedildi (ADR-164).

Kanıt: `main.rs::yansiyan_betik_csp_ozeti_alamaz`,
`kaynak_betik_ozetleri_yalniz_tek_degismezi_sayar`, regression
`yansiyan-betik-csp-ozeti` ve `test-blogu-betik-csp-ozeti` (kip `native-web-csp`),
`test_blogundaki_betik_degismezi_guvenilmez`, spec/12 K-379 bölümü,
ADR-164, GB-153. Envanter: 1.926 yerel `.dil` üzerinde gerçek lexer ile
155 tam değişmez betik; tek değişmezde kapanmayan 55 adayın biri dışında
hepsi test dizesi.

Açık: kaynak değişmezindeki betiğin yeniden yansıtılması (özet CSP sınırı),
`style-src 'unsafe-inline'` sertleştirmesi, değer köken izi (RFC adayı).

## K-382 — Göreli dosya IO kökü ve yokluk iletisi

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` sürtünmesi ZM-F029.
Girişi `kaynak/ana.dil` olan projede dosya IO ve `yukleme_gecici_yolu` proje
kökünden değil `kaynak/`ten çözülüyordu; eksik hedef klasörü `dosya yolu
güvenle çözülemedi: No such file` iletisiyle bildiriliyordu. Freeze sınıfı
`correctness` (semantic-bugfix).

Bulgu: spec/07 K-076 zaten "göreli dosya IO yolları giriş dosyasının
klasöründen çözülür" diyor; kod uyuyor. spec/26 (`.zee/yuklemeler` "proje
kökünde") ve spec/23 (yetkinlik tablosu "proje kökündeki dosya") sınırla
çözüm kökünü karıştıran gevşek ifadeydi. Kök değişmedi; spec/07 "Göreli IO
kökü ve dosya sınırı kökü (K-382)" bölümü iki kökü, CLI/worker/işçi grubu/
`dene` davranışını ve yokluk iletisini normatif yazar.

| Senaryo (`giriş "kaynak/ana.dil"`) | Önce | Sonra |
|---|---|---|
| `"depo/ekler/x"` hedefine taşıma, `kaynak/depo/ekler` yok | `dosya yolu güvenle çözülemedi: No such file…` | `"depo/ekler/x" için hedef klasör "depo/ekler" yok; göreli yollar giriş dosyasının klasöründen çözülür, klasörü önce oluşturun` |
| olmayan dosyayı okuma | aynı yanıltıcı ileti | `"yok.txt" bulunamadı; göreli yollar giriş dosyasının klasöründen çözülür` |
| `..`, mutlak yol, kök dışı bağ, yokluk dışı IO hatası | ret | aynı ret, aynı ileti |
| yazılan göreli dosyanın yeri | `kaynak/` | `kaynak/` (değişmedi) |

Geriye uyumluluk envanteri (yalnız okuma, yerel): girişi `kaynak/` altında ve
dosya yetkinlikli 23 tekil proje ile ~70 dağıtım dosyası (`ExecStartPre`
mkdir, `ReadWritePaths`, rsync dışlamaları, çalışma zamanı denetim betikleri)
`kaynak/.zee/yuklemeler`, `kaynak/medya`, `kaynak/dosya` yollarına dayanıyor;
depo içi `kanit-ozeti` ürünü `../../../` yollarını giriş klasörüne göre
sayıyor. Kökü proje klasörüne kaydırmak hepsini kırardı; bu yüzden reddedildi.

Kanıt: `main.rs::proje_dosya_yolu_kok_ve_yokluk_iletisi`, regression
`proje-dosya-yolu-yoklugu` (kip `native-proje-dosya-koku`, gerçek
`dil çalıştır <proje>`; proje kökünde aynı adlı klasör dururken taşıma
reddedilir, dosya `kaynak/` altına yazılır), spec/07 K-382 bölümü, spec/23 ve
spec/26 ifade düzeltmesi, hata kataloğu C013.

Takip önerisi **K-394 ile kapandı** (RFC-0045, ADR-170): ikinci tüketici
ZM-F038 geldi; tasarım proje köküne göreli klasör yerine mutlak, işletimce
verilen ve projeler arası paylaşılabilir köke dönüştü. Aşağıdaki ilk taslak
tarihseldir: `proje.dil` içinde isteğe bağlı `veri_kökü "depo"` alanı. Taslak
sözleşme: değer proje köküne göre göreli, `..`/mutlak/sürücü öneki yasak
(P003/P004 sınıfı), proje kökü içinde var olan klasör; verilirse göreli dosya
IO kökü ve `.zee/yuklemeler` bu klasöre geçer, verilmezse bugünkü giriş
klasörü davranışı birebir sürer (alan yokluğu göç gerektirmez). Açık
sorular: bağımlı paketlerin alanı kullanıp kullanamayacağı, mevcut
`kaynak/.zee/yuklemeler` yetim süpürmesinin geçişte iki dizini tarayıp
taramayacağı, dosya yanıtı/e-posta eki yollarının aynı köke bağlanması. Kabul
için iki üründe tekrar eden ihtiyaç (K-164 kuralı) ya da `urun-h` dışında
ikinci gerçek tüketici kanıtı gerekir; o zamana dek ürün kalıcı veriyi giriş
klasöründe tutar ya da giriş klasörü içinde proje kökündeki klasöre bağ
kullanır (sınır içi).

## K-376 — Adlı dinleyici devri ve systemd hizmet bildirimi (RFC-0039 A1)

**Durum: KAPALI.** Kaynak: etkin dogfood ürünü `urun-h` (K-355) işletim
sistemi tarafındaki Faz 2 çalışma zamanı kararı (ürün deposunda 23 Kasım
2026'da kabul): uygulama gerçek Zee ile, ayrıcalıksız, capability olmadan,
`Type=notify` ve adla devredilen dinleyicilerle çalışmalı; hizmet yüzeyi
on adlı soket (beş kapı × IPv4/IPv6). Ürün ölçümü (systemd 257.13, iki koşu)
fd sırasının `Sockets=` sırasından farklı geldiğini gösterdi. Bugün yalnız
K-343 tek soketi vardı; `NOTIFY_SOCKET` okunmuyordu.

Minimal kapsam (core freeze `dogfood-change`): `proje.dil` `dinleyiciler`
alanı (P018), `dil çalıştır` öncesi adla devir doğrulaması (LISTEN_PID/
LISTEN_FDS/LISTEN_FDNAMES, aile/adres/kapı, IPv6 V6ONLY; ihlal çıkış 2 +
öneri), soketleri tutma; `NOTIFY_SOCKET` ile `READY=1`/`STOPPING=1` (tek
süreç ve K-343 yöneticisi). Gerçek systemd ölçümü ayrıca atomik yazımda
gereksiz `fchown`'ın `~@privileged` sandbox'ında SIGSYS verdiğini buldu;
aynı sahipte çağrı kaldırıldı (GB-152). Yeni grammar, kalıp, intrinsic,
yetkinlik, `dil::api::v1` ya da bağımlılık yok; Zee kodu adlı dinleyicilere
erişmez (A2).

Kanıt: `compiler/tests/adli_dinleyici_testi.rs` (karışık sıralı dört soket,
dokuz olumsuz devir, bildirimsiz proje, çocuk modu),
`web_cok_surec_testi.rs::isci_grubu_systemd_bildirimini_yalniz_yoneticiden_gonderir`,
`adli_dinleyici::testler`, `proje_testi` P018, `kalici_dosya` sahiplik
testleri; gerçek systemd 255 (`scripts/systemd-adli-soket-olcumu.py`, CI
ubuntu-24.04 adımı): READY 82 ms, UID≠0, CapEff/CapBnd 0, dört soket +
HTTP 200, fazla ad ve `BindIPv6Only=both` çıkış 2. spec/12 §8, spec/08
K-376 maddesi, ADR-162, RFC-0039 Aşama A1, GB-152,
[docs/adli-dinleyici-devri.md](adli-dinleyici-devri.md).

Açık: bağlantı yüzeyi ve `ağ-dinleyici` yetkinliği (A2), çok işçiye adla
aktarım, web dışı programda `READY=1`, HTTP dinleyicisinin adlı devirden
alınması.

Takip (CI kararlılığı): ölçüm adımı bir ubuntu koşusunda
`systemctl start …-web_v4.socket` ile aralıklı kırıldı. Kök neden: ölçüm
betiği kapıları geçici aralıktan seçip bırakıyordu; kapı runner'daki istemci
bağlantılarına verilebiliyordu. Docker systemd 255'te yoğun loopback
trafiği altında eski betik 0/12, yeni betik 12/12 (sessiz ortamda ikisi de
12/12). Düzeltme yalnız betikte: geçici aralık dışı, her ailede doğrulanan,
tekil kapılar; koşu başına benzersiz birim adı; başta eski birim temizliği;
soket başlatma hatasında status/günlük/`ss` teşhisi ve en çok üç deneme.
Ürün kodu değişmedi.

**K-376 UDP eki, ürün J, 14 Aralık.** Adlı UDP devri, paket sınırı,
gönderen IP ve kapısı ile yalnız o uca tek yanıt kapandı.
[Ürün J örneği](../dogfood/urun-j/datagram/ana.dil) önce P018/S036
veriyordu. [RFC-0054](../rfcs/0054-adli-udp-datagramlari.md), ADR-162,
spec/12 §8.1 ve GB-226 uygulama sınırını kaydeder. `adli_dinleyici_testi`
ters sırada TCP ve IPv6 UDP'yi, `ag_baglantisi_surec_testi` iki gerçek
göndericiyi ve kesme/birleştirme reddini, `ag_baglantisi_testi` yanıt
bütçesi ve iz reddini kanıtlar. DTLS ve ürünün canlı kabulü açık.

## K-374 — Erken red yanıtı okunmamış istekle RST'ye dönüşmesin

**Durum: KAPALI.** Kaynak: RFC-0041 (K-373) incelemesi; ZeeMail (urun-h)
70 KB multipart içe aktarma yanıtsız kesiliyordu. Yeniden üretim (yerel
Darwin, release ikili, `--web-proxy`, curl 8.7.1, 70 KB gövde):

| Senaryo | Önce | Sonra |
|---|---:|---:|
| Tek işçi, ham gövde (`--data-binary`) 413 | 000 (RST) | 413 |
| Tek işçi, multipart 413 | 000 | 413 |
| `Expect: 100-continue` ile 413 | 413 | 413 |
| 40 KiB başlık 431 | 000 | 431 |
| 3 işçi, ham gövde / multipart 413 | 000 / yarışa bağlı | 413 / 413 |
| 16 MiB yükleme ön kapısı 403, 20 MB 413 | — | 403 / 413 |
| Kapatmayan damlatıcının ardından tek işçide GET | — | ~2,0 sn |

Neden kodda: `ham_http_hatasi_gonder` red yanıtını yazar, çağıran
`continue` ile akışı düşürür. 413 (`govde_zarfini_denetle`), 431/400/408
(başlık okuma), 403 yükleme ön kapısı, kabul anındaki 403/503 gibi yollar
gövdeyi ya da başlığın kalanını okumadan döner; alım tamponunda okunmamış
bayt varken `close` çekirdeğe RST gönderir ve istemcinin henüz okumadığı
yanıt silinir (curl `000`, istemci `ConnectionReset`). `Expect` ile istemci
gövdeyi göndermeden beklediği için yalnız o kip yanıtı görüyordu. İçerik
türünden bağımsızdır. Spec/11 §5 "gövdeyi uygulamaya vermeden 413 döner"
diyordu; yanıtın gözlenebilmesi yazılı değildi.

Taranan diğer yollar: `web_istegini_baslat` içindeki 429/503/400/403
yanıtları gövde okunduktan sonra verilir (artık yok); rota 404/405 ve rota
yanıtları gövdenin tamamı okunduktan sonra `web_yanit_taslagini_yaz` ile
yazılır. Hepsi aynı `ham_http_hatasi_gonder` yolundan geçtiği için düzeltme
tek yerdedir; artık yoksa istemci yanıtı alıp kapattığı anda boşaltma biter.

Düzeltme: `istek_artigini_bosalt` başarılı ham red yazımından sonra
`shutdown(Write)` ile yanıt + FIN'i gönderir, istemcinin baytlarını en çok
2 sn (`HTTP_ISTEK_ARTIGI_SURESI`) ve en çok 16 MiB (yükleme
sınırı) okuyup atar; EOF, hata ya da bütçe sonunda kapatır. Bütçe
gerekçesi (K-372 ile tutarlı): karşı uç loopback reverse proxy'dir ve
tamponlanmış gövdeyi milisaniyelerde boşaltır; 2 sn okuma bütçesinin
(10 sn) beşte biridir ve yalnız red yolunda harcanır. Bağlantı başına en
kötü tutma `10 sn okuma + yanıt yazım bütçesi (K-372) + 2 sn` olur; yeni
sınırsız yol yoktur. Bayt sınırı yükleme sınırıdır: meşru hiçbir istemci
bundan büyük gövde göndermez. Normal (kabul edilen) istekler boşaltma
yapmaz. Yeni grammar, CLI, tanı, metrik alanı ya da `dil::api::v1` yok.

Kanıt: regression `security/erken-red-yanit-okunur` (kip
`native-web-erken-red`; düzeltme öncesi `yanıt yok: ConnectionReset` ×2,
sonrası 413 ve 431 gövdeleri, `200 tamam`, `damlatan bütçede bırakıldı`),
`web_profili_testleri` iki birim vakası (okunmamış gövdeyle 413 istemciye
ulaşır; süre ve bayt sınırı), spec/11 §5 ZORUNLU maddesi, ADR-017 K-374
eki, GB-151.

Bilinçli sınır: 16 MiB'dan büyük gövdeye verilen 413'te boşaltma bayt
sınırında biter ve istemci gönderimi sürüyorsa yine RST görebilir; 2 sn
içinde gövdesini bitiremeyen yavaş istemci de aynı. Boşaltma bağlantı
başınadır; tek işçide art arda K damlatıcı işçiyi K × 2 sn ek bekletebilir.

## K-371 — Dış etki hata eşlemesi; düz SMTP dış son tarihi

**Durum: KAPALI (düzeltme); PostgreSQL sorgu son tarihi K-375 ile kapandı.** Kaynak: K-370
web içi oran/kaynak reddini denetledi; aynı soru dış etki tarafı için
soruldu. SMTP, native HTTP istemcisi ve PostgreSQL adaptörünün bağlantı,
DNS, TLS, kimlik, sunucu yanıtı, boyut sınırı, havuz, kilit ve son tarih
hataları Zee yüzeyi/yakalanabilirlik/C-kodu/web HTTP kodu/CLI çıkışıyla
tablolandı ([denetim kanıtı](k371-dis-etki-hata-eslemesi.md)). Yeni
yüzeylerin hepsi yakalanabilir `Sonuç` (C029/C018/C025) döndürüyor; yanlış
HTTP kodu bulunmadı.

Bulunan hata: düz metin `ileti göndermeyi dene` (ve `… üzerinden` biçimi)
native adaptöre sabit 20 sn bütçe veriyor, dönüşte son tarihi denetlemiyordu;
ekli ileti yolu K-232'den beri dış son tarihin kalanıyla sınırlıydı. Gerçek
loopback'te yanıt vermeyen sunucu ve `1 saniye içinde`: düz yol 20,0 sn, ekli
yol 1,0 sn. Web'de isteğin son 20 saniyesinde başlayan düz gönderim 504'ü
50. saniyeye kadar itebiliyordu (site çekirdeği onay akışı rotası bu yolu
kullanır). Düzeltme: `GirdiCikti::eposta_gonder` yürütme bağlamından
`zaman_asimi_ms` alır, intrinsic ekli yolla ortak bütçe yardımcısını kullanır
ve dönüşte son tarihi denetler; native adaptör hazırlık süresini düşer. Sonrası
1,04 sn; son tarihsiz çağrı 20 sn tavanını korur. IO izi, grammar, tanı, CLI ve
`dil::api::v1` değişmez.

Kanıt: regression `security/smtp-son-tarih` (kip `smtp`),
`semantic_regresyon_korpusu_testi::smtp_son_tarih_fixture_dis_kalan_butceyi_kullanir`,
spec/23 ZORUNLU maddesi, ADR-110 K-371 eki.

Belge düzeltmesi: spec/25 havuz/TLS/bağlantı hatasını C026 sayıyordu; uygulama
okuma/değişikliğinde bu hata yakalanabilir C025'tir, C026 yalnız `dil göçür`.

Açık kalanlar: (1) PostgreSQL sorgusu son tarihe bağlanmaz — 1 sn son tarihte
`pg_sleep(4)` 4,1 sn, web'de `pg_sleep(33)` 504'ü 33. saniyede verir; iptalin
transaction/C027 etkisi tasarım ister → spec/25 AÇIK maddesi ve
[RFC-0042 taslağı](../rfcs/0042-postgresql-sorgu-son-tarihi.md) (K-375'te
kapandı). (2) Düz SMTP
yolu K-130 süreç-geneli bağlantı iznini almaz (ekli yol alır); işçi başına tek
bloklayan çağrı olduğundan ölçülen hata yok, eski yolun "değişmez" kaydı
spec/23'te sürer. (3) Eski `adresinden gelen yanıt` C018'i spec/11 §5 gereği
yakalanamaz 500 kalır; ürün yeni `HTTP isteğini dene` kalıbıyla 503'e
çevirebilir.
## K-375 — PostgreSQL sorgusu son tarihe bağlanır (RFC-0042)

**Durum: KAPALI.** Kaynak: K-371 açık sınırı, GB-149, spec/25 AÇIK maddesi.
Ölçüm yerel PostgreSQL 16 ile yeniden üretildi (ısınmış bağlantı, debug
ikili):

| Senaryo | Önce | Sonra |
|---|---:|---:|
| `1 saniye içinde` + `pg_sleep(4)` okuma | 4,00 sn | 1,00 sn |
| Eylem içi INSERT + `pg_sleep(4)` | 4,06 sn, 0 satır | 1,04 sn, 0 satır |
| Web `pg_sleep(33)` | 504, 33,0 sn | 504, 30,0 sn |
| İptal sonrası aynı havuzda sonraki sorgu / istek | başarılı / 200 | başarılı / 200 |

Neden kodda: PostgreSQL intrinsic'i son tarihi yalnız çağrıdan önce denetliyor,
adaptöre kalan süre vermiyordu; sürücü çağrısı süresizdi. Düzeltme RFC-0042
seçenek 1'in en küçük hâlidir: `GirdiCikti::postgresql_oku/degistir` HTTP gibi
`zaman_asimi_ms: Option<i64>` alır; native adaptör ifade başına transaction-local
`SET LOCAL statement_timeout`/`lock_timeout` uygular (açık transaction'da sorgu
savepoint'iyle, dışında tek okumalık `BEGIN … COMMIT`; oturum ayarı yok). Kendi
bitişimizden sonra gelen `57014`/`55P03` `db.deadline` sınıfıyla Ç001'e gider;
dönüşte dolmuş son tarih de değere dönüşmez. COMMIT bütçeyle iptal edilmez
(C027 korunur), iptal edilen okuma tekrar edilmez, son tarih bloğu eylem içinde
bitince sonraki süresiz ifade eski bütçeyi taşımaz. Son tarih yoksa ek round trip
yok. Grammar, tanı, CLI, IO izi ve `dil::api::v1` değişmez.

Kanıt: regression `runtime/postgresql-sorgu-son-tarihi` (kip `postgresql`,
sanal sunucu süresi: düzeltme öncesi sözleşmede bütçe yok ve 4000 ms, düzeltmeyle bütçe 1000 ve
1000 ms), `postgresql_testi` dört hermetik vaka, gerçek PostgreSQL TLS kapısının
11. vakası `izole_tls_son_tarih_iptali_savepoint_commit_tekrarsiz_ve_havuz_sagligi`
(yerel `--engine local` 11/11), `postgresql-recovery-v1.tsv` `son_tarih_iptali`
sütunu, spec/25 ZORUNLU/YASAK maddeleri, spec/09 sınırı, ADR-060 K-375 eki,
RFC-0042 kabul/uygulandı, GB-149 kapalı. Bilinçli sınır: ağ bölünmesinde istemci
socket okuması bütçelenmez (RFC-0042 seçenek 2 kapsam dışı).

## K-372 — Mutlak yanıt yazım bütçesi

**Durum: KAPALI.** Kaynak: K-369 test incelemesinin "okumayan istemci tek
işçiyi ~25 sn tutar" açık sınırı. Ölçüm (yerel Darwin, debug ikili, 2 MiB
`/buyuk` + küçük `/saglik`, 2 sn'de bir sağlık yoklaması):

| Senaryo | Önce | Sonra |
|---|---:|---:|
| Tek işçi, küçük yanıtı okumayan 1 istemci | etkisiz | etkisiz |
| Tek işçi, 2 MiB okumayan 1 istemci | 24,9 sn | 9,7 sn |
| Tek işçi, 2 MiB okumayan 3 istemci | 74,9 sn | 29,8 sn |
| Tek işçi, ~32 KiB/s okuyan 1 istemci | 41,5 sn | 25,8 sn (bütçe 26) |
| 2 işçi, okumayan 1 / 2 istemci | etkisiz / 24,8 sn | — / 14,9 sn |
| Linux (docker arm64), tek işçi, 8 MiB, ~40 KiB/s okuyan | >90 sn | 73,7 sn (bütçe 74) |

Bekleyen istekler 503 almadı; kabul backlog'unda gecikti (bağlantı izni
kabulde alınır, işçi yazımdayken kabul yapılmaz). Neden kodda: okuma
`son_tarihli_soket_oku` ile bağlantı kabulünden mutlak son tarih taşır
(spec/12, ADR-017 madde 1–2); yazım `set_write_timeout(10 sn)` +
`write_all` idi: süre her syscall'da yeniden başlar, kısmi ilerleme döngüyü
sürdürür, Darwin'de tek çağrı ilerledikçe süresini aşar (sonda: 10 sn zaman
aşımıyla 28 sn süren tek `send`). Linux'ta çağrı başına süre kısmi sayıyla
döndüğünden tutma süresi yanıt/okuma hızıyla sınırsızdır (8 MiB'da >90 sn
ölçüldü); 2 MiB yanıt Linux'ta büyüyen gönderim tamponuna ~9 sn'de sığar. Spec/12 ve
ADR-017 yalnız "10 saniye socket zaman aşımı" diyordu; ADR-113 bunun hard
wall-clock olmadığını açıkça not etmişti. Mutlak bütçe yasak değil, açıktı.

Düzeltme: `son_tarihli_yaz` yanıtı nonblocking yazar, `WouldBlock`
beklemesini Unix'te `poll(POLLOUT)`, diğer platformlarda ≤2 ms uykuyla son
tarihe kırpar (`WebTasima::yazilabilir_bekle`); mutlak bütçe `10 sn +
bayt / 128 KiB/s` (`HttpSinirlari::yanit_yazim_alt_hizi`), ayrıca 10 sn
ilerlemesiz yazım kesilir. Rota yanıtı ve ham 4xx/5xx yanıtları aynı yoldan
geçer. Aşımda bağlantı kapanır, mevcut yazım hatası metriği artar, K-327
kopma günlüğü `yanıt yazım bütçesi doldu` nedenini taşır, oturum mutation'ı
yazım hatası kuralıyla geri alınır. Yeni grammar, CLI, tanı, metrik alanı ya
da `dil::api::v1` yok.

Kanıt: regression `security/yanit-yazim-butcesi` (kip
`native-web-yazim-butcesi`; eski kodda `işçi 34 sn tutuldu`, yeni kodda
25,5 sn'de `bütçede serbest`), `web_profili_testleri` beş birim vakası
(bütçe formülü, sürekli ilerleyen okuyucu son tarihte, ilerlemeyen okuyucu
ilerlemesizlikte, bütçe içi tam yazım, gerçek okunmayan soket), spec/12
ZORUNLU maddesi, ADR-017 K-372 eki, GB-150. İlk CI turunda üç test
platform varsayımıyla düştü ve düzeltildi: Linux 2 MiB'ı tamponladı (kopma
yok, 9,5 sn), macOS'ta 4 KiB alma penceresi TCP'yi duraklatıp 10 sn
ilerlemesizlik kesmesini tetikledi, Windows 64 MiB nonblocking gönderimi
tamponladı; sahte taşıma testi kaba CI uykusunda 10 sn'yi aştı. Regresyon artık
bütçe formülünden türetilmiş sınır (+8 sn pay) ve kopma nedeninin yeni
mekanizmalardan biri olmasını (eski kodun `os error 35/11`'i değil) sınar.

Bilinçli sınır: bütçe bağlantı başınadır; tek işçide art arda K bağlantı
işçiyi K × bütçe bekletebilir (okuma tarafıyla aynı). İnternet sınırındaki
slowloris koruması proxy tamponlaması ve proxy zaman aşımlarında kalır.

## K-370 — Web oran/kaynak reddi 500 denetimi; oturum deposu reddi 503

**Durum: KAPALI.** Kaynak: ZM-F020 (K-365) ve ZM-F021 (K-368) aynı aileden
çıktı; sistematik denetim istendi. Bütün `RateLimitTuru` çağrı yerleri ve web
isteğinde yakalanamayan C-tanıları tablolandı
([denetim kanıtı](k370-web-oran-500-denetimi.md)). Oran kovalarının hepsi
(uç nokta, CSRF, parola doğrulaması, parola özeti, TOTP) aşımda 429, depo
hatasında 503 dönüyor; yeni oran açığı yok.

Bulunan tek hata: rota içinde `csrf belirteci` ya da `oturuma al` yeni oturum
kaydı için yer ararken oturum deposu reddederse (yalnız kimlikli kayıtlarla
dolu 4096 kapasite, depo IO hatası, 5 sn kilit sınırı) ret C022 tanısına ve
istek-yerel sınırda 500 "sunucu hatası" yanıtına dönüşüyordu; aynı kaynak
durumu istek commit'inde zaten 503 `web güvenlik durumu güvenle
kaydedilemedi` idi ve spec/12 depo IO/kilit hatasını 503 sayar. Gerçek native
`--web-proxy` worker'ında 4096 kimlikli oturumlu depoda oturumsuz `/form`
isteği `500` (stderr `kod=C022 … web oturumu kapasitesi dolu`).

Düzeltme: `WebGuvenligi` oturum yeri denetiminin hatasını iç önekle döndürür,
yorumlayıcı öneki `Ç003` iç nöbetçisine çevirir; istek döngüsü isteği geri
alır, nedeni operatör günlüğüne yazar ve commit yoluyla aynı sabit 503
gövdesini gönderir. Web isteği dışında C022 kalır. Yeni grammar, CLI ya da
`dil::api::v1` yok; `Ç003` iç nöbetçi kaydı.

Kanıt: regression `security/oturum-deposu-dolu` (kip
`native-web-oturum-deposu`, eski kod `form 500`), `web_guvenligi::tests::
yalniz_kimlikli_kayitlarla_dolu_depo_yeni_girisi_reddeder`, spec/12 ZORUNLU
maddesi `#989f1f5cf59b94c8`.

Değişmeyen (spec/11 §5 kararı): eski `adresinden getir` GET'inin C018 ağ
tanısı yakalanamaz ve 500'dür; yeni `HTTP isteğini dene`, PostgreSQL (C025) ve
e-posta (C029) zaten yakalanabilir `Sonuç` döndürür, ürün geçici dış hatayı
kendisi 503'e çevirebilir. C026 yalnız CLI göç/bağlantı yolundadır.

## K-368 — TOTP doğrulamasında giriş kovası aşımı 429 döner

**Durum: KAPALI.** Kaynak: `urun-h` sürtünmesi ZM-F021 (ZeeMail uçtan uca
MFA betiği: 6. doğrulamada doğru kod da "hatalı"). `kod gizli anahtarıyla
doğrulanıyorsa` web isteğinde giriş kovasının `totp` anahtarını (istemci
başına 300 sn/5) artırıyor, aşımda yanıt yazmadan `yanlış` dönüyordu; doğru
kod reddediliyor, rota "hatalı" yanıtını 200 ile gönderiyordu (gerçek native
sunucuda 6. ve 7. doğru kod "hatalı 200"). spec/12 oran tablosunda TOTP satırı
yoktu.

Düzeltme: aşımda kod denetlenmeden parola doğrulamasıyla aynı sabit 429
`çok fazla giriş denemesi` (depo hatasında 503) bekleyen ilk yanıt olur ve
native `rate_reject` metriği sayılır (K-365 sabitleri). Web dışında kova
yoktur. Yeni grammar, tanı, CLI ya da `dil::api::v1` yok.

Kanıt: `urun_e_yetkinlik_testi::totp_web_giris_kovasi_asiminda_dogru_kod_da_429_doner`
(eski kod 6. istekte 200), `totp_web_disinda_oran_kovasina_tabi_degildir`,
regression `security/totp-oran-asimi` (kip `web`), spec/12 tablo satırı ve
§5 ZORUNLU maddesi.

Açık: doğrulama aşımda rotaya `yanlış` döndürmeye devam eder; rota kendi
hesap kilidi sayacını artırabilir ve aşımı yanlış koddan ayıramaz (spec/12 §5
AÇIK maddesi). Ayrı değer ya da rota kesme `GirdiCikti` bool sözleşmesini ve
IO izi şemasını değiştirir; core freeze altında ürün kanıtıyla ayrıca karar
gerekir.

## K-367 — Şapkalı ünlülü köklerde kanonik üretim (zee-tr-2 adayı)

**Durum: AÇIK (zee-tr-2 adayı, V1 sonrası).** `compiler/src/morfoloji.rs`
içindeki `unludur`, `dar_unlu`, `genis_unlu` ve `kok_bicimleri` ünlü denetimi
`â/î/û` harflerini ünlü saymaz: son ünlü yoksa varsayılan `e` (`kâr` → `kâri`),
şapkalı ünlü atlanınca önceki ünlü (`rüzgâr` → `rüzgârü`), eksik hece sayısıyla
yumuşama yok (`kâğıt` → `kâğıtı`) ve çözücüde sahte ünlü-türemesi adayı
(`rüzgârı` → `rüzgâür`). Çözücü doğru yazımı (`kârı`) zaten aynı köke çözer.
Ölçülen etki (geçici yama, commit yok): uyumluluk kaydı `e6034e73…` →
`ede9b18a…`, 53.248 kanonik üretimin 10.306'sı ve ortak yüzeylerin 2.865
çözüm kümesi değişir, bağımsız conformance korpusu kırılır; yerel 120 Zee
projesinde `dil denetle` farkı yok. spec/13 ve RFC-0018 bunu `zee-tr-1`
içinde YASAK kırıcı değişiklik sayar; sınır spec/13'te AÇIK maddedir.
Basit "â→a sınıfı" düzeltmesi de yanlıştır (`hâl` → `hâlı`); doğru kural
şapkanın k/g/l inceltme işlevini ayrıca ele almalıdır (`kârı` ama `hâli`,
`usulü`). Bağımlılık: RFC + `zee-tr-2` gerçeklemesi + yeni uyumluluk kaydı +
proje/kilit geçişi + edition kararı. V1 kapısı değildir.

## K-365 — Parola özeti üretiminde giriş kovası aşımı 429 döner

**Durum: KAPALI.** Kaynak: `urun-h` sürtünmesi ZM-F020 (K-364 taslağı
sırasında 83d48cb ile doğrulandı). `parolanın argon2 özeti` web isteğinde
parola doğrulamasıyla aynı giriş kovasını (aynı istemci, kapsam `parola`,
300 sn/5) artırıyordu; spec/12 bunu tanımlıyor ama aşım yanıtını
tanımlamıyordu. Aşımda doğrulama 429 dönerken üretim adaptör hatasıyla C028
tanısına düşüyor, tanı istek-yerel hata sınırında 500 oluyordu (gerçek native
sunucuda 6. istek 500, ardından doğrulama 429).

Düzeltme (davranış daralır, yeni grammar/API yok): adaptör aşımda
`web_guvenligi::GIRIS_ORAN_ASIMI`, depo hatasında `GIRIS_ORAN_DEPOSU_YOK`
döndürür; intrinsic bu iki exact hatayı kullanıcıya sızmayan iç nöbetçi
`Ç002`ye (mesajı 429/503) çevirir; istek döngüsü isteği geri alır ve parola
doğrulamasıyla aynı sabit gövdeyi gönderir, işçi sonraki isteği alır. Native
aşım metriği `rate_reject` doğrulamayla aynı sayılır. Web dışı akışta kova
yoktur; yetkinlik kapalılığı ve adaptör üretim hatası C028 kalır. Eşzamanlı
görev sarmalayıcısı artık bütün `Ç` nöbetçilerini metinsel sarmalamaz.

Kanıt: `urun_e_yetkinlik_testi::argon2_ozeti_web_giris_kovasi_asiminda_dogrulamayla_ayni_429_doner`
(eski kod `[200, 500, 429, 200]`), `argon2_ozeti_web_disinda_oran_kovasina_tabi_degildir`,
regression `security/parola-ozeti-oran-asimi` (kip `web`), spec/12 §5 ZORUNLU
maddesi, hata kataloğu Ç002.

Açık ve kapsam dışı: özet üretimine ayrı kova ya da yakalanabilir `Sonuç`
biçimi grammar/API genişlemesidir, K-364 taslağının açık sorusudur. TOTP
doğrulaması giriş kovası aşımında yanıt yazmadan `yanlış` döner (429 değil);
ayrı takip.

## K-373 — İkili dosya yanıtı, multipart yükleme ve SMTP ek türü RFC taslağı

**Durum: KAPALI (taslak tamamlandı; RFC-0041 K-378 ile kabul ve
uygulamada).** [RFC-0041](../rfcs/0041-ikili-yanit-ve-ek-akisi.md):
`urun-h` (ZM-F022) web arayüzünde ek indirme, JS'siz form yüklemesi ve
PDF/görsel dışı SMTP eki istiyor. Üç eksik e63a439 kaynağıyla doğrulandı:
yanıt taslağı yalnız `Metin` gövdeli üç biçim, tür ilk karakterden,
`Content-Disposition` yazılamaz (`nosniff` zaten var); multipart yolu yok,
CSRF yalnız `X-Zee-CSRF` başlığından, multipart gövde 64 KiB form çözümüne
düşer (spec/26 multipart'ı "sözü değil" sayar); `EkTuru` kapalı dört değer,
tür yalnız uzantıdan, proje alanı yok. Üç katman: RFC-0040 katman C ile tek
tür/başlık kaydına "dosya" sınıfı (HTML/SVG/betik yok, `attachment`
varsayılanı, sandbox CSP, RFC 6266/8187 ad kodlaması), spec/26 yükleyicisine
akan sınırlı tek dosyalı multipart ve dosya parçasından önce ZORUNLU `_csrf`
(gövde diske akmadan red), varsayılanı değişmeyen kapalı aday tablodan proje
bildirimli SMTP ek türleri (makro/yürütülebilir yapısal yasak, imza denetimi,
antivirüs ürün/operatör sınırı). Core freeze altında uygulama yok; depo içi
reproducer katman açılmadan önce ürünün işi. V1 kapısı değildir.
Ürün ölçümüyle (23 Kasım 2026) iki ek bulgu: maskeli C029 yerel ek reddini
ağ hatasından ayırmıyor (katman C “ölçülebilir ret” şartı); 64 KiB üstü
gövdede 413 yazılıp gövde boşaltılmadan kapanıldığı için istemci RST alıp
yanıtı göremiyor (içerik türünden bağımsız, spec/11 §5 correctness boşluğu,
ayrı fix adayı).

## K-364 — WebDAV/CalDAV/CardDAV web adaptörü RFC taslağı

**Durum: AÇIK (uygulama sürüyor).** 28 Kasım 2026: proje sahibi
“RFC-0047 ilk dilimini uygula” kararını verdi; uygulama `dogfood-change`
olarak [ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md) ile dört dilimde
açılır ve on üç açık soru orada kabul/gerekçeli retle kapandı. **Dilim A
kapandı** (GB-185): durumlu türlü yanıt `… türünde <durum> durumuyla gönder`
(kapalı küme 200, 201, 207, 400, 403, 404, 409, 412, 415; her rota),
`text/vcard` metin türü, her rotada 405 + kanonik `Allow`, kayıt dışı yönteme
yoldan bağımsız 501, kanonik durum satırları ve gövdesiz 204; kanıt
`compiler/tests/dosya_yaniti_testi.rs::dav_a_*`, `rfc0040-c-207-xml`
`basarili`. **Dilim B kapandı** (GB-186): `yeni uygulama parolası`
(`zua1-` biçimi, `zuah1:` HMAC özeti, T063 üretim yeri, IO izi kaydında
üretim yok), kimlikli `uygulama_parolası_anahtarları` (döndürme, anahtar
ayrımı P015) ve doğrulama kitaplığı (sabit zamanlı özet, katı Basic, ASCII
katlama). **Dilim C kapandı** (GB-187): `dav istemcisi gerekli`,
PROPFIND/REPORT, T064–T067, `dav_kimlik_çözücüsü`, çerezsiz Basic kimlik
kararı, DAV kovaları, salt okuma, CSRF/Origin muafiyeti + `Sec-Fetch-Site`
reddi, ayrı `dav_kökeni`, otomatik OPTIONS; `rfc0040-a-*` S036 → T064.
**Dilim D kapandı** (GB-188): `isteğin "<ad>" başlığı` (Depth/If-Match/
If-None-Match; S051/S052/T068), ham DAV gövdesi (yöntem tavanları, 415),
ETag (S053/T069); korpus dokuz vakanın hepsi beklenen sonucunda. RFC-0047
**kabul, uygulandı**. K-364 açık kalır: ürün çözüm vakaları, saha kabulü
(Thunderbird/DAVx5/iOS, süre ve kova ölçümü) ve RFC-0040 D/G (XML ağacı,
well-known) alt RFC'si.

Önceki durum (taslak): [RFC-0040](../rfcs/0040-webdav-caldav-carddav-adaptoru.md):
`urun-h` takvim/kişi verisini standart masaüstü/telefon istemcilerine CalDAV
(RFC 4791) ve CardDAV (RFC 6352) ile sunmak istiyor. Ürünün çıkardığı altı
eksik 83d48cb kaynağıyla tek tek doğrulandı: kapalı yöntem kümesi (PROPFIND/
OPTIONS 405, `Allow` yok), Zee'nin istek başlığı okuyamaması, yanıt içerik
türünün ilk karakterden seçilmesi (XML → `text/html`) ve ETag/DAV/
WWW-Authenticate yokluğu, octet-stream dışı gövdenin 64 KiB form çözümü, Basic
yokluğu + Argon2 5/300 sn + `_csrf`/`Origin` zorunluluğu, well-known için
yalnız GET/303. Ek iki ürün sürtünmesi: Argon2 özet üretimi doğrulamayla aynı
giriş kovasını tüketip aşımda yakalanamayan C028 → 500 veriyor (spec metnine
aykırı değil, spec boşluğu; 429/`Sonuç` ve ayrı kova ayrı fix adayı) ve
iCalendar/vCard CRLF'i (`\r` kaçışı yok; öneri: türlü yanıtta çalışma zamanı
LF→CRLF, K-356'ya bağlanmaz). Yedi katman: yöntem kaydı, kapalı başlık okuma listesi, içerik
türü/başlık kaydı, DOCTYPE'sız sınırlı XML ağacı, uygulama parolası (128+ bit,
HMAC, cihaz başına iptal) ile çerezsiz Basic ve ayrı oran kapıları, açık
`dav istemcisi` politikasına bağlı CSRF/Origin muafiyeti, well-known keşif.
Core freeze altında uygulama yok. Depo içi DAV reproducer'ları 26 Kasım
2026'da korpusa girdi: A/B/C/E/F için dokuz tek dosyalı ret vakası
(`dogfood/urun-h/korpus/rfc0040-*.dil`; S036, S015, S037, T050, T060, T062),
köken [dav-reproducer.md](../dogfood/urun-h/dav-reproducer.md). 27 Kasım
2026'da proje sahibi onayıyla ilk alt RFC **taslağı açıldı**:
[RFC-0047](../rfcs/0047-dav-istemci-rotasi-ilk-dilim.md), ürünün “en küçük
çalışan uç” notuna göre A (PROPFIND/REPORT + PUT/DELETE, 405 + `Allow`, 501)
+ dar B (`Depth`, `If-Match`, `If-None-Match`; güven başlıkları kapalı) + dar
C (türlü yanıt + 207, `text/vcard`, ETag) + E (çerezsiz Basic, HMAC'li
uygulama parolası, ayrı oran kovaları) + F (`dav istemcisi gerekli` sınıfına
bağlı CSRF/Origin muafiyeti, PUT/DELETE dahil). RFC-0040 “E+F+A önce”
sırasından sapmanın gerekçesi RFC-0047'de, uygulama ADR'sine taşınacak; D
(XML ağacı) ve G (well-known) sonraki alt RFC'de. **Uygulama yok**:
compiler, grammar, tanı, CLI, spec ve dil yüzeyi değişmedi; uygulama ayrıca
`dogfood-change` kapısı ve proje sahibi kararı ister (büyük olasılıkla V1
sonrası). RFC-0039'a bağımlı değildir, büyük gövde tutamak ilkelini onunla
paylaşır. V1 kapısı değildir.

**ZM-ZEE-04 yöntemleri tamamlandı (14 Aralık 2026, GB-222).**
[Ürün H rotaları](../dogfood/urun-h/korpus/zm-zee-04-dav-yazma.dil)
ile MKCALENDAR, PROPPATCH, MKCOL ve DAV zamanlama POST'u derlenir.
`web_testi::dav_koleksiyon_ve_zamanlama_kimlik_sahip_kapsam_ve_govde`
her yöntemde tam yetkili sahibi, eksik kimliği, başka sahibi, sorguyla
sahte yolu ve yetersiz kapsamı sınar. Gerçek işçi medya türünü, ayrı
kökeni, çapraz site reddini ve form POST'unun CSRF korumasını sınar.
[ADR-182 eki](../adr/182-dav-istemci-rotasi-ilk-dilim.md) gereğince
koleksiyonların kalıcı yazımı, zamanlama teslimi ve istemci kabulü
üründe açıktır. JMAP gereksinimi aşağıdaki K-495'te ayrı izlenir.

## K-495 — ZM-ZEE-03 · JMAP HTTP ve Blob rotaları

**AÇIK · 15 Aralık 2026 · Ürün H.** Ürün, JMAP çağrılarını ve
ikili dosya aktarımını aynı kimlik denetimi altında yürütmek istiyor.
[Merkezi plan](master-plan.md) kapsamındaki bu talep, ZM-ZEE-04 ile
uygulanan DAV yöntemlerinden ayrıdır. Uygulama kararı verilmedi.
Çekirdek değişikliği için ürün kanıtı ve [ADR-059](../adr/059-paket-sahipligi-ve-core-freeze.md)
süreci geçerlidir. Bu iş v1.0.0 yayın koşulu değildir.

### rc.5 üzerinde doğrulanan sınırlar

`3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` kaynağının macOS arm64
ikilisiyle dört geçici proje üzerinde yalnız `dil denetle` çalıştırıldı.

| Deneme | Gözlem |
|---|---|
| Kimlik doğrulaması isteyen DAV GET, JSON yanıtı | Derleme denetimi geçti. |
| `/jmap/yukle/` önekli makine POST'u | T060. [Makine uç noktası](../rfcs/0046-makine-uc-noktasi.md) sabit yol ister. |
| Kimlik doğrulaması isteyen DAV GET içinde `Content-Type` başlığını okuma | S051. Başlık izinli listede yok. |
| DAV POST ile ham gövdeyi alıp JSON yanıtı üretme | Derleme denetimi geçti. Gelen JSON'un kabulü ölçülmedi. |

Kaynak incelemesinde [`dav_icerik_turu`](../compiler/src/cli/dav_ucu.rs)
POST için yalnız `text/calendar` kabul ediyor. HTTP isteği gönderilmedi
ve 415 yanıtı gözlemlenmedi. JSON yanıtı üretebilmek, JSON istek gövdesinin
işleyiciye ulaştığını kanıtlamaz.

### İstenen davranış ve kabul ölçütleri

- Ayrı HTTPS kökeninde açıkça seçilen, çerezsiz ve uygulama parolasıyla
  doğrulanan bir profil. GET ve POST için sabit ve önekli yollar.
  Kimliği veya yetkisi olmayan istekler işleyiciye ulaşmamalı.
- JSON gövdesi en çok 1 MiB, ikili yükleme en çok 25 MiB olmalı.
  Yükleme veri kökünde özel bir geçici dosyaya akmalı. İşleyici boyutu
  ve SHA-256 özetini alabilmeli. İki sınırda da tam boyut, bir bayt
  aşımı ve kesilen aktarım ayrı sınanmalı.
- İstek içerik türü güvenli okunabilmeli. [İkili indirmede](../rfcs/0041-ikili-yanit-ve-ek-akisi.md)
  doğru içerik türü, `Content-Disposition: attachment` ve
  `X-Content-Type-Options: nosniff` doğrulanmalı.
- Gerçek HTTP denemeleri hem JSON hem ikili veriyi kapsamalı.
  [DAV takvim rotaları](../adr/182-dav-istemci-rotasi-ilk-dilim.md)
  ve mevcut form CSRF koruması aynı kalmalı.


## K-498 — ZM-419 · CalDAV zamanlama başlıkları

**KISMEN KAPALI (26 Aralık 2026) · Ürün H.** Sahip kararı: K-577'yi taşıyan
yama sürümünden sonraki ilk dil işidir. İlk dilim uygulandı
([ADR-182 eki](../adr/182-dav-istemci-rotasi-ilk-dilim.md)): DAV rotası
`If-Schedule-Tag-Match` ve `Schedule-Reply` okur, `Schedule-Tag` yazar.
Açık kalanlar: MOVE ve COPY ile `Destination` doğrulaması, OPTIONS'ta
`calendar-auto-schedule` duyurusu ve ürünün kendi HTTP kabulü. Aşağıdaki
inceleme değişiklikten önceki durumu anlatır.

15 Aralık 2026: Ekip, 0233 laboratuvarında geçici
başlık uyarlamasıyla 43/43, bu uyarlama olmadan gerçek göçte 9/9 vakanın
geçtiğini bildirdi. Göç sonucu, zamanlama başlıklarının yerel HTTP
üzerinden çalıştığını göstermiyor. rc.5 ile bu kabul hâlâ açık.

### rc.5 kaynak incelemesi

`3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` sürümünde
[ayrıştırıcı](../compiler/src/ayristirici/dav_basligi.rs),
[DAV adaptörü](../compiler/src/cli/dav_ucu.rs) ve
[yorumlayıcı](../compiler/src/yorumlayici/dav_istegi.rs) yalnız
`Depth`, `If-Match` ve `If-None-Match` başlıklarını rotaya açıyor.
Rota yanıta yalnız `ETag` yazabiliyor. [OPTIONS yanıtı](../compiler/src/main.rs)
`calendar-access, addressbook` bildiriyor. [Yöntem listesinde](../compiler/src/agac.rs)
MOVE ve COPY yok. [Zamanlama POST'u](../rfcs/0047-dav-istemci-rotasi-ilk-dilim.md)
tek başına bu ihtiyaçları karşılamıyor.

### Ürünün istediği yerel HTTP denemeleri

- [RFC 6638 §8](https://www.rfc-editor.org/rfc/rfc6638.html#section-8)
  uyarınca `If-Schedule-Tag-Match` tek bir çift tırnaklı etiket,
  `Schedule-Reply` tek bir `T` veya `F` taşımalı. Ürün, eksik başlığı
  boş değer olarak okumak, çelişen tekrar veya bozuk biçimde HTTP 400
  almak istiyor. Katılımcı kaydı silerken `Schedule-Reply` yoksa `T`
  davranışı uygulanmalı, `F` ise yanıt gönderilmemeli.
- [Zamanlama nesnesi](https://www.rfc-editor.org/rfc/rfc6638.html#section-3.2.10)
  için başarılı GET ve PUT yanıtlarında `Schedule-Tag` kaynağın zamanlama
  etiketiyle eşleşmeli. `ETag` bağımsız kalmalı. Biçimi doğru ancak
  güncelliğini yitirmiş bir zamanlama etiketiyle PUT, HTTP 412 dönmeli.
- MOVE ve COPY için `Destination` hedef URL'sinin doğrulanması ayrıca
  ele alınmalı. Zamanlama koşulu kaynak URL'ye uygulanır. Hedef bir
  zamanlama nesnesiyse başarılı yanıttaki etiket hedefe aittir.
- OPTIONS yanıtının `DAV` başlığında
  [`calendar-auto-schedule`](https://www.rfc-editor.org/rfc/rfc6638.html#section-2)
  yalnız tam destek doğrulandığında duyurulmalı.

[Merkezi plandaki](master-plan.md) bu kayıt değerlendirme aşamasındadır.
Çekirdek değişikliği için [ADR-059](../adr/059-paket-sahipligi-ve-core-freeze.md)
kapsamında ürün kanıtı ve ayrı karar gerekir.

## K-354 — Ağ sunucusu yetkinliği çatı RFC taslağı

**Durum: AÇIK (taslak).** [RFC-0039](../rfcs/0039-ag-sunucusu-yetkinligi.md):
protokol motorları dahil bütünüyle Zee ile yazılacak bir e-posta sunucusunun
(SMTP 25/587/465, IMAP 143/993, dayanıklı kuyruk, DKIM/SPF/DMARC) istediği
yedi katman — dinleyici/bağlantı ve sınırlı CRLF satır okuma, sunucu TLS'i
ve STARTTLS, bağlantı başına görev ve engellemeyen IO, bayt/kripto
intrinsic'leri, DNS, dayanıklılık, güvenlik profili — ile ZeeOS'un uygulayacağı
adlı çoklu FD devri sözleşmesi ve kabul ölçütleri. Bugünkü eksikler kaynakla
doğrulandı (loopback IPv4 tek dinleyici, sunucu TLS'i/bayt türü/MX-TXT/RSA
yok, bloklayan adaptör dilimi). Core freeze altında uygulama yok; her katman
ayrı alt RFC, kayıtlı dogfood ürünü ve gerçek Zee kodu reproducer'ı ister,
ilk alt RFC dinleyici + engellemeyen scheduler. V1 kapısı değildir.

## K-366 — `.zep` Windows taşınabilirliği ve yayıncı paket adı

**Durum: KAPALI.** K-363'ün açık bıraktığı iki takip; aynı sınıf (paket
kimliği platforma ya da tarafa göre farklı karar veriyordu). GB-147.

1. `zep-windows-aygit-adi`: `.zep` üretici ve tüketicisi Windows ayrılmış
   aygıt adlarını (`CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`,
   `COM0`–`COM9`, `LPT0`–`LPT9`, `COM¹²³`/`LPT¹²³`; ASCII büyük/küçük harf
   duyarsız, uzantılı ve uzantı öncesi boşluklu hâlleri, klasör bileşeni) ve
   sonu nokta/boşlukla biten bileşenleri kabul ediyordu. macOS'ta (5801c89)
   `AUX.dil`, `kaynak./a.dil`, `bosluk /b.dil` taşıyan proje `dil paketle`
   ile paketlendi ve kuruldu; Windows Win32 katmanı bu adları aygıta açar ya
   da kırpar, kurulum ham OS hatası ya da yanlış girdiyle düşer. Artık
   `guvenli_arsiv_yolu` her platformda aynı "Windows ayrılmış aygıt adı"
   tanısıyla reddeder (spec/18, ADR-028 eki 8, RFC-0020 §3); saldırı korpusu
   92.
2. `paketle-proje-adi-alfabesi`: `dil paketle` ana projenin `proje` adını
   denetlemiyordu; `Uygulama`, `kötü ad` ve Kiril harfli adla imzalı paket
   (çıktı adı `kötü ad-0.1.0.zep`) üretiliyordu, tüketici (yerel bağımlılık
   P007, registry P017) aynı adı reddettiği için paket kullanılamazdı.
   Artık üretici ve imzalı yayın doğrulaması tüketicinin tek metnini
   (`proje::paket_adi_hatasi`) kullanır: P012 içinde P007.

Yeni tanı kodu, grammar, CLI ya da `dil::api::v1` değişikliği yok; kabul
kümesi daralır, wire biçimi ve kanonik fixture byte'ı aynıdır. Windows
çalışma anı kanıtı CI'nın windows-latest matrisindeki aynı regression ve
birim testidir (yerel Windows/wine yok; xwin derleme ve clippy yerelde).


**Durum: KAPALI (dilim; GB-109 açık kalır).** K-293/P33'ün kalan üç kanıt
alanından ikisi test kanıtı aldı; Unicode alanında bulunan altı açık minimal
düzeltildi (GB-146). Dosya yetkinliği kontrolü ile açma arası bu dilimde
yapılmadı: koordineli yerel dosya değişimi reproducer'ı araç incelemesince
reddedildi; yeniden denenmez ve etrafından dolaşılmaz.

1. **Paket/cache yayın süresi (davranış değişmedi).**
   `artefakt_dogrulama::kurulum::testler`: sekiz iş parçacığı aynı içerik
   adresine aynı anda kurar (dört tur); hepsi başarılı, tek exact ağaç, her
   dosya salt okunur, görünür ya da geçici kardeş kalmaz. Çöken sürecin yarım
   `.zee-paket-gecici-*` kardeşi yayın adına taşınmadığından okunmaz
   (belgelenmiş sınır: temizlenmez). Yayın adında eksik/kesik/aynı boyda
   değişmiş/fazladan dosya/fazladan klasör ağacı bir sonraki kurulumda exact
   tanıyla reddedilir ve onarılmaz. `registry::istemci::testler::yayin`:
   `durum-v1.json` yayımlanmadan kalan nesneler çevrimdışı P016 cache miss'tir,
   sonraki çevrimiçi güncelleme aynı nesneleri baytça doğrulayıp yeniden
   kullanır; aynı adreste kesik nesne ağ varken de iyileştirilmez (P016, durum
   ve nesne aynen kalır); süre sınırı kesindir (bitimden 1 sn önce kabul, tam
   anında ve sonrasında ret), eskiyen zincir durumu değiştirmez, çevrimdışı
   kip son kabul anıyla açılır ve güncellik iddia etmez; yeni süreli zincir
   kabul anını ilerletir, eski sürüm P013'tür. Sekiz eşzamanlı güncelleme
   sekiz nesneyi tek kez, kendi adresinde, salt okunur yayımlar; nesne
   klasöründe boş `.zee-yazma-kilidi` dışında gizli dosya kalmaz.
2. **Unicode gösterim/rename/registry (altı düzeltme, regression
   `native-unicode-kimlik`).**
   - `paket-adi-homoglif`: `gecerli_paket_adi` `is_alphabetic` kullanıyordu;
     Kiril/Yunan homoglifi (`раket`), CJK, bağ harfi (`ﬁ`), `ǆ`, `ⅰ`, `ª` ve
     birleştirici im (U+0345) kabul ediliyordu. Artık lexer'ın
     `harf_gecerli` kümesinin küçük harfleridir (spec/07); yerel bağımlılıkta
     P007, uzakta P017.
   - `zep-harf-katlama-cakismasi`: `.zep` üretici ve tüketicisi büyük/küçük
     harf katlamasından (tam büyük → tam küçük → NFC) sonra aynı olan, farklı
     yazılmış yolu/klasör önekini reddeder. Önceden Linux kuruyor, macOS
     `File exists`, klasörde ise ağacı yayın adına taşıdıktan sonra
     "fazladan kaynak" ile düşüp bozuk kurulumu yerinde bırakıyordu (spec/18,
     ADR-028 eki).
   - `zep-alm-bidi`: yol bidi kümesinde ALM (U+061C) yoktu; 12 bidi biçim
     karakterinin tamamı artık `gorunmez_bicim_imi`dir; saldırı korpusu 81.
   - `birim-harf-farki`: `çay birimini kullan` macOS/Windows'ta `Çay.dil`'i
     bağlıyor, Linux'ta bulamıyordu; NFD saklanan `çay.dil` Linux'ta
     bulunamıyordu. Ad diskteki adla NFC-birebir eşleşir; harf farkı her
     platformda aynı A010 metnidir, NFD ad proje kaynak listesinden her
     platformda bağlanır (spec/07).
   - `lsp-yeni-ad-alfabesi`: LSP yeniden adlandırma `is_alphanumeric` ile
     Kiril, CJK, bağ harfi ve rakamla başlayan adı kabul edip derlenmeyen
     kaynak üretiyordu; artık `result: null`.
   - `kabul-gerekcesi-bidi`: kilide yazılan kabul gerekçesi, targets duyuru
     kimliği ve registry paket adı yalnız Cc denetim karakterini reddediyordu;
     bidi/sıfır genişlikli/BOM (Trojan Source) artık reddedilir (spec/19).
   Doğrulanan, değişmeyen davranış: NFC/NFD `.zep` kuralı, bidi'li paket adı
   (zaten reddediliyordu), `Puan` gibi büyük harfli yerel ad yeniden
   adlandırması. Yeni tanı kodu, grammar, CLI ya da `dil::api::v1` değişikliği
   yok; `proje→sozcukleyici` ve `lsp→sozcukleyici` katman kenarı eklendi
   (tek alfabe kaynağı).

Açık sınırlar ve takip: ana projenin kendi `proje` adı (yayıncı tarafı)
denetlenmez; tüketici bu adı reddettiği için yayımlanan böyle bir paket
kullanılamaz. Windows'ta sonu nokta/boşluklu yol ve aygıt adları (`CON`,
`NUL`) arşivde yasak değildir; kurulum doğrulaması fail-closed düşer.
(İkisi de K-366'da kapandı.)
Morfoloji takibi: `Kâr` adı için belirtme eki `Kârı` yerine `Kâri` üretilir
(şapkalı ünlü uyumu; güvenlik dışı). GB-109 dosya yetkinliği alanı nedeniyle
`acik` kalır.

## K-369 — Sahipli süreç ve yük testlerinde dört aralıklı hata

**Durum: KAPALI.** Test sağlamlaştırması; ürün davranışı, betikler ve
`compiler/src` değişmedi. 21.11.2026'da ilgisiz PR'larda aynı aileden dört
aralıklı hata görüldü; hepsi tek başına geçiyordu. Her biri yük altında
yeniden üretildi ve kök nedeni ürün/test diye kanıtla ayrıldı:

- `http_service_hazirlik` (ubuntu CI, `service refused`): CI izi
  `configuration` içindeki iki farklı worker portu şartında düşüyordu.
  setUp iki portu sırayla `bind(0)`+kapatma ile seçiyordu; bırakılan geçici
  port yeniden verilebilir. Linux VM'de eski desen 200 000 denemede 10 kez
  aynı portu verdi, yeni desen (iki soket portlar okunana dek bağlı) 0.
- `native_listener_nesil_admission_kota_ve_metrik_kompozisyonu`
  (`owned group cleaned before wait foreign survived`): yabancı süreç
  `sleep(60)` idi, test tek başına 34 sn, 6× CPU yükünde ~72 sn sürüyor; 3/3
  düştü ve yabancı süreç `exit=0` ile (öldürülmeden) kendiliğinden bitmişti.
  Ürün tarafı ayrıca ölçüldü: test artık temizliği anlık denetimle değil,
  yerli torunun miras aldığı borunun son tarihli EOF'u ile doğrular (grubun
  bütün yazarları gitti); yabancı süreç 1 saat uyur ve çıkış kodu raporlanır.
  Darwin dahil yükte EOF geldi; sahipli grup temizliği doğru.
- `isci_grubu_systemd_soketiyle_yeniden_baslatmada_istek_kaybetmez`
  (`yetersiz yük`): paralel test ikilileri yükünde 9/10 düştü, hepsinde
  0 başarısız istek (38–49 istek); 1 sn sabit ısınma + toplam > 50
  varsayımıydı. Yük ön koşulu artık son tarihli yoklamadır: 20 istek, her
  yeniden başlatmadan önce +12 yeni istek; sıfır kayıp sözü aynen kalır.
  Aynı testte ikinci arıza `AddrInUse` (kapı bağlama satırı): kapı
  `bos_kapi` ile sınanıp bırakılıyor, sonra yeniden bağlanıyordu
  (seç-bırak-bağla). Paralel testlerin fork→exec penceresi bırakılan sınama
  soketini kısa süre tutabilir. Eski kodla `isci_grubu` filtresi yükte 10
  koşuda 1 kez aynı satırda düştü. systemd soket devri testleri dinleyiciyi
  kilitli aralıktan seçip bırakmadan bağlar; bağlama `AddrInUse` ile düşerse
  yeni kapıyla sınırlı kez dener (40 yük koşusunda 0 AddrInUse).
- Aynı sınıf, kapıyı ürünün bağladığı yolda:
  `isci_grubu_art_arda_hizli_cokuste_durur_ve_saglik_ara_durumlarini_bildirir`
  yükte "sağlık portu açılmadı" ile düşüyordu; eklenen tanı yöneticinin
  `web işçi grubu …:<kapı> dinleyemedi: Address already in use` ile çıktığını
  gösterdi. Test yalnız bu bağlama reddinde taze kapılarla en çok 8 kez
  yeniden başlatır; diğer erken çıkışlar günlükle düşer. Ürün davranışı
  doğru (bağlanamayan kapıda çıkış 1 ve açık ileti).
- `native_web_kopma_regresyonu_gercek_worker_ile_korunur` (tam yükte sonraki
  istek 25 sn yanıtsız; worker `os error 35` = EAGAIN yazdı): kopan istemci
  soketi ham `libc::socket` ile CLOEXEC'siz açılıyordu. Paralel testlerin
  başlattığı çocuklar fd'yi miras alınca `drop` gerçek kapanış olmuyor, RST
  gitmiyor, worker yazımda socket zaman aşımını bekliyordu. Deney: fd bir
  `sleep 40` çocuğuna sızınca sonraki istek 40,27 sn (sızıntısız 0,26 sn).
  Soket artık exec'te kapanır (Linux `SOCK_CLOEXEC`, diğer Unix'te oluşturma
  anında `FD_CLOEXEC`) ve helper bunu değişmez olarak denetler; bayrağı
  kaldıran mutasyon testi hemen kırar.

Önce/sonra (aynı makine, paralel test ikilileri + 28 CPU süreci; native-listener
için 84 CPU süreci): native-listener 4/4 düştü → 3/3 geçti (28 CPU + ikililer
3/3); systemd soket yükü 9/10 düştü → 5/5 geçti (87–93 istek, 0 kayıp);
`isci_grubu` filtresi AddrInUse 1/10 → 0/46 (port 0 ara sürümü 40, son sürüm 6 koşu; sağlık testi bağlama reddi yeniden başlatmayla 0); kopma ve http-service tek
başına yükte yeniden üretilemedi (kopma 55/55, mekanizma deneyle kanıtlı;
http-service port tekrarı Linux'ta 1/20 000) → 10/10 ve 10/10.
Açık sınır (ürün, bilinçli): okumayan bir istemci tek işçiyi ~25 sn tutar;
ADR-017/spec/12 yanıt yazımında mutlak bütçe değil syscall başına 10 sn
socket zaman aşımı tanımlar, kısmi ilerleme süreyi yeniler. Slowloris
koruması reverse proxy buffering'dedir (`docs/web-production-profili.md`).

## K-362 — P33 kanıt dilimi: bağımsız HTTP kâhini ve oturum çökme kesitleri

**Durum: KAPALI (dilim; GB-109 açık kalır).** K-293/P33'ün beş kanıt alanından
ikisi test kanıtı aldı; davranış değişmedi, compiler bug bulunmadı.

1. **Bağımsız HTTP parser kâhini.** `compiler/tests/ortak/http_kahini.rs`
   zee `HttpIstegi::ayristir` sonucunu `httparse` 1.10.1 (yalnız dev/fuzz
   bağımlılığı; `ureq-proto` ile aynı kilitli sürüm, yeni crate yok) ve RFC
   9112 §6.3 gövde çerçevesiyle karşılaştırır. Sözleşme: zee kabul ederse
   kâhin aynı başlık sonunu, request-line'ı, başlık değerlerini ve gövdeyi
   görür; kâhinin reddettiğini zee kabul edemez. zee'nin reddedip kâhinin
   kabul ettiği her girdi şu belgelenmiş katı ret sınıflarından birine
   dayanmalıdır: istek satırı öncesi boş satır, yalın LF, origin-form dışı hedef
   (`*`, absolute-form, `#`, ASCII dışı), başlık değerinde obs-text,
   Transfer-Encoding (TE+CL dahil), çoklu Content-Length (eşit değerli de),
   geçersiz Content-Length (`+`, liste, onaltılık, taşma), Content-Length
   dışı fazla/eksik bayt (pipelining yok), NUL/geçersiz UTF-8 gövde. Kanıt:
   `http_kahini_testi` (kalıcı fuzz korpusu; request-line, obs-fold, yalın
   CR/LF, NUL, geçersiz token ve smuggling vakaları; 40 000 deterministik
   üretilmiş istek, her katılık sınıfına ulaşıldığı denetlenir; üç tohumun
   her baytında tek bayt ekleme/değiştirme/silme; 16 KiB sınırında büyük
   başlık bölümü) ve aynı kâhini koşan `http_istegi` fuzz hedefi. Belgelenmemiş
   ayrılık 0; zee'nin kâhinden gevşek olduğu girdi bulunmadı. Yerel macOS
   libFuzzer koşusu (sanitizer'sız; ASan'lı stable derleme yerelde başlangıçta
   asılı kalıyor, nightly ASan hedefi `fuzz.yml`'da aynı kâhini koşar) 181 sn'de
   1 899 384 girdi, 0 bulgu; korpus depoya alınmadı. Duyarlılık
   denetimi: TE reddi geçici olarak kaldırılınca test kırılır. Başlık
   sınırının sahibi native okuyucudur:
   `web_profili_testleri::istek_baslik_siniri_exact_baytta_431_verir`
   (tam 16 KiB kabul, +1 bayt ayrıştırıcıya ulaşmadan 431, sınırdan fazla
   okunmaz).
2. **Oturum kalıcılığının çökme kesitleri.** `web_guvenligi::tests::kesit`
   web deposu commit'inin her `kalici_dosya` adım noktasında (kilit →
   Windows kurtarma → metadata → geçici yazım+`sync_all` → rename /
   `ReplaceFileW` → Windows yedek silme → klasör eşzamanlama) depo klasörünün
   görüntüsünü alır. Her görüntüde hedef tam eski ya da tam yeni bayttır
   (değiştirme öncesi eski, sonrası yeni); yeni süreç depoyu açar, oturum
   görünürlüğü buna uyar ve depoya yeni commit yazılabilir. Rename öncesi
   görüntüde geçici dosya 0/1/yarı/eksik-bir bayta kesilse de hedef ve
   kurtarma etkilenmez; Windows'ta eski hedef yedeğe taşınmış yarım
   `ReplaceFileW` görüntüsünde ilk kilit alımı eski bütünü geri koyar. Giriş
   ve çıkış commit'i ayrı sınanır. Commit adım günlüğü `commit-dondu`
   kaydını klasör eşzamanlamasından sonra gösterir; her adımda sistem
   çağrısı hatası commit'i `Err` yapar (yedek silme K-351 gereği en iyi
   çaba). `web_profili_testleri::kalici_oturum_commiti_dusunce_basari_yaniti_ve_cerez_gitmez`
   main.rs'nin `Err`de başarı gövdesi ve `Set-Cookie` göndermeden 503
   yazdığını kanıtlar (düşmeyen aynı akış 200 + `Set-Cookie` verir).
   Belgelenmiş sınır: klasör eşzamanlaması rename'den sonradır; o adım
   düşerse istemci 503 alır ama hedef yenidir (giriş için belirteci kimsenin
   bilmediği öksüz oturum, çıkış için fail-closed iptal). Unix'te çökmeden
   kalan geçici dosya okunmaz ama silinmez. Kesitler kullanıcı alanından
   görünen disk durumudur; sayfa önbelleği kaybı `sync_all` sırasına dayanır,
   güç kesmesi donanım testi değildir.

Açık (bu dilimde yapılmadı): dosya yetkinliği kontrolü ile açma arası
(koordineli yerel dosya değişimi reproducer'ı araç incelemesince reddedildi;
yeniden denenmez ve etrafından dolaşılmaz), paket/cache yayın süresi, Unicode
gösterim/rename/registry alanları. Takip: 431 yanıtında okunmamış istek
baytı varken bağlantı kapanışı istemciye RST olarak ulaşıp 431 gövdesini
kesebilir (gerçek soket deneyinde gözlendi; güvenlik etkisi yok, ret yine
uygulanır).

## K-361 — Registry kalıcı durumunda eşzamanlı güncelleme düşmesi

**Durum: KAPALI.** ADR-075 eki, spec/19, GB-145. K-353'ün açık bıraktığı son
iyimser CAS: registry istemcisi `durum-v1.json`'u kilit dışında okuyup
zinciri ağdan doğruladıktan sonra kilit altında tek bir karşılaştırmayla
yayımlıyordu; yeniden deneme yoktu. Aynı projede eşzamanlı iki çevrimiçi
çözümden ikincisi, aynı zinciri getirse bile, `P016 … başka bir süreççe
değiştirildi` ile düşüyordu. Kilit ağ süresince tutulamaz (5 sn bekleme
sınırı), bu yüzden okuma kilit dışında kalır; yayın artık
`kalici_dosya::kilit_altinda_guncelle` ile uzlaştırılır: başlangıç byte'ları
yerindeyse yazılır, değilse güncel durum aynı pencerede doğrulanıp rol rol
sürüm+özetle karşılaştırılır — aynı zincir dokunulmadan, ileri zincir yazılarak
kabul edilir; daha yeni durum ezilmez ve geride kalan güncellemenin sonucu o
durumla çevrimdışı yeniden doğrulanır (yeni duyuru eski zincirle atlanamaz);
aynı sürümde farklı özet/karışık sıra P013. Kanıt:
`registry::istemci::testler::eszamanli_guncellemeler_durumu_uzlastirir_ve_geri_gitmez`,
`zincir_sirasi_karisik_gorunumu_celiski_sayar`, regression
`registry-durum-cekismesi` (`native-registry-durum-cekismesi`; iki gerçek iş
parçacığı, engel+kanal ile uykusuz yarış; düzeltme öncesi `aynı zincir
başarılı 1 / ileri P016 / geri P016 / çelişki P016`, sonrası `2 / 4 / 4 /
P013`). Açık sınır: `kalici_dosya::atomik_karsilastir_ve_yaz` artık
üretimde çağrılmaz, genel ilkel olarak kalır.

## K-360 — Grup işçisinde kabul ile SIGTERM arasındaki bağlantı kaybı

**Durum: KAPALI.** ADR-161 eki, ADR-034 revizyonu, spec/12, GB-143. K-353'ün
açık bıraktığı son sıfır kayıp boşluğu: istek döngüsü kabul sonrası kapanış
denetiminde yalnız native profili paylaşılan dinleyici sayıyordu; K-336 grup
işçisi (`adopt_group`) de dinleyicinin yalnız bir kopyasını tuttuğu hâlde
kabul ile denetim arasına SIGTERM düşerse kabul edilmiş akışı düşürüyordu.
Ortak dinleyici yöneticide/systemd'de açık kaldığından o istek
kayboluyordu (K-343 sözü 0 kayıp). Düzeltme: devralınan her dinleyici
paylaşılan sayılır; kabul edilen istek yanıtlanır, sonraki `istek_al`
döngü başı denetimi kabulü durdurur. Doğrudan bind tek süreç K-253
sınırını korur. Kanıt: `web_profili_testleri::grup_iscisi_kabul_sonrasi_term_istegi_tamamlar`
(gerçek grup devralma yolu, kabulden hemen sonra gerçek SIGTERM; düzeltme
öncesi kırılır), regression `isci-kabul-term-penceresi`
(`native-isci-kabul-term`, Linux ptrace ile `accept4` dönüşünde
belirlenimli pencere; eski `kayıp 3`, yeni `korundu 3`, 30 tekrar 0 hata)
ve Linux (arm64 VM) systemd soket ölçümü: 5 koşu × 5 `systemctl restart`,
3799 istek, 0 başarısız. Açık: macOS'ta regression
kipi ignored (ptrace/`/proc` yok); birim testi macOS'ta da koşar.

## K-353 — Çok işçi yeniden başlatmasında web deposu 503'ü

**Durum: KAPALI.** ADR-034 revizyonu, spec/12, GB-142. K-343 systemd soket
ölçümü (Actions koşusu 44682814581, `test (ubuntu-24.04)`) 1117 istekte bir
503 ve aynı yeniden başlatmada 1396 ms'lik istek gördü; K-343 sözü sıfır
kayıptır. Ölçüm yapay değildi: `--web-proxy` ortak deposu
`.zee/web-durumu-v1.json` her istekte durumu yazma kilidi dışında okuyup
ayrıştırıyor, kilit altında eski byte'larla karşılaştırıyor (CAS) ve
çakışmada baştan alıyordu; 128 ardışık çakışmada istek `oran sınırı/web
güvenlik deposuna erişilemedi … 128 kez değişti` ile 503 oluyordu. Çok işçide
yavaş süreç (yeniden başlatmada yeni açılan işçi, büyümüş depo) her turu
kaybedebiliyordu; yerelde 8 işçi/32 istemci sabit yükte yeniden başlatmasız
da üretildi (1443 istekte 3× 503, en uzun 2,4 sn). Düzeltme: yeni
`kalici_dosya::kilit_altinda_guncelle` oku-değiştir-yaz'ı tek kilit
penceresinde yapar; ilerlemeyi ADR-075 kilit kuyruğu verir, tek sınır 5 sn
kilit beklemesidir. Kanıt: regression `web-depo-cekismesi`
(`native-web-depo-cekismesi`; düzeltme öncesi `503 3`, sonrası
`başarılı 3`), `kalici_dosya::tests::kilit_altinda_guncelle_yazari_bekletir_ve_reddi_yazmaz`,
aynı yükte 0 ret (en uzun 1,0 sn) ve Linux systemd ölçümü tekrarları. K-343
ölçümü artık ret gövdesini de raporlar. Registry durumundaki
(`registry/istemci.rs`) aynı iyimser CAS K-361'de kapandı. Grup işçisinde kabul ile SIGTERM
sonrası denetim arasına düşen bağlantının düşürülmesi K-360'ta kapandı.

## K-352 — Mixed-revision iptal testi yükten bağımsız

**Durum: KAPALI.** Test sağlamlaştırması (betik ve ürün davranışı değişmedi):
PR #42 macOS koşusu 44612598865'te K291 hazırlık testi
`scripts/tests/mixed-revision-test.py::Cases::test_legacy_private_identity_adapter_bounded_and_global_binding_restored`
iptali 0,325 sn'de gözledi, sınır 0,3 sn idi; aynı SHA diğer koşuda geçti.
Neden testteydi: `legacy_deadline` uyku döngüsü `stop`'u 20 ms dilimlerle
denetliyor (sınırı aşan yoklama aralığı değil); 0,3 sn duvar saati sınırı
`threading.Timer` uyanması ve yüklü koşucudaki iş parçacığı zamanlamasını
ölçüyordu. Test artık iptali olay olarak doğrular: iptal eden iş parçacığı
eski betik gerçekten yoklama uykusuna girince `stop`'u kurar; son tarih
1 saat ileride olduğundan yalnız iptal reddedebilir; her uyku dilimi ≤ 20 ms,
`stop` sonrası en çok bir dilim başlar ve ret 100 sn'lik uykudan çok önce
(30 sn içinde) gelir. Kanıt: 0,5 sn dilimli yoklama mutasyonu testi kırar;
2×çekirdek CPU yükünde 40/40 geçer.

## K-351 — Kalıcı yazım hatasında adım bağlamı ve silinemeyen yedek

**Durum: KAPALI.** ADR-032 eki, GB-141. Windows CI koşusu 44576442062'de
`iki_yazar_satir_kaybetmez` IO grubunun 8× yavaşladığı (16,4 sn) bir disk
durmasında düştü: yazar a `TimedOut`, yazar b `NotFound (os 2)`; 600 turluk
A/B yeniden üretmedi, hata adım taşımadığından NotFound'un kaynağı
bilinemedi. Her kalıcı yazım adımı (kilit, kurtarma, mevcut okuma, metadata,
geçici yazım, `rename`/`ReplaceFileW`/`MoveFileExW`, yedek geri alma, klasör
eşzamanlama) hatasını adla sarar, `ErrorKind` korunur. Başarılı
`ReplaceFileW` sonrası yedek silinemezse yazım artık hata değildir; hedef
varken duran yedek sonraki kilit alımında silinir. `ReplaceFileW` 2/3 artık yedeği koşulsuz silip
`MoveFileExW(REPLACE_EXISTING)`'e geçmez: yedek varsa eski bütün geri kurulur,
ilk yerleştirme yalnız hedef ve yedek yokken ve ezmeden. Kanıt:
`kalici_dosya::adim::tests` (disk durması enjeksiyonuyla `TimedOut` +
`yazma kilidi` adımı, Windows yedek silme hatası), `yasam_dongusu` artık yedek
dalı, regression `yedek-artigi-diriltmez` (`native-yedek-artigi`, Windows).
Açık: NotFound'un sistem çağrısı yeniden üretilemedi; tekrarında ileti adımı
gösterir.

## K-350 — Worker supervisor kampanyasında değer içermeyen hata tanısı

**Durum: KAPALI** (test tanısı; ürün davranışı değişmedi). macOS CI'da
`worker_supervisor_testi` bir koşuda (25 vakada 1 error)
`Native.test_real_credential_composition_secret_stays_off_log` ile düştü;
harness yalnız vaka adını yazdığı için istisna sınıfı görünmüyordu.
K-339 (`CREDENTIALS_DIRECTORY`) bağı incelendi ve dışlandı: CI ortamında
değişken yok, bu durumda okuma birebir eski ortam yoludur; değişken olsa
bile sonuç zamandan bağımsız (deterministik) olur ve ret işçiyi hazır
olmadan bitirir — bu `until` AssertionError'ı (F) üretir, gözlenen ise
assertion dışı istisnadır (E). Master'da yerelde 60 + yük altında 120
tekil ve 16 tam paket (400 vaka) koşusunda yeniden üretilemedi; 19 Kasım'da
#26 sonrası ~77 `dil` koşusunda tek örnek. Kök neden iddia edilmez.
`printErrors` artık her başarısızlıkta istisna sınıfı, aşama, bu dosyadaki
fırlatan satır(lar) ve son 16 süpervizör olay adını yazar; ileti, fixture
değeri ve ortam yazılmaz. Fixture çıkışı assertion dışı istisnalara da olay
zaman çizelgesini ekler. Zaman aşımları değişmedi.
Ek (19 Kasım, ubuntu): `Native.test_real_child_crash_cleans_peer` bir koşuda
`rejected` ile düştü (olaylar: build, worker_started×2, state/unready,
metrics×2, stopping, stopped). Olası mekanizma: fixture `--startup-timeout 3`,
`--poll-seconds` alt sınırı/varsayılanı 2 → tek yeniden deneme probe'u
(t≈2 sn); o probe ≥0,5 sn takılır ya da kapı geç yazılırsa supervisor
"startup" ile reddeder. Hazır olması beklenen fixture'lar artık 7 sn bütçe
(≥3 probe: t≈0/2/4/6) kullanır; ret fixture'ları 3 sn'de kalır. Supervisor
`metrics` olayı `probe_failures`'ı değer içermeyen sınıflara ayırır
(`probe_failure_timeout|connection|response|http`, toplamı eşit, hiçbir karar
bunlara bakmaz; `docs/worker-supervisor.md`); tanı satırı her olayda
`healthy_workers`, `application_ready`, probe sayaçlarını ve ret kodunu yazar.
`pdf-plugin-host.py` yardımcı SHA-256 sabiti yenilendi. Ürün kararları değişmedi.

## K-346 — Eşzamanlı ekleme ve eylem geri alması

**Durum: KAPALI.** ADR-075 eki, GB-137. Düz `ekle` süreçler arası
kayıpsızdı (4 × 1000 → 4000); kayıp eylem geri almasındaydı: gerçek adaptör
eylem başı yedeğini ve bıraktığı içeriği yazma kilidi dışında okuyordu,
araya giren sürecin başarılı satırı geri almada siliniyordu (1000'de 48).
`kalici_dosya` artık önceki/yayımlanan içeriği yazım ve silmeyle aynı kilit
penceresinden döndürür (`atomik_satir_yaz_izli`, `atomik_sil_izli`); eylem
defteri iki dokunuş arasındaki yabancı değişimi çatışma sayar, geri alma C021
verir (spec/11 ZORUNLU maddesi). `O_APPEND` reddedildi (yarım satır görünür,
çökme kuyruğu, Windows metadata/K-342 sözü). Kanıt: regression
`eszamanli-ekleme-geri-alma` (`native-eszamanli-ekleme`, 2 yazar × 1000 + 2
geri alan süreç, üç platform), `kalici_dosya::tests` ve dil ikilisinde
deterministik çatışma testi. Açık sınır: büyük dosyada ekleme bütün içeriği
yeniden yazar (performans).

## K-347 — Taşıma yedeği ve `proje.dil` güncellemesinde kilit dışı okuma

**Durum: KAPALI.** ADR-075 eki, spec/07, spec/11, GB-144. (1) Eylem içindeki
atomik taşıma kaynak içeriğini ve yedeğini kilit dışında okuyor, yalnız hedef
klasörünü kilitliyordu; eylem kaynağa ekleyip taşırken araya giren yazarın
satırı geri almada siliniyordu (iki taşıyıcı süreçle yarışan yazar 1000
satırdan 4–160'ını kaybetti). Düzeltme: kaynak ve hedef klasör kilitleri
birlikte (aynı klasörde tek, ayrı klasörlerde kanonik yol sırasıyla) alınır,
içerik adlandırmayla aynı pencerede yakalanır (`atomik_tasi_izli`); kaynağa
önceki dokunuştan sonra yabancı değişim çatışmadır, geri alma çatışmayı hiçbir
yolu değiştirmeden denetler ve içerik geri koymalarını silmelerden önce yapar.
(2) `dil ekle/çıkar` (yerel ve registry) `proje.dil`i karşılaştırmasız
yazıyordu; 24 başarılı eşzamanlı komuttan 20'sinin bağımlılığı ezildi.
Okuma yolunun bayt eşitliği doğrulandı (`kaynak_dosyasi_oku` dönüştürmesiz
UTF-8 çözer). Düzeltme: `kalici_dosya::karsilastirip_cift_yaz` bildirimi
karşılaştırır, bildirim ile kilidi tek kilit penceresinde yayımlar ve kilit
hatasında ikisini aynı kilit altında geri koyar; kaybeden komut dosyaya
dokunmadan exit 2 verir. K-353 `kilit_altinda_guncelle` uygun düşmedi: dönüşüm
paket grafiğini (registry zinciri dahil) yeniden çözmek demektir. Kanıt:
regression `eszamanli-tasima-geri-alma` (`native-eszamanli-tasima`, düzeltme
öncesi `b 840–996`, sonrası `b 1000`) ve `eszamanli-paket-ekle`
(`native-eszamanli-paket-ekle`, öncesi `bağımlılık 4 / kayıp 20`, sonrası
`bağımlılık 24 / kayıp 0`); birim testleri ADR-075 ekinde. Windows CI'da bir kez görülen, yeniden
üretilemeyen `dil ekle` düşüşünün en olası nedeni de kapatıldı: kaynak
toplayıcı `proje.dil`i okumadan önce pencereyi beklemeyen `canonicalize` ile
açıyordu (`kaynak_toplama_proje_dil_degistirilirken_dusmez`). Açık sınır: zee
dışı yazarlar kilide katılmaz; kullanıcı programının kendi oku → hesapla →
`yaz` dizisi dil düzeyinde atomik değildir (spec/08).
## K-345 — Sağlık bağlantısının işçiye mirası (macOS)

**Durum: KAPALI.** ADR-161 eki, GB-138: macOS'ta yöneticinin sağlık
bağlantısı kabul ile FD_CLOEXEC arasında başlatılan işçiye miras kalıyor,
istemci yanıtı alıp EOF'u işçi ölene dek bekliyordu (`lsof` ile işçi PID'i).
Kabul+CLOEXEC ile işçi başlatma aynı kilitle sıraya kondu; yanıt sonrası
`shutdown(Both)`. Kanıt: `web_isci_grubu::unix::testler::saglik_yaniti_kopya_acikken_de_baglantiyi_bitirir`,
regression `cli/isci-grubu-saglik-mirasi` (lsof//proc); 40 grupta miras
8 → 0.

14 Aralık ek kanıtı. Gerçek yönetici testi, yalnız aynı tam HTTP 200
yanıtında hazır durumu, 32 canlı işçi ve 32 ayrı PID görünce geçer.
Eksik grup, yinelenen PID ve önceki gövdenin yanlış kullanımı ayrı test
edilir. Son yoklama türü ve bekleme süresi, eski gövdenin veya boş
listenin güncel işçi sayısı sanılmasını önler. İlk rc.4 koşusunun stderr
kaydı yoktur. Tarihsel kesintinin
nedeni açık kalır. [Korpus](semantic-regresyon-korpusu.md).

## K-343 — systemd soketiyle kesintisiz yeniden başlatma (zee-cekirdek B6)

**Durum: KAPALI.** ADR-161 eki, GB-140: grup yöneticisi dinleyiciyi kendisi
bağladığından `systemctl restart` aralığında bağlantılar reddediliyordu.
Açık opt-in `--web-systemd-soketi` / `zee.ayar guvenlik.systemd-soketi`:
yönetici soketi systemd'den (LISTEN_PID/LISTEN_FDS, fd 3) devralır, GB-133
doğrulayıcısıyla sınar, LISTEN_* siler; geçersiz devir çıkış 2 ve düzeltme
önerisi. Şablonlar `docs/cok-isci-systemd-soketi.md`. Kanıt:
`web_cok_surec_testi::isci_grubu_systemd_soketi*`, `cli_ayar_testi`, CI
gerçek systemd ölçümü (beş restart, 0 başarısız, en uzun istek raporu),
dogfood `zee-cekirdek/systemd-soketi`. Açık: tek süreçli worker, re-exec
devri, Windows.

## K-344 — Çok işçi testleri yükten bağımsız

**Durum: KAPALI.** Test sağlamlaştırması (ürün davranışı değişmedi): 4×
paralel yükte `web_cok_surec_testi` master'da 12 koşunun 11'inde düşüyordu.
Nedenler testteydi: (1) geçici aralıktan seçilen boş kapıyı paralel test
ikililerinin giden bağlantıları yerel kapı olarak alıyordu (`bos_kapi` artık
20000–32767'den rastgele başlangıçla tarar ve seçtiği kapıyı paralel test
ikililerine karşı süreç ömrü boyunca dosya kilidiyle ayırır); (2) K-338 ardışık çökme testi
başlatmayı yönetici stderr'inden sayıyordu, işçilerin miras stderr çıktısı
satırı bölüyordu (ikincil kendi dosyasına yazar; fixture yeniden başlatma
satırı + 1 sayar); (3) 40 sn kapanış testi işçiyi SIGTERM işleyicisi
kurulmadan dondurabiliyordu ve süreyi SIGTERM'den değil kendi
beklemesinden ölçüyordu; (4) sağlık okuması tek zaman aşımında düşüyordu
(sınırlı yeniden deneme); (5) K-341 testi dinleme anında açılış
günlüğünü okuyordu (üç kaydın varlığı beklenir); stdout okuyucu geçersiz
UTF-8 satırında sayımı bırakmaz. Kanıt: son kodda 4×3 paralel koşu 12/12,
6×3 iki tur 36/36.
Bulunan ürün hatası ayrı: K-345.
Ek (2 Ocak 2027): K-338 regresyon vakası tam takımda bir kez "başlatma 1,
durma yok" ile düştü; seç-bırak-bağla penceresinde dolan kapı aynı sonucu
verir. Fixture artık yalnız kendi kapısı "Address already in use" verdiğinde
yeni kapıyla en çok beş kez dener ve yönetici günlüğünü çıktıya yazar.
Ek (test tanısı): `credential_metrik_native_worker_hup_ve_grup_temizligi`
bir tam paket koşusunda SIGHUP sonrası 15 sn içinde `ready` görmedi; master'da
3 tam koşu ve 20 bağımsız koşuda yeniden üretilemedi. Kök neden iddia
edilmez; başarısızlıkta süpervizör olayları gizli değerler maskelenerek
`olaylar-basarisiz.jsonl` olarak proof dizinine ve CI faz matrisi
artefaktına yazılır (zaman aşımları değişmedi).

## K-341 — Ayrı portlu süreçlerde birincillik

**Durum: KAPALI.** ADR-161 eki, GB-136: grup dışında elle açılan ayrı
`--web-worker-port` süreçlerinin hepsi `birincil süreç`i doğru görüyordu;
yeniden açılan süreç açılış uzlaştırmasını yaşayan süreçlerin yüklemeleri
ortasında yeniden koşabiliyordu. Dosya sınırı kökünde `.zee/birincil-acilis.kilit`
(karar sırası; birincil `sunucu başlat`a dek tutar) ve `.zee/birincil-canli.kilit`
(canlı katılımcılar paylaşımlı) çekirdek kilitleri: canlı katılımcı varken
kimse birincil olamaz, ikinci süreç birincilin açılışını bekler. Kanıt:
`web_cok_surec_testi::ayri_portlu_surecler_tek_birincil_secer_ve_acilisi_bekler`,
`web_isci_grubu::tests::birincillik_kilidi_*`, regression
`cli/ayri-port-birincillik`. Açık: ağ dosya sistemi, çok hostlu kurulum.

## K-340 — Çok işçi grubunun `zee.ayar` alanları (zee-cekirdek)

**Durum: KAPALI.** ADR-161 eki: işçi sayısı ve sağlık portu yalnız CLI'daydı;
K-234 ile üretim ayarlarını sürümlü `zee.ayar`'a taşıyan ürün gruba geçince
bunları yine `ExecStart`'a yazmak zorundaydı. `guvenlik.isci-sayisi` (1..64)
ve `guvenlik.saglik-port` mevcut bayraklara eşlenir; `proxy` + `worker-port`
aynı config'te zorunlu, açık CLI bayrağı ezer, işçi config'i yeniden okusa
da yönetici olmaz. Kanıt: `ayar.rs::tests::isci_grubu_alanlari_*`,
`cli_ayar_testi`, `web_cok_surec_testi::isci_grubu_zee_ayar_ile_baslar_ve_cli_ezer`,
dogfood `zee-cekirdek/zee-ayar-isci`.

## K-338 — Çok işçi yeniden başlatma sınırı ve sağlık kanıtı

**Durum: KAPALI.** ADR-161 eki: K-336'nın iki `kismi` spec maddesi (art arda
hızlı çıkışta durma, 40 sn zorla sonlandırma; `/saglik` 503 ara durumları,
HEAD, 404) gerçek yöneticiyle sınandı. Sınama yuvanın 10 değil 11. hızlı
çıkışta durduğunu gösterdi; sayaç spec/12 sözüne çekildi. Kanıt:
`web_cok_surec_testi::isci_grubu_art_arda_hizli_cokuste_durur_ve_saglik_ara_durumlarini_bildirir`,
`…::isci_grubu_kapanista_bitmeyen_isciyi_40_sn_sonra_sonlandirir`, regression
`cli/isci-grubu-ardisik-cokus`.

## K-337 — Çok süreçte açılış uzlaştırmasının tekliği (zee-cekirdek W4)

**Durum: KAPALI.** ADR-161: ürün açılışı (yarım yükleme uzlaştırması,
sahipsiz geçici dosya taraması) her işçide koşuyor, yeniden başlayan işçi
ötekinin yüklediği geçici dosyayı silebiliyordu. `birincil süreç` (Mantıksal,
`ağ-sunucusu`; tek süreçte doğru, grupta yalnız ilk birincil işçide) ve
yöneticinin ikincilleri birincil `sunucu başlat`a ulaşınca başlatması;
yeniden başlatılan işçi ikincildir. Kilit ve yeni koşul biçimi reddedildi.
Kanıt: `web_cok_surec_testi::isci_grubu_acilisi_*`, `io_izi_testi::birincil_surec_*`,
dogfood `zee-cekirdek/cok-isci`. Elle kurulan ayrı portlu süreçlerde
birincillik K-341'de, `--ayar` alanı K-340'ta kapandı.

## K-335 — Herkese açık rota için önbellek başlığı

**Durum: KAPALI.** ADR-160/RFC-0037: zee-cekirdek talebi W3 (P1, exact
`abaca3a`). Çalışma zamanı her yanıta sabit `no-store` yazıyordu; ürün
oturumsuz site sayfalarını ön kapıda yol eşlemesiyle önbelleğe alıyordu ve
eşleme yanılırsa oturum sızabilirdi. Rota politikası
`herkese açık önbelleklenebilir N saniye` (1–86400) eklendi: GET/HEAD dışı
T056, gövdede ya da geçişli çağrıda oturum/CSRF/çerez T057; çalışma zamanı
bu rotaya boş oturum/çerez verir ve yalnız Set-Cookie'siz, oturuma
dokunmamış 200 GET/HEAD yanıtında `public, max-age=0, s-maxage=N` yazar
(GB-134). Kanıt: `web_testi::onbellek*`,
`web_cok_surec_testi::onbelleklenebilir_rota_set_cookie_uretince_asla_public_olmaz`
(kayar yenileme Set-Cookie'si `no-store`), dogfood
`zee-cekirdek/onbellek-basligi`. Açık: `Vary`/ETag/purge; ürün rotalarının
geçişi ürün tarafında.

## K-339 — Proje gizli değerleri için systemd credential kaynağı

**Durum: KAPALI.** ADR-105 eki: zee-cekirdek talebi D3 (P1, exact
`abaca3a`). Ürün siteleri systemd altında koşuyor, sırlar unit/ortam
dosyasında duruyordu; K-245 köprüsü dosyayı yine çocuk ortamına çeviriyordu
(GB-068). Native CLI artık mevcut gizli değer bağlarını (gizli anahtar,
SMTP, PostgreSQL + CA PEM, HTTP gizli ortam) `CREDENTIALS_DIRECTORY`
ayarlıysa aynı adlı credential dosyasından okur; ayarlı değilse davranış
aynıdır. Mutlak/nofollow dizin, güvenli ad, nofollow/nonblocking düzenli tek
linkli dosya, sahip/mod, boyut, katı UTF-8, ortam+dosya çakışması ret, dizin
yoksa açık hata; ret iletisi değer/yol taşımaz (GB-135). Windows fail-closed.
Kanıt: `guvenlik::sir_dizini::testler` (11), `systemd_credential_testi` (3,
gerçek ikili), dogfood `zee-cekirdek/systemd-credential`. Açık: gerçek
systemd unit kabulü, rotasyon, ürün unit geçişi.

## K-342 — Windows'ta atomik değiştirme sırasında okuyucu hatası

**Durum: KAPALI.** spec/08 "eski ya da yeni bütün" sözü Windows'ta yük altında
bozuluyordu: `ReplaceFileW` her değiştirmede okuyucuya hedef-yok (2) ve
paylaşım ihlali (32) penceresi açar (boşta ~1 ms; POSIX rename'de sıfır).
K-182'nin sayıya bağlı yeniden denemesi (25 × 2 ms ≈ 62 ms) tam test yükünde
yazar değiştirmenin ortasında kesilince tükendi; 19.11 Windows CI'da
`okuyucu_yalniz_eski_ya_da_yeni_butunu_gorur` okuma hatasıyla düştü. Okuyucu
artık 50 ms'den sonra yalnız hedefin `.<ad>.zee-gecici-*` geçici/yedek izi
durdukça 5 sn kilit bütçesine kadar bekler. Kanıt: `kalici_dosya::tests`
(pencere/iz/bütçe vakaları), regression `degistirme-penceresi-okuma`
(`native-dosya-okuma-penceresi`, Windows), Windows CI 200 koşu döngüsü.
Açık: zee dışı okuyucular pencereyi yine görebilir (ReplaceFileW sınırı).

**K-342 eki (19 Kasım akşam, KAPALI):** İz tahmini yetmedi: #28 birleşikken
#32'nin Windows CI'ı aynı testte yine 32 aldı; yük altındaki Windows döngüsü
düzeltmeli master'da 300 koşuda 1 düşüşle yeniden üretti (Defender gerçek
zamanlı taraması kapalı, `C:\`/`D:\` dışlanmış, indeksleyici durmuş: tutucu
zee yazarının kendisi; pencere 119 ms'ye uzadı). İz, iki değiştirmenin arasında
görünmeyebiliyordu. Okuyucu artık geçici hata alınca klasörün
`.zee-yazma-kilidi` dosyasını paylaşımlı kilitleyip süren değiştirmeyi bekler
(≤5 sn), sonra 50 ms yeniden dener; iz tahmini kaldırıldı. Kanıt:
`kalici_dosya::tests::okuyucu_suren_degistirmeyi_yazma_kilidiyle_bekler`,
`…kilitsiz_takili_ya_da_kendi_kilidinde_pencere_sinirli_hata_verir`,
regression `degistirme-penceresi-izsiz-okuma`
(`native-dosya-okuma-izsiz-penceresi`, Windows), Windows yük A/B döngüsü.

## K-393 — C024 heap zarfı düşen değerin payını iade eder (ADR-171)

**Durum: KAPALI.** Kaynak: bağımsız Rust/Go karşılaştırması v2 (B4) ve
ZM-F035/RFC-0043 seçenek (b). Freeze sınıfı `correctness`
(semantic-bugfix). spec/24 zarfı "iade edilmeyen tahsis zarfı" olarak
TANIMLIYOR, sayaç yalnız düşüyordu; canlı RSS ~15 MB iken kümülatif tahsis
"~67 MB" C024 veriyordu.

| Senaryo | Önce | Sonra |
|---|---|---|
| 700 öğelik listeyi işleme 5.000 kez vermek | C024 | `700` |
| 1.000 öğelik kabarcık sıralama (1.000 tur) | C024 | çalışır |
| ~1 MiB listeyle 200 çağrı / 200 üzerine yazma / 200 kapsam | C024 | çalışır |
| 1 KiB metni sözlük/yapı alanına 100.000 kez yazmak, ekle+sil | C024 | çalışır |
| canlı biriktirme (~1 MiB × 200) | C024 | C024 |
| iade yollarıyla karışık canlı biriktirme, dönen değer birikimi | C024 | C024 |
| web rotası 64 MiB aşımı | 503 | 503 |

Düzeltme: üzerine yazma, kapsam sonu, işlem çerçevesi, gezme kopyası, görev
ortamı klonları, koleksiyon öğesi değişimi ve `sil` düşen değerin ölçüsünü
iade eder. Güvenlik değişmezi ölçü ≤ tüketim: `ekle`/yeni sözlük anahtarı ve
`x x ile y olsun` gerçek kapasite artışını tüketir, gezme geri yazımı ve iç
adlar da tüketir; kalan zarf 64 MiB'ı aşamaz (GB-170).

Kanıt: `kaynak_sinirlari_testi::atilan_degerin_zarf_payi_iade_edilir`,
`iade_canli_birikimi_zarftan_kacirmaz`; `baglanti_butce_yenileme_testi`
canlı birikimle yeniden yazıldı; regression `runtime/heap-zarfi-cerceve-iadesi`,
`runtime/heap-zarfi-uzerine-yazma-iadesi`; spec/24, ADR-171, ADR-033/165
ekleri, soak 1800 sn.

Açık: birimler arası yaşayan değer yeni zarfa yeniden sayılmaz (K-381).


## K-426 — Eylemde sınırlandırılmış ham dosya kopyası (ZM-F054)

ZeeMail web ek taraması için mevcut K-423 işlemi eylem içinde 16 MiB
tavanla kullanılabilir. Native test bayt eşitliği, ezmeme, başarısız
eylemde geri alma ve 16 MiB üstü reddini ölçer. Yayın ve ürün pin
güncellemesi ayrı kapılardır. Güvenlik kaydı GB-192.
