# Adlı dinleyici devri ve systemd hizmet bildirimi

K-376 / [ADR-162](../adr/162-adli-dinleyici-devri-ve-hizmet-bildirimi.md) /
[RFC-0039](../rfcs/0039-ag-sunucusu-yetkinligi.md) Aşama A1; bağlantı yüzeyi
K-381 / [ADR-165](../adr/165-ag-dinleyici-baglanti-yuzeyi.md) Aşama A2a.
Normatif maddeler [spec/12 §8–§9](../spec/12-web-guvenlik-profili.md).

Bir proje, dış yöneticinin (systemd) kendisi adına açtığı dinleyicileri
`proje.dil` içinde **adla** bildirir. `dil çalıştır` kaynağı derleyip
yürütmeden önce systemd soket etkinleştirmesini (`LISTEN_PID`, `LISTEN_FDS`,
`LISTEN_FDNAMES`) bu bildirime göre doğrular. Süreç kendisi bind etmez, kapı
<1024 için yetkinlik istemez. `NOTIFY_SOCKET` varsa web sunucusu açılışı
bitirince `READY=1`, SIGTERM'de `STOPPING=1` gönderir.

## Bildirim

```text
dinleyiciler "smtp_v4 0.0.0.0:25", "smtp_v6 [::]:25", "gonderim_v4 0.0.0.0:587", "gonderim_v6 [::]:587" listesi olsun
```

- TCP için `<ad> <adres>:<kapı>`, UDP için `<ad> udp <adres>:<kapı>` yazılır. Ad `^[a-z][a-z0-9_]{0,31}$` ve systemd
  `FileDescriptorName=` değeriyle aynıdır (`:` ayraç olduğu için yasak).
- Çift yığın iki ayrı adla bildirilir (`_v4`, `_v6` soneki önerilir). Adlar tekildir. Her taşıma türü içinde adres ve kapı çifti tekil olmalıdır. En çok 64 dinleyici. IPv6 kapsam kimliği ve IPv4
  eşlemeli IPv6 adresi kabul edilmez. Hata `P018`.
- Bildirim yoksa ya da `boş liste` ise hiçbir şey değişmez; `LISTEN_*`
  ortamı bugünkü gibi yok sayılır.

## Devir sözleşmesi

- `LISTEN_PID` sürecin kendi PID'i, `LISTEN_FDS` bildirilen dinleyici
  sayısına eşit, `LISTEN_FDNAMES` her fd için tam bir ad taşır.
- Eşleme **yalnız adla** yapılır. systemd fd'leri `Sockets=` sırasıyla
  vermez (systemd 257'de iki ayrı ölçümde bildirim dışı sıra gözlendi); sıra
  hiçbir zaman karşılaştırılmaz.
- Her fd dinleyen TCP veya eşe bağlı olmayan UDP soketi olmalı ve
  bildirimdeki aile, adres ve kapıya tam bağlı olmalıdır. IPv6 soketinde `IPV6_V6ONLY` açık olmalıdır.
- Eksik ya da fazla ad, yinelenen ad, sayı/ad uyuşmazlığı, yanlış PID,
  yanlış adres/kapı ve V6ONLY'siz IPv6 soketi çıkış 2'dir; ileti adı ve
  aşağıdaki düzeltme önerisini taşır. Bind'e geri dönüş yoktur.
- `LISTEN_*` doğrulamadan önce silinir; soketler `FD_CLOEXEC` ve engellemeyen
  kipe alınır, alt süreçlere sızmaz.
- Yalnız ilgili türde bloğu olan adlı dinleyiciden veri alınır. HTTP
  dinleyicisi `--web-worker-port` üzerinden açılır.

## UDP paketi alma ve yanıtlama

[Örnek projede](../dogfood/urun-j/datagram/proje.dil) dinleyicinin adı
`medya_v4`, taşıma türü `udp` ve yük tavanı 1200 bayttır. Soket biriminde
`ListenDatagram=127.0.0.1:4400`, `FileDescriptorName=medya_v4` ve
`Accept=no` kullanın. Aynı adlı TCP bloğu C030 verir. UDP dinleyicisini
`tls_dinleyicileri` listesine yazmak P021 verir.

[Örnek giriş](../dogfood/urun-j/datagram/ana.dil) her paketin bildirdiği
uzunluğu o paketin yüküyle karşılaştırır. Eksik, fazla veya sınırı aşan
gönderimleri yanıtlamaz. Geçerli pakette yalnız o gönderene tek cevap
yazar. IP ve kapı kimlik kanıtı sağlamaz. Yerel yankı örneğini internete
açmayın. Ağ hız sınırları ve kimlik doğrulaması ayrıca gerekir.
[spec/12 §8.1](../spec/12-web-guvenlik-profili.md) paket ve yanıt
bütçelerini tanımlar.
- Çok işçi grubu (`--web-isci-sayisi`), `--güvenli` çocuk modu ve Windows
  adlı devirle birleşmez (çıkış 2).

## Hizmet bildirimi

- `NOTIFY_SOCKET` süreç başında okunur ve ortamdan silinir; işçi ve alt
  süreç bildirim gönderemez (`NotifyAccess=main` ile uyumlu). Mutlak yol ve
  Linux soyut adı (`@…`) desteklenir.
- `READY=1`: tek süreçte `sunucu başlat` dinleyiciyi açtıktan sonra; çok
  işçi yöneticisinde birincil işçi açılışı bitirip işçiler başlatıldıktan
  sonra. Bir kez gönderilir.
- `STOPPING=1`: SIGTERM ile yeni kabul durduğunda (yöneticide kapanışın
  başında). Bir kez gönderilir.
- `NOTIFY_SOCKET` yoksa hiçbir şey gönderilmez; `Type=simple`/`Type=exec`
  birimleri (zeedili.com dahil) değişmez.

## Sıkı systemd profili (K-483)

Aşağıdaki web ve bağlantı hizmetleri [ADR-193](../adr/193-isletim-sistemi-izolasyonu.md)
kapsamında aynı sıkı profili kullanır. Her örnek kendi başına tam birimdir.
`NoNewPrivileges` ile `UMask` arasındaki ortak satırları iki birimde de
koruyun. `SystemCallFilter` satırlarının sırası önemlidir. İlk satır
`@system-service` grubunu açar, ikincisi ayrıcalıklı ve kaynak yönetimi
çağrılarını çıkarır. Birim sistem yöneticisinin hizmeti olarak çalışır.
Kullanıcı oturumundaki systemd ile aynı yalıtım varsayılamaz.
[Birim ayarları ve çekirdek gereksinimleri](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html).

1. Hizmet için ayrı, ayrıcalıksız hesap kullanın. İkiliyi, kaynak dosyalarını,
   proje kökünü ve birimleri bu hesabın değiştiremeyeceği şekilde kurun.
2. Başlatmadan önce proje kökündeki `.zee` dizinini hizmet hesabına ait,
   `0700` izinli gerçek dizin olarak hazırlayın. Sembolik bağ kullanmayın.
   Önceki şablonda proje kökü yazılabiliyordu. Geçişte mevcut durumu koruyun,
   dizinin sahipliğini doğrulayın, her iki örnekte de yazma iznini `.zee`
   ile sınırlayın. Dizin eksikse hizmet başlamaz.
3. Web durumu ve geçici bağlantı blokları bu dizine yazılır. Ek veri,
   yükleme veya posta kutusu dizinleri gerektiren ürünler yeni yazma
   yollarını tek tek değerlendirmeli ve kendi profilini ayrıca sınamalıdır.
   Profil ağdaki hedefleri sınırlamaz. Dilin ağ hedefleriyle ürünün ağ
   politikası ayrıca uygulanır.

## Birim şablonları

Aşağıdaki iki blok ve bağlantı bölümündeki hizmet bloğu depo CI'ında gerçek
systemd ile ölçülür (`scripts/systemd-adli-soket-olcumu.py` blokları bu
dosyadan okur). Her
adlı dinleyici için soket şablonundan bir birim üretilir; `@AD@` adı,
`@ADRES@` `ListenStream` değeridir (IPv6 köşeli parantezle). `@SOKETLER@`
bütün soket birimlerinin boşlukla ayrılmış listesidir. `@KAPI@`, `@DIL@`,
`@PROJE_KOKU@`, `@KULLANICI@` ve `@ORIGIN@` yerine kendi değerlerinizi
yazın; birim adı önekini (`zee-uygulama`) iki şablonda aynı tutun.

`zee-uygulama-@AD@.socket`:

```ini
[Unit]
Description=Zee uygulaması adlı dinleyici @AD@

[Socket]
ListenStream=@ADRES@
FileDescriptorName=@AD@
BindIPv6Only=ipv6-only
Accept=no
Service=zee-uygulama.service

[Install]
WantedBy=sockets.target
```

`zee-uygulama.service`:

```ini
[Unit]
Description=Zee uygulaması (adlı dinleyici devri)
Requires=@SOKETLER@
After=@SOKETLER@ network.target

[Service]
Type=notify
NotifyAccess=main
Sockets=@SOKETLER@
User=@KULLANICI@
WorkingDirectory=@PROJE_KOKU@
ExecStart=@DIL@ çalıştır --web-proxy @ORIGIN@ --web-worker-port @KAPI@ @PROJE_KOKU@
NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
MemoryDenyWriteExecute=yes
LockPersonality=yes
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged @resources
PrivateDevices=yes
ProtectSystem=strict
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
ReadWritePaths=@PROJE_KOKU@/.zee
UMask=0077
TimeoutStopSec=60

[Install]
WantedBy=multi-user.target
```

- `FileDescriptorName=` zorunludur; yoksa systemd adı birim adından üretir
  (`zee-uygulama-smtp_v4.socket`) ve süreç bunu geçersiz ad diye reddeder.
- `BindIPv6Only=ipv6-only` IPv6 soketinde V6ONLY'yi açar; IPv4 soketinde
  etkisizdir, bu yüzden tek şablon iki aileye de uyar. Çift yığını tek
  `[::]` soketiyle vermek reddedilir.
- `Type=notify` + `NotifyAccess=main`: `systemctl start` web sunucusu
  `READY=1` gönderene dek bekler. Web sunucusu olmayan program `READY=1`
  göndermez; böyle bir birimde `Type=exec` kullanın.
- `CapabilityBoundingSet=` ve `AmbientCapabilities=` boş: kapı <1024 yalnız
  devirle açılır. `MemoryDenyWriteExecute=yes`: çalışma zamanı yazılabilir +
  çalıştırılabilir bellek istemez (JIT yok).
- `ReadWritePaths=` yalnız önceden hazırlanmış `.zee/` dizinini açar.

Etkinleştirme: her soket için `systemctl enable --now zee-uygulama-<ad>.socket`,
ardından `systemctl start zee-uygulama.service`.

## Bağlantı yüzeyi (K-381, RFC-0039 A2a)

Bağlantı bloğu olan program web sunucusu açmaz; hizmet `--web-proxy`
bayrakları olmadan çalışır ve `READY=1`'i bağlantı scheduler'ı başlayınca
gönderir. Normatif maddeler [spec/12 §9](../spec/12-web-guvenlik-profili.md),
karar [ADR-165](../adr/165-ag-dinleyici-baglanti-yuzeyi.md).

```text
# proje.dil
yetkinlikler "ağ-dinleyici" listesi olsun
dinleyiciler "smtp_v4 0.0.0.0:25", "smtp_v6 [::]:25" listesi olsun
bağlantı_sınırı 256 olsun
uzak_adres_bağlantı_sınırı 16 olsun
bağlantı_boşta_süresi 300 olsun
bağlantı_yazma_süresi 30 olsun
bağlantı_dolu_yanıtı "421 4.3.2 Hizmet mesgul" olsun

# ana.dil — her aile ayrı ad taşıdığı için iki blok aynı işlemi çağırır
"smtp_v4" dinleyicisinde bağlantı geldiğinde
    oturumu sür
"smtp_v6" dinleyicisinde bağlantı geldiğinde
    oturumu sür
```

Bu örnek tam satır için 300 saniye bekler. Giden veri varken 30 saniye
boyunca sokete tek bayt yazılamazsa yalnız o bağlantı kapanır. Karşı
taraf düzenli okuyor ve soket ilerliyorsa yanıt daha uzun sürebilir.
TLS ve dosya aktarımında da aynı ilerleme denetlenir. Dosya aktarımının
toplam süre sınırı ve bağlantı ömrü ayrıca yürür. Hata durumunda yarım
gönderilmiş olabilecek parçayı baştan göndermeyin.

`bağlantı_yazma_süresi` isteğe bağlıdır. 1–3600 arasında sabit bir
saniye sayısı ve `dinleyiciler` bildirimi gerekir (P020). Ayarı
kaldırırsanız tampona sığmayı bekleyen yazma çağrısı eskisi gibi
`bağlantı_boşta_süresi` kullanır. Yeni alan 1.0.0-dev içindir.

Bağlantı hizmetinin birimi (soket birimi yukarıdaki şablonun aynısıdır):

`zee-uygulama.service` (bağlantı):

```ini
[Unit]
Description=Zee uygulaması (adlı dinleyici bağlantıları)
Requires=@SOKETLER@
After=@SOKETLER@ network.target

[Service]
Type=notify
NotifyAccess=main
Sockets=@SOKETLER@
User=@KULLANICI@
WorkingDirectory=@PROJE_KOKU@
ExecStart=@DIL@ çalıştır @PROJE_KOKU@
NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
MemoryDenyWriteExecute=yes
LockPersonality=yes
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
SystemCallArchitectures=native
SystemCallFilter=@system-service
SystemCallFilter=~@privileged @resources
PrivateDevices=yes
ProtectSystem=strict
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
ReadWritePaths=@PROJE_KOKU@/.zee
UMask=0077
TimeoutStopSec=30

[Install]
WantedBy=multi-user.target
```

- SIGTERM (`systemctl stop`/`restart`): yeni kabul durur, `STOPPING=1`,
  bekleyen okumalar `kapanıyor` döner ve Zee protokolün `421` satırını
  yazar; en çok 10 saniye sonra kalan bağlantılar kapatılır.
  `TimeoutStopSec` bu süreden uzun olmalıdır. `Accept=no` dinleyici
  yeniden başlatma aralığında yeni bağlantıları çekirdek kuyruğunda tutar.
- Sınır dolunca bağlantı kabul edilir, `bağlantı_dolu_yanıtı` yazılıp
  kapatılır; ret sayısı günlüğe en çok beş saniyede bir düşer. Bağlantı
  görevinin tanıyla bitmesi `Zee bağlantı #N (<ad>, <uzak>) kapandı: …`
  satırıdır; satır içeriği günlüğe yazılmaz.
- TLS: zincir ve anahtar `LoadCredential=` ile verilir; `proje.dil`
  yalnız adları taşır:

  ```text
  tls_sertifika_değişkeni "POSTA_TLS_ZINCIRI" olsun
  tls_anahtar_değişkeni "POSTA_TLS_ANAHTARI" olsun
  tls_dinleyicileri "smtps_v4", "smtps_v6" listesi olsun
  ```

  Birimde: `LoadCredential=POSTA_TLS_ZINCIRI:/etc/posta/zincir.pem` ve
  `LoadCredential=POSTA_TLS_ANAHTARI:/etc/posta/anahtar.pem`. Sertifika
  yenilemesi `systemctl restart` ile alınır (dinleyiciler `Accept=no`
  ile açık kalır).
- Geliştirme makinesinde systemd birimi kurmadan:
  `systemd-socket-activate -l 127.0.0.1:2525 --fdname=smtp_v4 dil çalıştır .`
  (Linux). Bind'e geri dönüş yoktur; devirsiz `dil çalıştır` çıkış 2 verir.

## Blok okuma ve bayt-kesin akış (K-384, RFC-0039 A2c)

SMTP `DATA` gövdesi ve IMAP literal'i belleğe alınmadan geçici dosyaya
akar; Zee yalnız künyeyi (`yol`, `sha256`, `bayt`) görür ve dosyayı
`atomik taşımayı dene` ile posta kutusuna taşır.

```text
# proje.dil — SMTP SIZE ilanıyla aynı değer
bağlantı_blok_sınırı 26214400 olsun

# DATA
bağlantıya "354 ileti bitince <CRLF>.<CRLF>" satırını yaz
ileti bağlantıdan nokta bloğunu dosyaya almayı dene olsun
# IMAP APPEND {n}
bağlantıya "+ " parçasını yaz
bağlantıya "hazır" satırını yaz
ek bağlantıdan uzunluk baytı dosyaya almayı dene olsun
# IMAP FETCH
sonuç bağlantıya yol dosyasını aktarmayı dene olsun
# IMAP IDLE: 30 sn'de bir posta kutusunu yokla
satır bağlantıdan satır okumayı 30 saniye içinde dene olsun
```

- Blok dosyaları göreli IO kökünde `.zee/baglanti-bloklari/` altındadır
  (`0600`, `<64 hex>.parca`). Birimin `ReadWritePaths=` bu kökü kapsamalı;
  posta kutusu aynı bağlama altındaysa taşıma `rename`'dir, değilse
  akışlı kopyaya düşer (spec/26 K-329).
- Taşınmayan dosya aynı bağlantıdaki sonraki blokta ya da bağlantı
  bitince silinir; süreç çökmesinden kalanlar `bağlantı_ömrü` + 15 dk
  sonra süpürülür. Dizini elle temizlemek gerekmez.
- Nokta bloğundaki çıplak LF/CR (`<LF>.<LF>` smuggling) bloğu `satır_sonu`
  ile reddeder; Postfix `smtpd_forbid_bare_newline` karşılığı kapatılamaz.
  Ürün `554 5.6.0` yazar.
- Blok, literal ve aktarım çağrı başından `boşta + bayt / 64 KiB/sn`
  sürede bitmelidir; yarıda kalan blok okuma yönünü kapatır (Zee `421`
  yazıp kapatır). Dosya aktarımı `dosya-okuma` yetkinliği de ister.

## Ölçüm

Ubuntu 24.04 CI adımında aynı şablonların her ikisi de çalışır. K-483
deneyinde yalnız geçici proje içinde hizmet hesabı proje kökünün de
sahibidir. Böylece normal dosya izinleri yazmayı engellemez. Deneyin
`ExecStartPre` komutu bu hesapla proje kökünde yeni bir dosya açmaya
çalışır. Yalnız salt okunur dosya sistemi hatası (`EROFS`) kabul edilir.
Aynı komut `.zee` içine sonuç kaydını yazabilmelidir. Komut yalnız test
biriminde bulunur. Dağıtımda Python gerekmez.

Gerçek Zee ana sürecinde [Linux durum alanları](https://man7.org/linux/man-pages/man5/proc_pid_status.5.html)
okunur. Dört kullanıcı kimliği aynı ve sıfırdan farklı, beş capability
kümesi boş, `NoNewPrivs=1`, `Seccomp=2` ve en az bir süzgeç gerekir.
Bu değerler süzgecin etkinliğini gösterir. Tek tek çağrıların davranışı
buradan çıkarılamaz. Birimdeki iki filtre satırı ayrıca denetlenir.
`olumlu.siki_profil` ve `baglanti.siki_profil` sonuçları ölçüm JSON'unda
bulunur. Eksik alan veya beklenmeyen sonuç kapıyı durdurur.

`python3 -I -B scripts/tests/systemd-siki-profil-test.py` şablonları ve
rapor denetimini yerel olarak sınar. [K-483 koşusunda](../adr/193-isletim-sistemi-izolasyonu.md)
iki hizmet için de yazma deneyi ve süreç denetimi Ubuntu 24.04 üzerinde
geçti. Kendi biriminizde ek yazma yolları veya farklı sistem çağrısı
izinleri varsa ölçümü o ayarlarla tekrarlayın.
`python3 -I -B scripts/systemd-adli-soket-olcumu.py --dil <dil> --cikti <klasör>`
(Linux 5.9 veya üstü, systemd, `/usr/bin/python3` ve parolasız sudo) dört adlı soketi (iki IPv4, iki
V6ONLY IPv6) ve hizmeti yukarıdaki şablonlardan kurar ve şunları denetler:
`systemctl start` `READY=1` ile döner; günlük dört adın tamamını doğru
adresle eşlediğini yazar; dört soket ve HTTP kapısı bağlantı kabul eder;
ana sürecin UID'i 0 değildir ve `CapEff` sıfırdır; `systemctl stop` temiz
biter. Olumsuz iki koşu: bildirimde fazladan ad (devredilmeyen ad, çıkış 2)
ve `BindIPv6Only=both` (V6ONLY kapalı, çıkış 2). K-381 bağlantı koşusu iki
adlı soketle (IPv4 + V6ONLY IPv6) bağlantı hizmetini kurar: `READY=1` ile
başlar, iki aileden SMTP benzeri oturum (karşılama, yankı, çıplak LF reddi,
QUIT) geçer, ayrıcalıksız ve capability'siz çalışır; açık bir bağlantı
varken `systemctl stop` istemciye `421 … kapanıyor` yazdırır ve hizmet 0 ile
temiz biter. A2b: aynı koşu `smtps_v4/v6` implicit TLS soketlerini ve
test CA'lı kimliği (`LoadCredential=`; desteklenmeyen konteynerde ortam)
ekler, implicit TLS ve STARTTLS oturumunu ve STARTTLS enjeksiyonunun
`220` sonrası kapanışını denetler. K-384 (A2c): aynı hizmette kısa bir
DATA gövdesi (nokta doldurmalı, 26 bayt) dosyaya alınır, `<LF>.<LF>`
smuggling denemesi `554` alır, IDLE kesitinde 1 saniyelik okuma süresinde
`* yoklama` gelir ve oturum `DONE` ile sürer; koşu sonunda
`.zee/baglanti-bloklari` boştur. Sonuç
`<klasör>/systemd-adli-soket-olcumu.json`.

Kapılar çekirdeğin geçici (ephemeral) aralığının dışından seçilir, her
ailede (0.0.0.0 ve çift yığın `[::]`) boş olduğu doğrulanır ve aynı koşuda
yinelenmez; birim adları koşu başına benzersizdir ve başlangıçta önceki
kesilmiş koşudan kalan ölçüm birimleri temizlenir. Bir soket birimi
başlatılamazsa `systemctl status`, birim günlüğü ve `ss -ltnp` (yoksa
`/proc/net/tcp*`) stderr'e ve JSON'a (`kurulum_hatalari`) yazılır ve koşu
yeni kapılarla en çok üç kez denenir; ölçümün kendi başarısızlığı yeniden
denenmez. Gerekçe (K-376 takibi): geçici aralıktan seçip bırakılan kapı,
runner'daki istemci bağlantılarına verilebiliyordu; yoğun loopback trafiği
altında eski seçim 12 koşunun 12'sinde `systemctl start …socket` ya da HTTP
bind hatası verdi, yeni seçim 12/12 geçti.

