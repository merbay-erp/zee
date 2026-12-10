# Web production profili

Zee V1 web runtime'ı process başına bilinçli olarak tek worker'dır. Bir worker
aynı anda bir bağlantıyı okur, bir Zee request'i çalıştırır ve yanıtı bitirir.
Production concurrency'si, aynı proje kökünü paylaşan birden çok süreç ve
önlerindeki HTTPS reverse proxy ile kurulur.

Örnek iki worker:

```sh
dil çalıştır --web-proxy https://panel.example --web-worker-port 18091 uygulama.dil
dil çalıştır --web-proxy https://panel.example --web-worker-port 18092 uygulama.dil
```

Kaynak içindeki `sunucu başlat` kapısı production kipinde worker portuyla
geçersiz kılınır; rota ve uygulama kaynağı iki süreçte aynıdır. Proxy yalnız
`127.0.0.1:18091` ve `127.0.0.1:18092` hedeflerine yük dağıtır. Runtime
loopback dışına açılmaz; listener `127.0.0.1`e bind eder ve kabul edilen socket
peer'inin loopback olduğunu ayrıca doğrular.

## Deneysel web üretim değildir (K-400)

`dil çalıştır --deneysel-web` yalnız aynı makinedeki tarayıcı için
prototiptir: `127.0.0.1`'e bağlanır, yalnız `localhost`/`*.localhost`/
`127.0.0.0/8`/`[::1]` Host'una yanıt verir (başkasına 421), Secure çerez ve
HSTS taşımaz, systemd soket devri almaz. İnternete açık hizmet, reverse proxy
ya da tünel arkası her süreç bu sayfadaki `--web-proxy` profilini kullanır;
Host'u `127.0.0.1` olarak yeniden yazan bir proxy/tünelle deneysel kipi
dışarı açmak operatör kuralıyla YASAKTIR (spec/12 §5a, ADR-176). Dağıtım
denetimi: üretim hostunda `ps -eo args | grep "dil çalıştır"` çıktısında
`--deneysel-web` geçmemelidir.

## Tek komutla çok işçi (K-336/K-337, Unix)

```sh
dil çalıştır --web-proxy https://panel.example --web-worker-port 18091 \
  --web-isci-sayisi 4 --web-saglik-port 18099 uygulama.dil
```

Yönetici süreç `127.0.0.1:18091`'i bir kez bağlar ve aynı dinleyiciyi dört
işçiye devreder; proxy tek hedefe (`server 127.0.0.1:18091;`) gider. Oturum,
CSRF ve varsayılan ortak oran deposu tek süreçle aynı davranır. Açılış işini
koruyun:

```zee
açılış_sahibi birincil süreç olsun
açılış_sahibi ise
    uzlastirma yarım yüklemeleri uzlaştır olsun
```

İkincil işçiler birincil `sunucu başlat`a ulaşmadan başlamaz; çöken işçi
ikincil olarak yeniden başlar ve açılışı tekrarlamaz. `systemctl stop` (SIGTERM)
kabul edilmiş istekleri tamamlatıp grubu kapatır; unit'te `KillMode=mixed`
ya da varsayılan `control-group` uygundur, `TimeoutStopSec` en az 45 sn olmalı.
`curl http://127.0.0.1:18099/saglik` bütün işçiler yaşıyorsa 200 döner.
`--web-oran-deposu bellek` işçi başınadır (sınır N katı); tek süreçle aynı
oran davranışı için varsayılan ortak depoyu kullanın. Windows'ta bu profil
yoktur: yukarıdaki ayrı portlu süreçler + proxy dengelemesi kullanılır.
Normatif metin spec/12 §7, karar ADR-161.

### Ölçülen kapasite (K-447)

Tek Mac'te (arm64, 14 çekirdek, istemci aynı makinede) 32 eşzamanlı
istemciyle 10.000 turluk döngü yapan rota 1 işçide 300, 4 işçide 1.179,
8 işçide 2.175 istek/sn verdi; p99 109, 31 ve 23 ms. Süreç ağacı işçi başına
yaklaşık 10 MiB bellek kullanır. 4 işçiyle 30 dakikalık sürekli yükte 38,5
milyon isteğin hepsi başarılı oldu ve bellek büyümedi. İşçi sayısı kadar boş
bağlantı bütün işçileri istek okuma sınırı (10 sn) boyunca tutar; bu yüzden
tamponlayan proxy önde olmalıdır. Rakamlar gözlemseldir, sözleşme değildir;
yöntem ve tam tablo [K-447 ölçümünde](incelemeler/k447/README.md).

## Ortak durum

Production worker'ları proje kökündeki `.zee/web-durumu-v1.json` dosyasını
paylaşır. Burada tokenın kendisi değil SHA-256 özeti, CSRF, kullanıcı/rol,
mutlak expiry ve atomik oran pencereleri tutulur. Süreç restart'ı oturumu
silmez; bir worker'daki logout diğerlerinde hemen görünür. `.zee`/dosya Unix
izinleri 0700/0600'dür. Dosya başka bir klasöre kopyalanmamalı, elle
düzenlenmemeli ve web sunucusundan servis edilmemelidir. `.zee/` kaynak
kontrolünde ve temiz kaynak arşivinde yok sayılır; klasör silinirse bütün
oturumlar ve oran pencereleri bilinçli olarak sıfırlanır. Yedek alınacaksa
dosya izinleriyle birlikte özel runtime durumu olarak korunmalıdır.

Bu adaptör aynı makine veya güvenilir, kilit ve atomik replace semantiği aynı
olan ortak dosya sistemi içindir. Birden çok host için vaat edilen harici depo
adaptörü henüz yoktur.

## Parola değişiminde öteki oturumları kapatma (K-404)

Parola değiştirildiğinde ya da sıfırlandığında kullanıcının öteki cihazlardaki
oturumları kapatılmalı, işlemi yapan oturum korunmalı ya da döndürülmelidir.
Bunun için yeni bir dil ifadesi yoktur ve gerekmez: K-188 listeleme/iptal
ifadeleri ile `oturuma al` döndürmesi yeterlidir (spec/12 §2, K-404 maddesi).

```text
POST "/parola" adresine istek geldiğinde
    oturum gerekli
    kullanıcı oturumun "kullanıcı" değeri olsun
    rol oturumun "rol" değeri olsun
    mevcut oturumun "kimlik" değeri olsun
    # ... eski parolayı doğrula, yeni özeti eylem içinde kaydet ...
    sonuç kullanıcı ile web oturumlarını listelemeyi dene olsun
    sonuç başarılıysa
        girdiler sonucun değeri olsun
        her girdi için
            kimlik girdinin "kimlik" değeri olsun
            kimlik mevcut a eşit değilse
                iptal kimlik ile web oturumunu iptal etmeyi dene olsun
        kullanıcı kullanıcısını rol rolüyle oturuma al
        "/hesap" adresine yönlendir
    değilse
        "oturumlar kapatılamadı" yanıtını 503 durumuyla gönder
```

- Son `oturuma al` satırı geçerli oturumu yeni belirteç ve CSRF ile döndürür;
  oturumu aynı belirteçle tutmak isteyen uygulama bu satırı atlar. Döndürme
  önerilir: parola değişimi bir yetki değişimidir.
- Hepsi tek istek transaction'ıdır. Rota başarıyla biterse parola eylemi,
  iptaller ve döndürme birlikte commit edilir; hata olursa hiçbiri uygulanmaz
  ve kullanıcı yeniden deneyebilir. İptal başarısız `Sonuç` döndürürse rota
  başarı yanıtı vermemeli, 503 ile bitmelidir.
- Oturumsuz "parolamı unuttum" akışında `mevcut` yoktur; aynı liste koşulsuz
  iptal edilir.
- Yalnız aynı kullanıcının oturumları listelenir; başka kullanıcı etkilenmez.
  N işçi ve restart aynı `.zee/web-durumu-v1.json` durumunu gördüğü için iptal
  bütün işçilerde hemen 401 olur.
- Bilinçli sınır: listeleme yalnız commit edilmiş oturumları görür. Eski
  parolayı bilen biri, değişim isteği sürerken eski parolayla girişini
  tamamlarsa o oturum listeye girmeyebilir. Bu pencere değişim isteğinin
  süresi kadardır ve saldırganın o anda eski parolayı bilmesini ister.
  Uygulama giriş ve parola değişimini PostgreSQL'de aynı kullanıcı satırı
  üzerinde `SELECT … FOR UPDATE` ile sıraya sokarak ve girişte doğrulanan özeti
  koşul alan `UPDATE … WHERE parola_ozeti = $2` ile daraltabilir. İstek başına
  denetlenen kullanıcı oturum kuşağı gibi bir çalışma zamanı ilkeli yoktur;
  gerçek ürün kanıtı olmadan core freeze altında eklenmez.

Kanıt: `compiler/tests/web_testi.rs`
`parola_degisiminde_oteki_oturumlar_mevcut_yuzeyle_kapatilir` (aynı
kullanıcının iki öteki oturumu 401, eski belirteç 401, yeni belirteç 200,
başka kullanıcı 200, ikinci değişim idempotent; iptallerden sonra rota
hatası 500 ve hiçbir oturum kapanmaz).

## Proxy güven sözleşmesi

Reverse proxy:

1. internetten yalnız HTTPS kabul eder;
2. request'i bütünüyle buffer'lar ve kendi header/body/timeout sınırlarını
   uygular;
3. istemciden gelen `Forwarded`, `X-Forwarded-For` ve benzeri proxy
   başlıklarını siler;
4. backend'e tam olarak bir
   `Forwarded: for=<kanonik-IP>;proto=https;host=panel.example` başlığı yazar;
5. özgün `Host`u yapılandırılmış hosta, unsafe yöntemde `Origin`i tarayıcıdan
   gelen tek değere bırakır;
6. worker'lara yalnız loopback üzerinden erişir.

Runtime birden çok `Forwarded` başlığını, virgüllü proxy zincirini, IP olmayan
`for` değerini, yanlış proto/hostu ve yalnız `X-Forwarded-For` taşıyan isteği
reddeder. Rate-limit anahtarı ancak bu doğrulamadan sonra oluşan kanonik IP'dir.
Loopback dışı peer, doğru görünen başlıklar taşısa bile 403 ile reddedilir.

## Kanonik origin

`--web-proxy`, `Host`, `Forwarded host` ve unsafe `Origin` aynı
`AgHedefi` parser'ından geçer. Ayrı bir CLI origin parser'ı yoktur. Geçerli
örnekler:

```text
https://panel.example
https://panel.example:8443
https://[2001:db8::1]:8443
```

DNS adı büyük/küçük harfe duyarsızdır; `https://PANEL.EXAMPLE:443/` kanonik
olarak `https://panel.example` olur. IPv4/IPv6 standart metinsel yazımına
çevrilir. Farklı port farklı origin'dir. HTTP,
kullanıcı bilgisi, yol/sorgu/parça, geçersiz DNS etiketi, ayraçsız IPv6 ve
0 ya da 65535'i aşan port fail-closed reddedilir. Proxy `Forwarded host`
değerini yapılandırılmış kanonik otoriteyle kurmalıdır.

## Sabit oran ve süreler

| Kapı | Pencere | Eşik | Aşım |
|---|---:|---:|---|
| Aynı istemci + yöntem + sorgusuz path | 60 sn | 100 | 429 |
| CSRF doğrulaması | 60 sn | 60 | 429 |
| Argon2id parola doğrulaması | 300 sn | 5 | Argon2id çalışmadan 429 |

Oturum 30, anonim form oturumu 10 dakika mutlak ömürlüdür. Erişim ömrü
kaydırmaz. K-330: ana `proje.dil` kimlikli oturum ömrünü
`oturum_ömrü_saniye N olsun` (300–2592000 sn) ile seçebilir;
`oturum_kayar doğru olsun` her kimlikli istekte geçerliliği `şimdi + N`e taşır
ve çerezin `Max-Age`'ini yeniler, ama oluşturmadan sayılan 30 günü aşamaz.
Anonim oturum ve çıkış davranışı değişmez. Oturumlar `.zee/web-durumu-v1.json`
içinde kaldığından worker yeniden başlatma ve dağıtım kullanıcıyı düşürmez;
bu dosyayı dağıtımda silmeyin ([ADR-158](../adr/158-proje-basina-oturum-omru-ve-kayar-yenileme.md)). Toplam oturum 4096, anonim oturum 1024, canlı rate anahtarı 32768
ile sınırlıdır. Kalıcı depo okunamaz/bozuksa veya kapasite güvenle
yönetilemiyorsa istek fail-closed 503 olur.

Reverse proxy buffering Slowloris etkisini internet sınırında keser; backend
ayrıca bağlantı kabulünden başlayan 10 saniyelik mutlak request okuma, 30
saniyelik Zee request çalışma deadline'ı ve yazım başlangıcından itibaren mutlak
`10 sn + yanıt baytı / 128 KiB/s` yanıt yazım bütçesi (10 sn ilerlemesiz yazım
da kesilir) taşır (K-372). Yanıtı okumayan ya da çok yavaş okuyan istemci bir
işçiyi en çok bu bütçe kadar tutar; tek işçili sitede art arda bağlantılar
yine sırayla bekletir, bu yüzden proxy yanıt tamponlaması (nginx varsayılanı)
ve proxy'nin kendi istemci zaman aşımları açık kalmalıdır. 16 MiB'a yaklaşan
yanıtları 1 Mbit/s altındaki istemcilere tamponsuz proxy üzerinden veren site
bütçe aşımında yarım yanıt görür. Ham red yanıtından (413, 431, 400, 408,
403, 503) sonra yazma yönü kapatılır ve okunmamış istek artığı en çok 2 sn /
16 MiB boşaltılır; istemci red yanıtını RST yerine görür, kapatmayan istemci
işçiyi en çok 2 sn ek tutar (K-374). Benchmark sonuçları process
başına tek worker gerçeğiyle yorumlanmalı; `-c 100` tek bir process'te 100
paralel uygulama yürütümü vaat etmez.

K-140'tan itibaren backend request-line, başlık ve gövdeyi ham byte parser'da
doğrular. Proxy backend'e yalnız CRLF satırlı, origin-form hedefli, tek
`Content-Length` taşıyan ve `Transfer-Encoding` taşımayan HTTP/1.0/1.1 isteği
göndermelidir. Chunked aktarım, obs-fold, pipelining, UTF-8 dışı/NUL gövde ve
duplicate CL desteklenmez. Her yanıt `Connection: close` ile bağlantıyı
sonlandırır.

K-218 / ADR-089: explicit `--web-oran-deposu bellek` seçimi yalnız oran
durumunu süreç başına sınırlı Arc/Mutex deposuna taşır. Varsayılan dosya
backend'i ve kalıcı oturum/revoke paylaşımı sürer; ayrı worker/restart için
ortak proxy kotası gerekir. Soak sürücüsü her dönemde 32768 anahtar
doldurup süre dolumuyla temizler; yeni tampon derleyici RSS'ine dahildir.
Sabit benchmark korpusu ve eski performans tarihçesi değiştirilmedi.
Katman sahibi web_guvenligi'dir; bin_soak bu sahibe tek ileri kenar ekler.

Bellek kipine geçiş için `.zee` dosyası silinmez: oturumlar korunur. Eski
dosya oran kayıtları bellek kotasına aktarılmaz; backend değişimi yeni
süreç kotası başlatır. Karışık backend kullanan worker'lar ortak kota
sağlamaz. Cookie'li istekler taze oturum/LRU kontrolü için kalıcı dosyaya
erişmeye devam eder; bu iş bütün web dosya I/O'sunu kaldırdığı iddiasını
taşımaz. Yeni bayrak ayrı worker başlatmalarının her birine verilmelidir.

K-219 / ADR-090: bellek backend’inde `--web-oran-siniri 250`,
`--web-oran-kapasitesi 32768`, `--web-oran-doluluk en-eski` seçilebilir.
Sınır IP+uç nokta başına 60 saniyedir; kapasite 1..32768, eşik 1..1000000.
Varsayılan doluluk `reddet`; en-eski penceresi atılmış uç nokta kotası tekrar
geldiğinde sıfırlanabilir. Login/CSRF canlı sayaçları asla tahliye edilmez;
yalnız korunmuş kayıtlarla dolulukta yeni anahtar hâlâ 503 alır. Ortak proxy
bütçesi ve ayrı worker/restart sınırı sürer. Ayarlar her worker’a verilir;
canlı yeniden yapılandırma, sınırsız kapasite ve PostgreSQL backend’i yoktur.

K-220: form insan doğrulamasında POST doğrulaması kayıt/e-posta öncesinde yapılır. Native HTTPS başlıklı HTTP Sonucu, explicit `http_gizli_değişkenleri` ve kanonik HTTP JSON helper kullanılabilir. Yanlış hostname, JSON tür taklidi ve başarısız doğrulama reddedilir; erişim/bozuk yanıt kapalı başarısızlıktır. [Ürün helper](../dogfood/zee-cekirdek/http-post/turnstile.dil), [karar](../adr/091-http-post-baslik-ve-gizli-ortam.md). TLS/origin/IP/redirect sınırları korunur; canlı kurulum bu değişiklikte yapılmaz.
