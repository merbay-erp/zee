# 32 — İkilik kayan nokta

Normatif kaynak: RFC-0055 Dilim A, ADR-195 (K-588).

## Türler

TANIMLI (K-588): `Kayan32` ve `Kayan64`, IEEE 754-2019 binary32 ve binary64
değerleridir. `Ondalık`tan ve birbirinden ayrı türlerdir. `Ondalık`ın
anlamı, sabit yazımı ve çıktısı değişmez; `0,1 + 0,2 = 0,3` kimliği korunur.

YASAK (K-588): `Kayan32`, `Kayan64`, `Ondalık` ve `TamSayı` arasında, Kayan
türünün bulunduğu hiçbir yönde örtük dönüşüm yoktur. Karışık aritmetik,
karşılaştırma, `artır`/`azalt`, yeniden bağlama, liste öğesi, açık parametre
ve dönüş T072 derleme hatasıdır. Çıkarımlı parametrede Kayan türü başka sayı
türüyle birleşmez. Tanı, gereken açık dönüşümün adını önerir.

TANIMLI (K-588): Kayan değer yapı alanı, liste öğesi, `Seçenek` ve
`Sonuç` değeri olabilir. Sözlük değeri, sözlük anahtarı, `göre` konusu ve
`sıralanmışı` nesnesi olamaz; her biri derleme hatasıdır.

## Sabitler

TANIMLI (K-588): `kayan 3,14` `Kayan64`, `kayan32 3,14` `Kayan32` sabitidir.
Ön sözcükten sonra `Ondalık` ya da `TamSayı` sabiti gelir. Değer, onluk
yazımdan hedef türe TEK adımda, en yakına, eşitlikte çifte yuvarlanır;
`kayan32` sabiti önce `Kayan64`e yuvarlanmaz.

ZORUNLU (K-588): Yuvarlanınca sonsuza taşan sabit T073 derleme hatasıdır. Sıfıra
ya da subnormale yuvarlanan sabit geçerlidir. `kayan -0,0` eksi sıfırdır.
Üslü yazım yoktur.

TANIMLI (K-588): Özel değerler `kayan sonsuz`, `kayan eksi sonsuz` ve
`kayan sayı değil` ile, `kayan32` için aynı biçimde yazılır.

ZORUNLU (K-588): `kayan` ve `kayan32` ayrılmış sözcük değildir. Bu adı
taşıyan değişken ve bugün geçerli olan her cümle aynı anlamı korur.

## Aritmetik

ZORUNLU (K-588): Aynı Kayan türünden iki değerin `toplamı`, `farkı`,
`çarpımı` ve `bölümü` IEEE 754 sonucunu işlenenlerin genişliğinde verir.
Yuvarlama en yakına, eşitlikte çiftedir; başka kip yoktur. Çarpma ile toplama
birleştirilmez, işlemler yeniden sıralanmaz, ara sonuç genişletilmez.

YASAK (K-588): `bölümünden kalanı` Kayan türlerde tanımlı değildir (T008).

| İşlem | `TamSayı` | `Ondalık` | Kayan |
|---|---|---|---|
| taşma | C002 | değer büyür | ±sonsuz |
| alt taşma | yok | değer küçülür | subnormal ya da işaretli sıfır |
| sıfır olmayan / 0 | C003 | C003 | ±sonsuz |
| 0 / 0 | C003 | C003 | sayı değil |

ZORUNLU (K-588): `sayı değil` üreten her işlem tek kanonik sessiz deseni
verir: `Kayan64` için `7ff8000000000000`, `Kayan32` için `7fc00000`.

ZORUNLU (K-588): Subnormaller tam desteklenir; "sıfıra yuvarla" ve
"subnormali sıfır say" kipleri kullanılmaz. Kip iş parçacığı başınadır: Zee
kodu yürüten her iş parçacığı, ilk Zee cümlesinden önce kipi sınar; açıksa
programı yürütmeden C038 çalışma hatasıyla durur.

## İşaret ve büyüklük

TANIMLI (K-588): `değerin eksilisi` işaret bitini çevirir, `değerin mutlak
değeri` işaret bitini siler. `sayı değil` girdisi iki işlemde de kanonik
`sayı değil` verir.

TANIMLI (K-588): `a ile b nin küçüğü` ve `büyüğü` IEEE 754-2019 `minimum` ve
`maximum` işlemleridir: bir işlenen `sayı değil` ise sonuç `sayı değil`dir;
`-0,0` `0,0`dan küçük sayılır.

TANIMLI (K-588): Bu adlar anlamını nesnenin türünden alır. Nesne yapı ya
da sözlükse bugünkü alan ve değer okuması sürer.

ZORUNLU (K-588): `x sayı değilse` koşulunda x Kayan ise ve `sayı` adlı
Kayan bir değişken de görünürse iki okuma vardır. Derleyici birini seçmez;
A002 derleme hatası verir ve değişkeni yeniden adlandırmayı önerir. `sayı`
başka türdense sorgu okunur. x Kayan değilse bugünkü anlam sürer.

## Karşılaştırma ve sorgular

ZORUNLU (K-588): Aynı Kayan türünden iki değer arasında eşitlik ve büyüklük
IEEE 754 kuralıyla sınanır. `sayı değil` sırasızdır: `eşitse`, `büyükse`,
`küçükse`, `veya daha büyükse` ve `veya daha küçükse` yanlış, `eşit değilse`
doğrudur. `-0,0` ile `0,0` eşittir. `değilse` yalnız olumsuzlar; bu yüzden
`x y den büyük değilse`, `sayı değil` için doğrudur.

ZORUNLU (K-588): Kayan içeren iki liste, yapı, `Seçenek` ya da `Sonuç`un
eşitliği aynı kuralı öğe öğe uygular. `sayı değil` içeren bir değer kendi
kopyasına, hatta kendi adına eşit değildir; `-0,0` ile `0,0` öğeleri eşittir.
Gerçekleme, iki yanın aynı değer olduğunu görüp karşılaştırmayı atlayamaz.

YASAK (K-588): Kayan listede değerle arama ve silme açılmamıştır: `listede x varsa`
T021, `listeden x i sil` T011 derleme hatasıdır. İleride açılırsa yukarıdaki
eşitlik kuralına uyar.

TANIMLI (K-588): `değer sayı değilse`, `değer sonluysa` ve
`değerin işareti eksiyse` Kayan değer ister. `işareti eksiyse` `sayı değil`
için yanlıştır.

## Dönüşümler

| Yazım | Girdi | Sonuç |
|---|---|---|
| `değerin kayan64 yaklaşığı` | `Ondalık`, `TamSayı` | `Kayan64` |
| `değerin kayan32 yaklaşığı` | `Ondalık`, `TamSayı`, `Kayan64` | `Kayan32` |
| `değerin genişletilmişi` | `Kayan32` | `Kayan64`, kayıpsız |
| `değerin ondalığını almayı dene` | Kayan | `Sonuç<Ondalık>`, kesin |
| `değerin tam kısmını almayı dene` | Kayan | `Sonuç<TamSayı>`, sıfıra doğru |
| `değerin kısa ondalığı` | Kayan | `Ondalık` |

ZORUNLU (K-588): `yaklaşığı` tek yuvarlama yapar ve en yakına, eşitlikte
çifte yuvarlar; büyük değer ±sonsuza taşar. `ondalığını almayı dene` ikilik
değerin tam onluk açılımını verir, yuvarlamaz.

ZORUNLU (K-588): Sonlu olmayan değer iki `almayı dene` yazımında C037
başarısız `Sonuç`tur; `kısa ondalığı`nda C037 çalışma hatasıdır. Kırpılan
değer `TamSayı` aralığına sığmazsa `tam kısmını almayı dene` C002 ile
başarısızdır. `-0,0` iki yazımda da sıfır verir; işaret taşınmaz.

## Çıktı

ZORUNLU (K-588): `yaz`, `metni` ve `ile` zinciri, `Ondalık` olarak okunup
aynı genişlikte `yaklaşığı` alınınca aynı değeri veren en kısa onluk gösterimi
basar; aynı uzunluktaki adaylardan gerçek değere en yakını seçilir. Ayırıcı virgüldür, en az bir kesir hanesi yazılır
(`1,0`), eksi sıfır `-0,0`dır ve üslü yazım kullanılmaz. Özel değerler
`sayı değil`, `sonsuz` ve `-sonsuz`dur.

TANIMLI (K-588): Geri okuma sözünün iki istisnası vardır. `Ondalık` eksi sıfır
taşımadığından `-0,0` geri okununca `0,0` olur. Özel değerlerin metni `Ondalık`
olarak okunmaz. Metinden doğrudan Kayan okuma bu dilimde yoktur.

ZORUNLU (K-588): `json metni` aynı gösterimi noktayla yazar. Sonlu
olmayan değer, iç içe olsa bile, C037 çalışma hatasıdır; kısmi JSON üretilmez.

## Belirlenim

ZORUNLU (K-588): Bu bölümdeki her işlemin sonucu Linux x86_64, macOS arm64 ve
Windows x86_64'te bit düzeyinde aynıdır. İşlemler saftır: yetkinlik istemez,
IO izine olay yazmaz. Bugün macOS arm64'te sınandı; öbür iki platform CI'da
sınanır.
