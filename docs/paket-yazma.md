# Paket yazma ve paylaşma

Bu rehber sıfırdan bir Zee paketi yazar, sınar, başka projede kullanır ve
imzalı yayın dosyalarını üretir. Komutlar `dil` kurulu bir bilgisayarda
olduğu gibi çalışır.

## 1. Projeyi aç

Her paket sıradan bir Zee projesidir:

```bash
dil yeni sicaklik
```

Paket adı `proje.dil` içindeki `proje` alanıdır. Küçük harfli tek kelime olmalı;
Türkçe harf kullanabilirsin. Başkaları paketi bu adla çağırır.

## 2. İşlemleri yaz

Dışarıdan kullanılacak işlemler `program.dil` içinde durur ve bütün türlerini
yazar. `sicaklik/program.dil`:

```text
# Sıcaklık dönüşümleri.

işlem fahrenhayta çevir
    dereceyi Ondalık olarak al
    Ondalık döndürür
    katı derece ile 1,8 in çarpımı olsun
    sonucu katı ile 32 nin toplamı olsun
    sonucu döndür

test "kaynama noktası"
    sonuç 100,0 için fahrenhayta çevir olsun
    sonuç 212,0 a eşit olmalı
```

Üst düzey cümleler (`"..." yaz` gibi) paketi kullananın çıktısına karışmaz.

## 3. Sına

```bash
dil denetle sicaklik
```

```bash
dil dene sicaklik
```

```bash
dil biçimle --denetle sicaklik
```

`dil dene`, girişten `... birimini kullan` ile ulaşılan birimlerin testlerini
koşar. Ulaşılmayan bir dosyada test varsa komut bunu `UYARI` satırıyla söyler;
o testler sonuca katılmaz.

## 4. Birden çok dosya

Paketi birimlere bölebilirsin, ama kullanan proje yalnız **giriş dosyasındaki**
işlemleri görür. Bir birimdeki işlemi dışarı açmak için girişte onu çağıran bir
işlem yaz. Bu, paketin iç düzenini kullananı etkilemeden değiştirmeni sağlar.

## 5. Başka projede kullan

```bash
dil yeni uygulama
```

```bash
dil ekle ./sicaklik uygulama
```

`uygulama/program.dil`:

```text
sicaklik paketini kullan

sonuç 37,5 için fahrenhayta çevir olsun
sonuç yaz
```

```bash
dil çalıştır uygulama
```

Çıktı `99,5` olur. Paketin kaynağı değişince proje eski kilitle sessizce
çalışmaz (P008); değişikliği inceleyip `dil kilitle uygulama` çalıştır.

## 6. İmzalı yayın dosyalarını üret

Anahtarı bir kez üret, proje klasörünün dışında sakla ve yedekle:

```bash
dil anahtar üret yayinci.zee-anahtar
```

```bash
dil paketle sicaklik --anahtar yayinci.zee-anahtar
```

`sicaklik/hedef/paket/` içinde dört dosya oluşur: kaynak arşivi (`.zep`), SBOM,
üretim kaydı ve imzalı yayın bildirimi. Yayımladığın sürümü değiştirme; yeni
içerik için `proje.dil` içindeki `sürüm` alanını artır. Yerel bağımlılığı olan
proje paketlenemez (P012).

## 7. Paylaş

Bugün çalışan yol kaynak paylaşımıdır: paketi bir Git deposunda tut, kullanan
onu projesinin yanına alıp `dil ekle <yol> <proje>` ile bağlasın.

`dil ekle ad@X.Y.Z --registry https://… --kök 1@sha256:…` uzak registry'den
imza ve sürüm denetimiyle paket alır. Ancak **herkese açık bir Zee registry'si
henüz yoktur** ve registry metadata'sını üreten sunucu aracı bu depoda değildir.
Sözleşme: [paket yayını](../spec/18-paket-yayini.md),
[registry güveni](../spec/19-registry-metadata-guveni.md).

## Yayımlamadan önce

- Her açık işlemin türleri yazılı ve en az bir testi var.
- `denetle`, `dene` ve `biçimle --denetle` temiz; `UYARI` satırı yok.
- `proje.dil` yalnız gerçekten gereken yetkinlikleri istiyor.
- Anahtar dosyası depoda değil.
