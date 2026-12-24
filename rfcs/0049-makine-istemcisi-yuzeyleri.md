# RFC-0049 — Makine istemcisi yüzeyleri

- **Durum:** **kabul, dilim A–G uygulandı** — 10 Aralık 2026. Proje sahibi ürün
  J raporundaki dil maddelerinin yapılmasını istedi. Her dilim ayrı K işi,
  test ve sürüm notuyla kapanır; aşağıdaki tabloda "uygulandı" yazmayan dilim
  dilde yoktur.
- **Tarih:** 10 Aralık 2026
- **İş:** K-448 (dilim A), K-449 (dilim B ve C,
  [ADR-184](../adr/184-makine-anahtari-siniri.md)), K-450 (dilim D ve E,
  [ADR-091](../adr/091-http-post-baslik-ve-gizli-ortam.md) eki),
  K-451 (dilim F, [ADR-083](../adr/083-urun-e-kriptografi-iletisim-gorsel.md) eki),
  K-452 (dilim G, [ADR-060](../adr/060-postgresql-adaptor-siniri.md) eki)
- **İlgili belgeler:** [RFC-0033](0033-http-post-baslik-ve-gizli-ortam.md),
  [RFC-0046](0046-makine-uc-noktasi.md),
  [RFC-0048](0048-bellek-ici-mime-govde-cozumu.md),
  [spec/12](../spec/12-web-guvenlik-profili.md),
  [spec/23](../spec/23-yetkinlik-ve-outbound-guvenligi.md),
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
- **Ürün kanıtı:** [`dogfood/urun-j`](../dogfood/urun-j/README.md)
- **Freeze sınıfı:** `dogfood-change`; ürün `urun-j`

## Özet

Ürün J'nin makine uç noktası JSON-RPC konuşur, küçük bir ajan da ona HTTPS ile
bağlanır. Ürün çalışıyor, ama dilin eksiklerini çevresindeki parçalar
kapatıyor: yanıt türünü ve kimlik başlığını ters vekil dönüştürüyor, iç içe
JSON'u PostgreSQL çözüyor, ajan tırnakları harf harf denetliyor.

| Dilim | İçerik | Durum |
|---|---|---|
| A | Yetkinliksiz JSON okuma, URL bileşeni kodlama | uygulandı (K-448) |
| B | Doğrulanmış JSON yanıtı ve makine durum kodları | uygulandı (K-449) |
| C | Makine rotasında bildirimli Bearer doğrulaması | uygulandı (K-449) |
| D | Tek test hedefine özgü CA ile gerçek CLI HTTPS istemcisi | uygulandı (K-450) |
| E | HTTPS hata sınıfı ve `Retry-After` | uygulandı (K-450) |
| F | TOTP'nin kabul ettiği zaman adımı | uygulandı (K-451) |
| G | NULL'ı boş metinden ayıran tipli PostgreSQL okuması | uygulandı (K-452) |

## Dilim A — JSON okuma ve URL bileşeni

### Sorun

`HTTP JSON sözlüğünü okumayı dene` yalnız üst düzey nesneyi okur, `ağ`
yetkinliği ister ve değeri JSON metni olarak bırakır. Metnin tırnağını
kaldıracak, dizi gezecek ya da sayıya çevirecek bir yol yoktur. İç nesnelerde
yinelenen alan sessizce kabul edilir. `"dosyadan okunan veri"` ise yalnız düz
nesne okur ve `null` ile boş metni birleştirir.

### Tasarım

```text
kök belgenin json alanlarını almayı dene olsun       # Sonuç<Sözlük<Metin>>
okuma düğümün json öğelerini almayı dene olsun       # Sonuç<Liste<Metin>>
ad düğümün json metnini almayı dene olsun            # Sonuç<Metin>, çözülmüş
sayı düğümün json tam sayısını almayı dene olsun     # Sonuç<TamSayı>
tutar düğümün json ondalığını almayı dene olsun      # Sonuç<Ondalık>
tür düğümün json türünü almayı dene olsun            # nesne, dizi, metin, sayı, mantıksal, boş
kod aramanın url karşılığı olsun                     # Metin
```

Her düğüm kanonik JSON metni olarak taşınır; iç içe belge aynı kalıbın
yeniden uygulanmasıyla okunur. Bulunmayan alan sözlükte yoktur (`varsa`),
`null` alan ise vardır ve türü `boş`tur. Mantıksal düğümün metni tam olarak
`true` ya da `false`tur; metin olan `"true"` tırnak taşıdığından karışmaz.

Sayı hiçbir aşamada ikili kayan noktaya çevrilmez. `1.0` tam sayı sayılmaz:
gönderen ondalık yazdıysa okuyan bunu açıkça `ondalığını` ile ister.

### Güvenlik

Belge dış girdidir. 1 MiB, 64 düzey ve 65.536 değer sınırı tek geçişte
uygulanır. Yinelenen alan her derinlikte reddedilir; iki ayrıştırıcının aynı
belgeden farklı değer seçmesi böylece engellenir. Hata `tür` ve bayt konumu
taşır, belgeden parça taşımaz.

### Elenen seçenekler

- **Yeni `JSON` değer türü:** tür sistemi, eşitlik, iz ve HIR boyunca yeni bir
  kol ister; ürünün ihtiyacı metin düğümüyle karşılanıyor.
- **Yol dili (`"a.b[0]"`):** dil içinde ikinci bir dil olur ve nokta içeren
  alan adında kaçış kuralı ister.
- **`HTTP JSON` kalıbını gevşetmek:** var olan çıktı (yeniden biçimlenmiş
  sayılar, iç nesnede son değerin kazanması) ürünlerin bağlandığı davranıştır;
  değişmeden kalır.

## Dilim B ve C — JSON yanıtı ve Bearer kimliği

```text
POST "/makine" adresine istek geldiğinde
    makine anahtarı gerekli
    gövde isteğin ham gövdesi olsun
    yanıt metnini "application/json" türünde gönder
```

Proje `makine_anahtarı_çözücüsü "anahtar_coz" olsun` bildirir. Çözücü ham
anahtarı değil SHA-256 özetini alır ve `özet`, `kimlik` alanlı bir kayıt
döndürür; rota onu `oturum` sözlüğünden okur. Sınırın gerekçesi ADR-184'tedir.

JSON gövdesi gönderilmeden doğrulanır. Yarım ya da elle yanlış tırnaklanmış
belge istemciye gitmez, sunucu hatası olur; istemci bozuk 200 yanıtı almaz.
Bildirime (yanıt beklemeyen istek) boş gövdeli `"" yanıtını 202 durumuyla
gönder` yeter, yeni yazım gerekmez.

**Elenen:** JSON-RPC çerçevesini dile koymak. Zarf, hata kodu ve yöntem seçimi
ürün protokolüdür; dilin işi tür, durum ve kimlik sınırıdır.

## Dilim D ve E — Test güven kökü, hata sınıfı ve bekleme süresi

`proje.dil` içindeki `http_test_güven_kökü "https://localhost:8443 test/ca.pem"`
gerçek `dil çalıştır` istemcisinin yalnız o loopback hedefinde o köke
güvenmesini sağlar. Taşıma hatası C018 kalır, `hatanın verisi` artık sabit bir
`tür` verir; 429 ve 503 yanıtındaki geçerli `Retry-After`
`yeniden_dene_saniye` olur. Tekrar politikası ve kullanıcı iletisi üründedir.

K-546 (ürün L, 24 Aralık 2026): `tür` `tls` iken `verisi` kapalı kümeden bir
`neden` de taşır (spec/23). Ürün L'nin kur işçisi sertifika reddinin sunucu
zincirinden mi, addan mı, süreden mi geldiğini ayıramıyordu. Klasik GET aynı
nedeni C018 metninin sonuna ekler. Doğrulama ve güven kökleri değişmedi.

**Elenen:** üretimde de geçerli özel CA, doğrulamayı kapatan bayrak ve bütün
yanıt başlıklarının sözlükle verilmesi (`Set-Cookie` ve benzeri sır taşır).

## Dilim F — Doğrulanan TOTP adımı

`giriş kod gizli anahtarıyla totp adımını almayı dene olsun` başarılıysa değer
30 saniyelik adımın numarasıdır. Uygulama son kabul edilen adımı saklar ve
yalnız daha büyüğünü kabul eder. Önceki, şimdiki ve sonraki adım kendi
numarasını verir.

**Elenen:** runtime'ın kullanılan kodları kendisinin saklaması (çok süreçte
paylaşılan kalıcı durum ister) ve koşul kalıbının anlamını değiştirmek.

## Dilim G — JSON biçimli PostgreSQL okuması

`okuma "SELECT …" sorgusunu parametreler ile json olarak okumayı dene olsun`
satırları Metin sözlüğü verir; her hücre dilim A'nın okuduğu kanonik JSON
metnidir. NULL `null`, boş metin `""`, sayaç `9` olur.

**Elenen:** karışık türlü sözlük ve NULL sütunu sözlükten atmak. Zaman, `json`
ve kayan nokta türleri sorguda `::text` yapılır.

## Dört soru süzgeci

1. Türkçe doğal mı? — Var olan `<metin>in … almayı dene` ve `karşılığı`
   ailesidir.
2. Deterministik mi? — Evet; saf, yetkinliksiz ve IO izine yazmaz.
3. Öğrenilebilir mi? — Altı istek adı da JSON'un kendi tür adlarıdır;
   bilinmeyen istek önerili S015 verir.
4. Profesyonel ölçekte savunulabilir mi? — RFC 8259 katılığı, açık sınırlar
   ve `serde_json` ile karşılaştırmalı test vardır.

## Açık

JSON üretimi `json metni` ile sürer. İç içe ve karışık türlü belge kuran bir
yapıcı, JSON Schema ve akışlı okuma için ürün kanıtı yoktur.
