# RFC-0052 — Hata sınıfları: yakalanabilir hatalarda ortak karar alanı

- **Durum:** **kabul** (12 Aralık 2026) — `hatanın sınıfı` gerçeklendi
  ([ADR-194](../adr/194-hata-sinifi.md), spec/15 §3a). Aşağıdaki "İlk eşleme
  taslağı" tarihseldir; bağlayıcı tablo spec/15 §3a'dadır. Kabul ölçütlerinden
  ürün H aynasının yeniden yazımı yapılmadı (ADR-194, Sonuçlar).
- **Tarih:** 12 Aralık 2026
- **İş:** K-462
- **İlgili belgeler:** [spec/15](../spec/15-yapilandirilmis-hata-degeri.md)
  (yapılandırılmış hata değeri, K-091),
  [spec/23](../spec/23-yetkinlik-ve-outbound-guvenligi.md),
  [spec/31](../spec/31-dns-ve-posta-kimlik-dogrulama.md),
  [docs/hata-katalogu.md](../docs/hata-katalogu.md), ADR-059 (core freeze)
- **Ürün kanıtı:** ürün H'nin depo içi aynası (aşağıda) ve ürün J'nin karar
  tablosu (12 Aralık 2026). İki üründe tekrar eden sürtünme.
- **Freeze sınıfı:** `dogfood-change` (ürün J, K-462).

## Özet

Yakalanabilir hatalar bugün `kod` ve çoğu alanda `veri` içinde bir `tür`
taşır. Program hatadan sonra ne yapacağına (yeniden dene, vazgeç, sessizce
bitir) karar vermek için her alanın `tür` listesini elle saymak zorundadır ve
bu listeler alanlar arasında tutarsızdır. Bu RFC, var olan `kod` ve `tür`
değerlerini değiştirmeden her yakalanabilir hataya kapalı kümeden tek bir
**sınıf** ekler. Ürün kanıtının desteklemediği her şey (işletim sistemi
düzeyi ayrımlar, hata sayaçları, örneklemeli log) kapsam dışıdır.

## Bugünkü durum

12 Aralık 2026 envanteri (`compiler/src`):

| Kod | Alan | `tür` sayısı | Not |
|---|---|---|---|
| C030 | ağ bağlantısı (gelen, giden, STARTTLS) | 16 | bağlanma hatalarında yalnız zaman aşımı ayrıdır |
| C018 | HTTP istemcisi | 8 | |
| C033 | DNS | 8 | katalog hepsini "geçici" sayar; alan yok |
| C032, C016 | kodlama, bayt, JSON | 15 | `konum` da taşır |
| C034 | posta kimlik doğrulama | 16 | |
| C035 | kripto ilkelleri | 3 | |
| C025 | PostgreSQL | yok | `sqlstate`, `hata_sinifi` taşır |
| C013, C022, C028, C029 | dosya, web oturumu, TOTP ve gizli değer, e-posta | yok | `veri` boş |

Gözlemler:

- **Aynı durum, farklı ad:** ad çözümleme C018'de `ad_çözümleme`, C030'da
  `çözülemedi`; bağlantı kurulamaması C018'de `bağlantı`, C030'da
  `bağlanamadı`, C033'te `ağ`. Boyut sınırı için altı ayrı ad vardır
  (`boyut_aşımı`, `yanıt_boyutu`, `sınır`, `kaynak_sınırı`, `bütçe`,
  `uzunluk`).
- **Karar bilgisi yok:** hiçbir hata "yeniden denemek anlamlı mı" bilgisini
  taşımaz. Bu bilgi yalnız belge metninde ve mesajlarda geçer.
- **İki anahtar:** çoğu alan `tür`, PostgreSQL `hata_sinifi` kullanır.

## Ürün kanıtı

### Ürün H (depo içi ayna)

`dogfood/urun-h/baglanti-yankisi/ana.dil` okuma hatasında `tür` değerini beş
düzey iç içe koşulla sayar: `kapandı` sessiz bitiş, `zaman_aşımı` ve
`kapanıyor` geçici yanıt (4xx), `satır_uzun` ve geri kalanı kalıcı yanıt
(5xx). `dogfood/urun-h/giden-teslim/ana.dil` bağlanma hatasının `tür`üne
bakmadan hepsine aynı geçici durum kodunu verir; yasak hedef ya da geçersiz
adres gibi yinelenmesi anlamsız hatalar ayrılmaz. Posta teslimi geçici
ve kalıcı hatayı protokol gereği ayırmak zorundadır.

### Ürün J (karar tablosu)

Ürünün başka dillerdeki uçları hatadan sonra dört karardan birini verir.
Tablo ürün ekibinden 12 Aralık 2026'da alındı; ürün ve protokol adları
çıkarıldı.

| Senaryo | Karar |
|---|---|
| Bekleyen iş yok | hata değil; olağan aralıkla yeniden sor |
| İş sorgusunda karşı uç kapalı, ad çözülemedi, zaman aşımı, TLS hatası | logla; beklemeyi iki katına çıkar (üst sınırlı); yeniden sor |
| İlk başarılı sorgu | bekleme olağan aralığa döner |
| Oturumda karşı uç kapattı ya da okuma zaman aşımı | oturumu bitir; yeniden bağlanma |
| Karşı ucun adlı reddi | oturumu bitir; adı logla; yeniden deneme yok |
| El sıkışma süresinde tamamlanmadı | oturumu bitir |
| Taahhüt, anahtar ya da mühür doğrulanamadı | oturumu bitir; yeniden deneme yok; ayrıntı loglanmaz |
| Sıra geriye gitti, çerçeve boyu aşıldı | oturumu bitir |
| "Kuyruk dolu" protokol yanıtı | kısa bekle; sınırlı sayıda yeniden gönder |
| Kapanış sinyali | oturumu bitir; hata olarak loglanmaz; çıkış başarılı |

Ürün ekibinin açık beyanı:

- İşletim sistemi düzeyi ayrımların (reddedildi, sıfırlandı, erişilemez)
  **hiçbiri** kullanılmıyor.
- Sayaç, metrik uç noktası ve örnekleme bugün yok; yalnız istek olarak var.
- Tablo alındığında ürünün Zee kodu hata verisine bakmıyordu; aynı gün
  yazılan iskelet aşağıdadır.
- İleriye dönük tek ihtiyaç: kimlik ya da yetki reddinde geri çekilmenin
  hemen üst sınıra çıkması, geçici ağ hatasında çıkmaması.

### Ürün J (Zee iskeleti, 12 Aralık 2026)

Ürün ekibi karar tablosunu Zee'de yazdı: saf karar işlemleri (sekiz testle)
ve iki döngü (iş sorgusu, oturum okuma). İskelet ürünün kendi deposundadır,
henüz işlenmemiştir ve döngüler çalıştırılmamıştır (ağ ister); karar
işlemleri kurulu derleyicide denetimden ve testlerden geçer. Depoya
kopyalanmadı; aşağıdakiler ürün ekibinin beyanı ve bu depodaki
doğrulamalardır.

Bugünkü dille elle yazılan:

- Karar için `kod` ve `tür` değerleri tek tek sayılır: HTTP isteği hatasında
  sekiz, bağlantı hatasında on altı `tür` değeri. Tabloda olmayan yeni bir
  değer sessizce `geçici` sayılır; ekibin asıl sürtünme dediği budur.
- `tür` her hatada yoktur. Olmayan anahtarı okumak çalışma zamanında C010
  verir (master'da doğrulandı); bu yüzden her okuma `ayrıntıda "tür" varsa`
  ile korunur.

Ürünün kullandığı sınıflar dörttür: kapanış, geçici, kalıcı, güvenlik.
`sınır` ayrı bir karara bağlanmaz. İskeletin eşlemesi bu taslağın ilk
eşlemesinden üç yerde ayrılır:

| `tür` | İskelet | Bu taslak |
|---|---|---|
| HTTP `kaynak_sınırı` | geçici | `sınır` |
| HTTP `yanıt_boyutu` | kalıcı | `sınır` |
| HTTP `istek_reddi` | kalıcı | `güvenlik` |

HTTP yanıt durum kodları (401, 403, 429, 503) ve karşı ucun adlı reddi dilde
hata değildir; ürün verisi olarak kalır ve bu RFC'nin kapsamına girmez.

İskeletin gösterdiği, bu RFC'nin **dışında** kalan sürtünmeler (ayrı
değerlendirilir):

- Hesaplanan süre kadar beklenemez: `3 saniye bekle` geçerlidir,
  `gecikme saniye bekle` S015 verir (master'da doğrulandı). Geri çekilme
  bir saniyelik beklemeyi yineleyerek yazıldı.
- Bekleme ve HTTP isteği sırasında kapanış sinyaliyle döngünün sessizce
  durması için kalıp bulunamadı (çalıştırılarak doğrulanmadı).
- Giden bağlantıda TLS sürümü, sabit kök ve sunucu adı doğrulamasının nasıl
  isteneceği bulunamadı (çalıştırılarak doğrulanmadı).

## Öneri

### Sınıf kümesi

Kapalı küme, beş değer:

| Sınıf | Anlam | Beklenen karar |
|---|---|---|
| `geçici` | Aynı istek sonra başarılı olabilir | geri çekilerek yeniden dene |
| `kalıcı` | Aynı istek aynı biçimde yine başarısız olur | vazgeç; girdiyi ya da yapılandırmayı düzelt |
| `sınır` | Yerel kaynak ya da boyut sınırı aşıldı | vazgeç ya da küçült; hemen yineleme |
| `güvenlik` | Doğrulama, kimlik ya da güven reddi | vazgeç; veriyi kullanma; ayrıntı loglama |
| `kapanış` | Karşı uç ya da süreç olağan biçimde kapanıyor | hata sayma; sessizce bitir |

Sınıf, `kod` ve `tür`den tek bir merkezî tabloyla türetilir. `tür` taşımayan
kodlar kod düzeyinde sınıflanır. Derleyicinin ürettiği **her** yakalanabilir
hata bir sınıf taşır; program sınıfı okumadan önce varlığını denetlemek
zorunda kalmaz (ürün J iskeletindeki `tür` korumasının kalkması buna
bağlıdır). Kabul edilen kararda programın yeni ürettiği hatanın sınıfı
`belirsiz`dir. Yerleşik kod ve türlerle çakışma ve yeniden yayma için
[ADR-194'teki K-472 düzeltmesi](../adr/194-hata-sinifi.md) geçerlidir.

### Erişim: iki seçenek

**(1) `hatanın sınıfı` özelliği (önerilen).** Yeni bir erişim; değer `Metin`,
sınıfsız hatada `"belirsiz"`. `hatanın verisi`, `hatanın json metni` ve
bütün var olan çıktılar değişmez.

```text
hata sonucun hatası olsun
sınıf hatanın sınıfı olsun
sınıf "geçici" ye eşitse
    ...
```

Bedeli: bir kalıp kelimesi (`sınıfı`) ve dondurulmuş sözdizimi kaydında bir
satır.

**(2) `veri` içinde `sınıf` anahtarı.** Sözdizimi gerektirmez
(`verinin "sınıf" değeri`). Bedeli: `hatanın verisi yaz` ve `hatanın json
metni` çıktısı bütün var olan programlarda değişir; golden ve ürün
çıktılarını kırar. Bu yüzden önerilmez.

### İlk eşleme taslağı

Normatif değildir; uygulama dilimi her `tür` için satır ve test taşır.

| Sınıf | Örnek `kod`/`tür` |
|---|---|
| `geçici` | C030 `zaman_aşımı`, `bağlanamadı`, `çözülemedi`, `yazılamadı`; C018 `zaman_aşımı`, `bağlantı`, `ad_çözümleme`; C033 `zaman_aşımı`, `sunucu_hatası`, `ağ` |
| `kalıcı` | C030 `geçersiz`, `satır_sonu`, `kodlama`, `zaten_bağlı`; C018 `geçersiz_yanıt`; C033 `geçersiz_ad`, `bozuk_yanıt`; C032 biçim hataları; C035 `uzunluk` |
| `sınır` | C030 `satır_uzun`, `boyut_aşımı`, `sınır`; C018 `kaynak_sınırı`, `yanıt_boyutu`; C033 `boyut_aşımı`, `bütçe` |
| `güvenlik` | C030 `tls`, `hedef_yasak`; C018 `tls`, `istek_reddi`; C033 `ret`; C034 imza ve anahtar hataları; C035 `doğrulama`, `zayıf_anahtar` |
| `kapanış` | C030 `kapandı`, `kapanıyor` |

Tartışmalı satırlar uygulamadan önce çözülmelidir: karşı ucun bağlantıyı
kapatması (`kapandı`) okuma ortasında olağan da olabilir, kopma da; DNS `ret`
güvenlik mi kalıcı mı; PostgreSQL için `sqlstate` sınıfı (40 serileştirme,
08 bağlantı) eşlemesi; ürün J iskeletinin ayrıldığı üç HTTP satırı
(yukarıdaki tablo). `sınır` sınıfının tek ürün kanıtı ürün H'dedir; ürün J
onu ayrı karara bağlamadığından beş sınıf yerine dört sınıf da seçenektir.

## Kapsam dışı (kanıt yok)

- **İşletim sistemi düzeyi ayrımlar** (reddedildi, sıfırlandı, erişilemez):
  iki ürün de kullanmıyor.
- **Var olan `tür` adlarını birleştirmek:** adlar uyumluluk yüzeyidir;
  yeniden adlandırma süreli deprecation ister ve sınıf alanı gelince
  gerekmez.
- **Hata sayaçları ve örneklemeli log:** ürünlerde bugün yok. Geldiğinde
  boyut yalnız sınıf ve işlem adı olmalı; karşı uç adresi, oturum ya da akış
  numarası boyut olmamalıdır (kardinalite ve gizlilik).
- **Yeniden deneme yardımcıları** (geri çekilme, serpiştirme): ürün mantığıdır.
- **"Kuyruk dolu" ve adlı ret:** protokol yanıtıdır; dil hatası değildir.
- **Yeni koşul yüklemi** (`hata geçiciyse`): dilbilgisi değişikliği; metin
  karşılaştırması yeter.

## Kabul ölçütü (uygulanırsa)

- Derleyicinin ürettiği her `kod`/`tür` çifti için tabloda tam bir sınıf;
  yeni `tür` sınıfsız eklenemez (kapı testi kaynak taramasıyla denetler).
- Var olan programların çıktısı bayt bayt aynı kalır (golden ve dogfood
  korpusu değişmeden geçer).
- Ürün H aynasındaki iç içe `tür` zinciri sınıfla yeniden yazılır ve aynı
  yanıtları üretir; giden teslim kalıcı hataya kalıcı durum kodu verir.
- Ürün J karar tablosunun dile düşen satırları (geçici, güvenlik, kapanış)
  birer test vakasıdır.
- spec/15'e normatif madde, ADR, hata kataloğunda sınıf sütunu.

## Açık karar

Core freeze altında bu değişikliğin açılıp açılmayacağı proje sahibinin
kararıdır. Lehte: iki üründe tekrar eden sürtünme; biri depodaki Zee
kaynağında görülüyor; değişiklik eklemeli ve var olan çıktıyı bozmuyor.
Aleyhte: ürün J'nin Zee iskeleti henüz işlenmemiş ve döngüleri
çalıştırılmamıştır, üretimdeki uçlar başka dillerdedir; ürün H ekibi bu
değişikliği istemedi, sürtünme kaynaktan okundu; yeni bir kalıp kelimesi
dondurulmuş yüzeye girer.

## Elenenler

- `yeniden_denenebilir` mantıksal alanı: güvenlik ve kapanış kararlarını
  ayıramaz; ürün J tablosu dört karar gösteriyor.
- Sınıfı hata koduna gömmek (yeni kod aileleri): var olan kodlar uyumluluk
  yüzeyidir.
- Alan başına ayrı sınıf kümeleri: bugünkü tutarsızlığı yineler.
