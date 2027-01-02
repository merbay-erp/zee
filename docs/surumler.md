# Sürüm notları

> `a57290f7a1c1fad07cda3f266b2a221f09aa6404` için [K-298 yerel kabulü](urunlesme-k298-kabul-20261016.md) dört stdio kohortunda gözlemsel p95 200 ms hedefini, macOS teslim/kurulum, ordinary UTF-16 ve dar IDE işlev kabulünü kaydeder. Aynı SHA'da ikinci RSS ve dört ASan/Miri3/tam RC kapısı geçti; K-298 dar kabulü kapalı, P19 kısmi kalır. Belge takip commit’i gerçek dış son kapı makbuzuna bağlıdır. [S4](urunlesme-s4-kabul-20261015.md) ve [S3](urunlesme-s3-kabul-20261015.md) kendi kaynaklarında tarihseldir; ürün, insan, fiziksel platform ve yayın kapıları açıktır.

Her sürüm: ne eklendi, ne değişti, neyin sözü verildi. Kırıcı değişiklik
sessizce yapılamaz (master plan bölüm 23) — burada duyurulur.

## 2 Ocak 2027 — Sözlük ve yapı listesinden silme (geliştirme)

- **Derleyici (K-611).** Öğesi sözlük ya da yapı olan listede
  `kayıtlardan kaydı sil` artık derleme hatasıdır (T011). Önceden derleniyor ama
  hiçbir öğeyi çıkarmıyordu. Sayı ve metin listelerinde silme değişmedi.
- **Deneme alanı (K-611).** Tarayıcıda çalışan derleyici bu değişiklikle yeniden üretildi.

**Göç:** Bu satırı kullanan program yeni sürümde derlenmez. Kalacak öğeleri yeni bir
listeye ekleyin. Satır yalnız türü belli boş bir liste kurmak için yazıldıysa
`0 kez tekrarla` bloğunun içinde bir örnek eklemek yeter: blok çalışmaz, öğe türü
belirlenir.

## 29 Aralık 2026 — DAV yöntemleri ve takvim keşfi (geliştirme)

- Ayrı DAV adresinde COPY ve MOVE artık doğru kökende denetleniyor. Geçerli
  istek, desteklenmeyen yöntem için 501 alır. Kaynak taşınmaz, kopya oluşmaz.
- Zamanlama için DAV POST rotası bulunan yolda OPTIONS yanıtı artık
  `calendar-auto-schedule` özelliğini de bildiriyor. Normal form rotaları
  bunu açmaz.

K-608 için göç gerekmiyor. Bir önek birden çok koleksiyona hizmet veriyorsa
uygulamanın ilan ettiği zamanlama alanını da kontrol edin.

## 29 Aralık 2026 — Site kaydırırken bölümler beklemeden görünür (geliştirme)

- **Site (K-607).** Aşağı kaydırırken kartlar ve kod örnekleri artık hiçbir an gizli
  kalmaz. Önceden öğe ekrana girdikten sonra açılıyor, hızlı kaydırmada bölümler geç
  yüklenmiş gibi görünüyordu. Şimdi içerik hep yerindedir; yalnız kısa bir kayma yapar.
- Örnek defterinde sekme değişince kod daha çabuk açılır.

**Göç:** Yok.

## 29 Aralık 2026 — Sitenin yeni görünümü: canlı çini duvarı (geliştirme)

- **Site (K-606).** Ana sayfanın kapağı ve iç sayfaların başlıkları artık canlı bir
  Selçuklu çini duvarıdır: önce altın çizgiler çekilir, sonra karolar sırlanır; ışık
  imleci izler. Örnek cümlenin sözcükleri sırayla oturur, yüklem yerine geçince
  duvardan bir ışık dalgası geçer.
- Örnek defteri, dört söz karoları ve manifesto şeridi yenilendi. Manifestodaki on
  altı kollu yıldız sayfa kaydıkça çizilir. Sekiz köşeli yıldız, İznik bordürü ve
  lale korunur.
- Cihazda hareketi azalt seçeneği açıksa animasyonlar kapanır, duvar durağan çizilir.
  WebGL ya da betik yoksa içerik ve durağan desen görünür.

**Göç:** Yok. Dil, derleyici ve örnek kodlar değişmedi.

## 29 Aralık 2026 — Dosya taşırken mevcut hedef korunur (geliştirme)

Başka bir program taşıma sırasında aynı adla dosya oluşturursa Zee
kaynağı ve o dosyayı korur. `atomik taşımayı dene` işlemi C013 döndürür.
Aygıtlar arası kopyanın son adımında da aynı kural geçerlidir. Hedefi tek
adımda koruyamayan dosya sistemlerinde taşıma başarısız olur.

Kaynak kodunda değişiklik gerekmiyor. Çakışma durumunda yeni bir hedef
adıyla tekrar deneyebilirsiniz.

## 29 Aralık 2026 — Dosya aktarımında tur sınırı (geliştirme)

- **Dosya aktarımı (K-565).** Giden tampon kısmen doluyken son parça,
  256 KiB sınırını aşabiliyordu. Ham dosya ve satırlı Base64 aktarımında
  kalan baytlar sonraki turda gönderilir. İçerik, dönen bayt sayısı ve
  süre hesabı değişmedi. Uygulamalarda değişiklik gerekmiyor.

## 28 Aralık 2026 — Uzun Ondalık değerlerde metin bütçesi (geliştirme)

32 bit hedeflerde çok büyük Ondalık değerlerin metin, JSON ve para gösterimi
için gereken alan eksik hesaplanabiliyordu. K-566 ile 16 MiB sınırı metin
üretilmeden önce denetlenir. Sınırı aşan dönüşüm C024 verir. Sayıların
hassasiyeti ve yazımı değişmez. Kaynak kodunda değişiklik gerekmez.

## 28 Aralık 2026 — CI, doğrulanmış yayın paketini kurabilir (geliştirme)

- **`dil-kur` eylemi (K-602).** `paket-surum` ile `paket-sha256` verilirse
  derleyici kaynaktan derlenmez; yayımlanmış Linux x64 paketi indirilir. Paketin
  özeti deponuzda sabitlediğiniz değerle, ikilinin sürümü ve kaynağı paketle
  eşleşmezse iş durur. İki girdi de boşsa davranış aynıdır: kaynaktan derlenir.

**Göç:** Gerekmez. Kipi kullanmak için özeti sürüm sayfasındaki
`ZEE-PAKETLERI.sha256` dosyasından alıp iş akışınıza yazın.

## 28 Aralık 2026 — Ayrık yazılmış "İ" doğru küçülür (geliştirme)

- **Metin (K-600).** `I` ile birleşen noktadan (U+0307) oluşan "İ" de
  `küçük harflisi` ile `i` olur. Önceden noktalı bir `ı` çıkıyordu; ekranda aynı
  görünen iki ad küçültülünce eşit olmuyordu. Tek karakterlik `İ` hep doğruydu.
- **Playground (K-599).** Tohum artık tam okunur: 0 ile 18446744073709551615
  arasındaki her tam sayı kendi sonucunu verir. 9007199254740992'nin üstü
  yuvarlanıyordu. Geçersiz tohum 1 sayılmaz, açık hata verir; boş alan 1'dir.
- **Playground.** Derleyicinin adresi içeriğiyle değişir. Sayfayı daha önce açmış
  tarayıcı eski derleyiciyi önbellekten kullanmayı sürdürebiliyordu.

**Göç:** Kaynak değişikliği gerekmez. Küçültülmüş metni saklayan program, ayrık
yazılmış "İ" içeren eski kayıtları bir kez yeniden üretmelidir.

## 28 Aralık 2026 — Fazla girintili satır sessizce atlanmaz (geliştirme)

- **Erken hata (K-598).** Üstünde onu açan bir blok satırı olmayan girintili
  satır artık derlemede S005 verir. Önceden `dil denetle` temiz diyor, program
  o satırları hiç çalıştırmıyordu; içinde anlamsız yazı olsa bile uyarı yoktu.
- Kural kökte, blokların içinde ve dosyanın ilk satırında aynıdır. Yorum ve boş
  satırların girintisi önemli değildir.
- Site kaynağındaki ve çevrimdışı playground bu kuralla yeniden üretildi.

**Göç:** S005 alan satırı üstündeki satırın hizasına getirin. Bu satırlar bugüne
kadar çalışmıyordu: hizalayınca çalışmaya başlarlar, bu yüzden ne yaptıklarını
okuyun. Yayımlanmış bütün 1.x sürümleri etkilenir.

## 27 Aralık 2026 — Yeniden atanan değer yeniden kontrol edilir (geliştirme)

- **Erken hata (K-558).** `bulunan varsa` dalında `bulunan` yeniden atanırsa
  değeri artık kontrol edilmeden okunamaz: derleme T036 verir. Önceden denetim
  temiz geçiyor, yeni değer boşsa program çalışırken C008 ile duruyordu. Aynı
  kural `başarılıysa` ve `başarısızsa` dallarında da geçerlidir.
- **Döngüler.** Gövdesinde yeniden atanan ad, gövdenin başında da yeniden
  kontrol ister; ikinci turda okunan değer birinci turda atanandır.
- Atamadan önceki okuma ve kardeş dallar etkilenmez.
- **Playground.** Site kaynağındaki ve çevrimdışı playground bu kuralla ve
  aşağıdaki K-589, K-590 kurallarıyla yeniden üretildi (K-597).

**Göç:** T036 alan program, atamadan sonra yeniden `varsa` (ya da `başarılıysa` /
`başarısızsa`) ile kontrol etsin veya yeni değere başka bir ad versin. Bu
değişiklik yayımlanmış sürümlerde yoktur.

## 27 Aralık 2026 — Kayan nokta türleri (geliştirme)

- **İki yeni tür (K-588).** `kayan 3,14` bir `Kayan64`, `kayan32 3,14` bir
  `Kayan32` değeridir. Hızlı ve sabit boyutlu sayısal hesap içindir; sonuçlar
  yuvarlanır (`kayan 0,1 ile kayan 0,2 nin toplamı` 0,30000000000000004 verir).
- **`Ondalık` değişmez.** `0,1 ile 0,2 nin toplamı` yine tam 0,3'tür. Para ve
  kesin hesap için `Ondalık` kullanın.
- **Örtük dönüşüm yoktur.** Kayan değer başka sayı türüyle karışırsa T072 verir.
  Dönüşüm açık yazılır: `değerin kayan64 yaklaşığı`, `değerin genişletilmişi`,
  `değerin ondalığını almayı dene`.
- **Taşma ve sıfıra bölme hata değildir;** sonuç `sonsuz` ya da `sayı değil`dir.
- **Sınırlar.** Kayan listede değerle arama (`listede x varsa`, T021) ve silme
  (`listeden x i sil`, T011) bu sürümde derleme hatasıdır. Kayan değer sözlük
  değeri olamaz ve sıralanamaz. Karekök ve tipli dizi henüz yoktur.
- **Playground.** Site kaynağındaki ve çevrimdışı playground 1.4.0-dev
  kaynağından yeniden üretildi; Kayan türleri orada da çalışır.

**Göç:** gerekmez. `kayan` ayrılmış sözcük değildir; bu adı kullanan programlar
aynı çalışır. Bu değişiklik yayımlanmış sürümlerde yoktur.

## 26 Aralık 2026 — Döngü adları ve sabit adresler (geliştirme)

Çalışırken bozulan üç yazım artık derlemede reddedilir. Bu değişiklik
`v1.3.0`da yoktur; sonraki sürüme girer.

- **Döngü adı (K-590).** `her öğe için` ve aralık döngüsü, dışarıda başka türde
  tanımlı aynı adın türünü değiştiremez; derleme T002 verir. `diye sor`
  cevabının yazıldığı `yanıt` adı için de aynısı geçerlidir. Önceden döngü hiç
  çalışmayınca ad eski türünde kalıyor ve program C000 ile durabiliyordu.
- **Rota adresi ve dinleyici adı (K-589).** İkisi de tırnak içinde doğrudan
  yazılır; adla verilirse derleme T034 verir. Önceden program derleniyor, ama
  o rotaya gelen istek 500 alıyordu.

**Göç:** döngüde dıştaki adı başka türde kullanan bir program, döngü hep
çalıştığı için bugün doğru sonuç veriyor olabilir; artık derlenmez. Döngüdeki
ya da dıştaki ada başka bir ad verin.

## K-594 — Site dağıtımının aktarım klasörü (27 Aralık 2026)

- Resmî sitenin dağıtım betikleri dosyaları artık sunucuda her koşuda yeni açılan,
  yalnız dağıtım kullanıcısına açık bir klasöre aktarır ve sonunda siler. Önceden
  bilinen adlı bir `/tmp` klasörü kullanılıyordu (GB-247).
- **Göç:** `ZEE_UZAK_KOK` ayarı kalktı. Betikleri kendi sitesine uyarlayanlar aynı
  değişikliği alsın. `dil` ve yayın paketleri değişmedi.

## 27 Aralık 2026 — v1.3.0 yayımlandı (yayın)

[v1.3.0](https://github.com/merbay-erp/zee/releases/tag/v1.3.0) yayımlandı. Linux x86_64, macOS arm64 ve Windows x86_64 için
imzalı paketler, özet dosyası ve yayın makbuzu aynı sayfadadır. Paketler
Ubuntu 24.04, Windows 10 22H2 ve macOS 15 sanal makinelerinde kuruldu,
çalıştırıldı ve kaldırıldı; fiziksel cihaz kanıtı yoktur. `dil sürüm` çıktısı
`1.3.0` ve `stable` gösterir.

- **Ondalık parametre (K-581).** Hem tam sayı hem ondalıkla çağrılan türsüz
  parametrede bölme düzelir: 5'in 2'ye bölümü 2 değil 2,5 olur.
- **İstek ve dosya sınırları (K-586, GB-245).** Oran sayacı, bağlantı sınırı,
  veritabanı isteği ve dosya yazımında dört dayanıklılık düzeltmesi.
- **Ondalık bölme (K-584).** Hızlandı; sonuçlar değişmez.
- **Açık hata iletileri (K-582).** Değer dönmeden biten işlem C036, iki hatalı
  yazım da derlemede T006 ve T062 verir.
- **CalDAV zamanlama başlıkları (K-498).** DAV rotaları üç başlığı daha destekler.

Web uygulaması yayımlayanlar güncellesin: yeni paketi kurun, uygulamayı yeni
`dil` ile yeniden başlatın. Eski sürümler yayında kalır ama bu düzeltmeleri
taşımaz.

**Göç:** türü yazılmamış bir parametreyi hem tam sayı hem ondalıkla
çağırıyorsanız çıktısını gözden geçirin; bazı değerler `1` yerine `1,0` yazılır.
Öbür adımlar aşağıdaki kayıtlardadır. Katılımcı oturumları, fiziksel Windows
denemesi ve bağımsız güvenlik incelemeleri açık kalır.

Yayın doğrulandıktan sonra site `v1.3.0`'a çevrildi ve geliştirme hattı
`1.4.0-dev` serisine döndü: kaynaktan derlenen etiketsiz ikili `1.4.0-dev` ve
`beta` gösterir. VS Code eklentisi 0.2.0, `v1.3.0` paketinin macOS arm64
`dillsp` ikilisiyle sınandı.

## 26 Aralık 2026 — v1.3.0 hazırlanıyor (geliştirme)

Kaynak ağacı 1.3.0'a geçti. `v1.3.0`, `v1.2.1`den sonra birleşen değişiklikleri
taşıyacak:

- **CalDAV zamanlama başlıkları (K-498).** DAV rotaları üç başlığı daha destekler.
- **Ondalık parametre (K-581).** Hem tam sayı hem ondalıkla çağrılan türsüz
  parametrede bölme düzelir; bazı programların çıktısı `1` yerine `1,0` olur.
- **Açık hata iletileri (K-582).** Değer dönmeden biten işlem C036, iki hatalı
  yazım da derlemede T006 ve T062 verir.
- **Ondalık bölme (K-584).** Hızlandı; sonuçlar değişmez.
- **İstek ve dosya sınırları (K-586, GB-245).** Dört dayanıklılık düzeltmesi.

Yeni yüzey eklendiği için küçük sürümdür. **Göç:** türü yazılmamış bir
parametreyi hem tam sayı hem ondalıkla çağırıyorsanız çıktısını gözden geçirin;
öbür adımlar aşağıdaki kayıtlardadır. Etiket henüz atılmadı; yayımlanana kadar
indirilebilir son sürüm v1.2.1'dir.

Site kaynağında geliştirici araçları bölümü hazırlığı gösterir, playground
1.3.0 kaynağından yeniden üretildi ve sürüm notlarının indirilebilir kopyası
yenilendi. Canlı site yayından sonra güncellenir.

## 26 Aralık 2026 — İstek ve dosya sınırları (geliştirme)

Dört dayanıklılık düzeltmesi (K-586):

- Uç nokta oran sayacı, yolu sabit yazılmış her rotayı ayrı sayar. Önekli
  rotalar ve bilinmeyen adresler istemci başına ortak sayaçları kullanır.
- Oran sayacında ve `uzak_adres_bağlantı_sınırı`nda IPv6 istemcisi /64
  önekiyle tanınır.
- Veritabanı isteği geri alınamazsa sonraki istek yeni bağlantıyla başlar.
- Dosya taşıma ve görsel küçültme, hedef adındaki sembolik bağı izlemez;
  değişen dosyanın yeni içeriği yazılırken yalnız sahibine açıktır.

**Göç:** çoğu program için gerekmez. Aynı /64 ağından çok sayıda bağlantı
bekliyorsanız `uzak_adres_bağlantı_sınırı`nı yükseltin. Bu değişiklik
yayımlanmış sürümlerde yoktur.

## 26 Aralık 2026 — Ondalık ve denetim düzeltmeleri (geliştirme)

- **Ondalık parametre (K-581).** `sayıyı al` gibi türü yazılmamış bir parametre
  hem tam sayı hem ondalıkla çağrılıyorsa, verilen tam sayı artık ondalığa
  çevrilir. Bölme sonucu düzelir: 5'in 2'ye bölümü 2 değil 2,5 olur. Çıktı
  biçimi de değişir: `1` yazan yerde `1,0`, `tutar: 5` yazan yerde `tutar: 5,0`
  yazılır. Yalnız tam sayıyla çağrılan işlemler ve türü açıkça yazılmış
  parametreler değişmez. `v1.2.1` ve öncesi etkilenir.
- **Değer dönmeden biten işlem (K-582).** Değeri beklenirken değer döndürmeden
  biten işlem "derleyici hatası" yerine C036 verir; ileti işlemin adını ve
  satırını söyler. O yola düşmeyen programlar aynen çalışır.
- **Derlemede yakalanan iki hata (K-582).** `0 1 artır` gibi sabit hedefler T006,
  `test` bloğunda `isteğin ham gövdesi` T062 verir. İkisi de çalıştığında zaten
  C000 ile duruyordu.
- **Ondalık bölme (K-584).** Bölme hızlandı; sonuçlar değişmez.

**Göç:** hem tam sayı hem ondalıkla çağrılan işlemlerinizi gözden geçirin. Eski
görünümü ya da tam bölmeyi istiyorsanız sayının `tam kısmı`nı kullanın.
Sabit hedefli `artır`/`azalt` cümlesini silin.

## 26 Aralık 2026 — CalDAV zamanlama başlıkları (geliştirme)

DAV rotaları takvim davetlerinin kullandığı üç başlığı daha destekler
(RFC 6638):

- `isteğin "If-Schedule-Tag-Match" başlığı` tek bir etiketi `Metin` olarak
  verir; başlık yoksa boştur.
- `isteğin "Schedule-Reply" başlığı` `T`, `F` ya da boş metin verir.
- `yanıta "Schedule-Tag" başlığını etiket olarak ekle` başarılı yanıta
  `ETag`den bağımsız zamanlama etiketi yazar.

Tekrarlanan ya da bozuk başlık rota çalışmadan 400 alır. Etiketi karşılaştırıp
412 dönmek ve eksik `Schedule-Reply`i `T` saymak uygulamanın işidir. MOVE ve
COPY ile otomatik zamanlama duyurusu henüz yoktur. **Göç:** gerekmez; önceden
S051 ve S053 alan yazımlar artık derlenir. Bu değişiklik yayımlanmış
sürümlerde yoktur.

## 26 Aralık 2026 — Ana sayfada yerel arka uç satırı (site)

zeedili.com ana sayfasındaki Durum listesinde "Native/WASM backend" satırının
adı "Yerel arka uç" oldu. Satır, kendi makine kodu üretimi ve kendini derleme
hedefinin hazırlık aşamasında olduğunu söyler; ikisi de henüz kullanılamaz. **Göç:** gerekmez.

## 26 Aralık 2026 — v1.2.1 yayımlandı (yayın)

[v1.2.1](https://github.com/merbay-erp/zee/releases/tag/v1.2.1) yayımlandı. Linux x86_64, macOS arm64 ve Windows x86_64 için
imzalı paketler, özet dosyası ve yayın makbuzu aynı sayfadadır. Paketler
Ubuntu 24.04, Windows 10 22H2 ve macOS 15 sanal makinelerinde kuruldu,
çalıştırıldı ve kaldırıldı; fiziksel cihaz kanıtı yoktur. `dil sürüm` çıktısı
`1.2.1` ve `stable` gösterir.

Sürüm üç düzeltme taşır:

- **PostgreSQL kayıtları (GB-242).** Eylem içinde yakalanan bir okuma hatası
  önceki kayıtları artık düşürmez; kalıcı olamayan eylem başarı bildirmez.
- **Güvenlik düzeltmesi (GB-243).** E-posta gönderen denetiminin kullandığı
  kurumsal alan hesabı ASCII dışı ekleri de tanır.
- **Tarih hesabı.** Sayı sınırını aşan sonuç yanlış değer yerine C002 verir.

İlk iki kusur `v1.0.5`, `v1.1.0` ve `v1.2.0`da vardır. PostgreSQL'e yazan ya da
kurumsal alan hesabı kullanan uygulamalar güncellensin: yeni paketi kurun,
uygulamayı yeni `dil` ile yeniden başlatın. Eski sürümler yayında kalır ama bu
düzeltmeleri taşımaz.

**Göç:** gerekmez. Yeni yüzey yoktur. Katılımcı oturumları, fiziksel Windows
denemesi ve bağımsız güvenlik incelemeleri açık kalır.

Yayın doğrulandıktan sonra site `v1.2.1`'e çevrildi; ana sayfadaki durum
satırı ilk ve güncel sürümü gösterir. Geliştirme hattı `1.3.0-dev` serisine
döndü: kaynaktan derlenen etiketsiz ikili `1.3.0-dev` ve
`beta` gösterir. VS Code eklentisi 0.2.0, `v1.2.1` paketinin macOS arm64
`dillsp` ikilisiyle sınandı.

## 25 Aralık 2026 — v1.2.1 hazırlanıyor (geliştirme)

Kaynak ağacı 1.2.1'e geçti. `v1.2.1`, `v1.2.0`dan sonra birleşen üç düzeltmeyi
taşıyacak:

- **PostgreSQL kayıtları (GB-242).** Eylem içinde yakalanan bir okuma hatası
  önceki kayıtları artık düşürmez; kalıcı olamayan eylem başarı bildirmez.
- **Güvenlik düzeltmesi (GB-243).** E-posta gönderen denetiminin kullandığı
  kurumsal alan hesabı ASCII dışı ekleri de tanır.
- **Tarih hesabı.** Sayı sınırını aşan sonuç yanlış değer yerine C002 verir.

İlk iki kusur `v1.0.5`, `v1.1.0` ve `v1.2.0`da vardır. PostgreSQL'e yazan
uygulamalar yayımlanınca güncellensin. Yeni yüzey yoktur, bu yüzden yama
sürümüdür. **Göç:** gerekmez. Ayrıntı aşağıdaki kayıtlardadır. Etiket henüz
atılmadı; yayımlanana kadar indirilebilir son sürüm v1.2.0'dır.

Site kaynağında geliştirici araçları bölümü hazırlığı gösterir, playground
1.2.1 kaynağından yeniden üretildi ve sürüm notlarının indirilebilir kopyası
yenilendi. Canlı site yayından sonra güncellenir.

## 25 Aralık 2026 — Kurumsal alan hesabı ASCII dışı ekleri tanır (geliştirme)

**Güvenlik düzeltmesi (GB-243).** `alanının kurumsal alanı`, kamu son eki
listesindeki ASCII dışı ekleri artık atlamaz; `xn--` ile yazılan adlarda doğru
sonucu verir. Önceki sürümlerde bu eklerin altındaki iki ayrı alan aynı kuruma
ait görünebiliyor, e-posta gönderen denetimi (DMARC gevşek hizası) bu eklerde
zayıf kalıyordu. `com.tr` gibi ASCII ekler etkilenmez (K-578). **Göç:** gerekmez.

## 25 Aralık 2026 — Eylem içinde yakalanan okuma hatası kaydı düşürmez (geliştirme)

**Doğruluk düzeltmesi (GB-242).** Bir eylem ya da istek PostgreSQL'e yazdıktan
sonra yapılan `okumayı dene` hata verir ve program bu hatayı yakalarsa önceki
kayıtlar artık korunur. Önceki sürümlerde eylem başarılı bitmiş görünürken bu
kayıtlar geri alınabiliyordu. Kayıtlar kalıcı olamadıysa eylem artık başarı
bildirmez, C021 verir (K-577).

PostgreSQL kullanan ve bir eylemde yazmadan sonra okuyan uygulamalar etkilenir.
Düzeltmeyi taşıyan sürüm çıkana kadar bu okumayı `N saniye içinde` bloğuna alın.
**Göç:** gerekmez.

## 25 Aralık 2026 — Çok uzak tarihlerde taşma hatası (geliştirme)

`gün sonrası` ve `arasındaki günler` sonucu sayı sınırına sığmadığında program
artık C002 hatasıyla durur. Önceki sürümler bu durumda hata vermeden yanlış
tarih ya da gün sayısı yazıyordu (K-572). Yalnız milyarlarca yıl ötedeki
tarihler etkilenir; gerçek takvim hesaplarının sonucu değişmez. **Göç:** gerekmez.

## 25 Aralık 2026 — v1.2.0 yayımlandı (yayın)

[v1.2.0](https://github.com/merbay-erp/zee/releases/tag/v1.2.0) yayımlandı. Linux x86_64, macOS arm64 ve Windows x86_64 için
imzalı paketler, özet dosyası ve yayın makbuzu aynı sayfadadır. Paketler
Ubuntu 24.04, Windows 10 22H2 ve macOS 15 sanal makinelerinde kuruldu,
çalıştırıldı ve kaldırıldı; fiziksel cihaz kanıtı yoktur. `dil sürüm` çıktısı
`1.2.0` ve `stable` gösterir.

**Güvenlik düzeltmesi içerir (GB-241).** `v1.0.5` ve `v1.1.0` etkilenir.
Dosya yükleme rotası olan uygulamalar `v1.2.0`'a geçsin: yeni paketi kurun,
uygulamayı yeni `dil` ile yeniden başlatın. Eski sürümler yayında kalır ama
bu düzeltmeyi taşımaz.

Sürüm ayrıca e-posta hatasının türünü ve aşamasını, `?starttls=required`
seçeneğini, yerel e-posta testleri için sınama sertifikasını ve HTTPS reddinin
nedenini getirir. Ayrıntı aşağıdaki 24 Aralık kayıtlarındadır.

**Göç:** `yukleme_` ile başlayan kendi alan adınız varsa adını değiştirin.
E-posta hatasında `hatanın sınıfı` `geçici` ise yeniden gönderen programda
kalıcı ret ve belirsiz teslim artık yeniden gönderilmez. Başka değişiklik
gerekmez. Katılımcı oturumları, fiziksel Windows denemesi ve bağımsız güvenlik
incelemeleri açık kalır.

Yayın doğrulandıktan sonra site `v1.2.0`'a çevrildi ve geliştirme hattı
`1.3.0-dev` serisine geçti: kaynaktan derlenen etiketsiz ikili `1.3.0-dev` ve
`beta` gösterir. VS Code eklentisi 0.2.0, `v1.2.0` paketinin macOS arm64
`dillsp` ikilisiyle sınandı.

## 25 Aralık 2026 — v1.2.0 hazırlanıyor (geliştirme)

Kaynak ağacı 1.2.0'a geçti. `v1.2.0`, `v1.1.0`dan sonra birleşen değişiklikleri
taşıyacak:

- **Güvenlik düzeltmesi (GB-241).** `yukleme_` ile başlayan alanlar yalnız
  çalışma zamanından gelir; istemci bu adla alan gönderirse istek 400 alır.
  `v1.0.5` ve `v1.1.0` etkilenir. Sürüm yayımlandığında yükleme rotası
  kullanan herkes güncellesin.
- **E-posta.** Gönderim hatası türünü, aşamasını ve kesin retlerde sunucu
  kodunu taşır. `?starttls=required` şifresiz devam etmeyi kapatır.
  `e_posta_test_güven_kökü` yerel testte sınama sertifikasına güvenir.
- **HTTPS.** Reddedilen bağlantı nedenini söyler; sertifika doğrulaması
  değişmedi.

Yeni yüzey eklendiği için yama değil küçük sürümdür. **Göç:** kendi formunda
ya da adresinde `yukleme_` ile başlayan alan adı kullanan uygulama adı
değiştirir. Programınız e-posta hatasında `hatanın sınıfı` `geçici` ise
yeniden gönderiyorsa kalıcı ret ve belirsiz teslim artık yeniden gönderilmez.
Ayrıntı aşağıdaki 24 Aralık kayıtlarındadır. Etiket henüz atılmadı;
yayımlanana kadar indirilebilir son sürüm v1.1.0'dır.

## 24 Aralık 2026 — Yükleme alanları yalnız çalışma zamanından gelir (geliştirme)

`yukleme_` ile başlayan alanları (`yukleme_gecici_yolu`, `yukleme_sha256`,
`yukleme_bayti`, `yukleme_dosya_adi`, `yukleme_bildirilen_tur`) artık yalnız
çalışma zamanı yazar. Adresin sorgusunda ya da web rotasına gelen form
gövdesinde adı bu önekle başlayan bir alan gönderen istek 400 alır ve rota
çalışmaz. Önceden bu denetim yalnız çok parçalı formun metin alanlarında
vardı; öbür yollarda istemcinin verdiği değer rotaya ulaşabiliyordu
(güvenlik düzeltmesi, GB-241).

Göç: dosya yükleyen rotalarda değişiklik gerekmez. Kendi formunuzda ya da
adresinizde `yukleme_` ile başlayan bir alan adı kullandıysanız adını
değiştirin. Alanın değerinde bu metnin geçmesi sorun değildir. Makine ve DAV
rotalarının gövdesi etkilenmez. İkili yüklemede `X-Zee-CSRF` başlığı artık
kodlanarak iletilir ve rota tarafında aynı değere çözülür; doğru belirteci
gönderen istemcide hiçbir şey değişmez.

## 24 Aralık 2026 — E-posta testleri kendi sınama sertifikasına güvenebilir (geliştirme)

`proje.dil` içine `e_posta_test_güven_kökü "smtp://localhost:2525 test/ca.pem"`
yazılırsa, o yerel SMTP sunucusunun sınama sertifikası kabul edilir. Bildirim
yalnız aynı makinedeki tek hedefte geçerlidir; hedef `ağ_hedefleri` içinde de
yazılı olmalıdır. Gerçek sunuculara giden gönderimde hiçbir şey değişmez ve
sertifika denetimi kapatılamaz. Göç adımı yoktur.

## 24 Aralık 2026 — E-postada şifresiz bağlantı tümüyle kapatılabilir (geliştirme)

`smtp://` adresine `?starttls=required` eklenirse, sunucu aynı makinede olsa
bile şifreli bağlantı kurulmadan parola, adres ya da ileti gönderilmez.
Alan eklenmezse hiçbir şey değişmez; göç adımı yoktur.

## 24 Aralık 2026 — HTTPS reddi nedenini söylüyor (geliştirme)

`HTTP isteğini dene` hatasında `tür` `tls` ise `verisi` artık `neden` de
taşır: `bilinmeyen_yayıncı`, `ad_uyuşmuyor`, `süresi_dolmuş`,
`henüz_geçerli_değil`, `iptal`, `geçersiz_sertifika` ya da `el_sıkışma`.
Klasik `adresinden gelen yanıt` kalıbı aynı nedeni hata metninin sonuna
`[tls: …]` biçiminde ekler. Sertifika doğrulaması değişmedi. Göç gerekmez.
`v1.1.0` kapsamında değildir; sonraki sürümle gelir.

## 24 Aralık 2026 — E-posta hatası artık nedenini söylüyor (geliştirme)

`ileti göndermeyi dene` ve `ekli ileti göndermeyi dene` başarısız olduğunda
hata `verisi` üç alan taşır: `tür`, `aşama` ve kesin retlerde `kod`. Hata
metni aynıdır; eski programlar değişmeden çalışır. `v1.1.0` kapsamında
değildir; sonraki sürümle gelir.

- Sunucu iletiyi 4xx ile reddettiyse `tür` `geçici_ret`, 5xx ile reddettiyse
  `kalıcı_ret` olur; `kod` sunucunun yanıt kodudur.
- İleti gönderildikten sonra yanıt alınamadıysa `tür` `teslim_belirsiz`
  olur. İleti ulaşmış olabilir; yeniden göndermek alıcıya iki kez ulaştırabilir.
- `hatanın sınıfı` artık kalıcı ret için `kalıcı`, belirsiz teslim için
  `belirsiz` verir. Önceden her e-posta hatası `geçici` idi. **Göç:**
  programın `hatanın sınıfı` `geçici` ise yeniden gönderiyorsa davranışı
  değişir: kalıcı ret ve belirsiz teslim artık yeniden gönderilmez.
- Sunucunun yanıt metni, adresler ve kimlik bilgisi hata değerine girmez.
  Çalışma zamanı kendiliğinden yeniden göndermez.

## 24 Aralık 2026 — v1.1.0 yayımlandı (yayın)

[v1.1.0](https://github.com/merbay-erp/zee/releases/tag/v1.1.0) yayımlandı. Linux x86_64, macOS arm64 ve Windows x86_64 için
imzalı paketler, özet dosyası ve yayın makbuzu aynı sayfadadır. Paketler
Ubuntu 24.04, Windows 10 22H2 ve macOS 15 sanal makinelerinde kuruldu,
çalıştırıldı ve kaldırıldı; fiziksel cihaz kanıtı yoktur. `dil sürüm` çıktısı
`1.1.0` ve `stable` gösterir. `v1.0.5` yayında kalır.

`v1.0.5`e göre üç ekleme var: `dil dene --sıkı` ile WASM ABI v3'teki
`dil_sonuc_durumu` ve `dil_sonuc_tani_baslangici` dışa aktarımları. Aradaki
düzeltmeler aşağıdaki 22–24 Aralık kayıtlarındadır. İmza doğrulama betiği bu
etiketten itibaren `xxd` istemez.

Göç: `v1.0.5` ile yazılmış Zee projelerinde değişiklik gerekmez; kırıcı
değişiklik yok. Katılımcı oturumları, fiziksel Windows denemesi ve bağımsız
güvenlik incelemeleri açık kalır.

Yayın doğrulandıktan sonra geliştirme hattı `1.2.0-dev` serisine geçti:
kaynaktan derlenen etiketsiz ikili `1.2.0-dev` ve `beta` gösterir. İndirilen
`v1.1.0` paketleri değişmez.

## 24 Aralık 2026 — Kurulum sayfası hazır paketle başlıyor (site)

zeedili.com [kurulum sayfasının](https://zeedili.com/indir/) ilk bölümü artık
hazır paketten kurulumdur: arşivi indir, aç, `kur.sh` ya da `kur.ps1` ile kur,
`dil sürüm` ile dene. Bu yol Rust, git ya da derleyici istemez. Arşiv özeti,
yayıncı imzası ve kaldırma ikinci bölümdedir. Kaynaktan derleme sayfanın sonuna
indi; katkı verenler ve hazır paketi olmayan platformlar içindir. Öğren
sayfasındaki "Beş dakikada başla" adımları da hazır paketi gösterir. Kurulum
betikleri ve dil davranışı değişmedi; sayfa `v1.0.5` paketlerini gösterir.

Platformlar bölümündeki Linux kartı düzeltildi: kart eski bir derlemenin
Debian 12 ve AlmaLinux 9.8 (glibc 2.34) sonucunu anıyordu. `v1.0.5` Linux
paketi glibc 2.39 ve OpenSSL 3 ister; kart artık bunu söyler ve daha eski
dağıtımları kaynaktan derlemeye yönlendirir. Aynı bölüm kısa ekranlarda
(1366×657) bir ekrandan 17 piksel uzundu; kart iç boşlukları daraltıldı.

Windows kartı da aynı pakete göre yazıldı. Kart Server Core ve Nano Server
provalarını anıyordu; bunlar daha eski ikililerle yapılmıştı. `v1.0.5` paketi
ağ bağlantısı olmayan Windows 10 22H2 sanal makinesinde kuruldu, çalıştı ve
kaldırıldı; fiziksel cihaz denemesi açıktır. Statik C çalışma zamanı bilgisi
değişmedi. macOS kartı da paketin macOS 15 arm64 sanal makinesinde kurulup
çalıştığını, kaldırıldığını ve Intel paketi bulunmadığını söyler.

Aynı bölümdeki Windows 10 notu rc.5 denemesini ayrıntısıyla anlatıyor,
`v1.0.5` paketini tek cümleyle geçiyordu. Not artık `v1.0.5` paketinin
22 Aralık 2026 sanal makine doğrulamasıyla başlar ve bunun fiziksel cihaz
kanıtı olmadığını söyler. Varsayılan `Restricted` yürütme ilkesinin betikleri
çalıştırmadığı, rc.5 denemesinde geçici `RemoteSigned` kullanıldığı ve
`Restricted` altında kurulumun kabul kapsamında olmadığı açıkça yazılır.
Bölümün giriş cümlesi de beta denemeleri yerine `v1.0.5` paketlerinin üç
sistemde sınandığını ve daha eski sistemlerin denenmediğini söyler.

Editör bölümü `dillsp` ikilisinin hazır paketle geldiğini, VS Code
eklentisinin ise pakette ve Marketplace'te bulunmadığını söyler; eklenti
0.2.0 macOS arm64 `dillsp` 1.0.5 ikilisiyle sınandı, gerçek VS Code içinde
denenmedi. Kurulumsuz bölümü tarayıcıdaki derleyicinin sitenin kaynağından
üretildiğini ve indirilen paketle aynı sürüm olmayabileceğini ekler.

Kapsam notu `v1.0.5` için açık kalanları da sayar: bağımsız güvenlik ve
kriptografi incelemesi yapılmadı, paketler yalnız sanal makinelerde sınandı,
yayıncı imzası ikililerin özet listesini kapsar ve SBOM ile provenance
kayıtları imzalı değildir. Not uyumluluk politikasına ve kararlı sürüm
kanıtlarına bağlanır.

Kaynaktan derleme bölümündeki `git clone` komutu artık `--branch v1.0.5` ile
kararlı etiketin kaynağını alır; önceki komut geliştirme dalını getiriyordu.
Bölüm Linux'ta OpenSSL geliştirme dosyaları ile pkg-config gerektiğini ve
yayın paketi dışındaki derlemenin sürüm bilgisinde `beta` kanalını
gösterdiğini de söyler.

Kurulum ve doğrulama adımları `v1.0.5` etiketindeki betiklerle karşılaştırıldı;
komutlar etiketteki `kur.sh`, `kur.ps1`, `kaldir.sh` ve `kaldir.ps1` ile
uyumludur. Üç açıklama eklendi: Windows betiği engellerse yürütme ilkesi
notuna bakılır, `Get-FileHash` özeti büyük harfle verir, imza denetimi için
macOS'un kendi openssl'i yetmez ve Windows için ayrı betik yoktur.

Öğren sayfasındaki "Beş dakikada başla" adımları `v1.0.5` kaynağındaki
`dil yeni` şablonuyla karşılaştırıldı; çıktılar aynıdır. Adımlar artık
komutların kurulum klasörünün PATH içinde olduğunu varsaydığını söyler.

Ana sayfanın sondaki çağrısı hazır paketin hangi sistemler için bulunduğunu
da söyler: Linux x86_64, macOS arm64 ve Windows x64.

`v1.1.0` yayımlandıktan sonra site bu sürüme çevrildi: sürüm rozeti, indirme
bağlantıları, kurulum komutları ve örnek çıktı `v1.1.0` gösterir. Ana sayfaya
sürüm haberi eklendi; `v1.0.5` ilk kararlı sürüm olarak anılmaya devam eder.
Platform notları `v1.1.0` paketlerinin 24 Aralık 2026'daki sanal makine
denemelerini anlatır. İmza betiği için `xxd` uyarısı kaldırıldı; `v1.1.0`
kaynağındaki betik yalnız Bash ve OpenSSL 3 ister.

Dil sayfasındaki "Yeni geliştirici araçları" bölümü, sayılan komutların artık
geliştirme hattında değil `v1.0.5` ve `v1.1.0` paketlerinde bulunduğunu
söyler. Şablonların ve derleyici seçicinin pakette değil kaynak arşivinde
olduğu yazılır. Bölümün ve yan menü bağlantısının adı "Geliştirici araçları"
oldu; çapa değişmedi.

Yol haritası sayfasının alt başlığı artık "V1'e" doğru gidildiğini söylemez;
ilk kararlı sürümün çıktığını söyler. "Kararlı sürümler" adımı tamamlanmış
olarak işaretlenir. Sayfanın arama açıklaması ve sekme başlığı da aynı biçimde güncellendi.

Topluluk sayfası katkı rehberine bağlanır ve çekirdeğin dondurulduğunu söyler.
Hata bildiriminde `dil sürüm` çıktısı ile işletim sistemi istenir. Güvenlik
açığının konu olarak açılmaması, özel güvenlik bildirimi formunun kullanılması
gerektiği yazılır.

Belgeler sayfasına uyumluluk politikası ile kararlı sürüm kanıtları eklendi.
Editör ve kurulum bağlantılarının açıklamaları belgelerin güncel kapsamını
söyler.

Başlangıç rehberi (`docs/baslangic.md`) kurulumu artık hazır paketle
başlatır; kaynaktan derleme ikinci sıradadır ve katkı verenler ile hazır
paketi olmayan platformlar için olduğu söylenir. Kurulumsuz yol bölümü önce sitedeki
playground'u, sonra depodaki çevrimdışı dosyayı gösterir.

Dil turu sayfasında yerel arka ucun ve self-hosting'in "yol haritasında"
olduğu ifadesi "henüz tamamlanmadı" oldu; yol haritası sayfasında böyle bir
adım yoktur. Oturum yönetimi örneğinin bir işleyiciden alınmış parça olduğu
ve tek başına derlenmediği yazılır.

Öğren sayfasındaki öğretmen notu rehberin gerçek başlıklarını sayar: kurulum
seçenekleri, ders sırası ve hata kültürü. Rehberde ayrı bir ölçme bölümü
yoktur.

Öğretmen rehberi (`docs/ogretmen-rehberi.md`) bilgisayara kurulumu hazır
paketle anlatır; "tek dosya kopyalanır" ifadesi kalktı, sistem gereksinimlerine
bağlantı eklendi. Kurulumsuz seçenek sitedeki playground'u da anar.

Dil turu belgesinde (`docs/dil-turu.md`) CSV örneği derlenmiyordu: hücreyi
okuyup sayıya çevirmek tek cümlede yazılmıştı. Örnek iki cümleye ayrıldı.
Hata örneği derleyicinin gerçek çıktısıyla değiştirildi. Araç kutusu
tablosuna `dil dene --sıkı`, `dil biçimle --denetle`, `dil göçür --durum` ve
`--kuru`, `dil kilitle`, `dil paketler` ve `dil sürüm` eklendi. Test örneğinde
tanımsız kalan `çıktı` adı ile giriş örneğinde tanımsız kalan `verilen` ve
`parola_özeti` adları tanımlandı; iki örnek artık bağlamıyla derlenir.

Sürüm runbook'unun "Kullanıcı kurulumu" bölümü indirme ve açma adımları için
başlangıç rehberine ve kurulum sayfasına bağlanır, Windows yürütme ilkesini
anar; doğrulama örneği `1.1.0` bekler.

Editör belgesi `dillsp` için önce hazır paketi gösterir; kaynaktan derleme
ikinci yoldur. VS Code eklentisinin sürüm uyumu notu, 1.1.0 yayın ikilisinin
henüz sınanmadığını açıkça söyler. Eklentinin kurulum adımı `dillsp` için
hazır paketin kurduğu klasörü ve varsayılan `dil.lspYolu` değerini anlatır.
JetBrains şablonu belgesi, kabul kayıtlarının Ekim 2026 kaynaklarına ait
olduğunu ve kararlı sürüm ikilileriyle IDE denemesi yapılmadığını söyler.

Deneme sayfasında (`/playground/`) üç düzeltme yapıldı. Adres çubuğundaki
`#ders-N` çapası elle değişince o ders açılır; geçersiz ya da aralık dışı çapa
açık dersi değiştirmez. Ders noktalarının dokunma alanı en az 44 CSS pikseline
çıktı; görünen yıldız aynı boyda kaldı. Kopyala, Paylaş ve `.dil indir`
sonucu durum satırına yazar ve ekran okuyucuya duyurulur; pano
kullanılamazsa durum satırı bunu hata olarak söyler.

## 24 Aralık 2026 — v1.1.0 hazırlanıyor (geliştirme)

Kaynak ağacı 1.1.0'a geçti. `v1.1.0`, `v1.0.5`ten sonra birleşen düzeltmeleri
ve üç eklemeyi taşıyacak: `dil dene --sıkı` ile WASM ABI v3'teki
`dil_sonuc_durumu` ve `dil_sonuc_tani_baslangici` dışa aktarımları. Ekleme
olduğu için yama değil küçük sürümdür. Kırıcı değişiklik yok; Zee projelerinde
değişiklik gerekmez. Ayrıntı aşağıdaki 23 Aralık kaydındadır. Etiket henüz
atılmadı; yayımlanana kadar indirilebilir son sürüm v1.0.5'tir.

## 23 Aralık 2026 — Yayın hattı düzeltmeleri (geliştirme)

Bağımsız incelemenin iki bulgusu kapandı. Dil davranışı değişmez.

- İmza doğrulama betiği (`scripts/imza-dogrula.sh`) artık yalnız Bash ve
  OpenSSL 3 ister. Önceden `xxd` de gerekiyordu ve yoksa betik anlaşılmaz bir
  hatayla duruyordu; paket bozuk sanılabiliyordu. `v1.0.5` etiketindeki betik
  eski hâlindedir: o kaynakla doğrularken `xxd` kurulu olmalıdır.
- Yayın işi, GitHub görünür kılma isteğini kabul edip yanıtında eski durumu
  döndürürse artık durmaz; yayını sınırlı süre kendi adresinden okur ve tam
  denetimi o okumada yapar. İstek yinelenmez. Bu davranış sahte sunucuyla
  sınandı; gerçek GitHub'ın böyle yanıt verdiği gözlenmedi.
- VS Code eklentisi 0.2.0: dil sunucusu kapanınca bekleyen istekler artık
  askıda kalmaz; sunucu sınırlı sayıda yeniden başlatılır ve açık belgeler
  yeniden gönderilir. Uyarılar kırmızı hata yerine uyarı olarak görünür.
  "Belgeyi biçimlendir" çalışır. Güvenilmeyen çalışma alanı, çalıştırılacak dil
  sunucusunu seçemez. Sahte süreçle ve gerçek `dillsp` ile sınandı; gerçek VS
  Code içinde denenmedi.
- Playground artık tanıya benzeyen olağan çıktıyı hata gibi göstermez. Örnek:
  `"HATA değil, örnek metin" yaz` çıktısı eskiden kırmızıydı. Hata durumu
  derleyicinin bildirdiği koddan okunur; program çıktısı ile tanı ayrı
  gösterilir. WASM ABI v3'e iki dışa aktarım eklendi (`dil_sonuc_durumu`,
  `dil_sonuc_tani_baslangici`); sürüm `3` kaldı. Kendi hostunu yazdıysan eski
  yol çalışmaya devam eder.
- `dil dene --sıkı` eklendi. CI için isteğe bağlı kiptir: hiç test koşmazsa
  ya da projede girişe bağlı olmayan dosyalarda test kalırsa koşu çıkış kodu 1
  ile biter. Seçenek verilmezse davranış değişmez; testsiz koşu ve koşulmayan
  test uyarısı yine başarılı sayılır. `--kapsam` raporunun alanları değişmedi.
- Web sunucusunda giriş denemesi sınırı aşıldığında dönen 429 yanıtı artık
  `Retry-After` başlığı taşır (parola doğrulama, parola özeti üretimi ve TOTP).
  İstemci ne kadar bekleyeceğini yanıttan okur; durum ve gövde değişmedi.
- Site, playground motorunu ve WASM dosyasını yeni önbellek anahtarıyla sunar;
  tarayıcıda eski ve yeni dosyanın karışması önlenir.
- Git olmadan kaynaktan derlenen ikili artık `dirty=true` bildirir. Önceden
  kaynak özeti `unknown` iken `dirty=false` yazıyordu; doğrulanmamış kaynak
  temiz görünüyordu.
- `kur.sh`, Linux'ta eksik sistem kitaplığını kurulumdan önce adıyla söyler ve
  hiçbir dosya kurmaz. Gereken kitaplıklar sürüm runbook'unda listelendi.
- Ad çözümlemede "önce yazıldığı gibi ad, sonra ek ayıklama" sırası spec'e
  açıkça yazıldı. Davranış değişmedi.
- `CITATION.cff` ve İngilizce hızlı başlangıç sayfası eklendi.
- `scripts/ortam-onkosulu.py` eklendi. Linux'ta veri kökünün gerektirdiği
  çekirdek korumasını test koşusundan önce ölçer; karşılanmıyorsa "ortam
  uyumsuzluğu, ürün hatası değil" diyerek çıkış kodu 3 ile durur. Hiçbir ayarı
  değiştirmez.
- `docs/bagimlilik-envanteri-v1.tsv` eklendi: her Rust bağımlılığının Linux,
  macOS ve Windows paketine girip girmediği, kaynağı ve lisansı.
- `scripts/surum-dogrula.py` eklendi: indirilen sürüm klasöründe imzayı,
  ikili özetlerini, kaynak kimliğini, SBOM'u ve provenance kaydını tek
  komutla denetler. İmza yalnız `SHA256SUMS` dosyasını kapsar; araç bunu
  çıktısında söyler.
- `scripts/vsix-uret.py` eklendi: VS Code eklentisinin tekrarlanabilir VSIX
  paketini npm olmadan üretir. Eklenti 0.2.0, `dillsp` 1.0.5 ile denendi;
  uyum tablosu `editors/vscode/README.md` içindedir.
- `scripts/kur.sh` yarıda kesilen kurulumu artık tanır. Süreç öldürülürse
  ya da güç kesilirse bir günlük kalır; sonraki kurulum bunu söyler ve
  `scripts/kur.sh --uzlastir` yarım kalanı geri alır. Yalnız kendi yazdığı,
  özeti tutan dosyaları siler. Windows `kur.ps1` için eşdeğeri yoktur.

Göç: gerekmez. Eklentiyi elle bağladıysan klasör adındaki sürümü `0.2.0` yap.

## v1.0.5 — 22 Aralık 2026 (ilk kararlı sürüm)

Zee'nin ilk kararlı sürümü [v1.0.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.5) yayımlandı. Linux x86_64, macOS
arm64 ve Windows x86_64 için imzalı paketler, özet dosyası ve yayın makbuzu
aynı sayfadadır. Paketler Ubuntu 24.04, Windows 10 22H2 ve macOS 15 sanal
makinelerinde kuruldu, çalıştırıldı ve kaldırıldı. `v1.0.0`–`v1.0.4`
etiketleri yayımlanmadı; indirilecek kararlı sürüm budur. `dil sürüm` çıktısı
`1.0.5` ve `stable` gösterir.

Göç: v1.0.0-rc.5 ile yazılmış Zee projelerinde değişiklik gerekmez. Form
verisinde kodlanmış NUL (`%00`) artık reddedilir; ayrıntı aşağıdaki 21 Aralık
kaydındadır. Katılımcı oturumları, fiziksel Windows denemesi ve bağımsız
güvenlik incelemeleri bu sürümden sonraya bırakıldı; riskler açık kalır.

23 Aralık 2026: site başlığındaki sürüm rozeti ve arama motorlarına verilen
sürüm bilgisi de `v1.0.5` oldu; ilk dağıtımda `v1.0.0-rc.5` kalmıştı. Kurulum sayfasındaki "sürüm adayı" ve "V1 öncesi" ifadeleri kararlı sürüme göre düzeltildi.

Yayın doğrulandıktan sonra geliştirme hattı `1.1.0-dev` serisine geçti:
kaynaktan derlenen etiketsiz ikili `1.1.0-dev` ve `beta` gösterir. İndirilen
`v1.0.5` paketleri etkilenmez.

## 22 Aralık 2026 — İlk kararlı sürüm v1.0.5 olacak (geliştirme)

`v1.0.4` etiketi yayımlanmadı. Paketleri üretildi, mühürlendi ve Ubuntu,
Windows ve macOS'ta kurulum denemelerinden geçti. Yayın işi ise GitHub'da
oluşturduğu taslağı listede hemen göremediği için durdu; hiçbir paket
yüklenmedi. Yayın akışı bu gecikmeyi bekleyecek biçimde düzeltildi ve kaynak
ağacı 1.0.5'e geçti; dil davranışı 1.0.2 ile aynıdır. Yayımlanana kadar
indirilebilir son sürüm v1.0.0-rc.5'tir. Zee projelerinde değişiklik gerekmez.

## 21 Aralık 2026 — İlk kararlı sürüm v1.0.4 olacak (geliştirme)

`v1.0.3` etiketi yayımlanmadı. Paketleri üç platformda üretildi ve imzalandı,
ama GitHub'ın kesintiden sonra yinelenen işte önceki onay kaydını
göstermemesi yüzünden paket kümesi mühürlenemedi. Yayın akışı bu duruma
göre düzeltildi ve kaynak ağacı 1.0.4'e geçti; dil davranışı 1.0.2 ile
aynıdır. Yayımlanana kadar indirilebilir son sürüm v1.0.0-rc.5'tir. Zee
projelerinde değişiklik gerekmez.

## 21 Aralık 2026 — İlk kararlı sürüm v1.0.3 olacak (geliştirme)

`v1.0.2` etiketi yayımlanmadı: kaynakta kusur bulunmadı, ama GitHub macOS
paketi için makine vermediğinden üretim tamamlanamadı. Kaynak ağacı 1.0.3'e
geçti; dil davranışı 1.0.2 ile aynıdır. Benzer bir kesintide paket üretimi
artık aynı etikette sürdürülebilir, başarısız bir denetim yine yeni etiket
ister. Yayımlanana kadar indirilebilir son sürüm v1.0.0-rc.5'tir. Zee
projelerinde değişiklik gerekmez.

## 21 Aralık 2026 — İlk kararlı sürüm v1.0.2 olacak (geliştirme)

`v1.0.1` etiketi yayımlanmadı: paketlerinde kusur bulunmadı, ama
etiketten sonra ana dal ilerlediği için yayın denetimi tamamlanamıyor.
Kaynak ağacı 1.0.2'ye geçti. Yayımlanana kadar indirilebilir son sürüm
v1.0.0-rc.5'tir. Zee projelerinde değişiklik gerekmez.

## 21 Aralık 2026 — Formda kodlanmış NUL reddedilir (geliştirme)

Sorgu ya da form alanındaki `%00` artık HTTP 400 alır; rota gövdesi
çalışmaz. Çok parçalı formun metin alanındaki NUL baytı da aynı yanıtı
alır. Önceki sürümlerde bu karakter alanın değerine geçiyor, veritabanına
yazılırken reddedilip günlüğe hata satırı düşürüyordu
([ADR-054 eki](../adr/054-strict-form-url-kodlamasi.md)). v1.0.0-rc.5 ve
önceki sürüm adayları etkilenir. Zee kaynağında değişiklik gerekmez;
düzeltmeyi taşıyan derleyiciye geçmek yeterlidir.

## 21 Aralık 2026 — v1.0.1 etiketlendi, geliştirme hattı 1.1.0-dev (geliştirme)

`v1.0.1` etiketi iki güvenlik düzeltmesini taşıyan kaynağa atıldı.
Paketler üretildi; üç sistemdeki kurulum kabulü ve son yayın onayı
bekleniyor. Yayımlanana kadar indirilebilir son sürüm v1.0.0-rc.5'tir.

Etiketin ardından kaynak ağacı 1.1.0-dev serisine geçti. Sitedeki
tarayıcı çalışma alanının derleyicisi ve dil referansı bu kaynakla
yeniden üretildi; dil davranışı değişmedi. Yol haritası ve geliştirici
araçları sayfası son etiketi ve son yayımlanan sürümü ayrı gösterir.

## 20 Aralık 2026 — İki güvenlik düzeltmesi ve 1.0.1 (geliştirme)

İç incelemede bulunan iki çalışma zamanı kusuru giderildi. `v1.0.0`
etiketi bu düzeltmelerden önceki kaynağı gösterir ve yayımlanmadı;
kararlı sürüm `v1.0.1` olarak hazırlanıyor. v1.0.0-rc.5 ve önceki sürüm
adayları etkilenir.

- **Bağlantı dinleyicisinde adil sıra.** Satırları kesintisiz gönderen
  tek bağlantı, aynı süreçteki öbür bağlantıları ve yeni kabulleri
  durdurabiliyordu. Bir bağlantı artık art arda en çok 64 okumadan sonra
  sıra verir ([ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)).
- **Web oturumu.** `Cookie` başlığı olmayan istekte gövde, herkese açık
  rotanın gördüğü `oturum` sözlüğünü doldurabiliyordu. `oturum gerekli`
  ve rol politikalı rotalar etkilenmiyordu. Gövde artık oturum bilgisi
  taşıyamaz ([RFC-0017 eki](../rfcs/0017-web-oturum-ve-csrf.md)).

Zee kaynağında değişiklik gerekmez; düzeltmeyi taşıyan derleyiciye
geçmek yeterlidir. Herkese açık rotada `oturum` sözlüğüne göre karar
veren programlar, geçişe kadar ilgili rotaya `oturum gerekli` yazarak
korunur.

## 18 Aralık 2026 — TLS üzerinde büyük blok okuması (geliştirme)

TLS bağlantıda `bağlantıdan nokta bloğunu dosyaya almayı dene` ve aynı
yolu kullanan blok okumaları, boyu 256 KiB'in bir katını birkaç KiB'a
kadar aşan blokta yanıt vermeden bekleyebiliyordu. Karşı taraf
vazgeçip kapattıktan sonra blok yine de tamamlandığı için aynı ileti
yeniden denemede ikinci kez kabul edilebiliyordu. Blok artık yeni soket
olayı beklemeden tamamlanır ([ADR-165 eki](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)).
v1.0.0-rc.5 ve önceki sürüm adayları etkilenir. Zee kaynağında
değişiklik gerekmez; düzeltmeyi taşıyan derleyiciye geçmek yeterlidir.

## 18 Aralık 2026 — Unix kurulum tatbikatında hata mesajları (geliştirme)

Elle başlatılan `signed-unix` tatbikatı geçersiz etiket veya kaynak
SHA biçimini ilk API çağrısından önce bildirir. Ubuntu ya da macOS
hedefi uyuşmadığında [kurulum tatbikatı](yayin-kabulu.md) beklenen
sürümü ve mimariyi bildirip durur. Zee projelerinde değişiklik gerekmez.

## 17 Aralık 2026 — Bash 3.2 ile yayın denetimleri (geliştirme)

Araç zinciri testi ve Unix kurulum tatbikatı, Bash 3.2'de başarısız
bir kontrolden sonra devam edebiliyordu. [15 kontrol](yayin-kabulu.md)
artık hatada hemen duruyor. Zee projelerinde değişiklik gerekmiyor.
Kararlı sürüm için onay bekleniyor.

## 16 Aralık 2026 — Yayınların doğrulanması ve kesinti sonrası devam (geliştirme)

**Kararlı sürüm bekliyor.** [Kabul süreci](yayin-kabulu.md) kaynak
birleşmesini, RC imzacısının geçerliliğini ve paketlere bağlı sahip
kararını denetler. Kesinti sonrasında yalnız aynı işi ve değişmemiş
arşivleri yeni kararla sürdürmek mümkün. Değişmez yayın makbuzu,
kabul kayıtlarını ve dosya özetlerini saklar. Eski RC yetki imzaları
ve onay metinleri yeni akışta kullanılamaz. Kurulumda veya Zee
projelerinde değişiklik gerekmez.

## 16 Aralık 2026 — Kararlı yayın denetimleri (geliştirme)

**v1.0.0 hazırlanıyor.** Yeni etiket gönderildiğinde paketler hazırlanır.
[Yayın için](yayin-kabulu.md) aynı kaynağın
sürüm adayı denetimi, üç asgari sistemde imzalı paketlerin kabulü
ve proje sahibinin son onayı gerekir. Yayın işi onaylanan arşivleri
yeniden derlemeden veya paketlemeden doğrular ve yükler. GitHub
korumaları doğrulanamazsa yayın durur. Kullanıcı projelerinde
ve kurulum adımlarında değişiklik gerekmiyor.

## v1.0.0 — 15 Aralık 2026 (hazırlanıyor)

**Windows’ta salt okunur ortamdan kurulum (K-506).** İmzalı rc.5
paketinin ISO'dan kurulduğu [Windows 10 denemesinde](urunlesme-p29-cihaz-kabul.md)
salt okunur özelliği kurulu dosyalara taşındığı için normal kaldırma
başarısız oldu. `1.0.0` beta kaynağındaki `kur.ps1`, SHA-256 özetini
doğruladıktan sonra yalnızca kendi hazırladığı kopyanın `ReadOnly`
özelliğini kaldırır. Kaynak dosyalar ve önceki kurulumlar değişmez.
Yeni kurulumlarda güncel betiği kullanın. `kaldir.ps1` kurulumdan
sonra içeriği değişmiş dosyaları korumaya devam eder.

Lisanslı Windows 10 22H2 x64 sanal makinesinde (19045.2006) imzalı
rc.5 paketi düzeltilen kurucuyla yeniden sınandı. Ağ bağlantısı
açıktı ve geçici dizin başlangıçta boştu. Kurulum, manifest,
örnek program, komut satırı ve dil sunucusu denetimleri ile normal
kaldırma geçti. Kullanıcı onayıyla deneme süresince `CurrentUser`
kapsamında `RemoteSigned` uygulandı. Sonrasında `Restricted` geri
yüklendi. Proje sahibi 15 Aralık 2026'da yalnız bu ortamda imzalı
rc.5 ikilileri ve düzeltilmiş kurucuyla alınan P29 kaydını kabul etti.
Nihai paket kabulü bekleniyor.

Site kaynağındaki platformlar ve yol haritası güncellendi. v1.0.0 için
[asgari hedefler](urunlesme-p29-cihaz-kabul.md) Ubuntu 24.04 x86_64,
macOS 15 arm64 ve Windows 10 22H2 x64 masaüstü. İndirme sayfası,
Windows 10'daki rc.5 denemesini ve beş beta denemesinde kullanılan
Server 2025 ortamını ayrı gösteriyor. Bu seçim bir kaynak göçü gerektirmiyor.

[K-503](kararli-v1-kanitlari.md) uyarınca yalnız bu sürümde bağımsız
güvenlik ve kriptografi incelemeleri, GB-109 ve GB-131'in kapanışı,
ürün ve sağlayıcı kabulleri yayını bekletmeyecek. Açık riskler ve teknik
denetimler korunuyor. K-504 ile beta kaynağında macOS kurulumu ve iki
örnek projenin PostgreSQL yedeğinden geri yüklenmesi sınandı.

Kaynak ağacı ve dil referansı artık `1.0.0` sürümünü taşıyor. Site
kaynağındaki ve çevrimdışı playground'daki derleyici aynı WebAssembly
dosyasını kullanıyor. Kurulum örneği kaynak derlemesini ve imzalı adayı
ayrı gösteriyor. Yol haritası güncel kabul koşullarını açıklıyor.

Etiketsiz derleme `beta` kanalındadır. Son yayımlanan aday
[v1.0.0-rc.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)
olarak kalır. Bu hazırlık dilin sözdizimini değiştirmez ve kaynak
göçü gerektirmez. [Açık kabuller](kararli-v1-kanitlari.md) tamamlanana
kadar kararlı etiket bekler. [K-499](urunlesme-p28-k481.md) ile v1.0.0
için yeni dört haftalık gözlem aranmaz.

## 15 Aralık 2026 — Sürüm paketleri ve Windows 10 hedefi (geliştirme)

[Windows 10 22H2 x64](urunlesme-p29-cihaz-kabul.md) istemci denemesi
fiziksel veya sanal makinede yapılabilir. Ubuntu 24.04 ve macOS 15 için
ayrı deneme seçenekleri eklendi. İmzalı rc.5, Ubuntu 24.04.5'te ve
macOS 26.6.2'de kuruldu, örnek program ve editör tanısı sınanıp kaldırıldı.
Windows 10'da aynı örnek ve tanı doğrudan çalıştırmada geçti. Kurulum
denemesi PowerShell aşamasında durdu. Denetleyici artık Windows sürüm
sorgusu, kurulum ve kaldırma hatalarını ayırt ediyor.

K-496 ile [yayın denetimi](surum-runbook.md) komut satırı ve dil sunucusunun
derleme kimliklerini eşleştirir. Ubuntu 24.04 ve macOS 15 üzerinde aynı
ikili dosyalar ayrıca sınanır. Üç arşivin içeriği, özetleri ve Unix
çalıştırma izinleri yüklemeden önce doğrulanır. Mevcut rc.5 kullanıcıları
imzayı doğruladıktan sonra her zamanki kurulum betiğini kullanabilir.
Kararlı sürüm henüz yayımlanmadı.

## 15 Aralık 2026 — v1.0.0 kabul kapsamı (geliştirme)

[K-494 kararıyla](kararli-v1-kanitlari.md) kararlı v1.0.0 yayını için
10 öğrenci ve 5 profesyonel ile oturum yapılması ve fiziksel Windows
kabulü artık gerekmiyor. Bu iki çalışma yapılmadı. Dil davranışı ve
Windows desteği değişmedi. Üç platformda CI, paket ve kurulum denetimleri
sürüyor. Son yayımlanan ön sürüm rc.5.

## 15 Aralık 2026 — Oturum sonuçları ve sürüm hazırlığı (geliştirme)

Uygulayıcılar K-477 ile indirdikleri 15 anonim formu artık
[çevrimdışı sayabilir](usability-kiti.md). Araç alt grup sayılarını ve
eksik kayıtları denetler. Onamı ve karar kanıtlarını uygulayıcı inceler.
Oturum testleri yerel gün değişimini ve önceki kayıtla yeni yılda devam
etmeyi kapsıyor. Form biçimi aynı kaldı.

[Sürüm rehberi](surum-runbook.md) sürüm numarasını, iki Cargo kilidini,
dil referansını ve çevrimdışı playground'u birlikte güncelleme adımlarını
gösteriyor. [RC kanıtı](rc-kaniti.md) ve [imza doğrulaması](tekrar-uretilebilir-surum.md)
için paket yolları düzeltildi. Son yayımlanan aday hâlâ rc.5.

## 14 Aralık 2026 — Kararlı sürüm hazırlığı (geliştirme)

**Resmî site kaynağı.** Oturum aracı onamdan önce yanıt saklamaz.
Katılımcı önce kendi cevabını verir, sonra numaralı kartları görür.
Öğretim ve sonraki aşamalar sırayla açılır. Uygulayıcı, anonimlik
denetiminden sonra formu indirebilir. Önceki oturumların verileri
kendiliğinden aktarılmaz. [Uygulama rehberi](usability-kiti.md)
güncellendi. Canlı siteye dağıtım yapılmadı.

**Hizmet yöneticileri.** [Sıkı systemd örneklerine](adli-dinleyici-devri.md)
geçmeden önce projenin `.zee` dizinini hizmet hesabına ait gerçek bir
dizin olarak 0700 izinleriyle hazırlayın. Mevcut verileri koruyun.
Hizmet proje kaynaklarına yazamaz. Ayrı veri yolları kullanan ürünler
kendi yazma izinlerini ayrıca sınamalıdır.

**Sürüm üretimi.** Yeni etiketin yayın işi kurulum ve bellek denetimlerini
bekler. Üç platformun tatbikat ikilileriyle paketler karşılaştırılır.
Elle çalıştırma paket üretir, yayın yapmaz. Kararlı kanal için temiz
kaynak, sürüm ve etiket eşleşmesi gerekir. [Sürüm adımları](surum-runbook.md)
ve [kanıt durumu](kararli-v1-kanitlari.md) güncellendi. Son yayımlanan
aday rc.5 olarak kalır.

## v1.0.0-rc.5 — 14 Aralık 2026 (sürüm adayı)

**[Beşinci sürüm adayı](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)**
Linux x86_64, macOS arm64 ve Windows x86_64 için imzalı paketlerle
yayımlandı. Üç platformda da kurulum, program çalıştırma, dil sunucusu
ve kaldırma sınamaları geçti. [İmza doğrulama ve kurulum](surum-runbook.md)
adımlarını aynı etiketteki kaynak üzerinden uygulayın. `dil sürüm --json`
içinde kaynak kimliği `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090`,
Cargo sürümü `1.0.0-dev` olarak görünür. Kararlı V1 için
[ayrı koşullar](v1-surum-kapilari.md) var.

Bu aday ham baytlarla dosya ve bağlantı işlemlerini, ayrı TCP ve TLS
yazma sürelerini, UDP soket devrini, MX ve DANE-TA iyileştirmelerini,
DAV rotalarını ve toplu oturum iptalini içerir. Ortak oturum deposunda
**ilk toplu iptalden önce bütün işçileri yükseltin**. rc.4 biçim 2'yi
okuyamaz. [Geçiş ve geri dönüş](web-production-profili.md) adımlarını inceleyin.

Resmî site kaynaklarındaki sürüm bilgisi, gelişmeler ve yol haritası
güncellendi. İndirme sayfasında imzalı paket bağlantısı ve doğrulama
adımları yer alıyor. [Yayın kanıtı](fuzz-rc.md) tam testlerin sonuçlarını
ve macOS derlemeleri arasındaki farkı açıklar.

## 14 Aralık 2026 — v1.0.0-rc.5 hazırlığı

**Beşinci sürüm adayının kaynakları hazırlanıyor.** Paket ve etiket için
aynı kaynakta sürüm kapısının geçmesi gerekiyor. Derleyicinin bildirdiği
Cargo sürümü `1.0.0-dev` olarak kalıyor.

rc.4 sonrasındaki 12–14 Aralık kayıtları bu adayın kapsamını açıklar.
Bağlantıda ve dosyada ham baytlar, TCP ve TLS için ayrı yazma süresi,
adıyla devralınan UDP soketi, MX yanıtının durumu ve DANE-TA doğrulaması
eklendi. DAV koleksiyonları ve zamanlama istekleri için yeni rotalar var.
Büyük yanıtlardaki adım bütçesi ve hata sınıfları düzeltildi. Çevrimdışı
[oyun alanı](../playground/zee-playground.html) yeni kaynakla üretildi.

**Ortak oturum deposu kullananlar** ilk toplu iptalden önce bütün
işçileri yükseltmeli. İlk toplu iptal depoyu biçim 2'ye taşır. rc.4
bu biçimi okuyamaz. Geri dönüş planını [geçiş rehberine](web-production-profili.md)
göre hazırlayın. Parola veritabanıyla eşgüdüm uygulamanın sorumluluğunda.

**Bilinen sınırlar.** İşçi grubunun rc.4 kapısındaki ilk zaman aşımı
tekrar üretilemedi. [Yenilenen sınama](semantic-regresyon-korpusu.md)
işçilerin son sağlık yanıtını ve yöneticinin hata günlüğünü ayrı saklar.
[Üç platformun yerel sonuçları](p36-ignored-kampanyasi-20261214.md)
kendi kaynaklarına aittir. Yeni adayın yayın kanıtı ayrıca kaydedilecek.

## 14 Aralık 2026 — PDF örneğinde yerel makbuz okuma (K-281)

**1.0.0-dev geliştirme hattı.** [PDF örneği](../golden/pdf-plugin/README.md)
standart girdideki JSON makbuzunu ağ izni olmadan okur. Önceki örneği
kopyaladıysanız `cevabın json alanlarını almayı dene` kalıbını kullanın.
Eksik veya bozuk makbuz için örnek `PDF_PLUGIN_REJECTED` yazar.

## 14 Aralık 2026 — STARTTLS bağlantısının kapanışı (K-397)

**1.0.0-dev geliştirme hattı.** Sunucu ondan fazla sertifika gönderirse
istemci TLS hatası verir ve sunucunun bağlantıyı kapatmasını beklemez.
Proje ayarlarını değiştirmeniz gerekmez. Bu düzeltme rc.4 sürümünde yoktur.

## 14 Aralık 2026 — Parola değişirken yarışan web girişleri (K-404)

**1.0.0-dev geliştirme hattı.** Parola değişimi ve sıfırlamasında
tekil iptal döngüsünü `kullanıcı ile web oturumlarını iptal etmeyi dene`
ile değiştirin. Bu işlem, eski parolayla doğrulanmış ancak henüz
kaydedilmemiş girişleri de engeller. Geçerli cihazı oturumda tutmak için
aynı istekte ardından `oturuma al` çağırın. Sıfırlamada bu çağrıyı atlayın.
Geciken giriş çerezsiz 503 alır ve yeniden doğrulama gerekir.

İlk toplu iptal ortak deponun iç biçimini 2'ye geçirir. Önce tüm işçileri
yükseltin. rc.4 bu biçimi okuyamaz. [Geçiş rehberi](web-production-profili.md)
parola verisinin ayrı kaydedildiği uygulamalar için gereken denetimleri
açıklar. Listeleme ve tekil iptal kullanılmaya devam eder.

## 14 Aralık 2026 — Adlı UDP dinleyicisi (K-376 eki)

**1.0.0-dev geliştirme hattı.** `dinleyiciler` içinde
`"medya_v4 udp 127.0.0.1:4400"` yazımı systemd'den UDP soketi alır.
`"medya_v4" dinleyicisinde datagram geldiğinde` bloğu her pakette tam
`Baytlar` yükünü, göndericinin IP adresini ve kapısını görür. Yalnız
gönderene tek ve boyutu sınırlı yanıt verilebilir. TCP bildirimleri
değişmeden çalışır. DTLS desteği açık. [İşletim örneği](adli-dinleyici-devri.md).

## 14 Aralık 2026 — TCP yazması için ayrı süre (K-471)

**1.0.0-dev geliştirme hattı.** Uzun süre komut bekleyen bir sunucuda
yanıtı okumayan istemciyi daha erken kapatabilirsiniz. Örneğin
`proje.dil` içinde `bağlantı_yazma_süresi 30 olsun` yazarsanız çıkış
beklerken 30 saniye boyunca sokete hiçbir bayt yazılamadığında yalnız o
bağlantı kapanır. TLS'de de aynı kural geçerlidir. Süre 1–3600 saniyedir.
Ayarı eklemezseniz mevcut davranış korunur. Bu ayar v1.0.0-rc.4
paketinde yoktur. [Kullanım örneği](adli-dinleyici-devri.md).

## 14 Aralık 2026 — DAV koleksiyonları ve zamanlama (K-364)

**1.0.0-dev geliştirme hattı.** `dav istemcisi gerekli` rotalarında
`MKCALENDAR`, `MKCOL`, `PROPPATCH` ve zamanlama için `POST` kullanılabilir.
Dört yöntem de `tam` kapsamlı uygulama parolası ister. Zamanlama POST'u
`text/calendar` kabul eder. Web ve makine POST rotalarından ayrı bir yol
seçin. Çakışan yollar T065 alır. DAV rotasında sorgu alanları artık
isteğin `yol` ve `yöntem` değerlerini değiştiremez. Özel sorgu bilgileri
için farklı adlar kullanın. Kaynak sahibi denetimi ve kalıcı yazım
uygulamaya aittir. Bu genişletme rc.4 paketinde yoktur.

## 14 Aralık 2026 — Bağlantıda ve dosyada ham baytlar (K-473)

**1.0.0-dev geliştirme hattı.** Artık bir bağlantı görevinde
`bağlantıdan 5 baytı ham okumayı dene` ile tam beş bayt alabilir,
`bağlantıya paket baytlarını yazmayı dene` ile satır sonu eklemeden
gönderebilirsiniz. Tam okumada ilk bayt gelmeden kapanış `kapandı`,
yarım kalan veri `eksik` verir. Yazma hatasında gönderimi baştan
tekrarlamayın.

Dosyada en çok 1 MiB'lık ham pencereleri doğrudan okuyabilir ve yeni
dosyaya yazabilirsiniz. Önceki metin, blok ve base64 kalıpları çalışmaya
devam ediyor. Zorunlu bir geçiş yok. [Örnek ve sınırlar](dil-turu.md)
1.0.0-dev içindir. v1.0.0-rc.4 bu dört kalıbı içermez.

## 14 Aralık 2026 — İstemci STARTTLS ve DANE-TA (K-397)

**1.0.0-dev geliştirme hattı.** TLSA kullanım 2 için MX adını
`bağlantıda TLS istemcisi başlatmayı dene` çağrısına verin. Sunucu
sertifikasının o ad için doğrulandığı çapalara ait iki alan eklendi.
`2 0 1` için `dane_ta_sha256`, `2 1 1` için `dane_ta_spki_sha256`
kullanın. Eşlemeden önce hem MX hem TLSA yanıtının doğrulamasını denetleyin.
[Örnek](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil) eşleşme yoksa teslimi erteler.

`zincir_*` alanları sunulan sertifikaları göstermeye devam eder.
PKIX sonucu değişmedi. Eski izler oynatıldığında yeni alanlar boş gelir.
On sertifikayı aşan zincirlerde istemci artık TLS hatasını karşı tarafın
kapanmasını beklemeden bildirir.
Bu ekler v1.0.0-rc.4 paketinde yoktur.

## 14 Aralık 2026 — Boş MX yanıtının nedeni (K-390 ve K-397)

**1.0.0-dev geliştirme hattı.** Alan adı yoksa ve alanın MX kaydı
yoksa kayıt listesi iki durumda da boştur. Ayrım gerektiğinde
`"ornek.test" için MX yanıtını almayı dene` kullanın. Başarıda aynı
yanıttan `durum`, `doğrulama`, `kanonik_ad` ve `kayıtlar` okunabilir.
`doğrulama` yalnız `dns_dnssec "zorunlu"` kipinde o yanıtın AD bitini
taşır. Geçici hatalar C033 olarak kalır.

Mevcut liste sorgularında değişiklik gerekmez. Yeni kalıp
v1.0.0-rc.4'te yoktur. [Kullanım örneği](../spec/31-dns-ve-posta-kimlik-dogrulama.md).

## 14 Aralık 2026 — Program hatalarının sınıfı (K-472)

**1.0.0-dev geliştirme hattı.** Programın `hatasını döndür` ile oluşturduğu
yeni bir hatanın sınıfı her zaman `belirsiz` olur. Örneğin programın verdiği
`C029` kodu eskiden `geçici` sayılıyor ve gereksiz yeniden denemeye yol
açabiliyordu. Aynı düzeltme `C025` ve `tür` alanı verilmiş hataları da kapsar.

Çalışma zamanından gelen hatayı aynen yeniden yayarsanız sınıfı korunur.
Kodu, mesajı, nedeni ve verisi değişmez. Kendi hatalarınızda yeniden deneme
kararını koda göre verin. Bu özellik v1.0.0-rc.4'te yoktur.

## 12 Aralık 2026 — rc.4 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı. Bu kayıttaki değişiklik v1.0.0-rc.4
adayının kaynağında yoktur.

### Güvenlik açığı bildirimi

`SECURITY.md` deponun açık olduğunu söyleyecek biçimde düzeltildi: güvenlik
açığı herkese açık issue yerine GitHub'ın özel güvenlik bildirimi formuyla
iletilir. Eski metin depoyu özel sayıyordu. GB-046 kapandı.

### Büyük yanıt yazan bağlantı komutu ortasında kesilmez (K-471)

Bağlantı görevinde tek bir komutun yanıtı çok uzunsa (yüz binlerce satır)
program adım sınırına takılıp `C023` ile kesiliyordu. Artık bağlantıya
başarıyla yazılan her bayt adım bütçesine 8 adım geri verir; yanıt yazıldıkça
bütçe dolar.

**Göç:** gerekmez. Yanıtı bölmek için araya süreli okuma koyan programlar
aynen çalışır; dolanma artık gereksizdir.

**Sınır:** bütçe 10 milyon adımı bu yolla aşamaz; bellek ve çıktı bütçesi
değişmedi. Dosya aktarımı pay vermez. Yazdığı bayta göre çok hesap yapan
döngü yine `C023` ile biter. Durmadan yazan hatalı döngü artık adım
sınırıyla değil karşı uç kopunca ya da `bağlantı_ömrü` dolunca biter.

### Hatanın sınıfı: yeniden dene, vazgeç ya da sessizce bitir (K-462)

Yakalanan bir hatadan sonra ne yapılacağına karar vermek için artık `kod` ve
`tür` değerlerini tek tek saymak gerekmez:

```
sonuç başarısızsa
    hata sonucun hatası olsun
    sınıf hatanın sınıfı olsun
    sınıf "geçici" ye eşitse
        "sonra yeniden denenecek" yaz
```

Değer altı kelimeden biridir: `geçici` (sonra başarılı olabilir), `kalıcı`
(aynı istek yine başarısız olur), `sınır` (yerel boyut ya da kaynak sınırı),
`güvenlik` (doğrulama ya da güven reddi), `kapanış` (karşı uç ya da süreç
kapanıyor) ve `belirsiz`. Programın kendi `hatasını döndür` ile ürettiği
hata ve tabloda olmayan her hata `belirsiz`dir; hiçbir hata kendiliğinden
`geçici` sayılmaz. Tam tablo [spec/15 §3a](../spec/15-yapilandirilmis-hata-degeri.md)
içindedir.

**Göç:** gerekmez. `hatanın kodu`, `hatanın verisi`, `hatanın json metni` ve
`yaz` çıktıları değişmedi; sınıf hatada saklanmaz. `sınıf` adlı alanı olan
yapılar eskisi gibi çalışır. `sınıfı` yeni bir kalıp kelimesidir.

**Sınır:** bağlantının `kapandı` hatası olağan kapanışı da kopmayı da
kapsar ve hep `kapanış`tır; DNS `ağ` hatası ve e-posta gönderim hatası hep
`geçici`dir. Daha ince ayrım yeni `tür` ister.

### Çözülemeyen birim, çağıran dosyanın tanısında adıyla anılır (K-470)

İçe alınan birimde hata olduğunda çağıran dosyanın çağrı satırları da tanı
üretir. Bu tanıların önerisine artık kök nedeni gösteren bir not eklenir:
`Not: "hesap" çözülemedi; bu tanı onun sonucu olabilir. Önce oradaki hatayı
düzelt.` Tanı sayısı ve kodları değişmez; `--json` çıktısında yalnız `öneri`
metni uzar.

## v1.0.0-rc.4 — 13 Aralık 2026 (sürüm adayı)

**Durum:** V1'in dördüncü sürüm adayı; GitHub'da ön-sürüm olarak yayımlandı. Bu
bir V1 yayını değildir. Etiket kaynağı
`df5b20594d8a23ed993bacff8951586b09437b4c`; derleyici kimliği `1.0.0-dev`
serisindedir. 12 Aralık tarihli "rc.4 sonrası" kayıtları (K-462, K-470, K-471)
bu adayda yoktur.

### Ne var

v1.0.0-rc.3'ten sonraki tarihli kayıtların hepsi (10–12 Aralık 2026):

- `Baytlar` değer türü: onaltılık/base64 dönüşümü, konumlu alan ve dilim okuma,
  tamsayıdan bayt yazımı, döngüde yerinde büyüme (K-459, RFC-0050).
- Kripto ilkelleri: SHA-256, sabit zamanlı eşitlik, kriptografik rastgele bayt,
  sır değeri, X25519, HKDF-SHA256 ve ChaCha20-Poly1305 (K-460, RFC-0051).
- Makine uçları için JSON yanıtı, Bearer anahtarı, iç içe JSON okuma ve URL
  kodlama (K-448, K-449); HTTPS istemcisinde hata nedeni, bekleme süresi ve
  test CA'sı (K-450); TOTP zaman adımı (K-451).
- PostgreSQL: NULL ve sayı okuma (K-452); özel türde sütun okuması artık
  takılmaz (K-437, rc.3'ün bilinen sorunu).
- Yerel uygulama paketi, platform kasası ve destek tablosu (K-453–K-455).
- Başarım: çok işlemli dosyalarda ayrıştırma (K-466) ve aynı paketi kullanan
  çok modüllü projelerde başlangıç (K-468) belirgin biçimde hızlandı; döngüden
  erken dönüş bellek zarfını tüketmez (K-461).
- Tanılar: içe alınan birimin hatası önce gösterilir (K-467); iyelikli
  parametre adında daha açık öneri (K-439); `dil dene` koşulmayan testleri
  bildirir (K-443).
- Güvenlik ve bakım: anahtarlar çökme dökümüne yazılmaz (K-440), kapanan
  çıktıda panik metni yok (K-456), `unsafe` envanteri kapısı (K-463), tokio
  1.53.3 (K-446).
- Çevrimdışı playground güncel derleyiciyle yeniden üretildi (K-469).

### Bilinen sınırlar

- İçe alınan birim çözülemediğinde çağıran dosyadaki yan tanı hâlâ basılır;
  yalnız sırası düzeldi (K-467).
- İşletim sistemi düzeyi süreç izolasyonu çalışma zamanında yoktur; dağıtım
  katmanına bırakılmıştır (ADR-193, GB-217).

### zeedili.com

Sürüm rozeti, yol haritası ve Gelişmeler v1.0.0-rc.4'e güncellendi.

### Sürüm kapısı kanıtı

Aynı temiz kaynakta `scripts/guvenlik-kapisi.sh --surum-adayi` geçti: on üç
AddressSanitizer fuzz hedefi, iki Miri grubu, clippy, uyumluluk korukları ve tam
test (1812 geçti, 0 kaldı, 37 yok sayıldı). Kapı iki kez koştu; ilk koşuda
süreç başlatan tek bir regresyon testi düştü, ayrıntı
[fuzz kaydındadır](fuzz-rc.md). RC kanıt paketi
`8a6f4c31f9ffb7067d66407844859593c847ac42a0024443d65e84633c258df0`.

### Kurulum

Linux (x86_64), macOS (arm64) ve Windows (x86_64) paketleri
[GitHub ön-sürüm sayfasındadır](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.4).
İndirdiğin paketi aç, önce imzayı doğrula, sonra kur
([runbook](surum-runbook.md)):
`bash scripts/imza-dogrula.sh <klasör>` (OpenSSL 3+; macOS'ta
`brew install openssl@3`) → `bash scripts/kur.sh --artefakt <klasör>` →
`dil sürüm`. Windows: `powershell -File scripts/kur.ps1 -Artefakt <klasör>`.

### V1 öncesi açık kapılar

- İnsan kullanılabilirlik oturumları (P27): 10 öğrenci/çocuk ve 5 profesyonel.
- Fiziksel Windows cihaz kabulü (P29).
- Bağımsız güvenlik incelemesi.
- Kısmi ürün kapıları: P05, P06, P24, P31, P34.

### Uyumluluk ve göç

Kaldırılan ya da yeniden adlandırılan dil yüzeyi yoktur. `dil denetle`
çıktısında tanı sırası değişti: içe alınan birimin tanıları önce gelir
(`--json` çıktısını sırasıyla okuyan araçlar için). Diğer değişikliklerin göç
notu kendi tarihli kaydındadır.

## 12 Aralık 2026 — rc.3 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı. Bu kayıttaki değişiklik
v1.0.0-rc.3 adayının kaynağında yoktur.

### Aynı paketi kullanan çok modüllü projeler daha hızlı başlar (K-468)

Yerel paket, onu kullanan her dosya için baştan ayrıştırılıyordu; kaynağını
modüllere bölen proje, tek dosyalı haline göre belirgin biçimde geç
başlıyordu. Paket artık derleme başına bir kez çözülür. Davranış, tanılar ve
kilit dosyası aynıdır; kaynak değişikliği gerekmez.

### `denetle` içe alınan birimin hatasını önce gösterir (K-467)

İçe alınan birimde sözdizimi hatası varken `dil denetle`, çağıran dosyadaki
çağrı satırı için de tanı üretir (birim çözülemediğinden dışa açtığı adlar
bilinmez). Tanılar dosya ayrımı yapılmadan satır numarasına göre
sıralandığından bu yan tanı asıl hatadan önce basılabiliyordu. Birimin
tanıları artık önce gelir. Tanıların kendisi değişmedi; `--json` çıktısını
sırasıyla okuyan araçlar birim tanılarını listenin başında görür.

Çağıran dosyadaki yan tanı hâlâ basılır; önce `Birim:` satırı taşıyan tanıyı
düzelt.

### Çok işlemli dosyalar daha hızlı ayrıştırılır (K-466)

Tek dosyada yüzlerce işlem tanımlı olduğunda ayrıştırma süresi işlem
sayısının karesiyle büyüyordu. Çağrı adayları artık son kelimelerine göre
önceden elenir; davranış ve tanılar aynıdır.

### Döngüden erken dönüş artık bellek zarfını tüketmiyor (K-461)

`her … için` gövdesinden `döndür` ile çıkan işlem, gezilen listenin bellek
zarfı payını iade etmiyordu. Listede arama yapan küçük bir işlem çok kez
çağrılınca, gerçek bellek kullanımı sabitken program "64 MiB heap sınırı"
(C024) ile duruyordu. Pay artık döngüden her çıkışta iade edilir. Kaynak
değişikliği gerekmez; canlı veri biriktiren program yine C024 alır.

### `Baytlar` değer türü (K-459, RFC-0050 Dilim A)

Ham bayt dizisi artık bir değerdir. Bugüne dek ikili içerik ancak onaltılık ya
da base64 metin olarak, harf harf ve denetimi ürün kodunda yaparak taşınıyordu.

```zee
paket "0a ff 00" onaltılık baytları olsun
paketin bayt sayısı yaz                       # 3
paketin onaltılık karşılığı yaz               # 0aff00
sonuç telin onaltılık baytlarını almayı dene olsun
```

- Kurma: `boş baytlar`, `"…" onaltılık baytları` (derlemede denetlenir),
  `metnin utf8 baytları`.
- Çözme (`Sonuç<Baytlar>`): `kodun onaltılık baytlarını almayı dene`,
  `kodun base64 baytlarını almayı dene`. Bozuk girdi C032'dir; onaltılık için
  yeni `tür` değeri `biçim`.
- Okuma: `bayt sayısı`, `onaltılık karşılığı`, `base64 karşılığı`,
  `utf8 metnini almayı dene`.
- `a ile b` iki parça da `Baytlar` ise `Baytlar` verir; eşitlik bayt bayttır.
- `yaz paket` içeriği göstermez, `<3 bayt>` yazar. Anahtar ve belirteç kazara
  günlüğe düşmesin diye içerik yalnız açık dönüşümle metne çıkar.
- Tek değer 16 MiB ile sınırlıdır. Yetkinlik istemez.

Sınırlar: `Baytlar` liste öğesi, sözlük değeri ve yapı alanı olamaz; dosyaya
doğrudan yazılamaz. Tamsayı yazımı ve bağlantıyla bayt alışverişi sonraki
dilimlerdedir. Göç gerekmez; var olan programların
davranışı değişmedi. Üç yeni kalıp kelimesi (`baytlar`, `baytları`,
`baytlarını`) bu adları değişken olarak kullanan programı etkileyebilir.

### Baytlardan alan ve dilim okuma (K-459, RFC-0050 Dilim B)

İkili paketin alanları konumdan, sınır denetimiyle okunur. Konum sıfır
tabanlıdır.

```zee
sürüm paketin 2 baytından u16be okumayı dene olsun      # Sonuç<TamSayı>
boy paketin 24 baytından u32be okumayı dene olsun
yük paketin 32 baytından 8 baytını okumayı dene olsun   # Sonuç<Baytlar>
```

- Biçimler: `u8`, `u16be`, `u32be` (işaretsiz, büyük uçlu). Bilinmeyen biçim
  derleme hatasıdır (S015).
- Paketin dışına taşan okuma programı durdurmaz: C032 `tür: eksik` Sonucudur.
  Negatif konum ya da bayt sayısı `tür: aralık`tır.
- Dilim yalnız var olan baytlar kadar yer ayırır; paketteki boy alanı belleği
  büyütemez.

Durum tutan okuyucu, küçük uçlu, işaretli ve 64 bit biçimler açılmadı. Üç yeni
kalıp kelimesi: `u8`, `u16be`, `u32be`. Göç gerekmez.

### Tamsayıdan bayt yazımı ve döngüde paket kurma (K-459, RFC-0050 Dilim C)

Tamsayı, okumadaki aynı üç biçimle `Baytlar`a çevrilir ve paket döngüde
kopyalamadan büyür.

```zee
alan boyun u32be baytlarını almayı dene olsun   # Sonuç<Baytlar>
alan başarılıysa
    ek alanın değeri olsun
    paket paket ile ek olsun                    # yerinde büyür
```

- Değer biçime sığmıyorsa ya da negatifse sonuç C032 `tür: aralık` Sonucudur;
  değer kırpılmaz.
- `paket paket ile ek olsun` artık her adımda bütün paketi kopyalamaz. Sonuç
  ve 16 MiB tavanı aynıdır; yalnız süre değişir.

Uzunluk önekli yazım açılmadı. Yeni kelime yoktur; göç gerekmez.

### Baytların SHA-256'sı ve sabit zamanlı eşitlik (K-460, RFC-0051 Dilim A)

`Baytlar` ham baytları üzerinden özetlenir ve iki `Baytlar`ın eşitliği artık
sabit zamanlıdır.

```zee
girdi etiket ile açık ile rastgele olsun
taahhüt girdinin sha256 baytları olsun      # 32 baytlık Baytlar
taahhüt beklenene eşitse                    # sabit zamanlı
    "kabul" yaz
```

- `sha256 baytları` yalnız `Baytlar` içindir; metnin `sha256 özeti` değişmedi.
- Eşitliğin sonucu aynıdır; yalnız karşılaştırma ilk farklı baytta durmaz.
  Boy gizli sayılmaz.

Yeni kelime yoktur; göç gerekmez.

### Kriptografik rastgele bayt (K-460, RFC-0051 Dilim A)

```zee
değer 32 rastgele bayt olsun      # Baytlar; işletim sistemi üretecinden
```

- `kriptografi` yetkinliği ister. Boy 1–65 536'dır.
- Üreteç yanıt vermezse program C028 ile durur; zayıf kaynağa düşülmez.
- `dil dene` ve hermetik testlerde değerler deterministiktir (gizli değildir).
- Değer `Baytlar`dır ve IO izine açık yazılır: kurulum değeri, tuz ve kimlik
  içindir. Anahtar malzemesi için sır değeri sonraki dilimdedir.

### Sır değeri (K-460, RFC-0051 Dilim A)

Anahtar malzemesi için yeni değer türü:

```zee
anahtar 32 rastgele sır olsun                  # işletim sistemi üretecinden
anahtar paketin sırrı olsun                    # Baytlar → Sır (kopyalar)
açık anahtarın ifşa edilmiş baytları olsun     # tek bilinçli çıkış
```

- 1–255 bayt. Düşerken sıfırlanır; her kopya ayrı sıfırlanır.
- Yazılamaz, `ile` ile metne katılamaz, dosyaya gidemez (T071). Listeye,
  sözlüğe, yapıya ve `Sonuç`a giremez. İşlem parametresi ve dönüşü olabilir.
- İki sırrın eşitliği sabit zamanlıdır.
- IO izi içeriği yazmaz; rastgele sır üreten koşunun izi yeniden oynatılamaz.
- Sıfırlama en iyi çabadır (ara kopyaları ve takas alanını kapsamaz).

Yeni kelimeler: `sır`, `sırrı`, `ifşa`, `edilmiş`; yeni tür adı `Sır`. Bu
adları değer adı olarak kullanan programlar çalışmayı sürdürür; göç gerekmez.

### Anahtar anlaşması ve türetme (K-460, RFC-0051 Dilim B)

```zee
özel 32 rastgele sır olsun
açık özelin x25519 açık anahtarı olsun                          # Baytlar (32)
ortak özel karşı_açık ile x25519 ortak sırrını almayı dene olsun  # Sır sonucu
türev paylaşılan tuz bilgi ile 68 baytlık hkdf sırrını almayı dene olsun
giden türevin 0 baytından 32 baytlık sırrı olsun                # Sır dilimi
```

- X25519 RFC 7748, HKDF RFC 5869'dur (SHA-256). Özel anahtar ve bütün
  türevler `Sır`dır; açık anahtar, tuz ve bilgi `Baytlar`dır.
- Karşı ucun açık anahtarı ortak sır üretmiyorsa (düşük dereceli nokta)
  sonuç C035 `tür: zayıf_anahtar`dır; boy hataları C035 `tür: uzunluk`tur.
- HKDF çıktısı 1–255 bayttır. Dilim sınır dışına taşarsa program C028 ile
  durur.
- `Sır` artık `Sonuç` ve `Seçenek` içinde taşınabilir (`Sır sonucu`
  döndürür); liste, sözlük ve yapı yasağı sürer.
- Saftır: IO izine olay yazmaz. `kriptografi` yetkinliği ister. Playground
  desteklemez.

Yeni kelimeler: `x25519`, `hkdf`, `ortak`, `sırrını`, `baytlık`. Göç gerekmez.

### Kimlik doğrulamalı şifreleme (K-460, RFC-0051 Dilim C)

```zee
mühürlü anahtar nonce ek açık ile chacha20 mühürlemeyi dene olsun   # Baytlar sonucu
açılan anahtar nonce ek mühür ile chacha20 açmayı dene olsun        # Baytlar sonucu
```

- RFC 8439 ChaCha20-Poly1305. Anahtar 32 baytlık `Sır`, nonce 12 baytlık
  `Baytlar`; ek veri şifrelenmez ama doğrulanır. 16 baytlık etiket mührün
  sonundadır.
- Mühür doğrulanamazsa sonuç C035 `tür: doğrulama`dır: yanlış anahtar, nonce,
  ek veri ve bozuk mühür aynı hatayı verir, açık metin dönmez. Boy hataları
  C035 `tür: uzunluk`tur.
- **Aynı anahtarla aynı nonce'u iki kez kullanma.** Dil bunu önleyemez;
  nonce'u sayaçtan kur (örnek: `dogfood/urun-j/korpus/j014-cerceve-muhru.dil`).
- Saftır: IO izine olay yazmaz. `kriptografi` yetkinliği ister.

Yeni kelimeler: `chacha20`, `mühürlemeyi`, `açmayı`. Göç gerekmez. Bununla
[RFC-0051](../rfcs/0051-kripto-ilkelleri.md)'in üç dilimi de uygulandı.

## 11 Aralık 2026 — rc.3 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı. Bu kayıttaki değişiklik
v1.0.0-rc.3 adayının kaynağında yoktur.

### `dil-kur` eylemi önbelleği koşucular arasında paylaşır

`.github/actions/dil-kur` derleyici önbelleğini artık koşucuya özgü geçici
dizin yerine çalışma alanına göreli sabit bir yolla kaydeder. Geçici dizini
koşucudan koşucuya değişen ortamlarda aynı kaynak için her koşucu derleyiciyi
yeniden derliyordu; artık ilk derlemenin kaydını hepsi kullanır. İkili yine
geçici dizinden `PATH`'e eklenir, çağıran deponun ağacında dosya kalmaz. Dil
davranışı değişmedi. Göç: eylemi SHA ile sabitleyen depo yeni SHA'ya geçince
ilk koşuda bir kez yeniden derler.

## 10 Aralık 2026 — rc.3 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı. Bu kayıttaki değişiklikler
v1.0.0-rc.3 adayının kaynağında yoktur.

### Web süreci ölçümü (K-447)

[Web üretim profili](web-production-profili.md#ölçülen-kapasite-k-447) artık
release ikiliyle alınmış ölçümü içerir: işçi sayısına göre istek/sn ve p99,
işçi başına bellek, 30 dakikalık yükte hata ve bellek büyümesi olmadığı. Davranış
değişmedi, göç gerekmez.

### Kapanan çıktıda panik metni yok (K-456)

`dil … | head` gibi okuyanı erken kapanan bir boruda komut artık Rust panik
metni basmaz: sessizce durur, çıkış kodu eskisi gibi 1'dir. Dolu disk gibi
başka bir yazma hatası `Çıktı yazılamadı` iletisiyle bildirilir. Göç gerekmez.

### Yerel uygulama paketi, platform kasası ve destek tablosu (K-453, K-454, K-455)

- [Yerel uygulama paketi](yerel-uygulama-paketi.md): sabit `dil` ikilisi ve
  bildirilen varlıklar tek imzalı arşive girer; kurulan ve silinen dosyalar
  kaydedilir.
- [Platform kasası](platform-kasasi.md): macOS Anahtar Zinciri ya da Windows
  Kimlik Bilgisi Yöneticisi'ndeki tek kayıt yalnız başlatılan programa verilir.
- [Masaüstü yetenekleri ve taşıma profilleri](platform-ve-tasima-destegi.md):
  neyin desteklendiği ve neyin olmadığı. Karşılıklı TLS, WebSocket ve yamux
  yoktur.

Dil yüzeyi değişmedi, göç gerekmez. Paket macOS, Linux ve Windows'ta,
kasa macOS ve Windows'ta CI koşucusunda geçti.

### PostgreSQL'den NULL ve sayı okuma (K-452)

```text
okuma "SELECT ad, bekleyen FROM cihaz" sorgusunu parametreler ile json olarak okumayı dene olsun
```

Her hücre kanonik JSON metnidir: NULL `null`, boş metin `""`, sayı `9`. Hücreyi
`json türünü`, `json metnini` ve `json tam sayısını almayı dene` ile aç; NULL'ı
SQL'de `COALESCE` ile metne çevirmek gerekmez. Metin, `uuid`, tam sayı,
`numeric` ve `boolean` desteklenir; diğer türlere sorguda `::text` yaz.
`okumayı dene` aynı sonucu vermeyi sürdürür, göç gerekmez.

### TOTP kodunun zaman adımı (K-451)

Doğrulanan kodun hangi 30 saniyelik adıma ait olduğu artık okunur:

```text
giriş kod gizli anahtarıyla totp adımını almayı dene olsun
```

Son kabul edilen adımı saklayıp yalnız daha büyüğünü kabul edersen aynı kod iki
kez geçmez, sonraki kod da beklemez. Yanlış kod `C028` Sonucudur; giriş denemesi
sınırı `doğrulanıyorsa` kalıbıyla ortaktır. Göç gerekmez.

### HTTPS istemcisinde hata nedeni, bekleme süresi ve test CA'sı (K-450)

`HTTP isteğini dene` başarısız olunca `hatanın verisi` içindeki `tür` nedeni
söyler: `zaman_aşımı`, `tls`, `bağlantı`, `ad_çözümleme`, `geçersiz_yanıt`,
`yanıt_boyutu`, `kaynak_sınırı` ya da `istek_reddi`. Adres, anahtar ve gövde
hataya girmez. Sunucu geçerli bir `Retry-After` gönderdiyse yanıt sözlüğünde
`yeniden_dene_saniye` bulunur.

Yerel test sunucusunun CA'sı artık gerçek programla denenebilir:

```text
http_test_güven_kökü "https://localhost:8443 test/ca.pem" olsun
```

Kök yalnız o tek yerel hedefte geçerlidir; sertifika doğrulaması kapanmaz.
Göç gerekmez; hata kodu (`C018`) ve iletisi aynıdır.

### JSON yanıtı ve Bearer anahtarlı makine ucu (K-449)

Makine istemcisine artık ters vekil dönüşümü olmadan JSON verilir ve kimliği
`Authorization: Bearer` başlığından doğrulanır:

```text
POST "/makine" adresine istek geldiğinde
    makine anahtarı gerekli
    yanıt metnini "application/json" türünde gönder
```

`proje.dil` içinde `makine_anahtarı_çözücüsü "anahtar_coz" olsun` yazılır.
İşlem anahtarın kendisini değil SHA-256 özetini alır; ham anahtar programa,
günlüğe ve yanıta girmez. Eksik ya da yanlış anahtar 401, yinelenen yanlış
deneme 429 alır. Geçersiz JSON gönderilmez, istek 500 olur. Türlü yanıtta
401, 429 ve 503 durumları da yazılabilir.

Göç gerekmez. Anahtarı vekille gövdeye taşıyan ürün o kuralı kaldırabilir.

### İç içe JSON okuma ve URL kodlama (K-448)

JSON metni artık ağ yetkisi olmadan ve tür denetimiyle okunur:

```text
kök belgenin json alanlarını almayı dene olsun
ad düğümün json metnini almayı dene olsun
sayı düğümün json tam sayısını almayı dene olsun
```

`öğelerini`, `ondalığını` ve `türünü` de istenebilir. Bulunmayan alan, `null`
ve boş metin birbirinden ayrılır. Bozuk belge, yinelenen alan ve sınır aşımı
programı durdurmaz, `C016` hata değeri döner. `aramanın url karşılığı` metni
bağlantıya güvenle koyar: `A&B Ş/1` → `A%26B%20%C5%9E%2F1`.

Göç gerekmez; `HTTP JSON sözlüğünü okumayı dene` aynı çalışır.

### PostgreSQL okuması özel türde takılmaz (K-437)

`enum` gibi özel türde bir sütunu `::text` olmadan seçen sorgu, sonuç
büyüdüğünde sonsuza dek bekliyordu. Artık sonucun boyundan bağımsız olarak
hemen şu hata döner: `"durum" sütunu Metin değil; sorguda açık ::text dönüşümü
kullan`. Göç gerekmez; sütunu `durum::text AS durum` ile seç.

### Eksik uygulama parolası anahtarı açılışta görünür (K-438)

`--web-proxy` ile çalışan proje, `uygulama_parolası_anahtarları` listesindeki
her anahtarı başlarken okur. Biri eksik ya da biçimsizse süreç anahtarın adını
yazıp çıkış 2 ile durur. Önceden hizmet açılıyor, hata ilk parola üretiminde
çıkıyordu. **Göç:** yükseltmeden önce listedeki her anahtarın sunucuda tanımlı
olduğunu denetle; artık kullanılmayanları listeden çıkar.

### Bağımlılık: tokio 1.53.3 (K-446)

RUSTSEC-2026-0386 uyarısı için yükseltildi. Zee uyarılı işlevleri kullanmıyor;
davranış değişmez, göç gerekmez.

### Anahtarlar çökme dökümüne yazılmaz (K-440)

`--web-proxy` ile çalışan ya da DKIM, TLS veya uygulama parolası anahtarı
bildiren proje, Linux ve macOS'ta çekirdek dökümünü başlarken kapatır. Göç
gerekmez; çökme incelemesi için döküm alan kurulumda döküm artık oluşmaz.

### İyelikli parametre adında daha açık öneri (K-439)

`özetini al` yazıp gövdede `özeti` kullanınca çıkan A001, artık çalışan yazımı
gösterir: parametre satırına da `özeti al` yaz. Dil davranışı değişmez.

### Kitaplıkta iki yeni işlem (K-445)

`metin_araclari` birimine `açıklamasız satırları seç` (boş ve `#` ile başlayan
satırları atar), `sozluk_araclari` birimine `anahtarlarını sırala` eklendi.

Göç: bu birimlerden birini kullanan programda aynı adlı kendi işlemin varsa
A008 alırsın; kendi işlemini sil ya da adını değiştir.

### `dil dene` koşulmayan testleri bildirir (K-443)

Proje klasöründe `dil dene`, giriş dosyasının kullanmadığı dosyalardaki testleri
koşmaz. Artık bunları dosya adı ve sayısıyla uyarır. Sonuç ve çıkış kodu
değişmez. Yeni [paket yazma rehberi](paket-yazma.md) yayımlandı; yeni projeler
`hedef/` klasörünü Git dışında tutar.

### Yapay zekâ araçları için dil referansı (K-442)

`docs/zee-dil-referansi.md` kalıpları, çalışan örnekleri ve bütün tanıları tek
dosyada toplar; yapay zekâ aracına bağlam olarak verilebilir. Aynı içerik
`docs/zee-dil-referansi.json` olarak araçlar içindir. Dosyalar kaynaktan
üretilir ve dille birlikte güncel kalır.

### Ağ oturumları için sürekli fuzz denetimi (K-435)

SMTP/IMAP akışı, PostgreSQL bağlantısı ve TLS oturumu günlük fuzz koşusuna
eklendi. İlk bulgusu yukarıdaki düzeltmedir. Dil davranışı değişmez.

### zeedili.com

Sürüm rozeti, yol haritası ve Gelişmeler v1.0.0-rc.3'e güncellendi; rc.3'ün
bilinen PostgreSQL sorunu ana sayfada da yazar. Yol haritasındaki kısmi madde
sayısı planla eşlendi (23), site haritasının tarihleri yenilendi.

## v1.0.0-rc.3 — 10 Aralık 2026 (sürüm adayı)

**Durum:** V1'in üçüncü sürüm adayı; GitHub'da ön-sürüm olarak yayımlandı. Bu
bir V1 yayını değildir. Etiket kaynağı
`63be6e2115070e6c5d6316cc5677821f508cae11`; derleyici kimliği `1.0.0-dev`
serisindedir.

### Ne var

v1.0.0-rc.2'den sonraki tarihli kayıtların hepsi (27 Kasım – 9 Aralık 2026):

- Takvim ve kişi istemcileri için DAV rotaları: uygulama parolası,
  PROPFIND/REPORT, ETag ve 207 yanıtı (RFC-0047).
- Bellekteki MIME gövdesinin yerleşik base64/quoted-printable çözümü (K-432,
  RFC-0048) ve veri köküne ham dosya kopyası (K-423, K-426).
- 128 öğeye kadar DKIM anahtar listesi (K-424), paylaşılan dizinde yazma kilidi
  (K-425), giden bağlantı çıktısının boşalması (K-428) ve büyük blokta boyla
  orantılı adım bütçesi (K-430) düzeltmeleri.
- HEAD isteğinin GET rotasını kullanması (K-421), daha hızlı sözlük ve değişken
  okuması, bağımlılık güvenlik güncellemeleri (K-427, K-431, K-433).
- Çevrimdışı playground güncel derleyiciyle yeniden üretildi (K-434). Dosya
  2 Aralık kaynağından kalmıştı. Üretim betiği artık derleyen makinenin dosya
  yollarını wasm'a yazmaz.

### Bilinen sorun

Enum gibi Zee'nin tanımadığı türde sütun seçen ve yanıtı birkaç parçada gelen
PostgreSQL okuması sonsuza dek bekleyebilir. Sütunu sorguda `::text` ile seç.
Düzeltme geliştirme dalındadır, bu adayda yoktur.

### Sürüm kapısı kanıtı

Aynı temiz kaynakta `scripts/guvenlik-kapisi.sh --surum-adayi` geçti: on
AddressSanitizer fuzz hedefi, iki Miri grubu, clippy, uyumluluk korukları ve tam
test (1644 geçti, 0 kaldı, 36 yok sayıldı). RC kanıt paketi
`d1632795acae27a99e46173bc7381c361844cfa02a573c6a0bacc3ed45362307`;
ayrıntı [fuzz kaydında](fuzz-rc.md).

### Kurulum

Linux (x86_64), macOS (arm64) ve Windows (x86_64) paketleri
[GitHub ön-sürüm sayfasındadır](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.3).
İndirdiğin paketi aç, önce imzayı doğrula, sonra kur
([runbook](surum-runbook.md)):
`bash scripts/imza-dogrula.sh <klasör>` (OpenSSL 3+; macOS'ta
`brew install openssl@3`) → `bash scripts/kur.sh --artefakt <klasör>` →
`dil sürüm`. Windows: `powershell -File scripts/kur.ps1 -Artefakt <klasör>`.

### V1 öncesi açık kapılar

- İnsan kullanılabilirlik oturumları (P27): 10 öğrenci/çocuk ve 5 profesyonel.
- Fiziksel Windows cihaz kabulü (P29).
- Bağımsız güvenlik incelemesi.
- Kısmi ürün kapıları: P05, P06, P24, P31, P34.

### Uyumluluk ve göç

Kaldırılan ya da yeniden adlandırılan dil yüzeyi yoktur. Bilinmeyen HTTP
yöntemine artık 501, yanlış yönteme `Allow` başlıklı 405 döner; ayrıntı
28 Kasım kaydındadır. Diğer değişikliklerin göç notu kendi tarihli kaydındadır.

## 9 Aralık 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir. Dil davranışı değişmedi.

### Site

- **zeedili.com görsel cila ve tam ekran bölümler.** Selçuklu yıldızı, İznik
  bordürü, lale ve kağıt zemin korunarak logo altınından yaldız geçişi,
  katmanlı gölgeler, giriş ve başlık bantlarında yavaş dönen büyük yıldız ve
  yumuşak belirme eklendi (`prefers-reduced-motion` açıkken hareket yok).
  Bütün ölçüler akışkan `rem` ölçeğine geçti; masaüstünde (≥861 px) her
  bölüm ve sayfa başlık bandı tam bir ekran yüksekliğindedir. Ana sayfadaki
  Gelişmeler ve Örnekler sayfası, oklarla ilerleyen ve yalnız tam kart
  gösteren döngüye dönüştü. Dil turu, Öğren ve Kurulum bölümleri ızgara ya
  da iki sütunla tek ekrana sığar. Yol haritası yatay zaman çizgisi, Manifesto
  iki sütun oldu. 2560×1310'dan 412×780'e altı görünür alanda bölüm taşması,
  yarım kart ve yatay taşma ölçümü temiz. `/belge/` altındaki uzun belge
  sayfaları bilinçli olarak akışla uzar. Gelişmeler'e bu yenilemenin kartı
  eklendi.

  **Göç:** Gerekmez.

## 7 Aralık 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir. Dil davranışı değişmedi.

### Güvenlik

- **JSON bağımlılığı güncellendi (K-433):** `serde_json` 1.0.157'ye
  yükseltildi (RUSTSEC-2026-0649: RawValue'nun Map üzerinden doğrulamayı
  atlaması; RUSTSEC-2026-0650: özel RawValue anahtarıyla derinlik sınırını
  atlayan yığın taşması). zee RawValue kullanmaz ve bu özellikleri
  etkinleştirmez; HTTP yanıtı JSON'unda derinlik sınırı önceki sürümde de
  geçerliydi. Dil davranışı ve çıktılar değişmez.

  **Göç:** Gerekmez.

### Değişenler

- **zeedili.com dağıtım betikleri canlı kuruluma uyduruldu.** `scripts/dagit.sh`
  ve `deploy/sunucu-kur.sh` artık sabit `/opt/zeedili` ve `/opt/zee/bin/dil`
  beklemez; `dil` ikilisi (sürümlü) ve site kökü `zeedili.service`
  drop-in'indeki ExecStart'tan okunur. Hedef host argümanla
  ya da `ZEE_SUNUCU` ile verilir; eksik önkoşul sessiz çıkış yerine açık
  hata verir. Dağıtım her seferinde `/var/backups/zeedili-icerik-<zaman>`
  yedeği alır; `dil denetle`, yeniden başlatma, hazırlık ya da canlı doğrulama
  düşerse içerik yedeğe geri alınır. `--kuru` hiçbir şeyi değiştirmeden
  sunucu önkoşullarını okur ve planı yazar.

  **Göç:** Elle dağıtım yerine
  `DIL_BIN=<dil> dogfood/zeedili-com/scripts/dagit.sh [--kuru] <host>`.
  Sunucuda değişiklik gerekmez.
- **Sözlük okuması ve değişken okuması hızlandı.** `X'in "k" değeri` ve
  `X'te "k" varsa`/`yoksa` artık sözlüğün ya da listenin tamamını
  kopyalamaz; yalnız bulunan öğe kopyalanır. Değişken okuması saklı değeri
  ikinci kez ölçmez. 1.000 anahtarlı sözlükte 20.000 okuma yerel ölçümde
  ~0,50 sn'den ~0,02 sn'ye indi. Çıktılar, tanılar ve C024 kaynak sınırı
  aynıdır ([ADR-171 eki](../adr/171-heap-zarfi-iadesi.md)).

  **Göç:** Gerekmez.

### Site

- **zeedili.com 28 Kasım–7 Aralık haberleri:** Gelişmeler bölümüne dokuz
  kart eklendi: sözlük/değişken okuması hızı, yerleşik MIME gövde çözümü
  (RFC-0048), 128 öğeli DKIM anahtar listesi, paylaşılan dizinde yazma
  kilidi, blok adım bütçesi ile giden çıktının boşalması, çevrimdışı
  playground, ham dosya kopyası, RFC-0047 takvim/kişi dilimleri ve HTTP
  405/501/HEAD yanıtları. Rakamlar bu sayfadaki kayıtlardan alındı.

## 5 Aralık 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Bellekteki MIME gövdesinin yerleşik çözümü (K-432, RFC-0048).** E-posta
  gövdesi artık tek kalıpla çözülür; karakter kümesi isteğe bağlıdır
  (yazılmazsa katı UTF-8; `latin1`, `latin5`, `cp1254`):

  ```text
  düz gövdenin quoted_printable çözümünü almayı dene olsun
  düz gövdenin mime base64 çözümünü latin5 olarak almayı dene olsun
  kod metnin quoted_printable karşılığı olsun
  ```

  Satırlı base64'te satır sonu ve boşluk atlanır; quoted-printable'da satır
  sonu CRLF ya da LF olabilir. Bozuk girdi çalışmayı durdurmaz, `C032`
  hata değeri (`tür`, `konum`) döner; sonuç 16 MiB metin sınırına bağlıdır.
  Aynı 531 KB gövdede saf Zee çözücü ~30 sn, yerleşik çözüm ~10 ms sürer.

  **Göç:** Gerekmez. Gövdeyi bayt listesi kurarak çözen kod yerleşik kalıba
  geçebilir; başarısız çözümde eski yavaş yola dönmeyin (bozuk bir bayt
  yavaş yolu yeniden seçtirir). Eski çözücüler CR'yi atıp denetim
  karakterlerini `�` yapıyorsa aynı süzgeci çözülmüş metne uygulayın.

## 4 Aralık 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Değişenler

- **DKIM anahtar listesi 128 öğeye kadar (K-424, ZM-F050).** Çok alanlı
  kurulumda her alan kendi `dkim_anahtarları` öğesi ve credential'ıyla
  bildirilebilir; tavan 16'dan 128'e çıktı (ör. 100 alan + döndürme
  kayıtları). 129. öğe yine `P015` verir. Alan+seçici ve credential
  tekilliği değişmedi; bir alanın anahtarıyla başka alan adına imza `C034`
  ile reddedilir. `dns` yetkinliği varsa açılıştaki TXT denetimi en çok 16
  eşzamanlı sorguyla yapılır.

  **Göç:** Gerekmez. 16 öğe sınırı yüzünden birden çok projeye bölünmüş
  kurulumlar tek `proje.dil`'de birleştirilebilir.

### Güvenlik

- **Yank'lenen bağımlılık güncellendi (K-431):** geçişli `pin-project-lite`
  0.2.17 üst akışta yank'lendiği (makro ayrıştırıcısı soundness düzeltmesi)
  için 0.2.19'a yükseltildi; başka bağımlılık değişmedi. Dil davranışı ve
  çıktılar değişmez.

  **Göç:** Gerekmez.

### Düzeltilenler

- **Paylaşılan dizinde başka hizmetin yazma kilidi (K-425, ZM-F053).**
  Unix'te aynı setgid dizine farklı kullanıcılarla yazan iki hizmetten
  ilki `.zee-yazma-kilidi` dosyasını gruba yalnız okuma izniyle (ör. 0644)
  oluşturduğunda ikinci hizmet kilidi açamıyor, yazım `C013` ile
  düşüyordu. Artık dizin setgid, gruba yazma ve geçiş izinliyse mevcut
  kilit salt okuma tanıtıcısıyla açılır ve iki hizmet aynı kilitte
  sıralanır; kilidin kipi ve sahipliği değişmez. Kilit dosyası sembolik
  bağ, sert bağ, FIFO ya da dizin olamaz.

  **Göç:** Gerekmez. Kilit dosyasının iznini elle 0660 yapan geçici
  kurulum adımları kaldırılabilir.

## 2 Aralık 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Düzeltilenler

- **Büyük blok, bloğu işleyen birime boyuyla orantılı adım bütçesi verir
  (K-430, ZM-F057).** Bağlantıdan nokta bloğu ya da bayt bloğu olarak
  dosyaya alınan iletiyi saf Zee ile bayt bayt çözen program (ör.
  quoted-printable/base64 + UTF-8), sabit 10 000 000 adımlık birim bütçesine
  sığmadığından ~40–50 KB kodlanmış Türkçe gövdede `C023` ile kesiliyor,
  bağlantı kapanıyordu. Başarılı blok birimi artık 10 000 000 adıma ek
  olarak alınan bayt başına 1 024 adım alır; bütçe yine sonludur (blok
  `bağlantı_blok_sınırı` ile, görev `bağlantı_ömrü` ile sınırlı) ve küçük
  bloktan sonra sonlanmayan döngü eskisi gibi `C023` ile durur. Satır
  okuması, web isteği, heap ve çıktı bütçeleri değişmedi.

  **Göç:** Gerekmez; mevcut programlar değişmeden düzelir. İşi parçalara
  bölmek için eklenen geçici çözümler kaldırılabilir.

- **Çevrimdışı playground yeniden açılır (K-429).** Depodaki
  `playground/zee-playground.html` v1.0.0-rc.2 dahil Ekim 2026'dan beri
  açılmıyordu: gömülü derleyici base64 dizisi Ekim tarihçe
  anonimleştirmesindeki metin değişimiyle bozulmuştu, tarayıcı `atob`
  adımında reddediyordu. Dosya güncel derleyiciden (`1.0.0-dev`, WASM ABI 3)
  yeniden üretildi; yeni `playground_testi` kapısı dizinin katı base64 ve
  geçerli wasm olduğunu, şablonla ve Cargo sürümüyle eş olduğunu, canlı site
  wasm'ıyla aynı ABI sürümünü taşıdığını denetler. Açık depo denetleyicisi
  geçerli wasm'a çözülen gömülü diziyi ikili dosya gibi metin saymaz.

  **Göç:** v1.0.0-rc.2 etiketi değiştirilmez; o etiketteki dosya açılmaz.
  RC2 kullanıcıları [canlı playground](https://zeedili.com/playground/)
  kullanır ya da `bash playground/olustur.sh` ile yerelde üretir. Bir
  sonraki sürüm adayında düzeltilmiş dosya yer alır.

- **Yanıt beklerken giden bağlantı çıktısı boşalır (K-428, ZM-F056).**
  STARTTLS sonrası yavaş ya da uzak (yüksek gecikmeli) bir alıcıya büyük
  gövde yazıp ardından yanıt satırı bekleyen program, gönderilemeyen son
  parçayı TLS kaydında ya da giden tamponda bırakıp yanıtı boşta süresi
  dolana dek bekliyordu; alıcı gövdenin kalanını beklediği için iki taraf
  da kilitleniyordu. Okuma beklemesi artık bekleyen çıktıyı karşı taraf
  okudukça boşaltır; düz TCP için de aynı kural geçerlidir. Okuma ve yazma
  süreleri değişmedi.

  **Göç:** Gerekmez; mevcut programlar değişmeden düzelir.

## 30 Kasım 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Eylemde ham dosya kopyası (K-426, ZM-F054).** Bir web yüklemesinin
  özgün baytları en çok 16 MiB boyutta bir tarama dizinine
  kopyalanabilir. Başarısız eylem yeni dosyayı mevcut geri alma
  mekanizmasıyla kaldırır. Yayım sonrası dizin eşzamanlama hatasında
  kopya aynı yazıcı kilidi altında geri çekilir.

- **Veri köküne ham dosya kopyası (K-423, ZM-F052).** Linux ve macOS’ta
  `kaynak dosyasını hedef dosyasına akışla kopyalamayı dene` yeni bir
  `veri:` hedefini en çok 32 MiB ham baytla yayımlar. Hedefteki eski
  dosya korunur. Sonuç yazılan bayt sayısıdır ve medya içeriğini bellekte
  bir dil değerine dönüştürmez. Veri kökü tek-bağ kuralına (K-422) uyar:
  sert bağlı kaynak ya da yazma kilidi C013 ile reddedilir.

  **Göç:** Gerekmez; yeni yüzeydir.

### Güvenlik

- **Ed25519 eğri bağımlılığı güncellendi (K-427):** `ed25519-dalek`'in
  kullandığı `curve25519-dalek` 5.1.0'a yükseltildi (RUSTSEC-2026-0620:
  AVX-512 arka ucunda skaler çarpım yanlış sonuç verebiliyordu). zee bu arka
  ucu etkinleştirmez; dil davranışı ve çıktılar değişmez.

  **Göç:** Gerekmez.

## 28 Kasım 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Durumlu metin yanıtı ve `text/vcard` (RFC-0047 dilim A, ADR-182):** rota
  bellekteki metni kayıtlı metin türüyle birlikte sabit bir durumla
  gönderebilir: `xml metnini "application/xml" türünde 207 durumuyla gönder`.
  Durum kaynakta görünen literal ve yalnız 200, 201, 207, 400, 403, 404, 409,
  412 ya da 415 olabilir; başka durum ya da değişken S037'dir. Başlıklar
  durumsuz türlü yanıtla aynıdır. Kişi kartı için `text/vcard` metin türü
  eklendi (web metin ve dosya yanıtı; e-posta eki değil). Takvim/kişi
  eşitlemesinin (CalDAV/CardDAV) ilk parçasıdır; kimlikli DAV rotası,
  PROPFIND/REPORT, başlık okuma ve ETag sonraki dilimlerdedir.
- **Uygulama parolası (RFC-0047 dilim B, ADR-182):** `parola yeni uygulama
  parolası olsun` cihaz başına bir uygulama parolası üretir (`kriptografi`):
  `görünen` (`zua1-…`, kullanıcıya bir kez gösterilir), `önek` ve `özet`
  (`zuah1:` HMAC-SHA256; veritabanına yalnız önek ve özet yazılır). HMAC
  anahtarı yeni `uygulama_parolası_anahtarları "k2026 <credential>" listesi
  olsun` bildirimiyle ayrı bir credential'dan okunur; ilk anahtar etkindir,
  sonrakiler döndürme sırasında eski parolaları doğrulamak için tutulur.
  Üretim yalnız oturumlu ya da yetkili POST/PUT/PATCH/DELETE rotasında ya da
  rota dışı kodda yapılır (aksi T063); IO izi kaydı açıkken üretilmez. Takvim/
  kişi istemcilerinin bu parolayla bağlanması sonraki dilimdedir.

  **Göç:** Gerekmez. Argon2id ile saklanan eski IMAP uygulama parolaları
  değişmez; yeni biçime geçiş ürün kararıdır.
- **Takvim/kişi istemci rotası (RFC-0047 dilim C, ADR-182):** rotanın ilk
  satırı `dav istemcisi gerekli` olduğunda Thunderbird, DAVx5 ve Apple
  takvim/kişi istemcileri çerez ve CSRF olmadan, `Authorization: Basic` ve
  uygulama parolasıyla bağlanır. `PROPFIND` ve `REPORT` yöntemleri yalnız bu
  rotalarda yazılır (aksi T064); POST/PATCH bu rotada olamaz (T065); rota
  çerez/oturum/CSRF kullanamaz (T066). Kimliği ürünün `dav_kimlik_çözücüsü`
  işlemi bulur (proje kipinde T067); parola sabit zamanlı doğrulanır,
  kullanıcı adı ASCII büyük/küçük harf duyarsızdır, hesap parolası kabul
  edilmez, salt okuma parolası PUT/DELETE yapamaz, başarısız denemeler 429
  ile sınırlanır. Çapraz kökenli tarayıcı isteği 403'tür. Üretimde DAV
  ayrı bir adreste sunulur: `dav_kökeni "https://dav.<alan>" olsun`. DAV
  yolu altında `OPTIONS` otomatik yanıtlanır. İstek gövdesi, `Depth`/
  `If-Match` başlıkları ve ETag sonraki dilimdedir.

  **Göç:** Gerekmez. `PROPFIND`/`REPORT` artık kayıtlı yöntemdir: DAV
  rotası olmayan ama tanımlı bir adreste 501 yerine 405 + `Allow`, tanımsız
  adreste 404 alır.
- **DAV başlıkları, istek gövdesi ve ETag (RFC-0047 dilim D):** DAV rotası
  `derinlik isteğin "Depth" başlığı olsun`, `koşul isteğin "If-Match"
  başlığı olsun` (liste; `*` ayrı değer) ve `takvim isteğin ham gövdesi
  olsun` ile isteği okur; `yanıta "ETag" başlığını etiket olarak ekle` ile
  yanıta ETag yazar. Yalnız `Depth`, `If-Match`, `If-None-Match` okunabilir;
  `Authorization`, `Cookie`, `Origin` gibi güven başlıkları derlemede
  reddedilir (S052). `Depth`'siz ya da `infinity` PROPFIND 403'tür. PUT
  gövdesi en çok 1 MiB (`text/calendar`, `text/vcard`), REPORT/PROPFIND 256
  KiB (`application/xml`, `text/xml`); gövde satır sonu dahil olduğu gibi
  gelir. Böylece RFC-0047'nin dört dilimi tamamlandı.

  **Göç:** Gerekmez.

### Değişenler

- **Yanlış yönteme 405 + `Allow`, bilinmeyen yönteme 501 (RFC-0047 dilim A):**
  yolu tanımlı ama yöntemi olmayan istek artık 405 ile birlikte o yolun
  yöntemlerini `Allow` başlığında (ör. `GET, HEAD, DELETE`) alır. Dilin
  tanımadığı yöntem (PROPFIND, REPORT, OPTIONS, LOCK, MKCALENDAR…) yoldan
  bağımsız 501'dir; önceden yola göre 405 ya da 404 alıyordu. `--web-proxy`
  profilinde bu yöntemler durum değiştiren yöntem sayılır, `Origin`'siz
  istek önce 403 alır. Durum satırı 200/201/204/207/409/412/415/501 için
  `Error` yerine kanonik açıklamayı taşır; 204 yanıtı gövde,
  `Content-Type` ve `Content-Length` taşımaz.

### Düzeltilenler

- **Veri kökü Ubuntu 22.04'te ayrıcalıksız hizmette çalışır (K-422):**
  `/proc/sys/fs/protected_hardlinks` dosyası Ubuntu 22.04'te yalnız root'a
  okunur; root olmayan hizmet `veri:` yolunu kullanınca C013
  "`fs.protected_hardlinks` okunamadı (/proc bağlı değil)" alıyordu. Değer
  okunamıyorsa kök artık kabul edilir; değer `0` ise ("çekirdek koruması
  kapalı") ya da `/proc` gerçekten yoksa yine reddedilir ve ileti hangisi
  olduğunu söyler. Bunun güvencesi olarak `veri:` yazımları (ekleme, üzerine
  yazma, çözerek/base64 ekleme, taşıma, eylem içi silme) birden çok sert bağ
  (hard-link) taşıyan hedefi C013 ile reddeder; başka hizmetin paylaşılan
  klasöre bağladığı dış dosya okunmaz ya da kopyalanmaz. İzsiz silme yalnız
  bağ girdisini kaldırır.

  **Göç:** Gerekmez. Veri kökündeki dosyalar zee'nin yazdığı tek bağlı
  dosyalardır; elle sert bağ kurulmuş dosya varsa kopyayla değiştirin.
- **HEAD isteği GET rotasını kullanır (K-421):** GET rotası olan her adres
  HEAD isteğine de GET ile aynı durum ve başlıklarla, gövdesiz yanıt verir
  (RFC 9110 §9.3.2); statik, önekli, dosya ve metin yanıtlı rotalar dahil.
  Önceden ayrı HEAD rotası yazılmadıkça HEAD 405 alıyordu; 405 + `Allow`
  düzeltmesiyle (`Allow: GET`) bu canlı sağlık denetimlerinde görünür oldu.
  Açık HEAD rotası yazılmışsa o kullanılır. `Allow` artık GET varken HEAD'i
  de anar (`GET, HEAD`). Yalnız POST gibi GET'siz adreslerde HEAD 405 kalır.

  **Göç:** Gerekmez; yalnız HEAD için yazılmış özdeş rotalar silinebilir.

  **Göç:** Gerekmez. Bilinmeyen yöntemde 404/405 bekleyen istemci ya da
  izleme kuralı varsa 501'e güncellenmelidir.

## 27 Kasım 2026 — rc.2 sonrası geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.2.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik

- **RC fuzz kapısı on hedefe çıktı (K-418, K-419):** e-posta başlığından
  gelen alan adını okuyan `psl` ve DNS'ten gelen DKIM anahtarını okuyan
  `dkim_anahtari` hedefleri, günlük fuzz koşusunda yeşil geçtikten sonra
  sürüm adayı (RC) fuzz kapısına da alındı. Bundan sonraki her RC adayı on
  hedefin hepsini aynı commit'te 30–60 dakika AddressSanitizer altında ister;
  RC hedefleri ve girdi sınırları günlük koşuyla birebir aynıdır. Kural
  geriye dönük değildir: önceki sekiz hedefli RC kanıtları kendi commit'lerinin
  kapısıyla geçerli kalır. Yerel dış RC paketinde kural sürümü açıkça yazılır
  (`zee-local-asan-miri-campaign-2`, `zee-rc-fuzz-hedefleri-10`). On hedefli
  RC kampanyası henüz koşulmadı. Dil davranışı değişmedi.

  **Göç:** Dil kullanıcısı için gerekmez. Yerel RC kampanyası yürütenler yeni
  `scripts/rc-kampanyasi.py` ile on hedefli paket üretir; eski `campaign-1`
  paketi yalnız kendi kaynak commit'inin `scripts/rc-kaniti.py`'siyle
  doğrulanır.

### Site

- **zeedili.com v1.0.0-rc.2 haberi:** Gelişmeler bölümüne ikinci sürüm
  adayı haberi eklendi (kapı kanıtı rakamları, V1 olmadığı ve açık P27,
  P29 ile kısmi ürün kapıları). Menüdeki sürüm rozeti, giriş çipi,
  yapılandırılmış veri sürümü ve "son etiket" ifadeleri v1.0.0-rc.2'ye
  çekildi.

## v1.0.0-rc.2 — 27 Kasım 2026 (sürüm adayı)

**Durum:** V1'in ikinci sürüm adayı; GitHub'da ön-sürüm olarak yayımlanır.
Bu bir V1 yayını değildir: son `v1.0.0`, aşağıdaki açık kapılar kapanınca
etiketlenir. Etiket kaynağı `106d939cf6ff8a64d01873fabae3f88afd327726`;
derleyici kimliği `1.0.0-dev` serisindedir.

### Ne var

- Linux (x86_64), macOS (arm64) ve Windows (x86_64) için hazır `dil` ve
  `dillsp`; iki bağımsız temiz derlemede birebir aynı ikili, SBOM,
  provenance ve resmî yayıncı imzası
  ([yayıncı anahtarı](yayinci-anahtari-v1.txt)).
- v1.0.0-rc.1'den bu yana aşağıdaki bütün geliştirme güncellemeleri
  (20 Ekim – 27 Kasım 2026 kayıtları): ağ sunucusu, DNS ve posta kimlik
  doğrulama ilkelleri (RFC-0039, RFC-0044), bayt/kodlama/özet yüzeyi
  (RFC-0043), liste sıra erişimi (RFC-0029), K-419/GB-184 DKIM anahtar
  düzeltmesi ve güvenlik/correctness düzeltmeleri. Her değişikliğin
  davranışı ve göç adımı kendi tarihli kaydındadır.

### Sürüm kapısı kanıtı

Aynı temiz kaynakta `scripts/guvenlik-kapisi.sh --surum-adayi` geçti: RC
kanıt paketi `385cb0b53140717b2006ece6aee6ce473c3ddd041e85e8375fd39005b99077a1`
(sekiz AddressSanitizer fuzz hedefi yerelde hedef başına 1.801 sn ve
GitHub fuzz-rc koşusu 45961432810'da 9/9; çökme, zaman aşımı ve sanitizer
bulgusu yok; iki Miri grubu), clippy, tam test 1583 geçti / 0 kaldı / 36
yok sayıldı, conformance, semantic regresyon ve core-freeze korukları.
`tani_kalitesi`, `spec_drift`, `faz_test_matrisi` ve `islev_egilimi`
temiz. Ayrıntı [fuzz-rc tarihçesinde](fuzz-rc-gecmisi-v1.tsv).

### Kurulum

Paketler [GitHub ön-sürüm sayfasındadır](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.2)
(`surum-adayi` koşusu 46011821702: üç platform iki temiz klon, imza
doğrulaması, kurulum tatbikatı yeşil). İndirilen paketi açın, önce imzayı sonra kurulumu doğrulayın
([runbook](surum-runbook.md)):
`bash scripts/imza-dogrula.sh <klasör>` (OpenSSL 3+; macOS'ta
`brew install openssl@3`) → `bash scripts/kur.sh --artefakt <klasör>` →
`dil sürüm`. Windows: `powershell -File scripts/kur.ps1 -Artefakt <klasör>`.

### V1 öncesi açık kapılar

- İnsan kullanılabilirlik oturumları (P27): 10 öğrenci/çocuk ve 5 profesyonel.
- Fiziksel Windows cihaz kabulü (P29).
- Kısmi ürün kapıları: göç/uyumluluk (P05), teslim (P06), pilot güvenlik (P24),
  PostgreSQL üretim (P31), worker işletimi (P34).

### Uyumluluk ve göç

v1.0.0-rc.1'den bu yana yeni yüzeyler eklemedir; kaldırılan ya da yeniden
adlandırılan yüzey yoktur. Davranışı daralan durumların (ör. bozuk DKIM
anahtarının C034 ile reddi) göç notu ilgili tarihli kayıttadır.

## 27 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; bu kayıttaki değişiklikler
v1.0.0-rc.2'ye dahildir.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik


- **Kamu son ek listesi için fuzz hedefi (K-418):** `AD alanının kurumsal
  alanı` ifadesinin kullandığı kamu son ek listesi ayrıştırıcısı ve kurumsal
  alan hesabı yeni `psl` fuzz hedefiyle günlük fuzz koşusuna alındı. Hedef
  e-posta başlığından gelebilecek her alan adını ve küçük kural listelerini
  ayrı yazılmış bir referans uygulamayla karşılaştırır; sonuç her zaman ya
  boştur ya da adın küçük harfli sonekidir. Sürüm adayı (RC) fuzz kapısı
  sekiz hedefte kalır; `psl` hedefinin oraya alınması ayrı karardır. Dil
  davranışı değişmedi.

  **Göç:** Gerekmez.

- **DKIM açık anahtarı için fuzz hedefi ve bozuk RSA anahtarı reddi
  (K-419):** DNS'ten gelen DKIM `p=` anahtarını okuyan bölüm yeni
  `dkim_anahtari` fuzz hedefiyle günlük fuzz koşusuna alındı. Hedef her
  anahtarı ayrı yazılmış bir referans okuyucuyla karşılaştırır. İlk bulgu
  düzeltildi: açık üssü kanonik olmayan (ör. baştaki gereksiz sıfır), çift,
  1 ya da çok büyük olan ya da modülü çift olan RSA anahtarı önceden kabul
  ediliyor, doğru imza bile `doğrulandı` = `yanlış` dönüyordu. Böyle bir
  anahtar artık spec/31 §3'teki gibi kriptografiden önce C034
  `anahtar_bozuk` rettir. DMARC sonucu değişmez; imza atlatma yoktur.
  Sürüm adayı (RC) fuzz kapısı sekiz hedefte kalır; `dkim_anahtari`
  hedefinin oraya alınması ayrı karardır.

  **Göç:** Gerekmez. Bozuk anahtarı imza sahteciliği (`yanlış`) olarak
  günlüğe yazan ürün kodu artık C034 `anahtar_bozuk` ret Sonucunu görür;
  ikisi de DKIM `pass` değildir.

### Site

- **Sürüm notları ham kopyası:** `/updates/surumler.md` ham kaynağı K-418
  kaydıyla, ardından on hedefli RC fuzz kapısı kaydıyla yeniden üretildi;
  `/belge/surumler/` sayfasıyla aynı içeriği taşır.

## 26 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik

- **RC fuzz kapısı sekiz hedefte yeşil (K-412, K-417):** ağdan gelen
  MIME, quoted-printable ve AUTH girdisini çözen `kodlama` modülü, kendi
  RFC 4648/2045 kâhiniyle RC fuzz kapısının sekizinci hedefi oldu (K-412).
  Yedi hedefli ilk kampanyada `dkim_imza_girdisi` hedefinin kalması bir
  kâhin hatasıydı: RFC 6376 etiket adıyla `=` arasında boşluğa izin verir,
  dilin denetimi bunu doğru kabul ediyordu, kâhin ise reddediyordu. Kâhin
  düzeltildi; ürün kodu değişmedi, güvenlik bulgusu yok (K-417). Ardından
  `9c003fff` üzerinde sekiz hedef iki ortamda da yeşil geçti: yerelde
  (macOS arm64) hedef başına 1.801 sn ve toplam 65.479.628 yürütme,
  GitHub `fuzz-rc` koşusunda dokuz işin dokuzu başarılı, hedef başına
  3.601 sn ve toplam 3.586.383.968 yürütme. Crash, timeout ve sanitizer
  bulgusu sıfır; seçili Miri grupları 2/2 geçti. Sonuçlar
  `docs/fuzz-rc-gecmisi-v1.tsv` tarihçesindedir.

  Bu bir sürüm etiketi değildir: `guvenlik-kapisi.sh --surum-adayi`
  kapısının clippy, tam test ve koruk adımları ayrıca koşulacaktır.

  **Göç:** Gerekmez; dil davranışı değişmedi.

- **Satırlı base64 aktarımında dosya sonundaki aralık (K-414, GB-183):**
  `… dosyasının base64 satırlarının K baytından N baytını bağlantıya
  aktarmayı dene`, boyu 57'ye bölümünden 55 ya da 56 kalan dosyada K
  kodlanmış çıktının sonuna eşit ya da daha büyükse `dil dene`/test
  ortamında paniğe, gerçek sunucunun debug derlemesinde bağlantı görevinin
  çökmesine yol açıyordu; istemcinin seçtiği aralıkla (IMAP `BODY[]<o.n>`)
  tetiklenebilen bir hizmet dışı bırakma açığıydı, veri sızıntısı yoktu. Artık her dosya boyunda belgelendiği gibi 0 bayt
  yazılır ve `0` döner.

  **Göç:** Gerekmez.

- **DKIM ve X.509 ayrıştırıcıları sürüm adayı fuzz kapısında (K-411):**
  DKIM imza girdisi ile sertifikadan açık anahtar çıkaran X.509 ayrıştırıcısı
  için iki yeni fuzz hedefi eklendi; sürüm adayı fuzz kapısı beş hedeften
  yediye çıktı. Her aday artık bu iki hedefi de AddressSanitizer altında
  çalıştırmak zorunda. Dil davranışı değişmedi.

  **Göç:** Gerekmez.

- **Gizli değer biçimi tek katı base64 çözücüyle okunuyor (K-410):**
  derleyicideki dört ayrı base64 kodlayıcı/çözücü tek uygulamada
  birleştirildi. Şifreli `zee1:` değerlerin, e-posta başlık/gövde/AUTH
  kodlamasının ve CSP betik özetinin çıktısı değişmedi. `zee1:` değeri
  çözülürken aynı baytlara çözülen kanonik olmayan ikinci yazım ve ortada
  dolgu taşıyan birleşik dörtlüler artık `gizli değer base64 biçimi bozuk`
  ile reddedilir.

  **Göç:** Zee'nin ürettiği şifreli değerler her zaman kanoniktir ve
  eskisi gibi çözülür; bir şey yapmanız gerekmez. Elle bozulmuş bir `zee1:`
  değeri artık reddedilir: böyle bir değeriniz varsa özgün metni
  `<metin>in gizli şifrelenmişi` ile yeniden şifreleyin.

- **`yönlendir` ve `yanıtını gönder` artık rotayı bitirir (K-403):** Önceden
  rota gövdesinde yanıt ya da yönlendirme gönderildikten sonra kod çalışmaya
  devam ediyordu. Bu yüzden şu tür bir koruma güvenli değildi:

  ```text
  yetkili değilse
      "/giris" adresine yönlendir
  kaydı sil
  ```

  Ziyaretçi giriş sayfasına yönlendiriliyor ama `kaydı sil` yine de
  çalışıyordu. Artık yanıtı belirleyen ilk `yanıtını gönder`/`yönlendir`
  rotayı orada bitirir (çağrılan işlemin, döngünün ya da iç bloğun içinden
  gönderilse de). Ziyaretçinin gördüğü yanıt değişmez; değişen, yanıttan
  sonraki çerez/oturum/veritabanı işlemlerinin, eylemlerin ve çıktının artık
  koşmamasıdır. `dil denetle --lint` rota içinde yanıttan sonra kalan
  ulaşılamaz satırı S047 uyarısıyla gösterir.

  **Göç:** Çoğu program için bir şey yapmanız gerekmez. Yanıttan sonra
  bilerek bir iş yapıyorsanız (ör. günlük satırı), o satırı yanıttan önceye
  taşıyın. Dosya yanıtı (`… ek olarak göndermeyi dene`) bir `Sonuç`
  ifadesidir, rotayı bitirmez; rota dışındaki (`test` bloğu, üst düzey)
  yanıt cümleleri de eskisi gibi akışı sürdürür.

### Eklenenler

- **Makine uç noktası (K-405):** Outlook'un otomatik hesap kurulumu gibi
  tarayıcı olmayan istemciler için CSRF istemeyen POST rotası yazılabilir:

  ```text
  POST "/autodiscover/autodiscover.xml" adresine istek geldiğinde
      herkese açık makine uç noktası
      gövde isteğin ham gövdesi olsun
  ```

  Bu rota `_csrf` ve `Origin` istemez; karşılığında oturuma, çerezlere ve
  CSRF belirtecine hiç ulaşamaz (derlemede T061), yanıtı asla `Set-Cookie`
  taşımaz. `isteğin ham gövdesi` gövdeyi en çok 8 KiB UTF-8 metin olarak
  verir; yalnız `text/xml`, `application/xml` ve `application/json` kabul
  edilir (başkası 415, büyük gövde 413). Yol sabit olmalı, yöntem POST
  (T060); ham gövde başka rotada okunamaz (T062). Dil XML ayrıştırmaz.

  **Göç:** Gerekmez; mevcut rotaların davranışı değişmez. Sıradan POST
  rotaları CSRF ve Origin istemeye devam eder.

- **Ekli iletinin gövdesi tek dosyada kurulabiliyor (K-408):** bir dosyayı
  e-posta ekinin biçiminde (RFC 2045 base64, 76 karakterlik CRLF
  satırları) başka bir dosyanın sonuna ekleyen yeni kalıp:
  `n "ekler/ek.bin" dosyasını base64 satırlarıyla "giden/govde.eml"
  dosyasına eklemeyi dene olsun`. Sonuç yazılan bayt sayısıdır; çıktı
  aynı dosyanın `bağlantıya aktarmayı dene` çıktısıyla bayt bayt aynıdır.
  Böylece başlıklar ve metin parçası yazılmış gövde dosyasına ek eklenir,
  ardından `bh=` aynı dosyadan `… dkim gövde özetini almayı dene` ile
  alınır: ekli giden ileti de DKIM ile imzalanabilir. Ek belleğe alınmaz;
  ekleme mevcut `eklemeyi dene` gibi atomiktir (dosyanın önceki içeriği
  korunur, okuyan eski ya da yeni bütünü görür). Kaynak en çok 32 MiB,
  hedefin toplamı en çok 32 MiB olabilir (≈ 23 MiB ham ek); aşımda, eylem
  içinde ya da yetkisiz yolda dosyaya hiç bayt yazılmaz ve C013 döner.
  Kaynak `dosya-okuma` (`veri:` için `veri-okuma`), hedef `dosya-yazma`
  (`veri:` için `veri-yazma`) ister.

  **Göç:** yok; yeni kalıptır.

- **`dil göçür --ileri-kayitlara-izin` (K-407):** Aynı veritabanını paylaşan
  iki uygulama sürümünden yenisi daha yeni bir göçü uyguladıktan sonra eski
  sürüme geri dönüldüğünde, eski sürümün `dil göçür` çağrısı artık bu bayrakla
  düşmeden açılabiliyor. Ağacınızdaki bütün göçler aynı ad ve içerikle
  uygulanmışsa ve fazla kayıtlar ağacınızdaki en yüksek sürümden yeniyse hiçbir
  SQL çalışmaz, kayıtlara dokunulmaz ve fazlalar `İleri kayıt` satırıyla
  raporlanır; `--durum` ve `--kuru` ile de kullanılır. Değişmiş göç, aradaki
  kayıp dosya ya da ileri kayıt varken bekleyen göç eskisi gibi C026'dır.
  Bayraksız davranış değişmedi; göç adımı gerekmez. İleri göçlerin eski kodla
  uyumlu kalması uygulamanın sorumluluğudur
  ([ADR-181](../adr/181-goc-ileri-kayit-toleransi.md)).

- **DKIM anahtarı DNS'te yayımlananla açılışta karşılaştırılır (K-413):**
  `dkim_anahtarları` bildiren ve `dns` yetkinliği olan bir Zee programı
  başlarken her anahtarın `<seçici>._domainkey.<alan>` TXT kaydını sorar.
  Yayımlanan açık anahtar özel anahtarınıza uymuyorsa ya da iptal edilmişse
  (boş `p=`), yalnız o anahtar devre dışı kalır. Açılışta hangi alan ile
  seçicide sorun olduğu `HATA:` satırıyla yazılır, o anahtarla imza denemesi
  `anahtar_dns_uyuşmuyor` ya da `anahtar_iptal` hatası döner. Program ve
  öteki alanların anahtarları çalışmaya devam eder: çok kiracılı bir posta
  sunucusunda tek bir müşterinin DNS değişikliği bütün hizmeti durdurmaz.
  Kayıt henüz yoksa ya da DNS o an yanıt vermiyorsa yalnız uyarı yazılır ve
  anahtar kullanılmaya devam eder.

  **Göç:** Yeni anahtar yayımlarken önce DNS kaydını, sonra `proje.dil`'deki
  seçiciyi güncelleyin. Ürün kodu bu iki hatayı yakalayıp iletiyi imzasız
  gönderebilir ve yöneticiyi uyarabilir. `dns` bildirmeyen projeler
  etkilenmez.

- **Türlü metin yanıtı (K-406):** Rota bellekte kurduğu bir metni artık
  kayıtlı bir metin türüyle gönderebilir; örneğin takvim aboneliği adresi:

  ```text
  GET "/takvim/yayin.ics" adresine istek geldiğinde
      herkese açık
      takvim metnini "text/calendar" türünde gönder
  ```

  Tür yalnız `"text/plain"`, `"text/csv"`, `"text/calendar"` ya da
  `"application/xml"` olabilir ve tırnak içinde yazılır; başka tür (HTML, SVG,
  betik, PDF/görsel gibi ikili türler) derlemede S037'dir. Yanıt dosya
  yanıtıyla aynı güvenlik başlıklarını taşır (`nosniff`, `no-store`, sandbox
  CSP), indirme eki değildir ve gövdeyi değiştirmez: RFC 5545'in istediği
  CRLF satır sonlarını metnin kendisi taşımalıdır — CR karakterini
  `cr 13 kod noktası harfini almayı dene olsun` (K-402) ile üretin. Cümle `yanıtını gönder`
  gibi rotayı bitirir. Var olan programlar etkilenmez; göç gerekmez.

- **Giden posta için DKIM imzası (K-397):** posta sunucusu yazan bir Zee
  programı artık gönderdiği iletiyi kendi alanı adına DKIM ile
  imzalayabiliyor. Alıcı sunucu DMARC denetiminde iletinin gerçekten sizin
  alanınızdan geldiğini görür; böylece iletiler istenmeyene düşmez ve alan
  `p=reject` politikasına geçebilir. Özel anahtar kaynak kodda ya da
  `proje.dil`'de durmaz; `proje.dil` yalnız anahtarın credential adını yazar:
  `dkim_anahtarları "ornek.test z2026a ed25519-sha256 zeemail_dkim_anahtari"
  listesi olsun` (`kriptografi` yetkinliği). Program başlarken anahtarı
  systemd credential dizininden (yoksa ortamdan) bir kez okur. RSA 2048–4096
  bit ya da Ed25519 PKCS#8 PEM olmayan anahtarla süreç hiç başlamaz.
  Kanonikleştirdiğiniz başlık bloğunu `veri verisi için
  "zeemail_dkim_anahtari" özel anahtarıyla "ed25519-sha256" olarak
  imzalamayı dene` ile imzalarsınız; sonuç `b=` değeridir.

  Anahtarın başkası adına imza atmasını önlemek için dil, imzalanacak bloğu
  önce denetler:
  - Son alan boş `b=` ile biten DKIM-Signature olmalı.
  - Bu alandaki `d=`, `s=` ve `a=` değerleri bildirilen anahtarla aynı
    olmalı.
  - `h=` `from` içermeli.
  - From adresi `d=` alanında ya da alt alanında olmalı.

  Uymayan blok imzalanmaz, C034 `geçersiz` döner.

  Büyük iletiler için yeni bir kalıp da geldi:
  `blok dosyasının gövde_başı baytından "relaxed" kipinde dkim gövde
  özetini almayı dene`. Gövde özetini (`bh=`) doğrudan dosyadan, akışla,
  32 MiB'a kadar hesaplar. Başlıklarıyla birlikte saklanan ham iletide
  gövdenin başladığı baytı verirsiniz; `simple` ve `relaxed` gövde
  kanonikleştirmesi dilin içinde yapılır, satır sonu LF ya da CRLF
  olabilir. Önceki `gövdesinin dkim gövde özeti` Metin ilkesi 256 KiB üstü
  gövdede çalışmıyordu. Bu yüzden ekli iletiler imzalanamıyor, 400 KB'lık
  meşru imzalı gelen ileti de doğrulanamayıp İstenmeyen'e düşüyordu.

  **Göç:** Yok; yeni yüzey. `dil dene` anahtar yüklemez, imza C034
  `anahtar_bilinmiyor` döner. Büyük gövdede Metin ilkesi yerine dosya
  ilkesini kullanın.

- **Metnin bayt sayısı, base64 ve kod noktası (K-402, RFC-0043 Dilim 2):**
  bellekteki metin için beş yeni kalıp eklendi. Hepsi yetkinlik istemez:

  ```text
  oktet satırın utf8 bayt sayısı olsun                 # "ç" → 2, "😀" → 4
  kod alanın base64 karşılığı olsun                    # dolgulu RFC 4648 base64
  düz kodun base64 çözümünü almayı dene olsun          # Sonuç<Metin>
  sayı harfin kod noktası olsun                        # "A" → 65
  nul 0 kod noktası harfini almayı dene olsun          # Sonuç<Metin>
  ```

  `uzunluğu` harf saymayı sürdürür; SMTP/IMAP gibi oktet sınırları artık
  `utf8 bayt sayısı` ile doğru denetlenir. base64 çözümü tek satırlık
  protokol alanı içindir ve katıdır: dolgu zorunludur; boşluk, satır sonu
  ve alfabe dışı karakter reddedilir; çıktı en çok 1 MiB ve geçerli UTF-8
  olmalıdır. Bozuk girdi C032 verir (`tür` ve `konum`); hata mesajı
  girdiyi (ör. parolayı) taşımaz. `kod noktası harfi` NUL ve CR gibi kaçışla
  yazılamayan karakterleri de üretir. Tek harf
  olmayan metnin `kod noktası` çalışma hatasıdır. Onaltılık dönüşüm ve
  base64url bu sürümde yoktur.

  **Göç:** Gerekmez. Elle yazılmış base64 döngüleri bu kalıplarla
  değiştirilebilir.

- **Gerçek alıcıda DKIM kanıtı yöntemi (K-416):** imzalı iletinin gerçek
  bir posta sağlayıcısında `dkim=pass` ve DMARC `pass` aldığını kanıtlamak
  için adım adım rehber ([docs/dkim-alici-kaniti.md](dkim-alici-kaniti.md))
  ve ağsız bir denetim betiği (`scripts/dkim-alici-kaniti.py`) eklendi.
  Betik yalnız alıcının eklediği en üstteki `Authentication-Results`
  başlığına güvenir, alttaki sahte `pass` başlıklarını yok sayar ve alan,
  seçici, adres ya da IP basmadan anonim bir kanıt satırı üretir. Kanıtın
  kendisi operatör adımıdır; dil davranışı değişmedi.

### Site

- **zeedili.com 25–26 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-403 `yönlendir` ve `yanıtını gönder` sonrası rotanın bitmesi, K-390 kurumsal alan ve DKIM imza doğrulaması (RFC-0044) ve K-404 parola değişiminde öteki oturumları kapatma deseni haberleri eklendi. K-403 kaydı birleştiği güne (26 Kasım) taşındı. Dil davranışı değişmedi.
- **zeedili.com 26 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-397 giden posta DKIM imzası ve dosyadan akışlı gövde özeti (RFC-0044) ile K-402 metnin bayt sayısı, base64 ve kod noktası kalıpları (RFC-0043) haberleri eklendi. Dil davranışı değişmedi.
- **zeedili.com 26 Kasım akşam haberleri:** ana sayfa Gelişmeler bölümüne K-405 makine uç noktası, K-406 türlü metin yanıtı, K-407 `dil göçür --ileri-kayitlara-izin` (ADR-181), K-408 dosyanın base64 satırlarını dosyaya ekleme, K-413 açılışta DKIM DNS denetimi, K-410 katı base64 ve `zee1:` göç notu, K-414 bağlantı aktarım penceresi (GB-183) ile K-411/K-416 DKIM güvence işleri haberleri eklendi. K-414 kaydı Düzeltilenler'den Güvenlik'e taşındı; K-411 ve K-416 kayıtları eklendi. Dil davranışı değişmedi.
- **zeedili.com RC fuzz haberi:** ana sayfa Gelişmeler bölümüne K-412 ve K-417'yi kapsayan “RC fuzz kapısı sekiz hedefte” haberi eklendi; sürüm etiketi olmadığı ve `--surum-adayi` adımlarının ayrıca koşulacağı belirtildi. K-412/K-417 ve `9c003fff` kampanya sonucu Güvenlik kaydına eklendi. Dil davranışı değişmedi.

## 25 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik

- **Parola değişiminde öteki oturumları kapatma deseni belgelendi (K-404):**
  ZeeMail dış güvenlik incelemesi, parola değişince kullanıcının öteki
  cihazlardaki oturumlarını kapatmanın bir yolunu istedi. Yeni dil özelliği
  gerekmedi: var olan `web oturumlarını listelemeyi dene` ve
  `web oturumunu iptal etmeyi dene` ifadeleri ile `oturuma al` döndürmesi bunu
  tek istek içinde güvenle yapar. Desen ve sınırları
  [üretim profili](web-production-profili.md) belgesinde, spec/12 §2 K-404
  maddesinde ve testte. Davranış değişmedi.

  **Göç:** Gerekmez. Parola değiştiren rotalarınıza belgedeki birkaç satırı
  ekleyin.

- **Deneysel web yalnız localhost'a yanıt verir; üretim sözleşmesi yazıldı
  (K-400):** `dil çalıştır --deneysel-web` zaten yalnız `127.0.0.1`'de
  dinliyordu, ama gelen isteğin `Host` başlığına bakmıyordu. Bu yüzden
  ziyaret edilen kötü niyetli bir site kendi alan adını 127.0.0.1'e çözdürüp
  (DNS rebinding) yerel prototipinizin sayfalarını okuyabiliyor, public adı
  koruyan bir tünel/proxy de deneysel sunucuyu sessizce internete
  açabiliyordu. Artık deneysel kip yalnız `localhost`, `*.localhost`,
  `127.x.x.x` ve `[::1]` Host'larını kabul eder; başka Host **421** alır ve
  yanıt üretim bayraklarını önerir. systemd soket devriyle başlatılan
  deneysel süreç çıkış 2 ile durur. Spec/12 §5a geliştirme ile üretim
  kipinin ne garanti ettiğini ve neyin hiçbir zaman izinli olmadığını
  normatif olarak yazar.

  **Göç:** Tarayıcıda `http://localhost:<kapı>` ya da
  `http://127.0.0.1:<kapı>` kullanan yerel akış ve Host'u `127.0.0.1:<kapı>`
  yapan yerel ön kapılar (resmî sitenin `yerel-baslat.sh` önizlemesi dahil)
  değişmeden çalışır. Deneysel sunucuyu başka bir adla ya da tünelle
  açıyorsanız üretim yoluna geçin: `dil çalıştır --web-proxy https://<alan>
  --web-worker-port <kapı>` (çok süreç için `--web-isci-sayisi N
  --web-systemd-soketi`). Filo denetimi: üretimdeki hiçbir Zee web süreci
  `--deneysel-web` kullanmıyor.

### Eklenenler

- **Kurumsal alan ve DKIM imza doğrulaması (K-390):** posta sunucusu yazan
  Zee programı artık gelen iletinin DMARC hizalaması için gönderen alanın
  kurumsal alanını hesaplayabilir ve DKIM imzasını doğrulayabilir.
  - Kamu son ek listesi (Public Suffix List) derleyiciye gömülü değildir;
    projeye dosya olarak konur ve tam özetiyle bildirilir:
    `kamu_son_ekleri "veri/public_suffix_list.dat" olsun` ve
    `kamu_son_ekleri_özeti "<sha256>" olsun`. Bu iki alan yalnız `dns`
    bildirimiyle birlikte geçerlidir. Dosyanın özeti tutmazsa süreç hiç
    başlamaz.
  - `kök "posta.ornek.co.uk" alanının kurumsal alanı olsun` →
    `ornek.co.uk`. Geçersiz bir ad ya da kamu son ekinin kendisi boş Metin
    verir.
  - `sonuç b dkim imzasını veri verisi için p anahtarıyla a olarak
    doğrulamayı dene olsun` (`kriptografi` yetkinliği): `rsa-sha256`
    (1024–4096 bit) ve `ed25519-sha256` desteklenir. Başarıda `doğrulandı`,
    `algoritma` ve `anahtar_biti` döner; imza tutmazsa `doğrulandı`
    `yanlış` olur.
  - `rsa-sha1`, kısa ya da uzun anahtar, boş (iptal edilmiş) anahtar ve
    bozuk imza yeni **C034** hatasıyla (`tür`) reddedilir.
  - Kanonikleştirme Zee kodunda yapılır; veride satır sonunu `\n` ile
    yazın, imza girdisinde CRLF olur.
  - `bh gövde gövdesinin dkim gövde özeti olsun`: kanonik gövdenin
    `bh=` biçimindeki özeti (base64 SHA-256). Satır sonu yine `\n` ile
    yazılır, özet CRLF üzerinde alınır.
  - Derleyici yeni bir dış kitaplık almadı; doğrulama zaten kullanılan TLS
    kitaplığının kriptografisiyle yapılır.

  **Göç:** Gerekmez; bu alanları ve kalıpları kullanmayan projeler
  değişmez.
- **Dosyayı bağlantıya base64 satırlarıyla akıtma (K-396):** bağlantı
  bloğunda bir dosya, e-posta eklerinin standart biçimi olan base64
  satırları olarak (76 karakter + satır sonu) belleğe alınmadan
  gönderilebilir:
  `n yol dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun`.
  Kodlanmış çıktının bir parçası da gönderilebilir (IMAP kısmi getirme):
  `n yol dosyasının base64 satırlarının 0 baytından 1024 baytını bağlantıya aktarmayı dene olsun`.
  Sonuç yazılan bayt sayısıdır; tam çıktının boyu `b` baytlık dosya için
  e = 4·⌈b/3⌉ olmak üzere e + 2·⌈e/76⌉'dır, böylece boyu dosyayı açmadan
  önceden hesaplayabilirsiniz. Yol için `dosya-okuma` (ya da `veri:` yolu
  için `veri-okuma`) yetkinliği gerekir. Kaynak dosya en çok 32 MiB
  olabilir (çözerek yazma tavanıyla aynı); daha büyük dosya hiç bayt
  gönderilmeden `boyut_aşımı` ile döner. 16 MB'lık ek artık bir saniyenin
  altında gider; önceki 57 baytlık okuma döngüsü yavaştı ve bellek
  sınırına takılıyordu.

  **Göç:** gerekmez; yeni kalıptır. Elle base64 satırı üreten döngüleri bu
  kalıpla değiştirebilirsiniz.

### Değişenler

- **Dosya özeti ve dosya indirme yanıtı artık 32 MiB'a kadar (K-401):**
  `… dosyasının sha256 özetini almayı dene` ve
  `… dosyasını … adıyla ek olarak göndermeyi dene` sınırı 16 MiB'tan
  **32 MiB'a** çıktı; çözerek yazılan ~18 MB'lık bir e-posta eki artık
  özetlenip web arayüzünden indirilebilir. Sınıra tam ulaşan dosya kabul
  edilir, bir bayt fazlası C013 verir (indirmede yanıt başlığı yazılmadan).
  İndirme 16 KiB parçalarla akar, dosya belleğe alınmaz. Dosya yükleme
  sınırı 16 MiB kalır.

  **Göç:** Gerekmez.

- **Parametre adı sözlük köküne bağlanır (K-398):** `kalıbı al`,
  `belirteci Metin olarak al`, `eşiği al`, `adedi al`, `içeriği al`,
  `ucu al`, `metni al` gibi ekli parametreler artık sözlük kökü adıyla
  bağlanır: gövdede `kalıp`, `belirteç`, `eşik`, `adet`, `içerik`, `uç`,
  `metin` doğrudan yazılabilir; tanılar ve editör de bu adı gösterir. Önceden
  ünsüz yumuşaması ve ünlü düşmesi geri çevrilmiyordu (`kalıb`, `metn`) ve
  sözlük kökü "tanımlı değil" (A001) veriyordu. `zee-tr-1` morfoloji profili
  ve uyumluluk kaydı değişmedi; yalnız parametre adının hangi adaydan
  seçildiği değişti. Tek heceli `adı`, `kodu`, `ağı`, `-lı` sıfatları
  (`gizli`) ve `filmi`, `formu` gibi adlar eskisi gibi bağlanır.

  **Göç:** Gerekmez. Yumuşamış gövdeyi çıplak yazan mevcut kod (`belirtec`,
  `yoğunluğ`, `kalıb … olsun`) aynı parametreye çözülmeye devam eder; yerel
  103 proje ve 1 670 dosyada `dil denetle` çıktısı değişmedi. İki yeni tanı
  durumu yalnız eskiden ayrı bir yerel açan koda dokunur: gövdede sözlük
  köküne (`başlık … olsun`) farklı türde değer **T002** verir (öneri adın
  parametre olduğunu söyler); parametre sözlük köküyle yeniden atandıktan
  sonra eski yazımla (`başlığ`) başvuru **A002** verir. İkisinde de yerel
  değere başka ad verin. Açık sınır: `kaybı`, `kaydı`, `şekli`, `ismi`,
  `vakti` ve `ip_adresini` gibi adlar eski bağlamayı korur (ADR-175).

### Düzeltilenler

- **16 MiB'tan büyük dosya taşınabiliyor (K-401):** eylem dışındaki
  `… dosyasını … yoluna atomik taşımayı dene` dosya içeriğini gereksiz yere
  belleğe okuyup 16 MiB veri okuma sınırına çarpıyordu; çözülmüş büyük ek
  yerine taşınamıyordu. Artık eylem dışında içerik okunmaz ve boyut sınırı
  yoktur; var olan hedefi ezmeme ve proje kökü kuralları aynıdır. Eylem
  içindeki taşıma geri alma için içeriği tuttuğundan 16 MiB sınırı kalır.

### Site

- **zeedili.com 25 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-394 projeler arasında paylaşılan veri kökü (`veri_kökü`, `veri:` öneki, `veri-okuma`/`veri-yazma`; RFC-0045), K-395/K-401 çözerek yazılan ek, dosya özeti ve dosya indirme için 32 MiB sınırı ve K-393 atılan değerlerin C024 bellek zarfına payını iade etmesi haberleri eklendi. Dil davranışı değişmedi.
- **zeedili.com 25 Kasım akşam haberleri:** ana sayfa Gelişmeler bölümüne K-397 giden bağlantı ve istemci STARTTLS (RFC-0044), K-396 dosyanın bağlantıya base64 satırlarıyla akıtılması (RFC-0039), K-398 parametre adının sözlük köküne bağlanması (ADR-175) ve K-400 deneysel web'in yalnız localhost'a yanıt vermesi haberleri eklendi. Dil davranışı değişmedi.

## 24 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik

- **Tek dosya kipinde dış ağ artık varsayılan kapalı (K-387):** `proje.dil`
  olmadan çalıştırılan bir dosya (`dil çalıştır betik.dil`) şimdiye kadar
  HTTPS isteği ve SMTPS e-postasıyla dış ağa çıkabiliyordu; aynı kod proje
  kipinde `ağ` yetkinliği bildirilmeden T054 ile reddediliyordu. İki kip
  artık aynı varsayılanı taşır: tek dosya kipinde ağ kullanan program
  derlemeden önce **T054** ile durur ve öneri yeni bayrağı gösterir. Bilinçli
  açmak için dosyadan önce `--izin ağ` yazın:
  `dil çalıştır --izin ağ betik.dil` (aynı bayrak `dil denetle` ve
  `dil iz kaydet` için de geçerli). Bayrak eski sınırı aynen açar: yalnız
  public `https://`/`smtps://` hedefleri; `yerel-ağ` ve `veritabanı` tek dosya
  kipinde yine kapalıdır. Dosya adından sonra yazılan `--izin ağ` programın
  kendi argümanıdır, yetki açmaz. Proje kipinde bayrak reddedilir (yetki
  `proje.dil` `yetkinlikler`/`ağ_hedefleri` listelerinden gelir), `--güvenli`
  çocuk moduyla birlikte kullanılamaz. Dosya okuma/yazma ve yerel web
  sunucusu tek dosya kipinde değişmeden açıktır. `dil dene` (testler gerçek
  ağa çıkmaz) ve `dil iz oynat` (kayıttan oynatma) eski davranışı korur.

  **Göç:** Ağ kullanan tek dosyalı betiği `dil çalıştır --izin ağ betik.dil`
  ile çağırın ya da kalıcı kullanım için `proje.dil` oluşturup
  `yetkinlikler "ağ" listesi olsun` ve tam origin'li `ağ_hedefleri` ekleyin
  (önerilen yol: hedefler kesin listeyle sınırlanır). Bilinen yerel betik ve
  servislerin tümü zaten proje kipinde çalıştığı için etkilenmedi.

### Eklenenler

- **Başka sunuculara giden bağlantı ve istemci STARTTLS (K-397):** posta
  teslim hizmeti gibi programlar artık önceden bilinmeyen bir sunucuya
  bağlanabilir: `sonuç "mx1.alici.ornek:25" adresine bağlanmayı dene olsun`.
  Başarılı bağlantı, gelen bağlantılardaki satır okuma/yazma, süreli okuma,
  parça yazma ve dosya aktarma kalıplarıyla kullanılır.
  `bağlantıda TLS istemcisi başlatmayı dene "mx1.alici.ornek" ile` STARTTLS
  yapar ve sertifikanın doğrulanıp doğrulanmadığını (`doğrulandı`,
  `doğrulama_hatası`), TLS sürümünü ve DANE için sertifika/SPKI SHA-256
  özetlerini açıkça verir; doğrulama hatası sessizce yutulmaz. Hedefler
  `proje.dil` `ağ_hedefleri` ile sınırlıdır: tam hedef `tcp://mx.ornek:25`
  (kapı zorunlu) ya da yalnız 25 kapısında `tcp://*:25` (yalnız public
  internet adresleri; yerel, özel, CGNAT, link-local, multicast, ayrılmış ve
  IPv4-mapped adresler reddedilir, ad tek kez çözülür ve bağlantı denetlenen
  adrese açılır). MTA-STS ilkesi için `https://mta-sts.*` yalnız
  `/.well-known/mta-sts.txt` yolunu açar. Görev başına bir giden bağlantı,
  süreç başına 16, bağlanma en çok 30 sn. Yeni tanı kodu yok; retler C030
  `tür` değerleridir (`hedef_yasak`, `çözülemedi`, `bağlanamadı`,
  `zaman_aşımı`, `zaten_bağlı`, `sınır`, `geçersiz`).

  **Göç:** Gerekmez; mevcut programlar ve `ağ_hedefleri` değişmeden çalışır.
  Bağlantı kalıpları artık `ağ-dinleyici` yerine `ağ` ile de derlenir.

- **DNS sorgusu: MX, TXT, TLSA ve adres kayıtları (K-390):** Zee programı
  artık aynı makinedeki doğrulayıcı DNS çözücüsüne (ör. unbound) sorgu
  yapabilir:
  `kayıtlar "ornek.test" için MX kayıtlarını sorgulamayı dene olsun`.
  `TXT`, `TLSA` ve `adres` (önce A, sonra AAAA) aynı kalıpla sorulur.
  Başarıda kayıt başına bir satır gelir: her satırda `ad`, `ttl`,
  `doğrulanmış`; MX'te `öncelik` ve `hedef` (önceliğe göre sıralı), TXT'de
  `metin`, adreste `aile` ve `adres`, TLSA'da `kullanım`, `seçici`, `eşleme`,
  `veri`. Alan ya da kayıt yoksa liste boştur. Başarısızlık yalnız geçici
  hatadır (yeni C033, `tür`: `zaman_aşımı`, `sunucu_hatası`, `ret`, `ağ`,
  `boyut_aşımı`, `bütçe`, `geçersiz_ad`, `bozuk_yanıt`) — "kayıt yok"
  sayılmaz; posta akışında yeniden dene yanıtı verin. `proje.dil`'de üç
  satır birlikte gerekir: `yetkinlikler` içinde `"dns"`,
  `dns_çözücü "127.0.0.1:53" olsun` (yalnız aynı makine) ve
  `dns_dnssec "zorunlu" olsun` ya da `"bilgi"`. `zorunlu` kipte süreç
  açılışta çözücünün DNSSEC doğruladığını sınar, doğrulamıyorsa başlamaz;
  `doğrulanmış` yalnız bu kipte `doğru` olabilir. Sorgu en çok 5 saniye
  (ya da `içinde` bloğunun kalanı) sürer; sonuçlar önbelleğe alınmaz.
  Derleyici yeni bir dış kitaplık almadı; DNS yanıtları kendi sınırlı
  ayrıştırıcısıyla okunur ve bağımsız bir uygulamayla karşılaştırılarak
  sınanır.

  **Göç:** Gerekmez; `dns` bildirmeyen projeler değişmez. Bildirimsiz tek
  dosya çalıştırmada ve `--güvenli` kipte DNS sorgusu kapalıdır.
- **Uzun Türkçe iletiler ve “gövde çok büyük” sayfası (K-391):**
  `çok_parçalı_yükleme doğru olsun` yazan projede `enctype="multipart/form-data"`
  formu artık dosya parçası olmadan da gönderilebilir; metin alanları sıradan
  form alanı olarak gelir ve Türkçe harfler yüzde kaçışıyla şişmez
  (25 000 harflik Türkçe ileti ~33 KB'tır; urlencoded formda ~100 KB olup
  64 KiB sınırını aşıyordu). Alan başına 8 KiB tavanı kalktı; bütün metin
  alanlarının toplamı 64 KiB'tır. Yeni `proje.dil` alanı
  `gövde_aşımı_rotası "/ileti/cok-buyuk" olsun`: gövde sınırını aşan
  POST/PUT/PATCH/DELETE isteğinde ham 413 yerine bu GET rotasının sayfası 413
  durumuyla gösterilir; rota `govde_asimi_yolu`, `govde_asimi_siniri`,
  `govde_asimi_bayti` alanlarını görür. Asıl rota çalışmaz (gönderilen metin
  okunmadan reddedildi); kullanıcıya Geri ile forma dönmesini söyleyin.

  **Göç:** Gerekmez; alan yazmayan projelerde 64 KiB sınırı ve 413 metni
  aynıdır. `çok_parçalı_yükleme` açık projelerde dosyasız form ve 8 KiB'tan
  uzun metin alanı artık reddedilmez; metin toplamı aşımı 400 yerine 413'tür.

- **Rota bazında gövde sınırı, yavaş büyük yüklemeler ve büyük SQL
  parametresi (K-391):** `geniş_gövde_rotaları "/posta/gonder", "/taslak/"
  listesi olsun` ile `geniş_gövde_sınırı 262144 olsun` birlikte yazılınca
  yalnız bu yollara gelen POST/PUT/PATCH/DELETE formları (urlencoded ya da
  multipart metin alanları) 64 KiB yerine verilen sınırı (en çok 1 MiB)
  kullanır; `/` ile biten öge önek, diğeri tam yoldur. Multipart yükleme artık
  sabit 10 saniyede kesilmez: süre gelen veriyle büyür (10 sn + her 128 KiB
  için 1 sn, en çok 146 sn); veri göndermeden bekleyen istemci yine 10 sn'de
  408 alır. `veritabanı_parametre_sınırı 1048576 olsun` tek SQL parametresini
  64 KiB yerine en çok 4 MiB yapar (bütün parametrelerin toplamı 6 400 KiB).

  **Göç:** Gerekmez. Alan yazmayan projede sınırlar aynıdır. Süreç çökmesinden
  kalan geçici yükleme dosyaları artık 15 yerine 30 dakika sonra silinir.

- **Projeler arasında paylaşılan veri kökü (K-394):** aynı uygulamanın ayrı
  projeleri (ör. e-postayı alan hizmet ile eki sunan web paneli) artık ortak
  bir veri klasörünü paylaşabilir. `proje.dil` klasörün yolunu değil, yolu
  taşıyan ortam değişkeninin ya da systemd credential'ın adını bildirir:
  `veri_kökü "UYGULAMA_DEPO" olsun`. Program o klasördeki dosyaları `veri:`
  önekiyle adlandırır: `"veri:ekler/k1-1f…" dosyasını okumayı dene`. Okumak
  için `veri-okuma`, yazmak/taşımak/silmek için ayrıca `veri-yazma`
  yetkinliği gerekir; yalnız okuyan web paneli böylece yazamaz. Kök mutlak,
  sembolik bağsız olmalı ve başka kullanıcılarca yazılamamalıdır; paylaşılan
  yazma yalnız son klasörde (ör. `ekler/`) olabilir, sembolik bağ ve çok
  hard-link'li dosya izlenmez. Ayrıntı ve yerleşim örneği RFC-0045'tedir.
  Tutarsız bildirim yeni **P023** tanısıdır. Tek dosya kipinde `veri:` yolu
  reddedilir.

  **Göç:** Mevcut projeler değişmeden çalışır. `veri:` ile başlayan dosya
  adları artık ayrılmıştır ve proje klasöründe aranmaz (bilinen kullanım
  yok). Kalıcı dosya yazımı artık hedef sembolik bağ olduğunda eylem içi
  taşıma/silmede de C013 verir (önceden bağı izliyordu).

- **Dosyayı parça parça okuma, base64/quoted-printable çözerek yazma ve
  metnin SHA-256 özeti (K-389):** büyük bir dosya (ör. bağlantıdan alınmış
  bir e-posta) artık en çok 1 MiB'lık aralıklarla okunabilir:
  `bölüm yol dosyasının 0 baytından 65536 baytını metin olarak okumayı dene olsun`
  katı UTF-8 Metin verir; ikili ya da 8bit içerik için
  `ham yol dosyasının 0 baytından 65536 baytını base64 okumayı dene olsun`
  base64 Metin verir. Bir e-posta ekini bayt bayt dosyaya çıkarmak için
  `tutamak parça base64 çözerek "ekler/ek.pdf" dosyasına yazmayı dene olsun`
  (yeni dosya; var olan dosya ezilmez) ya da büyük eklerde parça parça
  `… base64 çözerek "ekler/ek.pdf" dosyasına eklemeyi dene` kullanılır;
  `quoted_printable` de aynı biçimde çözülür. Sonuç `yol`, `sha256`, `bayt`
  taşıyan bir Sözlüktür; `yol` doğrudan dosya indirme yanıtına
  (`… adıyla ek olarak göndermeyi dene`) verilebilir. Bozuk kodlama yeni
  **C032** ile döner (`tür`: `alfabe`, `dolgu`, `uzunluk`, `kaçış`,
  `satır_sonu`, `utf8`, `boyut_aşımı`; `konum` hatalı baytı gösterir) ve
  dosyaya hiçbir şey yazılmaz. Ek dosyası en çok 16 MiB olabilir (K-395 ile 32 MiB).
  `özet metnin sha256 özeti olsun` bellekteki metnin özetini dosya
  özetiyle aynı biçimde (64 küçük harf onaltılık) verir. Okuma `dosya-okuma`,
  yazma `dosya-yazma` yetkinliği ister; IO izine içerik değil yalnız uzunluk
  ve özet yazılır. UTF-8 bayt sayısı ve metin↔base64 dönüşümleri sonraki
  dilimdir (`uzunluğu` harf saymaya devam eder).

  **Göç:** Gerekmez; mevcut `dosyasını okumayı dene` ve `dosyasına … yaz/ekle`
  değişmez. Önceden bu cümleler S015 veriyordu.

- **Listede sıra ile öğe erişimi (K-386, RFC-0029):** artık listenin N'inci
  öğesini sayaç döngüsü yazmadan okursun:
  `üçüncü harflerin 3. öğesi olsun`, `değer sayıların orta. öğesi olsun`.
  Sayım **1'den başlar** (`1. öğe` `ilki`, `adet. öğe` `sonu` ile aynıdır),
  sıra tek bir ad ya da tam sayıdır ve nokta sayıya/ada bitişik yazılır.
  Gelen değer öğenin kopyasıdır; onu değiştirmek listeyi değiştirmez.
  Listede olmayan sıra programı `C031` ile durdurur ("Listenin 7. öğesi yok:
  liste 5 öğeli."); olmayabilecek öğe için
  `sonuç sayıların sıra. öğesini almayı dene olsun` bir Sonuç verir
  (hata kodu `SIRA_DISI`). Okuma liste uzunluğundan bağımsız hızdadır:
  sıralı listede ikili arama artık gerçekten O(log n). Yeni tanılar `S049`
  (kalıba uymayan sıra; hesaplanan sırayı önce bir ada ver), `T058` (sıra
  tam sayı değil ya da nesne liste değil), `T059` (`0.` ya da negatif sabit
  sıra). `harfler[0]` yazınca öneri artık `harflerin 1. öğesi` der. Sıra ile
  öğe **yazma** bu sürümde yoktur; öğeyi gezme içinde değiştir. Göç: eski
  sayaç döngüleri çalışmaya devam eder; dilersen `listenin sıra. öğesi` ile
  sadeleştir (kanıt özeti ve kelime avı ürünleri böyle sadeleşti, çıktıları
  aynı kaldı).
- **E-posta istemcisi otomatik yapılandırması ve Apple profili (K-385):**
  Rotadan dosya indirme kalıbı (K-378) iki yeni türü kabul eder:
  `application/xml` (Thunderbird'ün `/.well-known/autoconfig/mail/config-v1.1.xml`
  dosyası gibi XML) ve `application/x-apple-aspen-config` (iPhone/iPad'de
  Safari'nin kurulum önerdiği `.mobileconfig` yapılandırma profili):
  `sonuç "yapilandirma/posta.mobileconfig" dosyasını "application/x-apple-aspen-config" türünde "posta.mobileconfig" adıyla ek olarak göndermeyi dene olsun`.
  Yanıt öteki dosya türleri gibi indirme olarak gider, tarayıcıda sayfa
  olarak açılmaz ve önbelleğe alınmaz; sunucu dosyayı okumaz/yorumlamaz.
  `text/xml` yazımı kabul edilmez (`application/xml` kullanın); bu iki tür
  e-posta eki olarak seçilemez. Outlook'un POST ile çalışan autodiscover
  isteği henüz karşılanamaz.

  **Göç:** Gerekmez; mevcut türler ve kalıbı kullanmayan rotalar değişmez.

- **Bağlantıda büyük gövde, literal ve bayt-kesin akış (K-384):** adlı
  dinleyici bağlantısında (K-381) SMTP `DATA` gövdesi ve IMAP literal'i artık
  belleğe alınmadan geçici dosyaya akar:
  `ileti bağlantıdan nokta bloğunu dosyaya almayı dene olsun` ve
  `ek bağlantıdan uzunluk baytı dosyaya almayı dene olsun` başarıda `yol`,
  `sha256` ve `bayt` taşıyan bir Sözlük verir; dosyayı
  `atomik taşımayı dene` ile kalıcı yerine taşırsın. Gövde yalnız birebir
  `<CRLF>.<CRLF>` ile biter; içindeki çıplak LF/CR (SMTP smuggling) gövdeyi
  `satır_sonu` ile reddeder ve kaçak satırlar asla komut olarak okunmaz.
  Yeni `proje.dil` alanı `bağlantı_blok_sınırı` (varsayılan 32 MiB) aşılırsa
  `boyut_aşımı` döner, oturum sürer. Satır sonu eklemeden yazmak için
  `bağlantıya "+ " parçasını yaz`, tam n bayt okumak için
  `bağlantıdan 6 bayt okumayı dene`, dosyayı bağlantıya akıtmak için
  `bağlantıya yol dosyasını aktarmayı dene` (`dosya-okuma` da ister),
  boşta süresinden kısa bekleyen okuma için
  `bağlantıdan satır okumayı 30 saniye içinde dene` (IMAP IDLE yoklaması)
  eklendi. Yeni Hata `tür` değerleri: `boyut_aşımı`, `geçersiz`, `dosya`.
  Okuma zaman aşımı bağlantıyı kapatmaz ve yarım satırı korur; yarıda
  kalan bir gövde ise okuma yönünü kapatır (program `421` yazıp kapatır).
  Geçici dosyalar `.zee/baglanti-bloklari/` altında `0600` izinlidir,
  taşınmazsa bağlantı bitince silinir.

### Site

- **zeedili.com 24 Kasım haberi:** ana sayfa Gelişmeler'deki "Zee ile web dışı ağ hizmetleri" haberi K-384 ile genişletildi: büyük gövdenin ve IMAP literal'inin dosyaya akıtılması, bayt-kesin okuma, satır sonusuz yazma ve IMAP IDLE için kısa zaman aşımlı okuma. Dil davranışı değişmedi.
- **zeedili.com 24–25 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-390 DNS sorgusu (MX, TXT, TLSA, adres; RFC-0044), K-391 uzun iletiler ve rota bazında gövde sınırı, K-389 dosyayı parça parça okuma, base64/quoted-printable çözerek yazma ve metnin SHA-256 özeti (RFC-0043), K-386 listede sıra ile öğe erişimi (RFC-0029), K-387 tek dosya kipinde `--izin ağ` ile açılan dış ağ ve K-380/K-392/K-388 derleyici ve bağlantı bütçesi düzeltmeleri haberleri eklendi. Dil davranışı değişmedi.

### Değişenler

- **Çözerek eklenen ek dosyası artık 32 MiB'a kadar (K-395):**
  `… base64|quoted_printable çözerek … dosyasına yazmayı|eklemeyi dene`
  hedef dosyasının toplam sınırı 16 MiB'tan **32 MiB'a** çıktı; 25 MB'lık bir
  e-postanın ~18 MB'lık eki artık parça parça eklenerek tek dosyaya
  çıkarılabilir. Sınıra tam ulaşan ekleme kabul edilir, bir bayt fazlası
  yine C013 verir ve dosyaya hiçbir şey yazılmaz. 16 MiB'tan büyük bir
  dosyaya ekleme önceden okuma sınırına çarpıyordu; bu da düzeldi. Dosya
  yükleme, dosya indirme yanıtı ve dosya özeti sınırları 16 MiB kalır.

  **Göç:** Gerekmez. 16 MiB'ı aşan eki kendisi bölen ya da uyarı veren kod
  bu sınırı 32 MiB'a çekebilir.

- **Tanılar ad seçimini söylüyor (K-384):** adı `yaz` ya da `gönder` ile
  biten bir işlem (`işlem yanıtı yaz`) cümle olarak çağrılınca satır
  yerleşik cümle olarak okunur; A001/S037 iletisi artık çakışan işlemi adıyla
  anar ve başka ad önerir. İşlemde `bağlantının "uzak_adres" değeri` A001
  verirse öneri, örtük `bağlantı` Sözlüğünün yalnız bağlantı bloğunda
  göründüğünü ve alanın parametre olarak geçirilmesini söyler. Tanı kodları
  ve kabul/ret davranışı değişmedi.

### Düzeltilenler

- **Atılan değerler artık 64 MiB bellek zarfını doldurmuyor (K-393):**
  C024 (“heap sınırını aşıyor”) canlı bellek yerine o ana kadar yapılan
  bütün tahsisleri sayıyordu. Bir listeyi bir işleme binlerce kez vermek,
  aynı değişkenin üzerine döngüde yazmak ya da 1.000 öğelik kabarcık
  sıralama, programın gerçekte ~15 MB kullandığı anda “yaklaşık 67 MB” diyerek
  duruyordu. Artık değer düşünce payı geri verilir: üzerine yazılan değişken,
  sözlük değeri ya da yapı alanı, blok sonunda düşen ad, işlem bitince
  parametre ve yerel adlar, `her … için` kopyası ve `sil` ile çıkan öğe.
  Sınır aynıdır: **canlı** tuttuğunuz değerler (büyüyen liste, sözlük, dönen
  değeri saklamak) 64 MiB'ı aşınca C024 yine çalışmayı ya da yalnız o web
  isteğini (503) durdurur. Göç: gerekmez; eskiden C024'e takılan programlar
  değişmeden çalışır.

- **Uzun bağlantı oturumları artık bellek sınırına yürümüyor (K-388):** adlı
  dinleyici bağlantısında (K-381) çalışma bütçesi yalnız başarılı okumada
  yenileniyordu; IMAP IDLE yoklamasının zaman aşımı ya da çok uzun satıra
  verilen ret aynı bütçeyi taşıdığı için uzun oturum, canlı değer küçükken
  "Çalışma değeri yaklaşık … bayt" (C024) ile kapanabiliyordu. Artık girdi
  tüketen ya da süresini dolduran her okuma (başarı, `zaman_aşımı`,
  `satır_uzun`, `satır_sonu`, `kodlama`) yeni bir komut gibi taze bütçe
  açar. Tek komut içindeki 64 MiB sınırı aynen geçerlidir: büyük gövdeyi
  bellekte işlemek yerine dosyaya al (K-384). Kapalı bağlantıda dönen
  `kapandı` bütçeyi yenilemez; bu sonucu yok sayan döngü eskisi gibi
  durdurulur. Web istekleri değişmedi. Göç gerekmez.
- **Döngüde çağrılan işlemin aynı adlı listesi artık T053 vermiyor (K-380):**
  `her harf için` gövdesinden çağrılan bir işlem kendi içinde `harfler` adlı
  bir liste kurup değiştirdiğinde (doğrudan, başka bir işlem üzerinden ya da
  o listeyi gezerek) derleyici dış döngü için yanlışlıkla
  `"harfler" gezilirken koleksiyonun kendisi değiştirilemez` diyordu. Çağrılan
  işlem çağıranın listesini göremez; artık kural yalnız gezilen listenin
  kendisine uygulanır. Gezilen listeyi işlem sonucuyla yeniden bağlamak ya da
  ona eklemek yine T053'tür.
- **Seçenek daraltması işlem sınırını aşmıyor (K-380):** `bulunan varsa`
  dalında çağrılan bir işlem kendi `bulunan` yerelini kontrol etmeden
  açınca derleme geçiyor, çalışma zamanında C008 ile duruyordu; artık
  derlemede T036 verilir. Ters yönde, işlemin kendi `varsa` dalı çağıranın
  daraltmasını artık silmez. Göç: T036 alan program değeri işlem içinde
  `varsa` ile açmalıdır (öncesinde bu yol çalışınca C008 ile düşerdi).
- **Hiç çağrılmayan türsüz işlem iç hata vermiyor (K-392):** parametre türü
  yazılmamış (`sayıyı al`) ve programda hiç çağrılmayan bir işlem, kaynaktan
  derlenen geliştirme (debug) ikilisinde `çalıştır`/`dene` sırasında C000
  iç hatasıyla duruyordu; kurulu sürüm ikilisi ve `denetle` etkilenmiyordu.
  Artık program normal çalışır. Böyle bir işlemin türü çağrılardan çıkarıldığı
  için gövdesi ilk çağrıya dek denetlenmez; çağrısız da denetlensin istenen
  işlem parametreleri `sayıyı TamSayı olarak al` biçiminde yazar. Göç: gerekmez.

## 23 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Düzeltilenler

- **Eksik klasör artık "güvenle çözülemedi" diye bildirilmiyor (K-382):**
  Proje kipinde (`proje.dil` ile) hedef klasörü olmayan bir yola yazma ya da
  taşıma ve olmayan bir dosyayı okuma, `dosya yolu güvenle çözülemedi: No
  such file` iletisiyle bir güvenlik reddi gibi görünüyordu. Artık ileti
  neyin eksik olduğunu söyler: `"depo/ekler/x" için hedef klasör "depo/ekler"
  yok; göreli yollar giriş dosyasının klasöründen çözülür, klasörü önce
  oluşturun` ya da `"yok.txt" bulunamadı; …`. Tanı kodu (C013) ve
  `… dene` kalıplarının başarı/başarısızlık davranışı değişmedi.

  **Hatırlatma (davranış değişmedi):** Göreli dosya yolları ve
  `.zee/yuklemeler` geçici dizini proje kökünden değil **giriş dosyasının
  klasöründen** çözülür (`giriş "kaynak/ana.dil"` → `kaynak/`). Proje
  kökündeki bir klasörü kullanmak isteyen uygulama onu giriş klasörü içinde
  tutar ya da giriş klasörüne proje kökündeki klasörü gösteren bir sembolik
  bağ koyar. Göç gerekmez.

### Güvenlik

- **Yansıyan betik artık CSP iznini alamıyor (K-379):** Web sunucusu HTML
  yanıtındaki satır içi `<script>` bloklarının hepsini otomatik olarak CSP
  `script-src` iznine ekliyordu. Uygulamada kaçışlanmamış tek bir kullanıcı
  girdisi (ör. `?q=<script>…</script>`) sayfaya yansırsa saldırganın betiği
  de izin alıyor ve tarayıcıda çalışıyordu. Artık yalnız programın kaynak
  dosyalarında **tek bir dize değişmezinin** içinde tam duran betikler izin
  alır (`test` bloklarındaki değişmezler sayılmaz); istekten, dosyadan, veritabanından gelen ya da parçalar birleştirilerek
  kurulan betik çalışmaz ve sunucu bunu bir kez uyarı olarak yazar.
  `<script src="…">` ve JSON-LD veri blokları etkilenmez.

  **Göç:** Satır içi betiğinizi tek bir dize değişmezinde tutun; içine
  çalışma zamanı değeri (CSRF belirteci, kimlik) birleştirmeyin, değeri
  `html güvenlisi` ile bir `data-*` özniteliğine yazıp betikten okuyun.
  Parça parça kurulan ya da dosyadan okunan betiği statik dosyaya taşıyın
  (`<script src="/assets/…" defer>`). Sunucu günlüğünde
  `UYARI K-379` satırı görüyorsanız bir betik engellenmiştir.

### Eklenenler

- **Zee ile TCP sunucusu: adlı dinleyiciden bağlantı (K-381):** systemd'den
  adla devralınan dinleyicilerde (K-376) artık Zee kodu bağlantı kabul eder:
  `"smtp_v4" dinleyicisinde bağlantı geldiğinde` bloğu her bağlantı için
  ayrı çalışır, `komut bağlantıdan satır okumayı dene olsun` ile satır okur,
  `bağlantıya "250 tamam" satırını yaz` ile yanıt verir, `bağlantıyı kapat`
  ile bitirir. Bağlantılar aynı anda ilerler; yavaş ya da susan bir istemci
  diğerlerini bekletmez. Satır yalnız CRLF ile biter: çıplak CR/LF (SMTP
  smuggling), sınırı aşan satır ve geçersiz karakter kırpılıp kabul
  edilmez, Hata verisinde `tür` ile ayrılır (`satır_sonu`, `satır_uzun`,
  `kodlama`, `zaman_aşımı`, `kapandı`, `kapanıyor`, `yazılamadı`; yeni tanı
  C030). Okuma süresi mutlaktır (damla damla bayt süreyi uzatmaz), giden
  tampon bağlantı başına 64 KiB'tır. `proje.dil` ile eşzamanlı ve uzak adres
  başına bağlantı sınırı, satır sınırı, boşta süresi, ömür ve sınır
  dolunca yazılacak ret satırı ayarlanır (yeni tanı P020). SIGTERM'de
  okumalar `kapanıyor` döner ve program `421` yazabilir. `ağ-dinleyici`
  yetkinliği gerekir; yalnız Unix/systemd.

  **TLS (465/993 ve STARTTLS):** `proje.dil` içinde
  `tls_sertifika_değişkeni` ve `tls_anahtar_değişkeni` (PEM zincir ve
  anahtarı taşıyan systemd credential ya da ortam değişkeninin adı; yeni
  tanı P021) yazılırsa `tls_dinleyicileri` listesindeki dinleyiciler
  bağlantıyı TLS ile karşılar, diğerlerinde
  `sonuç bağlantıda TLS başlatmayı dene olsun` STARTTLS yapar (başarıda
  anlaşılan sürüm/takım metni). STARTTLS komutuyla aynı pakette gelen
  şifresiz veri varsa yükseltme yapılmaz ve bağlantı kapanır (komut
  enjeksiyonu koruması). Yalnız TLS 1.2/1.3 ve ileri gizlilikli AEAD şifre
  takımları; anahtar hiçbir iletide görünmez, okunamazsa program
  başlamaz (çıkış 2).

  **Göç:** Gerekmez; bağlantı bloğu olmayan programlar ve web sunucusu
  değişmez. Bağlantı bloğu web sunucusuyla aynı programda çalışmaz; iki
  ayrı hizmet kullanın. Kurulum ve birim şablonu:
  `docs/adli-dinleyici-devri.md`.

- **Rotadan dosya indirme (K-378):** Bir rota proje içindeki bir dosyayı
  tarayıcıya indirme olarak gönderebilir:
  `sonuç yol dosyasını "application/pdf" türünde "fatura.pdf" adıyla ek olarak göndermeyi dene olsun`.
  Tür kapalı bir listeden seçilir (PDF, PNG, JPEG, WebP, düz metin, CSV,
  takvim, ZIP, Word/Excel/PowerPoint, ikili); HTML, SVG ve betik türleri
  yoktur. Dosya adını çalışma zamanı güvenle kodlar (Türkçe adlar korunur);
  satır sonu, tırnak ya da yön karakteri taşıyan ad reddedilir. Yanıt
  tarayıcıda sayfa olarak açılamaz (yalnız indirme), önbelleğe alınmaz, en
  çok 16 MiB'dır ve belleğe alınmadan akıtılır. Bulunamayan dosya, izinsiz
  yol ya da geçersiz tür/ad `C013` başarısız sonucudur; rota kendi hata
  sayfasını verebilir. `dosya-okuma` yetkinliği gerekir.

  **Göç:** Gerekmez; kalıbı kullanmayan rotaların yanıtı değişmez.

- **E-postada Office, ZIP ve metin ekleri (K-378):** `proje.dil` içinde
  `e_posta_ek_türleri "pdf", "docx", "xlsx", "csv" listesi olsun` yazan
  proje, ekli iletide bu türleri gönderebilir. Seçilebilen türler: pdf, png,
  jpeg, webp, txt, csv, ics, docx, xlsx, pptx, zip. Liste kümenin tamamıdır
  (yazılmayan tür kapalıdır). Makro taşıyan Office dosyaları, eski Office
  biçimleri, yürütülebilir ve betik dosyaları hiçbir koşulda açılamaz
  (yeni tanı P019). Word/Excel/PowerPoint/ZIP eklerinin gerçekten ZIP
  biçiminde, metin eklerinin geçerli UTF-8 olduğu denetlenir; bu bir virüs
  taraması değildir. Ayrıca ek reddedildiğinde hata artık
  `MIME e-posta gönderilemedi: ek reddedildi (<neden>)` biçiminde nedeni
  gösterir ve SMTP'ye hiç bağlanılmadığını söyler; sunucu/parola hataları
  eskisi gibi gizlidir.

  **Göç:** Gerekmez; bildirimsiz projeler yine yalnız PDF/PNG/JPEG/WebP
  gönderir. Yalnız reddedilen ekin hata metni değişti (kod yine C029).

- **JavaScript'siz form ile dosya yükleme (K-378):** `proje.dil` içinde
  `çok_parçalı_yükleme doğru olsun` yazan proje (`web-oturumu` gerekir),
  sıradan HTML formuyla (`enctype="multipart/form-data"`) tek dosya kabul
  eder. Formdaki gizli `_csrf` alanı dosya alanından **önce** yer almalıdır;
  belirteç doğrulanmadan dosyanın tek baytı bile diske yazılmaz. Dosya,
  bugünkü ikili yüklemeyle aynı geçici dosyaya akar; rota
  `yukleme_gecici_yolu`, `yukleme_sha256`, `yukleme_bayti` alanlarına ek
  olarak `yukleme_dosya_adi` ve `yukleme_bildirilen_tur` (tarayıcının
  beyanı; güvenilmez) ile diğer form alanlarını görür. En çok 8 alan, tek
  dosya, 16 MiB; bozuk ya da sınırı aşan gövde 400/413 alır.

  **Göç:** Gerekmez. Bildirimi olmayan projelerde multipart istekler eskisi
  gibi davranır; `application/octet-stream` + `X-Zee-CSRF` yüklemesi aynen
  çalışır.

- **systemd'den adla devralınan dinleyiciler ve hazır bildirimi (K-376):**
  Bir proje, systemd'nin kendisi adına açtığı soketleri `proje.dil` içinde
  adla bildirebilir:
  `dinleyiciler "smtp_v4 0.0.0.0:25", "smtp_v6 [::]:25" listesi olsun`.
  `dil çalıştır` program çalışmadan önce systemd'nin verdiği soketleri
  sıraya değil **ada** göre eşler (systemd soketleri bildirim sırasıyla
  vermiyor), her soketin adres ve kapısını, IPv6'da yalnız IPv6 dinlediğini
  denetler. Eksik ya da fazla ad, yanlış adres veya başka sürece ait devir
  programı başlatmaz (çıkış 2) ve `.socket` dosyası için öneri yazar.
  Süreç kapı 25 gibi ayrıcalıklı kapılar için yetki istemez. Bu sürümde
  Zee kodu bu soketlerden bağlantı alamaz; süreç onları açık tutar
  (bağlantı yüzeyi sonraki adımdır). Ayrıca systemd `Type=notify`
  hizmetlerinde web sunucusu açılınca `READY=1`, durdurulurken `STOPPING=1`
  gönderilir; çok işçi grubunda bildirimi yalnız yönetici yapar. Birim
  şablonları: `docs/adli-dinleyici-devri.md`. Yeni tanı: P018 (bozuk
  `dinleyiciler` bildirimi).

  **Göç:** Gerekmez. `dinleyiciler` alanı olmayan projeler ve `Type=simple`
  birimler (`NOTIFY_SOCKET` yok) eskisi gibi çalışır.

### Site

- **zeedili.com 23 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-378 rotadan dosya indirme, JavaScript'siz yükleme ve e-posta ek türleri, K-379 satır içi betik CSP izninin sıkılaşması, K-376 systemd soketlerinin adla devralınması, K-365/K-368/K-370/K-374 sınır aşımında 413/429/503 yanıtları, K-371/K-372/K-375 yavaş istemci, SMTP ve PostgreSQL süre sınırı, RFC-0040/RFC-0041 takvim/kişi eşitleme ve dosya eki taslakları ve K-366 Windows'ta taşınabilir paketler haberleri eklendi; 24 Kasım'da K-381 web dışı ağ hizmetleri (adlı dinleyiciden bağlantı, sunucu TLS'i ve STARTTLS) ve K-382 daha açık dosya yolu iletisi haberi eklendi. Dil davranışı değişmedi.

### Düzeltilenler

- **Sıkı sandbox'ta web sunucusu ilk istekte düşmüyor (K-376):** systemd
  `SystemCallFilter=~@privileged` ile çalışan ayrıcalıksız bir hizmette web
  sunucusu, kalıcı durum dosyasını güncellerken dosya sahibini gereksiz yere
  yeniden atadığı için ilk istekte sistem tarafından sonlandırılıyordu.
  Sahip zaten aynıysa bu çağrı artık yapılmıyor; dosya sahipliği ve izinleri
  aynı kalır.

  **Göç:** Gerekmez.

- **PostgreSQL sorguları süre sınırına uyar (K-375):** `… okumayı dene` ve
  `… değiştirmeyi dene` artık çevreleyen `… içinde` bloğunun ya da web
  isteğinin 30 saniyelik kalan süresini veritabanı sunucusuna bildirir.
  Önceden yavaş ya da kilit bekleyen bir sorgu `1 saniye içinde` bloğunu
  sorgu bitene kadar (ölçümde 4 sn) bekletiyor, web isteğinin 504 yanıtını
  33. saniyeye geciktirip işçiyi o süre meşgul ediyordu; şimdi sorgu süre
  dolunca sunucuda kesilir, `yetişmezse` kolu 1 sn'de çalışır, web 504 yanıtı
  30. saniyede gider. Kesilen sorgu `C025` hatası olarak dönmez, süre aşımı
  olarak işlenir; eylem içindeyse eylem geri alınır ve satır yazılmaz. Kesilen
  okuma otomatik tekrar edilmez, bağlantı havuza temiz döner. Süre bloğu
  olmayan CLI sorgusunda davranış ve sorgu sayısı aynıdır.

  **İşletmeci notu:** Uzun sorgular artık son tarihte kesilir. Web rotasında
  30 saniyeden uzun süren raporlama/toplu sorgu varsa 504 ile biter; bu işi
  süre bloğu olmayan bir CLI görevine ya da iş kuyruğuna taşıyın. Sunucu
  günlüğünde kesilen sorgu PostgreSQL'in `canceling statement due to
  statement timeout` (ya da `lock timeout`) satırıyla görünür. COMMIT bu
  süreyle kesilmez; rolde tanımlı `statement_timeout`/`lock_timeout` son
  tarihli sorgularda kalan süreyle geçersiz kılınır, diğerlerinde aynen geçerlidir.

- **Büyük istek reddi artık istemciye ulaşıyor (K-374):** 64 KiB sınırını
  aşan bir form/gövde (ör. büyük multipart içe aktarma) ya da sınırı aşan
  başlıklar gönderildiğinde sunucu 413/431 yanıtını yazıyor ama bağlantıyı
  okunmamış veriyle kapattığından istemci yanıt yerine "bağlantı sıfırlandı"
  görüyordu (curl `000`). Sunucu artık red yanıtından sonra yazma yönünü
  kapatıp istemcinin gönderdiklerini en çok 2 sn ve 16 MiB boyunca okuyup
  atıyor; istemci 413/431 yanıtını ve hata metnini görür. Kabul edilen
  istekler etkilenmez.

  **Göç:** Gerekmez.

- **Düz e-posta gönderimi süre sınırına uyar (K-371):** `ileti göndermeyi
  dene` artık ekli iletide olduğu gibi çevreleyen `… içinde` bloğunun ya da
  web isteğinin kalan süresini kullanır. Önceden yanıt vermeyen bir SMTP
  sunucusu `1 saniye içinde` bloğunu 20 saniye bekletebiliyor, web isteğinin
  504 yanıtını da geciktirebiliyordu; şimdi süre dolunca `yetişmezse` kolu
  zamanında çalışır, web'de 504 zamanında gönderilir. Süre bloğu olmayan
  gönderimde 20 saniyelik üst sınır aynıdır; hata metni ve "otomatik tekrar
  yok" kuralı değişmez. Ayrıca dış hataların (SMTP, HTTP, PostgreSQL) Zee
  kodunda nasıl yakalandığı denetlendi; PostgreSQL sorgularının süre sınırına
  bağlanması RFC-0042 ile ayrıca kapatıldı (K-375, yukarıda).
- **Yavaş okuyan istemci sunucu işçisini uzun süre tutamaz (K-372):**
  Yanıtını hiç okumayan ya da çok yavaş okuyan bir bağlantı, büyük bir yanıtın
  yazımı sırasında sunucu işçisini artık süresiz meşgul edemez. Yanıt yazımı
  başladığı andan itibaren en çok `10 sn + yanıt boyutu / 128 KiB/s` sürer
  (2 MiB yanıt 26 sn) ve 10 sn boyunca hiç ilerlemeyen yazım kesilir; süre
  dolunca bağlantı kapanır, işçi sonraki isteğe geçer. Yerel ölçümde tek
  işçili sunucuda üç okumayan istemcinin yol açtığı 75 sn'lik bekleme 30 sn'ye
  indi. Normal hızdaki istemciler ve küçük sayfalar etkilenmez.

  **İşletmeci notu:** Kesilen yanıt günlükte `zee-web istemci yanıt sırasında
  koptu: … hata="yanıt yazım bütçesi doldu"` satırıyla, metrikte yanıt
  teslim edilemedi sayacıyla görünür. 16 MiB'a yaklaşan yanıtları 1 Mbit/s
  altındaki istemcilere veren site, reverse proxy yanıt tamponlamasını açık
  tutmalıdır (nginx varsayılanı açıktır). Tek işçili sitede art arda yavaş
  bağlantılar yine sırayla bekletebilir; çok işçi ve proxy zaman aşımları
  önerilir.

  **Göç:** Gerekmez.

- **Dolu oturum deposu 500 yerine 503 döner (K-370):** Sunucunun oturum
  deposu 4096 girişli oturumla dolduğunda, oturumu olmayan bir ziyaretçinin
  form sayfası (`csrf belirteci`) artık "sunucu hatası" 500 vermez; depo
  kilidi ya da dosya hatası gibi durumlarla birlikte geçici kaynak durumu
  olarak `503 web güvenlik durumu güvenle kaydedilemedi` yanıtı gönderilir.
  Aynı durum isteğin sonunda zaten 503'tü; şimdi rota içinde de aynıdır.
  Sunucu sonraki isteği yanıtlamaya devam eder, ayrıntı yalnız işletmeci
  günlüğündedir. Komut satırında çalışan programda davranış değişmez.

  **Göç:** Gerekmez.

## 21 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Site

- **zeedili.com 21 Kasım haberleri:** ana sayfa Gelişmeler bölümüne K-353/K-360 kesintisiz yeniden başlatma, K-347 eşzamanlı komut güvenliği, RFC-0039 ağ sunucusu taslağı ve K-363 adlarda Unicode güvenliği haberleri eklendi. Dil davranışı değişmedi.
- **zeedili.com kesintisiz yeniden başlatmaya geçer (K-343):** Sitenin
  dağıtım birimleri tek süreçli worker yerine 4 işçili grup ve
  `zeedili.socket` systemd soketiyle gelir; dağıtım ve `systemctl restart`
  sırasında istekler kuyrukta bekler, 502 görülmez. `sunucu-kur.sh` artık
  canlı trafikte `.zee/` durum dosyalarıyla yarışmaz ve bayraksız bir
  ExecStart drop-in'ini hiçbir şeyi durdurmadan reddeder. Canlı geçiş ayrıca
  uygulanır.

  **Göç:** Yalnız sunucu: ilk geçişte hizmet bir kez durdurulup soket açılır
  (kısa kesinti); ayrıntı `dogfood/zeedili-com/README.md`.

### Bilinen sınırlar

- **Şapkalı ünlülü adlarda ek üretimi (K-367):** `zee-tr-1` profili `â`, `î`,
  `û` harflerini ünlü saymaz; editörde yeniden adlandırma `kâr` için `kâri`,
  `rüzgâr` için `rüzgârü` gibi uyumsuz ek üretebilir. Doğru yazılan `kârı`,
  `rüzgârı` sorunsuz çözülür; mevcut programların davranışı değişmez. Düzeltme
  ileride yeni `zee-tr-2` profiliyle gelecek.

### Düzeltilenler

- **TOTP doğrulaması giriş sınırında 429 döner (K-368):** Web isteğinde
  `kod gizli anahtarıyla doğrulanıyorsa` 300 saniyede 5 denemelik TOTP
  sınırını aştığında artık doğru kodu da yanlış sayıp uygulamanın "hatalı"
  yanıtını göndermez; kod denetlenmeden parola doğrulamasıyla aynı
  `429 çok fazla giriş denemesi` yanıtı gönderilir (oran deposuna
  erişilemezse 503). Komut satırında çalışan programda sınır yoktur.

  **Göç:** Gerekmez. Rota aşımda koşulu yine `yanlış` görür; hesap kilidi
  sayacı tutan uygulamada bu sayaç aşım sırasında da artabilir (spec/12 §5
  açık madde).
- **Paketler Windows'ta kurulamayan dosya adı taşıyamaz (K-366, GB-147):**
  `.zep` paketindeki dosya ya da klasör adı Windows'un ayrılmış aygıt adı
  olamaz (`CON`, `PRN`, `AUX`, `NUL`, `COM1`…`COM9`, `LPT1`…`LPT9` ve
  benzerleri; büyük/küçük harf fark etmez, `con.dil`, `nul.txt.dil`,
  `prn/` dahil) ve nokta ya da boşlukla bitemez (`kaynak./`, `kaynak /`).
  Önceden böyle bir paket Linux/macOS'ta üretilip kuruluyor, Windows'ta
  kurulamıyordu; artık `dil paketle` ve kurulum her platformda aynı tanıyla
  reddeder. `dil paketle` ayrıca projenin `proje` adını bağımlılık olarak
  kullanılabilecek ad kuralıyla denetler: `Uygulama` ya da `kötü ad` gibi ad
  artık paket üretmez (P012 içinde P007).

  **Göç:** Paketlenen projede `con.dil`, `aux/` gibi dosya/klasörleri yeniden
  adlandır (`konsol.dil`, `yardimci/`), sondaki nokta ya da boşluğu kaldır.
  Proje adını küçük harfli tek Türkçe/Latin tanımlayıcı yap
  (`proje "uygulama" olsun`).

- **Parola özeti üretimi giriş sınırında 429 döner (K-365):** Web isteğinde
  `parolanın argon2 özeti` parola doğrulamasıyla aynı giriş sınırını (5
  deneme / 300 saniye) kullanır. Sınır aşıldığında istek artık 500 sunucu
  hatası değil, doğrulamayla aynı `429 çok fazla giriş denemesi` yanıtıyla
  biter; oran deposuna erişilemezse 503 döner. İsteğin oturum/çerez
  değişiklikleri geri alınır, sunucu sonraki isteği almaya devam eder. Komut
  satırında çalışan programda sınır yoktur; `kriptografi` yetkinliği
  kapalıysa C028 değişmedi.

  **Göç:** Gerekmez. Özet üretimi ile girişi ayrı sayan bir sınır henüz
  yoktur; yoğun parola değiştirme akışlarında 429 yanıtını kullanıcıya
  "biraz sonra yeniden dene" olarak göster.

- **Paket ve birim adlarında Unicode kimliği sıkılaştı (K-363, GB-146):**
  Paket adı yalnız küçük Türkçe/Latin tanımlayıcı olabilir; Kiril/Yunan
  benzeri harf (`раket`), CJK, bağ harfi ve birleştirici im yerel
  bağımlılıkta P007, `dil ekle`de P017'dir. `.zep` paketi yalnız büyük/küçük
  harfi farklı iki dosya ya da klasör (`A.dil`/`a.dil`) ve Arap harf işareti
  (U+061C) taşıyamaz; böyle paket her platformda kurulumdan önce reddedilir.
  `çay birimini kullan` artık yalnız `çay.dil` dosyasını bağlar: macOS ve
  Windows'ta `Çay.dil` sessizce yüklenmez, her platformda aynı A010 tanısı
  verilir. Editörde yeniden adlandırma derlenmeyecek bir ad (başka alfabe,
  rakamla başlayan) önermez. `--yanked-kabul`/`--kritik-kabul` gerekçesi ve
  registry duyuru kimliği görünmez yön/sıfır genişlikli karakter taşıyamaz.
  Paket kurulumu ve registry cache yayınının eşzamanlılık ve süre sınırları
  ayrıca test kanıtı aldı (davranış değişmedi).

  **Göç:** Birim dosyasının adı `kullan` satırındaki adla büyük/küçük harfiyle
  aynı olmalı (`Çay.dil` → `çay.dil`). Başka alfabeli paket adını Türkçe/Latin
  harfle yeniden adlandır.

- **P33 güvenlik kanıtı genişledi (K-362, GB-109):** Native HTTP istek
  ayrıştırıcısı bağımsız bir ayrıştırıcıyla (`httparse`, yalnız testte)
  karşılaştırılır: zee onun reddettiği hiçbir isteği kabul etmez, kabul
  edip zee'nin reddettikleri belgelenmiş katı kurallardır (yalın LF,
  Transfer-Encoding, çoklu Content-Length, origin-form dışı hedef…). Kalıcı
  web oturum deposunun her yazım adımında çökme görüntüsü alınır; depo
  hep tam eski ya da tam yenidir, yeniden başlatma kurtarır ve başarı
  yanıtı/oturum çerezi kalıcı commit'ten önce gitmez. Davranış değişmedi.

  **Göç:** Gerekmez.

- **Eşzamanlı registry çözümü birbirini düşürmez (K-361, ADR-075 eki):**
  Aynı projede aynı anda iki çevrimiçi registry çözümü (ör. iki `dil`
  komutu) çalışınca ikincisi, aynı metadata'yı getirse bile `P016 Kalıcı
  registry durumu atomik güncellenemedi` ile düşüyordu. Artık kalıcı durum
  kilit altında uzlaştırılır: aynı ya da daha yeni zincir kabul edilir, daha
  yeni durum hiçbir zaman eskisiyle ezilmez ve geride kalan komutun sonucu
  yeni durumla yeniden doğrulanır. Aynı sürümde farklı içerik görülürse
  komut `P013 … çelişkili … metadata` ile durur, kalıcı durum korunur.

  **Göç:** Gerekmez.

- **Çok işçi grubu yeniden başlatmada kabul ettiği isteği düşürmez (K-360,
  ADR-161 eki):** `--web-isci-sayisi` işçisi SIGTERM aldığı anda bir
  bağlantıyı yeni kabul etmişse o bağlantıyı yanıt vermeden kapatıyordu;
  ortak dinleyici açık kaldığından bu istek kayboluyordu (çok dar pencere,
  ölçümde görülmedi). Artık kabul edilen istek yanıtlanır, işçi ardından
  yeni bağlantı almadan çıkar. Tek süreçli sunucunun kapanışı değişmedi.

  **Göç:** Gerekmez.

- **Çok işçi grubu yoğun yükte ve yeniden başlatmada 503 vermez (K-353,
  ADR-034 revizyonu):** `--web-proxy` profilinde işçiler oturum ve oran
  sınırı durumunu `.zee/web-durumu-v1.json` dosyasında paylaşır. Yoğun
  eşzamanlı istekte yavaş kalan bir işçi (ör. `systemctl restart` sonrası
  yeni açılan) bu dosyayı güncellemeyi art arda kaybedebiliyor ve isteği
  `503 … deposuna erişilemedi: kalıcı web deposu yoğun eşzamanlılıkta 128 kez
  değişti` ile reddediyordu; K-343'ün kesintisiz yeniden başlatma ölçümünde
  1117 istekte bir kez görüldü. Artık güncelleme dosya kilidi altında tek
  adımda yapılır; istek yalnız kilit 5 saniyede alınamazsa 503 olur.

  **Göç:** Gerekmez; depo biçimi ve komutlar aynıdır.

- **Eylem içindeki taşımanın geri alınması ve eşzamanlı `dil ekle`/`dil
  çıkar` veri kaybetmez (K-347, ADR-075 eki):** Bir eylem dosyaya ekleyip
  onu `atomik taşı` ile taşıdıktan sonra başarısız olunca, arada aynı dosyaya
  yazan başka bir sürecin (ör. başka işçinin) satırı geri almada
  silinebiliyordu. Artık taşınan içerik kaynak ve hedef klasör kilitleri
  altında yakalanır; araya yazar girmişse geri alma hiçbir dosyayı
  değiştirmeden C021 verir. Aynı projede eşzamanlı çalışan iki `dil ekle`
  ya da `dil çıkar` komutundan biri diğerinin eklediği bağımlılığı sessizce
  siliyordu; artık kaybeden komut hiçbir dosyaya dokunmadan "başka bir süreç
  tarafından değiştirildi … Komutu yeniden çalıştır." iletisiyle exit 2 verir.

  **Göç:** Gerekmez. Betiklerde eşzamanlı `dil ekle` çalıştırıyorsanız bu
  iletide komutu yeniden deneyin.

## 19 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Çok işçi grubu systemd soketiyle kesintisiz yeniden başlar (K-343,
  ADR-161 eki):** `--web-isci-sayisi` grubu `--web-systemd-soketi` ile (ya da
  `zee.ayar` içinde `"systemd-soketi": true`) dinleyiciyi kendisi açmak
  yerine systemd'nin tuttuğu soketi kullanır; `systemctl restart` sırasında
  gelen istekler reddedilmez, yeni grup hazır olunca yanıtlanır. Kopyalanabilir
  `.socket`/`.service` şablonları `docs/cok-isci-systemd-soketi.md` içindedir.

  **Göç:** İsteğe bağlıdır. Kullanmak için `.socket` birimini ekleyin ve
  hizmeti onunla başlatın; bayrak verilip soket yoksa grup açılmaz (çıkış 2,
  ileti ne yapılacağını söyler). Bu alanı içeren `zee.ayar` daha eski `dil`
  ile açılmaz (bilinmeyen güvenlik alanı).

- **Çok işçi grubu `zee.ayar`'dan (K-340, ADR-161 eki):** Proje kökündeki
  `zee.ayar` dosyasının `guvenlik` dalı artık `isci-sayisi` (1–64) ve
  `saglik-port` alanlarını taşıyabilir; `dil çalıştır .` grubu bayraksız
  başlatır. Alanlar `web-modu: proxy` ve `worker-port` ile birlikte
  yazılmalıdır; komut satırındaki `--web-isci-sayisi`/`--web-saglik-port`
  config değerini ezer.

  ```json
  "guvenlik": {"web-modu": "proxy", "proxy-origin": "https://site.example",
               "worker-port": 8096, "isci-sayisi": 4, "saglik-port": 8099}
  ```

  **Göç:** Bu alanları içeren `zee.ayar` daha eski `dil` ile açılmaz (bilinmeyen
  güvenlik alanı, çıkış 2); geri dönüşte alanları silin ya da bayrakla verin.

- **systemd credentials (K-339, ADR-105 eki):** `proje.dil` içindeki gizli
  değer bağları (`gizli_anahtar_değişkeni`, `e_posta_bağlantı_değişkeni`,
  PostgreSQL bağlantı değişkeni ve `_TLS_CA_PEM` eki,
  `http_gizli_değişkenleri`) artık systemd credential dosyasından da okunur.
  Unit dosyasında aynı adı credential kimliği olarak verin:

  ```ini
  [Service]
  LoadCredential=UYGULAMA_SMTP_URL:/etc/uygulama/smtp-url
  LoadCredential=UYGULAMA_GIZLI_ANAHTAR:/etc/uygulama/gizli-anahtar
  ```

  Değer ortam değişkenine dönüşmez, alt süreçlere miras kalmaz.
  `CREDENTIALS_DIRECTORY` yoksa davranış değişmez.

### Değişenler

- Aynı ad hem ortamda hem credential dizininde tanımlıysa okuma reddedilir
  (öncelik seçilmez). Credential dosyası tek satır olmalı (PEM hariç), sonda
  satır sonu taşımamalı; sembolik bağ, grupça yazılabilir ya da herkesçe
  okunabilir dosya kabul edilmez. Windows'ta `CREDENTIALS_DIRECTORY`
  ayarlıysa gizli değer okuması reddedilir.

**Göç:** Ortamdan geçen bir sırrı credential'a taşırken
`Environment=`/`EnvironmentFile=` satırındaki aynı adı kaldırın.

### Düzeltilenler

- **Windows'ta başarılı yazım hata gibi görünmez; yazım hataları adımını
  söyler (K-351, ADR-032 eki):** Windows'ta zee dosyayı değiştirdikten sonra
  eski hâlin geçici yedeğini siler. Başka bir program (ör. virüs tarayıcı ya da
  yedekleme aracı) o yedeği o anda açık tutuyorsa silme başarısız oluyor ve
  zee, dosya aslında yazılmış olduğu hâlde "dosyaya yazılamadı" diyordu. Artık
  yazım başarılı sayılır; kalan yedek sonraki yazımda temizlenir. Ayrıca
  dosyaya yazma hatası iletisi hangi adımda düştüğünü (ör. `yazma kilidi`,
  `ReplaceFileW`, `geçici dosya yazımı`) belirtir; hata kodu (C013) aynıdır.
  Nadir bir Windows hatasında eski içeriğin yedeği silinip dosya izin/akış
  bilgisi taşınmadan değiştirilebiliyordu; artık eski içerik geri konur ve
  yazım hata verir.
  Göç gerekmez.

- **Windows'ta yazarken çöken süreç dosyayı kaybettirmez (K-348, ADR-032
  eki):** Windows'ta zee bir dosyayı iki adımda değiştirir. Süreç tam bu iki
  adımın arasında çökerse ya da öldürülürse (servis durdurma, görev
  yöneticisi, elektrik kesintisi), dosya klasörde görünmez olabiliyordu.
  Sonraki okuma "dosya bulunamadı" veriyor, sonraki `ekle` ise dosyayı boş
  sanıp önceki bütün satırları siliyordu. Eski içerik aslında gizli bir yedek
  dosyada duruyordu; zee artık bu durumu tanıyıp yedeği geri koyar, okuma da
  o arada eski içeriği görür. Linux ve macOS bu durumu üretmez; göç gerekmez.

- **Geri alınan eylem başka sürecin eklediği satırı silmez (K-346, ADR-075
  eki):** Bir `eylem` dosyaya yazıp başarısız olunca dosyayı eylem başındaki
  hâline geri alır. Aynı anda başka bir süreç (ör. çok işçi grubundaki başka
  bir işçi) aynı dosyaya `ekle` ile satır yazdıysa, geri alma bu başarılı
  satırı da silebiliyordu: eylemin yedeği yazma kilidi dışında okunuyordu.
  Yedek artık yazımla aynı kilit altında alınır; araya başka yazar girdiyse
  geri alma onun satırını ezmek yerine C021 ile görünür biçimde başarısız
  olur. Eylem dışındaki düz `ekle` zaten kayıpsızdı ve değişmedi (dört süreç ×
  1000 ekleme 4000/4000). Göç gerekmez; C021 alan program, eylemin kendi
  yazdıklarının dosyada kaldığını bilmelidir.
- **Çok işçi sağlık uç noktası asılı kalmaz (K-345, ADR-161 eki):** macOS'ta
  `--web-saglik-port` isteği, grup işçi başlatırken gelirse yanıtı tam
  alıp bağlantının kapanmasını o işçi çıkana dek bekleyebiliyordu (sağlık
  denetimi zaman aşımı); işçi de yöneticiye ait bir soketi taşıyordu. Artık
  bağlantı işçiye geçmez ve yanıttan hemen sonra kapanır. Linux etkilenmiyordu;
  göç gerekmez.

- **Ayrı portlu web süreçlerinde tek birincil (K-341, ADR-161 eki):** Aynı
  proje kökünden elle açılan ayrı `--web-worker-port` süreçlerinin (Windows'ta
  tek ölçek yolu) her biri `birincil süreç`i `doğru` görüyordu; ölen sürecin
  yerine açılan süreç açılış işini (yarım yükleme uzlaştırması, sahipsiz dosya
  taraması) çalışan süreçlerin ortasında yeniden koşabiliyordu. Artık kökte
  canlı başka süreç varken açılan süreç `yanlış` görür; birlikte açılan
  süreçler birincilin `sunucu başlat`ına kadar karar vermeden bekler. Kök
  altında `.zee/birincil-acilis.kilit` ve `.zee/birincil-canli.kilit` dosyaları
  oluşur; silinmeleri gerekmez. Göç gerekmez; tek süreç ve
  `--web-isci-sayisi` grubu değişmedi. Ağ dosya sistemindeki kök ve çok hostlu
  kurulum kapsam dışıdır.

- **Windows'ta yazılırken okunan dosya hata vermez (K-342):** Bir zee
  programı dosyayı atomik olarak yeniden yazarken başka bir program (ya da
  aynı programın başka işi) onu `dosyasını okumayı dene` ile okursa, yoğun
  makinede okuma ara sıra "dosya başka bir işlem tarafından kullanılıyor" ya
  da "bulunamadı" hatası alabiliyordu. Okuyucu artık süren değiştirmeyi
  tanıyıp bitmesini bekler ve eski ya da yeni içeriğin bütününü görür.
  Gerçekten olmayan dosya eskisi gibi hemen hata verir. Linux ve macOS
  değişmedi; göç gerekmez. Aynı gün akşam bekleme kesinleşti: okuyucu
  değiştirmeyi tahminle değil, klasörün `.zee-yazma-kilidi` dosyasını
  paylaşımlı kilitleyerek bekler; yoğun makinede kalan ara sıra paylaşım
  ihlali hatası da giderildi.

- **Çok işçi grubu çöken işçide söz verilen sınırda durur (K-338, ADR-161
  eki):** `--web-isci-sayisi` ile açılan grupta bir işçi 10 saniye dolmadan
  art arda 10 kez çıkarsa grup artık 10. çıkışta durur (çıkış 1); önceden bir
  yeniden başlatma daha (≈5 sn) deneyip 11. çıkışta duruyordu. Sağlıklı
  gruplarda davranış değişmedi; göç gerekmez. Sağlık uç noktasının 503
  `basliyor`/`eksik`/`kapaniyor` durumları, HEAD ve 404 yanıtları ile 40 sn
  kapanış sınırı artık otomatik testle korunur.
- **zeedili.com kesintisiz yeniden başlatma ve Windows yazım haberleri:** Ana
  sayfanın gelişmeler bölümüne K-343 systemd soketiyle kesintisiz yeniden
  başlatma ile K-346/K-348/K-351 Windows dosya yazımı düzeltmeleri eklendi;
  `/belge/surumler/` sayfası bu kaydın güncel hâlinden yeniden üretildi.
- **zeedili.com 19 Kasım gelişmeleri:** Ana sayfanın gelişmeler bölümü
  systemd credentials, `zee.ayar` işçi alanları ve çok işçi profilinin
  sağlamlaştırılmasını anar; site worker'ı güncel derleyiciyle koşar.

## 18 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Tek komutla çok işçi web sunucusu (K-336, ADR-161):** Unix'te
  `dil çalıştır --web-proxy https://site.example --web-worker-port 8096
  --web-isci-sayisi 4 .` dört işçi süreci açar; yönetici `127.0.0.1:8096`
  dinleyicisini bir kez bağlayıp işçilere devreder, çöken işçiyi yeniden
  başlatır, SIGTERM'de kabul edilmiş istekleri tamamlatıp kapanır.
  `--web-saglik-port 8099` ile `http://127.0.0.1:8099/saglik` bütün işçiler
  yaşıyorsa 200 döner. Oturum, CSRF ve oran sınırı tek süreçle aynı davranır;
  ölçümde dört işçi eşzamanlı dört istekte tek isteğin yaklaşık dört katı
  işlem hacmi verdi.
- **`birincil süreç` (K-337):** Açılış işini (yarım yükleme uzlaştırması gibi)
  tek işçiye bağlar. Tek süreçte her zaman `doğru`; çok işçide yalnız ilk
  açılan birincil işçide `doğru`. Diğer işçiler birincil sunucuyu başlatana
  dek beklenir; yeniden başlatılan işçi açılışı tekrarlamaz.

  ```zee
  açılış_sahibi birincil süreç olsun
  açılış_sahibi ise
      uzlastirma yarım yüklemeleri uzlaştır olsun
  ```
- **Önbelleklenebilir herkese açık rota (K-335, ADR-160):** Oturumsuz
  GET/HEAD rotası artık açık politikasını
  `herkese açık önbelleklenebilir 300 saniye` biçiminde yazabilir (1–86400
  saniye). Bu rotanın Set-Cookie taşımayan 200 yanıtı
  `Cache-Control: public, max-age=0, s-maxage=300` alır; böylece CDN ya da
  ters vekil yanıtı paylaşılan önbellekte tutabilir, tarayıcı tutmaz. Yanıt
  çerez taşıyorsa (ör. kayar oturum yenilemesi), hata/yönlendirme ise ya da
  rota başka yöntemdeyse başlık eskisi gibi `no-store` kalır.
- **Yeni tanılar T056/T057:** Önbellek izni GET/HEAD dışı rotada T056;
  önbelleklenebilir rota `oturum`/`çerezler` okur, `csrf belirteci` üretir,
  çerez yazar ya da bunları yapan bir işlemi çağırırsa T057 ile derlenmez.

### Uyumluluk ve göç

- Elle açılan ayrı portlu işçiler (`--web-worker-port 8096`, `8097`, …) aynen
  çalışır; tek komutluk profile geçince proxy hedef listesi tek porta iner.
  `--web-oran-deposu bellek` işçi başınadır (etkin sınır işçi sayısı katı).
- Windows'ta `--web-isci-sayisi` desteklenmez (çıkış 2); ayrı portlu süreçler
  ve proxy dengelemesi kullanılır.
- Mevcut programlar değişmeden çalışır; izin yazılmayan her rota `no-store`
  göndermeye devam eder. Önbelleği bugün ön kapıda (`proxy_hide_header
  Cache-Control` + yol eşlemesi) açan projeler, oturumsuz rotalara yeni
  politikayı yazıp ön kapıda yalnız worker'ın başlığına güvenebilir. Sorgu
  dizgisini önbellek anahtarında tutmak ön kapının görevidir.

### Düzeltilenler

- **`dil dene` proje oturum ömrünü uygular (K-330, ADR-158 eki):** Proje
  `oturum_ömrü_saniye`/`oturum_kayar` bildirdiğinde `dil dene` testleri
  artık üretimle aynı ömrü görür; önceden test dünyası her zaman 30 dakika
  mutlak kullanıyordu. Ayarsız projeler ve tek dosya koşuları değişmedi; göç
  gerekmez, yalnız varsayılan 30 dakikaya dayanan proje testleri yeni ömre
  göre güncellenmelidir.
- **Yarım kalan yükleme dosyaları temizlenir (K-332, ADR-061 eki):** Web
  sunucusu bir yükleme sürerken beklenmedik biçimde kapanırsa geride kalan
  `.zee/yuklemeler/*.parca` geçici dosyası artık sunucu açılışında ve
  çalışırken en sık 5 dakikada bir silinir; yalnız 15 dakikadan eski runtime
  dosyalarına dokunulur, aynı anda çalışan başka işçinin süren yüklemesi
  korunur. Göç gerekmez.
- **zeedili.com belge adları:** Adında nokta bulunan belge (ör.
  `surum-v1.0.0-rc.1-kaniti.md`) sitede açılamıyordu; site yolu yalnız harf,
  rakam ve tire taşıdığı için nokta artık tireye çevrilir
  (`/belge/surum-v1-0-0-rc-1-kaniti/`). Dil ve derleyici davranışı değişmedi.
- **zeedili.com güncel sürümü gösterir:** Ana sayfa rozeti, yol haritası,
  kurulum örneği ve yapılandırılmış veri hâlâ eski `0.8.0-dev`/`0.7.0`
  etiketlerini gösteriyordu; artık son etiket v1.0.0-rc.1 ve geliştirme
  sürümü 1.0.0-dev yazılır. Gelişmeler bölümüne çok işçi profili, önbellek
  izni ve dosya imzası eklendi; site worker'ı güncel derleyiciyle koşar. Üst menüdeki logo
  rozeti de `0.8-dev` yerine `v1.0.0-rc.1` gösterir.

## 17 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Güvenlik

- **Açık depo kapısı anahtarlı (K-334, ADR-087):** Depoya özel bilgi
  girmesini engelleyen gizlilik kapısının politikası artık yalnız gizli
  anahtarlı HMAC-SHA256 değerleri taşır. Dil, derleyici, CLI ve API
  davranışı değişmedi.

### Uyumluluk ve göç

- Depo katkıcıları kapıyı yerelde çalıştırmak için anahtarı
  `ZEE_ACIK_DEPO_ANAHTARI` ortam değişkeninde ya da
  `~/.config/zee/acik-depo-anahtari` dosyasında tutar; anahtarsız koşu
  "çalışamadı" (çıkış 3) der, fork PR'ında açıkça "ATLANDI" yazar.
- **Depo geçmişi yeniden yazıldı (18 Kasım 2026):** 18 Eylül sonrası commit'lerin
  SHA'ları değişti; eski→yeni karşılık
  [K-334 eşlemesinde](incelemeler/k334/sha-esleme-v1.tsv). Kod ve davranış
  aynıdır. `dil-kur@<sha>` gibi SHA'ya sabitlenmiş kullanımlar yeni SHA'ya
  taşınmalı; eski SHA ile derlenmiş ikililer yeniden derleme gerektirmez.
  Yerel klonlar `git fetch` + `git reset --hard origin/master` ile güncellenir.
- Commit yazar e-postası olarak GitHub noreply adresi kullanılır
  (`git config user.email "<id>+<kullanıcı>@users.noreply.github.com"`).

## 12 Kasım 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Yüklenen dosyanın içerik imzası okunabilir (K-333, ADR-159,
  RFC-0036):** Web'den yüklenen bir dosyanın gerçekten bildirilen türde
  olup olmadığı (ör. `.pdf` uzantılı dosyanın `%PDF-` ile başlaması) artık
  kabul anında denetlenebilir:

  ```text
  imza yol dosyasının ilk 5 baytını onaltılık okumayı dene olsun
  ```

  Sonuç `Metin sonucu`dur: dosyanın ilk N baytı küçük harf onaltılık
  (`%PDF-` → `"255044462d"`); dosya daha kısaysa olan kadarı. N 1 ile 64
  arasında olmalıdır. `dosya-okuma` yetkinliği gerekir; yol kuralları
  `sha256 özetini almayı dene` ile aynıdır. Sınır dışı sayı, bulunmayan ya da
  normal olmayan dosya ve proje sınırı reddi C013 başarısız Sonuç verir.
  İmza eşleşmesi dosyanın zararsız olduğunu kanıtlamaz.

### Düzeltilenler

- **Reddedilen dosya yüklemeleri artık diskte iz bırakmaz (K-332,
  GB-129):** `application/octet-stream` gövdesi `.zee/yuklemeler/*.parca`
  dosyasına akıyor, istek sonra CSRF/oturum eksikliği (403), bulunmayan
  adres (404/405), kısa gövde (400) ya da rota hatasıyla reddedilse veya rota
  dosyayı taşımadan yanıt verse bile dosya sunucu yeniden başlayana dek
  kalıyordu. Oturumsuz bir istemci her istekte 16 MiB'a kadar bırakarak diski
  doldurabiliyordu. Artık `GET`/`HEAD` dışındaki yükleme `X-Zee-CSRF` başlığı
  ve oturum çerezi olmadan gövde hiç okunmadan `403` alır; akış yarıda kalan ya
  da rotaca taşınmayan geçici dosya istek biterken silinir. Dosyayı aynı
  istekte `atomik taşımayı dene` ile taşıyan rotalar değişmeden çalışır.

### Uyumluluk ve göç

K-332: sözdizimi, tanı kimliği ve sınır değerleri değişmedi. `yukleme_gecici_yolu`
yalnız geldiği istek içinde geçerlidir: dosyayı sonraki bir isteğe saklayan
rota (bilinen bir kullanım yok) aynı istekte kalıcı bir yola taşımalıdır.
CSRF başlığı ya da oturum çerezi olmadan yapılan yükleme, adres var olmasa
bile artık `404` yerine `403` alır.
K-333: yeni ifadedir; mevcut programlar değişmez. Kullanan program eski derleyicide
S004 ile reddedilir; önce derleyiciyi yükseltin. Yeni kalıp kelimesi:
`onaltılık`.

## 28 Ekim 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Eklenenler

- **Web oturumu ömrü proje başına seçilebilir, isteğe bağlı kayar (K-330,
  ADR-158):** Giriş yapan kullanıcının oturumu bugüne kadar oluşturma anından
  itibaren kesin 30 dakikada bitiyordu; gün boyu açık kalan formlarda
  kullanıcı iş ortasında girişe düşüyordu. Ana `proje.dil` artık şunları
  kabul eder:

  ```text
  oturum_ömrü_saniye 28800 olsun
  oturum_kayar doğru olsun
  ```

  `oturum_ömrü_saniye` 300 ile 2592000 saniye (5 dakika – 30 gün) arasında
  olmalıdır. `oturum_kayar doğru` iken her kimlikli istek oturumu ve çerezini
  ömür kadar ileri taşır; böylece ömür bir boşta kalma süresine dönüşür.
  Güvenlik için oturum, oluşturulduğu andan sayılan 30 günü hiçbir kullanımla
  aşamaz; giriş öncesi form oturumu 10 dakika kalır; `oturumu kapat` oturumu
  sunucuda hemen bitirir. Oturumlar proje kökündeki `.zee/web-durumu-v1.json`
  dosyasında bütün worker'larca paylaşılır; worker yeniden başlatma ve dağıtım
  kullanıcıyı çıkışa düşürmez.

### Düzeltilenler

- **Sabit zamanlı karşılaştırma bağımlılığı güncellendi (K-331):**
  RustCrypto `digest` zincirinin kullandığı `ctutils` 0.4.6'ya yükseltildi
  (RUSTSEC-2026-0385: maske üretimi ve `u128` karşılaştırmaları sabit zamanlı
  değildi). Parola özeti (argon2), imza (ed25519), PostgreSQL SCRAM (hmac) ve
  özet işlevleri bu zinciri kullanır. Dil davranışı ve çıktılar değişmez.

### Uyumluluk ve göç

Alanlar isteğe bağlıdır; eklemeyen projeler aynı kalır (30 dakika, mutlak).
İki alan da `web-oturumu` yetkinliği ister; sınır dışı ömür ve yetkinliksiz
kullanım P015, yanlış tür P001 verir. Bu alanları kullanan proje eski
derleyicide P001 ("proje bildirimi alanı değil") ile reddedilir; önce
derleyiciyi yükseltin. Dağıtımda `.zee/web-durumu-v1.json` dosyasını silmeyin.

## 21 Ekim 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Düzeltilenler

- **Ayrı bağlama noktaları arasında dosya taşıma artık çalışır (K-329,
  ADR-061 eki):** `kaynak dosyasını hedef yoluna atomik taşımayı dene`
  yalnız `rename` kullandığı için yükleme dizini (`.zee/yuklemeler`) ile hedef
  (`medya`, `dosya`) ayrı bağlıyken — örneğin systemd `ProtectSystem=strict`
  ve her yolu ayrı listeleyen `ReadWritePaths=` ile, aynı disk üzerinde bile —
  `dosya atomik taşınamadı: Invalid cross-device link (os error 18)` ile
  başarısız oluyordu. Artık runtime hedef klasöründe geçici kopya, fsync ve
  atomik adlandırma ile taşır, kaynağı en son siler; dosya izinleri korunur,
  yarım dosya kalmaz. Diğer taşıma hataları ve var olan hedefin reddi aynıdır.

### Uyumluluk ve göç

Sözdizimi, tanı kimliği ve sınır değerleri değişmedi. Ayrı bağlı yollar
arasında taşıma artık kopya maliyetini taşır (yükleme başına en çok 16 MiB);
`ReadWritePaths=…/kaynak` gibi tek bağlama ile hızlı rename yolu korunur.
Unit'i bu hata yüzünden değiştirmiş dağıtımların geri dönmesi gerekmez.

## 20 Ekim 2026 — Geliştirme güncellemeleri

**Durum:** 1.0.0-dev geliştirme hattı; son yayımlanmış etiket v1.0.0-rc.1.
Bu kayıt yeni sürüm etiketi değildir.

### Düzeltilenler

- **Yanıt yazılırken kopan istemci artık sunucuyu düşürmez (K-327, ADR-157
  eki):** İstemci ya da önündeki proxy büyük bir yanıtın (ör. birkaç MB'lık
  site haritası) yazımı sırasında bağlantıyı keserse worker önceden
  `C022 … HTTP yanıtı yazılamadı: Broken pipe` ile çıkıyordu. Artık yalnız o
  istek etkilenir: çerez/oturum değişikliği geri alınır, stderr'e
  `zee-web istemci yanıt sırasında koptu: durum=200 yöntem=GET yol="/…"
  hata="…"` satırı yazılır, native metrikte `final_write_errors` artar ve
  worker sonraki isteği kabul eder.
- **Tek ağır istek artık sunucuyu düşürmez (K-323):** Web rotasında adım/çıktı
  (C023) veya heap (C024) bütçesi aşılırsa yalnız o istek “istek güvenli
  kaynak bütçesini aştı; otomatik tekrar yok” gövdeli 503 alır. Worker süreci
  çıkmaz; sonraki istek taze bütçeyle çalışır (`--deneysel-web` ve
  `--web-proxy`). Önceden aşım bütün worker'ı sonlandırıyor, ardından gelen
  herkes 503 alıyordu.
- **Döngüde metin biriktirmek bütçeyi karesel tüketmez (K-323):**
  `x x ile y olsun` hedef metinse yerinde büyür; 64 MiB zarfından yalnız
  kapasite artışı düşülür. Döngüde HTML kuran birkaç bin satırlık sayfa artık
  C024 vermez. C024 önerisi liste + `birleşmişi` kalıbını da gösterir.
- **Rota hatası artık sunucuyu kapatmaz (K-324, RFC-0035/ADR-157):** Web
  rotasında C000 dışındaki her çalışma tanısı (ör. `?n=abc` ile C004, sıfıra
  bölme C003, derinlik C019, `olmalı` D001, güvensiz yönlendirme hedefinde
  C022) yalnız o isteği taslağı geri alınmış “istek işlenemedi; sunucu hatası”
  gövdeli 500 ile bitirir; worker sonraki isteği kabul eder. Mevcut 503/504
  yanıtları aynıdır. İstek düzeyine çevrilen her tanı stderr'e tek satır
  yazılır: `zee-web istek-hatası durum=500 kod=C004 satır=5 yöntem=GET
  yol="/sayi" mesaj="…"` (sorgu yazılmaz, denetim karakterleri kaçışlanır).

- **HTTPS sertifika doğrulama bağımlılıkları güncellendi (K-328):**
  Native çıkış HTTPS istemcisinin zincir doğrulamasında kullanılan
  `rustls-webpki` 0.103.16'ya (RUSTSEC-2026-0382: güvenilmezleştirilmiş ara
  sertifikalar) ve kök sertifika kümesi `webpki-roots` 1.0.10'a
  (RUSTSEC-2026-0381: güvenilmeyen emSign ara sertifikaları) yükseltildi.
  Dil davranışı değişmez; artık güvenilmeyen bu ara sertifikalarla kurulan
  bağlantılar reddedilir.

### Uyumluluk ve göç

Sözdizimi, tanı kimliği ve sınır değerleri değişmedi. Web rotasındaki çalışma
hataları artık süreci bitirmez: süreç çıkışını hata sinyali sayan dağıtımlar
stderr'deki `zee-web istek-hatası` satırlarını izlemelidir. Yanıt yazımında
kopan istemci de süreci bitirmez; bunun izi `zee-web istemci yanıt sırasında
koptu` satırı ve `final_write_errors` sayacıdır. CLI ve `dil dene`
davranışı değişmedi.

Depo geçmişi (K-326): 14–17 Ekim belge sürümlerindeki altyapı izleri
temizlendi ve ana dal geçmişi yeniden yazıldı; dosyaların son hâli aynıdır.
Eski bir klonu güncellemek için `git fetch origin` ve ardından
`git reset --hard origin/master` (yerel değişiklik varsa önce ayrı dala
alın) ya da yeniden klonlayın. `v1.0.0-rc.1` paketleri ve imzaları değişmedi.

## v1.0.0-rc.1 — 19 Ekim 2026 (sürüm adayı)

**Durum:** V1'in ilk sürüm adayı; GitHub'da ön-sürüm olarak yayımlanır. Bu
bir V1 yayını değildir: son `v1.0.0`, aşağıdaki açık kapılar kapanınca
etiketlenir. Derleyici kimliği `1.0.0-dev` serisindedir.

### Ne var

- Linux (x86_64), macOS (arm64) ve Windows (x86_64) için hazır `dil` ve
  `dillsp`; her platformda iki bağımsız temiz derlemede birebir aynı ikili,
  SBOM, provenance ve resmî yayıncı imzası
  ([yayıncı anahtarı](yayinci-anahtari-v1.txt)).
- Bu adaya kadarki bütün geliştirme güncellemeleri (aşağıdaki 19 ve 17
  Ekim kayıtları): gömülü e-posta görseli, MIT lisansı, imzalı yayın kanalı,
  macOS kurulum ve Windows düzeltmeleri.

### Kurulum

İndirilen paketi açın, önce imzayı sonra kurulumu doğrulayın
([runbook](surum-runbook.md)):
`bash scripts/imza-dogrula.sh <klasör>` (OpenSSL 3+; macOS'ta
`brew install openssl@3`) → `bash scripts/kur.sh --artefakt <klasör>` →
`dil sürüm`. Windows: `powershell -File scripts/kur.ps1 -Artefakt <klasör>`.

### V1 öncesi açık kapılar

- İnsan kullanılabilirlik oturumları (P27): 10 öğrenci/çocuk ve 5 profesyonel.
- Sözdizimi dondurma penceresi (P28) 11 Kasım 2026'da biter; bu adayda dil
  sözdizimi değişmedi ve pencere boyunca değişmeyecek.
- Fiziksel Windows cihaz kabulü (P29); macOS fiziksel kabul tamam.
- Kısmi ürün kapıları: göç/uyumluluk (P05), teslim (P06), pilot güvenlik (P24),
  PostgreSQL üretim (P31), worker işletimi (P34).

### Uyumluluk ve göç

0.8.0-dev geliştirme hattından dil ve proje değişikliği yok; göç gerekmiyor.

## 19 Ekim 2026 — Geliştirme güncellemeleri

**Durum:** 0.8.0-dev geliştirme hattı; son yayımlanmış etiket 0.7.0.
Bu kayıt yeni sürüm etiketi veya V1 yayını değildir.

### Eklenenler

- **E-postada gömülü görsel:** `ekli ileti göndermeyi dene` kalıbında HTML
  gövdesinin `cid:<dosya-adı>` ile tam adıyla başvurduğu PNG/JPEG/WebP eki
  iletiye gömülü gider (`multipart/related`, `Content-ID`). PDF ve
  başvurulmayan ekler eklenti olarak kalır. Logo gibi küçük görseller, dış
  görselleri engelleyen e-posta istemcilerinde de görünür. Kalıp, imza,
  sınırlar ve yetkiler değişmedi ([RFC-0034](../rfcs/0034-ekli-eposta.md)).
- **Açık kaynak ve MIT lisansı:** Depo temiz geçmişle yeniden herkese açık
  ve kod MIT lisanslı ([LICENSE](../LICENSE), [ADR-154](../adr/154-mit-lisansi.md)).
  Sitedeki kaynak, örnek proje ve geri bildirim bağlantıları çalışıyor.
- **İmzalı resmî sürüm kanalı:** Etiketlenen sürüm Linux, macOS ve Windows'ta
  derlenip sabit yayıncı anahtarıyla imzalanır; GitHub Releases'e yalnız imzası
  doğrulanan paket konur. `scripts/imza-dogrula.sh` derleme gerektirmeden
  doğrular ([ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
- **Kullanılabilirlik oturum yürütücüsü:** V1 insan oturumları için
  zeedili.com'da kayıtları yalnız cihazda tutan, anonim form indiren araç
  ve onam formu ([kit](usability-kiti.md)); stil ve betikler sitenin sıkı
  güvenlik politikasına uygun ayrı dosyalarda.
- **Marka politikası:** Ad ve logo kod lisansından ayrı; eğitim ve "zee ile
  yazıldı" serbest ([politika](marka-politikasi.md)).

### Düzeltilenler

- **macOS kurulumu:** Tarayıcıdan indirilen sürüm Mac'te ilk çalıştırmada
  macOS tarafından durduruluyordu (karantina işareti). Kurulum betiği artık
  özetini doğruladığı ikiliden bu işareti kaldırıyor; `dil` ve `dillsp`
  doğrudan çalışıyor ([P29 macOS kabulü](urunlesme-p29-macos-fiziksel-20261019.md)).
- **İmza doğrulama:** macOS'un yerleşik `openssl`'i Ed25519 doğrulayamadığı
  için imza yanlışlıkla "geçersiz" görünüyordu. Betik OpenSSL 3'ü
  (Homebrew `openssl@3` dahil) kendisi buluyor; yoksa ne kurulacağını
  söylüyor.
- **Windows ve tarayıcı oyun alanı:** Windows'ta `zee.ayar` taşıyan proje
  yolu ve tarayıcıdaki oyun alanının derlemesi yeniden çalışıyor; testler
  Linux, macOS ve Windows'ta yeşil.

### Güncellenenler

- **Gerçek ürün korpusu (P08):** Beş üretim sitesi ve çekirdek anonim tam paket
  olarak ölçüldü: iki platformda `denetle` temiz, `dene` 343/343
  ([kabul](urunlesme-p08-kabul-20261019.md)).
- **V1 teknik kabul:** PostgreSQL tenant bağlamı (K-313) ve LSP birleşik
  regresyonları (K-312) testleri ana hatta; [teknik kapanış kaydı](v1-teknik-kapanis-20261017.md)
  sitede okunabiliyor.
- **zeedili.com:** Ana sayfa gelişmeleri, dil turu ve yol haritası bu
  kayda göre güncellendi; site worker'ı güncel geliştirme derleyicisinde.
- **Belge sayfaları:** Güvenli çalışma bütçesine tek seferde sığmayan
  büyük belgeler (sürüm notları, master plan, backlog) blok sınırlarından
  bölünüp ayrı çalıştırmalarda üretiliyor; çıktı tek seferlik üretimle
  bayt bayt aynı. Satır içi dönüşüm çıktıyı parça listesinde biriktiriyor.

### Uyumluluk ve göç

Dil sözdizimi, 16 tarayıcı dersi ve mevcut projeler değişmedi; göç
gerekmiyor. Gömülü görsel yalnız HTML gövdesi `cid:` ile başvurduğunda
devreye girer; mevcut ekli iletiler aynı biçimde gider.

## 17 Ekim 2026 — Geliştirme güncellemeleri

**Durum:** 0.8.0-dev geliştirme hattı; son yayımlanmış etiket 0.7.0.
Bu kayıt yeni sürüm etiketi veya V1 yayını değildir.

### Eklenenler

- **Geliştirici araçları:** UTF-16 LSP konumları, proje ayarları (`zee.ayar`),
  `dil sürüm --json` kaynak kimliği, yazmadan biçim denetimi
  (`dil biçimle --denetle`) ve SQL göç önizlemesi
  (`dil göçür --durum`, `dil göçür --kuru`) site rehberine eklendi.
- **Sürüm notları:** Bu sayfa ana menüye taşındı. Dil ve site değişiklikleri
  aynı günün kaydında eklenenler, düzeltmeler ve uyumluluk başlıklarıyla
  duyurulur; eski kayıtlar korunur. Site dağıtımı, kaynakla eşleşmeyen sürüm
  kaydı varsa durur.

### Güncellenenler

- **V1 teknik hazırlığı:** `d781303e6cde` kaynak adayında UTF-16/NFC ve
  Türkçe ekli yeniden adlandırma birleşimleri ile PostgreSQL tenant
  bağlamının COMMIT/ROLLBACK sonrası temizliği ek testlerle doğrulandı.
  macOS ve Linux geliştirme paketleri ikişer temiz klonda aynı SHA-256
  ile üretildi. Altı özel kaynak kopyasının 248 testi iki pakette de geçti;
  kaynaklar yayımlanmadı. Linux amd64 paket testi Apple Silicon üzerinde
  emülasyondur; fiziksel cihaz kabulü değildir.
- **Ürün sunucusu aday kontrolü:** Yeni paketin özel dizinde kurulumu, CLI/LSP,
  15 site testi ve geçici portta HTTP karşılaştırması geçti. Bu aşamada
  canlı derleyici değişmedi. Uzun RC/fuzz ve bellek kapıları sonuçlanmadan
  aday yayında veya V1 tamamlanmış sayılmaz.
- Ana sayfa gelişmeleri, belge araması ve yol haritası güncellendi.
  [Ayrıntılı geliştirme özeti](zeedili-gelistirme-guncellemesi-20261017.md)
  gerçeklenen araçları ve açık kabul sınırlarını anlatır.
- Yerel teknik kabul ile gerçek ürün, sağlayıcı ve fiziksel cihaz kabulü
  ayrı gösteriliyor. 39 maddelik planda 22 kısmi madde sürüyor;
  14 Ekim–11 Kasım 2026 sözdizimi freeze takvimi açık.

### Uyumluluk ve göç

Compiler, WASM ikilisi, dil sözdizimi ve 16 tarayıcı dersi bu site
yayınında değişmedi. Mevcut projeler için göç işlemi gerekmiyor.
Yerel PostgreSQL, native PDF ve SMTP yetenekleri tarayıcıya açılmadı.

## 17 Ekim 2026 — V1 teknik kabul çalışmaları

- **K-313, PostgreSQL tenant bağlamı:** Aynı fiziksel bağlantıda COMMIT ve
  ROLLBACK sonrasında tenant ayarının temizlenmesini koruyan iki native test
  eklendi. TLS kabul koşucusu artık exact on vaka ister; eksik/eski sekizli
  sonuç başarı sayılamaz. Production davranışı değişmedi; göç gerekmiyor.

- **K-312, LSP birleşik regresyonları:** Türkçe ekli adları iki emoji
  sonrasında yeniden adlandırma, UTF-16 edit uygulaması, NFC/NFD ve LF/CRLF
  davranışları dört yeni testle birlikte korundu. Derleyici davranışı,
  CLI/API, grammar ve dosya biçimi değişmedi; göç gerekmiyor.
- **Canlı ürün kapsamı:** Üretimdeki Zee projeleri doğrulandı. Derleyici
  yolları farklı ikili hash'lerine karşılık geliyor; exact kaynak kabulü ayrı
  izleniyor. Kullanıcı katılımı/kararı isteyen V1 kapıları açık bırakıldı.
- [Teknik kapanış kaydı](v1-teknik-kapanis-20261017.md).

## v0.7.0 — 1 Eylül 2026

**Tema: editör zekâsı — dil, düzenleyicide de Türkçe düşünüyor.**

(Üstteki K-069..K-072 kalemleri bu sürümündür: çıkış kodu, kitaplık
olgunlaşması, zengin doğrulamalar, morfolojili yeniden adlandırma.)

## Yolda (v0.8.0'a birikenler)

- **ZeeDili güncel geliştirme özeti (17 Ekim 2026):** Ürün sunucusunda yayındaki
  çini/altın tasarımın kaynak eşleşmesi korunarak gelişmeler, dil turu,
  belge araması ve yol haritası yenilendi. UTF-16 LSP konumları, `zee.ayar`,
  salt biçim denetimi ve SQL göç önizlemesi geliştirme hattı olarak
  anlatılır. Yerel teknik kabul, gerçek ürün ve V1 yayın sınırları ayrı
  kalır. [Özet](zeedili-gelistirme-guncellemesi-20261017.md).
  Compiler ve WASM ikilisi değişmedi; kaynak göçü gerekmez.

### K-311 — effect test harness lifecycle: dar kapsamda kapalı

K-311 / GB-120 dar kapsamda kapalı: effect native kabul harness’inin kalan özgün kaynak cleanup denemeleri, ilk hata kimliği, yapışkan iptal/publication ve plaintext PG sahipliği dar dilimi. Exact kaynak ea535fad3dbd4beb2dd7cd7e3b217c041686e89b tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/effect11/60need frozen kabulü; özgün plaintext PG/readiness/retained cleanup kanıtlandı, tüm inner host0 iddiası yok.

Child-free1 expectedFAIL, eski baseline8, ayrı lifecycle27/PG18, aynı yöntemleri içeren selected45 ve eski8+tek wrapper ordinary9 kendi kontrollü kayıtlarında korunur; nested sayılar Cargo/native toplamı değildir. Native11/60need/source14/plaintext loopback196608/no-replay korunur; bu teknik kabul ürün/provider exactly-once sözü değildir.

Bu dar effect kapanışı gerçekten tamamlanınca beş-harness PG takip kuyruğunda açık tüketici kalmaz; genelP09 ve39 plan statüsü, ürün/sağlayıcı/insan/fiziksel platform/dış girdiler değişmez. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her kabul kendi exact başarılı deneme kayıtlarıyla izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belge kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. [ADR-135](../adr/135-sabit-native-dis-etki-tuketicisi.md).

- **K-310 / GB-119 dar kapsamda kapalı:** Exact kaynak 1130569460203049374e16146a955e208da9dd16 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta metrics8/29 require ve iki ayrı ignored Cargo sahibi frozen kabulü; özgün PG/readiness/FD/cleanup ve beş direct worker/two alias2 doğrulandı. Ürün komutları/göç yolu değişmez; gerçek dar metrics kapanışı sonrası effect1PG, genelP13kısmi. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. [ADR-116](../adr/116-native-owned-metrics-pipe.md).


- **K-309 / GB-118 dar kapsamda kapalı:** Exact kaynak d3d6a9044f1646871954e0933fe1fe43ecd5ac96 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/job11 frozen kabulü; özgün PG/readiness/cleanup ve yalnız ilk vaka iki host0 gözlemi doğrulandı. Ürün komutları/göç yolu değişmez; metrics/effect2PG ve genelP09kısmi. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. [ADR-117](../adr/117-sinirli-sql-dispatcher.md).

- **K-308 / GB-117 dar kapsamda kapalı:** Exact kaynak 05e12f748503339ac18e92dabbe498c49437131e tam15/temiz commit makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/starter14 frozen9 ve özgün PG/readiness/host/dış owner kabulü doğrulandı. Ürün komutları/göç yolu değişmez; diğer üç PG tüketicisi ve P23 kısmi. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. [ADR-148](../adr/148-icerik-yonetim-medya-baslangici.md).

- **K-307 / GB-116 dar kapsamda kapalı:** Yeni exact kaynakta mevcut tek ignored Cargo sahibi ve SQL9 dar kabulü geçti; kaynak344 ve foreground PG özgün sahipliği bağımsız frozen kayıtla doğrulandı. Yeni exact ikinci kaynak tam15 kapısı geçti (1118.889 sn); gerçek tam faz998/1023 geçti,0 başarısız,25 ignored. İlk216d7 kaynak15 sonucu bu sonuca eklenmez. Temiz ikinci kaynak 9df1b4abb52372dce86c92255392032b6fa08574, tree e7de0cfc2dce9e9c271979cc963c9629c49263e8; sourcegate2 tested17 overlay ve sourcecommit2 özgün owner makbuzları eşleşti; kaynak344/production175 korundu. K307/GB116 dar kapanışı yalnız exact belge overlay son11 kapısı ve sonraki tested-overlay temiz kayıt commit’i ile iki özgün owner makbuzuna bağlıdır; bu metin kendi başına kapı/commit kanıtı değildir. Üretim/dil/API ve kullanıcı göçü değişmez; diğer dört PG ve genel P20 kısmi. [Sınırlar](module-sql-lifecycle.md).

- **K-304/GB-113 dar kapsamda kapalı:** owned web kabulünün geç iptal/deadline
  sonucu, hazırlık22/kaynak kapısı15 ve temiz direct native4 ile doğrulandı.
  Kullanıcı göçü yoktur; [kit ve ayrı köprü kabulü sınırı](owned-web-test-kiti.md).

- **K-306 — kabul koşucusu:** K-306 / GB-115 dar kapsamda kapalı: tarihsel temiz C12 `7d5e4b0` kaynak ve 12 tarihsel + 5 yeni komutla kaynak doğrulaması kayıtlı; kontrollü modeller ve iki inert prob geçti. Fresh yeni kaynakta iki mevcut Cargo sahibi üzerinden dispatcher4 ve HTTP7 geçti; 102 komutluk bootstrap48/build18/dispatcher18/HTTP18 zinciri ve özgün owner kapanışı doğrulandı. Yeni kaynak tam15 kapısı geçti (1136,782 sn); gerçek tam faz 998/1023 geçti, 0 başarısız, 25 ignored. C12 12 tarihsel + 5 yeniden komut birleşimi bu yeni tam15 sonuçtan ayrıdır. Temiz kaynak commit’i 42ca6817c010e97cb6dd5ff73cb7f7cd970984aa, tree 5585785367353af22dd35b539b50ce4233dbbac2; kaynakgate4 tested overlay ve sourcecommit3/özgün owner makbuzları eşleşti, kaynak341 pini ve production175 sınırı korundu. K-306/GB-115 dar kapanışı yalnız bu exact belge kümesinin son11 kapısı ve tested-overlay temiz kayıt commit’i makbuzlarıyla geçerlidir: E/k306-final-gates-1/PROOF.json, E/k306-final-gates-controller-1.json, E/k306-final-commit-1.json ve E/k306-final-commit-controller-1.json. Bu metin kendi başına kapı veya commit kanıtı değildir. [Kanıt ve açık sınırlar](urunlesme-k298-kabul-20261016.md).

- **K-305/GB-114 dar kapsamda kapalı:** negatif bridge kabul koşucusunun erken
  iptal/owned cleanup ve final makbuz doğruluğu, hazırlık15/kaynak kapısı15 ve
  yeni temiz exact bridge Cargo1 ile unit kaynak kapsamı/native4/altı negatif
  üzerinden doğrulandı. Son11 belge kapısı kayıt commit önkoşuludur. Üretim
  grammar/API/kit/Supervisor davranışı ve kullanıcı kaynağı göçü değişmez;
  [kaynak ve kabul sınırı](dene-native-web-koprusu.md).

- **K-303 dar pool kabulü:** temiz `47812bf` üzerinde mevcut tek Cargo sahibi
  1/0/0, 16 metrik anlık görüntüsü, tek timeout ve normal PG kapanışı geçti.
  Üretim davranışı/test sayısı değişmez; K-302’nin `e6322db` üzerindeki
  TLS8/göç1 sonucu ayrı kalır. Native metrik tüketicisinin sekiz vakası
  burada yürütülmedi. Son 11 belge/güvenlik kapısı kayıt commit’inin
  önkoşuludur; [gerçek kapsam ve makbuzlar](urunlesme-k298-kabul-20261016.md).

- **K-302 yerel PG kabulü:** temiz `e6322db` için TLS8/göç1 geçti.
  Production/göç davranışı değişmez; [kaynak ve açık sınır](urunlesme-k298-kabul-20261016.md).

- **Worker inflight test doğruluğu (K-301, dar kapsam tamamlandı):** handler
  giriş işareti ve tüm sınırlı yanıt kontrolü, üçüncü gerçek worker koşusunda
  tek Cargo sahibi 1/0/0 ve wrapper'ın 25/0/0 doğrulamasıyla geçti. V3 normal
  `web-oturumu`/CSRF GET/çerez/form POST ve `eylem` kullanır; CSRF atlanmaz.
  Ayrı mock karşılaştırması 10 senaryo/20 yöntemdir; gerçek yardımcı worker3'te
  sınandı. İlk GET fixture'ının T045 reddi ve worker1 başarısızlığı ile ikinci
  koşunun yalnız inflight hatası (25 test/1 hata) korunur. İkincide assertion
  ayrıntısı yoktur; CSRF/çerez eksikliği kaynak incelemesidir, HTTP403 gözlemi
  değildir. Son 11 belge/güvenlik kapısının geçmesi kayıt commit'inin
  önkoşuludur. Üretim davranışı, 25 vaka/tek Cargo sahibi aynı; genel
  P34/drain/fault kapanışı veya kullanıcı göçü değildir.


- **Mixed-revision kabul koşucusu (K-300, ADR-149/GB-112 dar kapsamda kapalı):**
  Rust kökü kanonikleştirildi; erken iptal, kısmi host sahipliği ve cleanup
  iptalinin başarısız sonuçta korunması tamamlandı. Hazırlık13, C3 öncesi
  kaynak kapısı13/tam faz998/0/25 ve temiz C3
  `549dbe66a775db17875b47c67948245a6a8fbf60` üzerinde native9/dört dalga/160
  HTTP200 geçti. Son11 belge kapısının geçmesi takip commit'inin önkoşuludur.
  Üretim compiler/host ve kullanıcı kaynağı değişmez; göç gerekmez. P14 kısmi;
  eski RC/soak/IDE kabulü aktarılmaz. [Kapsam ve kabul sınırı](mixed-revision-wave.md).

- **Kabul koşucularının iptal temizliği (K-299, dar kaynak/native/arşiv kapsamı kapalı; toplu commit öncesi son belge kapısı gerekli):** PDF/service
  native test betiklerinde erken sinyal, yarım keygen/fixture ve nested owner
  kapanışı ele alındı. Stdlib PDF9/service10 ayrı; `8178920e03fed782a817d1864b8280fcb80812a3` üzerinde
  temiz C2 native2 iki Cargo sahibiyle geçti: signed PDF9 ve service-fault2; alt vakalar Cargo owner sayısına eklenmez; C2 öncesi gate4: 13 adım geçti; tam faz 998/1023 geçti, 0 başarısız, 25 atlanan GB-111: kapalı; toplu commit öncesi son belge kapısı gerekli.
  Üretim host/compiler ve kullanıcı kaynakları değişmedi; göç yoktur.
  [Dar kabul kaydı](kabul-kosuculari-yasam-dongusu-20261016.md).

- **LSP açık belge maliyeti (K-298, ADR-145):** aynı bildirimde açık dosyaların
  gerçek yol/tutarlı ödünç metin dizini paylaşılır; alias çatışması,
  disk/paket doğrulaması ve tanı davranışı korunur. Yeni ayar veya kaynak göçü
  yoktur. [Temiz kaynak gözlemi](urunlesme-k298-kabul-20261016.md) dört stdio kohortunda p95'i
  200 ms altında buldu; en ağır kohortta yeniden ölçülen eski/yeni değer
  204,880→189,886 ms (%7,32). Paylaşımlı gözlem hard eşik/SLA değildir;
  aynı kaynağın ikinci RSS ve RC kabulü geçti; K-298 dar kapsamı kapalıdır, genel P19 açıktır. Son belge kapısı takip commit’inin koşuludur.

- **LSP UTF-16 konumları (K-297, ADR-153):** emoji gibi BMP dışı karakterlerin
  ardından hover/definition/rename imleci ve tanı/düzenleme aralıkları doğru
  UTF-16 sütununu kullanır. Core scalar tanılar ve Zee kaynağı değişmez;
  kullanıcı göçü gerekmez, güncellenmiş dillsp yeniden başlatılır.
  [S4 yerel kabulü](urunlesme-s4-kabul-20261015.md) yeni exact kaynağın
  native stdio/IDE, RC/soak ve gözlemsel stdio gecikme kanıtını kaydeder.

- **LSP Türkçe dosya yolu (K-248, ADR-108):** yüzde kodlu UTF-8 klasör
  yolunun yanlış çözümlenmesi giderildi; yan birimler doğru klasörden
  yüklenir. Yeni URI platform sözleşmesi veya dil özelliği eklenmedi.

- **Resmî Zee sitesi (K-203, ADR-081):** `zeedili.com` HTML ve rotaları Zee
  ile üretir; on içerik sayfası, responsive/erişilebilir görünüm,
  canonical/OG/Twitter/JSON-LD, sitemap/robots, yerel statik ön kapı ve sunucu A
  systemd+Nginx dağıtımı eklendi. Production worker `text/html` üretir;
  kurucunun sağladığı standalone Zee sembolü, mavi/camgöbeği/lacivert palet
  ve favicon/PWA ikon ailesi dil kimliğine uyarlandı; ERP yazı kilidi ile
  sloganı ürün sınırını korumak için kullanılmadı.
  K-203/F003 ile site kod-öncelikli bir dil platformu olarak yeniden
  tasarlandı: ana sayfada aynı WASM derleyicisiyle çalışan deneme kutusu,
  yüklem-odaklı sözdizimi vurgusu, gerçek tanı ve `dil` komut yüzeyi,
  açık/koyu tema ve kenar menülü dil turu/öğrenme/belge sayfaları. Sitedeki
  her “Çalıştır” örneği gerçek derleyiciden geçer; 404 veren `blob/main`
  depo bağlantıları varsayılan `master` dalına düzeltildi.
  K-203/F005 ile görsel kimlik zee'nin resmî antrasit + altın logosuna,
  kağıt zemin ve İznik turkuazı/mercanına taşındı; yazı tipleri aynı
  origin'den sunuluyor. `/playground/` 15 derslik “30 dakikada Zee” akışına
  dönüştü; dersler Zee'de üretiliyor ve gerçek derleyicide doğrulanıyor.
  Site Selçuklu yıldızı, Kubadabad yıldız ve baklava deseni, İznik çini bordürü ve
  lale motifleriyle Türk görsel diline bağlandı; “Türkçe harfler” dersi
  `ı→I`, `i→İ` dönüşümünü gösteriyor. Depodaki 204 belge (kılavuz, spec, RFC,
  ADR) artık GitHub yerine sitede `/belge/` altında okunuyor; Markdown
  dönüştürücüsü de Zee ile yazıldı.
  K-203/F002 ile `/playground/` gerçek compiler WASM C ABI v3 ikilisini
  çalıştıran tam bir dil çalışma alanına dönüştü: altı örnek, düzenleyici,
  girdi/tohum, çıktı/tanı sekmeleri, kopyalama, indirme ve URL parçasıyla
  paylaşım vardır. Kaynak kodu cihazdan çıkmaz; binary SHA-256 ve ABI kapısı
  dağıtım öncesinde zorunludur.
  Nginx TLS/statik/HEAD normalizasyonu ve daha sıkı site CSP'sini uygulama
  mantığından ayırır. 7 Ekim 2026'da https://zeedili.com Cloudflare proxy'si
  ve DNS-01 Let's Encrypt sertifikasıyla public yayına girdi; uçlar
  `scripts/canli-dogrula.sh` ile doğrulandı. Dil/compiler davranışı değişmedi.

- **Kurulum metadata sahipliği (K-194, GB-032):** Kaynak `GIT_SHA` alanından
  manifest satırı enjekte edip kaldırma sırasında yabancı dosya sildirme
  yolu kapatıldı. Var olan `GIT_SHA` exact 40 küçük hex ister; hedef/veri
  yollarındaki TAB/CR/LF ve kanonik fiziksel yoldaki kontrol karakterleri
  kurulumdan önce reddedilir. Normal dosya sahipliği ve kaldırma korunur.

- **Çalışma ortamı kanıtı (K-192):** Kurulu release ikililerinin hash/SHA,
  doğrudan sistem kitaplıkları, Rust araçları PATH dışında exact program
  çıktısı ve stdio LSP initialize/shutdown/exit akışı ortak kapıda ölçülür.
  Üç platform tatbikatı başarılı/başarısız JSON raporunu exact commit+OS
  adıyla saklar; temiz makine/minimum OS/SDK provenance kapsamı açık kalır.

- **Kurulum hata geri alma (K-194):** Unix ve Windows kurulumları bütün
  ikilileri geçici alanda kopyalayıp doğrular; bozuk/eksik/yinelenen ikinci
  kayıt ilk ikiliyi manifestsiz bırakamaz. Yayınlama hatasında bu koşunun
  oluşturduğu dosyalar geri alınır, manifest en son yayımlanır. Üç platform
  gerçek CI kanıtı `38238657801` koşusunda geçti; ani güç kaybı uzlaştırması
  vaat edilmez.

- **Sürüm kaynak kimliği (K-192):** SBOM ve provenance, eski depo
  yönlendirmesi yerine kanonik `itwise-bilisim/zee` ve aynı exact commit'i
  kaydeder. Dil davranışı/artefakt şeması değişmez; uzak commit erişimi
  yayın öncesi ayrıca doğrulanır.

- **Derleme araç zinciri provenance tutarlılığı (K-191):** Sürüm ve offline
  vendor betikleri kayıtlı exact Rust pinini kullanır. Host/rustc/sysroot ve
  ikili üretimi aynı araç zincirindedir; farklı varsayılan Rust yanlış
  provenance üretemez. Sürüm pininin kaynağı exact HEAD'dir. Dil davranışı
  ve bağımlılık sürümleri değişmez; geçersiz/eksik pin hata verir.

- **Güvenli oturum listesi ve tekil iptal (K-188, ADR-079):** Zee ERP artık
  kullanıcıya ait etkin oturumları ham çerez sırrı olmadan SHA-256 özet kimlik
  ve zaman metadata'sıyla listeleyebilir; seçili kimliği ortak runtime deposunda
  worker/restart sınırları boyunca iptal edebilir. İki yeni `Sonuç` ifadesi
  eklendi; K-174 syntax freeze penceresi 30 Eylül–28 Ekim olarak yeniden başladı.

- **Migration işlev gövdesi ayrımı (K-187, ADR-078):** C026 transaction
  sınırı artık yalnız üst seviye SQL komutlarını tarar; PL/pgSQL ve
  dollar-quoted trigger gövdeleri yanlış `BEGIN` reddi üretmez.

- **Request-bound PostgreSQL tenant bağlamı (K-186, ADR-077):** Korumalı rota,
  doğrulanmış sunucu oturumu kullanıcısını bildirilen dar resolver işlevine
  bind eder; tenant UUID aynı leased bağlantıda transaction-local RLS ayarı
  olur. Public rota bağlamsızdır, hata rollback'tir ve uygulama eylemleri
  request transaction'ı içindeki savepoint'ler olarak kalır.

- **Doğrulanmış rota oturumu (K-185, ADR-076):** Gerçek Zee ERP tenant
  gereksinimiyle, sunucu oturumundaki kullanıcı ve rol yalnız rota içindeki
  `oturum` sözlüğünden okunur. İstemci girdisi bu sözlüğü dolduramaz; oturum
  sırrı ve CSRF açılmaz. Sahte iç alan ve rota dışı kapsam regresyonları ile
  Zee ERP dogfood reproducer'ı eklendi.

- **Public depo güvenliği (K-184):** IO iz kaydı yeni/eski hedefte yalnız
  sahibine erişimle atomik yazılır; eski geniş izinler taşınmaz. Public depo
  bildirim belgesi, hassas dosya ignore kuralları ve sabit Gitleaks CI taraması
  eklendi. Replay şeması değişmez; eski izler ayrıca değerlendirilmelidir.
- **Parola özeti, TOTP, SMTP ve görsel küçültme** (K-210, ADR-083,
  `dogfood/urun-e`): zee ile yazılan ilk müşteri sitesi Site E, legacy panel
  panelinin dört "desteklenmeyen" maddesini tekrar etti. `parolanın argon2
  özeti`, `yeni totp anahtarı` / `kod gizli anahtarıyla doğrulanıyorsa`,
  `alıcı konu gövde ile ileti göndermeyi dene` (geri alınamaz etki; proje
  bildirimi `e_posta_bağlantı_değişkeni`; smtp/smtps ağ hedefleri), aynı
  kalıbın `... ile bağlantı üzerinden ...` biçimi (SMTP bağlantısı değerden,
  panelden ayarlanabilir), `<` ile başlayan durum yanıtlarının `text/html`
  olarak gönderilmesi (panel hata sayfaları), `parolanın gizli şifrelenmişi` /
  `sifreli gizli çözmeyi dene` (XChaCha20-Poly1305, `gizli_anahtar_değişkeni`,
  `dil gizli-anahtar`), `Permissions-Policy` başlığı, rota birimleri
  (`<ad> rotalarını kullan`, K-211/ADR-084), görünüm bloğu (`<ad> görünüm
  olsun`, tipli HTML ağacı, K-212/ADR-085, S046/T055) ve `kaynak
  görselini hedef dosyasına N piksele küçültmeyi dene` (`image` crate) merkezi
  intrinsic kaydına girdi. Yeni tanılar C028/C029. K-174 freeze yüzey kaydı
  ürün sahibi kararıyla güncellendi.

- **İkinci gerçek ürün ve iki birim düzeltmesi** (K-164, ADR-072):
  `dogfood/kanit-ozeti` depo kayıt defterlerinden `docs/kanit-ozeti.md`
  üretir (toplu veri işleme iş yükü). Elmas birim içe alımı (`c→a`, `c→b→a`)
  artık A008 değildir; birimde doğan tanı kökenini taşır, CLI birim
  dosyasından alıntılar, LSP `kullan` satırına taşır, JSON kökenli tanıda
  `koken` alanı verir. Tanı kimlikleri ve geçerli program davranışı değişmedi.
- **Yürütme yığını 32 → 256 MiB rezervasyon** (K-178): debug profilde
  yorumlayıcı çerçevesi ~194 KiB/düzey ölçüldü; eski yığın debug CLI'yı 167.
  düzeyde C019 yerine doğal taşmayla düşürüyordu. Regresyon koşucusu ve
  derinlik testleri resmî yığında koşar; `regression/runtime/derinlik-499-resmi-yiginda.dil`.
- **Adil kalıcı yazma kilidi** (K-183, ADR-075): bekleyen yazar 5 ms
  yoklamak yerine çekirdek kuyruğunda bloklanır; kilidi ardışık yeniden alan
  yazar diğerini yavaş diskte 5 sn boyunca aç bırakamaz (ubuntu CI'da iki
  kez görüldü). Beş saniye sözü ve C013 değişmedi.
- **Üçüncü ürün: kelime avı** (K-179, ADR-074): etkileşimli CLI oyunu
  (`dogfood/kelime-avi`, 3 birim/7 test) K-164 sürtünmelerinin tekrarını ölçtü:
  2 yeni sınıf, 4 tekrar, 5 kılavuzla önlenen; compiler değişikliği yok,
  sıra erişimi (F010) iki üründe tekrar edince K-180 tasarım maddesi açıldı.
- **Zee–Rust–Go karşılaştırması** (K-165, ADR-073): aynı araç üç dilde bayt
  bayt aynı sayfayı üretir; ölçüler exact SHA tarihçesinde.

- **Kurulum-kaldırma ve sürüm runbook'u** (K-169, ADR-071): `scripts/kur.sh`
  ve `kur.ps1` artefaktı `SHA256SUMS` ile doğrulayıp kullanıcı klasörüne kurar,
  var olan dosyayı ezmez; `kaldir.sh`/`kaldir.ps1` yalnız manifestteki
  değişmemiş dosyaları siler. Üç platform tatbikat workflow'u etikette koşar;
  `docs/surum-runbook.md` sürüm günü sırasıdır. Dil davranışı değişmedi.

- **Tanı kalitesi kapısı ve üç tanı düzeltmesi** (K-166, ADR-070, ADR-024
  §8–9): golden'a 11 acemi hatası mutasyonu uygulayan `tani_kalitesi`
  öneri/işaret/gürültü ölçer. Düzeltmeler: işlem/yapı/`göre` başlığının S007'si
  girinti önerisi taşır; gövde dışına düşen `sayıyı al` satırı oturum kalıbı
  S043 yerine yol gösteren S004 verir; `dil denetle` ve LSP'de aynı tanımsız
  ad/yapı için A001/A007 bir kez yayımlanır. Geçerli programların davranışı
  değişmedi.

- **Uzun soak kapısı** (K-173, ADR-069): `soak` koşucusu golden korpusunu
  derleyip sabit programı yürütürken gerçek `dillsp` sürecine sürekli
  `didChange` gönderir; ısınma sonrası RSS büyümesi %10 ve 32 MiB'ı birlikte
  aşarsa kapı kalır. Tarihçe exact SHA ile yazılır; haftalık workflow 30 dk
  koşar. Dil davranışı değişmedi.

- **Tekrar üretilebilir sürüm artefaktı** (K-168, ADR-068): `dil` ve `dillsp`
  iki bağımsız temiz klonda sabit toolchain, `--remap-path-prefix` ve commit
  zamanı `SOURCE_DATE_EPOCH` ile bayt-bayt eş üretilir; eşit değilse artefakt
  yoktur. Çıktı SHA256SUMS, SPDX 3.0.1 SBOM (`Cargo.lock` bağımlılıkları),
  SLSA v1 provenance ve `zee-surum-imza-v1` Ed25519 imzası taşır;
  `surum-adayi` workflow'u `v*` etiketinde koşar. Dil davranışı değişmedi.

- **Dogfood korpusu** (K-172, ADR-067): `dogfood/` altındaki her `.dil`
  kaynağı ürün, K-işi/dilimi, kip ve exact çıktı/tanıyla manifestte; ilk 10
  vaka legacy panel'nın F007/F012/F030/F032 sürtünmelerinin reddedilen biçimini ve
  mevcut dildeki çözümünü ürün politikasıyla CI'da koşar. X-Zee-CSRF/çoklu
  Content-Type ve `__Host-` çerez nitelikleri gerçek adaptör testleriyle
  kanıtlandı (GB-020/GB-021 kapandı). Dil davranışı değişmedi.

- **Birleşik güvenlik sürüm kapısı** (K-170, ADR-066, SECURITY.md): K-105'ten
  K-176'ya 15 kapalı güvenlik bulgusu, 4 kabul edilen sınır ve 3 açık düşük/orta
  test boşluğu (ikisi K-172 ile kapandı) ardışık `GB-NNN` kaydında; açık kritik/yüksek bulgu CI'ı ve
  etiketi durdurur. `scripts/guvenlik-kapisi.sh --surekli` tedarik
  workflow'unda; `--surum-adayi` exact HEAD RC fuzz kanıtı, clippy ve tam test
  ister. İçerik güvenliği (multipart/antivirüs yok) GB-019 kabul kaydıdır.

- **Spec maddesi drift kapısı** (K-171, ADR-065): `spec/` altındaki 169
  normatif madde (ZORUNLU/YASAK/TANIMLI/AÇIK) parmak-izi kimliğiyle exact
  test işlevine bağlandı; 151 kanıtlı, 16 gerekçeli kısmi ve 2 açık madde
  `docs/spec-drift-raporu.md` içinde görünür. Metni değişen madde, kayıp test
  işlevi ve bayat rapor CI'ı durdurur. Dil davranışı değişmedi.

- **Uyumluluk ve deprecation politikası** (K-167, RFC-0028/ADR-064/spec-27):
  Kalıp kelimeleri, koşul yüklemleri, CLI komutları, `proje.kilit`/ZEP/yayın
  zarfı biçimleri, morfoloji/IO/eşzamanlılık profilleri, WASM ABI, Rust
  `api::v1` ve tanı şeması tek envanterde giriş sürümüyle donduruldu.
  Kaldırma yalnız ardışık `DEP-NNN` kaydı, bir alt sürüm serisi süre ve göç
  yoluyla olur; kaldırılan kelime mezar taşı kalır. Çalışma ağacı artık
  `0.8.0-dev` kimliği taşır (`dil sürüm`, LSP ve SBOM). **Kaldırılan:**
  internal `dil::tedarik` cephesi (DEP-004; göç `dil::artefakt_dogrulama`,
  desteklenen yol `dil::api::v1`). Zee kaynak programları etkilenmez.

- **Kritik işlev bölünmesi ve yerel kapı turu** (K-177, ADR-041): Uzak CI
  görmemiş 126 commit için bütün kapılar yerelde koşuldu; yalnız işlev eğilim
  kapısı kırıktı. Web host'un `istek_al` işlevi başlık okuma, gövde zarfı,
  akışlı gövde ve kimlik/oturum/oran yardımcılarına; PostgreSQL migration
  uygulaması dosya tarama ve DB uygulamaya bölündü. HTTP davranışı, tanılar
  ve dil semantiği değişmedi; eğilim tabanı K-177 incelemesiyle yenilendi.

- **Sabit HTTP durumlu yanıt ve K-163 kapanışı** (K-163/F032, ADR-063,
  RFC-0015/spec-11): Rota artık `<ifade> yanıtını <100..599 literal>
  durumuyla gönder` diyebilir; değişken/aralık dışı durum S037'dir ve eski
  yanıt 200 kalır. legacy panel gerçek TLS PostgreSQL kapanınca aynı worker'da
  readiness 503/liveness 200, backend dönüşünde readiness 200 verdi; eski
  bulunamayan/taslak içerik 200 workaround'u 404 ile emekli edildi. Ürün 1037
  Zee LOC/5 modül/12 teste ulaştı. Gerçek workspace LSP full-change p95
  41,416 ms; 10 dogfood commit'inde dokunulan dosya medyanı 5,5'tir. Exact
  ürün kanıtı `bb8e1ac`; K-163/V1-P0-36 kapalıdır.

- **PostgreSQL production TLS ve sınırlı havuz** (K-163/F031,
  ADR-062/spec-25): Proje manifesti secretsiz kanonik DNS/IP hedefi taşır;
  URL exact eşleşir, `hostaddr` ve örtük `prefer` reddedilir. `sslmode=require`
  yalnız bağlantı değişkenine bağlı PEM CA'yı güvenilir sayar, sistem köklerini
  kapatır, hostname ve en az TLS 1.2 doğrular. Worker başına 4 bağlantı, 2 sn
  checkout, 30 sn idle, 300 sn lifetime hedefi + en çok 30 sn bakım çevrimi ve
  checkout sağlık kontrolü vardır.
  Gerçek PG16.11 deneyi doğru CA/hostname, iki olumsuz sertifika vakası,
  exhaustion, stale replacement, idle/lifetime ve shutdown sınırlarını geçti.
  Managed-provider rotasyonu ile çok-worker toplam bütçe tatbikatı açık kalır.
  Exact ürün saha kaydı `977cd2a` commit'indedir.
  Ana+fuzz lock'ları aynı zincire güncellendi; 163 paketlik iki vendor üretimi
  `6adafc91…9456e` özetiyle eş ve boş Cargo home offline derlemesi yeşildir.

- **Akışlı binary upload ve dosya yaşam döngüsü** (K-163/F030,
  RFC-0027/ADR-061/spec-26): Native web adaptörü exact
  `application/octet-stream` gövdesini 16 MiB sınırında belleğe toplamadan
  `0600` temp dosyaya akıtır; SHA-256 ve boyutu aynı geçişte üretir. Yeni
  `atomik taşımayı dene`, `silmeyi dene`, `dosyaları listelemeyi dene` ve
  `sha256 özetini almayı dene` yüzeyleri beklenen arızayı C013 `Hata` değeriyle
  taşır, capability ve IO trace/replay sınırını korur. legacy panel'nın 970 LOC/4
  modül/10 test ürünü gerçek PostgreSQL 16.11 üzerinde normal upload→ready→
  delete akışını ve temp/metadata/rename/tombstone kesmelerinden restart
  yakınsamasını kanıtladı. Multipart, antivirüs ve nesne deposu hâlâ açık
  kapsamdadır; production TLS/pool F031 ile ayrıca kapandı.

- **Dosya yazma arızasında web worker survival** (K-163/F029): legacy panel medya +
  metadata protokolündeki gerçek dizin çakışması C013'ün yalnız isteği değil
  bütün worker'ı sonlandırdığını gösterdi. Web adaptörü artık C013'ü ayrıntı
  sızdırmayan 503'e dönüştürür, başarısız yazımı otomatik tekrarlamaz ve sonraki
  isteği kabul eder; CLI C013'ü korur. İlk ürün reproducer'ı `legacy-panel`
  `b3cee9a` commit'indedir. Binary upload, hash, fiziksel silme/orphan tarama ve
  production TLS/pool bu dilimde açık kanıttı ve F031 ile kapandı. Final gerçek koşuda C013 503 verdi,
  aynı worker sağlık isteğini kabul etti, metadata `hatalı`ya uzlaştırıldı;
  finalize reddi ise process restartından sonra `hazır` oldu. Exact sonuç ve
  temizlik ürünün `29d30c8` commit'indedir.

- **WASM/native bağımlılık sınırı:** Playground WASM hedefi native
  yayın/artefakt imzalama modüllerini artık derleme grafiğine almaz. Paket
  grafiğinin davranışsız modeli WASM'da serde gerektirmeden korunur; gerçek
  `wasm32-unknown-unknown` kapısı native-only bağımlılıklardan ayrıdır.

- **Yerel PostgreSQL dogfood yüzeyi** (K-163, RFC-0026/ADR-060/spec-25):
  Proje sırrı kaynakta tutmadan exact loopback hedef ve ortam değişkeni adı
  bildirir. Okuma/değiştirme extended-query TEXT parametrelerini SQL'den ayrı
  bind eder; C025 Hata değeri SQLSTATE/constraint/tabloyu korur. Değişiklikler
  eylem transaction/savepoint'ine, dil göçür ise advisory lock ve değişmez
  SHA-256 migration geçmişine bağlıdır. Gerçek PostgreSQL 16.11 ürün provası
  apply→skip→hash reddi, injection-benzeri değer, 23505 ve rollback'i geçti.
  Çalışan ürün kanıtı `legacy-panel` deposundaki `a393128` commit'indedir.
  Bu ilk kanıt yalnız localhost sslmode=disable profilidir; production
  TLS/pool sözü F031/ADR-062 ile sonradan eklenmiştir.

- **İlk PostgreSQL dayanıklılık kırılma noktası** (K-163): `43d04fc` ürün
  commit'inde PostgreSQL backend'i gerçek koşuda sonlandırıldı. Hiç kurulamayan
  bağlantı kapasite geri gelince süreç içinde iyileşirken öldürülmüş canlı
  client yeniden bağlanmıyordu. Ardındaki correctness değişikliği transaction
  dışı salt okumada kapalı client'ı atıp tek reconnect + tek SELECT tekrarı
  yapar; aynı PostgreSQL 16.11 provası process restart olmadan başarıya döndü.
  Exact PID/süre/temizlik ve negatif write kanıtı `78cce11` ürün commit'indedir.
  Transaction içi okuma, SQL reddi, write ve COMMIT tekrar edilmez; COMMIT
  bağlantı kaybı “sonuç belirsiz” olarak raporlanır. Write olumsuzu satır
  üretmedi fakat C021 ile süreci sonlandırdı. F027 write-path availability'yi,
  F028 iki uçlu COMMIT-kaybı enjeksiyonunu kapattı; gerçek pool F031'de kapandı.
  492 LOC maintenance tabanı 1000+ satır karşılaştırması için kaydedildi.

- **Write bağlantı kaybında worker survival** (K-163/F027): Web isteğindeki
  C021 transaction-boundary hatası artık istek taslağını geri alıp 503 üretir;
  PostgreSQL client'ı yeniden kullanılmaz ve worker sonraki isteği kabul eder.
  Gerçek backend-kill provasında başarısız write otomatik tekrar edilmedi, satır
  sayısı 0 kaldı; sonraki GET yeni backend PID'sine bağlandı ve sonraki bağımsız
  write 303 ile tek satır üretti. Exact saha kaydı `00a659a` ürün commit'indedir.
  Wire-level COMMIT ambiguity enjeksiyonu F028 ile kapandı.

- **COMMIT sonucu belirsiz sınıfı ve gerçek iki-uç provası** (K-163/F028):
  PostgreSQL `db.commit_unknown` verisi, yorumlayıcıdaki tipli transaction
  hatası ve kullanıcıya açık C027 aynı anlamı uçtan uca taşır. Web adaptörü
  “otomatik tekrar yok; uzlaştırma gerekli” 503'ü verir, worker yaşar; CLI
  C027'yi korur. Wire proxy COMMIT'i DB'ye iletmeden kestiğinde 0, COMMIT
  uygulanıp ReadyForQuery yanıtı yutulduğunda 1 satır gözledi; iki durumda da
  aynı 503 çıktı ve retry olmadı. Sonraki bağlantıda iş anahtarıyla uzlaştırma
  ve UNIQUE altında aynı anahtarlı bilinçli tekrar kayıt sayısını 1'de tuttu.
  Exact ürün kanıtı `8a12848` commit'indedir.
  Genel idempotency servisi hâlâ açık kapsamdadır; production TLS/pool F031'de kapandı.
  PostgreSQL geçişli bağımlılık kapanışı fuzz aracının ayrı Cargo.lock'una da
  işlendi; iki `cargo deny --locked` grafiği yeniden yeşildir.

- **Dogfood kanıt referans bütünlüğü** (B-073): Append-only ürün kaydı tekil
  slug, repo içi kanıt kökü, exact harici ürün commit'i ve durum taşır. CORE
  FREEZE koruğu artık dogfood değişikliğinin kayıtlı etkin ürüne, gerçek K-işine,
  ürün kökü altındaki Zee dosyasına ve ilgili karar belgesine bağlı olduğunu
  doğrular. Geçici Git testi kayıtsız ürün/iş, kök dışı dosya ve alakasız karar
  kaçışlarını reddeder. Reproducer'ın semantik ilgisi insan review'undadır.

- **İlk gerçek ürün dogfood'u başladı** (K-163): legacy panel/legacy Next.js yönetim paneli için temiz
  `codex/k-163-legacy-panel` dalındaki `43171b9 → cef5ae3`, 495 satırlık üç
  Zee dikey dilimini kurdu. Duyuru, Argon2id yönetici oturumu/rol, CSRF CRUD,
  JSON site ayarları ve slug doğrulamalı taslak/yayında sayfa yaşam döngüsü
  7/7 hermetik testten ve gerçek TCP içerik+ayar+sayfa provasından geçti. İlk
  ürün sürtünmeleri ayrıca kaydedildi: P011 doğru çözüme götürdü; morfoloji ve
  zincirleme ergonomisi izleniyor; son kayıt silmede kaybolan boş CSV başlığı
  mevcut dille kapatılıp teste alındı. Dördüncü dilimde yerel PostgreSQL ve
  migration kanıtı da üretildi. Medya F030, production TLS/pool F031 ile
  kapandı; F032 organik 1000+ LOC bakım skor kartını ve readiness/liveness
  ayrımını kapatarak K-163'ü tamamladı.

- **Executable CORE FREEZE** (K-160A, ADR-059): Yazılı politika artık her
  `compiler/src` commit'ini exact freeze sınıfına zorlayan CI kapısıdır.
  Semantic feature yalnız dogfood/security/correctness olabilir;
  `dogfood-change` ürün, K-işi, reproducer, etkilenen proje, minimalite ve
  ADR/spec/RFC'nin tamamını ister. Maintenance sınıfıyla kaçış ve geçmiş beyan
  yeniden yazımı geçici Git depo testinde reddedilir. Kapanış denetiminde
  bulunan üç Clippy borcu davranış değiştirmeyen adlandırılmış istek tipleri ve
  açık filter/map zinciriyle temizlendi. B-071 kapandı.

- **Paket sahipliği ve CORE FREEZE** (K-160, ADR-059): Davranışsız
  `paket_modeli`, bağımlılık resolver'ı, registry protokol/taşıması,
  `artefakt_dogrulama` güveni ve `yayin` orkestrasyonu fiziksel olarak ayrıldı.
  Registry artefaktı doğrulamaya devreder; resolver taşıma ve imza ayrıntısını
  bilmez. Son C001 kaldırıldı; production SCC ve izin sayısı sıfırdır. B-070
  kapandı. Yeni compiler özelliği gerçek dogfood ihtiyacı kanıtlanmadıkça
  varsayılan olarak reddedilir.

- **Sürümlü Rust public facade'ı** (K-159, ADR-058): Desteklenen gömme
  sözleşmesi `dil::api::v1` altında exact allowlist'tir. Kök legacy modüller
  internal sınıflanır; smoke ve sızıntı kapısı yeni export'u bilinçli inceleme
  olmadan reddeder. Breaking/minor/patch ve yan yana v2 göç politikası yazılıdır.
  B-069 kapandı.

- **Gerçek test blast radius'u** (K-158, ADR-057): Faz matrisi v2, tekil
  birincil sahipliği korurken kritik test seçicilerine isteğe bağlı çoklu
  `ek_kapsam` bağlar. Geçersiz metadata fail-closed reddedilir; kanonik belge
  ve dinamik CI raporu birincil grupları, çapraz gerçek kanıtı ve mimari aşağı
  akışı ayrı gösterir. B-068 kapandı; sırada K-159 public facade vardır.

- **Uzun fuzz RC kapısı** (K-157, ADR-056): Dört bağımsız hedef haftalık ve
  elle tetiklenen işte 60'ar dakika explicit AddressSanitizer altında koşar;
  log, sonuç, crash ve provenance'lı korpus 90 gün saklanır. İlk exact taban
  dört hedefte 30'ar dakika, toplam 136.789.564 yürütme, sıfır crash/timeout/
  sanitizer bulgusu ve 3/3 seçili Miri testiyle geçti. B-067 kapandı.

- **Cache dışı fuzz korpus kalıcılığı** (K-156, ADR-055): Dört gecelik hedefin
  koşu sonu coverage korpusu artık başarılı/başarısız her koşuda 90 günlük
  ayrı artefakttır. Manifest kaynak commit, run/attempt, sabit toolchain ve
  cargo-fuzz sürümüyle her seed'in göreli yolu+SHA-256 özetini taşır. Linux ve
  macOS uyumlu doğrulayıcı değiştirilmiş/ağaçtan kopmuş artefaktı reddeder;
  kalıcı kaynak seed'i `cmin`, stable replay ve review ister. B-066 kapandı.

- **Strict form URL kodlaması** (K-176,
  ADR-054): Sorgu ve form alanlarının adı/değeri artık tam iki hexadecimal
  haneli `%xx` ve çözüm sonrasında exact UTF-8 ister. Eksik/kuralsız kaçış ile
  geçersiz UTF-8 rota çalışmadan deterministik 400 üretir; kayıplı dönüşüm
  kaldırıldı. Hedefli web testi ve `web` kipli kalıcı semantic fixture,
  `32247c7…` exact uygulama SHA'sını değişiklik beyanıyla eşleştirir; B-065
  kapandı.

- **Semantic regresyon provenance zinciri** (K-155, ADR-052): 17 tarihsel
  vaka `regression/v2.tsv` içinde gerçek tam `fixed_by`, kanıtlıysa
  `introduced_by` ve `guaranteed_since=0.8.0-dev` taşır. Eski introduced
  commit'ler reproducer olmadan tahmin edilmedi; açık `-` yalnız kanıtlı ata
  SHA'ya tek yönlü zenginleştirilebilir. Manifest testi commit varlığı ve ata
  yönünü ve Git koruğu v1→v2 soy ağacını denetler. K-155A/ADR-053 ilk
  başlık-regex kapısını kaldırdı: `1c73298…` sonrasındaki her compiler kaynak
  commit'i mesajından bağımsız semantic sınıf, kanıt ve gerekçe taşır;
  `semantic-bugfix` exact fixture ister. B-063/B-064 kapandı; grammar, runtime,
  tanı anlamı, RFC ve normatif spec değişmedi.

- **LSP tam-metin değişiklik ölçeği** (K-154, ADR-051): Ölçüm koşucusu artık
  açık `--lsp-olcek` kipinde 2.000/5.000/10.000/20.000 satır `didChange`
  p50/p95 eğrisini ve önceden belirlenmiş 250/500/1000 ms p95 çizgilerinin
  ilk aşımını raporlar; shared CI bu uzun gözlemi artefakta ekler. Mevcut yol
  tüm belgeyi değiştirip klonlar ve lexer/parser/resolver/checker/typed-HIR
  hattını bütünüyle yeniden kurar; incremental cache yoktur ve henüz
  optimizasyon yapılmadı. Exact temiz `59580cd…` uygulama commit'indeki 25
  örnekte 2k/5k/10k/20k p95 sırasıyla 167,281 ms / 1.081,746 ms /
  4.669,372 ms / 20.159,636 ms; 250/500/1000 ms eşiklerinin üçü de ilk kez
  5k'da aşılır. B-062 kapandı. Grammar, runtime, tanı, RFC ve normatif spec
  değişmedi.

- **Gerçek LSP process cold-start ölçümü** (K-153, ADR-050): Eski
  `lsp_soguk` gerçekte aynı süreç engine initialize'ıydı ve
  `lsp_engine_initialize` olarak düzeltildi. Yeni `lsp_process_cold_start`
  işletim sistemi process spawn'ından başlar; piped stdio üzerinden çerçeveli
  initialize isteği ve tam capabilities yanıtına kadar ölçer. Gerçek
  `olcum`→`dillsp` entegrasyon testi Tier-1 faz matrisindedir, CI release
  ikilisini açık yolla verir. Exact temiz `a2693d6…` uygulama commit'indeki 25
  örnek process p50 1,557 ms/p95 1,997 ms; engine p50 542 ns/p95 625 ns
  tabanını verdi. B-061/V1-P1-13 kapandı.

- **Tekrarlanabilir benchmark provenance** (K-152, ADR-049): JSON ve tarihçe
  v2'ye yükseldi. Her kalıcı satır tam 40 haneli Git SHA, ayrı milestone,
  temiz çalışma ağacı, platform+OS, CPU, fiziksel RAM, Rust, release profili
  ve gerçek `sample_count`/`warmup_count`/örnekleme semantiğini taşır. Tarihçe
  HEAD'den farklı SHA veya kirli ağaçta üretilemez. K-148 sayıları değişmeden
  exact `df737f…` kaynak commit'ine göçtü; RSS satırı 1 örnek/0 ısınmalı tek
  süreç-tepe görüntüsüdür. Envanter 610 test, 96 numaralı belge ve 47 kabul
  ADR'dir; B-060 kapandı. Grammar, runtime, tanılar ve normatif spec değişmedi.

- **GitHub Actions immutable SHA pinleri** (K-151, ADR-048): `checkout`,
  `cache`, `upload-artifact` ve `rust-toolchain` kullanımlarının tamamı resmî
  ref'lerden doğrulanmış 40 haneli commit SHA'lara sabitlendi. Pin TSV'si
  workflow kullanımıyla birebir; hareketli/kısa/kayıt dışı ref fail-closed'dur.
  Haftalık Dependabot yalnız inceleme PR'ı açar, otomatik merge yoktur.
  Checkout credential saklamaz, token yetkisi `contents: read` ile sınırlıdır.
  Bir supply-chain regresyonuyla envanter 610 test, 95 numaralı belge ve 46
  kabul ADR'ye çıktı; B-059 kapandı. Dil davranışı ve normatif spec değişmedi.

- **Dependency cycle kapısı** (K-150/K-160, ADR-047/059): Production exact
  graph'ı sahipler-arası SCC için fail-closed denetlenir. Tanı↔kaynak
  bütçesi çevrimi bağımsız `tani_politikasi`; checker↔HIR çevrimi private
  `semantic_model` sahibiyle kırıldı. `cozumleyici::Tur` yolu uyumludur.
  K-160 son paket/registry/tedarik SCC'sini saf model, resolver, taşıma,
  verification ve yayın sahiplerine ayırdı; geçici C001 silindi. Yeni çevrim
  reddedilir; production SCC ve izin sayısı sıfırdır. B-058/B-070/V1-P0-33
  kapandı; grammar, runtime semantiği, tanılar ve normatif spec değişmedi.

- **Production katman yönü fail-closed** (K-149, ADR-046): Bütün production
  Rust ağacı 35 üst sahip ve on katmana ayrıldı. Sürümlü TSV her sahibin exact
  doğrudan bağımlılıklarını ve sorumluluğunu taşır; yeni/kayıp modül,
  eklenen/kaldırılan kenar ve izin dışı temel→adaptör yönü testte durur.
  Tarayıcı yorum/metin/test-only kodu ayırır, hedefe özgü production yollarını
  birleşik korur ve `crate`/`dil` kök takma adıyla graph gizlemeyi reddeder.
  İnceleme sırasında morfoloji→paket SHA-256 ve tedarik→runtime Gregoryen
  takvim terslikleri ortak `guvenlik`/`zaman` temel sahiplerine taşındı; eski
  runtime tarih API'si yeniden dışa aktarımla uyumludur. Üç katman testi ve
  bir takvim regresyonuyla kaynak envanteri 607 test, 93 numaralı belge ve 44
  kabul ADR'ye çıktı; B-057/V1-P0-32 kapandı. Dil sözdizimi, runtime
  semantiği, tanılar, RFC ve normatif spec değişmedi.

- **p50/p95 performans tarihçesi ve CI artefaktı** (K-148, ADR-045; K-152/
  ADR-049 provenance revizyonu): Eski altı
  iş yükü/tek medyan çıktısı; parse, resolver/checker+HIR kanıtı, tam
  kaynak→typed-HIR, runtime başlangıcı, 100 bin tur yürütme, LSP
  cold/open/change ve Unix tepe RSS olarak dokuz ayrı gözleme bölündü. İki
  ısınma+25 release turu ham örnek, min/max ve nearest-rank p50/p95 üretir.
  V2 JSON'u, Markdown raporu ve sürümlü TSV tarihçesi exact Git SHA,
  milestone, temiz ağaç, OS/CPU/RAM/Rust/release ve gerçek örnekleme bağlamını
  taşır; bozuk/yinelenen tarihçe fail-closed'dur.
  Linux CI sonucu summary ve 90 günlük indirilebilir artefakttır, gürültülü
  shared runner'da hard gate değildir. Eşik yalnız sabitlenmiş adanmış
  benchmark koşucusunda açık `--esik-yuzde` seçeneğiyle etkinleşir. Yedi
  koşucu birim testi ve bir mimari kablolama testiyle kaynak envanteri 603
  test, 92 numaralı belge ve 43 kabul ADR'ye çıktı; B-040/V1-P1-12 kapandı.
  Dil sözdizimi, çalışma semantiği, tanılar, RFC ve normatif spec değişmedi.

- **Sürümlü semantic regresyon korpusu** (K-147, ADR-044): Parser, checker,
  typed HIR, runtime, morphology, concurrency ve security için 17 tarihsel
  bug, `regression/` altında minimal `.dil` kaynaklarına indirildi. Sürümlü
  manifest her vakayı K-kimliği, birincil faz, çalışma kipi, kesin tanı spanı,
  program exit'i ve sıralı stdout ile bağlar. Ağaç birebirliği, 4 KiB/32 satır
  minimality sınırı ve gerçek faz gözlemleri tek veri-güdümlü testtedir;
  Git-tabanlı CI koruğu eski vaka+bug+yol üçlüsünün silinmesini engeller.
  K-146 raporuna ayrı 22. `Semantic regression` fazı eklendi. Typed-HIR
  runtime API'si çıkış kodunu kaybetmeden gözlenebilir oldu. B-039 kapandı;
  kaynak envanteri 595 test, 91 numaralı belge ve 42 kabul ADR'ye çıktı. Dil
  sözdizimi, tanı anlamları, RFC ve normatif spec değişmedi.

- **Faza özgü test matrisi** (K-146, ADR-043): Cargo'nun gerçekten derlediği
  lib/bin/integration/doctest envanteri 21 birincil faza tam sahipletildi.
  Sahipsiz veya yinelenen test, boş seçici, kayıp regression/fuzz/conformance
  yolu ve bayat matris fail-closed'dur. Linux, macOS ve Windows her biri kendi
  `cfg` envanterini faz faz çalıştırıp count, pass/fail/ignored ve duvar
  süresini job summary ile indirilebilir Markdown artefaktına yazar. Süre
  correctness/performance eşiği değildir; performans trendi B-040'ta kalır.
  Altı koşucu birim testi ve CI kablolama regresyonuyla kaynak envanteri 592
  test ve 41 kabul ADR'ye çıktı; B-038 kapandı. Dil semantiği, tanılar, RFC ve
  normatif spec değişmedi.

- **Kanonik Rust biçim kapısı** (K-145, ADR-042): 53 dosyada kalan 349
  `rustfmt` fark bloğu tek, davranışsız toplu dilimde temizlendi. Rust 1.93.1
  araç zinciri `rustfmt` bileşenini açıkça sabitler; üç platformlu CI artık
  `cargo fmt --all -- --check` ile yeni biçim borcunu reddeder. Fiziksel faz
  bütçeleri kanonik satır ölçüsüne, K-144 eğilim tabanı 49 kritik işleve bir
  kez yeniden alındı. Dil semantiği, tanılar, RFC ve normatif spec değişmedi;
  B-037 kapandı.

- **Kritik işlev büyüme/karmaşıklık eğilimi** (K-144, ADR-041): Sabit
  Rust/Clippy zinciri üretim `lib` ve `dil` ikilisindeki 48 kritik işlevi
  incelenmiş TSV tabanına bağlar. 80 satır veya 12 bilişsel karmaşıklık yalnız
  izlemeye giriş; satırda tabanın %10'u (+8..+24), karmaşıklıkta %20'si
  (+2..+5) gözden geçirme payıdır. Yeni/kayıp kritik işlev, pay aşımı veya
  bayat [eğilim raporu](islev-egilimi.md) Ubuntu CI'ı fail-closed durdurur;
  kaynak içi `allow`, `--force-warn` kapısını geçemez. Beş ölçüm/kimlik/eşik
  birim testi ve bir mimari kablolama testiyle envanter 585 test ve 39 kabul
  ADR'ye çıktı; B-035 kapandı. Dil semantiği, kullanıcı tanısı ve normatif
  spec değişmedi.

- **Temiz kaynak arşivi:** Paylaşım paketi artık çalışma klasöründen değil,
  yalnız commit edilmiş `HEAD` içeriğini alan `git archive` tabanlı
  `scripts/temiz-kaynak-arsivi.sh` kapısından üretilir. Build hedefleri, fuzz
  ikilileri, profiler çıktıları, Finder metadatası ve yerel ZIP'ler kök ignore
  politikasında açıkça dışarıdadır; kalıcı fuzz korpusu korunur. Sabit commit
  zamanı, arşiv içi dosya SHA-256 manifesti ve ZIP yan özeti aynı `HEAD` için
  byte-byte tekrar üretim ve bağımsız bütünlük denetimi sağlar.

- **Ortak production web durumu ve worker modeli**
  (K-137, RFC-0017/ADR-034/spec-12): `--web-proxy` oturum, revoke, expiry ve
  endpoint/CSRF/Argon2id oran pencerelerini proje kökündeki
  `.zee/web-durumu-v1.json` kalıcı deposunda süreçler arası atomik tutar.
  Proxy kimliği yalnız proxy'nin yeniden kurduğu tek-hop `Forwarded`
  başlığındaki kanonik IP'dir; XFF kimlik değildir. V1 process başına tek
  worker'dır; `--web-worker-port` ile aynı kaynağı çalıştıran N ayrı süreç
  reverse proxy arkasında aynı depoyu paylaşır. İki gerçek CLI sürecinde
  login, worker geçişi, restart, çapraz logout ve iki sürece dağıtılmış altıncı
  yanlış parola denemesinin Argon2id öncesi 429 olması kanıtlıdır. Bozuk
  depo/symlink/kapasite hatası fail-closed 503'tür. Envanter 547 test ve 32
  kabul ADR'ye çıktı; B-046 kapandı.

- **Protokol-kesin LSP JSON-RPC** (K-138, ADR-035/spec-24): Elle yazılmış
  JSON parser'ı RFC 8259 sayı durum makinesini kullanır; doğrulanmış sayı
  lexeme'ini `f64`'e çevirmeden kayıpsız saklar. Baştaki sıfır, eksik
  kesir/üs, `NaN/Infinity` ve çözülmüş adı yinelenen nesne alanı reddedilir.
  UTF-8/sözdizimi `-32700`, bozuk tek-nesne zarf `-32600`, bilinmeyen yöntem
  `-32601`, bozuk yöntem parametresi `-32602` üretir; kimliksiz bildirim
  response almaz. Geçerli çok büyük/kesirli `id` aynı lexeme ile döner ve tam
  okunmuş UTF-8 dışı gövde sunucuyu düşürmez. Ayrıştırıcı 300 satır bütçeli
  `lsp/json.rs` sahibine ayrıldı. Sayı differential, escaped duplicate,
  standart hata/notification, ardışık framing ve mimari regresyonlarıyla
  envanter 556 test ve
  33 kabul ADR'ye çıktı; B-051 kapandı.

- **Tek kanonik web proxy origin'i** (K-139, ADR-036/spec-12): CLI'a özel
  `GuvenliOrigin` parser'ı kaldırıldı. `--web-proxy`, `Host`, tek-hop
  `Forwarded host` ve unsafe `Origin`, outbound allowlist ile aynı
  `AgHedefi` DNS/IPv6/port kimliğine ayrıştırılır. Varsayılan HTTPS `:443` ve
  DNS harf farkı kanoniklenir; geçersiz etiket/IPv6/port, yol, sorgu,
  kullanıcı bilgisi ve HTTP fail-closed reddedilir. Production listener sabit
  `127.0.0.1`e bind eder ve kabul edilen socket peer'ini ayrıca loopback olarak
  doğrular. Origin olumluları/olumsuzları ve mimari drift koruğuyla envanter
  558 test ve 34 kabul ADR'ye çıktı; B-052 kapandı.

- **Byte tabanlı HTTP/1.x istek sınırı** (K-140, ADR-037/spec-11/12/24):
  Socket başlığı metne çevrilmeden CRLF, request-line, header adı/değeri ve
  framing olarak doğrulanır. Yalnız origin-form ve HTTP/1.0/1.1 kabul edilir;
  bare-LF/CR, obs-fold, NUL, absolute/authority/asterisk-form, fragment,
  Transfer-Encoding, duplicate/kuralsız Content-Length, fazla/eksik veya
  UTF-8 dışı gövde fail-closed'dur. Gövde tahsisi ancak CL 64 KiB sınırından
  geçince yapılır; kayıplı UTF-8 kaldırılmıştır. Yedi protokol ve mimari
  regresyon, beş kalıcı fuzz seed'i ve ayrı ham-byte libFuzzer hedefiyle
  envanter 566 test ve 35 kabul ADR'ye çıktı; B-053 kapandı.

- **Rust tedarik zinciri ve gerçek offline vendor kapısı**
  (K-141, ADR-038): Compiler ve fuzz bağımlılık grafikleri sabit
  `cargo-deny 0.20.2` ile push/PR ve günlük takvimde güncel RustSec, izinli
  SPDX, duplicate/wildcard ve yalnız crates.io kaynak politikasından geçer.
  Advisory ignore boştur; iki exact major-geçiş istisnası teknik gerekçelidir.
  CI'daki kilitsiz fallback kaldırıldı ve bütün Cargo komutları `--locked`
  oldu. İki lock'un ortak vendor ağacı iki kez üretilip sıralı yol+dosya
  SHA-256 manifestiyle eşitlenir; sonra boş Cargo home'da compiler ve fuzz
  gerçekten offline derlenir. Dört statik regresyonla envanter 570 test ve 36
  kabul ADR'ye çıktı; B-054 kapandı. `publish = false`, ürün lisansı seçilene
  kadar yanlışlıkla crates.io yayınına izin vermez; bağımlılık lisans listesi
  Zee'nin lisansı değildir.

- **Playground ön-tahsis girdi bütçesi** (K-143, ADR-040): Merkezî kaynak
  profili playground kaynağını 8 MiB, soru girdisini 1 MiB ve 4.096 satırla
  sınırlar. Native köprü byte/satır boyunu sahipli `Vec<String>` öncesinde;
  ABI v3 byte boyunu kayıtlı tamponu kopyalamadan reddeder. Tarayıcı limitleri
  WASM'den okur, UTF-8 boyunu ara byte dizisi kurmadan hesaplar ve
  `TextEncoder.encodeInto` ile doğrudan exact tampona yazar. Sınır/bir-fazlası
  native ve gerçek wasm32 Node testleri, kaynak+soru kipli beş kalıcı seed
  fuzzer'ı, 61 saniyede 1.709.869 çağrılık kampanya ve allocation-order mimari
  kapısıyla envanter 579 test ve 38 kabul ADR'ye çıktı; B-056/V1-P1-11
  kapandı. ABI v2 hostu v3 modülle bilinçli uyumsuzdur; depodaki tek dosyalık
  playground yeniden üretilmiştir.

- **Sürümlü ve hasım hosta dayanıklı WASM C ABI** (K-142, ADR-039): Eski
  kayıt dışı `slice/Vec::from_raw_parts` köprüsü kaldırıldı. ABI v2 yalnız
  modülün ayırdığı başlangıç pointer'ı ile exact boyu sahipli kopyaya alır;
  null/iç/yabancı pointer, taşkın boy, sonuç tamponunu girdi sayma ve geçersiz
  UTF-8 çekirdekten önce görünür hata olur. Sonuç toplamı ayrı kayıttan
  sorgulanır; yanlış veya çift bırakma allocator durumunu değiştirmez.
  Playground şablonu sürümü, linear-memory zarfını, uzunluk önekini ve strict
  UTF-8'i doğrulayıp bütün tamponları `finally` içinde bırakır. Beş yeni
  regresyon, dört byte seed, gecelik ayrı fuzz işi, gerçek wasm32 Node host
  round-trip'i ve 1.745.134 çağrılık ilk kampanyayla envanter 575 test ve 37
  kabul ADR'ye çıktı; B-055/V1-P1-10 kapandı. Bu v2 sahiplik tabanı K-143'ün
  ABI v3 ön-tahsis bütçesiyle genişletildi.

- **Normatif otorite ve v1 kapıları** (K-081, ADR-010): geçerli dilin kesin
  davranışını spec anlatır; RFC değişikliği yetkilendirir ama spec+conformance
  testi aynı değişiklikte güncellenmeden yürürlüğe girmez. Kaynak denetimli
  [v1.0 sürüm kapıları](v1-surum-kapilari.md) bağlayıcıdır. RFC-0006 ve
  RFC-0011 güncel gerçeklemeyle uzlaştırıldı; RFC-0015 production web/eylem
  sınırını taslağa aldı.
- **Deneysel web korkuluğu** (K-082): gerçek TCP sunucusu artık sıradan
  `dil çalıştır` ile açılmaz; yalnız açık `--deneysel-web` opt-in'i ve görünür
  production uyarısıyla localhost'ta çalışır. Panel örnekleri eğitim demosu
  olarak yeniden etiketlendi; giriş/kaydet/sil/çıkış durum değişiklikleri POST
  kontrolüne alındı. GET ile silmeme regression testidir.
- **Açık işlem imzası** (K-083): başlangıç için `sayıyı al` aynen kalır;
  public/paket API'si `sayıyı Ondalık olarak al` yazabilir. Açık gövde hiç
  çağrılmasa da denetlenir, imza çağrıyla değişmez. Liste/sözlük/Seçenek/Sonuç
  ve yapı tür yazımları desteklenir; TamSayı→Ondalık runtime değeri de
  genişler. T037/T038, golden 33 ve çağrı sırası permütasyonlarıyla 270 test.
- **Atomik kalıcı dosya** (K-084, RFC-0016): `dosyasına ... yaz/ekle`
  aynı klasörde geçici dosya + disk eşzamanlama + atomik replace kullanır.
  Unix `flock` / Windows `LockFileEx` süreç kilidi iki yazarın
  güncellemesini korur; ani süreç sonu kilidi bırakır. Biçimleyici, paket
  bildirimi ve `proje.kilit` tek-dosya yazmaları da aynı çekirdeğe taşındı.
  Hata enjeksiyonu, eşzamanlı okuyucu ve iki bağımsız CLI yazarıyla 276 test.
- **Gerçek son tarih iptali** (K-085, RFC-0011/spec-09): `içinde` artık
  gövdeyi bitirip geç kaldığını sonradan söylemez. Mutlak deadline
  blok/işlem/döngü sınırlarında denetlenir; `bekle` kalan süreye kırpılır,
  HTTP bağlantı/yazma/okuma tek bütçeyi kullanır. İç içe bloklarda yalnız
  deadline sahibi `yetişmezse` kolu çalışır; iptal sonrası yan etki yoktur.
  Ç001 iç nöbetçisiyle 123 katalog kodu ve toplam 279 test; playground'da
  ardışık sanal beklemeler de aynı son tarih anlamını taşır.
- **Tam public işlem sözleşmesi** (K-086, spec-10): yerel başlangıç
  işlemlerinde `sayıyı al` çıkarımı korunur; birim/paket işlemleri bütün
  parametrelerini `<ad> <Tür> olarak al` ve dönüşünü `<Tür> döndürür` ya da
  `değer döndürmez` ile açıkça bildirir. Dönüş türü gövdeyle ve bütün akış
  yollarıyla kanıtlanır (T039–T042). v1 public modeli bilinçli monomorfik
  kaynak ABI'sidir; kırıcı semver sınırı spec'te sabittir. Standart kitaplık
  bu sözleşmeye geçirildi; `liste_araclari` somut Ondalık ABI'si taşır,
  TamSayı listeleri çağrıda genişler ve uç sonuçları da `71,0` gibi Ondalık
  döner. Liste/özyineleme/çağrı sırası ve gerçek paket
  olumsuzuyla ve örtük yeniden-dışa-açma yasağıyla toplam 289 test, 127
  katalog kodu. V1-P0-01 kapandı.
- **Uygulama eylemi ve yöntemli web adaptörü** (K-087, RFC-0015/spec-11):
  açık imzalı `eylem` aynı çağrı sözdizimiyle web/CLI/görev/test bağlamında
  kullanılır; HTTP yanıtı/çerezi ve geri alınamayan ekran/girdi/donanım etkisi
  taşıyamaz. GET/HEAD'in doğrudan ve çağrı grafiğindeki dolaylı yazması T045,
  rota içi uygulama yazması T046'dır. Açık GET/HEAD/POST/PUT/PATCH/DELETE,
  404/405, 64 KiB+100 alan için 413 ve 30 saniye için 504 gerçeklendi. Her
  eylem çalışma hatası ya da başarısız Sonuçta geri alınan iç içe dosya
  savepoint'i taşır; IO desteği yoksa C021 ile fail-closed davranır. Gerçek TCP
  HEAD gövdesini bastırır. Geri alma, araya giren başka yazarın verisini
  ezmek yerine C021 verir. Hermetik ve gerçek CLI geri alma kanıtlarıyla 304
  test ve 134 katalog kodunda V1-P0-02
  kapandı. Çok-dosyalı süreç-çökmesi atomikliği bu sözün parçası değildir.
- **Production web güvenlik profili** (K-088, RFC-0017/spec-12): unsafe rota
  ilk satırda public/oturum/rol politikasını açıklar (T049/T050), zorunlu
  alanlar 400 ve otomatik synchronizer CSRF 403 kapısından geçer. Native
  runtime 256 bit OS CSPRNG belirteç üretir, oturum kimliğinin yalnız SHA-256
  özetini sunucuda tutar; girişte session+CSRF rotation, 30 dakika ömür,
  sunucu rolü ve logout revoke vardır. `dil parola-özeti` Argon2id PHC üretir.
  `--web-proxy https://host` loopback'teki HTTPS proxy için Host/proto/Origin
  doğrular; `__Host-` Secure+HttpOnly+SameSite=Lax çerez, HSTS/CSP ve CRLF/
  request-smuggling korkuluklarını uygular. 321 test ve 138 katalog koduyla
  V1-P0-03 kapandı.
- **Sürümlü morfoloji profili** (K-089, RFC-0018/spec-13): çözümleyici ve
  LSP'nin ayrı ek listeleri `zee-tr-1` tek kaynağında birleşti. İyelik ayrı
  soyut kimlikle iki katmanlı üretilir; düzenli kök×bütün tek/iki katman
  `üret→çöz` property'leri, ters ses değişimi ve A002 belirsizlik korpusu
  tablo snapshot'ını korur. Rename artık `fiyatıyla→elmasıyla` zincirini de
  giydirir. `proje.dil` profili sabitler (P011), `proje.kilit` v2 ana/paket
  profilini taşır; `dil morfoloji [kelime]` kararı görünür kılar. 333 test ve
  139 katalog koduyla V1-P1-02 kapandı.
- **Deterministik görev scheduler'ı** (K-090, RFC-0011/spec-14):
  `eşzamanlı olarak` görevleri artık kaynak sırasında bitiren sahte bir blok
  değildir; `hepsini bekle`, tek iş parçacıklı future scheduler'ında görevleri
  `bekle` noktalarında dönüşümlü ilerletir. Kaynak sırası bağlayıcıdır; 2 sn ve
  1 sn bekleyen görevler toplam 2 sn'de biter ve data race oluşmaz. İlk
  yönetilmemiş hata bekleyen kardeşleri sonraki yan etkileri başlamadan iptal
  eder; dış son tarih bütün görev ağacına yayılır. T051 her grubu aynı
  sözcüksel kapsamda tek join'e zorlar; T033 sonuç erişimini join sonrasına
  bırakır. Eylem transaction'ları savepoint sahipliği için atomik scheduler
  dilimidir. 343 test ve 140 katalog koduyla V1-P1-03 kapandı; çok çekirdekli
  paralellik v1 sözü değildir.
- **Yapılandırılmış Hata değeri** (K-091, RFC-0008/spec-15): `Sonuç<T>` hata
  tarafı artık kod, Türkçe mesaj, `Seçenek<Hata>` neden zinciri ve Metin
  sözlüğü verisi taşır. `hatanın kodu` `göre` ile eşlenir; neden `varsa` ile
  güvenle açılır; `hatanın json metni` bütün zinciri sabit anahtar sırasında
  verir. Eski `"..." hatasını döndür` `GENEL` koduyla aynı kullanıcı çıktısını
  korur; yerleşik denemeler kararlı kod üretir. S044/T052 olumsuzları,
  yeniden yayma ve geriye uyum regresyonlarıyla 350 test ve 142 katalog
  kodunda V1-P1-04 kapandı.
- **Keyfî hassasiyetli Ondalık** (K-092, RFC-0013/spec-16): ilk bootstrap'ın
  dokuz kesir hanesi ve i64/i128 katsayı sınırı kaldırıldı. Tek Ondalık türü
  keyfî uzunlukta katsayı+ölçek taşır; toplama/çıkarma/çarpma ve sonlu onluk
  bölüm tamdır. Sonsuz bölüm platformdan bağımsız 34 anlamlı haneye,
  yarımlar sıfırdan uzağa yuvarlanır. Uzun sabit ve negatif metin dönüşümü,
  büyük/küçük değer, exact `1/8`, `10/3` bağlamı, karşılaştırma, JSON/para ve
  i64 daraltma taşmasıyla 356 test yeşildir. S032 emekliye ayrıldı; katalog
  141 etkin + 1 ayrılmış kod taşır. Release ölçümünde 20 bin exact Ondalık
  toplaması 6,8 ms'dir; `BigInt` kapasite maliyeti ölçüm arşivinde görünürdür.
  V1-P1-01 kapandı.
- **Değer semantiği ve gezme imleci** (K-093, RFC-0019/spec-17): bütün
  kullanıcı değerleri derin kopyadır; gizli paylaşılan alias yoktur. Liste
  gezmesi öğeyi kopyalayıp turun sonunda aynı sıraya geri yazan değer-sonuç
  imlecidir; alan yazma ve yeniden bağlama aynı kalıcı sonucu verir. Gezilen
  kaynağı ekleme/silme/yeniden bağlama, sözlüğe yazma ve aynı kaynağı iç içe
  gezme T053 ile derlemede durur; doğal `sayılara` yüzeyi artık A002 yerine
  doğrudan bu tanıyı alır. Derin kopya, beş olumsuz ve 1–24 uzunluk property
  korpusuyla 360 test ve 142 etkin + 1 ayrılmış kod yeşildir. V1-P1-05'in
  makine tarafı tamamdır; gerçek çocuk/profesyonel usability sonucu gelmeden
  kapı dürüstçe açık kalır.
- **Tekrar üretilebilir paket yayını** (K-094, ADR-006/RFC-0020/spec-18):
  `dil anahtar üret` var olanı ezmeyen Unix 0600 Ed25519 yayıncı anahtarı ve
  yeni proje iskeletlerinde `*.zee-anahtar` Git dışlama koruması;
  `dil paketle` platform metadata'sı taşımayan sıralı `.zep`, SPDX 3.0.1
  JSON-LD SBOM, in-toto/SLSA v1 provenance ve üçünü ad+boyut+SHA-256 ile
  imzalayan `zee-yayin-v1` üretir. `SOURCE_DATE_EPOCH` ile dört dosya byte-byte
  yinelenir. İmza/paket/SBOM/provenance oynama, path traversal/fazladan byte,
  sembolik bağ ve yerel yol bağımlılığı fail-closed testlidir. P012 eklendi.
  Bu yayın öz-imzası tek başına registry güveni değildir; TUF tarzı eşik kök,
  targets/snapshot/timestamp, doğrulanmış cache, yanked ve duyuru tamamlanana
  kadar V1-P1-07 açık kalır. Doküman tazelik testiyle toplam 370 test yeşildir.
- **Registry metadata güven zinciri** (K-095, ADR-006/RFC-0020/spec-19): ağ
  dışı SHA-256 ile sabitlenen root, rol başına Ed25519 eşik, hem eski hem yeni
  root eşiğini isteyen ardışık rotasyon ve kanonik kapalı JSON zarfı çalışır.
  Tek güncelleme saatiyle timestamp→snapshot→targets sürüm/boyut/SHA-256
  bağları; kalıcı sürüm+aynı-sürüm-özeti rollback/equivocation koruması ve
  zincir tamamlanmadan ya da daha yeni sonuçtan sonra bayat sonuçla durumu
  uygulamayan transaction sınırı kuruldu. Exact
  hedef yayıncı yetkisi dört yayın dosyasını bağlar; yanked ve etkin kritik
  duyuru varsayılan reddedilir. Eşik/rotasyon, rollback/expiry, aynı sürümlü
  farklı içerik, mix-and-match, fast-forward zehirleme, kanonik/limit,
  bozuk kalıcı durum, RFC3339 takvim, yanlış yayıncı ve politika olumsuzlarıyla
  toplam 378 test;
  P013/P014 ile 144 etkin + 1 ayrılmış tanı yeşildir. Taşıma, kalıcı durum
  dosyası, doğrulanmış cache/offline ve CLI bitmeden V1-P1-07 açık kalır.
- **K-016 çağrı karar deneyi** (K-096, RFC-0006/spec-02): çalışan A yüzeyi
  nihai V1 kararı sayılmadan önce serbest üretim, kör A/B/C kartları, üç sıra
  grubuna dengeli dağıtım, çocuk/profesyonel alt grup eşikleri ve yedi teknik
  bağlam önden bağlandı. B güçlü çıkarsa ikinci çağrı sözdizimi eklenmeyecek;
  B-003/RFC-0021 expression grammar turuna dönülecek. Anonim katılımcı/özet
  şablonları ve kişisel veri koruması hazırlandı. Parser'ın eski tanım-sırası
  yorumu güncel ön-tarama/karşılıklı özyineleme gerçeğine düzeltildi. Dil
  yüzeyi değişmedi; 378 test tabanı korunuyor ve V1-P0-07 gerçek 10 çocuk +
  5 profesyonel sonucu gelene kadar açık kalıyor.
- **Katmanlı ifade grameri** (K-097, RFC-0021/spec-20/ADR-002): mevcut yüzey
  primary → erişim/postfix → çağrı → aritmetik → birleştirme → karşılaştırma
  → boolean güç sırasına ve tam bölge tüketimine bağlandı. `ile`/`ve` gibi
  bağlama göre ayrılan kelimelerin sahipliği, en uzun işlem adı, karışık
  `ve/veya` için S030, işlem-adı kuyruğunun postfix'i gölgelememesi, tam
  sıfır-argüman çağrısının korunması ve tanımsız katman birleşimi için
  fail-closed davranış normatifleşti. Böylece görünür `sayısı` işleminin
  `metnin sayısı` ifadesini yanlış S019'a çevirdiği çakışma, geçerli tam
  sıfır-argüman çağrılarını bozmadan kapandı. Yeni ifade özelliği katman,
  çakışma matrisi, AST/lowering,
  formatter ve olumlu/olumsuz conformance kanıtı olmadan parser'a dal
  ekleyemez. Sekiz bağımsız testle toplam 386 test yeşil; kullanıcı yüzeyi
  değişmeden V1-P0-08 kapandı. Fiziksel parser parçalama B-005/K-099'da
  tamamlandı.
- **Core AST intrinsic/yetkinlik sınırı** (K-098, ADR-011): HTTP, sensör,
  CSRF ve parola için dört alan-özel AST varyantı kaldırıldı. Mevcut Türkçe
  cümleler parser'da ad alanlı kararlı kimlik ve sıralı argüman taşıyan tek
  `Intrinsic` düğümüne indirilir. Tür imzası, gereken ağ/donanım/web oturumu/
  kriptografi yetkinliği ve statik etki merkezi kayıttadır; checker, etki
  çözümleyici ve runtime aynı kaydı tüketir. `kapı kapalıysa` ikinci intrinsic
  yerine genel olumsuzlamayı kullanır. Kimlik tekilliği, dört lowering ve iki
  tür olumsuzuyla yedi yeni test; mevcut HTTP/sensör/web/parola regresyonları
  dahil toplam 393 test yeşildir. Kaynak semantiği değişmeden B-004 ve
  V1-P0-09 kapandı; fiziksel handler ayrımı B-005/K-099'da, izin politikası
  B-023/K-127'de tamamlandı.
- **Derleyici fiziksel faz sınırları** (K-099, ADR-012): 2709 satırlık parser
  cümle/ifade, 3067 satırlık checker cümle/ifade/çağrı ve 3181 satırlık
  runtime cümle/ifade handler modüllerine ayrıldı. Kökler 1160/963/1965 satıra
  indi; alt modüller yalnız `pub(super)` görünür ve public Rust API değişmedi.
  Üç kaynak-mimari testi büyük handler'ların köke dönmesini ve ilan edilmiş
  faz bütçelerinin aşılmasını engeller. Hata kataloğu taraması yeni alt
  modülleri özyinelemeli kapsar. 393 davranış testi aynen korunup toplam 396
  test yeşil kaldı; kaynak semantiği değişmeden B-005/V1-P0-10 kapandı.
- **Checker semantik katmanları** (K-100, ADR-013): 963 satırlık checker kökü
  143 satırlık geçiş orkestrasyonuna indirildi. Türler, bağlam, sembol, akış,
  çağrı, public sözleşme, etki/yetkinlik ve dönüş/control-flow ayrı tek-sahipli
  modüllere taşındı; eski `eylem.rs` aynı davranışla `cozumleyici/etki.rs`
  oldu. Public `Tur`, `VeriTuru`, `SozlukDegerTuru` ve `ad_cozumle` API'si
  yeniden dışa aktarımla korundu. İki yeni sahiplik/API testiyle mimari test
  sayısı beşe, toplam test sayısı 398'e çıktı. Kaynak semantiği değişmeden
  B-006/V1-P0-11 kapandı; semantic ID ardılı B-010/K-101 ile tamamlandı.
- **Semantic kimlik modeli** (K-101, ADR-014): `YapiId`, `IslemId` ve
  `SymbolId` newtype'ları eklendi. `Tur::Yapi` çıplak `usize` yerine kimlik
  taşır; fiziksel yapı konumu ayrı dizinden çözülür. İşlem imzaları ve
  özyineleme kaydı `IslemId`, yerel sembol tablosu ad→(`SymbolId`, tür)
  kullanır. Checker çözülmüş değişken, yapı oluşturma ve işlem çağrısı AST
  düğümlerini ID ile bağlar; kaynak adını tanı/runtime geçişi için korur. Üç
  davranış ve bir mimari testle toplam 402 test yeşildir; kaynak semantiği
  değişmeden B-010/V1-P0-12 kapandı; faz modeli B-018/K-102 ile tamamlandı.
- **Tür güvenli derleyici fazları** (K-102, ADR-015): `KaynakMetni`,
  `TokenAkisi`, `AyristirilmisAst`, crate-içi `BaglanmamisProgram` ve yalnız
  başarılı checker'ın üretebildiği `BaglanmisProgram` eklendi. Standart
  denetle/çalıştır/dene hatları fazlı API ve `calistir_baglanmis[_io]`
  girişlerini kullanır; eski raw `Program` API'si yalnız uyumluluk adaptörüdür.
  Parsed AST'nin doğrudan yürütülemeyeceği compile-fail dahil dört yeni testle
  toplam 406 test yeşildir. Kaynak semantiği değişmeden B-018/V1-P0-13
  kapandı; ayrı typed HIR B-019 olarak açık kaldı.
- **Typed HIR çekirdeği** (K-103, ADR-016): checker'ın her denetlenmiş ifade
  için ürettiği tür ve `SymbolId`/`IslemId`/`YapiId` bağı ayrı
  `HirIfadeBilgisi` kaydına taşındı; `HirDugumId` program içi semantic düğüm
  kimliğidir. `BaglanmisProgram` artık zorunlu `HirProgram` sahibidir; AST
  tanı ve v0 uyumluluğu için salt-okunur kalır. İki davranış ve bir mimari
  testle toplam 409 test yeşildir. K-104 ardılı runtime geçişini tamamladı.
- **HIR-bağlı standart runtime** (K-104, ADR-016): `calistir_baglanmis[_io]`
  ve kaynak test hattı `CalistirmaProgrami::Hir` kullanır. Değişken erişimi/
  güncellemesi, işlem çağrısı ve yapı oluşturma yalnız `HirBagi` ile çözülür;
  HIR kolu kaynak adına geri düşmez. Eşzamanlı görev özgün ifade düğümünü
  ödünç alır. Kaynak adlarını bilerek bozan iki regresyon ve standard-hat
  mimari testi ve dönüşsüz çağrı HIR kanıtıyla toplam 413 test yeşildir;
  B-019/V1-P0-14 kapandı.
- **Sınırlı native ağ I/O** (K-105, ADR-017): HTTP istemcisi kaynakta deadline
  yoksa 30 saniyelik mutlak varsayılan bütçe kullanır; bütün adres denemesi,
  yazma ve her okuma aynı kalan süreyi tüketir. Başlıklar dahil wire yanıt
  8 MiB ile sınırlıdır. Yerel sunucu başlık+gövdeyi kabulden başlayan mutlak
  10 saniyede tamamlatır, bayt damlatmak süreyi yenilemez ve aşım 408 olur;
  yanıt socket'i de 10 saniye yazma zaman aşımı taşır. Üç loopback sınır
  testiyle toplam 416 test yeşildir; B-025'in ağ dilimi ve V1-P0-15 kapandı.
- **Sınırlı web oturum deposu** (K-106, ADR-018): process içi depo 4096
  toplam/1024 anonim kayıtla sınırlıdır. Süresi dolanlar önce silinir; kota
  dolunca en uzun süredir kullanılmayan anonim kayıt oluşturma sırasıyla
  deterministik tahliye edilir. Kimlikli oturum rastgele düşürülmez; yalnız
  kimlikli doluluk yeni girişi fail-closed reddeder. 10/30 dakikalık ömür
  mutlak ve kaymazdır. Üç yeni kota/tahliye testiyle toplam 419 test yeşildir;
  V1-P0-16 kapandı. Bu tarihsel çok süreç açığı daha sonra K-137/ADR-034 ile
  kapandı; process-local adaptör yalnız deneysel/öğretici kipte kaldı.
- **Sınırlı LSP girdisi ve sıkı JSON** (K-107, ADR-019): `dillsp` gelen
  çerçeveyi tahsis öncesi 8 KiB başlık/8 MiB gövdeyle ve tek `Content-Length`
  ile sınırlar. Mini JSON 128 iç içelik/100 bin düğüm bütçesi taşır; yanlış
  veya eksik surrogate çifti, tek düşük surrogate ve kaçışsız kontrol
  karakteri reddedilir. Üç framing ve dört parser testiyle toplam 426 test
  yeşildir; B-047/V1-P0-17 kapandı.
- **Zorunlu HIR kaynak aralığı** (K-108, ADR-020): her
  `HirIfadeBilgisi` kimlik+tür+bağın yanında zorunlu `HirKaynakAraligi`
  taşır. Değişkenlerde lexer'ın kesin satır/sütun/uzunluğu, diğer mevcut AST
  ifadelerinde sahte kesinlik üretmeyen kaynak satırı zarfı vardır; sıfır
  konum `NonZeroUsize` ile kurulamaz. Bir yeni davranış ve genişletilmiş HIR+
  mimari kanıtlarıyla toplam 427 test yeşildir; B-020/V1-P0-18 kapandı.
- **Production panic audit'i** (K-109, ADR-021): lexer/parser, formatter/LSP,
  checker/runtime, paket/arşiv/kalıcı IO ve CLI/ölçüm yollarındaki 46 doğrudan
  `unwrap`/`expect`/panic noktası sonuç veya kodlu tanıya çevrildi. Dört
  production crate kökü test dışında `unwrap`, `expect`, `panic!`,
  `unreachable!`, `todo!` ve `unimplemented!` kullanımını Clippy `deny` ile
  reddeder. `SymbolId`nin yapay 32-bit kapasite assertion'ı da kalktı. İki
  yeni regresyonla toplam 429 test yeşildir; B-014/V1-P0-19 kapandı.
- **Lexer/parser sürekli fuzz hattı** (K-110, ADR-022): geçerli UTF-8 kabul
  eden libFuzzer hedefi lexer çıktısını hem normal hem hata-kurtarmalı parser'a
  verir. Sekiz Unicode/girinti/sayı/virgül/blok tohumu ile Zee mutation
  sözlüğü, sabit nightly+cargo-fuzz gece işinde cache'li korpusu büyütür;
  crash girdisi artifact olarak korunur. Üç stable regresyon korpusu, 4.096
  deterministik UTF-8 bileşimini ve 64 KiB uçları her ana testte oynatır.
  İlk smoke 1.048.287 girdiyi crashesiz tamamladı; toplam 432 test yeşildir,
  B-015/V1-P0-20 kapandı.
- **Morfoloji property/fuzz sertleştirmesi** (K-111): `zee-tr-1` üret→çöz
  değişmezi 4.096 deterministik kökün bütün geçerli tek/iki katmanlarında;
  sessiz seçim yasağı üretilmiş 2.048 yüzeyin bütün adaylarıyla sınanır.
  `ğ/ö/ş/â/İ` NFC yazımları geçer, NFD ayrıştırmaları S029 verir. Ayrı
  libFuzzer hedefi byte girdiden geçerli Zee kökü üretir; gecelik matrix
  korpusu bağımsız büyütür. İlk smoke 527.966 girdiyi ihlalsiz tamamladı;
  üç yeni regresyonla toplam 435 test yeşildir, B-016/V1-P0-21 kapandı.
  K-105 HTTP timeout testindeki tek-read sahte sunucu yarışı da başlığın
  bütünüyle tüketilmesiyle giderildi; macOS RST kararsızlığı kaldırıldı.
- **AST/HIR invariant kapısı** (K-112, ADR-023): parser AST'sinde çözülmüş
  ad/semantic ID/checker işareti; bağlı programda eksik, yinelenen veya yetim
  HIR kaydı ve varyantla uyuşmayan semantic bağ debug/test faz çıkışında
  fail-closed C000 olur. Açık doğrulama API'si faz, yapısal yol, açıklama ve
  satır taşır. Kapı, özellik erişimi alan erişimine çevrilirken klonlanan alt
  düğümün eski HIR kaydını yetim bıraktığını buldu; dönüşüm artık kutuyu taşır
  ve beklenmeyen varyantta T016 döndürür. Üç integration ve iki HIR unit
  regresyonuyla toplam 440 test yeşildir; B-017/V1-P0-22 kapandı.
- **Parser hata kurtarma ve LSP tanı bütçesi** (K-113, ADR-024): kurtarmalı
  parser hatalı cümlede satır sonuna, varsa yalnız ona ait dengeli girinti
  gövdesinin sonuna senkronlanır. Sağlam kardeşler ebeveyn blokta kalır;
  fiziksel derinlik sonraki üst düzey tanıma sızmaz. Yapı alanı, `göre` kolu,
  eşzamanlı görev, `değilse` ve `yetişmezse` sonraki geçerli satırı korur.
  CLI/LSP parser+birim+checker tanıları kaynak sırasında ve belge başına en
  çok 20 kayıttır. Altı parser ve bir gerçek LSP regresyonuyla toplam 447 test
  yeşildir. Recovery yolunu da çalıştıran 31 saniyelik lexer/parser smoke'u
  977.014 mutation'ı çökmesiz tamamladı; B-021/V1-P0-23 kapandı.
- **Tanı kodu sürüm kimliği** (K-114, ADR-025): kaynak↔katalog kapısının
  yanına 145 etkin ve 3 ayrılmış kaydı kapsayan şema-1 fixture'ı geldi. Her
  kod aile uyumlu tekil semantik anahtar ve kanonik “Ne oldu” özeti taşır;
  aynı kodun sessiz anlam değişimi ya da emekli kodun yeniden kullanılması
  testi kırar. A004, C014 ve S032 açık mezar taşıdır. Bir fixture regresyonuyla
  toplam 448 test yeşildir; B-022/V1-P0-24 kapandı.
- **Deterministik IO izi ve replay** (K-115, RFC-0022, ADR-026): bütün 27
  `GirdiCikti` yöntemi işlem, argüman, sonuç ve tek küresel sırayla kanonik
  şema-1 izine alınabilir. `dil iz kaydet/oynat` gerçek koşuyu atomik kaydeder,
  yeniden oynatmada dosya/ağ/web/donanım etkilerini uygulamadan protokolü
  birebir doğrular ve artan olayı reddeder. Okuyucu 64 MiB/100.000 olay/4.096
  alan sınırını ve işlem-özel şemaları yürütmeden önce denetler. Parola ile PHC
  argümanları yalnız SHA-256 parmak izi taşır; izin geri kalanı özel veri kabul
  edilir. Beş çekirdek ve iki CLI regresyonuyla toplam 455 test yeşildir;
  B-027/V1-P0-25 kapandı.
- **Sürümlü deterministik IO profili** (K-116, RFC-0023, ADR-027): CLI ve
  playground'un kopya rastgele üreticileri tek `SurumluRastgele` sahibinde
  birleşti. `zee-io-1`; tohum karışımı+xorshift64* dizi snapshot'ını, yansız
  uçları-dahil eşlemeyi ve tam i64 aralığını bağlar. Hermetik takvim ile
  tekdüze saat ayrıldı; negatif/eski zaman geri gidemez, sanal bekleme takvimi
  oynatmaz. FIFO girdi/rastgele fallback'i ve sahte dosya/ağ/sensör çıktıları
  da conformance kapsamındadır. Beş regresyonla toplam 460 test yeşildir;
  B-028/V1-P0-26 kapandı.
- **Platformlar arası kanonik `.zep` ve saldırı korpusu** (K-117, RFC-0020,
  ADR-028): paket üreticisi dosya sistemi bileşenlerini Unicode 17.0 NFC'ye
  çevirir, normalizasyon çakışmasını reddeder; tüketici yalnız zaten kanonik
  yolu kabul eder. UTS #39 `/`, `\\`, `.`, `:` benzerleri, tam genişlikli
  ayraçlar ve görünmez bidi denetleyicileri fail-closed'dur. Türkçe Unicode
  dosya adlı sabit `.zep` fixture'ı Linux/macOS/Windows CI'da aynı testle,
  80 yol saldırısı ayrı kalıcı korpusla korunur. Üç yeni regresyonla toplam
  463 test yeşildir; B-030/B-031 ve V1-P1-08 kapandı.
- **Makine-okunur kanıt ve canlı depo sayıları** (K-118, ADR-010): 23 RFC,
  26 ADR ve 22 spec bölümü durum+test dosyaları+açık kapsam notuyla tek TSV'de
  birebir izlenir. Yeni/eksik/yinelenen belge veya olmayan test yolu tazelik
  testini kırar. `depo_sayilari` golden, Rust+doctest, tanı, RFC/ADR ve spec
  sayılarını gerçek dosyalardan üretir; README işaretli bloğundaki tek byte
  kayma CI hatasıdır. İki yeni regresyonla toplam 465 test yeşildir;
  B-043/B-044 kapandı.
- **Formatter parse-equivalence kapısı** (K-119, RFC-0021/ADR-002/spec-20):
  C011 artık `SatirSonu`, `Girinti`, `Cikinti` ve `DosyaSonu` dahil tam parser
  token dizisini korur. Sayısal 33 golden programın metin ve yorum içini
  bozmayan dağınık-boşluk varyantı biçimlenir; önce/sonra token izi eşit ve
  her iki kaynak parser tarafından kabul edilmiş olmalıdır. İki yeni
  regresyonla toplam 467 test yeşildir; B-042 kapandı.
- **Semantic LSP gezinme ve rename** (K-120, ADR-014/016): HIR artık her
  `SymbolId` için ilk tanım, yeniden atama ve okuma aralıklarını; işlem/yapı
  kullanımlarını `IslemId`/`YapiId` ile araçlara açar. Definition/rename aynı
  yazımlı ayrı kapsamları ayırır, çok kelimeli işlem adını bütün değiştirir ve
  morfolojiyi yalnız semantic hedef seçildikten sonra uygular. Hatalı veya
  A002 belirsiz belgede metin tahmini yapılmaz; dış birim tanımı için eksik
  tek-dosya rename'i üretilmez. Bir HIR ve yedi LSP regresyonuyla toplam 475
  test yeşildir; B-041 kapandı.
- **Sıra-bağımsız yerel çağrı çıkarımı** (K-121, RFC-0006/ADR-013): Yerel
  `<ad> al` işlemlerinin erişilebilir ana program ve test çağrıları önce kopya
  AST'de toplanır; parametre konumu başına kısıtlar değişmeli birleşimle nihai
  imzaya çevrilir. Asıl gövde, tanılar ve typed HIR yalnız bu imzayla üretilir.
  Dar↔geniş skaler, liste, çok parametre, iç içe çağrı grafiği, iç blok
  kurtarması ve iki yönlü T017 regresyonlarıyla toplam 481 test yeşildir;
  B-007 kapandı.
- **Immutable `zee-tr-1` uyumluluk kapısı** (K-122, RFC-0018/spec-13): Profil
  dökümü, 11 ham sınır yüzeyinin sıralı çözümleri ve 4.096 kökün yedi tek+altı
  iki katmanlı zincirindeki 53.248 üretim/çözüm vektörü kanonik SHA-256 kaydına
  bağlandı. Çalışan davranış değişirse test; yayımlanmış fixture değiştirilir,
  silinir veya yeniden adlandırılırsa Git-geçmişli CI koruğu kırılır.
  `dil morfoloji --uyumluluk` kaydı görünür kılar. Bir yeni regresyonla toplam
  482 test yeşildir; B-008 kapandı.
- **Derleyiciden bağımsız morfoloji conformance korpusu** (K-123,
  RFC-0018/spec-13): Kök `conformance/` alanındaki sürümlü JSON Schema ve
  `zee-tr-1` veri dosyası, Rust tür ya da fonksiyon adlarına bağlanmadan bütün
  ek tablosunu ve izinli iki katmanlı zincirleri yayımlar. 27 çözüm/karar
  vakası doğrudan eşleşme, A001/A002, sıralı bütün adaylar ve ses değişimlerini;
  21 üretim vakası bütün tek/iki katmanlı zincirlerle geçersiz zincirleri
  kapsar. Çalışan Rust motoru aynı veriyi tüketen regresyonda doğrulanır;
  JSON Schema ile korpus da Git-geçmişli immutable koruğa dahildir. Bir yeni
  regresyonla toplam 483 test yeşildir; B-009 kapandı.
- **Gözlenebilir eşzamanlılık uyumluluk profili** (K-124, RFC-0011/spec-14):
  `zee-esz-1`, scheduler'ın iç future/thread yapısını değil çıktı ve ortak IO
  sırasını, sanal süreyi, sonuç bağlarını, sonlanma kodunu ve iptal sonrası etki
  yokluğunu sürümler. JSON Schema altındaki 10 doğrudan Zee programı; ortam
  snapshot'ı, tembel başlangıç, eşit/farklı uyanış, çoklu tur, ortak dosya,
  iç görev ağacı, hata/son tarih/çıkış iptali ve atomik eylem rollback'ini
  taşır. Gelecekte çok çekirdek kullanımı yalnız aynı gözlemleri veren iç
  optimizasyon olabilir. Genel Git-tarih conformance koruğu yayımlanmış veriyi
  kilitler. Bir yeni regresyonla toplam 484 test yeşildir; B-011 kapandı.
- **Ondalık/binary float FFI sınırı** (K-125, ADR-029): RFC-0012'deki artık
  var olmayan `GerçekSayı↔double` eşlemesi kaldırıldı. Ondalık'ın C
  `float`/`double` ya da binary32/binary64'e örtük dönüşümü yasaktır;
  `Tur`/`Deger` envanteri yalnız onluk değeri taşır. Gelecekteki köprü hem
  deklarasyon hem çağrıda görünür `kayıplı` işareti, `Sonuç` ve normatif IEEE
  754 yuvarlama/özel-değer semantiği ister. FFI Faz 4/5 taslağı olarak kalır.
  Enum envanteri, eski yüzey reddi, exact `0,1+0,2=0,3` ve belge tazeliği için
  bir yeni regresyonla toplam 485 test yeşildir; B-012/V1-P0-28 kapandı.
- **Bütün AST ifadelerinde kesin kaynak aralığı** (K-126, ADR-030): Parser'ın
  her yaprak ve bileşik ifadesi sıfır olamayan `AstKaynakAraligi` taşıyan tek
  bir kaynak zarfındadır; alt düğümler kendi token bölgelerini ayrıca korur.
  Checker aralığı HIR'a birebir taşır ve eski `1:1` ifade tanısını gerçek
  düğüme yükseltir. Invariant spansiz/iç içe zarfı ve AST↔HIR uyuşmazlığını
  reddeder. Örtük çoğul kaynak döngü adının tokenına bağlanır; LSP aynı adlı
  argümanla işlem kuyruğunu kesin semantic aralıkta ayırır. Beş yeni
  regresyonla toplam 490 test yeşildir; B-050/V1-P0-18 tamamlandı.
- **Merkezî yetkinlik ve güvenli outbound** (K-127, RFC-0024/ADR-031/spec-23):
  `proje.dil` sekiz kararlı dış dünya yetkinliğini ve exact şema+host+port
  hedeflerini bildirir. Paket bu kümeyi aşamaz (P015); checker ana/test ve
  çağrılmayan işlem gövdelerini tarar, eksik izin veya sabit hedefi kesin
  aralıkta T054 yapar. Genel `PolitikaliIo` ile gerçek adaptör aynı kararı
  runtime'da yeniden uygular; proje dosyası `..`/mutlak/canonical symlink
  kaçışına kapalıdır. Elle yazılmış düz HTTP istemcisi exact `ureq 3.4.0` +
  rustls HTTPS'e taşındı: public ağ HTTPS, private/loopback ve düz HTTP ayrıca
  `yerel-ağ` onaylı; metadata/link-local ve IANA public olmayan özel-kullanım/
  geçiş önekleri her zaman kapalıdır. DNS sonrası bütün adresler denetlenir;
  redirect/proxy kapalı, 30 saniye ve 64 KiB+
  8 MiB zarfı korunur. On bir yeni net regresyonla toplam 501 test, 147 etkin +
  3 ayrılmış tanı ve 76 numaralı belge yeşildir; B-023/B-049/V1-P0-29 kapandı.

- **Atomik replace metadata koruması** (K-128, ADR-032, RFC-0016/spec-08):
  Var olan hedef artık yalnız normal dosyaysa değiştirilir; symlink sessizce
  normal dosyaya dönüştürülmez. Linux/macOS mode+uid+gid'yi korur. Linux
  görünür xattr namespace'lerini 64 KiB ad/değer ve 1 MiB toplam bütçeyle;
  macOS ACL+xattr/resource fork'u `fcopyfile` ile taşır. Windows mevcut hedefi
  DACL/security resource/named stream birleştiren, hata yoksaymayan
  `ReplaceFileW` ve aynı klasör kurtarma yedeğiyle değiştirir. Desteksiz veya
  taşınamayan metadata committen önce fail-closed olur. Beş yeni platform
  regresyonuyla envanter 506 test ve 77 numaralı belgeye çıktı; B-048 ve
  V1-P0-30 kapandı.

- **Merkezî kaynak güvenlik profili** (K-129, RFC-0025, ADR-033, spec-24):
  Tek değişmez `KaynakSinirlari`; 8 MiB kaynak/1 milyon token, 4.096 dosya ve
  128 MiB proje toplamı, mevcut C019/500 çağrı derinliği, 10 milyon adım,
  1 milyon koleksiyon öğesi, 1.024 görev, 16 MiB/100 bin çıktı ve 16 MiB
  bounded dosya okumasını bağlar. LSP 256 açık belge/128 MiB toplam metin ve
  8 MiB outbound zarf taşır; red eski belgeyi değiştirmez. S045/C023 ile iki
  yeni kararlı tanı ve yedi regresyon eklendi; envanter 513 test, 149 etkin +
  3 ayrılmış tanı ve 80 numaralı belgeye çıktı. B-025 toplam heap/metin ve
  bağlantı muhasebesi için kısmen açık kalır.

- **Bütçeli değer/metin ve bağlantı zarfı** (K-130, RFC-0025/ADR-033
  revizyonu): Tek metin, keyfî hassasiyetli sayı/para basımı dahil, 16 MiB'ta
  tahsis öncesi bütçelenir; ortam/koleksiyon yazımları ile görev ortamı
  klonları çalışma/istek başına iade edilmeyen yaklaşık
  64 MiB saklama zarfı tüketir. Süreç genelindeki inbound+outbound bağlantılar
  64 RAII izniyle sınırlıdır. Metin/değer aşımı append-only C024'tür. Dört
  yeni regresyonla envanter 517 test, 150 etkin + 3 ayrılmış tanı ve 80
  numaralı belgedir. B-025 yalnız eski domain sabitlerinin göçü için açıktır.

- **Kaynak limitlerinde tek sayısal sahip** (K-131, RFC-0025/ADR-033
  revizyonu): HTTP/ağ, web oturumu, IO izi, LSP, paket/registry, tanı,
  atomik metadata ve dosya kilit sürelerinin mevcut değerleri davranış
  değiştirmeden `KaynakSinirlari` domain görünümlerine taşındı. Geriye uyumlu
  yerel sabit adları yalnız ortak profile bağlı alias'tır. Bounded reader ve
  profil tanımları ayrı mimari bütçeli modüllere ayrıldı; merkezi sahiplik
  regresyonuyla envanter 518 teste çıktı. B-025, LSP outbound JSON'unu tam
  yanıt kurulmadan 8 MiB'ta kesen allocation-order dilimi için kısmen açıktır.
- **Tahsis sırasında bütçeli LSP JSON'u** (K-132, RFC-0025/ADR-033/spec-24):
  Initialize, diagnostics, completion, hover, definition, rename ve hata
  gövdeleri tek `SinirliJson` yazıcısına taşındı. Her append merkezî 8 MiB
  sınırından önce denetlenir; rename/diagnostics bütçesiz `Vec<String>` ve
  `join` kurmaz. Taşma `-32001` veya bounded `window/logMessage` olur; kısmi
  gövde yayımlanmaz. Üç yeni regresyonla envanter 521 teste çıktı ve
  B-025/V1-P0-31 kapandı.

- **Yan etki öncesi deadline kapıları** (K-133, RFC-0011/spec-09/spec-14):
  Çıktı/girdi, dosya, sunucu, web yanıtı/yönlendirmesi, çerez/oturum,
  eyleyici, CSRF, parola, rastgelelik ve `eylem` başlangıcı gerçek çağrının
  hemen önünde deadline'ı yeniden denetler. Görev HTTP'si scheduler'a sıra
  verdikten sonra kalan süreyi tazeler; süre dolmuşsa adaptör hiç çağrılmaz.
  İki sanal saat regresyonuyla envanter 523 teste çıktı. B-026 kısmen
  kapandı; web istek yanıtı+oturum transaction'ı K-134'e kaldı.

- **Transaction'lı web istek yaşam döngüsü**
  (K-134, RFC-0011/RFC-0017/spec-09/spec-11/spec-12): Rota seçimi ve yürütmesi
  180 satır bütçeli `yorumlayici/web_istek.rs` sahibine ayrıldı. İlk HTTP
  yanıtı/yönlendirmesi session ve çerez mutation'ıyla birlikte tamponlanır;
  yalnız başarılı gövde ve eksiksiz socket yazımında commit olur. Timeout,
  runtime/socket hatası veya yanıtsız rota hepsini geri alır. Dört yeni
  hermetik+gerçek TCP regresyonuyla envanter 527 teste çıktı; B-026 kapandı.

- **Registry taşıma, kalıcı durum ve doğrulanmış cache**
  (K-135, RFC-0020/ADR-006/spec-19): Yalnız HTTPS originli, redirect/proxy'siz
  ve DNS sonrası public-IP denetimli statik ayna; 64 ardışık root rotasyonu;
  sürümlü timestamp/snapshot/targets yolları ve hedef başına byte limiti
  çalışır. Tam metadata+yayınevi zinciri geçmeden cache/durum yayımlanmaz.
  Nesneler salt-okunur SHA-256 adreslidir; sürüm+özet durumu atomik CAS ile
  yarışan rollback'e kapalıdır. Offline kip son kabul zincirini duvar saati ve
  ağ olmadan yeniden doğrular; miss/bozulma P016'dır. Altı yeni regresyonla
  envanter 533 teste çıktı. B-029 exact manifest/kilit/CLI için kısmen açıktır.

- **Exact registry manifesti, kilit v3 ve CLI**
  (K-136, RFC-0009/RFC-0020/ADR-006/spec-07/spec-19): `proje.dil` HTTPS
  registry originini, ağ dışı root sürüm+SHA-256 pinini ve yalnız exact
  `ad@X.Y.Z` bağımlılıkları taşır. `dil ekle`, `dil kilitle
  [--çevrimdışı]` ve ağsız varsayılan `dil paketler [--yenile]` aynı
  doğrulanmış proje-local cache'i kullanır; normal derleme/LSP sessiz ağ
  açmaz. `proje.kilit` v3 root/rol/yayıncı/dört hedef/yanked/kritik kimliğini
  ve insan gerekçeli baypası sabitler. `.zep` kaynakları görünmez geçicide
  exact doğrulanıp atomik ve salt-okunur kurulur. Kritik kabul anahtarı güncel
  sıralı duyuru kümesini de taşır; yeni duyuru eski gerekçeyi kullanamaz.
  P017 ile altı regresyon eklenerek envanter 539 test, 152 etkin + 3 ayrılmış tanıya çıktı;
  B-029/V1-P1-07 kapandı.

- **Proje modeli** (K-076): geçerli zee sözdizimli `proje.dil` (`proje`,
  `sürüm`, `giriş`); `dil çalıştır/denetle/dene <klasör>`; `dil yeni`
  bildirimi hazır üretir. P001–P004 Türkçe proje tanıları. Doğrudan dosya
  kullanımı geriye uyumludur. Göreli dosya IO'su giriş klasörüne sabitlendi;
  `--güvenli` bayrağının program argümanına sızması da kapandı.
- **Yerel paketler ve kilit** (K-078): `yerel_bağımlılıklar` başka zee
  projelerini bağlar; `X paketini kullan` yalnız doğrudan bağımlılığı alır.
  Kaynak kökeni paket içi birimlerde korunur. `dil kilitle` geçişli grafiği
  göreli yol, sürüm, kenar ve SHA-256 `.dil` özetiyle deterministik
  `proje.kilit`e sabitler; eksik/bayat kilit P008'dir. Döngü, yinelenen ad,
  proje dışına çıkan sembolik bağ ve geçişli bağımlılığa gizli erişim testli.
- **Güvenli paket ekleme** (K-079): `dil ekle <yerel-yol> [proje]` yolu
  proje köküne göre taşınabilir biçime çevirir; yorumları koruyup listeyi
  sıralar. Yeni bağımlılık grafiği yazmadan önce bütünüyle doğrulanır. Başarılı
  işlem bildirimi ve kilidi birlikte günceller; yinelenen gerçek kök ikinci kez
  eklenmez, öz-bağımlılık P007'dir.
- **Paket grafiği ve güvenli kaldırma** (K-080): `dil paketler [proje]`
  doğrudan/geçişli paketleri sürüm, göreli yol ve kilit özetiyle listeler.
  `dil çıkar <paket> [proje]` yalnız doğrudan paketi kaldırır; kaynakta kalan
  `X paketini kullan` P010 ile işlemi değişiklik yapmadan durdurur. Başarıda
  bildirim/kilit birlikte güncellenir ve yazma hatasında geri alınır.
- **Proje çapında biçimleme** (K-077): `dil biçimle <klasör>` bütün `.dil`
  kaynaklarını deterministik yol sırasında biçimler; önce tamamını doğrular,
  tek hata varsa hiçbir dosyaya dokunmaz.

- **Gezmede yazma yansır** (K-074): `her kutu için / kutunun adedi ...`
  listeye geri yazılır — kopya tuzağı kapandı (TANIMLI).
- **Türk para yazımı** (K-075): `binlikli kuruşlusu` → "1.234.567,89".
- **Çerez silme** (K-073): `"oturum" çerezini sil` — Max-Age=0; panel
  çıkışı gerçek silmede.

## v0.6.0 — 1 Eylül 2026

**Tema: tip sistemi olgunlaştı, dil ayrıntıda medenileşti.**

- **Aralık iki yönde** (K-068): `5 ten 1 e kadar` geri sayar (sessiz
  boş dönüş tuzağı kapandı). roket.dil projesi.
- **Çıkış kodu** (K-069, K-024 kapanışı): `programı 1 ile bitir` —
  süreç kodu kabuğa gider (0–255, C020); CLI otomasyon kapısı.
- **Yeniden adlandırma** (K-072): dillsp + VS Code F2 — morfoloji
  farkındalıklı: ekler yeni köke Türkçe uyumla giydirilir (sayacı→puanı,
  renk→rengi). Metin/yorum dokunulmaz; tek katman ek kapsamı.
- **Doğrulamalar** (K-071): `içermeli`, genel `olmamalı`, çıplak `boş`
  atomu — test kültürü zenginleşti. Ölçüm: döngü izlemesi kapandı
  (v0.6.0 satırı; v0.2 tabanının altında).
- **Kitaplık** (K-070): `toplamını/ortalamasını hesapla` artık DAİMA
  Ondalık döner (deneysel-kırıcı; TamSayı listeleri genişlemeyle girer).
  Yeni gömülü birim: `sozluk_araclari` (`en çok geçeni bul`).

- **Para biçimi** (K-065): `tutarın kuruşlusu` — daima iki hane.
- **Sayısal genişleme çağrıda + imza terfisi** (K-067): Liste<TamSayı> →
  Liste<Ondalık> parametre; dar imza geniş argümanla terfi eder. Sözlük
  değerleri Ondalık olabilir. Kitaplığa medyan girdi.
- **Evrensel metin hali** (K-066): `değerin metni`; `dil belge` artık
  işlem açıklamalarını basar; playground'da Envanter vitrini.
- JSON okuma hoşgörüsü (K-063), alan-özellik gölgelemesi (K-064),
  envanter projesi; işlemden liste dönüşü testle sabitlendi; biçim
  hijyeni projeler+kitaplığa genişledi.

## v0.5.0 — 1 Eylül 2026

**Tema: kayıtlar ve koleksiyonlar — dil, veri işlerinin dili oldu.**

- **JSON okuma hoşgörüsü** (K-063): sayı/bool/null değerler Metin gelir
  (nokta → virgül); yalnız iç içe yapı C016.
- **Alan, özelliği gölgeler** (K-064): `ürünün adedi` alan okur —
  denetleyici yeniden yazımı. Envanter projesi eklendi (stok defteri).

- **Sıralama** (K-056): `sıralanmışı` — Metinler Türk alfabesi sırasıyla
  (ç, ğ, ı, i, ö, ş, ü yerli yerinde; TANIMLI); `tersi`.
- **Tarih farkı** (K-057): `X ile Y arasındaki günler` (işaretli).
- **Liste üyeliği + CSV yazma** (K-058): `sayılarda 5 varsa`;
  `tablonun csv metni`.
- **Morfoloji: iki katmanlı ek** (K-061): `kitabın fiyatıyla artır`
  (iyelik+araç zinciri) çözülür.
- **CSV hücreleri Metin** (K-062): isimli sütunlar birinci sınıf;
  sayı `değerin sayısı` ile bilinçli çevrilir. Golden 19 revize.
- **Yapı listeleri** (K-060): kayıt tabloları — `boş liste`ye yapı ekle,
  gez, alan oku; `json metni` nesne listesi üretir. (T027 belgesi düzeltildi:
  Ondalık alan zaten vardı.)
- **Silme** (K-059): `sayılardan 5 i sil` / `defterden "elma" yı sil` —
  yoksa sessiz (idempotent). Girişli panel demosuna silme akışı eklendi
  (dosya-satırı silme saf zee: süz + birleştir + yaz).

## v0.4.0 — 1 Eylül 2026

**Tema: dil, kurucunun gerçek projelerine hazırlanıyor — web ve metin.**

- **Metin dalgası** (K-053): `parçaları`, `birleşmişi`, `yerine ...
  değişmişi`, `kırpılmışı`, `harfleri`, `ile başlıyorsa/bitiyorsa` —
  harf düzeyine ilk iniş. Gömülü `metin_araclari` birimi (saf zee).
- **JSON yazma** (K-054): `değerin json metni` — sıra-korumalı,
  deterministik serileştirme.
- **Deneysel web uygulaması katmanı** (K-050..K-052, K-055): HTML servis, örtük
  `istek` sözlüğü (sorgu + POST form), `adresine yönlendir` (303),
  `html güvenlisi` (XSS), örtük `çerezler` + `çerezine yaz` (oturum),
  önekli rotalar. Kanıtlar: mini-site, panel-not-defteri, girisli-panel
  (parola+oturum mantığı SAF ZEE) — üçü de localhost'ta canlı + hermetik.
- **Sınır (değişmedi):** parola düz metin, HTTPS yok — internete açık
  üretim Faz 5 güvenlik dalgasını bekler.

### v0.3.0 sonrası küçükler

- **Ünsüz ikizleşmesi morfolojisi** (K-049): `üssü`, `affı`, `zammı`,
  `reddi` (sertleşmeyle) çözülür; matematik biriminin doğal `üssü al`
  parametresi geri geldi.
- **`dil belge <birim>`**: işlem başlıkları + test sayısı (RFC-0014 §8.2).
- Playground'a "Kitaplık (obeb)" örneği eklendi.
- **Deneysel zee web sitesi** (K-050): sunucu HTML'i text/html olarak servis
  eder; projeler/mini-site.dil — rotalar + stil + gömülü kitaplık hesabı.
- **Web uygulaması dalgası** (K-051): örtük `istek` sözlüğü (sorgu + POST
  form, UTF-8 yüzde çözümü), `adresine yönlendir` (303, S041),
  `html güvenlisi` (XSS kaçışlaması). Kanıt: panel-not-defteri projesi —
  formlu, dosyada saklayan, gizli yollu eğitim paneli (localhost'ta canlı +
  hermetik tam-döngü testi). Sınır: HTTPS/hash Faz 5'te.
- **Oturum kapısı** (K-052): örtük `çerezler` sözlüğü + `çerezine yaz`
  (Set-Cookie, HttpOnly). Oturum mantığı saf zee'de: girisli-panel projesi
  (parola → dosyada oturum kimliği → korumalı rotalar; sahte çerez reddi
  testli). Parola düz metin — hash Faz 5.

## v0.3.0 — 1 Eylül 2026

**Tema: dil günlük Türkçeye yaklaştı; standart kitaplığın tohumu atıldı.**

- **Gömülü standart kitaplık** (RFC-0014 taslak + çalışan prototip, K-048):
  `matematik` (mutlak, üs, tam karekök, obeb-Öklit, okek) ve
  `liste_araclari` (toplam, uçlar, Ondalık ortalama) — zee'yle yazıldı,
  ikiliye gömülü, playground dahil her yerde kurulumsuz; kendi test
  blokları CI'da. Çözüm: yerel klasör → gömülü.
- **Öğretmen rehberi** (docs/ogretmen-rehberi.md): internetsiz sınıf
  kurulumu, 10 oturumluk ders sırası, hata kültürü.
- Proje kitaplığı 10 projeye çıktı (kelime sayacı, gün sayar).

- **Mantıksal ad tek başına koşul** (K-044): `hazır ise` / `hazır değilse`.
- **Boş koleksiyon tür çıkarımı** (K-045): `boş liste`/`boş sözlük` ilk
  eklemeyle türlenir; metin listeleri ve metin sözlükleri artık kurulabilir.
  KIRICI: hiç eklenmemiş boş listenin `ilki` artık derleme hatası (T014;
  eskiden çalışma anında C007).
- **Çocuk modu** (K-047): `dil çalıştır --güvenli` — ağ/sunucu kapalı,
  dosyalar çalışma klasörüyle sınırlı; hata `dene` ile yönetilebilir.
- **Kalan işlemi** (K-046): `17 nin 5 e bölümünden kalanı` — okul kuralı,
  kalan hiç negatif olmaz.
- **Zamir n'si morfolojisi** (K-041): `bilgisayarın_zarından` çözülür.
- **VS Code**: elle yazılmış LSP istemcisi (npm'siz) — canlı tanılar,
  hover, tanıma git, tamamlama editörde. ADR-008 (self-hosting aşamaları) kabul.
- dillsp: hover (Türkçe açıklama) + tanıma git. Performans arşivi
  (docs/olcumler.md) ve `olcum` koşucusu. Proje kitaplığı 8 projeye çıktı.

## v0.2.0 — 31 Ağustos 2026

**Tema: dil derinleşti, derleyici tarayıcıya taşındı.**

### Yeni dil yüzeyi

- **Özyineleme** (K-035): işlem kendini ve karşılıklı olarak birbirini
  çağırabilir; tanım sırası serbest (adlar ön-taranır). Kural: temel durum
  özyinelemeli çağrıdan ÖNCE gelir (T035) — tür çıkarımı "o ana dek görülen
  dönüşler" üzerinden yapılır, dil iyi alışkanlığı kendisi öğretir.
  Çalışma zamanı derinlik sınırı 500 (C019, K-040: her platformda aynı).
- **Blok kapsamı** (K-034, RFC-0004 kapanışı): gövdede doğan ad gövdeyle
  ölür (döngü değişkeni dahil); dıştaki ada atama kalıcıdır; gölgeleme
  yapısal olarak yoktur.
- **Akış-duyarlı daraltma** (K-037, T036): `varsa` / `başarılıysa` /
  `başarısızsa` dalları ve `değilse` tersinmeleri içinde `değeri` / `hatası`
  erişimi statik güvenli; dal dışında korumasız erişim artık DERLEME
  hatasıdır. "Boş değeri açmak" hatası çalışma zamanından derleme zamanına
  taşındı; C008/C009 iç savunmaya dönüştü.
- **Metin kaçışları** (K-036): `\"`, `\\`, `\n`; bilinmeyen kaçış S040.
- **Negatif sayı sabitleri** (K-036): `-3`, `-3,14` — işaret rakama bitişik.
- **Çok-tokenli çağrı argümanları** (K-038): `tabanın tam kısmı için yuvarla`
  — her `ve`/`ile` dilimi tam bir ifade bölgesi.

### Playground (K-039)

- `playground/zee-playground.html`: derleyicinin tamamı WebAssembly olarak
  tek HTML dosyasında. Çift tıkla açılır; kurulum ve internet gerekmez.
- 7 hazır örnek, girdiler alanı, görünür tohum — **aynı tohum + aynı girdi
  = her zaman aynı çıktı** (determinizm tarayıcıda da geçerli).
- ADR-001 korunur: wasm-bindgen yok; elle yazılmış C-ABI köprüsü
  (`compiler/src/wasm_api.rs`), çekirdek doğal derlemede de testli.
- Yeniden üretim: `playground/olustur.sh`.

### Tanılar

- Yeni: T035 (temel durum önce), T036 (korumasız değer/hata erişimi),
  S040 (bilinmeyen kaçış), C019 (çağrı derinliği).
- Yeniden konumlanan: C008/C009 artık iç savunma (derlemede T036 yakalar).

### Mühendislik

- CI üç platformda yeşil; wasm hedefi de derlenir (ubuntu).
- CLI, işi 32 MB yığınlı iş parçacığında koşar (Windows ana iş parçacığı
  1 MB'dır); sınıra dokunan test kendi yığınını getirir (K-040).
- Toplam 154 hermetik test (`cargo test --no-fail-fast`), clippy temiz,
  uyarısız derleme.

### Kırıcı değişiklikler

- Korumasız `değeri`/`hatası` erişimi olan programlar artık derlenmez (T036).
  Düzeltme tanının önerisindedir: erişimi `varsa`/`başarılıysa`/`başarısızsa`
  dalına al. 32 golden programın hiçbiri etkilenmedi.
- Gövde içinde tanımlanan ada gövde dışından erişim artık A001 (K-034).
  Korpusta buna dayanan program yoktu.

## v0.1.0 — 31 Ağustos 2026

İlk sürüm — proje doğdu. 32/32 golden korpus; v0.1 kabul kriterlerinin
8/8'i (master plan bölüm 33). Tam yüzey listesi: [README](../README.md).
Etiketler: `baslangic` (ilk taahhüt), `dogum` (merhaba.dil çalıştı),
`v0.1.0` (kabul kriterleri kapandı).

K-195 geliştirme: Windows MSVC dağıtım tarifi statik CRT/explicit target taşır; üç platform tatbikatı çift-klon üreticisini kullanır. Provenance CRT/bayrak alanları eklendi; Windows dinamik CRT importu ret kapısı vardır. Exact `c7e3d04` üç platform CI kanıtı geçti; yayın etiketi üretilmedi.

K-195 ilk Windows çift-klon koşusu eş-hash kapısında kaldı; artefakt
üretilmedi. Yeni MSVC linker tarifi `/Brepro` ve provenance
`targetRustflags` alanını birlikte günceller; exact tekrar kanıtı gerekir.
Eş olmayan byte'lar ayrı `yayinlanamaz-surum-farki` tanısında saklanır,
sürüm/kurulum kümesine girmez. Benchmark tarihçesine yeni satır yazılmadı.

K-195 kapanma: `c7e3d04adf27905ade8b622d24bd76762123d2dc` kaynağındaki
[38244549913 tatbikatı](https://github.com/itwise-bilisim/zee/actions/runs/38244549913)
üç platformda geçti. Windows iki temiz klonda eş hash, dinamik CRT importu
yok ve kur/program/LSP/kaldır başarılı. İndirilen byte'lar metadata ile
ayrıca eşleştirildi; ham rapor/provenance kalıcı fixture'dadır. İlk Windows
reddi korunur. K-192 temiz Windows/macOS, minimum OS/linker-SDK kanıtı
ayrı açık kalır; native Zee backend ve self-hosting tamamlanmış değildir.

K-196 linker/SDK kayıt dilimi exact üç platform kanıtıyla kapandı: release iki klonun gerçek link
komutunu, program path/hash/version ve SDK referanslarını provenance'a
bağlar. Unix `-v`, MSVC `/VERBOSE:LIB` tarifte görünür; Python 3 build kanıtı
aracıdır, runtime bağımlılığı değildir. Eksik kanıt yayımlanmadan reddedilir.
Exact b153064 kaynağı/run 38252942210 üç platformda geçti; minimum OS/temiz Windows-macOS ve
bütün native C araçlarının kaydı tamamlanmış gösterilmez. Performans
baseline'ı/tarihçe satırı üretilmedi; ADR-045/049 kuralları korunur.

K-196 release kanıtı MSVC `/OUT:` anahtarıyla düz/hashli exe adlarını ve
Windows Kits verbose library yollarını tanır. Eksik linker kanıtı hâlâ
release kümesini reddeder; tanı artefaktında iki build logu korunur. Linux
tatbikatında yalnız o koşuya özel GitHub koşucusu seçilebilir. Dil davranışı
ve kurulum dosya kümesi değişmez; üç platform kapanma kanıtı açık kalır.

Windows MSVC build kimliğinde help exit davranışı yerine executable
FileVersion/ProductVersion metadata'sı kullanılır; `version_source`
provenance kaydında görünür. Başarısız/boş metadata release'i reddeder.

K-197 temiz Windows runtime provası exact kanıtıyla kapandı; exact release kaynağı/hash, immutable Nano Server image,
ContainerUser/network none/read-only bind ile program ve LSP denenir.
Nano Server program/LSP sonucu geçti; masaüstü/minimum OS ve bütün IO
desteği ayrı açıktır. Release/prova kaynak SHA'ları ayrı kaydedilir.
ADR-068/GB-034; spec/RFC/tanı/API/production Rust katmanları ve benchmark
tarihçesi değişmez.

K-197 kapanma: release c7e3d04, prova 27c0fa9/run 38253777857/job
114826470199. [Ham rapor](temiz-windows-runtime-kaniti-2026-10-12.json),
[defter](temiz-windows-platform-kaniti-v1.tsv); Nano Server 10.0.26100.33438
program/LSP geçti. Kurulum/kaldırma, desktop/minimum OS ve bütün IO ayrı.

K-196 kapanma: b153064/run 38252942210; iki klon eş hash ve gerçek
kur/program/LSP/kaldır üç platformda geçti. GCC 13.3.0, Apple Clang 21.0.0
+ SDK 26.5, MSVC FileVersion 14.51.36260.0 + SDK 10.0.26100.0 dört
link kaydında doğrulandı. Ham runtime/provenance ve artifact hash'leri
[platform defterinde](derleme-platform-kaniti-v1.tsv) korunur. K-192 minimum OS, bütün native C
araçları ve fiziksel temiz makine kanıtı ayrıca açıktır.

K-198 temiz Server Core kurulum/kaldırma dilimi exact kanıtla kapandı; exact source/
byte/script hash'leri, Türkçe boşluklu ContainerUser dizini, manifest
path/hash/source, program/LSP ve kaldırma yokluk kanıtı istenir. Gerçek
Windows koşusu geçti; desktop/minimum OS/fiziksel macOS ve bütün IO
tamamlanmış gösterilmez. ADR-068/GB-035. Spec/RFC/tanı/API, production
Rust katmanları, release dosya kümesi ve benchmark tarihçesi değişmez.

K-198 kapanma: release b153064/prova 33176cf/run 38255788989/job
114833388588; stock Server Core 10.0.26100.33438'de Rust kurulmadan
Türkçe dizine kur/program/LSP/kaldır geçti. [Ham rapor](temiz-windows-kurulum-kaniti-2026-10-12.json)
ve [kimlik/hash defteri](temiz-windows-platform-kaniti-v1.tsv) kalıcıdır.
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
kanıtı [kalıcı defterde](rustc-pin-platform-kaniti-v1.tsv). Helper/prova/pin
hash'leri kaynakla ayrıca eşleşir. Tam Zee release ve bütün Cargo
profil/linker/native C ayarları bu dar probe'un kapsamı değildir.

K-200 macOS C/Rust deployment uyum kapısı kapalı: final minos 11.0
bildiren eski derlemede C nesnesi 27.0 idi. Resmî release exact Rust
default deployment'ını C/Rust'a ortak export eder; iki klon native .o
başlık/hash kanıtı provenance'a girer. Yerel sonrası 24/24 nesne 11.0
ve program/LSP geçti. Exact kaynak `44fba404c79762aff1698a07978c79ea069a59df`,
run 38263264133 üç platform iki-klon/kurulum/program/LSP/kaldırma kapısını
geçti; macOS a/b klonlarında ayrı ayrı 24 nesnenin minos değeri 11.0. Gerçek
macOS 11/minimum OS/tüm native alt süreç desteği değildir. ADR-068/GB-037;
spec/RFC/tanı/API/production Rust katmanı ve release dosya kümesi değişmez.

K-201 native C/archiver driver çağrı kaydı hazırdır; iki klonda compile ve
archive zorunlu, paket/argüman/executable path/hash ve sürüm sorgusu sonucu
provenance'a eklenir. Exact kaynak 25b6882/run 38349601833 üç platform release kanıtı geçti.
pkg-config/vcpkg, driver iç alt süreçleri ve minimum OS K-192'de ayrıca
açık kalır. Ayrıntı [derleme rehberinde](derleme-ve-bagimliliklar.md).

K-202: ana GitHub/CI deposu `merbay-erp/zee`; `itwise-bilisim/zee` yalnız
ayna ve repository Actions kapalıdır. SBOM/provenance yeni ana kaynak
URI kullanır; eski CI/fixture kanıtları tarihsel bağlantılarıyla korunur.

K-204: sır taramasının dört kamuya açık belge yanlış pozitifine yalnız
immutable fingerprint/kaynak satırı hash doğrulaması uygulandı; yeni
anahtar exit 1/REDACTED testi, default kurallar ve iki tarama korunur.
K-202 beyan sonrası türetilen kanıt özeti yenilendi.

K-207 başarılı ad çözümlemesini hash üyeliğine taşıdı; full ad listesi
yalnız A001 önerisinde üretilir, A002 ve exact-ad kararı değişmez. Oracle
26.624 karar, golden/morfoloji/LSP ve mimari kapıları geçti; exact önce/
sonra performans kanıtı açık. K-206 PG sonucu bellek deneyi GB-041 olarak
orta/açık kaydedildi; 16 MiB sonuç bütün driver belleği tavanı değildir.

K-207 ilk exact ölçümü: 29be85b → 94de420 aynı M4/Rust/release/25+2
koşulunda 20k p95 22.169,906 → 2.961,638 ms. Raw sample ve tarihçe
[ölçümlerde](olcumler.md). Kapsam maliyeti ve 1 sn hedefi açık;
incremental parser/cache veya genel platform SLA eklenmedi.


K-207 kapsam dilimi kapalı: temiz exact 9e80b69 release/25 örnek/2 ısınma
20k LSP p95 165,137 ms; aynı exact kaynakta 1800 sn/264.343 döngü soak
geçti. Derleyici RSS medyanı 8.144→8.160 KiB, LSP 19.088→17.568 KiB.
Ham örnek/çevre ve tarihçe [ölçümlerde](olcumler.md). 728/728 faz,
26.624 ad oracle ve 4.096 kapsam işlemi oracle karşılaştırması geçti.
K-207 KISMEN; full didChange ve incremental/cache kapasitesi açıktır.

K-206 native okuma akış toplamasına geçti: sonuç sınırından sonra çıktı
biriktirilmez; borrowed metin kopyalanmadan denetlenir. Hata önceliği ve
mevcut read retry/transaction/API korunur. Tek wire satırı/driver RSS
bütçesi GB-041'de açık; exact native kabul ve RSS kaydı aşağıdaki kapanışta saklıdır.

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

### ürün E özelliklerinin ana kaynak hattı — K-213

[ADR-086](../adr/086-site-hatlarinin-birlestirilmesi.md) mevcut ürün E
parola üretimi/TOTP/SMTP, rota birimi, görünüm, görsel ve gizli değer
yüzeylerini K-208/K-209 bcrypt/IP ile aynı hatta toplar. Ürün kabulü
dosya kontrolüyle değil bütün proje `dil dene .` ile alınır. Ham ürün E
şablonu normal katalog üretimini ister. Exact source/CI kapanışı beklenir;
canlı dağıtım ve otomatik parola göçü bu işte yapılmaz.

K-213 clean source kabulü: source e09493e, beyan/ikili/test 0531432;
769/769 faz, beş bütün proje 242/242, 187 paket offline vendor ve
macOS arm64 iki-clone eşliği geçti. Exact [kayıt](incelemeler/k213/README.md).
İlk Linux CI'ın test Git kimliği bağımlılığı düzeltildi; son uzak CI
kapanışı beklenir. Canlı dağıtım ve otomatik parola göçü açık kalır.

K-213 compiler gerçekleme/test/belge dilimi kapandı. Eski ürün E
sunucu hattı ile master aynı kaynak geçmişinde; ürün CI/sunucu pininin
bu kaynağa geçirilmesi ve canlı giriş/IP kabulü ürün tarafının işidir.
Otomatik bcrypt→Argon2 ürün göçü henüz uygulanmadı.

### K-214: Anonim açık depo kanıtı

Müşteri ve altyapı kimliği anonimleştirildi; yeni içerik hash politikasıyla
CI içinde denetlenir. Eski geçişler K-214 sırasında maskeli dökümle ayrı
karar bekledi; K-215 için kullanıcı temizliği onayladı. Tarihsel ölçümler
eski kaynak kimliklerini korur; yeniden açılış ve
GitHub PR önbelleği temizliği ayrıca onay/teyit ister. [Kayıt](incelemeler/k214/README.md).

### K-215: Önceki ürün geçişleri ve bağımsız yerel yama

K-214'te ayrı bırakılan geçişler kullanıcı onayıyla anonim kaynak soy ağacına
taşınır; eski fingerprint istisnaları kaldırılır ve ilk commit dahil tüm ata
geçmişi denetlenir. Compiler/fuzz PostgreSQL yaması path bağımlılığıdır;
derleme self Git deposu veya credential gerektirmez. SBOM gerçek build
commit'ini ve yerel paket baytlarını kayıtlı SHA-256 ile doğrular.
Tarihi ölçümler yeni kaynakta koşulmuş sayılmaz. GitHub PR refs/cache teyidi
ve yeniden açılış onayı açıktır; depo gizli kalır.

K-215 yerel makine doğrulaması tamam: 771/771 test, bütün yayımlanmış
ref geçmişinde sıfır gizlilik eşleşmesi ve iki temiz klon ikili eşitliği.
Güncel master uzak CI'ında altı iş hesap ödemesi/harcama limiti nedeniyle
başlamadı; test adımı sıfır. Linux/Windows ve uzak kapı kanıtı açık kalır.
[Hesap engeli kaydı](incelemeler/k215/ci-hesap-engeli.json) ve GitHub destek
teyidi tamamlanmadan yeniden açılış hazırlanmış sayılmaz.

### K-216: Git2 ve Gitsrv üzerinde koşular

Kullanıcı CI koşularını özel Git2/Gitsrv sistemine taşıdı. Ana GitHub kaynağı
merbay-erp/zee, Enterprise yalnız aynadır; ikisinde Actions kapalıdır.
Forgejo akışı tam Linux faz/kalite, gizlilik/sır, tedarik/offline vendor ve
WASM kapılarını exact seçili kaynakta çalıştırır; ilgisiz özel dal/etiket
almaz, PR kodu otomatik çalıştırılmaz. Uzak sonuç doğrulanınca kaydedilir;
Windows runtime kanıtı ve GitHub destek teyidi açık kalır.
[Karar](../adr/088-git2-gitsrv-kosulari.md).

İlk Linux koşusu #20'de 770/771 test geçti. Tarihsel karşılaştırma kanıtı
özgün ölçüm SHA'sını korur; anonimleştirilmiş kaynak soyu K-214/K-215 exact
eşlemesi ve HEAD atası şartıyla doğrulanır. Eski kaynak nesnelerini çekmek
gerekmez. Bozuk/çelişkili/ilgisiz eşleme hermetik testle reddedilir. Gitsrv
Go eşdeğerliğini doğrulanmış Go 1.26.1 aracıyla gerçekten çalıştırır.

## K-217 — Tek merkez ve dal incelemesi

Ürün talebi §2: site temiz içerik, issue formları, özel Forgejo MSVC
çapraz akışı ve incelenmiş action pinleri ana hatta uygulanır. Snapshot
compiler/CLI genişlemesi core freeze kanıt zinciri olmadığı için kapatılır.
Dal yedekleri özel; uzak silme ve CI teyidi henüz açıktır.
[Dal kararları](incelemeler/k217/README.md). Dil/spec/tanı/API değişmez.

### K-218 — Bellek oran backend'i

[ADR-089](../adr/089-bellek-oran-deposu.md) ile `--web-oran-deposu bellek`
güvenli proxy'de süreç başına oran sayacı seçer; varsayılan ortak dosya kotası
korunur. Oturum/revoke kalıcı paylaşılır. Çok worker ve restart ortak kota
vermez; proxy'de ortak limit gerekir. PostgreSQL ve §3/2 kota ayarı/tahliye
açıktır. Exact 1800 sn soak ve gerçek ürün yük kabulü kapanış kanıtına eklenir;
yalnız yerel ilk testlerle performans/sürüm hazır ilan edilmez.

K-217/K-218 kapanış (14.10.2026): §2 dalları temiz içerik/gerekçeli kapatma
ve exact lease silme ile tek master'da toplandı. Süreç başına bellek oran
seçimi gerçek ürün yükünde 54→2638 tek-worker ve 54→5079 iki-worker
istek/sn gözlemiyle, exact 1800 sn soak %0 RSS büyümesi ve Gitsrv #24
başarılı sürekli akışıyla kabul edildi. Kaynak 4e351d34, exact beyan 5a3cb270,
uzak kanıt 4077efe28; [tam kanıt](incelemeler/k218/README.md). Varsayılan
ortak kota ve kalıcı oturum paylaşımı korunur; explicit bellek seçiminde
proxy ortak saldırı bütçesi gerekir. Windows runtime/RC/usability ve
§3/2–5 açık kalır; bu değişiklik V1 hazır veya canlı yükseltme değildir.

### K-219 — Bellek oran ayarları

[ADR-090](../adr/090-web-oran-ayarlari.md) / RFC-0032 ile yalnız explicit
bellek backend’i için `--web-oran-siniri`, `--web-oran-kapasitesi` ve
`--web-oran-doluluk` eklenir. Varsayılan 100/60 sn, 32768 ve reddet;
en-eski yalnız uç nokta pencerelerini çıkarır, login/CSRF canlı sayaçları
korunur. Tahliye ile uç nokta kotası sıfırlanabilir; proxy ortak saldırı
bütçesi gerekir. Dosya backend’i ve kalıcı oturum paylaşımı değişmez.
Kod/test/spec aynı dilimdedir; exact 1800 sn soak, 786/786 yerel faz, ürün
kapasite yükü ve Gitsrv #26 kabulü [kanıt sayfasında](incelemeler/k219/README.md)
tamamlandı. Ürün sunucusu yükseltilmedi.

### K-220 — Ürün HTTP POST ve başlıklar

[ADR-091](../adr/091-http-post-baslik-ve-gizli-ortam.md) / RFC-0033: native
HTTPS GET/POST, başlık ve metin gövde, açık 1..30000 ms süre; Metin sözlüğü
Sonucu (`durum`, `gövde`). Ortam sırları yalnız explicit ana proje listesiyle
okunur; yeni sır taşıyan işlem iz kaydında/replay’de kapalıdır. Kanonik HTTP
JSON helper bool/metin ayrımını korur. Eski GET ve Rust facade değişmez;
WASM yeni native adaptörü açmaz. Ürün Turnstile helper ve yerel TLS testleri
aynı dilimde; tam faz/Gitsrv sonucu [kabulde](incelemeler/k220/README.md) kapanır.
Sunucu/ürün rotası ve otomatik kayıt/e-posta entegrasyonu ürün tarafındadır.

K-220 / K-174: exact gerçek ürün talebiyle üç contextual kalıp eklendi; syntax gözlem penceresi 14.10.2026–11.11.2026 olarak bilinçli yeniden başladı. Core freeze ve insan/RC kapıları sürer; V1 tamamlandı olarak gösterilmez.

K-220 CI kabul düzeltmesi: sentetik localhost PKCS12 kimliği exact hash/kaynak doğrulamasıyla sır taramasında tanınır; başka anahtarlar reddedilir. Dil/HTTP çalışma davranışı değişmez, Gitsrv tekrar kabulü beklenir.

K-220 makine kabulü: kaynak 488dc7d, exact CI 3d7ff93 / Gitsrv #29 başarılı; 801/801 yerel faz ve bağımsız kullanım rehberi temiz. Compiler kaynağı kapanışta değişmedi; canlı entegrasyon ve sunucu yükseltmesi ürün tarafında kalır.

### K-221 — Bilinmeyen seçenek tanısı

CLI seçenek bölgesindeki bilinmeyen `--` artık dosya okunamadı hatasına
dönüşmez; seçenek ve etkin sürümle exit 2 döner. `çalıştır` kaynak yolundan
sonraki program argümanları korunur. Eski ikili yeni runtime ayarlarını
kendiliğinden desteklemez; rollback ayar uyumu ayrı kalır.

### K-222–K-225 — Ürünleşme kanıtları ve pilot sınırı

Hermetik gerçek PostgreSQL TLS/NULL dedicated kapısı; anonim mevcut dilde
parola rehash/form helper kabulü; beş doğrudan spec testi ve sınırlı pilot
destek politikası eklendi. Lisans, insan/temiz fiziksel/minOS ve destek
teyidi açık; yeni compiler özelliği veya canlı migration iddia edilmez.

### K-226 — Exact build kimliği

`dil sürüm --json` source SHA/tarih/kanal/dirty verir; metin sürümü bunları
gösterir. LSP zeeBuild ve worker X-Zee-Build/startup aynı kayıttır. Tarih
source commit UTC günüdür; yeniden derleme duvar saatini ikiliye gömmez.

### K-229 — Yazmadan biçim denetimi

CI için `dil biçimle --denetle <dosya|proje>`: uygun biçim0, fark1; kaynak
içeriği/mtime/izin değişmez. Default biçimleme writer aynı şekilde sürer.
K-226 dirty işareti conservative tüm kaynak ağacı değişikliklerini kapsar.

### K-228 — SQL yazmadan göç planı

`dil göçür --durum|--kuru [proje]` bütün/bekleyen migration'ları gösterir.
Plan read-only snapshot'tır; tablo yokken metadata oluşturmaz. Default
apply tek transaction/advisory lock ile sürer; göç credential/SQL basılmaz.

K-223 native parola kabul koşucusu gerçek PostgreSQL üzerinde yedi vakayı
atlamadan denetler; strict rapor sözleşmesinin dokuz ret testi vardır.
[Koşucu ve C027/live sınırları](parola-goc-ci.md).

K-235 test kanıtı DB kaynak bütçelerini gerçek PostgreSQL'de tam eşik ve
bir fazla retle doğrular; production limitleri değişmez. İki kısmi spec
kaydı DB bütçeleri ve CLI/LSP/SBOM kimlik eşliğiyle kanıtlı oldu.

### K-234 — Projede sürümlü runtime ayarları

`dil çalıştır <proje-klasörü>` [zee.ayar](zee-ayar.md) profilini okur;
CLI override, unknown ordinary uyarı, unknown security ret. İlk destek
zee-ayar-1 yetenekli 0.8.0-dev; gerçek 0.7 rollback kabulü açık kalır.

### K-232 — Ekli SMTP e-posta

[Ekli kalıp](../rfcs/0034-ekli-eposta.md) native ortamda PDF/PNG/JPEG/WebP
readonly ek, Reply-To ve HTML/düz alternative sağlar. Dosya-okuma ve ağ
izinleri gerekir; IO izi ve WASM bu çağrıda başarı üretmez. Sır içermeyen
C029 ve DATA yanıt kaybında belirsiz teslim; otomatik retry yok. Queue/live
provider/ürün kabulü açık. Eski plain tel biçimi K-232'de korunur.

K-233 [pilot compiler seçici](derleyici-secici.md) exact yerel signed paketi
proje piniyle seçer; kurulum/indirme/apt/container/global shim değildir.
Config projede compiler capability guard ve fail-closed kontroller vardır.

### K-236 — SMTP hata ayrıntısında sır maskeleme

Eski plain ortam/explicit SMTP kalıplarının C029 hata mesajı artık sunucu
AUTH echo’sunu, URL/credential veya host ayrıntısını taşımaz; sabit güvenli
mesaj döner. Hata mesajını ayrıştıran uygulamalar C029 kodunu ve Sonuç
başarısını kullanmalıdır. İleti tel baytları, TLS/deadline ve retry yokluğu
korunur; başarısızlık teslim edilmedi garantisi değildir.
[ADR-099](../adr/099-smtp-hata-maskelemesi.md), gerçek native/CLI AUTH535
kabulü ve exact `smtp` regression aynı güvenlik dilimindedir.

### K-237 — SMTP yanıt büyümesinin okuma öncesinde kesilmesi

LF/EOF vermeyen sunucu artık mevcut 16 KiB SMTP yanıt sınırını String büyüterek aşamaz. Tam sınır ve geçerli tel baytları korunur; taşmada UTF-8 hata önceliği sınır reddindedir. K-236 güvenli hata maskesi aynı; ayar/grammar göçü veya retry yoktur. [ADR-100](../adr/100-smtp-yanit-okuma-siniri.md): sabit BufReader ön okuması, TLS/kernel/RSS ve eski plain timeout/MIME deadline bu payload sınırından ayrıdır.

### K-238 — HTTPS tedarik bağımlılığında rustls güvenlik yaması

Compiler ve fuzz kilitleri `rustls 0.23.46`ya yükseltildi; `ureq 3.4.0`,
kullanıcı kalıpları ve ayarlar değişmedi. Dört RustSec advisory için ignore
eklenmedi. [ADR-101](../adr/101-rustls-advisory-yamasi.md) standart ring
config ile upstream tetik koşullarını ayırır; dört ayrı ürün exploit'i
iddia edilmez. Yeni ikili/SBOM yeniden üretilecektir; tarihsel artifact ve
imza kayıtları bu yamaya aitmiş gibi değiştirilmez.

K-239 özel CI bağlantılarını yayınlanabilir inceleme raporundan ve yalnız
izole çalışma geçmişinden kaldırır; özgün kayıt dış kanıt paketinde korunur.
K-232 intrinsic kayıt testi 25 kimliği ve MIME Ağ/geri-alınamaz etkisini
bilinçli sayar. K-236 C029 kimliği korunur; fixture özeti yalnız teslim
sonucu belirsizliği ve hata maskelemesini açıklayan editoryal güncellemedir.
K-238 mevcut GET yürütmesi HTTP handler’a taşınarak 900 satır mimari sınırı
korunur; deadline, C018 ve tel davranışı aynı kalır.

### K-241 — Temiz sürüm klonunda doğru build kimliği

Sürüm üreticisinin kendi logları kaynak klonunun dışına taşındı. Her klon
derleme öncesi/sonrası temiz kalmalı ve gerçek `dil sürüm --json` exact
kaynak SHA'sı ile `dirty: false` bildirmelidir. Aynı hash'e sahip iki kirli
ikili veya değiştirilmiş klon artık çıktı oluşturamaz. Dil anlamı, build.rs
kirli-ağaç denetimi ve mevcut imza/platform sınırı korunur.
[ADR-102](../adr/102-surum-klonu-ve-build-kimligi.md).

### K-242 / K-243 — COMMIT fault kanıtı ve kaynak ZIP güvenilirliği

Native parola test koşucusu yedi TLS vakasına dört owned loopback kontrol
ve COMMIT fault vakası ekler; C027 ve tekrar etmeme davranışı korunur.
Salt SQLSTATE ile rollback sonucu çıkarılmaz. Strict skor kartı ve proxy
negatifleri normal Cargo kapısındadır; canlı ürün kabulü ayrı kalır.
Kaynak ZIP başlangıç SHA'sını tek kez çözer, Türkçe dosya adlarını NUL
listeyle okur, canonical depo dışı/metadata/kaynak çıktısını reddeder ve
yayın öncesi gerçek byte/comment/manifest eşliğini denetler. Yerel arşiv
aracı Python3 standart kitaplığını gerektirir. Dil/config göçü gerekmez.
[ADR-103](../adr/103-native-commit-belirsizligi-kaniti.md),
[ADR-104](../adr/104-exact-kaynak-arsivi-siniri.md).

K-244 Windows kaldırıcı receipt yollarını artık LiteralPath olarak okur,
hashler ve siler; `bin[1]` gibi adlar yabancı `bin1` dosyasını seçmez.
Checksum/Zorla/manifest sözleşmesi korunur. Altı gerçek geçici PowerShell
macOS senaryosu yerel kabul; fiziksel Windows/minOS kabulü ayrı kalır.
[ADR-071](../adr/071-kurulum-kaldirma-sozlesmesi.md).

K-245 sınırlı POSIX credential launcher, mevcut çalıştır argv ve proje
izinlerini korur;14 actual vaka Cargo kapısına bağlıdır. Tam P25 veya
Windows/systemd/canlı ürün kabulü değildir (ADR-105/GB-068).

K-246/P13 (ADR-106/GB-069) worker host identity+ayrı readiness ve sahipli
cleanup pilotudur; public launcher cleanup bug'ı temiz c67a69e üzerinde 25-vaka kabulüyle kapandı.
Tam request drain/reload/metrics ve P14 socket devir açıktır.
K-247/P09 (ADR-107/GB-070) dar idempotent SQL queue helper'ıdır;11 native
PG crash/COMMIT observer ve16 validator temiz c67a69e kabulündedir. Canlı ürün adoptionı, SMTPretry ve full P08 açık kalır.

K-249/P21 (ADR-109/GB-071) tek anonim TR–EN article fragmenti, plain
Metin slotları ve sabit sözlüktür. Dört kaynak testi, yedi native CLI
snapshot/XSS/ret senaryosu mevcut grammar/API ile temiz c67a69e kabulündedir. Genel layout/i18n ve gerçek ürün/P08 kabulü açıktır.

K-245–K-249 [temiz pilot kabulü](urunlesme-pilot-k245-k249.md)
`c67a69e6ed9c24c4a540a55eeaaa986a348a2de3` üzerinde 895/901 faz,
0 başarısız/6 dedicated atlama; ayrıca 28 PostgreSQL, credential14,
supervisor25 ve iki Python sürümünde TR–EN7+4 ile kanıtlıdır. İki temiz
klondan Mac ARM64 ikilileri eş ve dirty=false; yeni sır istisnası yoktur.
Lisans/insan/fiziksel/tam ürün/uzak CI/RC kapıları ve genel P09/P13/P14/
P21/P25 kapsamı açık kalır. Takip belge commit'i test kaynağı değildir.

### K-252 SMTP süre düzeltmesi

Native düz metin SMTP artık tek mutlak bütçeyi bağlantı ve SMTP/TLS okuma-yazmalarında korur. Yavaş parçalı yanıt süreyi yenilemez; C029/no-retry ve API aynıdır. Sistem DNS iptali yoktur. Göç gerektirmez; [ADR-110](../adr/110-smtp-mutlak-sure-butcesi.md).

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


## 15 Ekim 2026 temiz teknik kontrol noktası

[K-250–K-256 kontrol noktası](urunlesme-kontrol-noktasi-20261015.md)
exact temiz d42f147 üzerinde faz904/913 (0 başarısız/9 dedicated atlama),
ayrı PostgreSQL41, DB hazırlık13, native drain4, credential14, worker25 ve
iki Python sürümünde TR–EN7+4 kabulünü kaydeder. K-252 exact regression ve
beyan zinciriyle kapalıdır. K-253 mevcut admitted handler'ı SIGTERM sonrası
bitirir; final1800s soak hâlâ gereklidir. K-254 uzun handler heartbeat ve
K-256 verifiedTLS1.1 capable-positive ret kanıtı artık çalışma ağacı
adayı değil, bu exact kaynakta yerel kabuldür. Metrics/socket/dispatcher,
gerçek ürün, insan/platform ve RC/release kapıları açık kalır. Kaynak
kimliği daha sonraki belge veya özellik commit'lerine taşınmaz.

## K-262 — Mevcut web oran CLI argüman kayması

Temiz17b preexisting CLI bug kanıtlıdır: mevcut dört değerli oran seçeneği kaynak öncesi tüketilmediğinde APP_ARG yerine bellek görünür. K-262 dar kaynak öncesi skip onarımı, kaynak sonrası oran argümanları ve eski globalproxy sınırını korur. Yeni flag/grammar/export yoktur. Dar bugfix KAPALIDIR: kaynak commit `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179`, olumlu/olumsuz gerçek CLI testleri, ADR-121 ve `regression/v2.tsv` içindeki `web-oran-program-argumani` exact fixed_by kaydı semantic-bugfix/core-freeze correctness zincirini tamamlar. Final exact RC ve birleşik özellik kabul kapıları AÇIKTIR; bu kayıt sürüm veya ürün adoption kapanışı değildir.

## K-257–K-260 — v0.8.0-dev için sınırlı yerel aday profiller

Native proxy worker için `--web-metrik-fd` içeriksiz request ve gerçek PG pool
sayaçlarını inherited nonblocking FIFO'ya yollar; best effort'tür, endpoint veya
v1 facade export açmaz. Credential launcher tek `--native-metrics-fd` capability
ile bu metadata kanalını aktarır; default noinherit korunur. Socket control
FD'leri credential launcher üzerinden desteklenmez.

Native Unix host için dört kaynak-öncesi seçenek eklenir: `--web-listener-fd`,
`--web-ready-fd`, `--web-activate-fd`, `--web-generation`. Bunlar explicit proxy
origin/worker port, exact owned listening TCP socket ve fresh control/receipt
ister; arbitrary descriptor/stdio/role aliases sessiz exit2 ile kaynak/config
okunmadan reddedilir. Successful accept native inherited profile'da admission'dır;
TERM sonrası admitted stream tamamlanır. Default direct bind değişmez.
Süreç belleği quota seçimi inherited overlap'ta reddedilir; shared JSON resetlenmez.

`scripts/job-dispatcher.py` sabit SQL niyetini1..100 tick pilotuyla yürütür.
Belirsiz COMMIT/timeout/sinyal otomatik replay/fail yazımı yapmaz; üç bilinen
rollback denemesi deadletter'da durur. Log pipe doluysa bounded kayıt düşer,
SQL ilerlemesi bloklanmaz. Genel scheduler/cron veya dış SMTP/PDF effect açılmaz.

Listener17/FD16, metrics8, credential7+2 ve dispatcher11 çalışma ağacı aday
kanıtlarıdır. Finalclean/900sn/1800sn/ASAN RC ve gerçek ürün/platform kabulü bu
sürüm notundan üretilmez. [Dar kullanım](job-dispatcher.md),
[native listener](native-listener.md) ve ADR-116–119 açık kapsamı korur.

Güncel ek sınır: K263 owned-host cleanup dar düzeltmesi ac077e31 ile commitlendi; yukarıdaki yerel
aday makbuzları birleşik finalclean özellik kabulü değildir.
K262 dar source/argv düzeltmesi 7c56518c ve exact provenance4d8edeb2 ile kapalıdır; ortak özellik kabulü açıktır.

Kanonik güvenlik sırası: atomik K-263 owned-host cleanup düzeltmesi GB-077 ile `ac077e31e761e401eedc5140a8035fd02f2a19ba` kaynak commitinde tamamlandı; K-262 dar CLI bugfix `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179` ve exact provenance `4d8edeb2a9f4453d2f28481ecd550bf8ba5f2032` ile kapandı. Ortak temiz özellik kabulü ayrıca beklenmektedir. Kaynak `54a8d6dc0efb060ae5644b37546da40ad03ee035` ile commitlenen özellik dilimlerinin kayıtları K-257/GB-078, K-258/GB-079, K-259/GB-080 ve K-260/GB-081’dir; ADR-116–119 numaraları korunur. Önceki immutable dış-stage makbuzlarının geçici GB etiketleri tarihsel kanıttır, kanonik yeni kayıt kimliği değildir. Finalclean/900sn host/1800sn soak/RC kabulü bu revizyonda ileri sürülmez.

## K-263 — Sahipli supervisor EPERM geçişi

K-263/ADR122/GB077 dar host correctness adayıdır: gerçek sahipli worker EPERM/WNOWAITNone geçişi artık tek mutlakgrace deadline içinde heldleader üzerinde gözlenir. Persistent ambiguity/returncode-set/ECHILD failclosed, canlı descendant temizliği ve foreigngroup sınırı korunur. Ayrı8 lifecycle testi +Cargo wrapper1 mevcutworker25 sayısını değiştirmez. Compiler source/API/grammar, performans/soak ve K262/featurewave kapsamı değişmez. Dar host source commit ac077e31e761e401eedc5140a8035fd02f2a19ba ve 905/914 faz kapısı tamamlandı; birleşik özellik finalclean gate AÇIKTIR; tamamlanmış release/adoption iddiası yoktur.

## K-264 — Kritik işlevlerde dar sorumluluk incelemesi

[ADR-123](../adr/123-kritik-islev-secici-taban-incelemesi.md) dört yeni kayıt ve yalnız govde tabanını gerekçeli kabul eder. Bütün diğer satır değerleri/eski kimlik/global paylar korunur; gerçek islev_egilimi denetimi64 kayıtla geçmiştir. Kaynak davranışı değişmez; fullclean/RC/soak/ürün kapıları ayrı açıktır. Mevcut olmayan parser/MIME kapsamı varmış gibi gösterilmez.

K-257–260 birleşim adayında seri tam faz 924/936 geçti, başarısız0/atlanan12; kaynak+belge93 dosya koşu boyunca aynı hashte kaldı. Ayrı fmt/clippy, katalog1+tazelik6, spec214 ve işlev64 kapıları geçti; sırtaraması/sürekli güvenlik temizdir. İlk başarısız koşu (paralel Cargo binary-pin değişimi ve korpus ürün politikası receipt yetkisi eksikliği) dış immutable kayıtta korunur. Bu sonuç finalclean, dedicated DB/native, 900sn host,1800sn soak veya RC kabulü değildir.

K-257–260 kaynak commit `54a8d6dc0efb060ae5644b37546da40ad03ee035` öncesi tam faz926/938 geçti, başarısız0/atlanan12; dondurulan97 kaynak+belge aynı kaldı. K-259 minimal `native-listener-late-eof` vakası introduced_by=- ve exact fixed_by bu SHA ile takip provenance dalgasında kaydedilir; gerçek Unix replay ayrı nonempty testtedir, Unix dışı native vaka açıkça ignored kalır. Semantic-change/dogfood-change beyanları K-259/ADR-118 ve gerçek B5/B6 provenance zincirine bağlanır. Bu kaynak/provenance kapanışı finalclean/native900/soak1800/RC veya ürün adoption kapanışı değildir.

## K-265 — Exact kaynak dış RC kanıtı

[ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) sourceS/historyE self-reference doğruluk boşluğunu explicit dış immutable paketle ele alır; kaynak eşdeğerliği/bypass yoktur. İzole25 sentetik protokol+9 kısa ownedprocess test dilimi, tam4ASAN2Miri/rawhash/initialsourcecorpus/erkenHEADpin/streamingdizinbütçesi negatiflerini kapsar. K-265 kaynak commit’i `1367ce1a7d0281d8a7f3d9307021afbc452da15f` ile kayıtlıdır: kaynak öncesi tam faz928/940 geçti, başarısız0/atlanan12; son EOF boşluğu düzeltmesi sonrası25 protokol testi yeniden geçti. Final gerçek cleanS uzunASAN/Miri kampanyası,900/1800/release/ürün adoption kapıları açıktır. Kullanıcı AGENTS değiştirilmez, exactsourceS ve append-only arşivE ayrımı açık tutulur.

## K-267 — Typed credential/native listener bileşimi

[ADR-125](../adr/125-credential-native-listener-kompozisyonu.md) mevcut D3/P25 ve B5/B6 ürün ihtiyacını dar Unix host profilinde birleştirir. Credential okumadan all-or-none FD/rol/socket/port/argv doğrulaması, native child tarafından devralınmayan ayrı startup FIFO ile PID/generation/binary kimliği ve varsayılan noinherit korunur. İki normal Cargo vakası model/subprocess5 ile gerçek native crypto/overlap/metrics/admission/cleanup5 kampanyalarını ayırır; alt-senaryolar eşsiz toplam diye sayılmaz. İzole dirty d53 kısa aday kanıtı final temiz kaynak kabulü değildir. P25 bütünü, Windows/systemd/file-native sır aktarımı, canlı benimseme ve 900/1800/RC kapıları açıktır. GB-083 bilinçli capability sınırını kaydeder; yeni grammar/compiler/public Rust API eklenmez.

K-267 doğrulama bakımı: macOS nativeTLS platform hazırlığı, mevcut SMTP IO
iptal testinin ölçülen kısmından önce tamamlanır; 60 ms IO bütçesi, iki saniye
takılma koruması ve sessiz peer değişmez. Production davranışı, tanı, test
sayısı ve normatif sözleşme değişmedi. Önceki iki tam matrisin aynı SMTP
korumasında kalması korunur; K-267 son tam faz koşusu 930/942 geçti, 0 kaldı, 12 atlandı; koşu boyunca 40 kaynak dosyası değişmedi. Final temiz kaynak ve uzun kabul kampanyaları ayrı kalır.

### K-268–K-270 yerel pilot kapasitesi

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

### K-271–K-274: dar native geliştirme ve host profilleri

Native web fixture kiti20 hazırlık ve ayrı owned PG/HTTP4 senaryosu sunar;
TR/EN liste-detay golden9HTTP/5Zee eski7+4 çıktısını korur. Yönetilen modül aracı
yalnız yeni owned scaffold/metadata/journal içindir, SQL migration yürütmez.
Supervisor `--readiness-ttl-seconds` verilmezse eski davranışı korur;
DB hazırlık `--rounds` default1, explicit finite2–1000 ve `--interval`2–60s'dir.
Config yenileme yalnız atomic `zee.ayar` replace +HUP ile yeni worker okumasıdır.
Grammar/public Rust API değişmez; çok ürün/platform/P08 ve final clean/uzun
kampanya kabulü bu kısa pilotlarla kapanmaz.

### K-275 — Sabit yerel PDF örneği

K-275/ADR-133/GB-091 sabit owned PDF host profili: mevcut Zee JSON örneği, exact ReportLab4.4.9/pypdf6.10.0/Pillow12.3.0, stdlib8 normal ve hostbackend8 explicitignored ayrımı. Sabit kaynak/font/notice, bounded job/output ve nofollow roller korunur. Finalclean S native emitter+backend8 ortak kohortu ayrı zorunludur; tarihsel dirty kanıt temiz S sayılmaz. P11/B3 Zee içinden invocation/resmi signedplugin, ürün/adoption/P08/platform ve proje lisansı açıktır; full900/1800/RC/soak/kurulum kabulü ileri sürülmez. Yeni grammar/compiler/dependency/FFI yoktur; global Python/Codex runtime kurulumu varsayılmaz.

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

Geliştirme kaynağı S için [yerel teknik kabul](urunlesme-final-kabul-20261015.md) kaydedildi: gerçek native web/PDF/SMTP/PG profilleri, Linux taşıyıcı ve konteyner denemeleri, uzun koşular ve kaynak kimlikli teslimler. Kullanıcıya yeni production compiler davranışı veya yeni sürüm etiketi eklenmedi; önceki0.7 K-086 göçü ve legacy rollback reddi korunur.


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

## K-281–K-294 yeni teknik aday dalgası

Güncel kaynak/aday test/eksik kabul ayrımı [ikinci dalga kaydındadır](urunlesme-ikinci-dalga-20261015.md).
İmzalı PDF hostu, sürekli hizmetler, SQL modül yaşam döngüsü, kaynak kapsamı,
`dene` HTTP/DB köprüsü, editör eşitleme/cache/lint, TR–EN bileşimi ve içerik/medya
başlangıcı eklendi. Önceki S1/E1 kabulü bu yeni kaynağa aktarılmaz. K-294
regression follow-up ve temiz exact normal/dedicated/RC/Miri/soak kapıları
bitmeden dalga tamamlandı sayılmaz; C1/P33 araç retleri açık tutulur.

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
