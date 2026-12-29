# zeedili.com — Zee'nin resmî sitesi

`zeedili.com`, Zee Türkçe Programlama Dili'nin çalışma alanı, öğrenme, teknik
yüzey, örnek, belge, manifesto, yol haritası, topluluk ve kurulum yüzeylerini
bir araya getiren resmî dil platformudur. HTML ve rotalar Zee ile üretilir;
gerçek derleyici WebAssembly olarak tarayıcıda çalışır. Nginx yalnız TLS,
statik dosya, güvenlik başlığı ve reverse-proxy sınırının sahibidir.

## Kullanılabilirlik oturumu (K-477)

`static/oturum/`, [uygulayıcı kitindeki](../../docs/usability-kiti.md)
K016-1 akışını yürütür. Onam ve anonim grup seçimiyle başlayan kayıt
tamamlanan her sayfada yerel tarayıcıya yazılır. Yalnız uygulayıcıya ait
cihaz ve tek sekme kullanılır. Onam belgeleri ve oturum verileri siteye
yüklenmez. Eski K-320 taslakları otomatik içe aktarılmaz. Silme aynı
anonim koda ait iki sürümü de temizler.

`node scripts/playground-test.mjs` ders sayfası betiğini sahte bir sayfada
sürer: elle değişen `#ders-N` çapası, ders noktalarının dokunma alanı ve
Kopyala, Paylaş, `.dil indir` onayları. `scripts/dogrula.sh` onu da koşar.

`node scripts/oturum-test.mjs` gerçek sayfa betiklerini bellek içi olaylarla
çalıştırır. `scripts/dogrula.sh` bu sınamayı ve okuma programlarının
`golden/` kaynaklarına uygunluğunu birlikte denetler. On beş sentetik akış
kart sırasını, öğretimin zamanını, çocuk ve profesyonel yollarını, kaydın
devamını ve anonim formu sınar. K-490, test saatini yıl geçişine sabitler.
Yeni form yerel günü gösterir, devam edilen oturum kayıtlı tarihi korur.
Bozuk kayıt veya engellenen depolama ilerlemeyi durdurduğunda girilen
tarih, seçimler ve adım korunur. Eksik ve erken girişler de sınanır.
K-492 aynı akışın indirdiği 15 formu bellekte sayar. Sıra, protokol,
alt grup, G3 ve tekil yüzey sayımı için bozuk ve sınırdaki örnekleri de
denetler. Sınamalar karar örneklemine katılmaz. Site değişikliği için aşağıdaki sürüm
notu ve dağıtım sırası uygulanır.

## 17 Ekim 2026 içerik tazeliği

Ürün sunucusundaki sayfa, görünüm, JS ve CSS dosyalarının dört SHA-256 özeti
`3160affc67f868f6a2523766f1b39dd5395a0067` site kaynağıyla eşleştirildi.
Güncelleme bu canlı tasarım üzerinde yapılır; eski mavi/lacivert site dalı
dağıtım tabanı değildir. Çini/altın kimlik, 16 ders ve mevcut WASM korunur.

Ana sayfanın gelişmeleri, dil turundaki geliştirici araçları, belge araması
ve yol haritası; `4f3caeeb7e44436f63777043da52473d02417ee0` geliştirme
kaynağına göre yenilendi. [Geliştirme özeti](../../docs/zeedili-gelistirme-guncellemesi-20261017.md)
etiket/geliştirme, tarayıcı/native ve yerel kabul/gerçek ürün ayrımını
açıklar. Exact belge özetleri [icerik-kaynagi.json](icerik-kaynagi.json) içindedir. Üretilen belge sayfası site içi aramadan erişilir; ham Markdown
kaynağı aynı yayında `/assets/updates/` altında sunulur, yeni belge için
yayımlanmamış GitHub yolu kullanılmaz. JS önbellek
sürümü ve değişen rotaların sitemap tarihleri yenilendi.

Etki incelemesi: compiler, grammar, API/ABI, normatif spec, RFC, tanı
kataloğu ve mimari güven sınırı değişmez. Mevcut ADR-081/test sahipleri,
README, master plan ve V1 kapılarının site kapsamı korunur; yeni bir V1
kapısı kapanmaz. Dogfood kaydı ve kanıt özeti aynı içerik diliminde yenilenir.

## Kimlik ve tasarım (K-203/F005)

Kurucu, mavi/lacivert paletle kurulan önceki iki tasarımı “yapay zekâ ürünü
olduğu anlaşılıyor” diye reddetti ve yeni ruby-lang.org ile TryRuby'yi örnek
gösterdi: kopya değil, benzeri. Site bu yüzden kendi kimliğinden yeniden
kuruldu:

- **Logo:** zee'nin resmî logosu (antrasit `#2b2f36` + altın `#d9b877→#9c7a3c`).
  `static/brand/zee-mark-koyu.svg` açık zeminde, `zee-mark-acik.svg` koyu
  zeminde kullanılır; favicon, uygulama ikonları ve sosyal kart aynı
  işaretten üretilir. ERP'nin mavi Zee kiti dil sitesinde kullanılmaz.
- **Palet:** kağıt `#f4efe3`, beyaz `#fffdf8`, antrasit mürekkep, logo altını;
  eylem rengi İznik çinisinden turkuaz `#0f7c79`, hata rengi mercan `#c0442d`.
  Tek tema vardır (açık); koyu tema ve tema düğmesi kaldırıldı.
- **Yazı:** Fraunces (başlık), Figtree (metin), JetBrains Mono (kod). Hepsi
  OFL lisanslı, `static/fonts/` altında aynı origin'den sunulur (lisans
  metinleri yanında); `font-src 'self'` CSP'si değişmedi, dış CDN yoktur.
- **Ana sayfa kurgusu (F008):** Ruby'ye özgü kurgu (ortada amblem + ışınlar
  + uçuşan kartlar, üç eşit kod kartı + hap düğme, dev ince kelimeler ve
  portreli konuşma balonları, dalga geçişleri) kopya izlenimi vermemek için
  bırakıldı. Hero solda başlık, sağda Zee'nin yüklem-sonlu yapısını gösteren
  “cümle çözümlemesi” kartıdır; Selçuklu yıldızı kartın köşesinde “zee”
  yazılı mühürdür. Örnekler tek bir “örnek defteri”nde sekmeli; kod ve gerçek
  çıktı yan yana. “Zee'nin dört sözü” çini karolardır; derleyici tanısı kendi
  bölümünde, manifesto koyu desenli şeritte. Bölüm geçişleri ince İznik
  bordürüdür.
- **Türk unsurları:** hero'da sekiz köşeli Selçuklu yıldızı (kurucu
  onayladı); üst çubuğun alt kenarında ince çini şeridi ve etkin menü
  öğesinin altında küçük altın yıldız; bölüm başlıklarında yıldızlı Selçuklu ayracı; kağıt bölümlerde
  yıldız ve baklava deseni; alt bilgide İznik çini
  bordürü (kobalt, turkuaz, mercan); madde işaretlerinde lale; kitle
  bölümünde lale, yıldız ve çini karo simgeleri (`static/brand/`). Örnek ve
  dersler Türk kültüründen beslenir: “Damlaya damlaya göl olur”, plaka
  kodları, Çalıkuşu, Maraş dondurması, çay; “Türkçe harfler” dersi `ı→I`,
  `i→İ` kuralını gösterir.
- **30 dakikada Zee (`/playground/`):** TryRuby'deki gibi solda ders metni,
  sağda editör/çıktı, altta geri–ileri gezinmesi olan 16 derslik akış.
  Dersler `kaynak/dersler.dil` içinde Zee tarafından `<template data-ders>`
  olarak HTML kaçışlı üretilir; girdi isteyen dersler girdisini taşır. Her ders
  tarayıcıdaki gerçek derleyicide beklenen çıktıyı verir (13. ders bilerek
  T002 gösterir). Paylaşım (`#kod=`), indirme, girdi ve tohum korunur;
  `#ders-N` ilgili dersi açar.
- `static/zee-motor.js` WASM yükleme/çalıştırma, yüklem-odaklı sözdizimi
  vurgusu (Zee'de anahtar kelime yoktur, cümlenin son kelimesi yüklemdir) ve
  tanı biçimlendirmesini tek yerde tutar. DOM'a yalnız `textContent` yazar.
- Dil turu, öğren, belgeler ve kurulum sayfaları kenar menülü belge
  düzenindedir; “Çalıştır” taşıyan her örnek gerçek derleyiciden geçer.
- Depo bağlantıları özel ana kaynağın varsayılan dalı `master`'a gider;
  `scripts/dogrula.sh` `blob/main` bağlantısını reddeder.
- Ana CSS/JS ve kimlik varlıkları sürümlü URL (`?v=k190a1`) ile çağrılır.
- **Yerleşim ve cila (09.12.2026):** bütün ölçüler `rem`; kök yazı boyu
  861–1439 px'te `clamp(13px, 100vh/45, 16px)`, ≥1440 px'te
  `max(16px, min(100vw/90, 100vh/50))`. Sabit genişlikli kabuk yoktur
  (`--kenar`). Masaüstünde her `main > section`, sayfa başlık bandı ve belge
  düzenindeki `.icerik > section` tam bir ekrandır; kod blokları `vh` ile
  sınırlanır, uzun bölümler ızgara ya da iki sütuna geçer. Gelişmeler ve
  Örnekler `[data-dongu]` döngüsüdür: `--gorunen` kadar tam kart, oklar sayfa
  sayfa ilerler. Kaydırma `proximity` hizalamalıdır. `/belge/` belge sayfaları
  uzun belge istisnasıdır. Cila logo altınından `--yaldiz` geçişi, katmanlı
  gölgeler, giriş ve başlık bandında yavaş dönen Selçuklu yıldızı ve
  `prefers-reduced-motion`'a uyan yumuşak belirmedir. Teslimden önce altı
  görünür alanda (2560×1310 … 412×780) taşma ölçümü temiz olmalıdır.

- **Çini kubbe (K-606, 29.12.2026):** Üst çubuk, giriş, başlık bantları, manifesto ve
  alt bilgi gece çinisi (`#0a2a2d`), firuze (`#63cdbf`) ve altındır; gövde kağıt zeminde
  kalır. `static/devinim.js` sekizgen + baklava döşemesini WebGL ile çizer: altın çizgi,
  karo sırlanması, imleci izleyen ışık ve yüklem oturunca yayılan dalga. Haç biçimi
  yoktur. Çözünürlük 1,5 katla sınırlıdır; görünmeyen duvar durur, etkileşim yokken 30
  kare hızında çizilir. `prefers-reduced-motion` tek durağan kare verir; WebGL yoksa
  `yildiz-desen-koyu.svg` görünür. Bu madde önceki giriş, karo, manifesto ve belirme
  tariflerinin yerine geçer; tam ekran bölüm ölçüleri aynen geçerlidir.
- **Belirme içerik gizlemez (K-607, 29.12.2026):** Kaydırma etkisi `opacity` ya da
  `clip-path` ile içerik saklamaz; öğe yalnız `transform` ile kısa mesafe kayar ve
  ekranda görünmüşse oynatılmaz.

## Belgeler sitede (`/belge/`)

Depodaki Markdown belgeleri (docs, spec, RFC, ADR, editör) GitHub'a
yönlendirilmez; sitede kendi tasarımıyla okunur. Dönüştürücü de Zee ile
yazıldı (`kaynak/markdown.dil`): başlık, paragraf, madde/sıra listesi, kod
bloğu (Zee kodu renklendirilir), tablo, alıntı, yatay çizgi ve satır içi
`kod`, **kalın**, *eğik*, bağlantı. Bağlantılar katalogdaki belgeye
`/belge/<ad>/#çapa` olarak, diğer dosyalar GitHub'a gider; başlık kimlikleri
GitHub çapalarıyla uyumludur, `javascript:` bağlantıları etkisizdir.

```bash
dogfood/zeedili-com/scripts/belgeleri-uret.sh
```

Betik belgeleri `uretilen/` ara alanına kopyalar, her belge için
`kaynak/belge_uret.dil` üreticisini ayrı koşuda çalıştırır (Zee adım
bütçesi belge başınadır), `/belge/` dizin sayfasını üretir ve bütün iç
bağlantı ile çapaları denetler. Çıktı git dışıdır; `dagit.sh` her dağıtımda
yeniden üretir, Nginx `/belge/<ad>/` adreslerini statik olarak sunar.
Betik, ürettiği belge ve dizin sayfalarının toplamını son satırda bildirir.

## İçerik haritası

| Yol | Amaç |
|---|---|
| `/` | Dilin sözü, hedef kitlesi, kanıt kültürü ve yaşayan miras hikâyesi |
| `/playground/` | “30 dakikada Zee”: gerçek WASM derleyicili 16 derslik tarayıcı akışı |
| `/dil/` | Tür sistemi, runtime, web/veri ve araç zinciri |
| `/ogren/` | Çocuk, öğrenci ve profesyonel öğrenme yolları |
| `/ornekler/` | Gerçek Zee sözdizimiyle başlangıçtan web'e örnekler |
| `/belgeler/` | Öğretici belge, spec, RFC, ADR ve hata kataloğu |
| `/manifesto/` | Zee'nin kökeni ve değişmez ilkeleri |
| `/yol-haritasi/` | V1'e giden kanıt kapıları ve dürüst sınırlar |
| `/topluluk/` | Katkı, öğretim ve kanıt üretme çağrısı |
| `/indir/` | Hazır paketten kurulum, doğrulama ve kaldırma; sonda kaynaktan derleme |
| `/belge/`, `/belge/<ad>/` | Depo belgeleri: Zee ile Markdown’dan üretilmiş statik sayfalar |
| `/canli`, `/hazir` | Worker liveness/readiness uçları |

## Mimari

```text
internet
   │ HTTPS + HTTP/2
   ▼
Nginx / sunucu A
   ├── /assets/*, robots.txt, sitemap.xml, webmanifest
   ├── canonical slash ve HEAD→GET upstream normalizasyonu
   ├── CSP/HSTS/COOP/nosniff/referrer/permissions başlıkları
   └── 127.0.0.1:8126  (zeedili.socket — dinleyiciyi systemd tutar)
          ▼
       Zee --web-proxy işçi grubu (yönetici + 4 işçi, K-343)
          └── HTML, rotalar, içerik, SEO metadata
```

Nginx içerik veya uygulama kararı üretmez. Zee worker dış ağa açılmaz;
production profili yalnız doğrulanmış `https://zeedili.com` origin'i ve
loopback proxy bağlantısını kabul eder. JSON-LD inline betiği deploy sırasında
exact SHA-256 CSP hash'ine çevrilir. Playground yalnız aynı origin'den
checksum kaydı doğrulanmış `dil.wasm` yükler. CSP dış scripti kapalı tutar ve
yalnız WebAssembly derlemesi için `wasm-unsafe-eval` açar; kullanıcı kaynağı
sunucuya gönderilmez.

## Çalışma alanı

`/playground/` bir kod görseli veya sunucuya kaynak gönderen sahte konsol
değildir. Compiler'ın C ABI v3 WebAssembly çıktısını doğrudan tarayıcıda
başlatır. Kaynak, girdi ve rastgele tohum aynı sekmede işlenir; çıktı ve kesin
Türkçe tanı yine aynı sekmede gösterilir. Yüzey şunları birlikte taşır:

- altı çalışan örnek, düzenlenebilir `.dil` editörü ve satır/sütun konumu;
- gerçek derle/çalıştır hattı, çıktı ve tanı panelleri;
- program girdileri ve deterministik `zee-io-1` tohumu;
- sıfırlama, kopyalama, `.dil` indirme ve URL hash'iyle yerel paylaşım;
- 8 MiB kaynak, 1 MiB/4.096 satır girdi bütçesi ve ABI bellek sahipliği;
- adım adım öğrenme rehberi ile belge/kurulum geçişleri.

WASM varlığı compiler kaynağından şu kapıyla yeniden üretilir:

```bash
dogfood/zeedili-com/scripts/playground-uret.sh
```

Betik kilitli release derlemesi yapar, `dil.wasm.sha256` ile
`playground-kaynak.txt` kayıtlarını, `zee-motor.js` içindeki içerik özetli
WASM adresini yeniler ve
pointer/boy, UTF-8, sahiplik ile kaynak bütçelerini gerçek ABI üzerinden
doğrular. İkili her derleyici PR'ında değil, sürüm hazırlığında ve site
dağıtımından önce yenilenir: `scripts/dogrula.sh` kayıttaki kaynak kimlikleri
`HEAD` ile aynı değilse dağıtımı durdurur (K-597).

## SEO ve erişilebilirlik sözleşmesi

- Her indexlenebilir sayfada farklı `title`, description ve canonical vardır.
- Open Graph/Twitter kartı 1200×630 PNG görsel kullanır.
- `SoftwareApplication` JSON-LD, `tr`/`x-default` hreflang, robots ve sitemap
  birlikte yayımlanır.
- Semantic başlık sırası, içeriğe geç bağlantısı, `aria-current`, canlı arama
  bölgesi, klavye menüsü ve `prefers-reduced-motion` desteği vardır.
- İçerik kullanıcı girdisinden üretilmez; kod örneği yardımcı işlemi yine de
  HTML kaçışını zorunlu tutar.
- Lisans alanı seçilmeden structured data içinde lisans iddiası yayımlanmaz.

## Yerel geliştirme

```bash
cd compiler
cargo build --release --locked --bin dil
cd ..
dogfood/zeedili-com/scripts/yerel-baslat.sh
```

Site `http://127.0.0.1:8125` adresinde açılır. Yerel Node ön kapısı yalnız
Nginx'in statik/proxy davranışını taklit eder; uygulama HTML'i Zee worker'dan
gelir. K-246 başlatıcı artık Python 3.9+ ve POSIX `waitid/WNOWAIT` ister;
mevcut host Python'unda bu primitive yoksa çocuk başlatmadan reddeder.
Worker ve frontend ayrı sahipli process group'larında tutulur; frontend
çıkışı, startup hatası ve INT/TERM sonrasında TERM/KILL ile temizlenip wait
edilir. Lider PID'leri grup temizliğine kadar reap edilmez; port/ad üzerinden
yabancı süreç bulunmaz. INT130, TERM143 ve frontend exit kodu korunur.
Yerel prototipin görünür stdio/ortamı sürer; production JSON log/sır
maskelemesi sözü değildir. [Yönetilen production pilotu](../../docs/worker-supervisor.md)
ayrı safe-proxy/readiness/DEVNULL sözleşmesi taşır; canlı site deploy'u yapılmaz.

Toplu doğrulama:

```bash
dogfood/zeedili-com/scripts/dogrula.sh
```

## K-203 saha kanıtı ve açık sınırlar

- 597 satır gerçek Zee kaynağı, beş birim (ana, gorunum, sayfalar, dersler, markdown) ve 17/17 hermetik test vardır.
- K-203/F003: sitedeki 22 çalıştırılabilir örnek tarayıcıdaki gerçek
  derleyicide hatasız koştu; 29 GitHub bağlantısı 200 döndü; on sayfa
  390×844 mobilde yatay taşmasız, açık/koyu temada denetlendi.
- On indexlenebilir rota, iki sağlık rotası ve dokuz canonical slash
  yönlendirmesi gerçek HTTP üzerinden 200/308 ile doğrulandı.
- 1440×900 masaüstü ve 390×844 mobil görünüm, yatay taşma, menü davranışı
  ve açık/koyu tema tarayıcıda denetlendi.
- Resmî sembol/palet, çok boyutlu favicon, Apple touch icon, PWA 192/512
  ikonları ve dile özgü 1200×630 sosyal kart birlikte doğrulandı.
- K-203/F002: ilk teslim güçlü bir kurumsal anlatı sunsa da programlama dili
  platformu için “okumak” yeterli değildi. Mevcut ABI v3 yüzeyi kullanılarak
  compiler değiştirilmeden gerçek tarayıcı editörü, örnek seçici, girdi/tohum,
  çıktı/tanı, indirme ve yerel paylaşım çalışma alanı eklendi.
- K-203/F001: birimler arası dört argümanlı sayfa üretici çağrısı S015 verdi;
  compiler genişletilmedi. SEO açıklaması yol tablosuna alınarak dış çağrı üç
  argümana indirildi. Tek üründeki bu sürtünme yeni grammar gerekçesi değildir.
- Production worker HTML'i `text/html` ve güvenli varsayılan başlıklarla
  üretir. Deneysel localhost profili `text/plain` verdiği için yalnız yerel ön
  kapı geliştirme sırasında içerik türünü uyarlar; production Nginx worker'ın
  içerik türünü korur ve daha sıkı site CSP'sini tekilleştirir.
- Kaynak depo herkese açık ve MIT lisanslıdır (ADR-154); alt bilgi bunu söyler. K-224
  kaynak düzeltmesi yerel kabul içindir; canlı dağıtım yapılmış sayılmaz.
  [Pilot destek politikası](../../docs/urun-destek-politikasi.md), güvenlik ve
  uyumluluk kapılarına bağlı destek kapsamını tanımlar.
- sunucu A worker ve dosya dağıtımı otomatikleştirilmiştir. 7 Ekim 2026'da
  https://zeedili.com public yayına girdi: Cloudflare proxy'li A kayıtları,
  DNS-01 Let's Encrypt sertifikası ve `scripts/canli-dogrula.sh` ile 14 uç
  200, canonical 308, www→apex 301, `application/wasm` ve CSP doğrulandı.

## Dağıtım

```bash
# Önce salt okur prova: yerel önkoşullar + sunucudaki drop-in/birim/site kökü.
DIL_BIN=compiler/target/release/dil dogfood/zeedili-com/scripts/dagit.sh --kuru <host>
# Gerçek dağıtım (host argümanla ya da ZEE_SUNUCU=<host> ile):
DIL_BIN=compiler/target/release/dil dogfood/zeedili-com/scripts/dagit.sh <host>
```

`<host>` SSH yapılandırmasındaki bağlantı adıdır; açık depoya sunucu adı ya da
adresi yazılmaz. Canlı düzen:

| Öğe | Değer |
| --- | --- |
| Site kökü | `<site-kökü>`, sahibi `zeedili`; yol drop-in ExecStart'ındaki `--web-systemd-soketi` değeridir |
| Kalıcı web durumu | `<site-kökü>/.zee` (dağıtım dokunmaz) |
| `dil` ikilisi | sürümlü `/usr/local/lib/zee/dil-<sha7>`; yol yalnız drop-in'de |
| Drop-in | `/etc/systemd/system/zeedili.service.d/dil.conf` (`ExecStart=` sıfırlar, sonra ikili + K-343 bayrakları + site kökü) |
| Yedek | `/var/backups/zeedili-icerik-<UTC zaman>` (`.zee` hariç) |

`dagit.sh` sırası:

1. Yerel kapılar: `scripts/dogrula.sh` (`DIL_BIN` ile) ve `scripts/belgeleri-uret.sh`.
2. `<host>` üzerinde dağıtım kullanıcısının evinde, her koşuda `mktemp` ile yeni bir
   aktarım klasörü (`scripts/uzak-klasor.sh`); içerik oraya
   `rsync -az --delete --delete-excluded --exclude .zee` ile gider. Betikler oradan
   sudo ile çalıştığı için ortak yazılabilir `/tmp` kullanılmaz; koşu başarılı da
   olsa düşse de klasör silinir.
3. Sunucuda `sudo deploy/sunucu-kur.sh --zaman <T>`: drop-in'den ikiliyi okur,
   etkin ExecStart'ın o ikiliyi ve K-343 bayraklarını taşıdığını, soketin
   etkin olduğunu denetler; yedek alır; `rsync -a --delete --exclude .zee`
   ile site köküne yazar; `.zee` dışında sahipliği `zeedili`ye verir;
   `sudo -u zeedili <ikili> denetle <site-kökü>`; `systemctl restart
   zeedili.service`; `127.0.0.1:8126/canli` hazırlığını bekler; Nginx CSP'deki
   JSON-LD hash'ini çalışan sayfadan yeniler (değiştiyse `nginx -t` + reload).
4. Yerelde `scripts/canli-dogrula.sh`.

Yedekten sonraki herhangi bir adım ya da canlı doğrulama düşerse içerik
yedekten geri yüklenir ve hizmet yeniden başlatılır; elle geri alma:
`ssh <host> "sudo bash -s -- --geri-al <T>" < deploy/sunucu-kur.sh`.
Eksik önkoşul (host, `DIL_BIN`, araç, drop-in, çalıştırılabilir ikili,
site kökü/kullanıcısı, etkin soket) açık `HATA:` iletisiyle çıkar; hiçbir şey
değiştirilmez. `--kuru` yerel kapıları ve aktarımı çalıştırmaz, sunucuda
`sunucu-kur.sh --kuru`yu (root gerektirmez) yalnız okuma için koşar.
İkili güncellemesi dağıtımın parçası değildir: yeni `dil-<sha7>` kurulur,
drop-in güncellenir, `systemctl daemon-reload` yapılır.

`zeedili.service` işçi grubunu `zeedili` sistem kullanıcısıyla ve yalnız
`<site-kökü>/.zee` kalıcı web durumuna yazabilen sıkı systemd sandbox'ında
koşar. Yerel geliştirme durumunu taşıyan `.zee` klasörü staging aktarımından
açıkça dışlanır; üretim durumu yalnız sunucuda doğar ve korunur. Staging
alanında önceki koşudan kalmış dışlanan durum da her aktarımda silinir.
Betik sözleşmesi hermetik olarak `python3 scripts/tests/zeedili-dagitim-test.py`
ile sınanır (sahte ssh/systemctl/sudo; sunucuya bağlanmaz).

### Kesintisiz yeniden başlatma (K-343)

Site tek süreçli worker yerine `--web-isci-sayisi 4 --web-systemd-soketi`
işçi grubuyla çalışır; `127.0.0.1:8126` dinleyicisini `zeedili.socket`
tutar ([çok işçi systemd soketi](../../docs/cok-isci-systemd-soketi.md)).
`systemctl restart zeedili.service` ve her `dagit.sh` dağıtımı sırasında
gelen bağlantılar soket kuyruğunda bekler ve yeni grup tarafından yanıtlanır;
Nginx 502 görmez. Soket birimi yeniden başlatılmaz.

- Birimleri `deploy/yayina-al.sh` kurar; drop-in yoksa `ZEE_DIL_IKILISI`
  ile yazar, varsa ikiliyi değiştirmez. `sunucu-kur.sh` her dağıtımda etkin
  `ExecStart`'ın `--web-isci-sayisi`, `--web-systemd-soketi` ve
  `--web-worker-port 8126` taşıdığını denetler; drop-in bunları taşımıyorsa
  hiçbir şey değiştirmeden çıkar.
- `.zee/` çalışan işçilerin kalıcı web durumudur; kurulum betiği onu
  özyinelemeli `chown`/`chmod` dışında tutar. Önceki sürüm canlı trafikte
  işçinin atomik geçici dosyasıyla yarışıp dağıtımı düşürüyordu (VM
  ölçümünde görüldü).
- Soket henüz etkin değilse (eski tek süreçli kurulumdan ilk geçiş) hizmet
  bir kez durdurulup soket açılır; yalnız bu geçişte kısa kesinti olur.
- `KillMode=mixed`: SIGTERM yalnız yöneticiye gider, kabul edilen istekler
  tamamlanır (K-336/K-360); `TimeoutStopSec=50` yöneticinin 40 sn boşaltma
  süresinden uzundur. Kullanıcı ve sandbox ayarları değişmedi.
- systemd varsayılan başlatma sınırı (10 sn'de 5) korunur: art arda elle
  yeniden başlatmalar birkaç saniye arayla yapılmalıdır.
- Geri dönüş: `systemctl stop zeedili.service zeedili.socket`,
  `systemctl disable zeedili.socket`, önceki tek süreçli birimi geri koyup
  `daemon-reload` ve `systemctl start zeedili.service`.

### Public yayın topolojisi

sunucu A'ün (`[özel sunucu adresi]`) 80/443 portları sağlayıcı katmanında internete
kapalıdır; yalnız Cloudflare kenarı origin'e ulaşır. Bu yüzden:

- `zeedili.com` ve `www.zeedili.com` A kayıtları **Cloudflare proxy'li**
  (turuncu bulut) olmalıdır; “DNS only” kayıtla ne ziyaretçi ne ACME HTTP-01
  origin'e ulaşır. SSL/TLS modu **Full (strict)** önerilir.
- Sertifika HTTP-01 yerine hesabın sunucu A'teki certbot Cloudflare kimliğiyle
  (`/etc/letsencrypt/cloudflare-mustafaerbay.ini`, `ZEE_CF_KIMLIGI` ile
  değiştirilebilir) **DNS-01** ile alınır; otomatik yenileme aynı yoldan olur.
- Gerçek istemci IP'si Nginx'in http düzeyindeki Cloudflare `real_ip`
  yapılandırmasından gelir; worker'a giden `Forwarded for=` ziyaretçidir.
- Betikler DNS'i herkese açık çözücüye (`ZEE_DNS_COZUCU`, varsayılan
  `1.1.1.1`) sorar; kurumsal/yerel çözücüler yeni kaydı negatif önbellekte
  (SOA minimum 1800 sn) tutabilir.

İlk yayın ve sertifika yenileme:

```bash
ZEE_CF_KIMLIGI=<sunucudaki-kimlik-dosyası> ZEE_ORIGIN_IP=<origin> \
  ZEE_DIL_IKILISI=/usr/local/lib/zee/dil-<sha7> ZEE_SITE_KOKU=<site-kökü> \
  DIL_BIN=compiler/target/release/dil dogfood/zeedili-com/scripts/yayina-al.sh <host>
```

Bu betik site kapılarını çalıştırır, iki adın çözüldüğünü doğrular, DNS-01
sertifikasını alır, ilk kurulumda `zeedili` kullanıcısını, site kökünü, eksik birimleri ve dil
drop-in'ini kurar (var olan birim/drop-in değiştirilmez), içeriği `sunucu-kur.sh` ile dağıtır, sıkı
HTTPS vhost'unu şablondan yeniden yazıp etkinleştirir ve
`scripts/canli-dogrula.sh` ile public uçları Cloudflare üzerinden doğrular.
Sonraki içerik dağıtımları için `scripts/dagit.sh` yeterlidir; o da sonunda
aynı canlı doğrulamayı koşar.

## K-217 taşınabilir kurulum şablonu

Depoda kuruluma özgü yol yoktur: site kökü ve sürümlü `dil` drop-in'den
okunur. Başka bir kurulum `ZEE_SITE_KOKU`, `ZEE_SITE_KULLANICI`,
`ZEE_DIL_DROPIN`, `ZEE_YEDEK_KOKU` ve `ZEE_NGINX_HEDEF` ile sunucu
betiklerini uyarlar. Hedef host argümanla ya da `ZEE_SUNUCU` ile;
`ZEE_ORIGIN_IP` origin adresini; `ZEE_CF_KIMLIGI` özel DNS-01 kimlik dosyasını
verir. Bu değerler açık kaynakta saklanmaz. Bash söz dizimi site
doğrulamasının parçasıdır.

## Sürüm notları yayın kapısı

`/belge/surumler/` ana menüdeki **Sürüm notları** sayfasıdır. Tek içerik
kaynağı [docs/surumler.md](../../docs/surumler.md); en yeni tarih en üsttedir.
Kullanıcıya görünen her dil/site değişikliği aynı işte tarih, durum,
eklenen/düzeltilen davranış ve gerekiyorsa göç adımıyla yazılır. Geliştirme
kaydı yayımlanmış sürüm gibi gösterilmez; geçmiş kayıtlar silinmez.

Site kaynakları, statik dosyaları veya dağıtım betikleri değişince:

1. `docs/surumler.md` içindeki güncel tarihli kayda değişikliği ekle.
2. `scripts/belgeleri-uret.sh` ile sayfaları ve aynı origin'deki ham kaynağı üret.
3. `python3 dogfood/zeedili-com/scripts/surum-notlarini-denetle.py --yaz --kayit "17 Ekim 2026 — Geliştirme güncellemeleri"`
   ile incelenen kayıt/kaynak eşleşmesini yenile (yeni günde yeni başlık kullan).
4. `DIL_BIN=<dil> bash scripts/dogrula.sh` çalıştır. Dağıtım bu kapıyı
   zorunlu çağırır; içerik veya kaynak hash'i bayatsa dağıtım durur.
5. Dağıtım betikleri değiştiyse `python3 scripts/tests/zeedili-dagitim-test.py`
   (depo kökünden) geçmelidir.
6. `scripts/dagit.sh --kuru <host>` ile sunucu önkoşullarını salt okur denetle,
   ardından `scripts/dagit.sh <host>` ile dağıt (bkz. [Dağıtım](#dağıtım)).

Bu kapı site ağacının kaydını denetler; dilin tüm değişikliklerinin editoryal
olarak eksiksiz anlatıldığını kanıtlamaz. Compiler değişikliklerinde kök
AGENTS.md dokümantasyon kapısı ve insan incelemesi ayrıca zorunludur.
