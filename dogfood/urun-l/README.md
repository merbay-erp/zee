# urun-l — iş uygulaması dogfood ürünü (K-545)

Gerçek ürün özeldir; bu klasör [RFC-0056](../../rfcs/0056-smtp-teslim-sonucu.md)
SMTP teslim sonucunun depo içi kanıt aynasıdır. Köken: [KOKEN.md](KOKEN.md).

| Sürtünme | Kanıt | Karar |
|---|---|---|
| F001: posta işçisi gönderim hatasında geçici reddi, kalıcı reddi ve yanıtsız kopmayı ayıramıyor; üçünü de yetkili incelemesine bırakıyor ve otomatik tekrar yapamıyor | `korpus/l001-teslim-durumu-elle.dil`, çözüm `korpus/l001-teslim-durumu.dil`, `compiler/tests/smtp_teslim_sonucu_testi.rs` | RFC-0056 Dilim A (K-545, uygulandı) |
| F003: kur işçisi resmî bülten adresindeki HTTPS reddinin nedenini ayıramıyor; yalnız `tls` görüyor | `compiler/tests/http_test_koku_testi.rs` (zincir retleri depo içi testle kanıtlı: eksik ara sertifika, yanlış ad, süresi dolmuş, henüz geçerli değil, güvenilmeyen kök; küme `compiler/tests/fixtures/http-tls-zincir/`) | K-546 (uygulandı); sunucu zinciri aynı gün tamamlandı. Açık: iptal uçtan uca sınanamaz; SMTP tarafında sertifika reddi K-552 ile sınanır, neden ayrılmaz |
| F002: aynı kuyruk kaydı yeniden gönderilince ileti kimliği değişiyor; alıcı sunucusu yinelemeyi tanıyamıyor | ürün deneyi (beş gönderimde beş kimlik) | RFC-0056 Dilim B (açık) |

Korpus vakaları `dogfood/korpus-v1.tsv` içindedir. K-164 kataloğundaki
F001–F016 dil ve tanı sürtünmeleriyle örtüşen madde yoktur. Ürün J'nin F003
ve F009 maddeleri (HTTP ve bağlantı hatasında karar) aynı sınıftandır: hata
değeri kararı vermeye yetecek ayrımı taşımıyordu.

Ürünün öbür istekleri (statik dosya sunumu, yerel
oran sınırı gözlemi) [backlog](../../docs/oncelikli-backlog.md) kaydındadır
ve bu aynada kanıtı yoktur.
