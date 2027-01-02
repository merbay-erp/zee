# Syntax karar günlüğü

## K-611 · Değerle silme, eşitliği tanımlı öğe ister (2 Ocak 2027)

K-059 "ilk eşleşen öğe silinir" der, ama hangi öğelerin eşleşebileceğini
yazmıyordu. Sözlük ve yapı öğeleri hiç eşleşmediği için silme boşa gidiyordu.
Derin eşitlik seçilmedi: eski programların davranışını sessizce değiştirirdi.
Bu listelerde silme artık T011'dir. [spec/04](../spec/04-turler.md).

## K-508 · RC kanıtının devri için rehber (31 Aralık 2026)

[Rehber](../docs/rc-kanit-devri.md) teslim kaydını, beklenen özetin ayrı
kanaldan alınmasını, salt okuma denetimini ve saklama kurallarını toplar.
17 Aralık'ta hazırlanan metin kararlı yayınlarda kullanılan akışa göre
gözden geçirildi. Yayın akışı, araçlar ve kabul koşulları değişmez.

## K-608 — DAV kökeninde desteklenmeyen yöntemler ve zamanlama (29 Aralık 2026)

- COPY ve MOVE panel kökenine gidip Host hatası veriyordu. DAV yolu
  eşleşince mevcut DAV denetimi çalışır. Yöntem kaydı değişmez.
- Zamanlama ilanı aynı yola ait DAV yöntemlerinden türetilir. Paneldeki
  POST veya başka bir DAV yolundaki POST bu kararı etkilemez.
- [ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md) ve RFC-0047 geçerlidir.

## K-570 · Taşımanın son adımında hedef korunur (29 Aralık 2026)

İlk dosya denetimi ile adlandırma arasında başka bir yazar hedefi
oluşturabiliyordu. [ADR-061](../adr/061-binary-yukleme-sahipligi.md)
gereği dosya sistemi yalnız boş ada taşır. K-329 kopyası da aynı adımı
kullanır. C013, var olan hedefte beklendiği gibi döner.

## K-565 — Dosya aktarımında çıktı baytları sayılır (29 Aralık 2026)

- spec/12 A2c ve A2d tek turu 256 KiB ile sınırlar. Tampon önceden veri
  içeriyorsa son parça için daha az yer kalabilir.
- Ham okumada istenen uzunluğu ve kodlanmış çıktıda kopyalanan uzunluğu
  her parçada kalan tur bütçesiyle sınırlıyoruz. Base64 için bekleyen
  parçanın geri kalanı sonraki turda kullanılır.
- Süre, toplam uzunluk ve dil yüzeyi korunur. Core freeze sınıfı
  `correctness`. IPv6 istemci gruplaması K-586 kapsamındadır.

## K-566 — Ondalık hane hesabı ara çarpımda doymaz (28 Aralık 2026)

K-130 kapsamında metin üretiminden önce ayrılacak alan hesaplanır. Eski
hesap, katsayının bit sayısını `usize` içinde 30.103 ile çarpıp yukarı
yuvarlıyordu. Ara değer doyunca 32 bit hedefte bölüm en çok 42.949 oldu.
Örneğin `−2^149999` katsayısı 45.155 hanelidir.

Hane üst sınırı `ceil(bit × 30_103 / 100_000)` olarak `u128` ile hesaplanır.
Çarpım her `u64` bit sayısı için sığar. Yalnız sonuç hedefin `usize` aralığına
daralır. Sıfırın bir hanesi vardır. İkilik kayan nokta veya yeni bir hane
sınırı gerekmez. Kaynak profili ve C024 korunur (ADR-033, spec/16 ve spec/24).

## K-602 — `dil-kur` yayın paketi kipi (28 Aralık 2026)

- Karar: güven kökü çağıran depoda sabitlenen özettir. Özet paketle aynı yerden
  indirilseydi değişen paketle birlikte değişirdi.
- Karar: varsayılan kip değişmez; tek girdi verilirse iş durur, sessizce
  kaynaktan derlemeye dönülmez.
- Karar: arşivden yalnız `dil` ve `GIT_SHA` akıtılarak okunur, arşivin yolları
  kullanılmaz.

## K-600 — Ayrık "İ" de `i` olur (28 Aralık 2026)

- spec/04 yalnız tek karakterlik `İ`yi yazıyordu; `I` + U+0307 küçültülünce
  noktalı `ı` kalıyordu.
- Karar: Unicode SpecialCasing'in Türkçe koşulları (`Before_Dot`, `After_I`).
- Reddedilen: metni önce NFC yapmak. Kullanıcının öteki karakterleri de sessizce
  değişirdi.
- Büyük harfe çevirme, sıralama ve eşitlik değişmedi; yeni sözdizimi ve tanı yok.
  Core freeze sınıfı `correctness`tir.

## K-599 — Tohum metinden okunur, ikilinin adresi özetini taşır (28 Aralık 2026)

- Karar: geçersiz tohum sessizce 1 sayılmaz, hata verir; boş alan 1'dir ve 0
  geçerlidir (`zee-io-1` bütün u64 tohumları kabul eder).
- Karar: WASM adresindeki sürümü üretim betiği içerik özetinden yazar. Elle
  değişen sürüm, ikili yenilendiğinde iki kez unutulmuştu.

## K-598 — Bağsız girinti S005'tir (28 Aralık 2026)

- spec/02'ye göre bir satır ya tek biçimde ayrışır ya hatadır; üstünde blok
  açanı olmayan girintili satır ise tanısız atlanıyordu.
- Karar: bölgenin ilk satırına S005. Hatalı bir satırın gövdesinde ikinci tanı
  verilmez; bölge başına bir tanı yeter.
- Reddedilen: satırları üst hizadaymış gibi çalıştırmak (niyet tahmini) ve
  yalnız uyarı vermek (çalışmayan güvenlik denetimi gözden kaçar).
- Yeni sözdizimi ve tanı kodu yoktur; core freeze sınıfı `correctness`tir.

## K-558 — Yeniden atama daraltmayı düşürür (27 Aralık 2026)

- spec/04'e göre kullanıcı C008/C009 göremez; daraltılmış ad dalın içinde yeniden
  atanınca görebiliyordu.
- Karar: atama daraltmayı düşürür. Döngü gövdesinde atanan adın daraltması gövdenin
  başında düşer, çünkü atama sonraki turu da etkiler. Kardeş dallar birbirini
  etkilemez; bir dalda düşen daraltma dallardan sonra da düşüktür.
- Reddedilen: atanan değerin dolu olup olmadığını izlemek. Tam veri akışı analizi
  bilinçli olarak yoktur (K-037).
- C008 ve C009 iç savunma olarak kalır. Yeni sözdizimi ve tanı kodu yoktur; core
  freeze sınıfı `bugfix`tir.

## K-594 — Site dağıtımı ortak /tmp klasörünü bırakır (27 Aralık 2026)

- Dağıtım betikleri dosyaları sunucuda bilinen adlı bir `/tmp` klasörüne
  aktarıyor, oradan sudo ile çalıştırıyor ve klasörü bırakıyordu. Aynı sunucuda
  hesabı olan başka biri klasörü önceden açıp çalışacak betiği değiştirebilirdi.
- Karar: her koşu `mktemp` ile dağıtım kullanıcısının evinde yeni bir klasör açar
  ve koşu düşse de siler. `ZEE_UZAK_KOK` ayarı ve sabit varsayılanlar kalktı.
- Sunucuda kalan son klasör silinmeden önce canlı içerikle birebir aynıydı. Dil ve
  yayın paketleri etkilenmez (GB-247).

## K-592 — v1.3.0 yayımlandı (27 Aralık 2026)

Beşinci kararlı sürüm yayımlandı; K-498, K-581, K-582, K-584 ve K-586
değişikliklerini taşır. Kaynak ağacı `1.4.0-dev` serisine döndü. Bu işte dil
yüzeyinde değişiklik yok.

## K-590 — Döngü ve soru adının türü (26 Aralık 2026)

Sahip kararı: döngü adı ve `diye sor` cevabının `yanıt` adı dıştaki aynı adın
türünü değiştiremez (T002). spec/03'ün var olan kuralı buralarda
uygulanmıyordu. Yeni sözdizimi ve tanı kodu yoktur.

## K-589 — Rota adresi ve dinleyici adı sabit metindir (26 Aralık 2026)

Sahip kararı: ikisi de tırnak içinde doğrudan yazılır, adla verilirse derleme
T034 verir. Seçilmeyen: adresi değişkenden okumak, çünkü rotalar değerler
hesaplanmadan kaydedilir. Yeni sözdizimi ve tanı kodu yoktur.

## K-588 — RFC-0055 Dilim A başladı (26 Aralık 2026)

Sahip kararı: `Kayan32`/`Kayan64` dilimi yerel arka uçla paralel yürür ve
v1.3.0'a girmez. İlk adım ürün kaydıdır: ürün M, kod adıyla ve iki kaynağından
küçültülmüş aynayla (F001 çarpım döngüsü, F002 hane büyümesi) kaydedildi.
Derleyicide değişiklik yoktur; yeni yazımların hiçbiri henüz çalışmaz. Core
freeze açılmadı, dilim `dogfood-change` olarak girecek.

## K-587 — v1.3.0 hazırlığı (26 Aralık 2026)

Sahip kararı: sıradaki kararlı sürüm `v1.3.0`dır. K-498 yeni yüzey eklediği
için yama sürümü seçilmedi. K-502, K-494, K-499 ve K-503 kapsamı `v1.3.0` için
aynen taşınır. Muafiyetler başarılı test sayılmaz. Bu işte dil yüzeyi değişmez.

## K-586 — İstek ve dosya sınırları (26 Aralık 2026)

Dört dayanıklılık düzeltmesi: uç nokta oran sayacı, adres başına bağlantı
sınırı, geri alınamayan PostgreSQL isteği ve dosya yazımı. Kurallar
spec/08, spec/12 ve spec/25'te; gerekçe ADR-032, ADR-075 ve ADR-090 eklerinde.
Önekli rotayı tek sayaçla ölçmek seçilmedi. Core freeze sınıfı `security`dir;
yeni sözdizimi, tanı, bağımlılık ya da API yoktur.

## K-498 — CalDAV zamanlama başlıkları, ilk dilim (26 Aralık 2026)

DAV rotasının kapalı başlık listesi `If-Schedule-Tag-Match` ve
`Schedule-Reply` okumasıyla, yanıt listesi `Schedule-Tag` ile genişledi. Var
olan iki kalıp kullanılır; yeni kelime, tanı kodu ve değer türü yoktur. 412
kararı ve eksik `Schedule-Reply`in anlamı ürün kodundadır. MOVE, COPY ve
`calendar-auto-schedule` duyurusu bu dilimde yoktur. Core freeze sınıfı
`dogfood-change`dir (ürün H).

## K-585 — v1.2.1 yayımlandı (26 Aralık 2026)

Dördüncü kararlı sürüm yayımlandı; K-572, K-577 ve K-578 düzeltmelerini taşır.
Üretim ve yayın işi ilk denemede geçti. Kaynak ağacı `1.3.0-dev` serisine
döndü. Dil yüzeyinde değişiklik yok.

## K-580 — v1.2.1 hazırlığı (25 Aralık 2026)

Sahip kararı: sıradaki kararlı sürüm `v1.2.1`dir. Gerekçe K-577 ve K-578
düzeltmeleridir. `v1.2.0`dan sonra yeni yüzey eklenmediği için küçük sürüm
seçilmedi. K-502, K-494, K-499 ve K-503 kapsamı `v1.2.1` için aynen taşınır.
Muafiyetler başarılı test sayılmaz. Dil yüzeyinde yeni sözdizimi yok.

## K-578 — ASCII dışı kamu son eki kuralları (25 Aralık 2026)

Kamu son eki listesindeki U-label kurallar A-label'a çevrilerek uygulanır.
`idna` paketini doğrudan bağımlılık yapmak ve çevrilemeyen satırda dosyayı
reddetmek seçilmedi. Core freeze sınıfı `security`dir; yeni sözdizimi, tanı ya
da API yoktur.

## K-577 — Eylem transaction'ı gerçekten tamamlanır (25 Aralık 2026)

PostgreSQL transaction'ındaki her okuma da kendi savepoint'ini taşır; yakalanan
C025 önceki yazmaları düşürmez. Geri alınan transaction başarı sayılmaz.
Yakalanan her okuma hatasında eylemi düşürmek reddedildi: `okumayı dene`
hatayı programın yönetmesi için vardır ve son tarihli okuma zaten böyle
davranıyordu. Core freeze sınıfı `correctness`tir; yeni sözdizimi, tanı ya da
API yoktur.

## K-572 — Tarih hesabında taşma C002 verir (25 Aralık 2026)

Tarihe gün ekleme ve tarih farkı `i64` sınırında denetlenir; sığmayan sonuç
var olan C002 tanısını verir. Sonucu en yakın tarihe sabitlemek reddedildi:
program yanlış tarihle sürerdi. Hesabı 128 bite taşımak reddedildi: takvim
dışı aralığı biraz büyütür, `arasındaki günler` sonucu yine `i64`e sığmazdı.
Core freeze sınıfı `bugfix`tir; yeni sözdizimi, tanı ya da API yoktur.

## K-576 — v1.2.0 yayımlandı (25 Aralık 2026)

Üçüncü kararlı sürüm yayımlandı; K-561 güvenlik düzeltmesini taşır. Üretimde
GitHub iki kez macOS makinesi vermedi; yalnız iptal edilen işler yinelendi
(K-519) ve küme üçüncü denemede mühürlendi. Yayın işi ilk denemede geçti.
Kaynak ağacı `1.3.0-dev` serisine geçti. Dil yüzeyinde değişiklik yok.

## K-562 — v1.2.0 hazırlığı (25 Aralık 2026)

Sahip kararı: sıradaki kararlı sürüm `v1.2.0`dır. Gerekçe K-561 güvenlik
düzeltmesidir; `v1.1.0`dan sonra eklenen e-posta ve TLS yüzeyleri nedeniyle
yama sürümü seçilmedi. K-502, K-494, K-499 ve K-503 kapsamı `v1.2.0` için
aynen taşınır. Muafiyetler başarılı test sayılmaz. Dil yüzeyinde yeni
sözdizimi yok.

## K-561 — Ayrılmış yükleme alanları istemciden gelemez (24 Aralık 2026)

[spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md) uyarınca
çözülmüş adı `yukleme_` ile başlayan alan taşıyan sorgu ya da form gövdesi
rotaya ulaşmadan 400 alır. Denetim rota sözlüğünü kuran ayırıcının kendi
koduyla, ayrıştırılmış adda yapılır. Ham gövdede metin aramak reddedildi:
form olarak açılmayan makine ve DAV gövdesinde yanlış ret üretirdi. Alanı
sessizce düşürmek reddedildi: çok parçalı yol zaten reddediyordu ve yollar
aynı davranmalıdır. Rota sözlüğünü yalnız form türündeki gövdeden kurmak
ertelendi: web rotalarının bugünkü davranışını değiştirir. Core freeze sınıfı
`security`dir; yeni sözdizimi, tanı ya da API yoktur.

## K-555 — v1.1.0 yayımlandı (24 Aralık 2026)

İkinci kararlı sürüm yayımlandı. Üretimde GitHub üç kez macOS makinesi
vermedi; her seferinde yalnız iptal edilen işler yinelendi (K-519) ve küme
dördüncü denemede mühürlendi. Yayın işi ilk denemede geçti. Kaynak ağacı
`1.2.0-dev` serisine geçti. Dil yüzeyinde değişiklik yok.

## K-552 — SMTP için sınama güven kökü (24 Aralık 2026)

Sahip kararı: ayrı iş olarak açıldı ve aynı gün uygulandı. Yeni sözdizimi
yok; `proje.dil` alanı `e_posta_test_güven_kökü` eklendi ve yalnız tek
loopback SMTP hedefinde geçerlidir (spec/23). Doğrulama kapatılamaz.

## K-548 — Zorunlu STARTTLS seçeneği (24 Aralık 2026)

Ürün L `smtp://` adresinin loopback'te şifresiz devam ettiğini bildirdi. Bu
tanımlı istisnaydı; geriye uyumlu `?starttls=required` alanı eklendi. Yeni
kalıp ya da tanı yok; yalnız bağlantı adresi ayrıştırıcısı ve iki gönderici.

## K-546 — HTTPS reddinin alt nedeni (24 Aralık 2026)

Ürün L'nin kur indirmesi sunucunun eksik zincir gönderdiği saatlerde `tür=tls`
ile reddedildi ve neden ayırt edilemedi. `neden` alanı kapalı kümeyle eklendi;
doğrulama gevşetilmedi.

Sahip kararı (24 Aralık 2026): sınama sertifikaları depoya alındı. Zincir
retleri depo içi testle kanıtlı (`http_test_koku_testi`, `zincir_` testleri);
sır tarayıcısı kaydı beş tam yolla genişledi (GB-239). İptal vakası yok:
istemci CRL/OCSP sorgulamıyor. Yeni sözdizimi ya da kaynak değişikliği yok.

## K-545 — SMTP teslim sonucu (24 Aralık 2026)

Sahip kararı: ürün L dogfood ürünü olarak kaydedildi; ilk iş SMTP teslim
sonucu, ardından HTTPS hata alt nedenidir. Yeni sözdizimi yok: C029 hatası
`verisi` içinde `tür`, `aşama` ve kesin retlerde `kod` taşır (RFC-0056
Dilim A). Kararlı ileti kimliği yeni kalıp ister ve ayrı dilimdir.

## K-543 — v1.1.0 hazırlığı (24 Aralık 2026)

Sahip kararı: sıradaki kararlı sürüm `v1.1.0`dır; `v1.0.5`ten sonra eklenen üç
yüzey nedeniyle yama sürümü seçilmedi. K-494, K-499 ve K-503 kapsamı `v1.1.0`
için aynen taşınır. Dil yüzeyinde yeni sözdizimi yok.

## K-526 — v1.0.5 bağımsız inceleme iş listesi (23 Aralık 2026)

Sahip kararı: bağımsız incelemenin bulguları AUD kimlikleriyle backlog'a yazılır
ve şu sırayla ele alınır: site metinleri (K-527), yayın hattı (K-528, K-529),
editör eklentisi (K-530), playground (K-531), isteğe bağlı sıkı test kipi
(K-532). Bulgular kanıt sınıfıyla kaydedilir; kaynakta okunmamış satır
"doğrulandı" sayılmaz.

## K-525 — v1.0.5 yayımlandı (22 Aralık 2026)

İlk kararlı sürüm yayımlandı. Üretimde GitHub macOS makinesi vermedi; yalnız
iptal edilen iş yinelendi (K-519) ve küme ikinci denemede mühürlendi. Yayın
işi ilk denemede geçti (K-523). Dil yüzeyinde değişiklik yok.

## K-524 — İlk kararlı sürüm v1.0.5 (22 Aralık 2026)

`v1.0.4` yayın işi ilk adımında durdu (K-523); etiket silinemez. Proje sahibi
`v1.0.5`i ve K-494, K-499, K-503 kapsamının aynen taşınmasını onayladı.

## K-523 — Yayın işi liste gecikmesini bekler (22 Aralık 2026)

`v1.0.4` taslağı oluştu ama listede hemen görünmedi. Okuma sınırlı süre
yinelenir, yazma yinelenmez. Yayın işinin yinelenmesi ölçüldü, tasarımı
yayından sonraya bırakıldı: aceleyle değişen doğrulama zinciri riski büyütür.

## K-522 — İlk kararlı sürüm v1.0.4 (21 Aralık 2026)

`v1.0.3` paketleri mühürlenemedi (K-521); etiket silinemez. Proje sahibi
`v1.0.4`ü ve K-494, K-499, K-503 kapsamının aynen taşınmasını onayladı.
Önceki kaynağın kanıtları taşınmaz.

## K-521 — Etiket izni ilk denemeden taşınır; yayın yinelenmez (21 Aralık 2026)

GitHub yinelenen denemede önceki onayları göstermiyor; `v1.0.3` bu yüzden
paketlenemedi. İzin `yetki` işinin çıktısından taşınır. Doğrulanamayan
toparlama zinciri kapatıldı; varsayılan model yerine canlı kayıt esas alındı.

## K-518 — İlk kararlı sürüm v1.0.3 (21 Aralık 2026)

`v1.0.2` üretimi GitHub'ın macOS makinesi vermemesiyle yarıda kaldı; eski
kural yinelemeye, etiket kilidi de silmeye izin vermiyor. Proje sahibi
`v1.0.3`ü ve K-494, K-499, K-503 kapsamının aynen taşınmasını onayladı.
Önceki kaynağın kanıtları taşınmaz.

## K-519 — Yarıda kesilen üretim aynı etikette yinelenir (21 Aralık 2026)

GitHub iki macOS işine makine vermedi; ilk deneme koşulu yüzünden etiket
yayımlanamaz kaldı. Yineleme yalnız iptal edilen iş için ve paketleme
başlamadan açıldı. Başarısız işin yinelenmesi reddedildi: aralıklı bir
hata yeniden denenerek gizlenebilirdi. Bir etiketten yine tek küme çıkar.

## K-517 — İlk kararlı sürüm v1.0.2; etiketten yayına master sabit (21 Aralık 2026)

`v1.0.1` etiketinden sonra master'a birleştirme yapıldı; yayın denetimi
güncel master'ın etiket kaynağı olmasını istediği için bu etiket
yayımlanamaz. Master'ı zorla geri almak ve denetimi gevşetmek
reddedildi. Proje sahibi `v1.0.2`yi seçti ve K-494, K-499, K-503
kapsamını aynen onayladı. Önceki kaynağın kanıtları taşınmaz.

## K-516 — Çözülmüş form alanı NUL taşıyamaz (21 Aralık 2026)

[ADR-054 eki](../adr/054-strict-form-url-kodlamasi.md) uyarınca yüzde
çözümünden sonra U+0000 taşıyan sorgu ya da form alanı ve NUL taşıyan
çok parçalı metin alanı 400 alır. NUL'u silmek reddedildi: alanın
anlamını sessizce değiştirir. Core freeze sınıfı `security`dir; yeni
sözdizimi, tanı ya da API yoktur.

## K-515 — İlk kararlı sürüm v1.0.1; v1.0.0 muafiyetleri taşınır (20 Aralık 2026)

`v1.0.0` etiketi iki yüksek bulgudan önceki kaynağı gösterdiği için
yayımlanmaz. Proje sahibi K-494, K-499 ve K-503 kapsamını `v1.0.1` için
aynen onayladı. Etiketi silmek ya da taşımak reddedildi: etiket kuralları
güncellemeye ve silmeye izin vermez. Önceki kaynağın kanıtları yeni
kaynağa taşınmaz.

## K-514 — Gövde iç zarfta çerez satırı olamaz (20 Aralık 2026)

[RFC-0017 eki](../rfcs/0017-web-oturum-ve-csrf.md) uyarınca çerez satırı
boş kalan ve gövdesi çerez satırı gibi başlayan istekte boş çerez satırı
açıkça yazılır. Her istekte çerez satırı yazmak reddedildi: zarf biçimi
kayıtlı IO izlerinde değişirdi. Core freeze sınıfı `security`dir; yeni
sözdizimi, tanı ya da API yoktur.

## K-513 — Satır ve bayt okuması okuma diliminde sıra verir (20 Aralık 2026)

[ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md) uyarınca bir
bağlantı soket beklemeden art arda en çok 64 okuma tamamlar, sonra bir
tur sıra verir. Bütçe yenilemesini kaldırmak ve satır oran sınırı
reddedildi. Core freeze sınıfı `security`dir; dil yüzeyi değişmez.

## K-510 — TLS blok okumasında dilim sonu veri beklemesi değildir (18 Aralık 2026)

[ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md) uyarınca dilim
bütçesi dolduğu için duran blok okuması soket olayı beklemeden bir
sonraki turda sürer. Dil yüzeyi, sınırlar ve hata türleri değişmez.
Yalnız TLS katmanındaki çözülmüş bayta bakmak ve dilimi kaldırmak
reddedildi. Core freeze sınıfı `bugfix`tir; yeni sözdizimi yoktur.

## K-509 — Bash 3.2'de başarısız koşulda durma (17 Aralık 2026)

[ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md) kapsamında
11 araç zinciri ve dört Unix kurulum denetiminde açık hata çıkışı
kullanılır. [GB-232](../docs/guvenlik-bulgulari-v1.tsv) bu düzeltmeyi
kapsar. GB-231 ve P30 açık kalır.

**18 Aralık 2026.** K-509A'nın 20 kurulum senaryosu ve dört hata
mesajı K-509'a taşındı. [Kurulum denetimleri](../adr/071-kurulum-kaldirma-sozlesmesi.md)
ilk API çağrısından ve kurulumdan önce sınanır. Aynı hata için
GB-232 kaydı korundu. Kararlı etiket ve yayın için NO-GO sürüyor.

## K-508 — Yayın yaşam döngüsü ve bağımsız kabul (16 Aralık 2026)

Sahibin koşullu izni PR #223 için kullanıldı. Birleşme ve koruma
provası paket yayın yetkisi sağlamaz. [Kaynak ve CI kayıtları](../docs/kararli-v1-kanitlari.md)
ile [kabul matrisi](../docs/yayin-kabulu.md) ayrı tutulur.

[ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md) kapsamında
iptal edilebilir RC yetkisi, tek üretim, ayrı sahip kararları,
depo kilidi ve doğrulanabilir makbuz zorunlu oldu. Kural ve yaşam döngüsü
hataları işlemi durdurur. Canlı ayar değişmedi. Etiket, yeni anahtar,
taslak veya kararlı yayın oluşturulmadı. GB-231 açık kalır.

**17 Aralık 2026.** Değişmez yayın ayarı açıldı ve [PR #224 için
bağımsız kabul](../docs/k508-master.md) geçti. Sahip RC imzacısının
oluşturulmasını ve kaydını onayladı. [İlk olay](../docs/rc-imzacilari-v1.json)
ayrı bir Ed25519 anahtarının parmak izini içerir. Yerel deneme
imzası yalnız anahtarın kullanılabildiğini sınadı. İmzacı kaydı
önceki kabulü yeni kaynağa taşımaz. Kararlı etiket ve yayın için
NO-GO sürüyor.

## K-507 — Kararlı paketlerin yayın kabulü (16 Aralık 2026)

Proje sahibi iki ayrı karar verir. İlkinde RC ve CI denetimleri geçen
kaynağın etiketlenmesini, ikincisinde üç sistemde sınanan arşivlerin
yayımlanmasını onaylar. Etiketin gönderilmesiyle paketler hazırlanır.
[Yayın işi](../docs/yayin-kabulu.md) yalnızca onaylanan arşivleri
yükleyebilir. Yeniden derleme veya paketleme yeni kabul gerektirir.

GitHub ortamı veya etiket kuralları doğrulanamazsa yayın durur.
[GB-230](../docs/guvenlik-bulgulari-v1.tsv) bu denetimi izler.
İlk Actions provasında iki etiket kuralının istisnaları gizlendi.
Sahibin izniyle yalnız bu depoya `zee-yayin-koruma` kuruldu.
Uygulama ayarları yönetebilir. Betik bu yetkiyi iki kuralın
ayrıntılarını okumak için kullanır. Ön denetim ve nihai yayın
ayrı korumalı ortamlarda çalışır. [Yaşam döngüsü incelemesi](../docs/yayin-kabulu.md)
yedi başlıkta mevcut önlemleri ve eksikleri kaydeder.
[GB-230 provası](https://github.com/merbay-erp/zee/actions/runs/49747716193)
`3ca63d461beba5bace6eb25e8917d0de63a974e9` üzerinde geçti.
İki kuralın istisnaları doğrulandı. Geçici PR dalı izni kaldırıldı.
Gerçek `master` adayı ancak birleşmeden sonra belirlenebilir.
K-494, K-499 ve K-503 yalnız v1.0.0 kapsamını korur.
Dil ve RC kanıt sözleşmesi değişmedi.

## K-502 ve K-503 — Sistemler ve v1.0.0 kabul kapsamı (15 Aralık 2026)

Proje sahibi Ubuntu 24.04 x86_64 ve macOS 15 arm64'ü v1.0.0 için
asgari hedef seçti. Windows 10 22H2 x64 istemcisinde kurulum ve
kaldırma kabulü açık. [K-502 ve K-503 kaydı](../docs/kararli-v1-kanitlari.md)
ölçülen sürümleri ve kalan riskleri ayırır.

Yalnız v1.0.0 için bağımsız güvenlik ve kriptografi incelemeleri,
GB-109 ve GB-131'in kapanması ile ürün ve sağlayıcı kabulleri yayın
önkoşullarından çıkarıldı. İki bulgu da açık kalır. Bu karar sonraki
sürümlere taşınmaz. Otomatik kapılar, son kaynak denetimi, Windows
istemci kabulü ve yayın onayı korunur. Dil yüzeyi değişmedi.

## K-499 ve K-500 — Gözlem ve etiket kararı (15 Aralık 2026)

[K-333 sonrası ekler](../docs/urunlesme-p28-k481.md) için proje sahibi
yalnız v1.0.0'da yeni dört haftalık süre istemedi. 14 Ekim–11 Kasım
ölçümü kendi dönemini kapsar. 1.0.0 kaynak ve test hazırlığı başlar.
[Açık kabuller](../docs/kararli-v1-kanitlari.md) tamamlanana kadar etiket
bekler. Windows 10 kurulum kabulü açık kalır. Dil yüzeyi değişmedi.

## K-496 — Windows 10 22H2 x64 alt hedefi (15 Aralık 2026)

Proje sahibi Windows istemcisi için 22H2 x64 sürümünü seçti.
[Deneme](../docs/urunlesme-p29-cihaz-kabul.md) 19045 derlemesinde
fiziksel veya sanal bir masaüstünde yapılabilir. K-494 kapsamı korunur.
Windows Server ve kapsayıcılar için alınmış sonuçlar kendi kayıtlarında
kalır. Bu seçim dil yüzeyini değiştirmez.

## K-494 — Kararlı v1.0.0 kabul kapsamı (15 Aralık 2026)

Proje sahibi v1.0.0 yayını için 10 öğrenci ve 5 profesyonel ile
kullanılabilirlik oturumlarını ve fiziksel Windows kabulünü zorunlu
koşullardan çıkardı. [Kabul kaydı](../docs/kararli-v1-kanitlari.md)
P27 muafiyetini ve P29'un kalan kapsamını gösterir.

Mevcut işlem çağrısı ile gezme davranışı korunur. İnsan araştırması
sonuçlanmadı. Windows için CI, minimum sistem sürümü ve paket denetimleri
sürer. Bu karar diğer sürümlere taşınmaz ve tek başına yayın onayı vermez.

## K-475 — Beşinci adayın yayın kaydı (14 Aralık 2026)

[rc.5](../docs/surumler.md) kaynağı `3fe51d56`. İki ortamda on üç ASan
hedefi ve iki Miri grubu geçti. [Tam kapı ve kurulum kaydı](../docs/fuzz-rc.md)
ilk iki denemenin sonuçlarını ve macOS derlemelerinin kimlik farkını
korur. Üç platformda yayımlanan altı ikili tatbikattakilerle birebir
eşleşti. K-476 test bakımı ve bu kayıt etiketi değiştirmiyor.

## K-476 — Test dizini sahipliği ve bildirim tanısı (14 Aralık 2026)

Aynı süreçte saat iki teste aynı değeri verebilir. İki STARTTLS sınaması
[özel dizin oluşturma](../docs/semantic-regresyon-korpusu.md) sonucuna
göre sahiplik alır. Dinleyici testinde bildirim alınmadığında gerçek
soket hatası ve çocuk durumu saklanır. Erken çıkış ile hâlâ bekleyen
çocuk aynı sonuca indirgenmez. İki değişiklik de test yürütücüsündedir.
Sürüm kaynağına ve ürünlerin davranışına etkisi yoktur.

## K-144 ve K-345 — Aday öncesi kod incelemesi (14 Aralık 2026)

[Kritik işlev denetiminin](../docs/islev-egilimi.md) işaretlediği dokuz işlevde
sertifika uzantıları, dosya aralığı, DAV politikası, bağlantı kotaları,
ham G/Ç, iz şeması ve istek alanlarının hazırlanması ayrı işlevlere
taşındı. Eşikler ve inceleme tabanı korunuyor. İşlem ve denetim sırası
değişmedi. [İşçi sınaması](../docs/semantic-regresyon-korpusu.md) ilk
dört saniyedeki yanıtları tanı amacıyla ayrıca sayıyor. İlk kayıtlar ve
son 40 satır birlikte tutulur. Eski olayın nedeni belirlenemedi.

## K-475 — Beşinci adayın kaynak hazırlığı (14 Aralık 2026)

[rc.5 kapsamı](../docs/surumler.md) ve çevrimdışı oyun alanı birlikte
güncellendi. K-404 depo geçişi için önce tüm işçilerin yükseltilmesi
gerekiyor. Önceki P36 ve bellek kayıtları özgün kimlikleriyle korunur.
Sürüm adayı kanıtı yeni, temiz kaynağa bağlanacak.

## K-474, K-345 ve P36 — Ortam kanıtı (14 Aralık 2026)

[Üç platformda 37 vaka](../docs/p36-ignored-kampanyasi-20261214.md)
aynı `5f60c9b6` kaynağıyla doğrulandı. 22 faz ve ayrı ortam
kontrolleri birbirinden ayrıldı. [İmzalı rc.4 işçi deneyinde](../docs/semantic-regresyon-korpusu.md)
ilk kesinti tekrarlanmadı. Geçmiş kesintinin eksik kaydından neden
çıkarılmadı. [Bellek ölçümü](../docs/soak.md) 1.800 saniye boyunca
`9c3aa71f` üzerinde çalıştı. Üretim derleyicisi iki kaynakta aynıydı.

## K-390 ve K-376 — Tanı ve beyan kayıtları (14 Aralık 2026)

İlk tam matris, Ürün H ve J beyanlarının özetinde iki eksik kayıt ve
[kimlik tablosu](../compiler/tests/fixtures/tani-kimlikleri-v1.tsv) ile
[katalog](../docs/hata-katalogu.md) arasında fark buldu. T028 yapı alanı
hatasını, P018 geçersiz dinleyici bildirimini göstermeye devam eder.
Açıklamalar, salt okunur MX alanı ile TCP ve UDP biçimlerini de kapsar.
[Üretilen özet](../docs/kanit-ozeti.md) iki beyanı da içerir.

## K-345 — Eksik işçi grubunda son yoklama (14 Aralık 2026)

Başarısız beklemenin boş dönüşü, tanıda hep sıfır PID gösteriyordu.
[Koşucu](../compiler/tests/semantic_regresyon/native_isci_saglik_mirasi.rs)
artık 32 ayrı canlı işçinin doğrulanamadığını, geçen süreyi ve en son
hangi yanıtı aldığını bildirir. Son tam gövde ve hata ayrı saklanır.
Başarı koşulu ve 60 saniyelik bütçe değişmedi.

## K-283 — Linux hizmetinin yeniden başlamasını doğrulama (14 Aralık 2026)

`9c3aa71f` üzerinde systemd 255.4, çok iş parçacıklı yardımcı süreçlere
SIGKILL gönderirken EINVAL döndürdü. İlk koşu ve dört tekrar aynı adımda
kaldı. [Test](../scripts/tests/http-service-native.py) bu sürümde ana
sürecin kaybını tetikler. Eski süreçler kaldığında veya yeni çalıştırma
kimliği ve sayaç uyuşmadığında kabul verilmez. Üretim birimi değişmedi.

## K-281 — İmzalı PDF örneği (14 Aralık 2026)

Ortam sınamasında HTTP kalıbı T054 verdi. [Örnek](../golden/pdf-plugin/ana.dil)
artık standart girdiyi bellekte çözümlüyor. Normal test koşusu da örneğin
ağ izni olmadan vereceği kabul ve ret yanıtlarını denetliyor.

## K-397 — TLS uyarısından sonra TCP kapanışı (14 Aralık 2026)

On bir sertifikalı zincir reddinde uyarı alan yerel eşin bağlantıyı açık
tutmasıyla önceki istemcideki bekleme tekrarlandı. El sıkışma tamamlanana
kadar okumayı tek yerde tutuyoruz. [ADR-173](../adr/173-giden-tcp-ve-istemci-starttls.md).

## K-404 — Parola değişirken eski girişin reddi (14 Aralık 2026)

ZeeMail'in parola değişimi ve sıfırlama yollarında tekil iptal listesi
henüz kaydedilmeyen girişi göremiyordu. [Ürün H](../dogfood/urun-h/KOKEN.md)
için tekil `oturumunu` yanında çoğul `oturumlarını` iptal hedefi açıldı.
Yeni sözcük yok. [ADR-079](../adr/079-erp-oturum-listeleme-ve-iptal.md)
ve [spec/12](../spec/12-web-guvenlik-profili.md) ilk iptaldeki iç
biçim geçişini ve nesil denetimini kayda alır. GB-225 iki gerçek işçi
ve iki tamamlama sırasıyla doğrulandı. Ürün aktarımı ayrıca yapılacak.

## K-376 UDP eki — Adlı datagram görevi (14 Aralık 2026)

Ürün J F010 gereksinimiyle `datagram geldiğinde` bloğu ve dinleyici
öğesindeki açık `udp` belirteci eklendi. Her paket tek bir Baytlar
değeri, gönderen IP ve kapısı ile eşlenir. Yanıt K-473 ham yazımıyla
aynı uca tek seferde gider. [RFC-0054](../rfcs/0054-adli-udp-datagramlari.md),
[ADR-162](../adr/162-adli-dinleyici-devri-ve-hizmet-bildirimi.md) ve GB-226.

## K-471 — Ayrı yazma ilerleme süresi (14 Aralık 2026)

Ürün H'nin ZM-ZEE-05 isteği için `bağlantı_yazma_süresi` alanı eklendi.
Yeni kalıp yok. Sokete yazmak süreyi yeniler, tampona almak yenilemez.
İki ayar ayrı bildirilir. Sınırları [ADR-165](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)
ve [IMAP örneği](../dogfood/urun-h/KOKEN.md) kaydeder.

## K-474 ve K-345 — Faz koşusu ile işçi sağlığı (14 Aralık 2026)

Matrisin ikilileri normal Cargo derlemesinden ayrıldı. İkinci matris kilidi
bekliyor. Sağlık regresyonu aynı tam yanıtta 32 ayrı canlı işçiyi arıyor.
İlk rc.4 denemesinin saklanmamış stderr çıktısı yüzünden bu iki olayı aynı
nedene bağlayamıyoruz. [ADR-043](../adr/043-faza-ozgu-test-matrisi.md).

## K-364 — DAV koleksiyonları ve zamanlama (14 Aralık 2026)

Ürün H'nin ZM-ZEE-04 ihtiyacı için [ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md)
ve RFC-0047 genişletildi. Yeni üç yöntem ve açık DAV POST yolu aynı
ürün girdisinde doğrulandı. `tam` kapsamı, kaynak sahibi, ayrı köken,
çerez yalıtımı ve form türlerinin reddi GB-222'de kayıtlı. XML
işleme, depolama, davet teslimi ve gerçek istemci kabulü ürün işidir.

## K-397 — DANE-TA güven çapası (14 Aralık 2026)

Sunulan sertifikaların listesi yol kanıtı vermez. [ADR-173](../adr/173-giden-tcp-ve-istemci-starttls.md)
ile her sunulmuş CA ayrı güven deposunda, istenen MX için sınanır.
[Ürün H örneği](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil) iki seçicide
de tam eşleme arar. Yerel STARTTLS ve eski iz oynatma sınandı (GB-223).
On sertifikalık sınırın aşılması sırasında el sıkışma reddi normal
okuyucuya gidiyordu. TLS yükseltmesi süresince okuma el sıkışmasına
bırakıldı. [Küçük kaynak](../regression/runtime/giden-tls-zincir-siniri.dil)
gerçek yerel sunucunun zaman aşımına düşmemesini sınar.
Gerçek ürünün geçişi ve internet teslimi açık.

## K-390 ve K-397 — Aynı sorgudan MX yanıtı (14 Aralık 2026)

`AD için MX yanıtını almayı dene` ile Ürün H örneği MX'in kanonik adını,
durumunu, doğrulamasını ve kayıtlarını alıyor. Kayıt olmadığında liste
sorgusunu yinelemiyor. Mevcut sorgu, yetkinlik ve G/Ç izi korundu. GB-219
gerçek üründe teslim kararı doğrulanana kadar açık. [ADR-169](../adr/169-dns-stub-cozucu-ve-tel-bicimi-siniri.md).

## K-390 ve K-397 — Örtük MX (14 Aralık 2026)

ZeeMail 0.4.0 isteğini ZM-R006 ve RFC-0044 B4 kapsamında izliyoruz.
Bugün iki farklı olumsuz yanıt Zee'ye aynı boş liste olarak geliyor.
Kayıtların sayısını değiştirecek yapay bir satır eklemedik. Doğrulanmış
TLSA ile AD'siz boş MX'i birlikte veren yerel sınamada ürün örneği
STS ilkesine uymayan adayı erteliyor. Ayrıntılı sonuç taslağı ve
üründeki teslim sınaması GB-219'da açık. Yeni dil kalıbı eklenmedi.

## K-473 — İki parçalı literal (14 Aralık 2026)

K-459 Dilim D'yi [RFC-0053](../rfcs/0053-sinirli-bayt-gc.md) ile uyguladık. Ürün H'nin tek bağlantıda küçük ikili parçaları gönderebilmek
için neden dosya oluşturduğunu gerçek TCP sınamasıyla gösterdik. İlk baytı
ayrı okuma tekniği örneğe aittir. Mevcut metin okuma ve parça yazma
kuralları korundu. Doğrudan sürüm tek görevde ham Baytlar okur ve yazar.
Dosya yolu 1 MiB pencereyi ve atomik yeni hedef kuralını kullanır.
ADR-165/167 ekleri, spec/26 ve GB-221 kapsamı belirler.

İkinci dosya adı çakıştığında örnek ilk ham baytın arkasına `A2 NO`
ekliyordu. İstemci bu satırı gövde olarak okuyabilirdi. Gönderim denenmeden
önce doğrulama hatası hâlâ `A2 NO dosya` döndürür. Gönderim sırasında hata
olursa yanıtı uzatmadan bağlantıyı kapatırız. TCP sınaması iki çakışmayı
ayrı ayrı oluşturur, eski dosyaları ve bir sonraki tam yanıtı doğrular.

## K-472 — Programın ürettiği hata (14 Aralık 2026)

K-462'de programın verdiği kod ve veri, çalışma zamanının verdiğiyle aynı
olabiliyordu. Yeni program hataları için tabloya bakmadan `belirsiz` döneriz.
Aynen yeniden yaymada hata yeniden kurulmaz. Sözdizimi, açık alanlar,
eşitlik ve JSON korunur. Ayrıntılar ADR-194 ve spec/15 §3a'da.

## K-471 ve K-345 süreç sınamaları (14 Aralık 2026)

- K-471 için her yanıt satırı, son yanıt ve EOF ayrı doğrulanır. Bozuk bir
  önek eskiden satır sayısına katılıyor, içerik denetimini atlıyordu.
  GB-218'in depo içi gerçek TCP kanıtı tamamlandı. Ürün ölçümü ayrıdır.
- K-345'te bir yoklama hatası önceki sağlık gövdesini tanıdan siliyordu.
  Artık ikisi de saklanır. 32 işçi şartı ve süreler aynı kaldı. İlk rc.4
  koşusundaki hatanın nedeni bilinmiyor.

## K-471 gerçek soket vakası (13 Aralık 2026)

- Açık kalan uçtan uca vaka eklendi: gerçek süreç, gerçek TCP, istemci üç
  saniye okumaz. 600.001 satır kayıpsız ve sırayla gelir, `C023` yok. Pay
  geçici olarak sıfırlanınca test 416.666. satırda düştü (kırmızı/yeşil).
- Yalnız test eklendi; derleyici kaynağı değişmedi. Ürün H ortam ölçümü
  beklenmeden depo içi kanıtla kapatıldı.

## K-345 testi tanı çıktısı (13 Aralık 2026)

- rc.4 kapısının ilk koşusundaki düşüş incelendi: bir grup 60 sn'de 32 canlı
  işçiye ulaşmamış. Kapı çakışması elendi; yapay yük altında altı koşuda
  yinelenmedi. Kök neden belirlenemedi.
- Karar: bekleme süresi ya da beklenti gevşetilmez (neden bilinmeden testi
  yumuşatmak gerçek bir başlatma hatasını gizleyebilir). Yalnız tanı eklenir:
  eksik grupta sağlık gövdesi, yönetici durumu ve stderr'in son 40 satırı.
  Derleyici kaynağı değişmedi.

## K-469 — v1.0.0-rc.4 etiketi (13 Aralık 2026)

- Etiket `df5b2059` üzerinde atıldı. Kapının ilk koşusu tek süreç testinde
  düştü; test tek başına beş kez geçti ve kapı aynı kaynakta yeniden koşup
  geçti. Düşüş gizlenmedi, fuzz kaydına yazıldı. Syntax değişmedi.

## K-471 — Yazma adım payı (12 Aralık 2026)

K-388 "yazma sınır değildir" kararı yeniden açıldı: yazma sınır olmadı ama
yazılan bayt adım payı verir. Elenen: yazmayı birim sınırı yapmak (heap
zarfını da yeniler) ve çok satırlı yazma ilkeli (yeni kalıp). Syntax
değişmedi.
## K-470 — Yan tanıya kök neden notu (12 Aralık 2026)

Proje sahibi K-467'nin açık parçasını kapatmayı onayladı. Seçilen: tanıyı
bastırmak yerine önerisine not eklemek. Elenen: bastırmak (hangi tanının yan
etki olduğu genel olarak bilinemez; bağımsız hatalar gizlenirdi), yalnız
belirli kodlara not (yan etki S015 ile sınırlı değil: eksik yapı tür
tanısı da üretir).

## K-469 — v1.0.0-rc.4 kaynağı (12 Aralık 2026)

- rc.3'ten sonra biriken düzeltme ve yüzeyler (bayt, kripto, makine uçları,
  başarım) ürünlere ancak yeni adayla ulaşır; proje sahibi adayı onayladı.
  Runbook 1. adımı dondurmadan önce yapılır. Syntax ve dil davranışı bu işte
  değişmez.

## K-468 — Paket çözüm önbelleği (12 Aralık 2026)

Aynı derlemede aynı paket bir kez çözülür. Elenen: bütün birimleri saklamak
(her birimin çözümü içe aldıklarının kopyasını taşır; tepe bellek üç katına
çıktı), çözümü paylaşımlı işaretçiyle tutmak (birleştirme adımları sahipliği
tüketiyor; daha geniş değişiklik ister), süreçler arası önbellek (ADR-069
kapsamını ve geçersiz kılma sorusunu büyütür).

## K-467 — Birim tanısı önce (12 Aralık 2026)

`denetle` çıktısında içe alınan birimin tanıları çağıran dosyanınkilerden
önce gelir. Elenen: birim çözülemeyince çağıran dosyanın tanılarını
bastırmak (bağımsız gerçek hataları da gizler; RFC-0010'un "bütün tanılar"
sözünü daraltır), yan tanıya açıklama eklemek (hangi tanının yan etki
olduğu genel olarak bilinemez).
## K-466 — Çağrı adayı eleme (12 Aralık 2026)

Adaylar sıralanmadan önce son kelimeye göre elenir. Elenen: ayrıştırıcıda
son kelimeye göre kalıcı dizin (27 çağrı yerinde imza değişikliği; dondurma
altında fazla geniş), sıralı listeyi önbelleğe almak (sıralamayı kaldırır ama
her adayı denemeyi kaldırmaz).

## K-465 — İşletim sistemi izolasyonu (12 Aralık 2026)

Süreç içi sandbox V1'de yok; izolasyon dağıtım katmanında. Elenenler ve
yeniden açma koşulu ADR-193'te. Güvenlik sözü olarak değil, açık sınır
olarak kayıtlı.

## K-464 — `main.rs` bütçesi (12 Aralık 2026)

Dosya bölünmeden önce 8.100 satırda donduruldu ve haritası yazıldı. Elenen:
tek işte bölmek (web sunucu yolu için davranış riski, dev fark), bütçesiz
harita (belge kapısız bayatlar).
## K-463 — `unsafe` gerekçe kapısı (12 Aralık 2026)

Her `unsafe` bloğuna hemen üstünde `// SAFETY:` gerekçesi; lint
`Cargo.toml`'da zorunlu; dosya başına sayı envanter kaydıyla birebir. Elenen:
bloğu güvenli sarmalayıcı pakete (`nix`, `rustix`) taşımak (yeni bağımlılık,
davranış riski), Miri'yi bu modüllere genişletmek (işletim sistemi çağrısını
yürütemez), satır numaralı envanter (her düzenlemede kırılır; dosya başına
sayı yeter).

## K-462 — Hata sınıfı gerçeklendi (12 Aralık 2026)

Proje sahibi uygulamayı onayladı. Kararlar ADR-194'te: sınıf saklanmaz,
türetilir; bilinmeyen `belirsiz`dir (`geçici` değil); beş sınıf korunur;
HTTP `istek_reddi` ve DNS `ret` `kalıcı`. Ürün H aynası yeniden yazılmadı:
ayna ürünün gerçek kodunu yansıtır.

## K-462 — Hata sınıfları taslağı (12 Aralık 2026)

RFC-0052 taslak olarak yazıldı; kod yok. Ürün J'nin karar tablosu kapsamı
daralttı: işletim sistemi düzeyi ayrımlar, hata sayaçları ve örneklemeli log
iki üründe de kullanılmadığından açılmadı. Kalan öneri tek bir kapalı sınıf
kümesi ve `hatanın sınıfı` erişimi. `veri` içine `sınıf` anahtarı eklemek
elendi: `hatanın verisi` ve `hatanın json metni` çıktısını bütün var olan
programlarda değiştirirdi. Uygulama kararı proje sahibinde.

## K-461 — Döngüden erken dönüş gezme payını iade eder (12 Aralık 2026)

Seçilen: gezme kopyasının C024 zarf payı düşerken iade eden bir nöbetçiye
bağlanır; `her … için` gövdesinden `döndür`, hata ve olağan son aynı yoldan
geçer (spec/24, K-393 kuralının atlanan yolu). Sözdizimi ve tanı değişmez.
Elenen: yalnız erken dönüş dalına elle iade eklemek (hata yolu yine atlanırdı),
gezmede kopya almamak (K-093 geri yazım anlamını değiştirir).

## K-459 — `Baytlar` değer türü, Dilim A (12 Aralık 2026)

Seçilen: yeni değer türü ve mevcut iyelik/özellik ailesinde dokuz kalıp
(RFC-0050 A, ADR-185): `boş baytlar`, `"…" onaltılık baytları`, `utf8
baytları`, `bayt sayısı`, `onaltılık karşılığı`, `base64 karşılığı`, `utf8
metnini almayı dene`, `onaltılık baytlarını almayı dene`, `base64 baytlarını
almayı dene`. Yeni kelimeler `baytlar`, `baytları`, `baytlarını`. `ile` zinciri
bütün parçalar `Baytlar` ise `Baytlar` verir. Elenen: ayrı `birleşimi` kalıbı,
`onaltılıktan` kelimesi, yeni tanı kodu (C032 `biçim` yetti), içeriği gösteren
değer metni, liste öğesi olarak bayt. Dilim alma okuyucuyla Dilim B'ye kaldı.

Dilim B (12 Aralık 2026, ADR-186): `paketin K baytından u16be okumayı dene` ve
`paketin K baytından N baytını okumayı dene`. `baytından`, `baytını`, `okumayı
dene` K-389'un kelimeleridir; yeni kelimeler yalnız `u8`, `u16be`, `u32be`.
Elenen: durum tutan `okuyucu` (`okuyucudan u16be okumayı dene`), `önekli en
çok` alanı, `atlamayı dene`, Türkçe biçim adı (`2 baytlık büyük uçlu`), biçimi
metin argümanı yapmak, sınır dışında çalışma hatası veren ikinci kalıp.

Dilim C (12 Aralık 2026, ADR-187): `değerin u16be baytlarını almayı dene`.
Yeni kelime yok; biçim adları Dilim B'nin, `baytlarını almayı dene` Dilim
A'nın kelimeleridir. `x x ile y olsun` `Baytlar` için yerinde büyür. Elenen:
`yazıcı` türü, `u32be önekli baytları`, ayrı `ekle` cümlesi (`pakete değeri
u16be ekle`), aralık dışında kırpma ya da çalışma hatası.

## K-460 — `Baytlar` SHA-256'sı ve sabit zamanlı eşitlik (12 Aralık 2026)

Seçilen: `paketin sha256 baytları` (32 baytlık `Baytlar`, ADR-188) ve var olan
`eşitse` karşılaştırmasının `Baytlar` için sabit zamanlı uygulanması. Yeni
kelime yok. Elenen: `sha256 özeti`ni türe göre `Baytlar` döndürmek, ayrı
`sabit zamanlı eşitse` kalıbı, akışlı özet, algoritma adını metin argümanı
yapmak.

Rastgele bayt (12 Aralık 2026, ADR-189): `32 rastgele bayt` → `Baytlar`.
Yeni kelime yok. Elenen: `yeni rastgele baytlar`, `Sonuç` dönen `üretmeyi
dene` biçimi (zayıf kaynağa düşen hata dalını davet eder), onaltılık `Metin`
dönüşü, tohumlu üretecin bayta genişletilmesi.

Sır değeri (12 Aralık 2026, ADR-190): `32 rastgele sır`, `paketin sırrı`,
`anahtarın ifşa edilmiş baytları`. Çıkış kalıbı bilerek uzun ve aranabilir.
Elenen: `gizli` (K-181 şifreleme kalıplarıyla karışır), `açığa çıkar` eylemi
(değer kalıbı olmalı), `sırrın baytları` (ifşanın bilinçli olduğunu
söylemez), `Baytlar`a gizlilik bayrağı.

Anahtar anlaşması ve türetme (12 Aralık 2026, ADR-191): argümanlar yan yana,
sonra `ile` (K-210 ileti kalıbının düzeni); algoritma adı kalıbın içinde
(`x25519`, `hkdf`). Elenen: `ve` ile ayrılmış argümanlar (işlem çağrısıyla
karışır), `yeni x25519 anahtar çifti` (sır kapsayıcıya giremez; özel anahtar
`32 rastgele sır`dır), çıkar ve genişlet için ayrı kalıplar.

Mühürleme (12 Aralık 2026, ADR-192): Dilim B'nin düzeni (argümanlar yan
yana, `ile`, algoritma adı kalıpta); argüman sırası anahtar, nonce, ek veri,
yük. Fiil `mühürle`/`aç`: `şifrele` bütünlük sözünü söylemez. Elenen: ayrı
etiket dönüşü, durumlu mühür akışı, açık metni `Sır` döndürmek.

## K-456 — Kapanan çıktı panik metni basmaz (10 Aralık 2026)

Seçilen: `dil … | head` sessizce durur, çıkış kodu 1 korunur (spec/05). Elenen:
SIGPIPE'ı varsayılana döndürmek (web ve soket yazımlarını da öldürür, Windows'ta
karşılığı yoktur) ve 0 ile çıkmak (yarım çıktı başarı sayılırdı). Syntax aynıdır.

## K-452 — Sorgu `json olarak` okunur (10 Aralık 2026)

Seçilen: `sorgusunu parametreler ile json olarak okumayı dene` (RFC-0049 G,
ADR-060 eki). Bütün kelimeler vardır; hücre K-448'in kanonik JSON metnidir.
Elenen: karışık türlü sözlük, NULL sütununu atlamak.

## K-451 — TOTP adımı değer olarak döner (10 Aralık 2026)

Seçilen: `kod gizli anahtarıyla totp adımını almayı dene` (RFC-0049 F, ADR-083
eki). Var olan `anahtarıyla` ve `almayı dene` kalıplarını izler; tek yeni kelime
`adımını`dır. Yeniden kullanım kaydı üründe kalır.

## K-450 — Özel CA yalnız yerel test hedefinde (10 Aralık 2026)

Ürün J gerçek ajanını yerel CA ile sınayamıyor, hatanın nedenini ayıramıyordu.
Karar (RFC-0049 D ve E, ADR-091 eki): `http_test_güven_kökü` tek loopback
origin'ine bağlıdır; hata sabit bir `tür`, yanıt geçerli `Retry-After` süresini
taşır. Üretimde özel CA ve genel yanıt başlığı okuması açılmadı.

## K-449 — Ham anahtar Zee değeri olmaz (10 Aralık 2026)

Ürün J kimlik başlığını ve yanıt türünü ters vekilde dönüştürüyordu. Karar
(RFC-0049 B ve C, ADR-184): `makine anahtarı gerekli` politikası ve doğrulanan
`application/json` yanıtı. Çözücü işlem yalnız SHA-256 özetini görür. Genel
`Authorization` okuması ve dile gömülü JSON-RPC çerçevesi elendi.

## K-448 — JSON düğümü metin olarak taşınır (10 Aralık 2026)

Ürün J (`urun-j`) iç içe JSON için PostgreSQL'e gidiyor, ajanı tırnakları harf
harf denetliyordu. Karar (RFC-0049 dilim A, spec/26): yeni değer türü yerine
`belgenin json alanlarını almayı dene` ailesi; her düğüm kanonik JSON
metnidir ve aynı kalıpla yeniden okunur. Okuma yetkinlik istemez. Sayı ikili
kayan noktaya hiç çevrilmez, yinelenen alan her derinlikte reddedilir. Eski
`HTTP JSON` kalıbı olduğu gibi kalır. Aynı dilimde `url karşılığı` eklendi.

## K-446 — tokio 1.53.3 (10 Aralık 2026)

- RUSTSEC-2026-0386 (GB-201) PR kapısını durdurdu. `AsyncFd` kullanılmıyor;
  muafiyet yerine sürüm yükseltildi. Kilitte yalnız `tokio` değişti.

## K-445 — Kitaplığa yalnız tekrar eden yardımcı girer (10 Aralık 2026)

- Depodaki ürünlerin saf işlemleri anlamlarına göre karşılaştırıldı. Yalnız iki
  yardımcı iki üründe tekrar ediyordu (`kanit-ozeti`, `kelime-avi`): açıklama
  satırı ayıklama ve sıralı sözlük anahtarları. İkisi Zee ile kitaplığa yazıldı,
  ürünlerdeki kopyalar kalktı; kanıt sayfası bayt bayt aynı kaldı.
- Tek ürünün ihtiyacı (sağdan kırpma, baştan atma, yüzde) eklenmedi. Sözdizimi
  ve derleyici kaynağı değişmedi.

## K-444 — Çalışma zamanı alan sınırı (10 Aralık 2026)

- Ölçüm: dil çekirdeği alan modüllerinden ayrı; sıkışma yorumlayıcı, 77 işlevli
  dış dünya arayüzü ve `main.rs`tedir. ADR-183 tek crate'te küçük dilimleri
  seçer. Proje sahibi ilk dilimi (posta/DKIM, rc.3 sonrası) onayladı; kod
  taşınmadı.

## K-443 — Paket yazarı yolu ve koşulmayan testler (10 Aralık 2026)

- Paket sıfırdan yazılıp tüketildi ve imzalandı. Asıl sürtünme: girişin
  kullanmadığı birimdeki yanlış test koşmuyor, sonuç yeşil görünüyordu. Aynı
  gözlem bir üründen de geldi.
- Ulaşılmayan dosyalar otomatik koşulmaz: örnek ya da ayrı program olabilirler
  ve bugün geçen projeler kalırdı. `dil dene` onları uyarıyla sayar.
- Herkese açık registry açılmadı; işletme ve güven kararıdır.

## K-442 — Makine okunur dil referansı (10 Aralık 2026)

- Dış inceleme önerisi: yapay zekâ araçları Zee'yi tek kaynaktan öğrenebilmeli.
  Elle yazılan ikinci belge reddedildi; referans editör açıklamaları, hata
  kataloğu, golden örnekler ve spec başlıklarından üretilir.
- `zee-dil-referansi-1` JSON ve tek parça Markdown; CI bayat dosyada durur.
  Dil davranışı değişmez.

## K-441 — Yamalı bağımlılık RustSec denetimine girer (10 Aralık 2026)

- cargo-deny path kaynaklı crate'i uyarılarla eşleştirmiyor; gerçek denemeyle
  doğrulandı (GB-200). Üst sürüm ayrı bir geçici projede aynı araçla denetlenir.
- Yeni üst sürüm yalnız günlük koşuyu durdurur, PR'ı durdurmaz. Üst sürüm
  0.6.13 incelendi: yalnız `base64` yükseltmesi, 0.6.12 tabanında kalındı.

## K-440 — Anahtar taşıyan süreç çekirdek dökümü bırakmaz (10 Aralık 2026)

- `RLIMIT_CORE` sıfırlanır. `PR_SET_DUMPABLE` seçilmedi: `/proc/self` sahipliğini
  değiştirip dinleyici devri ve dosya yollarını etkileyebilirdi.
- GB-174 ve GB-177 yeniden incelendi; kalan maddeler kapandı ya da gerekçeli
  kabul oldu.

## K-439 — İyelikli parametre adında A001 önerisi (10 Aralık 2026)

- Ürün geri bildirimi: `dav_özetini Metin olarak al` parametreyi `dav_özetin`
  adıyla bağlıyor, gövdedeki `dav_özeti` A001 oluyor. Alt çizgiye özgü değil.
- Ad kuralı genişletilmedi: sözlük olmadan `ürün+ü` ile `özeti+ni` ayrılamaz,
  gevşek eşleşme yazım hatasını da kabul ederdi. `dav_özeti … al` bugün de
  çalışır; A001 önerisi artık bunu gösterir.
- Aynı bildirimdeki erken `döndür` sonrası T036 hata değildir: K-037
  daraltmayı bilinçli olarak koşul dalıyla sınırlar. `değilse` dalı kullanılır.

## K-438 — Uygulama parolası anahtarı açılışta denetlenir (10 Aralık 2026)

- Eksik anahtar ilk parola üretimine kadar görünmüyordu; DAV tarafında bütün
  istekler açıklamasız 401 alıyordu. Üretim profili artık DKIM ve TLS
  anahtarlarıyla aynı kurala uyar: okunamayan anahtarla süreç başlamaz.
- Yalnız doğrulama için tutulan eski anahtarlar da denetlenir; kullanılmayan
  anahtar bildirimden çıkarılır. Üretim dışı kipler değişmez.

## K-437 — Tanınmayan PostgreSQL türü oturumu kilitlemez (10 Aralık 2026)

- K-435 `postgresql_teli` kâhininin ilk bulgusu. Gerçek PostgreSQL 16'da
  enum sütunu 5 satırda "Metin değil" hatası verdi, 9.000 satırda süreç
  öldürülene dek bekledi. Neden: sürücü iç içe katalog sorgusunu ilk yanıtın
  dolu kuyruğu arkasında bekliyor.
- Düzeltme yamalı protokolde: yerelde bilinmeyen tür `unknown`. Syntax,
  tanı metni ve desteklenen türler değişmez. ADR-060 eki, GB-199.

## K-435 — Oturum düzeyinde üç fuzz hedefi (10 Aralık 2026)

- Proje sahibi onayıyla `posta_akisi`, `postgresql_teli` ve `tls_oturumu`
  eklendi. Üçü de üretim kodunu bağımsız referans ya da oturum özelliğiyle
  karşılaştırır; dil yüzeyi değişmez.
- Günlük ve RC listesi birebir aynı kalır; üç hedef ikisine birlikte girer.
  Kural geriye dönük değildir: rc.3 kaynağı on hedefle doğrulanır.

## K-434 — v1.0.0-rc.3 etiketlendi (10 Aralık 2026)

- Proje sahibi onayı: "kapı yeşilse rc.3 etiketini onaylıyorum". Etiket
  S=`63be6e2115070e6c5d6316cc5677821f508cae11`; bu belge commit'i E'dir ve
  etiketlenebilir kaynak sayılmaz (ADR-124). Cargo sürümü `1.0.0-dev` kalır.
- Geliştirme dalındaki PostgreSQL bekleme düzeltmesi adaya alınmadı; sürüm
  notunda bilinen sorundur.

## K-434 — v1.0.0-rc.3 kaynağı yeniden donduruluyor (10 Aralık 2026)

- `804c67e2` on hedefli RC kampanyasını geçti, ancak playground 2 Aralık
  kaynağındandı ve sürüm notu yoktu. Runbook 1. adımı atlanmaz: kaynak
  düzeltilir, kampanya ve kapı yeni exact SHA'da yinelenir. Eski satırlar
  tarihçede kalır, yeni kaynağın kanıtı sayılmaz. Syntax ve dil davranışı
  değişmez.

## K-433 — RUSTSEC-2026-0649/0650 serde_json 1.0.157 (7 Aralık 2026)

- cargo-deny advisories adımı iki yeni serde_json duyurusuyla bütün dallarda
  kırıldı. compiler ve fuzz kilitlerinde `cargo update -p serde_json --precise
  1.0.157`, `Cargo.toml` alt sınırı 1.0.157; ignore yok. zee RawValue
  kullanmaz, `raw_value`/`arbitrary_precision` kapalı; HTTP yanıt JSON'u
  `Value` ayrıştırmasında 128 derinlik sınırı geçerliydi (yerel reproducer
  ile doğrulandı). Davranış değişmez. GB-198 (düşük).

## K-432 — Bellek içi MIME gövde çözümü, F057 sonrası (5 Aralık 2026)

ZM-F057 (F057) K-430 ile C023 kopmasından kurtuldu, ama ürün H gelen
gövdeyi hâlâ saf Zee ile bayt bayt çözüyor: üretimde 531 KB QP ≈45 sn,
458 KB base64 ≈70 sn CPU; gönderen denetimindeki girdiyle hizmet reddi yolu.
Proje sahibi (Mustafa) yerleşik çözümü açıkça onayladı. Karar
([RFC-0048](../rfcs/0048-bellek-ici-mime-govde-cozumu.md), ADR-167 K-432
eki, spec/26): K-402 `çözümünü almayı dene` / `karşılığı` ailesine üç saf
kalıp — `<gövde>nin mime base64 çözümünü [<küme> olarak] almayı dene`,
`<gövde>nin quoted_printable çözümünü [<küme> olarak] almayı dene`,
`<metin>in quoted_printable karşılığı`. Küme kapalı kelimedir (`latin1`,
`latin5`, `cp1254`; yazılmazsa katı UTF-8): derlemede denetlenir, iki
argümanlı yeni ifade türü gerekmez; çalışma zamanı `Metin` küme argümanı
reddedildi. QP bellek kipinde LF satır sonu da kabul edilir (ürünün metni
LF'li); dosya kipi CRLF katılığını korur. Sınır spec/24 metin bütçesi,
aşım yakalanabilir C032. Yeni değer türü, yetkinlik, tanı kodu, grammar
kuralı ve crate yok. Ölçüm (aynı gövde, gerçek süreç): 531 KB QP 29,6 sn →
0,01 sn.

## K-425 — Paylaşılan dizin yazma kilidi (F053, 4 Aralık 2026)

ZM-F053 (F053) gerçek Ubuntu 24.04 kurulumunda iki hizmet hesabının aynı ek
dizinini kullandığı sınamada görüldü: ilk hesabın 0644 oluşturduğu kilidi
ikinci yazar O_RDWR ile açamadı. Master'daki K-422/K-426/K-427 bunu
karşılamıyordu (kilit yalnız okuma-yazma açılıyordu). Yerel Unix'te izin
reddinden sonra, grup yazma ve geçiş izinli setgid dizinde mevcut normal,
tek bağlantılı ve aynı gruptaki kilit O_RDONLY ile açılır; aynı inode
üzerinde tekil flock korunur. Sembolik bağ izlenmez, hedef dosya izinleri
olağan biçimde uygulanır. Bkz. [ADR-075 eki](../adr/075-adil-kalici-yazma-kilidi.md),
[spec/08](../spec/08-kalici-dosya.md). Grammar, tanı kodu, CLI ve
dil::api::v1 değişmedi.
## 4 Aralık 2026 — K-424 ve F050, çok alanlı DKIM bildirimi

ZM-F050 (F050) için 17 öğenin P015 verdiği vaka yeniden üretildi; ürün 100
alanlı bildirimle aynı reddi alıyordu. Proje sahibinin "RFC-0047 sonrası aç"
kararı RFC-0047 A–D master'a girdikten sonra uygulandı. ADR-174 ve spec/31
tavanı 128 olarak belirler. Alan/seçici ve credential tekilliği korunur.
Bağımsız alanların anahtarları ile çapraz imza reddi gerçek süreçte sınanır.
Açılış TXT denetimi 16'lık gruplarla eşzamanlıdır. Compiler, grammar, tanı
kodu, CLI ve dil::api::v1 yüzeyi değişmedi; yalnız sayısal tavan büyüdü.

## 28 Kasım 2026 — K-423 ve F052, ham veri dosyası kopyası

K-423, ZeeMail ZM-F052 (F052) için [ADR-170](../adr/170-paylasilan-veri-koku.md)
ve [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md) altında
yeni veri hedefine ham akış ekler. Kaynak 0600 kalır, hedef grup izinleri
dosya sistemi ve 0640 üst sınırıyla belirlenir. Gerçek süreç testi yeni
hedef, içerik eşitliği, mevcut hedef, yerel hedef, kırık bağ ve boyut sınırını
ölçtü. Ürün kanıtının kaynağı ZeeMail 5f8a334 ve G/Ç davranışı sentetik
dosyalarla sınandı.

Golden korpus yazılırken alınan sözdizimi kararları. **Hiçbiri kesin değildir** —
kesinleşme ilgili RFC ile olur. Her kayıt: karar, gerekçe, durum, ilgili programlar.

Durum etiketleri: `geçici` (korpusta kullanılıyor, RFC bekliyor) · `AÇIK` (henüz
karar verilemedi, korpusta işaretli) · `bulgu` (korpusun ortaya çıkardığı sorun).

---

## K-001 — Yorum işareti: `#`

- **Karar:** Satır yorumu `#` ile başlar.
- **Gerekçe:** Girinti tabanlı dillerde yerleşik, tek karakter, blok yorum
  karmaşası yok. "Noktalama minimum" ilkesine tek istisna olarak kabul edilebilir;
  yorum işaretsiz olamaz.
- **Durum:** geçici. Alternatifler: `--`, `not:` (K-014'teki "not" çakışması nedeniyle elendi).
- **Programlar:** tümü.

## K-002 — Nesne→eylem akışı: `"..." yaz`

- **Karar:** Eylem sona gelir (yüklem-sonlu): `"Dünyaya merhaba" yaz`, `sayıyı yaz`.
- **Gerekçe:** Türkçe söz dizimi; manifesto maddesi 2.
- **Durum:** geçici (fiilen değişmez ilke).
- **Programlar:** 01 ve tümü.

## K-003 — Değer bağlama: `<ad> <ifade> olsun`

- **Karar:** `isim "Ayşe" olsun`. Yeniden atama da şimdilik aynı kalıp
  (07'de `bildi doğru olsun` mevcut değişkeni günceller).
- **Gerekçe:** Master plan bölüm 6/7. Çocuğun sesli okuyabileceği kalıp.
- **AÇIK alt soru:** ilk tanım ile yeniden atama ayrışmalı mı? (gölgeleme,
  sabitler — `hep ... olsun`? `değişmez ... olsun`?) → RFC-0004.
- **Programlar:** 02, 07.

## K-004 — Metin birleştirme: `ile`

- **Karar:** `isim ile " yaşında" yaz` — `ile` değerleri yazım/birleştirme için zincirler.
- **Gerekçe:** Master plan bölüm 6. `+` sembolü gerekmez.
- **AÇIK alt soru:** `ile` aynı zamanda K-008'de aritmetikte ("a ile b nin toplamı")
  ve K-016'da argüman geçişinde kullanılıyor. Üç rol tek kelimede — belirsizlik
  analizi gerekli. Parser testine en erken girecek konulardan.
- **Programlar:** 02, 04, 08, 24.

## K-005 — Koşul: `... ise / değilse`, zincir `değilse ... ise`

- **Karar:** Koşul eki `-se/-sa` yüzeyde `ise` ya da bitişik (`çiftse`, `açıksa`,
  `varsa`, `boşsa`, `başarılıysa`, `içeriyorsa`). else-if zinciri: `değilse <koşul> ise`.
- **Gerekçe:** Master plan bölüm 6/7; `elif` benzeri ayrı kelimeye gerek kalmıyor.
- **Durum:** geçici.
- **Programlar:** 05, 07, 15, 16, 23, 29.

## K-006 — Döngüler: `kez tekrarla`, `her ... için`, `olduğu sürece`, `olana kadar`

- **Karar:**
  - Sayılı: `10 kez tekrarla`
  - Aralık: `1 den 100 e kadar her sayı için`
  - Koleksiyon: `her sayı için` (bkz. K-013)
  - while: `<koşul> olduğu sürece`
  - until: `<koşul> olana kadar tekrarla`
- **Gerekçe:** Master plan bölüm 6/7; while/until'in Türkçe doğal karşılıkları.
- **Durum:** geçici. while ve until'den yalnız biri çekirdekte kalabilir → RFC.
- **Programlar:** 06, 07, 08.

## K-007 — Girdi: `"..." diye sor` + örtük `yanıt`

- **Karar:** `"Adın ne?" diye sor` sorar; son cevap `yanıt` adıyla erişilir.
- **Gerekçe:** Scratch'in "sor ve bekle / yanıt" modeli çocuklarda kanıtlı;
  deterministik (son sor'un değeri).
- **bulgu:** `yanıt` adı HTTP tarafında da doğal ("adresinden gelen yanıt", 24).
  Korpusta çakışmayı görünür kılmak için 24'te `cevap` kullanıldı. Çözüm
  adayları: girdide `cevap`ı örtük ad yapmak, ya da örtük ad yerine
  `ad "Adın ne?" sorusunun yanıtı olsun` ifade biçimi. → RFC-0006 kapsamı.
- **Programlar:** 03, 04, 07, 24.

## K-008 — Aritmetik: genitif kalıp `a ile b nin toplamı`

- **Karar:** `toplam birinci ile ikincinin toplamı olsun`,
  `bölüm birincinin ikinciye bölümü olsun`. Değiştirme eylemleri:
  `toplamı sayıyla artır`, `sayacı 1 azalt`, `sonucu toplamı adede böl`.
- **Gerekçe:** Master plan bölüm 6 örnekleri; sembolsüz aritmetik hedefi.
- **AÇIK alt soru:** Karmaşık ifadelerde okunabilirlik hızla düşer
  ("a ile b nin toplamının c ye bölümü"). Profesyonel katman için `+ - * /`
  sembolleri opsiyonel mi olacak? Manifesto "başlamak zorunda kalmamalı" diyor,
  yasak demiyor → RFC.
- **Programlar:** 04, 09, 12, 30.

## K-009 — Tür dönüşümü: `yanıtın sayısı`

- **Karar:** Metinden sayıya: `<metnin> sayısı`. Ters yön otomatik (yaz bağlamında).
- **AÇIK:** dönüşüm başarısız olursa? Muhtemel cevap: `Sonuç` döner ya da
  `sayısını almayı dene` gerekir. Tehlikeli implicit conversion yasağıyla
  (bölüm 8) çelişmemeli → RFC-0007.
- **Programlar:** 04, 07.

## K-010 — Karşılaştırmalar

- **Karar:** `90 veya daha büyükse` (>=), `gizliden küçükse` (<),
  `0 dan büyükse` (>), `16 ya eşitse` (==), eşit değil: `eşit değilse`.
- **Gerekçe:** Sembolsüz, sesli okunabilir.
- **Durum:** geçici. "veya daha büyükse" uzun; kısa biçim araştırılacak
  ("en az 90 ise"? "90'dan aşağı değilse"?).
- **Programlar:** 05, 06, 07, 09, 14, 30.

## K-011 — Ek yazımı (ortografi)

- **Karar:** Tanımlayıcılarda ekler bitişik yazılır (`sayıyı`, `toplamı`,
  `geçenlere`, `ayşenin`). Sayı sabitlerinde ve tırnaklı sabitlerde ekler ayrı
  kelime olarak yazılır (`1 den 100 e`, `10 un`, `0 a eşit`).
- **Gerekçe:** Master plan bölüm 6 ile tutarlı ("10 un toplamı", "sayıyı yaz").
  Kesme işareti (`10'un`) noktalama-minimum ilkesine aykırı ve klavyede yavaş.
- **bulgu:** Ek bitişince tanımlayıcı çözümü morfolojik analiz ister:
  `sayıyı` → `sayı` + `-yı`. Lexer değil, ad çözümleme katmanının işi olmalı;
  desteklenen ek listesi sürümlemeli grammar'da sabitlenmeli (bölüm 4).
  → RFC-0002'nin en kritik konusu.
- **bulgu (31 Ağu, y-tamponu belirsizliği):** "payı" hem pa+yı hem pay+ı
  okunabilir; kapsamsız yapısal ayıklamada (işlem parametre bildirimi) bu
  KÖKTEN belirsizdir. Kapsamlı çözümde aday-kök eşlemesi sorunu zaten çözer
  ("payın" tek adaylı: pay). v0 kuralı: parametre bildirimi tampon biçimi
  yeğler (sayıyı→sayı); y ile biten kök adlar (pay, boy, köy) parametre
  bildiriminde belirsizliğe düşer — RFC-0006 adayı: yalın bildirime izin
  (`pay al` gibi) ya da sözlükçe. Şimdilik: net gövdeli adlar öner.
- **Programlar:** tümü.

## K-026 — Homoglyph ve birleştirici im reddi (31 Ağu, v0 gerçeklemesi)

- **Karar:** Tanımlayıcı alfabesi ASCII + Türkçe harfler + şapkalı ünlüler
  (â î û — "kâr"). Başka alfabeden harf → S028 (kod noktasıyla); birleştirici
  im (U+0300–U+036F) → S029 ("birleşik karakteri kullan"). A08 anti-örneği
  artık makine doğrulamalı.
- **Gerekçe:** Determinizm + supply-chain güvenliği (bölüm 18); "görünüşte
  özdeş, gerçekte farklı" tanımlayıcı sınıfı kökten kapandı. Tam NFC yerine
  daha katı "birleşik biçim zorunlu" kuralı: tablo gerektirmez, v0'da yeterli.
- **Durum:** geçici — RFC-0002 §2'de belgelendi.

## K-027 — Mantıksal bağlaçlar: `ve` / `veya` / `değilse` (31 Ağu, v0 gerçeklemesi)

- **Karar:** Koşullar `ve` ya da `veya` ile zincirlenir (kısa devreli);
  olumsuzlama yüklem sonundaki `değilse` ile yapılır (`x 5 e eşit değilse`,
  `bildi doğru değilse`, `bayrak değilse`). **ve/veya karışımı hatadır (S030)**:
  parantez olmadığı için öncelik belirsiz kalırdı; determinizm ilkesi gereği
  kullanıcı koşulu böler ya da tek tür bağlaç kullanır.
- **Bulgu:** `veya daha` ikilisi karşılaştırma kalıbına aittir
  ("90 veya daha büyükse") — zincir ayracı sayılmaz; ayrıştırıcı bir token
  ileri bakarak ayırt eder. A03 anti-örneğinin "doğrusu" bölümü artık
  birebir çalışıyor ve regression testinde.
- **Durum:** geçici — RFC-0005'te belgelendi.

## K-028 — Ondalık sayılar (31 Ağu, RFC-0013 gerçeklemesi)

- **Karar:** Türkçe ondalık virgülü bitişiklik kuralıyla dile girdi:
  `3,14` (bitişik) ondalık sabit, `3, 14` (boşluklu) liste ayracı. Ara durum
  `3 ,14` S033 öğretici tanısı alır; `3.14` yazana S001 önerisi virgülü
  gösterir. Tür onluk TAM değerlidir: 0,1+0,2 tam olarak 0,3 (float sürprizi
  yok). Bölme 9 haneye, yarımlar sıfırdan uzağa (okul kuralı). TamSayı→Ondalık
  genişlemesi kayıpsız olduğundan örtük serbest; tersi açık kalıp ister
  (`tam kısmı`, `yuvarlanmışı`). TamSayı hedefe ondalık artış T006.
- **Gerekçe ve ayrıntı:** RFC-0013. Biçimleyici ondalık tokeni bölmez ve
  liste virgülünden sonra hep boşluk basar — iki kullanım görsel olarak ayrışır.
- **Durum:** geçici (RFC taslak; yüzey gerçeklendi, 18 testle sabitlendi).

## K-029 — Birim sistemi: `X birimini kullan` (31 Ağu, RFC-0009 gerçeklemesi)

- **Karar:** Dosya = birim; `hesaplar birimini kullan` aynı klasördeki
  hesaplar.dil'i alır. Birimin işlem/yapı/test tanımları görünür olur; üst
  düzey cümleleri İÇE ALINMAZ (kapsülleme — dosya kendi başına da
  çalıştırılabilir kalır). Çakışma sessiz gölgelenmez (A008, iki kaynak da
  söylenir); döngü A009; bulunamayan birim A010. `dil dene` birim testlerini
  "birim: test adı" önekiyle birlikte koşar.
- **Mimari not:** Çağrı tanıma işlem adlarına dayandığından birimler tam
  ayrıştırmadan ÖNCE yüklenir (ön tarama + tohumlu ayrıştırma). Birim
  yükleme de IO soyutlamasındadır: testler sahte tabloyla, CLI gerçek
  dosyayla — determinizm korunur. Arama yolu TEK: ana dosyanın klasörü.
- **Durum:** geçici — RFC-0009 §2 gerçeklendi; paket katmanı (manifest,
  registry) Faz 3/5'te.

## K-030 — Kullanıcı işlemlerinden Sonuç dönüşü (31 Ağu, RFC-0008 §4.1)

- **Karar:** `"sıfıra bölünmez" hatasını döndür` işlemi Sonuç-hata ile bitirir.
  Dönüş birleşimi: değer T + hata → Sonuç<T>; başarı dallarındaki `döndür`ler
  çözümleyicide işaretlenir ve çalışma zamanında otomatik Sonuç'a sarılır —
  kullanıcı sarmalama diye bir kavram öğrenmez. Sonuç türü değer-parametreli
  oldu (Sonuç<TamSayı>, Sonuç<Ondalık>...); hata tarafı v0'da Metin. Yalnız
  hata döndüren işlem T018; hata+yok karışımı T018; mesaj Metin değilse T032.
  Sonuç'u geçiren işlem çift sarılmaz.
- **bulgu:** "böl" ile biten işlem adları cümle konumunda BolVeAta ile çakışır
  (ifade konumunda sorun yok — çağrı kalıbı önce denenir). RFC-0006 kelime
  kuralına aday: işlem adı `böl`/`al` ile bitmesin.
- **Durum:** geçici — RFC-0008'de belgelendi, 10 testle sabit.

## K-031 — Korpus tamamlandı ve genişledi (31 Ağu akşamı)

- **Durum:** 30 golden programın 30'u da bootstrap zincirinden geçip
  çalışıyor; korpus 32'ye genişledi (31 birimler, 32 ondalık market) ve
  A11 (nokta-ondalık) anti-örneği eklendi.
- **Revizyon:** golden 26, RFC-0011'in K-023 çözümüne göre yeniden yazıldı
  (görev bağlamaları + hepsini bekle; bekle-öncesi erişim T033).
- **v0 yaklaşımları (dürüst kayıt):** zaman aşımı erken iptal etmez, geç
  kalmayı bildirir (RFC-0011 §3 notu); eşzamanlı blok tek iş parçacıklı
  modelde sıralı yürür (gözlemsel eşdeğer, RFC-0011 §4); https yok (C018
  tanısı yönlendirir); sunucu testte istek kuyruğuyla hermetik.
- **bulgu:** birim adında tire kullanılamıyor (tanımlayıcı kuralı) —
  "hesap-araclari" → "hesap_araclari". RFC-0009 dosya adı kuralına not.

## K-032 — Devredilen üç karar (31 Ağu akşamı, kurucu yetki devriyle)

- **Dil adı:** zee (ADR-009). Uzantı .dil ve CLI `dil` korunur; çakışma
  taraması yapıldı (hobi deneyleri dışında temiz), TÜRKPATENT tescili hukuk
  incelemesine not edildi.
- **K-016 işlem çağrısı:** Seçenek A (için/ile) GEÇİCİ KABUL — 5+ golden
  programlık gerçekleme deneyimi, yüklem-sonlu ritimle uyum ve sıfır ek
  noktalama gerekçesiyle. Usability oturumları onay kapısıdır; protokol
  docs/usability-kiti.md'de hazır. Oturumlar B'yi (sonuç-bağlama) güçlü
  gösterirse RFC-0006 revize edilir — korpus etkisi bölümü bunu zaten planlıyor.
- **Uzak depo:** GitHub'a özel (private) depo olarak itilir — CI üç platformda
  koşar, v0.1'in son kriteri kapanır. Herkese açma kararı kurucuya kalır
  (lisans seçimi — bölüm 26 — henüz yapılmadı; açmadan önce LİSANS şart).

## K-033 — İlk CI dersi: araç zinciri sabitlenir (31 Ağu akşamı)

- **Olay:** İlk push'ta CI üç platformda kırıldı — CI'daki gezici "stable"
  Rust (1.98) yereldekinden (1.93) yeniydi ve yeni clippy lint'i (while_let_loop)
  ile farklı davranış getirdi. Reproducible-build ilkesinin (bölüm 27) tam da
  öngördüğü tuzak, ilk gün yaşandı ve kapatıldı.
- **Karar:** `compiler/rust-toolchain.toml` sürümü sabitler (1.93.1); yükseltme
  bilinçli commit'tir. CI "uyarı yok" adımı kabuk tuhaflıklarından bağımsız,
  çıktısı görünür biçimde yeniden yazıldı. Clippy'nin bulduğu lint haklıydı
  ve düzeltildi (dillsp while let).

## K-034 — Blok kapsamı kararı (v0.2, RFC-0004 kapanışı)

- **Karar:** Gövdede doğan ad gövdeyle ölür; döngü değişkeni dahil. Dıştaki
  ada atama kalıcıdır. Gölgeleme yapısal olarak yoktur (içerde aynı adla
  "olsun" = dıştakine atama; tür bekçisi T002 aynen çalışır). Çözümleyici ve
  yorumlayıcı birebir aynı kuralı uygular (kapsam_baslat/kapsam_bitir).
- **Etki:** 32 golden programın hiçbiri sızıntıya dayanmıyordu — korpus
  değişmeden yeşil kaldı; RFC-0004 §Kapsam bölümü karara güncellenecek.

## K-035 — Özyineleme v0.2 (T035 "temel durum önce")

- **Karar:** İşlem kendini (veya karşılıklı olarak birbirini) çağırabilir.
  Tür çıkarımı "o ana dek görülen dönüşler" üzerinden yapılır: özyinelemeli
  çağrı, temel durum dönüşünden ÖNCE gelirse T035 ("temel durumu özyinelemeli
  çağrıdan önce yaz"). Bu, tür değişkenleri olmadan deterministik çıkarım
  sağlar ve iyi özyineleme alışkanlığını dilin kendisi öğretir.
- **Karar:** Çalışma zamanı derinlik sınırı 5000 → C019 (taşma yerine Türkçe
  tanı). Karşılıklı özyineleme için işlem adları ön-taranır (tanım sırası
  serbest).
- **bulgu:** `verilen özyineleme` ifadesi son birleşimle tutarsızsa T018.

## K-036 — Metin kaçışları ve negatif sabitler

- **Karar:** Metin içinde `\"`, `\\`, `\n` kaçışları; bilinmeyen kaçış S040
  (önerili). Negatif sayı sabitleri (`-3`, `-3,14`) işaret-farkında okunur;
  ondalıkta işaret gövdeye bir kez uygulanır (K-011 bitişik virgül kuralı
  değişmedi).

## K-037 — Akış-duyarlı daraltma (T036, RFC-0008 kapanışı)

- **Karar:** `X varsa` / `X başarılıysa` / `X başarısızsa` dallarında (ve
  `yoksa`/`değilse` tersinmelerinde) `X in değeri` / `X in hatası` erişimi
  statik güvenlidir; dal dışında korumasız erişim T036 derleme hatasıdır.
  C008 artık yalnız iç savunma. Tam veri-akışı analizi YOKTUR — tek koşullu
  `... ise` kolları ve `değilse` tersinmesi kadar dar, o kadar da anlaşılır.
- **Etki:** "boş değeri açmak" hatası çalışma zamanından derleme zamanına
  taşındı; öğrenciye tanı, koşulun Türkçesiyle konuşur ("Önce kontrol et:
  deneme başarılıysa").

## K-038 — Çok-tokenli çağrı argümanları

- **Karar:** `A ile B için işle` çağrısında her "ve/ile" dilimi tam bir ifade
  bölgesi olarak ayrıştırılır (tek token sınırı kalktı): `tabanın tam kısmı
  için yuvarla` yazılabilir.

## K-039 — Playground: derleyici tarayıcıda (Faz 6 erken teslim)

- **Karar:** Derleyici wasm32-unknown-unknown hedefine `--lib` olarak derlenir
  (ADR-001 korunur: wasm-bindgen YOK, elle C-ABI: uzunluk-önekli UTF-8 tampon).
  `playground/olustur.sh` tek dosyalık `zee-playground.html` üretir — dil.wasm
  base64 gömülü, çift tıkla açılır, internet gerekmez.
- **Karar:** PlaygroundIo = ToplayanIo determinizmi + görünür tohum alanı:
  aynı tohum + aynı girdi = her zaman aynı çıktı (bölüm 27 tarayıcıda da
  geçerli). Ağ/sunucu playground'da kapalı (Türkçe hata ile).
- **Doğrulama:** Çekirdek doğal derlemede de testlenir (playground_testi, C-ABI
  gidiş-dönüş dahil); 7 örnek tarayıcıda elle koşuldu (faktöriyel, testler,
  tohum=1 ile kazanılan tahmin oyunu dahil).

## K-040 — İkinci CI dersi: derinlik sınırı doğal yığına sığmalı

- **Olay:** K-035'in 5000'lik C019 sınırı, yorumlayıcının Rust çerçeveleriyle
  çarpılınca 8 MB'lik test yığınlarının TAM KENARINA denk geldi — yerelde kıl
  payı geçti, CI'da üç platformda da doğal yığın taşmasıyla düştü. Windows'ta
  ayrıca Cargo.toml'daki `cdylib` bildirimi bin ile PDB adı çakıştırıp uyarı
  üretti ("uyarı yok" ilkesine aykırı).
- **Ölçüm:** wasm'da taşan doğrusal bellek DEĞİL, tarayıcı motorunun kendi
  çağrı yığını çıktı (V8 ~1 MB, ayarlanamaz): ölçümde ~700 dil-seviyesinde
  taşıyor. En dar platform bu.
- **Karar:** C019 sınırı **500** — V8'e bile ~%40 payla sığar, eğitim dili
  için fazlasıyla derin; sınır her platformda AYNI (determinizm: aynı program
  her yerde aynı sonucu verir). CLI işi 32 MB yığınlı iş parçacığında koşar
  (Windows ana iş parçacığı 1 MB'dır). `cdylib` Cargo.toml'dan çıktı;
  playground `cargo rustc --crate-type cdylib` ile hedefe özgü derlenir ve
  wasm gölge yığını 16 MB'a ayarlanır (`-zstack-size`).
- **İlke:** Dilin verdiği her sınır, dilin KENDİ tanısıyla karşılanmalı —
  altındaki makinenin taşmasıyla değil. Sınır seçerken en dar platform
  (Windows ana iş parçacığı, motorların çağrı yığını) ölçü alınır.
- **Ek:** Debug derlemede çerçeveler platforma göre şişer (ubuntu'da 500
  seviye bile 8 MB test yığınını aşabildi) — sınıra dokunan tek test
  (`derinlik_korkulugu`) CLI gibi kendi yığınını getirir. K-129'un kaynak
  muhasebesiyle büyüyen debug gelecekleri için test yığını 128 MiB'a çıkarıldı;
  sürümlü C019/500 davranışı ve üretim profili değişmedi.

## K-041 — Zamir n'si: iyelikli köke hâl eki

- **bulgu:** Proje kitaplığı yazılırken çıktı: `bilgisayarın_zarı` adına
  ayrılma eki gelince Türkçe araya zamir n'si koyar (`zarından`), çözümleyici
  ek listesinde bu biçimler yoktu → A001.
- **Karar:** Ek listesine iyelikli-kök biçimleri eklendi: `ndan/nden`,
  `nda/nde`, `na/ne`, `nı/ni/nu/nü` (K-011 listesi sürümlemeli grammar'ın
  parçası). Yanlış-pozitif adaylar zararsızdır: çözüm kapsamdaki adlara
  bakar, çakışma zaten A002 ile hatadır.
- **Etki:** 154 test değişmeden yeşil; `ayşenin yaşından` gibi doğal
  biçimler artık çalışır. Test: projeler_testi::zamir_nsi_cozulur.

## K-042 — Proje kitaplığı: golden'ın oyun bahçesi

- **Karar:** `projeler/` açıldı (master plan bölüm 16/29 "çocuk proje
  kitaplığı"): golden korpus dilin belgesi, projeler dilin oyun bahçesi.
  İlk beş: çarpım tablosu, hikâye makinesi, quiz, zar oyunu, market hesabı.
  Her proje başında "Öğretilen: ..." satırı + README'de "şunu da dene" fikri.
- **Kural:** kitaplıktaki her proje regression testindedir
  (projeler_testi.rs) — çalışmayan örnek bu depoda barınamaz.
- **Not:** zar oyunu hermetik IO'da deterministiktir ve testi bunu sabitler
  (determinizm sözü örnek katmanında da sınanıyor).

## K-043 — RFC statü kuralı ve toplu geçiş

- **Kural:** Bir RFC ancak (a) yüzeyi gerçeklenmiş VE (b) korpus ya da
  regression testine bağlanmışsa **geçici kabul**e geçer; tam **kabul**
  usability kapısını bekler. Gerçeklenmemiş tasarım taslak kalır.
- **Uygulama (31 Ağu akşamı):** 0002, 0003, 0004, 0005, 0007, 0008, 0009
  (birim katmanı), 0011 (yüzey), 0013 → geçici kabul. 0012 (FFI) taslak —
  Faz 4/5. Sayım: 2 kabul, 10 geçici kabul, 1 taslak.
- **Gerekçe:** "taslak" etiketi, testle sabitlenmiş gerçek davranışı temsil
  etmiyordu; belge gerçeğin gerisine düşüyordu. Statü artık şu soruyu
  yanıtlar: "bu yüzeye güvenerek program yazabilir miyim?" — geçici kabul
  = evet, kırıcı değişiklik ancak sürüm notuyla.

## K-044 — Mantıksal ad tek başına koşuldur

- **bulgu:** Asal avcısı projesinde çıktı: bayrağı sınamanın doğal yolu
  yoktu — `asal doğru ya eşitse` çalışıyor ama eğreti; çocuk `asal ise`
  yazar. Olumsuzu (`bayrak değilse`) zaten vardı: bakışım eksikti.
- **Karar:** `X ise` — X Mantıksal bir ada çözülüyorsa koşuldur; saf koşaç
  ayrı kelime `ise` atom düzeyinde düşürülür. Tür bekçisi Mantıksal olmayanı
  T005 ile reddeder. `değilse` olumsuzlaması bedavaya gelir.
- **Test:** koleksiyon_testi::mantiksal_ad_tek_basina_kosuldur.

## K-045 — Boş koleksiyonun türü ilk eklemeyle somutlaşır

- **bulgu:** Gizli dil projesinde çıktı: `boş sözlük` değer türünü TamSayı
  varsayıyordu — METİN SÖZLÜĞÜ KURULAMIYORDU; `boş liste` de aynıydı.
  Çocuk programlarının yarısı metin koleksiyonu ister.
- **Karar:** `boş liste` / `boş sözlük` "henüz belirsiz" doğar; İLK
  ekleme/atama türü somutlar ve bağlama yazar. Belirsizken okuma (ilki,
  gezme, değeri) DERLEME hatasıdır ("önce öğe ekle" önerili). Boş sabit ile
  somut eş, yeniden atamada iki yönde uzlaşır (T002 değildir). Boş kalan
  ama türü somut listenin ilki C007 olarak yaşar (koşullu ekleme yolu).
- **Etki:** golden'ın bos_liste_ilki testi C007→T014 derleme yükseltmesi
  aldı; 7 yeni koleksiyon testi. Liste öğesi v0'da TamSayı/Ondalık/Metin/
  satır; sözlük değeri TamSayı/Metin (T011/T021 önerili söyler).

## K-046 — Kalan: `X in Y ye bölümünden kalanı`

- **bulgu:** Asal avcısı projesi kalan işlemi olmadan "(n/d)·d = n" hilesine
  mecbur kalmıştı — eksik, korpusla kanıtlandı.
- **Karar:** Okul diliyle: `17 nin 5 e bölümünden kalanı`. Yalnız TamSayı
  (T008; Ondalık için önce `tam kısmı`). Sıfıra kalan C003. Anlam okul
  kuralı: kalan DAİMA 0 ≤ kalan < |bölen| (rem_euclid; −7'nin 3'e kalanı 2).
- **Test:** koleksiyon_testi::kalan_kalibi_okul_kurali; asal projesi artık
  gerçek kalıbı kullanıyor.

## K-047 — Çocuk modu: `dil çalıştır --güvenli`

- **Karar:** Master plan bölüm 16'nın sandbox maddesi: `--güvenli` bayrağıyla
  ağ ve sunucu tamamen kapalı (Türkçe hata), dosya erişimi çalışma klasörüyle
  sınırlı (mutlak yol ve `..` kesilir). Gerçekleme IO katmanında sargıdır
  (GuvenliIo) — dil çekirdeğine tek satır dokunulmadı; sargı HER IO'yu
  sarabilir, testleri hermetiktir.
- **İncelik:** sargının hatası sıradan IO hatasıdır: `... okumayı dene`
  onu Sonuç'a çevirir — çocuk modunda bile hata YÖNETİLEBİLİR kalır.
- **Sınır bilinci:** bu bir süreç-düzeyi hapishane değildir (işletim sistemi
  izolasyonu Faz sonrası); okul senaryosundaki "yanlışlıkla dışarı yazma /
  ağa çıkma" sınıfını kapatır. Playground zaten en katı sandbox'tır.
- **Test:** guvenli_testi.rs (6 test).

## K-048 — Standart kitaplık: RFC-0014 + gömülü prototip

- **Karar:** RFC-0014 yazıldı: çekirdek/kitaplık sınırı (turnusol: "IO'ya ya
  da yeni sözdizimine muhtaç mı?"), adlandırma düzeni (yüklem-sonlu Türkçe
  işlem adları), dağıtım = GÖMÜLÜ kitaplık (include_str — kurulumsuz,
  internetsiz, playground dahil), kararlılık sözleşmesi (testsiz gömülü
  birim olamaz; imza değişikliği sürüm notu ister).
- **Prototip:** kitaplik/matematik.dil (mutlak, üs, tam karekök, obeb-Öklit,
  okek) ve kitaplik/liste_araclari.dil (toplam, uçlar, Ondalık ortalama) —
  zee'yle yazıldı, 7 zee-testi CI'da. Çözüm sırası: önce yerel klasör, yoksa
  gömülü; A010 gömülü adları listeler. Playground'da birimler ilk kez
  çalışır oldu (yükleyici gömülüden beslenir); playground raporu birimden
  miras testleri saymaz.
- **Sınır bilinci:** ADR-008 Stage 1 RESMÎ olarak başlamadı (usability
  kapısı) — bu, RFC'nin yürütülebilir taslağıdır, deneysel etiketlidir.
- **bulgu (ünsüz ikizleşmesi):** "üssü al" kökü çözülemedi (üs→üssü, ss);
  morfolojide ikizleşme geri çevrimi yok — K-011 ek listesi adayı. Geçici
  çözüm: parametre adı "kuvvet".

## K-049 — Ünsüz ikizleşmesi geri çevrimi + `dil belge`

- **Karar (morfoloji):** K-048'in bulgusu kapandı: ek ayıklamadan sonra kök
  ikiz ünsüzle bitiyorsa teklisi de adaydır (üssü→üss→üs, affı→af,
  zammı→zam); sertleşmeyle birleşir (reddi→red→ret, tıbbı→tıp). Aynı kural
  parametre bildiriminin yapısal ayıklamasında da geçerli — matematik
  biriminin doğal API'si geri geldi: `üssü al`.
- **Karar (araç):** `dil belge <birim>` — işlem başlıkları (parametreleriyle)
  ve test sayısı; önce gömülü kitaplık, sonra yerel dosya. RFC-0014 §8.2
  açık sorusu bu asgari biçimle kapandı; zengin belge üretimi ileride.
- **Test:** koleksiyon_testi::ikizlesme_geri_cevrimi,
  kitaplik_testi::birim_ozeti_islemleri_listeler / matematik_ussu_dogal_adla.

## K-050 — zee ile web sitesi: HTML servis edilir

- **Soru (kurucu):** "zee ile şu an web sitesi yapabilir miyiz?" — Cevap:
  EVET, ve kanıtı projeler/mini-site.dil: 3 rotalı, stilli, gömülü
  kitaplıkla hesap yapan gerçek site; tarayıcıda elle + hermetik testte
  doğrulandı.
- **Karar:** GercekIo yanıtı `<` ile başlıyorsa Content-Type text/html
  gönderir (aksi halde text/plain) — dil yüzeyi değişmedi, IO ayrıntısı.
- **Desen:** rota gövdeleri taze ortamda koşar (RFC-0011/K-022 gereği);
  ortak sayfa parçaları İŞLEMLE paylaşılır (`sayfayı giydir`). Bu, "framework
  istemez miyiz" sorusunun da cevabı: çatı, dilin kendi işlem mekanizmasıyla
  zee'nin İÇİNDE yazılır.
- **bulgu (yapısal ayıklama, K-011 ailesi):** parametre bildiriminde
  yumuşama tersine çevrilemez: "içeriği al" → içeriğ (çünkü "dağı al" → dağ
  meşru). Kapsamlı çözümdeki aday mekanizması bunu bilir ama bildirim
  yapısaldır → tuzaksız ad öner (gövde). Usability kitine not.

## K-051 — Web dalgası: istek sözlüğü, yönlendir, html güvenlisi

- **Mandat (kurucu):** "kusursuz bir web uygulaması yapabilecek seviyeye
  getirelim" + "bu dili artık tüm projelerimde kullanmak istiyorum".
- **Karar 1 — örtük `istek`:** rota gövdesinde `istek` adlı
  Sözlük<Metin,Metin> hazırdır: sorgu (?ad=...) ve POST form gövdesi
  (urlencoded, UTF-8 yüzde çözümüyle) birleşir; ayrılmış anahtarlar
  "yol" ve "yöntem". Okuma bilinen kalıp: `isteğin "not" değeri`;
  varlık: `istekte "not" varsa`. Rota dışında `istek` tanımsızdır.
- **Karar 2 — `"/x" adresine yönlendir`:** 303 + Location (S041 biçim
  tanısı). Kaydet-sonrası-yönlendir deseni dile girdi.
- **Karar 3 — `metnin html güvenlisi`:** & < > " ' kaçışlanır. Kullanıcı
  verisini HTML'e gömerken ZORUNLU alışkanlık — panel testinde ham <b>
  sızmadığı doğrulanıyor (XSS koruması testli).
- **Kanıt:** projeler/panel-not-defteri.dil — dosyada saklayan, gizli yollu,
  formlu admin panel; tarayıcıda canlı (form → kaydet → yönlendir → liste)
  ve hermetik tam-döngü testiyle.
- **Sınır bilinci:** çerez/oturum YOK (Faz 5 güvenlik dalgası) — panel
  koruması gizli yol düzeyindedir, yerel/ders kullanımı içindir; eşzamanlı
  istek işleme sıralıdır. Bunlar bilinçli sınırdır, eksik sayılmaz.
- **Mimari:** istek ayrıştırma tek yerde (istek_parcala) — sahte ve gerçek
  sunucu aynı yolu koşar; hermetik test gerçeği temsil eder.

## K-052 — Oturum kapısı: çerez okuma/yazma

- **Mandat (kurucu):** "daha giriş aşamasında; her projemde kullanabileceğim
  ileri seviye bir dil olmalı" — sıradaki sütun gerçek giriş/oturum.
- **Karar:** Dile yalnız IO kapısı girdi (turnusol, RFC-0014): rota
  gövdesinde örtük `çerezler` sözlüğü (Cookie başlığından) ve
  `"oturum" çerezine kimlik yaz` cümlesi (yanıtla Set-Cookie; Path=/;
  HttpOnly). OTURUM MANTIĞININ TAMAMI ZEE'DE: rastgele kimlik üret,
  oturumlar.txt'ye ekle, korumalı rotada dosyadan doğrula
  (projeler/girisli-panel.dil — `işlem oturumu geçerli mi`).
- **Kanıt:** tarayıcıda canlı (çerezsiz /yonet → /giris; yanlış parola
  reddi; girişten sonra korumalı form) + hermetik tam döngü testi
  (sahte çerez reddi dahil). İstek biçimi: "YÖNTEM yol\nçerez a=1; b=2\ngövde".
- **Sınır bilinci (değişmedi):** parola kaynak/dosyada DÜZ metin — hash
  yok (bölüm 13 güvenlik katmanı Faz sonrası); HTTPS yok. Bu panel yerel
  ağ/ders düzeyidir; internete çıkacak sürüm Faz 5 güvenlik dalgasını bekler.
- **bulgu (yumuşama, üçüncü kez):** "kimliği al" → kimliğ. Yapısal
  ayıklamada k→ğ tersinmesi belirsiz (dağı→dağ meşru). Ders kalıcı:
  parametre adını yalın-ünsüzle bitir (anahtar, gövde, kuvvet-yerine-üs
  ikizleşmeden çalışır). Usability kitine eklendi sayılır.

## K-053 — Metin dalgası: gerçek projelerin görünmez temeli

- **Karar:** Altı çekirdek kalıp (harf düzeyi ilk kez): `parçaları`
  (ayraçla bölme; boş ayraç = harflere), `birleşmişi` (Metin listesi +
  ayraç), `X yerine Y değişmişi`, `kırpılmışı`, `harfleri`
  (Liste<Metin>), koşullar `ile başlıyorsa / bitiyorsa`. Tümü Türkçe
  iyelik ritminde; tür bekçileri T022, boş "eski" C004.
- **Kitaplık:** harf erişimi doğunca RFC-0014'ün "bilinçli yok" dediği
  metin yardımcıları geldi: gömülü `metin_araclari` (tersi, ünlü sayımı,
  baş harf) — mantık saf zee.

## K-054 — JSON yazma: `değerin json metni`

- **Karar:** Sözlük/Liste/Metin/sayılar/Mantıksal → JSON metni (anahtar
  sırası korunur — determinizm; Ondalık noktayla serileşir). Dosyaya
  yazmak bedava: `"veri.json" dosyasına sözlüğün json metni yaz`.
  Yeni cümle YOK — turnusol gereği ifade özelliği yetti.

## K-055 — Önekli rota: `"/yazi/" önekli adrese istek geldiğinde`

- **Karar:** Rota bir önekle eşleşebilir; kalan kimlik metin dalgasıyla
  kullanıcı tarafında çıkarılır (`yolun "/yazi/" yerine "" değişmişi`) —
  dile şablon-rota karmaşası girmedi.

## K-056 — Sıralama: `listenin sıralanmışı` — Türk alfabesiyle

- **Karar:** `sıralanmışı` (TamSayı/Ondalık sayısal; Metin TÜRK ALFABESİ
  sırasıyla: a b c ç d e f g ğ h ı i j k l m n o ö p r s ş t u ü v y z —
  TANIMLI, gerçekleme turkce_karsilastir) ve `tersi` (liste ters çevirme).
  Çekirdeğe girdi çünkü kullanıcı katında yazılamazdı (indeks/çıkarma yok) —
  turnusolun "muhtaçlık" koşulu.
- **Not:** kararlı sıralama; eşitler özgün sırada kalır (determinizm).

## K-057 — Tarih farkı: `X ile Y arasındaki günler`

- **Karar:** İşaretli TamSayı: Y − X (X'ten Y'ye). "Doğum günüme kaç gün
  kaldı?" doğal olarak pozitif. İki taraf da Tarih (T029).

## K-058 — Liste üyeliği + CSV yazma

- **Karar:** `sayılarda 5 varsa` — sözlük üyeliğinin yüzeyi listelere
  genişledi (sayı/metin listeleri; tür bekçisi T021). `tablonun csv metni`:
  satır sözlükleri listesi → CSV (başlıklar ilk satırın anahtar sırasından;
  virgül/tırnak/yeni satır RFC 4180 gibi kaçar).

## K-059 — Silme: `sayılardan 5 i sil` / `defterden "elma" yı sil`

- **Karar:** Listeden İLK eşleşen öğe, sözlükten anahtar silinir; **yoksa
  sessizce hiçbir şey olmaz** (TANIMLI — silme idempotenttir; çocuk
  "zaten yoktu" durumunda cezalandırılmaz). Biçim bozuksa S042; tür
  bekçileri T011/T012/T021.
- **Pratik:** girisli-panel'e gerçek silme rotası eklendi — dosya-satırı
  silme SAF ZEE: süz (eşit değilse ekle) + "\n" ile birleştir + dosyaya
  yaz (üzerine). Dil çekirdeği dosya-silme kalıbına muhtaç değil.

## K-060 — Yapı listeleri: kayıt tabloları

- **Karar:** VeriTuru'ya Yapı girdi: `boş liste` + `ekle` yapı öğe türünü
  somutlar (K-045 çıkarımı aynen), gezmede alan erişimi çalışır, farklı
  yapı karışımı T011. `json metni` yapıyı ve yapı listesini nesne olarak
  serileştirir — kayıt tabloları JSON'a tek satırda döner.
- **Not:** Katalogdaki T027 satırı bayattı: Ondalık alan baştan beri
  destekliymiş — belge düzeltildi (para alanları serbest).
- **bulgu (K-011 ailesi, alan çözümü):** alan erişimi araç ekini tanımıyor:
  `kitabın fiyatıyla artır` → T028 ("fiyatıyla" alan sanılıyor). Geçici yol:
  ara ada al. Alan çözücüsüne ek ayıklama genişletmesi aday iş.
- **Test:** koleksiyon_testi (kayıt tablosu + karışım reddi). Ölçüm arşivi
  v0.4.0 satırı: tüm yükler bütçe içinde (en büyük +%12 döngü — izlemede).

## K-061 — Morfoloji: iki katmanlı ek zinciri

- **Karar:** kok_adaylari iki geçişli oldu: iyelik + hâl/araç zinciri
  çözülür — `kitabın fiyatıyla artır` (fiyat+ı+yla) çalışır. Belirsizlik
  güvenliği değişmedi: adaylar yine kapsam/alan adlarıyla eşleşmek zorunda,
  çoklu eşleşme A002/T028.
- **Test:** koleksiyon_testi yapı-listesi senaryosu artık doğal biçimiyle
  (K-060'taki bulgu kapandı).

## K-062 — CSV hücreleri Metin: gerçek tablolar isim taşır

- **Karar:** `dosyasından okunan tablo` satırları Sözlük<Metin,METİN>
  (yeni VeriTuru::MetinSozluk). "Hücreler TamSayı" v0 kısıtı kalktı;
  sayı gereken sütun `değerin sayısı` ile BİLİNÇLİ çevrilir (örtük
  dönüşüm yasağı ilkesiyle uyum). C015 artık yalnız biçim hataları
  (boş dosya / sütun uyuşmazlığı).
- **Korpus revizyonu:** golden 19 yeni anlamla güncellendi (ham → sayısı →
  artır); çıktı değişmedi. `csv metni` her iki satır türünü yazar.

## K-063 — JSON okuma hoşgörüsü: her değer Metin gelir

- **Karar:** `dosyasından okunan veri` artık sayı/true/false/null değerleri
  REDDETMEZ: hepsi Metin gelir (CSV felsefesi, K-062). Sayı noktası dilin
  virgülüne çevrilir ("1.35" → "1,35" — `ondalığı` doğrudan çalışır);
  true/false → doğru/yanlış; null → boş metin. İç içe nesne/dizi hâlâ C016.

## K-064 — Alan adı, özellik kelimesini gölgeleyebilir

- **bulgu:** Envanter projesi: `ürünün adedi` T014 verdi — "adet" alanı,
  `adedi` liste-özelliğine yenildi.
- **Karar:** Nesne YAPI ise ve özellik kelimesi bir alana çözülüyorsa bu
  alan erişimidir — denetleyici ifadeyi AlanErisim'e yeniden yazar (örtük
  çoğul emsali). Alan adları dilin özellik kelimeleriyle çakışabilir;
  çocuk "adet" alanını korkmadan kullanır.

## K-065 — Para biçimi: `tutarın kuruşlusu`

- **Karar:** Daima iki ondalık hane: 1824,5 → "1824,50"; 5 → "5,00";
  3,456 → "3,46" (yarımlar sıfırdan uzağa — dil kuralı). Ondalık ve
  TamSayı üzerinde; sonuç Metin. Envanter projesi geçti.
- **Hijyen kuralı:** biçimleyici testi projeler/ ve kitaplik/'i de kapsar:
  depodaki her .dil hem idempotent hem ZATEN resmi biçimde olmak zorunda.

## K-066 — Evrensel metin hali: `değerin metni`

- **Karar:** Her değerin resmî metin temsili (yaz ile birebir aynı biçim):
  `sayının metni` → "42", `oranın metni` → "3,5", `bayrağın metni` →
  "doğru". `"" ile sayı` hilesine gerek kalmadı. Tek özel durum: `json
  metni` / `csv metni` iki-kelimeli kalıpları önceliklidir (n==3 önce
  denenir); yapılar K-064 gölgelemesiyle "metni" ALANINI da kullanabilir.
- **Ek:** `dil belge` işlem üstündeki # satırlarını açıklama olarak basar;
  matematik biriminin işlemleri örnek açıklamalar aldı. Playground'a
  "Envanter (kayıtlar)" vitrini eklendi (wasm'da doğrulandı: kuruşlu +
  json çıktısı); öğretmen rehberi 12 oturuma çıktı.

## K-067 — Sayısal genişleme çağrıya (ve sözlüğe) uzandı

- **Karar 1:** Sözlük değerleri Ondalık olabilir (para sözlükleri:
  `fiyatların "çay" değeri 45,50`).
- **Karar 2 (çağrı genişlemesi):** TamSayı argüman Ondalık parametreye,
  Liste<TamSayı> argüman Liste<Ondalık> parametreye uyar.
- **Karar 3 (imza terfisi):** dar imza, geniş argüman görünce KALDIRILIP
  gövde geniş türlerle yeniden denetlenir — sonuç, çağrı SIRASINDAN
  bağımsız en geniş imzadır (determinizm). Özyineleme denetimi sürerken
  terfi yok. Bulgu kaynağı: birim testi TamSayı listesiyle imzayı
  kilitleyip Ondalık kullanıcıyı düşürüyordu (monomorfizm × birim testi
  köşesi) — kökten kapandı.
- **Sınır düzeltmesi (1 Eyl 2026, K-081):** K-067 yalnız saklanan sayısal
  imzayı en geniş tipe ulaştırır; public işlem sözleşmesini çağrı yerlerinden
  bağımsızlaştırmaz. Önceki “çağrı sırasından bağımsız sonuç” cümlesi fazla
  güçlüdür. Açık tür/generic/global kısıt seçimi V1-P0-01'de kapanacaktır.
- **Ek:** `tam kısmı`/`yuvarlanmışı` TamSayı üzerinde kimliktir (terfi
  sonrası gövde güvenliği). Kitaplığa `medyanını hesapla` girdi (saf zee,
  gezme-sayma deseni; dönüş daima Ondalık).

## K-068 — Aralık iki yönde: `5 ten 1 e kadar` geri sayar

- **bulgu:** Geri aralık SESSİZCE boş dönüyordu — sessiz hiçlik,
  determinizm ilkesine aykırı bir tuzak sınıfı.
- **Karar:** `<a> dan <b> e kadar` iki yönde çalışır (adım daima 1;
  a>b ise azalarak). Çocuğun roket geri sayımı doğal yazımıyla çalışır.
- **Not (kitaplık sınırı):** `toplamını hesapla` gövdesi `toplam 0 olsun`
  ile TamSayı'ya bağlı — Ondalık listeyle terfi denetimi T006'ya düşer;
  Ondalık toplam şimdilik kullanıcı tarafında üç satırdır (medyan gibi
  hep-Ondalık yapmak TamSayı kullanıcılarını kırardı). RFC-0014 açık
  sorusuna eklendi sayılır.

## K-069 — Çıkış kodu: `programı 1 ile bitir` (K-024 kapanışı)

- **Karar:** K-024'ün adayı gerçek oldu: `programı <kod> ile bitir` —
  kod TamSayı (T034) ve 0–255 (C020); süreç çıkış kodu olur. `programı
  bitir` = kod 0. CLI otomasyonu/betikleri için kapı: `dil çalıştır`
  artık kabuğa anlamlı kod döndürür. Lib: calistir_io_kodla (calistir_io
  aynen korunur).
- **Proje:** roket.dil — geri sayımın (K-068) beş satırlık vitrini.

## K-070 — Kitaplık olgunlaşması: Ondalık toplam + sozluk_araclari

- **Karar (deneysel-kırıcı, sürüm notlu):** `toplamını hesapla` ve
  `ortalamasını hesapla` daima Ondalık döner — K-068 notundaki köşe
  (TamSayı'ya bağlı gövde × terfi) kökten kapandı; TamSayı listeleri
  çağrı genişlemesiyle (K-067) girer. Deneysel etiket tam bu yüzden
  vardı: kırıcı değişiklik erken ve ucuzken yapıldı.
- **Yeni birim:** `sozluk_araclari` — `en çok geçeni bul`
  (Sözlük<Metin,TamSayı>; eşitlikte İLK eklenen kazanır — determinizm).
  Gömülü birim sayısı 4.
- **Doğrulama:** `artır` karışık tipte genişliyor (Ondalık hedef +
  TamSayı miktar ✓) — toplamın tek gövdeyle iki tipe hizmeti bundan.

## K-071 — Doğrulamalar zenginleşti (K-025 adayları gerçek)

- **Karar:** `X P içermeli` (metin içerme doğrulaması), `... olmamalı`
  (HERHANGİ koşulun olumsuz doğrulaması — olmalı'nın simetriği) ve çıplak
  `boş`/`dolu` atomu (`liste boş olmamalı`, `sepet boş olduğu sürece`).
  Hepsi D001 mekanizmasında; usability onay kapısı K-025 ile aynı.
- **Ölçüm:** v0.6.0 arşiv satırı — v0.4'te izlemeye alınan döngü sapması
  KAYBOLDU (5,7 ms; v0.2 tabanının altında). İzleme kapandı.
- **Sayım düzeltmesi:** anti-örnek 11'dir (A11 nokta-ondalık) — README
  10 diyordu.

## K-072 — Morfoloji-farkındalıklı yeniden adlandırma

- **Karar:** dillsp `textDocument/rename` destekler ve EKLERİ YENİDEN
  GİYDİRİR: sayaç→puan denince sayacı→puanı, sayaçla→puanla,
  sayaçtan→puandan. Çekirdek: ileri morfoloji üreteci `ek_uydur`
  (ünlü uyumu dörtlü/ikili, y/n tamponları, sert ünsüz benzeşmesi ta/te,
  çok-hecede p→b, ç→c, t→d, k→ğ yumuşaması, nk→ng her hecede:
  renk→rengi) + çözümleyici `ek_coz` (yüzey ekten soyut ek kimliği;
  yumuşama/ikizleşme/ünlü düşmesi geri çevrimleriyle).
- **Sınırlar (K-072 anı):** Bu aşamada `fiyatıyla` gibi zincirler rename'de
  dokunulmadan kalıyordu; K-089 `Iyelik + dış ek` modeliyle bu sınırı kapattı.
  Metin sabitleri ve # yorumları DOKUNULMAZ (testli). Tek-heceli yumuşama
  istisnaları ile sözlüksel biçimler profilin kanonik üretim sınırındadır.
- **Testler:** üç senaryo (ek seti, yumuşama+nk, ünlü tamponları) + gerçek
  dillsp'ye karşı Node birlikte-çalışma. VS Code istemcisine
  RenameProvider eklendi (F2 çalışır).

## K-073 — Çerez silme: `"oturum" çerezini sil`

- **Karar:** Çerez API'si tamamlandı: silme, tarayıcıya `Max-Age=0`
  başlığıyla gider (boş değer yazma hilesi yerine doğru HTTP). Girişli
  panelin çıkışı gerçek silmeye geçti.
- **Not:** `<sayı> kez tekrarla` sayacının çok-tokenli ifade aldığı
  doğrulandı (`sayıların adedi kez tekrarla` ✓ — zaten çalışıyormuş).

## K-074 — Gezmede yazma listeye yansır (kopya tuzağı kapandı)

- **bulgu:** `her kutu için / kutunun adedi 99 olsun` SESSİZCE kayboluyordu
  (kopya semantiği) — "değiştirdim ama değişmedi" tuzağı.
- **Karar (TANIMLI):** Gezme kaynağı bir ad olduğunda (dilbilgisi gereği
  hep öyledir), döngü değişkenine yapılan değişiklik her turun sonunda
  listedeki öğeye GERİ YAZILIR. Stok güncelleme gibi yerinde-değiştirme
  akışları doğal yazımıyla çalışır. Sözlük gezmesi anahtar verdiğinden
  etkilenmez.
- **not (kalıp sınırı):** AlanAta değeri tek token — çok-tokenli değer ara
  ada alınır (aday iyileştirme).

## K-075 — Türk para yazımı: `binlikli kuruşlusu`

- **Karar:** `tutarın binlikli kuruşlusu` → "1.234.567,89" — binlik ayraç
  NOKTA, ondalık VİRGÜL (Türk yazım kuralı). kuruşlusu ailesinin üstüne.

## K-076 — Proje bir klasördür: `proje.dil`

- **İhtiyaç (kurucu):** zee yalnız örneklerde değil, kurucunun bütün gerçek
  projelerinde kullanılacak; tek dosya akışı profesyonel ölçeğin temeli olamaz.
- **Karar:** Proje kökünde ayrı biçim öğretmeyen, geçerli zee sözdizimli
  `proje.dil`: `proje "ad" olsun`, `sürüm "X.Y.Z" olsun`,
  `giriş "program.dil" olsun`. Üç alan zorunlu/tek; giriş proje dışına
  çıkamaz. P001–P004 tanıları Türkçe ve katalogludur.
- **Araç:** `dil çalıştır/denetle/dene <klasör>` giriş dosyasını bildirimden
  bulur; doğrudan `.dil` yolu geriye uyumludur. `dil yeni` bildirimi ve
  klasör-temelli komutları hazır verir. zee deposunun kökü de kendi
  `proje.dil`ini taşır: dil, kendisini proje olarak tanır.
- **Yan bulgu:** `dil çalıştır --güvenli ...` bayrağı eski argüman hesabında
  programa kaynak yolunu sızdırıyordu; kaynak-sonrası ayrımıyla kapandı.
  Gerçek dosya IO'su da kabuğun çağrıldığı klasöre bağlıydı; artık göreli
  yollar giriş dosyasının klasöründen çözülür. Proje nereden çağrılırsa
  çağrılsın kendi verisini kendi yanında tutar.
- **Kanıt:** 7 proje entegrasyon testi; birim kullanan proje uçtan uca
  çalıştır/denetle/dene; güvenli argüman ve iskelet üretimi regression'da.
- **Sonraki katman:** yerel bağımlılık çözümü + deterministik kilit dosyası;
  bunun üstüne registry/provenance gelir. Kök sırayı atlamaz.

## K-077 — Proje çapında güvenli biçimleme

- **Karar:** `dil biçimle <proje-klasörü>` bütün `.dil` kaynaklarını
  deterministik yol sırasında toplar. Gizli klasör, `target`/`hedef` ve
  sembolik bağ izlenmez.
- **Bütünlük sözü:** Önce her kaynak bellekte biçimlenir; bir tanesi bile
  hatalıysa HİÇBİR dosyaya yazılmaz. Böylece büyük projede yarım kalmış
  biçimleme durumu doğmaz.
- **Kanıt:** alt klasörde birim + giriş + bildirim birlikte biçimlenir;
  üç dosyanın resmî çıktısı entegrasyon testinde sabittir.

## K-078 — Yerel paket, kaynak kökeni ve deterministik kilit

- **İhtiyaç:** Kurucu zee'yi bütün gerçek projelerinde kullanacak. Kod paylaşımı
  kopyala-yapıştır ya da kabuğun çalışma klasörüne bağlı dosya araması olamaz;
  aynı kaynak grafiği her makinede aynı anlama gelmeli.
- **Bildirim:** `yerel_bağımlılıklar "../hesap" listesi olsun`. Yalnız yol
  bildirilir; paket adı ve sürümü bağımlı projenin `proje.dil` dosyasından gelir.
  Böylece iki gerçek kaynağın zamanla ayrışması engellenir.
- **Dil yüzeyi:** `hesap paketini kullan`. `birimini` aynı kaynak klasörünü,
  `paketini` yalnız proje sahibinin doğrudan bağımlılığını anlatır. Geçişli
  paket grafikte bulunur ama açıkça bildirilmeden API sayılmaz (A011).
- **Köken:** Yükleyici artık yalnız metin döndürmez; yüklenen kaynağın kararlı
  kimliğini de taşır. Paket içindeki `yardimci birimini kullan`, uygulamanın
  değil paketin kendi klasöründen çözülür. Eski gömülü/sahte yükleyici API'si
  geriye uyumluluk için korunur.
- **Kilit:** `dil kilitle` bütün geçişli grafiği ada göre sıralı yazar: sürüm,
  ana projeye göre göreli yol, doğrudan kenarlar ve bütün gerçek `.dil`
  kaynaklarının SHA-256 özeti. Mutlak makine yolu yoktur. Eksik/bayat kilit
  P008 ile durur; sessiz güncelleme yapılmaz.
- **Güvenlik/bütünlük:** Bağımlılık döngüsü, aynı adlı ayrı kök, geçersiz paket
  adı, proje dışına çıkan giriş/birim sembolik bağı ve gizli/hedef klasör
  geçişi reddedilir. Kilit doğrulanan bellek görüntüsü derlenir; TOCTOU için
  kaynak ikinci kez okunmaz.
- **Araçlar:** `dil yeni` boş bağımlılık listesi ve ilk kilidi üretir. CLI ile
  dillsp aynı proje grafiğini kullanır. P005–P009 ve A011 katalogludur.
- **Kanıt:** geçişli paket + paket içi birim uçtan uca çalışır; paketin üst
  düzey cümlesi kapsüllenir; içerik değişince kilit bayatlar; yeniden kilit
  deterministiktir; geçişli pakete doğrudan erişim ve bildirim döngüsü
  regression testlerinde reddedilir.

## K-079 — Paketi elle değil, doğrulayarak ekle: `dil ekle`

- **Sorun:** K-078 güvenli bir çalışma grafiği kurdu ama kullanıcı listeyi
  elle düzenlemek, sonra ayrıca kilitlemek zorundaydı. Yazım hatası, yinelenen
  yol ve yarım işlem profesyonel araç sözleşmesine aykırıydı.
- **Karar:** `dil ekle <yerel-yol> [proje]`. Paket yolu çağıran kabuğa göre
  çözülür; bildirimde proje köküne göre göreli, `/` ayraçlı saklanır.
- **Doğrulama-önce:** Yeni manifest yalnız bellekte üretilir; bütün geçişli
  grafik döngü, ad, giriş ve kaynak sınırlarıyla çözülmeden tek bayt yazılmaz.
- **Koruma:** Var olan yorumlar ve alanlar kalır; bağımlılık yolları sıralanır
  ve tekilleştirilir. Aynı kanonik paket farklı yol yazımıyla verilirse ikinci
  kayıt açılmaz. Projenin kendisini eklemek açık P007'dir.
- **Bütünlük:** Başarıda manifest ve kilit güncellenir. Kilit yazımı başarısız
  olursa eski manifest ve kilit geri yüklenir; başarısız aday çözümde ikisi de
  byte-byte aynı kalır.
- **Kanıt:** CLI entegrasyonu yorum koruma, çalışır paket, idempotent tekrar,
  öz-bağımlılık reddi ve hata sonrası manifest/kilit değişmezliğini sınar.

## K-080 — Paket grafiği görünür; kullanılan paket sessizce çıkarılmaz

- **Görünürlük:** `dil paketler [proje]` çözülmüş grafiği doğrudan/geçişli
  ayrımı, sürüm, taşınabilir yol ve SHA-256 kilit özetiyle listeler.
- **Kaldırma:** `dil çıkar <paket> [proje]` yalnız doğrudan bağımlılığı hedefler.
  Ana projenin herhangi bir `.dil` kaynağında `X paketini kullan` kalmışsa
  açık P010 verir; kullanıcı önce kullanımı ve bağlı çağrıları kaldırır.
- **Neden güvenli varsayılan:** Kullanılan paketi bildirimin altından çekip
  sonraki derlemeyi bozmak yerine hata paketin ilk kullanım yerini gösterir.
  Başarısız işlem bildirim ve kilidi byte-byte korur.
- **Bütünlük:** Başarıda aday grafik yazmadan önce doğrulanır; bildirim/kilit
  K-079'un iki dosyalı geri alma yolu ile güncellenir. Doğrudan kenarın
  kaldırılması, başka paketin ihtiyaç duyduğu geçişli düğümü silmez.
- **Kanıt:** Entegrasyon testi doğrudan/geçişli listelemeyi, P010 konumunu,
  başarısız işlem değişmezliğini ve kullanım kaldırıldıktan sonraki başarılı
  çıkarma/kilit yenilemeyi sınar.

## K-081 — Spec bugünün dili; RFC değişikliğin yetkisidir

- **Sorun:** Kaynak denetiminde RFC-0006'nın eski tanım/özyineleme kısıtını,
  RFC-0011'in ise hedef deadline iptalini bugünkü sıralı/geç-ölçümlü runtime'la
  aynı kipte anlattığı doğrulandı. İki belge çatışınca “niyeti tahmin et” bir
  dil için kabul edilemez.
- **Karar:** ADR-010 belge rollerini bağladı. Manifesto anayasa; kabul ADR'si
  mimari sınır; spec geçerli dilin kesin sözleşmesi; RFC değişiklik
  gerekçesi/yetkisi; test yürütülebilir kanıt; gerçekleme bunlara uyar.
  Çelişki sürüm engelidir, sessizce bir taraf seçilmez.
- **v1 disiplini:** `docs/v1-surum-kapilari.md` P0/P1 bulgularını kaynak
  kanıtıyla dondurur. Paket/modül eksikliği K-076–K-080 ile kapalıdır; işlem
  imzası, action/session, atomik durum, deadline, morfoloji, typed hata ve
  registry kapıları açıktır.
- **Web yönü:** RFC-0015 route'u adaptör, tekrar kullanılabilir iş kuralını
  eylem olarak ayırır. Production sözü verilene dek çalışan TCP/çerez yüzeyi
  deneysel ve açık opt-in olmak zorundadır.

## K-082 — Production sözü yoksa gerçek soket güvenli varsayılanla kapalıdır

- **Korkuluk:** `sunucu başlat` gerçek TCP'yi sıradan `dil çalıştır` altında
  artık açmaz; C017 açıkça `--deneysel-web` yolunu gösterir. Opt-in verilirse
  de stderr'de bunun yalnız localhost eğitim/prototipi olduğu yazılır.
- **Örnek güvenliği:** mini-site, panel-not-defteri ve girisli-panel açıkça
  deneysel demo olarak adlandırıldı. Giriş, kaydet, sil ve çıkış mutasyonları
  POST kontrolü taşır; silme bağlantısı GET yerine POST formudur.
- **Sınır:** Bu production web'i tamamlamaz. Method-aware route, action,
  CSPRNG session, CSRF, atomik durum ve transaction V1-P0-02..04'te açıktır.
- **Kanıt:** CLI entegrasyonu opt-in olmadan C017 ve değişken argümana
  sızmayan bayrağı; web entegrasyonu GET silmenin durumu koruduğunu, POST'un
  sildiğini sınar. Toplam 262 test.

## K-083 — Başlangıçta çıkarım, kalıcı API'de açık işlem imzası

- **Yüzey:** Eski `sayıyı al` çocuk/başlangıç akışında değişmez.
  `sayıyı Ondalık olarak al`, `sayıları Ondalık listesi olarak al` public ve
  paket sözleşmesine aşamalı geçiştir. Yapı adı ve kontrollü
  liste/sözlük/Seçenek/Sonuç tür yazımları geçerlidir.
- **Semantik:** Bir işlemde bütün parametreler açık ya da bütünü çıkarımlıdır
  (T037); bilinmeyen yazım T038. Açık gövde hiç çağrılmasa bile tanım
  aşamasında denetlenir; dönüş gövdeden çıkarılıp imzaya bağlanır ve sonraki
  çağrı bu imzayı terfi ettiremez.
- **Tür bütünlüğü:** Açık Ondalık parametreye TamSayı kayıpsız genişleyebilir;
  yalnız checker etiketi değil gerçek runtime değeri de Ondalığa çevrilir.
  Liste/sözlük/Seçenek/Sonuç kapsayıcılarında aynı kural özyinelemelidir.
- **Sınır:** V1-P0-01 bütünüyle kapanmadı. Paket/public işlemlerde zorunluluk,
  açık ABI uyumluluğu ve generic model sıradaki karardır. K-083 bu kararın
  güvenilir çekirdeğini kırmadan ekler.
- **Kanıt:** golden 33; çağrılmayan hatalı gövde; kısmi/bilinmeyen imza;
  yapı/listeler; dar→geniş ve geniş→dar çağrı sırası; runtime tür eşitliği.
  Toplam 270 test ve 122 kataloglu Türkçe tanı.

## K-084 — Kalıcı dosya tek commit, yazarlar tek sıra

- **Karar:** Mevcut `dosyasına ... yaz/ekle` yüzeyi değişmez; resmî gerçek
  runtime tek-dosya güncellemesini RFC-0016/spec-08 sözleşmesiyle atomik yapar.
- **Commit modeli:** Aynı klasörde işletim sistemi süreç kilidi; aynı klasörde
  geçici dosyaya tam yazma + disk eşzamanlama; Unix atomik rename / Windows
  replace+write-through. Okuyucu eski ya da yeni bütünü görür, arasını görmez.
- **Yarış:** `ekle` kilit altında oku-değiştir-replace'tir; iki thread ve iki
  bağımsız zee süreci 80 satırın tamamını korur. Kilit dosyası silinmez; ani
  süreç sonu tanıtıcıyı kapattığında işletim sistemi kilidi bırakır.
- **Hata sınırı:** Replace öncesi hata eski hedefi korur ve geçiciyi temizler.
  Kilit/durability desteği olmayan platform güvenli olmayan fallback yerine
  görünür hata verir. Çok-dosyalı iş transaction'ı RFC-0015'te kalır.
- **Araç zinciri:** `dil biçimle`, paket bildirimi geri-yüklemesi ve
  `proje.kilit` de aynı atomik tek-dosya çekirdeğine taşındı.
- **Kanıt:** 5 kalıcılık birim testi (kısmi okuma karşı-örneği dahil) + iki
  bağımsız CLI süreci regresyonu; toplam 276 test. V1-P0-04 kapandı.

## K-085 — `içinde` geç-kalma raporu değil, sahipli işbirlikli iptaldir

- **Karar:** `N saniye içinde` giriş anı + süreyle mutlak son tarih kurar.
  Runtime bunu blok, cümle, döngü ve kullanıcı işlemi sınırlarına yayar.
- **İptal:** Süre dolunca kalan gövde çalışmaz; blokta doğan adlar düşer ve
  yalnız o deadline'ın `yetişmezse` kolu çalışır. Kol sonrası dış akış sürer.
  Ç001 kullanıcıya sızmayan, benzersiz sahip kimlikli iç nöbetçidir.
- **Bekleme:** `bekle` kalan süreden uzun uyumaz. HTTP DNS sonrası bağlantı,
  yazma ve okuma aşamaları aynı kalan bütçeyi kullanır; geç yanıt değere ya da
  çıktıya çevrilmez.
- **İç içelik:** En erken mutlak tarih kazanır. İç tarih dolarsa iç kol ve dış
  devam; dış tarih dolarsa iptal iç kol tarafından yutulmadan dış kola çıkar.
- **Sınır:** Model işbirliklidir, önleyici değildir. Tek kesintisiz ifade veya
  iptal edilemeyen platform syscall'ı bir sonraki kontrol noktasına taşabilir;
  sonra yeni yan etki başlamaz. Önceden tamamlanan etki rollback edilmez.
- **Kanıt:** geç ağ yanıtı, kırpılan 10→5 saniye bekleme, iptal sonrası yasak
  çıktı, iki yönlü iç/dış sahiplik ve playground sanal saat testleri. 123
  katalog kodu, 279 test; V1-P0-05 kapandı. Gerçek paralel scheduler
  V1-P1-03'te açık.

## K-086 — Public işlem imzası kaynakta tam ve çağrıdan bağımsızdır

- **Progressive disclosure:** Ana programdaki başlangıç işlemi `sayıyı al`
  çıkarımını korur. Birim ya da paket üzerinden dışa çıkan işlem bütün
  parametrelerini `<ad> <Tür> olarak al`, dönüşünü `<Tür> döndürür` veya
  `değer döndürmez` biçiminde yazmak zorundadır (T039).
- **Gövde kanıtı:** Bilinmeyen dönüş T040, bildirim/gövde uyuşmazlığı T041,
  değer bildiren ama olağan bir yoldan sona düşebilen gövde T042'dir. Açık
  işlem çağrılmasa bile denetlenir.
- **Model:** v1 public API bilinçli monomorfik **kaynak ABI**'sidir; ikili
  ABI/FFI sözü değildir. TamSayı→Ondalık genişlemesi çağrı uyarlamasıdır,
  imzayı değiştirmez. Generic yüzey v2+ işidir.
- **Uyumluluk:** Ad/parametre sırası-sayısı-türü/dönüş türü ve public yapı
  alanı değişikliği ana sürüm; aynı imzalı düzeltme yama, yeni işlem/yapı küçük
  sürümdür. Kilidin içerik özeti tekrar üretilebilirliği ayrıca korur.
- **Geçiş:** Dört gömülü standart birim ve golden hesap birimi tam imzaya
  taşındı. Liste genişlemesi, özyineleme, iki çağrı sırası, eksik birim ve
  gerçek yerel paket olumsuzu ve geçişli işlemin örtük yeniden açılmaması
  testlidir. 127 katalog kodu, 289 test;
  V1-P0-01 kapandı.

## K-087 — Rota adaptördür; uygulama kuralı açık imzalı eylemdir

- **Ayrım:** `eylem <ad>` HTTP bilmeyen uygulama iş kuralıdır; bütün girdi
  türlerini ve dönüşünü açık yazar. Aynı çağrı web, CLI, görev ve test
  bağlamında kullanılabilir. Yanıt/yönlendirme/çerez T044; geri alınamayan
  ekran/girdi/donanım etkisi T048 ile eylem sınırından çıkarılır.
- **Yöntem:** Rota `GET|HEAD|POST|PUT|PATCH|DELETE "<yol>" adresine istek
  geldiğinde` biçimindedir. Tarihsel yöntemsiz yazım yalnız GET sayılır.
  GET/HEAD çağrı grafiğindeki dolaylı yazma dahil T045 ile reddedilir. Rota
  dosya/donanım yazmasını açık eylem yerine doğrudan ya da yazıcı normal işlem
  üzerinden yapamaz (T046).
- **Protokol korkulukları:** aynı yöntem+yol T047; yol/yöntem ayrımı 404/405;
  64 KiB gövde ve toplam 100 alan 413; her istek K-085 üstünde 30 saniye son
  tarih taşır ve aşım 504'tür. PUT/PATCH/DELETE gövdesi de çözülür; gerçek HEAD
  gövde göndermez.
- **Transaction:** Her eylem iç içe savepoint'tir. Olağan/başarılı sonuç
  tamamlar; çalışma hatası veya başarısız Sonuç geri alır. Test IO'su dosya
  tablosunu, gerçek IO dokunulan dosyaların eylem başındaki içeriğini saklar;
  desteği olmayan adaptör C021 ile fail-closed davranır. Geri alma K-084 atomik
  replace kullanır.
- **Sınır:** Bu, yorumlayıcı-hatasında çok-dosyalı geri alma sözüdür; süreç
  çökmesinde bütün dosyaların tek kalıcı commit'i değildir. Kimlik/yetki,
  CSRF, güvenli çerez ve TLS/proxy K-088/spec-12'de tamamlandı; idempotency
  ayrı açık kapıdır.
- **Kanıt:** CLI+web ortak eylem, doğrudan/dolaylı GET olumsuzları, POST→eylem
  zorunluluğu, 404/405/413, çalışma hatasında iki dosya rollback'i ve başarısız
  iç savepoint, geri alınamayan etki ve araya giren yazarı ezmeme olumsuzları.
  Gerçek CLI da eski dosyayı geri yükleyip yarım oluşturulanı kaldırır. 134
  katalog kodu, 304 test;
  V1-P0-02 kapandı.

## K-088 — Güvenlik uygulama disiplinine değil, dil/runtime kapısına aittir

- **Rota önsözü:** POST/PUT/PATCH/DELETE ilk satırda `herkese açık`,
  `oturum gerekli` ya da `"rol" yetkisi gerekli` yazar. Public olmak CSRF'yi
  kapatmaz. Hemen ardındaki `"alan" alanı gerekli` cümleleri gövde çalışmadan
  400 üretir; politikasız/dağınık önsöz T049/T050'dir.
- **Kimlik:** Parola yalnız Argon2id PHC ile doğrulanır. 256 bit session ve
  ayrı CSRF işletim sistemi CSPRNG'sinden gelir; depoda session'ın yalnız
  SHA-256 özeti bulunur. Giriş anonim/eski kaydı silip ikisini de döndürür;
  logout/süre dolumu iptal eder. Rol istemciden değil sunucu kaydından gelir.
- **Tarayıcı:** `csrf belirteci` 10 dakikalık anonim form oturumu açabilir;
  unsafe yöntem `_csrf` olmadan 403'tür. Production çerezi `__Host-`, Secure,
  HttpOnly, SameSite=Lax, Path=/ ve sınırlı Max-Age taşır.
- **TLS sınırı:** Runtime sertifika yönetmez; `--web-proxy https://host`
  kipinde yalnız 127.0.0.1 dinler, Host/X-Forwarded-Proto ve unsafe Origin'i
  birebir doğrular. Güvenlik başlıkları ve başlık/gövde-smuggling limitleri
  adaptörde uygulanır.
- **Kanıt:** CSPRNG/Argon2id, rotation/revoke/expiry/rol, eksik-sahte-geçerli
  CSRF, 400/401/403, çerez nitelikleri, CRLF, çift Host ve yanlış proto/Origin
  olumsuzları. `girisli-panel` elle yazılan token/düz paroladan bu profile taşındı.
  RFC-0017 + spec/12; 321 test ve 138 katalog koduyla V1-P0-03 kapandı.

## K-089 — Morfoloji derleyici ayrıntısı değil, sürümlü kaynak anlamıdır

- **Profil:** Zee v1 ek semantiği `zee-tr-1` adıyla sabitlendi. Soyut ekler,
  bütün yüzey biçimleri, iki katman sınırı, ses geri çevrimleri ve kanonik
  üretim `compiler/src/morfoloji.rs` içinde tek kaynaktır. Çözümleyici ve LSP
  artık ayrı liste taşımaz.
- **İyelik ayrımı:** `fiyatıyla` gibi zincirin içindeki `-ı`, tek kullanımdaki
  belirtme ekiyle aynı yüzeyi paylaşsa da ayrı `Iyelik` kimliğidir. Böylece
  ünlü kökte `elma+sı+ndan → elmasından` doğal ve dönüşümlü üretilebilir.
  v1 yalnız `iyelik + hâl/tamlayan/araç` biçiminde iki katmana izin verir.
- **Değişmez:** Doğrudan eşleşme önce; sonra bütün adaylar. 0=A001, 1=çözüm,
  2+=A002; tahmin/sözlük yok. Düzenli kökler × bütün tek ekler ve bütün iki
  katmanlar `üret → çöz` property korpusudur. İkizleşme/ünlü düşmesi ters
  korpusu ile yapısal belirsizlik korpusu ayrıca sabittir.
- **Araç zinciri:** LSP iki katmanlı rename'i de yeniden giydirir
  (`fiyatıyla→elmasıyla`, `fiyatından→elmasından`). `dil morfoloji [kelime]`
  profil veya adayları, `dil sürüm` etkin profili gösterir.
- **Edition etkisi:** Yeni proje `morfoloji "zee-tr-1" olsun` yazar; eski
  bildirim aynı profile varsayılır, bilinmeyen açık profil P011'dir.
  `proje.kilit` v2 ana/paket profilini taşır. Aday kümesini değiştiren tablo,
  zincir ya da üretim değişikliği `zee-tr-2` ve ana sürüm/edition kararı
  olmadan yapılamaz.
- **Kanıt:** RFC-0018 + spec/13 + profil snapshot'ı, property/ambiguity/LSP/
  proje/CLI testleri; 333 test ve 139 katalog koduyla V1-P1-02 kapandı.

## K-012 — Liste sabiti: `3, 7, 1, 9 listesi`

- **Karar:** Virgülle ayrılmış değerler + `listesi`. Boş: `boş liste`.
- **Gerekçe:** Köşeli parantezsiz; sesli okunabilir. Virgül kabul edilen
  minimum noktalamadan.
- **Programlar:** 08, 09, 12, 14, 15.

## K-013 — Çoğuldan tekile gezinme

- **Karar:** `her sayı için` — gezilecek koleksiyon, döngü değişkeninin çoğulu
  olan `sayılar` olarak çözülür. Ad uymuyorsa açık biçim: `tablodaki her satır için`,
  `yaşlardaki her ad için`.
- **Gerekçe:** Türkçenin çoğul ekinden gelen doğal bir imkân; master plan
  bölüm 6 örtük biçimi kullanıyor.
- **AÇIK:** Kapsamda birden çok çoğul aday varsa çözüm kuralı ne? Muhtemelen
  derleyici hatası ("hangisini kastettiğin belirsiz") → determinizm korunur.
- **Programlar:** 08, 09, 10, 12, 17, 19, 28.

## K-014 — Ayrılmış kelime çakışmaları (bulgu)

- **bulgu 1:** `not` — hem yaygın tanımlayıcı (09, 19) hem olası mantıksal
  değilleme kelimesi. Karar: değilleme için `değil` kullanılır, `not` serbest kalır.
- **bulgu 2:** `al` — parametre bildirimi (`sayıları al`) ile işlem adlarında
  geçen `al` ("karesini al") çakışır. 30'da işlem adı bu yüzden
  "karesini hesapla" seçildi. Parametre bildirimine ayrı kelime
  (`sayıları alır`? `girdi: sayılar`?) düşünülebilir → RFC-0006.
- **bulgu 3:** `sonuç` — hem `sonucu döndür` kalıbı hem `Sonuç<T,Hata>` tür adı
  hem 16'daki değişken adı. Büyük/küçük harf ayrımı (tür `Sonuç`, değer `sonuç`)
  yeterli mi? Case-sensitivity kararına bağlı (master plan bölüm 36).
- **Durum:** AÇIK — ayrılmış kelime listesi RFC-0002'de sabitlenecek.

## K-015 — Sözlük/alan erişimi: `X in Y değeri`

- **Karar:** Okuma: `yaşların "Ayşe" değeri`. Yazma: `yaşların "Ayşe" değeri 10 olsun`.
  Üyelik: `yaşlarda "Ayşe" varsa`. CSV satırı ve JSON alanı aynı kalıbı kullanır.
- **bulgu:** İç içe erişim uzuyor: `kişinin adres değerinin şehir değeri`.
  Yapılarda (22) iyelik eki daha kısa: `ayşenin adı`. JSON'u yapıya bağlayınca
  (typed parse) sorun küçülür → stdlib tasarımına not.
- **Programlar:** 10, 19, 20.

## K-016 — İşlem çağrısı sözdizimi (AÇIK — en kritik açık karar)

- **Sorun:** İşlem adları eylem cümlesi ("ortalamayı hesapla"). Değer döndüren
  çağrıyı ifade konumunda yazmak gerekiyor.
- **Korpustaki geçici biçim:** `ortalama notlar için ortalamayı hesapla olsun`
  (argüman `için` ile), çok argüman: `"Ayşe" ve 10 ile selamla`.
- **Sorunlar:** `için` döngüdeki `her ... için` ile, `ile` K-004/K-008 ile
  çakışıyor; okunuş tartışmalı.
- **Alternatifler (RFC-0006'da karşılaştırılacak):**
  1. Parantezli izin: `ortalama (notlar için ortalamayı hesapla) olsun`
  2. Sonuç-bağlama biçimi: `notlar için ortalamayı hesapla, sonucu ortalama olsun`
  3. İsimlendirilmiş argümanlar: `ortalamayı hesapla: sayılar notlar olsun ...`
- **Programlar:** 12, 13, 14, 15, 30.
- **Güncelleme (31 Ağu 2026, v0 gerçeklemesi):** Geçici biçim bootstrap parser'da
  gerçeklendi ve golden 12/13/14 çalışıyor. Uygulamada öğrenilenler:
  - **Tarihsel/EMEKLİ:** Çağrı tanıma "satır, tanımlı bir işlem adıyla bitiyor
    mu?" kuralıyla deterministik oluyor; ~~bu yüzden işlem çağrıdan önce
    tanımlanmalı~~ (yalnız ilk bootstrap davranışı).
  - En uzun işlem adı önce eşlenir; tanımlı bir işlem adıyla biten ama ayraçsız
    bölge hata verir (S019) — sessiz yanlış yorum yok.
  - **Tarihsel/EMEKLİ:** ~~İmza yalnız ilk çağrıyla sabitlenir ve özyineleme
    yoktur.~~ Bunlar ilk bootstrap kısıtlarıydı; güncel ayrım aşağıdadır.
- **Tarihsel not (1 Eyl 2026, K-081/K-086):** Yukarıdaki üç madde ilk bootstrap
  anını kaydeder; güncel dil davranışı değildir. Başlık ön-tarama,
  özyineleme/T035/C019 ve K-067 sayısal imza terfisi gerçeklenmiştir. Güncel
  sözleşme spec/02 + spec/04'tedir; public imza modeli K-086/spec-10 ile
  tamamlanmış ve V1-P0-01 kapanmıştır.

## K-017 — Seçenek türü yüzeyi: `var/yok`

- **Karar:** Yokluk sabiti `yok` (`yok döndür`); kontrol `varsa`/`yoksa`;
  içteki değer `bulunanın değeri`.
- **Gerekçe:** Türkçede var/yok ikilisi null kavramından çok daha doğal.
  "boş" kelimesi koleksiyonlara ayrıldı (`boş liste`, `argümanlar boşsa`).
- **Programlar:** 15.

## K-018 — Sonuç türü yüzeyi: `...meyi dene`

- **Karar:** `"veriler.txt" dosyasını okumayı dene` → `Sonuç` döner.
  Kontrol: `başarılıysa`; erişim: `sonucun değeri` / `sonucun hatası`.
- **AÇIK:** `dene`siz düz biçim (17'deki `dosyasının satırları`) hata anında
  ne yapar? Aday: derleyici `Sonuç` beklenmeyen bağlamda `dene` ister
  (Rust'taki `?` disiplinine benzer ama görünür Türkçe kelimeyle).
- **Programlar:** 16, 17.

## K-019 — Hedefli yazma: `X dosyasına ... yaz`

- **Karar:** `yaz` hedef alabilir: hedefsiz → ekran; `"günlük.txt" dosyasına ... yaz`;
  sona ekleme: `... ekle`. Aynı kalıp ileride `panoya yaz`, `günlüğe yaz` gibi genişler.
- **Programlar:** 18.

## K-020 — Yapı alan erişimi: iyelik eki

- **Karar:** `ayşenin adı`, `ayşenin yaşı 10 olsun`. Nokta operatörü yok.
- **AÇIK:** Zincirlenme: `öğrencinin okulunun adı` — kaç seviye doğal kalır?
- **Programlar:** 22, 26.
- **bulgu (31 Ağu, v0 gerçeklemesi):** Alan-atama deseni `-in` ile doğal biten
  adlarla çakışıyor: `tahmin yanıtın sayısı olsun` satırında "tahmin" tamlayan
  ekli sanılabiliyor. v0 çözümü: kuyruk yapılı bir kalıpsa (örn. "yanıtın
  sayısı") normal değer tanımı kazanır; kalıplar alan-atamadan önce denenir.
  Deterministik ama incelikli — RFC-0004/0006 bu öncelik sırasını resmî grammar
  kuralı olarak yazmalı. Ayrıca ünlü düşmesi geri çevrimi morfoloji motoruna
  girdi (şekle→şekil, burnu→burun) — desteklenen ek/çekim listesi artık üç
  mekanizma içeriyor: ek ayıklama, ünsüz yumuşaması geri çevrimi, ünlü düşmesi
  geri çevrimi. Bu tarihsel açık, K-089'da `zee-tr-1` profil/snapshot
  sözleşmesiyle kapandı.

## K-021 — Desen eşleştirme: `X e göre / ... ise`

- **Karar:** `şekle göre` başlığı altında `"kare" ise` kolları, varsayılan `değilse`.
- **AÇIK:** Yapısal desenler (Seçenek açma, yapı parçalama, aralıklar) bu
  yüzeye nasıl biner? → RFC ayrıca gerekecek (master plan bölüm 36).
- **Programlar:** 23.

## K-022 — Olay blokları: `... geldiğinde`

- **Karar:** `"/durum" adresine istek geldiğinde` — `-diğinde` eki olay
  dinleyicisi tanımlar. IoT tarafında da aynı kalıp beklenir
  ("düğmeye basıldığında").
- **Programlar:** 25.

## K-023 — Eşzamanlılık yüzeyi

- **Karar:** `eşzamanlı olarak` bloğu çocuk görevleri başlatır; `hepsini bekle`
  birleştirir; timeout: `5 saniye içinde ... yetişmezse`.
- **bulgu:** Master planın kendi örneğinde (26) `hepsini bekle` sonrası
  `sonucu döndür` neyi döndürdüğü tanımsız — üç değerin birleşimi nasıl
  adlanıyor? → RFC-0011'in ilk sorusu.
- **Programlar:** 26, 27.

## K-024 — Program kontrolü: `programı bitir`

- **Karar:** Erken çıkış `programı bitir`. Çıkış kodu: `programı 1 ile bitir` (aday).
- **Programlar:** 28.

## K-025 — Test doğrulaması: `... olmalı`

- **Karar:** `test "<açıklama>"` bloğu; doğrulama `kare 16 ya eşit olmalı`.
  `olmalı` kalıbı karşılaştırma kalıplarının (K-010) üstüne biner:
  `küçük olmalı`, `içermeli` (aday), `boş olmamalı` (aday).
- **Programlar:** 30.

## K-090 — Deterministik görev scheduler'ı ve sözcüksel sahiplik (1 Eyl)

- **Karar:** `eşzamanlı olarak` görev grubu dış ortamın değer snapshot'ını
  kaydeder; `hepsini bekle` bu grubu tek iş parçacıklı işbirlikli scheduler'da
  çalıştırır. Hazır görevler ve aynı anda uyananlar kaynak sırasıyla ilerler;
  görev yalnız `bekle`, tamamlanma veya hata noktasında el değiştirir.
- **Sahiplik:** Her grup aynı sözcüksel kapsamda tam bir kez birleştirilir.
  Boş join, açık grupla kapsamdan çıkma/döndürme/bitirme ve üst üste grup T051;
  join öncesi sonuç erişimi T033 kalır. Bu kuralla sahipsiz görev üretilemez.
- **Hata/iptal:** İlk yönetilmemiş görev hatası kendi kodunu koruyarak görev
  adıyla yayılır ve bekleyen kardeş future'larını düşürür. Dış deadline Ç001
  sahibini bozmadan bütün görev ağacını iptal eder. Tamamlanan sıradan etkiler
  geri alınmaz; `eylem` transaction'ı savepoint'ler karışmasın diye atomik bir
  scheduler dilimidir.
- **Kanıt:** 2 sn + 1 sn görevler 2 sn sanal zamanda `yavaş başladı → hızlı
  başladı → hızlı bitti → yavaş bitti` izini verir. Kardeş iptalinde bekleme
  sonrası yan etki yoktur; iç görev ağacının beklemesi dış kardeşe yol verir;
  dış deadline yalnız doğru `yetişmezse` koluna ulaşır; T033/T051 olumsuzları
  hermetiktir.
- **Sınır:** Çok çekirdekli/önleyici paralellik, yarış/ilk sonuç, stream ve
  dinamik görev sayısı v1 sözü değildir. Senkron platform çağrısı dönene kadar
  atomik dilimdir; dilin `bekle` cümlesi iç içe işlem zincirinde gerçek
  scheduler noktasıdır.
- **Durum:** geçici kabul; RFC-0011 ve normatif spec/14 ile V1-P1-03 kapandı.

## K-091 — Sonuç'un yapılandırılmış Hata değeri (1 Eyl)

- **Karar:** `Sonuç<T>` hata tarafı düz Metin değil, değişmez `Hata`dır.
  `Hata`; kararlı `kodu`, Türkçe `mesajı`, `Seçenek<Hata>` `nedeni` ve
  sıra korumalı Metin sözlüğü `verisi` alanlarını taşır. Kod
  `[A-Z][A-Z0-9_]*` biçimindedir ve `göre / ise` ile eşlenir.
- **Yüzey:** `"DOSYA_YOK" kodlu "Dosya bulunamadı" hatasını döndür` temel
  biçimdir. Var olan Hata `nedeniyle`, Metin sözlüğü `verisiyle` eklenir;
  ikisi birlikteyse neden önce gelir. Neden `varsa` ile güvenle açılır.
- **Geriye uyum:** Eski `"mesaj" hatasını döndür` `GENEL` kodlu Hata üretir.
  `sonucun hatası`, `hata yaz`, metin birleştirme ve `hatanın metni` yine
  yalnız mesajı gösterir. Böylece eski kaynak ve kullanıcı çıktısı değişmez;
  yapı yalnız açık alan erişimi ya da `hatanın json metni` ile görünür.
- **Yeniden yayma:** Bir Hata `hata hatasını döndür` ile kayıpsız yayılır.
  Zenginleştirme eski değeri değiştirmez; yeni kodlu hata onu neden olarak
  sarar. Değişmez üretim, neden zincirinin döngüsüz kalmasını sağlar.
- **Yerleşikler:** Dosya/sayı/ondalık denemeleri sırasıyla `DOSYA_OKUMA`,
  `SAYI_BICIMI`, `ONDALIK_BICIMI` kodlarını üretir. Bu etiketler public
  eşleme sözleşmesidir; anlam değişimi semver incelemesi ister.
- **Kanıt:** Hata açık imzada taşınır; kod/mesaj/eşleme, neden daraltması,
  veri+deterministik JSON, yeniden yayma, üç yerleşik kod, S044/T052
  olumsuzları ve eski kaynak regresyonları 350 testte yeşildir.
- **Durum:** geçici kabul; RFC-0008 §3 ve normatif spec/15 ile V1-P1-04
  kapandı.

## K-092 — Ondalıkta keyfî hassasiyet ve açık bölüm bağlamı (1 Eyl)

- **Karar:** Kullanıcıya çocuk ve profesyonel için ayrı sayı türleri
  açılmayacak. `Ondalık`, imzalı keyfî uzunlukta katsayı + onluk ölçek taşıyan
  tek exact onluk türdür. İlk bootstrap'ın dokuz kesir hanesi ile i64/i128
  katsayı sınırı dil semantiği değildi; kaldırıldı.
- **Exact sınır:** Toplama, çıkarma, çarpma ve sade paydası yalnız 2/5 asal
  çarpanlı bölme kayıpsızdır. İkilik kayan nokta çekirdeğe girmez. TamSayı i64
  kalır ve Ondalığa kayıpsız genişler; Ondalıktan TamSayıya daralma görünürdür.
- **Sonsuz bölüm:** Sonlu olmayan açılım tam 34 anlamlı haneye, yarımlar
  sıfırdan uzağa yuvarlanır. Bağlam platformdan bağımsızdır ve sessiz küresel
  ayarla değişmez. `1/3` için ilk sıfırlar sayılmaz; `10/3` tam kısımdaki
  haneyi sayar. İleride özel bağlam gerekirse görünür API + ayrı RFC ister.
- **Gerekçe:** Dokuz hane para örneklerine yetse de genel amaçlı dil sözü için
  yapaydı; büyük ERP tutarı, uzun kur zinciri ve küçük bilimsel ölçüm aynı
  anda duvara çarpıyordu. Sınırsız exact bölme matematiksel olarak mümkün
  değildir; 34 hane bu tek zorunlu yuvarlama noktasını geniş ve denetlenebilir
  kılar. Çocuk yine yalnız virgüllü sayıyı öğrenir, profesyonel aynı türü terk
  etmek zorunda kalmaz.
- **Göç:** S032 üretimden kaldırıldı ve kod kataloğunda başka anlamda
  kullanılamayacak tarihsel kayıt olarak ayrıldı. `3 ,14` S033 ve `3.14` S001
  yönlendirmesi değişmedi.
- **Kanıt:** Keyfî sabit/katsayı, çok küçük değer, exact `1/8`, 34 haneli
  `10/3`, negatif uzun metin dönüşümü, karşılaştırma, JSON, para ve i64
  daraltma taşması; toplam 356 test. RFC-0013 revizyonu ve normatif spec/16
  ile V1-P1-01 kapandı.
- **Durum:** geçici kabul; usability onayı RFC'nin tam kabul kapısıdır.

## K-093 — Değer semantiği ve gezme imleci (1 Eyl)

- **Karar:** zee'nin bütün kullanıcı değerleri derin değer semantiğindedir;
  atama, argüman, dönüş ve koleksiyona ekleme paylaşılan değiştirilebilir
  nesne kimliği oluşturmaz. Açık referans/kimlik türü v1 sözü değildir.
- **Gezme modeli:** Liste `her X için` gezmesi değer-sonuç imlecidir. Her tur
  giriş snapshot'ındaki öğeyi kopyalar; gövde sonunda `X`in son değerini canlı
  listenin aynı sırasına geri yazar. Alan yazma ve aynı türde yeniden bağlama
  aynı kalıcı sonucu verir. `döndür` akışı yayılmadan önce o turun geri yazması
  tamamlanır.
- **Kaynak sabitliği:** Gezilen liste/sözlüğü yeniden bağlamak, eklemek,
  silmek, sözlüğüne yazmak veya aynı kaynağı iç içe gezmek T053'tür. Denetim
  morfolojik hedef yüzeyinde A002'den önce çalışır; `sayılara` doğrudan doğru
  tanıyı alır. Değişiklikler ayrı listede toplanıp gezme sonrasında uygulanır.
- **Sözlük:** Giriş anındaki anahtarları ekleme sırasıyla snapshot alır;
  döngü adı Metin kopyasıdır ve geri yazılmaz. Kaynak sabitliği listeyle aynıdır.
- **Gerekçe:** Yalnız alan yazmayı yansıtmak `sayı 0 olsun` değişikliğini
  sessizce kaybettirir; gerçek paylaşılan referans ise sahiplik/alias/yarış
  yükünü başlangıç modeline taşır. Değer-sonuç + T053, “öğe geri gider, kap
  gezerken sabit kalır” diye tek cümlede öğretilebilir ve deterministiktir.
- **Kanıt:** Alan yazma, yeniden bağlama, derin kopya/bağımsız alias, başka
  kopyayı gezme içinde güvenle büyütme, beş T053 olumsuzu ve 1–24 uzunluk
  property korpusu conformance testidir. RFC-0019 ve normatif spec/17 yürürlükte.
- **Dürüst kapı:** Makine sözleşmesi tamamlandı; insan zihinsel modeli
  uydurulmadı. `docs/usability-kiti.md` G1/G2/G3 kartları ve önceden
  taahhütlü eşikleri taşır. Gerçek 10 öğrenci + 5 profesyonel formu gelene
  kadar V1-P1-05 AÇIK kalır.
- **Durum:** geçici kabul; usability onayı bekleniyor.

## K-094 — Tekrar üretilebilir ve imzalı paket yayını (1 Eyl)

- **Karar:** `dil paketle`, aynı kaynak+manifest+`SOURCE_DATE_EPOCH` için
  platform metadata'sından arındırılmış, sıralı ve byte-byte aynı `.zep`, SPDX
  3.0.1 SBOM, SLSA provenance ve üçünü özetleriyle bağlayan imzalı yayın
  zarfı üretir. İmza Ed25519 ve alan ayrımlı `zee-yayin-v1` mesajıdır.
- **Anahtar sınırı:** `dil anahtar üret` var olan dosyayı ezmez; Unix'te 0600
  izin ister. Yeni proje iskeleti `*.zee-anahtar` dosyasını Git dışında tutar.
  Yayın öz-imzası registry güveni değildir; güven kökü K-095'in işidir.
- **Fail-closed:** Paket yolu, sıra/fazladan byte, sembolik bağ, yerel yol
  bağımlılığı, SBOM/provenance/içerik oynama ve yanlış imza reddedilir.
- **Kanıt:** ADR-006 + RFC-0020 + spec/18 ve olumlu/olumsuz yayın korpusu;
  P012 ile 370 test.

## K-095 — Registry metadata güven zinciri (1 Eyl)

- **Karar:** Ağ dışı sabitlenen root, rol başına Ed25519 eşik ve eski+yeni
  eşiğin ikisini isteyen ardışık root rotasyonu güven temelidir. Çevrimiçi
  doğrulama sırası timestamp→snapshot→targets'tır; her bağ sürüm, boyut ve
  SHA-256 ile kapalı, kanonik JSON zarfına bağlıdır.
- **Durum güveni:** Sürüm+aynı-sürüm-özeti rollback/equivocation engelidir.
  Zincir bütünüyle doğrulanmadan veya daha yeni sonuç uygulandıktan sonra eski
  işlem kalıcı durumu değiştiremez. Süre sonu, mix-and-match, fast-forward
  zehirleme, bozuk yerel durum ve kaynak limitleri fail-closed'dur.
- **Hedef politikası:** Paket sahibinin yayın anahtarı exact dört yayın
  dosyasına bağlanır; yanked sürüm ve etkin kritik duyuru varsayılan reddir.
- **Kanıt ve açık sınır:** RFC-0020 + spec/19; P013/P014 dahil 378 test.
  Limitli taşıma, atomik kalıcı durum, doğrulanmış cache/offline ve exact
  manifest/kilit/CLI entegrasyonu bitmeden V1-P1-07 açık kalır.

## K-096 — K-016 çağrı kararı deneyden önce bağlandı (1 Eyl)

- **Karar verilmedi:** A çalışan geçici yüzeydir; gerçek katılımcı sonucu
  değildir. K-016, ham anonim form ve önden ilan edilmiş eşik olmadan
  kapatılamaz.
- **Deney:** Zee çağrısı gösterilmeden serbest üretim; ardından değer yüklü
  etiketsiz A/B/C kartları. Sıralar `A→B→C`, `B→C→A`, `C→A→B` olarak beşer
  kişiye dağıtılır. 10 çocuk + 5 profesyonel için toplam ve alt grup eşikleri
  ayrı tutulur; isim/e-posta/ses/video depoya alınmaz.
- **Tek yüzey:** V1 değere bağlama, cümle çağrısı, iç içe ifade, dönüş,
  özyineleme, tanım sırası ve çok-tokenli argümanı tek genel grammar ile
  karşılar. B güçlü çıkarsa doğrudan ek sözdizimi olmaz; B-003/RFC-0021
  expression grammar turu açılır. C de grammar+migration kanıtı olmadan
  seçilemez.
- **Makine hazırlığı:** Karar paketi, uygulama kiti, anonim katılımcı/özet
  şablonları hazırdır. Parser'daki “tanım önce” tarihsel yorumu, gerçek
  başlık ön-taraması ve karşılıklı özyineleme davranışına düzeltildi.
- **Durum:** B-001 KISMEN; V1-P0-07 KARAR. İnsan kanıtı beklenirken dil
  yüzeyi ve 378 test tabanı değişmedi.

## K-097 — İfade grameri katmanları ve tam tüketim (1 Eyl)

- **Karar:** İfadeler en güçlüden en zayıfa primary → erişim/postfix → çağrı
  → aritmetik → birleştirme → karşılaştırma → boolean katmanlarıyla büyür.
  Elle yazılmış yüklem-sonlu recursive descent korunur; bugünkü Türkçe
  tam-bölge kalıpları için Pratt zorunlu değildir.
- **Tam tüketim:** Bir katman bütün bölgeyi tek AST olarak tüketir veya
  başarısız olur; önek eşleşmesiyle artan tokenı başka anlama bırakmaz. `ile`
  önce tam çağrı/aritmetik kalıbına, aksi halde birleştirmeye aittir. Çağrı
  adlarında en uzun görünür ad kazanır. İşlem-adının yalnız kuyruk eşleşmesi
  daha güçlü primary/postfix ifadesini gölgeleyemez; bütün bölge işlem adıyla
  birebir aynıysa geriye uyumlu sıfır-argüman çağrısı korunur. Bu ayrım,
  görünür `sayısı` işleminin `metnin sayısı` ifadesini yanlış S019'a çeviren
  yanlış tanıyı geçerli çağrıları bozmadan kapatır.
- **Belirsizlik:** `ve`/`veya` aynı koşulda karışırsa öncelik uydurulmaz
  (S030). Çağrı sonrası genel postfix ve genel aritmetik-karşılaştırma
  bileşimleri bugün ara ad ister; sessiz AST yerine S015 verir. K-016/C sonucu
  gelmeden parantez varsayılmaz.
- **Büyüme kapısı:** Yeni ifade yüzeyi katmanını, bölge sınırını, `ile/ve/veya`
  ve morfoloji çakışmasını, AST/lowering sonucunu, formatter etkisini ve
  olumlu/olumsuz testlerini aynı RFC/spec değişikliğinde göstermek zorundadır.
- **Kanıt:** RFC-0021 + spec/20 + ADR-002 revizyonu; çağrı/postfix→aritmetik,
  karşılaştırma→boolean, postfix/işlem-adı kuyruğu, tam sıfır-argüman, en uzun
  çağrı, S030 ve S015 sınırlarını kapsayan sekiz bağımsız test. Toplam 386 test; V1-P0-08 ve
  B-003 kapandı. Dosya/fonksiyon parçalama davranış-korumalı B-005 işidir.

## K-098 — Core AST intrinsic/yetkinlik sınırı (1 Eyl)

- **Karar:** HTTP, sensör, CSRF ve parola artık core AST'de alan başına ifade
  varyantı değildir. Mevcut Türkçe yüzeyler ad alanlı kararlı kimlik ve sıralı
  argüman taşıyan tek `Intrinsic` düğümüne indirilir.
- **Tek kayıt:** Argüman/dönüş türü, gereken ağ/donanım/web oturumu/kriptografi
  yetkinliği ve statik etki `compiler/src/intrinsic.rs` kaydında birleşir.
  Checker, etki çözümleyici ve runtime aynı kimliği kullanır; bilinmeyen
  kimlik sessizce çalışmaz.
- **Genellik:** `kapı kapalıysa`, ayrı bir sensör varyantı ya da ikinci
  intrinsic yerine genel `Değil` düğümüdür. Yeni adaptörün AST şemasını
  büyütmesi gerekmez; yine de yeni kullanıcı yüzeyi RFC/spec ve K-097 ifade
  kapısından geçmek zorundadır.
- **Sınır:** Bu kayıtta yetkinlik ihtiyacı sınıflandırıyor, izin vermiyordu.
  Proje/paket izin politikası B-023/K-127; parser/checker/runtime fiziksel
  handler ayrımı B-005; checker faz ayrımı B-006/K-100 ile sonradan tamamlandı.
- **Kanıt:** ADR-011 ve intrinsic/yetkinlik uygulama rehberi; kayıt tekilliği,
  dört lowering ve iki tür olumsuzunu kapsayan yedi bağımsız test. Mevcut
  HTTP/sensör/web/parola davranış korpusu korunarak toplam 393 test yeşil;
  B-004 ve V1-P0-09 kapandı.

## K-099 — Derleyici fiziksel faz ve handler sınırları (1 Eyl)

- **Karar:** Parser cümle/ifade; checker cümle/ifade/çağrı; runtime
  cümle/ifade handler modüllerine ayrılır. Kök dosya token/bağlam/değer/IO ve
  faz orkestrasyonunu taşır; alt handler'lar yalnız `pub(super)` görünürdür.
- **Ölçü:** Parser kökü 2709→1160, checker 3067→963, runtime 3181→1965
  satıra indi. Taşınan kodun sırası ve içeriği korunarak public API ve zee
  kaynak semantiği değiştirilmedi.
- **Büyüme kapısı:** Kaynak-mimari testi büyük handler adlarının köke geri
  dönmesini ve kök/handler dosyalarının ilanlı satır bütçesini sessizce
  aşmasını engeller. Bütçe dolunca sayı yükseltmek yerine yeni sorumluluk
  modülü ya da ortak handler çıkarılır; gerekçeli değişiklik ADR-012 ve faz
  rehberini aynı committe günceller. Hata kataloğu bekçisi de sabit kök liste
  yerine bütün `src` alt modüllerini özyinelemeli ve sıralı tarar.
- **Kanıt:** ADR-012, ADR-002/003 revizyonları ve derleyici faz rehberi; üç
  mimari sınır testi. Mevcut 393 davranış testi korunup toplam 396 test yeşil;
  B-005 ve V1-P0-10 kapandı. Checker'ın semantik sahipliği B-006/K-100'dür.

## K-100 — Checker semantik katmanları ve tek sahiplik (1 Eyl)

- **Karar:** Checker kökü semantik kural deposu değildir; yalnız denetim
  sırasını orkestre eder ve korunması gereken public Rust API'sini yeniden
  dışa aktarır. Türler, bağlam, sembol, akış, çağrı, public sözleşme,
  etki/yetkinlik ve dönüş/control-flow ayrı sahip modüllerdedir.
- **Geçiş sırası:** Etki/yetkinlik denetimi → tür yazımları → açık işlem
  sözleşmeleri → cümle/ifade ile sembol/akış/çağrı → dönüş kanıtı. Böylece
  fail-closed etki geçişi tür hatalarından bağımsız, dönüş birleşimi çağrı
  çıkarımından ayrı kalır.
- **Uyumluluk:** `cozumleyici.rs` 963→143 satıra indi. Eski `eylem.rs` aynı
  davranış ve tanılarla checker'ın `etki` katmanına taşındı. Public `Tur`,
  `VeriTuru`, `SozlukDegerTuru` ve `ad_cozumle` yüzeyi korunur; zee kaynak
  dili, tanı sözleşmesi ve normatif spec değişmedi.
- **Kanıt:** ADR-013, checker katman rehberi ve kök bütçesi/tek sahiplik/public
  API'yi koruyan toplam beş mimari test. İki yeni testle toplam 398 test yeşil;
  B-006 ve V1-P0-11 kapandı. Semantic ID omurgası B-010/K-101 ile sonradan
  tamamlandı.

## K-101 — Semantic identity ile depolama konumunu ayır (1 Eyl)

- **Karar:** `YapiId`, `IslemId` ve `SymbolId` derleyici içi tür güvenli
  newtype'lardır. Kaynak adı tanı/okunabilirlik, kimlik semantic bağ,
  koleksiyon konumu yalnız fiziksel depolama görevi taşır.
- **Yapı/işlem:** `Tur::Yapi(usize)` kaldırıldı; kimlik→konum dizini yapı
  erişiminin tek yoludur. Yapı ve işlem katalogları ada göre sıralandığı için
  yapı vektörü, `HashMap` ve çağrı sırası kimliği değiştirmez. İmza ve
  özyineleme kayıtları `IslemId` ile anahtarlanır.
- **Sembol:** Checker ortamı artık ad→(`SymbolId`, tür) tablosudur. Yeniden
  atama ID'yi korur; yeni sözcüksel tanım yeni ID alır. Başarılı checker,
  `Degisken`/`YeniYapi`/`IslemCagrisi` AST düğümünde kaynak adının yanına
  semantik kimliği yazar.
- **Sınır:** Kimlikler derleme birimi içindir; kalıcı paket/ABI ID'si değildir.
  Faz tipleri B-018/K-102 ile tamamlandı; runtime'ın kaynak adından tamamen
  ayrılıp typed HIR tüketmesi B-019 kapsamındadır. Zee kaynak semantiği ve
  normatif spec değişmedi.
- **Kanıt:** ADR-014, semantic kimlik rehberi; yapı depolama sırası ve işlem
  çağrı sırası tersleme, SymbolId bağı ve indeks-gerileme mimari testi. Dört
  yeni testle toplam 402 test yeşil; B-010 ve V1-P0-12 kapandı.

## K-102 — Derleyici veri fazlarını türlerde görünür kıl (1 Eyl)

- **Karar:** Kaynak, token, parsed AST, hoist edilmiş bağlanmamış program ve
  checker'dan geçmiş bağlı program aynı çıplak veri tipi gibi taşınmaz.
  `KaynakMetni`, `TokenAkisi`, `AyristirilmisAst`, `BaglanmamisProgram` ve
  `BaglanmisProgram` gerçek standart hattın ayrı Rust türleridir.
- **Geçiş:** `BaglanmamisProgram` crate dışından kurulamaz;
  `BaglanmisProgram` yalnız başarılı ad/ID çözümü + tür/akış/etki checker
  geçişinden doğar. Standart denetle/çalıştır/dene API'leri fazlı hattı ve
  `calistir_baglanmis[_io]` runtime girişini kullanır.
- **Uyumluluk:** Raw `Program` döndüren/alan v0 Rust API'leri korunur; faz
  bilgisini yalnız checker başarısından sonra silen adaptörlerdir. Zee kaynak
  dili, tanılar, runtime sırası ve normatif spec değişmedi.
- **Dürüst sınır:** Bağlı program hâlâ AST'dir; ayrı Resolution ürünü, typed
  HIR ve zorunlu semantic span B-019/B-020'dir. B-018 bu işleri tamamlanmış
  saymaz.
- **Kanıt:** ADR-015, derleyici faz rehberi, parsed/bound ID farkı, eski API
  eşdeğerliği, standart-hat mimari testi ve yanlış parsed→runtime geçişi için
  compile-fail. Dört yeni testle toplam 406 test yeşil; B-018 ve V1-P0-13
  kapandı.

## K-103 — Checker kanıtını zorunlu typed HIR'a taşı (1 Eyl)

- **Karar:** Başarılı checker geçişinin tür sonuçları geçici dönüş değeri
  olarak kaybolmaz. Her denetlenmiş ifade program içi `HirDugumId`, açık
  `Tur` ve varsa `SymbolId`/`IslemId`/`YapiId` bağıyla `HirProgram`a yazılır.
- **Faz sahipliği:** `BaglanmisProgram` artık çıplak AST değil zorunlu HIR
  sahibidir. Kaynak AST Türkçe tanı, formatter/LSP ve v0 Rust API uyumluluğu
  için salt-okunur korunur; eski `into_program` yalnız HIR üretiminden sonra
  faz bilgisini siler.
- **Ömür:** Checker'daki AST adresi public kimlik değildir; yalnız aynı süreçte
  HIR kaydını bulmak için private locator'dır. Public semantic düğüm kimliği
  `HirDugumId`dir; kutulu program yer değiştirmez ve bağlı program klonlanmaz.
- **Dürüst sınır:** Runtime henüz bütün semantic kararlarını HIR bağından
  almıyordu. K-104 sonradan bu geçişi tamamlayıp B-019/V1-P0-14'ü kapattı;
  o anda açık kalan zorunlu source span'i K-108 sonradan B-020 kapsamında
  kapattı. Zee kaynak semantiği ve normatif spec değişmedi.
- **Kanıt:** ADR-016, typed HIR rehberi; ifade türü+SymbolId, işlem/yapı ID
  dizini ve HIR'sız bağlı programı reddeden üç yeni test. Toplam 409 test.

## K-104 — Standart runtime'ı HIR bağlarına geçir (1 Eyl)

- **Karar:** Fazlı çalıştırma ve `dene`, `CalistirmaProgrami::Hir` kolunu
  kullanır. Bu kol değişken, işlem ve yapı seçimlerini yalnız `HirBagi`ndan
  alır; kaynak adı eksik/bozuksa ona geri düşerek semantic karar uydurmaz.
- **Uyumluluk:** Raw `Program` alan v0 embedding API'si ayrı `Ham` kolunda
  ad-temelli davranışını korur. Zee kaynak dili, çıktı, tanı ve scheduler
  sırası değişmedi.
- **Eşzamanlılık:** Görev ifadesi klonlanmaz; özgün AST/HIR düğümünü ödünç
  alır. Böylece checker'ın düğüm bağı scheduler future'ında da korunur.
- **Mimari:** HIR/raw adaptörü 140 satır bütçeli
  `yorumlayici/hir_gecisi.rs` sahibidir; runtime ve faz kökleri ilanlı
  bütçelerini aşmaz.
- **Kanıt:** Değişken kaynak adını ve işlem+yapı adlarını checker sonrasında
  bilerek bozan iki test yalnız HIR ID'leriyle aynı sonucu üretir. Standard
  runtime mimari testi ve dönüşsüz çağrının açık HIR türüyle dört yeni test,
  toplam 413 test; B-019 ve V1-P0-14 kapandı.

## K-105 — Native ağ bekleme ve bellek sınırını kapat (1 Eyl)

- **Karar:** Native HTTP istemcisi açık `içinde` yoksa 30 saniyelik mutlak
  son tarih kurar; bağlantı denemeleri, yazma ve her okuma tek kalan bütçeyi
  tüketir. Başlıklar dahil wire yanıt en çok 8 MiB'dır.
- **Sunucu:** Yerel TCP adaptörü başlık ve ilan edilmiş gövdenin tamamını
  kabulden başlayan 10 saniyelik mutlak sürede ister. Her okumada yalnız kalan
  süre kullanılır; yavaş bayt akışı süreyi yenilemez ve aşım 408'dir. Yanıt
  yazımı da 10 saniye socket sınırı taşır.
- **Sınır:** DNS çözümlemesi işbirlikli platform sınırıdır. Native istemci
  bugün yalnız `http://` taşır; Zee TLS'yi elle yazmaz. Sınırlı oturum deposu,
  LSP girdisi, HTTPS/hedef capability politikası ve ortak `KaynakSinirlari`
  ardıl işlerdir.
- **Kanıt:** ADR-017 ve spec/09/11/12; geçmiş mutlak tarih, 8 MiB okuyucu
  sınırı ve deadline'sız küçük loopback yanıtı için üç yeni test. Toplam 416
  test; B-025'in ağ dilimi ve V1-P0-15 kapandı.

## K-106 — Web oturum deposunu sınırla, ömrü mutlaklaştır (1 Eyl)

- **Karar:** Process içi depo en çok 4096 toplam ve 1024 anonim oturum taşır.
  Süresi dolanlar istek başında silinir. Kota dolunca en uzun süredir
  kullanılmayan anonim kayıt; eşit erişimde oluşturma sırasına göre tahliye
  edilir. Kimlikli kayıt anonimden önce kurban edilmez.
- **Fail-closed:** Depo yalnız kimlikli oturumlarla doluysa yeni giriş mevcut
  bir kullanıcıyı düşürmek yerine hata olur. Anonim form isteği bellek
  kullanımını sınırsız büyütemez.
- **Ömür:** Anonim 10 dakika, kimlikli 30 dakika oluşturma anından başlayan
  mutlak ömürdür. Erişim yalnız LRU sırasını günceller, expiry'yi kaydırmaz.
- **Deployment sınırı:** Depo process-local'dır; mevcut güvenli profil tek
  runtime process'i içindir. Per-IP/rate-limit ve atomik paylaşımlı depo
  B-046'da açık kalır; sticky session ortak revoke değildir.
- **Kanıt:** ADR-018 + spec/12; anonim LRU, anonimin kimlikli girişe yer açması,
  yalnız kimlikli doluluk reddi ve kaymayan expiry. Üç yeni testle toplam 419;
  V1-P0-16 kapandı, B-046 process içi dilimde tamamlandı.

## K-107 — LSP çerçeve ve JSON girdisini fail-closed sınırla (1 Eyl)

- **Çerçeve:** `dillsp` en çok 8 KiB başlık ve 8 MiB gövde kabul eder. Tam bir
  ve yalnız bir `Content-Length` tahsisten önce doğrulanır; UTF-8/çerçeve
  hatasında akış konumu uydurulmadan process Türkçe hatayla kapanır.
- **JSON bütçesi:** En çok 128 iç içelik ve 100.000 değer düğümü ayrıştırılır.
  Doğrudan API de 8 MiB metin sınırını taşır.
- **Unicode:** Yüksek surrogate yalnız geçerli düşük surrogate ile birleşir;
  yanlış/eksik çift, tek düşük surrogate ve kaçışsız U+0000..U+001F reddedilir.
  Önceki çıkarma taşması/panic yolu yoktur.
- **Dürüst sınır:** Açık belgelerin toplam belleği, çıktı büyümesi ve istek
  zaman bütçesi B-025'te kalır; tek-girdi parser/framing kapısı kapanmıştır.
- **Kanıt:** ADR-019, üç çerçeve ve dört JSON olumsuz/sınır testi. Yedi yeni
  testle toplam 426; B-047 ve V1-P0-17 kapandı.

## K-108 — Semantic HIR düğümünde kaynak aralığını zorunlu yap (1 Eyl)

- **Karar:** Her `HirIfadeBilgisi` kimlik, tür ve bağın yanında kurucuda
  zorunlu `HirKaynakAraligi` alır. Kaynak kökeni `Option` değildir; spansiz
  semantic HIR ifadesi kurulamaz.
- **Hassasiyet:** Lexer token konumu AST'de korunmuş değişkenler
  `Kesin { satir, sutun, uzunluk }` taşır. Diğer mevcut AST ifadeleri eksik
  bilgiyi `1:1` diye uydurmak yerine açık `Satir { satir }` zarfı taşır.
  Satır/sütun/uzunluk bileşenleri `NonZeroUsize`dır.
- **Mimari:** Kaynak aralığı tipi `hir/kaynak.rs` sahibidir; `hir.rs` 180
  satırlık faz bütçesini aşmaz. Checker normal değer ifadelerini ve dönüşsüz
  çağrı cümlelerini aynı zorunlu sözleşmeyle kaydeder.
- **Dürüst sınır:** B-020 yapısal kaynak-kökeni değişmezi kapandı. Bütün AST
  varyantlarında kesin sütun+uzunluk korumak tanı hassasiyeti işi B-050'dir;
  bu tarihsel açık K-126/ADR-030 ile sonradan kapandı. Kaynak dil semantiği
  değişmedi.
- **Kanıt:** ADR-020, typed-HIR/faz/kimlik rehberleri; mevcut değişken testine
  kesin konum kanıtı, bileşik ifadeye satır zarfı davranışı ve mimari sahiplik
  kontrolü. Bir yeni testle toplam 427; B-020 ve V1-P0-18 kapandı.

## K-109 — Production doğrudan panic yüzeyini kapat (1 Eyl)

- **Karar:** `lib`, `dil`, `dillsp` ve `olcum` crate kökleri test dışı
  derlemede Clippy `unwrap_used`, `expect_used`, `panic`, `unreachable`,
  `todo` ve `unimplemented` lintlerini `deny` eder. Yeni doğrudan panic yüzeyi
  CI derlemesini durdurur; test fixture'ları bilinçli olarak kapsam dışıdır.
- **Audit:** Lexer/parser, formatter/LSP, checker/runtime, paket/arşiv/kalıcı
  dosya ve CLI/ölçüm yollarındaki 46 production nokta `Result`, T016, C000
  ya da açık başarısız süreç koduna çevrildi. Scheduler iç tutarsızlığı
  process panic'i değildir.
- **Kimlik kapasitesi:** `SymbolId`nin kapsam+sırayı iki 32-bit dilime
  sıkıştıran assertion'ları kaldırıldı. Program-içi, kalıcı ABI olmayan kimlik
  iki `usize` bileşen taşır; semantic identity ve depolama ayrımı değişmedi.
- **Dürüst sınır:** Bu kapı kolay/doğrudan panic makrolarını ve convenience
  unwrap'ları kapatır. Keyfî UTF-8 parser girdisi fuzz kanıtını B-015/K-110
  tamamladı; malformed AST/HIR genel invariant doğrulamasını
  B-017/K-112/ADR-023 sonradan tamamladı. Kaynak semantiği değişmedi.
- **Kanıt:** ADR-021 ve production panic rehberi; sıfır konumlu elle kurulmuş
  AST'nin panic yerine T016 vermesi ile dört crate lint sahipliği. İki yeni
  testle toplam 429; B-014 ve V1-P0-19 kapandı.

## K-110 — Lexer/parser fuzz hattını kalıcılaştır (1 Eyl)

- **Hedef:** `&str` kabul eden libFuzzer hedefi lexer başarılıysa token akışını
  hem normal hem hata-kurtarmalı parser'da yürütür; tanı geçerli sonuçtur,
  panic/crash değildir.
- **Korpus:** Sekiz tohum geçerli program, Unicode/homoglyph, emoji, combining
  im, CRLF, sekme/girinti, metin kaçışı, dev sayı, virgül ve blok saldırılarını
  taşır. Zee sözlüğü mutation'ı anlamlı token ve UTF-8 byte dizilerine iter.
- **Kalıcı kanıt:** Ana testte korpus replay, 4.096 deterministik üretilmiş
  UTF-8 kaynak ve 64 KiB sayı/ondalık/virgül/girinti uçları vardır. Üç yeni
  testle toplam 432.
- **Operasyon:** `nightly-2026-08-31`, `cargo-fuzz 0.13.2`, ayrı kilit dosyası,
  64 KiB max input ve beş saniye timeout sabittir. Gece işi korpusu cache'ler;
  crash girdisini artifact yapar. İlk yerel smoke 1.048.287 girdiyi 31 saniyede
  crash, panic ve timeout olmadan tamamladı.
- **Dürüst sınır:** Bu mutation kanıtıdır, bütün dizilerin biçimsel ispatı
  değildir. Geçersiz UTF-8 dosya okuma sınırında; malformed elle kurulmuş
  token/AST, B-017/K-112'nin invariant kapısında; daha büyük kaynakların
  resource bütçesi ayrı kapıdadır.
  ADR-022 ve fuzz rehberiyle B-015/V1-P0-20 kapandı.

## K-111 — Morfoloji değişmezlerini sürekli mutation'a bağla (1 Eyl)

- **Üret→çöz:** `zee-tr-1` profilindeki bütün tek ekler ve bütün geçerli
  `iyelik + dış ek` zincirleri 4.096 deterministik üretilmiş, 2–32 kod noktalı
  Zee kökünde özgün `(kök, ek-zinciri)` çözümünü korur.
- **Belirsizlik:** Üretilmiş 2.048 yüzeyin yapısal kök adaylarının tamamı aynı
  kapsama konur. Tek aday aynı köke çözülür; çoklu aday sırasından bağımsız
  A002 üretir ve asla sessiz seçim yapmaz.
- **Unicode sınırı:** `ğ/ö/ş/â/İ` birleşik NFC yazımları lexer'dan geçer;
  aynı görünen ayrıştırılmış NFD biçimleri var olan RFC-0002 kuralıyla S029
  verir. Morfoloji profiline örtük normalizasyon veya yeni semantik eklenmedi.
- **Mutation:** Ayrı libFuzzer hedefi her byte girdiden geçerli Zee kökü
  üretir, seçilmiş tek/iki katmanlı zinciri geri çözer ve bütün adaylarda
  A001/A002 kararını denetler. Gecelik matrix iki fuzz korpusunu bağımsız
  büyütür. İlk morfoloji smoke'u 527.966 girdiyi 31 saniyede crash, panic veya
  property ihlali olmadan yürüttü.
- **Kanıt ve sınır:** Üç yeni stable regresyonla toplam 435 test yeşildir.
  Bu geniş arama biçimsel ispat değildir; `zee-tr-1` yüzey tablosu ve üretim
  semantiği değişmedi. Morfoloji doğrulama + ortak fuzz rehberiyle
  B-016/V1-P0-21 kapandı.
- **Doğrulama hijyeni:** Tam kapı sırasında görülen K-105 HTTP istemci testi
  kararsızlığı production kodunda değil, sahte sunucunun isteği tek `read` ile
  eksik tüketip macOS'ta RST üretmesindeydi. Stub artık başlık sonuna kadar
  okur; default-timeout regresyonu tekrarlanabilir kaldı.

## K-112 — AST/HIR faz değişmezlerini yürütülebilir yap (1 Eyl)

- **Parser saflığı:** `AyristirilmisAst` çözülmüş ad, `SymbolId`, `IslemId`,
  `YapiId` veya checker'a ait `sonuca_sarmala` işareti taşıyamaz. Tek parçalı
  zincir, boş sentetik liste ve çağrı olmayan `CagriCumlesi` gibi normal
  parser'ın üretemeyeceği biçimler fail-closed reddedilir.
- **Bağlı tamlık:** Programın ana cümleleri, deterministik işlem sırasındaki
  gövdeler ve testler bütünüyle dolaşılır. Her AST ifadesi tek HIR kaydı,
  benzersiz `HirDugumId`, açık tür, zorunlu kaynak aralığı ve varyantla uyumlu
  `HirBagi` taşır. Semantic ID canonical adla eşleşir; değer konumunda
  `DegerDondurmez` bulunamaz.
- **Yetim kayıt yasağı:** Ziyaret edilen AST ifade sayısı HIR kayıt sayısıyla
  eşitlenir. Böylece yalnız eksik bağ değil, artık canlı AST düğümüne ait
  olmayan HIR kaydı da görünür olur.
- **Gerçek bulgu:** Özellik erişimi yapı alanına çevrilirken iç `nesne`
  kutusunun klonlanması, eski AST adresinin HIR kaydını yetim bırakıyordu.
  Dönüşüm artık alt düğümü taşır; beklenmeyen varyant panic olmadan T016'dır.
- **Hata ve maliyet:** Normal parser/checker çıkışlarında debug/test kapısı
  otomatik çalışır ve ihlali faz+yapısal yol+satır taşıyan C000'e çevirir.
  Release hattında ikinci tam-ağaç taraması otomatik değildir; açık doğrulama
  API'si kullanılabilir.
- **Kanıt:** ADR-023 ve AST/HIR invariant rehberi; üç integration, iki HIR
  unit regresyonu ve mevcut koleksiyon/mimari korpusu. Toplam 440 test
  yeşildir; B-017/V1-P0-22 kapandı.

## K-113 — Parser kurtarmasını cümle ve girinti sınırına bağla (1 Eyl)

- **Sorun:** İç bloktaki ilk parser hatası ebeveyne kaçıyor, ebeveyn AST
  düğümünü düşürüyor ve sağlam kardeş cümleyi dış kapsama sızdırabiliyordu.
  Erken dönüş `derinlik` sayacını yüksek bırakınca sonraki geçerli üst düzey
  tanım yanlış S021 alabiliyordu.
- **Senkronizasyon:** Kurtarma yatayda `SatirSonu`, dikeyde yalnız hatalı
  başlığa ait dengeli `Girinti`…`Cikinti` sınırını kullanır. Kör token tahmini
  yapılmaz; sonraki aynı-girintili kardeş kendi ebeveyninde sürer.
- **Özel bloklar:** Yapı alanı, eşzamanlı görev, `göre` kolu, `değilse` ve
  `yetişmezse` ilk bozuk satırdan sonra sağlam satırı korur. Bütün zorunlu
  çocuklar bozuksa ADR-023'ü ihlal eden boş sentetik AST üretilmez.
- **Tanı sözleşmesi:** Parser, birim ve checker tanıları `(satır, sütun, kod,
  mesaj)` ile kararlı kaynak sırasındadır. CLI `denetle` ve LSP belge başına
  ortak en çok 20 tanı yayımlar; normal derleme/çalıştırma ilk tanıda durur.
- **Mimari:** Recovery `ayristirici/kurtarma.rs` sahibine ve 160 satır
  bütçesine ayrıldı. Parser kökü 1.200 satırlık sınırı aşmadı.
- **Kanıt:** RFC-0010 §2.1, ADR-024, spec/06 ve parser kurtarma rehberi; altı
  parser + bir gerçek LSP regresyonu. Toplam 447 test yeşildir. Recovery
  yolunu da çalıştıran 31 saniyelik lexer/parser smoke'u 977.014 mutation'ı
  çökmesiz tamamladı; B-021/V1-P0-23 kapandı.

## K-114 — Tanı kodunu sürümler arası anlam kimliğine bağla (1 Eyl)

- **Sorun:** Kaynak↔katalog birebirlik testi kod ekleme/silmeyi yakalıyordu,
  fakat aynı kodun kaynak ve katalogda birlikte başka bir olaya taşınmasını
  ayırt edemiyordu. A004/C014 yalnız dipnotta kalan sessiz boşluklardı.
- **Kimlik tabanı:** 145 etkin ve 3 ayrılmış tanı `durum, kod,
  kararlı_kimlik, kanonik_özet` alanlı şema-1 TSV fixture'ına alındı. Anahtar
  tekil, küçük ASCII ve S/A/T/C/D/P/Ç ailesiyle uyumludur.
- **Mezar taşı:** A004, C014 ve S032 katalogda açık `ayrılmış` kayıttır. Emekli
  kod silinmez, başka anlamla tekrar etkinleştirilmez.
- **Karar:** Dinamik mesaj/öneri/konum değil, kodun temsil ettiği semantik olay
  kararlıdır. Anlam değişikliği yeni kod ister; yalnız editoryal özet düzeltmesi
  fixture farkıyla incelemede görünür olur. Program değeri `Hata.kod` ayrı
  sözleşmedir.
- **Kanıt:** ADR-025, RFC-0010 §2.2, spec/06, tanı kimliği bakım rehberi ve
  katalog↔fixture regresyonu. Kaynak↔katalog kapısıyla birlikte bütün 148 kayıt
  çift yönden korunur; toplam 448 test yeşildir. B-022/V1-P0-24 kapandı.

## K-115 — Bütün runtime IO sınırını sürümlü iz ve replay'e bağla (1 Eyl)

- **Sorun:** Hermetik `ToplayanIo` testlerde dış dünyayı denetliyordu; gerçek
  bir CLI koşusunun klavye, rastgelelik, saat, dosya, ağ, web ve sensör
  konuşmasını sonradan birebir üretmenin sürümlü artefaktı yoktu.
- **Karar:** `GirdiCikti` sözleşmesinin 27 yönteminin tamamı işlem,
  argümanlar, sonuç ve 1 tabanlı küresel sırayla şema-1 izine alınır. Replay
  sıradaki olay dışında arama yapmaz; işlem/argüman farkında veya artan olayda
  fail-closed durur ve hiçbir dış etkiyi yeniden uygulamaz.
- **Biçim ve sınır:** Başlık+sıralı satırlar, kanonik onluklar ve küçük harfli
  hex UTF-8 alanları tek byte biçimini verir. 64 MiB, 100.000 olay ve olay
  başına 4.096 alan bütçesiyle kapalı işlem/sonuç şeması yürütme öncesi
  doğrulanır; kırıcı sözlük değişimi yeni sürüm ister.
- **Kullanıcı ve sır sınırı:** `dil iz kaydet/oynat` izi atomik yazar, kaynak
  üzerine yazmayı reddeder ve replay çıktısını yalnız tam tüketimden sonra
  gösterir. İz varsayılan olarak Git dışıdır ve özel veri kabul edilir;
  parola ile PHC özeti yalnız SHA-256 parmak izi taşır.
- **Kanıt:** RFC-0022, ADR-026, spec/21 ve IO izi rehberi; byte snapshot'ı,
  bütün IO yüzeyli round-trip, sıra/argüman/tam tüketim, bozuk şema, sır
  sızıntısı, kaynak değişimi ve üzerine yazma reddi için beş çekirdek+iki CLI
  regresyonu. Toplam 455 test yeşildir; B-027/V1-P0-25 kapandı.

## K-116 — Tohum, saat ve hermetik dünyayı `zee-io-1` profiline bağla (2 Eyl)

- **Sorun:** CLI ve playground aynı xorshift ailesini kopya kodla, farklı
  durum hazırlama noktalarıyla yürütüyordu. Sanal saatin ve `ToplayanIo`
  fallback'lerinin testlerde gözlenebilir olmasına rağmen sürüm kimliği yoktu;
  tam i64 aralığı mevcut çıkarma hesabını taşırabiliyordu.
- **Karar:** Tek `SurumluRastgele` sahibi, `zee-io-1` profilinde tohum XOR
  karışımını, xorshift64* adımlarını, yansız reddetme eşikli uçları-dahil
  eşlemeyi ve tam i64 desteğini taşır. Tohum 7'nin `[1,100]` ilk altı sonucu
  `47,29,69,71,26,60` kalıcı conformance vektörüdür.
- **Zaman:** Takvim UTC görünümü ile deadline'a ait tekdüze an ayrıdır.
  Hermetik an 0'dan başlar; negatif bekleme ilerletmez, eski enjeksiyon saati
  geri götürmez, bekleme takvimi oynatmaz. Scheduler en yakın ortak uyanışa
  ilerleme sözünü korur.
- **Fake IO:** Girdi/rastgele FIFO, aralığa kırpma+alt-uç fallback'i, istem
  çıktı sırası, LF'li dosya, exact URL/yol, kapalı varsayılan sensör ve ışık
  çıktı biçimi normatifleşti. Güvenlik tokenları OS CSPRNG'sinde kalır.
- **Kanıt:** RFC-0023, ADR-027, spec/22 ve profil rehberi; profil+dizi, tam
  i64, rastgele kuyruk, sanal saat ve bütünleşik fake-IO/playground için beş
  conformance testi. Toplam 460 test yeşildir; B-028/V1-P0-26 kapandı.

## K-117 — `.zep` yolunu platformdan ve Unicode gösteriminden bağımsız kıl (2 Eyl)

- **Sorun:** `.zep` metadata'sız ve sıralıydı; fakat aynı görünen Türkçe dosya
  adı bir dosya sisteminden NFC, diğerinden NFD dönerse paket byte'ı
  değişebilirdi. Klasik traversal testleri de Unicode ayraç benzerleri ve
  görünmez yön denetleyicilerini kalıcı bir veri korpusunda kapsamıyordu.
- **Kanonik üretim:** Dosya sistemi yolunun her bileşeni Unicode 17.0 UAX #15
  NFC'ye çevrilir, sonra `/` ile birleştirilip UTF-8 byte sırasında yazılır.
  NFC sonrası çakışan iki dosya seçim yapılmadan reddedilir. Tüketici gelen
  arşiv yolunu dönüştürmez; zaten NFC değilse fail-closed durur.
- **Güvenlik:** Unicode 17.0 UTS #39'da `/`, `\\`, `.`, `:` iskeletine giden
  işaretler, tam genişlikli ayraç/nokta ve görünmez bidi/biçim denetleyicileri
  `.zep` v1 yolunda yasaktır. 80 vaka kod noktası olarak kalıcı TSV'ye
  bağlandı; UAX #15 için `unicode-normalization 0.1.25` lockfile'da sabitlendi.
- **Çapraz platform kanıtı:** `kaynak/çağrı.dil` içeren gerçek proje ağacının
  tam `.zep` hex fixture'ı tek integration testinde Ubuntu/macOS/Windows CI
  matrisinde çalışır. Fixture, NFD→NFC ve saldırı korpusu için üç yeni
  regresyonla toplam 463 test yeşildir.
- **Sözleşme:** RFC-0020, ADR-006/028, spec/18,
  [`.zep` conformance rehberi](../docs/zep-conformance.md), sürüm notu ve
  V1-P1-08 aynı değişiklikte güncellendi. B-030/B-031 kapandı.

## K-118 — Normatif kanıtı ve hareketli depo sayılarını makineye bağla (2 Eyl)

- **Sorun:** RFC/ADR/spec indeksleri dosyanın varlığını gösteriyor, hangi testin
  hangi sözü kanıtladığını tek yerde göstermiyordu. README'deki golden, test,
  tanı ve karar sayıları da her dilimde elle aranıp değiştiriliyor; unutulan
  sayı semantik belgeden daha az ciddi olmayan drift üretiyordu.
- **Kanıt haritası:** 23 RFC, 26 ADR ve 22 spec bölümü; `kanitli`, `kismi` veya
  `taslak` durumu, gerçek Rust test dosyaları ve açık kapsam notuyla 71 satırlı
  sürümlü TSV'de birebir bağlandı. Yeni/yinelenen/eksik belge, olmayan ya da
  test taşımayan `.rs` yolu ve testsiz tamamlanmış kayıt CI'da reddedilir.
- **Tek sayı kaynağı:** `depo_sayilari`; numaralı golden dosyalarını,
  `#[test]`+compile-fail doctest vakalarını, tanı fixture durumlarını, RFC durum
  satırlarını ve ADR/spec dosyalarını doğrudan sayar. `--yaz` README işaretli
  bloğunu atomik günceller; `--denetle` byte farkında başarısız olur.
- **Kapsam:** Tarihsel K kayıtlarındaki o güne ait test toplamları snapshot'tır;
  araç yalnız README'deki bugünkü canlı tabloyu sahiplenir. Harita test
  dosyasının varlığını yapısal kanıtlar; testin normatif iddiayı gerçekten
  karşıladığı yine kod incelemesinin sorumluluğudur.
- **Kanıt:** ADR-010 revizyonu, [depo bütünlüğü rehberi](../docs/depo-butunlugu.md),
  harita kapsamı ve README üretici tazeliği için iki yeni regresyon. Toplam 465
  test yeşildir; B-043/B-044 kapandı.

## K-119 — Formatter'ı tam parser-token eşdeğerliğine bağla (2 Eyl)

- **Sorun:** C011 biçimleme öncesi/sonrası token türlerini kıyaslıyor fakat
  `SatirSonu`nu bilinçli olarak süzüyordu. Formatter bugün cümleleri
  birleştirmese de bu oracle, gelecekte iki cümleyi tek satıra taşıyan bir
  gerilemeyi anlam değişikliği saymayabilirdi. B-042 bu nedenle kısmi kaldı.
- **Karar:** Parser'ın yapısal girdisi `SatirSonu`, `Girinti`, `Cikinti` ve
  `DosyaSonu` dahil bütündür. Yalnız satır/sütun/uzunluk gibi kaynak haritası
  konumları biçimlemeyle değişebilir. Tam `TokenTur` dizisi eşit değilse C011
  sonucu yazmadan durur.
- **Property korpusu:** Sayısal 33 golden programın dış boşlukları ve girinti
  genişlikleri deterministik dağıtılır; metin sabiti ile yorum gövdeleri aynen
  kalır. Her varyant biçimlenir, önce/sonra tam parser izi eşitlenir ve iki
  taraf da birim işlem adlarıyla tohumlanmış gerçek parser'dan geçirilir.
  Ayrı regresyon, iki cümle ile tek satırın izini özellikle farklı tutar.
- **Sözleşme:** RFC-0021, ADR-002 ve spec/20 aynı kapıyı tanımlar; kanıt
  haritası yeni testi üç belgeye bağlar. Kullanıcı sözdizimi ve resmî çıktı
  değişmedi. İki yeni regresyonla toplam 467 test yeşildir; B-042 kapandı.

## K-120 — LSP tanım ve rename hedefini typed HIR kimliğine bağla (2 Eyl)

- **Sorun:** K-072/K-089 morfolojik yüzeyi doğru üretiyordu fakat önce hangi
  adın seçildiğini belge satırlarında kök adayları arayarak tahmin ediyordu.
  İki ayrı bloktaki aynı ad ilk tanıma gidebilir veya birlikte değişebilirdi;
  hatalı belgede kısmi metin eşleşmesi güvenilir bir semantic seçim değildi.
- **HIR dizini:** Checker ilk tanım ve her yeniden atama LHS aralığını
  `SymbolId` ile kaydeder; ifade okumaları mevcut HIR bağlarından aynı akışa
  katılır. `HirProgram` işlem/yapı tanım ve kullanımını da
  `IslemId`/`YapiId` üzerinden semantic araçlara açar.
- **LSP kararı:** Definition ve rename önce açık belgeyi birim/paket grafiğiyle
  bağlı programa derler, imleç aralığından tek ID seçer. Morfoloji bundan sonra
  yalnız seçilen `SymbolId`nin yüzeylerini yeni köke giydirir. Çok kelimeli
  işlem adı tek düzenlemedir; yapı tanım ve kurulumları aynı `YapiId`yi izler.
- **Fail-closed:** Parser/checker hatası veya A002 belirsizliğinde metin
  fallback'i yoktur; yanıt `null`, neden didOpen/didChange tanısıdır. Metin
  sabiti, yorum ve başka kapsamdaki aynı yazım düzenleme kümesine giremez.
- **Sınır ve kanıt:** K-120 tek açık belge WorkspaceEdit'idir; dosya kimlikli
  çok-dosyalı rename ve bütün AST'nin kesin span'i ayrı kapıdır. Dış
  birim tanımının satır numarası açık belgedeki kullanımla çakışsa bile yerel
  tanım başlığı doğrulanmadan definition/rename üretilmez. ADR-014/016,
  RFC-0018/spec-13, [semantic LSP rehberi](../docs/lsp-semantic-gezinme.md), bir
  HIR ve yedi LSP regresyonuyla toplam 475 test yeşildir; B-041 kapandı.

## K-121 — Yerel çağrı çıkarımını kaynak sırasından bağımsızlaştır (2 Eyl)

- **Sorun:** Yerel `<ad> al` işlem imzası ilk çağrıda kuruluyor, o çağrının
  sonucu da hemen HIR'a yazılıyordu. Sonraki Ondalık kısıt imzayı genişletse
  bile daha önce türlenen sonuç dar kalabiliyor; aynı çağrıların yerini
  değiştirmek programın kabulünü ve HIR türünü değiştirebiliyordu.
- **Karar:** Checker önce programın kopyasında erişilebilir ana/test çağrılarını
  keşfeder ve `IslemId` ile parametre konumu başına kısıtları birleştirir.
  Asıl AST daha sonra bu nihai imzalarla bir kez denetlenir; kullanıcı tanısı,
  semantic bağ ve typed HIR yalnız bu son geçişten çıkar.
- **Birleşim:** Eşit tür sabit kalır; TamSayı+Ondalık Ondalık olur. Aynı kural
  Liste, Sözlük, Seçenek ve Sonuç kapsayıcılarının sayısal iç türüne uygulanır.
  Birleşmeyen çift asıl geçişte T017, parametre sayısı farkı T015'tir. İşlem
  parametreleri birbirinden bağımsız birleşir; açık public imza değişmez.
- **Mimari sahiplik:** Kopya-AST keşfi ve kafes birleşimi
  `cozumleyici/cikarim.rs` yaprağına taşındı; `cagri.rs` nihai imzayla gövde ve
  çağrı doğrulamasını sürdürür. ADR-013, RFC-0006, spec/04 ve spec/10 ile
  [çağrı çıkarımı rehberi](../docs/cagri-cikarimi.md) aynı sözleşmeyi taşır.
- **Kanıt:** Dar→geniş ve geniş→dar skaler, liste, iki parametre, iç içe çağrı
  grafiği, iç blokta hata sonrası kısıt toplama ve iki sırada da T017 üreten
  altı regresyon eklendi. Toplam 481 test yeşildir; B-007 ve V1-P0-01 kapandı.

## K-122 — `zee-tr-1` profilini immutable uyumluluk kaydına bağla (2 Eyl)

- **Sorun:** Profil tablosu snapshot ve geniş property korpusuyla sabitti;
  ancak davranışla birlikte snapshot'ı güncellemek teknik olarak mümkündü.
  `zee-tr-1` adı aynı kalırken çözüm/üretim anlamının değişmesini CI tarihine
  karşı reddeden bağımsız bir kapı yoktu.
- **Semantic kayıt:** Şema `zee-morfoloji-uyumluluk-v1`; profil dökümü, 11 ham
  ses-değişimi/belirsizlik yüzeyi ve 4.096 deterministik kökün yedi tek+altı
  iyelikli zincirindeki 53.248 kanonik üretim ile sıralı bütün çözüm kümeleri
  tek akışta SHA-256'ya indirilir. `zee-tr-1` kaydı
  `e6034e7359e5d5d1bf5f3f06b6a7767616b2b6daf8ab916226b48d522f99f220`dur.
- **İki kapı:** `morfoloji_testi.rs` çalışan kaydı immutable fixture ile byte
  eşitler. CI ise taban Git revizyonunda zaten bulunan bütün
  `morfoloji-zee-tr-N.sha256` dosyalarının değiştirilmesini, silinmesini veya
  yeniden adlandırılmasını reddeder. Bu nedenle kodla fixture'ı birlikte
  güncellemek çıkış yolu değildir.
- **Geçiş yolu:** `zee-tr-1` fixture'ı asla güncellenmez. Semantic değişiklik
  yeni `zee-tr-N` gerçekleme+fixture'ı, eski profil desteği ve proje/kilit ile
  ana sürüm/edition geçiş kararı ister. `dil morfoloji --uyumluluk` çalışan
  kaydı gösterir.
- **Kanıt ve sınır:** RFC-0018/spec-13 ile
  [profil uyumluluk rehberi](../docs/morfoloji-profil-uyumlulugu.md) aynı
  protokolü taşır. Bir yeni regresyonla toplam 482 test yeşildir; B-008
  kapandı. Bütün olası Unicode dizilerinin biçimsel ispatı iddia edilmez;
  K-111 fuzz/property kalır, bağımsız veri korpusu B-009'dur.

## K-123 — Morfoloji conformance korpusunu derleyiciden bağımsızlaştır (2 Eyl)

- **Sorun:** `zee-tr-1` davranışı güçlü Rust property testleri, tablo snapshot'ı
  ve K-122 semantic kaydıyla korunuyordu; fakat başka dilde yazılacak bir
  derleyicinin aynı sözü Rust modül adlarını ya da test kodunu taklit etmeden
  tüketebileceği sürümlü veri protokolü yoktu.
- **Karar:** Kök `conformance/morfoloji/` alanı implementation'dan bağımsız
  normatif tüketici yüzeyidir. `sema-v1.schema.json` biçimi; `zee-tr-1.json`
  profil kimliği, katman sınırı, K-122 kaydı, ek tablosu, izinli zincirler ve
  beklenen sonuçları taşır. Alanlarda Rust tür/fonksiyon adı bulunmaz.
- **Kapsam:** 27 çözüm/karar vakası tek ve iki katmanlı ekleri, p/nk
  yumuşaması, ikizleşme, sertleşme, ünlü düşmesi, doğrudan exact önceliği,
  A001/A002 ve sıralı bütün yapısal adayları kapsar. 21 üretim vakası yedi tek
  eki, altı iki katmanlı zinciri, ses olaylarını ve üç geçersiz zinciri kapsar.
- **Yürütülebilir bağ:** Veri odaklı Rust regresyonu şema kimliğiyle profil
  metadata'sını, bütün tabloları, aday sırasını, kararları ve üretimleri çalışan
  motorla eşitler. JSON Schema ve profil korpusu K-122'nin Git-geçmişli
  immutable koruğuna dahildir; yayımlanmış profilde sessiz fixture güncellemesi
  yapılamaz.
- **Kanıt ve sınır:** RFC-0018/spec-13,
  [conformance rehberi](../docs/morfoloji-conformance.md) ve kök korpus aynı
  tüketici protokolünü taşır. JSON Schema biçimi tanımlar; Rust'ın typed veri
  yükleyicisi ve açık değişmez kontrolleri mevcut korpusu yürütür. Bir yeni
  regresyonla toplam 483 test yeşildir; B-009 kapandı. Bu kaydın ardından
  B-011, K-124 ile kapatıldı.

## K-124 — Scheduler'ın gözlenebilir sonucunu `zee-esz-1` profiline bağla (2 Eyl)

- **Sorun:** K-090/spec-14 tek iş parçacıklı referans scheduler'ı ve ayrıntılı
  Rust regresyonları deterministikti; fakat gelecekteki ikinci derleyici ya da
  çok çekirdekli runtime için hangi gözlemlerin uyumluluk sözü, hangilerinin iç
  gerçekleme ayrıntısı olduğu makine-okunur ve immutable değildi.
- **Karar:** `zee-esz-1`; bildirimde ortam snapshot'ını, ilk poll'un join'de
  başlamasını, hazır/eşit uyanışta kaynak sırasını, örtüşen beklemeyi, kaynak
  sıralı sonuç bağını, iç ağaç ilerlemesini, hata/son tarih/çıkış iptalini ve
  atomik eylem dilimini 11 maddelik gözlenebilir söz olarak yayımlar.
- **Uyumluluk sınırı:** Çıktı ve ortak IO sırası, sanal geçen süre, dosya son
  durumu ve sonlanma türü/kodu dildir. Future/poll türü, thread sayısı ve host
  scheduler'ı değildir. Çok çekirdek ancak bu gözlemleri birebir koruyan iç
  optimizasyon olabilir; yarış programa sızarsa profil uyumsuzdur.
- **Korpus:** Kök `conformance/eszamanlilik/` JSON Schema ve 10 doğrudan Zee
  kaynak+beklenen gözlem vakası taşır. Snapshot/tembel başlangıç, eşit/farklı
  uyanış, çoklu tur, ortak dosya etkisi, iç görev ağacı, hata/son tarih/çıkış
  iptali ve atomik rollback aynı veri-güdümlü testten geçer.
- **Değişmezlik ve kanıt:** Genel `conformance-korugu.sh`, geçmişte yayımlanmış
  bütün JSON veri/şemalarını ve morfoloji semantic kayıtlarını korur; eski
  morfoloji betiği uyumluluk sarmalayıcısıdır. RFC-0011, spec/14,
  [conformance rehberi](../docs/eszamanlilik-conformance.md) ve bir yeni
  regresyonla toplam 484 test yeşildir; B-011 kapandı. Bu kaydın ardından
  B-012, K-125/ADR-029 ile kapatıldı.

## K-125 — Ondalık ile binary float arasındaki örtük FFI köprüsünü yasakla (2 Eyl)

- **Sorun:** RFC-0012'nin eski taslağı dilde artık bulunmayan `GerçekSayı`yı
  C `double` ile doğrudan eşliyordu. Bu kalıntı, keyfî hassasiyetli Ondalık'ın
  görünmeden binary yuvarlamaya düşebileceği yanlış bir gelecek tasarımıydı.
- **Karar:** ADR-029 ile Ondalık↔`float`/`double`/binary32/binary64 örtük
  eşlemesi yasaktır. Binary kayan nokta genel Zee türü değil, yalnız gelecekteki
  işaretli FFI adaptörünün sınır temsili olabilir. Stage 0 FFI sunmaz.
- **Gelecek kapısı:** Köprü eklenirse deklarasyon ve çağrıda görünür `kayıplı`
  işareti, `Sonuç` dönüşü ve IEEE 754 yuvarlama, signed zero, subnormal, taşma,
  NaN/sonsuzluk ile binary64→Ondalık kanonikleştirme sözleşmesi ister. Kesin
  Türkçe yüzey golden/usability kararı olmadan parser'a girmez.
- **Kanıt:** `ffi_sinir_testi.rs`, `Tur`/`Deger` enumlarında binary varyant
  olmadığını, eski taslak FFI kaynağının derlenmediğini, `0,1+0,2=0,3`
  exactlığını ve RFC/ADR metin kapısını birlikte korur. RFC-0012 taslak kalır;
  RFC-0013/spec-16 sınırı normatif taşır. Bir yeni regresyonla toplam 485 test
  yeşildir; B-012/V1-P0-28 kapandı. Bu kaydın ardından gelen B-050,
  K-126/ADR-030 ile kapatıldı.

## K-126 — Bütün AST ifadelerini kesin kaynaklandır (2 Eyl)

- **Sorun:** K-108 HIR'da kaynak kökenini zorunlu kılmıştı fakat değişken
  dışındaki eski AST varyantları yalnız satır zarfına düşüyordu. Bileşik
  ifadenin sütun/uzunluğu tanı ve LSP için güvenilir değildi.
- **Karar:** ADR-030 ile parser'ın her yaprak ve bileşik ifadesi ayrı
  `Ifade::Kaynakli` + sıfır olamayan `AstKaynakAraligi` taşır. Aralıklar
  Unicode karakteri cinsindedir; çocuk ifade ebeveyn zarfını paylaşmaz.
- **Sentetik sınır:** `her sayı için` örtük `sayılar` ifadesi uydurma `1:1`
  yerine onu doğuran `sayı` tokenına bağlanır. Raw v0 embedding spansiz AST
  kurabilir ama parser invariantı bunu kabul etmez; checker panic yerine
  kodlu iç tanı verir.
- **Tüketim:** Checker AST aralığını HIR'a birebir aktarır; invariant eksik,
  iç içe veya uyuşmayan zarfı reddeder. Eski `1:1` checker tanısı ilgili kesin
  düğüme yükselir. LSP işlem/yapı kullanımını bütün satırda değil semantic
  ifade aralığında arar ve çağrı/`yeni` kuyruğundaki son canonical adı seçer.
- **Mimari:** Token→AST kaynaklandırma `ayristirici/kaynak.rs`, tanı
  yükseltme `cozumleyici/kaynak.rs` sahibidir; mevcut handler satır bütçeleri
  büyütülmedi.
- **Kanıt:** Bileşik+yaprak AST/HIR aralıkları, spansiz AST reddi, kesin tür
  tanısı, örtük çoğul kökeni ve aynı yazımlı argüman/işlem kuyruğu beş yeni
  regresyonda korunur. Toplam 490 test yeşildir; B-050 ve V1-P0-18'in kesinlik
  dilimi kapandı.

## K-127 — Dış dünya yetkisini proje sahibine ve iki uygulama kapısına bağla (2 Eyl)

- **Sorun:** Intrinsic kaydı ağ/donanım/web/kripto ihtiyacını biliyordu ama
  proje hangi yetkiyi verdiğini bildirmiyor; dosya ve çocuk modu ayrı runtime
  davranışları taşıyordu. Elle yazılmış native istemci HTTPS, exact origin,
  DNS sonrası private/metadata IP ve redirect yetki sınırına sahip değildi.
- **Karar:** RFC-0024/ADR-031/spec-23 ile sekiz kararlı yetkinlik ve exact
  `ağ_hedefleri` manifest alanı oldu. Checker ana program, test ve çağrılmayan
  işlem gövdelerini ayrı `yetkinlik` katmanında tarar; ihlal kesin kaynaklı
  T054'tür. Paket ana politika alt kümesi değilse grafik P015'tir.
- **Runtime:** `PolitikaliIo`, eski `GuvenliIo` çocuk API'sini koruyan genel
  ikinci kapıdır; native adaptör aynı policy'yi ayrıca uygular. Proje dosyası
  göreli/canonical kök ve symlink sınırındadır. Uygulama izni süreç üst
  sınırıdır; paket başına OS sandbox/tenant izolasyonu iddia edilmez.
- **Outbound:** Exact `ureq 3.4.0` yalnız rustls özelliğiyle kullanılır. Public
  internet HTTPS; private/loopback+düz HTTP ayrıca `yerel-ağ` ister;
  metadata/link-local ve IANA public olmayan özel-kullanım/geçiş önekleri
  daima kapalıdır. DNS cevabındaki her soket adresi bağlantı öncesi denetlenir;
  redirect ve ortam proxy'si kapalı, varsayılan 30 saniye ile 64 KiB header/
  8 MiB zarf korunur. Zee TLS yazmaz.
- **Kanıt:** Manifest bağımlılıkları, paket yükseltmesi, ölü kod, kesin T054,
  origin/port, bozuk URL, public/private/metadata DNS, symlink kaçışı, explicit
  loopback, geçiş öneki, redirect ve body limiti olumsuzlarıyla toplam 501 test yeşildir. P015/T054 ile
  147 etkin + 3 ayrılmış tanı; RFC/ADR/spec indeksleriyle 76 numaralı belge
  tazedir. B-023/B-049 ve V1-P0-29 kapandı.

## K-128 — Atomik replace metadata'yı da emanet kabul eder (2 Eyl)

- **Sorun:** K-084 yeni inode'a yalnız içerik ve izin bitlerini taşıyordu;
  Unix owner/group, ACL/xattr/security label ve Windows DACL/named stream
  sessizce kaybolabilirdi.
- **Karar:** ADR-032 ile hedef normal dosya değilse replace reddedilir.
  Linux/macOS mode+uid+gid zorunlu korunur. Linux görünür xattr/ACL/security
  alanını 64 KiB ad/değer + 1 MiB toplam bütçeyle; macOS ACL+xattr'ı
  `fcopyfile` ile descriptor'dan descriptor'a taşır. Taşınamayan alan commit
  öncesi hatadır; Tier-1 dışı Unix mevcut dosya replace'i `Unsupported` olur.
- **Windows:** `ReplaceFileW` metadata/ACL merge hata-yoksayma bayrağı olmadan
  ve aynı klasör kurtarma yedeğiyle kullanılır. Nadir kısmi taşıma hatası eski
  hedefi write-through `MoveFileExW` ile geri kurar; ilk yaratma eski atomik
  yoldadır.
- **Kanıt:** macOS mode+uid+gid, binary xattr ve gerçek ACL; Linux xattr,
  Windows NTFS named stream ve Unix symlink için platform-koşullu beş yeni
  regresyon tanımlıdır. Eski 10 atomiklik/yarış/hata testi yeşildir. Envanter
  506 test, 77 numaralı belge; B-048/V1-P0-30 kapandı.

## K-129 — Kaynak sınırı tek değişmez güvenlik profilidir (2 Eyl)

- **Sorun:** Ağ, LSP, registry ve IO izi kendi limitlerini taşısa da kaynak,
  token, toplam proje, runtime adımı, normal çıktı, koleksiyon, görev, veri
  dosyası ve LSP toplam belleği tek sahibin altında değildi.
- **Karar:** RFC-0025/ADR-033/spec-24 ile `KaynakSinirlari` kullanıcıdan
  değiştirilemeyen resmî profil oldu. Tek kaynak 8 MiB/1 milyon token; proje
  4.096 dosya/128 MiB; runtime 10 milyon adım, C019 ile 500 çağrı, 1 milyon
  koleksiyon öğesi, 1.024 görev ve 16 MiB/100 bin çıktı olayı taşır. Veri
  dosyası 16 MiB bounded reader'dan geçer.
- **LSP:** 256 açık belge, 128 MiB toplam metin ve 8 MiB outbound mesaj.
  Reddedilen güncelleme önceki belgeyi değiştirmez; aşım S045 veya JSON-RPC
  `-32001` olur.
- **Kanıt:** Bellek kaynağı, çıktı taşması, görev grubu, sparse büyük dosya,
  açık belge ve outbound mesaj sınırları yedi yeni regresyondur. Toplam 513
  test, 149 etkin + 3 ayrılmış tanı ve 80 numaralı belge tazedir.
- **Açık kapsam:** Canlı değer/metin grafiğinin toplam heap muhasebesi,
  bağlantı kotası ve eski domain sabitlerinin tamamının profile taşınması
  B-025'in ikinci dilimidir.

## K-130 — Değer/metin heap'i ve bağlantılar da aynı zarfta (2 Eyl)

- **Sorun:** K-129 öğe ve çıktı sayısını sınırlıyordu; fakat tek bir metin
  dönüşümü, saklanan iç metinlerle büyüyen değer grafiği, görev ortamı klonları
  ve aynı süreçteki bağlantılar hâlâ ayrı bir toplam zarf taşımıyordu.
- **Karar:** Tek metin 16 MiB'tır. Ortam/list/sözlük yazımları, işlem
  parametreleri, gezme geçicisi ve görev snapshot'ları çalışma/istek başına
  iade edilmeyen yaklaşık 64 MiB saklama fişi tüketir. Bu muhafazakâr sayaç
  allocator profiler'ı değildir; fazla sayarak canlı grafiğe üst sınır olur.
- **Allocation sırası:** Birleştirme/değiştirme, HTML kaçışı, değer metni,
  keyfî hassasiyetli sayı/para, JSON ve CSV bütçeli büyür; bilinen taşma sonuç
  tahsisinden önce C024'tür.
  C023'ün eski anlamı değiştirilmedi, yeni olay append-only C024 aldı.
- **Ağ:** Outbound istek ve kabul edilmiş inbound soket aynı süreç-geneli 64
  RAII iznini kullanır. Her başarı/hata/erken red yolu izni Drop ile bırakır;
  outbound C018 nedeni, inbound 503 üretir.
- **Kanıt:** Metin büyümesi, saklanan değer zarfı, görev ortamı klonunun
  preflight reddi ve bağlantı izin iadesi dört yeni regresyondur. Envanter
  517 test, 150 etkin + 3 ayrılmış tanı, 80 numaralı belgedir.
- **Açık kapsam:** B-025'in son dilimi eski registry/tedarik/IO izi/oturum/LSP
  sabitlerini davranış değiştirmeden `KaynakSinirlari` içine taşıyacaktır.

## K-131 — Kaynak limitlerinin tek sayısal sahibi (2 Eyl)

- **Sorun:** K-129/K-130 ortak profili kurmuş olsa da HTTP/ağ, oturum, IO izi,
  LSP, paket/registry, tanı ve kalıcı dosya modülleri aynı değerleri yerel
  sayılarla sahiplenmeye devam ediyordu; değişiklikte sessiz drift mümkündü.
- **Karar:** `KaynakSinirlari` domain görünümleri bütün sayısal varsayılanların
  tek sahibidir. Mevcut public/private sabit adları yalnız bu profile bağlı
  geriye uyum alias'ıdır; çalışma davranışı ve sınır değerleri değişmedi.
  Bounded reader `kaynak_sinirlari/okuma.rs`, domain tipleri
  `kaynak_sinirlari/profiller.rs` sahibine ayrıldı.
- **Kanıt:** Mimari regresyon on bir tüketici modülün ortak profili kullandığını;
  kök/profil/okuma dosyalarının 260/300/120 satır bütçesinde kaldığını denetler.
  Envanter 518 test, 150 etkin + 3 ayrılmış tanı ve 80 numaralı belgedir.
- **Canlı inceleme bulgusu:** LSP outbound 8 MiB üstünde `-32001` üretir,
  fakat yanıt önce bütçesiz `String` olarak kurulup sonra ölçülür. Bu nedenle
  B-025 dürüstçe kapanmadı; K-132 üretim-sırası bütçesini bağlayacaktır.

## K-132 — LSP JSON'unu üretim sırasında bütçele (2 Eyl)

- **Sorun:** LSP outbound gövdesi 8 MiB üstünde `-32001` üretse de yanıt,
  rename düzenleme listesi ve diagnostics önce bütçesiz `String`/`Vec<String>`
  olarak kuruluyor; limit ancak pahalı tahsisten sonra ölçülüyordu.
- **Karar:** `lsp/cikti.rs` tek `SinirliJson` sahibidir. Ham, biçimli ve JSON
  kaçışlı her parça append öncesi merkezî 8 MiB bütçesini tüketir. Initialize,
  diagnostics, completion, hover, definition, rename, shutdown ve hata yolları
  aynı yazıcıdan geçer. Rename yalnız semantic aralık planını toplar; yeni
  metin ve düzenleme JSON'u birer birer yazılır.
- **Hata davranışı:** Kısmi gövde yayımlanmaz. Kimlikli taşma `-32001`,
  bildirim taşması bounded `window/logMessage` olur; dev kimlik hata zarfına
  sığmazsa `id:null` ile fail-closed geri dönülür.
- **Kanıt:** Sınırdaki append kabul/bir bayt fazlası red, JSON kaçış
  genişlemesi, taşmanın RPC hatasına dönüşmesi ve bütün outbound yolların
  yeniden ayrıştırılabilen/bütçe içi JSON üretmesi üç yeni regresyondur.
  Envanter 521 test, 150 etkin + 3 ayrılmış tanı ve 80 numaralı belgedir.
- **Sonuç:** B-025 ve V1-P0-31 kapandı. Sıradaki makine işi B-026
  cancellation-safety audit'idir.

## K-133 — Yan etki öncesi iptal kapıları (2 Eyl)

- **Sorun:** Blok/cümle girişindeki deadline denetimi ile gerçek IO çağrısı
  arasında argüman değerlendirme veya scheduler sıra verme zamanı geçebildi.
  Özellikle görev HTTP'si kalan süreyi sıra vermeden önce hesaplıyor; kardeş
  saati deadline'a taşısa bile adaptöre eski süreyle girebiliyordu.
- **Karar:** Çıktı/girdi, dosya, sunucu, yanıt/yönlendirme, çerez/oturum,
  eyleyici, CSRF, parola doğrulama, rastgelelik ve `eylem` transaction
  başlangıcı gerçek etkinin hemen önünde `son_tarihi_denetle` kapısından
  geçer. HTTP kalan süresi scheduler turundan sonra yeniden hesaplanır.
- **Kanıt:** Sanal saatli iki regresyon, deadline'ın dosya yazma kapısında
  dolduğunda dosyanın değişmediğini ve HTTP görevi sıra verdikten sonra
  dolduğunda adaptör çağrısının hiç başlamadığını doğrular. Envanter 523 test,
  150 etkin + 3 ayrılmış tanı ve 80 numaralı belgedir.
- **Audit sonucu:** Temp dosya/kilit/deadline/bütçe nöbetçilerinin `Drop`
  temizliği ve `eylem` rollback'i doğrulandı. B-026 kısmen kapalıdır; web
  isteğinin oturum mutation'ı ile henüz gönderilmemiş yanıtını birlikte
  commit/rollback eden yaşam döngüsü K-134'e kaldı.

## K-134 — Web isteği tek transaction yaşam döngüsüdür (2 Eyl)

- **Sorun:** Gerçek adaptör `yanıtını gönder` anında TCP'ye yazıyor, giriş/
  çıkış ve CSRF ise oturum deposunu hemen değiştiriyordu. Rota daha sonra
  timeout veya runtime hatası alırsa erken 200 yayımlanmış, yeni oturum kaydı
  çerez ulaşıp ulaşmadığından bağımsız kalmış olabiliyordu.
- **Karar:** `GirdiCikti` host-only request tamamla/geri-al kancaları kazandı.
  `yorumlayici/web_istek.rs` rota seçimi, güvenlik önsözü, taze ortam ve
  deadline yürütmesinin tek sahibidir. İlk yanıt/yönlendirme tamponlanır;
  session ve çerez mutation'ı yalnız rota başarıyla bitip gerçek socket yazımı
  eksiksiz tamamlanınca birlikte commit edilir. Deadline/runtime/socket hatası
  veya yanıtsız rota istek başı snapshot'ına döner.
- **Trace sınırı:** İki yaşam döngüsü kancası yeni kullanıcı IO'su değildir;
  `zee-io-1` şema-1'in 27 gözlenebilir işlemini değiştirmeden recorder iç
  adaptöre iletir.
- **Kanıt:** Hermetik timeout ve runtime hata regresyonları erken yanıt,
  giriş çerezi ve tahmin edilen yeni oturumun sızmadığını doğrular. Gerçek TCP
  testleri commit öncesi sıfır bayt ve socket yazma hatasında sıfır oturum
  kanıtıdır. Envanter 527 test, 150 etkin + 3 ayrılmış tanı ve 80 numaralı
  belgedir. B-026 kapandı.

## K-135 — Registry taşıma, cache ve kalıcı rollback zinciri (2 Eyl)

- **Sorun:** K-095 imza/metadata kararını byte dizileri üzerinde doğru
  veriyordu; fakat ağı, doğrulanmadan önce kullanılabilir cache'e yazmayı,
  süreç yeniden başladığında monoton geçmişi ve offline hit/miss'i yöneten
  çalışan bir istemci yoktu. Böylece B-029'un gerçek dünya sınırı açıktı.
- **Karar:** `registry/istemci.rs` tek güncelleme transaction'ını sahiplenir.
  `tasima.rs` yalnız yol taşımayan HTTPS origin, güvenli ASCII statik yol,
  redirect/proxy kapatma ve ortak DNS/IP korkuluklarını uygular. Timestamp
  bağından sürümlü snapshot, snapshot bağından sürümlü targets alınır; en çok
  64 ardışık çift-eşik root rotasyonu izlenir. Hedef URL'si adla değil SHA-256
  ile adreslenir.
- **Kalıcılık:** Tam root→metadata→targets→yayıncı zinciri geçmeden hiçbir
  nesne kullanılabilir cache'e girmez. Doğrulanan metadata ve dört hedef
  `nesneler/sha256/<özet>` altında salt-okunur tutulur. İlk root kimliği,
  etkin root, kabul zamanı ve rol sürüm+özetleri kanonik `durum-v1.json`da;
  immutable nesnelerden sonra atomik karşılaştır-ve-yaz ile yayımlanır.
  Yarışan bayat süreç yeni durumu ezemez; başarısız zincir durumu değiştirmez.
- **Offline ve hata:** Çevrimdışı kip ağ/duvar saati kullanmadan yalnız son
  kabul zamanında geçerli tam zinciri ve exact hedefi yeniden doğrular. Eksik,
  boyutu/özeti değişmiş ya da farklı root pinine ait cache P016'dır; ağ açıkken
  de bozuk nesne sessizce iyileştirilmez. P013/P014 güven/politika ayrımı
  korunur.
- **Kanıt:** Altı regresyon; doğrulama öncesi sıfır cache/durum, online→offline
  hit, bozuk nesne reddi, offline miss, süreçler arası rollback durumunun
  byte-byte korunması ve HTTPS/statik yol kapısını doğrular. Envanter 533 test,
  151 etkin + 3 ayrılmış tanı ve 80 numaralı belgedir. B-029 exact proje
  bildirimi/kilit/CLI entegrasyonu için kısmen açıktır.

## K-136 — Exact registry paketi proje sözleşmesine bağlandı (2 Eyl)

- **Sorun:** K-135 güvenilmeyen ağdan doğrulanmış byte'ı kalıcı cache'e kadar
  getiriyordu; fakat hangi registry/root kimliğinin projeye ait olduğu,
  `ad@X.Y.Z` seçiminin kilide nasıl taşınacağı ve kullanıcı komutlarının ne
  zaman ağ açabileceği henüz yürütülebilir proje sözleşmesi değildi.
- **Karar:** `proje.dil`; yol/sorgusuz HTTPS origin, pozitif ağ dışı root
  sürümü, `sha256:` root özeti ve exact `uzak_bağımlılıklar` alanlarını birlikte
  taşır. Eksik/bölünmüş/geçersiz yapı P017'dir. Yerel ve uzak paketler aynı
  kökenli grafikte ad, doğrudanlık, public ABI ve yetkinlik sınırına tabidir.
- **Kilit ve politika:** `proje.kilit` v3 ilk/etkin root ile bütün metadata
  sürüm+özetlerini, yayıncıyı, `.zep`/SBOM/provenance/yayın özetlerini,
  yanked durumunu ve kritik duyuruları sabitler. `--yanked-kabul` ve
  `--kritik-kabul` boş olmayan insan gerekçesi ister; karar exact root+paket
  kimliğine bağlı kilit kaydı olarak korunur.
- **Ağ ve kurulum:** `dil ekle ad@X.Y.Z` ile `dil kilitle` açıkça çevrimiçi,
  `--çevrimdışı` ağsızdır. `dil paketler` varsayılan ağsız, yalnız `--yenile`
  çevrimiçidir. Çalıştırma/denetleme/test/LSP sessiz ağ açmaz. Doğrulanmış
  `.zep`, proje-local `.zee/paketler/sha256/<özet>` altında görünmez geçicide
  açılır, exact ağaçla yeniden doğrulanır, atomik adlandırılır ve salt-okunur
  yapılır.
- **Atomiklik:** Uzak ekleme/çıkarma aday grafiği yazmadan önce bütünüyle
  çözer. Manifest ve kilit iki dosyalı geri alma sözleşmesiyle güncellenir;
  yarım aday görünür olmaz.
- **Kanıt:** Exact manifest/P017 olumluları ve yorum koruyan güncelleme, iki
  CLI seçenek testi, kritik kabul anahtarının güncel sıralı duyuru kümesine
  bağlanması ve gerçek imzalı `.zep`+root/timestamp/snapshot/targets zincirinin
  online hazırlanıp offline grafikte gerçek derlenmesi altı yeni regresyondur.
  Yeni kritik duyuru eski gerekçeyi kullanamaz; bozulmuş kurulu kaynak P016 ile
  reddedilir. Envanter 539 test,
  152 etkin + 3 ayrılmış tanıdır. B-029 ve V1-P1-07 kapandı.

## K-137 — Production web durumu süreçler arasında ortaktır (2 Eyl)

- **Sorun:** K-106 oturum kotasını, K-134 istek transaction'ını doğru
  kurmuştu; fakat production oturumu process belleğindeydi. Worker geçişi ve
  restart login'i kaybediyor, logout/revoke yayılmıyor, endpoint/CSRF ve
  CPU-pahalı Argon2id için ortak oran sınırı bulunmuyordu. Ayrıca loopback
  proxy arkasında socket eşinin `127.0.0.1` olması gerçek istemci kimliği
  değildi.
- **Karar:** `WebGuvenligi`, saklama ayrıntısını `Depo` sınırından tüketir.
  Deneysel kip süreç içi adaptörü korur; `--web-proxy` proje kökündeki
  `.zee/web-durumu-v1.json` kalıcı adaptörünü kullanır. Oturum mutation'ı ve
  oran sayacı süreçler arası kilit + eski-byte karşılaştırması + atomik replace
  CAS döngüsüdür. Bozuk şema, symlink, kaynak aşımı ve güvenle yönetilemeyen
  kapasite fail-closed 503'tür.
- **Kimlik ve oran:** Proxy istemcinin bütün proxy başlıklarını silip tek-hop
  `Forwarded: for=<IP>;proto=https;host=<host>` kurar. Runtime IP'yi
  `IpAddr` ile kanonikler; XFF kimlik değildir. İstemci+yöntem+sorgusuz path
  100/60 sn, CSRF 60/60 sn, Argon2id doğrulaması 5/300 sn ortak sabit
  penceredir. Altıncı parola denemesi Argon2id çalışmadan 429 olur; etkin sayaç
  tahliyesiyle eşik delinemaz.
- **Worker modeli:** Stage 0 process başına bilinçli tek worker'dır.
  Production concurrency'si aynı depoyu paylaşan N ayrı `dil` süreci ve
  `--web-worker-port` ile farklı loopback portlardan kurulur. Aynı process
  içinde thread-pool sözü verilmez; çok-hostlu harici backend ileriki
  adaptördür.
- **Kanıt:** İki gerçek CLI süreci A login→B authenticated GET, A restart,
  B logout→A revoke ve iki sürece dağıtılmış altıncı yanlış parola denemesinin
  429 olmasını uçtan uca doğrular. Bağımsız depo testleri restart/expiry,
  koşullu rollback, bozuk JSON/symlink, Unix 0700/0600 izinleri ve on threadde
  yüz artışın atomik eşiğini korur. Envanter 547 test, 152 etkin + 3 ayrılmış
  tanı ve 81 numaralı belgedir. B-046 kapandı.

## K-138 — LSP JSON-RPC sınırı protokol-kesindir (2 Eyl)

- **Sorun:** K-107 kaynak zarfını kapatmıştı fakat mini JSON parser sayıyı
  genel karakter toplama + `f64` ile çözüyor, duplicate alanı kabul ediyor ve
  bozuk JSON'u sessizce yutuyordu. JSON-RPC `id` yazılırken kesir/büyük sayı
  `i64`'e çevrilerek değişebiliyordu; sözdizim hatasıyla bozuk request zarfı
  aynı davranışı alıyordu.
- **Karar:** `lsp/json.rs` RFC 8259 sayısını durum makinesiyle doğrular ve
  kayıpsız özel lexeme olarak taşır. `NaN/Infinity`, kuralsız sayı ve Unicode
  kaçışından sonra aynı ada çıkan duplicate alan fail-closed reddedilir.
  Tek-nesne LSP profilinde UTF-8/sözdizimi `-32700`, bozuk JSON-RPC zarfı
  `-32600`, bilinmeyen method `-32601`, bozuk params `-32602`dir. Notification
  response üretmez; tam okunmuş UTF-8 dışı gövdeden sonra sunucu devam eder.
- **Mimari:** Ayrıştırıcı 300 satır, outbound yazıcı 120 satır bütçeli ayrı
  sahiplerdir. LSP kökü semantic dispatch'i taşır; sayı/Unicode/duplicate
  politikası köke geri alınamaz.
- **Kanıt:** RFC sayı olumlu/olumsuz ve `serde_json` differential korpusu,
  escaped duplicate alan, dört standart hata kodu, bildirim sessizliği,
  kayıpsız kesirli/çok büyük kimlik ve UTF-8 sonrası devam regresyonları
  eklendi. Gerçek ardışık çerçeve ve mimari sahiplik testiyle envanter 556
  test, 152 etkin + 3 ayrılmış tanı ve 82 numaralı belgedir. B-051 kapandı.

## K-139 — Web proxy origin'i tek kanonik güvenlik tipidir (2 Eyl)

- **Sorun:** Outbound allowlist `AgHedefi` ile sıkı DNS/IPv6/port semantiği
  taşırken `--web-proxy` daha gevşek, CLI'a özel `GuvenliOrigin` parser'ını
  kullanıyordu. Ham Host/Origin karşılaştırmaları varsayılan port ve kanonik
  kimliği tekilleştirmiyor; loopback güveni kabul edilen peer üzerinde ayrıca
  doğrulanmıyordu.
- **Karar:** CLI'a özel origin tipi kaldırıldı. `--web-proxy`, `Host`, tek-hop
  `Forwarded host` ve unsafe `Origin` aynı `AgHedefi` parser'ından geçer;
  yalnız HTTPS, geçerli ASCII DNS veya köşeli IPv6 ve 1–65535 port kabul edilir.
  DNS harfi ve varsayılan `:443` kanoniklenir. Listener sabit `127.0.0.1`e bind
  eder; production isteğinin socket peer'i ayrıca loopback değilse 403 döner.
- **Mimari:** Tek parser 100 satır bütçeli `yetkinlik/origin.rs` sahibindedir.
  Mimari test ikinci `GuvenliOrigin` tipinin, ortak kurucuların ve açık
  loopback bind+peer kapısının drift etmesini engeller.
- **Kanıt:** DNS harf farkı, açık varsayılan port, farklı port, IPv6, HTTP,
  kullanıcı bilgisi, yol, bozuk etiket/ayraç/port ile loopback ve dış peer
  olumluları/olumsuzları eklendi. Envanter 558 test, 152 etkin + 3 ayrılmış
  tanı ve 83 numaralı belgedir. B-052 kapandı.

## K-140 — HTTP isteği metinden önce byte framing kapısından geçer (2 Eyl)

- **Sorun:** Socket başlığını bulduktan sonra gevşek `str` satır/parça
  işlemleriyle çözmek bare-LF, obs-fold, target biçimi ve alan gramerini tek
  sözleşmede kapatmıyordu. Gövde `from_utf8_lossy` ile wire baytından farklı
  metne dönüşebiliyor; TE/CL kontrollerinin ayrı olması parser drift'i ve
  request-smuggling belirsizliği bırakıyordu.
- **Karar:** `http_istegi.rs` ham baytta yalnız CRLF, RFC token yöntem,
  origin-form hedef, HTTP/1.0/1.1, ASCII başlık ve tek rakamsal Content-Length
  kabul eder. TE, obs-fold, NUL, absolute/authority/asterisk-form, fragment,
  duplicate/bozuk CL ve exact olmayan ya da UTF-8 dışı gövde 400'dür. Başlık
  16 KiB'ta; gövde doğrulanmış CL sonrasında 64 KiB'ta kesilir. Pipelining ve
  chunked body V1 sözü değildir.
- **Mimari:** Parser 260 satır bütçeli library modülüdür; CLI socket deadline
  ve doğrulanmış isteğin Zee adaptasyonunu taşır. `String::from_utf8_lossy`
  geri dönemez.
- **Kanıt:** Yedi protokol testi, bir mimari sahiplik testi, beş kalıcı HTTP
  fuzz seed'i ve ayrı ham `&[u8]` libFuzzer hedefi eklendi. Envanter 566 test,
  152 etkin + 3 ayrılmış tanı ve 84 numaralı belgedir. B-053 kapandı.

## K-141 — Bootstrap bağımlılık zinciri kilitli ve offline kanıtlıdır (2 Eyl)

- **Sorun:** İki Cargo lock'u checksum taşısa da CI ana testte kilit hatasında
  kilitsiz çözümlemeye düşebiliyordu. Güncel advisory, lisans, wildcard,
  duplicate ve kaynak kökenini birlikte fail-closed denetleyen kapı yoktu;
  offline derleme geliştiricinin dolu Cargo cache'iyle karışabiliyordu.
- **Karar:** Compiler ve fuzz `publish = false` kalır. Sabit
  `cargo-deny 0.20.2`, dört hedefte iki grafiği push/PR ve günlük takvimde
  RustSec, izinli SPDX, ban ve yalnız crates.io kaynağı için `-D warnings` ile
  tarar. Advisory ignore boştur. `getrandom 0.2.17` ve `syn 2.0.119` yalnız
  exact+sürüm ve teknik gerekçeli geçiş istisnasıdır.
- **Tekrar üretim:** Bütün normal CI Cargo komutları `--locked` oldu. İki lock
  yalnız crates.io registry girdisi+64 küçük-hex SHA-256 kabul eder.
  `offline-vendor-denetle.sh` compiler+fuzz ağacını iki kez vendor'layıp sıralı
  yol+dosya manifestlerini eşitler; boş Cargo home ve ayrı target ile iki
  grafiği `--offline --locked` derler ve lock özetlerini yeniden doğrular.
- **Sınır:** Bağımlılık allowlist'i Zee'nin lisansını seçmez. Proje lisansı
  hukuk/topluluk kararı verilene kadar yayımlanamaz kalır; vendor ağacı Git'e
  alınmaz, release-time offline artefaktıdır.
- **Kanıt:** İki gerçek cargo-deny grafiği yeşil; offline kapı 85 paketi iki
  üretimde aynı SHA-256 manifestle ve boş cache derlemesiyle doğruladı. Dört
  statik regresyonla envanter 570 test, 152 etkin + 3 ayrılmış tanı ve 85
  numaralı belgedir. B-054/V1-P1-09 kapandı.

## K-142 — Playground WASM C ABI'si hasım hosta karşı kayıtlıdır (2 Eyl)

- **Sorun:** Eski C ABI host pointer/uzunluğunu `slice::from_raw_parts` ile
  doğrudan güvenli Rust dilimi sayıyor, invalid UTF-8'i sessiz boş girdiye
  çeviriyor ve yanlış/çift `Vec::from_raw_parts` bırakmasında allocator
  durumunu bozabiliyordu. Host sonuç başlığını okumadan toplam tahsisi
  doğrulayamıyordu.
- **Karar:** `dil ABI v2`; yalnız kayıtlı başlangıç pointer'ı+exact boy ve girdi
  türünü kabul eder, byte'ları çekirdekten önce sahipli kopyaya alır. Boş girdi
  yalnız `(null, 0)`, metin strict UTF-8'dir. ABI reddi sahipli
  `WASM ABI HATASI` sonucu; nihai tahsis yoksa null olur.
- **Sahiplik:** Sonuç toplamı kayıttan sorgulanır ve dört bayt önekle exact
  eşleşir. `bellek_birak` yalnız canlı başlangıç+exact boyda `1`; yanlış,
  yabancı ve çift çağrıda durumu değiştirmeden `0` döndürür. Sekiz tampon ve
  64 MiB canlı kayıt zarfı vardır. Türüne özgü giriş ön-bütçesi bu kararın
  ardından K-143/ADR-040 ile tamamlanan B-056'dır.
- **Host:** Şablon açılışta ABI sürümünü, tahsis ve linear-memory aralığını,
  sonuç kaydı+önek eşliğini ve fatal UTF-8'i doğrular; üç tamponu `finally`
  içinde bırakır. Genel C FFI veya kötü niyetli aynı-page JavaScript sandbox'ı
  sözü verilmez.
- **Kanıt:** Beş native regresyon; gerçek wasm32 ikilisinin Node round-trip,
  taşkın boy ve çift bırakma akışı; dört kalıcı byte seed ve gecelik hedef
  eklendi. İlk `wasm_abi` kampanyası 61 saniyede 1.745.134 çağrıyı ihlalsiz
  tamamladı. Envanter 575 test, 152 etkin + 3 ayrılmış tanı ve 86 numaralı
  belgedir. B-055/V1-P1-10 kapandı.

## K-143 — Playground girdisi sahipli tahsisten önce bütçelidir (2 Eyl)

- **Sorun:** Soru girdisi ayrı bir ürün bütçesi olmadan önce bütünüyle
  `Vec<String>` satırlarına çoğaltılıyor; tarayıcı UTF-8 byte dizisini JS
  heap'inde kurup WASM belleğine ikinci kez kopyalıyordu. Genel ABI tampon
  zarfı kaynak ile soru maliyetini ayırmıyordu.
- **Karar:** Merkezî `PlaygroundSinirlari`; 8 MiB kaynak, 1 MiB soru metni ve
  4.096 soru satırıdır. Native köprü byte/satır bütçesini satır tablosundan;
  ABI v3 byte bütçesini kayıtlı tamponu sahipli kopyaya almadan önce uygular.
  Sınır kabul, bir fazlası görünür `PLAYGROUND SINIR HATASI`dır.
- **Host:** Üç limit ABI v3'ten okunur. Kanonik HTML UTF-8 boyunu ara byte
  dizisi tahsis etmeden ve satırları `split` etmeden hesaplar; exact WASM
  tamponuna `TextEncoder.encodeInto` ile doğrudan yazar. Eski ABI v2 hostu
  bilinçli olarak uyumsuzdur.
- **Kanıt:** Kaynak/soru sınır+bir ve exact satır native regresyonları,
  allocation-order mimari testi, gerçek wasm32 Node matrisi ve kaynak+soru
  kipli beş kalıcı seed fuzzer'ı vardır. İlk kampanya 61 saniyede 1.709.869
  çağrıyı ihlalsiz tamamladı. Envanter 579 test, 152 etkin + 3 ayrılmış tanı
  ve 87 numaralı belgedir. B-056/V1-P1-11 kapandı.

## K-144 — Kritik işlev büyümesi incelenmiş eğilimle korunur (2 Eyl)

- **Sorun:** Dosya düzeyi faz bütçeleri yeniden birleşmeyi engellese de tek
  işlevin aynı dosya içinde satır ve karar yoğunluğu biriktirmesini göstermiyor;
  bütün işlevlere tek mutlak sınır koymak ise rol farklarını yok sayıp mekanik
  bölmeyi iyi tasarım sanabilirdi.
- **Karar:** Sabit Rust/Clippy zinciri üretim `lib`+`dil` işlevlerinde satır ve
  bilişsel karmaşıklığı `--force-warn` ile ölçer. 80 satır/12 karmaşıklık
  izlemeye girişidir. İlk incelemede 48 işlev `K-144/ADR-041` tabanına alındı.
  Satır artış payı tabanın %10'u (+8..+24), karmaşıklık payı %20'sidir
  (+2..+5); bunlar otomatik tasarım hükmü değil, inceleme tetikleyicisidir.
- **Trend/tazelik:** Yeni veya kayıp kritik işlev ve pay aşımı CI'ı durdurur.
  Küçülme tabanı otomatik aşağı çekmez. Deterministik Markdown raporunun
  kaynak ölçümünden tek byte sapması da hatadır; gerekçeli taban yenileme ile
  sıradan rapor yenileme ayrı komutlardır.
- **Kanıt:** Clippy JSON ölçümü, kararlı `yol::ad#sıra` kimliği, yinelenen
  yöntem, closure/araç dışlama, oran alt/üst sınırı, eşik ve yeni/kayıp
  senaryoları beş birim testiyle; CI kablolaması ayrı mimari testle korunur.
  Envanter 585 test, 152 etkin + 3 ayrılmış tanı ve 88 numaralı belgedir.
  B-035 kapandı; dil semantiği, tanı kataloğu, RFC ve normatif spec değişmedi.

## K-145 — Rust kaynak biçimi tek ve CI'da zorunludur (2 Eyl)

- **Sorun:** `cargo fmt --all -- --check`, 53 dosyada 349 fark bloğu ve 9.017
  satırlık diff çıktısı veriyordu. Parça parça temizlik bu borcu yeni özellik
  commitlerine karıştıracak, hard gate'i belirsiz süre erteleyecekti.
- **Karar:** Sabit Rust 1.93.1 `rustfmt` çıktısı bütün ağaçta tek mekanik
  dilimde uygulandı. Araç bileşeni toolchain ve üç platformlu CI'da açıkça
  kurulur; `cargo fmt --all -- --check` artık her push/PR'da zorunludur.
- **Bütçe etkisi:** Kanonik çok satırlı yazım sekiz fiziksel faz bütçesini
  büyüttü; değerler ADR-012'de eski→yeni olarak kaydedildi. Semantik ek yoktur.
  K-144 tabanı formatın ürettiği satır ölçüsüne `K-145/ADR-041 kanonik rustfmt
  tabanı` kaydıyla yeniden alındı ve 49 kritik işlevi kapsar.
- **Kanıt:** Biçim kapısı sıfır fark verir; 585 test, Clippy, release, rustdoc,
  wasm32/Node ve tedarik zinciri aynı davranışı korur. Envanter 89 numaralı
  belge ve 40 kabul ADR'dir. B-037 kapandı; dil semantiği, tanı kataloğu, RFC
  ve normatif spec değişmedi.

## K-146 — Her testin birincil fazı ve görünür blast-radius'u vardır (2 Eyl)

- **Sorun:** 585 yeşil vaka toplam güveni gösteriyor fakat parser değişikliğinin
  AST, semantic, LSP ve uçtan uca etkisini ayrı göstermiyordu. Kaynakta
  `#[test]` saymak, `cfg` koşullu ve Cargo'nun gerçekten ürettiği test
  hedeflerini platformda kesin temsil etmiyordu.
- **Karar:** `faz-test-matrisi-v1.tsv` lexer, parser, AST, resolver, type
  checker, typed HIR, morphology, runtime, IO, concurrency, web/security,
  HTTP, package, registry, supply-chain, LSP, WASM, CLI, project system,
  end-to-end ve mühendislik kapılarını tek tek sahiplenir. Bir gerçek test
  tam bir faza aittir; sonraki etki çoklu sayım yerine aşağı akış bağıdır.
- **Kapı:** Koşucu Cargo JSON'undan test executable'larını, libtest'ten gerçek
  vaka kimliklerini alır. Sahipsiz/yinelenen test, boş seçici, kayıp ilişki
  yolu ve bayat kanonik belge hatadır. Tier-1 işlerinin her biri count,
  pass/fail/ignored, duvar süresi, regression, fuzz ve conformance bağını
  job summary ile indirilebilir Markdown artefaktına yazar.
- **Sınır:** Süre bir correctness/performance eşiği değildir; tarihsel p50/p95
  işi B-040'ta kalır. Mevcut test kaynaklarının faz ilişkisi görünürdür fakat
  her düzeltilmiş bug için minimal `.dil` corpus zorunluluğu ardından
  B-039/K-147/ADR-044 ile ayrı kapı olarak tamamlandı.
- **Kanıt:** Altı koşucu birim testi selector/tek sahiplik/zorunlu faz/özet/
  Markdown kurallarını, ayrı mimari regresyon Tier-1 CI kablolamasını korur.
  Kaynak envanteri 592 test, 90 numaralı belge ve 41 kabul ADR'dir; B-038
  kapandı. Dil semantiği, tanı kataloğu, RFC ve spec değişmedi.

## K-147 — Düzeltilen bug küçük ve kalıcı bir Zee kaynağı bırakır (2 Eyl)

- **Sorun:** Faz matrisi bütün testleri sahipliyordu fakat geçmiş bir bug'ın
  K-kimliğini, en küçük kullanıcı kaynağını ve kesin tanı/span/exit/çıktı
  beklentisini tek veri kaydında taşımıyordu. Büyük Rust/golden testleri aynı
  davranışı örtseler de arızanın tarihi genel yeşil toplamda kaybolabiliyordu.
- **Karar:** `regression/v1.tsv` ile parser, checker, typed HIR, runtime,
  morphology, concurrency ve security klasörlerindeki 17 minimal `.dil` vaka
  birebir sahiplenir. Dokuz alan vaka+K-kimliği, faz, kip, tanı, kesin span,
  exit, sıralı stdout ve yolu taşır. Sahipsiz/yinelenen dosya, bozuk metadata,
  CR/tab/son-LF ihlali veya 4 KiB/32 dolu satır aşımı fail-closed'dur.
- **Gerçek faz:** Koşucu lexer/parser, kurtarmalı çoklu tanı, full compile,
  bağlı HIR invariantı, typed-HIR runtime ve kapalı yetkinlik yüzeylerini
  doğrudan çalıştırır. `calistir_baglanmis_io_kodla`, HIR programının
  `programı N ile bitir` sonucunu ham AST adaptörüne dönmeden korur.
- **Sürekli kural:** Yeni compiler bug düzeltmesi aynı committe fixture ve
  metadata satırı bırakır. Git-tabanlı CI koruğu geçmiş vaka+bug+yol üçlüsünü
  silmeyi veya yeniden kullanmayı reddeder. Korpus K-146 matrisinde ayrı 22.
  fazdır; ilgili üretim fazları onu aşağı akış etkisi olarak gösterir.
- **Kanıt ve sınır:** ADR-044 ve semantic korpus rehberi; ağaç/manifest şema
  testi ile 17 vakanın tanı+span+exit+stdout testi. Dil sözdizimi, tanı anlamı,
  RFC ve normatif spec değişmedi. Kaynak envanteri 595 test, 91 numaralı belge
  ve 42 kabul ADR'dir; B-039 kapandı. Sıradaki makine işi K-148 ile B-040
  performans tarihçesi ve trend artefaktlarıdır.

## K-148 — Performans tek medyan değil, karşılaştırılabilir dağılımdır (2 Eyl)

- **Sorun:** Eski `olcum` altı kaba iş yükünün yalnız medyanını terminale
  yazıyordu. Parse/checker/HIR ayrımı, p95 kuyruğu, ham örnekler, LSP yaşam
  döngüsü ve tepe bellek görünmüyor; sonuçlar elle belgeye aktarılıyordu.
- **Karar:** Release koşucusu iki ısınma ardından varsayılan 25 turla dokuz
  sabit yüzeyi ölçer. İlk v1 JSON ham örnek+min/max+p50/p95'i, ilk v1 TSV
  incelenmiş tarihsel tabanı taşıdı; K-152/ADR-049 bunları tam provenance'lı
  v2 şemasıyla değiştirdi. Şema,
  alan, birim, tur, yüzdelik, metadata ve kayıt/ölçüm tekilliği fail-closed'dur.
- **CI politikası:** Linux shared runner her koşuda JSON, Markdown ve birleşik
  TSV'yi job summary+90 günlük artefakta yazar. Gürültülü shared CI hard gate
  değildir. `--esik-yuzde` yalnız makinesi ve yükü sabit adanmış benchmark
  koşucusunda açıkça istendiğinde p95 ihlalini başarısız sürece dönüştürür.
- **İlk taban:** Apple M4 Pro/macOS arm64/Rust 1.93.1 üzerinde 25 turluk dokuz
  satır sürümlü tarihçeye girdi. Eski K-092 ve öncesi medyanlar farklı iş yükü
  ve şema olduklarından legacy not olarak korunur, yeni trende karıştırılmaz.
- **Kanıt ve sınır:** ADR-045, ölçüm/depo rehberleri, yedi koşucu birim testi,
  bir mimari CI/yüzey regresyonu ve gerçek JSON/Markdown/TSV üretimi. Kaynak
  envanteri 603 test, 92 numaralı belge ve 43 kabul ADR'dir; B-040/V1-P1-12
  kapandı. Dil sözdizimi, runtime anlamı, tanı kataloğu, RFC ve normatif spec
  değişmedi. Sıradaki makine işi K-149 bağımlılık yönü/katman mimarisi
  denetimidir.

## K-149 — Küçük dosya yetmez; bağımlılık yönü de korunur (2 Eyl)

- **Sorun:** Fiziksel modül ve işlev bütçeleri, küçük bir parser dosyasının
  semantic/runtime'a veya LSP'nin compiler iç geçişlerine doğrudan
  bağlanmasını göremiyordu. İlk graph, morfoloji→paket SHA-256 ve
  tedarik→runtime takvim olmak üzere iki gerçek ters sorumluluk gösterdi.
- **Temizlik:** Bağımlılıksız FIPS 180-4 SHA-256 temel `guvenlik` sahibine;
  Gregoryen gün↔tarih algoritması yeni temel `zaman` sahibine taşındı. Paket,
  registry, tedarik, web, IO izi ve morfoloji ortak özeti; runtime, CLI ve
  tedarik ortak zamanı tüketir. Eski runtime tarih yolu yeniden dışa
  aktarımla korunur.
- **Karar:** 35 production üst sahibi on katmana atanır.
  `katman-mimarisi-v1.tsv` her sahibin exact, sıralı doğrudan kenarını ve
  sorumluluğunu taşır. Yeni/kayıp sahip, eklenen/kaldırılan kenar veya izin
  dışı katman geçişi fixture güncellense dahi fail-closed'dur.
- **Tarama sınırı:** Yorum, iç içe blok yorumu, normal/byte/raw metin,
  karakter ve test-only öğe production graph'a katılmaz; hedefe özgü ürün
  yolları birleşik sayılır. `crate`/`dil` kök takma adıyla tarama gizlenemez.
- **Kanıt ve sınır:** ADR-046, katman/faz/depo rehberleri; sahip+kenar
  birebirliği, lexical ayrım/kök alias reddi ve yön matrisi için üç yeni test,
  taşınan zaman ilkeli için bir regresyon. Kaynak envanteri 607 test, 93
  numaralı belge ve 44 kabul ADR'dir; B-057/V1-P0-32 kapandı. Dil semantiği,
  tanılar, RFC ve normatif spec değişmedi. Bağımlılık-hazır makine backlog'u
  bitti; B-001/B-002 gerçek usability verisini bekler.

## K-150 — Açıklamasız dependency cycle kalamaz (2 Eyl)

- **Bulgu:** ADR-046 exact graph'ında üç SCC vardı:
  `tani ↔ kaynak_sinirlari`, `cozumleyici ↔ hir` ve
  `paket → registry → tedarik → paket`. Katman yönü aynı katman içindeki bu
  çevrimleri tek başına reddetmiyordu.
- **İki gerçek temizlik:** Tanı üst bütçesi bağımlılıksız
  `tani_politikasi` sahibine taşındı; tanı ve merkezî profil aynı değeri
  tüketirken tanı artık kaynak uygulamasına bağımlı değildir. `Tur`,
  `VeriTuru` ve `SozlukDegerTuru` private `semantic_model` sahibine taşındı;
  HIR checker'a değil ortak modele bağımlanır. `cozumleyici::Tur` public yolu
  yeniden dışa aktarımla korunur.
- **Kapı:** Exact graph Kosaraju SCC hesabından geçer. Yeni sahipler-arası SCC,
  artık bulunmayan allowlist kaydı, exact üye farkı veya dolmuş tarih kapıyı
  kırar. Geçici izin sıralı üyeler, en az 40 karakter gerekçe, ISO son tarih
  ve `K-nnn` kaldırma işi taşımak zorundadır.
- **Kalan görünür borç:** Paket/registry/tedarik SCC'si C001 ile yalnız K-160
  sahiplik ayrımına ve 1 Ekim 2026'ya kadar izinlidir. Açıklamasız çevrim
  sayısı sıfırdır. Envanter 609 test, 94 numaralı belge ve 45 kabul ADR'dir;
  B-058/V1-P0-33 kapandı. Grammar, runtime semantiği, tanı davranışı ve
  normatif spec değişmedi.
- **Yeni yol haritası:** Üçüncü dış incelemenin K-150–K-175 sırası backlog'a
  kanıt durumlarıyla işlendi. Makine hattında sıradaki iş K-151 GitHub Actions
  immutable SHA pinleme; insan hattı K-161/K-162 gerçek oturumlarıdır.

## K-151 — CI action kodu da dependency'dir (2 Eyl)

- **Bulgu:** Cargo lock/checksum ve offline vendor sabitken `ci.yml` ile
  `fuzz.yml`, checkout/cache/upload ve Rust toolchain action'larını `@v4` ya
  da `@stable` hareketli ref'lerinden çalıştırıyordu. Aynı Zee commit'i tag
  taşınırsa farklı üçüncü taraf kodu yürütebilirdi.
- **Doğrulama:** Resmî Git uzak ref'leri 2 Eylül 2026'da sorgulandı:
  checkout v4.4.0 `11d5960…`, cache v4.3.0 `0057852…`, upload-artifact
  v4.6.2 `ea165f8…`, rust-toolchain stable `4360b52…` commitlerine bağlıydı.
- **Karar:** Bütün workflow `uses:` değerleri tam 40 küçük-hex commit SHA'dır.
  `github-actions-pinleri-v1.tsv` action/sürüm/SHA/resmî kaynak kaydını exact
  tutar. Kapı workflow dizinini keşfeder; hareketli/kısa/kayıt dışı ref'i,
  workflow'lar arası farklı pini ve kullanılmayan kaydı reddeder.
- **Yenileme ve yetki:** Dependabot GitHub Actions ekosistemini haftalık PR'la
  izler; otomatik merge yoktur. Pin kaydı ve sürüm yorumu aynı incelemede
  güncellenir. Checkout `persist-credentials: false`, token yalnız
  `contents: read` taşır.
- **Kanıt:** ADR-048, tedarik rehberi ve bir supply-chain regresyonu. Envanter
  610 test, 95 numaralı belge ve 46 kabul ADR'dir; B-059/V1-P0-34 kapandı.
  Runner image hareketi K-169'un ayrı cross-platform release kanıtıdır.

## K-152 — Benchmark satırı checkout edilebilir olmalı (2 Eyl)

- **Bulgu:** K-148 tarihçesi `revizyon=K-148` diyordu; bu değer gerçek Git
  commit'i değildi ve milestone ile kaynak kimliğini karıştırıyordu. OS/RAM/
  build profili satırda yoktu. Bütün ölçümlerde `tur=25` görünmesine rağmen
  RSS gerçekte koşu sonunda tek `ru_maxrss` okumasıydı.
- **Şema:** JSON `zee-performans-2`, tarihçe
  `zee-performans-gecmisi-2` oldu. Her satır tam `git_sha`, ayrı `milestone`,
  `git_dirty=false`, platform+OS, CPU, fiziksel RAM, Rust, release profili ve
  ölçüm başına gerçek sample/warmup/sampling semantiğini zorunlu taşır.
- **Fail-closed sınır:** Kısa/sahte SHA, kirli Git ağacı, HEAD'den farklı SHA,
  eksik ortam, debug profil, sıfır örnek, tutarsız kayıt metadata'sı ve RSS'i
  çoklu tur gibi gösteren satır reddedilir. Kirli yerel duman raporu açıkça
  görünürdür fakat kalıcı TSV üretemez.
- **Göç:** K-148'in dokuz sayısı değiştirilmedi; tam
  `df737f643c4ee9c8525ce7e972660230e75f5f45` kaynak commit'ine, ayrı K-148
  milestone'una ve 24 GiB M4 Pro/macOS/Rust/release ortamına bağlandı. Sekiz
  süre metriği 25 örnek+2 ısınma; RSS 1 örnek+0 ısınmalı tek süreç-tepe
  görüntüsüdür.
- **Kanıt:** ADR-049, güncel ölçüm rehberi, yedi koşucu birim testi ve genişleyen
  mimari regresyon. Envanter 610 test, 96 numaralı belge ve 47 kabul ADR'dir;
  B-060 kapandı. Dil semantiği, grammar, tanılar, RFC ve normatif spec
  değişmedi. Sıradaki makine işi K-153 gerçek process→stdio LSP cold-start'tır.

## K-153 — LSP engine süresi editör cold-start'ı değildir (2–3 Eyl)

- **Bulgu:** `lsp_soguk` yalnız aynı süreçte `Sunucu::yeni`+initialize
  ölçüyordu. Process yükleme, stdio framing ve yanıt aktarımı dışarıdayken
  541 ns değerini editör açılış maliyeti gibi adlandırmak yanlıştı.
- **Ayrım:** Eski seri `lsp_engine_initialize` oldu. Yeni
  `lsp_process_cold_start`, saati gerçek `dillsp` spawn'ından önce başlatır;
  çerçeveli initialize isteğini piped stdin'e yazar ve stdout'tan tam `id=1`
  capabilities yanıtını okuyunca durdurur. Süreç cleanup'ı pencere dışındadır.
- **Fail-closed:** 8 KiB başlık/8 MiB gövde, UTF-8, Content-Length, kimlik ve
  capabilities kanıtı zorunludur. Yalnız process'in başlaması başarı değildir.
  Mevcut LSP workspace yüklemediğinden hayalî workspace metriği eklenmedi.
- **Kanıt:** Gerçek `olcum`→`dillsp` iki ikili entegrasyon testi, faz matrisi
  sahipliği ve CI'da açık release dillsp yolu. Exact temiz
  `a2693d6ec98d52b8e2e882b43ecaae682fcce48a` uygulama commit'inde iki ısınma
  ardından 25 örnek alındı: engine p50 542 ns/p95 625 ns; gerçek process
  cold-start p50 1,557 ms/p95 1,997 ms.
- **Kapanış:** V2 tarihçe tam SHA, ayrı K-153 milestone'u, temiz Git,
  macOS 26.6.2 (25G83), Apple M4 Pro, 24 GiB RAM, Rust 1.93.1, release ve
  gerçek 25+2 örnek metadata'sını taşır. K-153/B-061 kapandı. Envanter 611
  test, 97 numaralı belge ve 48 kabul ADR'dir. Grammar, runtime, tanılar,
  RFC ve normatif spec değişmedi.

## K-154 — LSP tam-metin değişikliği ölçeklenmiyor (3 Eyl)

- **Sınır:** `didChange` bugün bütün belge `String`ini değiştirip klonlar ve
  tam lexer/parser/resolver/checker/typed-HIR hattını yeniden kurar; belge
  sürümleri arasında incremental cache yoktur.
- **Ölçüm:** Açık `--lsp-olcek` 2k/5k/10k/20k tam-metin değişikliklerini iki
  ısınma+25 örnekle ölçer. Önceden sabitlenen p95 çizgileri 250/500/1000
  ms'dir; shared CI bunları hard gate değil gözlem artefaktı yapar.
- **Kanıt:** Exact temiz `59580cd0c0b2d66a1ff1f28e7e285bfa0858abab`
  uygulama commit'inde Apple M4 Pro release p95 sonuçları 167,281 ms /
  1.081,746 ms / 4.669,372 ms / 20.159,636 ms'dir. Üç çizgi de ilk kez 5k
  satırda aşılır ve büyüme süper-doğrusaldır.
- **Kapanış:** ADR-051, sürümlü tarihçe, rapor eşik testi ve CI kablosuyla
  K-154/B-062 kapandı. Optimizasyon bilinçli olarak sonraki tasarıma bırakıldı.

## K-155 — “Düzeldi” sözü exact kaynağa bağlanmalı (3 Eyl)

- **Eksik:** K-147 korpusu bug kimliği ve sonucu taşıyor ama düzeltme commit'i,
  introduced commit ve garanti sürümünü makine-okunur söylemiyordu.
- **Şema:** `regression/v2.tsv` her vakaya tam `fixed_by`, biliniyorsa tam
  `introduced_by` ve `guaranteed_since=0.8.0-dev` ekledi. 17 fixed commit Git
  tarihinden doğrulandı; minimal reproducer düzeltme anında bulunmadığı için
  introduced commit'ler tahmin edilmedi ve açık `-` bırakıldı.
- **Kapı:** Test SHA biçimini, commit varlığını ve ata yönünü denetler. Git
  koruğu v1→v2 göçünü okur; yayımlanmış kimlik/fixed/garanti yeniden yazılamaz.
  `introduced_by` yalnız `-`→kanıtlı ata SHA yönünde zenginleşebilir.
  İlk uygulama `compiler/src` commit başlığındaki fix/bug/düzeltme sözcüklerini
  kullanıyordu; K-155A bu atlanabilir sezgiyi yürürlükten kaldırdı.
- **Kapanış:** ADR-052 ve güncel bakım protokolüyle K-155/B-063 kapandı.
  Grammar, runtime, tanı anlamı, RFC ve normatif spec değişmedi.

## K-155A — Compiler değişikliği niyet sezgisine bırakılamaz (3 Eyl)

- **Dış denetim bulgusu:** K-155'in ilk koruğu commit başlığı regex'ine
  dayanıyordu; farklı sözcük veya sıradan bir başlık fixture zorunluluğunu
  atlayabiliyordu.
- **Kapı:** `1c73298…` sonrasındaki her `compiler/src` commit'i
  `docs/compiler-degisiklik-beyanlari-v1.tsv` içinde tam SHA ile tekil
  `semantic-bugfix`, `semantic-change` veya `maintenance` sınıfı ve en az 40
  karakter gerekçe taşır. Bugfix exact fixture, semantic değişiklik var olan
  normatif belge ister; commit mesajına bakılmaz.
- **Kanıt:** Geçici gerçek Git deposu düzeltme sözcüğü taşımayan beyansız
  kaynak commit'ini reddeder; exact beyan+fixture'ı kabul eder ve yayımlanmış
  provenance yeniden yazımını yine reddeder.
- **Kapanış:** ADR-053/B-064 ile denetimdeki bypass kapanmıştır. Grammar,
  runtime, tanı anlamı, RFC ve normatif spec değişmemiştir.

## K-176 — Bozuk form kodlaması veri olarak kabul edilemez (3 Eyl)

- **Sorun:** Eksik/hexadecimal olmayan `%xx` literal `%`e düşüyor; yüzde
  çözümünden çıkan geçersiz UTF-8 replacement karakteriyle sessizce
  değişiyordu. Uygulama istemcinin göndermediği bir metni görebiliyordu.
- **Karar:** Sorgu/form ad ve değerlerinde `+` boşluk, `%` tam iki hexadecimal
  hane ve sonuç exact UTF-8'dir. İhlal rota/CSRF iş mantığından önce 400'dür;
  kayıplı dönüşüm yoktur.
- **Kanıt:** Altı bozuk kaçış/UTF-8 girdisi ve rota gövdesinin çalışmadığını
  gösteren hedefli web testi hazırdır. Semantic korpusun `web` kipi exact
  isteği fixture yorumundan çalıştırabilir.
- **Kapanış:** `web` kipli `bozuk-form-kodlamasi` fixture'ı
  `fixed_by=32247c79321b5b350b18b15198a245776b22fc84` uygulama commit'ini
  gösterir ve aynı SHA compiler semantic bugfix beyanında bulunur. ADR-054 ve
  B-065 kapalıdır; duplicate alan politikası ayrı dilimdir.

## K-156 — Fuzz öğrenimi cache tahliyesiyle kaybolmamalı (3 Eyl)

- **Sorun:** LibFuzzer coverage artıran girdiyi korpusa yazsa da gecelik iş bu
  öğrenimi yalnız cache'te tutuyor, sadece crash'i artefakt yapıyordu. Cache
  tahliyesi crash üretmeyen değerli yolları sessizce silebilirdi.
- **Karar:** Dört hedefin koşu sonu korpusu `always()` ile 90 günlük ayrı
  artefakta gider. Şema-1 manifest kaynak commit, run/attempt, araç sürümleri
  ve her seed'in göreli yolu+SHA-256 özetini taşır; cache yalnız hızlandırmadır.
- **Kanıt:** Stable test workflow'daki dört hedef/always/upload/provenance
  bağını korur. Gerçek geçici artefakt doğrulayıcıdan geçer; seed byte'ı
  değiştirildiğinde SHA-256 kapısı reddeder.
- **Kapanış:** ADR-055/B-066 kapalıdır. Repo korpusuna terfi otomatik değildir;
  doğrulama, `cargo fuzz cmin`, stable replay ve insan review'u zorunludur.
  K-157 uzun RC fuzz/sanitizer/Miri kapısıyla ayrıca kapanmıştır.

## K-157 — Uzun fuzz RC kanıtı ölçülebilir olmalı (3 Eyl)

- **Karar:** Nightly smoke'tan ayrı haftalık/elle iş dört hedefi aynı commit'te
  60'ar dakika explicit AddressSanitizer ile çalıştırır. Crash, tek-girdi
  timeout'u veya sanitizer bulgusu bütün RC kapısını kırar; log, sonuç ve
  provenance'lı korpus 90 gün saklanır.
- **İlk taban:** `b75072beac1a54125f7cd76c51965accc4d9526f` üzerinde hedef
  başına 1.801 saniye koşuldu. Lexer/parser 13.034.402, morfoloji 19.622.858,
  HTTP 85.659.451 ve WASM ABI 18.472.853 olmak üzere toplam 136.789.564
  yürütme; sıfır crash, timeout ve AddressSanitizer bulgusu üretildi.
- **Miri:** Saf ondalık ve zaman çekirdeği 3/3 geçti. Ağ/TLS/süreç yüzeylerini
  Miri kapsamıymış gibi göstermiyoruz.
- **Kapanış:** ADR-056, RC rehberi, append-only exact çevre tarihçesi ve
  workflow regresyonuyla B-067/K-157 kapandı. Sıradaki makine işi K-158'dir.

## K-158 — Test adı değil gerçek çapraz kapsam görünmeli (3 Eyl)

- **Sorun:** Tekil birincil sahiplik test toplamlarını doğru tutuyor fakat LSP,
  playground, proje, golden ve semantic regression gruplarının yürüttüğü diğer
  fazları görünmez bırakıyordu. Aşağı akış grafiği gerçek test kanıtı değildir.
- **Karar:** `zee-faz-test-matrisi-2`, exact birincil seçiciye isteğe bağlı
  `secici>faz,faz` ek kapsamı bağlar. Bilinmeyen/kendi fazı, sahipsiz seçici,
  boş ve yinelenen bağ fail-closed reddedilir; sahiplik yine tam tektir.
- **Kanıt:** Birim testleri geçerli çapraz bağı kabul eder, bozuk bağları
  reddeder. Kanonik belge ve dinamik rapor her faz için birincil test
  gruplarını, çapraz kapsayan seçicileri ve mimari aşağı akışı ayrı gösterir.
- **Kapanış:** ADR-057/B-068/K-158 kapandı. Sırada K-159 public/internal
  facade ve SemVer sözleşmesi vardır.

## K-159 — Desteklenen API internal modüllerden ayrılmalı (3 Eyl)

- **Karar:** Rust gömme sözleşmesi `dil::api::v1` exact allowlist'idir. Kök
  legacy yollar bootstrap uyumluluğu için erişilebilir fakat `doc(hidden)`
  internal sınıfındadır ve SemVer sözü değildir.
- **Kapı:** Facade derleme/çalıştırma/tanı/biçim smoke'u, exact ihracat kümesi
  ve `api` dışındaki her kök public modülün internal işareti test edilir.
- **Politika:** v1 kırılmaz; uyumsuz söz v2 ile yan yana doğar, göç/deprecation
  sürüm notuna yazılır. B-069/K-159/ADR-058 kapandı; sırada K-160 vardır.

## K-160 — Paket sahipliği gerçek sınırlarla ayrılmalı (3 Eyl)

- **Sorun:** Paket çözümü, registry taşıması ve artefakt güveni birbirini
  çağırıyor; son production SCC ancak süreli C001 izniyle görünür tutuluyordu.
- **Karar:** Davranışsız veri sözleşmesi `paket_modeli`ne, çözüm kararları
  `paket`e, protokol/taşıma `registry`ye, imza/SBOM/provenance/kurulum
  `artefakt_dogrulama`ya ve üst seviye üretim akışı `yayin`a aittir. Model
  davranışa bağımlanmaz; verification paket/registry/yayın çağırmaz; registry
  artefaktı verification'a devreder; resolver taşıma ve imza ayrıntısını bilmez.
- **Kapı:** Exact katman fixture'ı fiziksel kenarları, ayrı sahiplik testi yasak
  geri kenarları korur. C001 silinmiştir; production SCC ve izin sayısı sıfırdır.
- **Kapanış:** B-070/K-160/ADR-059 kapandı ve CORE FREEZE başladı. Yeni compiler
  özelliği varsayılan olarak reddedilir; gerçek dogfood ihtiyacı kanıtlanmadıkça
  core genişletilmez.

## K-160A — Core freeze yalnız yazılı niyet olarak kalmamalı (3 Eyl)

- **Açık:** Semantic beyan kapısı bir feature'ı ADR/spec yoluyla kabul
  edebiliyor; gerçek dogfood talebini makinece zorunlu tutmuyordu.
- **Karar:** Her yeni compiler kaynak commit'i ikinci bir exact freeze beyanı
  taşır: maintenance, bugfix, security, correctness veya dogfood-change.
  Semantic feature yalnız son üç izinli değişiklik sınıfıyla eşleşebilir.
- **Dogfood kanıtı:** Ürün kimliği, K-işi, depo içi reproducer, etkilenen gerçek
  proje dosyası, en az 40 karakterlik minimalite gerekçesi ve ADR/spec/RFC
  birlikte zorunludur. “ADR yazıldı” tek başına feature izni değildir.
- **Kapı:** Geçici Git depo testi beyansız feature'ı, maintenance kaçışını,
  eksik provenance'ı ve geçmiş beyan yeniden yazımını reddeder. CI aynı koruğu
  Git tabanına karşı çalıştırır. B-071/V1-P0-35/K-160A kapandı.
- **CI temizliği:** Kapanışta sabit toolchain Clippy kapısını kıran iki karmaşık
  istek dönüş tipi adlandırıldı; faz matrisindeki bool→filter-map zinciri açık
  `filter`+`map` oldu. Bu maintenance dil/runtime davranışını değiştirmez ve
  yeni freeze manifestinin ilk gerçek commit beyanıyla korunur.
- **Dış denetim P1'i:** Alanların varlığı zorunlu olsa da birbirleriyle referans
  bütünlüğü henüz makinece kurulmaz. B-073 ürün root kaydı, gerçek K-işi,
  root-altı Zee dosyası ve karar belgesi referansını ilk dogfood kaynaklı
  compiler değişikliğinden önce zorunlu kılacak; K-163 başlangıcını engellemez.

---

## Sonraki adım

Korpus 10 öğrenci + 5 profesyonel usability oturumuna (Hafta 12 hedefi, erkeni
Hafta 2'de kağıt üstünde) sesli okutulacak; her kayıt için "doğal mı /
deterministik mi / öğrenilebilir mi / savunulabilir mi" dört soru süzgeci
işletilip durumlar güncellenecek. `AÇIK` kayıtlar ilgili RFC'lere taşınacak.
Makine hattında K-154 tam-metin ölçek eğrisini exact tabanla, K-155 semantic
regresyon provenance zincirini v2 manifestle ve K-155A bütün compiler kaynak
commit'lerini mesajdan bağımsız beyan kapısıyla, K-176 strict form decode
güvenlik açığını exact web fixture'ıyla ve K-156 cache dışı provenance'lı fuzz
korpusu artefaktıyla kapattı. K-157 dört hedefte 30'ar dakikalık explicit
AddressSanitizer kampanyasını toplam 136.789.564 yürütme ve sıfır bulguyla;
seçili Miri çekirdeğini 3/3 sonuçla kapattı. K-158 seçici düzeyi çoklu kapsamı
ve gerçek blast-radius raporunu kapattı. K-159 sürümlü facade ile SemVer
sınırını, K-160 gerçek paket sahipliği ayrımıyla son production SCC ve izin
borcunu kapattı. K-160A freeze'i executable yaptı. Sırada K-161/K-162 gerçek
insan kanıtı ve K-163 ilk gerçek Zee ürünü vardır.

### K-163 başladı — legacy panel/legacy Next.js yönetim paneli ilk saha dilimi — 3 Eylül 2026

- Kirli kullanıcı çalışma ağacına dokunulmadı. `legacy-panel` temiz HEAD'i
  `e950d3660367cd356530c542155784d38ae5d30d` üzerinden ayrı
  `codex/k-163-legacy-panel` worktree/dalına açıldı.
- İlk toplu ürün commit'i `43171b9`, `dogfood/k-163-legacy-panel` altında 137 satır
  Zee kaynağı, proje bildirimi, sürtünme günlüğü ve doğrulama kanıtı taşır.
- Dikey dilim duyuru listeleme, Argon2id yönetici girişi, rol, sunucu tarafı
  oturum, CSRF korumalı ekleme/silme ve çıkışı kapsar. `dil denetle` temiz,
  hermetik testler 2/2 ve gerçek TCP login/ekleme/silme yanıtları 303'tür.
- İlk dogfood bulguları: P011 morfoloji profili tanısı doğru tek satırlık
  düzeltmeyi verdi; `başlık/kayıt` ünsüz yumuşaması değişken ergonomisinde
  ölçülecek bir sürtünme oluşturdu. Bunlar compiler değişikliği açmadı.
- Satır dosyası ilk dikey dilimin açık geçici depolamasıdır. PostgreSQL,
  migration, medya ve template gereksinimleri gerçek kullanımda ölçülmeden
  yeni core özelliği kabul edilmeyecek. B-073 ilk dogfood kaynaklı compiler
  değişikliğinden önce açık zorunluluk olarak kalır.
- K-163 **DEVAM EDİYOR**: 500–1500 satır, daha geniş gerçek ürün yüzeyi ve
  süreli ergonomi/hata günlüğü tamamlanmadan kapanmaz.

### K-163 ikinci dilim — site ayarları ve birim ölçeği — 3 Eylül 2026

- Ürün commit'i `55c8985`, JSON tabanlı marka/e-posta/telefon/adres ayarını
  yetkili ve CSRF korumalı düzenleme akışına bağladı. Gerçek TCP provasında
  kaydetme ve varsayılanı geri yükleme 303 döndü; dört alan genel sayfada
  görünür oldu.
- Kaynak 213 satıra çıktı. HTTP/eylem orkestrasyonu 162 satır `ana.dil`, saf
  HTML üretimi tam public imzalı 51 satır `gorunum.dil` birimidir. Ana proje
  komutu birim testlerini birlikte buldu; 3/3 test ve biçim/denetim temizdir.
- K163-F007 zincirli `sözlük değeri + html güvenlisi` yazımının S015 verdiğini
  kaydetti. Değerin ara ada bağlanmasıyla mevcut dilde çözüldü; tek vaka ile
  compiler değişikliği açılmadı. Birim ayrımı ve ayar kaydı için mevcut Zee
  yüzeyi yeterli bulundu.

### K-163 üçüncü dilim — sayfa yaşam döngüsü — 3 Eylül 2026

- Ürün commit'i `cef5ae3`, kaynağı 495 satır ve üç sorumluluk birimine çıkardı.
  Slug doğrulama/benzersizlik, taslak→yayında geçişi, düzenleme, filtreleme,
  yayın görünürlüğü ve silme mevcut Zee ile tamamlandı.
- Gerçek TCP provasında oluşturma, yinelenen slug reddi, güncelleme ve silme
  303 döndü; taslak görünmedi, yayımlanan yeni slug'da göründü, filtre eşleşti
  ve silinen kayıt kayboldu. Makine kapıları 7/7 test, temiz denetim ve kanonik
  biçimdir.
- İlk prova son kayıt silindiğinde boş listenin CSV başlığını kaybettiğini,
  sonraki okumanın C015 verdiğini buldu. K163-F012 mevcut dilde boş durumda
  kanonik başlık yazarak kapandı ve hermetik lifecycle testine bağlandı.
- Düz JSON okuma yalnız tek sözlük olduğu için çok kayıtlı sayfa deposu CSV'ye
  taşındı. Önekli eşleşmiş rotada uygulamadan özel 404 gönderememe ve dosya
  tabanlı slug kontrolünün eşzamanlı unique constraint olmaması açık ürün
  sınırıdır; PostgreSQL değerlendirmesine taşındı.
- Zincirli dönüşüm/özellik koşulu aynı ailede üç gerçek kullanıma ulaştı.
  Önceden belirlenen 5–10 tekrar eşiği dolmadığı için compiler değişikliği
  açılmadı; B-073 hâlâ ilk dogfood core değişikliğinin ön koşuludur.

### B-073 kapandı — dogfood kanıtı referans bütünlüğü kazandı — 3 Eylül 2026

- İlk gerçek runtime eksiği olan PostgreSQL dilimine geçmeden önce CORE FREEZE
  metadata'sının kolayca alakasız mevcut dosyalarla doldurulabildiği P1 açıklık
  kapatıldı.
- `docs/dogfood-projeleri-v1.tsv` append-only ürün kaydı; tekil slug, repo içi
  kanıt kökü, exact harici ürün commit'i ve active/retired durumu taşır. İlk
  kayıt `legacy-panel` ürününü `cef5ae33b48264d9c271293d6746e7524f078c4a`
  provenance'ına bağlar; repo içindeki `dogfood/legacy-panel/proje.dil`
  bunun açıkça kanıt aynasıdır, çalışan ürünün yerine geçmez.
- Freeze koruğu dogfood ürününün kayıtlı ve etkin, K-numarasının backlog veya
  günlükte gerçek, etkilenen `.dil` dosyasının kayıtlı ürün kökü altında ve
  karar belgesinin K-işi ya da ürün kimliğine bağlı olmasını zorunlu tutar.
- Geçici Git regresyonu kayıtsız ürün, uydurma K-işi, kök dışı dosya, alakasız
  karar ve geçmiş beyan yeniden yazımını reddeder. macOS'un sistem Bash 3.2'si
  dahil çalışmak için associative-array gerektirmez.
- CI reproducer'ın ürün ihtiyacına semantik uygunluğunu kanıtladığını söylemez;
  bu hüküm insan review'unda kalır. B-073 kapandı; ilk gerçek dogfood kaynaklı
  compiler değişikliği için yönetişim önkoşulu artık hazırdır.
B-001/B-002 (yeni sırada K-161/K-162), gerçek 10 çocuk/öğrenci + 5 profesyonel
usability verisini bekler; bu kanıt gelmeden yeni syntax seçilmez.

### K-163 dördüncü dilim — PostgreSQL saha sınırı — 3 Eylül 2026

- **Ürün kanıtı:** `legacy-panel` ürün commit'i `a393128`, dosya tabanlı slug
  ön-kontrolünü gerçek PRIMARY KEY'e taşıdı.
  legacy panel uygulaması 492 Zee satırı, 12 satır manifest ve 6 satır migration ile
  510 satırlık dikey kanıttır; denetim temiz ve DB'siz testler 6/6'dır.
- **Dil/runtime kararı:** RFC-0026/ADR-060/spec-25 secretsiz exact loopback
  hedefi, ortam değişkeninden bağlantı, extended-query TEXT bind, C025
  SQLSTATE/constraint verisi, eylem transaction/savepoint'i ve dil göçür
  migration geçmişini tanımlar. Runtime modeli, PostgreSQL adaptörü ve CLI
  orkestrasyonu ayrı sahipliktedir.
- **Gerçek koşu:** PostgreSQL 16.11'de migration 1 apply→1 skip; uygulanmış
  byte değişince C026/exit 1. x'or-true-- slug'ı aynen saklandı; ikinci yazım
  23505 dalına girdi ve tek kayıt kaldı. İki INSERT'li başarısız Sonuç outer
  transaction'ı geri aldı; lifecycle yayın ve silmeyle sıfır kayda döndü.
- **Dürüst sınır:** Bu localhost sslmode=disable ve tek-worker kanıtıdır.
  Production TLS/pool, iki eşzamanlı uygulama bağlantısı, multi-process ve
  medya henüz kanıtlanmadı. K-163 bu nedenle devam eder.
- **Hedef ayrımı:** Gerçek WASM derleme kapısı yeniden çalıştırıldığında
  yayın/artefakt imzalama modüllerinin native bağımlılıklarının playground
  grafiğine sızdığı görüldü. Bu modüller native-only yapıldı; davranışsız paket
  modeli WASM'da serde türetimi olmadan kaldı. PostgreSQL adaptörü de aynı
  native sınırının dışına çıkmıyor.

### K-163 beşinci dilim — ilk dayanıklılık kırığı — 3 Eylül 2026

- `legacy-panel` ürün commit'i `43d04fc`, kaynağı 509 Zee satırı ve 7 hermetik
  teste çıkardı; 492 satırlık dördüncü dilimi exact bakım tabanı olarak
  modül/test/dokunulan dosya/bugfix/sürtünme/workaround/LSP alanlarıyla kaydetti.
- PostgreSQL 16.11'de öldürülmüş canlı bağlantı sonraki beş istekte yeniden
  kurulmadı. Veritabanındaki sentinel yalnız süreç restartı sonrası göründü.
  Buna karşılık connection limit 1 ile reddedilen ilk bağlantı, slot açılınca
  restart olmadan iyileşti. Geçici rol, limit ve sentinel deney sonunda silindi.
- Ürünün DB hatasını boş başarılı listeye çevirmesi mevcut Zee ile görünür
  “İçerik deposuna erişilemiyor” kartına dönüştürüldü. Beş gerçek istek ve
  statik görünüm testi bunu doğruladı. HTTP 200 yerine doğru 503 verme F014 ile,
  stale-client recovery ise F021 ile açık kaldı.
- Medya+DB için aynı eylemde iki kalıcı kaynağı yazma yasağı doğru korkuluktur;
  başarılı yaşam döngüsü için partial failure, yetim/dangling kayıt ve
  idempotent uzlaştırma matrisi sonuçtan önce sabitlendi. Core değişikliği henüz
  açılmadı.

### K-163 altıncı dilim — güvenli read recovery — 3 Eylül 2026

- `43d04fc` ile bulunan stale PostgreSQL client açığı, CORE FREEZE altında
  correctness değişikliği olarak ele alındı. Yalnız transaction dışı salt okuma,
  ilk sorgu hatasında sürücünün client'ı kapalı işaretlemesi koşuluyla eski
  client'ı atar; tek reconnect ve aynı parametreli SELECT'i tek tekrar uygular.
- `postgresql-recovery-v1.tsv` altı satırlı karar matrisi; transaction içi
  okuma, açık client SQL reddi, ikinci başarısızlık, write ve COMMIT'i retry
  dışı tutar. COMMIT bağlantı kaybı C025'te açıkça “sonuç belirsiz”dir.
- Gerçek PostgreSQL 16.11 provasında canlı backend sonlandırıldı. Sonraki ilk
  GET yeni backend PID'sine süreç restartı olmadan bağlandı ve sentinel kaydı
  gördü; sonraki dört okuma da başarılıydı. Aynı koşulda write POST'u otomatik
  tekrar etmedi ve veritabanında satır bırakmadı. Exact saha kaydı ürün
  deposunda `78cce11` commit'iyle sabitlendi.
- Dürüst açık sınır: write kaybı C021 ile uygulama sürecini sonlandırdı; henüz
  kontrollü 503'e dönüşmüyor. COMMIT cevabının kaybolduğu dar pencere gerçek
  enjeksiyonla üretilmedi; yalnız no-retry politikası ve belirsiz sonuç mesajı
  testlidir. Production pool/TLS, doğru HTTP statüsü ve availability açıktır.

### K-163 yedinci dilim — F027 write-path survival — 3 Eylül 2026

- Web isteğindeki C021 artık request transaction'ını geri alır, 503 üretir ve
  dinleme döngüsünü sonlandırmaz. CLI davranışı değişmeden C021 tanısıdır.
- PostgreSQL transaction başlangıç/tamamlama/geri alma hatasında client düşürülür
  ve yerel eylem/savepoint kaydı temizlenir. Başarısız eylem gövdesi veya write
  otomatik tekrar edilmez.
- Hermetik üç istek regresyonu ilk POST'u enjekte edilmiş C021 ile 503 yapar,
  izleyen GET'i 200 ve bağımsız POST'u 200 yapar; append kaydı yalnız bir kez
  oluşur. Bu process survival ile no-retry invariant'ını birlikte korur.
- Gerçek PostgreSQL 16.11 provasında backend PID 8140 öldürüldü. İlk write
  `0,000700 s` içinde 503 verdi ve satır sayısı 0 kaldı. Aynı worker'daki GET
  `0,005888 s` içinde yeni PID 8163'e bağlandı; bağımsız write `0,003010 s`
  içinde 303 verdi ve tam bir satır oluşturdu. Deney sonunda satır ve bağlantı
  temizlendi.
- Wire-level COMMIT ambiguity enjeksiyonu ayrı açık saha kanıtıdır; 503 sonucu
  işlemin uygulanmadığını iddia etmez ve otomatik tekrar önermez.
- Exact deney günlüğü ve temizlik `legacy-panel` ürün deposunda `00a659a`
  commit'iyle sabitlendi.

### K-163 dokuzuncu dilim — F029 medya uzlaştırma kırığı — 3 Eylül 2026

- Kayıtlı `legacy-panel` ürününün `b3cee9a` commit'i 690 Zee satırı, 4 modül ve
  9 hermetik testte medya metadata durum makinesini kurdu. DB ve dosya ayrı
  eylemlerdedir; dağıtık atomiklik iddiası yoktur.
- Normal PostgreSQL 16.11 akışı `hazır` oldu. Son `hazır` UPDATE'i trigger ile
  reddedildiğinde dosya ve `hazırlanıyor` metadata görünür kaldı; sonraki exact
  içerik uzlaştırması aynı kaydı `hazır` yaptı.
- Dosya hedefi dizinle çakıştırıldığında metadata `hazırlanıyor`, write retry'sız
  kaldı fakat C013 web worker'ını sonlandırdı. Bu saha reproducer'ı, C013'ün
  web'de güvenli 503 olup istek taslağını geri almasını ve worker'ın sonraki
  isteği kabul etmesini correctness gereği yaptı. CLI C013 değişmez.
- Binary upload/hash, fiziksel silme/rename ve otomatik orphan tarama F030 ile;
  production TLS/pool ve 1000+ LOC ölçümü K-163 içinde açık kalır.
- Zee `395b2e9` sonrası final ürün commit'i `29d30c8`, gerçek C013'ü 503 yaptı;
  aynı worker sağlık GET'inde 200 kaldı ve metadata `hatalı`ya uzlaştırıldı.
  Finalize reddiyle kalan dosya+metadata yeni process'te `hazır` oldu; aynı
  kodlu tekrar dosya SHA-256'sını değiştirmedi. Deney satırı, trigger'ı, dosyası
  ve bağlantısı sıfırlandı; F029 kapandı.

### K-163 onuncu dilim — F030 binary yaşam döngüsü — 3 Eylül 2026

- legacy panel gerçek binary gövde, akışlı özet, temp→final yayın, tombstone ve
  orphan tarama istedi. RFC-0027/ADR-061/spec-26 ile native adaptör exact
  `application/octet-stream` için 16 MiB'lık ayrı zarf açtı; gövde 16 KiB
  parçalarla `0600` temp dosyaya ve SHA-256'ya tek geçişte akar, rota yalnız
  göreli yol/hash/boyut görür.
- Dört dar, capability kontrollü dosya intrinsic'i eklendi: no-clobber atomik
  taşıma, idempotent silme, tek dizin listeleme ve akışlı SHA-256; beklenen
  arıza C013 kodlu `Hata` değeridir ve worker'ı düşürmez. Aynı eylemde
  PostgreSQL ve dosya yazımı yasağı korundu.
- Ürün 970 Zee LOC/4 modül/10 testte normal upload→ready→delete akışını ve
  temp, DB-hazırlama, rename, tombstone kesmelerinden restart yakınsamasını
  gerçek PG16.11 üzerinde kanıtladı; exact saha kaydı `38dff9f` ürün
  commit'indedir. Multipart, antivirüs ve nesne deposu açık sınır kaldı; F030
  kapandı.

### K-163 on birinci dilim — F031 production TLS ve sınırlı havuz — 3 Eylül 2026

- ADR-062/spec-25: proje manifesti secretsiz kanonik DNS/IP hedefi taşır, URL
  exact eşleşir, `hostaddr` ve örtük `prefer` reddedilir. `sslmode=require`
  yalnız bağlantı değişkenine bağlı PEM CA'yı güvenilir sayar, sistem köklerini
  kapatır, hostname ve en az TLS 1.2 doğrular.
- Worker başına 4 bağlantı, 2 sn checkout, 30 sn idle, 300 sn lifetime hedefi
  ve en çok 30 sn bakım çevrimi; her checkout sağlık kontrolünden geçer. Write
  ve COMMIT otomatik retry kazanmadı.
- Gerçek PG16.11 deneyi doğru CA/hostname, iki olumsuz sertifika vakası,
  exhaustion, stale replacement, idle/lifetime ve shutdown sınırlarını geçti;
  exact saha kaydı `977cd2a` ürün commit'indedir. Ana+fuzz lock'ları aynı
  zincire güncellendi; iki vendor üretimi eş özet verdi. Managed-provider
  rotasyonu ve çok-worker toplam bütçe tatbikatı K-169/K-173'e açık kaldı.

### K-163 kapanış — F032 sabit HTTP durumu ve 1000+ bakım skoru — 3 Eylül 2026

- F014'ün bulunamayan/taslak içerik için 200 workaround'u ile readiness
  ihtiyacı ADR-063'ü açtı: rota `<ifade> yanıtını <100..599 literal>
  durumuyla gönder` diyebilir; değişken/aralık dışı durum S037'dir, eski yanıt
  200 kalır. Dinamik status/header builder açılmadı.
- legacy panel gerçek TLS PostgreSQL kapatıldığında aynı worker'da readiness 503,
  liveness 200 verdi; backend dönüşünde readiness 200'e döndü. Eski 200
  workaround'u 404 ile emekli edildi.
- Ürün organik 1037 Zee LOC/5 modül/12 teste ulaştı; gerçek workspace LSP
  full-change p95 41,416 ms, 10 dogfood commit'inde dosya medyanı 5,5. Exact
  final ürün kanıtı `bb8e1ac`tır. K-163/V1-P0-36 kapandı; managed-provider/
  çok-worker tatbikatı K-169/K-173'e, içerik güvenliği K-170'e aktarıldı.

## K-177 — CI kapıları yerelde tam koşulmadan “yeşil” denmez (5 Eyl)

- **Bulgu:** 1 Eylül'den sonraki 126 commit uzak depoya itilmemişti; CI
  hiçbirini görmemişti. Bütün kapılar yerelde sırayla koşulduğunda tam test
  paketi, clippy, fmt, uyarısız derleme, fuzz derlemesi, wasm ABI v3, cargo-deny,
  conformance/semantic-regresyon/core-freeze korukları ve faz matrisi geçti;
  yalnız K-144/ADR-041 kritik işlev eğilim kapısı kırıktı. `istek_al` F030/F031
  dalgasında 282→342 satır (+60 > +24) ve karmaşıklık 25→35 (+10 > +5)
  büyümüş, `gocleri_uygula` 131 satırlık yeni kritik işlev olarak tabana
  girmeden doğmuş, `docs/islev-egilimi.md` bayat kalmıştı.
- **Karar:** Eşik, gerekçeli taban yerine bölmeyle karşılandı. `istek_al`
  yalnız kabul/bağlantı izni/son tarih orkestrasyonudur; başlık okuma
  (`istek_basliklarini_oku`), Content-Type/Length zarfı
  (`govde_zarfini_denetle`), binary akışlı gövde (`istek_govdesini_oku`) ve
  kimlik/oturum/oran kapısı (`web_istegini_baslat`) ayrı işlevlerdir. Ortak
  408 ve zaman aşımı sınıflandırması tek yardımcıdadır. `gocleri_uygula` dosya
  taramasını `goc_dosyalarini_topla` ve ad çözümünü `goc_surumunu_coz`
  işlevlerine bıraktı; DB transaction'ı değişmedi.
- **Davranış sözü:** HTTP durumları, mesajları, HEAD işareti, 16 KiB parça
  boyu, no-retry ve worker survival birebir korunur; web, çok süreçli web,
  HTTP framing, dosya yaşam döngüsü, PostgreSQL ve mimari testleri değişmeden
  geçer. Yeni kritik kayıtlar `istek_govdesini_oku` (79 satır/12) ve
  `web_istegini_baslat` (85 satır/6) bilinçli tabandadır; K-163 dalgasında pay
  içinde büyüyen yedi işlev de aynı incelemeyle yeni tabana alındı.
- **Ders:** Uzun yerel dalga sonunda kapılar tek tek yerelde koşulur; uzak
  CI görmediği sürece “üç platformda yeşil” yazılmaz. Bu iş semantic ve
  freeze beyanında `maintenance` sınıfıdır.
- **Düzeltme (6 Eyl, GB-023):** İlk gerçek push sonrası uzak CI saniyeler içinde
  düştü: dört action pini (checkout `11d5960…`, cache `0057852…`,
  upload-artifact `ea165f8…`, rust-toolchain `4360b52…`) upstream'de var
  olmayan SHA'lardı ve `kurulum-tatbikati.yml` adında tırnaksız `Unix: …`
  YAML'ı bozuyordu. Pinler etiketten doğrulanmış gerçek SHA'larla
  (checkout v7.0.1, upload-artifact v7.0.1, cache v6.1.0, rust-toolchain
  master 2026-09-03) değiştirildi; `github-actions-pinleri-v1.tsv` ve
  `tedarik_kapisi_testi` aynı committe güncellendi. "Yerelde yeşil" uzak
  workflow'un çözülebilirliğini kanıtlamaz; pin doğrulaması artık
  `gh api repos/<action>/commits/<sha>` ile yapılır.
- **Engel (6 Eyl 15:56):** Pinler düzeldikten sonra da `dil`/`tedarik` işleri
  adım koşmadan düşüyor; GitHub check-run notu: "The job was not started
  because recent account payments have failed or your spending limit needs
  to be increased" (merbay-erp hesabı, özel depo). Uzak CI, hesap sahibi
  faturalandırmayı düzeltene kadar hiçbir commit'i doğrulayamaz; Linux/Windows
  tatbikat, soak ve sürüm adayı kanıtları o güne kadar yerel kanıttır.

## K-167 — Uyumluluk sözü yazılı niyet değil, yürütülebilir kayıt olmalı (5 Eyl)

- **Bulgu:** Tanı (ADR-025), morfoloji (RFC-0018), ZEP (ADR-028), Rust API
  (ADR-058) ve WASM ABI (ADR-039) donuktu; kalıp kelimeleri, koşul yüklemleri
  ve CLI komutları yalnız golden korpus ve LSP listesiyle örtük korunuyordu.
  Kullanılmayan bir kelime golden'ı kırmadan silinebilirdi. Hiçbir yerde
  "ne zaman girdi, ne zaman ve hangi göç yoluyla kalkar" kaydı yoktu. Çalışma
  ağacı 126 commit boyunca `0.7.0` kimliği taşıdı; `dil sürüm`, LSP ve SBOM
  yayımlanmamış yüzeyi yayımlanmış sanıyordu. B-072 `tedarik` cephesi açıktı.
- **Karar:** RFC-0028 sekiz dondurulmuş yüzeyi, üç değişiklik sınıfını
  (ekleme/davranış/kaldırma) ve süreli deprecation protokolünü; spec/27
  ZORUNLU/YASAK kurallarını; ADR-064 makine kapısını tanımlar.
  `dil-yuzeyi-v1.tsv` 87 kalıp kelimesi, 17 koşul yüklemi, 24 CLI komutu
  (Türkçe+ASCII) ve exact biçim/profil/ABI/API/tanı kayıtlarını giriş
  sürümüyle taşır: 62 kelime, 16 yüklem ve 11 komut `0.7.0`; kalanı
  `0.8.0-dev`. `deprecation-kayitlari-v1.tsv` ardışık `DEP-NNN` ile S032/A004/
  C014 mezar taşlarını ve `dil::tedarik` kaldırmasını kaydeder. Desteklenen
  yüzeyde kaldırma duyurudan en az bir alt sürüm serisi sonradır; tanı ve iç
  yüzeyler süre şartı taşımaz. Kaldırılan kelime fixture'da mezar taşı kalır.
- **Sürüm kimliği:** Cargo, fuzz bağımlılığı ve iki kilit `0.8.0-dev`
  serisine çekildi; kapı çalışma ağacının en yüksek `v*` etiketinden büyük
  olmasını ister. Regresyon korpusunun `guaranteed_since=0.8.0-dev` sözüyle
  aynı seridir.
- **B-072:** `dil::tedarik` kaldırıldı (DEP-004); depo içi ve bilinen dış
  tüketicisi sıfırdı, facade zaten `doc(hidden)` internal sınıfındaydı.
  Kurulum katmanı `artefakt_dogrulama/kurulum.rs` altına taşındı; production
  sahip sayısı 37, `tedarik` adı katman graph'ında reddedilir.
- **Kanıt:** `uyumluluk_testi` fixture↔kaynak birebirliği, exact kayıt, şema/
  süre/ardışık kimlik, tanı mezar taşı çaprazı, kaldırılan iç modülün yokluğu,
  sürüm kimliği ve sentetik bozuk girdi reddi; `bagimlilik_cevrimi_testi`
  `tedarik` sahibinin yeniden doğamayacağını korur. Bu iş `maintenance`
  sınıfıdır: grammar, runtime, tanı ve Zee kaynak programı davranışı değişmedi.
  Edition alanının sözdizimi AÇIK RFC işidir; K-167/B-072/V1-P1-21 kapandı.

## K-171 — Belge düzeyi kanıt, madde düzeyi sürüklenmeyi gizler (5 Eyl)

- **Bulgu:** K-118 haritası her spec dosyasını test dosyalarına bağlıyordu;
  on maddelik bir bölüm tek testle "kanıtlı" görünebiliyor, madde metni
  değişince harita kırılmıyor, test işlevi silinince belge kanıtlı kalıyordu.
- **Karar:** ADR-065. Madde mekanik tanımlıdır: kod bloğu/tablo dışında
  büyük harfli ZORUNLU*/ZORUNDA*/YASAK*/TANIMLI*/AÇIK* taşıyan paragraf, liste
  öğesi ya da başlık; `AÇIK değil` normatif sayılır. Kimlik dosya adı +
  sadeleştirilmiş metnin FNV-1a parmak izidir. `spec-madde-kaniti-v1.tsv` her
  maddeyi `kanitli|kismi|acik` ve exact `<dosya>::<işlev>` seçicisiyle
  kaydeder; `spec_drift --denetle` kayıtsız/bayat madde, bayat özet, durum
  uyuşmazlığı, kayıp işlev ve bayat raporu reddeder.
- **İlk taban:** 169 madde — 151 kanıtlı, 16 kısmi, 2 açık. Kısmi liste
  gerçek boşluktur: S005/S007/T015/C005 doğrudan olumsuz vakası yok; UTF-8
  olmayan kaynak reddi, `__Host-` çerez nitelikleri, X-Zee-CSRF başlığı ve
  parametresiz public dönüş satırı doğrudan test edilmiyor; PostgreSQL
  sınır/TLS/NULL sütun vakaları gerçek sunucu istediği için saha testinde;
  sürüm kimliğinin CLI/LSP/SBOM eşitliği ve ilk DEP kaldırmasının tanı kanıtı
  henüz yok. Bu liste K-166/K-172 girdisidir.
- **Sınır:** RFC/ADR gerekçe belgesidir, belge düzeyi haritada kalır.
  Seçicinin maddeyi gerçekten kanıtladığı hükmü kod incelemesindedir; araç
  varlık, tazelik ve sınıf doğrular. Dil semantiği, tanı ve normatif metin
  değişmedi; K-171/V1-P1-22 kapandı.

## K-170 — "Açık kritik var mı" sorusunun makine cevabı olmalı (5 Eyl)

- **Bulgu:** Güvenlik kanıtı dört yerde dağınıktı: cargo-deny/vendor,
  günlük ve haftalık fuzz, web/ağ regresyonları ve K-105…K-176 inceleme
  bulguları yalnız günlük metninde. Sürüm öncesi "açık kritik/yüksek bulgu var
  mı" sorusunun tek makine-okunur cevabı, bildirim kanalı ve önem sözlüğü yoktu;
  K-163'ün multipart/içerik sınırı kayıtsızdı.
- **Karar:** ADR-066. `guvenlik-bulgulari-v1.tsv` ardışık `GB-NNN` kimlik,
  kaynak, önem, yüzey, durum, kapanış K-işi ve karar yolu taşır. Açık bulgu
  yalnız orta/düşük ve hedef işli; kapalı bulgu gerçek K-işine, kabul edilen
  sınır normatif spec/ADR'ye bağlı; kritik sınır kabul edilemez. Tek betik:
  `--surekli` (tedarik workflow'u; cargo-deny compiler+fuzz, fuzz derlemesi,
  kayıt ve tedarik testleri) ve `--surum-adayi` (temiz ağaç, exact HEAD için
  dört hedefli ≥1800 sn RC fuzz satırı, clippy, tam test, üç koruk). Kök
  `SECURITY.md` GitHub Security Advisories kanalını ve dört önem sınıfını
  tanımlar.
- **İlk taban:** 22 kayıt — 15 kapalı (GB-011 HTTP smuggling sınıfı tek
  kritik, K-140 ile kapalı), 4 kabul edilen sınır (OS sandbox değil, TLS
  deployment'ta, tek-host kalıcı depo, içerik güvenliği ürün sorumluluğu), 3
  açık düşük/orta test-kapsam boşluğu (K-171 drift listesinden; K-172/K-173
  hedefli). Açık kritik/yüksek sıfır.
- **Sınır:** Kapı bakım/işletim aracıdır; dil semantiği, tanı ve normatif
  metin değişmedi. K-170/V1-P1-23 kapandı.

## K-172 — Ürün sürtünmesi ürün deposunda kalırsa kanıt değildir (5 Eyl)

- **Bulgu:** K-163'ün F007…F032 sürtünmeleri ve `*-gereksinimi.dil`
  aynaları hiçbir testte derlenmiyordu; yalnız freeze koruğu dosya varlığına
  bakıyordu. Golden tasarım örneği, `regression/` düzeltilmiş bug taşır;
  gerçek ürünün reddedilen biçimi ve mevcut dildeki çözümü için yer yoktu.
  Günlükte F030–F032 dilim kayıtları da eksikti.
- **Karar:** ADR-067. `dogfood/korpus-v1.tsv` her vakayı ürün slug'ı,
  `K-NNN[/FNNN]` kaynak işi, `denetle|calistir` kipi, `basarili|basarisiz`
  beklentisi, tanı/çıktı ve sürtünme notuyla kaydeder. `dogfood/` altındaki
  her `.dil` (ürün `proje.dil` hariç) manifestte tam bir kez bulunur, etkin ürün
  kökü altındadır, ürünün `proje.dil` politikasıyla derlenir, hermetik IO ile
  koşar, kanonik biçimde ve `# ` sürtünme yorumuyla başlar.
- **İlk taban:** 10 vaka — dört gereksinim aynası derlenir; F007 zincirli
  `sözlük değeri + html güvenlisi` S015 ve ara ad çözümü; F012 boş tablonun
  csv metni → C015 ve kanonik başlık çözümü (0 kayıt); F030 eksik kaynak
  atomik taşıma başarısız `Sonuç`; F032 aralık dışı durum S037.
- **Yan kapanışlar:** Eksik F030/F031/F032 günlük dilimleri yazıldı. K-171
  drift listesinden iki güvenlik test boşluğu gerçek adaptör birim testiyle
  kapandı: X-Zee-CSRF başlığı+çoklu Content-Type reddi (GB-020) ve `__Host-`
  çerezinin Path/HttpOnly/SameSite/Max-Age/Secure nitelikleri ile Domain
  yokluğu (GB-021); spec/12 ve spec/26 maddeleri `kanitli`ye çekildi.
- **Sınır:** Korpus yalnız gerçek ürün sürtünmesinden büyür; dil semantiği,
  tanı ve normatif metin değişmedi. K-172/V1-P1-24 kapandı.

## K-168 — Derleyicinin kendisi de tekrar üretilebilir olmalı (6 Eyl)

- **Bulgu:** `.zep` yayını K-094'ten beri byte-byte tekrar üretilebilir ve
  imzalıydı; derleyici ikilisi içinse iki ortamın aynı çıktıyı verip vermediği
  hiç ölçülmemiş, SBOM/provenance/imza yoktu.
- **Deney:** Aynı commit iki bağımsız `git clone --local` ağacında
  `--remap-path-prefix` (klon→/zee, Cargo home→/cargo, sysroot→/rust) ve
  commit zamanı `SOURCE_DATE_EPOCH` ile `cargo build --locked --release` edildi;
  `dil` ve `dillsp` macOS arm64/rustc 1.93.1'de bayt-bayt eş çıktı.
- **Karar:** ADR-068. `scripts/surum-artefakti.sh` iki klon eşitliğini şart
  koşar; `surum_artefakti` bakım ikilisi SHA256SUMS, SPDX 3.0.1 SBOM
  (`Cargo.lock` bağımlılıkları `dependsOn`), SLSA v1 provenance
  (`ikiTemizKlonEsit`) ve `zee-surum-imza-v1` Ed25519 imzasını deterministik
  üretir/doğrular. `surum-adayi` workflow'u `v*` etiketinde ve elle önce
  güvenlik kapısını, sonra artefaktı koşar; `ZEE_SURUM_ANAHTARI` secret'ı
  varsa imzalar. `dil imzala` gibi kullanıcı komutu açılmadı (CORE FREEZE).
- **İlk kanıt** (`f2b703c` commit'i, yerel): `dil`
  `494a0749b3e26cb63fe033d65d2b4d62a63358289bcd1ec8779a4fdd618fbe49`, `dillsp`
  `24899c5d356982190fb18f7763de96e62c2db4c44b0513a8b5f5efa4f4010c78`; 161
  paketlik SBOM; deneme anahtarıyla imza üretildi ve doğrulandı.
- **Sınır:** Eşitlik aynı platform/toolchain içindir; Linux/macOS/Windows
  ayrı çift-klon kanıtı taşır. SLSA L2/L3, hosted builder ve HSM imzası vaat
  edilmez. Dil semantiği değişmedi; K-168/V1-P1-25 kapandı.

## K-173 — Tepe bellek sızıntıyı göstermez, eğilim gösterir (6 Eyl)

- **Bulgu:** K-148 koşucusu tek `ru_maxrss` tepe değeri ve 25 turluk süre
  ölçer; saatlerce açık editör oturumunun ya da sürekli derleyen sürecin
  bellek eğilimi hiç ölçülmemişti.
- **Karar:** ADR-069. `soak` ikilisi süre bütçesince golden korpusunu (birim
  yükleyicisiyle) derler, sabit programı yürütür ve gerçek `dillsp` sürecine
  içeriği değişen 2.000 satırlık `didChange` gönderip `publishDiagnostics`
  bekler; her 5 sn iki sürecin RSS'i `ps -o rss=` ile örneklenir. Isınma
  penceresi atılır; ısınma sonrası ilk/son pencere medyanı büyümesi hem %10
  hem 32 MiB'ı aşarsa kalır. `--gecmis` yalnız temiz ağaçtan exact SHA,
  platform, rustc, süre, pencere, dönem sayıları ve medyanlarla yazar.
  Haftalık `soak` workflow'u 30 dk koşar.
- **Duman koşusu** (macOS arm64, 45 sn/15 sn pencere): 282 derleme ve 282
  LSP dönemi; soak süreci 8.400→8.400 KiB (%0), dillsp 17.520→17.632 KiB
  (%1); GEÇTİ.
- **İlk 30 dakikalık taban** (`051ee9a`, temiz klon, macOS arm64, rustc
  1.93.1): 10.535 derleme ve 10.535 LSP dönemi; soak süreci 8.848→8.928 KiB
  (%1), dillsp 18.592→19.712 KiB (%7, +1,1 MiB); GEÇTİ. dillsp'nin %7'si
  sınır içindedir ama izlenir: sonraki koşuda büyüme sürerse tanı önbelleği
  incelenir.
- **Sınır:** Mutlak bellek bütçesi spec/24'tedir; süreler karar girdisi
  değildir; Windows'ta `ps` yok. Dil semantiği değişmedi; K-173/V1-P1-26
  kapandı.

## K-166 — “En sık hata” ölçülmeden tanı kalitesi iddia edilemez (6 Eyl)

- **Bulgu:** RFC-0010 her tanıya öneri, ADR-024 çoklu tanı ister; fakat
  acemi hatalarında işaretin doğru satırda olup olmadığı, önerinin varlığı ve
  tek hatanın kaç tanı doğurduğu ölçülmüyordu. Gerçek kullanıcı frekansı
  (K-161/K-162) yok; ölçülebilir vekil gerekti.
- **Karar:** ADR-070. `tani_kalitesi` ikilisi golden korpusuna 11
  deterministik acemi hatası uygular (girinti silme, sekme, kapanmayan tırnak,
  `=`, eksik `olsun`, ad yazımı, `print`, büyük harf, nokta ondalık, parantez,
  boş blok); sınıf = (operatör, ilk kod); en az 3 vakalı sınıflar frekansla en
  çok 50 taneye kadar kapıdadır. Ölçütler: öneri %100, işaret ±1 satır ≥ %90,
  gürültü medyan ≤ 2 ve tepe ≤ 4. İhlal yalnız ≥40 karakter gerekçeli ve K-işli
  istisnayla geçer; rapor bayatsa CI kırılır.
- **İlk ölçüm:** 244 vaka/14 sınıf, 6 ihlal: işlem/yapı/`göre` S007'sinde
  öneri %60–62; boş blok, girintisiz başlık, eksik `olsun` ve ad yazımında
  gürültü tepe 5–9 (`sayıyı al` satırı yanıltıcı S043 oturum tanısı, aynı
  tanımsız adın her kullanımda A001'i, başlığı bozuk işlemin çağrılarında
  “derleyici iç hatası olabilir” T016'sı).
- **Düzeltmeler** (semantic bugfix, ADR-024 §8–9): üç S007 sitesi öneri
  kazandı; gövde dışı parametre satırı S004 ile yol gösterir; çoklu tanı
  hattında A001/A003/A007 aynı kök için (ekli biçimler dahil) bir kez, düşen
  satırın baş sözü ve başarısız `olsun` tanımı kök neden sayılır, tanımlanamayan
  işlemin çağrılarında T016 bastırılır. Sonuç: 0 ihlal, 0 istisna; öneri %100,
  işaret %100, gürültü tepe ≤ 4. Geçerli programların davranışı, tek-tanılı
  derleme ve tanı kimlikleri değişmedi.
- **Sınır:** “En sık” sıralaması insan verisi gelene kadar korpus frekansıdır;
  kök tohumlama yalnız çoklu tanı görünümündedir. K-166/V1-P1-27 kapandı.

## K-169 — Kurulum da bir güvenlik sınırıdır (6 Eyl)

- **Bulgu:** K-168 artefaktı imzalı ve tekrar üretilebilirdi; fakat kurulum,
  kaldırma ve sürüm günü sırası yazılı değildi. `curl | sh` ya da elle kopya,
  doğrulanmamış ikiliyi PATH'e koyar ve kaldırırken yabancı dosyaya dokunabilir.
- **Karar:** ADR-071. `kur.sh`/`kur.ps1` yalnız `SHA256SUMS` ile doğrulanan
  `dil`/`dillsp` ikililerini kurar, var olan dosyayı ezmez, manifest
  (`kurulum-v1.tsv`: yol, SHA-256, kaynak Git SHA) yazar ve manifest varken
  ikinci kurulumu reddeder. `kaldir.sh`/`kaldir.ps1` yalnız manifestteki, özeti
  değişmemiş dosyaları siler (`--zorla` dışında). `kurulum-tatbikati`
  workflow'u Ubuntu/macOS/Windows'ta artefakt→kur→`dil sürüm`→kaldır koşar;
  `docs/surum-runbook.md` sürüm gününün bağlayıcı sırasıdır.
- **Yerel tatbikat** (macOS arm64, K-168 artefaktıyla): kurulum 2 ikili,
  `dil 0.8.0-dev …` çıktısı, ikinci kurulum reddi, değişmiş dosyada kaldırma
  reddi ve `--zorla` ile temiz kaldırma, oynanmış `dil` için “SHA-256
  uyuşmuyor” reddi. Aynı akış `kurulum_testi` ile her Unix CI koşusundadır.
- **Sınır:** Linux/Windows tatbikatı workflow kanıtıdır; paket yöneticisi
  formülü ve otomatik güncelleme V1 sözü değildir. K-169/V1-P1-28 kapandı;
  üçüncü incelemenin makine hattı tamamlandı.

## K-164 — İkinci gerçek ürün farklı iş yükünde: kanıt özeti (6 Eyl)

- **Bulgu:** Tek dogfood ürünü (legacy panel, web + PostgreSQL) dilin bir iş yüküne
  aşırı uyup uymadığını gösteremezdi. Depo kayıt defterleri (regresyon,
  güvenlik bulguları, spec maddeleri, dogfood korpusu, deprecation, soak,
  beyanlar) elle okunuyor; tek sayfalık makine üretimi özet yoktu.
- **Karar:** ADR-072. `dogfood/kanit-ozeti` depo içi ikinci üründür: toplu
  metin/veri işleme iş yükü (TSV → Markdown), web/DB/ağ yok; 10 birim, 19 birim
  testi; `docs/kanit-ozeti.md`'yi üretir ve `kanit_ozeti_testi` sayfayı gerçek
  kayıt defteri içerikleriyle hermetik koşup bayt bayt tazelik ve bağımsız Rust
  sayımıyla doğruluk ister. Korpus manifesti `proje` kipi kazandı: depo içi
  ürünün giriş klasörü tek vakayla kapsanır.
- **Sürtünmeler (K-164/F001–F016):** F001 test doğrulamasının solu postfix
  taşımaz (S016); F002 elmas birim içe alımı (`c→a`, `c→b→a`) yanlış A008;
  F003 çağrı argümanında `ile` birleştirmesi (S015); F004 `içermeli` listede
  (T022); F005 türü somutlaşmamış boş sözlük açık imzaya (T017); F006
  `başlığı al` parametresi "başlığ" kökünü bağlar (A001); F007 `payı al` → "pa";
  F008 `satır`/`satırlar` birlikteyken `satırlara` (A002); F009 proje kipinde
  dosya sınırı ürün kökü — depo-genel araç için okunabilir ek kök yok (C012);
  F010 listede sıra ile öğe erişimi yok (S015); F011 `\t` kaçışı yok (S040),
  ham sekme gömülür; F012 birim dosyasındaki tanı ana kaynağa göre satırla
  ve dosya adı olmadan raporlanıyordu; F013 iyelikli bileşik ad `-ndaki`
  kaynağı olamaz (A001); F014 postfix zinciri yok (S015); F015 `her önem için`
  örtük çoğul kaynağı sabit sıra listesi yerine sütuna bağladı; F016
  `dosyalara parçaların ilkini ekle` yapı alanı sanıldı (T028). F002 ve F012
  compiler düzeltmesi; diğerleri dilde çözüldü ve korpusa ret/çözüm çifti
  olarak girdi (F002/F007/F012/F015/F016 çift taşımaz: birim gerektirir ya da
  aynı tanı sınıfının tekrarıdır).
- **Compiler düzeltmeleri (dogfood-change, minimal):** (1) `dosyayi_coz`
  her tanımın TANIMLANDIĞI kökeni izler; aynı kökenli tanımın ikinci yoldan
  gelişi çakışma değildir, birim testleri kökeni başına bir kez alınır; farklı
  kökenli aynı ad A008 kalır. (2) `Tani.koken`, `Islem.koken`, `Test.koken`:
  birim ayrıştırma, sözleşme, gövde denetimi, çalışma ve test tanıları
  doğdukları kökenle etiketlenir; CLI alıntıyı birim dosyasından alır ve
  "Birim: … (satır N)" der; LSP tanıyı `kullan` satırına taşıyıp birim adı ve
  özgün satırı söyler; JSON kökenli tanıda `koken` alanı taşır, kökensiz tanı
  bayt bayt değişmez. Tanı kimlikleri ve geçerli program davranışı değişmedi.
- **Sınır:** Morfoloji profili `zee-tr-1` değişmedi; F006/F007/F008/F013 ad
  seçimi kılavuzuyla yaşar, `zee-tr-2` adayıdır. Ürün depo-genel olduğu için
  dosya kipinde koşar (F009). K-164/V1-P1-29 kapandı.

## K-165 — Aynı araç üç dilde: Zee–Rust–Go veri temelli karşılaştırma (6 Eyl)

- **Bulgu:** Zee'nin bir işi kaç satırda, kaç testle, ne sürede ve hangi
  sürtünmeyle yaptığı sayıyla söylenmiyordu.
- **Karar:** ADR-073. K-164'ün kanıt özeti aracı Rust
  (`dogfood/kanit-ozeti-karsilastirma/rust`) ve Go (`.../go`) ile yeniden
  yazıldı; üçü aynı sayfayı bayt bayt üretmek zorundadır
  (`dogfood_karsilastirma_testi`; Go yalnız araç zinciri varsa).
  `scripts/dogfood-karsilastirma.sh` temiz ağaçta exact SHA ile kaynak satırı,
  test sayısı, derleme/çalışma süresi medyanı, tepe RSS ve korpusa giren
  sürtünme vakasını `docs/dogfood-karsilastirma-v1.tsv`ye yazar; satır/test
  sayıları testte yeniden hesaplanır, süre/RSS kapı değildir.
- **Yorum kuralı:** belge üstünlük iddiası yazmaz; Zee'nin kaybettiği yerler
  (yorumlayıcı derle+yürüt süresi, F010 sıra erişimi, F011 sekme kaçışı,
  morfoloji ad kısıtları, F003/F014 ara ad zorunluluğu) açıkça listelenir ve
  backlog girdisidir. İlk kayıt `docs/dogfood-karsilastirma.md` içindedir.
- **Sınır:** Tek araç, tek makine; farklı iş yükü ve adanmış koşucu ölçümü
  V1 sözü değildir. K-165/V1-P1-30 kapandı.

## K-174 — V1 syntax freeze penceresi başladı (6 Eyl → 4 Ekim 2026)

- **Karar:** Makine ve ikinci ürün hattı bitince V1 syntax freeze takvimi
  ilan edildi: dört hafta boyunca kalıp, koşul yüklemi ve CLI komut yüzeyi
  değişmez. `docs/v1-syntax-freeze-v1.tsv` `dil-yuzeyi-v1.tsv` içindeki
  kalıp/koşul/komut satırlarının SHA-256'sını dondurur; `uyumluluk_testi`
  özeti birebir ister. Bilinçli değişiklik kaydı, tarihi ve K-işini aynı
  committe günceller ve pencereyi yeniden başlatır.
- **Sınır:** Pencere takvimle dolar; makine yalnız ihlali görür. K-161/K-162
  insan verisi çağrı yüzeyini değiştirirse pencere o karardan sonra yeniden
  başlar. K-174 kapanışı 4 Ekim 2026'dan önce ilan edilemez.

## Belge numarası benzersizlik kapısı (7 Eyl)

- **Bulgu:** Ana checkout'ta paralel bir çalışma kendi `spec/27-*.md`
  dosyasını taşıyordu; K-167'nin `spec/27-uyumluluk-ve-surumleme.md`
  dosyasıyla numara çakışması birleştirmede sessizce yan yana yaşayabilirdi.
- **Karar:** `dokuman_tazelik_testi::rfc_adr_ve_spec_numaralari_benzersizdir`
  aynı numaralı iki RFC/ADR/spec dosyasını doğrudan reddeder; numara kimliktir,
  indeks ve kanıt haritası ona bağlanır. İnsan hafızasına bırakılmaz.
- **Not:** Bu commit, GitHub faturalandırması düzeldiğinde uzak CI'ın
  koşacağı adaydır; o güne kadar HEAD'e yeni kod eklenmez.

## Yerel Linux CI aynası: HEAD'de üç kırık (8 Eyl)

- **Bağlam:** GitHub faturalandırma engeli sürdüğü için `62e5cc6` temiz
  klonu `rust:1.93.1-bookworm` (Debian 12, Linux aarch64) konteynerinde
  CI/tedarik/tatbikat zinciriyle birebir koşuldu. Üç koruk, uyarısız derleme,
  clippy, fmt, işlev eğilimi, spec drift, tanı kalitesi, K-164 kanıt özeti,
  fuzz derlemesi, wasm ABI v3 yeşil; üç kırık çıktı.
- **Bulgu 1 (her platform):** `mimari_sinir_testi::faz_test_matrisi_tier1_ci_raporundan_kopamaz`
  GB-023'ün v7.0.1 `upload-artifact` pinini değil eski v4.6.2 SHA'sını
  bekliyordu; GB-023 commit'inden sonra tam paket yerelde yeniden koşulmamıştı.
  K-177'nin dersi bir kez daha: kapı yerelde tam koşulmadan “yeşil” denmez.
  Pin `actions/upload-artifact` `v7.0.1` etiketinden doğrulandı
  (`043fb46d…`), test güncellendi.
- **Bulgu 2 (Linux aarch64 debug):** `ozyineleme_testi::fibonacci_cift_ozyineleme`
  2 MiB test iş parçacığında taştı; 4 MiB'da geçti. On düzeylik özyineleme için
  düzey başına ~200–400 KiB çerçeve demektir. Test, CLI ile aynı
  `calistirma_yigin_bayti` iş parçacığında koşar; asıl soru K-178'e açıldı:
  C019 koruğu 500 derinliği her platformda yığın bitmeden vermeyebilir.
- **Bulgu 3 (Linux aarch64):** `olcum` CPU adını yalnız `/proc/cpuinfo`
  `model name` alanından okuyordu; aarch64 çekirdeği bu alanı vermez, ölçüm
  provenance reddiyle düşüyordu. `Hardware` ve implementer/part yedeği eklendi.
- **Sınır:** Bu Linux aarch64'tür; ubuntu x86-64 ve Windows kanıtı yalnız uzak
  CI'dan gelir. Yerel koşu depoya artefakt yazmaz; aday commit bu düzeltmelerle
  ilerler, faturalandırma düzelince aynı commit'te uzak zincir koşulur.
- **Ek (aynı gece):** Beyan satırları eklenince `docs/kanit-ozeti.md` bayatladı;
  AGENTS.md'deki "kayıt defteri değişince sayfayı aynı committe yenile" kuralı
  atlanmıştı, ikinci Linux koşusu yakaladı. Sayfa yenilendi; aday commit
  bu belge düzeltmesiyle ilerler.

## K-178 — Derinlik sözü yığın rezervasyonuyla tutulur (9 Eyl)

- **Ölçüm:** Parametrik `düş` programı resmî CLI'da ikili aramayla ve 499
  derinlik için gereken en küçük yığın geçici bir koşumla ölçüldü. Debug:
  32 MiB'da en büyük başarılı derinlik 167, 499 için ≈97.185 KiB (düzey başına
  ~194 KiB). Release: 499 için ≈5.626 KiB (~11 KiB). macOS arm64 ve Linux
  aarch64 sonuçları KiB'ına kadar aynı; maliyet ISA'ya değil async durum
  makinesinin çerçevesine bağlı.
- **Bulgu:** spec/05 "sınır her platformda AYNIDIR, yığın taşmasıyla değil"
  der; debug CLI (`cargo run -- çalıştır`, CI'daki golden/dogfood adımları)
  167. düzeyde doğal taşmayla düşüyordu. Release CLI 499'u geçip 600'de C019
  veriyordu.
- **Karar:** `calistirma_yigin_bayti` 32 → 256 MiB (yalnız adres alanı
  rezervasyonu; fiziksel sayfa kullanılan derinlik kadar). Kaynak sınırı
  testi yığının `2 × 500 × 200 KiB` debug bütçesini taşımasını ister.
  Regresyon koşucusu her vakayı resmî yığında koşar; `derinlik_korkulugu` ve
  fibonacci testleri kendi 128 MiB'ı yerine resmî yığını kullanır; yeni
  `c019_sinirinin_altindaki_derinlik_resmi_yiginda_her_profilde_sigar` testi
  ve `regression/runtime/derinlik-499-resmi-yiginda.dil` vakası kapıda.
- **Sınır:** Çerçeve küçültme yapılmadı; tarayıcı (wasm, 16 MiB) hattı kendi
  playground sınırlarını taşır ve bu ölçümün dışındadır. Debug çerçevesi
  büyürse test düşer; K-040 dersi makineleşti. K-178 kapandı.

## K-179 — Üçüncü ürün: kelime avı ve sürtünme tekrarı (9 Eyl)

- **Amaç:** K-174 freeze içinde dile bir şey eklemeden, K-164'ün on altı
  sürtünmesinin bağımsız bir üründe tekrar edip etmediğini ölçmek. İş yükü
  önceki ikisinden farklı: etkileşimli CLI oyunu (stdin döngüsü, rastgele
  seçim, harf işleme, skor dosyası). `dogfood/kelime-avi`, 3 birim, 198
  kaynak satırı, 7 birim testi; `kelime_avi_testi` beş hermetik senaryo.
- **Yeni sürtünme (K-179/F001–F003):** F001 `her tahmin_harfi için` kaynağı
  "tahmin_harfilar" diye arandı — iyelik ekli döngü adının örtük çoğulu
  türetilmiyor (A003); F002 `tahmin_harflerindeki` çözülmedi — bu K-164/F013
  sınıfının tekrarıdır, yeni sayılmadı; F003 okunmuş metnin `satırları` yok,
  yapı alanı sanıldı (T028), `"\n" ile parçaları` ile çözüldü. F001 ve F003
  ret/çözüm çiftleri korpusta.
- **Tekrarlar:** K-164/F010 sıra ile öğe erişimi üç işlemde daha sayaç döngüsü
  istedi (iki üründe beş yer); F009 proje kipinde `../` C012 — sözlük ve skor
  dosyası giriş klasörüne alındı; F013 iyelikli `-ndeki`; F011 sekme kaçışı
  yokluğu skor ayracını `|` yaptı. Kılavuzla önceden önlenen: F001 (test
  satırı), F006/F007 (parametre kökü), F008 (tekil/çoğul), F014 (postfix
  zinciri).
- **Karar (ADR-074):** compiler değişikliği yok. İki bağımsız üründe tekrar
  eden F010 için K-180 tasarım maddesi açıldı (freeze sonrası RFC adayı);
  F001/F013 iyelik zinciri `zee-tr-2` morfoloji adayına eklendi. K-164'ün
  kökenli tanı düzeltmesi bu üründe ilk hatadan itibaren doğru dosya/satırı
  gösterdi. K-179 kapandı.

## K-165 ek — Linux aarch64 ölçüm satırı (9 Eyl)

- `scripts/dogfood-karsilastirma.sh 10`, `rust:1.93.1-bookworm` konteynerinde
  (go1.26.1 linux/arm64, K-179 ağacı `bc651d8`): Zee 114 ms, Rust 5 ms, Go
  7 ms; soğuk derleme Rust 3522 / Go 3519 ms; satır ve test sayıları macOS
  satırıyla aynı. Oran (~20–30×) platformdan bağımsız; Linux `ru_maxrss`
  tabanı RSS sütununu düzleştirdiğinden RSS karşılaştırması macOS satırında
  okunur (veri sayfasına not düşüldü).

## K-182 — Repo public: ilk gerçek Tier-1 koşusu ve üç bulgu (9 Eyl)

- **Olay:** Depo public yapılınca Actions kotası açıldı; `b172957` üzerinde
  `dil`, `tedarik`, `kurulum-tatbikati`, `soak` ve `compiler-fuzz` gerçekten
  koştu. Tatbikat üç Tier-1 platformda (kur → `dil sürüm` → kaldır) ve
  tedarik yeşil; `dil` macOS yeşil, ubuntu ve Windows kırmızı.
- **Windows:** `docs/faz-test-matrisi.md bayat`. `.gitattributes` yalnız
  `*.dil` için LF zorluyordu; autocrlf `.md`/`.tsv` dosyalarını CRLF indirdi,
  üretilen LF metinle bayt karşılaştırması düştü (kanıt özeti sayfası da aynı
  sınıfa girerdi). `* text=auto eol=lf` eklendi; HTTP/WASM fuzz korpusu
  `binary` kalır, indeks zaten LF olduğundan yeniden normalizasyon yok.
- **ubuntu / olcum:** "provenance alanlarını ister" hatası hangi alanın eksik
  olduğunu söylemiyordu; mesaj eksik alanları listeler, OS ve CPU için `uname`
  tabanlı gerçek yedekler eklendi. Kök neden bir sonraki koşuda mesajdan
  okunacak.
- **ubuntu / kalıcı rate-limit:** 10 yazar × 10 fsync'li artış, 5 ms
  yoklamalı ve adil olmayan kilitte 5 sn sınırını aştı ("kilit 5 saniye içinde
  alınamadı"). Test 4 × 5'e indirildi (20 > 5 eşiği; paralel atomiklik yine
  kanıtlanır); kilit adaleti ve yavaş disk bütçesi K-183'e açıldı, spec/08'in
  5 sn sözü değişmedi.
- **Sınır:** Bu üç düzeltme yerelde (macOS, Linux aarch64 konteyner) yeniden
  üretilemeyen platform bulgularıdır; kanıt yeni adayın uzak koşusudur.
- **Ek (aynı akşam, aday `aa220f8`):** LF düzeltmesi Windows'ta bayat
  denetimini geçirdi; sıradaki katman ortaya çıktı: cargo her çağrıda
  ikilileri `target/debug` altına yeniden uplift eder (yerelde ölçüldü: inode
  her `cargo test --no-run`/`cargo build`de değişir, `--profile dev` de
  değiştirmez) ve Windows çalışan `faz_test_matrisi.exe`yi sildirmez. Araç
  Windows'ta başlarken kendi dosyasını `.exe.old`a yeniden adlandırır (çalışan
  .exe yeniden adlandırılabilir); cargo boşalan yola yazar. İç `cargo test`
  çağrıları `--profile dev` ile `cargo run`ın artefaktlarını paylaşır. macOS'ta
  imza oynama testi 1/256 olasılıkla kendiliğinden düşüyordu (imza "00" ile
  başlarsa "00" ile bozma bozmaz); ilk bayt XOR 0xff ile her zaman değişir.
  Windows kanıtı yalnız uzak koşudur.
- **Ek (`37e430c`, Windows ilk tam test koşusu):** Kendini kenara alma
  çalıştı; Windows faz matrisini ilk kez uçtan uca koştu ve beş kırık verdi.
  (1) `okuyucu_yalniz_eski_ya_da_yeni_butunu_gorur`: `ReplaceFileW` iki
  yeniden adlandırma arasında hedefi yok gösteriyor, eşzamanlı okuyucu NotFound
  aldı — resmî okuma yolu Windows'ta en çok 25×2 ms yeniden dener, test ürün
  yolunu kullanır, spec/08'e not düştü (semantic-change/correctness beyanı).
  (2) `son_kira_birakilinca_kontrollu_kapanis_baglantiyi_kapatir`: kapanış
  r2d2 iş parçacığında tamamlanıyor, Windows'ta hemen görünmedi; test 2 sn'ye
  kadar bekler. (3–5) Core freeze / semantic regresyon koruğu ve fuzz artefakt
  doğrulayıcısı bash betiği testleri Windows Git Bash'te düştü; koruklar CI'da
  yalnız ubuntu'da koşar, testler `cfg(unix)` oldu — Windows koruk hostu
  değildir. macOS `37e430c`'de yeşil (imza testi düzeltmesi doğrulandı), ubuntu
  `aa220f8`'den beri yeşil.
- **Kapanış (`7d8d985`, 10 Eyl 00:xx):** `dil` workflow'u ubuntu, macOS ve
  Windows'ta ilk kez birlikte yeşil. Windows'un son iki katmanı clippy'ydi:
  registry testinde `set_readonly(false)` (Windows'ta tek bayrak; allow +
  gerekçe) ve yalnız Unix testlerinin kullandığı yardımcı/içe alımların
  Windows'ta ölü kod olması (`cfg(unix)`). Ders: platforma kapılı test
  yazınca yardımcıları ve içe alımları da kapıla; Windows'a çapraz clippy
  `ring` için mingw istediğinden yerelde koşturulamadı, kanıt uzak koşudur.
  Tedarik her adayda yeşil. K-182 kapandı; K-183 (kilit adaleti) açık.
- **K-183 verisi (`e1e44c4`, ubuntu):** kod `7d8d985` ile aynıyken
  `iki_yazar_satir_kaybetmez` (2 × 40 fsync'li ekleme) "kilit 5 saniye içinde
  alınamadı" ile düştü: kilidi ardışık yeniden alan yazar, 5 ms yoklayan
  diğerini yavaş diskte 5 sn boyunca dışarıda bırakabiliyor. Bu bir yazar
  açlığıdır, yalnız disk hızı değil. Test 2 × 12'ye indirildi (kayıpsızlık
  yine kanıtlanır); adil kilit (bekleyen önceliği / bloklayan flock + zaman
  aşımı) K-183'ün tasarım işi olarak kaldı, spec/08 5 sn sözü değişmedi.

## K-183 — Bekleyen yazar yoklamaz, kuyrukta bloklanır (10 Eyl)

- **Bulgu:** İlk Tier-1 koşuları aynı sınıfta iki flake verdi (10×10
  rate-limit, 2×40 ekleme): kilidi ardışık yeniden alan yazar, 5 ms yoklayan
  diğerini ubuntu'nun yavaş diskinde 5 sn dışarıda bıraktı. Testleri
  küçültmek açlığı gizliyordu.
- **Karar (ADR-075):** hızlı yol `LOCK_NB` aynı; kilit doluysa yardımcı iş
  parçacığı bloklayan `flock(LOCK_EX)`/`LockFileEx` ile çekirdek kuyruğuna
  girer, çağıran 5 sn kanaldan bekler; süre dolunca aynı C013, geç gelen kilit
  anında bırakılır. spec/08'e tek cümle eklendi: bekleyen aç bırakılamaz.
- **Kanıt:** `iki_yazar_satir_kaybetmez` 2×40'a döndü; yeni
  `kilidi_ardisik_yeniden_alan_yazar_bekleyeni_ac_birakmaz` A'nın 120 ardışık
  eklemesinde B'nin tek eklemesini 2 sn içinde ister (macOS'ta ~ms). Platform
  katmanı `kalici_dosya/platform.rs`e taşındı (850 satır bütçesi).
- **Sınır:** Çekirdek kuyruğu katı FIFO sözü vermez; kanıt ölçülen üst
  sınırdır. Windows/ubuntu kanıtı uzak koşudur. K-183 kapandı.

## K-180 — RFC-0029 taslağı: sıra ile öğe erişimi (10 Eyl)

- İki bağımsız üründe beş sayaç döngüsü (K-164/F010 ×2, K-179 ×3) ADR-074
  kuralıyla tasarım maddesi oldu. RFC-0029 sorunu kanıtla, üç Türkçe yüzey
  adayını (`3. öğesi`, `üçüncü öğesi`, `sıra. öğesi`), anlamı (1 tabanlı,
  kopya, aralık dışı çalışma hatası, `almayı dene`) ve önden bağlı seçim
  ölçütlerini (K-161/K-162 kartı, spec/20 katmanı, morfoloji, conformance)
  yazar. Freeze içinde uygulama yok; karar 4 Ekim sonrası RFC-0006 ile aynı
  oturumda. K-180 açık kalır, taslak yazıldı.
- **Ek (10 Eyl öğleden sonra):** Usability kitine K-180 sıra erişimi kartı
  eklendi (serbest üretim, kör tercih, 0/1 taban sorusu; 15'te 10 / 12
  eşiği) — K-016/K-093 protokollerine dokunmadan 3 dakikalık ek adım.
  Backlog "bir sonraki somut kapı" paragrafı K-178…K-183 ve Tier-1 CI
  durumuyla güncellendi.

## K-184 — Public depo güvenliği (12 Eylül 2026)

Public görünürlük kullanıcı tercihidir; değiştirilmedi. Güncel kaynak bb58b1e
üzerinden SECURITY tutarsızlığı, IO izinin izinleri ve CI sır taraması ele alındı.
Genel atomik yazıcı metadata sözü korunarak yalnız CLI izine özel yazıcı eklendi.
Katman sahibi kalici_dosya, mevcut bağımlılık kenarları ve facade değişmedi.
Grammar/tanı/profil değişmediğinden hata kataloğu, dil yüzeyi ve RFC/ADR indekslerine
satır eklenmedi. Master plan ve v1 kapıları aynı kapsamı korur; yeni dil kapasitesi
veya release sertifikası iddia edilmez. Test kanıtı io_izi_cli_testi, spec/21,
ADR-026 ve GB-024/025 kaydındadır. Otomatik maskeleme replay'i bozacağından
paylaşım için sentetik kayıt ve CI'a iz koymama sınırı belgelendi.

## K-185 — Doğrulanmış oturum bilgisi rota ortamında (29 Eylül 2026)

- **Ürün bulgusu:** Zee ERP tenant bağlamını PostgreSQL RLS'e güvenle bağlamak
  için oturumdaki kullanıcı kimliğine ihtiyaç duydu; mevcut dil kullanıcı ve
  rolü sunucuda tutuyor fakat rota gövdesine açmıyordu.
- **Karar (ADR-076):** Rotalarda `oturum` adlı `Metin` sözlüğü vardır. Geçerli
  kimlikli oturum `kullanıcı` ve `rol` anahtarlarını taşır; anonim istekte
  sözlük boştur. Kaynak yalnız doğrulanmış sunucu kaydıdır, tarayıcı girdisi
  olamaz; oturum sırrı ve CSRF uygulamaya açılmaz.
- **Kanıt:** Zee ERP exact ilk commit'i ve minimal reproducer dogfood kaydına
  alındı. Adaptör testi sahte iç çerezi gerçek sunucu değeriyle ezer; kapsam
  testi `oturum` adının rota dışında A001 verdiğini sabitler.
- **Sınır:** Özel claim, tenant kimliği ve yeni grammar eklenmedi. Tenant
  eşlemesi ERP'nin PostgreSQL güven sınırında kalır. K-185 ve GB-026 kapandı.

## K-186 — Request-bound PostgreSQL tenant bağlamı (29 Eylül 2026)

- **Ürün bulgusu:** K-185 güvenilir kullanıcıyı açtı; ancak her ERP sorgusunda
  aynı leased bağlantıya RLS tenant bağlamını kurmak uygulamaya bırakılırsa
  unutulabilir, istemci girdisine kayabilir veya havuz lease'ine sızabilir.
- **Karar (ADR-077):** Proje dar `şema.işlev` resolver'ı bildirir. Korumalı
  rotada doğrulanmış kullanıcı bind edilir, dönen UUID transaction-local
  `app.tenant_id` olur. Eylemler savepoint; public rota bağlamsızdır.
- **Kanıt:** Zee ERP dogfood reproducer'ı ve proje bildirimi yeni alanı taşır;
  parser saldırgan SQL adlarını reddeder. Gerçek PG16 kanıtı ürün Git2
  workflow'unda login → RLS panel → logout ve çapraz tenant reddini ölçer.
- **Sınır:** Genel SQL identifier, istemci tenant seçimi veya yeni Zee grammar
  açılmadı. Resolver yetkileri ve sabit search_path ürün migration'ındadır.

## K-188 — ERP oturum listesi ve tekil iptal (30 Eylül 2026)

- **Ürün bulgusu:** Zee ERP parola/MFA/rol/kullanıcı/tenant güvenlik
  değişikliklerinde diğer oturumları düşürmek ve etkin cihazları tek tek
  kapatmak zorundaydı; runtime yalnız mevcut oturumu kapatabiliyordu.
- **Karar (ADR-079):** Kullanıcı oturumları ham bearer yerine SHA-256 özet
  kimlik ve zaman metadata'sıyla listelenir; seçili özet kimlik ortak depoda
  istek transaction'ı içinde iptal edilir. CSRF ve ham token açılmaz.
- **Kanıt:** `dogfood/zee-erp/oturum-iptali-gereksinimi.dil`, çekirdek depo
  testi, rota sahte-metadata testi, intrinsic lowering ve IO trace/replay
  şeması aynı değişikliktedir. GB-028 kapandı.
- **Sınır:** Runtime ürün rolü veya tenant yetkisi yorumlamaz; kullanıcı-geneli
  revoke ERP'nin güvenli listeyi dolaşmasıdır. İki yeni kalıp nedeniyle K-174
  syntax freeze 30 Eylül–28 Ekim 2026 için yeniden başladı.

## K-189 — Native HTML script CSP provenance kapanışı (30 Eylül 2026)

- **Bulgu:** ERP kabuğunun gömülü davranışları çalışırken CSP'nin `unsafe-inline`
  açmaması için daha önce eklenen içerik hash'i değişikliği freeze kayıtlarında
  beyansız kalmıştı.
- **Karar:** Her exact `<script>` gövdesi SHA-256 ile `script-src` kaynağına
  bağlanır; HTML dışı yanıtların başlık yolu değişmez.
- **Kanıt:** `compiler/src/main.rs` içindeki başlık/base64 birim testleri ve
  `spec/12-web-guvenlik-profili.md`; semantic ve core-freeze beyanları exact
  kaynak commit'i gösterir.

## K-190 — Elmas içe alımda dışa açık işlem korunur (9 Ekim 2026)

- **Bulgu:** Bir birim hem doğrudan hem de onu kullanan aracı bir birim üzerinden
  içe alındığında aracı birimin gizli kopyası, içe alım sırasına göre dışa açık
  tanımın yerine geçiyordu. İşlem ayrıştırma tohumundan düşüyor, argümanlı
  çağrılar S015 veriyordu. Derleme/çalıştırma yolu aracı birim önce gelirse,
  denetim/LSP yolu (`kaynagi_tanilari`) sonra gelirse bozuluyordu. ZEE ERP'nin
  büyük giriş dosyasını modül birimlerine bölmesini bu hata engelliyordu.
- **Karar:** Aynı kökenli tanım birden çok yoldan geldiğinde dışa açık kopya
  korunur ya da gizli kopyayı yükseltir; denetim yolunda aynı yapı iki kez
  eklenmez. spec/07'deki elmas kuralı ve A008 farklı köken çakışması değişmez.
- **Kanıt:** `compiler/tests/birim_testi.rs` içindeki
  `elmas_ice_alim_aracinin_gizli_kopyasi_dogrudan_tanimi_dusurmez` iki içe alım
  sırasını çalıştırma ve denetim yolunda doğrular; yamasız derleyicide başarısız
  olur. Semantic ve core-freeze beyanları exact kaynak commit'i gösterir.

## K-191 — Derleme ve bağımlılık envanteri, exact Rust provenance (12 Ekim 2026)

- **Bulgu:** Kök varsayılan Rust 1.98.1 iken compiler pini 1.93.1'di.
  Sürüm betiği rustc/host/sysroot bilgisini kökten, ikilileri compiler'dan
  alıyordu; provenance ve remap gerçek üretici araç zinciriyle ayrışabiliyordu.
- **Karar:** Ortak exact pin seçicisi release için üretilen HEAD'i, offline
  vendor için incelenen çalışma ağacını kullanır. Caller varsayılanı yerine
  pin kullanılır; eksik/geçersiz pin ve uyuşmayan rustc hata verir.
- **Kanıt:** Shell giriş regresyonları iki klon, kirli pin, offline vendor,
  farklı varsayılan ve negatif vakaları yürütür; tedarik CI'ı ve mevcut Cargo
  kablo testleri bunları bağlar. ADR-068, GB-029 ve derleme envanteri aynı dilimdedir.
- **Etki incelemesi:** Compiler production kaynakları, mimari kenarlar,
  crate/toolchain sürümleri, SBOM/provenance şeması, dil spec/RFC/tanıları,
  kurulum artefakt kümesi ve benchmark iş yükleri değişmez; ilgili fixture,
  hata kataloğu, spec madde kayıtları ve ölçüm tarihçeleri bu yüzden korunur.
  README, master plan, sürüm notu, V1 kapısı ve backlog güncellendi.
- **Açık devam:** K-192 sistem/linker/SDK bağımlılık kanıtı; K-193 gerçek ürün
  kanıtıyla backend değerlendirmesi. Self-hosting ve insan kapıları kapanmadı.
- **Yerel doğrulama:** Faz matrisi 725/725, 0 kalan/atlanan; katalog,
  doküman tazeliği, tedarik, güvenlik, dogfood/kanıt özeti ve pinned rustfmt
  geçti. Native compiler+fuzz boş Cargo home offline kapısı 163 pakette
  `b5cacf9a07f3f364c3e72f0a272bfdc12836f43cd5b0521d8a6d3ea2522e160e`
  manifestini iki kez eş üretti. WASM lib check geçti. Shell regresyonu
  eski HEAD betiklerinde başarısız, düzeltilmiş girişlerde başarılıdır.

## K-192 — Sistem bağımlılıkları: macOS ilk kanıtı (12 Ekim 2026)

- **Kanıt:** K-191 kaynak commit'inin iki temiz klonda eş release ikilileri,
  pinned Rust provenance ve SHA-256 kayıtları derleme kanıtı sayfasındadır.
  macOS release `otool -L` sistem framework/libSystem/libiconv bağımlılıklarını
  gösterdi; Rust/Cargo/rustup PATH'te yokken merhaba-dünya exit 0 çalıştı.
- **Sınır:** Temiz makine değil; Linux/Windows, minimum OS, stdio LSP ve
  linker/SDK provenance kayıtları açıktır. K-192 kısmen, K-193 açık kalır.
  SBOM/provenance sabit eski depo URI'si GB-030/K-192 olarak açık kaydedildi;
  URL yönlendirmesi ve exact uzak kaynak erişimi henüz kanıtlanmadı.
- **Etki:** Bu dilim yalnız kanıt ve güvenlik/backlog kaydıdır; production
  kaynak, spec/RFC, API, tanı, crate sürümü ve artefakt şeması değişmez.

## K-192 — Kanonik SBOM/provenance kaynak kimliği (12 Ekim 2026)

- **Bulgu/karar:** Metadata eski `merbay-erp/zee` kimliğini kullanıyordu;
  resmî origin ve GitHub `nameWithOwner` `itwise-bilisim/zee` olarak doğrulandı.
  Tek sabit iki belgeyi aynı resmî kaynak ve exact SHA'ya bağlar; GB-030 kapandı.
- **Kanıt:** Mevcut SBOM/provenance testi iki kaynak alanı ve exact SHA'yı
  denetler; yeni assertion eski üreticide başarısızdır. Şema, imza, CLI ve
  Zee lexer/parser/tür/runtime semantiği değişmez. Kaynak beyanı bakım sınıfıdır.
- **Etki incelemesi:** Yeni production sahibi veya bağımlılık kenarı yoktur;
  ADR-046/fixture, spec/RFC, tanı kataloğu ve dil yüzeyi değişmez. ADR-068,
  backlog, sürüm notu, master plan ve V1 kapısı güncellendi. Uzak retrieval,
  platform/system/SDK ve temiz kurulum kanıtları K-192 içinde açık kalır.

## K-194 — Kurulum ikinci kayıt reddinde kalıntı bırakmaz (12 Ekim 2026)

- **Reproducer:** İyi `dil` checksum'ı + bozuk `dillsp` checksum'ı eski
  kurulumda exit 1, hedefte `dil` var, manifest yok üretti. Yeni assertion
  eski Unix betiğinde başarısız oldu.
- **Karar:** Bütün kopyalar hedefteki geçici alanda checksum'lanır; eksik,
  bozuk, mevcut hedef ve yinelenen kayıt yayından önce reddedilir. Unix
  hard-link/Windows File.Move hedefi ezmeden yayımlar; hata kendi dosyalarını
  geri alır, manifest en son yayımlanır. Kaynak→kopya TOCTOU için checksum
  kaynak yerine geçici kopyadan hesaplanır; yollar mutlak kaydedilir.
- **Kanıt:** Mevcut gerçek ikili testinde yukarıdaki retler ve normal
  kur/sürüm/kaldır korunur; Unix zorlanmış ikinci yayınlama hatası ve kırık
  bağ reddi geçti. Windows aynı testi çalıştıracak şekilde açıldı; saha
  sonucu beklenir. GB-031 açık orta ve K-194 hedeflidir.
- **Etki incelemesi:** Yeni compiler production modülü/kenarı, grammar,
  public API, tanı kodu veya crate yoktur; ADR/spec/RFC indeksleri ve dil
  yüzeyi değişmez. ADR-071, README, sürüm/runbook, V1 kapısı, master plan,
  backlog ve güvenlik/üretilen kanıt özeti birlikte güncellendi. Manifest
  şeması ve artefakt kümesi korunur. Benchmark/soak yükü değişmez.

## K-192 — Üç platform çalışma ortamı kapısının kablosu (12 Ekim 2026)

- **Karar:** Python stdlib kapısı kurulu ikili checksum'ını ve beklenen exact
  SHA'yı doğrular; Linux readelf/macOS otool/Windows dumpbin doğrudan sistem
  kitaplıklarını raporlar. Ayrı çocukların sistem PATH'inde Rust araçları
  yokken merhaba-dünya ve gerçek LSP initialize/shutdown/exit çalışır.
- **Kanıt:** macOS K-191 release ikililerinde program ve LSP geçti. Saf ret
  testleri farklı SHA, değiştirilmiş ikili ve yinelenen checksum'ı ikili
  yürütülmeden reddeder. Üç platform tatbikatı exact commit+OS JSON raporunu
  ayrı 90 günlük artefakta bağlar; Linux/Windows gerçek sonuçları beklenir.
- **Sınır/etki:** Yeni compiler kaynağı, dil yüzeyi veya bağımlılık yok;
  spec/RFC/tanı kataloğu ve production katman fixture'ı değişmez. Release
  dosya kümesi/SBOM şeması korunur. PATH yalıtımı temiz makine, minimum OS,
  SDK provenance veya native backend kanıtı değildir. Backlog/master-plan,
  V1 kapısı, envanter ve sürüm/runbook belgeleri aynı dilimdedir.

### K-194 Windows metin kodlaması

PowerShell 5 UTF-8 Set-Content BOM yazarken Unix manifesti BOM'suzdur.
Manifest ortak UTF-8/BOM'suz/LF olarak yazılır, Windows kaldırma açık UTF-8
okur; PowerShell kaynakları Türkçe literal desteği için UTF-8 BOM taşır.
Gerçek kur/kaldır testi Türkçe karakterli temp yoluyla iki platformda aynı
manifest başlığını ve dosya sahipliğini denetler. K-194 Windows sonucu beklenir.

### K-194/GB-032 — Kaynak metadata manifest enjeksiyonu

- **Reproducer:** Geçici artefakta doğru iki ikili checksum'ı, `GIT_SHA`
  dosyasına ise hex SHA + yabancı temp dosyasının yol/hash/`-` satırı yazıldı.
  Eski kurulum exit 0 verdi; normal kaldırma bu yabancı dosyayı sildi.
  Yeni gerçek ikili assertionı eski betikte başarısızdır.
- **Karar/kanıt:** Var olan GIT_SHA exact 40 küçük hex olarak denetlenir;
  eksik legacy metadata yalnız `-` üretir. Hedef/veri yollarındaki TSV
  TAB/CR/LF ve fiziksel kanonik yoldaki kontrol karakterleri reddedilir.
  `cd -P` sonucunun son newline'ı sentinel ile korunur; command substitution
  yol karakterini gizleyemez. Unix saldırı/ret testleri geçti, yabancı veri
  korunur; Windows aynı metin sınırını uygular ve gerçek CI koşusu bekler.
  Bilinen yüksek Unix bulgusu GB-032 aynı güvenlik diliminde kapandı.
- **Etki:** Compiler kaynakları, dil yüzeyi, manifest şeması ve artefakt
  kümesi değişmez. ADR-071, güvenlik defteri, sürüm/runbook, master plan,
  V1 kapısı, backlog ve üretilen kanıt özeti bu düzeltmeyle güncellenir.

### K-192 ilk uzak sonuç ve Windows log düzeltmesi

`38235725614` koşusu `3bf59d6dd4641ba91fa983048f051cbbda6b70d3` kaynağında
Linux/macOS tatbikatını geçti. Windows program/LSP JSON sonucu `gecti`, fakat
rapor sonrası Türkçe/ok işaretli log satırı CP1252 UnicodeEncodeError ile
process exit 1 üretti. Log özeti ASCII, proof JSON UTF-8 olarak korundu;
ret testleri strict ASCII stdio'da, macOS gerçek prova da aynı stdio'da geçti.
Tatbikat artefaktı aynı koşunun `surum/` byte'larını raporla saklar; release
kümesi değişmez. Linux OpenSSL 3 ve Windows VC runtime bağımlılığı gerçek
raporda görüldü; temiz runtime/minimum OS/profil kanıtı K-192 içinde açıktır.

### K-192/K-194 üç platform kapanış kanıtı

`30dcfaeec34f2bb992719f7a210bdf3138a226b0` kaynağında `38238657801`
Linux/macOS/Windows tatbikatı geçti; raporların exact kaynak, SHA256SUMS ve
indirilen binary byte'ları eşleştirildi. Ham raporlar fixture'a, job/artifact
kimlikleri ve zip/rapor hash'leri platform defterine alındı. Yeni tek libtest
birincil supply-chain sahibindedir; gerçek kurulum→CLI sürüm yürütmesine
exact seçiciyle `cli` ek kapsamı bağlandı. Resmî sayaç üreticisi çalıştırıldı.
Windows ana CI'da K-194 negatif/pozitif gerçek testleri de geçti; GB-031 ve
K-194 kapandı. GB-032 yüksek bulgu aynı dilimde kapalıdır.

Aynı Linux byte'ları sabit Ubuntu amd64 digest'inin ağsız/read-only yeni
container'ında Rust/cargo paketleri ve Rust araçları olmadan merhaba ve
LSP initialize/shutdown/exit geçti. Exact runtime paket sürümleri envanterde;
macOS host amd64 emülasyonudur. K-192 minimum OS, linker/SDK ve Windows/macOS
temiz makine sınırlarını açık tutar. Yeni compiler behavior/grammar/kenar
ve benchmark/soak yükü yok; ilgili spec/RFC/ADR-046 kayıtları korunur.

K-195 başladı: K-192 gerçek Windows DLL listesinde VCRUNTIME140 görülmesi üzerine dağıtım CRT profili statik yapıldı. Windows tek derleme yerine aynı iki-klon üreticiye alındı; metadata tarif assertionları, gerçek eski raporla CRT ret testi ve Unix/Windows shell girişleri birlikte. Dil semantiği, katman kenarı, spec/RFC/tanı ve public API değişmedi; exact CI kapanma kanıtı açık.

K-195 yerel çift-klon provasının ikili hash'leri eşittir; göreli `--cikti`
yolu metadata araçlarının compiler çalışma dizininde yanlış çözülüyordu.
Çıktı yolu depo köküne sabitlendi; giriş testi gerçek metadata cwd'sinden
iki ikili dosyasının bulunmasını denetler. Tam artefakt provası tekrarlanır.

K-195 göreli yol düzeltmesinin gerçek yerel tam provası
`5a4e81f9c3d14eb12395e70752f3031768648bb7` kaynağında geçti: iki temiz
klonda dil `c73ee537c628def5151ea97206e714e9d3dd01f90dbced2745f14047fdcb603c`,
dillsp `064f2ab948f5b32a707962a0e8045cd7794136a18d97e40d78e72acd7372abad`.
macOS arm64/Rust 1.93.1 release, kur/program/LSP/kaldır başarılı;
UTF-8 runtime raporu SHA-256 `4d9f0fc5df28d9ed9d4efa6da3883f66f9468739946a817a271605dc132d6d64`. Unsigned yerel artefakt
`compiler/target/k195-surmeler/goreli-prova/` altındadır; benchmark veya
yayın etiketi değildir.

`ddaec060ac2d8b9a30461d64241c53bbcc19558c` kaynağının
[38242263231 tatbikatında](https://github.com/itwise-bilisim/zee/actions/runs/38242263231)
Linux ve macOS çift-klon/kur/program/LSP/kaldır geçti. Ham runtime ve
provenance JSON'ları kalıcı fixture'da, artifact/report özetleri
[platform defterinde](../docs/derleme-platform-kaniti-v1.tsv). Kurulum testi
metadata subject'lerini ve iki klon manifest özetini runtime binary
hash'leriyle karşılaştırır. Windows kanıtı gelmeden K-195 açıktır.

K-195 ilk Windows çift-klon koşusu `ddaec06` kaynağında eş-hash kapısını
kırdı: dil `1debd0c76d98f057832b238338d98af7d3d1cf451a49b2fe64485dbf3c96330f`
ve `775bddf93399858a00ee63fc4eba7f6f420d66d0b742d4d6d84279c898b593fd`;
kur/runtime provasına geçilmedi ve sürüm artefaktı üretilmedi. PE timestamp
farkı şu an çıkarımdır; ilk başarısız koşu ikilileri saklamadığı için byte
nedeni kanıtlanmış değildir. MSVC linker'a `-C link-arg=/Brepro` eklenir
ve exact yeni koşu ile denenir. Bu seçenek MSVC'de dokümante olmayan
bir tekrarlanabilirlik bayrağıdır; [cc-rs sahiplerinin açıklaması](https://github.com/rust-lang/cc-rs/issues/373)
ve kullanılan cc 1.4.4 kaynak yorumu sınırı belirtir. Başarı ölçütü
bayrağın varlığı değil, iki gerçek ikili hash'i ve program/LSP provasıdır.

K-195 tedarik CI ret nedeni test fixture'ının yanlış yol varsayımıdır:
release klonu kendi TMPDIR'ında açılırken test ilk remap argümanında
spaced fixture kökünü varsayıyordu. Giriş testi release çocuk süreçlerine
özel spaced TMPDIR verir; üretim tarifi değiştirilmez. Aynı test
macOS Bash 3 ve ağsız Linux Bash 5 container'ında doğrulanır.

K-195 kapanma: `c7e3d04adf27905ade8b622d24bd76762123d2dc` kaynağındaki
[38244549913 tatbikatı](https://github.com/itwise-bilisim/zee/actions/runs/38244549913)
üç platformda geçti. Windows iki temiz klonda eş hash, dinamik CRT importu
yok ve kur/program/LSP/kaldır başarılı. İndirilen byte'lar metadata ile
ayrıca eşleştirildi; ham rapor/provenance kalıcı fixture'dadır. İlk Windows
reddi korunur. K-192 temiz Windows/macOS, minimum OS/linker-SDK kanıtı
ayrı açık kalır; native Zee backend ve self-hosting tamamlanmış değildir.

K-192 ek temiz Linux kanıtı: `c7e3d04` CI ikilisi Debian 12 userland'ında
program exact çıktı/exit 0 ve LSP initialize/shutdown/exit provasını geçti.
Base amd64 `debian@sha256:a4672c0cb26fbdde88e38fa2dfb6c681942306680e41e4378b28770b6e79ee91`
image'ına yalnız libssl3/libgcc-s1 eklendi; libc6 `2.36-9+deb12u14`,
libgcc-s1 `12.2.0-14+deb12u1`, libssl3 `3.0.22-1~deb12u1`.
Rust araçları PATH'te yoktur; rustc/cargo paketleri dpkg'de yoktur. Çalışma
`--read-only --network none`; host macOS arm64, amd64 emülasyonudur.
Kernel Docker hostunundur; minimum OS tam destek veya performans garantisi
değildir. [Ham rapor](../docs/temiz-linux-runtime-kaniti-2026-10-12.json)
SHA-256 `5d9df5d2fb4a6c4273c8efee1ed1824016271153b02fb3461a85f92c09b56d5e`; Dockerfile, base/derived image kimliği,
package/kernel/ikili hash ve LSP yanıtları raporda korunur. K-192
minimum OS/linker-SDK ve temiz Windows/macOS sınırları ayrı açıktır.

K-196 linker/SDK kayıt dilimi hazırdır: release iki klonun gerçek link
komutunu, program path/hash/version ve SDK referanslarını provenance'a
bağlar. Unix `-v`, MSVC `/VERBOSE:LIB` tarifte görünür; Python 3 build kanıtı
aracıdır, runtime bağımlılığı değildir. Eksik kanıt yayımlanmadan reddedilir.
Exact üç platform üretim kanıtı açık; minimum OS/temiz Windows-macOS ve
bütün native C araçlarının kaydı tamamlanmış gösterilmez. Performans
baseline'ı/tarihçe satırı üretilmedi; ADR-045/049 kuralları korunur.

## 2026-10-12 — K-196 yerel exact üretim ve kalıcı kanıt kapısı

`e3adc22895840fc25069153b3457f17b74a2836d` yerel iki-klon macOS üretimi,
Apple Clang 21.0.0/SDK 27.0 kaydı ve gerçek kur/program/LSP/kaldır provasını
geçti. Run 38250463153 macOS job 114815113244 geçti; Linux/Windows beklenir.
Yeni provenance fixture kayıtlarında dört linker kimliği ve Apple/Windows
SDK sürümü denetlenir. K-196 henüz açık; minimum OS/temiz Windows/macOS
ve tüm native C build-script araçları ayrıca K-192 sınırıdır.

K-196 Linux tatbikat işi kuruluşun özel self-hosted koşucusunda başlamadan
kuyrukta kaldı. `kurulum-tatbikati` manuel girişindeki `linux_runner`
seçimi `configured` (mevcut kuruluş ayarı, varsayılan) veya `ubuntu-latest`
olabilir. Bu koşuya özel seçim kuruluş/repo değişkenlerini değiştirmez;
tag koşuları mevcut kuruluş ayarını izler. Aynı exact kaynağın üç platform
kanıtı için `gh workflow run kurulum-tatbikati.yml --ref codex/zee-derleme-bagimlilik -f linux_runner=ubuntu-latest`
ile GitHub Linux koşucusunda yeni tatbikat başlatılır.

K-196 ilk Windows job 114815113651 iki klonda dil/dillsp eş hash
üretti, fakat kayıt aracı iki link komutunu seçemedi; release metadata
ve runtime provasına geçilmedi. Temp build logları bu koşuda saklanmadığı
için exact başarısız komut biçimi henüz bilinmez. MSVC `/OUT:` ve düz
`.exe` çıktı adları artık hashli adlarla birlikte seçilir; aynı kayıt
testi bu biçimi ve quoted olmayan `/VERBOSE:LIB` Windows Kits yollarını
kanıtlar. Bu olası biçim farkının gerçek hatayı çözdüğü ancak yeni Windows
koşusuyla doğrulanabilir. Kayıt aracı hatasında iki build logu artık ayrı
yayınlanamaz tanı artefaktına korunur; sürüm kümesi üretilmez. Rust 1.93.1
Command debug çıktısı platforma bağlıdır: [Windows uygulaması](https://github.com/rust-lang/rust/blob/1.93.1/library/std/src/sys/process/windows.rs).

2026-10-12 K-192 ek Linux kanıtı: `e0f5363` ikilileri temiz AlmaLinux
9.8/glibc 2.34/OpenSSL 3.5.8 üzerinde program+LSP provasını geçti.
Image/base/paket/ikili hash ve LSP yanıtları ham JSON kaydında korunur;
Rust yok, network none/read-only/user 10001/cap-drop ALL. Host amd64
emülasyonu ve seçili runtime kapsamı nedeniyle tam minimum OS kapısı
kapatılmaz. K-196 ilk Linux job 114815113812 GCC 13.3.0 ile geçti; Windows
kayıt reddi korunur.

K-196 ikinci Windows koşusu komut seçimini geçti; MSVC `/?` sürüm sorgusu
nonzero ile kaldı. İki build logu artık tanı artefaktındadır. MSVC sürümü
PowerShell/.NET FileVersionInfo ile dosyadan okunur; yol environment alanı
olarak taşınır, shell metnine eklenmez. Metadata ret testi eklendi; yeni
üç platform kanıtı beklenir.

K-197 temiz Windows runtime provası exact kanıtıyla kapandı; exact release kaynağı/hash, immutable Nano Server image,
ContainerUser/network none/read-only bind ile program ve LSP denenir.
Nano Server program/LSP sonucu geçti; masaüstü/minimum OS ve bütün IO
desteği ayrı açıktır. Release/prova kaynak SHA'ları ayrı kaydedilir.
ADR-068/GB-034; spec/RFC/tanı/API/production Rust katmanları ve benchmark
tarihçesi değişmez.

K-197 kapanma: release c7e3d04, prova 27c0fa9/run 38253777857/job
114826470199. [Ham rapor](../docs/temiz-windows-runtime-kaniti-2026-10-12.json),
[defter](../docs/temiz-windows-platform-kaniti-v1.tsv); Nano Server 10.0.26100.33438
program/LSP geçti. Kurulum/kaldırma, desktop/minimum OS ve bütün IO ayrı.

K-196 b153064/run 38252942210 üç platformda geçti; artifact byte'ları,
dört linker kaydı ve SDK sürümleri ayrıca doğrulandı. K-196 kapandı.
GCC 13.3.0, Clang 21.0.0/SDK 26.5, MSVC FileVersion 14.51.36260.0/SDK
10.0.26100.0. K-197 Nano Server program/LSP kanıtıyla kapalı; test faz
matrisi 726/726 geçti. Fiziksel clean Windows/macOS, minimum OS ve tüm
IO/bütün native C araçları K-192 içinde ayrıca açıktır.

K-198 temiz Server Core kurulum/kaldırma dilimi exact kanıtla kapandı; exact source/
byte/script hash'leri, Türkçe boşluklu ContainerUser dizini, manifest
path/hash/source, program/LSP ve kaldırma yokluk kanıtı istenir. Gerçek
Windows koşusu geçti; desktop/minimum OS/fiziksel macOS ve bütün IO
tamamlanmış gösterilmez. ADR-068/GB-035. Spec/RFC/tanı/API, production
Rust katmanları, release dosya kümesi ve benchmark tarihçesi değişmez.

K-198 kapanma: release b153064/prova 33176cf/run 38255788989/job
114833388588; stock Server Core 10.0.26100.33438'de Rust kurulmadan
Türkçe dizine kur/program/LSP/kaldır geçti. [Ham rapor](../docs/temiz-windows-kurulum-kaniti-2026-10-12.json)
ve [kimlik/hash defteri](../docs/temiz-windows-platform-kaniti-v1.tsv) kalıcıdır.
ContainerUser/network none/read-only bind; host kernel, fiziksel/desktop
minimum OS ve tüm IO kapsamı ayrı açıktır.

K-199 Cargo compiler/wrapper pin düzeltmesi üç platform exact kanıtıyla kapandı: helper
exact kurulu rustc executable path/version'ını Cargo RUSTC'ye bağlar ve
wrapper/config seçimini boş değerle kapatır. Önce helper 1.93.1 bildirip
Cargo RUSTC ile 1.97.1 çağırabiliyordu. Resmî release/offline girişi
ambient compiler/wrapper seçimini korumaz; custom geliştirme wrapper
kendi Cargo çağrısıyla kullanılır. Gerçek küçük Cargo poisoned ENV/config
provası exact 22ea2b8/run 38259341995 üç platformda geçti. ADR-068/GB-036; dil spec/RFC/
tanı/API/production Rust kenarı ve release dosya kümesi değişmez.

K-199 kapanma: 22ea2b8/run 38259341995; Linux/macOS/Windows gerçek
Cargo/build-script/ikili Rust 1.93.1, empty wrappers ve temiz source
kanıtı [kalıcı defterde](../docs/rustc-pin-platform-kaniti-v1.tsv). Helper/prova/pin
hash'leri kaynakla ayrıca eşleşir. Tam Zee release ve bütün Cargo
profil/linker/native C ayarları bu dar probe'un kapsamı değildir.

K-200 macOS C/Rust deployment uyum kapısı hazır: final minos 11.0
bildiren eski derlemede C nesnesi 27.0 idi. Resmî release exact Rust
default deployment'ını C/Rust'a ortak export eder; iki klon native .o
başlık/hash kanıtı provenance'a girer. Yerel sonrası 24/24 nesne 11.0
ve program/LSP geçti; exact release üç platform kanıtı açık. Gerçek
macOS 11/minimum OS/tüm native alt süreç desteği değildir. ADR-068/GB-037;
spec/RFC/tanı/API/production Rust katmanı ve release dosya kümesi değişmez.

K-206 erken header kabul tasarımı: iki ayrı backend parser'ı kapsayan
typed 32 MiB aday yama bağımsız geçici crate'te 34/34 testle doğrulandı.
Aktif dependency pin değişmedi; üretimde mesaj sınırı etkin değildir.
Transaction durum temizliği, read retry engeli ve exact immutable kaynak
entegrasyonu açık; GB-041 kapatılmadı. [Kabul tasarımı](../docs/incelemeler/k206/frame-guard/README.md).

K-206 aday protokol kabulü clean c68af0f üzerinde kapandı: iki parser'da
34/34 bağımsız lib test, native 5 vaka, typed io cause ve kopan transaction
yazısının kalıcı olmaması doğrulandı. Ham JSON/log [kayıttadır](../docs/incelemeler/k206/frame-guard/README.md).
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
[buradadır](../docs/incelemeler/k206/frame-guard/README.md).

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
[Ham kayıt](../docs/incelemeler/k208/README.md) yerel macOS kanıtıdır; V1
usability/RC/signed release ve sunucu dağıtımı değildir.
### K-210 — Site E dogfood'u: parola özeti, TOTP, SMTP, görsel — 9 Eylül 2026

- Dördüncü ürün `dogfood/urun-e` (gerçek ürün `urun-e`, adminpanelzee
  çatalı, zee ile ilk müşteri sitesi) kaydedildi; ADR-083.
- legacy panel panelinin "Desteklenmeyen" listesindeki dört madde ürün E'de aynen tekrar
  etti (tarayıcıda parola, 2FA, e-posta bildirimi, görsel küçültme). K-180
  ölçütü (iki bağımsız üründe tekrar) karşılandı; ürün sahibi K-174 freeze
  penceresi içinde açılmasına karar verdi, yüzey kaydı bilinçli güncellendi.
- Dört intrinsic merkezi kayda eklendi (AST büyümedi): `guvenlik.parola_ozeti`,
  `guvenlik.totp_anahtari`, `guvenlik.totp_dogrula`, `iletisim.eposta_gonder`
  (yeni `GeriAlinamaz` etkisi → eylemde T048), `gorsel.kucult`
  (`IntrinsicTuru::TamSayi` argümanı). `AgSemasi` smtp/smtps; proje bildirimi
  `e_posta_bağlantı_değişkeni`.
- Bağımlılık: yalnız `image 0.25.10` (jpeg/png/webp, cargo-deny temiz, cache'ten
  offline). SHA-1/HMAC/Base32/TOTP ve SMTP istemcisi bağımlılıksız yazıldı;
  Argon2id üretimi mevcut `argon2` ile.
- Hermetik profil: Argon2id tuzu ve TOTP anahtarı tohumlu sayaçtan, TOTP saati
  sabit `zaman`dan, e-posta `eposta_kutusu`na, görsel sahte dosya sistemine.
  IO izi dört yeni olay şeması taşır.
- Sürtünme: iyelik ekli parametre adı `kaynağı` → yalın ad `kaynağ` (F001
  sınıfı, zee-tr-2 adayı); `X in uzunluğu N ye eşit olmalı` doğrudan yazılamıyor
  (önce değişkene alınıyor).

**Ek (9 Eylül 2026, öğleden sonra) — bağlantılı e-posta.** ürün E paneli için
"mail ayarları" sayfası istendi; SMTP bağlantısı yalnız ortam değişkeninden
gelince panel bunu sunamıyordu. `<alıcı> <konu> <gövde> ile <bağlantı>
üzerinden ileti göndermeyi dene` (`iletisim.eposta_gonder_baglantili`, yeni
kalıp kelimesi `üzerinden`) eklendi: bağlantı metni değerden gelir, şema/ağ
hedefi/IP/oran sınırı denetimleri aynıdır; IO izi bağlantıyı parmak iziyle tutar
(`eposta_gonder` olayı 4 alan). K-174 yüzey kaydı 10 kalıba güncellendi.
Bütçeler: io_izi.rs 1250→1270, yorumlayici/yetkinlik.rs 280→290 (imza
genişlemesi). Panel tarafında SMTP parolası veritabanında düz metin tutulur;
ortam değişkeni yolu üretimde hâlâ tercih edilendir (README notu).

**Ek 2 (aynı gün) — HTML durum yanıtı.** `yanıtını N durumuyla gönder` gövdesi `<`
ile başlıyorsa `text/html` gönderilir (200 yanıtıyla aynı sniff kuralı); ürün E paneli
192 düz metin hata yanıtını panel kabuklu hata sayfasına çevirdi. Grammar, tanı
kimlikleri ve hermetik IO değişmedi; yalnız gerçek adaptör başlığı.

**Ek 3 (aynı gün) — gizli değer şifreleme + Permissions-Policy.** İnceleme P0-2:
SMTP parolası veritabanında düz metindi. `<metin>in gizli şifrelenmişi` ve
`<şifreli> gizli çözmeyi dene` (`guvenlik.gizli_sifrele/gizli_coz`,
XChaCha20-Poly1305, `chacha20poly1305 0.10` — ikinci yeni bağımlılık, cargo-deny
temiz), proje bildirimi `gizli_anahtar_değişkeni` (kriptografi ister), CLI `dil
gizli-anahtar`. Hermetik profil sabit anahtar + tohumlu nonce. Kalıp kelimeleri
`şifrelenmişi`, `çözmeyi`; K-174 kaydı 12 kalıp. `Permissions-Policy` başlığı
varsayılan güvenlik başlıklarına eklendi. Bütçeler: yorumlayici/yetkinlik.rs
310, io_izi.rs 1300.

### K-212 — Görünüm bloğu: tipli HTML ağacı — 9 Eylül 2026

İnceleme v3: HTML dize birleştirmeleri "Zee'nin en belirgin ergonomi borcu".
`<ad> görünüm olsun` + girintili düğümler (`etiket ad değer …`, `"sabit"`,
`metin ifade`, `ham ifade`); kaçış varsayılan, bayrak öznitelik Mantıksal, boş
öğeler kapanışsız. AST: `Cumle::Gorunum`, `GorunumDugumu`; ayrıştırıcı,
çözümleyici (T055), etki/yetkinlik/invariant gezgini, yorumlayıcı
(`gorunum_yaz_async`), LSP `görünüm`, S046. `html güvenlisi` kaçışı
`html_kacisla` olarak paylaşıldı. ADR-085, spec/26, test `gorunum_testi`.
ürün E paneli: yeni kullanıcı ve e-posta test formları görünüm bloğuna geçti.

### K-211 — Rota birimleri (`rotalarını kullan`) — 9 Eylül 2026

ürün E `ana.dil` 145 KB oldu (inceleme P1-5). RFC-0009 birimleri rota taşımadığı için
dosya bölünemiyordu. `KullanimTuru::Rota`: birimin üst düzey rotaları `rotalarını
kullan` satırının yerine sırayla girer, tanımlar alınır, `birimini kullan` rotaları
yine düşürür, rotasız birim A010. Yükleyici (`lib.rs`), ayrıştırıcı, paket çözücü,
LSP, yüzey fixture'ı; ADR-084; test `birim_testi`. Panel rotaları
`kaynak/rota_*.dil` birimlerine bölündü (birim adı yol içeremez).

**Bulunan hata (aynı gün):** elmas içe alımda görünürlük içe alım sırasına
bağlıydı — `A birimini kullan` + `B birimini kullan` (B, A'yı içeride alıyorsa)
sırasına göre A'nın işlemi `dil denetle`de A001 veriyordu; kurtarmalı yol
`extend` ile kapsüllü kopyayı public kopyanın üstüne yazıyordu, strict yol da
ilk gelen kapsüllü kopyayı koruyordu. Her iki yol görünürlük-OR ile sıra
bağımsız yapıldı; denetim yolu rota birimlerini de katıyor. Test `birim_testi`.

## K-213 — Site kaynak hatları aynı derleyicide (13 Ekim 2026)

Ürün talebinin 13:45 eki master 9482ce8'in SMTP proje alanını P001 ile
reddettiğini kanıtladı. ci/urun-e-dil 34fbc0a source geçmişi korunarak
birleştirilir; tarihsel K-181/182/183 → K-210/211/212 ve ADR-075/076/077
→ ADR-083/084/085 eşlemesi ADR-086'dadır. Kabulte aynı satırlı rota
birimlerinin SymbolId çakışması, görünüm HIR tanım kaydı ve gizli IO
olayının trace allowlist eksikliği düzeltildi. Yeni cache yoktur; mevcut
dosya bütçeleri artırılmadı. Gerçek beş proje `dil dene .` kabulü geçer;
ürün E kataloğu normal zee-catal üretimiyle geçici kopyada hazırlanır.
Exact source/provenance ve tüm CI kapanışı henüz beklenir.

K-213 clean source kabulü: source e09493e, beyan/ikili/test 0531432;
769/769 faz, beş bütün proje 242/242, 187 paket offline vendor ve
macOS arm64 iki-clone eşliği geçti. Exact [kayıt](../docs/incelemeler/k213/README.md).
İlk Linux CI'ın test Git kimliği bağımlılığı düzeltildi; son uzak CI
kapanışı beklenir. Canlı dağıtım ve otomatik parola göçü açık kalır.

K-213 compiler gerçekleme/test/belge dilimi kapandı. Eski ürün E
sunucu hattı ile master aynı kaynak geçmişinde; ürün CI/sunucu pininin
bu kaynağa geçirilmesi ve canlı giriş/IP kabulü ürün tarafının işidir.
Otomatik bcrypt→Argon2 ürün göçü henüz uygulanmadı.

Son kod/test kanıt HEAD'i `2ef362818bf0dc6b8cf4a9951d8ef2a25303a152`: Linux,
macOS, Windows, tedarik ve sır taramasının 10 kontrolü geçti.
`dil` koşuları 38392031371/38392039728, `tedarik` 38392031424/38392039739.
Önceki Linux hatası tarihsel kalır; source e09493e değişmedi.

## 13 Ekim 2026 — K-214 açık depo ürün gizliliği (ADR-087)

Kullanıcı bugünkü PR #5/#7 içeriğini anonimleştirmeyi ve force push ile
SHA beyanlarını yenilemeyi istedi. Ürün kökeni özel depoda, açık kanıt anonim
özet ve exact ürün SHA ile kalır. Hash kapısı eski exact fingerprintleri
yeni/kopyalanmış/değiştirilmiş satıra genişletmez. Önceki geçişler ayrı
karar, yeniden açılış kullanıcı onayı, PR refs temizliği GitHub destek teyidi
bekler; test ve tedarik sonuçları K-214 kaydında kapanır.

K-214 makine kapanışı: 290fa52 exact kod kaynağında Linux/macOS/Windows,
tedarik, sır ve gizlilik altı kontrolü geçti. Anonim tarihçe kontrollü
force push ile ana depoya, aynı HEAD özel aynaya gitti. Önceki geçiş
dökümleri ve destek taslağı teslim edilir; GB-046 dış teyit bekler,
depo kullanıcı onayı olmadan açılmaz.

## 13 Ekim 2026 — K-215 önceki geçişler ve path PostgreSQL yaması

Kullanıcı önceki geçişlerin anonimleştirilmesine devam talimatı verdi.
Yayımlanmış kaynak graph'ı bağımsız yedekli klonda bütünüyle temizlenir;
ürün talebinin 17:15 eki uyarınca özel `ci/site-dil` korunur. Eski kaynak
beyanları/regression sahipleri yeni exact SHA'ya bağlanır, gerçek geçmiş
ölçümleri değiştirilmez. Kapıda eski satır istisnası kalmaz. Compiler/fuzz
path yaması kullanır, SBOM actual build/tree kimliğini doğrular. Doğrulama
ve dış teyit sınırı `docs/incelemeler/k215/README.md` içindedir.

K-215 yerel makine dilimi tamamlandı: 771/771 test ve exact b8376349 iki
temiz klon ikili eşitliği geçti; yayımlanmış ref geçişi doğrulandı. Güncel
master 1f61e51 uzak CI'ında altı iş hesap ödemesi/harcama limiti nedeniyle
başlamadı; test adımları sıfırdır. Bu engel uzak kanıtı açık bırakır.
Belge kapanışında yeni push koşuları üretmemek için yalnız bu belge
commit'i `[skip ci]` taşır; workflow politikası ve gelecekteki kapılar
değişmez. GB-046 destek teyidi ve yeniden açılış onayı bekler.

### K-216: Git2 ve Gitsrv üzerinde koşular

Kullanıcı CI koşularını özel Git2/Gitsrv sistemine taşıdı. Ana GitHub kaynağı
merbay-erp/zee, Enterprise yalnız aynadır; ikisinde Actions kapalıdır.
Forgejo akışı tam Linux faz/kalite, gizlilik/sır, tedarik/offline vendor ve
WASM kapılarını exact seçili kaynakta çalıştırır; ilgisiz özel dal/etiket
almaz, PR kodu otomatik çalıştırılmaz. Uzak sonuç doğrulanınca kaydedilir;
Windows runtime kanıtı ve GitHub destek teyidi açık kalır.
[Karar](../adr/088-git2-gitsrv-kosulari.md).

K-216 ilk Gitsrv koşusu #20: 770/771. Anonim temiz klonda özgün ölçüm
nesnesi yoktur; tarihsel ölçüm SHA'sı/verisi korunarak kaynak soyu K-214/
K-215 exact eşlemesi ve HEAD atası şartıyla doğrulanır. Yeni hermetik
test eski nesne olmadan geçişi ve bozuk/ilgisiz eşlemelerin reddini
kanıtlar. Go eşdeğerliği CI'da doğrulanmış Go 1.26.1 ile çalışır; bu
değişiklik compiler semantiğini genişletmez. Uzak tekrar sonucu beklenir.
## K-203 — zeedili.com resmî ürün yüzeyi (5–13 Ekim 2026)

- **Numara notu:** Site dalı ilk olarak K-188/ADR-079/GB-028 numaralarıyla
  geliştirildi; dal birleşmeden master bu numaraları Zee ERP oturum listesine
  verdi. Birleştirmede site kayıtları K-203/ADR-081/GB-049 olarak yeniden
  numaralandı; içerik ve kanıt değişmedi.

- **Ürün ihtiyacı:** Zee'nin anlamını ve kanıtlı kapasitesini çocuklardan
  profesyonellere anlatan; SEO, belge, manifesto, öğrenme ve yol haritasını
  tek yerde toplayan resmî site istendi. Site başka bir uygulama diliyle
  yazılırsa ilk temas yüzeyi kendi ürün kanıtını taşımayacaktı.
- **Karar (ADR-081/GB-049):** On indexlenebilir rota, HTML, içerik ve SEO metadata
  Zee'de; TLS/HTTP2, statik varlık, HEAD normalizasyonu, sıkı güvenlik başlığı ve loopback
  reverse proxy Nginx'te. Worker `--web-proxy https://zeedili.com` ile 8126
  loopback portundadır. Dış script/font/CDN yoktur; JSON-LD exact CSP hash'i
  deploy anında üretilir.
- **Kanıt:** 357 gerçek Zee LOC, üç birim, 7/7 hermetik test; gerçek HTTP'de
  on içerik+iki sağlık ucu 200 ve dokuz canonical yol 308; JS/XML/PNG/WASM ölçü,
  SHA-256 ve ABI v3 kapıları; masaüstü ve
  390×844 mobil görsel denetim, menü/tema/kod kopyalama/belge arama davranışı.
  `zeedili-com` etkin dogfood projesi ve tek `proje` korpus vakasıdır.
- **Kurumsal kimlik:** Kurucunun son sağladığı `Zee-Brand-Kit-v2.zip` içinden
  master standalone sembol, `#1478FF/#00A8FF/#0B172A` paleti ve aynı masterdan
  türetilmiş favicon/PWA ikonları
  alındı. ERP yazı kilidi ve sloganı dil ürünüyle karıştırılmadı; dile özgü
  sosyal kart aynı sembol/paletle yeniden üretildi.
- **Görsel revizyon:** İlk temiz landing düzeni fazla şablon/AI üretimi hissi
  verdiği için ana sayfa tam ekran ve editoryal yeniden kuruldu. Hero IDE
  sahnesi, morfoloji çözümlemesi, 4→∞ öğrenme çizgisi, gerçek workspace ve
  kanıt yörüngesi yalnız HTML/CSS + gerçek Zee içeriğiyle üretildi; stok veya
  üretken görsel kullanılmadı. 1440×900 ve 390×844 tarayıcı denetimi geçti.
- **Sürtünme (F002):** Kurumsal anlatı tek başına programlama dili platformu
  hissini vermedi. Compiler genişletilmeden var olan WASM C ABI v3 ile
  `/playground/` kuruldu: altı örnek, gerçek düzenleyici, girdi/tohum,
  çıktı/tanı, indirme ve URL parçasıyla yerel paylaşım vardır. Kaynak cihazdan
  çıkmaz; aynı-origin binary'nin SHA-256'sı ve ABI'si dağıtım kapısındadır.
- **Sürtünme (F001):** Birimler arası dört argümanlı sayfa üretici çağrısı
  S015 verdi. Ürün SEO açıklamasını yol tablosuna alıp çağrıyı üç argümana
  indirdi. Tek ürün verisi grammar/compiler değişikliği için yeterli değildir;
  core freeze açılmadı.
- **Yayın durumu:** sunucu A'te güncel `dil 0.8.0-dev`, boş 8126 ve yeterli disk
  doğrulandı. Worker/dosya kurulumu yapılabilir; 5 Ekim'de domainin A/AAAA ve
  `www` kaydı boş olduğundan Let's Encrypt/public HTTPS kanıtı bekler. DNS A
  kaydı `[özel sunucu adresi]` olmadan K-203 tam kapalı sayılmaz.
- **Sürtünme (F003, 7 Ekim 2026):** Kurucu editoryal/kurumsal tasarımı bir
  programlama dili sitesi olarak beğenmedi. Site kod-öncelikli dil platformu
  olarak yeniden kuruldu (ADR-081 revizyonu): ana sayfada aynı WASM ABI v3
  ikilisiyle tembel yüklenen beş örnekli deneme kutusu, ortak `zee-motor.js`
  (yükleme/çalıştırma, yüklem-odaklı vurgu, tanı biçimi), açık/koyu tema,
  kenar menülü dil turu/öğren/belgeler/kurulum. Tasarım sırasında Codex
  sürümündeki iki örneğin (`toplamın ondalığını … böl`, `sayfası` alanı)
  derlenmediği, `blob/main` depo bağlantılarının 404 verdiği görüldü; sitedeki
  22 çalıştırılabilir örnek tarayıcıdaki gerçek derleyicide hatasız koştu,
  29 GitHub bağlantısı 200 döndü. Site testleri 7→8, kaynak 549 satır.
  Compiler değişmedi.
- **Sürtünme (F004, morfoloji):** Ürün kaynağında üç `zee-tr-1` sınırı
  görüldü. (a) Parametre `metni Metin olarak al` kökü `metn` bağlar — ünlü
  düşmesi, K-179/F003 (`metnin satırları` T028) sınıfının ikinci üründe
  tekrarı. (b) Parametre `bloğu` kökü `bloğ` bağlar — ünsüz yumuşaması
  (k→ğ) geri çözülmez. (c) Ünlüyle biten alanda iyelik çözülmez:
  `kitabın sayfası` / `odanın kapısı` T028 verir, `dil morfoloji sayfası`
  yalnız `sayfas + belirtme` gösterir. Ürün `yazıyı`/`parçayı` adları ve
  ünsüzle biten alanlarla (`yazar`, `yıl`) çözüldü. (a) iki üründe tekrar
  ettiği için `zee-tr-2` morfoloji adayına girmelidir; freeze içinde
  `zee-tr-1` değişmez.
- **Yayın (7 Ekim 2026):** Kurucu `zeedili.com`/`www` A kayıtlarını
  `[özel sunucu adresi]`'a yöneltti. İlk HTTP-01 denemesi zaman aşımına düştü:
  sunucu A'ün 80/443 portları sağlayıcı katmanında yalnız Cloudflare kenarına
  açık (Mac, başka bir sunucu ve sunucu B'dan doğrudan bağlantı yok; sunucudaki diğer siteler
  proxy'li). Kayıtlar proxy'li yapıldı; sertifika hesabın mevcut certbot
  Cloudflare kimliğiyle DNS-01 alındı ve yenileme aynı yola bağlandı. Yerel
  kurumsal çözücünün negatif önbelleği betik kapısını yanılttığı için DNS
  denetimi `1.1.1.1`e taşındı. `scripts/canli-dogrula.sh` 14 uç 200, canonical
  308, www→apex 301, `application/wasm` ve CSP'yi Cloudflare üzerinden
  doğruladı. K-203 kapandı.
- **Sürtünme (F005, 12 Ekim 2026):** Kurucu mavi/lacivert paleti “renkler çok
  kötü, yapay zekâ ürünü olduğu anlaşılıyor” diye reddetti; yeni ruby-lang.org
  ve TryRuby'yi kopya değil benzer yön olarak gösterdi. ERP'nin mavi kiti
  bırakılıp zee'nin resmî antrasit + altın logosuna geçildi (ADR-081
  revizyon 2). Kağıt zemin, İznik turkuazı/mercanı, Fraunces/Figtree/
  JetBrains Mono (OFL, aynı origin), Selçuklu yıldızlı hero, altın çerçeveli
  kod kartları ve dalga geçişleri kuruldu. `/playground/` TryRuby benzeri
  15 derslik akışa dönüştü; dersler yeni `kaynak/dersler.dil` biriminde Zee
  ile üretiliyor ve 15/15'i tarayıcıdaki gerçek derleyicide beklenen çıktıyı
  verdi. Ders yazımında `kitabın json metni` (tek yapı) T014 verdi; JSON yalnız
  yapı listesinde kullanıldı — beklenen davranış, sürtünme kaydı değil.
  Compiler değişmedi.
- **İçerik tazeliği (13 Ekim 2026):** Codex'in K-191…K-200 dalgası (Rust'sız
  `dil`/`dillsp` kurulumu, üç platform eş-hash ve kur/çalıştır/LSP/kaldır
  tatbikatı, `kur.sh`/`kur.ps1`, statik CRT, Server Core/Nano provası, ERP
  oturum listesi/tekil iptal) siteye işlendi: kurulum sayfası `dillsp`,
  Rust 1.93.1 pini, PowerShell komutları, sürüm artefaktı yolu ve dürüst
  “henüz yayımlanmış artefakt yok” notuyla yenilendi; platform kartları
  kanıtlanmış ortamlara (Ubuntu 24.04, Debian 12, AlmaLinux 9.8, Server
  Core/Nano) indirildi, doğrulanmamış “x86_64 ve arm64” iddiası kaldırıldı.
  Derslerdeki derleyicinin Rust bootstrap derleyicisinin WASM derlemesi
  olduğu ve native/WASM backend ile self-hosting'in henüz bulunmadığı açıkça
  yazıldı. Dil turuna oturum yönetimi eklendi. Not: sitenin dalı master'a
  birleşmediği için master'da K-203/ADR-081 başka işe (ERP oturum listesi)
  atanmış; birleştirmede site kayıtları yeniden numaralanmalıdır.
- **Türk unsurları (F006, 13 Ekim 2026):** Kurucu hero'daki Selçuklu
  yıldızını sevdi ve benzeri Türk unsurları istedi. Depo içinde çizilen
  SVG'lerle Selçuklu ayracı, Kubadabad yıldız ve baklava deseni, İznik çini bordürü,
  lale ve çini karo eklendi. Dersler 16'ya çıktı (“Türkçe harfler”: `ı→I`,
  `i→İ`); örnek verileri atasözü, plaka kodları, Çalıkuşu, Maraş dondurması
  ve çaya taşındı. 16/16 ders tarayıcıdaki gerçek derleyicide beklenen
  çıktıyı verdi.
- **Desen düzeltmesi (13 Ekim 2026):** Kurucu yıldız deseninin aralarındaki
  haç biçimlerini sevmedi; haçlar küçük baklava dilimleriyle değiştirildi.
  Desen artık yalnız sekiz köşeli yıldız ve baklavadan oluşur.
- **Belgeler sitede (F007, 13 Ekim 2026):** Kurucu belge bağlantılarının
  GitHub'a gitmesini istemedi. Markdown→HTML dönüştürücü Zee ile yazıldı
  (`markdown.dil`, 5 test); 204 depo belgesi `/belge/<ad>/` altında sitede,
  1.388 iç bağlantı ve çapanın hepsi sağlam. Sürtünmeler: (a) parametre
  adlarında ünsüz yumuşaması geri çözülmüyor — `adedi`→`aded` (t→d),
  `açığı`→`açığ` (k→ğ); K-203/F004(b) sınıfının tekrarı. (b) `dilini`
  (iyelik+belirtme) `dilin` bağlanıyor — K-164/F001 sınıfı. (c) `içermiyorsa`
  koşulu yok; olumlu koşul + bayrakla yazıldı. (d) Büyük metni `ile` ile
  sürekli büyütmek ~90 KB belgede C024 değer bütçesini aştı; parçaları listede
  toplayıp sonda `"" ile birleşmişi` kullanmak aşmadı — performans/bellek
  modeli için belgelenmeye değer bir desen. Compiler değişmedi.
- **Kopya izlenimi (F008, 13 Ekim 2026):** Kurucu görünümü beğendiğini ama
  Ruby sitesine çok benzediğini söyledi. Ruby'ye özgü dört imza (ortada amblem
  + ışınlar, üç kart + hap düğme, dev kelimeler + konuşma balonları, dalga
  geçişleri) Zee'ye özgü kurgularla değiştirildi: cümle çözümlemesi kartı ve
  yıldız mühür, sekmeli örnek defteri, çini karolar, manifesto şeridi, İznik
  bordürü, yıldızlı ders yolu. Palet, yazı tipleri ve motifler korundu.

## K-217 — Tek merkez ve dal incelemesi

Ürün talebi §2: site temiz içerik, issue formları, özel Forgejo MSVC
çapraz akışı ve incelenmiş action pinleri ana hatta uygulanır. Snapshot
compiler/CLI genişlemesi core freeze kanıt zinciri olmadığı için kapatılır.
Dal yedekleri özel; uzak silme ve CI teyidi henüz açıktır.
[Dal kararları](../docs/incelemeler/k217/README.md). Dil/spec/tanı/API değişmez.

2026-10-13 — K-218 / ADR-089 / RFC-0031: gerçek ürün yük kanıtıyla minimal host backend seçimi; grammar eklenmez, varsayılan ortak kota korunur. Exact soak ve ürün kabulü beklenir.

2026-10-14 — K-217/K-218: dal içerikleri tek master, snapshot core-freeze gerekçesiyle kapalı, altı kaynak ucu özel bundle'da; açık PR/dallar silindi. Explicit bellek oran backend'i yerel780/780, gerçek ürün yükü, exact1800sn soak ve Gitsrv24 başarılı akışıyla kabul edildi. §3/2–5, insan/RC/Windows runtime ve PR-cache dış teyidi açık; canlı yükseltme ürün tarafında.

2026-10-14 — K-219 / ADR-090 / RFC-0032: gerçek ürün §3/2 kapasite ihtiyacına yalnız bellek backend host ayarları eklenir. Explicit en-eski yalnız uç nokta pencerelerini çıkarır; canlı giriş/CSRF kotası ve kapasite üst bütçesi korunur. CLI, clone/churn ve gerçek 100 kart worker testleri aynı dilimdedir; tam faz, exact soak ve Gitsrv kabulü beklenir.

2026-10-14 — K-219 kabul: yerel786/786, exact3595547 1800sn soak26530 döngü ve %0 RSS büyümesi, 40000 anahtarın tümünde200 ve250+1 kotada429, Windows MSVC çapraz lint/build ve Gitsrv26 başarılı. §3/2 tamam; ürün POST ihtiyacı 2d570601608592decc3a94d4ad061bdde1d84874 talebiyle sıradaki dilimdir. Canlı dağıtım ürün tarafında.

2026-10-14 — K-220 / ADR-091 / RFC-0033: gerçek ürün Turnstile ve Bearer ihtiyacına minimal native HTTPS istek, explicit gizli ortam listesi ve kanonik JSON sözlüğü kalıpları; eski GET korunur, sır taşıyan işlem iz kipinde kapalıdır. Tam faz ve Gitsrv kabulü beklenir.

K-220 / K-174: exact gerçek ürün talebiyle üç contextual kalıp eklendi; syntax gözlem penceresi 14.10.2026–11.11.2026 olarak bilinçli yeniden başladı. Core freeze ve insan/RC kapıları sürer; V1 tamamlandı olarak gösterilmez.

14.10.2026 K-220/GB-054: Gitsrv #28 sentetik PKCS12 directory eşleşmesiyle kaldı; exact immutable fixture fingerprint kapısı ve atlamasız dedektör testleri eklenir. Compiler kaynağı/dil semantiği değişmez; Gitsrv yeniden kabulü açıktır.

14.10.2026 K-220 kapalı (dil makine kabulü): Gitsrv #29 / run 761, 3d7ff93 başarılı. Helper explicit Metin dönüşüyle ayrı proje denetimini ve 11 HTTP + 3 dogfood testini geçti. §3/4 ürün sahibi kararıyla ertelendi; §3/5 güncel performans gözlemi kayıtlı, K-207 artımlılık açık. Canlı ürün veya depo görünürlüğü değiştirilmedi.

14.10.2026 K-221 / ADR-092: onaylı ürünleşme A6(1) için bilinmeyen
CLI seçeneği kaynak yolu olmadan exit 2 ile reddedilir. Runtime config,
lisans seçimi ve yeni gramer bu dilimde yoktur. Exact kaynak beyanı izler.

14.10.2026 K-222: kendi geçici PostgreSQL/CA ile TLS hostname/CA ve
NULL/non-text reddi 4/4 dedicated testte atlamasız geçti; GB-022 kapandı.
Yeni uzak exact CI, TLS1.1 ve provider rotasyonu ayrı sınırdır.

14.10.2026 K-223: onaylı B7/B8 için mevcut bcrypt/Argon2id/transaction
ve HTTP helper kullanılır; anonim CAS/model testi canlı ürün kabulü değildir.

14.10.2026 K-224: lisans bekletildi, sınırlı pilot destek seçildi;
private depo/site metni ve kaynak eşleme raporu aynı kapsamda güncellendi.
İnsan/fiziksel/minOS/GB-046 kayıtları yok; kullanıcı destek taslağını gönderecek.

14.10.2026 K-225: beş kısmi spec maddesi doğrudan olumlu/olumsuz
testlerle kanıtlandı; yeni production davranışı veya grammar eklenmedi.

## K-221 — Bilinmeyen CLI seçeneği

14 Ekim 2026 onaylı ürünleşme dilimi; mevcut kayıt ve exact kabul sınırı
[öncelikli backlog](../docs/oncelikli-backlog.md) içindedir.

## K-222 — Hermetik PostgreSQL TLS ve NULL kabulü

14 Ekim 2026 onaylı ürünleşme dilimi; mevcut kayıt ve exact kabul sınırı
[öncelikli backlog](../docs/oncelikli-backlog.md) içindedir.

## K-223 — Mevcut dilde parola yükseltme ve form kabulü

14 Ekim 2026 onaylı ürünleşme dilimi; mevcut kayıt ve exact kabul sınırı
[öncelikli backlog](../docs/oncelikli-backlog.md) içindedir.

## K-224 — Pilot destek ve kaynak kanıtı

14 Ekim 2026 onaylı ürünleşme dilimi; mevcut kayıt ve exact kabul sınırı
[öncelikli backlog](../docs/oncelikli-backlog.md) içindedir.

## K-225 — Doğrudan spec kanıt boşlukları

14 Ekim 2026 onaylı ürünleşme dilimi; mevcut kayıt ve exact kabul sınırı
[öncelikli backlog](../docs/oncelikli-backlog.md) içindedir.

## K-226 — Deterministik compiler build kimliği

14 Ekim 2026 onaylı A1: duvar saati gömülmez, kaynak commit UTC günü ve
SHA kullanılır; dev seri stable iddiası taşımaz. GB-055 intentional minimal
worker kimlik sınırıdır. Source/freeze beyanı kaynak commitini izler.

## K-227 — Metin yamasız mevcut rota/paket kompozisyonu

14 Ekim 2026 C3 exact ürün talebiyle anonim katalog fixture mevcut yerel
paket ve açık rota importuyla kurulur/kaldırılır. Test helper gerçek
ProjeGrafigi yükleyicisini kullanır; yeni grammar yok. Namespace/sürüm
aralığı ve panel/içerik/göç extension yüzeyleri ayrı açık kalır.

## K-230 — Dış inceleme güncel 27 madde eşlemesi

14 Ekim 2026 27/27 kimlik ve 46 exact test işlevi güncel kaynak/kanıt
sınırına bağlandı. Eski kaynak ölçümleri tarihsel bırakıldı; tam adversarial
audit açık, K-205 kapsamı yeni özellik veya kapanmış risk diye sunulmaz.

## K-229 — Biçimleyici yazmadan denetim

14 Ekim 2026 C2: mevcut biçimleyici --denetle ile içerik/mtime/izin
yazmadan CI denetimi yapar; default writer korunur. ADR-094, sekiz
olumlu/olumsuz CLI vakası. K-226 dirty scope conservative kaynak ağacıdır.

## K-228 — Göç durum/kuru çalışma

14 Ekim 2026 B4 için mevcut göç komutuna SQL yazmayan plan eklendi.
ADR-095; snapshot/rol/hash/no-DDL ve default apply transaction korunur.
Source commitini exact compiler/freeze beyanı izler; canlı ürün göçü ayrı.

14.10.2026 K-223 native ek kabul: gerçek PG16.15 Docker 7/7, sıfır ignored;
strict helper/model/ikili SHA yakalama ve dokuz koşucu ret testi. Gerçek
yarışta bir CAS kazanır, biri rollback; AFTER INSERT bariyeri commit öncesi
özet/oturumu görünmez tutar. C027 ağ-fault/live ürün ayrı; CI kablosu eklendi.

## K-235 — Native kaynak limitleri ve sürüm kanıtı

14.10.2026: PG16.15 TLS üzerinde sekiz budget tam sınır/bir fazla ret,
aynı transaction health/commit ve göç planı no-DDL kabulü geçti. Eski SemVer
spec maddesi gerçek K-226 üç yüzey testine bağlandı. Yeni production/grammar
yok; tarihsel 4/4 TLS kaydı korunur, dedicated güncel kapı 5/5 oldu.

## K-234 — Runtime ayar profili

14.10.2026: onaylı A6(2) için mevcut host bayraklarını bounded JSON profile
taşıyan CLI adaptörü eklendi. Yeni grammar/API/dependency ve owner/edge yok.
GB-057 güvenlik allowlist ve eski reader yokluğu sınırını kaydeder;
aynı buildJSON korunur, ayrı --ayar-semasi capability seçici guard girdisidir.

## K-232 — MIME ürün dilimi

14.10.2026: gerçek zee-cekirdek katalog PDF/B2 talebine tek ekli kalıp,
readonly bounded binary ek, Reply-To ve alternative gövde açıldı. Core freeze
dogfood-change exact provenance aynı dilimde; K-174 aynı gün restart ile
11 Kasım bitişini korur. Bağımsız review FIFO ve dosya tutarlılığı adayını
düzelttirdi; GB-058 kapandı. Inherited AUTH/reply riskleri ayrı K-236/K-237;
queue ve canlı katalog teslim kabulü açık.

## K-233 — Signed yerel pin seçici

14.10.2026: explicit verifier/key, signed katalog/sidecar/binary ve private
snapshot ile iki proje exact pin seçer. Bağımsız review FIFO swap, derin JSON,
loader environment, host argv ve pin temp cleanup sertleştirmelerini
gerektirdi; 25/25 offline kabul geçti. Yeni compiler source/grammar yok.

## K-236 — SMTP AUTH echo hata maskelemesi

14.10.2026: gerçek localhost AUTH535 echo, eski sender’ın Base64 credential
payload’ını native/runtime hata metnine taşıdığını doğruladı. Public native
sender ve iki plain handler başarısızlığı sabit C029 maskesine eşler; mevcut
SMTP/TLS/deadline kontrol gövdesi byte düzeyinde korunur. GB-060 kapandı,
ADR-099 ve üç native/runtime/CLI testi ile gerçek `smtp` regression kipi
bağlandı. Exact fixed_by kaynak commit’ini izleyen kayıt işidir; K-237
SMTP yanıt tahsis bütçesi ve canlı ürün/sağlayıcı kabulü ayrı kalır.

## K-237 — SMTP bounded yanıt okuyucusu

14.10.2026: LF/EOF öncesi 1 MiB tüketim açığı, kalan 16 KiB + 1 bayt Take ve 16 KiB + 1 bayt kapasiteli tek yanıt tamponuyla kapatıldı (ADR-100/GB-061). Beş actualhelper ve native LF-yok corpus, eski gövdeyle ret/düzeltme geri konunca kabul; consumed16385 ile fixed-prefetch24576/unused8191 ayrıdır. Kaynak başlangıcı cbacc4c09cf0534b7436f33d771a30ce687d510f kesin; exact fix SHA/fixed_by/compiler-freeze beyanı takip kaydıdır. Benchmark/kalıcı state/grammar değişmez; archive kanıtı uzak CI kabulü değildir.

## K-238 — rustls kilitlerinde güvenlik yaması

14.10.2026: güncel RustSec RUSTSEC-2026-0346/0347/0348/0349 için ortak
yamalı rustls 0.23.46ya iki lock yükseltildi. ureq 3.4.0 ve manifest/source
korunur; actual ring/logging/std/tls12 feature tree özel Debug cache,
ECH/Brotli/hybrid exploit iddiasından ayrılır (ADR-101/GB-062). Ignore yok.
Canonical artifact/SBOM yeni kilidi alır; eski build kanıtı ve performans
tarihçesi korunur. Yeni yerel kapı/iki-klon/remote CI sonuçları exact kaynak
kayıtlarına ayrı yazılır; tam audit veya release tamamlanmış sayılmaz.

- 2026-10-14 K-239/GB-063: Yeni inceleme raporunun üç özel CI URL’si
  rol/hash kaydına çevrildi; 17 iş commit’inden 15’i yalnız izole dalda
  yeniden kuruldu. Exact kaynak/freeze/regression/TLS referansları taşındı;
  başlangıç ve kullanıcı checkout’u korunur, eski kanıt yeni SHA’ya atanmaz.

- 2026-10-14 K-240: MIME sonrası katman dosya bütçileri GET ve replay
  uygulamalarını mevcut handler sahiplerine taşıyarak korunur. Semantic
  davranış ve state aynı; source maintenance/compiler/freeze kaydı exact.

## K-242 / K-243 — Kesinti ve kaynak arşivi devam dalgası

14.10.2026: K-242 gerçek COMMIT cevabı fault kanıtını yedi TLS vaka yanında
dört owned loopback kontrol/fault ile genişletir (ADR-103/GB-065). PostgreSQL
durable commit sonrası hata sınırı incelendi; üretim C027 politikası ve
compiler kaynakları korunur. Modelde backend-known Red, native SQLSTATE
çıkarımı değildir. Strict skor kartı ve bounded proxy normal Cargo kapısına
katılır; native sonuç exact devam raporunda ayrıca tutulur.

K-243 controlled concurrent HEAD ile eski manifest/yeni ZIP exit0 arızasını,
../symlink çıktı kaçışını ve quoted UTF8 listeyi doğruladı. Tek SHA, NUL,
canonical çıktı ve yayın öncesi eşlik gerçek Git testleriyle kapandı
(ADR-104/GB-066). Tool/test değişikliği grammar, public API, production
bağımlılığı, kalıcı compiler state veya benchmark iş yükü değiştirmez.

14.10.2026 K-244/GB-067: resmî v7.5.11 macOS arm64 portable runtime
exact release/checksum doğrulaması sonrası yalnız geçici alanda yürütüldü.
Eski wildcard kaldırıcı kurulu2/yabancı0 sonucunu verdi; LiteralPath
düzeltmesi altı pozitif/negatif fixture'la kurulu0/yabancı2 ve fail-closed
retleri doğruladı. Windows Cargo ve tatbikat native fixture'a bağlıdır;
PS5.1 source uyumu gerçek PS5.1 veya fiziksel Windows kanıtı değildir.

## K-248 — LSP yüzde UTF-8 dosya yolu

14.10.2026: gerçek stdio oturumunda literal URI tanısız, yüzde kodlu Türkçe
klasör URI'si A010/S015 verdi. İlk LSP commit'indeki byte→char hatası
minimal UTF-8 bayt çözümüyle düzeltilir (ADR-108); native disk-birim
regresyonu, bozuk UTF-8 retleri ve exact fixed_by izleyen kayıtta tutulur.
Yeni grammar, URI platform kapsamı veya cache eklenmez.

K-248 exact düzeltme `176a35f09926dafdecfc15e30f1e5776714f3361`; ilk arızalı LSP kaynağı
`9a1f0b7e683bf778d3226aecbe8bd7b5f273740e`. Manifest/freeze/semantic
beyan izleyen commit'te kayıtlıdır; geniş faz exact kabulü devam eder.

## K-245 — Credential dosyası host pilotu

14.10.2026 D3 gerçek ürün talebi mevcut env bağlarıyla, compiler büyümeden
POSIX host aracına indirgenir (ADR-105/GB-068). Native allowlist ve SMTP
AUTH1/DATA1 dahil14 actual vaka; tam P25 ve file-native inheritance sınırı
açıktır. Exact temiz kaynak kabulü devam eder.

## K-246 — Worker host yaşam döngüsü ve public launcher

14.10.2026 B5/P13 dar host pilotu ADR-106/GB-069 ile tanımlanır. Actual
önce kanıtında exec node frontend TERM owned workerı bırakmıştır; WNOWAIT ile sahipli
PID koruyan Python kontrolcü ve ayrı supervisor readiness/identity/cleanup
kampanyasıyla düzeltme kabulü devam eder. Tam drain/reload/P14 açıktır.

## K-247 — Kalıcı SQL iş kuyruğu prototipi

14.10.2026 B1/P09 mevcut PG writer/eylem ile kaynak helper'ına indirgenir
(ADR-107/GB-070). K-164 kataloğuyla karşılaştırmada temel SQL/Metin/Sonuç
yüzeyi yeterlidir, yeni dil sürtünmesi veya compiler ihtiyacı icat edilmez.
11 native vaka ve16 strict validator hazır; temiz exact kabul devam eder.
Gerçek Python kaldırılması, SMTPretry/provider ve tam P09 açık kalır.

K-245–K-248 source `6a85a3ab3a16935a042a4b7ec82e8ac323683270`: çalışma ağacı faz894/900,0hata6dedicated
atlama; ayrı25 worker/14credential/11queue+16validator aday kabulü.
Compiler source etkisi yalnız K-248 cfg(test) taşımasıdır; semantic
maintenance/core-freeze beyanı izleyen committe exact kaydedilir. Temiz
final kabulü ve native28kampanya ayrı devam eder.

## K-249 — Anonim TR–EN plain Metin sayfa

14.10.2026 C4/P21 gerçek talebi mevcut görünüm/Metin/birim/sözlük ile tek
anonim article fragmentine indirgenir (ADR-109/GB-071). K-164 kapasitesi
yeterli; yeni dil sürtünmesi veya compiler özelliği yoktur. Dört Zee testi
ve yedi actual nativeCLI exactHTML/XSS/ret senaryosu; bağımsız incelemenin
Python3.9 adaptör bulgusu streaming SHA256 ile kapandı. Genel layout/i18n,
list/detail/router ve full P08/adoption açıktır; temiz exact kabul sürer.

## 15 Ekim 2026 — K-245–K-249 temiz pilot kabulü

Exact c67a69e6ed9c24c4a540a55eeaaa986a348a2de3 kaynakta faz895/901,
0 başarısız/6dedicated atlama; ayrı PG28=5/1/11/11, credential14,
supervisor25 ve Python3.9/3.13 TR–EN7+4 geçti. Fmt/spec203/clippy/deny/
fuzz/supply/sır443commit+tree ve semantic/core korukları geçti. Kanonik
iki temiz Mac ARM64 klonu exactSHA dirtyfalse ve eşhash/SBOM/provenance
verdi; sourceZIP1190 birebir doğrulandı. İlk dış Cargo target ayarı faz
894/901 bir hata ve aggregate şema KeyError ham kayıtları saklandı;
yalnız dış koşucu doğrulamaları düzeltildi, kod yeniden etiketlenmedi.
[Toplu kayıt](../docs/urunlesme-pilot-k245-k249.md) bütün açık sınırları
korur. Başlangıç ve ürün checkout'u temiz/aynı SHA; push/yayın yoktur.

## K-252 — Düz metin SMTP mutlak süre bütçesi

15 Ekim 2026: gerçek 200ms/3011ms slow-trickle arızası mevcut özel MIME wrapperı paylaşılarak giderilir. C029 ve no-retry korunur; DNS iptal edilemez. ADR-110, GB-072 ve security/smtp-yavas-yanit regresyonu aynı dilimdir.

## K-250 — PostgreSQL statement fault kanıtı

[ADR-111](../adr/111-postgresql-statement-fault-kaniti.md): gerçek 40P01 ve
40001, no-retry sayaçları, outer rollback onayı ve bağımsız durable observer
iki native vakayla sınanır. Dedicated TLS kapısı yedi vakadır; COMMIT
belirsizliği ADR-103/C027 olarak kalır. Çalışma ağacı native7/strict9 geçti;
temiz exact ortak kabul ayrıca gereklidir; provider/full fault matrisi açık.

## K-251 — DB ve göç hazırlık probu

[ADR-112](../adr/112-db-goc-hazirlik-probu.md), mevcut CLI ile uygulama
sahipli tek seferlik DB+migration gate üretir. Native13/strict10 yerel aday
kabulü vardır; compiler özelliği yoktur. DB/worker nesli değişince yeniden
prob gerekir; continuous/TTL, request metrics/drain/config reload ve P14
socket devri açık kalır. Gerçek ürün/platform adoptionı ve exact ortak temiz
kabul ayrıca gereklidir.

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
[actual raw proof](../docs/incelemeler/urunlesme-20261014/k255-lsp-olcum/measurement.json)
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

## 15 Ekim 2026 — K-257/K-258/K-259/K-260 yerel aday ürünleşmesi

B1/B5/B6/D3 gerçek ürün ihtiyaçları mevcut grammar ve v1 facade genişletilmeden
minimum CLI/runtime/host dilimlerine indirildi. ADR-116–119 sınırlı kabul,
GB-078–081 kaynak/ret/olumsuz test sınırlarıdır. Native listener17/FD16,
request/PG metrics dedicated8, credential bridge7+2, finite SQL dispatcher11
yerel aday kabulündedir. Sayılar ayrı kampanyalardır; aynı temiz final source
veya faz toplamı gibi toplanmaz.

Listener gerçek TCP LISTEN fd alır, ayrı fresh ready/control/receipt ile nesil
başlatır; issued accept sonrası TERM akışı tamamlar, default direct bind'i
korur. Shared JSON quota429 ve revoke401 restart/overlap boyunca korundu;
1000 concurrency1/dört rollover sentetik yükte no retry/no quota reset.
Dispatcher35s handler bağımsız heartbeat alırken log backpressure ilerlemeyi
engellemedi; owned leader kaybında alt grup kapandı, foreign fixture sağ kaldı.
Credential metric capability sadece designated metadata FD'dir; socket devri
ve arbitrary FD/secret yetkisi açılmaz.

Bu dalga yerel çalışma ağacı/adayı kabulüdür. Listener17/FD16, metrik8 dedicated,
credential7 model/subprocess+2 native ve dispatcher11 sayıları ayrı kampanyalara
aittir; Cargo/libtest toplamına eklenmez. Listener birleşim kanıtı pinlenmiş
`2caa26e55e50bf35b4220e4f6d16ac7273f337159243b6e97c8f2443581adbf8` ikilisinin
actual BuildJSON'unda `17b29da1b8321fe6dcc4d34bd2027c4c969bf406` tabanı ve
`dirty=true` taşır. Bu kimlik temiz kaynak kabulü değildir. Final exact temiz
ortak faz/native, 900 sn host tatbikatı, 1800 sn soak, dört hedef explicit ASAN
RC/Miri, imza/kurulum ve fiziksel platform kanıtı henüz bu yeni kaynağa alınmadı.
Önceki d42f147 temiz kabulü kendi tarihsel kaynağında kalır.

Bu bölüm k251'in K262 belgesine eklenir; ortak dosya eski snapshot ile
üzerine yazılmaz. Root source/index/map/spec/katman ve beyan/gate birleşimini
yönetir. Gerçek P09/P13/P14/P25 adoption, tam anonim ürün, insan/lisans/fiziksel,
uzak CI ve RC kapıları açık kaldı;39 kalemin tamamı tamamlandı denmedi.

Güncel ek sınır: K263 owned-host cleanup dar düzeltmesi ac077e31 ile commitlendi; yukarıdaki yerel
aday makbuzları birleşik finalclean özellik kabulü değildir.
K262 dar source/argv düzeltmesi 7c56518c ve exact provenance4d8edeb2 ile kapalıdır; ortak özellik kabulü açıktır.

Kanonik güvenlik sırası: atomik K-263 owned-host cleanup düzeltmesi GB-077 ile ac077e31 kaynak commitinde kapandı; K262 exact provenance4d8edeb2 ile kapalıdır. Ortak finalclean özellik kabulü beklenmektedir. Kaynak `54a8d6dc0efb060ae5644b37546da40ad03ee035` ile commitlenen özellik dilimlerinin kayıtları K-257/GB-078, K-258/GB-079, K-259/GB-080 ve K-260/GB-081’dir; ADR-116–119 numaraları korunur. Önceki immutable dış-stage makbuzlarının geçici GB etiketleri tarihsel kanıttır, kanonik yeni kayıt kimliği değildir. Finalclean/900sn host/1800sn soak/RC kabulü bu revizyonda ileri sürülmez.

## K-263 — Sahipli supervisor EPERM geçişi

K-263/ADR122/GB077 dar host correctness adayıdır: gerçek sahipli worker EPERM/WNOWAITNone geçişi artık tek mutlakgrace deadline içinde heldleader üzerinde gözlenir. Persistent ambiguity/returncode-set/ECHILD failclosed, canlı descendant temizliği ve foreigngroup sınırı korunur. Ayrı8 lifecycle testi +Cargo wrapper1 mevcutworker25 sayısını değiştirmez. Compiler source/API/grammar, performans/soak ve K262/featurewave kapsamı değişmez. Dar host source commit ac077e31e761e401eedc5140a8035fd02f2a19ba ve 905/914 faz kapısı tamamlandı; birleşik özellik finalclean gate AÇIKTIR; tamamlanmış release/adoption iddiası yoktur.

## K-264 — Kritik işlevlerde dar sorumluluk incelemesi

[ADR-123](../adr/123-kritik-islev-secici-taban-incelemesi.md) dört yeni kayıt ve yalnız govde tabanını gerekçeli kabul eder. Bütün diğer satır değerleri/eski kimlik/global paylar korunur; gerçek islev_egilimi denetimi64 kayıtla geçmiştir. Kaynak davranışı değişmez; fullclean/RC/soak/ürün kapıları ayrı açıktır. Mevcut olmayan parser/MIME kapsamı varmış gibi gösterilmez.

K-259 ilk adayın geç EOF admission arızası GB-080 içinde aynı ilk özellik diliminde düzeltildi: kalan poll bütçesi ve EOF sonrası deadline/sinyal kontrolü; ayrı normal Cargo gerçek worker1 HTTP byte0/terminal0/owned cleanup doğruladı. Native17 ve quietFD16 ayrı sayılardır; finalclean RC/soak kabulü açık kalır.

K-257–260 birleşim adayında seri tam faz 924/936 geçti, başarısız0/atlanan12; kaynak+belge93 dosya koşu boyunca aynı hashte kaldı. Ayrı fmt/clippy, katalog1+tazelik6, spec214 ve işlev64 kapıları geçti; sırtaraması/sürekli güvenlik temizdir. İlk başarısız koşu (paralel Cargo binary-pin değişimi ve korpus ürün politikası receipt yetkisi eksikliği) dış immutable kayıtta korunur. Bu sonuç finalclean, dedicated DB/native, 900sn host,1800sn soak veya RC kabulü değildir.


## K-259 Native listener geç EOF regresyon sahipliği

İlk henüz commitlenmemiş native listener adayında gerçek owned fixture geç EOF
sonrası admission gözledi; GB-080/ADR-118 aynı ilk özellik diliminde düzeltildi.
`native-listener-deadline` semantic kipinin minimal security kaynağı gerçek native
helper ile tekrar oynatılır; `introduced_by=-` korunur, `fixed_by` ilk özellik
kaynak commit'inin exact SHA'sıyla izleyen provenance kaydında bağlanır.

K-257–260 kaynak commit `54a8d6dc0efb060ae5644b37546da40ad03ee035` öncesi tam faz926/938 geçti, başarısız0/atlanan12; dondurulan97 kaynak+belge aynı kaldı. K-259 minimal `native-listener-late-eof` vakası introduced_by=- ve exact fixed_by bu SHA ile takip provenance dalgasında kaydedilir; gerçek Unix replay ayrı nonempty testtedir, Unix dışı native vaka açıkça ignored kalır. Semantic-change/dogfood-change beyanları K-259/ADR-118 ve gerçek B5/B6 provenance zincirine bağlanır. Bu kaynak/provenance kapanışı finalclean/native900/soak1800/RC veya ürün adoption kapanışı değildir.

Provenance adayının ilk tam fazı test-only çıktı adı yarışını yakaladı: aynı PID ve eş SystemTime nanos ile paralel native/preflight aynı fresh dizini seçti; 16-vaka makbuzu mevcutken native17 reddedildi. Wrapper yoluna exact vaka rolü eklendi; üretim compiler/host davranışı değişmez. Başarısız926/939 koşu ayrı dış makbuzda korunur, geçer kabul edilmez.

Son kapsam incelemesi semantic regression grubuna yalnız `proje` ekler: actual DIRECTORY çalıştırması ProjeGrafigi çözümü/kilit/giriş/politikayı yürütür. Deadline sonrası client TCP baytları native HTTP parser tarafından kabul edilmediğinden `http` eklenmez. Vaka rolüyle ayrılan output düzeltmesi sonrası927/939 geçti, başarısız0/atlanan12; son `proje` kapsam metadatasıyla tam kapı da 927/939 geçti, başarısız0/atlanan12.

## K-265 — Exact kaynak dış RC kanıtı

[ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) sourceS/historyE self-reference doğruluk boşluğunu explicit dış immutable paketle ele alır; kaynak eşdeğerliği/bypass yoktur. İzole25 sentetik protokol+9 kısa ownedprocess test dilimi, tam4ASAN2Miri/rawhash/initialsourcecorpus/erkenHEADpin/streamingdizinbütçesi negatiflerini kapsar. K-265 kaynak commit’i `1367ce1a7d0281d8a7f3d9307021afbc452da15f` ile kayıtlıdır: kaynak öncesi tam faz928/940 geçti, başarısız0/atlanan12; son EOF boşluğu düzeltmesi sonrası25 protokol testi yeniden geçti. Final gerçek cleanS uzunASAN/Miri kampanyası,900/1800/release/ürün adoption kapıları açıktır. Kullanıcı AGENTS değiştirilmez, exactsourceS ve append-only arşivE ayrımı açık tutulur.


## 15 Ekim 2026 — K-267 typed credential/listener ve quiet ret

[ADR-125](../adr/125-credential-native-listener-kompozisyonu.md)/GB-083 mevcut B5/B6/D3 ihtiyacını named listener/ready/activate/startup ve optional metric rolleriyle birleştirir. Actual native child PID startup FIFO üzerinden gelir; host yalnız kendi launcher Popen/grubunu tutar, child startup FD almaz. Kaynak/config/credential öncesi borrowedrol kontrolü, default noinherit ve sabit secret-masked metadata sürer. İlk adayda reddedilen `=değer` FD yazımı stdout alias pipe'ına66baytmetadata bırakıyordu; quiet tarayıcı beşrolü ve her occurrence'ı bağımsız inceler, yazımı grant etmeden sıfırbyte ret sağlar. Model5 içinde90 gerçek alt-süreç alt-senaryosu vardır; ayrı vaka toplamı diye toplanmaz.

İlk tam faz929/942 geçti, başarısız1/atlanan12; frozen33 dosya değişmedi. Tek hata eski K-260 model7'nin stdout/stderr alias retlerinde JSON beklemesiydi. Yalnız açık alias oracle'ları sıfırbyte+boş kontrolpipe olarak güncellendi, diğer ret JSON sözleşmesi sıkı kaldı. Düzeltilen model7 ve odaklı normal Cargo4 (model5/native5+model7/native2 kampanyaları) geçti; son tam faz yeniden yürütülür. Bu kaynak/protokol kabulü final temiz kampanya, Linux/systemd/Windows/file-native sır veya canlı ürün kabulü değildir.

İkinci tam turda K267/K260 köprüleri geçti; toplam929/942, başarısız1/atlanan12 oldu. Mevcut semantic koruk testinin iki paralel vakası aynı PID+duvar saati damgasıyla aynı geçici Git deposunu oluşturdu; git init info/exclude File exists verdi. Test helper'ına süreç içi atomik sıra ve exclusive dizin creation eklendi; production Rust/katman/semantic davranış değişmedi, test sayısı aynı kaldı. Yeni Python importunun legacy -B'siz çağrıda ürettiği __pycache__ kaynak olarak alınmaz; .gitignore Python bytecode'u hariç tutar. İlk35-sayım preflight'ı bu artefaktı36.satır gördüğünden snapshot launch sonrası alınmıştı; zamanlama istisnası ve iki başarısız rapor korunur. Son tekrar yeni kaynak listesiyle koşu öncesi dondurulur.

K-267 son doğrulama notu: ilk iki başarısız koşunun ardından v3/v4 de mevcut
SMTP testinin iki saniyelik korumasında 929/942 geçti, 1 kaldı, 12 atlandı.
Her iki koşuda sabitlenen 37 kaynak dosyası değişmedi. Exact/focused14 geçti;
bağımsız owned sekiz eşzamanlı koşu problemi üretti. Dış tanı kopyası nativeTLS
ilk I/O öncesi platform kurulumu ve hata metni süresini ayırdı. Yalnız testte
25 satır tam TLS hazırlığı eklendi; production Rust, 60 ms/2 sn, silent peer,
ikili plain/TLS sınaması ve 132 lib/14 MIME sayısı değişmedi. Sabitlenmiş
uninstrumented aday tekil, sekiz eşzamanlı ve önceki IO lib seçicileriyle geçti.
Ham v3/v4 ve dış tanı/aday kanıtları korunur; yeni tam faz v5 koşusu 930/942 geçti, 0 kaldı, 12 atlandı (380.442 sn); sabitlenen 40 dosya koşu boyunca değişmedi. Sonrasında yalnız bu sonuç notları güncellendi; katalog/tazelik kapıları yeniden alınır.
Bu compiler/src değişikliği semantic davranış değiştirmeyen maintenance'tır;
kaynak commit'inin exact maintenance/compiler-freeze beyanı takip commit'inde
kaydedilir. Yeni compiler özelliği, güvenlik bulgusu ya da regression iddiası yok.

K-267 kaynak commit'i `c86c843f86d888cb53591da2b6b3b845de054113` olarak
kaydedildi. Aynı 40 dosyalık adayın tam fazı 930/942 geçti, 0 kaldı, 12 atlandı;
sonrasında yalnız dört durum paragrafı güncellendi ve katalog1/tazelik6 tekrar
geçti. Compiler/src yalnız cfg(test) hazırlık bakımı taşıdığı için exact
compiler/core-freeze maintenance satırları bu takip commit'inde korunur. Yeni
compiler bugfix ya da semantic değişiklik yoktur; yeni regression kaydı
gerekmez. Production modül/kenar, ADR-046 katman fixture'ı, SCC, API, normatif
214 madde ve performans tarihçesi değişmedi. Final clean/900/1800/RC kabulü
K-267 commit'i alınmış olmasından türetilmez.

## 15 Ekim 2026 — K-268–K-270 keyed entegrasyonu

K-268/ADR-126/GB-084 sonlu timer37 hazırlığı; K-269/ADR-127/GB-085 kopyalanabilir site/panel2 mevcut CLI/HTTP pilotu; K-270/ADR-128/GB-086 yerel import/proje launcher14 ve korunmuş selector25. Yeni üç normal Cargo vakası gerçek alt-senaryolarıyla ayrı sayılır. Native Linux/systemd/SQL timer, gerçek kullanıcı/live ürün, production publisher/platform ve final temiz kaynak kampanyaları açık; P09/P23/P07 kısmi kalır. Yeni compiler/src/grammar/facade/dependency veya spec normatif madde yoktur; spec214 ve önceki source54/c86 maintenance/provenance, K267 kayıtları korunur.

[Timer](../docs/sonlu-dispatcher-timer.md), [başlangıç](../sablonlar/README.md), [yerel araç](../docs/derleyici-yerel.md).

K-268–270 ortak çalışma ağacı kabulü: dondurulan 41 dosya koşu boyunca
değişmeden tam faz matrisi **933/945 geçti, 0 başarısız, 12 explicit ignored**
sonucunu verdi; faz süreleri toplamı 376.425 saniyedir. Timer37, kopyalanan
site/panel2 ve yerel araç14 (eski seçici25 korunarak) normal Cargo kapısındadır.
Fmt/clippy/işlev64/spec214/mimari/SCC/API/uyumluluk/katalog/tazelik/tedarik,
sürekli güvenlik, kanonik sır taraması ve semantic/core-freeze korukları geçti.
Bu kayıt temiz exact kaynak/native Linux/systemd, 900/1800 saniye, ASAN/Miri,
kurulum veya sürüm kabulü değildir; ilgili açık sınırlar korunur.

## 15 Ekim 2026 — K-271–K-274 dar araç ve host sınırları

K-271/ADR-129/GB-087 mevcut CLI üzerinden owned web test kitini, K-272/ADR-130/GB-088
sabit typed tam TR/EN golden'ı, K-273/ADR-131/GB-089 yeni owned modül scaffold/journal
profilini ve K-274/ADR-132/GB-090 explicit TTL/finite DBwatch/configHUP dilimini
aynı source/doc wave'inde bağlar. K-268–270 exact62282aec tabanı ve bütün eski
ledger/provenance korunur. Public facade/grammar veya production Rust değişmez;
K-273 SQL archive yürütmez. K-271/274 dedicated PG cohort'ları default ignored'dır;
alt-kohortlar unique case sayısı değildir. Current-source Cargo/generated reports,
serial fullphase ve finalclean/common/900/1800/RC ayrı root kabulüdür. Gerçek
ürün/P08/platform ve tam P20/P22 kapanışı ileri sürülmez.

## K-275 / ADR-133 — Owned PDF backend kararı

K-275/ADR-133/GB-091 sabit owned PDF host profili: mevcut Zee JSON örneği, exact ReportLab4.4.9/pypdf6.10.0/Pillow12.3.0, stdlib8 normal ve hostbackend8 explicitignored ayrımı. Sabit kaynak/font/notice, bounded job/output ve nofollow roller korunur. Finalclean S native emitter+backend8 ortak kohortu ayrı zorunludur; tarihsel dirty kanıt temiz S sayılmaz. P11/B3 Zee içinden invocation/resmi signedplugin, ürün/adoption/P08/platform ve proje lisansı açıktır; full900/1800/RC/soak/kurulum kabulü ileri sürülmez. Fontun özgün BitstreamVera+Arev telif/permission metinleri asset yanında korunur; proje lisansı ertelemesi notice muafiyeti sayılmaz.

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
gerekir. Tam P04/P05, ürün/kanal/platform/adoption açık kalır. [Rehber](../docs/onceki-kucuk-surum-korpusu.md).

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

## K-281–K-294 — 15 Ekim ikinci teknik dalga

Durum: uygulanmış adaylar ve açık araç retleri; clean exact kabul sürüyor.
[İş bazında sonuç ve açık kapılar](../docs/urunlesme-ikinci-dalga-20261015.md) bağlayıcıdır.
K-284/C5 ve K-287/C2 exact cd5d12f0008620819e6167af5146e83503fd2b38
zee-cekirdek talebinin minimal araç yüzeyleridir; grammar genişletilmez.
K-294 mevcut control-FD correctness düzeltmesi, kaynak SHA + regression
follow-up olmadan kapanamaz. K-288 ve K-293 araç retleri nedeniyle açıktır.

### K-285 — aday SQL HTTP çıktısının kaçış sınırı

İlk kaynak commitinden önce v3 host, JSON metnini HTML bağlamında bütünüyle
kaçışlayıp sabit pre öğesinde sunar. Model10 ve gerçek Mac PostgreSQL9
olumlu/olumsuz test geçti; GB-101 kapandı. Tarihsel yayımlanmış sürüm
veya tarayıcıda çalışmış istismar iddiası yoktur; temiz exact kabul bekler.

### K-293 — P33 incelemesinin açık sınırı

Salt okunur beş alan/20 test matrisi var; koordineli reproducer otomatik
araç incelemesince reddedildi. GB-109 düşük önemle eksik kanıtı izler;
gözlenmiş istismar veya kapanmış yarış koşulu iddiası verilmez.

### K-294 — designated FD sessiz ret düzeltmesi

Mevcut stderr alias tanı sızıntısı actual26 ile giderildi; GB-110 düşük
önemle exact kaynak SHA ve minimal regression follow-up kaydını bekler.

K-294 kaynak/provenance takibi: `382beed1d01440f6f9df28b5ac7a111fbe1f75ee`
exact `fixed_by` ile `native-metric-stdio-alias` minimal regresyonuna
bağlandı. Gerçek owned host ile nonempty native korpus testi dahil dokuz
semantic regresyon testi geçti; compiler/core-freeze beyanları kaydedildi.
GB-110 temiz exact kabul tamamlanana kadar açıktır; RC/Miri/soak, native
ve yeni JetBrains kaynağı kabulünün yerine bu sonuçlar kullanılamaz.

## K-295/K-296 — S2 kabulünün ardından yeni kaynak gereği

S2 `e35b617095e6a9d00915794d6adee90842238a5f` final kabul değildir.
macOS iki-klon paketi, canonical stdio probe'ları, TR/EN, signed-PDF9, SQL9,
starter14, kapsam, bridge4/19HTTP+negatif6 ve mixed-revision9 kanıtı korunur.
Linux dispatcher0/4 ve fault stale-gate oracle başarısızlığı K-295/K-296 olarak
ayrıldı. İlk worker-loss geçti; her iki başarısız native koşunun cleanup'ı temizdir.
S2 ASan/soak kampanyaları sahipli cancel-file ile erken kapatılmış, outer
handle'lar reaped olarak kaydedilmiştir; 30 dakika/1800 saniye kabulü sayılmaz.
İki düzeltme uygulanmış adaydır; yeni temiz kaynakta ortak/native/RC/Miri/soak
ve JetBrains kabulü beklenir. Compiler/grammar/tanı/yüzey/API/katman/bağımlılık
değişmedi; C1/P33 araç retleri ve insan/platform/ürün kabulü açık kalır.

## K-295 — daemon unit'in explicit yürütme düzeltmesi

S2 `e35b617095e6a9d00915794d6adee90842238a5f` gerçek Linux koşusunda
daemon ExecStart yalnız --config taşıdığı için check-only kipinde exit0 dönmüş,
hiç SQL tick başlamamıştır (0/4; cleanup_errors boş, owned_units_released true).
Üretilen daemon artık explicit --run, OnCalendar hizmeti yalnız --once taşır.
Doğrudan CLI varsayılan preflight ve render'ın servis başlatmama sınırı değişmez.
Eski unit dosyaları yeniden --render ile üretilmelidir. Exact S2 kaynağına karşı
yeni regresyon kırmızı, düzeltmeyle hazırlık22 yeşildir; yeni temiz Linux kabulü
beklenir. Host correctness düzeltmesidir; compiler bug/grammar/tanı/API değişmez.

## K-296 — deduplikasyonlu state olayı yerine gerçek liveness oracle

S2 release kabulünde worker-loss vakası geçti; stale-gate vakası aynı ready=false
durumunda yeni state olayı beklediği için kırıldı. Supervisor state'i yalnız
readiness değişince yayımlar; üretim davranışı korunur. Native koşucu iki worker'ın
Build kimliği doğrulanmış HTTP200 liveness'ını doğrudan owned Supervisor probe
ile gözler. Startup reddi, hiç ready=true olayı olmaması, eski gate bayt/mtime
değişmezliği ve bütün owned handle kapanışları birlikte zorunlu kalır. Yalnız
test oracle düzeltilmiştir; native DNS veya production lifecycle genişlemez.
Yeni temiz native kabulü beklenir.

## K-297 — ordinary LSP UTF-16 konum düzeltmesi

S3 raporundaki BMP dışı karakter sonrası hover/definition/rename ve tanı
konumu sınırı [ADR-153](../adr/153-lsp-utf16-konum-siniri.md) ile ele alındı.
İç kaynak aralıkları korunur, dönüşüm yalnız LSP sınırındadır. Yeni
olumlu/olumsuz LF/CRLF testleri ve minimal lsp-utf16 regression kipi eklendi;
exact kaynak `5b910fccad8e694fd26fabb58e1cc39adbfd65ea` ve `bmp-disi-konum`
fixed_by kaydıyla dar K-297 kapandı. Son tam faz 996 başarılı, 0 başarısız,
25 varsayılan dışı vaka; [kabul kaydı](../docs/lsp-utf16-kabul-20261015.md). Yeni cache,
grammar veya feature yoktur. S3 kampanyaları yeni kaynağın RC/soak/IDE kabulü
sayılmaz; tam P19 ve V1 açık kalır.

Dış girdiler [kullanıcı teslim listesinde](../docs/urunlesme-kullanici-girdileri.md)
ayrıldı. Beş tam proje hazır değil, fiziksel cihaz yok; bu kapılar bekliyor.

## K-314 — Lisans MIT ve açık depo (P39, P32)

19.10.2026 kullanıcı kararı: kod **MIT** lisanslıdır ([ADR-154](../adr/154-mit-lisansi.md)).
Kök `LICENSE`, Cargo paketlerinde `license = "MIT"`, VS Code eklentisi `MIT`.
Kaynak depo aynı gün temiz geçmişle yeniden herkese açıldı: yalnız taranmış
master ve etiketler taşındı; eski depo gizli arşivde kalır, PR ref/cache
kopyaları yeni depoya geçmedi (P32 kapalı, GitHub destek yanıtı gerekmez).
Marka politikası, yayıncı/imza anahtarı ve dağıtım kanalı açık kalır; V1 kapıları
(freeze takvimi, insan oturumları, fiziksel cihaz, anonim tam korpus) değişmez.

## K-315 — P08 anonim beş site ve çekirdek ürün korpusu

19.10.2026: üretimde dağıtılmış exact commit'lerden beş site ve çekirdek kökü anonim
tam paket olarak hazırlandı ([kabul kaydı](../docs/urunlesme-p08-kabul-20261019.md)).
Anonimleştirme sözlük kapısı 0, gitleaks 0; özgün/anonim davranış eşliği korundu.
2746606 pinli derleyiciyle macOS ve Linux üretim ikilisinde `denetle` exit 0,
`dene` 343/343; süre ve RSS üçer koşuda ölçüldü. Köken özel ürün kaydında.
P08 kanıtlı; P09–P25 için gerçek kullanım sayımı kayda geçti, o maddelerin
sağlayıcı/platform/insan sınırları değişmedi.

## K-316 — Marka politikası

19.10.2026: [marka politikası](../docs/marka-politikasi.md) ve [ADR-155](../adr/155-marka-politikasi.md).
Kod MIT; ad/logo/alan adı ayrı korunur. Eğitim, yazı, "zee ile yazıldı" ve
değiştirilmemiş yeniden dağıtım serbest; değiştirilmiş dağıtımın "zee" adıyla
çıkması ve resmî izlenim izne bağlı. P39 marka kısmı kapandı; imza kanalı açık.

## K-317 — Yayıncı anahtarı ve imzalı yayın kanalı

19.10.2026 kullanıcı kararı: özel anahtar açık deponun Actions sırrında, şifreli
yedeği proje sahibinde ([ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Kimlik `sha256:50149cf7…8456` [sabit dosyada](../docs/yayinci-anahtari-v1.txt).
`surum-adayi` üç platformda derler/imzalar; `yayinla` imzayı sabit anahtarla
doğrulamadan GitHub Releases'e yükleme yapmaz. `scripts/imza-dogrula.sh`
derlemesiz OpenSSL doğrulaması; `yayin_imzasi_testi` gerçek zinciri ve üç reddi
sınar. `download-artifact` v8.0.2 pini eklendi. P39 kapandı; P24 kanal düzeyinde.

## K-318 — E-postada gömülü görsel (cid)

19.10.2026 (önceki commit 2746606f): gerçek ürün form bildirimlerinde logo dış
görsel olarak bağlandığında e-posta istemcileri onu engelliyordu. K-232 ekli ileti
kalıbı değişmeden, HTML gövdesinin `cid:<ad>` ile tam adıyla başvurduğu PNG/JPEG/
WebP eki `multipart/related` içinde `Content-ID` ile gömülür; PDF ve başvurulmayan
ekler eklenti kalır ([RFC-0034 eki](../rfcs/0034-ekli-eposta.md)). Anonim üretici
`dogfood/zee-cekirdek/mime/gomulu-logo.dil`; birim kanıtı
`eposta::mime::tests::html_cid_basvurusu_gorseli_related_icine_gomer_pdf_ek_kalir`.
Semantic ve core-freeze beyanları sonradan eklendi (CI kapısı eksiği yakaladı).

## K-319 — Açık depo CI ortamı

19.10.2026: açık depo GitHub makinelerinde Python testleri `ast.dump` özetleri
sürüme bağlı olduğu için düşüyordu; CI Python'u yerel kabul ortamıyla aynı
3.13.3'e sabitlendi (`actions/setup-python` v7.0.0 pinli), Windows'ta `python3`
komutu sağlanır. Semantic/core-freeze beyanı eksik 2746606 commit'i K-318 ile
beyanlandı.

## K-320 — Kullanılabilirlik oturum yürütücüsü (P27)

19.10.2026 kullanıcı kararı: oturumları proje sahibi yürütür. Kit protokolü
(K016-1, K-093, K-180) değişmeden zeedili.com'da çevrim içi açılıp yerelde
çalışan yürütücü: adım/süre, sabit cümleler ve kartlar, dengeli kart sırası,
yalnız cihazda kayıt, şablon biçiminde anonim Markdown dışa aktarımı, yazdırılabilir
onam formu. Golden programları üreticiyle senkron (`dogrula.sh` denetler);
`#` yorum satırları katılımcıya gösterilmez. P27 katılımcı verisi bekler.
- K-319 eki (süreç yöneticisi): Linux'ta çıkmış ama tutulan (zombi) lider, `killpg(pgid, 0)` için
  grubu canlı gösterir; `worker-supervisor.py` her durdurmada tam kapanış bütçesini bekleyip gereksiz
  SIGKILL sayıyordu (başlatıcı sağlık kontrolü 40 denemede >70 sn). Lider çıkmışsa `/proc` üzerinden
  zombi olmayan grup üyesi aranır. `pdf-plugin-host.py` yardımcı pini güncellendi. Aynı kalıp
  `lifecycle_core.py`'de de var; pinli kanıt zincirleri nedeniyle ayrı dilimde ele alınacak (doğruluk
  bozulmaz, Linux'ta durdurma yavaşlar).
- K-319 eki (Windows faz matrisi): `web_kapanis` ve `web_metrikleri` testleri yalnız Unix'te derlenir;
  seçiciler `@unix` son ekiyle işaretlendi, boş seçici denetimi Unix dışında bunları atlar.
- K-319 eki (Windows regresyonları): Windows CI 12.10'dan (12c59218) beri koşmamıştı. zee.ayar kesin kök
  `\\?\C:` önekinde "proje yolu çözülemedi" veriyordu (önek/kök artık ayrı girdi sayılmaz); yalnız Unix
  native kampanyaları `@unix`; yol ayırıcı ve WSL bash test varsayımları düzeltildi. Windows clippy
  Mac'te `cargo xwin clippy --target x86_64-pc-windows-msvc` ile önceden denetlenebilir.
- K-319 kapanış: açık depo `dil` CI 69a6d8fe'de Linux/macOS/Windows yeşil (koşu 39225691714); `surum-adayi`
  aynı commit'te üç platform iki klon eş hash + resmî yayıncı imzası (koşu 39228406948), artefaktlar
  `imza-dogrula.sh` ile yerelde doğrulandı. V1-P1-25 imzalı aday kanıtı:
  `docs/urunlesme-p125-imzali-surum-20261019.md`. Fiziksel cihaz (P29) ve ilk yayın (P30) açık.
- K-321 (19.10.2026): P29 macOS kısmı proje sahibinin fiziksel Mac'inde (arm64, macOS 26.6.2) temiz oturumda
  imzalı 69a6d8f adayıyla kabul edildi (imza/kur/program/LSP/kaldır). Bulgular: karantinalı ad-hoc ikili
  Gatekeeper'ca öldürülüyordu → `kur.sh` doğrulanmış kopyadan karantinayı kaldırır; macOS LibreSSL Ed25519
  doğrulamaz → `imza-dogrula.sh` OpenSSL 3+ arar, araç eksikliğini ayrı raporlar. Apple noter onayı ayrı
  karar; fiziksel Windows açık. Kayıt: `docs/urunlesme-p29-macos-fiziksel-20261019.md`.
- K-322 (19.10.2026): Proje sahibi kararı — açık V1 kapıları sürerken `v1.0.0-rc.1` sürüm adayı yayımlanır
  (GitHub ön-sürüm; tireli etiketler `--prerelease`). Cargo kimliği `1.0.0-dev` serisine alındı (ADR-064:
  X.Y.Z-dev). Son `v1.0.0` P27/P28/P29 ve kısmi P05/P06/P24/P31/P34 kapanınca; 12.11.2026 zamanlanmış görevi
  P28'i kapatıp durumu raporlar.
- K-322 eki: `v1.0.0-rc.1` aaf9aa88 üzerinde; sürüm adayı güvenlik kapısı dış RC paketiyle geçti (bfe454fa…,
  4 ASan×1800 sn + 2 Miri; 1022/0/27). GitHub ön-sürümü üç platform imzalı paketle yayında; indirilen paket
  imza/kur/çalıştır ile doğrulandı. Kayıt `docs/surum-v1.0.0-rc.1-kaniti.md`. Not: rc-kaniti export çıktı
  yolunda sembolik bağ reddeder; macOS'ta `/tmp` yerine `/private/tmp` kullanılmalı.

## K-323 — İstek başına kaynak yalıtımı (20 Ekim 2026)

- K-323 (20.10.2026): Harici bir web ürününün performans taramasında döngüde `x x ile y olsun` ile HTML
  kuran birkaç bin satırlık liste sayfaları C024'e takıldı; tek istek bütün worker'ı sonlandırdı, sonraki
  herkes 503 aldı. (1) Web döngüsü yalnız C013/C021/C027'yi istek düzeyinde 503'e çeviriyordu; C023/C024
  artık taslağı geri alıp ayrıntı sızdırmayan 503 verir, worker yaşar. Genel çalışma hataları (C003 vb.)
  spec/11 ve mevcut test gereği yayılmaya devam eder; ayrı karar ister. (2) Sayım her turda soldaki metnin
  tam kopyasını yeni değer sayıyordu (5.000 × 116 bayt ≈ 1,45 GB sayım). Eski metni iade etmek ya da yalnız
  canlı değeri saymak ADR-033 iade-yok ilkesini bozar ve gerçek O(n²) kopyalamayı bırakır; seçilen yol
  yerinde büyüme: hedefle başlayan `Birlestir` ve hedef metinse sağ parçalar aynı sıra ve 16 MiB tanısıyla
  değerlendirilir, zarftan yalnız kapasite artışı düşer. C024 önerisi liste + `birleşmişi` kalıbını gösterir.
  Grammar, tanı kimliği, facade, katman sahipliği değişmedi; yeni `yorumlayici/kendine_ekleme` alt modülü
  100 satır mimari bütçesiyle. `--deneysel-web` ve `--web-proxy` gerçek TCP ile denendi (503, sonra 200).

## K-324 — Web rotasında istek-yerel hata sınırı ve operatör günlüğü (20 Ekim 2026)

- K-324 (20.10.2026): K-323'ün açık bıraktığı iki konu. (1) V1 tek worker/süreç
  modelinde (ADR-034) rotadaki C000 dışı her çalışma tanısı (`?n=abc` ile C004,
  C003, C010, C019, D001 …) süreci bitiriyordu; kimliksiz rotada yeniden başlatma
  döngüsü kuran DoS sınıfı (GB-122). Commitlenmeyen prototip yalnız iki
  `web_testi` vakasını kırdı; biri ayrı bulguydu: sorgudan gelen CR/LF
  yönlendirme enjeksiyonu doğru reddediliyor ama C022 sunucuyu kapatıyordu.
  Seçenekler: izinli kümeyi büyütmek, yalnız “girdiye bağlı” kodlar, süreç
  yöneticisine bırakmak, her şeyi 503, ret kümesi. Ret kümesi seçildi: C000 ve
  iç Ç nöbetçileri dışında her tanı taslağı geri alınmış yanıtla yalnız o isteği
  bitirir; 503/504 aynı, diğerleri “istek işlenemedi; sunucu hatası” gövdeli
  500. Güvenlik gerekçesi: rota global ortamı yalnız okur (T046), bütçe istek
  başında yenilenir, eylem/çerez/oturum/yanıt taslağı her hata dalında geri
  alınır, son tarih yığını Drop nöbetçisiyle temizlenir. (2) İstek düzeyine
  çevrilen tanılar operatöre görünmüyordu (GB-123); spec/06 sessiz devam
  yasağı bakımından (1)'in önkoşulu. `GirdiCikti` `#[doc(hidden)]` iç modülde
  ve `dil::api::v1` dışında olduğundan varsayılanı boş
  `istek_tanisini_gunlukle` eklendi; `GercekIo` sorgusuz yol ve kaçışlı mesajla
  4 KiB sınırlı tek stderr satırı yazar, `IzKaydedenIo` olayı kaydetmez.
  Yorumlayıcıda doğrudan `eprintln!` ADR-046 yönünü ve wasm hedefini bozduğu
  için reddedildi. İnsan kararları: olay kimliği yok, C018/C025 500, günlük
  `anahtar=değer`. Gerçek `--web-proxy` worker'ı `?n=gizli-abc` ile 500,
  ardından 200 verdi; stderr'de tek kayıt var, sorgu yok. Gövde bittikten sonra
  yanıt commit'inin C022'si kapsam dışında kaldı. Grammar, tanı kimliği, dil
  yüzeyi ve facade değişmedi; master plan ve v1 kapıları aynı kapsamı korur.

## K-325 — dtolnay/rust-toolchain pini 683b588 (20 Ekim 2026)

- Dependabot PR'ı (merbay-erp/zee#1) eski, anonimleştirme öncesi bir master
  üzerine açıldığından birleştirilmesi ~5600 satırı geri alırdı; kapatıldı ve
  aynı yükseltme güncel master'da elle yapıldı. `e2a55d2` → `683b588`
  (upstream master 2026-10-16, "Add 1.99.1 patch release"); kurulan Rust sürümü
  `rust-toolchain.toml` ile 1.93.1'de kalır, yalnız action kodu değişir.
  GitHub (4 workflow) ve Forgejo (`zee-ci.yml`) pinleri iki envanterle
  (`docs/github-actions-pinleri-v1.tsv`, `docs/forgejo-actions-pinleri-v1.tsv`)
  birlikte güncellendi; `tedarik_kapisi_testi` 11/11 geçti. Derleyici, dil
  yüzeyi, spec ve sürüm notu değişmez.

## K-326 — 14–17 Ekim belge geçmişinin anonimleştirilmesi (20 Ekim 2026)

- Açık depo kapısı güncel ağaçta temizken tüm tarihçede 11 konum buluyordu
  (sunucu adı ve sunucu kök dizini örnek yolları; yalnız belge sürümleri). K-215 gereği
  istisna eklenmedi; kullanıcı geçmişin yeniden yazılmasını onayladı.
- Bağımsız klonda tek geçişli fast-export/fast-import: sekiz kesin metin
  değişimi güncel anonim karşılıkları uygular; regression ve iki beyan
  manifestindeki kaynak sahibi SHA'lar yeni ataya bağlanır. 98 ana dal
  commit'i yeni SHA aldı; yeni uç ile eski uç arasında yalnız bu üç kayıttaki
  38 SHA satırı farklıdır. Ölçüm/provenance kayıtları özgün SHA'yı korur ve
  [K-326 eşlemesiyle](../docs/incelemeler/k326/README.md) çözülür (GB-124).
- Seçenekler: `legacy_fingerprints` istisnası (K-215 reddi), filter-repo ile
  yalnız metin değişimi (kayıt SHA'ları var olmayan commit'e düşer, regresyon
  koruğu reddeder), üstte düzeltme commit'i (koruk provenance yeniden yazımı
  sayar). Tek geçiş seçildi. Grammar, tanı, dil yüzeyi, spec ve compiler
  kaynağı değişmez; `v1.0.0-rc.1` etiket mesajı ve yayın paketleri özgün RC
  SHA'sını korur.
- Force-push sonrası (20 Ekim): master `d72a949` üzerinde `tedarik`,
  `acik-depo` ve üç platform `dil` yeşil. Yeniden yazılan etiketin push
  koşuları beklenen biçimde kırmızıdır ve bilinçli olarak öyle bırakıldı:
  `surum-adayi` yayın adımı var olan Release'i ezmeyi reddetti (paketler ve
  imzalar özgün kalır); `dil` macOS/Windows'ta etiket ağacı (`87598d4d`)
  K-326 eşlemesini içermediğinden eski ölçüm SHA'sı çözülemez, Ubuntu'da
  conformance tabanı silinmiş eski etiket nesnesidir. Hata gerçek değildir;
  yeniden koşmak düzeltmez. İş akışına etiket istisnası eklenmedi (rastgele
  force push kapıları atlayamaz); etiket yeniden çekilmez.
- Enterprise ve Git2 aynalarının dal/etiketleri origin ile birebir eşitlendi
  (K-215 öncesi kalan eski etiketler değiştirildi/silindi).

## K-327 — Yanıt yazımı sırasında istemci kopması (20 Ekim 2026)

- K-327 (20.10.2026): zee-cekirdek ölçeğinde ölçülen W1 (P0). 2,3 MB site
  haritasını isteyip ilk baytlardan sonra RST ile kapatmak üç worker'ın üçünü
  de `C022 … HTTP yanıtı yazılamadı: Broken pipe` ile düşürdü (nginx
  `proxy_ignore_client_abort on` arkasında da). K-324 bu yolu bilinçli olarak
  kapsam dışında bırakmıştı. Karar (ADR-157 eki): socket yazım hatası tanı
  değil, istemcinin yanıtı almadığı bilgisidir; `web_yanit_taslagini_yaz`
  `YanitTeslimi::IstemciKoptu` döndürür, oturum commit'i geri alınır, stderr'e
  tek satır, native `final_write_errors` sayacı (yeni şema alanı açılmadı),
  worker sürer. Kalan C022: iç tutarlılık ve kopma sonrası oturum geri
  alımının başarısızlığı (fail-closed). Reddedilen: yazımı tekrar denemek,
  oturum commit'ini korumak, yeni metrik alanı. Gerçek worker testi düzeltme
  olmadan ilk kopmadan sonraki istekte bağlantı reddiyle kırıldı; düzeltmeyle
  100 ardışık kopmada 64'lük izin sınırı aşıldı ve sonraki istek 200 kaldı.
  Grammar, tanı kimliği, dil yüzeyi ve `dil::api::v1` değişmedi.

## K-328 — rustls-webpki/webpki-roots RustSec yükseltmesi (20 Ekim 2026)

- 20.10.2026'da yayımlanan iki RustSec duyurusu değişmeyen master'da
  `cargo deny` advisories adımını kırdı (ADR-038'in öngördüğü hareketli
  advisory verisi): RUSTSEC-2026-0382 rustls-webpki 0.103.15 güvenilmezleştirilmiş
  ara sertifikaları zincirde kabul edebiliyordu; RUSTSEC-2026-0381 webpki-roots
  1.0.9 güvenilmeyen emSign ara sertifikalarını taşıyordu. İkisi de yalnız
  native çıkış HTTPS istemcisinin (`ag_istemcisi`, ureq 3.4.0 + rustls) zincir
  doğrulamasını etkiler; WASM adaptörü ve web sunucusu kullanmaz.
- Karar: `cargo update -p rustls-webpki -p webpki-roots` compiler ve fuzz
  kilitlerinde 0.103.16 / 1.0.10'a yükseltir; doğrudan bağımlılık ve
  `Cargo.toml` değişmez. Reddedilen: `deny.toml` ignore (ignore kümesi boş
  kalır, K-141), ureq sürüm yükseltmesi (gerek yok, semver uyumlu yama).
  SBOM `surum-artefakti.sh` içinde `Cargo.lock`'tan üretildiği için bir
  sonraki sürüm artefaktı yeni sürümleri kendiliğinden taşır; tarihsel
  `docs/incelemeler/k206/.../sbom.spdx.json` özgün SHA kanıtıdır, değişmez.
  Compiler kaynağı, grammar, tanı, dil yüzeyi ve spec değişmez (GB-125).
## K-329 — Ayrı bağlama noktaları arasında atomik taşıma (21 Ekim 2026)

- K-329 (21.10.2026): zee-cekirdek talebi W5 (P1). Üretim unit'lerindeki
  `ProtectSystem=strict` + yol yol `ReadWritePaths=` her yolu ayrı bind mount
  ettiği için `.zee/yuklemeler` → `medya` rename'i aynı diskte bile EXDEV
  verdi; bir ürün önizlemesinde eski medyanın taşınması ve panel
  yüklemeleri başarısız oldu. Talepteki (a) seçildi (ADR-061 eki):
  `atomik_tasi` `ErrorKind::CrossesDevices`'ta hedef klasöründe geçici kopya,
  kaynak metadata'sı, fsync, aynı klasörde atomik adlandırma, klasör fsync ve
  en son kaynak silme yapar; kaynak silinemezse hedef geri çekilir. (b) ayrı
  hata türü ve açılış öz-sınaması reddedildi: geri düşüş doğruluğu sağlar,
  önkoşul yalnız performans konusudur; sınama yeni CLI yüzeyi açar ve keyfi
  hedefleri kapsayamaz. Regression kipi `native-dosya-exdev` gerçek `dil`
  sürecini `medya` → `/dev/shm` bağıyla koşar; düzeltme öncesi Linux'ta
  `taşıma reddedildi`, sonrası `taşındı`. Grammar, tanı kimliği, dil yüzeyi
  ve `dil::api::v1` değişmedi.
## K-330 — Proje başına oturum ömrü ve kayar yenileme (28 Ekim 2026)

- K-330 (28.10.2026): ürün G (zee ile yazılmış mini ERP) sahibinin talebi:
  30 dakikalık mutlak oturum kullanıcıyı iş ortasında girişe atıyor, oturum
  çıkışa kadar etkin kalmalı. Core freeze altında dogfood-change: yeni kalıp
  yerine proje politikası olarak `oturum_ömrü_saniye` (300 sn–30 gün; P015)
  ve `oturum_kayar` (P001 tür) eklendi. Kayar yalnız kimlikli kayıtta,
  istek başındaki kalıcı CAS turunda `min(şimdi+ömür, oluşturma+30 gün)`
  yazar, çerez Max-Age'ini aynı belirteçle yeniler; anonim oturum kaymaz,
  giriş/çıkış/iptal yenilemeyi düşürür (ADR-158, ADR-018 eki, GB-128).
  Restart ve çok worker paylaşımı K-137 kalıcı deposuyla zaten vardı; yeni
  gerçek iki-worker testi kayar kipte de kanıtlar. Ayrı mutlak tavan anahtarı
  ve `oturumu yenile` kalıbı reddedildi. Ürün adı ADR-087 gereği anonimdir.
- K-330 açığı (18.11.2026): hermetik `dil dene` adaptörü proje ayarını yok
  sayıyordu; ömrü 300 sn bildiren projede 301 sn sonra oturum hâlâ
  listeleniyordu. `dil dene <proje>` artık gerçek runtime'ın `OturumAyari`'sını
  her testin `ToplayanIo` örneğine verir; adaptör kayar yenileme çerezini de
  yazar. Grammar, tanı, CLI ve `dil::api::v1` değişmedi (ADR-158 eki).

## K-331 — ctutils RustSec yükseltmesi (28 Ekim 2026)

- RUSTSEC-2026-0385 değişmeyen master'da `cargo deny` advisories adımını
  kırdı (ADR-038'in öngördüğü hareketli advisory verisi): ctutils 0.4.2
  maske üretimini ve `u128` karşılaştırmalarını sabit zamanlı yapmıyordu.
  Paket RustCrypto `digest` 0.11 üzerinden argon2/blake2 (parola özeti),
  ed25519-dalek (imza), hmac (postgres-protocol SCRAM) ve md-5'e girer;
  zamanlama yan kanalı teorik, sömürüsü bilinmiyor.
- Karar: `cargo update -p ctutils` compiler ve fuzz kilitlerinde 0.4.6'ya
  yükseltir (semver uyumlu yama; `Cargo.toml` ve doğrudan bağımlılık
  değişmez). Reddedilen: `deny.toml` ignore (ignore kümesi boş kalır, K-141).
  Compiler kaynağı, grammar, tanı, dil yüzeyi ve spec değişmez (GB-127).
## K-332 — Reddedilen binary yüklemenin geçici dosyası (12 Kasım 2026)

- K-332 (12.11.2026): zee-cekirdek 1.18.0 ziyaretçiye açık `/basvuru-yukle`
  rotasını ekledi; uçtan uca sınamada CSRF'siz octet-stream isteği 403 aldı
  ama tam gövdeli `.parca` diskte kaldı. Kurulu `dil` (24490d6) ile gerçek
  worker'da beş yol da dosya bıraktı (CSRF yok, sahte oturum, 404, kısa gövde,
  taşımayan 200: `parça 5`). Gövde yorumlayıcıdaki rota/CSRF denetiminden
  önce diske aktığı için oturumsuz istemci diski doldurabiliyordu; önem
  yüksek, aynı dalgada kapandı (GB-129).
- Karar (ADR-061 eki): geçici dosya isteğe aittir. `AkanYukleme` düşerken
  kısmi dosyayı, `IstekYuklemesi` koruması istek tamamlanınca ya da geri
  alınınca tüketilmeyen dosyayı siler. Güvenli olmayan yöntemde CSRF başlığı
  ya da oturum çerezi yoksa adaptör gövdeyi okumadan 403 döner (yorumlayıcı
  zaten reddederdi; yok adres 404 yerine 403 alır). Rota tablosunu ve oturum
  deposunu gövdeden önce çözmek ve geçici yolu istekler arası tutmak
  reddedildi. spec/26'daki "kısmi dosya silinmek ZORUNDA DEĞİLDİR" maddesi
  iki ZORUNDA maddesiyle değişti. Grammar, tanı kimliği, dil yüzeyi ve
  `dil::api::v1` değişmedi.

- K-332 eki (18.11.2026): süreç istek ortasında ölünce Drop koşmadığından
  `.parca` ürün açılış süpürgesine kalıyordu; o süpürge yaş bakmadığı için
  başka worker'ın canlı yüklemesini silebiliyor, RFC-0038 birincilliğinde ise
  ölen ikincil işçinin yetimini hiç görmüyordu. Native adaptör açılışta ve en
  sık 5 dk'da bir yalnız `<64 hex>.parca` adlı, bağ olmayan, 15 dk'dan eski
  dosyaları siler; eşik canlı ömrün (10+30+10 sn) en az on katı, derleme
  zamanı assert'li; kilit yok (ADR-061 eki, GB-132).

## K-333 — Yüklenen dosyanın ilk baytlarını okuma (12 Kasım 2026)

- K-333 (12.11.2026): zee-cekirdek 1.18.0 (`e8beb39`) oturumsuz kariyer
  başvurusu CV'nin bildirilen türde olduğunu (PDF/OLE/ZIP sihirli bayt) kabul
  anında denetlemek istedi; spec/26 yalnız taşı/sil/listele/sha256 veriyordu,
  metin okuma ikili dosyada başarısızdı. Core freeze altında dogfood-change:
  tek contextual kalıp `ilk N baytını onaltılık okumayı dene` (yeni kalıp
  kelimesi `onaltılık`), Metin Sonucu, 1–64 bayt, `dosya-okuma`, sha256 ile
  aynı yol sınırı, normal dosya dışı ret, C013, IO izi. Reddedilen: içerik
  türü (MIME) döndüren ifade (tür tablosu dilin sözü olur, spec/26 içerik
  türü doğrulamasını kapsam dışı tutar), genel ikili okuma/Bayt türü, sabit
  uzunluk. K-174 syntax penceresi 11 Kasım'da sıfır değişiklikle dolmuştu;
  kalıp pencere sonrası eklendi, freeze özeti güncellendi (ADR-159,
  RFC-0036, GB-130). Ürün adı ADR-087 gereği anonimdir.

## K-334 — Açık depo kapısı HMAC ve iz temizliği (17 Kasım 2026)

- K-334 (17.11.2026): dış sızıntı taraması gerçek müşteri kaydı/sır bulmadı;
  ancak K-214 açık depo politikasının tuzsuz SHA-256 değerleri sözlükle
  müşteri/proje/altyapı adlarına çözülebiliyordu (GB-131, orta). Karar
  (ADR-087 eki): HMAC-SHA256 + depo dışı anahtar (CI sırrı) ve depo dışı düz
  liste; `key_id` yanlış anahtarla sessiz geçişi durdurur; anahtarsız koşu
  çıkış 3, yalnız fork PR'ında açıkça ATLANDI. Reddedilen: tuzlu ama açık
  tuzlu SHA-256 (tuz açıkta olduğundan sözlük yine çalışır), listeyi tamamen
  kaldırmak (kapı korumasız kalır), fork PR'ına anahtar vermek (sözlük
  kâhini). Güncel ağaçta iç koşucu/önizleme adları ve canlı envanter
  sayımları genelleştirildi; ayna referansları bilinçli yayın kararıdır.
  Tarihçe temizliği kullanıcı onaylı ikinci aşamadır.
- K-334 CI eki: GitHub `ubuntu-latest` 26.04'e geçti; `actions/setup-python`
  orada K-319'un exact 3.13.3 sürümünü sunmadığı için `dil` iş akışının Linux
  matrisi `ubuntu-24.04`'e sabitlendi (action pinleri değişmedi). Python
  sürümünü yükseltmek ast.dump özetlerini yenileyen ayrı bir iştir.
- K-334 aşama 2 (18.11.2026): kullanıcı onaylı tarihçe yeniden yazımı. Eski
  v1 politika dosyası bütün tarihçeden çıkarıldı; iç altyapı/envanter metinleri
  ve kurumsal/makine adresli yazar kimlikleri temizlendi; 577 commit'in 275'i
  yeni SHA aldı. Kayıt SHA'ları K-326 yöntemiyle yeni ataya bağlandı; ölçüm
  ve provenance makbuzları özgün SHA'yı korur, `k334/sha-esleme-v1.tsv` ile
  çözülür. Eski SHA adlı canlı ikililer yeniden derlenmez.
- K-334 son adım (18.11.2026): tarihçe temizliğinden sonra iç koşucunun
  bileşik adı HMAC politikasına eklendi (23 kural); tam tarihçe kapısı geçti.

## Site — noktalı belge adı (18 Kasım 2026)

- zeedili.com belge üreticisi `belgeAdi`, adında nokta olan belgeyi
  (`surum-v1.0.0-rc.1-kaniti`) noktalarla adlandırıyordu; site ve bağlantı
  denetimi yalnız `a-z0-9-` kabul ettiği için sayfa açılmıyor, üretici kırık
  bağlantıyla duruyordu. Nokta tireye çevrilir; birim testine vaka eklendi.
  Compiler kaynağı değişmedi.

## CI — actions/setup-python v7.1.0 pini (18 Kasım 2026)

- Dependabot PR'ı (merbay-erp/zee#9) yalnız `uses:` satırını değiştirdiği için
  `tedarik_kapisi_testi` (`github_actionlari_incelenmis_immutable_commitlere_sabitlidir`)
  üç platformda kırmızıydı: pin envanteri eski sürümü gösteriyordu. PR ayrıca
  K-334 tarihçe yeniden yazımından önceki bir tabana dayanır; push koşularındaki
  diğer kırmızılar (ubuntu-latest 26.04'te 3.13.3 yok, eksik açık depo
  politikası, RustSec) o eski tabana aittir ve güncel master'da yeşildir.
- Yükseltme güncel master'da elle yapıldı: `5fda3b9` (v7.0.0) → `6d4fd22`
  (v7.1.0 etiketinin commit'i, yayın 2026-10-22; `mirror` girdileri, hata
  mesajı ve bağımlılık güncellemeleri). `docs/github-actions-pinleri-v1.tsv`
  aynı committe güncellendi. Python sürümü 3.13.3 ve `ubuntu-24.04` Linux
  matrisi değişmez; derleyici, dil yüzeyi ve kullanıcıya görünen davranış
  değişmedi (`docs/surumler.md` etkilenmez).

## K-319 eki — `lifecycle_core.py` Linux zombi lider (18 Kasım 2026)

- `worker-supervisor.py` için düzeltilen kalıp ortak `lifecycle_core.py`
  `stop_owned` içinde de vardı: Linux'ta WNOWAIT ile tutulan çıkmış lider
  `killpg(pgid, 0)` için grubu canlı gösterir; her durdurma tam bütçeyi bekleyip
  SIGKILL gönderiyordu. Tutulan lider çıkmışsa `/proc` üzerinde zombi olmayan
  grup üyesi aranır (`/proc` okunamazsa eski muhafazakâr davranış). Lider reap
  edilene kadar PGID ayrılmış olduğundan Linux'ta reap öncesi grup yine SIGKILL
  ile süpürülür; tarama yarışında kaçan üye kalamaz. Darwin yolu değişmedi.
- Pinli kanıt zinciri: `sonlu-dispatcher-lineage-v1.json` bayt bayt korunur;
  ayrı `-v2.json` kaydı v1'in SHA-256'sına zincirlenir, değişmeyen sekiz tanımı
  v1 hash'leriyle, tek değişen (`stop_owned`) ve tek eklenen
  (`linux_group_live`) tanımı açıkça kaydeder. Canlı sabitler (7 betik/test +
  `modul-yoneticisi.py` hash'ine bağlı 2 dosya) yeni çekirdek SHA'sına taşındı;
  eski SHA'yı taşıyan tarihsel kanıt/kabul belgeleri exact commit'lerine bağlı
  kaldığından değiştirilmedi.
- Kanıt: `finite-timer-test.py` 37 → 39 test. Lider SIGTERM'de çıkınca
  durdurma 1,5 sn'den kısa sürmeli; SIGTERM'i yok sayan grup üyesi yine
  öldürülmeli. Linux konteynerinde eski çekirdek ilk testte 3,00 sn ile düştü,
  yeni çekirdek iki testi de geçti; macOS'ta 39/39.

## K-336/K-337 — Resmî çok işçi web profili ve açılış birincilliği (18 Kasım 2026)

- zee-cekirdek (`ca3870d`) W2: işçi sıralı, ölçek elle açılan ayrı portlu
  süreçlerden. W4: açılış uzlaştırması her süreçte; yeniden başlayan işçi
  yüklenmekte olan geçici dosyayı silebilir. Karar: süreç içi iş parçacığı
  (W2-a) reddedildi (yorumlayıcı `Rc`/`RefCell`, tek IO adaptörü ve istek
  transaction'ı süreç başına); resmî çok işçi profili (W2-b) seçildi:
  `--web-isci-sayisi N` yöneticisi tek loopback dinleyiciyi N işçiye devreder,
  SO_REUSEPORT (macOS dağıtmaz, Windows'ta yok) ve relay reddedildi. W4 için
  kilit (sıraya koyar, tekliği vermez) ve `açılışta bir kez`/`birincil süreç ise`
  grameri reddedildi; sıfır argümanlı `birincil süreç` + yöneticinin
  ikincilleri birincil hazır olunca başlatması seçildi, yeniden başlatılan
  işçi ikincildir. Windows açık sınır (çıkış 2). Core freeze altında
  dogfood-change; iki yeni kalıp kelimesi (`birincil`, `süreç`) freeze özetine
  işlendi (ADR-161, RFC-0038, GB-133). Ürün adı ADR-087 gereği anonimdir.

## K-335 — Herkese açık rota için önbellek başlığı (18 Kasım 2026)

- K-335 (18.11.2026): zee-cekirdek web talebi W3 (P1, exact `abaca3a`):
  sabit `no-store` yüzünden ürün oturumsuz site sayfalarını ön kapıda yol
  eşlemesiyle önbelleğe alıyordu; karar kaynaktan uzaktaydı ve yanılırsa
  oturum sızardı. Core freeze altında dogfood-change: mevcut `herkese açık`
  politikasının tek contextual biçimi `herkese açık önbelleklenebilir N
  saniye` (yeni kalıp kelimesi `önbelleklenebilir`, 1–86400), yeni tanılar
  T056 (GET/HEAD dışı) ve T057 (geçişli oturum/CSRF/çerez). Çalışma zamanı
  izni yalnız Set-Cookie'siz, oturuma dokunmamış 200 GET/HEAD yanıtında
  `public, max-age=0, s-maxage=N` yapar; kayar yenileme dahil her Set-Cookie
  `no-store` bırakır. Reddedilen: ayrı önsöz cümlesi (kimlikli rotayla
  birleşebilirdi), `proje.dil` yol listesi, genel başlık yazma, tarayıcı
  `max-age`, yalnız uyarı (ADR-160, RFC-0037, GB-134). Ürün adı ADR-087
  gereği anonimdir.

## K-339 — systemd credential gizli değer kaynağı (19 Kasım 2026)

- K-339 (19.11.2026): zee-cekirdek talebi D3 (exact `abaca3a`): ürün
  siteleri systemd altında koşuyor, Zee yalnız ortamdan okuduğu için sırlar
  unit dosyasında/`EnvironmentFile=`'da ve süreç ortamında duruyordu. Core
  freeze altında dogfood-change: mevcut gizli değer bağları
  `CREDENTIALS_DIRECTORY` ayarlıysa aynı adlı credential dosyasından okunur
  (ad = credential kimliği). Reddedilen: yeni `zee.ayar`/`proje.dil` eşleme
  alanı (yeni yüzey), ortam önceliği (sessiz kaynak seçimi), K-245
  launcher'ını genişletmek (değer yine env'e dönerdi), Windows'ta aynı yolu
  açmak (DACL sözleşmesi yok; fail-closed). ADR-105 eki, spec/23 §K-339,
  GB-135. Ürün adı ADR-087 gereği anonimdir.

## K-342 — Windows'ta atomik değiştirme sırasında okuyucu hatası (19 Kasım 2026)

- **Olay:** 19.11 Windows CI'da `okuyucu_yalniz_eski_ya_da_yeni_butunu_gorur`
  `ERROR_SHARING_VIOLATION (32)` ile düştü; aynı commit'in diğer koşusu geçti.
- **Teşhis (Windows CI, geçici dal):** 400 yazmada `ReplaceFileW` her
  değiştirmede okuyucuya 2 ve 32 hata penceresi açtı (boşta en uzun ~1,5 ms);
  POSIX rename sıfır hata verdi. K-182 bütçesi sayıya bağlı 25 × 2 ms
  (ölçülen ~62 ms) idi; yazar değiştirmenin ortasında kesilince aşıldı. Test
  değil ürün sözü bozuluyordu: zee programının `dosyasını okumayı dene`
  çağrısı da aynı yoldan hata alırdı.
- **Karar:** Kısa bütçe zamana bağlı 50 ms; sonrasında hedefin
  `.<ad>.zee-gecici-*` geçici/yedek izi durdukça yazma kilidinin 5 sn
  bütçesine kadar beklenir. Reddedilen: düz uzun bütçe (her olmayan-dosya
  okuması Windows'ta 5 sn gecikirdi), okuyucunun yazma kilidini alması (salt
  okunur klasörde kilit dosyası açılamaz, okuyucular yazarları bekletir),
  `ReplaceFileW` yerine POSIX rename (DACL/named stream taşıma sözü elle
  yeniden yazılmalı; core freeze altında büyük değişiklik).
- **Ek (aynı gün akşam):** #28 birleşikken #32'nin Windows CI'ı aynı testte
  32 aldı. Yük altındaki Windows teşhisi (geçici dal) düşüşü düzeltmeli
  master'da 300 koşuda 1 kez üretti; Defender gerçek zamanlı taraması kapalı,
  `C:\`/`D:\` dışlanmış, indeksleyici durmuş, dolayısıyla tutucu zee
  yazarıdır (pencere 119 ms'ye uzadı). Zaman+iz tahmini kırılgandı: iz iki
  değiştirmenin arasında görünmeyebilir. Karar: okuyucu yalnız geçici hata
  aldığında var olan kilit dosyasını salt okuma açıp paylaşımlı kilitler,
  süren değiştirmenin bitmesini ≤5 sn bekler, sonra 50 ms dener; iz tahmini
  kaldırıldı. Sabahki ret gerekçeleri bu biçimi kapsamaz: kilit dosyası
  yaratılmaz (yoksa klasörde zee yazarı hiç olmamıştır), okuyucu yazarları
  yalnız hata yolunda ve tek açma süresince bekletir. Kilidi tutan iş
  parçacığının kendi okuması (ekleme) kilidi beklemez.

## K-338 — Çok işçi yeniden başlatma sınırı (19 Kasım 2026)

- K-336 sonrası açık kalan kanıt (art arda çökme durdurması, 40 sn zorla
  sonlandırma, `/saglik` 503/HEAD/404) gerçek yöneticiyle sınandı. Sürekli
  çöken ikincil yuva 11 kez başladı; spec/12 "art arda 10 kez çıkan yuva grubu
  durdurur" der, günlük de "10 kez" yazıyordu. Karar: sözleşme spec'tir, sayaç
  `>=` ile 10. hızlı çıkışta durur ve günlük gerçek sayıyı yazar (ADR-161
  eki). 40 sn sınırı test için kısaltılmadı: donmuş işçi SIGSTOP ile
  üretildi, test gerçek süreyi bekler. Core freeze altında correctness;
  dil yüzeyi değişmedi.

## K-340 — Çok işçi grubunun `zee.ayar` alanları (19 Kasım 2026)

- zee-cekirdek (exact `abaca3a`) K-234 talebiyle üretim web ayarlarını
  sürümlü `zee.ayar`'a taşıyor; K-336 işçi sayısını ve sağlık portunu yalnız
  CLI'da bıraktığı için gruba geçen ürün ayarı yine `ExecStart`'a bölüyordu.
  Core freeze altında dogfood-change: ADR-097 `guvenlik` dalına
  `isci-sayisi`/`saglik-port` (mevcut bayraklara eşleme, CLI ezer, `proxy` +
  `worker-port` aynı config'te zorunlu). İşçi config'i yeniden okuyup yönetici
  olmasın diye işçi alanları işçide yok sayılır. Reddedilen: olağan `ayarlar`
  dalı (güvenlik etkili alan sessizce atlanırdı), `proje.dil` alanı (dil
  yüzeyi). ADR-161 eki; ürün adı ADR-087 gereği anonimdir.


## K-341 — Ayrı portlu süreçlerde birincillik (19 Kasım 2026)

- K-337 birincilliği yalnız resmî grubun rol kaydına bağlamıştı; Windows'ta ve
  elle kurulan ayrı `--web-worker-port` süreçlerinde her süreç kendini
  birincil görüyor, yeniden açılan süreç açılış uzlaştırmasını çalışan
  süreçlerin ortasında tekrar koşuyordu (GB-136). Correctness düzeltmesi:
  dosya sınırı kökünde açılış (sıra) ve canlılık (paylaşımlı) çekirdek
  kilitleri; grammar/API değişmedi, mevcut ifadenin değeri doğru hesaplanır.
  K-337'nin reddettiği yalnız-açılış kilidi değildir: belirleyici olan canlılık
  kilididir, yeniden başlayan süreç yaşayan katılımcıyı görüp ikincil kalır.
  ADR-161 eki.


## K-346 — Eşzamanlı ekleme ve eylem geri alması (19 Kasım 2026)

- Çok işçi profili (K-336) sonrası "iki süreç aynı dosyaya eklerse satır
  kaybolur" iddiası ölçüldü: düz `ekle` kayıpsız (K-084 kilidi altında
  oku-değiştir-yaz, 4 × 1000 → 4000). Gerçek kayıp eylem geri almasındaydı:
  yedek ve "beklenen" içerik kilit dışında okunuyordu, araya giren sürecin
  satırı geri almada siliniyordu (1000'de 48). Correctness düzeltmesi:
  önceki/yayımlanan içerik yazımla aynı kilit penceresinden; iki dokunuş
  arası yabancı değişim C021. Grammar, tanı kimliği, CLI ve dil::api::v1
  değişmedi. `O_APPEND` reddedildi: spec/08 bütün-içerik okuma sözünü ve
  Windows metadata/K-342 penceresini bozar, eylem kaybını çözmez. Kalan
  benzer yollar K-347 (taşıma yedeği, `proje.dil` CAS'sız yazımı). ADR-075 eki.
## K-345 — Sağlık bağlantısının işçiye mirası (19 Kasım 2026)

- macOS'ta std accept CLOEXEC'i ayrı adımda koyduğu için yöneticinin sağlık
  bağlantısı eşzamanlı başlatılan işçiye geçiyordu (GB-138). Önerilen
  `POSIX_SPAWN_CLOEXEC_DEFAULT` spawn'ı std `Child` defterini platforma özgü
  güvensiz kodla değiştirmeyi gerektirdiği için reddedildi; fd tarama tek
  eşzamanlı üreticiyi gösterdi, kabul ile spawn kilitle sıraya kondu ve
  yanıt sonrası shutdown eklendi. ADR-161 eki.



## K-348 — Windows'ta yarım kalmış atomik değiştirme (19 Kasım 2026)

- K-346 regresyonu Windows'ta aralıklı `ortak.txt` yok ile düştü. Teşhis dalı
  (silindi) yazarı değiştirme döngüsünde öldürdü: Windows 16/400 hedef yok,
  Linux 0/400; her vakada eski bütün `.zee-yedek`te, yeni içerik geçicide.
  Correctness/veri kaybı düzeltmesi: kilit alımında yedekten geri yükleme
  (eski içerik; yazar başarı bildirmedi, metadata özgün nesneyle döner),
  kilitsiz okuyucu yedeği okur, silme bayat yedekleri temizler. ReplaceFileW
  korunur (ADR-032 metadata sözü); MoveFileExW reddedildi. Grammar, tanı,
  CLI, dil::api::v1 değişmedi. ADR-032 eki.

## K-343 — systemd soketiyle kesintisiz yeniden başlatma (19 Kasım 2026)

- zee-cekirdek B6 (exact `abaca3a`) yük altındaki yeniden başlatmada bağlantı
  reddi olmamasını istiyor. Core freeze altında dogfood-change: grup
  yöneticisine açık opt-in systemd soket etkinleştirmesi (bayrak + zee.ayar).
  Otomatik LISTEN_FDS algılama, bind'e geri dönüş ve SO_REUSEPORT reddedildi;
  re-exec devri açık. Merkez onayıyla belgeye kopyalanabilir birim
  şablonları ve CI'da gerçek systemd ölçümü eklendi. ADR-161 eki.

## K-351 — Kalıcı yazımda adım bağlamı ve silinemeyen yedek (19 Kasım 2026)

- Windows CI'da `iki_yazar_satir_kaybetmez` paylaşımlı disk durmasında bir kez
  düştü (a `TimedOut`, b `NotFound (os 2)`); A/B 600 tur yeniden üretmedi,
  K-348 dışlandı. NotFound'un hangi çağrıdan geldiği hata adım taşımadığı için
  bilinemedi. Düzeltme: her kalıcı yazım adımı hatayı adla sarar (`ErrorKind`
  korunur); başarılı `ReplaceFileW` sonrası yedek silinemezse yazım başarılıdır,
  artık yedek sonraki kilit alımında silinir (geri konmaz). ReplaceFileW 2/3'te
  yedek koşulsuz silinip MoveFileExW(REPLACE_EXISTING) ilk yerleştirmesine
  geçiliyordu (eski bütün kaybı / metadata merge'siz ezme; CI NotFound'unun
  olası kaynağı): yedek varsa geri kurulur, ilk yerleştirme yalnız hedef ve
  yedek yokken, ezmeden. Test derlemesinde
  adım noktalarına iş parçacığı başı hata/gecikme enjeksiyonu; disk durması
  deterministik yeniden üretildi. Süreç içi artık bayrağı ve üretimde enjeksiyon
  reddedildi. Grammar, tanı kodu, CLI, dil::api::v1 değişmedi. ADR-032 eki.

## K-353 — Çok işçi yeniden başlatmasında web deposu 503'ü (21 Kasım 2026)

- K-343 systemd ölçümü (Actions 44682814581) 1117 istekte bir 503 ve aynı
  yeniden başlatmada 1396 ms'lik istek gördü. Ölçüm yapay değildi: ortak
  `.zee/web-durumu-v1.json` deposu durumu kilit dışında okuyup kilit altında
  CAS ile yayımlıyor, 128 ardışık çakışmada isteği 503 ile reddediyordu
  (`… 128 kez değişti`). Yavaş süreç (yeni açılan işçi, büyümüş depo) hızlı
  yazarlara her turda yenilebiliyordu; macOS'ta 8 işçi/32 istemci sabit yükte
  yeniden başlatmasız da üretildi. Karar: oku-değiştir-yaz tek kilit
  penceresinde (`kalici_dosya::kilit_altinda_guncelle`), ilerleme ADR-075
  kilit kuyruğundan, tek sınır 5 sn kilit beklemesi. Daha büyük deneme sayısı
  ya da geri çekilme (backoff) reddedildi: açlık olasılığını düşürür, kaldırmaz.
  Oran deposunun belleğe alınması reddedildi (spec/12 grup geneli sayaç).
  Grammar, tanı kodu, CLI, dil::api::v1 değişmedi. ADR-034 revizyonu, GB-142.

## K-354 — RFC-0039 taslağı: Zee ağ sunucusu yetkinliği (21 Kasım 2026)

- ZeeOS e-posta sunucusunu bütünüyle Zee ile yazmak istiyor; ürün sahibi
  ayrı Rust/Go servis motorunu reddetti ("herşey zee ile olacak"). Çatı RFC
  sorunu ve bugünkü eksikleri (2b23547 kaynağıyla) yazar, işi yedi katmana
  böler, ZeeOS'un uygulayacağı `sd_listen_fds` uyumlu adlı çoklu FD devri
  sözleşmesini ve kabul ölçütlerini (Zee'de en küçük SMTP alıcısı + swaks /
  openssl s_client, smuggling ve STARTTLS enjeksiyonu vektörleri, `250`
  sonrası SIGKILL, IDLE benzeri uzun oturum yükü) önden bağlar.
- Kararlar: motor Zee'de, kripto/TLS/DNS tel biçimi doğrulanmış crate'lerde;
  host'ta protokol motoru intrinsic'i, genel FFI, görev başına iş parçacığı,
  async/await yüzeyi, uygulama içi ayrıcalıklı bind ve önce `Baytlar` türü
  reddedildi. Bayt verisi önce tutamak (dosya + özet) yoluyla.
- Core freeze altında uygulama, spec, test ve dil yüzeyi değişikliği yok;
  her katman kayıtlı dogfood ürünü ve gerçek Zee reproducer'ıyla ayrı alt
  RFC olarak açılır. K-354 açık kalır.

## K-355 — Ürün H (e-posta sunucusu) dogfood kaydı ve sürtünme karşılaştırması (21 Kasım 2026)

- RFC-0039 freeze kapısının 1. ve 2. adımı: bütünüyle Zee ile yazılacak
  e-posta sunucusu `urun-h` olarak etkin dogfood ürünüdür; exact harici
  köken `91fcfc76a81f08b7551bf0e78c35c972d376e695`, depo içi kanıt kökü
  `dogfood/urun-h`. Ürün Zee kodu saf SMTP durum makinesi; `dil dene` 19/19
  (dil `357a93c`). Üç ürün reproducer'ı ve ürünün ASCII katlama çözümü
  korpusa girdi; ürün kaynağı, adlar ve adresler taşınmadı (ADR-087).
- **Yeni sürtünme (K-355/F001, F003, F009, F010):** F001 yerleşik büyük/küçük
  harf Türkçe yerel ayarlı (`mail` → `MAİL`), ASCII katlama yüzeyi yok —
  `agac.rs` ve `ayristirici/ifade.rs` bunu bilinçli Türkçe kural olarak
  tanımlar, hata değil eksik özelliktir (RFC-0039 katman D adayı, tek ürün);
  F003 kısa adda iyelik (`s nin`) S015 — `zee-tr-2` ad seçimi adayı; F009
  ağ dinleyicisi yok (S036) — RFC-0039 katman A; F010 `"" diye sor` boş
  istem satırı basar — CLI `sor` istemi her zaman satır olarak yazar,
  spec boş istemi tanımlamaz; hata değil, istemsiz satır okuma eksikliği
  (ağ yüzeyinde katman A satır okuyucusu karşılar).
- **Tekrarlar (K-164 kimliğiyle):** F002 sıra ile öğe erişimi = K-164/F010
  (üçüncü ürün; K-180'e kanıt eklendi); F004 `\r` kaçışı yok = K-164/F011
  sınıfı (K-164, K-179, ürün H); F005 `içermeli` listede T022 = K-164/F004;
  F006 parametre kökü (`önekini`→`önekin`) = K-164/F006/F007 ailesi
  (`zee-tr-2` adayına kanıt); F007 `her X için` kaynağı `Xler` = K-164/F015
  ve K-179/F001 örtük çoğul sınıfı; F008 boş liste argümanı T017 =
  K-164/F005 sınıfı (boş sözlük).
- **Karar:** compiler değişikliği yok; korpusta gerçek compiler hatası
  bulunmadı. İki ya da daha çok üründe tekrar eden ve henüz backlog maddesi
  olmayan sınıflar tasarım maddesi oldu: K-356 metin kaçış kümesi, K-357
  listede `içermeli`, K-358 boş koleksiyon değerinin türü, K-359 örtük çoğul
  döngü kaynağı. Hepsi freeze altında açılmaz; syntax freeze sonrası RFC
  adayıdır. K-355 kapandı; K-354 açık kalır.

## K-360 — Grup işçisinde kabul ile SIGTERM arasındaki bağlantı (21 Kasım 2026)

- K-353 kaydının açık bıraktığı son sıfır kayıp boşluğu. İşçinin kabul
  sonrası kapanış denetimi yalnız native profili paylaşılan dinleyici
  sayıyordu; grup işçisi kabul ile denetim arasına SIGTERM düşerse kabul
  edilmiş akışı yanıtsız kapatıyor, ortak dinleyici açık kaldığından istek
  kayboluyordu. Linux strace ile görüldü: süreç-yönlü SIGTERM `join`
  bekleyen ana iş parçacığına düşer, `poll` bölünmez; bağlantı `poll`'u
  uyandırır, `accept4` başarılı, denetim bayrağı görür, akış kapanır.
  Karar: devralınan her dinleyici paylaşılan sayılır, kabul edilen istek
  yanıtlanır. Kabul edilen akışı yöneticiye geri devretmek (yeni fd
  protokolü) ve kabul çevresinde SIGTERM maskelemek (pencereyi taşır,
  kaldırmaz) reddedildi. Üretim koduna ortamla açılan enjeksiyon kancası
  eklenmedi; süreç düzeyi regression pencereyi ptrace ile belirlenimli
  kurar. Grammar, tanı kodu, CLI, dil::api::v1 değişmedi. ADR-161 eki,
  GB-143.
## K-347 — Taşıma yedeği ve `proje.dil` karşılaştırması (21 Kasım 2026)

- K-346 taramasında açık kalan iki kilit-dışı okuma kapandı. Eylem içindeki
  `atomik_tasi` kaynak içeriğini ve yedeğini kilit dışında okuyordu; eylem
  kaynağa ekleyip taşırken araya giren yazarın satırı geri almada siliniyordu
  (1000'de 4–160). `dil ekle/çıkar` `proje.dil`i karşılaştırmasız yazıyordu
  (24 eşzamanlı başarılı komuttan 20'sinin bağımlılığı ezildi). Karar:
  taşıma iki klasör kilidini kanonik yol sırasıyla tutar, içeriği aynı
  pencerede yakalar; geri alma çatışmayı mutasyondan önce denetler, geri
  koymaları silmelerden önce yapar. Bildirim+kilit tek kilit penceresinde
  karşılaştırmalı yayımlanır (`karsilastirip_cift_yaz`); kaybeden komut exit
  2 ile yeniden çalıştırılır. Komutu kilit altında yeniden çözmek reddedildi
  (registry zinciri kilidi saniyelerce tutardı). Grammar, tanı kimliği, CLI
  sözdizimi, dil::api::v1 değişmedi. ADR-075 eki, spec/07, spec/11, GB-144.

## K-361 — Registry kalıcı durumunun kilit içi uzlaştırması (21 Kasım 2026)

- K-353 kaydının açık bıraktığı son iyimser CAS. Registry istemcisi
  `durum-v1.json`'u kilit dışında okuyup zinciri ağdan doğruladıktan sonra
  kilit altında tek CAS ile yayımlıyordu; aynı başlangıcı okuyan ikinci
  çevrimiçi çözüm aynı zinciri getirse bile P016 ile düşüyordu. Karar: okuma
  kilit dışında kalır (ağ süresi 5 sn kilit sınırını aşar), yayın
  `kilit_altinda_guncelle` içinde rol rol sürüm+özet uzlaştırmasıdır: aynı
  zincir dokunulmadan, ileri zincir yazılarak kabul edilir; daha yeni durum
  ezilmez ve geride kalan sonuç o durumla çevrimdışı yeniden doğrulanır;
  aynı sürümde farklı özet/karışık sıra P013. Bütün güncellemeyi kilit
  altında koşmak, CAS kaybında yeniden denemek ve geride kalan sonucu eski
  zincirle döndürmek (freeze) reddedildi. Yeni tanı kodu, grammar, CLI ya da
  dil::api::v1 değişikliği yok. ADR-075 eki, spec/19, GB-145.

## K-363 — P33 paket/cache yayın ve Unicode kimlik kanıtı (21 Kasım 2026)

- GB-109'un kalan iki alanı. Paket kurulumu ve registry cache yayını
  davranış değişmeden test kanıtı aldı (eşzamanlı yayın, yarım geçici, yarım
  yayın, durum öncesi çökme, kesin süre sınırı, eskime). Unicode alanında altı
  açık bulundu. Karar: paket adı ve LSP yeni adı lexer'ın tek `harf_gecerli`
  kümesine bağlanır (ayrı ikinci alfabe yazmak reddedildi; drift riski);
  `.zep` yol/klasör öneki büyük/küçük harf katlamasıyla çakışırsa üretici ve
  tüketici reddeder (kurulumda dosya sistemine bırakmak reddedildi: platforma
  bağlı sonuç); bidi kümesine ALM eklenir ve aynı görünmez biçim kümesi
  registry kimliği/adı ile kabul gerekçesinde de geçerlidir; birim adı diskteki
  adla NFC-birebir eşleşir, NFD ad proje kaynak listesinden bağlanır (NFD'yi
  reddetmek reddedildi: Linux/macOS aynı kimliğe farklı karar verirdi). Dosya
  yetkinliği kontrol-açma alanına dokunulmadı. Yeni tanı kodu, grammar, CLI ya
  da dil::api::v1 değişikliği yok. spec/07, spec/18, spec/19, ADR-028 eki,
  GB-146.

## K-364 — RFC-0040 taslağı: web adaptöründe CalDAV/CardDAV (21 Kasım 2026)

- Ürün sahibi kararı: masaüstü/telefonda özel istemci yok; posta IMAP/SMTP
  (RFC-0039), takvim CalDAV, kişiler CardDAV ile standart istemcilere
  (Linux/macOS/Windows, Android/iOS) açılır. `urun-h`nin web tarafı takvim/
  kişi/görev verisini Zee + PostgreSQL ile tutuyor; engel web adaptörünün
  dar HTTP sözleşmesi.
- Ürün oturumunun spec/11–12'den çıkardığı altı eksik kaynakla doğrulandı
  (dördü tam yok, ikisi kısmi: 207 literali yazılabilir ama tür `text/html`
  olur; well-known GET/303 yazılabilir ama PROPFIND 405). Ek bulgu: yol
  parametresi yok, önekli rota + elle bölme. Sonradan gelen ZM-F020 (özet
  üretimi giriş kovasını tüketir, aşımda C028 → 500; spec boşluğu, ayrı fix
  adayı) ve ZM-F004 (CRLF; çalışma zamanı LF→CRLF önerildi, `\r` kaçışı
  K-356'da ayrı kalır) da doğrulandı.
- Kararlar: protokol mantığı Zee'de; yöntem, okunabilir başlık, içerik türü
  ve yanıt başlığı kapalı kayıt (keyfi header builder yok); XML DOCTYPE'sız
  ve tavanlı; DAV'da hesap parolası kabul edilmez, cihaz başına uygulama
  parolası HMAC ile hızlı doğrulanır, Argon2 kapısı değişmez; CSRF/Origin
  muafiyeti yalnız açık politika cümlesiyle, yabancı `Origin` yine 403 ve
  POST ile birleşmez. Ayrı DAV sunucusu, vekilde Basic→çerez çevirisi,
  Digest ve genel başlık API'si reddedildi.
- Core freeze altında kod, spec, test, tanı ve dil yüzeyi değişikliği yok;
  depo içi DAV reproducer'ı katman açılmadan önce ürünün işi. K-364 açık kalır.

## K-365 — Parola özeti giriş kovası aşımı 429 (21 Kasım 2026)

- ZM-F020 (`urun-h`): uygulama parolası oluşturma/parola değiştirme aynı
  giriş kovasını tüketir; 6. özet üretimi 300 sn içinde C028 → 500 dönüyordu,
  doğrulama 429. Karar: üretim aşımı doğrulamayla aynı 429 (depo hatası 503)
  sabit yanıtına eşlenir; kullanıcı tanısı değil, iç nöbetçi `Ç002` ile istek
  döngüsünde yanıta çevrilir. Reddedilen seçenekler: ayrı kova ve `Sonuç`
  biçimi (grammar/API genişlemesi, core freeze; K-364 taslağına bırakıldı);
  `GirdiCikti`ye bekleyen yanıt sorgusu eklemek (bütün sarmalayıcılara
  dokunur, unutulan delege 500'e döner); C028'i hata metniyle 429'a çevirmek
  (kullanıcı tanısı aynı kodla iki anlam taşırdı). Bucket paylaşımı bilinçli
  kalır (spec/12 §5). Yeni grammar, CLI ya da dil::api::v1 yok; Ç002 iç
  nöbetçi kaydı. spec/12, hata kataloğu, regression
  `security/parola-ozeti-oran-asimi`.

## K-366 — `.zep` Windows aygıt adları ve yayıncı paket adı (21 Kasım 2026)

- K-363 takibi. Karar: Windows ayrılmış aygıt adları ve sonu nokta/boşlukla
  biten bileşenler `.zep` yol profilinde her platformda yasaktır; üretici ve
  tüketici aynı `guvenli_arsiv_yolu` tanısını verir (yalnız Windows
  kurulumunda reddetmek reddedildi: aynı imzalı paket platforma göre farklı
  sonuç verirdi). Eşleşme bilinçli geniştir (`COM0`/`LPT0`/`CONIN$` dahil,
  yanlış pozitif tercih). `dil paketle` ve imzalı yayın doğrulaması ana proje
  adını tüketicinin tek P007 metniyle denetler (ayrı ikinci kural yazmak
  reddedildi). Yeni tanı kodu, grammar, CLI ya da dil::api::v1 değişikliği
  yok. spec/07, spec/18, ADR-028 eki 8, RFC-0020 §3, GB-147.

## K-367 — Şapkalı ünlüler: zee-tr-1'de düzeltilmez, zee-tr-2 adayı (21 Kasım 2026)

- K-363 sırasında gözlendi: `Kâr` kökü için kanonik belirtme `Kâri` üretiliyor.
  Kök neden: morfoloji ünlü işlevleri `â/î/û`'yu ünlü saymıyor; üretimde uyum
  ve yumuşama, çözücüde ünlü-türemesi adayları sapıyor.
- Etki geçici yamayla ölçüldü: uyumluluk kaydı değişir, 53.248 üretimin
  10.306'sı ve 2.865 çözüm kümesi farklılaşır; yerel 120 projede `dil denetle`
  farkı yok. Pratik etkinin sıfır olması kuralı gevşetmez; spec/13 ve
  RFC-0018 sözleşmesi kayda bağlıdır.
- Karar: `zee-tr-1`e dokunulmaz; spec/13'e AÇIK bilinen sınır maddesi,
  K-367 backlog'a `zee-tr-2` adayı olarak girer. Naif "â→a" düzeltmesi
  reddedildi (`hâli`yi `hâlı`ya bozar); doğru kural k/g/l inceltmesini ayrıca
  modeller. Kod, test, tanı, fixture ve dil yüzeyi değişikliği yok.

## K-368 — TOTP doğrulaması giriş kovası aşımı 429 (21 Kasım 2026)

- ZM-F021 (`urun-h`): TOTP doğrulaması giriş kovası (`totp`, 300 sn/5)
  aşımında yanıt yazmadan `yanlış` dönüyor, doğru kod "hatalı" sayılıyordu.
  Karar: K-365 ile tutarlı olarak aşım kod denetlenmeden parola
  doğrulamasıyla aynı 429/503 ilk yanıtıdır; spec/12 tablosuna TOTP satırı.
  Reddedilen: `totp_dogrula`yı `Result` yapmak ya da aşımda rotayı kesmek
  (GirdiCikti bool sözleşmesi, IO izi `totp_dogrula` olay şeması ve kayıt/
  oynatma determinizmi değişir; core freeze). Rotanın aşımda `yanlış` görmesi
  spec/12 §5 AÇIK maddesidir. Yeni grammar, tanı, CLI ya da dil::api::v1 yok.
  Regression `security/totp-oran-asimi`.

## K-370 — Web oran/kaynak reddi 500 denetimi (23 Kasım 2026)

- K-365/K-368 ailesi sistematik denetlendi: bütün `RateLimitTuru` çağrı
  yerleri aşımda 429, depo hatasında 503 dönüyor. Web isteğinde yakalanamayan
  C-tanılarından yalnız rota içi oturum deposu reddi (C022, kapasite/IO/kilit)
  yanlış sınıflıydı: kaynak durumu 500 dönüyordu, commit yolunda aynı durum
  503'tü. Karar: K-365 modeliyle iç nöbetçi `Ç003`, istek döngüsünde commit
  yoluyla aynı sabit 503 gövdesi; web dışında C022 kalır.
- Reddedilen: `istek_hatasi_yaniti`nda C022'yi topluca 503 yapmak (geçersiz
  çerez adı/yönlendirme gibi program hataları 500 kalmalı); `GirdiCikti`
  oturum işlemlerini yapılandırılmış hata tipine çevirmek (bütün delegeler ve
  IO izi şeması değişir). Eski GET'in yakalanamaz C018'i spec/11 §5 gereği
  500 kalır; C025/C029 zaten yakalanabilir `Sonuç`tur. Denetim tablosu `docs/k370-web-oran-500-denetimi.md`.


## K-373 — RFC-0041 taslağı: ikili dosya yanıtı, multipart yükleme, SMTP ek türü kaydı (23 Kasım 2026)

- `urun-h` (ZeeMail, ZM-F022) web arayüzünde ek indirme, tarayıcıdan JS'siz
  ek yükleme ve docx/xlsx/pptx/zip/txt/csv/ics eki gönderme istiyor.
- Üç eksik e63a439 kaynağıyla doğrulandı: (1) yok — `WebYanitTaslagi` yalnız
  `Metin` gövdeli, tür ilk karakterden, `Content-Disposition` yok,
  `nosniff` zaten var; (2) yok — multipart ayrıştırıcı yok, CSRF yalnız
  `X-Zee-CSRF`, multipart gövde 64 KiB form çözümüne düşer; (3) var (yasak) —
  `EkTuru` dört değerli, tür uzantıdan, genişletme alanı yok.
- Kararlar (taslak): yanıt türü/başlık kaydı RFC-0040 katman C ile tek tablo,
  "metin" ve "dosya" sınıfı; dosya sınıfında HTML/SVG/betik türü yok,
  `inline` yalnız PDF + dört görsel; ad kodlaması SMTP `yuzde_kodla` ile
  ortak. Multipart tek dosya + ≤ 8 parça, spec/26 yükleyicisine akar, `_csrf`
  dosya parçasından önce ZORUNLU ve doğrulanmadan bayt diske akmaz. SMTP
  varsayılanı değişmez; proje alanı yalnız kapalı aday tablodan seçer,
  makro/yürütülebilir türler bildirimle de açılamaz; antivirüs ürün/operatör
  sınırı. Base64 `Metin` yanıt, vekil `X-Sendfile` ilk model olarak, statik
  dizin, önce-yaz-sonra-CSRF ve serbest MIME listesi reddedildi.
- Core freeze altında kod, spec, test, tanı ve dil yüzeyi değişikliği yok;
  depo içi reproducer katman açılmadan önce ürünün işi. K-373 açık kalır.

## K-371 — Dış etki hata eşlemesi; düz SMTP dış son tarihi (23 Kasım 2026)

- SMTP, HTTP istemcisi ve PostgreSQL dış hataları tablolandı
  (`docs/k371-dis-etki-hata-eslemesi.md`): yeni yüzeyler yakalanabilir
  `Sonuç`; yakalanamaz dış hata yalnız eski GET C018 (500, spec/11 §5),
  transaction sınırı C021/C027 (503) ve son tarih Ç001 (504). Yanlış HTTP kodu
  yok.
- Hata: düz metin SMTP dış `içinde`/web son tarihini gözetmiyordu (sabit
  20 sn, dönüşte denetim yok); ekli yol gözetiyordu. Karar: ekli yolla aynı
  bütçe — `GirdiCikti::eposta_gonder` `zaman_asimi_ms` alır, iz alanı
  değişmez, dönüşte `son_tarihi_denetle`. Regression `security/smtp-son-tarih`.
- Reddedilen: PostgreSQL'e aynı dalgada `statement_timeout` eklemek (iptal
  açık transaction'ı abort eder, COMMIT/C027 ve otomatik tekrar yasağıyla
  ilişkisi tasarım ister; minimal düzeltme değil) → spec/25 AÇIK + RFC-0042
  taslağı. Eski GET C018'i 503 yapmak (spec/11 §5 kararı). Düz SMTP'ye
  K-130 bağlantı izni eklemek (ölçülen hata yok; eski yol değişmez kaydı).
- spec/25 C026 cümlesi gerçek davranışa göre düzeltildi (uygulama yolu C025).
## K-372 — Mutlak yanıt yazım bütçesi (23 Kasım 2026)

- K-369 test incelemesinin bıraktığı açık sınır ölçüldü: okuma tarafı
  bağlantı kabulünden mutlak 10 sn taşırken yazım tarafı yalnız syscall
  başına 10 sn socket zaman aşımı taşıyordu; kısmi ilerleme süreyi
  yeniliyordu, Darwin'de tek `send` ilerledikçe 28 sn sürdü. Tek işçide
  2 MiB yanıtı okumayan 3 istemci işçiyi 75 sn, ~32 KiB/s okuyan istemci
  41,5 sn tuttu; bekleyen istekler 503 değil backlog gecikmesi gördü.
  Spec/12 ve ADR-017 mutlak yazım bütçesini ne istiyor ne yasaklıyordu,
  ADR-113 "write10s hard wall-clock değil" diye açık bırakmıştı. Karar:
  nonblocking yazım, mutlak `10 sn + bayt/128 KiB/s`, ayrıca 10 sn
  ilerlemesizlik kesmesi; aşımda bağlantı kapanır, mevcut yazım hatası
  metriği sayar (GB-150).
- Reddedilen: socket zaman aşımını kalan süreye kırpmak (Darwin'de tek çağrı
  süresini aşıyor); sabit 10 sn mutlak bütçe (büyük yanıtı dürüst ama yavaş
  istemciye tamponsuz proxy üzerinden kesiyor); yeni metrik alanı (K-257
  şeması değişir; yazım hatası sayacı yeterli). İlk sürümdeki 1–10 ms uyku
  döngüsü CI'da kaba zamanlayıcıda yavaşladığı için Unix'te `poll(POLLOUT)`'a
  geçildi (Windows ≤2 ms uyku).

## K-374 — Erken red yanıtı ve sınırlı boşaltma (23 Kasım 2026)

- RFC-0041 incelemesinin bulduğu hata yeniden üretildi: 64 KiB üstü gövdeye
  413 (ve 40 KiB başlığa 431) yazılıyor, okunmamış istek baytı alım
  tamponunda dururken bağlantı kapanıyor, çekirdek RST gönderiyor; istemci
  `ConnectionReset`/curl `000` görüyor. Tek ve çok işçide, ham ve multipart
  gövdede aynı; yalnız `Expect: 100-continue` kurtarıyordu. Karar: ham red
  yanıtından sonra `shutdown(Write)`, ardından en çok 2 sn ve 16 MiB okuyup
  atma, sonra kapatma (spec/11 §5 ZORUNLU, ADR-017 eki, GB-151).
- Reddedilen: `SO_LINGER` (RST'yi önlemez, yalnız kapanışı bekletir);
  istek okuma son tarihinin kalanını bütçe yapmak (408 yolunda sıfır, 413
  yolunda ~10 sn: damlatıcıya fazla süre); 128 KiB/s ile orantılı bütçe
  (16 MiB için 128 sn, red yolunda gereksiz uzun); her bağlantıda boşaltma
  (kabul edilen isteklerde artık yok, normal yola maliyet eklemez).

## K-375 — PostgreSQL sorgu son tarihi; RFC-0042 kabul (23 Kasım 2026)

- K-371 ölçümü yeniden üretildi: `1 saniye içinde` + `pg_sleep(4)` 4,00 sn,
  web `pg_sleep(33)` 504'ü 33,0 sn'de. Karar RFC-0042 seçenek 1, en küçük
  hâl: kalan süre adaptöre `zaman_asimi_ms` olarak gider, adaptör ifade başına
  transaction-local `SET LOCAL statement_timeout`/`lock_timeout` kullanır
  (transaction dışında tek okumalık `BEGIN … COMMIT`). Sonrası 1,00 sn ve
  30,0 sn; eylem içi iptalde satır yazılmaz, havuz temiz (GB-149 kapalı).
- Açık soruların yanıtı: iptal C025 değil Ç001 (yalnız kendi bitişimiz
  geçtiyse; `NOWAIT` 55P03 C025 kalır); eylem içinde sorgu savepoint'i
  iptali ifadeye sınırlar, eylem geri alması olağan yoldan yürür, C021 ile
  yeni öncelik kuralı gerekmez; COMMIT bütçeyle iptal edilmez çünkü senkron
  replikasyon beklemesinde iptal yerel commit'i belirsiz bırakır (C027
  korunur); iptal sonrası transaction dışı okuma tekrar edilmez; IO izi
  bütçeyi kaydetmez.
- Reddedilen: istemci tarafı `CancelRequest` (seçenek 2; sonuçla yarış ve C027
  ile karışma, sürücü değişikliği); oturum düzeyinde `SET` + `RESET` (hata
  yolunda havuza sızma riski); yalnız belge (seçenek 3; 17 canlı işçinin
  çoğu PostgreSQL'li, işçi tutma sorunu ürün rolüne bırakılmaz).

## K-376 — Adlı dinleyici devri ve hizmet bildirimi (23 Kasım 2026)

- Ürün H'nin işletim sistemi tarafındaki Faz 2 kararı gerçek Zee çalışma
  zamanını `Type=notify`, ayrıcalıksız ve adlı soketlerle kabul ölçütü yaptı.
  RFC-0039 Katman A iki adıma bölündü: A1 devir + bildirim (uygulandı), A2
  bağlantı yüzeyi (taslak). Freeze sınıfı `dogfood-change` (urun-h).
- Karar: bildirim `proje.dil` `dinleyiciler "<ad> <adres>:<kapı>"`; çift
  yığın aile sonekli iki ad (RFC-0039 açık sorusu kapandı). Eşleme yalnız
  adla; systemd 255 ölçümünde de fd sırası bildirim dışıydı (`web_v6` fd 3).
- Reddedilen: konumla eşleme (geçerli devri reddeder ya da yanlış bağlar);
  tek `[::]` çift yığın soketi (ad fd başına, V6ONLY şart); CLI bayrağı ile
  bildirim (uygulamanın sözleşmesi proje dosyasında durmalı); `ağ-sunucusu`
  anlamını genişletmek (RFC-0039 G: anlamı değişmez); A1'de yetkinlik
  (Zee etkisi yok, A2 ile gelir); web dışı programda kaynak başında
  `READY=1` (açılış işi bitmeden hazır demek olur).
- Bulgu: `SystemCallFilter=~@privileged` altında atomik yazım `fchown` ile
  SIGSYS; aynı sahipte çağrı kaldırıldı (GB-152). Linux belirli IPv6
  adresinde V6ONLY'yi kendisi açar; çift yığın olumsuz testi joker `[::]` ile.

## K-378 — İkili dosya yanıtı, multipart yükleme, SMTP ek türleri; RFC-0041 kabul (23 Kasım 2026)

- Merkez kararı (23 Kasım 2026, “Sırayla aç”): ZeeMail (`urun-h`, ZM-F022)
  yüzeyleri `dogfood-change` istisnasıyla sırayla açılıyor; bu iş adım 1.
  RFC-0041 kabul edildi, alt RFC açılmadı; karar ADR-163. Üç katman ayrı
  kaynak commit'lerinde; ortak kapalı içerik türü kaydı `dil::icerik_turu`
  (RFC-0040 katman C metin sınıfı ileride satır ekler).
- Katman A: tek contextual Sonuç kalıbı `… dosyasını <tür> türünde <ad>
  adıyla ek olarak göndermeyi dene` (`türünde`, `adıyla`), yalnız
  `attachment`, sandbox CSP + CORP + nosniff, 16 MiB, K-372 bütçesi, C013.
  Reddedilen: genel başlık builder'ı; `inline`/ETag/Range (ölçümsüz açılmaz);
  ayrı dosya yazım bütçesi (K-372 formülü yeterli); C022 hata kodu (ürün tek
  `başarısızsa` dalıyla C013 ailesini yakalar).
- Ürün politikası (`dogfood/urun-h/proje.dil`) web arayüzünün kullandığı
  `ağ-sunucusu`, `web-oturumu`, `dosya-okuma` yetkinlikleriyle genişletildi;
  önceki korpus vakaları etkilenmez.
- Katman B: açılış proje bildirimi `çok_parçalı_yükleme doğru olsun`
  (web-oturumu); rota politikası cümlesi grammar istediği için reddedildi;
  bildirimsiz projede 415 davranış değişikliği olacağından açılmadı.
  Oturum yalnız multipart yolunda gövdeden önce yüklenir; `_csrf` dosyadan
  önce ZORUNLU (dosyayı önce yazıp sonra doğrulamak K-332 değişmezini
  bozardı). Ayrıştırıcı CLI adaptörü modülü `web_cok_parcali`.
- Katman C: `e_posta_ek_türleri` tam küme (P019 yeni tanı); profil etiketi
  değişmez; ek okuması SMTP ayarından öne alındı ki yerel ret ağdan ve SMTP
  yapılandırmasından bağımsız ölçülsün; ret sabit önekle maskeden ayrılır.
  Reddedilen: `zee-smtp-mime-2` (tel aynı), çağrı başına liste (dil yüzeyi),
  varsayılan türlere imza denetimi (davranış değişikliği), dilde antivirüs
  kancası. K-378 kapandı.

## K-396 — Bağlantıya satırlı base64 aktarımı ve kodlanmış aralık; RFC-0039 A2d, ADR-172 (24 Kasım 2026)

- Kaynak `urun-h` ZM-F040 (ürün commit'i `171f6b2`, SQL tarafı `c455cc8`):
  IMAP `BODY[n]` gövdesi RFC 2045 base64 satırları ister; 57 baytlık okuma
  döngüsü 16 MB ekte 29,6 sn + C024. Kullanıcı onayı 24 Kasım ~23:15
  (merkez), aralıklı biçim dahil. Freeze sınıfı `dogfood-change`; K-164
  sınıfı "yerleşik yüzey eksik".
- Ev: RFC-0039 A2d (RFC-0043 değil): güvenlik sınırı bağlantı akışı
  (geri basınç, süre, yarım yazım, C030); RFC-0043 süreç içi `Metin` ve
  değer zarfını yönetir, A2d o zarfın dışında kalmalı. Ayrı ADR-172: formül
  ve aralık semantiği ürünün SQL'ine sızan kalıcı sözleşme.
- Karar: aralık kodlanmış akış (CRLF dahil) üzerinde, RFC 3501/9051
  kırpması; gerçekleme `⌊K/78⌋·57` ham konuma `seek` eder. Satır uzunluğu
  parametresi, QP kodlama ve ham aralık reddedildi. `kodlama` CLI'ye
  `#[doc(hidden)]` iç modül olarak açıldı (katman kenarı `dil_cli → kodlama`).
- Kaynak dosya tavanı 32 MiB (25 Kasım merkez kararı; K-395 32 MiB yazma
  tavanıyla hizalı, ZeeMail 25 MB iletide ~18 MB ek): `bağlantı_blok_sınırı`
  1 GiB olsa da aşılmaz; +1 bayt bayt yazmadan `boyut_aşımı`.
- Temiz dal: ilk PR'daki K-394 ön commit'leri açık-depo kapısına takıldı;
  K-394 #109 birleştikten sonra yalnız K-396 değişiklikleri master'a taşındı.
- Kanıt: 10 yeni test vakası + 2 birim; 16 MiB ek 0,87 sn (debug). GB-171.

## K-394 — Paylaşılan veri kökü: `veri_kökü`, `veri:` öneki, `veri-okuma`/`veri-yazma`; RFC-0045, ADR-170 (24 Kasım 2026)

- Kaynak `urun-h` ZM-F038: ekleri yazan SMTP/gönderim/IMAP hizmetleri ile
  sunan web ayrı proje kökleri (ayrı veritabanı rolleri); proje dosya sınırı
  paylaşılan depoyu engelliyor, ek görünür uyarı / `554` ile kalıyor.
  Freeze sınıfı `dogfood-change`; K-164 sınıfı "yerleşik yüzey eksik";
  K-382 `veri_kökü` takip önerisinin ikinci gerçek tüketicisi (kabul eşiği).
- Karar: kökün yolu kaynakta değil; `proje.dil` yalnız ortam/credential
  adını taşır (K-339 kaynağı). `veri:` öneki her kipte ayrılmış; ayrı
  `veri-okuma`/`veri-yazma` (RFC-0039 §G "veri kökü yazımı"), P023 tutarlılık
  tanısı; statik T054 `veri-*`yi dosya gereksinimine sayar, kesin denetim
  çalışma zamanında. Kök ve ara klasörler `openat(O_NOFOLLOW)` yürüyüşü;
  **ata değişmezi** (yaprağın üst klasörü dışındaki klasörler başkasınca
  yazılamaz) ara bileşen yarışını kapatır; yaprak bağ olamaz, okuma
  `O_NOFOLLOW|O_NONBLOCK` tanıtıcıdan, tek hard-link; Linux
  `protected_hardlinks` zorunlu.
- Uygulama sırasında bulunan: spec/08 kilit altındaki iç okumalar yaprak
  bağını izliyordu; eş yazar yaprağı bağ→normal dosya çevirerek kök dışı
  içeriği paylaşılan hedefe kopyalatabiliyordu (deterministik enjeksiyon
  testi düzeltmesiz kodda sırrı kopyaladı). İç okumalar ve kilit dosyası
  `O_NOFOLLOW` oldu (spec/08 ZORUNLU, GB-168).
- Reddedilen: proje köküne göreli `veri_kökü "depo"` (ayrı kökleri
  birleştirmez), kök dışı canonical hedefli bağa izin, genel mutlak yol
  yetkinliği, yolun kaynağa yazılması, `openat2(RESOLVE_BENEATH)` (macOS
  yok; spec/08 yol tabanlı), hizmetleri web köküne taşımak, `bytea`.
- Açık: dizin listeleme, görsel küçültme, bağlantı blok dosyası ve
  `.zee/yuklemeler`in veri kökünde açılması, Windows; macOS'ta yazar iç
  okuması için hard-link kalan riski. K-394 kapandı.

## K-389 — RFC-0043 Dilim 1: dosya ↔ kodlanmış içerik ve bellekte SHA-256; ADR-167 (24 Kasım 2026)

- Kaynak `urun-h` ZM-F034 + ZM-F024: A2c blok dosyası parça parça okunamıyor,
  base64/QP ek gövdesi bayt olarak yazılamıyor, bellekte özet yok. Freeze
  sınıfı `dogfood-change`; K-164 sınıfı "yerleşik yüzey eksik" (ZM-F022 ile
  aynı aile; base64 derleyicide üç iç yardımcıda tekrar ediyor, RFC-0044
  DKIM de istiyor → iki ürün yolu, tekrar sinyali).
- Karar: IO adaptörü yalnız ham bayt okur/yazar; aralık, katı UTF-8 ve
  base64/QP çözümü saf `kodlama` modülünde, hata C032 `tür`+`konum`.
  `yazmayı dene` no-clobber, `eklemeyi dene` spec/08 atomik ekleme, 16 MiB
  hedef tavanı; iz içeriksiz. RFC-0043 Dilim 1 açık soruları kapandı
  (QP katı ret, çağrılar arası durum yok, ekleme her proje dosyasına, 1 MiB).
- Uygulama sırasında düzeltilen tasarım: ilk sürüm eylem içinde yazmayı
  reddediyordu; T046 rota yazımını eyleme zorladığı için `yazmayı dene`
  eylem savepoint'ine bağlandı. İlk ekleme `O_APPEND` idi; spec/08 okuyucu
  atomikliği için atomik oku-birleştir-değiştir modeline geçildi.
- Reddedilen: `base64` crate'ini doğrudan bağımlılık yapmak (konum eşleme,
  tedarik kaydı; Dilim 2'de birleştirme ile yeniden), QP gevşek çözümü,
  `.zee/` ile sınırlı ekleme, yarım dörtlü durumu, izde içerik. K-389 kapandı.
- CI takibi: K-386 + K-389 sonrası Linux x86_64 debug `dil` gömülü DWARF
  ile 128 MiB'ı aştı; yürütülebilir dosyayı özetleyen betiklerin
  (`effect-dispatcher`, `modul-yoneticisi`, Linux taşıyıcı) 128 MiB okuma
  tavanı `native_effect_consumer` ve `yonetilen_modul` testlerinde reddetti.
  Ölçüm (Linux aarch64 debug): varsayılan 130,6 MB, `split-debuginfo =
  "unpacked"` ile 56,2 MB. Karar: tavan güvenlik/kaynak sınırıdır, gevşetilmez;
  yalnız `[profile.dev]` DWARF'ı `.dwo` dosyalarına ayırır (hata ayıklama
  korunur, macOS'ta zaten varsayılan, Windows PDB ve release profili/sürüm
  artefaktı değişmez). Reddedilen: tavanı on betikte artırmak, `debug =
  "line-tables-only"` (değişken incelemesini kaybettirir).

## K-387 — Tek dosya kipinde dış ağ varsayılan kapalı; ADR-031 eki (24 Kasım 2026)

- Kaynak: bağımsız zee/Python/Go/Rust karşılaştırma raporu (bd8d44f) ve dış
  incelemesi; g04 yoklaması aynı kodu projede T054, tek dosyada gerçek HTTPS
  isteğiyle gözledi. Freeze sınıfı `security`, GB-161.
- Karar: tek dosya profili `ağ`sız; açık `--izin ağ` (yalnız dosya
  işleneninden önce; `çalıştır`/`denetle`/`iz kaydet`) eski public
  HTTPS/SMTPS sınırını açar. Proje kipinde, `--güvenli` ile, başka değerle
  ya da tekrarla çıkış 2. `dene` ve `iz oynat` gerçek ağa çıkmadığı için
  eski profili korur. v0.7 korpusunda `24-http-istemcisi.dil` ve
  `27-zaman-asimi.dil` kayıtlı `security_break` olarak T054 alır.
- Reddedilen: önce uyarı + sonraki sürümde ret (yerel taramada tek dosya
  kipinde ağ kullanan betik/servis yok; açık varsayılanı uzatmak riski
  uzatır), genel `--izin <yetkinlik>` listesi (diğerleri ya açık ya manifest
  ister), dosyadan sonraki bayrağı da okumak (program argümanı yetki
  açamaz), projede bayrağı sessizce yok saymak. K-387 kapandı.

## K-385 — İstemci yapılandırma dosya türleri; ADR-163 eki (24 Kasım 2026)

- Kaynak ZM-F033 (`urun-h`, ZeeMail): autoconfig XML'i ve `.mobileconfig`
  kayıtlı türle sunulamıyordu. Freeze sınıfı `dogfood-change`; yalnız
  `dil::icerik_turu` tablosuna iki web-yalnız satır. K-164 sınıfı “web
  adaptörü yüzeyi eksik” (ZM-F022 ile aynı sınıf; RFC-0040 katman C tür
  kaydı da aynı tabloya satır ekler, ADR-163 kararı).
- Birincil kaynak: Thunderbird `FetchHTTP.sys.mjs` `text/xml`/`application/xml`
  önekini kabul eder, `Content-Disposition` okumaz; RFC 7303 `application/xml`
  önerir; Apple OTA rehberi `application/x-apple-aspen-config`; MS-OXDSCLI
  POX Autodiscover POST'tur.
- Reddedilen: `text/xml` (takma ad; kayıt tek yazım tutar, `text/*`
  `charset=utf-8` eki XML bildirimini ezerdi), `inline` (ölçülen istemci
  istemiyor; XML'i belge olarak oluşturur), SMTP adaylığı (ürün ihtiyacı
  yok), `sandbox allow-downloads` (bütün dosya yanıtlarını değiştirir; ayrı
  iş), Outlook için CSRF muafiyeti (RFC-0040 #5(c) ile tek model). K-385
  kapandı.

## K-376 takibi — systemd ölçüm adımı kararlılığı (23 Kasım 2026)

- CI'da `scripts/systemd-adli-soket-olcumu.py` aralıklı olarak soket birimini
  başlatamadı. Yerelde yoğun loopback trafiğiyle yeniden üretildi (eski
  0/12): geçici aralıktan seçip bırakılan kapı istemci bağlantılarına
  verilebiliyor. Karar: kapı geçici aralığın dışından, her ailede boşluğu
  doğrulanarak ve tekil seçilir; teşhis ve sınırlı yeniden deneme yalnız
  soket kurulumunda (ölçüm sonucu yeniden denenmez, sahte yeşil olmasın).
- Reddedilen: sabit kapı (paralel koşu ve runner süreçleriyle çakışır);
  yalnız yeniden deneme (kök nedeni gizler, yük altında yine kırılır).

## K-379 — Satır içi betik CSP özeti yalnız kaynak değişmezinden (23 Kasım 2026)

- `urun-h` denetiminin kritik bulgusu depo içinde yeniden üretildi: gerçek
  web adaptörü yanıt gövdesindeki her öznitelikiz `<script>` bloğunu
  özetleyip CSP'ye ekliyordu; kaçışsız yansıyan `<script>alert(1)</script>`
  özet aldı ve Chromium'da çalıştı. Karar: güvenilir özet kümesi derleme
  sonrası ana kaynak ve yüklenen birimlerin dize değişmezlerinden (gerçek
  lexer) bir kez kurulur; yanıtta yalnız kümedeki özetler; küme yokken hiç
  satır içi betik yok; ilk engelde içeriksiz tek uyarı (spec/12 K-379,
  ADR-164, GB-153).
- Reddedilen: yanıt başına nonce (runtime etiketin kökenini bilmiyor,
  açığı korur); `Metin` köken izi (birleştirme/IO/iz yollarının hepsine
  dokunan semantic değişiklik, freeze altında orantısız); değişmez
  parçalarından kurulabilen betiğe izin (kısa değişmezlerle yeni program
  kurulabilir); satır içi betiği tamamen kapatmak (meşru değişmez betikleri
  kırar).
- `urun-h` oturumu ilk düzeltmede test bloğu değişmezlerinin (XSS vektörleri,
  ör. `<script>alert(1)</script>`) de izin aldığını yakaladı; test blokları
  parser'ın kuralıyla kümeden çıkarıldı. Yalnız rota/görünüm çıktısına akan
  değişmezleri saymak veri akışı ister; freeze sonrası aday.
- Tüketici kanıtı: resmî site 12 rota ve yerel ERP UI birimleri önce/sonra
  birebir aynı CSP; tek kırılan kullanım çalışma zamanında parça parça
  kurulan ve ürünün yalnız testlerinden çağrılan bir kabuk betiği (göç: tek
  değişmez ya da statik dosya).

## K-388 — Bağlantı görevinde protokol birimi sınırında bütçe yenileme (24 Kasım 2026)

- Kaynak: `urun-h` ZM-F035; merkez kararı RFC-0043 taslağındaki seçenek (a)
  "en küçük güvenli hâliyle". Freeze sınıfı `correctness`, beyan
  `semantic-bugfix`.
- Kaynak incelemesi: bağlantı görevi K-381'den beri başarılı satır/blok
  okumasında bütçeyi yeniliyordu; seçenek (a)'nın büyük kısmı zaten vardı.
  Eksik olan, başarısız dönen okumaydı: IDLE'ın `zaman_aşımı` yoklaması ve
  `satır_uzun`/`satır_sonu`/`kodlama` retleri. Hermetik yeniden üretim:
  `A1 IDLE` sonrası 3 × 1 sn yoklama, her biri ~25 MiB atılan geçici metin
  → üçüncü yoklamada C024; düzeltmeyle yanıt yazılır.
- Karar: sınır = girdi tüketen ya da süresini dolduran okuma dönüşü. Anında
  dönen sonuçlar sınır değildir; aksi hâlde kapalı bağlantıyı yok sayan
  döngü her turda taze adım bütçesi alır ve C023 ile hiç bitmezdi
  (`kapandi_donusu_butceyi_yenilemez`). Bayt bloğu/bayt okumasında `n`
  sınırı aşınca dönen `boyut_aşımı` okumadan döndüğü için sınır değildir;
  nokta bloğunda sonlandırıcıya kadar tükettiği için sınırdır.
- Reddedilen: (b) atılan değer iadesi (ADR-033 iade-yok ilkesi, sıcak yol
  maliyeti), her yazmada yenileme (çıktı döngüsü sınırsız olurdu), `bekle`de
  yenileme (yoklamasız sonsuz döngü).
- Ürüne not: 1 MB+ gövdeyi tek birimde Zee metni olarak işlemek yine C024;
  K-384 dosya tutamağı + RFC-0043 aralıklı okuma yolu.
- spec/25 64 KiB tek SQL parametresi gözlemi backlog'a ayrı not olarak
  yazıldı; değiştirilmedi.

## K-384 — Bağlantıda blok okuma ve bayt-kesin akış; RFC-0039 A2c (24 Kasım 2026)

- Merkez kararı (23 Kasım 2026, “Sırayla aç”): ZeeMail (`urun-h`) adım 3 =
  RFC-0039 A2c, ürünün somut ihtiyaçlarıyla (DATA, APPEND literal, ZM-F031,
  ZM-F032, iki tanı gözlemi). Karar ADR-165 A2c eki, freeze sınıfı
  `dogfood-change`, GB-159.
- Blok dosyası web yüklemesinin `.parca` modelinde ama ayrı dizinde
  (`.zee/baglanti-bloklari`): web süpürmesi 15 dakikadan eski `.parca`
  dosyalarını siler, uzun IMAP oturumunda taşınmamış ya da (boşta süresi
  3600 sn'ye kadar) duraklayan canlı dosya bu eşiği aşabilir. Bağlantı
  süpürmesinin eşiği `bağlantı_ömrü` + 15 dk.
- Smuggling kuralı: blok yalnız birebir CRLF.CRLF ile biter; çıplak LF/CR
  satır başı sayılmaz (`<LF>.<CR><LF>` dahil). Postfix'in isteğe bağlı
  `smtpd_forbid_bare_newline` davranışı varsayılan ve kapatılamaz.
  Çıplak satır sonu, blok sonlandırıcısına kadar tüketildikten sonra
  reddedilir; böylece istemci 554 alır ve oturum eşzamanlı kalır.
- Satır sonusuz yazma için kaçış kümesi genişletilmedi (S040 kalır):
  `parçasını yaz` satır kuralına uyar, CRLF'yi yalnız `satırını yaz`
  üretir. Ham bayt değer türü reddedildi (core freeze, değer modeli).
- IDLE: bağlantılar arası uyandırma yerine kısa süreli okuma; zaman aşımı
  (bütün okumalarda) oturumu bitirmez, yarım satır korunur. Uyandırma
  Katman C/E ile adım 5.
- `bağlantı` Sözlüğü sözcüksel kapsamda bırakıldı (dinamik geçiş gizli
  kapsam olurdu); yerleşik fiille biten işlem adı tanımda reddedilmedi
  (ifade çağrısı geçerli, uyumluluk kırılırdı). İkisi için yalnız tanı
  ipucu; ipucu ayrıştırıcıda değil çözümleyicide (A001) çünkü `"x" ile
  yanıtı yaz` `yanıt` değişkeni varken geçerli bir yazdırmadır.
- Ölçümler: hermetik 13 vaka, gerçek TCP 4 yeni vaka (900 KiB DATA 7 KiB
  parçalarla; 1.1 MB sınır aşımı sonrası pipelining; 100 ms'de bir bayt
  gönderen DATA 2 sn bütçeyle 7 sn sınırının içinde kesildi; 70000 baytlık ikili literal
  ve geri aktarım bayt bayt aynı; IDLE 1 sn yoklaması), gerçek systemd 255
  Docker koşusu (`Type=notify`, UID 1000, CapEff 0; DATA `250 2.0.0 alındı
  26`, smuggling `554`, IDLE yoklaması 1,0 sn, blok dizini koşu sonunda boş).

## K-381 — Adlı dinleyici bağlantı yüzeyi; RFC-0039 A2 tasarımı ve A2a (23 Kasım 2026)

- Merkez kararı (23 Kasım 2026, “Sırayla aç”, “hiç durmadan geliştir”):
  ZeeMail (`urun-h`) adım 2 = RFC-0039 Aşama A2. Tasarım RFC içinde
  tamamlandı ve üç dilime bölündü: A2a düz TCP satır akışı + sınırlar +
  bağlantı scheduler'ı (bu kayıt), A2b sunucu TLS'i/STARTTLS (ayrı dilim),
  A2c blok okuma. Karar ADR-165, freeze sınıfı `dogfood-change`.
- Yüzey: rota kalıbının bağlantı karşılığı (`"<ad>" dinleyicisinde bağlantı
  geldiğinde`), `dene` Sonuç ailesinde okuma/yazma, ergonomi için yazma
  cümlesi ve `bağlantıyı kapat`. Yeni anahtar kelime, değer türü, koşul
  grameri yok; beş kalıp kelimesi syntax freeze kaydına işlendi. Bağlantı
  değer olarak taşınmaz (o anki görevin bağlantısı), işlemlere bölünmüş
  protokol kodu çalışır.
- Reddedilenler: bağlantı başına süreç (üst düzey kod her bağlantıda yeniden
  koşar, bellek), bağlantı başına OS iş parçacığı + ayrı yorumlayıcı (fcntl
  kilitleri süreç başınadır, `zee-esz-1` determinizmi kaybolur), `mio`
  (yeni bağımlılık; ≤ 4096 bağlantıda `poll` yeterli), yalnız `dene` biçimli
  yazma (protokol kodunu şişirir), LF'yi satır sonu kabul etmek (SMTP
  smuggling), bağlantı ayarlarını `dinleyiciler` öğesine gömmek (P018
  biçimini kırar).
- Scheduler: yorumlayıcının future modeli `eşzamanlı` görevleriyle aynı;
  host `Bekle` dönünce görev askıya alınır, reaktör `poll(2)` ile hazır
  görevleri bildirir. Görev başına son tarih yığını ve çalışma bütçesi;
  her başarılı satır bütçeyi yeniler (komut başına bütçe). Görev hatası
  yalnız kendi bağlantısını kapatır — spec/14 §3'ten bilinçli ayrılış
  (“yalıtılmış bağlantı kapsamı”). İç içe `eşzamanlı` görev ağ beklemesini
  engelleyerek ve son tarihe bağlı yapar.
- Ölçümler: hermetik 12 vaka, gerçek süreç/TCP 7 vaka (slowloris: 300 ms'de
  bir bayt gönderen istemci 3 sn'lik mutlak sürede `421`; 3000 satırlık
  yanıt okumayan istemciye 64 KiB'ta askıya alınıp kayıpsız teslim; hiç
  okumayan istemci süre sonunda C030 ile kesilir, kardeş hizmet alır),
  gerçek systemd 255 Docker koşusu (bağlantı hizmeti `Type=notify`, UID
  1000, CapEff 0, `~@privileged @resources` + MemoryDenyWriteExecute,
  IPv4/IPv6 SMTP oturumu, `systemctl stop` ile `421 … kapanıyor`, çıkış 0).
- Test altyapısı bulgusu: süreç testinde dinleyici fd'si zaten 3 olunca
  `dup2(3, 3)` FD_CLOEXEC'i temizlemiyor ve soket exec'te kapanıyordu
  (yalnız tek test koşusunda görülür); önce yüksek fd'ye kopyalanıyor.

## K-381 A2b — Sunucu TLS'i ve STARTTLS (24 Kasım 2026)

- TLS kimliği proje dosyasında yol olarak değil, K-339 credential/ortam
  adı olarak bildirilir (P021); sır proje ağacında durmaz, systemd
  `LoadCredential=` ile verilir. Taslaktaki `credential:<ad>`/yol ikiliği
  tek modele indirildi.
- `rustls` zaten `ureq` üzerinden ağaçtaydı (ring, tls12, std); doğrudan
  bağımlılık yapıldı, Cargo.lock'ta yalnız dil'in bağımlılık listesi
  değişti. Politika sağlayıcı takım listesiyle sabitlendi.
- STARTTLS reddinde Zee'ye bağlantıyı açık bırakma seçeneği verilmedi;
  ikinci yükseltme ve kimliksiz süreç ise bağlantıyı kapatmaz (Zee 454
  yazabilir). Implicit TLS'te görev el sıkışmadan sonra kurulur.
- Test kimliği depoya PEM özel anahtar konmasın diye test anında `openssl`
  ile üretilir (CA + localhost yaprak, 2 gün). macOS `/tmp` sembolik bağı
  credential dizini kuralına takılır; testte kanonik yol kullanıldı.
## K-382 — Göreli dosya IO kökü giriş klasörüdür; yokluk iletisi düzeltildi (23 Kasım 2026)
- Etkin dogfood ürünü `urun-h` sürtünmesi (ZM-F029): girişi `kaynak/ana.dil`
  olan projede dosya taşıma/okuma ve `yukleme_gecici_yolu` proje kökünden
  değil `kaynak/`ten çözülüyor, eksik hedef klasörü
  `dosya yolu güvenle çözülemedi: No such file` diye bildiriliyordu.
- İnceleme: spec/07 K-076 maddesi (TANIMLI başlık altında) göreli IO
  yolunun giriş dosyasının klasöründen çözüldüğünü zaten söylüyordu; kod
  (`KaynakGirdisi::klasor` → `GercekIo::kok`) buna uyuyor. spec/26
  `.zee/yuklemeler` için "proje kökü", spec/23 yetkinlik tablosu "proje
  kökündeki dosya" diyordu: bunlar çözüm kökü değil sınır anlamında gevşek
  ifadeydi. Kod sapması yok; ifadeler spec/07 K-382 bölümüne bağlandı.
- Karar: kök değişmez. Yerel envanterde girişi `kaynak/` altında ve dosya
  yetkinlikli 23 tekil proje (çekirdek, müşteri siteleri, `urun-h`, iki
  depo içi dogfood ürünü) ile ~70 dağıtım dosyası (`ExecStartPre` mkdir,
  `ReadWritePaths`, rsync dışlamaları, çalışma zamanı denetim betikleri)
  `kaynak/.zee/yuklemeler`, `kaynak/medya`, `kaynak/dosya` yollarına
  dayanıyor; `kanit-ozeti` ürünü `../../../` yollarını giriş klasörüne göre
  sayıyor. Kök kayması bunların hepsini sessizce kırardı.
- Düzeltme (correctness, tanı kodu değişmedi): proje dosya sınırında yol
  çözümü `NotFound` ile biterse ileti eksik hedef klasörü ya da bulunamayan
  dosyayı programın verdiği göreli yolla ve çözüm kökünü anarak söyler;
  yokluk dışı hatalar eski metni korur.
- Ürüne bugünkü yol: kalıcı veriyi giriş klasöründe tutmak ya da giriş
  klasörü içinde proje kökündeki klasöre sembolik bağ (canonical hedef
  proje kökünde kaldıkça sınır içi).
- Takip önerisi (açık, ayrı `dogfood-change`): `proje.dil` `veri_kökü`
  alanı. Bkz. backlog K-382.
## K-386 — Liste sıra erişimi; RFC-0029 kabul ve uygulama (24 Kasım 2026)
- Karar (Mustafa, 24 Kasım 2026): K-180 "syntax freeze içinde açılmaz"
  kaydı kaldırıldı. Dört bağımsız kanıt aynı sayaç döngüsünü yazdırdı:
  kanıt özeti (K-164/F010), kelime avı (K-179), ürün H (K-355/F002) ve
  bağımsız karşılaştırma raporundaki ikili arama (O(log n) yerine
  O(n log n)). Freeze sınıfı `dogfood-change`; karar ADR-166.
- Seçim: aday C, `<liste>nin <sıra>. öğesi` (A onun sabit hâli). Yazıyla
  sıra (B) `-inci` eki ister ve değişken sıra veremez; reddedildi. Yeni
  morfoloji eki gerekmedi (`harflerin` mevcut tamlayan çözümü).
- 1 tabanlı: `ilki` ile tutarlı; ürünlerin elle yazdığı sayaçlarda 0/1
  karışıklığı vardı. Sabit 0/negatif T059, değişken aralık dışı C031.
- Hata modeli: taslağın açık sorusu Sonuç ile kapandı (`… öğesini almayı
  dene`, Hata kodu `SIRA_DISI`); RFC-0008 ailesiyle aynı.
- Yazma: açılmadı. Ürün kanıtının tamamı okuma; yazma T053 kaynak
  sabitliğine yeni yol ve `olsun` ad konumu genişlemesi getirir. Girişim
  S049 ile gezme yazmasına yönlendirilir.
- Grammar: sözcükleyiciye tek dar token (bitişik nokta + boşluk + `öğe…`);
  bu nokta önceden her konumda S001 olduğundan eski programların token
  dizileri değişmez. Syntax freeze kaydına açıkça yazıldı.
- O(1): yorumlayıcı liste adını ortamdan ödünç alır, yalnız öğeyi kopyalar;
  sayan global ayırıcı testi bunu zamanlamasız sınar. Bilinen sınır:
  listeyi işlem argümanı yapmak spec/17 gereği O(n) kopya (ayrı iş).
- Seçim ölçütü 1 (K-161/K-162 insan kartı) karşılanmadı; kart geriye dönük
  doğrulama olarak kalır.
- Ürünler: kanıt özeti iki iç içe sayaç döngüsü, kelime avı iki yardımcı
  işlem ve bir alan döngüsü sıra erişimine taşındı; çıktılar bayt bayt aynı,
  K-165 Rust/Go eşdeğerleri değişmedi. Ürün H kaynağı harici; değişiklik
  ürün sahibinde.

## K-383 — RFC-0043 ve RFC-0044 taslakları: bayt/kodlama/özet; DNS, posta kimlik doğrulama ve teslim güvenliği (24 Kasım 2026)

- `urun-h` (ZeeMail) RFC-0039 A2 ile SMTP/IMAP sunucusu olarak çalışıyor;
  internete açık posta sunucusu için kalan eksikler ZM-F023 (bayt↔metin),
  ZM-F024 (bellekte SHA-256), ZM-F025 (sürümlü PSL) ve motor güvenlik
  kapsamıdır (SPF/DKIM/DMARC/ARC, A-R temizliği, DKIM imzası + döndürme,
  DNSSEC'li çözücü, MTA-STS/DANE/TLS-RPT).
- bd8d44f doğrulaması: `Metin` her zaman geçerli UTF-8; bayt sayısı, base64,
  kod noktası ve bellekte özet Zee yüzeyinde yok (base64 üç iç yardımcıda);
  DNS yalnız sistem çözücüsüyle A/AAAA; posta kimlik doğrulamasının hiçbir
  parçası ve uzak MX teslimi yok; giden SMTP TLS'i `native-tls` (DANE için
  uygun değil). `ring`, `sha2`, `base64`, `flate2` ağaçta; DNS crate'i yok.
- Kararlar (taslak): RFC-0043 yeni `Baytlar` türü açmaz — küçük bayt verisi
  kodlaması adıyla yazılı `Metin`, büyük veri dosya tutamağıdır; çözme
  `Sonuç`, katı RFC 4648 ve katı UTF-8 (U+FFFD onarımı yok); işlemler saf ve
  yetkinliksiz. RFC-0044 DNSSEC doğrulamasını süreç içine almaz, loopback
  doğrulayıcı çözücünün `AD` bitine güvenir (Postfix/Exim DANE modeli);
  SPF/DKIM/ARC değerlendirici ve kanonikleştirme host'ta, DMARC politikası
  Zee'de (RFC-0039 ilke 1'in gerekçeli incelmesi); tek başlık ayrıştırıcı
  ("Composition Kills" sınıfı); gizli anahtar Zee değeri olmaz, imza yalnız
  bildirilmiş `From:` alanına; DANE > MTA-STS > fırsatçı TLS. Net yeni crate
  yalnız DNS tel biçimi kitaplığı (seçim uygulama günü, ADR-038).
- Reddedilenler: `Liste<TamSayı>` bayt temsili, Latin-1 "ham metin" hilesi,
  sistem `res_query`, tam özyinelemeli çözücü crate'i, kendi DNS tel
  ayrıştırıcısı, PSL'i derleyiciye gömmek, üretimde hazır posta kimlik
  doğrulama crate'i (yalnız dev kâhini adayı), dış milter.
- Core freeze altında kod, spec, test, tanı ve dil yüzeyi değişikliği yok;
  her aşama ayrı `dogfood-change` ve depo içi reproducer ister. K-383 açık
  kalır.
- Ek (aynı gün, ZM-F034): A2c `nokta bloğunu dosyaya al` / `n baytı dosyaya
  al` çıktıları ürün tarafında ayrıştırılamıyor. Doğrulama: `dosyasını
  okumayı dene` var (16 MiB, katı UTF-8, CRLF korunur) ama 8bit içerikte
  başarısız, aralık yok, içerik IO izine yazılıyor; spec/08 yazımı satır +
  `\n`, bayt-kesin yazma yok. Karar (taslak): RFC-0043 iki dilim — Dilim 1
  (önerilen ilk uygulama) aralıklı metin/base64 okuma, base64/QP çözerek
  no-clobber bayt yazma ve akışlı ekleme (tutamak `{yol, sha256, bayt}`,
  izde içerik yok), bellekte SHA-256; Dilim 2 bayt sayısı, metin ↔
  base64/onaltılık, kod noktası. `message/rfc822` dosya yanıtı türü ayrı
  küçük iş. RFC-0039 ilke 1 ve katman E'ye "RFC-0044 ile güncellenecek"
  çapraz notu.

## K-380 — Çağrılan işlem çağıranın akış bilgisini görmez; T053/T036 yanlış eşleme (24 Kasım 2026)

- Etkin dogfood ürünü `urun-h` sürtünmesi: döngü gövdesinden çağrılan işlemin
  kendi yerelindeki aynı adlı liste (`her harf için` içinde callee'nin
  `harfler`i) dış döngü için T053 üretiyordu; geçişli çağrıda da.
- Kök neden: işlem gövdesi ilk çağrıda çağıranın denetim bağlamında
  denetlenir; sembol tablosu ayrı, ama ad anahtarlı akış kümeleri (gezilen
  kaynaklar ve üç daraltma kümesi) paylaşılıyordu. Kimlik SymbolId değil
  yüzey adıydı.
- Karar: işlem gövdesi kendi akışında denetlenir (`akis::ayri_akista`);
  kümeler denetim boyunca boşaltılıp geri konur. Akış kümelerini SymbolId'ye
  taşımak daha geniş bir değişiklikti; çağrı sınırında ayırmak aynı
  doğruluğu minimal sağlar çünkü işlem kapsamı çağıranın yerellerini zaten
  göremez (değer semantiği, spec/17).
- Aynı kök nedenin daraltma yüzü ses açığıydı (callee yerelinde T036
  kaçıyor, çalışma zamanında C008) ve ters yönde yanlış T036 üretiyordu;
  aynı düzeltmeyle kapandı, spec/04'e madde eklendi.
- Gerçek ihlaller korunur: gezilen kaynağı işlem sonucuyla yeniden bağlamak
  ya da kaynağa eklemek T053.
- Ayrı açık hata kaydedildi: türsüz ve çağrılmayan işlem C000 iç hatası
  (backlog K-380 "Açık").

## K-392 — Çağrılmayan çıkarımlı işlem gövdesi bağlı HIR değişmezinden muaf (24 Kasım 2026)

- K-380 incelemesinde bulunan açık hata: türsüz parametreli ve hiç
  çağrılmayan işlem debug derlemede C000 (`bağlanmış HIR değişmezi bozuldu …
  çözülmüş adı yok`); `denetle` ve release ikili temiz.
- Kök neden: çıkarımlı tür yalnız çağrı kısıtından gelir (K-121); çağrısız
  gövde bilinçli olarak bağlanmaz. Doğrulayıcı her işlem gövdesinden HIR bağı
  bekliyordu.
- Seçenekler: (a) çağrısız işlemi reddetmek ya da uyarmak — kullanıcıya
  görünen yeni tanı/semantic change, freeze altında gerekçesiz; (b) gövdeyi
  bağımsız denetlemek — tür bilgisi yok, mümkün değil; (c) doğrulayıcıya
  checker'ın gerçekten doğruladığı işlemleri bildirmek. Karar (c): davranış
  değişmez, değişmez sözleşmesi daralmaz (denetlenmemiş gövde parser AST'si
  olarak doğrulanır).
- spec/04'e TANIMLI madde: çağrısız çıkarımlı gövde denetlenmez, hatası ilk
  çağrıyla raporlanır; çağrısız denetim için açık imza.

## K-390 — RFC-0044 B1b + B2b: kamu son ek listesi ve DKIM doğrulama ilkeli (25 Kasım 2026)

- Merkez kararı (b) dogfood-minimal: PSL veri dosyası + `kurumsal alanı`;
  DKIM doğrulama ilkeli rsa-sha256/ed25519-sha256 ring ile; rsa-sha1 ve
  1024 altı / 4096 üstü anahtar reddi; kanonikleştirme Zee'de; SHA-256 için
  K-389 yüzeyi; A-R host'ta yok. ADR-177, GB-174, C034.
- Uygulama günü sürtünmesi: Zee metin sabitinde `\r` yok, bağlantı satır
  okuyucuları CRLF'yi atar; DKIM ise CRLF ister. Karar: veri LF'si imza
  girdisinde CRLF (TANIMLI; SMTP çıplak LF reddine bağlı), veride CR ret.
  Kanonik gövde özeti (`bh=`) K-389 `metnin sha256 özeti` ile CRLF'li
  hesaplanamıyor. Merkez kararı: DKIM'e özgü `X gövdesinin dkim gövde özeti`
  (aynı LF→CRLF + SHA-256 + base64); ara önerilen `base64 metninin
  onaltılık karşılığı` minimalite gereği çıkarıldı. K-397 imzası aynı
  özeti ve aynı imza girdisi kuralını kullanır.
- `p=` çıplak PKCS#1 `RSAPublicKey` de kabul edildi: yayıncıların bir kısmı
  SPKI yerine onu yayımlıyor; bit sınırı aynı.
- Kurumsal alan saldırganın denetlediği adla yürütmeyi durdurmamalı:
  geçersiz ad boş Metin; yalnız liste bildirilmemişse (yapılandırma hatası)
  C034 ile durur.
- K-397 (B3 imza) ile tek kripto yüzeyi `dkim_kripto`; koordinasyon iletisi
  gönderildi.

## K-390 — RFC-0044 B1a: DNS stub çözücü, loopback AD biti, kendi tel biçimi (24 Kasım 2026)

- Etkin dogfood ürünü `urun-h` (ZeeMail) internete açık posta sunucusu için
  MX/TXT/TLSA istiyor; reproducer ZM-R006 (`"…" için MX kayıtlarını
  sorgulamayı dene`) S015 veriyordu. Merkez kararı: B1 ve B2 sırayla.
- Tel biçimi kararı: RFC taslağı yeni crate öneriyordu. Ön değerlendirme
  (`hickory-proto 0.26.3` +46 paket, unsafe yok; `domain 0.12.3` +10 paket,
  unsafe yoğun, RUSTSEC-2026-0310) sonrası merkez üçüncü yolu seçti:
  üretimde bağımlılık yok, kendi sınırlı ayrıştırıcı (`dns_teli`), hickory
  yalnız dev/fuzz kâhini (K-362 `httparse` emsali), yeni `dns_yaniti` fuzz
  hedefi RC kapısında. ADR-169.
- Yüzey RFC'deki `alanın … kayıtlarını` fikri yerine ürünün gerçek biçimi:
  `AD için MX|TXT|TLSA|adres kayıtlarını sorgulamayı dene`; yeni tür yok,
  sonuç kayıt başına satırlı Metin sözlük listesi. NXDOMAIN/NODATA boş
  liste (SPF/DMARC için ikisi de "yok"); ayrım host iç API'sinde ve IO
  izinde, Zee yüzeyinde B4'e kaldı.
- Güvenlik: yalnız loopback çözücü; eşleşmeyen paket atılır; SERVFAIL asla
  "kayıt yok" değil (C033); AD yalnız `zorunlu` kipte, açılışta sınanır.
  Kabul kümesi dar tutuldu ki Zee ⊆ hickory sözleşmesi sağlansın (NSID/ECS
  OPT seçenekleri, bilinmeyen tür, sondaki bayt reddi). GB-166.
- Disk doldu (ENOSPC); yalnız master'a girmiş altı worktree'nin
  yeniden üretilebilir `target/` önbelleği silindi (merkeze bildirildi).
## K-391 — İstek boyut sınırları; ADR-168 Dilim 1 (24 Kasım 2026)

- Kaynak ZM-F037 ve ZM-F036 (`urun-h`, ZeeMail). Freeze sınıfı
  `dogfood-change`. K-164 sınıfı “web adaptörü yüzeyi eksik” (ZM-F022,
  ZM-F033 ile aynı sınıf): ikinci üründe değil, aynı üründe üçüncü tekrar;
  backlog tasarım maddesi açılmadı.
- Seçilen kalıp: rota cümlesine boyut eki yerine `proje.dil` alanları (gramer
  değişmez; rota yolu çalışma zamanı ifadesi olabildiği için gövde okunmadan
  eşleşme başlık yolundan yapılmalı). 413 için özgün rotayı işaretle
  çalıştırmak reddedildi (CSRF okunmamış gövdede); salt okuma GET aşım rotası
  seçildi. Genel 64 KiB yükseltmesi reddedildi (canlı işçilerin DoS profili).
- Yorumlayıcının ikinci 64 KiB denetimi trait yöntemiyle değil istek
  zarfındaki iç çerezle beslendi: IO izi istek_al sonucunu kaydettiği için
  replay aynı bütçeyi görür; varsayılan bütçede zarf değişmez.
- İki PR: Dilim 1 (b, c) bu değişiklik; Dilim 2 (a, d, orantılı okuma
  bütçesi) ayrı PR. K-391 kısmi.

## K-391 Dilim 2 — rota bazlı gövde, orantılı okuma, SQL parametresi; ADR-168 (24 Kasım 2026)

- Rota bazlı bütçe yolu başlıktan eşleştirir; yorumlayıcı rotaları ham
  sorgusuz yolla karşılaştırdığından adaptör de çözümlenmemiş yolu kullanır
  (yüzde kodlu taşma yolu yok). Önek yalnız `/` ile biten ögede.
- Okuma bütçesi için iki seçenek tartıldı: Content-Length'e orantılı sabit
  son tarih (bildiren istemci 146 sn kazanır, damlatıcı dahil) reddedildi;
  alınan bayta orantılı kazanılmış bütçe seçildi (damlatma kazanmaz).
  Hız K-372 yazım tabanı 128 KiB/s. Canlı `.parca` ömrü 317 sn olunca 4 kat
  payı için yetim eşiği 30 dk'ya çekildi; tek genel gözlenebilir değişiklik.
- SQL tavanı `VeritabaniBildirimi`'ne alan eklenmeden oturuma bağlantıdan
  sonra verildi (yedi yapı sabiti ve public tür değişmez); toplam tavan eski
  örtük en kötü değer (6 400 KiB), tek mesaj boyu büyümez. Akışlı/parçalı SQL
  API'si reddedildi (4 MiB'a kadar metin tek parametreyle sığar; büyük içerik
  dosyaya ait). K-391 kapandı.

## K-395 — Çözerek yazma/ekleme hedef tavanı 32 MiB; ADR-167 eki (24 Kasım 2026)

- Kaynak `urun-h` ZM-F039 (ürün `8ee2514`): 25 MB iletide ~18 MB ek 16 MiB
  tavanına sığmıyor. İlk tasarım (dosyadan dosyaya akışlı base64 çözme +
  dosyada bayt arama + 32 MiB) uygulandı ve PR #100'de açıldı (birleştirilmeden kapatıldı, yerine yalnız tavanı taşıyan ayrı dal); ürün eki
  `ekdeposu` paketiyle dil değişikliği olmadan çözünce Mustafa kapsamı
  yalnız tavana daralttı (core freeze: yeni yüzeyin kanıtlı ihtiyacı kalmadı).
  Geniş hazırlık yerel `yedek/k395-tam-yuzey` dalında, push edilmedi.
- Uygulamada bulunan: `sinirli_sona_ekle` var olan hedefi genel 16 MiB veri
  okuma sınırıyla okuyordu; tavanı tek başına yükseltmek 16 MiB üstü hedefe
  eklemeyi bozuk bırakırdı. Okuma, kilit altında önceden denetlenen ekleme
  tavanına bağlandı.
- Reddedilen: yükleme/dosya yanıtı/özet tavanlarını da 32 MiB yapmak (web
  işçisi DoS profili, ürün ihtiyacı yok). K-395 kapandı.


## K-405 — Makine uç noktası; ADR-179 (26 Kasım 2026)

- Kaynak: `urun-h` (ZeeMail) ZM-F047 — Outlook POX autodiscover CSRF ve form
  ayrıştırması yüzünden çalışmıyordu. Merkez 26.11'de güvenlik sınırlarıyla
  onayladı (core freeze `dogfood-change`).
- Seçilen: mevcut `herkese açık` politikasının biçimi (K-335 emsali);
  kimlikli rota yapısal olarak makine ucu olamaz. Ayrı önsöz cümlesi, proje
  düzeyi muaf yol listesi, her rotada ham gövde ve dilde XML ayrıştırma
  reddedildi (ADR-179).
- Güvenlik ekseni: CSRF yalnız ortam kimlik bilgisi varsa anlamlıdır; makine
  rotası onu hiç görmez (T061 derleme + çerezsiz zarf + Set-Cookie
  bastırma). Tarayıcının preflight'sız türleri 415 ile dışarıda.
- AST'de `RotaPolitikasi.kip` tek alan (`Olagan`/`Onbellekli`/`Makine`);
  önbellek ve makine biçimi birbirini dışlar. K-405 kapandı.

## K-407 — `dil göçür` ileri kayıt toleransı; ADR-181 (26 Kasım 2026)

- `urun-i` (ZeeOS) A/B kök geri dönüşü: yeni dilimin uyguladığı göç kaydı
  eski dilimin ağacında yok, eski dilim göç biriminde düşüyor. Kullanıcı
  "ileri şema toleransı" kararını verdi.
- Seçenekler: (a) bayraksız otomatik tolerans — kaybolan göçü gizler,
  reddedildi; (b) kayıtları eski dilimde silmek — N+1'e yeniden geçişte
  şemayı tutarsız bırakır, reddedildi; (c) açık bayrakla yalnız üst sınır
  üstündeki kayıtları tolere etmek — seçildi.
- Araya giren uygulanmamış göç bayrakla da reddedilir: eski ağaç yeni şema
  üzerinde yarım bir göç yürütmemeli. Yeni tanı kodu yok (C026).
- K-164 kataloğu (F001–F016) dil/tanı sürtünmeleridir; bu CLI göç işletimi
  sürtünmesi o sınıflardan biriyle örtüşmez, tekrar sayılmaz.

## K-403 — Yanıt ve yönlendirme rota gövdesini bitirir; ADR-178 (25 Kasım 2026)

- Kaynak: `urun-h` (ZeeMail) güvenlik denetimi, "Yüksek" (23.11, ürün
  `8888734`; repro `POST "/ayarlar/temsilci"`: yeniden doğrulama
  yönlendirmesine rağmen temsilci eylemi koştu), bağımsız dış incelemede
  yinelendi (25.11, ürün `89edf15`). Erken yönlendirmeyi yetki koruması olarak kullanan her
  Zee web uygulaması (filo dahil) aynı sınıfa açıktı.
- Seçenek (a) çalışma zamanı sonlandırma birincil düzeltme: koruma
  kalıbında yönlendirme `ise` bloğunun son cümlesidir, sonraki kod başka
  yolda erişilebilirdir; yalnız ulaşılamaz-kod tanısı (b) onu yakalamaz.
  (b) ikincil olarak S047'nin rota kipi oldu (yeni tanı kodu yok).
- Uygulama Ç000 (`programı bitir`) yayılım yolunu kullanır: Ç004 `Err`
  ile işlem çerçeveleri dahil yükselir, yalnız `web_istegini_calistir` olağan
  bitiş sayar. Eylem içinde yanıt zaten T044; eşzamanlı görevde nöbetçi
  sarmalanmaz (Ç öneki). Rota dışında bayrak kapalı.
- Önceki semantikte ikinci yanıt zaten etkisizdi; uyumluluk farkı yalnız ilk
  yanıttan sonraki yan etkilerdir. 37/6 895 vaka incelendi; bilinçli
  yanıt-sonrası mutation yok. K-403 kapandı.

## K-401 — Özet/dosya yanıtı 32 MiB, eylem dışında izsiz taşıma; ADR-167 eki (25 Kasım 2026)

- Kaynak `urun-h` ZM-F044 (ürün `eda6b33`): yerel birleşik derlemede 19 MiB
  ek çözülerek yazıldı, ardından taşıma, özet ve indirme 16 MiB'ta kaldı.
  K-395 günlüğündeki "yükleme/dosya yanıtı/özet 32 MiB reddedildi (ürün
  ihtiyacı yok)" kararı bu kanıtla özet ve dosya yanıtı için kaldırıldı;
  yükleme 16 MiB kalır.
- Taşıma hatası: K-347 eylem içi geri alma için içeriği kilit altında
  okumaya başlamıştı; eylem dışı taşıma da aynı izli yoldan geçip 16 MiB veri
  okuma sınırına çarpıyordu (K-347 öncesinde de içerik okunuyordu,
  `introduced_by` bilinmiyor). Silmedeki `eylem_yedekleri.is_empty()`
  ayrımı taşımaya da uygulandı.
- Dosya yanıtı zaten 16 KiB parçalarla akıyordu; tavanı yükseltmek bellek
  tepesini değiştirmez, testle örneklendi. K-372 bütçesi 32 MiB için ~266 sn.
- K-396 (bağlantıya base64 aktarım) master'da değil; kaynak tavanı K-396
  oturumunun kendi PR'ında 32 MiB'a hizalanır. GB-169. Dosya yanıtı tavanı
  artık sabit olduğundan `icerik_turu → kaynak_sinirlari` kenarı kalktı
  (katman fixture'ı güncellendi; temel → adaptör yönü değişmedi). K-401 kapandı.

## K-393 — C024 heap zarfı iadesi (24 Kasım 2026)

- Karşılaştırma v2 B4: kabarcık sıralama 1.000 öğe ve 700×5.000 işlem
  çağrısı ~15 MB RSS'te "~67 MB" C024. Kök neden: zarf yalnız düşüyordu
  (çerçeve, gezme kopyası, üzerine yazma, kapsam sonu kalıcı tüketim).
- Seçenekler: (a) yalnız tanı/spec dili — programlar yine iş miktarıyla
  düşer; (b) düşen değerin iadesi; (c) kopyaları saymamak — üst sınır
  sözünü bozar. Karar (b), ADR-171.
- Güvenlik: ölçü ≤ tüketim değişmezi; yerinde büyüme gerçek kapasite
  artışını tüketir, gezme geri yazımı artık tüketir, iade 64 MiB'a kırpılır.
  Çerçeve iadesi bütçe farkıyla değil ölçüyle (eşzamanlı görevler ortak
  bütçe paylaşır). Negatif testler canlı birikimin C024 ile durduğunu sınar.
- K-388 testleri geçici çöple değil canlı birikimle yenilemeyi sınar.
## K-398 — Parametre bağlama adı sözlük köküne; ZM-F030, ADR-175 (25 Kasım 2026)

- `urun-h` ZM-F030 iki kez geldi (`kalıbı`→`kalıb`, `metni`→`metn`); kullanıcı
  önerilen yolu onayladı: `zee-tr-1` çıktısı değil, bağlama adı seçimi.
- Önce ölçüm (K-367 yöntemi): aday kümeleri sözlük kökünü içeriyor; seçim
  aday kümesinden yapılabildiği için profil değişikliği gerekmedi.
- Kural ilk biçimiyle `-lı` sıfatlarını (`izinli`→`izinil`), geçmiş zaman
  bayraklarını (`bildirildi`→`bildirilt`) ve `kayb`→`kayp` gibi iki adımlı
  biçimleri bozuyordu; korpus ölçümüyle `l`/`m` sonlu kümeler, ünsüz sonrası
  `d` ve sonorant olmayan küme sonrası `b`/`c` dışarıda bırakıldı.
- Yüzlerce mevcut başvuru yumuşamış gövdeyi çıplak yazıyor (`belirtec`,
  `yoğunluğ`); uyumluluk yolu yalnız parametreye ve yalnız önceden A001 olan
  yazıma uygulanır. Sessiz anlam değişimi olabilecek tek durum (kökle
  yeniden atanmış parametreye eski yazım) A002 yapıldı.

## K-413 — Açılışta yayımlanmış DKIM anahtarı denetimi; ADR-174 §9 (26 Kasım 2026)

- Kullanıcı isteği; numara ve karar merkezden. Freeze sınıfı `correctness`
  (ZeeMail'de ayrı ZM kaydı yok); kanıt ADR-174 ve RFC-0044 B3.
- İlk merkez kararı uyuşmazlık ve boş `p=` için çıkış 2 idi. ZeeMail geri
  bildirimiyle değişti: çok kiracılı kurulumda `<s>._domainkey.<müşteri>`
  müşterinin DNS'indedir, çıkış 2 tek kiracının kaydıyla bütün dış postayı
  keserdi. Son karar: yalnız o anahtar devre dışı (imza C034
  `anahtar_dns_uyuşmuyor` / `anahtar_iptal`), `HATA:` satırı, süreç çalışır.
  Kayıt yok ve DNS hatası `UYARI:`, anahtar etkin. Zorunlu kip için `dkim_dns_denetimi` proje
  alanı açılmadı (core freeze altında minimal yüzey).
- `dns` bildirimi yoksa denetim atlanır: dil bildirilmemiş çözücüye sorgu
  atmaz. Yeni GB açılmadı: denetimin yokluğu güvenlik sınırı değil, sessiz
  yapılandırma hatasıdır.
- Eşleme ADR-177'nin `AcikAnahtar` ayrıştırıcısını yeniden kullanır; SPKI ve
  PKCS#1 `p=` aynı PKCS#1 gösterimine iner.
## K-411 — `dkim_imza_girdisi` ve `x509_spki` RC fuzz kapısında; ADR-174, ADR-173 (26 Kasım 2026)

- Kullanıcı isteğiyle (numara merkezden: K-411; K-397 kapalıydı) ADR-174'ün
  aday fuzz hedefi RC kapısına alındı: altıncı
  hedef. Workflow matrisleri (fuzz ve fuzz-rc), RC kampanya/kanıt betikleri,
  güvenlik kapısı ve korpus doğrulayıcı aynı hedef kümesini taşır.
- Kâhin bağımsız bir uygulama değil, değişmezlerdir: parça sınırı ve LF/CRLF
  seçiminden bağımsız gövde özeti, kâhin denetiminin kabul ettiği girdide
  tutarlı alanlar. Denetim `tests/ortak/dkim_ozellikleri.rs`'te ortak; stable
  korpus replay'i fuzz araç zinciri olmadan da çalışır.
- Kullanıcının ikinci isteğiyle ADR-173'ün `x509_spki` hedefi de eklendi
  (yedinci hedef). Kâhin, aynı X.690 DER kurallarını ayrı yazılmış referans
  okuyucuyla uygulayan diferansiyel karşılaştırmadır; yeni DER crate'i
  eklenmedi (tedarik yüzeyi). `max_len` 65537: 64 KiB sınırının bir bayt
  ötesi de denenir. Korpustaki sertifikalar openssl üretimi açık
  sertifikalardır, anahtarları silindi.
- Bu değişiklik compiler/src'ye dokunmaz; RC fuzz tarihçesine satır yazılmadı
  (koşu yok). Sonraki RC adayı yedi hedefin hepsini ister.

## K-416 — Gerçek alıcıda DKIM/DMARC kanıt yöntemi (26 Kasım 2026)

- Kullanıcı isteği; merkez kararı: yalnız runbook, kayıt biçimi ve
  `Authentication-Results` ayrıştırıcısı. İmzayı yeniden doğrulayan Zee
  programı eklenmedi (bağımsız doğrulama ZeeMail `disteslim-deneme`'de);
  asıl kanıt alıcının kendi başlığıdır.
- Açık depo sınırı: gerçek alan, seçici, alıcı adresi, IP ve Received
  zinciri açık depoya girmez; satır `.eml` SHA-256'sıyla özel depoya bağlanır.
- Yalnız en üstteki `Authentication-Results` sayılır: alttakiler gönderici
  ya da aradan gelmiş olabilir (RFC 8601 §5).
- Hizalama PSL'siz yaklaşıktır (aynı alan ya da alt alan); hüküm alıcının
  `dmarc=` sonucudur.

## K-397 Dilim 2 — DKIM imza ilkeli; RFC-0044 B3, ADR-174 (25 Kasım 2026)

- Kaynak ZM-F042 (ZeeMail `850d86b`, `zm-f042-yeniden-uretim.dil`): giden
  ileti imzasız çıkıyordu. K-390 B2 birleştikten sonra merkez "Dilim 2'ye
  başla" dedi (master 9481db7); numaralar ADR-174 ve GB-177.
- Kalıp K-390 ile anlaşılan son biçimdir ve doğrulama kalıbının aynasıdır:
  `VERİ verisi için AD özel anahtarıyla A olarak imzalamayı dene`. Ürün
  reproducer'ındaki ilk taslak biçim (`… için "<ad>" anahtarıyla rsa-sha256
  imzasını almayı dene`) ve `\r\n` sabiti aynada güncellendi.
- Kanonikleştirme host'a alınmadı (ürünün doğrulayıcısıyla tek kod). İmza
  kâhini önlemi girdi yapısı üzerinden kuruldu. Ek olarak `l=` yasağı,
  `i=` hizası, tek From ve tekil etiket istendi.
- Anahtar Zee'de credential adıyla anılır. Bildirim dışı ad
  `anahtar_bilinmiyor`, başka bir gizli değerle aynı ad P015 olur: imza
  kâhini TLS anahtarı üzerinde çalışmamalı.
- `zeroize` crate'i eklenmedi (tedarik yüzeyi). Tamponlar `fill(0)` ve
  `black_box` ile en iyi çabayla sıfırlanır; GB-177'te açık risk olarak
  kayıtlı.
- Merkez eki (aynı gün, ZM-F046): K-390 B2 ürün sonucunda 256 KiB üstü
  gövdenin `bh=`'si Metin ilkesiyle hesaplanamadı. İlk tarif "kanonik LF
  dosya" idi; ZeeMail'in gelen blok dosyası ham CRLF ve başlıklı olduğundan
  merkez B'yi seçti: `YOL dosyasının BAŞ baytından KİP kipinde dkim gövde
  özetini almayı dene`. Gövde kanonikleştirmesi (simple/relaxed) host'ta,
  başlık Zee'de (ADR-177 istisnası, ADR-174 §8). LF ve CRLF kabul, LF'siz
  CR ret; dosya dış veri olduğundan ret Sonucu, duruş değil.
- Anahtarlar test anında üretilir (Ed25519 ring, RSA openssl); depoda özel
  anahtar yoktur.

## K-397 — Giden TCP ve istemci STARTTLS; RFC-0044 B4a, ADR-173 (24 Kasım 2026)

- Kaynak `urun-h` (ZeeMail) giden teslim hizmeti `zeemail/disteslim`;
  ürün sürtünmeleri ZM-F041 (giden TCP + STARTTLS, bu dilim) ve ZM-F042
  (DKIM imzası, Dilim 2), ürün commit'i `850d86b`. Freeze sınıfı
  `dogfood-change`. İstemci TLS kalıbı ürün reproducer'ının birebir
  biçimidir: `bağlantıda TLS istemcisi başlatmayı dene "<ad>" ile`. Kullanıcı ZeeMail yüzeylerinin sırayla
  açılmasını onayladı; DNS/DKIM/teslim güvenliği bu sıradadır.
- RFC-0044 taslağındaki `smtp-teslim` yetkinliği açılmadı: tek outbound
  politika noktası (`ağ` + `ağ_hedefleri`) korunarak `tcp://` tam hedefi ve
  yalnız 25 kapısında joker seçildi. MTA-STS indirmesi mevcut HTTP
  istemcisinden geçer; tek ek dar `https://mta-sts.*` jokeridir.
- SSRF/yeniden bağlama çekirdek: tek çözümleme, biri bile izinsizse ret
  (HTTP istemcisiyle aynı fail-closed), IPv4-mapped her profilde ret,
  soket denetlenen `SocketAddr`'a.
- PKIX başarısızlığı el sıkışmayı kesmez (DANE-EE, fırsatçı TLS) ama
  açık alandır; el sıkışma imzası her durumda doğrulanır. Katı kip ayrı
  kalıp olarak açılmadı (ürün politikası alanı okur).
- Giden bağlantı durumu thread-local olduğundan her program koşusu kendi
  kapsamında başlar ve biter (aynı thread'de art arda `dene`/LSP/test
  koşusu sızıntısı uygulama sırasında yakalandı).
- B3 (DKIM imzası) ayrı dilim/PR: ADR-174, K-390 B2 doğrulayıcısıyla tek
  `ring` yüzeyi.

## K-402 — RFC-0043 Dilim 2: bellekteki metin ↔ bayt; ADR-167 eki (25 Kasım 2026)

- Kaynak `urun-h` ZM-F023 (dogfood-change). Mustafa'nın "Dilim 2'ye geç"
  kararıyla K-389 oturumunda açıldı. Ürün kanıtı ZeeMail oturumundan
  (ürün commit'i `23af030`, dosya/blob'lar `dogfood/urun-h/KOKEN.md`):
  ürün bayt sayımı, kod noktası ↔ harf ve base64'ü U+0000–04FF kod
  tablosuyla saf Zee'de yapıyor. Öncelik ürünün kendi sırası: (a) IMAP
  literal/yanıt oktet sayımı bloklayıcı ("Fatura 😀 hazır" 15, doğrusu 18),
  (d) RFC 2047 çözmede tablo dışı harf U+FFFD (güvenlik: taklit konu
  süzgece kör), (b) giden B kodlamasında `?` veri kaybı, (c) AUTH PLAIN
  çözümünde tablo dışı parola U+FFFD. Ürün AUTH PLAIN NUL'unu bayt düzeyinde
  ayırıyor; `kod noktası harfi`nin tüketicisi (d)'dir. (a)+(d) ile ürün kod
  tablosunu tümüyle kaldırabilir. K-164: F004 (CR kaçışı, S040) ile aynı
  sınıfa da değer — kaçışla yazılamayan karakter `kod noktası harfi` ile
  üretilir; kaçış grammar'ına dokunulmadı.
- Kapsam ürün kanıtıyla daraltıldı: RFC'deki onaltılık ↔ metin/base64,
  `onaltılıktan sha256 özeti`, `özetinin base64 hâli` ve `base64url` açılmadı;
  DKIM `bh=`/anahtar biçimleri K-390'ın host yüzeyinde. Bu kalemler RFC'de
  "açık" olarak duruyor, gerçekleşmiş gösterilmedi.
- Kelime: `hâli` yerine `karşılığı` (şapka ve `hal` çekimi belirsizliği),
  çözmede `çözümünü almayı dene`. Tek satır çözümü MIME'den katı: gömülü
  CR/LF de alfabe dışı (protokol alanında satır sonu kaçırma). Tek harf
  dışındaki `kod noktası` yakalanamaz C032 çalışma hatası; ters yön Sonuç.
- Saflık: yetkinlik yok, IO izi olayı yok (test: iz, sabit çıktılı programın
  iziyle birebir). Yeni `Ozellik` kolları `yorumlayici/metin_kodlama.rs` ve
  `ayristirici/ifade/metin_kodlama.rs` modüllerinde; `sha256 özeti` de oraya
  taşındı (satır bütçeleri). GB-178. K-402 kapandı.
## K-406 — Türlü metin yanıtı; ADR-163 eki (26 Kasım 2026)

- Kaynak: `urun-h` (ZeeMail) ZM-F048 (ürün `b75db4c`): takvim yayını
  bellekteki metin olduğundan `text/calendar` verilemiyordu; dosya yanıtı GET
  rotasında dosya yazmayı gerektirir (T045). Merkez onayı 26.11 09:05.
- Biçim yanıt cümlesinin kardeşidir (`… metnini "<tür>" türünde gönder`),
  yeni cümle türü değil: K-403 rota sonu, T044, yetkinlik ve lint olduğu gibi
  uygulanır. Tür literal (durum kodu gibi review'da exact) ve kapalı kaydın
  dar metin alt kümesi; HTML/SVG/betik kayıtta zaten yok, ikili türler ve
  imzalı Apple profili bilinçli dışarıda. Hata S037'ye öneriyle bağlandı.
- CRLF: niteleyici (`CRLF satır sonlarıyla`, üç kelime + normalleştirme
  semantiği) ve türe bağlı örtük normalleştirme reddedildi; gövde bayt bayt
  gider, CR'yi ürün K-402 `kod noktası harfi` ile üretir (en küçük yüzey).
- Önbellek izinli rotada da `no-store`: belirteçli takvim adresi paylaşılan
  önbelleğe girmemeli. K-406 kapandı.
## K-408 — Satırlı base64'ü dosyaya akışla ekleme; ADR-172 eki (26 Kasım 2026)

- Kaynak `urun-h` ZM-F049: ekli giden ileti imzasız gidiyor; gövde tek
  dosyada kurulamadığından ADR-174 §8 dosyadan `bh=` kullanılamıyor. Görev
  merkezden (K-396 kalıbının dosya hedefli aynası). Freeze sınıfı
  `dogfood-change`; K-164 sınıfı "yerleşik yüzey eksik".
- Ev: ADR-172 eki (yeni ADR değil): biçim, formül ve kodlayıcı A2d
  sözleşmesi; değişen yalnız hedef. Normatif metin spec/26 (dosya ↔
  kodlanmış içerik bölümü), çünkü ekleme modeli K-389 `eklemeyi dene`dir.
- Tavan: kaynak 32 MiB (görev), hedef toplamı 32 MiB (K-395 ekleme hedef
  tavanı ve ADR-174 §8 gövde özeti tavanıyla aynı). Etkin üst sınır ≈ 23,4
  MiB ham ek; ZeeMail 25 MB iletideki ~18 MB ek sığar. Hedef tavanını
  büyütmek reddedildi: 32 MiB üstü gövdenin `bh=`'si zaten alınamaz.
- Gerçekleme: önek kilit altında bağ izlemeden okunur (K-394), geçici
  dosyaya önek + 57·256 baytlık parçalarla kodlanmış akış, fsync, rename.
  `atomik_icerik_yaz` akışlı yazıcıya genellendi (davranış aynı).
  Kaynak bildirilen boydan kısa/uzun çıkarsa yayımlanmaz.
- Reddedilen: hedefin Metin olarak birleştirilmesi (C024), QP ve aralıklı
  dosya hedefi (ürün ihtiyacı yok), eylem içi geri alınabilir ekleme
  (K-389 çalışma dosyası modeli).
- Geçici numaralar K-408, GB-181 (GB-178…180 bekleyen PR'larda).

## K-410 — İç base64 yardımcılarının birleştirilmesi; ADR-083 eki (26 Kasım 2026)

- Mustafa'nın "base64 yardımcılarının birleştirilmesine geç" kararı
  (RFC-0043 Dilim 2 açık maddesi 5). Üç kopya kodlayıcı aynı çıktıyı
  verdiği için doğrudan `kodlama::base64_kodla`'ya bağlandı.
- Gizli değer çözücüsü kanonik olmayan dolgu bitlerini kabul ediyordu
  (`…Zh==` ile `…Zg==` aynı baytlar); merkezin istediği eşdeğerlik testi
  ikinci bir gevşekliği de buldu: ortada dolgulu birleşik dörtlüler
  (`Zg==Zg==`). Seçenek "davranışı aynen koru"
  (çözücü ayrı kalır) ile "katı çözücüye bağla" idi; Mustafa ikincisini
  seçti. Bu yüzden iş `maintenance` değil, güvenlik sıkılaştırmasıdır
  (spec/23 ZORUNLU madde, ADR-083 eki, GB-182). Zee'nin ürettiği her
  değer kanoniktir; ürün verisi etkilenmez.
- Katman: `guvenlik` temel, `kodlama` altyapıydı → ters kenar. `kodlama`
  hiçbir iç modüle bağımlı olmadığından `temel`e alındı; ADR-046 kuralları
  değişmedi, yeni SCC yok. K-408 (`kodlama.rs`/`main.rs` ekleme) ile bölge
  çakışması yok; birleştirme sırası merkezde. K-410 kapandı.

## K-414 — Satırlı base64 penceresi toplam ötesi; GB-183 (26 Kasım 2026)

- K-412 (`kodlama` fuzz hedefi) için yazılan sözleşme kâhininin "satırlı
  pencere bütün çıktının aynı dilimine eşit ve ham konum dosya içinde"
  değişmezi ilk üretilmiş girdilerde düştü: b = 55, konum = T = 78 →
  `ham_baslangic` 57. Kök neden K-396'nın pencere formülü: `bas = T` iken
  satır = ⌊T/78⌋, son satır tam 76 karakter ama 57'nin katı olmayan
  dosyada (b ≡ 55, 56 mod 57) bir sonraki satıra düşer.
- K-396 testi `(toplam, 10)` vakasını 200 baytlık dosyada sınıyordu
  (200 mod 57 = 29); kalan sınıfı denenmediği için kaçtı. Yeni testler
  57'ye göre dört kalan sınıfını kapsar.
- Ciddiyet: release sunucuda sarma sonrası çıktı kalanı 0 olduğundan dosya
  okunmaz ve bayt yazılmaz; panik yalnız debug ve hermetik yolda. Merkez
  tabanıyla `orta` (DoS sınıfı, bellek/veri sızıntısı yok). Merkez kararıyla
  K-412'den ayrı iş. K-414 kapandı.

## K-412 — `kodlama` fuzz hedefi RC kapısında (26 Kasım 2026)

- Mustafa'nın "kodlama fuzz hedefine geç" kararı; merkez RC kapsamına
  almayı istedi (ağdan gelen MIME/QP/AUTH girdisi). Workflow/RC betikleri
  #124 (K-411, yedi hedef) birleştikten sonra sekizinci hedef olarak.
- Kâhin için dış kitaplık (`base64` crate) düşünüldü, alınmadı: tedarik
  zinciri değişirdi ve RFC 4648'in "tek kanonik yazım" sözü kendi başına
  güçlü bir diferansiyel değişmezdir (kodla ∘ çöz = kimlik, katı çözücü
  yalnız kodlayıcının çıktısını kabul eder).
- Pencere değişmezi ilk üretilmiş girdilerde düştü → K-414 (ayrı iş,
  GB-183). Düzeltme olmadan kâhin geçmediği için K-412 K-414'ün üstündedir
  ve ondan sonra birleşir.
- Korpusun CRLF baytları anlamlıdır (MIME/QP); `* text=auto eol=lf`
  normalleştirmesi tohumları bozacağından `.gitattributes`'ta ikili.
  Nightly RC kampanyası bu işte koşulmadı. K-412 kapandı.

## K-364 — RFC-0040 depo içi reproducer'ları; ZM-F027, ZM-F050 (26 Kasım 2026)

- Ürün sahibi kararı (26 Kasım): önce reproducer, alt RFC kararı sonra
  (büyük olasılıkla V1 sonrası). `urun-h` (ZeeMail) on iki vakayı ürün
  commit'i `a39356ded33f0058aacaa0f3e93bd685c745a6ce` (vakaların eklendiği
  `ef71d39faf79a7ff15ecb4af2fae3f351eb2a270`) ile verdi; dosyalar birebir
  alındı, köken `dogfood/urun-h/dav-reproducer.md`.
- RFC-0040 A/B/C/E/F dokuz vaka ve ZM-F027 tek dosyalı `denetle` vakasıdır;
  ürün kökü politikasıyla vakanın kendi `proje.dil`'indeki tanıyı verir
  (S036, S015, S037, T050, T060, T062). Ürün `proje.dil`'i genişletilmedi.
  ZM-F050 iki vaka proje bildirimi tanısıdır (P015); tek dosya derlemesiyle
  temsil edilemediğinden `proje` kipi `basarisiz` beklentisini kabul eder
  (tanı kodu proje yükleyicisinden ya da ürün politikasından); başarılı proje
  vakası eskisi gibi testlerini koşar.
- **K-164 karşılaştırması:** RFC-0040 vakaları ve ZM-F027 “web adaptörü
  yüzeyi eksik” sınıfıdır (ZM-F022, ZM-F033, ZM-F048 ile aynı üründe
  tekrar; ikinci ürün yok, yeni backlog maddesi açılmadı; tasarım maddesi
  K-364). ZM-F050 (DKIM anahtar tavanı ve credential tekilliği) tek üründe,
  K-164 karşılığı yok.
- **Kaynak işi eşlemesi:** RFC-0040 vakaları K-364; ZM-F050 tavan ve
  tekilliği koyan K-397 (Dilim 2, ADR-174); ZM-F027 için ayrı K-işi yok, ürün
  kaydı K-355 (yeni K numarası açılmadı). T050/T060/T062 bilinçli güvenlik
  sınırlarıdır; reproducer onları gevşetme kararı değildir.
- Compiler, grammar, tanı, CLI ve dil::api::v1 değişmedi. K-364 açık kalır.

## K-390 — B2a/B2c/B2d ürün Zee'de çözdü, dil yüzeyi açılmadı (27 Kasım 2026)

- `urun-h` (ZeeMail, ürün commit'i `a39356ded33f0058aacaa0f3e93bd685c745a6ce`)
  merkez sorusuna üç aşamanın tamamen Zee kodunda çözüldüğünü bildirdi;
  merkez ürün kaynağında A-R temizliği, SPF sorgu/void sınırı ve DMARC
  kurumsal alan kullanımını okuyarak doğruladı.
- Core freeze (K-160A/ADR-059): gerçek ürün ihtiyacı kalmayan aşama
  açılmaz. B2a/B2c/B2d dil yüzeyi gerektirmeden kapandı; B2e açık.
- ZM-F050: ürün 16 DKIM anahtarı tavanının bugün yettiğini, veritabanından
  alan kümesinin çok kiracılı barındırma gelene dek gerçek ihtiyaç
  olmadığını bildirdi; V1 için acil değil, K-397 kaydı değişmedi.
- Compiler, grammar, tanı, CLI ve dil::api::v1 değişmedi.

## K-418 — `psl` fuzz hedefi (27 Kasım 2026)

- K-390 açık maddesinin PSL kısmı; GB-174'teki "psl fuzz hedefi yok"
  cümlesi. Güvenilmez girdi e-posta başlığından gelen alan adıdır;
  kurumsal alan hatası DMARC hizalamasını atlatır.
- Kâhin için dış PSL kitaplığı (`publicsuffix`, `psl` crate) düşünüldü,
  alınmadı: tedarik zinciri değişirdi ve kitaplıkların joker/istisna ve
  geçersiz ad seçimleri modülün belgelenmiş sözleşmesinden (spec/31 §2;
  `*.x` adın kendisi `x` iken `x` kamu son ekidir; LDH + alt çizgi) farklı
  olabilir. Bunun yerine kural listesinde etiket etiket yürüyen naif
  referans ve sözleşme değişmezleri seçildi (K-412 ile aynı yaklaşım).
- DKIM anahtarı tarafının K-411 `x509_spki` ile kapandığı varsayımı
  doğrulanınca yanlış çıktı: `x509_spki` TLS sertifika yürüyücüsünü,
  DKIM `p=` ise `dkim_kripto`'nun ayrı DER okuyucusunu kullanır. Madde
  K-390'da açık kalır.
- RC kapısına alınmadı (kullanıcı kararı gerekir); yalnız günlük
  `fuzz.yml` ve belgeler. Yerel nightly koşusu bulgu vermedi. K-418 kapandı.
## K-419 — `dkim_anahtari` fuzz hedefi ve RSA bileşen denetimi (27 Kasım 2026)

- K-390 açık maddesinin DKIM anahtarı kısmı; K-418 incelemesi `x509_spki`
  hedefinin DKIM `p=` okuyucusunu kapsamadığını doğrulamıştı.
- Kâhin için dış DER/RSA kitaplığı (`der`, `spki`, `rsa` crate) düşünüldü,
  alınmadı: tedarik zinciri değişirdi. ring açık anahtar ayrıştırmasını
  dışarı vermez (yanlış imzada ayrıştırma hatası ile imza hatası aynı
  `Unspecified`). Bunun yerine ayrı yazılmış X.690 referans okuyucusu ve
  ring 0.17.14 kaynağından alınan RSA bileşen kabulü (pozitif en kısa
  INTEGER, tek modül, tek ve 3 ≤ e ≤ 2^33 − 1 üs) referansa yazıldı.
- Bulgu (GB-184, düşük): üretim okuyucusu üssü yalnız boş olmamakla
  sınıyordu; ring'in çözemediği anahtar kabul edilip doğru imza sessizce
  `yanlış` dönüyordu. Doğruluk/sınıflama hatası: spec/31 §3 çözülemeyen
  anahtarı `anahtar_bozuk` sayar. DMARC sonucu değişmez. Düzeltme aynı
  PR'da, `rsa_acik_anahtari` ring kabulüne hizalandı; regresyon
  `dkim-anahtari-kanonik-olmayan-us`.
- RC kapısına alınmadı (kullanıcı kararı gerekir); yalnız günlük
  `fuzz.yml` ve belgeler. Düzeltilmiş kodda yerel nightly koşusu bulgu
  vermedi. K-419 kapandı.

## RC fuzz kapısı on hedef: `psl` ve `dkim_anahtari` (K-418, K-419; 27 Kasım 2026)

- Kullanıcı kararı (27 Kasım 2026): K-418 ve K-419'un "RC kapısına alınması
  ayrı karar" maddesi kapandı; iki hedef RC fuzz kapısına alındı, kapı sekiz
  hedeften ona çıktı. İki hedef 27 Kasım gecelik `fuzz.yml` koşusunda
  (`4669726a`) yeşildi. Yeni K numarası açılmadı.
- `fuzz-rc.yml` matrisi gecelik matrisle hedef ve `max_len` bakımından
  birebir oldu (`psl` 16384, `dkim_anahtari` 4097); `fuzz_korpusu_testi`
  iki matrisi, `rc-kampanyasi.py`/`rc-kaniti.py` hedef/`max_len` kayıtlarını
  ve `guvenlik-kapisi.sh` listesini birlikte denetler.
- Kural geriye dönük değildir. Her RC kanıtı kendi exact kaynak commit'indeki
  kapıyla doğrulanır; tarihçedeki dört/yedi/sekiz hedefli satırlar (ör.
  `106d939c`) geçerli kalır. Dış pakette kural sürümü içeridedir:
  `zee-local-asan-miri-campaign-2` + `target_policy: zee-rc-fuzz-hedefleri-10`
  + sıralı `target_set`. Alanı olmayan `campaign-1` paketi yeni
  doğrulayıcıda yeniden yargılanmaz, ayrı iletiyle reddedilir. Alternatif
  (yeni doğrulayıcının eski sekiz hedefli kuralı da tanıması) seçilmedi:
  paket exact kaynak SHA'sına bağlı olduğundan eski paket yeni kaynakta
  zaten geçemez, iki kural tek betikte yalnız saldırı yüzeyi büyütürdü.
- On hedefli RC kampanyası bu değişiklikte koşulmadı; compiler/src
  değişmedi.

## K-420 — v1.0.0-rc.2 sürüm adayı (27 Kasım 2026)

- Proje sahibi kararı (27.11 16:35): sürüm etiketi, RC kapısını on hedefe
  çıkarma, RFC-0040 alt RFC'si ve birleşmiş dal temizliği sırayla.
- Etiket S=`106d939cf6ff8a64d01873fabae3f88afd327726` (K-419/GB-184 dahil).
  RC kanıtı S'de koşan 8 hedefli kampanyadan `rc-kaniti.py export` ile dış
  paket olarak alındı; `--surum-adayi --rc-kanit` aynı temiz S'de exit 0.
  Bu belge commit'i E'dir; E etiketlenebilir kaynak sayılmaz (ADR-124).
- Cargo sürümü `1.0.0-dev` kalır: tireli aday etiketleri `uyumluluk_testi`
  sürüm sıralamasına girmez (rc.1 ile aynı).
- `surum-adayi` 46011821702 yeşil, ön-sürüm yayımlandı. Windows
  `dil` etiket koşusundaki tek kilit zaman aşımı yavaş disk kaynaklı;
  aynı kaynak master koşusunda (45960022504) yeşil.

## K-364 — RFC-0040 ilk alt RFC taslağı: RFC-0047 (27 Kasım 2026)

- Proje sahibi 27 Kasım 2026 16:35'te “RFC-0040 alt RFC'si”nin açılmasını
  onayladı (26 Kasım “önce reproducer” kararının devamı). Onay taslak
  içindir; uygulama ayrı `dogfood-change` beyanı, ADR, spec, test ve proje
  sahibi kararı ister.
- [RFC-0047](../rfcs/0047-dav-istemci-rotasi-ilk-dilim.md) ürün H'nin “en
  küçük çalışan uç” notunu tasarlar: açık `dav istemcisi gerekli` sınıfı
  (aday), PROPFIND/REPORT salt okuma yöntemleri, 405 + `Allow` ve 501, kapalı
  `Depth`/`If-Match`/`If-None-Match` okuma (güven başlıkları Zee'ye kapalı),
  DAV rotasında ham gövde (64 KiB, yöntem başına tür, CRLF dönüştürülmez),
  türlü yanıt + durum (207) ve `text/vcard`, ETag, çerezsiz Basic + HMAC'li
  uygulama parolası (40 bit arama öneki + 160 bit gizli kısım; Zee arar,
  çalışma zamanı sabit zamanlı karşılaştırır), ayrı başarısız/başarılı DAV
  kovaları; Argon2id kovası DAV'da hiç tetiklenmez.
- **Sıra sapması:** RFC-0040 madde 4 “E+F+A önce” diyordu. Ürün
  reproducer'ları (`rfc0040-b-depth-basligi`, `rfc0040-c-207-xml`,
  `rfc0040-c-etag-basligi`, `rfc0040-f-put-makine`) bu kesitin tek başına
  istemci kuramadığını gösterdi; gerekçe RFC-0047'de, uygulama ADR'sine
  taşınacak. D (XML ağacı) ve G (well-known) sonraki alt RFC'de; ertelemek
  XXE yüzeyi açmaz çünkü dil XML ayrıştırmaz (ADR-179 AÇIK).
- **Korpus etkisi (uygulama sonrası):** yalnız `rfc0040-c-207-xml`
  başarılıya döner; öteki sekiz vaka bilinçli sınır olarak ret kalır (bazısının
  tanısı değişir) ve her biri ürün kaynağından çözüm vakası alır.
- ZM-F027 (istemci IP'si) ve ZM-F050 (DKIM tavanı) kapsam dışı: ilki ADR-036
  modeliyle ayrı web adaptörü RFC'si (ürün kaydı K-355), ikincisi K-397/ADR-174.
- Yeni K numarası, ADR, spec maddesi, tanı, K-167 satırı ve `docs/surumler.md`
  kaydı yok: kullanıcıya görünen dil değişikliği yoktur. K-364 açık kalır.

## K-364 — RFC-0047 açık sorularına ürün görüşü (27 Kasım 2026)

- `urun-h` (ZeeMail) RFC-0047'nin on üç açık sorusunun tamamına görüş verdi
  (12 ilk uygulama diliminde ölçülecek); RFC'ye "Ürün görüşü" alt bölümü olarak eklendi. Karar değildir;
  uygulama ADR'si kabul ya da gerekçeli retle kapatır. Uygulama yok, dil
  davranışı değişmedi.

## K-364 — RFC-0047 dilim A uygulandı: 405 + `Allow`, 501, durumlu türlü yanıt (28 Kasım 2026)

- Proje sahibi 28 Kasım 2026'da “RFC-0047 ilk dilimini uygula” kararını
  verdi. Uygulama `dogfood-change` (ürün `urun-h`, K-364) olarak dört PR'a
  bölündü; sıra ve on üç açık sorunun kapanışı
  [ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md)'dedir. Kimlik
  olmadan CSRF'siz sınıf açılamayacağı ve başlık/ETag sınıfa bağlı olduğu
  için sıra A → B (uygulama parolası) → C (sınıf + kimlik) → D (başlık, ham
  gövde, ETag) oldu.
- Dilim A: durumlu türlü yanıt (her rota, kapalı dokuz durum, aksi S037),
  `text/vcard`, her rotada 405 + `Allow`, kayıt dışı yönteme 501, kanonik
  durum satırları ve gövdesiz 204. IO izi `turlu_durumlu_yanit_gonder`; 405
  olayı değişmedi. GB-185. `rfc0040-c-207-xml` başarılıya döndü; öteki sekiz
  vaka dilim C/D'ye kadar bugünkü tanılarıyla kalır.
- Ürün kilitleri ADR'ye bağlandı: kullanıcı adı ASCII küçük harfe katlanır,
  HMAC anahtarı ayrı credential ve döndürme kayda bağlı, PUT 1 MiB / REPORT
  ve PROPFIND 256 KiB, üretimde ayrı DAV origin'i, `If-Match`/`If-None-Match`
  `Liste<Metin>` (`*` ayrı değer), `--deneysel-web`'de Basic yalnız loopback,
  `Sec-Fetch-Site: cross-site` reddi, salt okuma ilk uygulamada, 405 + `Allow`
  her rotada.

## K-364 — RFC-0047 dilim B uygulandı: uygulama parolası ilkeli (28 Kasım 2026)

- Merkez dilim sırasını kabul etti; B, #149'un dalı üstüne kuruldu.
- `yeni uygulama parolası` (`zua1-` + 40 bit önek + 160 bit gizli; özet
  `zuah1:<kimlik>:` HMAC-SHA256) yalnız oturumlu/yetkili durum değiştiren
  rotada ya da rota dışı kodda (T063). IO izi kaydı açıkken üretim yok.
- RFC-0047'nin tek alanlı anahtar adayı döndürmeyi taşımadığından
  `uygulama_parolası_anahtarları "<kimlik> <credential>"` listesi seçildi;
  ilki etkin, eski anahtarlar kayıt kaldıkça tutulur (ürün görüşü, soru 2).
- Doğrulama kitaplığı (biçim kapısı, sabit zamanlı özet, sahte karşılaştırma,
  katı Basic, ASCII katlama) bağımlılıksız; DAV kimlik kararına C'de bağlanır.
  `dav_kimlik_çözücüsü` bildirimi kullanan sınıfla birlikte C'ye alındı. GB-186.

## K-421 — HEAD, GET rotasını örtük kullanır (28 Kasım 2026)

- Merkez bildirimi: #149 (RFC-0047 dilim A) yayıldıktan sonra on bir sitede
  GET rotalarına HEAD isteği 405 + `Allow: GET` aldı; filo 106d939'a geri
  alındı. İnceleme: #149 öncesinde de açık HEAD rotası yazılmamış yolda HEAD
  405 alıyordu (`Allow`'suz); dilim A durum satırını ve `Allow`'u ekleyerek
  durumu görünür kıldı, sağlık denetimleri düştü.
- Düzeltme (semantic-bugfix): RFC 9110 §9.3.2 uyarınca açık HEAD rotası
  olmayan yolda HEAD, GET rotasıyla eşleşir; gerçek adaptör gövdeyi yazmaz,
  açık HEAD rotası önceliklidir, `Allow` GET varken HEAD'i anar. GET rotası
  salt okumadır (T045), örtük çalıştırma yeni etki açmaz. Regresyon vakası
  `regression/security/head-get-ortuk.dil`; GB-185 sınırı güncellendi.

## K-364 — RFC-0047 dilim C uygulandı: DAV istemci rotası (28 Kasım 2026)

- `dav istemcisi gerekli` sınıfı, PROPFIND/REPORT ve T064–T067 açıldı;
  `rfc0040-a-propfind`/`rfc0040-a-report` S036 → T064 (bilinçli ret; çözüm
  vakaları dilim D'de ürün kaynağından alınacak).
- Kimlik rota öncesi: native adaptör Basic'i çözer, gizli kısmı tutar;
  yorumlayıcı çözücüyü önbelleksiz çağırır, özet sabit zamanlı, kullanıcı ASCII
  katlanmış; kovalar (aday eşikler 10/30/600 per 60 sn) ve salt okuma.
- CSRF/Origin muafiyeti yalnız bu sınıfta; `Sec-Fetch-Site: cross-site` ve
  yabancı Origin 403; üretimde ayrı `dav_kökeni` zorunlu; OPTIONS otomatik.
  GB-187.

## K-364 — RFC-0047 dilim D uygulandı; RFC-0047 kabul, uygulandı (28 Kasım 2026)

- `isteğin "<ad>" başlığı` (Depth → Metin, If-Match/If-None-Match →
  Liste<Metin>), S051/S052/T068; ham DAV gövdesi (PUT 1 MiB, REPORT/PROPFIND
  256 KiB, içerik türü 415); ETag cümlesi (S053/T069, güçlü etiket, C022).
- Korpus: `rfc0040-b-depth-basligi` T068, `rfc0040-c-etag-basligi` T069,
  `rfc0040-e-basic-kimlik` S052; dokuz vakanın hepsi beklenen sonucunda.
  Çözüm vakaları ZeeMail'den istendi (ürün provenance'ı gelince eklenir).
- D dalı #152 birleşmeden onun üstüne kuruldu (B'deki gibi); birleşince
  master merge ile alınır. GB-188.

## K-422 — Veri kökü `protected_hardlinks` izin hatası ve tek-bağ yazımı (28 Kasım 2026)

- Ürün H bildirimi (ZM-F051): `sudo -u zeemail-smtp env ZEEMAIL_VERI_KOKU=…
  dil çalıştır .` Ubuntu 22.04'te C013 "`fs.protected_hardlinks` okunamadı
  (/proc bağlı değil)" verdi; dosya orada `0600 root`, 24.04'te `0644`. Ekli
  gelen ileti saklanamıyordu (452). Kök neden K-394'ten (77cf4c78) beri her
  okuma hatasının aynı retle karşılanması.
- İnceleme: çekirdek korumasının kapattığı tehdit eş hizmetin paylaşılan
  klasöre dış dosyayı sert bağlamasıdır. Okuyucu tanıtıcıda tek bağ istiyordu;
  yazarın iç okumaları (ekleme, çözerek/base64 ekleme, eylem yedeği,
  taşıma/silme izi, EXDEV kopyası) ve metadata kaynağı istemiyordu — bağlı
  içerik tek bağlı yeni dosyaya aklanabilirdi (RFC-0045'te macOS kalan riski).
  Yalnız izni kaldırmak bu yolu Linux'ta da açardı.
- Düzeltme (semantic-bugfix, correctness/security): okuma sonucu ayrılır (`0`
  ve ENOENT/ENOTDIR ayrı iletiyle ret, başka hata gerçek nedenle ret,
  EACCES/EPERM bilinmiyor kipinde kabul); `veri:` yazımları
  `kalici_dosya::tek_bag_kipinde` altında koşar ve her içerik okuyan açılış
  tanıtıcıda tek sert bağ ister; kilit ayrıca bloklamaz ve normal dosya
  ister. İzsiz silme yalnız dizin girdisini kaldırır (serbest). Proje
  dosyası yazımı değişmez. Testler `/proc` yerine enjekte okuma sonucu
  kullanır. Regresyon vakası `regression/security/veri-koku-sert-bag-ekleme.dil`
  (yeni `native-veri-koku-sert-bag` kipi); ADR-170 eki, RFC-0045 T11, GB-189.

## K-431 — pin-project-lite 0.2.19, yank'lenen sürüm (4 Aralık 2026)

- cargo-deny `yanked` denetimi 0.2.17'nin yank'lenmesiyle bütün dallarda
  kırıldı. compiler ve fuzz kilitlerinde yalnız `cargo update -p
  pin-project-lite --precise 0.2.19`; ignore yok. Hata makro ayrıştırıcısında
  (soundness; RustSec duyurusu yok), paket yalnız geçişli ve 0.2.19 ağacı
  derliyor; GB açılmadı. #159 (K-424) dalına ayrı commit olarak eklendi
  (K-427 emsali).

## K-427 — RUSTSEC-2026-0620 curve25519-dalek 5.1.0 (30 Kasım 2026)

- cargo-deny advisories adımı yeni duyuruyla bütün dallarda kırıldı.
  compiler ve fuzz kilitlerinde `cargo update -p curve25519-dalek` (5.0.0 →
  5.1.0); ignore yok. AVX-512 arka ucu zee'de etkin değil (cfg/target-cpu
  yok), davranış değişmez. GB-190. #154 (K-422) dalına ayrı commit olarak
  eklendi; GB sırası çakışmasın diye ayrı PR açılmadı.

## K-426 — K-423 ham kopyasında eylem sınırı

- ZM-F054 yerel örneği ve 16 MiB tavanı ile destek.
- Eylemde baytlar mevcut dosya geri alma kaydına alınır.
- K-423 yetkileri, tek-link okuma ve hedefi ezmeden yayın korunur.
- master birleştirmesi (30 Kasım 2026): dalın GB-188/189 kayıtları master'daki
  dilim D (GB-188) ve K-422 (GB-189) ile çakıştığından GB-191 (K-423) ve
  GB-192 (K-426) oldu. K-422 tek-bağ kipi ham kopya yazıcısında
  kendiliğinden açılır; sert bağlı kilit/kaynak C013, hedef no-clobber,
  geri çekme yalnız dizin girdisi. Proje sahibi onayı 30.11 16:05.

## K-428 — Yanıt beklerken bekleyen çıktının boşaltılması, ZM-F056 (2 Aralık 2026)

- Ürün H bildirimi (ZM-F056, üretim posta sunucusu, Ubuntu 24.04, MX RTT ~180 ms):
  STARTTLS sonrası DATA'da ~880 KB ileti satır yazımı ve satırlı base64
  aktarımıyla gönderilirken yazım yarıda kaldı; `ss` kuyruğu boş, `strace`
  yalnız `poll([{fd, POLLIN}], 1, 250)`, beş dakika sonra
  `baglanti_koptu 354`. Yerel alıcıda (RTT ≈ 0) sorun yok.
- Kök neden: yazma/aktarım son parça sokete sığmasa da döner, kalan bayt
  rustls kaydında ya da düz giden tamponda kalır. Scheduler'sız
  engelleyici bekleme (`engelle`, K-381'den) okuma beklerken yalnız `POLLIN`
  istiyor ve yalnız dolduruyordu; reaktör `ilgi()` düz tamponu saymıyordu.
  Üretim yoluna K-397 giden bağlantısıyla (ad84995) çıktı.
- Düzeltme (semantic-bugfix, correctness): bekleyen çıktı varken her bekleme
  POLLOUT da ister; hazırlıkta önce boşaltılır (hata → kırık), okuma
  bekleniyorsa ve soket okunabilirse doldurulur. Yalnız yazılabilirlik okuma
  görevini uyandırmaz; süreler değişmez. Her okuma başında ayrı boşaltma
  reddedildi (bekleme yolu yeterli, tek başına yetersiz). spec/12 yeni
  ZORUNLU madde, ADR-173 eki. Regresyon vakası
  `regression/runtime/giden-tls-geri-basinc-bosaltma.dil` (yeni
  `native-giden-geri-basinc` kipi); düzeltme öncesi `yanıt hatası:
  zaman_aşımı`. Güvenlik sınırı değişmediği için GB kaydı yok.

## K-429 — Çevrimdışı playground gömülü wasm'ının bozulması (2 Aralık 2026)

- Bulgu: `playground/zee-playground.html` `WASM_B64` (1 547 580 karakter)
  içinde 36 geçersiz karakter; tarayıcı `atob` InvalidCharacterError ile
  reddediyor, v1.0.0-rc.2 dahil çevrimdışı playground açılmıyor. Canlı
  zeedili.com playground'u ayrı `dil.wasm` kullandığı için etkilenmedi.
- Kök neden: K-214/K-215 tarihçe anonimleştirmesindeki metin değişimi NUL
  içermeyen her blob'a uygulandı; base64 dizisindeki rastlantısal kısa
  terim eşleşmeleri anonim etiketle değişti. İkili `dil.wasm` NUL taşıdığı
  için atlandı. `git log -S` ilk üretimden (K-039) son üretime (K-143) her
  sürümde bozulmayı gösterir; tarihçe yeniden yazımıyla tutarlı. Bugün
  hiçbir CI/kanca içerik değiştirmez; denetleyici salt okurdur.
- Yeniden üretim: `playground/olustur.sh`, güncel master, `1.0.0-dev`, ABI 3.
  Aynı kaynakta `lib.rs` dokunup iki derleme: wasm SHA-256 eş (deterministik).
- Kalıcı kapı: `playground_testi` katı RFC 4648 çözer, `\0asm` başlığı,
  `dil_abi_surumu` gövdesinin döndürdüğü sabit = `DIL_ABI_SURUMU` (gömülü ve
  site wasm'ı), şablon/motor host koşulu, gerekli export'lar, şablon
  birebirliği ve Cargo sürümü eşliği. Bozuk dosyada bayt 191540'ta kırmızı.
  Faz matrisi seçicisi `test|playground_testi` aynı; yeni faz ilişkisi yok.
- Açık depo kapısı: rastgele 2,4 MB base64 örneklerinin 5'te 4'ü kısa terim
  kurallarına takıldı; yeni dosya şans eseri geçti. Seçenekler: yol istisnası
  (tarihçe taramasında yol yok, reddedildi), wasm'ı ayrı dosyaya taşımak
  (çift tıkla açılan tek dosya sözü bozulur, reddedildi), içerikten doğrulanan
  `\0asm` base64 literal'ini ikili sayma (seçildi; ikili dosya kuralıyla aynı
  sınır, GB-193). Literal dışı metin ve wasm olmayan literal taranır.
- Regression korpusu: derleyici hatası değil, üretilmiş artefakt bozulması;
  `compiler/src` değişmedi, beyan/regression kaydı gerekmez.
- RC2 etiketi değiştirilmez; geçici yol canlı playground ya da yerel üretim.

## K-430 — Blok birimi adım bütçesi blok boyuyla ölçeklenir, ZM-F057 (2 Aralık 2026)

- Ürün H bildirimi (ZM-F057, üretim posta sunucusu; K-426 ve K-428
  derleyicilerinde aynı): DATA bloğu sonrası saf Zee QP/base64 + UTF-8
  çözümü ~40–50 KB kodlanmış Türkçe HTML gövdede `C023 satır 1` ile
  bağlantıyı kapatıyor; yeniden denemeler aynı yerde düşüyor. Yerel ölçüm:
  300 paragraf QP 53 KB ve base64 45 KB koptu, 8bit 33 KB ve ASCII 55 KB
  geçti. Ürünün metin sınırı 256 KB.
- Kök neden doğrulandı: `yorumlayici/baglanti.rs` `blok_al` başarıda
  `calistirma_butcesini_yenile()` ile sabit 10 M adım kuruyordu (K-388);
  `C023 satır 1` adım sayacının sabit satır argümanıdır. Gerçek dil süreciyle
  ~880 KB QP gövde düzeltme öncesi stderr'de aynı ileti ile kapandı.
- Düzeltme (ürünün 1. seçeneği): başarılı blok birimi
  `10 M + 1024 × bayt` adım; pay `KaynakSinirlari::blok_bayti_adimi`
  profil sabiti, u128 doymalı. Başarısız blok, satır/bayt okuması
  (satır sınırı ≤ 64 KiB, taban yeterli), heap/çıktı ve web isteği
  (gövde 64/256 KiB, ayrı iş) değişmedi; kapsam bilinçli dar.
- N ölçümü: depo içi üç geçişli başvuru çözücüsü yakma eşiği ikili
  aramasıyla 18,1 adım/kodlanmış bayt (35 230 baytlık Türkçe QP'de
  637 161 adım); ürünün gözlenen alt sınırı ~190 (QP) / ~220 (base64).
  1024 ≈ 4,6 kat pay; 256 KB metin (~410 KB QP) için ~430 M adım. Yayın
  derlemesinde basit döngü ~0,6 µs/adım.
- DoS: pay yalnız dosyaya alınmış bayttan; blok `bağlantı_blok_sınırı`
  (≤ 1 GiB) ve `boşta + bayt/64 KiB/sn` süresiyle sınırlı, görev
  `bağlantı_ömrü` ile; küçük blokta sonsuz döngü C023. GB-194.
- `proje.dil` ile adım yükseltme mekanizması yok; yeni alan dil yüzeyi
  olduğundan açılmadı. Yerleşik bellek içi QP/base64 → Metin çözücüsü
  (ürünün 2. seçeneği) yeni kalıp/intrinsic ister; RFC-0043 çizgisinde ayrı
  RFC ve gerçek ürün kanıtıyla değerlendirilmeli.

## K-581 — Çıkarımlı Ondalık parametre genişlemiyordu (26 Aralık 2026)

- Çözümleyici, çıkarımlı parametrenin nihai Ondalık türünü parametreye yazar;
  yürütme açık imzayla aynı genişletmeyi uygular. Spec/04 zaten böyleydi.

## K-582 — Denetimden geçen üç program C000 veriyordu (26 Aralık 2026)

- Sahip kararı: değer dönmeden bitebilen çıkarımlı işlem derlemede
  reddedilmez, çünkü o yola düşmeyen programlar bugün çalışıyor. Değeri
  beklenen çağrı C036 verir.
- Sabit hedefli `artır`/`azalt` T006, `test` bloğunda ham gövde T062 olur;
  ikisi çalıştığı anda zaten C000 veriyordu.

## K-584 — Ondalık bölme hızlandı (26 Aralık 2026)

- Sonuç aynıdır; birim sınaması 4.000 bölmeyi yalın tanımla karşılaştırır.
