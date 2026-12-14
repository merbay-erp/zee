# ADR-079 — ERP için güvenli oturum listeleme ve tekil iptal

- **Durum:** kabul
- **Tarih:** 30 Eylül 2026
- **İlgili kayıt:** K-188, RFC-0017, spec/12, GB-028

## Bağlam

Zee ERP parola, MFA, rol, kullanıcı ve tenant güvenlik değişikliklerinde mevcut
oturumları sunucu tarafında düşürmek; ayrıca kullanıcıya etkin cihazlarını
gösterip tek bir oturumu kapatmak zorundadır. Runtime ortak kalıcı depoda
worker/restart güvenli revoke tutuyordu fakat uygulamaya yalnız mevcut oturumu
kapatma cümlesini veriyordu. ERP'nin çerez belirtecini saklaması veya ikinci
bir oturum otoritesi kurması güvenlik durumunu ikiye bölerdi.

## Karar

1. Runtime, kullanıcının geçerli kimlikli oturumlarını `web-oturumu`
   yetkinliği altında listeler. Sonuç yalnız SHA-256 özet kimlik, kullanıcı,
   rol ve oluşturma/son erişim/son geçerlilik anlarını taşır.
2. Ham çerez belirteci ile CSRF belirteci uygulamaya hiçbir zaman açılmaz.
3. Tekil iptal yalnız 64 haneli küçük harfli SHA-256 kimliğini kabul eder ve
   istek transaction'ında ortak depoya uygulanır. Bulunmayan kimlik idempotent
   sıfır, silinen kimlik bir döndürür.
4. Mevcut oturum iptal edilirse yanıtla tarayıcı çerezi de silinir. Hata veya
   socket yazma arızasında mevcut transaction rollback sözü korunur.
5. ERP kullanıcı-geneli iptali listeyi dolaşıp her güvenli kimliği iptal ederek
   kurar; runtime ikinci bir kullanıcı/tenant yetki modeli eklemez.
6. Gerçek ürün ihtiyacı iki yeni ifade kalıbını zorunlu kıldığı için K-174
   syntax freeze penceresi 30 Eylül–28 Ekim 2026 olarak yeniden başlatılır.

## Reddedilen seçenekler

- **Ham cookie tokenını ERP'ye vermek:** bearer sırrını uygulama/veritabanı ve
  log yüzeyine taşır.
- **ERP'de ayrı session tablosu:** runtime deposu ile yarışan iki revoke
  otoritesi ve fail-open sapma üretir.
- **Yalnız kullanıcı-geneli revoke:** etkin cihaz görünümü ve tek cihaz çıkışı
  ihtiyacını karşılamaz.

## Sonuç

Zee, ortak depo sahipliğini koruyarak gerçek ERP güvenlik yaşam döngüsünü
destekler. Değişiklik dil yüzeyini büyüttüğü için uyumluluk fixture'ı, yeniden
başlatılmış syntax freeze, dogfood reproducer'ı ve güvenlik bulgusu aynı
değişiklik setindedir.

## K-404 eki — Parola değişimi ile giriş yarışı (14 Aralık 2026, GB-225)

[Ürün H](../dogfood/urun-h/KOKEN.md) girişte parolayı doğruluyor,
parola değişiminde ise o an görebildiği diğer oturumları siliyor. Listeyi
ikinci kez okumak da henüz bitmemiş bir girişi kapsayamaz. Boş listede
bile iptal niyetinin belirtilmesi gerekir. Bu nedenle eski listeleme
okuma olarak kalır. Yeni ifade `kullanıcı ile web oturumlarını iptal
etmeyi dene` olur. [Eski kararın](../docs/web-production-profili.md)
tekil iptali ve kimlik biçimi korunur.

1. İstek başındaki `degisiklik_sirasi` parola özeti okunmadan alınır.
   O sırada kanonik kullanıcı adı henüz bilinmeyebilir. Önce giriş
   yapıp sonra nesil okumak eski parolanın kabulüne yol açardı.
   K-218 çerezsiz bellek yolunda dosya okunmaz. Bu istek geçerli CSRF
   taşıyamaz ve toplu iptal yapamaz.
2. Oturum commit'i aynı kilit içinde yeni girişlerin ve iptallerin
   kullanıcısını son iptal sırasıyla karşılaştırır. Geç kalan istek
   oturum ve çerez yayımlayamaz. Önce kaydedilmiş oturumları iptal
   işlemi bizzat siler. Daha sonra aynı istekte açılan oturum kalır.
   Parola, ham çerez ve nesil sayısı uygulamaya açılmaz.
3. İlk toplu iptal mevcut dosyayı iç biçim 2'ye geçirir. Böylece eski
   yazıcı tanımadığı bir alanı atıp kaydı sessizce bozmaz. En çok 4096
   kullanıcı özeti tutulur. Aynı sırada tahliye edilen tüm kayıtların
   son sınırı korunur. Sınırdan eski bir giriş, kullanıcı artık tabloda
   yoksa bile reddedilir. İşlem sırası taşmasında toplu iptal reddedilir.
4. İstek iptali bekleyen işlemi atar. Commit sonrası telafi, değişen
   oturum ve nesil kayıtlarıyla tahliye sınırının beklenen değerlerini
   denetler. Daha yeni bir toplu iptal varsa eski bir çıkışın geri
   alınması bile önceki oturumu canlandıramaz. Farklı kullanıcının
   bağımsız güncellemesi ezilmez.
5. [ADR-183](183-calisma-zamani-alan-sinirlari.md) gereği
   tekil ve toplu hedef, aynı IO çağrısında iki ayrı enum seçeneğidir.
   Hedefin yazımından tür tahmini yapılmaz. Eski iz olayı korunur.
   Toplu olayda yalnız kullanıcı özeti ve işlem sonucu taşınır.

Sınır ortak oturum deposudur. Ürün parola kaydını güncellerken aynı
hesaba erişimi sıraya koyar. Ayrı veritabanı commit'i, süreç kesintisi
ve yanıtın teslim edilememesi için ürünün
[uzlaştırma adımları](../docs/web-production-profili.md) gerekir.
Ürün deposuna aktarım açık kalır.
