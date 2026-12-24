# 23 — Yetkinlik ve outbound ağ güvenliği

Normatif kaynak: RFC-0024, ADR-031. Gerçekleme kaydı: K-127.

## Yetkinlik kümesi (TANIMLI)

Kararlı proje yazımları şunlardır:

| Yazım | Açtığı sınır |
|---|---|
| `dosya-okuma` | Proje dosya sınırındaki dosyayı okuma/listeleme/SHA-256 hesaplama |
| `dosya-yazma` | Proje dosya sınırındaki dosyayı atomik yazma/ekleme/taşıma/silme |
| `ağ` | Bildirilmiş origin'e outbound HTTP(S) |
| `yerel-ağ` | Private/loopback hedef ve explicit düz HTTP |
| `ağ-sunucusu` | Native loopback web sunucusu/adaptörü |
| `ağ-dinleyici` | Devralınan adlı dinleyicilerden bağlantı kabulü ve satır okuma/yazma (K-381, spec/12 §9) |
| `donanım` | Sensör ve ışık adaptörü |
| `web-oturumu` | Oturum, rol, çerez ve CSRF adaptörü |
| `kriptografi` | Parola/kriptografi adaptörü; K-210 eki 3 ile gizli değer şifreleme (`gizli_anahtar_değişkeni` ortam değişkeni, `zee1:` XChaCha20-Poly1305) |
| `veritabanı` | Bildirilmiş exact loopback PostgreSQL adaptörü |
| `dns` | Bildirilmiş loopback doğrulayıcı çözücüye MX/TXT/TLSA/A/AAAA sorgusu (K-390, spec/31 §1) |
| `veri-okuma` | Bildirilen paylaşılan veri kökündeki (`veri:`) dosyayı okuma, aralıklı okuma, SHA-256, dosya yanıtı, e-posta eki ve bağlantıya aktarım (K-394, spec/07) |
| `veri-yazma` | Paylaşılan veri kökünde atomik yazma/ekleme/çözerek yazma/taşıma/silme (K-394, spec/07) |

`proje.dil` içindeki `yetkinlikler` ve `ağ_hedefleri` yoksa boş listedir.
Değerler tekil olmak ZORUNDADIR. `yerel-ağ` → `ağ`, `web-oturumu` →
`ağ-sunucusu` bağı ZORUNLUDUR. `ağ` ancak boş olmayan `ağ_hedefleri` ile ve
tersi birlikte bulunabilir. İhlal P015'tir.

ZORUNLU (K-394): `veri-okuma` ve `veri-yazma` yalnız `veri_kökü` bildirimiyle,
`veri_kökü` de bu ikisinden en az biriyle bulunur; ihlal P023'tür. `dosya-*`
veri kökünü, `veri-*` proje dosya sınırını açmaz; yol sınıfı (`veri:` öneki)
ve yetkinlik her çağrıda çalışma zamanında denetlenir. Statik T054 denetimi
dosya gereksinimini aynı yönlü `veri-*` yetkinliğiyle de karşılanmış sayar.
Bildirimsiz tek dosya profilleri ve `--güvenli` kipi `veri-*` içermez.

`veritabanı`, bildirimsiz tek dosya geliştirici profilinde örtük açılmaz.
Proje hedefi, bağlantı sırrı ve migration kökü spec/25'teki üçlü bildirime
bağlıdır; outbound `ağ` allowlist'i yerine geçmez.

`dns` de bildirimsiz profilde örtük açılmaz; `dns_çözücü` (yalnız loopback)
ve `dns_dnssec` bildirimiyle birlikte gelir (spec/31 §1.1). Çözücüye giden
53 kapısı trafiği `ağ_hedefleri` origin'i değildir ve `ağ` yetkinliği
istemez; `ağ` da DNS sorgu yüzeyini açmaz.

## Origin ve IP kuralları (TANIMLI)

Bildirim hedefi yalnız `http://host[:port]` veya `https://host[:port]`
origin'idir; yol, sorgu ve parça YASAKTIR. İstek URL'sinin yolu/sorgusu olabilir
ama şema+küçük-harfli ASCII DNS/IP+etkin port exact bildirime eşleşmek
ZORUNDADIR. Kullanıcı bilgisi, kontrol karakteri, ters bölü, sıfır port,
ayraçsız IPv6 ve başka şema YASAKTIR. K-210 ile `smtps://` (465, implicit TLS) ve
`smtp://` (587, STARTTLS zorunlu; düz metin yalnız loopback) şemaları aynı
exact origin kuralıyla kabul edilir; bildirimsiz geliştirici ağında yalnız
şifreli şemalar (https, smtps) kendiliğinden izinlidir. SMTP kimlik bilgisi
bildirimde değil `e_posta_bağlantı_değişkeni` ortam değişkenindedir.

Public hedef HTTPS olmak ZORUNDADIR. Düz HTTP bildirimi için `yerel-ağ`
ZORUNLUDUR. DNS çözümünden sonra bağlantıda kullanılabilecek bütün IP'ler
denetlenir: public unicast kabul edilir; loopback, RFC1918, CGNAT ve IPv6 ULA
yalnız `yerel-ağ` ile kabul edilir. Link-local/metadata ile IANA public olmayan
özel-kullanım veya IPv4-geçiş önekleri her profilde YASAKTIR. Yasak ve izinli
IP'yi birlikte döndüren DNS cevabı reddedilir.

Redirect izlenmez; ortam proxy'si kullanılmaz. Native istemci global ve DNS
çözümünde varsayılan 30 saniye son tarih, en fazla 64 KiB response header ve
8 MiB toplam zarf içinde body uygular. HTTPS sertifika/TLS doğrulaması rustls
backend'indedir. Bu sınırların ihlali runtime'da C018'e dönüşür.

K-139/ADR-036 ile aynı `AgHedefi` origin ayrıştırıcısı production web
proxy'nin `--web-proxy`, `Host`, `Forwarded host` ve unsafe `Origin`
sınırlarında da ZORUNLUDUR. Outbound ve inbound güven yüzeyleri ikinci bir
DNS/IPv6/port parser'ı taşıyamaz; web'e özgü HTTPS ve loopback değişmezleri
spec/12'de tanımlıdır.

## Compile ve runtime uygulaması (TANIMLI)

Ana program, bütün testler ve çağrılmayan işlemler dahil her gövdenin dış dünya
ihtiyacı yürütmeden önce çıkarılır. Eksik yetkinlik veya sabit outbound URL'nin
allowlist dışı origin'i kesin AST ifade aralığında T054'tür. Dinamik URL runtime
origin denetiminden geçmek ZORUNDADIR.

Proje çalıştırma ve denetleme manifest politikasını kullanır. `--güvenli`
yalnız proje-kökü dosya okuma/yazmayı açar. Bildirimsiz tek dosya geliştirici
profilidir; dosya ve yerel adaptörler açık, `ağ`, `yerel-ağ` ve `veritabanı`
kapalıdır. Her runtime IO çağrısı policy sarmalayıcısından; native
dosya/ağ/web adaptörü ayrıca aynı kapıdan geçer.

### Tek dosya kipinde dış ağ — K-387

ZORUNLU: Bildirimsiz tek dosya kipinde `ağ` yetkinliği varsayılan kapalıdır;
ağ kullanan program `dil çalıştır`, `dil denetle` ve `dil iz kaydet` ile
yürütmeden önce T054 alır ve öneri `--izin ağ` bayrağını gösterir.

TANIMLI: Yalnız dosya işleneninden önce yazılan `--izin ağ`, tek dosya
kipinde outbound'u K-387 öncesi sınırla açar: yalnız public `https`/`smtps`
hedefi; `yerel-ağ` ve `veritabanı` yine kapalıdır. İşlenenden sonraki aynı
yazım programın argümanıdır ve yetki açmak YASAKTIR. Bayrak yalnız `ağ`
değerini alır; tekrar, başka değer, başka komut, `--güvenli` ile birliktelik
ve proje kipinde kullanım çıkış 2 ile reddedilir (projede yetki yalnız
manifestten gelir).

TANIMLI: Gerçek ağa çıkmayan `dil dene` (toplayan IO) ve `dil iz oynat`
(kayıttan oynatma) tek dosya kipinde K-387 öncesi profili korur.

Proje dosya yolu göreli ve kök içinde olmalıdır. Göreli yol giriş kaynağının
klasöründen çözülür, sınır kökü `proje.dil` klasörüdür (spec/07 K-382).
`..`, mutlak yol ve canonical hedef/ebeveynin sembolik bağla kök dışına
çıkması reddedilir. Bu
sözleşme eşzamanlı düşman yerel süreçlere karşı OS sandbox'ı değildir.

## Paket yetkisi (TANIMLI)

Her paket kendi `proje.dil` ihtiyacını bildirir. Paket yetkinlik ve origin
kümeleri ana uygulama politikasının alt kümesi olmak ZORUNDADIR; aksi P015'tir.
Uygulama izni süreçteki ortak üst sınırdır. Paket başına ayrı filesystem,
tenant veya süreç izolasyonu bu sürümde AÇIKTIR ve vaat edilmez.

## K-220 — Native başlıklı HTTP istek profili

TANIMLI: `adres yöntem başlıklar gövde süre ile HTTP isteğini dene`, native HTTPS GET/POST için Metin sözlüğü Sonucu döndürür. Adres/yöntem/gövde Metin, başlıklar Metin sözlüğü (boş sözlük kabul), süre TamSayı milisaniye ve 1..30000 aralığındadır. GET gövdesi boş olmalı; başarı sözlüğü `durum` HTTP durum metni ve `gövde` UTF-8 metnidir. 3xx/4xx/5xx yanıtları başarı taşımasıdır; ağ/süre/boyut/istek hatası C018 kodlu başarısız Sonuç olur. Eski GET kalıbı değişmez; yeni çağrı eylem transaction’ında T048 ile reddedilir.

ZORUNLU: Yeni istek exact origin ve DNS sonrası IP denetimi, global bağlantı bütçesi, TLS doğrulaması, kapalı redirect ve kapalı ortam proxy’sini korur. En fazla 64 başlık/toplam 64 KiB, gövde en fazla 8 MiB - 64 KiB kabul edilir; GET gövdesi, tekrar başlık, printable ASCII dışı değer, geçersiz HTTP adı ve Host/Content-Length/Transfer-Encoding/Connection/Proxy-Connection/Proxy-Authorization/Upgrade/Expect kullanıcı başlığı reddedilir. Başlık değerleri sensitive işaretlidir; adaptör hata ayrıntısı, URL, başlık ve gövde hata mesajına girmez. İstek süresi üst deadline’ın kalanına sınırlandırılır; mevcut üst deadline C020 davranışı sürer.

TANIMLI: `ad gizli ortam değerini okumayı dene` yalnız ana projenin `http_gizli_değişkenleri` listesinde kayıtlı adları Metin Sonucu olarak okur. Liste ağ yetkinliği, en fazla 16 tekil ad, ad başına 64 A-Z/0-9/_ karakteri ve değer başına 64 KiB ister. Standalone dosya veya bağımlı proje kendiliğinden izin vermez. Yeni HTTP ve gizli ortam işlemleri IO iz kaydında yürütülmez, iz export’u kapanır; replay desteklenmeyen işlem olarak kapalı başarısızlık döndürür.

TANIMLI: `metin HTTP JSON sözlüğünü okumayı dene` native HTTP profilinde bir JSON nesnesini Metin sözlüğü Sonucu yapar; alan değerleri kanonik JSON metnidir (bool true `true`, metin true `"true"`). Girdi en fazla 1 MiB, en fazla 128 üst alan ve serde derinlik sınırıyla işlenir; üst düzey tekrar anahtar ve trailing veri reddedilir. İç nesnelerde serde tekrar anahtar davranışı korunur. Yeni native HTTP/ortam/JSON adaptörü WASM’da açılmaz; desteklenmeyen işlem başarısız Sonuç’tur.

TANIMLI (K-450, RFC-0049 E): `HTTP isteğini dene` taşıma hatasının `verisi` sabit bir `tür` taşır: `istek_reddi` (biçim, sınır, yetkinlik, hedef ya da DNS sonrası IP reddi), `kaynak_sınırı` (bağlantı bütçesi), `ad_çözümleme`, `bağlantı` (yarım kalan yanıt dahil), `tls` (sertifika, ad ya da el sıkışma), `zaman_aşımı`, `yanıt_boyutu`, `geçersiz_yanıt` (HTTP ya da UTF-8 biçimi). Kod C018 ve sabit ileti değişmez; URL, başlık, gövde ve alt katman iletisi hataya girmez. Yanıtta tek ve geçerli bir `Retry-After` başlığı varsa başarı sözlüğü `yeniden_dene_saniye` anahtarını Metin olarak taşır: en çok dokuz haneli saniye ya da aynı yanıtın `Date` başlığına göre çözülen IMF-fixdate (geçmiş tarih `0`). Başka her değer ve yinelenen başlık yok sayılır, anahtar eklenmez. Başka yanıt başlığı Zee'ye verilmez.

TANIMLI (K-546): `tür` `tls` olduğunda `verisi` ayrıca `neden` taşır: `bilinmeyen_yayıncı` (zincir güvenilen bir köke bağlanamadı), `ad_uyuşmuyor`, `süresi_dolmuş`, `henüz_geçerli_değil`, `iptal`, `geçersiz_sertifika` (öteki sertifika retleri) ya da `el_sıkışma` (sertifika dışı TLS hatası). Öteki `tür` değerlerinde `neden` yoktur. Sertifikanın adı, yayıncısı, içeriği ve alt katman iletisi hataya girmez. Klasik `adresinden gelen yanıt` kalıbının C018 metni korunur ve TLS reddinde sonuna `[tls: <neden>]` eklenir. Doğrulama hiçbir nedenle gevşetilmez; sunucunun göndermediği ara sertifika ağdan getirilmez.

ZORUNLU (K-450, RFC-0049 D): Ana proje `http_test_güven_kökü "<origin> <PEM yolu>"` bildirebilir. Origin `localhost` ya da loopback IP taşıyan, `ağ_hedefleri` içinde de yazılı tek HTTPS hedefidir; yol proje köküne görelidir (aksi P015). `dil çalıştır` dosyayı kaynak yürütülmeden okur: en çok 64 KiB, 1–8 PEM sertifikası, özel anahtar yok, canonical yol proje içinde; aksi çıkış 2. Bu kök yalnız o origin'e giden `HTTP isteğini dene` çağrısında ve varsayılan köklerin YERİNE kullanılır; çözülen her adres loopback olmak ZORUNDADIR. Ad, süre ve zincir doğrulaması kapatılamaz. Sistem güven deposu, öteki hedefler, eski GET kalıbı, SMTP, PostgreSQL ve bağımlı paketler etkilenmez.

ZORUNLU (K-552): Ana proje `e_posta_test_güven_kökü "<SMTP hedefi> <PEM yolu>"` bildirebilir. Hedef `smtp://` ya da `smtps://` şemalı, `localhost` ya da loopback IP taşıyan ve `ağ_hedefleri` içinde de yazılı tek hedeftir; yol proje köküne görelidir (aksi P015). `dil çalıştır` dosyayı `http_test_güven_kökü` ile aynı sınırlarla kaynak yürütülmeden okur: en çok 64 KiB, 1–8 PEM sertifikası, özel anahtar yok, canonical yol proje içinde; aksi çıkış 2. Bu kök yalnız şeması, adı ve kapısı bildirimle aynı olan e-posta bağlantısında, çözülen adres de loopback ise ve işletim sistemi köklerinin YERİNE kullanılır. Başka her hedefte yok sayılır; loopback dışındaki hedefin doğrulaması hiçbir bildirimle değişmez. Ad, süre ve zincir doğrulaması kapatılamaz. HTTP istekleri, PostgreSQL, bağlı bağlantılar ve bağımlı paketler etkilenmez. E-posta hatası sertifika nedenini taşımaz; ret `tür` `tls`, `aşama` `tls` ve sınıf `güvenlik` olarak görünür.

K-552 kanıtı `compiler/tests/fixtures/smtp-test-koku/` kümesidir: bildirilen kökle doğru adlı ve geçerli yaprak STARTTLS'i kurar ve ileti gönderilir; yanlış adlı ve süresi dolmuş yaprak, bildirilmemiş ya da ilgisiz kök ve başka şema, ad ya da kapıya bildirilmiş kök reddedilir (`smtp_teslim_sonucu_testi`, `sinama_koku_` önekli testler). Loopback dışına çözülen adreste kökün yok sayıldığı birim düzeyinde sınanır. Kümenin geçerli yaprakları 31 Aralık 2027'de biter; üç PKCS12 dosyası fixture kaydında tam yoluyla tek tek yer alır (GB-240).

HTTP kabulündeki sentetik TLS kimliği yalnız localhost testlerinde kullanılır. Kaynak ve scanner kopyası immutable fixture blob’u ile aynı SHA-256 değerindeyken tek pkcs12-file directory fingerprint’i verilir; bu üretim TLS güven deposu veya sır kabul politikası değildir (ADR-091/GB-054).

K-546 ret nedenlerinin kanıtı `compiler/tests/fixtures/http-tls-zincir/` kümesidir (kök, ara yayıncı, yaprak): tam zincir 200; gönderilmeyen ara sertifika ve güvenilmeyen kök `bilinmeyen_yayıncı`; yanlış ad `ad_uyuşmuyor`; süresi dolmuş sertifika `süresi_dolmuş`; geçerliliği başlamamış sertifika `henüz_geçerli_değil`. Her vaka gerçek `dil çalıştır` süreci ve loopback HTTPS sunucusuyla koşar (`http_test_koku_testi`, `zincir_` önekli testler); hata sınıfı `güvenlik`tir. İstemci iptal listesi ya da OCSP sorgulamadığı için `iptal` uçtan uca üretilemez, eşlemesi birim düzeyindedir. Kümenin geçerli sertifikaları 1 Aralık 2046'da biter. Beş PKCS12 dosyası fixture kaydında tam yoluyla tek tek yer alır; dizin ya da joker istisnası yoktur (GB-239).

## Ekli SMTP e-posta (TANIMLI — K-232)

`alici konu duz html yanit ekler baglanti ile ekli ileti göndermeyi dene`
ZORUNLU imzası beş Metin, Metin listesi ve son Metin; dönüş TamSayı Sonucu'dur.
Boş HTML/yanıt adresi opsiyonu, boş liste ekleri kaldırır. Boş bağlantı yalnız
ana projenin mevcut `e_posta_bağlantı_değişkeni` ayarını seçer. Başarı 1,
başarısızlık sır içermeyen C029'dur; otomatik tekrar YASAKTIR. DATA yanıtı
kaybolan hata gönderilmedi kanıtı değildir. Eylemde kullanım T048 ile YASAKTIR.

`ağ` ve mevcut exact SMTP origin/IP sınırı ZORUNLUDUR; ekler ayrıca
`dosya-okuma` ister, `dosya-yazma` istemez. Host readonly açmadan önce yol ve
normal dosyayı ZORUNLU denetler; Unix writer-yok FIFO üzerinde bloklayan açma
YASAKTIR. Açılışta leaf symlink/reparse-point ve değişmiş handle kimliği
reddedilir. Actual read metadata uzunluğuna eş ve okuma sonrası len/mtime
sabit olmak ZORUNDADIR. Düşman yerel süreçlere/NFS'e karşı tam sandbox ve
atomik/coherent filesystem snapshot garantisi AÇIKTIR (GB-016 sınırı).

`zee-smtp-mime-1` profili HTML için multipart/alternative, ekler için dış
multipart/mixed, 76 sütun Base64/CRLF, RFC2047 Unicode başlık ve RFC2231
filename* kullanır. `e_posta_ek_türleri` bildirimi olmayan projede PDF/PNG/JPEG/WebP
dışında ek tipi YASAKTIR (bildirimli küme aşağıda, K-378). Bu etiket
whitelist'idir; içerik/antivirüs doğrulaması AÇIKTIR. Envelope ASCII tek adres,
254 bayt ve local-part 64 bayt sınırında olmak ZORUNDADIR. Header injection,
boş/çok bileşenli ek basename'i ve 998 baytı aşan fiziksel SMTP satırı YASAKTIR.

Kaynak politikasının tek sahibi `KaynakSinirlari.eposta()` olmak ZORUNDADIR:
8 ek, tek ek 8 MiB, toplam ek 16 MiB, ayrı düz/HTML gövde 512 KiB, wire 24 MiB;
konu/ad/tarih/kimlik sırasıyla 512/255/78/48 bayttır. Gerçek read upper bound
sınır+1 ile ZORUNLU denetlenir; başarılı truncate YASAKTIR. SMTP global
bağlantı iznini bütün sonuç yollarında ZORUNLU bırakır.

Native MIME hazırlığı/SMTP süresi 20 saniye ve varsa dış son tarihin kalanıyla
ZORUNLU sınırlanır; TLS handshake/read/write aynı kalan bütçeyi kullanır.
SMTPS/STARTTLS sertifika+hostname doğrulaması ZORUNLUDUR; TLS downgrade/plain
fallback YASAKTIR, STARTTLS'siz plaintext yalnız loopback'te TANIMLIDIR.
Sistem DNS çözümüne ve bloklayan düzenli filesystem read'ine zorla iptal
ile sert wall-time garantisi AÇIKTIR; sonrasında dolan bütçeyle SMTP başlamaz.

TANIMLI (K-548): `e_posta_bağlantı_değişkeni` değerindeki `smtp://` adresi `starttls=required` sorgu alanını taşıyabilir. Alan verildiğinde loopback istisnası kalkar: sunucu STARTTLS duyurmazsa, komutu reddederse, yanıt vermeden kapanırsa ya da sertifika doğrulanamazsa bağlantı kapanır, kimlik bilgisi, zarf adresleri ve ileti gönderilmez, şifresiz yeniden deneme yapılmaz; hata `aşama` `tls` taşır. Alanın başka değeri ve `smtps://` ile kullanımı geçersiz ayardır. Alan verilmezse davranış değişmez.

MIME çağrısının IO iz kaydında yürütülmesi, export'u ve replay başarısı
YASAKTIR; serialized sır/ek olayı eklenmez. WASM/playground unsupported
başarısız Sonuç TANIMLIDIR. Canlı SMTP/M365/Gmail, özel ürün rota entegrasyonu
ve staging kabulü ile P09 queue/outbox/retry/cron AÇIKTIR. Eski düz metin
encoder/transport/deadline/failure davranışı K-232 kapsamında değişmez.

### Proje ek türü kaydı — K-378

Normatif kaynak: [RFC-0041](../rfcs/0041-ikili-yanit-ve-ek-akisi.md) katman C,
[ADR-163](../adr/163-ikili-yanit-multipart-ve-ek-turu-kaydi.md). Profil etiketi
`zee-smtp-mime-1` ve tel biçimi değişmez.

- `proje.dil` `e_posta_ek_türleri "pdf", "docx", "csv" listesi olsun` ek türü
  kümesini **tam** belirler (varsayılan dört tür örtük eklenmez). Yalnız ortak
  `icerik_turu` kaydının SMTP adayları yazılabilir: `pdf`, `png`, `jpeg`,
  `webp`, `txt`, `csv`, `ics`, `docx`, `xlsx`, `pptx`, `zip`. Boş liste,
  kayıtta olmayan (makro taşıyan `docm`/`xlsm`/`pptm`, eski `doc`/`xls`/`ppt`,
  yürütülebilir, betik, HTML, SVG dahil) ya da yinelenen ad P019'dur; `ağ`
  yetkinliği olmadan P015. Bu kurallar ZORUNLUDUR.
- Tür dosya adının uzantısından seçilir ve projenin kümesinde olmak
  ZORUNDADIR. Ek olarak OOXML/zip eklerinin ilk baytları `PK\x03\x04`, metin
  eklerinin (`txt`, `csv`, `ics`) içeriği NUL'suz UTF-8 olmak ZORUNDADIR;
  `text/*` türleri `charset=utf-8` ile kodlanır. Varsayılan dört türün içerik
  denetimi değişmez. Bu denetim uzantı sahteciliğini daraltır; içerik,
  makro, arşiv ve antivirüs güvenliği AÇIKTIR (ürün/operatör sorumluluğu).
- Ek türü, imza, UTF-8, boyut, ad ve erişim reddi SMTP ayarı çözülmeden ve
  ağa çıkılmadan verilir ve C029 içinde sabit
  `MIME e-posta gönderilemedi: ek reddedildi (<neden>)` metniyle görünmek
  ZORUNDADIR; neden sır, yol ya da sunucu bilgisi taşımaz. SMTP/URL/kimlik
  bilgisi hataları K-236 maskesiyle aynen gizli kalır.

## SMTP hata sonucu (TANIMLI — K-236)

Eski ortam ve explicit bağlantı e-posta kalıpları başarısızlıkta C029 Hata
Sonucu döndürmek ZORUNDADIR. Native SMTP veya host adaptöründen gelen ham
sunucu yanıtı, URL, credential ve policy ayrıntısı bu sonuçta YASAKTIR.
AUTH PLAIN payload'ının ham ya da geri çözülebilir Base64 biçimi kullanıcı
hata metnine taşınamaz; native sender da aynı sabit maskeyi ve yalnız K-545
kapalı sonuç sınıfını döndürür.

K-236 yalnız dışarı dönen hata ayrıntısını kaldırır; mevcut plain encoder,
SMTP tel baytları, AUTH/TLS/deadline ve failure kontrol akışı değişmez.
Otomatik tekrar YASAKTIR; DATA yanıtı kaybolan başarısız Sonuç teslim
edilmedi kanıtı değildir. Genel sır taint sistemi ve SMTP yanıt okuma
bütçesi bu düzeltmenin kapsamı değildir; yanıt bütçesi K-237'ye aittir.

## SMTP teslim sonucu (TANIMLI — K-545)

ZORUNLU (K-545, RFC-0056): Düz metin, bağlantılı ve ekli ileti kalıplarının C029 hatası `verisi` içinde `tür` ve `aşama` taşır. `tür` şu kapalı kümedendir: `geçici_ret`, `kalıcı_ret`, `teslim_belirsiz`, `bağlantı`, `tls`, `protokol`, `geçersiz`, `ek_reddi`, `sınır`. `aşama` şu kapalı kümedendir: `hazırlık`, `bağlantı`, `tls`, `kimlik`, `gönderen`, `alıcı`, `veri`, `kabul`. Hata metni K-232 ve K-236 ile aynıdır.

ZORUNLU (K-545): Sunucu 4xx yanıt verdiyse `tür` `geçici_ret`, 5xx verdiyse `kalıcı_ret` olur ve `kod` o yanıtın 400–599 arasındaki üç basamaklı kodudur ve `verisi` Metin sözlüğü olduğundan Metin olarak taşınır. Öteki `tür` değerlerinde `kod` yoktur. İleti sonu yazılmaya başlandıktan sonra kesin 4xx ya da 5xx gelmeyen her başarısızlık (yanıtsız kopma, süre aşımı, beklenmeyen kod) `teslim_belirsiz`dir.

YASAK (K-545): Sunucunun yanıt metni, hedef adres, alıcı, konu, gövde, kullanıcı adı ve parola `verisi` alanlarına ya da hata metnine girmez. Çalışma zamanı hiçbir `tür` için kendiliğinden yeniden göndermez.

AÇIK (K-545): Ağa çıkmadan verilen ayar, yetkinlik ve bütçe retleri tek `geçersiz` türündedir. Kararlı ileti kimliği yoktur; her gönderim yeni `Message-ID` üretir (RFC-0056 Dilim B). `geçici_ret` tek teslim garantisi değildir.

## SMTP yanıt bayt bütçesi — K-237

ZORUNLU: Düz metin ve MIME SMTP yolunun ortak yanıt okuyucusu, bütün çok
satırlı yanıtı en fazla 16 KiB kabul eder; LF/EOF bekleyerek sınırsız String
büyütmek YASAKTIR. Her satır okuması kalan toplam sınır + tek taşma baytıyla
sınırlanır; en fazla 16385 yanıt baytı tüketildikten sonra taşma reddedilir.
Tam 16 KiB terminal LF veya EOF yanıtının baytları ve cevap kodu korunur;
sonraki yanıta ait BufReader tamponu tüketilmez.
ZORUNLU: Ortak SMTP yanıt String tamponunun kapasitesi 16385 baytı aşmaz.
Geçerli UTF-8 karakteri taşma baytında kesilse de 16 KiB sınır hatası UTF-8
hatasından önce döner; sınır içindeki bozuk UTF-8 okuma hatasıdır. Tek baytlık
LF/EOF vermeyen akış, timeout'a güvenmeden aynı tüketim sınırında reddedilir;
boş EOF bağlantı-kapandı hata yolunu korur.

Bu tüketim sınırı `BufReader`ın sabit ön okumasından ayrıdır. Varsayılan 8 KiB
kapasitede alttaki okuyucudan en fazla 24 KiB alınabilir; kalan ön okuma
byte'ları yanıt String'ine girmez. TLS iç buffer/socket kernel buffer veya
toplam RSS için 16 KiB garantisi verilmez. K-252 düz metin yolunu da MIME
ile paylaşılan mutlak son tarihe bağlar. Dış hata K-236 güvenli maskelemesini
korur (ADR-099/100/110).

## SMTP mutlak süre bütçesi — K-252

ZORUNLU: Native düz metin SMTP gönderimi tek mutlak süre bütçesini bağlantı, SMTP ve TLS okuma/yazmaları boyunca korur; yavaş kısmi yanıt veya yazma süreyi yenileyemez. Sıfır ve taşan süre ağdan önce reddedilir; son tarih dolunca yeni ağ işlemi başlamaz. Sistem DNS çözümlemesi iptal edilemez; sert toplam çağrı wall-time garantisi verilmez. C029 maskelemesi ve otomatik tekrar yasağı korunur.

ZORUNLU: Düz metin `ileti göndermeyi dene` ve `… üzerinden ileti göndermeyi dene` ekli iletiyle aynı bütçeyi kullanır: 20 saniyelik tavan ile varsa dış `içinde` ya da web isteği son tarihinin kalanının küçüğü; ortam/sır hazırlığı bu bütçeden düşülür ve çağrıdan sonra son tarih yeniden denetlenir. Süre içinde dolan dış son tarih sonucu değere çeviremez; iptal `yetişmezse` koluna, web'de 504'e gider. Son tarihsiz çağrıda 20 saniyelik tavan aynen kalır; C029 maskesi, teslim belirsizliği ve otomatik tekrar yasağı değişmez (K-371).

## Gizli değer biçimi — K-410

ZORUNLU (K-410): `zee1:` gizli değerinin gövdesi nonce ‖ şifreli veri ‖
etiket baytlarının RFC 4648 §4 dolgulu base64'üdür ve RFC-0043'ün tek katı
çözücüsüyle okunur: dolgu zorunludur; boşluk, satır sonu, alfabe dışı
karakter, ortada ya da fazla dolgu ve kanonik olmayan dolgu bitleri
`gizli değer base64 biçimi bozuk` ile reddedilir. Aynı baytlara çözülen
ikinci yazım kabul edilmez; ret iletisi değeri taşımaz.

## systemd credential gizli değer kaynağı — K-339

TANIMLI: Native CLI ana projenin gizli değer bağlarını (`gizli_anahtar_değişkeni`, `e_posta_bağlantı_değişkeni`, PostgreSQL bağlantı değişkeni ve onun `_TLS_CA_PEM` eki, `http_gizli_değişkenleri`) `CREDENTIALS_DIRECTORY` ayarlıysa aynı adlı systemd credential dosyasından da okur; ad credential kimliğidir. Değişken ayarlı değilse davranış ortamdan okumayla birebir aynıdır. Yetki, izin listesi ve ağ hedefi denetimi kaynaktan bağımsız olarak önce uygulanır.

ZORUNLU: `CREDENTIALS_DIRECTORY` mutlak yol olur; `.`/`..` bileşeni taşıyamaz ve her bileşeni sembolik bağ izlenmeden dizin olarak açılır. Son dizinin sahibi etkin kullanıcı ya da root olur, grup ve diğer kullanıcılar yazamaz. Ayarlı değişkenin dizini yoksa ya da bu koşullardan biri bozuksa gizli değer okuması açık hatayla reddedilir; ortama sessiz dönüş YASAKTIR.

YASAK: Ad `[A-Za-z0-9_]` ile başlayıp `[A-Za-z0-9_.-]` ile süren en fazla 255 baytlık tek bileşen değilse dizinde aranmaz; yol ayıracı, `..`, gizli dosya adı ve ASCII dışı ad dosya yolu kuramaz.

ZORUNLU: Credential dosyası nofollow ve nonblocking açılır; açılan descriptor gerçek düzenli dosya, tek hard-link, sahibi etkin kullanıcı ya da root olmalı, grupça yazılabilir veya herkesçe okunabilir olmamalıdır. Sembolik bağ, FIFO, dizin ve hard-link reddedilir.

ZORUNLU: Dosya 1 bayt ile çağrı sınırı arasında olur (gizli anahtar 4 KiB, SMTP/PostgreSQL/HTTP 64 KiB, PostgreSQL CA PEM 256 KiB); sınır ayırmadan önce ve okumada sınır+1 ile uygulanır. İçerik BOM'suz geçerli UTF-8'dir, NUL taşımaz; PEM dışındaki tek satır değerlerde CR/LF YASAKTIR. Kırpma yapılmaz.

YASAK: Aynı ad hem ortamda (boş değer dahil) hem credential dizininde varsa öncelik seçilmez; okuma reddedilir.

ZORUNLU: Ret iletisi yalnız değişken adı ve sabit neden taşır; değer, dosya yolu ve dizin adı tanıya, stderr'e veya HTTP/SMTP sonucuna girmez. HTTP ve SMTP sonuç maskeleri aynen korunur; IO iz kaydı gizli değer okumasını kaynaktan bağımsız olarak reddetmeyi sürdürür.

TANIMLI: Unix dışı platformda `CREDENTIALS_DIRECTORY` ayarlıysa gizli değer okuması "bu platformda desteklenmez" ile reddedilir; ayarlı değilse ortam davranışı sürer.

AÇIK: Gerçek systemd servis kurulumu ile canlı kabul, çalışan süreçte rotasyon, ACL incelemesi, aynı UID/root saldırganına karşı yalıtım ve okunan değerin süreç belleğinden garantili silinmesi bu kaynağın sözü değildir.

## Giden TCP ve istemci STARTTLS — K-397 (RFC-0044 B4a, ADR-173)

El sıkışması bitene kadar TLS kayıtlarını yalnız el sıkışma sürücüsü okur.
Zincir on sertifikayı aşarsa istemci eşin kapanışını beklemeden bağlantıyı
kapatır ve `tür=tls` döndürür (GB-220).

TANIMLI: `ağ_hedefleri` iki ek biçim taşır. `tcp://<konak>:<kapı>` tam giden TCP hedefidir; kapı yazılmak ZORUNDADIR, varsayılan kapı yoktur. `tcp://*:25` yalnız 25 kapısında yazılabilen jokerdir ve her public IP'nin 25 kapısını açar. `https://mta-sts.*` RFC 8461 ilke sunucusu jokeridir. Joker başka kapıda, başka şemada ya da başka konak kalıbıyla yazılırsa bildirim reddedilir; istek adresinde `*` YASAKTIR.

ZORUNLU: `"<ana>:<kapı>" adresine bağlanmayı dene` `ağ` yetkinliği ister ve hedefi tam `tcp://` hedefiyle ya da 25 kapısındaki jokerle eşleştirir. Ad bir kez çözülür, en çok 16 adres değerlendirilir; adreslerden biri bile izinsizse hedef `hedef_yasak` ile reddedilir. Soket yalnız denetlenen adrese açılır; ad ikinci kez çözülmez.

YASAK: Joker eşleşmesinde public olmayan IP (loopback, RFC1918, CGNAT, link-local, multicast, ayrılmış, dokümantasyon, 6to4, Teredo, NAT64, ULA) `yerel-ağ` açık olsa bile kabul edilmez. IPv4-mapped IPv6 (`::ffff:0:0/96`) giden TCP hedefi olarak her profilde YASAKTIR. Tam hedefte spec/23 IP kuralı geçerlidir.

TANIMLI: Başarılı bağlanma `Sonuç<Sözlük>{uzak_adres, uzak_kapı, yerel_kapı}` verir ve bağlantı o görevin bağlantısı olur; spec/12 §9 bağlantı kalıpları onun üzerinde çalışır ve derlemede `ağ-dinleyici` ya da `ağ` ile karşılanır. Ret C030 Sonuç'udur; `tür` ∈ `geçersiz`, `hedef_yasak`, `çözülemedi`, `bağlanamadı`, `zaman_aşımı`, `zaten_bağlı`, `sınır`.

ZORUNLU: Bağlanma `min(Zee son tarihi, 30 sn)` ile sınırlıdır. Görev başına aynı anda bir giden bağlantı olur, ikincisi `zaten_bağlı` verir; dinleyici görevinde giden bağlantı açmak `geçersiz`dir. Süreç başına en çok 16 açık giden bağlantı olur (`sınır`). Eşzamanlı görev ve program koşusu biterken kendi açtığı giden bağlantıyı kapatır.

TANIMLI: `bağlantıda TLS istemcisi başlatmayı dene "<ad>" ile` yalnız giden bağlantıda istemci STARTTLS başlatır ve `Sonuç<Sözlük>{doğrulandı, doğrulama_hatası, sürüm, takım, sunucu_adı, sertifika_sha256, spki_sha256, zincir_sha256, zincir_spki_sha256, dane_ta_sha256, dane_ta_spki_sha256}` verir. Sunucu adı ASCII DNS adıdır; IP, sonda nokta ya da tek etiket `geçersiz`dir.

ZORUNLU: PKIX doğrulamasının sonucu `doğrulandı` (`evet`/`hayır`) ve `doğrulama_hatası` (`ad_uyuşmuyor`, `süresi_dolmuş`, `henüz_geçerli_değil`, `bilinmeyen_yayıncı`, `iptal`, `geçersiz_sertifika`) alanlarında açıkça raporlanır; PKIX hatası el sıkışmayı durdurmaz ama el sıkışma imzası her durumda raporlanan SPKI'nin anahtarıyla doğrulanır. Kökler `webpki-roots`'tur; zincir en çok 10 sertifikadır.

ZORUNLU: `dane_ta_sha256` ve `dane_ta_spki_sha256` yalnız el sıkışma imzası ve istenen MX adı doğrulandığında, sunulan yapraktan kendisine geçerli bir sunucu sertifikası yolu kurulan her ayrı CA için sırasıyla sertifika ve SPKI SHA-256 özetlerini verir. Her aday tek güven çapası olarak ayrı sınanır. Yaprak, yaprağın anahtarını kullanan aday ve ilgisiz sertifikalar dışarıda kalır. İki liste sunulan sırada, küçük onaltılık ve tek boşlukla ayrılmıştır. Yol yoksa veya eski bir TLS izi oynatılıyorsa iki alan da boştur. Sunulan zincir özetleri tek başına yol kanıtı sağlamaz. PKIX sonucu ve DNSSEC ile doğrulanmış TLSA eşlemesi ayrı denetimlerdir.

YASAK: STARTTLS yanıtından sonra ara bellekte şifresiz veri varsa yükseltme yapılmaz; bağlantı kapanır ve `tür=tls` döner (CVE-2011-1575 sınıfı).

ZORUNLU: `https://mta-sts.*` jokeri yalnız 443 kapısında, `mta-sts.` önekli DNS adında, birebir `/.well-known/mta-sts.txt` yolunda ve sorgusuz istekte eşleşir; çözülen IP `yerel-ağ` açık olsa bile public olmalıdır. Yönlendirme izlenmez (mevcut HTTP istemcisi kuralı).

AÇIK: Host adı verilirse çözümleme işletim sisteminin engelleyen çözücüsüyledir (MX → IP yolu spec/31 §1 çözücüsüyle ürün kodundadır; IP değişmezi ikinci ad çözümü yapmaz); TLSA eşlemesi (ürün kodu), eşleme türü 0/2 özetleri ve gerçek internette teslim kanıtı bu bölümün sözü değildir.
