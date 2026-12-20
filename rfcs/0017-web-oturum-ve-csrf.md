# RFC-0017 — Web oturumu, yetki, CSRF ve güvenilir proxy profili

- **Durum:** geçici kabul — K-088 güvenlik profili, K-134 istek transaction'ı,
  K-137 ortak durum/rate-limit, K-139 kanonik origin/loopback peer ve K-140
  byte HTTP framing sınırı saldırı regresyonlarına; K-185 doğrulanmış oturum
  bilgisi ve K-188 güvenli oturum yönetimi gerçek ERP gereksinimine bağlandı
- **Tarih:** 1 Eylül 2026
- **Revizyon:** 14 Aralık 2026 — K-404/GB-225, ADR-079 eki (önceki K-188, 30 Eylül)
- **İlgili kararlar:** K-082, K-087, K-088, K-134, K-137, K-139, K-140,
  K-185, K-188, ADR-010, ADR-018, ADR-034, ADR-036, ADR-037, ADR-076,
  ADR-079; B-046, B-052, B-053, GB-026, GB-028, V1-P0-03
- **Normatif metin:** spec/12

## Problem

K-087 web rotasını uygulama eyleminden ayırdı ancak kullanıcının elle
ürettiği küçük tokenı çereze ve dosyaya yazmasını engellemiyordu. Düz
parola, session fixation, CSRF, yetkinin istemciden gelmesi ve sahte proxy
başlıkları production sözünü imkânsız kılıyordu.

Güvenlik doğru yazılması gereken bir örnek değil, atlanamayan dil/runtime
kapısı olmalıdır.

## Karar

1. Unsafe rota erişim politikasını ilk satırda açıklar; public olmak da
   sessiz varsayım değildir.
2. Tarayıcı unsafe yöntemleri sunucu oturumuna bağlı CSRF synchronizer token
   olmadan rota gövdesine ulaşamaz.
3. Oturum kimliği ve CSRF işletim sistemi CSPRNG'sinden ayrı 256 bit değerler
   olarak üretilir. Depoda oturum kimliğinin yalnız özeti tutulur.
4. Giriş eski/anonim oturumu siler; kimlik ve CSRF'yi birlikte döndürür.
   Çıkış kaydı iptal eder. Anonim form oturumu 10, giriş oturumu 30
   dakikadır.
5. Parola API'si yalnız Argon2id PHC doğrular; CLI aynı biçimde özet üretir.
6. Rol sunucu oturumunda tutulur. 401 kimlik, 403 yetki/CSRF ayrımı korunur.
7. Production sunucusu TLS yazmaz. Yalnız loopback'teki güvenilir HTTPS
   reverse proxy'ye bağlanır ve Host/proto/Origin üçlüsünü doğrular.
8. Production çerezi `__Host-`, Secure, HttpOnly, SameSite=Lax, Path=/ ve
   sınırlı Max-Age taşır.
9. Bir istekteki oturum/çerez mutation'ı ilk yanıtla birlikte tamponlanır.
   Yalnız rota başarıyla bitip socket yanıtı eksiksiz yazılırsa commit edilir;
   deadline, runtime/yazma hatası veya yanıtsız rota hepsini geri alır.
10. `--web-proxy` production profili oturum, revoke, expiry ve oran
    sayaçlarını proje kökündeki kalıcı ortak depoda atomik tutar. Deneysel web
    süreç içi adaptörü kullanabilir.
11. Kanonik istemci kimliği yalnız güvenilir loopback proxy'nin yeniden
    kurduğu tek-hop `Forwarded` başlığındaki IP'dir. İstemciden taşınmış proxy
    başlıkları ve `X-Forwarded-For` kimlik kaynağı değildir.
12. Production profili istemci+yöntem+sorgusuz path için 60 saniyede 100,
    CSRF için 60 saniyede 60 ve Argon2id parola doğrulaması için 300 saniyede
    5 denemelik ortak atomik pencere uygular. Aşım 429'dur; depo/kapasite
    güvenle yönetilemiyorsa 503'tür.
13. V1 sunucusu process başına tek worker'dır. Eşzamanlı kapasite, aynı
    depoyu paylaşan N ayrı süreç ve her süreç için `--web-worker-port` ile
    kurulur; process içi thread-pool sözü verilmez.
14. `--web-proxy`, Host, tek-hop `Forwarded host` ve unsafe Origin, outbound
    allowlist ile aynı kanonik `AgHedefi` DNS/IPv6/port parser'ını kullanır.
    Listener sabit `127.0.0.1`e bind eder ve kabul edilen socket peer'ini de
    loopback olarak doğrular.
15. HTTP request-line, header ve gövde, metne çevrilmeden önce tek byte
    parser'da doğrulanır. Yalnız CRLF+origin-form+HTTP/1.0/1.1 ve exact tek
    `Content-Length` kabul edilir; TE, obs-fold, NUL, UTF-8 dışı ve fazla/eksik
    framing fail-closed reddedilir.
16. Doğrulanmış sunucu oturumundaki kullanıcı ve rol, yalnız rota kapsamındaki
    `oturum` sözlüğünde okunur. Tarayıcı girdisi bu sözlüğü dolduramaz;
    oturum sırrı, özeti ve CSRF belirteci uygulamaya açılmaz.
17. Uygulama, kullanıcıya ait geçerli oturumları sır taşımayan SHA-256 özet
    kimliği ve zaman metadata'sıyla listeleyebilir; tek bir özet kimliği ortak
    depoda transaction kapsamında iptal edebilir. Ham bearer ve CSRF değeri bu
    yüzeyden çıkmaz.

## Dil yüzeyi

```text
GET "/giris" adresine istek geldiğinde
    csrf csrf belirteci olsun
    # csrf, formdaki _csrf alanına yazılır

POST "/giris-yap" adresine istek geldiğinde
    herkese açık
    "parola" alanı gerekli
    verilen parola_özeti ile doğrulanıyorsa
        "Zeynep" kullanıcısını "yönetici" rolüyle oturuma al

POST "/kaydet" adresine istek geldiğinde
    "yönetici" yetkisi gerekli
    "not" alanı gerekli
    # iş kuralı eylem olarak çağrılır

POST "/cikis" adresine istek geldiğinde
    oturum gerekli
    oturumu kapat

GET "/panel" adresine istek geldiğinde
    oturum gerekli
    kullanıcı oturumun "kullanıcı" değeri olsun
    rol oturumun "rol" değeri olsun

    oturumlar kullanıcı ile web oturumlarını listelemeyi dene olsun
    # listedeki "kimlik" alanı ham çerez değil güvenli iptal hedefidir

POST "/oturum-iptal" adresine istek geldiğinde
    oturum gerekli
    "kimlik" alanı gerekli
    kimlik isteğin "kimlik" değeri olsun
    iptal kimlik ile web oturumunu iptal etmeyi dene olsun
```

## Reddedilen seçenekler

- **Uygulamanın elle token üretmesi:** CSPRNG, rotation, ömür ve revoke
  her uygulamada yeniden, eksik ve denetlenemez kurulurdu.
- **İmzasız JWT'yi varsayılan yapmak:** istemci tarafı rol/revoke karmaşası
  ve anahtar yönetimi getirir. Stage 0 için sunucu tarafı depo daha küçük ve
  daha açık bir sözdür.
- **Naif double-submit cookie:** CSRF değerini sunucu oturumuna bağlamadan
  cookie enjeksiyonu riskini büyütürür. Synchronizer token seçildi.
- **Runtime içinde TLS:** sertifika, cipher ve protokol yaşam döngüsünü
  bootstrap sunucusuna yükler. Dar loopback + doğrulanan reverse proxy sınırı
  seçildi.

## Kanıt

Conformance paketi CSPRNG farklılığını, Argon2id doğru/yanlış parolayı,
session rotation/revoke/süre dolumunu, rol ayrımını, eksik/sahte/geçerli
CSRF'yi, zorunlu alanı, güvenli çerez niteliklerini, CRLF enjeksiyonunu,
tekrarlı Host'u ve yanlış proto/Origin'i olumsuz testlerle sabitler.
K-134 kanıtı ayrıca timeout/runtime hatasında erken yanıtın, giriş çerezinin ve
sunucu oturumunun sızmadığını; gerçek TCP'de commit öncesi bayt çıkmadığını ve
socket yazma hatasının oturumu commit etmediğini doğrular.
K-137 kanıtı iki bağımsız CLI sürecinde login'in diğer worker'da görülmesini,
restart sonrası oturumun korunmasını, worker'lar arası logout/revoke'u ve
iki worker'a dağıtılan yanlış parola denemelerinin altıncıda Argon2id öncesi
429 olmasını doğrular. Ayrı persistent depo testleri bozuk şema/symlink'i,
Unix izinlerini, expiry'yi, koşullu rollback'i ve on eşzamanlı istemcide atomik
oran eşiğini korur.
K-139 kanıtı DNS harf farkı, varsayılan/farklı port, standart metinsel IPv6,
geçersiz şema/yol/kullanıcı/etiket/ayraç/port ve loopback/dış peer ayrımını;
mimari test ise ikinci origin parser'ının geri dönememesini doğrular.
K-140 kanıtı CRLF, request-target, alan adı/değeri, TE/CL, exact gövde ve
UTF-8 olumsuzlarını sabit regresyonla; ham byte uzayını ayrı libFuzzer
hedefiyle tarar.
K-185 kanıtı Zee ERP dogfood gereksinimini derler; gerçek adaptör testinde
istemcinin taklit ettiği iç oturum alanlarını atıp yalnız sunucu deposundaki
kullanıcı ve rolü verir, ayrıca `oturum` adının rota dışında A001 olduğunu
sabitler.
K-188 kanıtı ERP dogfood reproducer'ında listeleme/iptal ifadelerini derler;
çekirdek test güvenli kimliğin ham belirteçten farklı olduğunu, kullanıcı
izolasyonunu, idempotent iptali ve iptal edilen kaydın sonraki istekte
tanınmadığını doğrular. Rota testi sahte iç metadata'yı atıp güvenilir depo
değerlerini yeniden kurar.

## Parola değişimi ve eşzamanlı giriş (K-404)

[Ürün H](../dogfood/urun-h/KOKEN.md) parola değişiminde tekil iptal
döngüsü çalıştırıyor. Henüz kaydedilmemiş bir giriş listede bulunamaz.
Boş bir liste de bir sonraki kaydın eski parolayla doğrulanmadığını
göstermez. Bu yüzden toplu iptal isteğe açıkça eklenir. Yeni bir
`oturuma al` çağrısı geçerli cihazın belirtecini ve CSRF değerini döndürür.
Parolasını unutan kullanıcı için, sıfırlama yetkisi doğrulandıktan sonra
aynı iptal giriş açmadan uygulanır.

[ADR-079](../adr/079-erp-oturum-listeleme-ve-iptal.md) neslin neden
işlem başında okunduğunu ve hangi sırada geri alındığını açıklar.
Sözleşme [spec/12 §2](../spec/12-web-guvenlik-profili.md) ve
[iki süreçli sınama](../compiler/tests/web_cok_surec_testi.rs) ile izlenir.

## Gövdeyle iç oturum alanı (K-514)

İç istek zarfında çerez satırı yalnız `Cookie` başlığı varsa yazılır.
Başlık yokken gövde ikinci satırdan başlar. Doğrulanmış oturumu zarfa
ekleyen adım iç oturum adlarını yalnız ilk çerez satırından ayıklıyordu.
Gövdesi boş bir çerez satırıyla başlayan oturumsuz istekte sonraki gövde
satırı çerez satırı konumuna geçiyor ve yorumlayıcı onu çalışma zamanının
yazdığı oturum sayıyordu (GB-234). `oturum gerekli` ve rol politikaları
sunucu deposuna baktığı için aşılmıyordu. Etkilenen, herkese açık rotada
`oturum` sözlüğünü okuyan programdı.

Artık çerez satırı boş kalan ve gövdesi çerez satırı gibi başlayan
istekte boş çerez satırı açıkça yazılır. Gövde hiçbir yolla çerez satırı
olamaz. Makine ve DAV zarfları bu kuralı zaten uyguluyordu
([ADR-179](../adr/179-makine-uc-noktasi.md)). Dil yüzeyi ve tanılar
değişmez. Kanıt `regression/security/govdeyle-ic-oturum.dil`: düzeltme
öncesi `200 oturum var`, sonrası `200 oturum yok`. Gerçek süreçte
`--deneysel-web` ile yerel deneme aynı sonucu verdi; `--web-proxy` kipi
aynı işlevi kullanır, ayrıca çalıştırılmadı.

## Bilinçli sınır

Secret dağıtımı, proxy kurulumu ve sertifika yenileme deployment
sorumluluğudur. V1 ortak depo garantisi aynı makineyi veya güvenilir kilit ve
atomik replace semantiği taşıyan ortak dosya sistemini paylaşan süreçlerle
sınırlıdır; çok-hostlu harici backend ayrıca tasarlanacaktır. Idempotency
anahtarı RFC-0015'in ayrı açık kapısıdır; V1-P0-03'te oturum/kimlik sözüymüş
gibi gösterilmez.
