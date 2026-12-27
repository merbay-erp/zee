# RFC-0055 — Sayısal altyapı: ikilik kayan nokta, tipli diziler ve sayısal ilkeller

- **Durum:** **taslak; Dilim A geliştirme hattında gerçeklendi** (K-588,
  26 Aralık 2026; [ADR-195](../adr/195-ikilik-kayan-nokta.md),
  [spec/32](../spec/32-ikilik-kayan-nokta.md)). Proje sahibi on üç kararı verdi
  ([Kararlar](#kararlar)). Dilim B ve sonrasının türleri, işlevleri ve
  yazımları derleyicide yoktur. Core freeze
  ([ADR-059](../adr/059-paket-sahipligi-ve-core-freeze.md)) sürüyor. Uygulama
  sırasını proje sahibi ayrıca belirler.
- **Tarih:** 23 Aralık 2026; kararlar 25 Aralık 2026
- **İş:** Dilim A: K-588, ürün M (`urun-m`). Ön koşul (ürün kaydı ve reproducer)
  26 Aralık 2026'da tamamlandı; derleyici gerçeklemesi aynı gün yazıldı. Öbür
  dilimlerin K numarası yok.
- **İlgili belgeler:** [ADR-029](../adr/029-ondalik-binary-float-siniri.md),
  [spec/16](../spec/16-keyfi-hassasiyetli-ondalik.md),
  [spec/22](../spec/22-deterministik-io-profili.md),
  [spec/24](../spec/24-kaynak-guvenlik-profili.md),
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md),
  [RFC-0050](0050-sinirli-baytlar.md), [RFC-0053](0053-sinirli-bayt-gc.md),
  [ADR-059](../adr/059-paket-sahipligi-ve-core-freeze.md) (core freeze)
- **Kaynak:** proje sahibinin 22 Aralık 2026 kurucu kararı ve bir ürünün
  sayısal altyapı talebi.
- **Freeze sınıfı:** dilim başına `dogfood-change`. Bkz.
  [Freeze yolu](#freeze-yolu).

## Özet

Zee'nin tek kesirli sayı türü keyfî hassasiyetli `Ondalık`tır ve ADR-029
ikilik kayan noktayı kullanıcı türü olarak yasaklar. Bu RFC yasağı kontrollü
biçimde daraltır: `Ondalık`ın semantiği ve geriye dönük uyumluluk aynen
kalır; yanına IEEE 754 binary32 ve binary64 türleri, sabit öğe türlü bitişik
diziler, yedi matematik işlevi, durumu açık bir rastgele sayı üreteci ve
küçük uçlu ikili okuma/yazma eklenir. Yetenekler genel amaçlıdır.

Proje sahibinin koyduğu sınır: dil **ilkelleri** derleyicide gerçeklenebilir,
**algoritmalar** gerçeklenmez. Matris çarpımı, türev, eğitim ve benzeri toplu
işlemler yerleşik işlev olmaz; Zee ile yazılır.

## Bugünkü durum

| Konu | Bugün |
|---|---|
| Kesirli sayı | Yalnız `Ondalık` (spec/16). Toplama, çıkarma ve çarpma kesindir; hane sayısı büyür. |
| İkilik kayan nokta | Tür ve değer envanterinde yok; `ffi_sinir_testi.rs` bunu kilitler. |
| Bitişik sayı deposu | Yok. Liste öğesi başına ayrı değer taşır; en çok 1.000.000 öğe. |
| Matematik işlevi | Karekök, üstel, logaritma, trigonometri yok. |
| Rastgelelik | `rastgele sayı`: `zee-io-1` tohumlu tam sayı dizisi (spec/22). Kesirli üretim yok. |
| İkili G/Ç | `Baytlar` ile `u8`, `u16be`, `u32be` okuma/yazma; dosya ve bağlantıda sınırlı bayt G/Ç (RFC-0050/0053). Küçük uçlu, 64 bit ve kayan nokta biçimi yok. |
| Bütçe | Koşu başına 10.000.000 cümle adımı, koleksiyonda 1.000.000 öğe, 64 MiB değer heap'i (spec/24). Kullanıcı yükseltemez. |

Talep sahibinin ölçümleri (tek makine, tek koşu; bu depoda yinelenmedi):

- Zee ile yazılmış üç iç içe döngülü `Ondalık` matris çarpımı 60×60'ta
  0,8 saniyede biter; 100×100'de yaklaşık 11 milyon cümlede C023 ile durur.
- Dokuz ağırlıklı küçük bir ağın 80 eğitim adımı, ağırlıklar yuvarlanmadan
  yaklaşık 27 saniye, her adımda 34 basamağa yuvarlanarak 2,4 saniye sürer.
  Beş adım sonra tek bir ağırlık 309 haneye ulaşır.

İkinci ölçüm sabit genişlikli sayının neden gerektiğini, birincisi bütçenin
neden ayrıca ele alınması gerektiğini gösterir.

## Hedef olmayanlar

- `Ondalık` semantiğinde, sabit yazımında ya da çıktısında değişiklik.
- Toplu işlem yerleşikleri: matris çarpımı, iç çarpım, indirgeme, sıralama.
- Otomatik türev, tensör türü, GPU, iş parçacığı ya da SIMD yüzeyi.
- Native backend. Tasarım yorumlayıcı içindir; backend planı bu RFC'nin
  konusu değildir.
- C ABI bağı. ADR-029'un FFI maddeleri yürürlükte kalır.
- Karmaşık sayı, yarı hassasiyet (binary16), dörtlü hassasiyet (binary128).
- `Ondalık` için "belirli basamağa yuvarla" yerleşiği. Ayrı bir istektir.

## 1. ADR-029'un daraltılması

ADR-029'un altı maddesinden yalnız ikincisi değişir.

| Madde | Durum |
|---|---|
| 1. `Ondalık` için C ABI'de örtük float eşlemesi yasak | aynen |
| 2. İkilik kayan nokta kullanıcı tür envanterine girmez | **daraltılır** |
| 3. FFI bağı görünür biçimde kayıplı işaretlenir | aynen; dil içi dönüşüme de uygulanır |
| 4. Dönüşüm `Sonuç` sözleşmesine girer | aynen; dil içi dönüşüme de uygulanır |
| 5. IEEE ayrıntıları RFC ile tanımlanmadan FFI bağı gerçeklenemez | bu RFC tanımlar |
| 6. FFI tür listesi | aynen |

Yeni metin önerisi: "İkilik kayan nokta, `Ondalık`tan kesin ayrı iki kullanıcı
türü olarak bulunur. `Ondalık` ile bu türler arasında ve bu türlerin kendi
arasında örtük dönüşüm YASAKTIR."

Gerçeklemeyle birlikte yeni bir ADR yazılır, ADR-029 "kısmen değiştirildi" notu alır,
spec/16'nın "FFI ve binary float sınırı" bölümü güncellenir.
`ffi_sinir_testi.rs` içindeki "envanterde binary float yok" beklentisi "örtük
FFI bağı yok" beklentisine çevrilir; onluk aritmetiğin kesin kaldığını sınayan
kısım değişmez.

## 2. Tür adları ve sabit yazımı

**Karar:** `Kayan32` (binary32) ve `Kayan64` (binary64). "Kayan nokta"
Türkçede yerleşik terimdir; sayı eki genişliği gizlemez.

| Aday | Değerlendirme |
|---|---|
| `Kayan32` / `Kayan64` | seçilen |
| `Float32` / `Float64` | Türkçe değil; dilin ad düzenine aykırı |
| `Gerçek32` / `Gerçek64` | eski `GerçekSayı` taslağını çağrıştırır; kayan nokta gerçek sayı değildir |
| `Kesir32` / `Kesir64` | rasyonel sayı sanılabilir |

Sabit yazımı için iki koşul var: `3,14` `Ondalık` kalmalı ve hiçbir yerde tür
bağlamından örtük dönüşüm doğmamalı.

| Seçenek | Örnek | Not |
|---|---|---|
| A. Ön sözcük | `oran kayan 3,14 olsun` · `oran kayan32 3,14 olsun` | seçilen; `kayan` tek başına `Kayan64` |
| B. Son ek | `3,14k` · `3,14k32` | sözcük çözümleyicide yeni sayı biçimi; Türkçe okunmaz |
| C. Yalnız dönüşüm | `pi 3,14 olsun` · `oran pinin kayan64 yaklaşığı olsun` | grammar değişmez; her sabit iki satır |

A seçeneğinde sabit derlemede en yakın değere yuvarlanır (eşitlikte çifte).
Sonlu temsil edilemeyecek kadar büyük sabit derleme hatasıdır. Üslü yazım
(`1,5e-7`) bu RFC'de açılmaz; küçük ve büyük değerler `Ondalık` sabitinden
üretilir. Özel değerler adla yazılır: `kayan sonsuz`, `kayan eksi sonsuz`,
`kayan sayı değil`.

Bu, grammar değişikliğidir ve core freeze'in "çok yüksek eşik" kuralına
girer. Proje sahibi A seçeneğini seçti; yazım, A diliminin kendi kanıtıyla
girer.

## 3. Dönüşümler

Örtük dönüşüm yoktur. `Kayan` bir değer `Ondalık`, `TamSayı` ya da öbür
`Kayan` türüyle aynı işlemde kullanılırsa derleme hatasıdır (yeni tanı kodu).

| Yön | Yazım | Sonuç | Kayıp |
|---|---|---|---|
| `Ondalık` → `Kayan64` | `değerin kayan64 yaklaşığı` | `Kayan64` | kayıplı; en yakına yuvarlar, taşarsa sonsuz |
| `Ondalık` → `Kayan32` | `değerin kayan32 yaklaşığı` | `Kayan32` | kayıplı |
| `TamSayı` → `Kayan64` | `sayının kayan64 yaklaşığı` | `Kayan64` | 2⁵³ üstünde kayıplı |
| `TamSayı` → `Kayan32` | `sayının kayan32 yaklaşığı` | `Kayan32` | 2²⁴ üstünde kayıplı; tek yuvarlama |
| `Kayan32` → `Kayan64` | `değerin genişletilmişi` | `Kayan64` | kayıpsız |
| `Kayan64` → `Kayan32` | `değerin kayan32 yaklaşığı` | `Kayan32` | kayıplı |
| `Kayan` → `Ondalık` | `değerin ondalığını almayı dene` | `Sonuç<Ondalık>` | kesin; sonlu değilse hata |
| `Kayan` → `TamSayı` | `değerin tam kısmını almayı dene` | `Sonuç<TamSayı>` | kırpar; sonlu değilse ya da sığmazsa hata |

- Kayıplı her dönüşümün adında `yaklaşığı` geçer. ADR-029 madde 3'ün
  istediği görünürlük budur.
- Sonlu her ikilik değer tam bir onluk açılıma sahiptir; `Kayan` → `Ondalık`
  bu yüzden kesindir. `Kayan64` için açılım 767 anlamlı haneye kadar çıkabilir.
- Kısa gösterim ayrı bir işlemdir: `değerin kısa ondalığı`, aynı `Kayan`
  değerine geri dönen en kısa onluk sayıyı verir. Kesin değer değildir; ad
  bunu `kısa` sözcüğüyle söyler. Bu yazım bugün hiçbir kalıba düşmez;
  derleyici onu S015 ile reddeder.
- Sonlu olmayan değerin `Ondalık`a çevrilmesi sessizce dönmez; ADR-029
  madde 4 uyarınca `Sonuç` hatasıdır.

### İşaret ve büyüklük ilkelleri

`0 − x` eksi sıfırı doğru üretmez (`+0`dan `+0` çıkar). Bu yüzden üç işlem
bit düzeyinde tanımlı ilkel olur: `değerin eksilisi` (işaret
bitini çevirir), `değerin mutlak değeri` (işaret bitini siler) ve iki değerin
`küçüğü` / `büyüğü`. Son ikisinde `sayı değil` ve işaretli sıfır davranışı
IEEE 754-2019 `minimum`/`maximum` tanımıyla yazılır. Görüş veren ürün bunları
şart saymadı; doğruluk gerekçesiyle kabul edildi.

## 4. IEEE 754 davranışı

Türler IEEE 754-2019 binary32 ve binary64'tür. Uyumluluk beyanı spec'e açıkça
yazılır.

- **Yuvarlama:** yalnız en yakına, eşitlikte çifte. Başka kip ve küresel
  ayar yoktur.
- **Taşma ve alt taşma:** program durmaz. Taşma ±sonsuz, alt taşma subnormal
  ya da işaretli sıfır verir.
- **Sıfıra bölme:** `Ondalık` ve `TamSayı`da C003 hatasıdır; `Kayan`da IEEE
  uyarınca ±sonsuz ya da `sayı değil` üretir. Bu fark bilinçlidir ve spec'te
  yan yana yazılır.
- **`sayı değil`:** `0/0`, `sonsuz − sonsuz`, `0 × sonsuz`, eksi sayının
  karekökü ve tanım kümesi dışındaki işlev çağrıları üretir; aritmetikte
  yayılır. Karşılaştırmada sırasızdır: `eşitse`, `küçükse`, `büyükse` yanlış,
  `eşit değilse` doğru verir.
- **Negatif sıfır:** tanımlıdır; `kayan 0,0` ile eşittir. İşareti
  `değerin işareti eksiyse` ile sorulur.
- **Sorgular:** `sayı değilse`, `sonluysa`, `işareti eksiyse` koşul yüklemleri.
- **Birleştirme:** derleyici ve yorumlayıcı çarpma ile toplamayı
  kendiliğinden birleştirmez (FMA yok), işlemleri yeniden sıralamaz. Açık FMA
  işlemi bu RFC'de açılmaz.
- **Çıktı:** `yaz` ve `metni` geri dönüşlü en kısa onluk gösterimi Türkçe
  virgülle basar; özel değerler `sayı değil`, `sonsuz`, `-sonsuz`. `json metni`
  sonlu olmayan değerde hata verir (JSON'da karşılığı yok).
- **Sınırlar:** `Kayan` sözlük anahtarı, `göre` konusu ve küme öğesi olamaz
  (`sayı değil` kendine eşit değildir). Sıralama bu RFC'de tanımlanmaz.

## 5. Subnormal sayılar

Subnormaller tam desteklenir; kademeli alt taşma IEEE'deki gibidir. Çalışma
zamanı "sıfıra yuvarla" ya da "subnormali sıfır say" kiplerini açmaz ve
süreçte açıksa kapatmak ZORUNDADIR. Gerekçe: bu kipler platforma göre farklı
sonuç verir ve belirlenimi bozar.

**Sahip kararı (26 Aralık 2026, K-588):** yukarıdaki "kapatmak ZORUNDADIR"
cümlesinin yerine şu geçer: çalışma zamanı kipi kapatmaz; Zee kodu yürüten her
iş parçacığının başında sınar ve açıksa programı yürütmeden açık hatayla durur.
Gerekçe: kapatmak işlemci yazmacına `unsafe` yazma ister; sınama güvenli kodla
yapılır ve yanlış sonucu aynı biçimde önler.

Başarım etkisi ölçülmedi. Bazı işlemcilerde subnormal işlemler yavaştır;
politika hız için değiştirilmez. Ölçüm gerçeklemenin kabul ölçütüdür.

## 6. Tipli bitişik diziler

**Öneri:** öğe türü ve uzunluğu doğuşta sabit, öğeleri yerinde değişen dizi.

| Tür | Öğe |
|---|---|
| `Kayan64 dizisi` | 8 bayt |
| `Kayan32 dizisi` | 4 bayt |
| `TamSayı dizisi` | 8 bayt (i64) |

```text
ağırlıklar 1000 öğeli Kayan64 dizisi olsun      # hepsi +0,0
ağırlıkların 3. öğesi kayan 0,5 olsun           # yerinde yazma
x ağırlıkların 3. öğesi olsun                   # okuma
n ağırlıkların öğe sayısı olsun                 # TamSayı
```

- Öğe başına ayrı değer nesnesi yoktur; depo tek bitişik bloktur.
- Konum kuralı `Liste` ile aynıdır. Sınır dışı erişim çalışma hatasıdır;
  kırpılmaz, sarılmaz.
- Dizi büyümez ve küçülmez. Yeni uzunluk yeni dizi demektir.
- Doğuşta bütün öğeler sıfırdır; başlatılmamış bellek görünmez.
- **Hizalama:** blok en az 64 bayta hizalı ayrılır. Programdan gözlenemez;
  ilerideki backend'in vektör yüklemelerine hazırlıktır.
- **Dilim:** `dizinin 10 dan 20 ye dilimi` sınır denetimli, sahibine bağlı
  bir görünümdür; kopyalamaz. Görünüm üzerinden yazma sahibine yazar. Sahip
  yaşadıkça geçerlidir; ömür kuralı gerçeklemede `Liste` ve değer semantiğiyle
  birlikte, ödünç tasarımında netleştirilir.
- **Kopya:** `dizinin kopyası` açık işlemdir. Atama ve işleme geçirmenin
  semantiği aşağıda "Bileşim ve değer semantiği"ndedir.
- Dizi sözlük anahtarı ya da `göre` konusu olamaz.

### Bileşim ve değer semantiği

Görüş veren ürünün bu bölümdeki ihtiyaçları, önem sırasıyla:

1. Dizi **yapı alanı** olabilmeli. Tensör "veri dizisi + şekil"dir; alan
   olamazsa her işleme parçalar ayrı ayrı geçer ve türev düğümü temsil
   edilemez. Ürün bunu şart sayıyor.
2. Dizi **liste öğesi** olabilmeli (katman parametreleri gezilir).
3. Kullanıcı işlemi **`dizi sonucu`** döndürebilmeli; boyutu tutmayan işlem
   boş diziyle değil açık hatayla reddedilmeli.
4. İşleme geçirme kopyalamamalı; işlem aldığı diziye yerinde yazabilmeli ve
   çağıran bunu görmeli (ağırlık güncellemesi).
5. Geçersiz kalmış dilime erişim sessiz yanlış değer değil, hata olmalı.

Dördüncü madde bugünkü dille çelişir. spec/05 şunu söyler: "Bütün kullanıcı
değerleri iç içe bileşenleriyle bağımsız değer kopyalarıdır; gizli paylaşılan
nesne kimliği yoktur." Tipli dizi bu kurala uyarsa her atama ve her çağrı
bütün depoyu kopyalar; uymazsa dile ilk kez paylaşılan, değişebilir bir değer
girer. Üç yol var:

| Yol | Açıklama | Bedel |
|---|---|---|
| A. Değer semantiği | Dizi de kopyadır; yerinde yazma yalnız sahibinde görünür | her çağrıda kopya; ürünün 4. ihtiyacı karşılanmaz |
| B. Açık ödünç | İşlem parametresi "yerinde değiştirilecek" diye işaretlenir; çağrı boyunca kopyasız, dönüşte sahibine yazılmış sayılır (liste gezmesindeki değer-sonuç imlecinin genellemesi) | yeni bildirim biçimi; örtüşen iki ödünç yasaklanmalı |
| C. Başvuru türü | Dizi paylaşılan kimlik taşır; kopya açıktır | spec/05'in temel sözü bu tür için kalkar; eşzamanlı görevlerde yarış kuralları gerekir |

**Karar: B, yalnız yön olarak.** Gözlenen davranış değer semantiğiyle tutarlı kalır (çağrı
bitince sonuç sahibinde görünür), kopya yapılmaz, paylaşılan kimlik doğmaz.
Salt okunur geçirmede kopya hiçbir yolda gerekmez; gerçekleme bunu
gözlenemeyen bir iyileştirme olarak yapabilir. Bu karar yapı alanı, liste
öğesi ve dilim ömrü sorularını da belirler. Bildirim biçimi, örtüşme kuralı
ve dilim ömrü burada kesinleşmedi; ayrı bir tasarımla kesinleşir ve o tasarım
olmadan B dilimi başlamaz.

Bileşim kararı: dizi `Sonuç` değeri olabilir. Yapı alanı olabilmesi ödünç
tasarımıyla birlikte gelir. Liste öğesi olabilmesi sonraya bırakıldı.

Görüş veren ürün B yolunu yeterli buldu: paylaşılan dizi yerine tek bir
değer deposu, tek bir gradyan deposu ve konum numaraları tutan bir işlem
bandı kullanacak; aynı değerin birden çok kullanımı aynı konum numarasının
yinelenmesidir. Bu tasarımın ödünç kuralından beklediği:

| # | Beklenti | Ürün için |
|---|---|---|
| 1 | Yeniden ödünç: ödünç alınmış parametre başka bir işleme yine yerinde değiştirilecek olarak geçirilebilir | şart |
| 2 | Aynı çağrıda birden çok ayrı dizi ödünç verilebilir | şart |
| 3 | Dizi alanları taşıyan yapı bütün olarak ödünç verilebilir ve alanlarına yerinde yazılabilir | güçlü istek |
| 4 | Aynı dizinin örtüşmeyen iki dilimi aynı anda ödünç verilebilir | istek |
| 5 | Ödünç geçirme dizinin boyundan bağımsız, sabit sürelidir | şart |

Tek bir ödünç dizinin bir konumunu okuyup başka konumuna yazmak aynı işlem
içinde serbesttir. Bu yanıtla ürünün şart listesi daralır: "liste öğesi
olabilme" şart olmaktan çıkar, "yapı alanı olabilme" 3. satırdaki isteğe iner;
`dizi sonucu` döndürme ile kopyasız ve yerinde geçirme şart kalır.

`Liste`den diziye tek adımda dönüşüm (`listenin Kayan64 dizisi`) test verisi
kurmak için istenmiştir; temsil dönüşümü olduğu için ilkel sayılabilir. Şart
değildir.

Toplu işlem yoktur. İki dizinin toplamı, iç çarpımı ya da bir dizinin toplamı
Zee döngüsüyle yazılır. Tek istisna 9. bölümdeki bayt dönüşümüdür; o bir
algoritma değil, temsil değişimidir.

## 7. Matematik işlevleri

İstenen yedi işlev: üstel, doğal logaritma, karekök, tanh, sinüs, kosinüs,
kuvvet. Her biri `Kayan32` ve `Kayan64` için ayrı tanımlıdır.

| İşlev | Yazım (öneri) | Hata sınırı hedefi |
|---|---|---|
| karekök | `değerin karekökü` | doğru yuvarlanmış (IEEE zorunlu kılar) |
| üstel | `değerin üsteli` | ≤ 1 ULP |
| doğal logaritma | `değerin doğal logaritması` | ≤ 1 ULP |
| tanh | `değerin hiperbolik tanjantı` | ≤ 1 ULP |
| sinüs / kosinüs | `açının sinüsü` · `açının kosinüsü` (radyan) | ≤ 1 ULP |
| kuvvet | `tabanın üsse kuvveti` | ≤ 1 ULP |

**Karar: platform kitaplığı kullanılmaz.** İşlevler derleyiciyle gelen,
yalnız temel dört işlem ve karekök kullanan taşınabilir bir gerçeklemeyle
verilir. Böylece sonuç bütün desteklenen platformlarda bit düzeyinde aynıdır.
Platform kitaplıkları aynı girdi için farklı son bit verebilir; bu, tohumdan
yeniden üretilebilir eğitim sözünü bozar.

- Algoritma ve kaynağı spec'te adıyla yazılır. Gerçekleme bir **sürüm
  kimliği** taşır (örnek: `zee-mat-1`) ve yapı kimliğinde görünür. İşlevlerden
  birinin sonucu herhangi bir girdide değişirse kimlik değişir; kaydedilmiş
  bir hesabın yeniden üretilemeyeceği buradan anlaşılır.
- 1 ULP hedeftir, ölçülmedi. Gerçek sınır gerçeklemede ölçülüp belgelenir; hedef
  tutmazsa belgelenen değer ölçülendir.
- Özel girdiler (`sayı değil`, sonsuz, sıfır, tanım kümesi dışı) işlev başına
  tablolanır.
- Bunlar ilkeldir ve bağımsızlık sınırına aykırı değildir. Türev, etkinleştirme
  katmanı, kayıp işlevi gibi bileşimler Zee ile yazılır.

Maliyet: taşınabilir gerçekleme platform kitaplığından yavaş olabilir.
Ölçülmedi.

## 8. Rastgele sayı üreteci

Bugünkü `rastgele sayı` süreç düzeyinde tek bir dizidir ve tam sayı verir.
Sayısal iş için iki eksik var: kesirli üretim ve birbirinden bağımsız,
kaydedilip sürdürülebilen birden çok dizi.

**Öneri:** durumu açık bir değer türü.

```text
üreteç 42 tohumlu üreteç olsun
x üretecin sonraki kayan64 değeri olsun        # [0, 1)
n üretecin 1 ile 6 arası sonraki sayısı olsun  # uçlar dahil
```

- Algoritma spec'te adıyla yazılır. Karar: xoshiro256++, durumu SplitMix64
  ile tohumdan doldurulur. Yalnız 64 bit tam sayı işlemleri kullanır;
  platformlar arası aynı diziyi verir.
- `Kayan64` eşlemesi: çıktının üst 53 biti × 2⁻⁵³. `Kayan32`: üst 24 bit × 2⁻²⁴.
  Sonuç 1'e eşit olamaz.
- Aralıklı tam sayı çekimi spec/22'deki reddetme eşiğini kullanır.
- Durum okunup yazılabilir; kontrol noktası için gereklidir. Dört durum
  sözcüğü işaretli i64 olarak, tam aralıkta ve kayıpsız taşınır (bit deseni
  korunur). `TamSayı` i64'tür; `Ondalık`tan daraltmadaki sınırlar bu yolu
  etkilemez.
- Üreteç kriptografik DEĞİLDİR. Güvenlik değerleri için var olan CSPRNG
  yüzeyi kullanılır.
- Conformance vektörleri spec'e girer.
- `zee-io-1` profili ve `rastgele sayı` değişmez. Yeni üreteç dış dünyadan
  bir şey okumadığı için hermetik profilde ayrıca enjekte edilmez.

Normal dağılım, karıştırma ve örnekleme yerleşik olmaz; Zee ile yazılır.
Talep sahibinin kendi tam sayı üreteci hakem olarak kalabilir; iki dizinin
aynı olması gerekmez, yalnız tohumdan yeniden üretilebilirlik gerekir.

## 9. İkili serileştirme

RFC-0050'nin konumlu okuma ve yazma yüzeyi yeni biçimlerle genişler.

| Biçim | Anlam |
|---|---|
| `u16le`, `u32le`, `u64le` | işaretsiz, küçük uçlu |
| `i32le`, `i64le` | işaretli, küçük uçlu |
| `f32le`, `f64le` | binary32/binary64, küçük uçlu |

```text
boy paketin 8 baytından u64le okumayı dene olsun      # Sonuç<TamSayı>
w paketin 16 baytından f64le okumayı dene olsun       # Sonuç<Kayan64>
alan değerin f64le baytlarını almayı dene olsun       # Sonuç<Baytlar>
```

`u64le` okuması i64'e sığmayan değerde hata verir; kırpmaz.

Dizi ile bayt arasında toplu temsil dönüşümü:

```text
ham dizinin küçük uçlu baytları olsun                          # Baytlar
dizi hamın Kayan64 dizisini almayı dene olsun                  # Sonuç
```

- Bayt sırası platformdan bağımsız küçük uçludur.
- `sayı değil` değerinin bit deseni yazarken kanonikleştirilir (tek sessiz
  desen). Okurken her desen kabul edilir.
- Uzunluk öğe boyunun katı değilse okuma hatadır.
- Dosyaya yazma ve dosyadan okuma RFC-0053 yüzeyiyle yapılır; yeni dosya
  yüzeyi açılmaz.

Bugünkü yüzeyin bu iş için bilinen sınırları (spec/26):

- Tek `Baytlar` değeri 16 MiB'ı aşamaz: yaklaşık 2 milyon `Kayan64` ya da
  4 milyon `Kayan32`.
- Dosyaya tek yazma en çok 1 MiB'dır ve atomiktir, ama yalnız **yeni** dosyaya
  yazar; hedef varsa C013 döner ve içerik korunur.
- `Baytlar` eşitliği ve `ile` birleştirmesi vardır.

Yarıda kesilen yazma eski dosyayı bozmaz; bu, kontrol noktasının güvenliği
için yeterlidir. Buna karşılık 1 MiB sınırı büyük ağırlık dosyasını parçalara
böler ve var olan dosyanın yerine yazma yoktur (yeni ad + ürün tarafında
işaretçi gerekir). Bu sınırların yükseltilmesi ayrı bir karardır; bu RFC
yalnız kaydeder.

Sürümlü başlık, tür ve şekil bilgisi, bütünlük özeti gibi **dosya biçimi**
dilin değil ürünün işidir; yukarıdaki ilkeller ve var olan SHA-256 ile Zee'de
yazılır. Dil yalnız bayt düzeyini garanti eder.

## 10. Sayısal belirlenim

| Koşul | Söz |
|---|---|
| Aynı ikili, aynı platform, aynı tohum | bit düzeyinde aynı |
| Farklı desteklenen platform, dört işlem ve karekök | bit düzeyinde aynı |
| Farklı desteklenen platform, 7. bölümdeki işlevler | bit düzeyinde aynı (taşınabilir gerçekleme) |
| Farklı derleyici sürümü | işlev gerçeklemesi değişmedikçe aynı; değişirse sürüm notunda yazılır |

Dayanaklar: değerlendirme sırası soldan sağa ve sabittir; birleştirme ve
yeniden sıralama yoktur; ara sonuçlar bildirilen türün genişliğinde tutulur
(genişletilmiş hassasiyet yok). Desteklenen üç platform (Linux x86_64, macOS
arm64, Windows x86_64) bunu donanımda sağlar. Tarayıcı derleyicisinde
`sayı değil` bit deseni ortama göre değişebilir; 9. bölümdeki
kanonikleştirme bu farkı serileştirmede kapatır.

Toplama birleşmeli değildir. Bu RFC paralellik açmadığı için sıra tektir;
ileride açılırsa farklı sıra farklı sonuç verebilir ve bu ayrı RFC'de
belgelenir.

## 11. SIMD ve paralellik için ilkeler

Bu RFC SIMD ya da iş parçacığı yüzeyi açmaz. İlerideki backend'in önünü
kapatmamak için üç kural koyar:

1. Öğe öğe döngü (her adım yalnız kendi konumunu okur ve yazar) vektörleştirilse
   de aynı sonucu vermelidir; ilkeller buna engel olacak gizli durum taşımaz.
2. İndirgeme (toplam, en büyük) sırası kaynakta yazılan sıradır. Backend bunu
   kendiliğinden değiştiremez.
3. Dizi depoları hizalıdır ve dilimler örtüşmeyi sınır bilgisiyle taşır;
   backend örtüşmeyi çalışma anında denetleyebilir.

## 12. Bütçeler

Üç sınır sayısal işi durdurur: 10.000.000 cümle adımı, koleksiyonda 1.000.000
öğe ve 64 MiB değer heap'i. Toplu işlem yerleşiği olmayacağı için döngüler
Zee cümlesidir ve adım bütçesi doğrudan iş boyutunu sınırlar.

Güvenli profilin varsayılanı DEĞİŞMEZ. Web isteği, bağlantı ve playground
bütçeleri bu RFC'nin dışındadır.

| Seçenek | Açıklama | Değerlendirme |
|---|---|---|
| A. Bildirimli sayısal bütçe | Proje bildiriminde açıkça istenen ve komut satırında ayrıca onaylanan daha yüksek adım ve heap bütçesi; yalnız `çalıştır` ve `dene` için | seçilen |
| B. Ağırlıklı sayım | Tipli dizi döngülerindeki cümleler daha az adım sayılır | sayım kuralı karmaşıklaşır; bütçenin anlamı bulanır |
| C. Parçalı koşu | Bütçe aynı kalır; program kontrol noktasıyla bölünür | bugün mümkün; yalnız küçük deney için yeterli |

A seçeneğinde:

- Bütçe iki yerde birden istenmeden yükselmez: proje bildirimi ve çalıştırma
  bayrağı. Tek başına biri yetmez.
- Üst sınır sonsuz değildir; değerler ölçümle belirlenir. Bu belge sayı
  vermez.
- Yükseltilmiş bütçeyle çalışan koşu bunu çıktısında ve yapı kimliğinde
  açıkça belirtir.
- Sunucu kiplerinde (`--web-*`, bağlantı işleyicileri) geçersizdir.

Ölçek notu (görüş veren ürünün kaba hesabı, ölçüm değil): birkaç on
ağırlıklı ilk ağ büyük olasılıkla bugünkü 10.000.000 adıma sığar. 100.000
parametreli küçük bir modelin 1000 adımlık eğitimi 10¹⁰–10¹¹ cümle ister;
bu, bugünkü bütçenin 1000–10.000 katıdır ve ölçülen yorumlayıcı hızıyla
saatler ya da günler sürer. Sonuç: "birkaç kat" yükseltme bu ölçeğe yetmez.
Ya bildirimde yazılan sayı çok yüksek bir tavana kadar kabul edilir, ya da
parçalı koşu (C) kalıcı çalışma biçimi olur; ikisi birlikte de olabilir.

**Kalan bütçe sorgusu.** Program kalan adım bütçesini okuyabilirse bütçe
bitmeden kontrol noktası alabilir: `kalan adım bütçesi` (`TamSayı`). Ucuz bir
ilkeldir ve C seçeneğini güvenilir kılar. Belirlenimi bozmaz (aynı program
aynı adımda aynı değeri görür). Programın bütçeye göre dallanmasına izin
verir; proje sahibi sorguyu bu özelliğiyle birlikte onayladı.

`dil dene` içinde bütçe test başına sayılıyor görünüyor: ürünün ölçümünde
(geliştirme derlemesi, yerel ölçüm; kalıcı tarihçe değildir) her biri
3.000.000 turluk dört test tek koşuda geçti,
aynı döngü tek testte 12.000.000 turla C023 verdi. Bu depoda yinelenmedi;
spec/24'e açıkça yazılmalıdır.

Tipli diziler için ayrıca:

- Öğe sınırı (1.000.000) `Liste` ve sözlük içindir; tipli diziye uygulanmaz.
- Tipli dizinin belleği heap bütçesinden bayt bayt düşer (öğe × öğe boyu +
  sabit başlık). 64 MiB bugünkü değerle yaklaşık 8 milyon `Kayan64` demektir.

## Tanılar

Yeni tanı kodları ilgili dilimde katalogla birlikte açılır. Beklenen sınıflar:

- `Kayan` ile başka sayı türünün aynı işlemde kullanılması (derleme).
- Sonlu temsil edilemeyen `kayan` sabiti (derleme).
- Tipli dizide sınır dışı erişim, eksi ya da bütçeyi aşan uzunluk (çalışma).
- Sonlu olmayan değerin `Ondalık`a, `TamSayı`ya ya da JSON'a çevrilmesi.

Her tanı öneri taşır; karışık türde öneri açık dönüşümün adını yazar.

## Dilimler

Dilim A gerçeklendi (K-588); öbürleri başlamadı. Dilimler arasındaki bağımlılık
sırası:

| Dilim | İçerik | Bağımlılık |
|---|---|---|
| A | `Kayan32`/`Kayan64`, sabit, aritmetik, karşılaştırma, dönüşümler, çıktı | — |
| B | Tipli diziler ve dilimler | A |
| C | Matematik işlevleri | A |
| D | Üreteç | A |
| E | Küçük uçlu biçimler ve dizi–bayt dönüşümü | A, B |
| F | Bildirimli bütçe | B ile birlikte anlamlı |

Her dilim kendi spec metni, olumlu ve olumsuz testleri, conformance
vektörleri ve fuzz kâhiniyle gelir.

## Kabul ölçütleri (uygulanırsa)

- `Ondalık` regresyonlarının tamamı değişmeden geçer; `0,1 + 0,2 = 0,3`
  kimliği korunur.
- Örtük dönüşümün her yönü için olumsuz test.
- Dört işlem ve karekök için IEEE sınama vektörleri üç platformda bit eşit.
- Yedi işlevin ölçülen hata sınırı belgelenir; üç platformda bit eşitlik
  sınanır.
- Üreteç conformance vektörleri; durum kaydet/yükle sonrası dizi sürer.
- `f32le`/`f64le` gidiş-dönüşü, `sayı değil` kanonikleştirmesi, eksik ve
  hizasız girdide hata.
- Kabul yalnız ilkel düzeyindedir: her matematik işlevinin `Kayan64` sonucu
  kesin olarak `Ondalık`a çevrilir ve bağımsız bir yüksek hassasiyetli
  değerle karşılaştırılır. Tolerans ürünün seçtiği bir eşik değil, bu RFC'nin
  ölçüp belgelediği ULP sınırından türetilir.
- Talep sahibinin bileşik hakemleri (matris çarpımı, türev, regresyon, küçük
  ağ) dilin kabul koşulu DEĞİLDİR; ürünün kendi kabulüdür. Reproducer olarak
  kullanılabilirler.
- Ürünün işlev hakemi yalnız belgeli aralıkta 28 hane doğrudur. Aralık dışı
  ve özel girdiler için ayrı bir kâhin gerekir (açık iş).
- Subnormal ve bütçe ölçümleri performans tarihçesi kurallarına göre alınır.

## Freeze yolu

Core freeze sürüyor ve bu iş için istisna yok. Kurallar compiler
değişikliğini `dogfood-change`, `security` ya da `correctness` sınıfına
bağlar; `dogfood-change` kayıtlı ürün, depo içi reproducer ve etkilenen gerçek
Zee dosyası ister. Talep sahibi ürünün Zee kodu bu türler olmadan
yazılamadığı için bu koşul bugün sağlanmıyor.

**Karar:** freeze açılmaz, iş kuralların içinden yürür.

- Ürün `docs/dogfood-projeleri-v1.tsv`'ye kod adıyla kaydedilir.
- `Ondalık` hakem programları depo içi reproducer olur.
- Her dilim kendi kanıtıyla, ayrı bir `dogfood-change` olarak girer.

Freeze'in bu kapsam için bir ADR ile topluca daraltılması seçilmedi. Ürün
kaydı ve reproducer olmadan A dilimi başlamaz.

**Güncelleme (26 Aralık 2026, K-588):** ikisi de eklendi:
[`dogfood/urun-m`](../dogfood/urun-m/KOKEN.md). Ürünün `Ondalık` denetim
programları hane büyümesinden etkilenen gerçek Zee dosyalarıdır; bu yüzden
yukarıdaki "koşul bugün sağlanmıyor" cümlesi yalnız Dilim A için geçerliliğini
yitirdi. Aynanın döngüsü 100×100 boyutta C023 vermedi, 108×108 boyutta verdi.

## Kararlar

Proje sahibi 25 Aralık 2026'da verdi. Karar tasarımın yönünü sabitler;
gerçeklemenin başladığı anlamına gelmez.

| # | Konu | Karar |
|---|---|---|
| 1 | Tür adları | `Kayan32` / `Kayan64` |
| 2 | Sabit yazımı (grammar değişikliği) | A: `kayan 3,14` |
| 3 | Kayıplı dönüşümün adı | `yaklaşığı` |
| 4 | Kısa onluk gösterimin adı | `kısa ondalığı` |
| 5 | Matematik işlevleri: taşınabilir gerçekleme | evet |
| 6 | Üreteç algoritması | xoshiro256++ ve SplitMix64 |
| 7 | Dizi geçirme semantiği (spec/05 ile çelişki) | B: açık ödünç; yalnız yön, ayrıntı ayrı tasarımla kesinleşir |
| 8 | Dizinin bileşimi | `Sonuç` değeri evet; yapı alanı ödünçle birlikte; liste öğesi sonra |
| 9 | Bütçe yolu ve üst sınır değerleri | A: bildirimli bütçe; değerler ölçümle |
| 10 | Freeze yolu | freeze sürer; ürün kaydı ve dilim başına `dogfood-change` |
| 11 | Kalan adım bütçesi sorgusu | evet |
| 12 | İşaret, mutlak değer, küçüğü/büyüğü ilkelleri | evet |
| 13 | Matematik gerçeklemesinin sürüm kimliği | evet |

Proje sahibi Dilim A için 26 Aralık 2026'da dört ek karar verdi (K-588):

| Konu | Karar |
|---|---|
| Bugün başka anlamı olan yazımlar (`x sayı değilse`, `değerin mutlak değeri`, `değerin eksilisi`) | yeni anlam yalnız `Kayan` nesnede; iki anlam birden mümkünse derleme hatası |
| `sayı değil` değerinin bit deseni | üreten her işlem tek kanonik desen verir; işareti sorulunca yanlış döner |
| `Kayan` değerin bileşimi | liste öğesi, yapı alanı, `Seçenek` ve `Sonuç` evet; sözlük değeri şimdilik hayır |
| Subnormal kipi | kapatılmaz, sınanır ([5. bölüm](#5-subnormal-sayılar)) |

Karara bağlanmayan ve gerçeklemeden önce kesinleşmesi gerekenler: ödünç
ayrıntısı ve dilim ömrü (7, 8), bütçe değerleri (9), uygulama sırası.

## Elenenler

- **Toplu işlem yerleşikleri.** Hız kazandırır; proje sahibi algoritmaların
  Zee ile yazılmasına karar verdi.
- **`Ondalık`a sabit hassasiyet kipi.** Ölçülen hane büyümesini çözer ama
  `Ondalık`ın "toplama ve çarpma kesindir" sözünü bozar.
- **Platform matematik kitaplığı.** Daha hızlı olabilir; platformlar arası
  bit eşitliğini kaybettirir.
- **Tür bağlamından sabit çıkarımı** (`Kayan64` beklenen yerde `3,14`).
  Örtük dönüşümdür; ADR-029'un korunan maddelerine aykırı.
- **Tek kayan tür (yalnız binary64).** Bellek iki katına çıkar; talep iki
  genişliği de istiyor.
