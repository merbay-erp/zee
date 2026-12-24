# ADR-194 — Hata sınıfı: `kod` ve `tür`den türetilen kapalı karar alanı

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-462, [RFC-0052](../rfcs/0052-hata-siniflari.md),
  [spec/15 §3a](../spec/15-yapilandirilmis-hata-degeri.md), ADR-059 (core freeze)

## Bağlam

Yakalanabilir hatalar `kod` ve çoğu alanda `verisi` içinde `tür` taşır.
Program hatadan sonra ne yapacağına karar vermek için alan başına `tür`
listesini elle sayıyordu; listeler alanlar arasında tutarsızdı ve tabloda
olmayan yeni bir değer sessizce "yeniden dene" dalına düşüyordu. Sürtünme iki
üründe görüldü (ürün H aynasındaki iç içe `tür` zinciri, ürün J'nin karar
tablosu ve Zee iskeleti). Proje sahibi 12 Aralık 2026'da uygulamayı onayladı.

## Karar

1. `hatanın sınıfı` yeni bir özellik erişimidir; değer Metin'dir ve kapalı
   kümedendir: `geçici`, `kalıcı`, `sınır`, `güvenlik`, `kapanış`, `belirsiz`.
2. Sınıf hata değerinde **saklanmaz**; erişim anında `kod` ve `tür`den tek
   merkezî tabloyla türetilir (`yorumlayici/hata_sinifi.rs`). Böylece var olan
   bütün çıktılar (`yaz`, `verisi`, `json metni`, IO izi) bayt bayt aynı kalır.
3. Tabloda olmayan çift ve programın kendi hatası `belirsiz`dir. Varsayılan
   bilinçli olarak `geçici` değildir: bilinmeyen hatayı yinelemek en pahalı
   yanlış karardır.
4. Beş sınıf korunur. Ürün J `sınır`ı ayrı karara bağlamıyor; ürün H uzun
   satıra kalıcı yanıt veriyor. `sınır` ayrı kaldığında iki ürün de kendi
   kararını `kalıcı` ile birleştirerek yazabilir; tersi mümkün değildir.
5. Taslakta tartışmalı kalan satırlar: HTTP `istek_reddi` `kalıcı` (istek ağa
   çıkmadan biçim, sınır, yetkinlik ya da hedef yüzünden reddedilir; tek
   başına güven reddi değildir), HTTP `kaynak_sınırı` ve `yanıt_boyutu`
   `sınır`, DNS `ret` `kalıcı` (çözücünün politika reddi; doğrulama hatası
   değil). PostgreSQL SQLSTATE sınıfıyla eşlenir.
6. Yeni koşul yüklemi, yeni tanı kodu ve yeni bağımlılık yoktur. Var olan
   `tür` adları yeniden adlandırılmaz.

## Sonuçlar

### K-472 düzeltmesi (14 Aralık 2026)

Program da aynı `kod` ve `tür` çiftini üretebildiği için bu iki alan
tek başına karar vermeye yetmez. Yeni bir hata oluşturulurken yorumlayıcı
kaynak olarak programı veya çalışma zamanını işaretler. Sınıf okunurken
program hatası doğrudan `belirsiz` döner. PostgreSQL kuralı dahil bütün
tablo aramaları çalışma zamanı hatalarına uygulanır.

İşaret kopyalama ve yeniden yaymada korunur. Sarmalayan hata ile nedeni
ayrı kökenler taşıyabilir. Eşitlik dört açık alana bağlı kalır. JSON ve
`verisi` sözlüğüne iç işaret eklenmez. Uygulama sınıfı saklamaz.

### K-545 eki (24 Aralık 2026)

C029 kod düzeyinde `geçici` idi. Ürün L'nin posta işçisi kalıcı reddi ve
ileti sonundan sonra yanıtsız kalan gönderimi ayıramadığı için
([RFC-0056](../rfcs/0056-smtp-teslim-sonucu.md)) C029 `tür` tablosuna
taşındı. Kod düzeyi satırı kaldırıldı: `tür` taşımayan C029 ve
`teslim_belirsiz` `belirsiz` döner. Bu, "bilinmeyeni `geçici` sayma"
kararının e-postaya uygulanmasıdır; sınıfa göre yeniden gönderen program
için davranış değişikliğidir ve sürüm notunda göç adımıyla yazılıdır.
Taşıyıcı sınıfı kapalı kümeden ve doğrulanmış sayısal koddan kurar; sunucu
metni hiçbir alana girmez.

### Diğer sonuçlar

- Dondurulmuş yüzeye bir kalıp kelimesi girer: `sınıfı`
  (`dil-yuzeyi-v1.tsv`). Yapı alanı `sınıf` olan programlar etkilenmez:
  K-064 kuralı gereği yapıda alan erişimi önce gelir.
- Yeni `tür` eklemek tabloya satır eklemeyi gerektirir. Kapı testi enum
  yazımlarını (C018, C033, C034) ve kodlama sabitlerini (C032, C016)
  kaynaktan tarar; C030 ve C035 dizgi sabitleri taranmaz, spec tablosuyla
  elle eşlenir.
- Kod düzeyinde kaba kalan sınıflar spec/15 §3a'da AÇIK olarak yazılıdır.
- Ürün H aynasındaki `tür` zinciri yeniden yazılmadı: ayna ürünün gerçek
  kodunu yansıtır ve ürün `kapanıyor` için ayrı yanıt satırı yazar; değişiklik
  ürünün kendi kararıdır.

## Elenenler

- Sınıfı `verisi` sözlüğüne yazmak: var olan programların çıktısını değiştirir.
- `yeniden_denenebilir` mantıksal alanı: güvenlik ve kapanış kararlarını ayıramaz.
- Bilinmeyeni `geçici` saymak: ürün J ekibinin asıl sürtünme dediği davranış.
