# K-281 — imzalı owned PDF çağrısı

`ana.dil` iş tanımını `diye sor` ile gönderir. Standart girdiden gelen
makbuzu `cevabın json alanlarını almayı dene` ile ağ izni olmadan okur.
Yalnız `status` alanı `"produced"` olduğunda `PDF_PLUGIN_DONE` yazar.
Geçersiz makbuz veya başka bir durum `PDF_PLUGIN_REJECTED` üretir.

[Host protokolü](../../docs/pdf-plugin-host.md) ve
[ADR-141](../../adr/141-imzali-pdf-stdio-host.md) paket/trust/capture/owned cleanup
sınırlarını taşır. PDF kodu ve üç asset ile iki özgün notice
[eski fixed fixture'dan](../pdf-host/README.md) gelir; ikinci asset kopyası veya
anahtar kaynak kontrolüne eklenmez. Tasarım/teknik golden'dır; anonim gerçek
ürün korpusu/adoption/P08 diye dogfood kaydı yapılmaz.
