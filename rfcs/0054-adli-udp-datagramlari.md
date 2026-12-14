# RFC-0054 — Adla devralınmış UDP datagramları

- **Durum:** kabul edildi ve 1.0.0-dev hattında uygulandı.
- **Tarih:** 14 Aralık 2026
- **İş:** K-376 UDP eki, ürün J F010, GB-226.
- [Köken ve önceki davranış](../dogfood/urun-j/KOKEN.md),
  [karar](../adr/162-adli-dinleyici-devri-ve-hizmet-bildirimi.md),
  [sözleşme](../spec/12-web-guvenlik-profili.md).

Ürün J, [32 baytlık üst bilgiyi](../dogfood/urun-j/korpus/j008-ustbilgi-alanlari.dil)
ve işaret ettiği yükü tek bir pakette almak istiyor. Uzunluğu karşılamayan
bir gönderim, sonraki paketin ilk baytlarıyla tamamlanmamalı. Aynı IP'deki
iki uç farklı kapılardan yazabilir. Her yükün kendi göndericisi vardır.

## Dil ve çalışma zamanı

```text
dinleyiciler "medya_v4 udp 127.0.0.1:4400" listesi olsun
bağlantı_satır_sınırı 1200 olsun
```

```text
"medya_v4" dinleyicisinde datagram geldiğinde
    adres bağlantının "uzak_adres" değeri olsun
    kapı bağlantının "uzak_kapı" değeri olsun
    boy datagramın bayt sayısı olsun
    boy yaz
```

Yeni sözcük `datagram` paketi belirtir. Blokta aynı adla bağlanan
`Baytlar` yükü başlıklar ve kodlama dönüşümü olmadan gelir. Boş yük de
bir olaydır. Gönderici adresi ile kapı ayrı metin alanlarıdır. Örnek
projenin [girişinde](../dogfood/urun-j/datagram/ana.dil) boy denetimi ve
tek yanıt birlikte görülebilir.

Soket, systemd'nin adla devrettiği eşsiz bir dinleyicidir. Her adres
ailesi için ayrı ad gerekir. TCP ve UDP aynı kapı numarasını kullanabilir.
Türden bağımsız bağlanma veya programın hedef seçmesi kapsam dışıdır.
Mevcut `ağ-dinleyici` yetkinliği, görev ömrü, süreç ve kaynak IP sınırları
geçerlidir. Tek uyanışta dinleyici başına bir datagram alınır. Geçici okuma
tamponu sınırdan bir bayt büyüktür. Böylece tavanı geçen yükler, ilk
kısımları geçerli görünse bile düşer. Tavan 65.507 bayt ile proje satır
sınırının küçüğüdür.

K-473 ham yazımı aynı gönderene tek paket iletir. Yanıtın üst sınırı
paket tavanı ve gelen yükün üç katından küçük olanıdır. Aşım
`boyut_aşımı` döndürür. İlk gönderim girişimi hakkı tüketir. Kısa
gönderim veya dolu soket `yazılamadı`, ikinci girişim `kapandı` verir.
Başarı yalnız yerel çekirdeğin kabul ettiği bayt sayısını bildirir.
Süre dolduğunda veya görev kapandığında göndericiye ait durum bırakılır.

## Karar ve kabul kanıtı

1. Akış kalıbı, paket sınırını ifade etmediğinden bir datagram bloğu seçildi.
2. Doğrudan `bind` yerine K-376 devri kullanmak, ad ve yetkinlik denetimini korur.
3. [Ürün J örneği](../dogfood/urun-j/datagram/proje.dil) eski sürümde P018,
   kaynağı S036 verir. Yeni sürümde aynı iki dosya geçer.
4. Gerçek IPv4/IPv6 süreçleri ile iki ayrı gönderici, parçalanmış uygulama
   yükü, boş ve fazla büyük paket, yanlış taşıma, V6ONLY reddi ve yanıt
   sınırları sınanır. İçeriksiz IO izi ham paket üretmeden durur.

## Açık sınırlar

Şifreleme, DTLS, gönderici doğrulaması, yeniden iletim, teslim veya sıra
garantisi yoktur. Bu dilim DNS yetkisini genişletmez. Paket başına üst sınır
hız sınırlaması sağlamaz. Ağ katmanındaki hız ve arabellek bütçeleri,
yük altında ölçüm ve gerçek üründe ikinci taşıma profili ayrı işlerdir.
