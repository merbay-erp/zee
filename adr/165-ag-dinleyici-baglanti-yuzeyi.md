# ADR-165 — Adlı dinleyici bağlantı yüzeyi ve bağlantı scheduler'ı

- **Durum:** kabul
- **Tarih:** 23 Kasım 2026
- **İlgili kayıt:** K-381, K-376 (A1), K-355 (`urun-h`), RFC-0039 Aşama A2,
  ADR-059 (core freeze), ADR-064 (dil yüzeyi), ADR-162 (adlı devir),
  ADR-011 (intrinsic sınırı), spec/12 §9, spec/23, spec/09, spec/14,
  K-372 (yazım bütçesi), K-375 (son tarih), K-339 (credential), ADR-038
  (bağımlılık politikası), GB-157, GB-158; A2c eki K-384, GB-159,
  RFC-0041/spec/26 (`.parca` modeli)

## Bağlam

Etkin dogfood ürünü `urun-h` (e-posta sunucusu) protokol motorunu Zee'de
yazmak istiyor. K-376 (A1) on adlı soketi systemd'den adla devralıp
doğruluyor ve tutuyordu; Zee kodu bağlantı kabul edemiyordu. Ürünün saf SMTP
durum makinesi stdio deneme aracıyla sınırlıydı (`"" diye sor` her okumada
istem basar, F010) ve dinleyici kalıbı S036 veriyordu (F009). 23 Kasım 2026
merkez kararı ("Sırayla aç") RFC-0039 A2'yi ZeeMail'in ikinci adımı yaptı.

Yorumlayıcı zaten future tabanlıdır: `eşzamanlı olarak` görevleri tek iş
parçacıklı, deterministik bir scheduler'da, `bekle` noktasında askıya
alınarak ilerler (spec/14). Engellemeyen ağ beklemesi aynı mekanizmanın
dar bir genişlemesiyle kurulabiliyordu.

## Karar

1. **Yüzey mevcut aileler içinde.** `"<ad>" dinleyicisinde bağlantı
   geldiğinde` rota kalıbının bağlantı karşılığıdır (üst düzey olay kaydı,
   taze ortam, örtük `bağlantı` sözlüğü). Okuma ve yazma `dene` Sonuç
   ailesindedir (`bağlantıdan satır okumayı dene`, `bağlantıya X satırını
   yazmayı dene`); ergonomi için `bağlantıya X satırını yaz` cümlesi ve
   `bağlantıyı kapat` eklendi. Yeni anahtar kelime, değer türü ya da koşul
   grameri yoktur; beş yeni kalıp kelimesi K-167 ve syntax freeze kaydına
   girdi. Bağlantı değer olarak taşınmaz: kalıplar o anki görevin
   bağlantısına uygulanır, böylece işlemlere bölünmüş protokol kodu çalışır.
2. **Hata sınıflandırılmış C030 Sonuç'tur.** `tür` Hata verisi `kapandı`,
   `zaman_aşımı`, `satır_uzun`, `satır_sonu`, `kodlama`, `kapanıyor`,
   `yazılamadı` değerlerinden biridir; protokolün doğru yanıtı (500/421)
   Zee'nin kararıdır. Son tarih Ç001'dir ve `yetişmezse` kolu çalışır
   (K-375 modeli).
3. **Satır kuralı çalışma zamanı değişmezidir.** Tek satır sonu CRLF; çıplak
   CR/LF ve karışık diziler normalleştirilmeden reddedilir (SMTP smuggling),
   uzun satır kırpılmaz, geçersiz UTF-8 Zee'ye sızmaz. Kural tek bir saf
   modülde (`dil::ag_satiri`) durur; gerçek reaktör ve hermetik adaptör
   aynı okuyucuyu kullanır.
4. **Zaman mutlaktır.** Okuma ve tıkanan yazma çağrının başından
   `bağlantı_boşta_süresi` içinde tamamlanmalıdır; damla damla gelen bayt
   süreyi uzatmaz (slowloris; K-372 ilkesi). Görevin tamamı
   `bağlantı_ömrü` son tarihine bağlıdır.
5. **Bağlantı scheduler'ı.** Her bağlantı bir görevdir; host okuma/yazma
   ilerleyemeyince `Bekle` döner, görev askıya alınır, scheduler hostun
   `poll(2)` tabanlı olay beklemesine bekleyen görevleri ve en yakın
   uyanma anını verir. Görev başına son tarih yığını ve çalışma bütçesi
   ayrı tutulur; her başarılı satır bütçeyi yeniler. Görev hatası yalnız
   kendi bağlantısını kapatır (**yalıtılmış bağlantı kapsamı**, spec/14 §3'ten
   bilinçli ayrılış). İç içe `eşzamanlı` görevler bağlantı scheduler
   noktası değildir; ağ beklemesini engelleyerek ve son tarihe bağlı yapar.
6. **Reaktör `libc` `poll(2)`.** Yeni bağımlılık yok (mio reddedildi:
   `bağlantı_sınırı` ≤ 4096 için poll yeterli, tedarik yüzeyi büyümez).
   Sınırlar reaktörde zorlanır: süreç geneli ve uzak IP başına bağlantı
   sayısı (aşımda bildirilen ret satırı tek engellemeyen yazımla, Zee görevi
   kurulmadan), satır uzunluğu, bağlantı başına 64 KiB giden tampon (geri
   basınç). Ret günlüğü oran sınırlıdır.
7. **Yetkinlik `ağ-dinleyici`.** Statik denetim (T054) ve çalışma zamanı
   politikası; çocuk modu kapalı. `ağ-sunucusu` anlamı değişmez. Bağlantı
   işlemleri geri alınamaz etkidir: eylem içinde T048.
8. **Hizmet yaşam döngüsü.** Scheduler başlayınca `READY=1`; SIGTERM'de
   yeni kabul durur, `STOPPING=1`, okumalar `kapanıyor` döner, en çok 10
   saniyelik boşaltmadan sonra kalan görevler iptal edilir ve süreç 0 ile
   çıkar.
9. **Kanıt altyapısı.** Bağlantı olay beklemesi ve her işlem IO izine girer
   ve yeniden oynatılır. Hermetik adaptör betiklenmiş istemcileri parça
   parça teslim eder; eşzamanlı oturum sırası deterministik sınanır.
10. **Birleşmeyen kipler.** Aynı programda web sunucusu ve bağlantı bloğu
    (C030), çok işçi grubu (K-376 sınırı), `--güvenli` ve Unix dışı platform.
    Bildirimsiz projede ve bağlantı bloğu olmayan programda hiçbir davranış
    değişmez; mevcut web sunucusu yolu dokunulmadan kalır.

## Ek karar — A2b sunucu TLS'i (24 Kasım 2026)

11. **Kimlik adla, K-339 modeliyle.** `tls_sertifika_değişkeni` ve
    `tls_anahtar_değişkeni` (P021) credential/ortam adlarıdır; zincir ve
    anahtar açılışta `CREDENTIALS_DIRECTORY` (nofollow, izin/sahip
    denetimi) ya da ortamdan okunur, kaynak yürütülmeden doğrulanır; hata
    çıkış 2 ve anahtar içeriği iletiye girmez. Proje köküne göreli PEM yolu
    reddedildi (sır proje ağacında durur, yedeklere/depoya sızar).
12. **`rustls` + `ring` sabit politika.** Ağaçtaki `ureq` yığını doğrudan
    bağımlılık yapıldı (Cargo.lock'ta yeni paket yok); TLS 1.3/1.2, yalnız
    ECDHE + AEAD takımları, yeniden müzakere/sıkıştırma/istemci
    sertifikası yok. `native-tls` sunucu tarafında kullanılmaz (platforma
    göre değişen politika).
13. **Implicit TLS görev öncesi.** El sıkışma reaktörde biter; başarısız ya
    da süresi dolan el sıkışma Zee görevi kurmaz (kimliksiz DoS'ta
    yorumlayıcı maliyeti yok). `bağlantı` Sözlüğü `tls` taşır.
14. **STARTTLS tek kalıp, enjeksiyona karşı kapanış.** `bağlantıda TLS
    başlatmayı dene` → `Sonuç<Metin>` (sürüm + takım). Tamponda tüketilmemiş
    düz metin varsa yükseltme yapılmaz, tampon atılır ve bağlantı kapanır
    (CVE-2011-0411); RFC 3207'nin "sunucu düz metni atmalı" kuralının
    sıkı biçimi. Zee'ye bağlantıyı açık bırakma seçeneği verilmedi:
    istemci zaten protokolü ihlal etmiştir. Giden düz tampon önce
    boşaltılır, satır okuyucu sıfırlanır.

Reddedilen (A2b): ayrı `bağlantının TLS durumu` sorgu kalıbı (Sonuç ve
sözlük yeterli; yüzey küçük tutuldu), SIGHUP ile sertifika yeniden
yükleme (süreç yeniden başlatması `Accept=no` ile kesintisiz), istemci
sertifikası doğrulaması (SMTP alıcısında gereksiz; IMAP/submission için
ayrı karar), ALPN.

Kanıt (A2b): `compiler/tests/ag_baglantisi_tls_testi.rs` — implicit TLS
1.3 dinleyicisi ve görevin el sıkışmadan sonra kurulması; STARTTLS TLS 1.3
ve TLS 1.2 (ECDHE + GCM/CHACHA20) ile, ikinci yükseltme `454 tls`;
STARTTLS ile aynı pakette gönderilen `RCPT` sonrası `220` ardından EOF
(enjeksiyon TLS'e taşınmaz, süreç hizmete devam eder); TLS 1.1 ve CBC
(0x002f, 0xc013) ClientHello'ları TLS uyarısıyla reddedilir ve karşılama
gönderilmez; bozuk anahtar/zincir ve eksik kimlik çıkış 2 (iletide anahtar
yok), credential dizini 0600 okunur, 0644 reddedilir. Hermetik:
`ag_baglantisi_testi` STARTTLS enjeksiyonu ve kimliksiz süreç;
`proje_testi` P021. Gerçek systemd 255 (Docker; `scripts/systemd-adli-soket-
olcumu.py` bağlantı koşusu, dört adlı soket): Python/OpenSSL istemcisiyle
implicit TLS 1.3 (`220`/`221`), STARTTLS sonrası TLS 1.3 `NOOP`, aynı
pakette `STARTTLS` + `NOOP` → `220` ardından EOF; `~@privileged
@resources` + `MemoryDenyWriteExecute` altında `rustls`/`ring` çalışır.
Bu konteyner systemd'si credential dizini bağlayamadığı için ölçüm kimliği
ortamdan verdi (betik `LoadCredential=` desteğini sınayıp seçer; CI
ubuntu-24.04'te credential yolu kullanılır).

## Ek karar — A2c blok okuma ve bayt-kesin akış (24 Kasım 2026, K-384)

ZeeMail SMTP (19/19) ve IMAP (imaplib 36/36) gerçek TCP'de çalıştıktan
sonra kalan engeller: `DATA` gövdesi ve IMAP literal'i satır akışına
sığmıyor (satır sınırı, ikili içerik, bellek), `+ ` devam yanıtı ve `{n}`
literal'i satır sonusuz yazma ve bayt-kesin okuma istiyor (ZM-F031),
`IDLE` boşta süresi dolmadan posta kutusunu yoklayamıyor (ZM-F032).

15. **Blok dosyaya, Zee'ye yalnız künye.** `bağlantıdan nokta bloğunu
    dosyaya almayı dene` ve `bağlantıdan <n> baytı dosyaya almayı dene`
    içeriği belleğe almadan `0600` `.parca` dosyasına akıtır, SHA-256'yı
    aynı akışta hesaplar, `fsync` sonrası `Sonuç<Sözlük>` (`yol`, `sha256`,
    `bayt`) verir. Model RFC-0041/spec/26 web yüklemesiyle aynıdır; dizin
    ayrıdır (`.zee/baglanti-bloklari`) çünkü uzun bağlantı oturumunda
    taşınmamış dosya web süpürmesinin 15 dakikalık eşiğini aşabilir.
    Bağlantı süpürmesinin eşiği `bağlantı_ömrü` + 15 dk; tamamlanan dosya
    bağlantıya aittir, sonraki blokta ya da bağlantı bitince silinir.
16. **Smuggling'e karşı tek sonlandırıcı.** Nokta bloğu yalnız birebir
    `CRLF . CRLF` biter; çıplak CR/LF satır başı sayılmaz, blok
    `satır_sonu` ile atılır ve akış gerçek sonlandırıcıya kadar tüketilir.
    Sınır aşımı da tüketilerek reddedilir; iki retten sonra oturum eşzamanlı
    sürer. Saf çözücü `dil::ag_satiri::BlokOkuyucu` gerçek reaktörle
    hermetik adaptörün ortak kuralıdır.
17. **Mutlak süre ve okuma yönünün kapanması.** Blok, literal ve aktarım
    çağrı başından `boşta + bayt / 64 KiB/sn` bütçesine bağlıdır (K-372).
    Yarıda kalan blok/literal okuma yönünü kapatır: eşzamanı bozuk akışın
    kalanı komut olarak okunamaz; yazma sürer (`421`).
18. **Bayt-kesin akış kaçış genişletmeden.** `bağlantıya X parçasını yaz`
    (ve `… yazmayı dene`) satır kuralına uyan Metni satır sonu eklemeden
    yazar; `bağlantıdan <n> bayt okumayı dene` en çok satır sınırı kadar
    UTF-8 baytı Metin verir; `bağlantıya <yol> dosyasını aktarmayı dene`
    dosyayı geri basınçla akıtır (`dosya-okuma` da gerekir). Zee metnine
    `\r` kaçışı eklenmedi: CRLF'yi yalnız çalışma zamanı üretir.
19. **Kısa süreli okuma; zaman aşımı oturumu bitirmez.** `bağlantıdan
    satır okumayı <n> saniye içinde dene` boşta süresini aşamaz; zaman
    aşımı (bütün okumalarda) bağlantıyı kapatmaz, yarım satırı korur.
20. **Bağlam ipuçları, davranış aynı.** Örtük `bağlantı` Sözlüğü
    sözcüksel kapsamda kalır; işlemde A001 parametre önerir. Yerleşik
    `yaz`/`gönder` ile biten işlem adının cümle çağrısında A001/S037
    çakışmayı adıyla anar. Kodlar, ret ve ifade çağrısı değişmedi.
21. **Sınır proje bildirimi.** `bağlantı_blok_sınırı` (P020, 1 KiB–1 GiB,
    varsayılan 32 MiB) blok ve aktarım tavanıdır.

Reddedilen (A2c): blok içeriğini Metin vermek (ikili ileti, bellek), satır
akışından blok kurmak, `\r` kaçışı ya da ham bayt değeri türü (grammar ve
değer modeli; core freeze), bloğun içinde LF normalleştirmesi, okuma zaman
aşımını Ç001 iptali yapmak (IDLE oturumu kaybolur), `bağlantı`yı işleme
örtük geçirmek (gizli dinamik kapsam), yerleşik fiille biten işlem adını
tanımda reddetmek (ifade çağrısı geçerli; uyumluluk kırılır), bağlantılar
arası uyandırma (Katman C/E, ayrı adım).

Kanıt (A2c): `compiler/tests/ag_blok_testi.rs` (hermetik: 3 MiB nokta
bloğu 64 KiB teslimle, nokta doldurma, sınır aşımında tüketme, üç
smuggling dizisi, kesilen bağlantı, susan istemci ve okuma yönünün
kapanması, literal tam/eksik/fazla bayt, sınır ve `geçersiz`, parça ve
NUL `kodlama`, kısa süreli okuma ve sanal saat, dosya aktarımı/sınır/yok,
IO izi kaydı ve yeniden oynatma, T034, tanı ipuçları);
`compiler/tests/ag_baglantisi_surec_testi.rs` (gerçek TCP: 900 KiB DATA
7 KiB parçalarla, `0600` dosya ve SHA-256, pipelining, smuggling,
1.1 MB sınır aşımı, taşınmamış dosyanın sonraki blokta ve bağlantı
sonunda silinmesi; damla damla DATA'nın mutlak süreyle kesilip okuma
yönünün kapanması ve yarım dosyanın silinmesi, blok ortasında kopan
istemci; `+ ` iki bayt, 70000 baytlık ikili literal, 6 bayt parola,
literal'in bağlantıya geri aktarımı; IDLE benzeri 1 sn yoklama ve yarım
satırın korunması); `ag_satiri` birim testleri; `proje_testi` P020;
gerçek systemd ölçümüne kısa DATA + IDLE yoklama adımı.

## Ek karar — Protokol birimi sınırında bütçe yenileme (24 Kasım 2026, K-388)

Ürün ölçümü (`urun-h` ZM-F035): uzun IMAP IDLE oturumu ve kötü satırlara
`500` yazan SMTP döngüsü, canlı değer birkaç KiB iken C024 ile kapanıyordu.
A2a "her başarılı satır okuması bütçeyi yeniler" diyordu; süreli okumanın
`zaman_aşımı` dönüşü (A2c IDLE yoklaması) ve `satır_uzun`/`satır_sonu`/
`kodlama` retleri yenilemiyordu, iade-yok zarfı (ADR-033) oturum boyunca
doluyordu.

Karar: protokol birimi sınırı, girdi tüketen ya da süresini dolduran her
okuma dönüşüdür — satır, süreli satır, bayt okuması, nokta bloğu ve bayt
bloğu çağrısının başarısı ya da `zaman_aşımı`, `satır_uzun`, `satır_sonu`,
`kodlama` dönüşü; nokta bloğunda sonlandırıcıya kadar tüketilen
`boyut_aşımı`. Her sınırda adım/çıktı/heap bütçesi taze kurulur. Anında
dönen `kapandı`, `kapanıyor`, `geçersiz`, `tls`, okumadan dönen
`boyut_aşımı`, yazma, aktarım, TLS başlatma ve `bekle` sınır değildir.

DoS değerlendirmesi (GB-162): yenileme hızı ya istemcinin gönderdiği bayta
(satır sınırıyla; K-381'den beri başarılı satırda aynı) ya da duvar
saatine (süreli okuma en az 1 sn, normal okuma `bağlantı_boşta_süresi`)
bağlıdır; istemci bunu anında dönen sonuçla hızlandıramaz. Kapalı
bağlantıyı yok sayan döngü yenilenmez ve C023/C024 ile biter. Görev
toplamı `bağlantı_ömrü`, eşzamanlılık bağlantı sınırlarıyla sınırlıdır;
tek birimde 64 MiB/10 M adım/16 MiB çıktı aynen geçerlidir. Açık: birimler
arası yaşayan değerler yeni bütçeye yeniden sayılmaz (K-381'den beri);
birim içi atılan değer iadesi yoktur, büyük gövdeyi tek birimde Zee metni
olarak işlemek C024'tür (RFC-0043 aralıklı okuma). K-393 (ADR-171) ile birim
içinde düşen değer artık iade edilir; tek birimde **canlı** 64 MiB aşımı
C024 olarak kalır.

Kanıt: `compiler/tests/baglanti_butce_yenileme_testi.rs` (IDLE zaman aşımı,
girdi tüketen ret ve çok komut olumlu; tek birim zarf aşımı, `kapandı`
döngüsü ve okumadan `boyut_aşımı` olumsuz), regression
`regression/runtime/baglanti-idle-butce-yenileme.dil` (`baglanti` kipi).
Web istek bütçesi değişmedi (`web_testi` 503 vakaları).

## Ek karar — Blok birimi adım bütçesi blok boyuyla ölçeklenir (2 Aralık 2026, K-430)

Ürün ölçümü (`urun-h` ZM-F057, üretim posta sunucusu): SMTP `DATA` nokta
bloğu dosyaya alındıktan sonra ürün iletiyi saf Zee ile bayt bayt çözüyor
(quoted-printable/base64 + UTF-8). ~40–50 KB kodlanmış Türkçe HTML gövdede
blok birimi 10 M adım tabanını aşıyor, `C023 satır 1` ile bağlantı
kapanıyor, gönderen her yeniden denemede aynı yerde düşüyordu. Ölçüt
kodlanmış ASCII dışı bayttır: 53 KB QP ve 45 KB base64 koptu, 33 KB 8bit ve
55 KB ASCII geçti; ürünün metin sınırı 256 KB. Çözüm işi girdi boyuna
doğrusaldır, sabit taban büyük ama meşru iletiyi her zaman keser.

Karar: başarılı nokta bloğu ya da bayt bloğu dönüşünde birimin adım bütçesi
`calistirma_adimi + blok_bayti_adimi × b` olur (`b` dosyaya alınan bayt;
`KaynakSinirlari` profilinde `blok_bayti_adimi = 1024`). Çıktı ve heap
bütçesi tabanda kalır. Başarısız blok dönüşü, satır/bayt okuması ve web
isteği değişmez.

N seçimi: üretimdeki kopma noktaları ürün yolunun kodlanmış bayt başına en
az ~190 (QP) ve ~220 (base64) adım harcadığını gösterir. Depo içi üç geçişli
başvuru çözücüsü (QP → bayt listesi, UTF-8 → HTML kaçışlı metin, ASCII
katlamalı arama metni) yakma eşiği ikili aramasıyla kodlanmış bayt başına
18,1 adım ölçüldü. 1024, ürünün gözlenen alt sınırının ~4,6 katıdır; 256 KB
metin (QP ile ~410 KB kodlanmış) gövde ~430 M adıma kadar taşınır.

DoS: pay yalnız Zee'nin gerçekten aldığı (dosyaya yazılmış) bloktan gelir;
blok `bağlantı_blok_sınırı` (en çok 1 GiB) ile ve süresi `boşta + bayt/64
KiB/sn` ile sınırlıdır, saldırgan bütçeyi göndermediği baytla büyütemez.
Bütçe girdi baytına doğrusaldır (istemci baytı başına en çok 1024 cümle),
taşma doymayla sınırlanır, görev toplamı `bağlantı_ömrü` son tarihine
bağlıdır (her blok yürütmesinde denetlenir). Küçük blok sonrası sonlanmayan
döngü taban + küçük payla C023'tür.

Reddedilen: (1) tabanı yükseltmek (sonsuz döngü güvenlik ağı bütün
birimlerde zayıflar, 256 KB yine yetmeyebilir); (2) `proje.dil` ile adım
yükseltme bildirimi — mevcut mekanizma yok, yeni alan dil yüzeyidir
(K-167/ADR-064) ve core freeze altında kanıtsız açılmaz; (3) yerleşik QP/
base64 → Metin çözücüsü (ürünün 2. seçeneği) yeni kalıp/intrinsic yüzeyi
ister, ayrı RFC konusudur ve bu dilimde açılmadı.

Kanıt: `compiler/tests/ag_baglantisi_surec_testi.rs` gerçek süreç vakaları
(~880 KB QP Türkçe HTML gövde düzeltme öncesi `C023 satır 1` ile kırmızı,
sonrası `250 <harf sayısı>`; küçük blok sonrası sonsuz döngü C023),
`kaynak_sinirlari::testler` formül/doyma vakası, regression
`regression/runtime/blok-birimi-adim-butcesi.dil` (`baglanti` kipi).
Güvenlik sınırı GB-194.

## Reddedilen seçenekler

- **Bağlantı başına süreç (inetd modeli):** yalıtım güçlü ama üst düzey kod
  her bağlantıda yeniden koşar, başlangıç maliyeti ve bellek binlerce
  oturumda kabul edilemez.
- **Bağlantı başına OS iş parçacığı + ayrı yorumlayıcı:** süreç içi dosya
  kilitleri (fcntl) iş parçacıkları arasında yalıtım vermez; `zee-esz-1`
  determinizmi kaybolur (RFC-0039 alternatifleri).
- **Yalnız `dene` biçimli yazma:** her yanıt satırı için Sonuç denetimi
  protokol kodunu şişiriyordu; cümle biçimi hata durumunda yalnız o
  bağlantıyı kapatır.
- **Satır sonunu normalleştirme (LF'yi kabul):** SMTP smuggling'i açar.

## Kanıt

- `compiler/tests/ag_baglantisi_testi.rs` (hermetik): satır akışı ve QUIT,
  çıplak LF/CR, `<CR>.<CR>`, uzun satır ve kodlama sınıfları, iki oturumun
  parça parça iç içe ilerlemesi, bağlantı/uzak adres sınırı ve kibar ret,
  susan istemci zaman aşımı, `içinde`/`yetişmezse` okuma noktasında, görev
  hatasının yalıtımı, yazma enjeksiyonu Sonuç'u, kayıt hataları, çocuk modu,
  `bekle` ile kardeşin ilerlemesi ve IO izi kaydı/yeniden oynatması.
- `compiler/tests/ag_baglantisi_surec_testi.rs` (gerçek süreç + TCP,
  systemd soket devri taklidi): uçtan uca SMTP benzeri oturum ve pipelining,
  eşzamanlı oturumların birbirini beklememesi ve dördüncü bağlantının
  `421` ile kapanması, damla damla bayt gönderen istemcinin mutlak süreyle
  kesilmesi, SIGTERM boşaltması (`421 kapanıyor`, READY/STOPPING), 3000
  satırlık yanıtta geri basınç ve kayıpsız teslim, hiç okumayan istemcinin
  yazma süresinde kesilmesi, yetkinliksiz T054 ve devirsiz çıkış 2.
- `dil::ag_satiri` birim testleri, `proje_testi` P020, io izi kodlama
  birim testi, gerçek systemd ölçümü `scripts/systemd-adli-soket-olcumu.py`
  (bağlantı bloğu ve 465/993 dışı kapılar dahil).

## Sonuçlar

- `urun-h` SMTP alıcısının bağlantı tarafı Zee'de yazılabilir; F009 ve
  F010 sürtünmeleri kapanır.
- Bağlantı içindeki PostgreSQL/dosya/HTTP çağrıları senkron dilimdir;
  uzun DB çağrısı kardeş bağlantıları bekletir (Katman C açık).

## Açık

- Sertifika yenilemede süreç içi yükleme; bağlantılar arası uyandırma
  (IDLE'ı yeni iletiyle uyandırma); kısmi literal ve dosya aralığı aktarımı;
  blok dosyasına yazımın senkron dilimi (Katman C).
- Çok işçi grubuna adla aktarım; binlerce boşta oturumun RSS ölçümü (H4).
- `dil dene` içinden betiklenmiş bağlantı cümlesi.

## Ek karar — Yazılan bayt adım bütçesine pay verir (12 Aralık 2026, K-471)

Ürün ölçümü (`urun-h` ZM-AUD-16, bir milyon iletilik kutu): ileti başına tek
yanıt satırlı komutlar geçti; ileti başına sekiz satıra yakın başlık yanıtı
175.539. iletide iki kez aynı yerde `C023` ile kesildi. Fiilî sınır komut
başına yaklaşık 1,5 milyon yanıt satırıydı. Ürün işi 500.000 satırda bir 1
saniyelik süreli okumayla bölerek aştı; bu, bütçeyi yenilemek için istemciyi
bekleten bir dolanmadır. K-388 "yazma sınır değildir" kararı tek komutun
yanıt boyunu 10 M adıma bağlıyordu.

Karar: başarılı satır ya da parça yazması, yazılan bayt başına 8 adımı kalan
adım bütçesine geri verir (`KaynakSinirlari::yazma_sonrasi_adim`). Bütçe bu
yolla tabanı (10 M) aşamaz; tabanın üstündeki blok bütçesi küçülmez. Yazma
birim sınırı olmaya devam etmez: heap ve çıktı bütçesi yenilenmez. Başarısız
yazma, sıfır baytlık yazma ve dosya/base64 aktarımı pay almaz (aktarılan
bayt Zee adımı harcamaz).

GB-218 kapsamında pay, kuyruğa kabul edilen bayttan gelir.
Giden tampon sınırlıdır. Dolunca yazma bekler ve ayrı süre yoksa
`bağlantı_boşta_süresi` içinde yer açılmazsa `yazılamadı` döner. Okumayan istemci payı büyütemez;
okuyan istemci yalnız kendi bağlantısını sürdürür, toplam süre
`bağlantı_ömrü`, eşzamanlılık bağlantı sınırlarıyla çevrilidir. Değişen
davranış: durmadan yazan hatalı döngü artık `C023` ile değil karşı ucun
kopması, `yazılamadı` ya da `bağlantı_ömrü` ile biter. Yazdığı bayta göre
fazla hesap yapan döngü (satır başına 8 × bayt adımdan çoğu) yine `C023` ile
biter. Pay profil sabitidir; program, paket ya da `proje.dil` değiştiremez.

Elenen: satır sonlarını kendisi koyan çok satırlı yazma ilkeli (yeni kalıp;
sorunu yalnız tek biçim için çözer). Elenen: yazmayı birim sınırı yapmak
(heap zarfını da yeniler; sonsuz yazan döngü bellek tüketebilir).

Kanıt: `compiler/tests/baglanti_butce_yenileme_testi.rs` (600.000 satırlık
yanıt pay olmadan `C023`, payla tamam; `yazmayı dene` biçimi; az yazıp çok
hesaplayan döngü ve boş parça döngüsü `C023`), `kaynak_sinirlari::testler`.

13–14 Aralık 2026'da gerçek süreç ve TCP kanıtı eklendi.
`ag_baglantisi_surec_testi::buyuk_yanit_gercek_sokette_geri_basincla_kesilmeden_yazilir`
istemcinin okumayı üç saniye geciktirdiği durumda 600.000 yanıt satırının
her birini sıra numarası, UID ve CRLF dahil karşılaştırır. Ardından tek
`A1 OK bitti` satırı ve hemen EOF bekler. Sunucu başarıyla çıkmalı ve
`C023` üretmemelidir. Aynı okuyucunun bozuk ve eksik satırlarla bitişten
sonraki ek veriyi reddettiği bellekte de sınanır. GB-218'in depo içi kanıtı
tamamlandı. Çekirdek tamponunun dolma anı ölçülmedi. Ürün H ortamındaki
doğrulama ayrıca bekleniyor.


## K-473 eki — Sınırlı ham G/Ç (14 Aralık 2026, GB-221)

[Ürün H](../dogfood/urun-h/KOKEN.md) tek bir CR, LF veya geçersiz UTF-8
parçasını geçici dosyadan göndermek zorundaydı. [RFC-0053](../rfcs/0053-sinirli-bayt-gc.md)
mevcut görevde açık `Baytlar` okuma ve yazmayı seçer. Eski satır ve parça
doğrulamaları aynen sürer. Ham akışta çerçeve sınırı ürünün sorumluluğudur.

Tek okumada `bağlantı_satır_sınırı` aşılmaz. Yarım kalan akış yeni komuta
dönüşemez. C030 `eksik` kalıcıdır. Tam ve sıfırdan büyük okuma birimi yeniler.
Yazıcı, tamponda yer açılana dek tüm parçayı bekletir. Kısa yazmada yalnız
kabul edilen öneki kaldırır. K-471 payı tek başarılı kuyruk kabulüne aittir.
Yazma hatasında gövdenin bir kısmı gitmiş olabilir. Ürün aynı yanıta hata
satırı eklemeden kapatır. Çıkış kuyruğu 64 KiB, bağlantı görevi ve TLS yolu
ortaktır. İz, dosyadaki [ADR-167](167-dosya-kodlanmis-icerik-ve-bellek-ozeti.md)
gibi yalnız boyut ve özeti taşır. Okuma başarısını yeniden oynatmaz.

## K-471 eki — TCP yazma ilerleme süresi (14 Aralık 2026, GB-224)

[Ürün H](../dogfood/urun-h/KOKEN.md) IMAP komutunu 1800 saniye bekliyor.
Yanıtını okumayan bir istemciye de bu kadar süre ayırmak bağlantı
yuvalarını gereksiz yere meşgul ediyor. Tek bir yanıtın tamamına kısa
bir son tarih vermekse düzenli okuyan istemcileri büyük kutularda keser.

`proje.dil` içinde isteğe bağlı `bağlantı_yazma_süresi` iki durumu
ayırır. İlk kez çıkış beklediğinde kanal bir son an tutar. TCP'ye en az
bir bayt yazmak bu süreyi baştan başlatır. TLS'de `write_tls` sonucuna
bakılır. Kullanıcı alanındaki tampona ekleme, salt yazılabilirlik
bildirimi veya gelen bir komut bu süreyi uzatmaz. Soket kabulü karşı
uygulamanın baytları tükettiğini kanıtlamaz. Bekleyen çıktı bittiğinde
sayaç durur.

Satır, parça, ham bayt ve dosya aktarımı aynı kuralı uygular. Ardından
okuma beklenirken de `poll` ve iç içe görevin engelleyici beklemesi
bu son anı gözetir. Yazma süresi dolduğunda yalnız ilgili eş kapatılır.
Okuma, el sıkışması, aktarım, Zee son tarihi ve bağlantı ömrünün mutlak
sınırları sürer. Kapanışta boşaltma en çok beş saniyedir. K-471 adım
payı ve 64 KiB kuyruk büyümez. Yeni alan yoksa önceki yazma beklemesi
geçerlidir. Süre yalnız TCP akışına uygulanır.

[Spec/12 §9](../spec/12-web-guvenlik-profili.md) bu davranışı tanımlar.
`ag_baglantisi_surec_testi` içinde okumayan eşin yuvası tekrar kullanılır
ve düzenli okuyan eşin yanıtı bayt bayt doğrulanır. `ag_baglantisi_tls_testi`
TLS yazma süresinin C030 ile sonuçlandığını denetler. Reaktör birim
testleri ham çıktı varken engelleyici okuma ve mutlak süreleri sınar.

## Ek — K-510: blok okumasında dilim sonu veri beklemesi değildir (18 Aralık 2026)

**Bulgu (ürün H).** TLS bağlantıda nokta bloğu okunurken, toplam boyu
256 KiB'in bir katını birkaç bayt ile birkaç KiB arasında aşan blokta
sunucu yanıt vermiyordu. Blok okuması bir turda en çok 256 KiB işler ve
sırayı öbür bağlantılara bırakır. Dilim dolduğunda görev okunabilirlik
beklemesine alınıyordu. Artan baytlar o anda TLS katmanında çözülmüş
duruyorsa soket boştur ve `poll` dönmez. Görev blok süresi dolana ya da
karşı taraf kapatana kadar bekliyordu. Düz TCP'de artan bayt çekirdekte
kaldığı için `poll` hemen döner; yalnız TLS etkilenir.

Karşı taraf kapattığında görev uyanıp bloğu tamamlıyordu. İstemci yanıt
alamadan vazgeçmişken ileti kabul edilmiş oluyor, yeniden deneme aynı
iletiyi ikinci kez teslim edebiliyordu.

**Karar.** Dilim sonu ile veri eksikliği ayrı durumlardır. Dilim dolduğu
için duran blok okuması soket olayı beklemez; öbür bağlantılar için
`poll` süresiz yapılır ve görev bir sonraki turda sürdürülür. Soket
gerçekten boşsa o turda okuma `WouldBlock` döner ve görev eskisi gibi
okunabilirliği bekler. Tek bağlantılı engelleyici bekleme de aynı kuralı
uygular. Dilim boyu, blok süresi, sınırlar ve hata türleri değişmez.
Satır ve bayt-kesin okuma dilim bütçesi kullanmadığından kapsam dışıdır.

**Reddedilen.** Yalnız TLS katmanındaki çözülmüş bayt sayısına bakmak:
katmana alınmış ama henüz çözülmemiş tam kayıtları kapsamaz. Dilimi
kaldırmak: büyük blok öbür bağlantıları aç bırakır.

**Kanıt.** `regression/runtime/tls-blok-dilim-siniri.dil` gerçek süreç ve
gerçek TLS soketinde dört gövde boyunu (262.143, 262.145, 264.500 ve
524.286 bayt) 4096 baytlık kayıtlarla gönderir. Düzeltme öncesi dördünde
de yanıt gelmez, sonrası dördü de kabul yanıtını alır. Sınama macOS
arm64 üzerinde yapıldı; Linux sonucu CI koşusuna bağlıdır.

## Ek — K-513: satır ve bayt okuması okuma diliminde sıra verir (20 Aralık 2026)

**Bulgu (iç inceleme, GB-233).** Bağlantı görevleri tek iş parçacığında
işbirliğiyle zamanlanır; görev yalnız okuma ya da yazma beklerken sırayı
bırakır. Satır ve bayt-kesin okuma, istenen veri tamponda hazırsa
beklemeden döner ve her tam satır komut başına adım bütçesini yeniler.
Satırları sunucunun işleyebildiğinden hızlı gönderen tek bağlantı bu
yüzden hiç sıra vermiyordu. Aynı süreçteki öbür bağlantılar ilerlemiyor,
yeni bağlantı kabul edilmiyordu. Kimlik doğrulaması gerekmez. Boşta
süresi ve adım bütçesi bu durumu sınırlamaz.

**Karar.** Bir bağlantı soket beklemeden art arda en çok 64 satır ya da
bayt-kesin okuma tamamlar. Dilim dolunca sonraki okuma çağrısı görevi
bir tur bekletir. Tamponda hazır veri olabileceği için bu bekleme soket
olayına bağlanmaz; K-510'un sıra verme işareti kullanılır. Gerçek veri
beklemesi sayacı sıfırlar. Okuma süresi, satır sınırı, hata türleri,
komut başına bütçe ve dil yüzeyi değişmez. K-510 ekindeki "satır ve
bayt-kesin okuma kapsam dışıdır" cümlesi bu ekle geçersizdir.

**Reddedilen.** Komut başına bütçe yenilemesini kaldırmak: uzun ama
meşru oturumları keser. Saniyede satır sayısına oran sınırı koymak: yeni
ayar ve yeni hata türü ister; adil sıra aynı sonucu yüzey eklemeden
verir.

**Kanıt.** `regression/security/satir-seli-sirasi.dil` gerçek süreçte
iki bağlantıyı süreç başlamadan önce açar ve bütün satırlarını yazar.
İlki 5.000 ara satır, ikincisi iki satır taşır. Düzeltme öncesi sıra
`UZUN`, `KISA`; sonrası `KISA`, `UZUN`. Yerel ölçümde (macOS arm64,
geri döngü, tek bağlantıdan kesintisiz komut seli) düzeltme öncesi beş
yeni bağlantının ikisi dört saniyede karşılama alamadı; sonrası beşi de
iki milisaniyede aldı. Linux sonucu CI koşusuna bağlıdır. Gerçek ağ ve
üretim yükü ölçülmedi.

## Ek — K-565 · Dosya aktarımının son parçası (29 Aralık 2026)

Giden tamponun ilk baytı daha önce yazılmışsa dört tam boşaltmada dosyadan
262.143 bayt eklenir. Turda bir bayt kalır. Önceki döngü sıradaki parçaya
başlamadan önce bütçeyi denetliyor, parçanın uzunluğuna uygulamıyordu.

Her adımda ham dosyadan okunacak veya satırlı Base64 penceresinden
kopyalanacak bayt sayısı o turda kalan bütçeyle de sınırlanır. Kodlayıcı
önceden hazırladığı baytları aynı konumdan sürdürür. Önceden tamponda
bulunan baytlar bu çağrının bütçesine girmez. spec/12 A2c ve A2d ile
ADR-172'deki sınırlar aynıdır.

`ham_aktarim_dilimi_son_bayti_sonraki_tura_birakir` ve
`base64_aktarim_dilimi_cikti_baytlarini_sayar` bir ve 30.000 bayt kalan
turlarda gerçek dosyadan doldurmayı, sıfır bütçeyi ve iki turun birleşik
çıktısını sınar. İkinci test ilk satır sonunun ortasından başlar.
