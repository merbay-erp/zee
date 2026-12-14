# RFC-0053 — Bağlantı ve dosyada sınırlı Baytlar G/Ç

- **Durum:** taslak. Yeni bir dil kalıbı uygulanmadı.
- **Tarih:** 14 Aralık 2026
- **İş:** K-473, [RFC-0050 Dilim D](0050-sinirli-baytlar.md), ZM-ZEE-02
- **Dayanak:** [ürün H](../dogfood/urun-h/KOKEN.md), ürün J'nin RFC-0050
  çerçeveleri, [spec/12 §9](../spec/12-web-guvenlik-profili.md) ve
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)

## Sorun ve çalışan örnek

Ürün H, bir IMAP yanıtındaki tek CR veya LF baytını bile bir dosyadan
aktarıyor. Başka bir örnekte UTF-8 dizisinin ilk birkaç baytı tek başına
geçerli metin oluşturmadığı için geçici dosyaya ihtiyaç duyuyor.
Mevcut küçük okuma metin döndürür, NUL veya bozuk UTF-8'i reddeder.
Metin parçası yazımı da CR ve LF'yi kabul etmez.

[İki parçalı örnek](../dogfood/urun-h/imap-literal-baytlari/README.md)
bugün çalışır. Beş baytlık veri yolunda iki blok dosyası ve üç ayrı çıktı
dosyası oluşur. İlk baytı ayrı okumak, hiç veri gelmeden kapanmayı
yarım kalan gövdeden ayırmak için gereken bilgiyi sağlar. Ürün J'de aynı sorun
uzunluk önekli ikili çerçevelerin taşınmasında ortaya çıkar.

## Önerilen ilk dilim

Mevcut bağlantı görevinin kendi akışında, yalnız açıkça `Baytlar` alan bir
yazma işlemiyle başlamak yeterli. Gruplar arası bağlantı taşımak, ikinci
soket açmak ve metin doğrulamasını gevşetmek gerekmez. Sonraki dilimler tam
okuma ve dosya G/Ç'dir. Aşağıdaki sonuçlar tasarım önerisidir.

| İşlem | Önerilen sözleşme |
|---|---|
| Bağlantıya yaz | Bir aralıktaki ham baytları CRLF eklemeden sırayla kuyruğa al. Başarıda sayıyı döndür. Kısa yazmada kalan bölümden devam et. |
| Bağlantıdan tam oku | Başarıda tam istenen sayıda bayt döndür. Sonraki komutun ilk baytını tüketme. |
| Dosyadan oku | Konum ve boyu önceden denetle. Dosya sonunda boş değer, sona taşan pencerede kalan baytları ver. |
| Dosyaya yaz | Mevcut yetkinlik, yol ve atomik oluşturma kurallarını koru. Var olan hedefi ezme. |

### Sınırlar ve hata ayrımı

- İlk bağlantı diliminde istek boyu mevcut `bağlantı_satır_sınırı` ile,
  dosyada bir çağrı 1 MiB pencere ile sınırlı olsun. Ürün H'nin 8192 bayt
  örneği için doğrudan yol açıldığında bağlantı sınırı ayrıca ayarlanmalı.
  Bugünkü örnek blok sınırını kullanır. Negatif veya taşan aralığı G/Ç'den
  önce reddet. Sıfır uzunluk ilerleme veya adım payı üretmesin.
- Hiç bayt gelmeden kapanma, kısmi içerikten sonra kapanma, süre dolması ve
  sınır aşımı ayrı sonuçlar olmalı. Eksik okumanın ardından kalan baytları
  yeni komut gibi yorumlama. Tanı ve izde ham içerik gösterme. Yeni hata
  türlerinin sınıfı ve güvenli iz kayıt/oynatma sözleşmesi karara bağlıdır.
- Mevcut 64 KiB çıkış tamponunu, görevler arası sırayı ve bağlantı ömrünü
  koru. K-471 payını yalnız bir kez, başarıyla kabul edilen bayta uygula.
  Kısmi ilerlemeden sonra hata olursa baştan tekrar gönderme. Yazma
  ilerleme süresini okuma süresinden ayırmak ZM-ZEE-05'in konusudur.

## Kabul kanıtı ve açık işler

Bugünkü TCP sınaması `00 80 ff 0d 0a`, sonraki komut, bölünmüş giriş,
iki eşik, EOF, eksik okuma, zaman aşımı ve eski hedefin korunmasını
dosyalı yolda doğrular. İstemci özeti ayrıca hesaplar. İlk bayttan sonra
ikinci dosya oluşturulamazsa istemci doğrudan EOF görür. Bu sınama iki
aktarım arasındaki kesintiyi kapsar. Tek çağrıda kısa yazma kanıtı açıktır.

Doğrudan yol için aynı sınamalar geçici aktarım dosyası olmadan geçmeli.
Yazıcıyı kısa yazmaya zorlayan bir adaptör, yavaş okuyan ve hızlı iki ayrı
istemci, TLS ve düz TCP, hatada temizlik, yetkinlik retleri ve iz/oynatma
ayrıca sınanmalı. Mevcut metin retleri değişmemeli. Sözdizimi, ADR, güvenlik
kaydı ve uyumluluk incelemesi açık. Bu taslak SMTPUTF8, BINARYMIME, çoklu
bağlantı veya UDP desteği sağlamaz.

## Dört soru ve alternatifler

1. Türkçe adlandırma, metin okumasıyla bayt okumasını ayırmalı.
2. Aynı akışın farklı TCP parçalanmaları aynı sonuç ve artığı vermeli.
3. Kullanıcıya metin kodlaması ile ham taşıma farkını tek örnekte gösterebiliriz.
4. Bellek bütçesi ve geri basınç ölçülmeden yüksek hacim sözü verilmez.

Her baytı bir Unicode karakterine çevirmek UTF-8'de uzunluğu değiştirir.
Mevcut dosya yolu doğru sonucu verir, ancak küçük parçalarda dosya açma
ve base64 maliyeti doğurur. Yeni golden veya karşı örnek, yazım kararıyla
birlikte eklenir.
