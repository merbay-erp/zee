# urun-m — sayısal hesap dogfood ürünü (K-588)

Gerçek ürün özeldir; bu klasör [RFC-0055](../../rfcs/0055-sayisal-altyapi.md)
Dilim A'nın depo içi kanıt aynasıdır. Köken: [KOKEN.md](KOKEN.md).

| Sürtünme | Kanıt | Karar |
|---|---|---|
| F001: düz döngüyle yazılan kare çarpım küçük boyutta cümle bütçesine dayanıyor; her hücre keyfî hassasiyetle toplanıyor | `korpus/m001-carpim-ondalik.dil` | Sabit genişlikli sayı RFC-0055 A (açık); bütçe RFC-0055 F (başlamadı) |
| F002: eğitim adımında ağırlığın hane sayısı her adımda yaklaşık üç katına çıkıyor; ürün ağırlığı elle yuvarlıyor | `korpus/m002-adim-yuvarlamasiz.dil`, bugünkü çözüm `korpus/m003-adim-elle-yuvarlama.dil` | RFC-0055 A (K-588, açık) |

Dilim A F001'i çözmez: tür değişse de cümle sayısı aynı kalır. Korpus vakaları
`dogfood/korpus-v1.tsv` içindedir. K-164 kataloğundaki F001–F016 dil ve tanı
sürtünmeleriyle örtüşen madde yoktur.
