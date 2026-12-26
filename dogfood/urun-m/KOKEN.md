# ürün M ürün kökeni — K-588

Harici ürün: sayısal hesap yapan, bütünüyle zee ile yazılan özel ürün. Bugün
kesin `Ondalık` ile yazılmış denetim programları var; bunlar ileride kayan
noktayla yapılacak hesabın doğruluğunu sınayacak.

Kaynak 26 Aralık 2026'da `4828afeea82000e8b7a7ccc50e2828782e415b7a`
commit'inde, proje sahibinin izniyle ve yalnız okunarak incelendi.
`docs/dogfood-projeleri-v1.tsv` içindeki `koken_commit` bu harici commit'tir.

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| çarpım denetimi kaynağı | `e5f8a7eacfa44b2721aa0467ed334502e25997e050c37c936ceca95f5d5f0944` | `korpus/m001-carpim-ondalik.dil` |
| küçük ağın eğitim denetimi kaynağı | `6d67ec46f38cc22af7d07ea7871896ff7d6f74e5b2ffdd01dc27584bd3226ec7` | `korpus/m002-adim-yuvarlamasiz.dil`, `korpus/m003-adim-elle-yuvarlama.dil` |

Aynadaki dosyalar küçültmedir, kopya değildir: ürün adı, işlem adları, açıklama
satırları ve sınama verisi taşınmaz (ADR-087).

- `m001` ürünün düz liste üzerindeki üç iç içe döngüsünü ve satır-sütun konum
  hesabını korur. Boyut denetimi ve dikdörtgen tablo desteği çıkarıldı.
- `m002` ve `m003` ürünün ağından tek yolu alır: iki ağırlık, tek örnek,
  etkinleştirme işlevi yok. Ürün yeni ağırlığı 34 basamağa yuvarlar ve bunu hane
  büyümesi yavaşlattığı için yaptığını kendi kaynağında yazar. `m003` aynı
  çözümü 15 kesir hanesiyle gösterir; `m002` yuvarlama çıkarılınca olanı.

## Ölçüm

Ürün dosyaları çalıştırılmadı; sayılar yalnız aynadandır. Tek makine (macOS
arm64), tek koşu, `3fe51d56b6f2` geliştirme ikilisi. Taban sürümle
yinelenmedi; kalıcı performans tarihçesi değildir.

| Koşu | Sonuç |
|---|---|
| `m001` döngüsü, 60×60 | 0,8 sn |
| `m001` döngüsü, 100×100 | 3,3 sn, tamamlandı |
| `m001` döngüsü, 107×107 | tamamlandı |
| `m001` döngüsü, 108×108 | C023 ile durdu |
| `m002`, 8 adım: ağırlığın karakter sayısı | 8, 23, 68, 203, 608, 1823, 5468, 16403 |
| `m003`, 8 adım: ağırlığın karakter sayısı | 8, 17, 15, 17, 17, 17, 17, 17 |

RFC-0055'te aktarılan "100×100'de C023" ölçümü bu aynada yinelenmedi: aynanın
iç döngüsü 100×100'de 10.000.000 cümle sınırının altında kalıyor.
