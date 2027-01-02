# 04 — Türler

Normatif kaynak: RFC-0007, RFC-0008, RFC-0013 (üçü de geçici kabul).
Tanı kodları: T bölümü.

## Tür envanteri

TamSayı (i64) · Ondalık (keyfî katsayılı onluk: gövde × 10⁻ᵏ) · Metin · Mantıksal ·
Liste\<T\> · Sözlük\<Metin, T\> (ekleme sırası korunur) · Seçenek\<T\> ·
Sonuç\<T\> (hata tarafı daima Hata) · Hata · Tarih · Saat · Süre · yapı
türleri · görev/ağ yanıtı (yüzeyleri RFC-0011/golden 24-27'de) · Baytlar
(değişmez oktet dizisi; yalnız Sonuç ve Seçenek içinde taşınır, kuralları
[spec/26](26-binary-yukleme-ve-dosya-yasam-dongusu.md)'da) · Kayan32 ve
Kayan64 (ikilik kayan nokta; hiçbir sayı türüyle örtük karışmaz, kuralları
[spec/32](32-ikilik-kayan-nokta.md)'de).

Ondalık tek profesyonel onluk sayı türüdür; katsayı ve ölçek sabit bir makine
kelimesine sığmak zorunda değildir. Tam işlemler ve sonsuz bölme bağlamı
spec/16'da tanımlıdır.

## Değişmezlik ve çıkarım (TANIMLI)

- Tür bildirimi ifadelerde yazılmaz; tür ilk değerden çıkarılır. Yapı
  alanları istisnadır: public yüzeyde tür **ZORUNLU** yazılır (RFC-0007).
- Bir adın türü sonradan **değişemez** (T002); yeni anlam yeni ad ister.
- Bir listenin bütün öğeleri aynı türdendir (T011); sözlük değer türü
  sözlüğün türüne uyar (T021).

## Boş koleksiyon çıkarımı (TANIMLI — K-045)

`boş liste` / `boş sözlük` belirsiz öğe/değer türüyle doğar; **ilk**
ekleme/atama türü somutlar ve bağlamı günceller. Yapılar da liste öğesi
olabilir (K-060: kayıt tabloları); CSV satırları Metin değerli sözlüklerdir
(K-062). Belirsizken okuma
(`ilki`, gezme, `değeri`) derleme hatasıdır. Boş sabit, somut eşiyle
yeniden atamada iki yönde uzlaşır — bu T002 sayılmaz. Mantıksal bir ad
tek başına koşuldur: `hazır ise` (K-044); Mantıksal olmayan ad T005.

## Listeden değerle silme (TANIMLI — K-611)

TANIMLI (K-611): `listeden x i sil`, `x`e eşit ilk öğeyi çıkarır; eşit öğe
yoksa liste değişmez. TamSayı, Ondalık ve Metin listelerinde açıktır; Ondalık
öğeler değerce karşılaştırılır (`1,5` ile `1,50` eşittir).

YASAK (K-611): Öğesi sözlük, yapı ya da başka bir tür olan listede değerle
silme T011 derleme hatasıdır. Kalacak öğeler yeni bir listeye eklenir.

## Metin harf dönüşümü (TANIMLI — A07)

`büyük harflisi` ve `küçük harflisi` Türkçe kuralla çevirir: `i` ↔ `İ`
(U+0130) ve `ı` (U+0131) ↔ `I`. Öteki bütün karakterler Unicode'un yerelden
bağımsız genel eşlemesiyle çevrilir; tek karakter birden çok karaktere
dönüşebilir (`ß` → `SS`). Sonuç çalışılan ortamın yerel ayarına bağlı
değildir. Bu, Unicode'un yerelden bağımsız eşlemesinden bilinçli olarak
ayrılır: orada `İ` küçültülünce `i` ile birleşen nokta (U+0307), `I`
küçültülünce `i` olur. ASCII protokol adlarını (başlık adı, alan adı)
karşılaştıran program bu dönüşüme güvenmemelidir: `"TITLE"`ın küçük harflisi
`"tıtle"`dır.

### Ayrık yazılmış `İ` (TANIMLI — K-600)

`I` ile birleşen noktanın (U+0307) art arda yazımı `İ` ile aynı harftir:
`küçük harflisi` ikisini de `i` yapar ve noktayı düşürür. Araya üste gelmeyen
işaretler girebilir ve yerinde kalır. Araya yeni bir harf ya da üste gelen başka
bir işaret (birleşme sınıfı 0 ya da 230) girerse nokta o `I`ya ait değildir ve
`I` → `ı` olur.

## Sayısal genişleme (TANIMLI)

TamSayı, Ondalık beklenen yerde kendiliğinden Ondalığa genişler — işlem
çağrısı dahil (Liste<TamSayı> → Liste<Ondalık> parametre, K-067); dar
ve geniş yerel çağrı kısıtları gövde/HIR denetiminden önce sıra-bağımsız
birleşir; skaler ve sayısal kapsayıcılarda nihai imza Ondalık tarafıdır ve
gelen değer yürütmede de Ondalığa çevrilir (K-581). Bu v0
korkuluğu yalnız yerel başlangıç işlemlerinde geçerlidir. Birim/paket
işlemleri K-086 ile tam ve monomorfik açık imza taşır; çağrı onları terfi
ettiremez. Tersi
örtük DEĞİLDİR: Ondalıktan tam sayıya `tam kısmı` (sıfıra doğru) ya da
`yuvarlanmışı` (yarımlar sıfırdan uzağa) ile bilinçli inilir.

## İşlem imzaları (TANIMLI — K-083/K-086 progressive disclosure)

- `<ad> al` başlangıç biçiminde parametre türleri bütün erişilebilir çağrı
  kısıtlarından önce birleştirilir; gövde ve dönüş türü nihai imzayla
  denetlenir (K-121). Parametre sayısı/türü T015/T017'ye uymak ZORUNDADIR.
- Hiç çağrılmayan çıkarımlı işlemin parametre türü yoktur (TANIMLI — K-392):
  gövdesi tür/ad denetiminden geçmez, bağlanmış HIR taşımaz ve geçerli
  program C000 iç hatası üretmez. Gövdedeki tür/ad hatası ilk erişilebilir
  çağrıyla (ana program, test ya da başka işlem) raporlanır; çağrısız
  denetim isteyen işlem `<ad> <Tür> olarak al` açık imzasını yazar.
- `<ad> <Tür> olarak al` açık biçiminde bütün parametreler tanımın
  sözleşmesidir. İşlem hiç çağrılmadan gövdesi bu türlerle denetlenir; dönüş
  türü gövdeden o anda çıkarılır ve imza çağrıyla terfi etmez.
- Açık ve çıkarımlı parametre aynı işlemde karıştırılamaz (T037); bilinmeyen
  tür T038'dir. Tür yazımı: basit tür/yapı adı veya `T listesi`, `T sözlüğü`,
  `T seçeneği`, `T sonucu` kontrollü Türkçe biçimleridir.
- Açık Ondalık parametreye TamSayı (ve kapsayıcı eşleri) kayıpsız genişler;
  runtime değeri de dönüştürülür, statik/gerçek tür ayrışmaz.
- Birim/paket üzerinden dışa açılan her işlem bütün parametrelerini ve
  `<Tür> döndürür` / `değer döndürmez` satırını yazmak ZORUNDADIR (T039).
  Bildirim gövde dönüşüyle birebir uyuşur (T040–T042); v1 public modeli
  monomorfiktir ve kaynak ABI kuralları spec/10'dadır.

Özyinelemeli çağrının türü “o ana dek görülen dönüşlerden” çıkarılır; bu yüzden
temel durum özyinelemeli çağrıdan önce en az bir dönüş vermiş olmalıdır (T035).

## Dönüş birleşimi (TANIMLI — RFC-0008)

Bir işlemin dönüş kümesi birleşir:

- {T} → T
- {T, `yok`} → Seçenek\<T\> (yalnız `yok` **YASAK**: içi belirlenemez, T018)
- {T, `hatasını döndür`} → Sonuç\<T, Hata\> (kaynak gösterimi `Sonuç<T>`;
  yalnız hata **YASAK**, T018)
- İki farklı değer türü **YASAK** (T018).

Değer dönmeden biten yol (TANIMLI — K-582): `<Tür> döndürür` bildirimi olmayan
işlemin bazı yolları değer döndürmeden bitebilir; derleme bunu reddetmez. Çağrı
o yola düşer ve değeri kullanılırsa yürütme çağrının satırında C036 ile durur.
Değeri kullanılmayan çağrı hata vermez. Bildirimli işlemde aynı durum T042'dir.

Başarı dalları otomatik sarmalanır: `sayıyı döndür`, Sonuç\<TamSayı\>
işlemde başarı olarak sarılır.

Hata `kod/mesaj/neden/veri` alanlı birinci sınıf türdür. `sonucun hatası`
Hata üretir; alanlar ve üretim kuralları spec/15'tedir.

## Akış-duyarlı daraltma (TANIMLI — K-037)

`X varsa` / `X başarılıysa` / `X başarısızsa` kollarında ve bunların
`değilse` tersinmelerinde `X in değeri` / `X in hatası` erişimi güvenlidir.
Bu dalların DIŞINDA korumasız erişim **YASAK**tır (T036 — derleme hatası).
Daraltma bilinçli olarak dardır: tek koşullu kol + `değilse`; tam veri
akışı analizi yoktur (anlaşılabilirlik ilkesi). C008/C009 çalışma zamanı
kodları yalnız iç savunmadır; kullanıcı programı onları göremez.

Daraltma çağıranın sembolüne aittir (ZORUNLU — K-380): çağrılan işlemin
gövdesi çağıranın daraltmalarını görmez; aynı adlı yereli korumasız açmak
T036'dır. İşlemin kendi dallarının bitişi de çağıranın daraltmasını
kaldırmaz.

Yeniden atama daraltmayı düşürür (ZORUNLU — K-558): adı yeniden bağlayan
cümleden sonra korumasız erişim T036'dır ve değer yeniden kontrol edilir.
Döngü gövdesinde atanan adın daraltması gövdenin başında düşer. Dalda düşen
daraltma dallardan sonra da düşüktür; kardeş dalı etkilemez.
