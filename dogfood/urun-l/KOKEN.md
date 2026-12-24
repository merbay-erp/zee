# ürün L ürün kökeni — K-545

Harici ürün: satın alma taleplerini, teklifleri ve araç vadelerini izleyen,
bütünüyle zee ile yazılan özel iş uygulaması. Web uygulaması ile kur ve
posta işlerini yürüten ayrı bir işçiden oluşur.

Ürün henüz sürüm denetiminde değildir; bu yüzden harici commit kimliği
yoktur. `docs/dogfood-projeleri-v1.tsv` içindeki `koken_commit`, aynanın
üzerine kurulduğu dil commit'idir (`f90941df`, 24 Aralık 2026). Ürün kaynağı
bu tarihte okundu; kaynak dosyaların SHA-256 değerleri:

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| posta işçisi kaynağı | `8939e13091d935ca667b8a51c5e83d5d96822f975cebf7a6cc3bbd60d5d06404` | `korpus/l001-teslim-durumu-elle.dil`, `korpus/l001-teslim-durumu.dil` |
| işçi proje bildirimi | `ae5d6e142ad2ed7ae93abf5743e910ecc4ce22b3a525255e24bce61c982380a4` | aynada yok |
| kuyruk ve teslim göçü | `4e428fb0376af6d22443d30e0bbb7897eb43fc74c8f2e51eabd1ec6d021d1929` | aynada yok |

Aynadaki dosyalar hermetik küçültmedir: ürün adı, alan adı, tablo ve işlev
adları, sunucu adresi ve müşteri bilgisi taşınmaz (ADR-087).

Ürünün işçisi her başarısız gönderimi tek duruma yazar ve kaydı yetkiliye
bırakır. Ürünün kendi deneyi aynı içeriği yerel bir SMTP taklidine beş kez
yollar: ileti sonundan sonra 450, 550 ve yanıtsız kopma tek hata metni
verir. `korpus/l001-teslim-durumu-elle.dil` bu kararı, hata metninden başka
girdi olmadan yeniden kurar. `korpus/l001-teslim-durumu.dil` aynı kararı hata
`verisi` içindeki `tür` ile verir; sözlükler elle kurulur, ağ çağrısı yoktur.
Gerçek SMTP taklidiyle koşan kanıt `compiler/tests/smtp_teslim_sonucu_testi.rs`
dosyasıdır. Ürün yeni sürüme geçene kadar işçisini değiştirmiyor.
