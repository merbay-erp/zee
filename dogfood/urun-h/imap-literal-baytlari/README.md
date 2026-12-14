# K-473 — İki parçalı ikili literal

[Ürün H'deki iki ayrı dosya yolunu](../KOKEN.md) tek bağlantıda sınayan
küçültme. Bu program yalnızca yerel sınama içindir. Bir IMAP hizmeti sunmaz.

```sh
cd compiler
cargo run --locked -- denetle ../dogfood/urun-h/imap-literal-baytlari
cargo test --locked --test ag_baglantisi_surec_testi imap_literal_
```

Unix sınaması geçici proje ve çekirdeğin seçtiği bir TCP portu kullanır.
Her oturum için ondalık boy ve CRLF, ardından tam o kadar bayt, ardından
`A2 NOOP` ve CRLF gönderilir. Başarılı yanıt ham baytlar, `A2 OK `, 64
haneli SHA-256 özeti ve CRLF içerir. Ardından bağlantı kapanır.

| Sınama | Gözlem |
|---|---|
| `5\r\n`, `00 80 ff 0d 0a`, `A2 NOOP\r\n` | Aynı beş bayt ve `800dd28a75a5b25650c7017756a8637a27fdf5779f8bcd50f7e10892c751b307` |
| 2 ve 8192 bayt | Her iki sınır da kabul edilir |
| 8193 bayt bildirimi | Gövde beklemeden `boyut_aşımı` |
| İlk bayttan önce EOF | `kapandı` |
| İlk bayttan sonra eksik gövde ve EOF | `yarım` |
| Son bayt gelmez, yazma ucu açık kalır | `zaman_aşımı` |
| Doğrulama öncesinde `literal.bin` var | `A2 NO dosya` ve EOF, eski içerik korunur |
| Beş baytlık örnekte `devam.bin` var | Yalnız `00` ve EOF, eski içerik korunur |
| Çakışmalar giderildikten sonra yeni bağlantı | Tam gövde ve doğru özet, iki hedef de temizlenir |

İlk gönderim denemesinden itibaren iki parçadan biri gönderilemezse örnek
`AKTARIM` hatasıyla bağlantıyı sessizce kapatır. İstemci bu noktada hâlâ
ham bayt bekleyebilir. Bir `A2 NO` satırı eksik gövdenin parçası sayılır.

Örnek ilk baytı ayrı alarak eksik gövdeyi ayırt eder. Her blok geçici
dosyadan base64 ile belleğe geçer. Birleşimin dosya özetini doğrulamak
için bir, iki parçayı geri göndermek için iki dosya daha oluşturulur.
Toplam beş dosya bu örneğin maliyetidir. Sabit hedef adları yalnız tek bağlantılı
sınama projesine aittir. İki aktarım çağrısı işletim sistemini kısa yazmaya
zorlamaz. [Doğrudan sürüm](../imap-ham-baytlar/ana.dil)
aynı yükü [RFC-0053](../../../rfcs/0053-sinirli-bayt-gc.md) ile tek çağrıda okur,
SHA-256 değerini bellekte hesaplar ve dosya açmadan döndürür. Projede
`bağlantı_satır_sınırı 8192 olsun` yeterlidir. Bu sürümün dosya yetkileri
yoktur. Eski dosya adları dolu olsa da tam yanıt verir.

```sh
cd compiler
cargo run --locked -- denetle ../dogfood/urun-h/imap-ham-baytlar
cargo test --locked --test ag_baglantisi_surec_testi --test ag_baglantisi_tls_testi imap_ham_baytlar
```
