# RFC-0050 — Sınırlı baytlar ve ikili paket okuma/yazma

- **Durum:** **kısmi kabul** — Dilim A, B ve C 12 Aralık 2026'da uygulandı
  ([ADR-185](../adr/185-baytlar-deger-turu.md), [ADR-186](../adr/186-konumlu-bayt-okuma.md),
  [ADR-187](../adr/187-tamsayi-yazimi-ve-yerinde-buyume.md), spec/26). Dilim D
  [RFC-0053](0053-sinirli-bayt-gc.md) taslağında izlenir.
- **Tarih:** 11 Aralık 2026
- **İş:** K-459
- **İlgili belgeler:** [RFC-0039](0039-ag-sunucusu-yetkinligi.md),
  [RFC-0049](0049-makine-istemcisi-yuzeyleri.md),
  [spec/04](../spec/04-turler.md),
  [spec/12 §9](../spec/12-web-guvenlik-profili.md),
  [spec/17](../spec/17-deger-semantigi-ve-gezme.md),
  [spec/24](../spec/24-kaynak-guvenlik-profili.md),
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
- **Ürün kanıtı:** [`dogfood/urun-j`](../dogfood/urun-j/README.md) (F007, 12 Aralık 2026'da geldi)
- **Freeze sınıfı:** `dogfood-change`; ürün `urun-j`

## Özet

Zee'de ham bayt dizisi için değer türü yoktur. Bugün baytlar ya `Metin` olarak
taşınır (yalnız geçerli UTF-8 için doğru) ya da dosyaya akıtılır (spec/12 §9
A2c blok okuma, spec/26 yükleme). Ürün J uzunluk önekli, sabit genişlikli
tamsayı alanları olan ikili bir protokol konuşmak istiyor. Bunu bugün ancak
base64 ya da onaltılık metin üzerinden, harf harf ve sınır denetimini ürün
kodunda yaparak yazabilir. Bu RFC, sınırları dil tarafından denetlenen bir
`Baytlar` değer türü, bir okuyucu ve sabit genişlikli tamsayı kodlamasını
önerir.

| Dilim | İçerik | Durum |
|---|---|---|
| A | `Baytlar` değer türü, kurma, karşılaştırma, birleştirme, metin/onaltılık/base64 dönüşüm | **uygulandı** (K-459) |
| B | Konumlu, sınır denetimli okuma: `u8`/`u16be`/`u32be` alan ve dilim | **uygulandı** (K-459; okuyucu yerine durumsuz okuma, ADR-186) |
| C | Aralık denetimli `u8`/`u16be`/`u32be` tamsayı yazımı, yerinde büyüme | **uygulandı** (K-459; uzunluk önekli yazım açılmadı, ADR-187) |
| D | Bağlantıdan `Baytlar` okuma ve bağlantıya `Baytlar` yazma | [RFC-0053](0053-sinirli-bayt-gc.md) taslağı, bağlantı modeli açık |

## Hedef olmayanlar

- Kriptografi. Şifreleme, özet ve imza bu RFC'nin konusu değildir; denetlenmiş
  sağlayıcılardan gelir.
- Değiştirilebilir paylaşımlı tampon ve kullanıcıya görünen havuz. Bellek
  sahipliği değer semantiğiyle tektir (aşağıda "Neden değiştirilebilir tampon
  yok").
- Bit alanları, değişken uzunluklu tamsayı (LEB128, QUIC varint) ve kayan
  noktalı sayı. Ürün ihtiyacı kanıtlanırsa ek dilim olur.

## Dilim A — uygulanan yüzey (12 Aralık 2026)

Normatif metin [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
"Baytlar değer türü" bölümüdür. Uygulama taslaktan şu noktalarda ayrıldı;
gerekçeler ADR-185'tedir:

```text
boş baytlar                                   # Baytlar, 0 bayt
"0a ff 00" onaltılık baytları                 # derlemede denetlenen değişmez
metnin utf8 baytları                          # Baytlar
paketin bayt sayısı                           # TamSayı
paketin onaltılık karşılığı                   # Metin, küçük harf, ayırıcısız
paketin base64 karşılığı                      # Metin, dolgulu
paketin utf8 metnini almayı dene              # Sonuç<Metin>
kodun onaltılık baytlarını almayı dene        # Sonuç<Baytlar>
kodun base64 baytlarını almayı dene           # Sonuç<Baytlar>
a ile b                                       # ikisi de Baytlar ise Baytlar
a b ye eşitse                                 # bayt bayt eşitlik
```

- Yeni tanı kodu açılmadı: çözme hataları C032'dir, onaltılık için `tür:
  biçim` eklendi.
- Ayrı `birleşimi` kalıbı yoktur; `ile` zinciri tür yönlüdür.
- Değişmez `"…" onaltılık baytları`, çalışma anı çözümü `… onaltılık
  baytlarını almayı dene` yazılır (taslaktaki `onaltılıktan` kelimesi açılmadı).
- Dilim alma Dilim B'ye taşındı ve orada uygulandı.
- `Baytlar` dosyaya doğrudan yazılamaz (T025); liste öğesi, sözlük değeri,
  yapı alanı ve `göre` konusu olamaz.
- İşlem imzasında `Baytlar`, `Baytlar sonucu`, `Baytlar seçeneği` yazılır.

Aşağıdaki "Dilim A — `Baytlar`" bölümü tasarım tarihçesi olarak korunur.

## Dilim A — `Baytlar`

### Tasarım

```text
boş baytlar                                   # Baytlar, 0 bayt
"0a ff 00" onaltılıktan baytlar               # derleme anında denetlenen değişmez
kod onaltılıktan baytları almayı dene         # Sonuç<Baytlar>, çalışma anı girdisi
metnin utf8 baytları                          # Baytlar, toplam
paketin bayt sayısı                           # TamSayı
paketin 4 baytından 8 bayt                    # Sonuç<Baytlar>, sıfır tabanlı konum
a ile b birleşimi                             # Baytlar (a ve b Baytlar ise)
paketin utf8 metnini almayı dene              # Sonuç<Metin>, katı UTF-8
paketin onaltılık karşılığı                   # Metin, küçük harf, ayırıcısız
paketin base64 karşılığı                      # Metin, RFC 4648 §4, dolgulu
kod base64 baytlarını almayı dene             # Sonuç<Baytlar>, K-402 katı çözüm kuralı
a b ye eşitse                                 # bayt bayt eşitlik
```

### Kurallar (önerilen normatif metin)

- TANIMLI: `Baytlar` 0–255 oktetlerin sıralı, değişmez bir değeridir. Uzunluğu
  `bayt sayısı`dır. Spec/17 değer semantiği geçerlidir: atama ve parametre
  geçişi gözlemlenebilir biçimde kopyadır. Uygulama alttaki tamponu paylaşabilir,
  ama paylaşım dil içinden gözlemlenemez. Bu yüzden "çakışan dilim" durumu
  yoktur: iki dilim aynı tampondan gelse bile biri ötekini değiştiremez.
- ZORUNLU: Tek `Baytlar` değeri 16 MiB'ı (16 777 216 bayt) AŞAMAZ. Bu, spec/24
  tek metin tavanıyla aynıdır. Birleştirme ve kodlama sonucu ayırmadan ÖNCE
  denetlenir. Aşım C024 çalışma hatasıdır. `Baytlar` spec/24'teki 64 MiB değer
  zarfına bayt sayısı kadar sayılır ve K-393 iade kuralına uyar.
- ZORUNLU: Uzunluk ve konum aritmetiği taşmaz. `konum + adet` hesabı i64
  taşmasını, negatif konumu ve negatif adedi sınır denetiminden ÖNCE reddeder.
- ZORUNLU: `paketin <k> baytından <n> bayt` `0 ≤ k`, `0 ≤ n` ve `k + n ≤ bayt
  sayısı` ister. Aksi hâlde C0NN (`tür: aralık`, `konum: k`) başarısız
  Sonuç'tur. `n = 0` geçerlidir ve boş `Baytlar` verir.
- ZORUNLU: `utf8 metnini almayı dene` geçersiz diziyi `U+FFFD` ile onarmaz.
  Hata C0NN `tür: utf8` ve ilk geçersiz baytın konumunu verir; NUL ve BOM
  geçerlidir (K-402 ile aynı kural).
- ZORUNLU: Onaltılık çözüm yalnız `0-9a-fA-F` ve isteğe bağlı tek boşlukla
  ayrılmış çiftleri kabul eder. Tek sayıda hane, alfabe dışı karakter ya da çift
  boşluk C0NN `tür: biçim` ve konumdur. Değişmez biçim hatası derleme hatasıdır.
- YASAK: `Baytlar` değeri `yaz`, değer metni, hata iletisi ya da günlük
  üzerinden içeriğiyle görünmez. Değer metni `<N bayt>`dır. İçeriği göstermek
  açık `onaltılık karşılığı` ya da `base64 karşılığı` çağrısı ister. Böylece
  anahtar, belirteç ve pano içeriği kazara günlüğe düşmez.
- YASAK: Hata iletisi ve hata verisi girdi baytlarını, çözülmüş içeriği ya da
  onların bir parçasını taşımaz; yalnız `tür`, `konum`, `beklenen` ve `kalan`
  sayıları taşır.

## Dilim B — uygulanan yüzey (12 Aralık 2026)

Normatif metin [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
"Baytlar değer türü" bölümündedir. Ürün alanları mutlak konumdan okuduğu için
taslaktaki durum tutan okuyucu yerine durumsuz okuma uygulandı (ADR-186):

```text
sürüm paketin 2 baytından u16be okumayı dene olsun      # Sonuç<TamSayı>
boy paketin 24 baytından u32be okumayı dene olsun       # Sonuç<TamSayı>
yük paketin 32 baytından boy baytını okumayı dene olsun # Sonuç<Baytlar>
```

- Konum sıfır tabanlıdır. Biçimler: `u8`, `u16be`, `u32be`.
- Sınır dışı okuma C032 `tür: eksik`, negatif konum/boy C032 `tür: aralık`.
- `BaytOkuyucu`, uzunluk önekli alan, atlama, küçük uçlu/işaretli/64 bit
  biçimler açılmadı; ürün kanıtı gelirse yeniden değerlendirilir.
- Ayrı fuzz hedefi yerine `kodlama` hedefinin kâhini genişletildi.

Aşağıdaki "Dilim B — `BaytOkuyucu`" bölümü tasarım tarihçesi olarak korunur.

## Dilim C — uygulanan yüzey (12 Aralık 2026)

Normatif metin spec/26 "Baytlar değer türü" bölümündedir (ADR-187):

```text
alan boyun u32be baytlarını almayı dene olsun   # Sonuç<Baytlar>
paket paket ile ek olsun                        # yerinde büyür
```

- Biçimler Dilim B'dekilerdir. Aralık dışı değer C032 `tür: aralık`
  Sonucudur; kırpılmaz. Yeni tanı kodu ve kelime yoktur.
- Değer adla verilir: sayı değişmezi iyelik eki almadığından taslaktaki
  `513ün u16be baytlarını` yazımı ve değişmez için derleme tanısı yoktur.
- Uzunluk önekli yazım (`u32be önekli baytları`) açılmadı; ürün boy alanını
  kendisi yazıyor.
- Yerinde büyüme taslaktaki kuralla uygulandı. 1 MiB ölçümü performans
  tarihçesine yazılmadı; ürün çerçeveleriyle karşılaştırma ürün deposunda
  yapılır.

Aşağıdaki "Dilim C — yazım" bölümü tasarım tarihçesi olarak korunur.

## Dilim B — `BaytOkuyucu`

### Tasarım

```text
okuyucu paketin okuyucusu olsun                      # BaytOkuyucu, konum 0
sürüm okuyucudan u8 okumayı dene olsun               # Sonuç<TamSayı>
tür okuyucudan u16be okumayı dene olsun              # Sonuç<TamSayı>
sayaç okuyucudan u64le okumayı dene olsun            # Sonuç<TamSayı>, > i64 üst sınırı hata
fark okuyucudan i64be okumayı dene olsun             # Sonuç<TamSayı>
kimlik okuyucudan 16 baytı okumayı dene olsun        # Sonuç<Baytlar>, sabit uzunluk
gövde okuyucudan u32be önekli en çok 65536 baytı okumayı dene olsun
                                                     # Sonuç<Baytlar>
okuyucuda 4 bayt atlamayı dene olsun                 # Sonuç<TamSayı>, yeni konum
okuyucunun konumu                                    # TamSayı
okuyucunun kalan bayt sayısı                         # TamSayı
okuyucu bittiyse                                     # Mantıksal
```

Biçim adları `u8`, `u16be`, `u16le`, `u32be`, `u32le`, `u64be`, `u64le`,
`i8`, `i16be`, `i16le`, `i32be`, `i32le`, `i64be` ve `i64le`'dir; `be` büyük
uçlu (ağ sırası), `le` küçük uçludur. Biçim adı sözcük olarak yazılır ve
derleme anında denetlenir; bilinmeyen biçim derleme tanısıdır. Türkçe karşılık
(`2 baytlık büyük uçlu` gibi) kullanılabilirlik kartında açık sorudur; protokol
belgeleri bu kısaltmaları kullandığı için ilk sürümde kısaltmalar önerilir.

### Kurallar (önerilen normatif metin)

- TANIMLI: `BaytOkuyucu` bir `Baytlar` değeri ve bir konumdan oluşan değerdir.
  Okuma kalıpları yalnız **adlı** bir okuyucu değişkenine uygulanır ve başarıda
  o değişkenin konumunu ilerletir. İfade üzerinde okuma derleme hatasıdır;
  böylece konum değişikliği kaynakta her zaman görünür.
- ZORUNLU (atomiklik): Başarısız okuma konumu DEĞİŞTİRMEZ. Ürün kodu aynı
  okuyucuyla başka bir yorum deneyebilir ya da paketi reddedebilir.
- ZORUNLU: Her okuma, kalan bayt sayısını okumadan ÖNCE denetler. Eksikse
  C0NN `tür: eksik`, `konum`, `beklenen` (gereken bayt) ve `kalan` alanlarıyla
  başarısız Sonuç döner. Hiçbir okuma sınır dışına erişmez.
- ZORUNLU: `u64be`/`u64le` okuması `2⁶³ − 1`'den büyük değerde C0NN
  `tür: aralık` verir; değer sessizce negatife dönmez. `i*` biçimleri iki'nin
  tümleyenidir. `u8`…`u32*` her zaman TamSayı'ya sığar.
- ZORUNLU (uzunluk önekli alan): `<biçim> önekli en çok <m> baytı okumayı dene`
  önce öneki okur, sonra `0 ≤ uzunluk ≤ m`, `m ≤ 16 MiB` ve `uzunluk ≤ kalan`
  koşullarını **ayırmadan önce** denetler. Önek `m`'yi aşarsa `tür:
  boyut_aşımı`, kalanı aşarsa `tür: eksik` döner. İki durumda da önek dahil
  hiçbir bayt tüketilmez. `m` yazılmak ZORUNDADIR; üst sınırı olmayan uzunluk
  önekli okuma yoktur. Sıfır uzunluk geçerlidir.
- ZORUNLU: Okumanın ayırdığı bellek okunan bayt sayısıyla sınırlıdır; önekte
  yazan uzunluk kadar ön ayırma yapılmaz. Kötü niyetli önek bellek
  büyütemez.
- TANIMLI: Hatalar `Sonuç` olarak döner, çalışma hatası değildir. Hatalı paket
  süreci ya da isteği düşürmez, Rust panik üretmez.

## Dilim C — yazım

### Tasarım

```text
paket boş baytlar olsun
paket paket ile 1in u8 baytları olsun                       # yerinde büyüme
başlık 513ün u16be baytlarını almayı dene olsun             # Sonuç<Baytlar>
alan gövdenin u32be önekli baytlarını almayı dene olsun     # Sonuç<Baytlar>, önek + gövde
```

### Kurallar (önerilen normatif metin)

- ZORUNLU: Değer biçimin aralığında değilse (`u16` için 0–65 535 gibi) yazım
  C0NN `tür: aralık` başarısız Sonuç'tur; değer kırpılmaz ya da sarmalanmaz.
  Değişmez değer aralık dışındaysa derleme tanısıdır.
- ZORUNLU: Uzunluk önekli yazımda gövde önek biçiminin taşıyabileceğinden
  uzunsa `tür: boyut_aşımı` döner.
- TANIMLI: `x x ile y olsun` biçimindeki birleştirme, spec/24'teki metin
  kuralıyla aynı biçimde yerinde büyür: zarftan yalnız kapasite artışı tüketilir,
  döngüyle paket kurmak doğrusal kalır. Bütçe tükenirse değişken değişmeden
  C024 üretilir.

## Neden değiştirilebilir tampon yok

Ürün ekibinin listesi "kiralık/havuzlu tampon, bellek sahipliği açık" diyor.
Zee'de her değerin tek sahibi vardır ve paylaşım gözlemlenemez (spec/17). Bu,
"açık sahiplik" şartını dilin kendisiyle karşılar. Havuz uygulama içinde
yapılabilir, ama dil yüzeyine çıkarsa iki sorun açılır: kullanıcı serbest
bırakılmış bir tamponu okuyabilir ve iki görev aynı tamponu görebilir. Ölçüm
yerinde büyümenin ve paylaşılan alttaki tamponun yetmediğini gösterirse ayrı
bir RFC açılır.

## Tanı

Yeni bir çalışma tanısı C0NN ("bayt verisi geçersiz") önerilir. Numara
uygulamada verilir ve `docs/hata-katalogu.md`, `dil-yuzeyi-v1.tsv` ile aynı
committe kaydedilir. `tür` değerleri `eksik`, `aralık`, `boyut_aşımı`, `biçim`
ve `utf8`'dir. Derleme tanıları: bilinmeyen biçim adı, aralık dışı değişmez,
geçersiz onaltılık değişmez ve adsız okuyucuya okuma.

## Kabul ön şartı (ürün kanıtı)

Dilim A için kanıt 12 Aralık 2026'da geldi: ürün J'nin çerçeveyi onaltılık
metinden harf harf çözen gerçek kaynağı, çerçeve biçimi ve makine okunur
vektörleri ([KOKEN](../dogfood/urun-j/KOKEN.md)). Küçültülmüş aynası
`dogfood/urun-j/korpus/j007-*` vakalarıdır.

Dilim B ve C için ek kanıt gerekmez: aynı kaynak üst bilgi alanlarını elle
`u16`/`u32` okuyor ve vektörler alan değerlerini taşıyor. Zee tarafı o
vektörleri Dilim B ile birebir koşar.

## Kabul testleri (uygulandığında)

- Olumlu/olumsuz birim testleri: her biçim için iki uç, en küçük ve en büyük
  değer; eksik bayt; taşan uzunluk; negatif konum ve adet; i64 taşması; sıfır
  uzunluk; 16 MiB ve 16 MiB + 1; atomiklik (başarısız okumadan sonra konum
  aynı).
- Kodla/çöz gidiş-dönüş testleri, ürün vektörleriyle birebir.
- Yeni fuzz hedefi `bayt_okuyucu`: rastgele girdi ve rastgele okuma dizisi;
  panik yok, sınır dışı erişim yok, ayrılan bellek girdi boyunu aşmaz.
  Sürüm adayı fuzz kapısına (AddressSanitizer) eklenir.
- Regression vakaları `regression/` altında, ölçüm (`docs/olcumler.md`): 1 MiB
  pakette okuma ve kurma süresi, ayrılan bellek.
- Değer metni testi: `yaz paket` içeriği göstermez.

## Açık sorular

1. Biçim adları kısaltma mı (`u16be`) yoksa Türkçe tamlama mı olmalı?
   Kullanılabilirlik kartıyla karar verilir.
2. `Baytlar` sözlük anahtarı olabilir mi? İlk sürümde hayır; yalnız değer.
3. Dilim D'nin bağlantı yüzeyi: mevcut tek bağlantılı görev modelinde mi, yoksa
   çoklu bağlantı modeliyle birlikte mi gelmeli? Öneri: onunla birlikte.
