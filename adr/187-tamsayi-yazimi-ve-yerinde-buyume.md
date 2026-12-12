# ADR-187 — Tamsayı yazımı ve `Baytlar` için yerinde büyüme

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-459, GB-210; [RFC-0050](../rfcs/0050-sinirli-baytlar.md)
  Dilim C; [ADR-185](185-baytlar-deger-turu.md), [ADR-186](186-konumlu-bayt-okuma.md),
  ADR-059 (core freeze)

## Bağlam

Dilim A ve B'den sonra ürün J çerçeveyi okuyabiliyor ama kuramıyordu: tamsayıdan
`Baytlar` üretmenin yolu yoktu. Ürün kaynağı çerçeveyi `TamSayı` listesinde
kuruyor: `baytlar ve bayraklar ile u16Ekle`, `baytlar ve oturum ile u32Ekle`.
Her yardımcı değeri 256'nın kuvvetlerine bölüp baytları tek tek ekliyor, aralık
denetimi ayrı işlemlerde yapılıyor. Yük en sonda ekleniyor; boy alanını ürün
kendisi yazıyor.

İkinci sorun ölçek: ADR-185'te `paket paket ile ek olsun` her adımda bütün
paketi kopyalıyordu, döngüde paket kurmak kareseldi.

## Karar

1. Yazım `TamSayı` üzerinde saf bir özelliktir:
   `değerin <biçim> baytlarını almayı dene` → `Sonuç<Baytlar>`. Biçimler Dilim
   B'dekilerdir: `u8`, `u16be`, `u32be`.
2. Değer biçimin aralığında değilse (negatif ya da `256^boy` ve üstü) sonuç
   C032 `tür: aralık` başarısız Sonuçtur. Değer kırpılmaz, sarmalanmaz ve
   hatada taşınmaz.
3. `x x ile y … olsun` hedef `Baytlar` iken yerinde büyür. Kural metindeki
   K-323 kuralının eşidir: sağ parçalar `Birlestir` sırasıyla ve büyümeden önce
   bir kez değerlendirilir, toplam boy ayırmadan önce 16 MiB ile denetlenir,
   zarftan yalnız gerçek kapasite artışı düşülür, bütçe tükenirse hedef
   değişmeden C024 üretilir.
4. Uzunluk önekli yazım açılmadı. Ürün boy alanını kendisi yazıyor; öneki
   kendisi kuran bir kalıp için kanıt yok.
5. Yeni kelime, cümle, değer türü, yetkinlik ve tanı kodu yoktur.

## Gerekçe

- **Okumanın tersi:** aynı üç biçim adı, aynı `… almayı dene` kalıbı
  (`onaltılık baytlarını almayı dene` ile aynı aile). Yazılan değer aynı
  biçimle okununca geri gelir.
- **Sessiz kırpma yok:** 65 536'yı `u16be` ile yazmak `0000` üretseydi boy ya
  da sayaç alanı yanlış ama geçerli görünen bir çerçeve verirdi.
- **Değer semantiği korunur:** yerinde büyüme gözlemlenemez. Kopya ayrı
  değerdir, işlem parametresi çağıranın değerini değiştirmez, hedefin kendisi
  sağ parça olabilir (`x x ile x olsun`).
- **Tür denetimi yeter:** `Baytlar` değişkenine metin bağlanması T002'dir;
  karışık zincir yerinde büyüme yoluna ulaşamaz.

## Elenenler

- Değiştirilebilir tampon ya da `BaytYazıcı` türü: iki görevin aynı tamponu
  görmesi ve serbest bırakılmış tamponun okunması sorunlarını açar (RFC-0050
  "Neden değiştirilebilir tampon yok").
- `u32be önekli baytları`: ürün kullanmıyor.
- Değişmez değerin aralık denetimini derlemeye taşımak: sayı değişmezi iyelik
  eki almadığından kalıp yalnız adla yazılır; ayrı bir derleme tanısı
  gerekmedi.
- Aralık dışı değeri çalışma hatası yapmak: düşmanca girdiden hesaplanan alan
  programı durdurmamalı.

## Sonuçlar

- Ürün iki küçük yardımcı işlemle (`u16 ekle`, `u32 ekle`) bugünkü çağrı
  biçimini korur ve çerçeveyi `Baytlar` olarak kurar
  (`dogfood/urun-j/korpus/j009-cerceve-kurma.dil`; çıktısı j008'in okuduğu
  çerçeveyle bayt bayt aynıdır).
- Gözlemsel yerel ölçüm (hata ayıklama derlemesi, tek koşu, tarihçeye
  yazılmadı): 2 baytlık parçayı 200.000 kez eklemek yerinde büyümeyle 0,3 sn,
  ara değişkenle (her adımda kopya) 1,8 sn sürdü. Ürünün gerçek çerçeveleriyle
  eski ve yeni yolun süre, tahsis ve bellek karşılaştırması ürün deposunda
  yapılır.
- Performans tarihçesindeki sabit iş yükleri değişmedi; `docs/olcumler.md` ve
  `docs/performans-gecmisi-v2.tsv` bu yüzden güncellenmedi (ADR-045/049).
- Bağlantı ve dosyayla `Baytlar` alışverişi Dilim D'dedir.
