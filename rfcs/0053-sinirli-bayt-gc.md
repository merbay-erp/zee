# RFC-0053 — Bağlantı ve dosyada sınırlı Baytlar G/Ç

- **Durum:** kabul edildi ve 1.0.0-dev hattında uygulandı.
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
rc.4 ile de çalışır. Beş baytlık veri yolunda iki blok dosyası ve üç ayrı çıktı
dosyası oluşur. İlk baytı ayrı okumak, hiç veri gelmeden kapanmayı
yarım kalan gövdeden ayırmak için gereken bilgiyi sağlar. Ürün J'de aynı sorun
uzunluk önekli ikili çerçevelerin taşınmasında ortaya çıkar.

## Karar ve kapsam

[Ürün H örneği](../dogfood/urun-h/imap-ham-baytlar/ana.dil) tek bağlantı
görevinde literal'i doğrudan alır ve geri gönderir. Çalıştırmak için yalnız
`ağ-dinleyici` yeterlidir. Mevcut giden bağlantıda `ağ` yetkisi geçerlidir.
Ayrı bir soket veya yeni bir bağlantı türü gerekmez. Çerçevenin sınırını ve
yanıt metnini ürün belirler. Eski metin işlemleri aynı doğrulamaları sürdürür.

| Kalıp | Başarılı Sonuç |
|---|---|
| `bağlantıdan N baytı ham okumayı dene` | Tam N baytlık `Baytlar`. Sonraki komut tamponda kalır. |
| `bağlantıya P baytlarını yazmayı dene` | CRLF eklenmeden kuyruğa alınan bayt sayısı. Aralık için önce `paketin K baytından N baytını okumayı dene` ile dilim al. |
| `Y dosyasının K baytından N baytını ham okumayı dene` | K konumundan en çok N baytlık `Baytlar`. Dosya sonunda boş değer. |
| `P baytlarını Y dosyasına yazmayı dene` | Yeni hedefin `yol`, `bayt` ve `sha256` alanlarını taşıyan Metin sözlüğü. |

[Spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md) sınırları ve
hataları tanımlar. [ADR-165](../adr/165-ag-dinleyici-baglanti-yuzeyi.md)
ağ yolunu, [ADR-167](../adr/167-dosya-kodlanmis-icerik-ve-bellek-ozeti.md)
dosya yolunu gerekçelendirir. GB-221 iki yolu birlikte izler.

### Boyut, hata ve iz

- Ağ istekleri `bağlantı_satır_sınırı` ile sınırlıdır. K-471 payı başarıyla
  kabul edilen baytlara bir kez uygulanır. Sıfır bayt okuma veya yazma bütçe
  sağlamaz. İlk bayttan önce EOF `kapandı`, eksik okuma `eksik`, süre bitimi
  `zaman_aşımı` verir. Yarım kalan akıştan komut okumaya izin verilmez.
- Dosya penceresi 1 MiB ile sınırlıdır. Okumada konum ve uzunluk toplamı
  taşarsa G/Ç başlamaz. Atomik yeni dosya yazımı eski hedefi korur.
- Ham veriyi izlemek yerine boyunu ve SHA-256 özetini kaydederiz. Yazma izi
  veri eşleşmesini denetler. Başarılı okuma izden üretilemez ve yeniden
  oynatma hata verir. `Baytlar` sır türü değildir. Bir özetin özellikle kısa
  girdileri tahmin etmeyi engellediği varsayılmamalıdır.

## Kabul kanıtı ve sınırlar

`ag_baglantisi_surec_testi` içinde iki ayrı TCP istemcisiyle gecikmeli
okuma, ikili veri ve ardındaki komut, 2 ve 8192 bayt, 8193 reddi, EOF ve
süre bitimi sınanır. `ag_baglantisi_tls_testi` aynı ürünü geçici bir test
köküyle TLS 1.2 ve 1.3'te çalıştırır. `ag_blok_testi` olası her tek kesim
noktasını, sıfır uzunluğu, tür retlerini ve izi denetler. CLI birim sınaması
yazıcıyı kısa yazma, bekleme ve hata durumlarına zorlar.
`kodlanmis_dosya_testi` dosya sonunu, yetkiyi, hedefi, bir MiB sınırını ve
iz davranışını kapsar.

Çoklu bağlantı, UDP, SMTPUTF8 ve BINARYMIME bu kararda yoktur. Ölçülmüş bir
performans artışı ilan etmiyoruz. İşletim sistemindeki paket parçalanması
denetlenmediği için kısa yazma kanıtı denetimli yazıcıdan gelir.
