# RFC-0056 — SMTP teslim sonucu: kesin ret ile belirsiz teslimin ayrımı

- **Durum:** Dilim A **kabul edildi ve uygulandı** (24 Aralık 2026, K-545).
  Dilim B (kararlı ileti kimliği) **açık**.
- **Tarih:** 24 Aralık 2026
- **İş:** K-545, ürün L F001 ve F002.
- **Freeze sınıfı:** `dogfood-change` (ürün L).
- [Köken ve önceki davranış](../dogfood/urun-l/KOKEN.md),
  [hata sınıfları](0052-hata-siniflari.md),
  [sözleşme](../spec/23-yetkinlik-ve-outbound-guvenligi.md),
  [sınıf tablosu](../spec/15-yapilandirilmis-hata-degeri.md).

## Sorun

Ürün L'nin posta işçisi kuyruktaki iletiyi gönderir ve sonucu kayda yazar.
Gönderim başarısız olduğunda C029 tek bir maskeli metin taşır. İşçi şu üç
durumu ayıramaz:

| İleti sonundan sonra | Doğru karar |
|---|---|
| Sunucu 4xx verdi | İleti kabul edilmedi; sınırlı ve gecikmeli tekrar güvenlidir |
| Sunucu 5xx verdi | İleti kabul edilmedi; tekrar aynı sonucu verir |
| Yanıt gelmeden bağlantı koptu | Kabul edilip edilmediği bilinmez; tekrar alıcıya aynı iletiyi ikinci kez ulaştırabilir |

Ürün bu yüzden her başarısız gönderimi yetkili incelemesine bırakıyor.
[RFC-0052](0052-hata-siniflari.md) bu açığı kaydetmişti: `hatanın sınıfı`
her C029 hatasını `geçici` sayıyordu. Kalıcı reddi ve belirsiz teslimi
"yeniden dene" diye sınıflamak yanlış yöne iter.

## Dilim A — sonuç sınıfı (uygulandı)

Yeni sözdizimi yoktur. Var olan üç gönderim kalıbının C029 hatası `verisi`
içinde üç alan taşır:

```text
sonuç alıcı konu düz html "" ekler "" ile ekli ileti göndermeyi dene olsun
sonuç başarısızsa
    hata sonucun hatası olsun
    bilgi hatanın verisi olsun
    bilginin "tür" değeri yaz
    hatanın sınıfı yaz
```

| `tür` | Anlam | `hatanın sınıfı` |
|---|---|---|
| `geçici_ret` | Sunucu 4xx ile reddetti; ileti kabul edilmedi | `geçici` |
| `kalıcı_ret` | Sunucu 5xx ile reddetti; ileti kabul edilmedi | `kalıcı` |
| `teslim_belirsiz` | İleti sonu yazılmaya başlandı, kesin yanıt alınamadı | `belirsiz` |
| `bağlantı` | Ad çözümü, bağlanma ya da ileti sonundan önceki kopma ve süre aşımı | `geçici` |
| `tls` | TLS kurulamadı ya da uzak hedef STARTTLS sunmadı | `güvenlik` |
| `protokol` | Sunucu ileti sonundan önce beklenmeyen bir yanıt verdi | `kalıcı` |
| `geçersiz` | Ayar, yetkinlik, alıcı ya da bütçe reddi; ağa çıkılmadı | `kalıcı` |
| `ek_reddi` | Ek yerel denetimden geçmedi; ağa çıkılmadı | `kalıcı` |
| `sınır` | Yerel bağlantı sınırı dolu; ağa çıkılmadı | `sınır` |

`aşama` gönderimin durduğu adımdır: `hazırlık`, `bağlantı`, `tls`, `kimlik`,
`gönderen`, `alıcı`, `veri`, `kabul`. `kod` yalnız `geçici_ret` ve
`kalıcı_ret` için bulunur ve sunucunun 400–599 arasındaki üç basamaklı
yanıt kodudur. `verisi` Metin sözlüğü olduğundan Metin olarak taşınır.

Kurallar:

- Hata metni değişmez. Eski kaynaklar aynı çıktıyı verir.
- Sunucunun yanıt metni, adresler, konu, gövde, kullanıcı adı ve parola hata
  değerine girmez. Yalnız doğrulanmış sayısal kod çıkar.
- Çalışma zamanı kendiliğinden yeniden göndermez. Karar programındır.
- `teslim_belirsiz` için sınıf bilerek `belirsiz`dir: çalışma zamanı tekrar
  önermez.
- `geçici_ret` tek teslim garantisi vermez; yalnız bu denemede sunucunun
  iletiyi kabul etmediğini söyler.

`tür` taşımayan C029 (sınıflandırmayan adaptör) artık `geçici` değil
`belirsiz`dir. Yerel adaptör her hatayı sınıflandırır.

## K-548 eki — zorunlu yükseltme

`smtp://` adresi `starttls=required` alanını taşırsa loopback istisnası
kalkar; yükseltme kurulamazsa hata `aşama` `tls` ile döner ve şifresiz kanala
`EHLO` ile `STARTTLS` dışında komut çıkmaz (spec/23).

## K-552 eki — sınama güven kökü

Yanlış adlı ya da süresi dolmuş sertifikayla STARTTLS reddi gerçek ikiliyle
sınanamıyordu: gönderici yalnız işletim sistemi köklerine güvenir ve her
sınama sertifikasını aynı nedenle reddeder. `proje.dil` içindeki
`e_posta_test_güven_kökü "<SMTP hedefi> <PEM yolu>"` bildirimi tek loopback
hedefinde işletim sistemi köklerinin yerine geçer (spec/23). Loopback
dışındaki hedefte yok sayılır; ad, süre ve zincir doğrulaması açık kalır.
Hata değeri değişmez: sertifika nedeni C029'a taşınmaz, ret `tür` `tls` ve
`aşama` `tls` olarak görünür. Nedenin ayrılması ayrı karardır.

## Dilim B — kararlı ileti kimliği (açık)

Her gönderim yeni bir `Message-ID` üretir. Uygulama aynı kuyruk kaydını
yeniden gönderdiğinde alıcı sunucusu yinelemeyi tanıyamaz. İstek:
uygulamanın verdiği bir anahtardan türeyen, alan adı doğrulanmış gönderici
ayarından gelen kararlı kimlik. Bu yeni bir kalıp ister; Dilim A ile aynı
değişikliğe alınmadı. Serbest başlık yazımı kapsam dışıdır.

## Kapsam dışı

Otomatik tekrar, kuyruk, geri çekilme zamanlaması, çok alıcılı gönderim,
gelişmiş durum kodlarının (RFC 3463) çözümü ve teslim bildirimi yoktur.

## Kanıt

- `compiler/tests/smtp_teslim_sonucu_testi.rs`: gerçek ikili, loopback'te
  betikli sunucu; düz metin ve ekli ileti aynı sınıfı verir.
- `compiler/tests/smtp_hata_maskelemesi_testi.rs`: sunucu yankısı ve kimlik
  bilgisi sınıfa girmez.
- `dogfood/urun-l/korpus/`: ürün kararının eski ve yeni biçimi.
