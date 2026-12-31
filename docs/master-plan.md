TÜRKÇE PROGRAMLAMA DİLİ

14 Aralık 2026'da [v1.0.0-rc.5](surumler.md) yayımlandı. Üç platformun
kurulum tatbikatında altı ikili yayımlanan dosyalarla eşleşti.
[Yayın kaydı](fuzz-rc.md) testlerin ilk iki denemesini, tek iş parçacığıyla
geçen tam koşuyu ve yerel macOS derlemesinin kimlik farkını gösterir.
K-476 test yalıtımı bu etiketin ardından geldi. [Kararlı V1 kanıtları](kararli-v1-kanitlari.md)
ön sürümle son kaynak arasındaki ayrımı gösterir. K-477–K-489 kapsamında
oturum, cihaz, göç, sistem hizmeti ve yayın denetimleri güçlendirildi.
[İki systemd örneği](../adr/193-isletim-sistemi-izolasyonu.md) Ubuntu üzerinde geçti.
`0102f076` için 27 macOS ve dört Linux testi tek tek doğrulandı.
Bu kaynaktaki ilk Linux HTTP hatasının nedeni açık. Windows sonucu toplu kayıttır.
`51266b8a` üzerinde [37/37 ortam testi](p36-ignored-kampanyasi-20261214.md)
geçti. [rc.5 Windows provalarında](urunlesme-p29-cihaz-kabul.md) Nano Server
ve Server Core bağımsız çalıştı. [Gizlilik taraması](../adr/087-acik-depo-urun-gizliligi.md)
satır tekrarlarını aynı politika kapsamında işler.
15 Aralık'ta K-490–K-493 ile [oturum sayımı](usability-kiti.md)
ve [sürüm adımları](surum-runbook.md) sınandı. Oturum sayımı yalnız
sentetik formları kapsadı. [K-493](urunlesme-p08-kabul-20261019.md)
ile iki aday arasında Defter kayıtları korundu ve üç PostgreSQL yedeği
ayrı veritabanlarına geri yüklendi.
[K-494](kararli-v1-kanitlari.md) ile 10 öğrenci ve 5 profesyonel
oturumu ile fiziksel Windows kabulü yalnız kararlı v1.0.0 için
yayın koşullarından çıkarıldı. [K-502–K-504](kararli-v1-kanitlari.md)
ile asgari hedefler Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10
22H2 x64 masaüstü olarak kaydedildi. Yalnız v1.0.0 için bağımsız güvenlik
ve kriptografi incelemeleri, GB-109 ve GB-131 kapanışı, ürün ve sağlayıcı
kabulleri de yayın önkoşullarından çıkarıldı. Açık riskler izleniyor.
`3cc3a95c` beta kaynağında macOS kurulumu ve iki anonim projede
PostgreSQL yedeğinden geri dönüş geçti. Nihai kaynak denetimleri ve
kararlı paketlerin doğrulanması bekleniyor.
[K-499](urunlesme-p28-k481.md) ile v1.0.0 için K-333 sonrasında
yeni dört haftalık süre aranmaz. K-500 ile kaynak sürümü 1.0.0 oldu.
Etiketsiz derleme `beta` kanalında. İlk kararlı sürüm [v1.0.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.5)
22 Aralık 2026'da yayımlandı (K-525); [v1.1.0](https://github.com/merbay-erp/zee/releases/tag/v1.1.0) 24 Aralık 2026'da
(K-555), [v1.2.0](https://github.com/merbay-erp/zee/releases/tag/v1.2.0) 25 Aralık 2026'da
(K-576), [v1.2.1](https://github.com/merbay-erp/zee/releases/tag/v1.2.1) 26 Aralık 2026'da
(K-585), [v1.3.0](https://github.com/merbay-erp/zee/releases/tag/v1.3.0) 27 Aralık 2026'da
izledi (K-592). Açık kabuller izlenmeye devam ediyor.

17 Aralık'ta [K-509](yayin-kabulu.md) ile araç zinciri ve Unix kurulum
denetimlerinin Bash 3.2'de hatayı sonraki komuta taşımadan durduğu
yerel olarak doğrulandı. 18 Aralık'ta 20 kurulum senaryosu aynı
denetime eklendi. Kararlı etiket ve yayın engelli.

16 Aralık'ta [K-508](yayin-kabulu.md) ile master kabulü ve RC
anahtar geçmişi etiket iznine bağlandı. Yalnız aynı kaynağın özgün
kümesi, taze sahip kararı ve doğrulanmış makbuzla yayımlanabilir.
Kesinti ve çakışmalar yalıtılmış olarak sınandı. 17 Aralık'ta
değişmez yayınlar açıldı ve [PR #224 denetimi](k508-master.md) geçti.
İlk RC imzacısı kayda girdi. Yeni kaynak için ayrı kabul gerekiyor.
GB-231 ve P30 açık kalıyor.

16 Aralık'ta [K-507](yayin-kabulu.md) ile kararlı paket üretimi ve
herkese açık yayın ayrıldı. Proje sahibi önce etiketlenecek kaynağı,
ardından P29 kapsamında üç sistemde denenen paket kümesini onaylar.
GitHub korumaları yönetici erişimiyle ve ayrı uygulamayla
[Actions üzerinde](https://github.com/merbay-erp/zee/actions/runs/49747716193)
doğrulandı. Son kaynağın RC kabulü ve paketlere bağlı raporlar
bekleniyor. [Yayın engelli](kararli-v1-kanitlari.md).
Önceki bir kaynağın kabulü yeni adaya taşınmaz.

K-496 ile [Windows 10 22H2 x64 istemci denemesi](urunlesme-p29-cihaz-kabul.md)
tanımlandı. Windows'ta imzalı rc.5 ikilileri doğrudan çalıştı.
K-505 ile PowerShell betik ilkesinin ilk kurulumu engellediği doğrulandı.
[K-506](urunlesme-p29-windows-10-20261215.json) ile lisanslı Windows 10
sanal makinesinde imzalı rc.5 ve düzeltilmiş `kur.ps1` kullanılarak
kurulum, program, CLI, LSP ve temiz kaldırma doğrulandı. Kurucu yalnız
doğrulanmış hazırlık kopyasındaki `ReadOnly` özelliğini kaldırıyor.
Deneme için kullanıcı onayıyla `RemoteSigned` uygulandı ve ardından
`Restricted` geri yüklendi. Düzeltme henüz yayımlanmadı. Proje sahibi
15 Aralık 2026'da P29 için yalnız ağa bağlı bu sanal makinede boş geçici
dizinle sınanan imzalı rc.5 ikilileri ve düzeltilmiş kurucuya ait ortam
kaydını kabul etti. Bu karar nihai paketleri kapsamıyor.

Ubuntu 24.04.5 denemesi geçti.
[K-501](urunlesme-p29-cihaz-kabul.md) ile aynı adayın Unix paketleri
Ubuntu 24.04 ve macOS 15.8.3 üzerinde CI'da da doğrulandı.
[Kurulum ve yayın araçları](surum-runbook.md) aynı ikililer için beş
ortamın kanıtını ve üç son arşivin içeriğini denetler.

[K-497](oncelikli-backlog.md) rc.5'teki aralıklı IMAP APPEND ve SMTP
DATA yanıt sorunlarını izler. Boyut sınırı iki turda doğru uygulandı.
Zaman aşımı ve bağlantının kapanması henüz açıklanmadı.

14 Aralık 2026'da `5f60c9b6` üzerinde
[37 ortam testinin tamamı](p36-ignored-kampanyasi-20261214.md)
geçti. Üç milyon satırlık IMAP örneği diğer istemciye de hizmet verdi.
[K-404 sonrası bellek ölçümü](soak.md) `9c3aa71f` kaynağında geçti.
Canlı ürünlerin yeni ikiliye geçişi ve sahadaki ölçümleri açık.

K-474 ile [faz matrisi](faz-test-matrisi.md) derleme dizinini koşu boyunca
ayırır. [K-345](semantic-regresyon-korpusu.md) işçi grubu testinde tek bir
sağlık yanıtının bütünlüğü ve her PID'nin benzersizliği sınanır. İlk rc.4
denemesinin nedeni için yeterli kayıt yoktur.

> `a57290f7a1c1fad07cda3f266b2a221f09aa6404` için [K-298 yerel kabulü](urunlesme-k298-kabul-20261016.md) dört stdio kohortunda gözlemsel p95 200 ms hedefini, macOS teslim/kurulum, ordinary UTF-16 ve dar IDE işlev kabulünü kaydeder. Aynı SHA'da ikinci RSS ve dört ASan/Miri3/tam RC kapısı geçti; K-298 dar kabulü kapalı, P19 kısmi kalır. Belge takip commit’i gerçek dış son kapı makbuzuna bağlıdır. [S4](urunlesme-s4-kabul-20261015.md) ve [S3](urunlesme-s3-kabul-20261015.md) kendi kaynaklarında tarihseldir; ürün, insan, fiziksel platform ve yayın kapıları açıktır.

K-299 kabul koşucusu bakımının dar durumu: **dar kaynak/native/arşiv kapsamı kapalı; toplu commit öncesi son belge kapısı gerekli**.
Kaynak `8178920e03fed782a817d1864b8280fcb80812a3`: temiz C2 native2 iki Cargo sahibiyle geçti: signed PDF9 ve service-fault2; alt vakalar Cargo owner sayısına eklenmez; C2 öncesi gate4: 13 adım geçti; tam faz 998/1023 geçti, 0 başarısız, 25 atlanan
[GB-111 ve dar kapsam](kabul-kosuculari-yasam-dongusu-20261016.md): kapalı; toplu commit öncesi son belge kapısı gerekli.
Üretim compiler/host kapasitesi değişmez; K-298 kaynak S üzerindeki
RC/soak/IDE/stdio kanıtı yeni kaynak kimliğine taşınmaz.

K-300 mixed-revision koşucusunun **dar kaynak/native kabulü ve GB-112 kapalı**.
Hazırlık13, C3 öncesi kaynak kapısı13/tam faz998/0/25 ve temiz C3
`549dbe66a775db17875b47c67948245a6a8fbf60` üzerinde native9/dört dalga/160
HTTP200 geçti; özgün owner exit0/reaped, kaynak ve ikili kimliği korundu.
Son11 belge kapısının geçmesi takip commit'inin önkoşuludur.
[Dar correctness kapsamı](mixed-revision-wave.md) üretim davranışını
değiştirmez; genel P14/ürün/platform/SLA kısmi, eski RC/soak/IDE kabulleri
kendi kaynaklarında kalır.

K-302, temiz `e6322db` üzerinde mevcut TLS8/göç1 yerel kabulünü
tazeledi; genel P31/P36 ve ürün/uzak CI sınırları [raporda](urunlesme-k298-kabul-20261016.md).

K-303, temiz `47812bf` üzerinde mevcut pool sahibini 1/0/0 ve 16 metrik
anlık görüntüsüyle doğruladı; tek timeout ve normal PG kapanışı geçti.
K-302 farklı kaynaktadır; sonuçlar birleştirilmez, native metrik tüketicisinin
sekiz vakası bu dilime dahil değildir. Son 11 belge/güvenlik kapısının
geçmesi kayıt commit’inin önkoşuludur; [kapsam ve makbuzlar](urunlesme-k298-kabul-20261016.md).

K-304 ve GB-113 dar kaynak/native kapsamıyla kapalı: hazırlık22, kaynak
kapısı15 ve temiz direct native4 geçti; ayrı dene/source-coverage ve genel
P22/P36 açık. [Kit sınırı](owned-web-test-kiti.md), [makbuzlar](urunlesme-k298-kabul-20261016.md).

K-306 / GB-115 dar kapsamda kapalı: tarihsel temiz C12 `7d5e4b0` kaynak ve 12 tarihsel + 5 yeni komutla kaynak doğrulaması kayıtlı; kontrollü modeller ve iki inert prob geçti. Fresh yeni kaynakta iki mevcut Cargo sahibi üzerinden dispatcher4 ve HTTP7 geçti; 102 komutluk bootstrap48/build18/dispatcher18/HTTP18 zinciri ve özgün owner kapanışı doğrulandı. Yeni kaynak tam15 kapısı geçti (1136,782 sn); gerçek tam faz 998/1023 geçti, 0 başarısız, 25 ignored. C12 12 tarihsel + 5 yeniden komut birleşimi bu yeni tam15 sonuçtan ayrıdır. Temiz kaynak commit’i 42ca6817c010e97cb6dd5ff73cb7f7cd970984aa, tree 5585785367353af22dd35b539b50ce4233dbbac2; kaynakgate4 tested overlay ve sourcecommit3/özgün owner makbuzları eşleşti, kaynak341 pini ve production175 sınırı korundu. K-306/GB-115 dar kapanışı yalnız bu exact belge kümesinin son11 kapısı ve tested-overlay temiz kayıt commit’i makbuzlarıyla geçerlidir: E/k306-final-gates-1/PROOF.json, E/k306-final-gates-controller-1.json, E/k306-final-commit-1.json ve E/k306-final-commit-controller-1.json. Bu metin kendi başına kapı veya commit kanıtı değildir. [Kanıt ve açık sınırlar](urunlesme-k298-kabul-20261016.md).

K-305 ve GB-114 dar negatif-harness/bridge kapsamıyla kapalı: hazırlık15,
kaynak kapısı15 ve temiz `40788a3d0a9f0d43083130bb0f062871861787db` üzerinde ayrı bridge Cargo1 ile
unit kaynak kapsamı (ürün paydası14), native4 ve altı negatif geçti.
Özgün Popen/WNOWAIT süreç sahipliği ve boş worker/PG/komut grubu makbuzları doğrulandı; dış owner exit0/reaped. Her PG child için bağımsız normal SIGINT/exit veya private runtime dizini kaldırma gözlemi ileri sürülmez; 205 kaynak ve 17 runtime pini korundu Son 11 belge/güvenlik kapısı kayıt commit önkoşuludur; gerçek sonuç E/k305-final-gates-1/PROOF.json ve E/k305-final-gates-controller-1.json ile izlenir. Bu metin kapı sonucu yerine geçmez.
Unit/worker kapsamları ayrı, P22/P36 ve ürün/platform kısmi kalır; S3/C8 veya
RC/soak/IDE sonucu yeni kaynağa taşınmaz.
[Koşucu sınırı](dene-native-web-koprusu.md), [rapor](urunlesme-k298-kabul-20261016.md).

K-301 worker kesilme testinin dar doğruluk işi tamamlandı: V3 gerçek worker3
koşusu tek Cargo sahibi 1/0/0, wrapper doğrulaması 25/0/0 ve özgün controller
exit0/reap ile geçti. Normal `web-oturumu`/CSRF GET/çerez/form POST akışı ve
`eylem` kullanılır; CSRF atlanmaz. Ayrı mock10/20, gerçek HTTP/CSRF yardımcısı
kabulü sayılmaz; yardımcı worker3'te sınandı. İlk GET fixture'ının T045 reddi
ve worker1 başarısızlığı, ikinci koşunun yalnız inflight hatası (25 test/1 hata)
korunur. İkincide assertion ayrıntısı yoktur; eksik CSRF/çerez kaynak
incelemesidir, HTTP403 ölçümü değildir. Son 11 belge/güvenlik kapısının
geçmesi kayıt commit'inin önkoşuludur. Üretim davranışı, mevcut25 test/tek
Cargo sahibi ve genel P34/drain/fault sınırları korunur. Yeni kullanıcı
girdisi gerekmez; [worker rehberi](worker-supervisor.md) kapsamı taşır.

Uçtan Uca Master Proje Dokümanı
Dil • Derleyici • Runtime • Standart Kütüphane • Paket Ekosistemi • Tooling • Eğitim
“Türkçe düşün. Türkçe yaz. Makine kesin olarak anlasın.”
Sürüm: 1.0    |    Tarih: 31 Ağustos 2026    |    Çalışma adı: Belirlenecek    |    Geçici uzantı: .dil
Vizyon: İlkokuldaki bir çocuğun başlayabileceği, profesyonelin bırakmak zorunda kalmayacağı Türkçe genel amaçlı programlama dili.

# 1. Yönetici özeti
Bu proje İngilizce programlama dillerinin anahtar kelimelerini Türkçeye çeviren bir katman değil; Türkçenin doğal akışına göre tasarlanmış deterministik bir programlama dili ve onun eksiksiz ekosistemidir. Ekosistem; derleyici, runtime, standart kütüphane, paket yöneticisi ve registry, formatter, test sistemi, LSP, debugger, dokümantasyon üreticisi, web playground, editör eklentileri ve eğitim materyallerini kapsar.
Temel amaç İngilizce ve sembol bariyerini azaltırken profesyonel gücü korumaktır. Kullanıcı temel programlarda süslü parantez, noktalı virgül, &&, ||, != gibi işaretlerle başlamak zorunda kalmamalı; girinti ve kontrollü Türkçe kalıplarla kod yazmalıdır. Dil bir çocuk oyuncağı değil, çocukların da kullanabileceği ciddi bir genel amaçlı dil olacaktır.
Dil AI ile yorumlanmayacaktır. AI kod üretebilir, açıklayabilir veya hata çözümüne yardım edebilir; programın anlamını yalnız lexer, parser, type checker ve compiler belirler. Uzun vadeli sembolik hedef self-hosting’dir: derleyicinin önemli bölümünün kendi Türkçe kaynak kodundan kendisini derleyebilmesi.
# 2. Manifesto ve değişmez ilkeler
Türkçe-first: İngilizce anahtar kelime zorunluluğu yok.
Çeviri dili değil: if→eğer, function→fonksiyon makyajıyla yetinilmeyecek.
Deterministik: aynı geçerli kaynak tek AST ve tek semantik anlam üretir.
AI semantiğin parçası değildir; compiler hiçbir cümleyi tahmin etmez.
Noktalama minimum, belirsizlik sıfırdır; girinti blok yapısını belirler.
Statik tür güvenliği + yerel tür çıkarımı birlikte kullanılır.
Null-safety, kaynak güvenliği ve structured concurrency güvenli varsayımlardır.
Hata mesajları Türkçe, öğretici ve eyleme dönüktür.
Çocuk dostudur ama oyuncak değildir.
Cloud, LLM veya tek ticari sağlayıcı zorunlu değildir; offline toolchain mümkündür.
Tooling ürünün parçasıdır: formatter, LSP, test, paket, docs, debugger.
Çekirdek küçük ve kararlı; kütüphane katmanı daha hızlı evrilir.
Self-hosting uzun vadeli bağımsızlık hedefidir.
# 3. Hedef kullanıcılar ve başarı ölçütleri
8–14 yaş: dakikalar içinde ilk çalışan program; oyun, robot veya sensör projesi.
Lise/üniversite: algoritma, veri yapıları, dosya, ağ, test ve hata yönetimi.
Profesyonel: production servis, CLI, IoT, FFI, concurrency ve güçlü tooling.
Eğitimci: offline sınıf kurulumu, ders setleri, güvenli sandbox ve örnek projeler.
Ekosistem geliştiricisi: paket, kütüphane, araç ve platform adaptörü.
Başarı hedefleri: ilk kurulumdan Merhaba Dünya’ya 10 dakikadan kısa süre; başlangıç örneklerinin en az %90’ında gereksiz noktalama olmaması; kullanıcıya dönük compiler hata mesajlarının tamamının Türkçe olması; Windows/macOS/Linux resmi toolchain; x86-64 ve ARM64 Tier-1; ilk kararlı sürümde en az 100 örnek ve 20 eğitim projesi.
# 4. Kontrollü Türkçe ve dilbilim sınırı
Türkçe sondan eklemeli ve yüklem-sonlu bir dildir. Tasarım İngilizce fiil-önce API kalıplarını kopyalamak yerine nesne→eylem akışını kullanacaktır. Buna rağmen v1 tam serbest doğal dil olmayacaktır; kontrollü Türkçe kullanılacaktır. Böylece okunabilirlik korunurken parser deterministik kalır.
NFC Unicode normalizasyonu.
ç, ğ, ı, İ, ö, ş, ü tanımlayıcılarda doğal destek.
Büyük/küçük harf davranışı spesifikasyonda kesin tanımlanır.
Homoglyph/confusable tanımlayıcılar için compiler uyarısı.
İyelik ve hal eklerinin desteklenen biçimleri grammar’da açıkça tanımlanır.
Morfolojik serbestlik heuristic ile değil sürümlemeli grammar ile genişler.
Stage 0 bu sözü K-089/RFC-0018/spec-13 ile `zee-tr-1` profiline bağladı:
ek tablosu, iki katman sınırı ve kanonik çözüm↔üretim snapshot/property
korpusuyla sabittir; K-122 semantic SHA-256 kaydı ve Git-tarih koruğuyla aynı
kimlik altında değişikliği kapatır. Proje bildirimi ve kilit dosyası profil
kimliğini taşır. K-123 profil tablosu ile çözüm/üretim kararlarını kök JSON
Schema ve Rust'tan bağımsız conformance verisi olarak yayımlar.
# 5. Grammar discovery yöntemi
Grammar masa başında tek seferde dondurulmayacaktır. Önce 30 adet golden-source program yazılacak; syntax bu gerçek kullanım örneklerinden çıkarılacaktır. Her syntax değişikliği bu corpus üzerinde regression testine girecektir.
Merhaba Dünya
Hesap makinesi
Not ortalaması
Sayı tahmini
Dosya okuyucu
CSV analiz
HTTP istemcisi
Mini web sunucusu
PostgreSQL/SQLite örneği
CLI aracı
ESP32 LED/sensör
Basit 2D oyun
JSON API
Paralel görev
Paket oluşturma
Test yazma
# 6. Sözdizimi taslakları
"Dünyaya merhaba" yaz
isim "Ayşe" olsun
yaş 10 olsun

yaş 8 veya daha büyükse
    isim ile " programlamaya başlayabilir" yaz
değilse
    "Biraz daha oyun zamanı" yaz
10 kez tekrarla
    "Merhaba" yaz
1 den 100 e kadar her sayı için
    sayı çiftse
        sayıyı yaz
işlem ortalamayı hesapla
    sayıları al
    toplam 0 olsun

    her sayı için
        toplamı sayıyla artır

    sonucu toplamı sayıların adedine böl
    sonucu döndür
8080 kapısında sunucu başlat

GET "/durum" adresine istek geldiğinde
    "çalışıyor" yanıtını gönder

Stage 0'da gerçek soket yalnız `dil çalıştır --deneysel-web ...` açık izniyle
localhost eğitim/prototipi için kurulur (K-082). K-087 yöntemli rota, uygulama
eylemi, etki denetimi ve yerel transaction/savepoint sözleşmesini kapattı.
K-400/ADR-176 bu sınırı üretim sözleşmesine çevirdi: deneysel kip yalnız
loopback Host'una yanıt verir (DNS rebinding'e karşı 421), systemd soket devri
almaz; internete açık tek yol `--web-proxy` worker/proxy profilidir (spec/12 §5a).
K-088 production oturum/çerez/CSRF ve loopback HTTPS reverse-proxy profilini
kapattı (RFC-0017, spec/12). K-137/ADR-034 kalıcı ortak oturum/rate-limit
deposunu, güvenilir proxy istemci kimliğini ve tek-worker/N süreç modelini
ekledi. K-185/ADR-076 gerçek Zee ERP ihtiyacıyla doğrulanmış kullanıcı ve rolü
yalnız rota kapsamındaki `oturum` sözlüğüne açtı; istemci girdisi ve oturum
sırları bu sınırın dışındadır. K-188/ADR-079 aynı gerçek ürünün güvenlik yaşam
döngüsü için kullanıcı oturumlarını sır taşımayan özet kimlikle listeleme ve
ortak depoda tekil iptal yüzeyini ekledi; ham bearer/CSRF açılmadı ve syntax
freeze yeniden başladı. K-404/GB-225 ürün H için toplu iptali ve girişin
ortak kilitte kullanıcı nesliyle doğrulanmasını ekledi. İki işçi her iki
sırada sınandı. [Ürün geçişi](web-production-profili.md), bağımsız parola
tablosuyla uzlaştırma ve gerçek ZeeMail kabulü açık. K-330/ADR-158 gerçek mini ERP (ürün G) talebiyle
kimlikli oturum ömrünü proje bildirimine (300 sn–30 gün) ve isteğe bağlı kayar
yenilemeye açtı; 30 günlük mutlak tavan, anonim oturumun mutlaklığı ve sunucu
tarafı çıkış korunur. K-335/ADR-160 zee-cekirdek W3 talebiyle sabit
`no-store`un tek dar istisnasını açtı: oturumsuz GET/HEAD rotası
`herkese açık önbelleklenebilir N saniye` (1–86400) ile Set-Cookie'siz 200
yanıtında `public, max-age=0, s-maxage=N` alır; oturum/CSRF/çerez kullanımı
T057, diğer yöntem T056'dır. `Vary`, ETag ve önbellek temizleme açık
sınırdır. Secret dağıtımı, çok-hostlu backend ve idempotency ayrı deployment/RFC
kapılarıdır.

**K-376 UDP eki (ürün J).** [RFC-0054](../rfcs/0054-adli-udp-datagramlari.md)
ile adlı UDP dinleyicisinde paket başına görev, tam yük ve gönderen
bilgisi, o gönderene tek yanıt gerçekleşti. TCP ve UDP ayrı adlarla
aynı kapıyı kullanabilir. DTLS, giden UDP, hız kotası ve ürünün
uçtan uca kabulü açıktır.

Genel ağ sunucusu yetkinliği (IPv4/IPv6 dinleyici, bağlantı ve bayt akışı,
sunucu TLS'i, binlerce uzun oturum için engellemeyen IO, DNS MX/TXT, imza
intrinsic'leri) **açık iştir**: bugün Zee yalnız devralınmış loopback HTTP
dinleyicisi arkasında rota yazar. K-354/[RFC-0039](../rfcs/0039-ag-sunucusu-yetkinligi.md)
taslağı katmanları, FD devri sözleşmesini ve kabul ölçütlerini bağlar; core
freeze altında uygulanmaz, V1 sözü değildir. **Gerçekleşen dilimler Aşama
A1 (K-376, ADR-162) ve A2a'dır (K-381, ADR-165):** `proje.dil` `dinleyiciler`
bildirimiyle systemd soketleri adla (sıra varsayımsız) devralınır,
aile/adres/kapı/V6ONLY doğrulanır; `"<ad>" dinleyicisinde bağlantı
geldiğinde` bloğu bağlantı kabul eder, CRLF satırı okur/yazar (çıplak CR/LF,
uzun satır, kodlama reddi), eşzamanlı oturumlar tek iş parçacıklı bağlantı
scheduler'ında `poll(2)` ile ilerler; bağlantı/uzak adres sınırı ve kibar
ret, mutlak okuma süresi, isteğe bağlı `bağlantı_yazma_süresi` ile TCP ve
TLS çıkışında ilerleme denetimi (K-471, GB-224), 64 KiB geri basınç, SIGTERM boşaltması;
`NOTIFY_SOCKET` varsa `READY=1`/`STOPPING=1`; ayrıcalıksız `~@privileged`
sandbox'ta çalışır (gerçek systemd 255 ölçümü, CI adımı). A2b ile sunucu
TLS'i: implicit TLS dinleyicileri ve STARTTLS (enjeksiyon reddi, TLS
1.2/1.3 AEAD, kimlik credential'dan). A2c (K-384) ile SMTP `DATA` gövdesi
ve IMAP literal'i belleğe alınmadan `0600` geçici dosyaya akar (yalnız
birebir CRLF.CRLF, smuggling reddi, `bağlantı_blok_sınırı`), satır sonusuz
yazma, bayt-kesin okuma, dosyadan bağlantıya aktarım ve IDLE için kısa
süreli okuma vardır. A2d (K-396, ADR-172) ile dosya RFC 2045 base64
satırları olarak (T = e + 2·⌈e/76⌉) ve kodlanmış çıktı aralığıyla belleğe
alınmadan bağlantıya akar (IMAP `BODY[n]`, `BODY[n]<o.n>`; kaynak en çok 32 MiB). Aynı satırlar K-408 (ADR-172 eki) ile bir dosyanın sonuna da akışla ve atomik eklenir; ekli giden iletinin gövdesi tek dosyada kurulup DKIM `bh=` o dosyadan alınır. K-388 ile bağlantı görevinin çalışma bütçesi her
protokol birimi sınırında (girdi tüketen ya da süresini dolduran okuma
dönüşü) yenilenir; uzun IDLE oturumu C024'e yürümez, tek birimde 64 MiB
zarfı aynen geçerlidir. K-393 (ADR-171) ile zarf düşen değerin payını iade
eder; C024 artık iş miktarını değil canlı saklanan değerleri sınırlar. K-430
(ZM-F057) ile başarılı blok birimi taban 10 M adıma ek olarak alınan bayt
başına 1024 adım alır; saf Zee QP/base64 çözümü büyük iletide C023'e
düşmez, bütçe blok sınırıyla tavanlı kalır. Bağlantılar arası uyandırma ve diğer katmanlar
açıktır.

Standart takvim/kişi istemcileri için CalDAV/CardDAV yüzeyi (WebDAV
yöntemleri, kapalı istek başlığı okuma listesi, XML/iCalendar/vCard yanıt
türleri ve ETag, güvenli XML gövdesi, uygulama parolasıyla çerezsiz Basic ve
dar CSRF muafiyeti, well-known keşif) **açık iştir**; mevcut HTTP adaptörü
içinde kalır, yeni dinleyici istemez. K-364/[RFC-0040](../rfcs/0040-webdav-caldav-carddav-adaptoru.md)
taslağı katmanları ve kabul ölçütlerini bağlar; core freeze altında
uygulanmaz, V1 sözü değildir. Ürün H'nin A/B/C/E/F ret reproducer'ları
26 Kasım 2026'dan beri dogfood korpusundadır; alt RFC kararı beklemededir.

Web arayüzünde ek indirme, JS'siz yükleme ve genişletilmiş SMTP ek türleri
K-378 ile `dogfood-change` olarak açılıyor ([RFC-0041](../rfcs/0041-ikili-yanit-ve-ek-akisi.md)
kabul, ADR-163). **Gerçekleşen:** katman A — rotadan kayıtlı türle
`attachment` dosya yanıtı (kapalı `icerik_turu` kaydı RFC-0040 katman C ile
tek model; sandbox CSP, 32 MiB (K-401; önce 16 MiB), K-372 bütçesi). Katman B — proje bildirimiyle
açılan JS'siz `multipart/form-data` tek dosya yüklemesi (CSRF dosya baytından
önce, spec/26 `.parca` modeli). Katman C — proje bildirimli SMTP ek türleri
(`e_posta_ek_türleri`, makro/yürütülebilir yapısal yasak, imza/UTF-8,
ölçülebilir yerel ret). K-385 (ADR-163 eki) e-posta istemcisi
yapılandırma XML'i ve Apple profili için `application/xml` ile
`application/x-apple-aspen-config` türlerini yalnız web dosya sınıfına
ekledi. K-406 (ADR-163 eki, ZM-F048) bellekteki metni aynı kaydın metin
satırlarıyla (`text/plain`, `text/csv`, `text/calendar`, `application/xml`)
`… metnini "<tür>" türünde gönder` cümlesiyle 200 yanıtı yaptı (dosya
yanıtının güvenlik başlıkları, ek yok, gövde bayt bayt). RFC-0047 dilim A
([ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md), K-364) durumlu
kardeşini (`… türünde 207 durumuyla gönder`, kapalı dokuz durum),
`text/vcard`, her rotada 405 + `Allow` ve kayıt dışı yönteme 501'i ekledi;
dilim B `yeni uygulama parolası` ve kimlikli HMAC anahtarlarını
(`uygulama_parolası_anahtarları`) ekledi; dilim C `dav istemcisi gerekli`
sınıfını (PROPFIND/REPORT, çerezsiz Basic, kovalar, CSRF muafiyeti, ayrı
DAV origin'i, OPTIONS) açtı; dilim D başlık okumayı, ham DAV gövdesini ve
ETag'i ekledi. K-364 ZM-ZEE-04 ekiyle MKCALENDAR, MKCOL, PROPPATCH ve
zamanlama POST'u `tam` kapsamıyla çalışır. [Ürün örneği](../dogfood/urun-h/korpus/zm-zee-04-dav-yazma.dil)
sahibi doğrular. Kalıcı koleksiyonlar, davet teslimi ve istemci kabulü
üründe açıktır. K-391 ([ADR-168](../adr/168-istek-boyut-sinirlari-ve-govde-asimi.md)
Dilim 1, ZM-F037) multipart metin alanlarını sıradan form alanı yaptı
(dosyasız form, metin toplamı 64 KiB) ve `gövde_aşımı_rotası` ile gövde
boyutu 413'ünü salt okuma GET sayfasına bağladı. **Açık:** `inline`/Range/ETag
sonrası; kimlikli DAV için CSRF muafiyeti (RFC-0040 #5(c); RFC-0047 dilim C ile kapandı;
Outlook POX'un kimliksiz yarısı K-405/ADR-179 `herkese açık makine uç noktası` ile kapandı);
`sandbox allow-downloads`. K-391 Dilim 2 rota bazlı gövde sınırını
(`geniş_gövde_*`, ≤ 1 MiB), alınan bayta orantılı multipart okuma bütçesini
ve `veritabanı_parametre_sınırı`nı (≤ 4 MiB, toplam 6 400 KiB) ekledi;
hermetik adaptörde bu bütçeler açıktır. V1 sözü değildir.

**Açık · [K-495](oncelikli-backlog.md) · ZM-ZEE-03.** Ürün H, JMAP
ve Blob aktarımı için ayrı bir HTTPS kökeninde, çerez kullanmadan uygulama
parolasıyla doğrulanan GET ve POST rotaları istiyor. Sabit ve önekli
yollar, 1 MiB'a kadar JSON ve 25 MiB'a kadar akışlı ikili yükleme
gerekiyor. [DAV zamanlama POST'u](../rfcs/0047-dav-istemci-rotasi-ilk-dilim.md)
bu ihtiyacı karşılamıyor. Bu kayıt planlama içindir. v1.0.0 için yeni
bir koşul veya dil desteği taahhüdü getirmez.

**Açık · [K-498](oncelikli-backlog.md) · ZM-419.** Ürün H, CalDAV
rotalarında `If-Schedule-Tag-Match` ve `Schedule-Reply` okumak, GET ve
PUT yanıtlarında `ETag` değerinden bağımsız `Schedule-Tag` yazmak istiyor.
K-498'in ilk dilimi bu üç başlığı geliştirme hattında açtı; yayımlanmış
sürümlerde yoktur. Ürünün HTTP kabulü, MOVE ve COPY
hedeflerinin doğrulanması ve otomatik zamanlama desteğinin OPTIONS ile
duyurulması açık. Bu değerlendirme v1.0.0 için yeni bir koşul veya
çekirdek desteği taahhüdü getirmez.

K-473 ile tek bağlantı görevinde `Baytlar` üzerinden tam okuma ve ham
yazma, dosyada 1 MiB pencere ve atomik yeni hedef uygulandı.
[ZeeMail küçültmesi](../dogfood/urun-h/imap-ham-baytlar/ana.dil) gerçek
TCP ve TLS üzerinde geçici dosya açmadan çalışır. Ürünün kendi deposunda
geçiş ve performans ölçümü halen açıktır.

K-588 ile `Kayan32` ve `Kayan64` geliştirme hattında açıldı
([spec/32](../spec/32-ikilik-kayan-nokta.md)). Tipli diziler, matematik
işlevleri ve üreteç (RFC-0055 Dilim B ve sonrası) başlamadı.

Giden teslimin ağ tarafı **gerçekleşti**: K-397
([ADR-173](../adr/173-giden-tcp-ve-istemci-starttls.md),
[RFC-0044](../rfcs/0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md)
B4a) ile `"<ana>:<kapı>" adresine bağlanmayı dene` `ağ_hedefleri`
`tcp://` tam hedefine ya da yalnız 25 kapısında `tcp://*:25` jokerine (yalnız
public IP, tek çözümleme, denetlenen IP'ye sabitleme) giden TCP açar; A2/A2c
bağlantı kalıpları bu bağlantıda çalışır. `bağlantıda TLS istemcisi
başlatmayı dene "<ad>" ile` rustls istemci STARTTLS'idir; PKIX sonucu açık
alan, SPKI/sertifika özetleri DANE için. B4c'de [DANE-TA örneği](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil)
yalnız istenen MX adına geçerli yol kurulan CA'ların özetlerini kullanır.
Bunu yerel STARTTLS sınaması doğrular (GB-223). MTA-STS ilkesi `https://mta-sts.*`
ile mevcut HTTP istemcisinden. MX → IP yolu K-390 B1a çözücüsüdür; IP
değişmeziyle bağlanma ikinci ad çözümü yapmaz. K-428 (ZM-F056) ile yanıt
beklerken geri basınçta kalan TLS kaydı ve giden tampon boşalır; yüksek
gecikmeli MX'e büyük DATA gövdesi artık kilitlenmez. Giden DKIM imzası da
**gerçekleşti** (K-397 Dilim 2, [ADR-174](../adr/174-dkim-imza-ilkeli.md)):
`dkim_anahtarları` credential anahtarı ve imza kâhini önlemiyle
`imzalamayı dene`. **Açık:** gerçek internette DANE/MTA-STS teslim ve
`dkim=pass` kanıtı. K-390/K-397'de `MX yanıtını almayı dene` boş
yanıtta da durum, doğrulama ve kanonik adı aynı sorgudan verir. Eski
liste sorguları değişmedi. GB-219'daki STS kararı [yerel örnekte](../dogfood/urun-h/korpus/zm-r006-bos-mx.dil)
ve [Ürün H'nin gerçek teslim motorunda](kararli-v1-kanitlari.md) yerel
uçlarla sınandı (K-482). Açılışta yayımlanmış DKIM anahtarı denetimi K-413 ile
gerçekleşti; K-424 (ZM-F050) ile çok alanlı kurulum 128 anahtara kadar
bildirilir, TXT denetimi 16'lık eşzamanlı gruplarla yapılır. V1 sözü değildir.

Projeler arası paylaşılan veri kökü **gerçekleşti**: K-394
([ADR-170](../adr/170-paylasilan-veri-koku.md),
[RFC-0045](../rfcs/0045-paylasilan-veri-koku.md)) ile `proje.dil`
`veri_kökü` kökün mutlak yolunu taşıyan ortam/credential adını bildirir,
program `veri:` önekiyle adlandırır, okuma `veri-okuma` ve yazma
`veri-yazma` ister (P023). Kök/ara klasörler `O_NOFOLLOW` yürüyüşü ve ata
değişmeziyle, yaprak bağsız ve tek hard-link'li okunur; spec/08 iç okumaları
da bağ izlemez (`urun-h` ZM-F038, GB-168). K-422 ile yazımlar tek-bağ
kipindedir ve `fs.protected_hardlinks` okunamayan (Ubuntu 22.04) hizmet kökü
kullanabilir (ZM-F051, GB-189). K-425 ile farklı UID'li hizmetler setgid
paylaşılan dizinde öteki hizmetin 0644 bıraktığı yazma kilidini salt okuma
tanıtıcısıyla alır (ZM-F053, GB-196). **Açık:** veri kökünde dizin
listeleme, görsel küçültme, bağlantı blok dosyası, Windows. V1 sözü
değildir.

Bayt/kodlama/özet yüzeyinin ilk dilimi **gerçekleşti**: K-389
([ADR-167](../adr/167-dosya-kodlanmis-icerik-ve-bellek-ozeti.md),
[RFC-0043](../rfcs/0043-bayt-kodlama-ve-ozet-yuzeyi.md) Dilim 1) ile dosya
≤ 1 MiB aralıklarla katı UTF-8 ya da base64 `Metin` olarak okunur,
base64/quoted-printable içerik katı çözülüp no-clobber yeni dosyaya ya da
atomik eklemeyle (32 MiB hedef tavanı; K-395 öncesi 16 MiB) yazılır; `yol`/`sha256`/`bayt`
tutamağı RFC-0041 dosya yanıtına bağlanır; `metnin sha256 özeti` bellekte
özet verir; kodlama hatası C032, IO izi içeriksizdir (`urun-h` ZM-F034/
ZM-F024). Dilim 2 de **gerçekleşti** (K-402, ADR-167 eki, ZM-F023): saf
`utf8 bayt sayısı`, `base64 karşılığı`, katı tek satır `base64 çözümünü
almayı dene`, `kod noktası` ve `kod noktası harfini almayı dene`.
Bellek içi MIME gövdesi de **gerçekleşti** (K-432,
[RFC-0048](../rfcs/0048-bellek-ici-mime-govde-cozumu.md), ADR-167 eki,
ZM-F057 sonrası): satırlı `mime base64` ve `quoted_printable` çözümü
UTF-8/latin1/latin5/cp1254 kümesiyle `Sonuç<Metin>` verir,
`quoted_printable karşılığı` kodlar; 531 KB QP gövdenin kabulü saf Zee'de
~30 sn'den ~10 ms'ye indi. **Açık:** onarımlı UTF-8, başka kümeler ve RFC
2047 başlık çözümü (ürün kaydı yok); onaltılık ↔ metin/base64 ve base64url (ürün kanıtı yok), DNS ve posta kimlik doğrulama/teslim güvenliği
(loopback doğrulayıcı çözücüye MX/TXT/TLSA sorgusu ve DNSSEC durumu,
sürümlü PSL ile kurumsal alan, gelen SPF/DKIM/DMARC/ARC değerlendirmesi ve
sahte `Authentication-Results` temizliği, giden DKIM imzası ve anahtar
döndürme, MTA-STS/DANE/TLS-RPT ile zorunlu teslim TLS'i);
[RFC-0044](../rfcs/0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md)
B1–B4 aşamalarını, tehdit modellerini ve K-işi sırasını bağlar; aşamalar
core freeze altında ayrı `dogfood-change` ile açılır, V1 sözü değildir.
**Dil yüzeyi gerekmeden kapandı: B2a/B2c/B2d (27 Kasım 2026)** — ürün H
başlık ayrıştırma + sahte A-R temizliği, SPF ve DMARC'ı B1a/B1b ilkelleriyle
saf Zee'de çözdü; bu aşamalar için compiler yüzeyi açılmaz.
**Gerçekleşen: B1a (K-390, ADR-169)** — `dns` yetkinliği, yalnız loopback
`dns_çözücü` ve `dns_dnssec` (zorunlu kipte açılış AD sınaması);
`AD için MX|TXT|TLSA|adres kayıtlarını sorgulamayı dene` → kayıt başına
satırlı Sonuç, geçici hata C033; üretimde yeni crate olmadan kendi sınırlı
tel biçimi ayrıştırıcısı (hickory-proto yalnız kâhin, `dns_yaniti` fuzz
hedefi RC kapısında), önbelleksiz stub, IO izi. **Gerçekleşen: B1b + B2b
(K-390 ikinci dilimi, ADR-177)** — exact SHA-256'lı `kamu_son_ekleri` dosyası
ve `<ad> alanının kurumsal alanı`; DKIM doğrulama ilkeli (rsa-sha256 1024–4096,
ed25519-sha256; rsa-sha1 reddi; C034) rustls'in kilitli `ring`'iyle,
kanonikleştirme Zee'de (veri LF'si imza girdisinde CRLF; `dkim gövde özeti`
aynı kuralla `bh=`). **Açık:** B2a başlık ayrıştırıcısı ve A-R, B2c SPF, B2d DMARC, B2e ARC, B3,
B4.

# 7. Temel dil yüzeyi
Değer tanımı: “isim Ayşe olsun”.
Fonksiyon: “işlem”.
Sonuç: “döndür”.
Koşul: “… ise / değilse”.
Döngü: “tekrarla / her … için”.
Mantıksal: “doğru / yanlış”.
Null: mümkün olduğunca Seçenek türü; “boş” yalnız açık durumlarda.
Veri yapısı: “yapı”; OOP zorunlu paradigma olmayacak.
Modül: “modül” veya “birim”; kullanıcı testiyle karar.
Paket: “paket”; import için “kullan”.
Async: “eşzamanlı / bekle” ailesi.
# 8. Tür sistemi
Statik tür güvenliği ve yerel tür çıkarımı birlikte kullanılır. Yeni başlayan tür yazmak zorunda kalmaz; public API ve belirsiz durumlarda açık tür kullanılır.
Stage 0'da bu progressive disclosure K-083/K-086 ile kuruldu: `sayıyı al`
yerel başlangıçta çıkarımlı kalır; birim/paket yüzeyinde
`sayıyı Ondalık olarak al` + `Ondalık döndürür` (ya da `değer döndürmez`) tam
sözleşmedir. v1 public modeli bilinçli monomorfiktir; generic soyutlama ayrı
ADR/RFC işidir.
K-092 ile Ondalık tek keyfî hassasiyetli onluk türdür: tam işlemler kayıpsız,
yalnız sonsuz açılımlı bölüm 34 anlamlı haneye deterministik yuvarlanır
(RFC-0013/spec-16). Çocuk için `0,1+0,2=0,3` sözüyle profesyonel para/ölçüm
kapasitesi aynı türde birleşir.
K-093 ile bütün değerler derin kopyadır; paylaşılan gizli nesne kimliği yoktur.
Liste gezmesi değer-sonuç imleciyle alan yazmayı ve yeniden bağlamayı aynı
sıraya geri taşır. Gezilen kaynağın biçimi T053 ile sabittir
(RFC-0019/spec-17); insan zihinsel modeli usability kartlarını bekler.
TamSayı
Ondalık
Metin
Mantıksal
Liste<T>
Sözlük<K,V>
Küme<T>
Seçenek<T>
Sonuç<T,Hata>
Tarih
Saat
Süre
Para
Tehlikeli implicit conversion yok.
Exhaustive pattern matching hedeflenir.
Integer overflow davranışı debug/release arasında sürpriz yaratmayacak şekilde tanımlanır.
Generics ve trait/interface benzeri soyutlama ayrı ADR ile tasarlanır.
# 9. Bellek, kaynak ve hata modeli
v0.x için GC ve ARC prototipleri benchmark edilir. Ownership ancak öğrenilebilirliği bozmadan gerçek fayda sağlarsa değerlendirilir. Dosya, soket ve kilit gibi kaynaklar lexical scope ile otomatik kapanmalıdır.
Beklenen hatalar Sonuç<T,Hata> ile taşınır. Panic yalnız invariant ihlali gibi geri dönülemez durumlar içindir.

**Stage 0 gerçeklemesi:** K-091 ile `Hata`; kararlı kod, Türkçe mesaj,
`Seçenek<Hata>` neden zinciri ve Metin sözlüğü veri taşır. Eski düz mesaj
biçimi `GENEL` koduyla aynı çıktıyı korur; kod eşleme ve deterministik JSON
spec/15'te bağlayıcıdır.
HATA T104

"toplam" burada Sayı olarak kullanılamaz.

12 | toplam "Mustafa" olsun
13 | sonuç toplam ile 10 un toplamı olsun
             ^^^^^^

"toplam" bir Metin değeridir.
Bu işlem için Sayı gerekiyor.

Öneri:
"toplam" değişkenine verilen değeri kontrol et.
# 10. Eşzamanlılık
Structured concurrency hedeflenir. Parent scope iptal olduğunda child işler sahipsiz kalmaz. Timeout ve cancellation birinci sınıftır. Data race varsayılan olarak zorlaştırılır.
eşzamanlı olarak
    profil müşterinin profilini getir
    faturalar müşterinin faturalarını getir
    cihazlar müşterinin cihazlarını getir

hepsini bekle
sonucu döndür

**Stage 0 gerçeklemesi:** K-090 ile görevler deterministik tek-thread
scheduler'da `bekle` noktalarında dönüşümlü ilerler; `hepsini bekle` sonuçları
birleştirir. Sözcüksel sahiplik T051 ile sahipsiz görevi engeller, ilk hata
kardeşleri iptal eder. K-085 mutlak son tarihi bütün görev ağacına yayılır;
bekleme kalan süreye kırpılır ve iptalden sonraki yan etkiler çalışmaz.
K-124 `zee-esz-1` profiliyle çıktı/ortak IO sırasını, sanal süreyi, sonuç
bağlarını ve iptal gözlemlerini ikinci derleyici için bağımsız korpusa bağlar.
Çok çekirdek kullanımı v1 dil özelliği değildir; ancak aynı gözlemleri koruyan
bir iç optimizasyon olabilir. Bağlayıcı anlam: spec/14,
[conformance rehberi](eszamanlilik-conformance.md) ve
[v1 sürüm kapıları](v1-surum-kapilari.md).
# 11. Derleyici ve runtime mimarisi
Kaynak .dil
  ↓ Unicode normalizasyonu
Lexer
  ↓
Parser
  ↓
AST
  ↓
Ad çözümleme
  ↓
Tür kontrolü
  ↓
HIR
  ↓
MIR
  ↓
Optimizasyon
  ↓
Backend
  ├─ Interpreter / bytecode
  ├─ x86-64 native
  ├─ ARM64 native
  └─ WebAssembly
Bootstrap derleyici için Rust güçlü adaydır. Parser için handwritten recursive-descent + Pratt yaklaşımı değerlendirilir. İlk çalışan semantiği hızlı doğrulamak için interpreter/bytecode, ardından Cranelift ve LLVM karşılaştırması yapılır. Backend kararı benchmark, debug deneyimi, binary boyutu, compile süresi ve bakım maliyetiyle ADR üzerinden verilir.
K-194 kurulumun ikinci kayıt retlerinde manifestsiz ikili bırakmasını
staging/doğrulama/geri almayla düzeltti; GB-032 kaynak metadata manifest
enjeksiyonu exact SHA/yol doğrulamasıyla kapandı; gerçek Unix/Windows retleri ve üç platform
`38238657801` tatbikatı geçti, K-194 kapandı. Bu correctness dilimi dağıtım kanıtından önce kapanır.

K-191 derleme/bağımlılık envanteri ve exact Rust provenance tutarlılığını
kapattı. [Envanter](derleme-ve-bagimliliklar.md) mevcut yorumlayıcı ve Rust'tan
üretilen WASM'i gelecekteki Zee kod üretiminden ayırır. Sistem kitaplığı ve
linker/SDK provenance K-192; kaynak metadata kimliği aynı dilimde kanonik depoya bağlandı.
K-192 ortak kapısı kurulu ikili hash/SHA ve Rust'sız PATH program+LSP
provasını sistem kitaplığı raporuna bağlar; üç platform sonucu beklenir.
Ürün kanıtlı backend değerlendirmesi K-193
olarak açıktır. Native backend ve self-hosting gerçeklenmiş değildir.

# 12. Self-hosting stratejisi
Stage 0: Rust bootstrap compiler.
Stage 1: standart kütüphanenin parçaları yeni dilde.
Stage 2: parser/type checker bölümleri yeni dilde.
Stage 3: compiler kendi kaynak kodunu derler.
Stage 4: ardışık compiler çıktıları reproducible-build ile doğrulanır.
Stage 5: bootstrap trust için diverse double compiling araştırılır.
# 13. Standart kütüphane
Temel: Metin, Sayı, Liste, Sözlük, Küme, Seçenek, Sonuç.
Sistem: Dosya, Dizin, Yol, Süreç, Ortam.
Zaman: Tarih, Saat, Süre.
Ağ: TCP, UDP, DNS, HTTP istemci/sunucu.
Veri: JSON, CSV ve ortak DB sürücü sözleşmesi.
Güvenlik: hash, HMAC, güvenli rastgele; düşük seviyeli kripto ayrı modülde.
Test: assertion, fixture, snapshot ve property test.
IoT: GPIO, seri, I2C, SPI platform paketleri.
Grafik: 2D başlangıç paketi; çekirdeğe gömülmez.
# 14. Proje, build ve paket sistemi
dil yeni uzay-oyunum
dil ekle grafik
dil dene
dil çalıştır
dil derle
dil paketle
dil yayınla
Tek manifest + deterministik lock dosyası.
SemVer.
İmzalı metadata, checksum ve provenance.
Namespace politikası; typosquatting/dependency confusion koruması.
Yanked sürümler ve güvenlik duyuruları.
Offline cache ve okul mirror desteği.
Reproducible package build ve SBOM.
Registry API açık spesifikasyon.
Keyfi post-install script varsayılan olarak yasak veya capability ile sınırlı.

**Gerçekleme notu — 1 Eylül 2026 (K-076/K-078):** Proje ve ilk paket katmanı
çalışır:
geçerli zee sözdizimli `proje.dil` adı, `X.Y.Z` sürümü ve göreli giriş
dosyasını tanımlar; `dil çalıştır/denetle/dene <klasör>` ve `dil yeni`
bu sözleşmeyi kullanır. `yerel_bağımlılıklar` başka zee projelerini paket
olarak bağlar; `X paketini kullan` doğrudan bağımlılığı alır. `dil kilitle`
geçişli grafiği göreli yol, sürüm, kenar ve SHA-256 kaynak özetiyle
deterministik `proje.kilit` dosyasına sabitler. Registry, imza/provenance,
SBOM ve uzak sürüm çözümü bu aşamada henüz başlamamıştı. K-094'te deterministik
`.zep`, Ed25519 yayın bildirimi, SPDX 3.0.1 SBOM ve SLSA v1 provenance çalışan
ilk dağıtım çekirdeğine dönüştü. K-095 ağ dışı root sabitlemesi, eşik/çift
eşikli rotasyon, timestamp→snapshot→targets bağları, rollback/expiry ve exact
yayıncı/yanked/duyuru politikasını çalışan metadata doğrulayıcısına dönüştürdü.
K-135 limitli HTTPS/statik taşıma, kalıcı metadata/cache ve offline hit/miss'i
tamamladı. K-136 exact `ad@X.Y.Z` bildirimi, `proje.kilit` v3, proje-local
atomik kaynak kurulumu ve açık ağ kullanan CLI bağını tamamladı; V1-P1-07
kapandı. Normal derleme/LSP doğrulanmış cache'den sessiz ağ açmadan çalışır.
`dil ekle <yerel-yol> [proje]` (K-079) aday grafiği diske yazmadan çözer;
başarılıysa yorumu koruyan resmî biçimde bildirimi ve kilidi günceller,
yazma hatasında önceki iki dosyayı geri yüklemeyi dener.
`dil paketler [proje]` (K-080) doğrudan/geçişli grafiği sürüm, taşınabilir yol
ve SHA-256 özetle açıklar. `dil çıkar <paket> [proje]` yalnız doğrudan
bağımlılığı kaldırır; ana proje kaynağı paketi hâlâ kullanıyorsa P010 ile hiçbir
dosyaya dokunmadan durur. Başarı K-079'un iki dosyalı geri alma sözleşmesini
kullanır.

**Kalıcılık notu — 1 Eylül 2026 (K-084/RFC-0016):** Runtime'ın tek-dosya
`yaz/ekle` işlemi, biçimleyici ve paket/kilit yazma yolları atomik replace ve
süreçler arası işletim sistemi kilidi kullanır. Yarım dosya ve kayıp ekleme
V1-P0-04 düzeyinde kapatıldı; çok kaynaklı iş transaction'ı RFC-0015'tedir.
# 15. Geliştirici araçları
dil: resmi CLI.
dilfmt: tek resmi formatter.
dillsp: LSP; completion, rename, go-to-definition, diagnostics.
diltest: unit, integration, snapshot, property test.
dildoc: kaynak yorumlarından API dokümantasyonu.
dilpaket: registry istemcisi.
Debugger: DAP uyumu ve Türkçe stack trace.
Playground: mümkün olduğunca client-side WASM sandbox.
VS Code ilk resmi entegrasyon; JetBrains/Neovim sonra.
# 16. Eğitim ve kullanıcı deneyimi
Özel IDE ilk hedef değildir. Önce güçlü VS Code eklentisi ve web playground geliştirilir. Eğitim başarısı syntax ezberinden çok algoritmik düşünmeyi kolaylaştırmasıyla ölçülür.
Türkçe autocomplete, hover ve hata açıklaması.
Hata mesajında “neden?” bağlantısı.
Çocuk modu: dosya, ağ ve process erişimi sandbox.
Öğretmen modu: şablonlar ve izin profilleri.
İnternetsiz okul kurulumu.
Oyun, robot, matematik, hikâye ve web proje setleri.
Ekran okuyucu, klavye ve yüksek kontrast desteği.
# 17. IoT ve fiziksel dünya
Çocuklar için fiziksel sonuç güçlü motivasyondur. ESP32, micro:bit ve Arduino sınıfı cihazlar için güvenli eğitim paketleri planlanır.
kapı açıksa
    kırmızı ışığı yak
değilse
    yeşil ışığı yak
USB/seri yükleme aracı.
Kart tanım paketleri.
Donanım olmadan simulator.
Offline kullanım.
Elektriksel güvenlik ve sınıf laboratuvarı dokümanları.
# 18. Güvenlik modeli
Paket metadata/provenance imzalanır.
Registry publish passkey/2FA destekler.
Build scriptler sandbox/capability modeliyle sınırlandırılır.
Unicode confusable kontrolü.
Unsafe/FFI açık ve görünür sınırdır.
Compiler fuzzing ve parser property/differential testleri.
SBOM, checksum ve security advisory.
K-141/ADR-038 bootstrap Rust grafiğini sabit cargo-deny ile güncel RustSec,
lisans, ban ve kaynak kökeni kapısına; iki lock'u SHA-256 doğrulamalı gerçek
offline vendor derlemesine bağlar.
Playground kaynak/soru ön-tahsis RAM limiti K-143/ADR-040 ile çalışır;
daha geniş CPU/süre/IO profil genişletmeleri ayrıca izlenir.
Paket kurulumunda keyfi post-install varsayılan olarak yasak.
Secret değerlerin loglanmasını engelleyen tür/capability yaklaşımı ileri araştırma konusu.
# 19. FFI ve mevcut ekosistem
Yeni dil ilk günden bütün kütüphaneleri yeniden yazamaz. C ABI birincil köprü adayıdır. Rust/C/C++ ve platform API’leri için generator/adapters sonra gelir.
FFI unsafe boundary.
Harici İngilizce API’ler Türkçe wrapper ile sunulabilir.
ABI sürümleme politikası.
Native paketlerde OS/architecture metadata.
Ownership, lifetime ve crash sınırları açıkça belgelenir.
K-142/ADR-039 tarayıcı bootstrap köprüsünü genel FFI'dan ayıran `dil ABI v2`
olarak sürümler. Host yalnız kayıtlı başlangıç pointer'ı+exact boy verir;
strict UTF-8, sorgulanabilir sonuç sahipliği ve yanlış/çift bırakma davranışı
native, gerçek wasm32 hostu ve ayrı libFuzzer hedefiyle kanıtlanır.
K-143/ADR-040 bu köprüyü `dil ABI v3`e taşır. Host 8 MiB kaynak ile
1 MiB/4.096 satır soru limitini modülden okur; Rust sahipli kopya/satır
tablosundan, tarayıcı UTF-8 byte dizisi ve WASM tahsisinden önce reddeder.
K-125/ADR-029 ile Ondalık'ın C `float`/`double` ya da binary32/binary64'e
örtük eşlenmesi yasaktır. Gelecekteki köprü görünür `kayıplı` işareti,
`Sonuç` ve açık IEEE 754 semantiği ister; FFI Faz 4/5'e kadar dil yüzeyi
değildir.
# 20. Platform hedefleri
Tier 1: Windows x86-64, macOS ARM64/x86-64, Linux x86-64/ARM64.
Tier 2: WebAssembly.
Tier 3: ESP32/microcontroller subset veya özel backend araştırması.
CI tüm Tier-1 hedeflerde conformance çalıştırır.
Platform davranışı stdlib adapter’larında izole edilir.
# 21. Test ve doğrulama
Lexer/parser golden tests.
AST snapshot tests.
Compile-pass/compile-fail corpus.
Property-based testing.
Fuzzing.
Differential backend tests.
Runtime memory/resource tests.
Resmi conformance suite.
Reproducible-build checks.
Package/registry supply-chain tests.
Bootstrap dependency graph için günlük advisory ve boş-cache offline vendor
kanıtı K-141/ADR-038 ile çalışır.
Playground C ABI'si kayıt dışı pointer/uzunluk ve yaşam döngüsü sıralarıyla
K-142/ADR-039 ve K-143/ADR-040 kaynak+soru kipli `wasm_abi` hedefinde gecelik
fuzz edilir.
LSP protocol tests.
Cross-platform integration.
Performance regression benchmarks.
Çocuk, öğretmen ve profesyonel usability testleri.
# 22. Performans hedefleri
İlk hedef en hızlı dil olmak değildir. Önce correctness, tanılama kalitesi ve öğrenilebilirlik gelir. Performans sürekli ölçülür ve regression bütçeleri tanımlanır.
Küçük projede anlık typecheck.
Incremental build.
Compiler memory sınırları.
Native binary startup.
Runtime throughput/latency benchmark seti.
LSP p95 yanıt süresi.
Paket çözümleme süresi.
Benchmark sonuçlarının sürümler arası arşivlenmesi.
# 23. Resmi dil spesifikasyonu
Lexical ve Unicode kuralları.
EBNF grammar.
Ad çözümleme ve scope.
Tür sistemi ve dönüşümler.
Evaluation order.
Numeric overflow.
Memory/resource semantics.
Concurrency/cancellation.
Error model.
Module/package resolution.
FFI/ABI.
Standard library stability.
Deprecation ve compatibility politikası.
Breaking change sessizce yapılamaz. Büyük dil evrimleri için edition benzeri
model değerlendirilebilir. Morfolojik aday kümesini değiştiren ilk kırıcı
sınır şimdiden tanımlıdır: `zee-tr-1` yerinde değişmez; yeni profil kimliği
ve ana sürüm/edition kararı gerekir. K-122 çalışan semantic kayıt ile
yayımlanmış fixture'ın değiştirilmesini ayrı test+CI kapılarında reddeder
(K-089/K-122, RFC-0018).
# 24. Repository ve bileşen yapısı
turkce-dil/
  compiler/
    lexer/
    parser/
    ast/
    types/
    hir/
    mir/
    backend/
  runtime/
  stdlib/
  cli/
  formatter/
  lsp/
  debugger/
  package-manager/
  registry/
  playground/
  editors/vscode/
  examples/
  education/
  spec/
  rfcs/
  adr/
  tests/
    conformance/
    compile-pass/
    compile-fail/
    fuzz/
    golden/
  docs/
# 25. Yönetişim, RFC ve ADR
Dil değişikliği RFC ister.
Güvenlik/mimari sınır değişikliği ADR ister.
Core team ve maintainer rolleri.
Code of Conduct.
Security policy ve özel bildirim kanalı.
Sürüm takvimi ve deprecation süresi.
Trademark/isim politikası.
Paket registry moderasyon politikası.
Eğitimci ve kullanıcı geri bildirim mekanizması.
Kurucu vizyon korunırken bus-factor tek kişi olmamalıdır.
# 26. Lisans ve sürdürülebilirlik
Çekirdek dilin çocukların ve eğitim kurumlarının önüne ücret duvarı koymaması temel ilkedir. Lisans seçimi hukuk incelemesiyle yapılır; Apache-2.0/MIT ve copyleft seçenekleri topluluk ve ticari kullanım etkileriyle karşılaştırılır.
Compiler, stdlib, CLI ve temel tooling ücretsiz/açık kaynak hedefi.
Registry açık protokollü; alternatif mirror/registry mümkün.
Sürdürülebilirlik bağış, sponsor, eğitim, destek veya kurumsal hizmetlerden gelebilir; dilin kendisi kilitlenmez.
Marka kullanımı ile kod lisansı ayrılır.
# 27. CI/CD ve release engineering
Her PR: format, lint, unit, compile-pass/fail, conformance subset.
Nightly: full conformance, fuzz corpus, cross-platform, sanitizer, benchmark.
Release candidate: reproducible build, SBOM, provenance, imza, security scan.
Binary dağıtımları checksum ve signature ile.
Nightly/beta/stable kanalları.
Rollback ve yanked release prosedürü.
Compiler bootstrap zinciri ayrıca doğrulanır.
K-141'den itibaren hiçbir CI Cargo komutu kilitsiz fallback yapamaz; compiler
ve fuzz lock'ları aynı vendor manifestini ve offline derlemeyi üretmelidir.
# 28. Gizlilik ve telemetri
Compiler ve araçlar varsayılan olarak kullanıcı kaynak kodunu veya kişisel veriyi toplamaz. Telemetri varsa opt-in, açık şemalı ve kapatılabilir olur.
Crash raporlarında kaynak kodu varsayılan olarak gönderilmez.
Paket indirme istatistiği minimum veriyle tutulur.
Eğitim/UX araştırması ayrı açık rıza ile.
Telemetry schema public belgelenir.
# 29. Dokümantasyon mimarisi
5 dakikada başla.
Dil turu.
Resmi referans.
Compiler hata kataloğu.
Standart kütüphane API.
Paket geliştirme rehberi.
FFI rehberi.
Öğretmen rehberi.
Çocuk proje kitaplığı.
RFC/ADR arşivi.
Migration ve edition rehberleri.
# 30. Ürün yüzeyi ve web
Ana site: manifesto, indir, öğren, doküman, paketler, playground.
K-203/ADR-081 ile `dogfood/zeedili-com` bu sözün ilk üretim dilimini Zee ile
gerçekledi: on indexlenebilir sayfa, canonical/OG/Twitter/JSON-LD,
sitemap/robots, erişilebilir responsive görünüm ve sunucu A systemd+Nginx sınırı.
HTML/rota/içerik Zee'nin; TLS, statik dosya, HEAD/canonical normalizasyonu ve
sıkı site güvenlik başlıkları Nginx'in sorumluluğundadır. Kurucu brand
kitindeki standalone Zee sembolü, ana/vurgu mavi paleti ve ikon ailesi dil
ürününe uygulanmış; ERP yazı kilidi ile sloganı ürünleri karıştırmamak için
dışarıda tutulmuştur. `/playground/`, gerçek compiler WASM C ABI v3 ikilisini
aynı origin'den yükleyip altı örneği düzenleme, girdi/tohum verme, çalıştırma,
Türkçe çıktı/tanı görme, indirme ve URL parçasıyla yerel paylaşma yüzeyidir;
kaynak kodu sunucuya çıkmaz. K-203/F003 ile ana sayfa da aynı WASM motoruyla
çalışan örnekler taşıyan kod-öncelikli dil sitesine dönüştü. Paket araması
hâlâ açık ekosistem dilimidir.
https://zeedili.com 7 Ekim 2026'dan beri public yayındadır (Cloudflare proxy + DNS-01).
Paket registry araması.
Paylaşılabilir playground örnekleri.
Sürüm ve güvenlik duyuruları.
Topluluk katkı rehberi.
Türkçe birincil; yabancı katkıcılar için İngilizce dokümantasyon eklenebilir, dil yüzeyi Türkçe kalır.
# 31. Yol haritası
Faz 0 — Felsefe: manifesto, 30 golden program, isim araştırması, grammar ilkeleri.
Faz 1 — Interpreter: lexer, parser, AST, temel türler, koşul/döngü/işlem, Türkçe diagnostics.
Faz 2 — Dil çekirdeği: modül, koleksiyon, Seçenek/Sonuç, formatter, test runner.
Faz 3 — Tooling: LSP, VS Code, docs, package manifest ve local package manager.
Faz 4 — Native: HIR/MIR, backend, x86-64/ARM64, debug info.
Faz 5 — Ekosistem: registry, imza/provenance, stdlib ağ/veri/sistem modülleri.
Faz 6 — Eğitim: playground, dersler, IoT başlangıç paketi, öğretmen pilotu.
Faz 7 — Self-hosting: compiler parçalarını yeni dile taşıma.
Faz 8 — 1.0: spesifikasyon freeze, compatibility, security audit, conformance, stable release.
# 32. İlk 90 günlük uygulanabilir plan
Hafta 1–2: manifesto + 30 golden program + 10 anti-example; syntax karar günlüğü.
Hafta 3–4: lexer + Unicode kuralları + indentation tokenları + parser skeleton.
Hafta 5–6: AST + isim çözümleme + TamSayı/Metin/Mantıksal + değişken/koşul/döngü.
Hafta 7–8: işlem/return + Liste + Seçenek/Sonuç ilk taslağı + interpreter.
Hafta 9: Türkçe diagnostic framework + compile-fail corpus.
Hafta 10: resmi formatter + CLI: çalıştır/denetle/biçimle.
Hafta 11: VS Code syntax/LSP minimum.
Hafta 12: v0.1 demo; 10 öğrenci + 5 profesyonel usability oturumu; grammar revizyonu.
# 33. v0.1 kabul kriterleri
Merhaba Dünya, hesap makinesi, not ortalaması ve sayı tahmini çalışır.
Türkçe tanımlayıcılar sorunsuz.
Girinti blokları deterministik.
Temel type errors Türkçe ve kaynak konumlu.
Formatter idempotent.
Windows/macOS/Linux üzerinde interpreter/CLI çalışır.
Golden corpus CI’da.
Kaynak kodda İngilizce keyword yazmak gerekmez.
# 34. v1.0 tamamlanma tanımı
Resmi grammar/type/runtime spesifikasyonu yayımlanmış.
Tier-1 platformlarda conformance yeşil.
Native x86-64/ARM64 toolchain.
Kararlı paket formatı ve registry.
Formatter, LSP, debugger, test ve docs production kalitesinde.
Stdlib temel/sistem/ağ/veri alanlarını kapsar.
Supply-chain imza/provenance/SBOM hattı.
Security audit ve fuzzing operasyonu.
Compatibility/deprecation politikası.
En az bir gerçek eğitim pilotu ve birkaç gerçek profesyonel proje.
Self-hosting tamamen bitmemiş olsa bile compiler’ın anlamlı parçaları kendi dilinde.
# 35. Risk kaydı
Doğal Türkçe ile deterministik grammar gerilimi — controlled Turkish + golden corpus.
Morfoloji kapsamı patlatabilir — v1 varyantlarını sınırlı tut.
Çocuk dostuluğu dili güçsüzleştirebilir — progressive disclosure.
Tek kişi bus-factor — RFC, doküman, test, topluluk.
Tooling yükü compiler’dan büyük olabilir — LSP/DAP standartlarını kullan.
Kütüphane eksikliği benimsemeyi öldürebilir — C ABI/FFI köprüsü.
Registry supply-chain riski — imza, provenance, namespace, 2FA.
Native backend çok erken zaman yiyebilir — önce interpreter ile semantiği doğrula.
İsim/marka çakışması — isim seçmeden domain/trademark/repo taraması.
Türkçe ile sınırlı algılanma — bilinçli hedef; katkıcı dokümanı çok dilli olabilir.
# 36. Açık tasarım kararları
Dil adı ve dosya uzantısı.
GC mi ARC mi?
Cranelift mi LLVM mi, ikisi birden mi?
Case sensitivity davranışı.
modül mü birim mi?
Generic syntax tamamen sembolsüz nasıl olacak?
Pattern matching Türkçe yüzeyi.
Async/await yerine nihai kelime ailesi.
Trait/interface kavramının Türkçe adı.
Macro/metaprogramming olacak mı?
Reflection seviyesi.
Package namespace modeli.
Microcontroller desteği ana dil mi subset mi?
# 37. İlk RFC listesi
RFC-0001 — Dil Manifestosu ve Tasarım İlkeleri
RFC-0002 — Lexical ve Unicode Kuralları
RFC-0003 — Girinti ve Blok Modeli
RFC-0004 — Değer Tanımı ve Scope
RFC-0005 — Koşullar ve Mantıksal İfadeler
RFC-0006 — İşlemler ve Parametreler
RFC-0007 — Temel Tür Sistemi
RFC-0008 — Seçenek ve Sonuç
RFC-0009 — Modül ve Paket Modeli
RFC-0010 — Hata ve Tanılama Standardı
RFC-0011 — Structured Concurrency
RFC-0012 — FFI ve Unsafe Sınırı
# 38. İlk ADR listesi
ADR-001 — Bootstrap implementasyon dili
ADR-002 — Parser stratejisi
ADR-003 — İlk execution modeli: interpreter/bytecode
ADR-004 — Bellek yönetimi prototip kararı
ADR-005 — Native backend seçimi
ADR-006 — Paket registry trust modeli
ADR-007 — Telemetri ve gizlilik
ADR-008 — Self-hosting aşamaları
ADR-009 — Dilin adı
ADR-010 — Normatif otorite ve değişiklik bütünlüğü
ADR-011 — Core AST intrinsic/yetkinlik sınırı
ADR-012 — Derleyici fiziksel faz modülleri
ADR-013 — Checker semantik katmanları ve tek sahiplik
ADR-014 — Yapı, işlem ve sembol semantic kimlikleri
ADR-015 — Derleyici fazlarını Rust türleriyle görünür kılma
ADR-016 — Typed HIR çekirdeği ve aşamalı runtime geçişi
ADR-017 — Native ağ I/O kaynak sınırları
ADR-018 — Sınırlı web oturum deposu ve mutlak ömür
ADR-019 — LSP çerçeve ve JSON girdi sınırları
ADR-020 — HIR düğümlerinde zorunlu kaynak aralığı
ADR-021 — Production panic yüzeyi ve fail-closed hata politikası
ADR-022 — Lexer/parser fuzz korpusu ve sürekli mutation politikası
ADR-023 — AST/HIR invariant doğrulama politikası
ADR-024 — Parser hata kurtarma politikası
ADR-025 — Tanı kimliği kararlılık politikası
ADR-026 — Deterministik IO izi mimarisi
ADR-027 — Sürümlü deterministik IO profili
ADR-028 — Kanonik `.zep` yol ve Unicode güvenlik profili
ADR-029 — Ondalık ile binary float arasında örtük köprü yoktur
ADR-030 — Bütün AST ifadelerinde kesin kaynak aralığı
ADR-031 — Merkezî yetkinlik politikası ve native outbound istemci
ADR-032 — Atomik replace metadata koruma politikası
ADR-033 — Merkezî ve değişmez kaynak bütçesi
ADR-034 — Kalıcı ortak web deposu ve tek-worker süreç modeli
ADR-035 — Protokol-kesin LSP JSON-RPC sınırı
ADR-036 — Kanonik web proxy origin sınırı
ADR-037 — Byte tabanlı HTTP/1.x istek sınırı
ADR-038 — Rust tedarik zinciri ve offline vendor kapısı
ADR-039 — Hasım hosta karşı sürümlü WASM C ABI
ADR-040 — Playground girdi ön-tahsis bütçesi
# 39. Ekip ve rol modeli
Dil mimarı: semantik ve uzun vadeli vizyon.
Compiler: parser, types, IR, backend.
Runtime/stdlib: memory, IO, network, platform.
Tooling: LSP, formatter, debugger, editor.
Package/security: registry, signing, provenance.
Education: pedagojik içerik ve okul pilotları.
Language/UX: Türkçe dilbilim, okunabilirlik ve usability.
Release: CI, conformance, reproducible builds.
Başlangıçta bir kişi birden çok rolü taşıyabilir. Rol ayrımı, ileride katkı geldiğinde sorumluluk sınırını net tutmak içindir.

# 40. V1 öncesi öncelikli mühendislik backlog'u

Hızlı büyüyen bootstrap derleyicinin omurgasını yeni özelliklerden önce
sağlamlaştıran bağlayıcı uygulama sırası
[docs/oncelikli-backlog.md](oncelikli-backlog.md) içindedir. K-016 çağrı ve
K-093 gezme araştırmaları v1.0.0 için K-494 kapsamında muaftır.
İfade grameri mimarisi ve core AST ile yetkinlik ayrımı korunur. HIR/SymbolId/faz
zincirinin SymbolId temeli K-101, açık faz tipleri K-102 ile tamamlandı; K-103
typed HIR tür/bağ çekirdeğini kurdu, K-104 standart runtime'ı bu bağlara
geçirdi. 1 Eylül güvenlik incelemesi source span'in önüne sınırsız ağ/oturum/
LSP girdisini aldı: K-105/ADR-017 native HTTP istemcisine varsayılan 30 saniye
ve 8 MiB yanıt, yerel sunucuya 10 saniye mutlak istek okuma sınırı koydu.
K-106/ADR-018 process içi oturum deposunu 4096 toplam/1024 anonim kayıtla
sınırlayıp anonim LRU ve kaymayan mutlak ömrü bağladı. K-107/ADR-019 LSP
çerçevesine 8 KiB/8 MiB, JSON'a 128 derinlik/100 bin düğüm bütçesi ve sıkı
Unicode doğrulaması koydu. K-138/ADR-035 bu JSON sınırını RFC 8259 sayı durum
makinesi, kayıpsız sayısal kimlik, duplicate alan reddi, standart
`-32700/-32600/-32601/-32602` ayrımı ve notification sessizliğiyle
protokol-kesin yaptı. K-108/ADR-020 her semantic HIR ifadesinde kaynak
aralığını yapısal zorunluluk yaptı; kesin token konumu yoksa uydurma sütun
yerine kaynak satırı zarfı taşınır. K-126/ADR-030 bütün parser AST yaprak ve
bileşiklerini kesin `AstKaynakAraligi` zarflarına aldı; checker bu aralığı
HIR'a birebir aktarır, tanı ve LSP üretimde tüketir. K-109/ADR-021 production'daki 46 doğrudan
panic noktasını tanı/sonuca çevirdi ve dört crate kökünde kalıcı Clippy deny
kapısı kurdu. K-110/ADR-022 sekiz saldırı tohumu, Zee mutation sözlüğü,
deterministik UTF-8 regresyonları ve korpusu büyüten gecelik libFuzzer hattıyla
lexer/parser panic-free sınırını kapattı. K-111 `zee-tr-1` üret→çöz uzayını
4.096 köke genişletip bütün-aday A002 ve NFC/NFD sınırını stable+gecelik fuzz
kanıtına bağladı. K-112/ADR-023 parser AST'si ile bağlı typed-HIR arasındaki
tamlık, kimlik ve imkânsız-durum değişmezlerini debug/test faz kapısına
bağladı; özellik→alan dönüşümündeki klon kaynaklı yetim HIR kaydını bulup
düzeltti. K-113/ADR-024 LSP odaklı parser recovery'yi cümle sonu+dengeli
girinti senkronizasyonu, kaynak sırası ve 20 tanılık ortak bütçeyle kapattı.
K-114/ADR-025 ile başlayan ve K-136'da P017 ile 152 etkin + 3 ayrılmışa çıkan tanıların
kod↔anlam bağı sürümlü
fixture'a sabitledi. K-115/RFC-0022/ADR-026 bütün runtime IO çağrılarını
kanonik, sürümlü ve dış etkisiz replay edilebilen bir iz protokolüne bağladı;
`dil iz kaydet/oynat` kullanıcı kapısı ve gizlilik sınırları birlikte geldi.
K-116/RFC-0023/ADR-027 tohumdan rastgele diziye geçişi, tam i64 aralık
eşlemesini, sanal saat ilerlemesini ve hermetik adaptör gözlemlerini
`zee-io-1` profiline sabitledi. K-117/ADR-028 paket yolunu NFC'ye kanonikledi;
Türkçe Unicode `.zep` fixture'ını üç Tier-1 işletim sisteminde aynı teste ve
80 saldırı vakasını kalıcı korpusa bağladı. K-118 71 RFC/ADR/spec belgesini
yürütülebilir test dosyalarına bağlayan haritayı ve README canlı sayı
üreticisini tazelik kapısına aldı. K-119 formatter'ın `SatirSonu` ve girinti
yapısı dahil tam parser-token izini 33 golden programın dağınık-boşluk
varyantında eşitleyip iki tarafı ayrıştırarak parse-equivalence kapısını
kurdu. K-120 LSP definition/rename'i `SymbolId`/`IslemId`/`YapiId` typed-HIR
dizinlerine geçirip hatalı belgede metin tahminini ve dış tanım için eksik
tek-dosya rename'i kapattı. K-121 yerel işlem parametre kısıtlarını gövde/HIR
üretiminden önce birleştirip çağrı sırası etkisini kapattı. K-122 `zee-tr-1`
davranışını semantic SHA-256 kayıt ve Git-geçmişli CI koruğuyla immutable
yaptı. K-123 bunu kök `conformance/` alanında sürümlü JSON Schema, 27
çözüm/karar ve 21 üretim vakasıyla derleyiciden bağımsız bir tüketici
sözleşmesine dönüştürüp B-009'u kapattı. K-124 aynı alanı `zee-esz-1` ve 10
kaynak+gözlem vakasıyla scheduler'a genişletip B-011'i kapattı.
K-125/ADR-029 açık Ondalık↔binary float FFI sınırını örtük eşleme yasağı ve
zorunlu `kayıplı`+`Sonuç` kapısı olarak kapattı. K-126/ADR-030 bütün AST
ifadelerinde kesin source span'i HIR, tanı ve LSP'ye bağlayıp B-050'yi
kapattı. K-127/RFC-0024/ADR-031 sekiz dış dünya yetkinliğini proje/paket,
compile ve runtime boyunca tek fail-closed politikaya bağladı; native outbound
rustls HTTPS, exact origin, DNS sonrası IP/özel-kullanım-geçiş öneki, sıfır
redirect/proxy ve kaynak bütçeleri taşır. B-023/B-049 kapandı. K-128/ADR-032
atomik replace'i Tier-1 owner/group, ACL/xattr ve Windows security metadata
koruması; symlink/desteksiz platform fail-closed kararıyla bağlayıp B-048'i
kapattı. K-129/RFC-0025/ADR-033 tek değişmez `KaynakSinirlari` profilini
kaynak/token/proje toplamı, runtime adım/çıktı/koleksiyon/görev, sınırlı dosya
okuma ve LSP toplam bellek/outbound yüzeyine bağladı. K-130 bunu 16 MiB
bütçeli metin üretimi, yaklaşık 64 MiB saklanan değer zarfı, görev ortamı
klonları ve 64 süreç-geneli ağ bağlantısına genişletti. K-131 HTTP/ağ,
oturum, IO izi, LSP, paket/registry, tanı ve kalıcı dosya sabitlerinin sayısal
sahipliğini aynı profilin domain görünümlerinde topladı. K-132 LSP outbound
JSON'unu append sırasında 8 MiB ile sınırlayıp rename/diagnostics ara gövde
tahsislerini kaldırdı; B-025/V1-P0-31 kapandı.
K-133 B-026'nın ilk diliminde bütün dış etki sınırlarını tam çağrı öncesi
deadline denetimine bağladı; HTTP görevi scheduler'a sıra verdikten sonra
kalan süreyi yeniden hesaplar ve dolmuş adaptörü başlatmaz. K-134 ilk web
yanıtı, çerez ve session mutation'ını request transaction'ında birleştirdi;
timeout/runtime/socket hatası veya yanıtsız rota rollback eder. B-026 kapandı.
P0 maddeleri kapanmadan yeni dil özelliği
öne alınmaz; yarım güvenlik/correctness dilimi önce atomik olarak tamamlanır.

K-016'nın makine hazırlığı K-096 ile
[karar paketine](k016-cagri-karar-paketi.md) bağlandı: önce serbest üretim,
sonra sıra dengeli kör A/B/C kartları; 10 çocuk + 5 profesyonel alt grup
eşikleri ve yedi teknik bağlam. A çalışan hipotezdir, insan verisi değildir.
V1 yalnız bir genel çağrı grammar'ı taşır; B'nin güçlü çıkması ikinci yüzey
eklemek yerine K-097 ile dondurulan RFC-0021 expression grammar mimarisini
yeniden açar.

B-003, K-097 ile tamamlandı: RFC-0021/spec-20/ADR-002 primary → erişim/postfix
→ çağrı → aritmetik → birleştirme → karşılaştırma → boolean katmanlarını,
tam bölge tüketimini ve her yeni ifade yüzeyinin çakışma+conformance kapısını
bağlar. Parser'daki fiziksel fonksiyon/modül ayrımı bu davranışı değiştirmeden
B-005/K-099'da tamamlandı. B-004, K-098/ADR-011 ile tamamlandı: HTTP, sensör, CSRF
ve parola kaynak yüzeyleri tek `Intrinsic { kimlik, argumanlar }` AST düğümüne
indirilir; tür imzası, gereken yetkinlik ve statik etki merkezi kayıttadır.
Kaynak semantiği değişmedi. B-005, K-099/ADR-012 ile parser cümle/ifade,
checker cümle/ifade/çağrı, runtime cümle/ifade fazlarına ayrıldı ve kaynak-mimari
bütçe testi yeniden birleşmeyi durdurdu. B-006, K-100/ADR-013 ile checker
kökünü orkestrasyona indirdi; tür, bağlam, sembol, akış, çağrı, sözleşme,
etki/yetkinlik ve dönüş kurallarını tek sahipli katmanlara ayırdı. Sıradaki
omurga B-010, K-101/ADR-014 ile tamamlandı: `YapiId`, `IslemId` ve `SymbolId`
kaynak adı, semantic identity ve fiziksel depolamayı ayırır; AST checker
sonrası açık bağları taşır. Kaynak, token, parsed AST, bağlanmamış ve
bağlanmış programı ayrı türlere taşıyan B-018, K-102/ADR-015 ile tamamlandı;
standart runtime yalnız bağlı giriş kullanır. B-019, K-103/K-104/ADR-016 ile
checker türleri ve ID bağlarını zorunlu HIR'a taşıdı; runtime ve `dene` bu
bağları tek semantic karar kaynağı yapar. Güvenlik incelemesiyle K-105 ağ
kaynak sınırlarını, K-106 process içi oturum kotasını ve K-107 LSP girdi
sınırını kapattı. K-108 HIR source span değişmezini, K-109 production panic
audit'ini, K-110 lexer/parser fuzz hattını, K-111 morfoloji property/fuzz
kapısını, K-112 AST/HIR invariant doğrulayıcıyı ve K-113 parser hata kurtarma
kapısını kapattı. K-114 tanı kodlarının sürümler arası semantic kimliğini ve
mezar taşlarını fixture'a bağladı. K-115 bütün `GirdiCikti` protokolünü
byte-kanonik trace/replay ile kapattı. K-116 rastgelelik, saat ve fake-IO
semantiğini `zee-io-1` profiliyle sürümledi. K-117 NFC-kanonik `.zep` yolunu,
üç platformlu sabit fixture'ı ve 80 vakalık saldırı korpusunu tamamladı.
K-118 spec↔code kanıt haritasını ve canlı depo sayıları üreticisini tamamladı.
K-119 formatter parse-equivalence kanıtıyla B-042'yi, K-120 semantic LSP
bağıyla B-041'i, K-121 iki fazlı yerel çağrı çıkarımıyla B-007'yi
tamamladı. K-122 immutable `zee-tr-1` kapısıyla B-008'i tamamladı. K-123 kök
JSON Schema ve veri korpusuyla compiler'dan bağımsız morfoloji conformance
sözünü bağlayıp B-009'u kapattı. K-124 `zee-esz-1` gözlem profiliyle
scheduler'ın bağımsız uyumluluk sözünü bağlayıp B-011'i kapattı.
K-125/ADR-029 örtük Ondalık↔binary float köprüsünü yasaklayıp B-012'yi
kapattı. K-126/ADR-030 bütün AST ifadelerini kesin kaynaklandırıp B-050'yi
kapattı. K-127/RFC-0024/ADR-031 proje/paket capability ve outbound SSRF/HTTPS
sınırını kapattı. K-128/ADR-032 atomik replace metadata sözleşmesiyle B-048'i
kapattı. K-129/RFC-0025/ADR-033 B-025'in ilk ortak `KaynakSinirlari` profilini
kurdu; K-130 değer/metin heap'i, görev klonları ve bağlantı izinlerini ekledi.
K-131 eski domain kaynak sabitlerinin sayısal sahipliğini aynı tipe taşıdı.
K-132 LSP outbound JSON'unu bounded üretip B-025'i kapattı. K-133/K-134 etki
öncesi deadline ve web request transaction katmanlarıyla B-026'yı kapattı.
K-135 B-029'un HTTPS taşıma, doğrulanmış içerik-adresli cache, CAS korumalı
kalıcı rollback ve offline dilimini kapattı. K-136 exact manifest, kilit v3,
salt-okunur kaynak kurulumu ve CLI entegrasyonuyla B-029/V1-P1-07'yi kapattı.
K-137 kalıcı ortak web oturumu/revoke/expiry ve atomik rate-limit deposunu,
tek-hop `Forwarded` kimliğini ve N ayrı tek-worker süreç modelini kurarak
B-046'yı kapattı. K-185/ADR-076 doğrulanmış oturum kullanıcı/rolünü rota içi
salt-okunur bağlama taşıyarak Zee ERP'nin tenant bağlamını istemci girdisinden
kurma riskini GB-026 ile kapattı. K-138/ADR-035 RFC 8259 sayı/duplicate alan doğrulamasını,
kayıpsız JSON-RPC kimliğini ve standart parse/request/method/params hata
ayrımını kurarak B-051'i kapattı. K-139/ADR-036 CLI'a özel origin parser'ını
kaldırıp web proxy'yi ortak `AgHedefi` DNS/IPv6/port kimliğine ve açık
loopback bind+peer değişmezine bağlayarak B-052'yi kapattı. K-140/ADR-037
request-line/header/gövde framing'ini yalnız CRLF, origin-form, tek kurallı CL
ve exact UTF-8 kabul eden byte parser'a taşıdı; ayrı ham-byte fuzz hedefiyle
B-053'ü kapattı. K-141/ADR-038 compiler ve fuzz bağımlılıklarını sabit
`cargo-deny` RustSec/lisans/ban/kaynak politikasına, kilitli CI'a ve iki
üretimli SHA-256 manifestli boş-cache offline vendor derlemesine bağlayarak
B-054'ü kapattı. K-142/ADR-039 WASM köprüsünü kayıtlı exact pointer/uzunluk,
strict UTF-8, açık sonuç ömrü, native+gerçek wasm32 host testi ve ayrı hasım
çağrı fuzzer'ına bağlayarak B-055'i kapattı. K-143/ADR-040 ABI v3 limit
dışa aktarımlarıyla kaynak/soru girdisini sahipli kopya, satır tablosu ve
tarayıcı UTF-8 tahsisinden önce sınırlayarak B-056'yı kapattı. K-144/ADR-041,
48 kritik üretim işlevini incelenmiş Clippy tabanına, kademeli büyüme payına ve
bayat olmayan makine raporuna bağlayarak B-035'i kapattı. K-145/ADR-042,
53 dosyadaki eski biçim borcunu tek mekanik dilimde temizleyip sabit
`rustfmt` bileşenli üç platformlu `cargo fmt --all -- --check` kapısıyla
B-037'yi kapattı. K-146/ADR-043 gerçek Cargo/libtest envanterini 21 birincil
faza tam sahipletip her Tier-1 platformunda pass/fail/ignored, süre,
regression, fuzz ve conformance bağlarını ayrı raporlayarak B-038'i kapattı.
K-147/ADR-044 yedi semantic fazdaki 17 tarihsel bug kaynağını K-kimliği,
kesin tanı spanı, program exit'i ve stdout ile birebir manifestledi; faz
matrisine ayrı 22. `Semantic regression` dilimini ekleyerek B-039'u kapattı.
K-148/ADR-045 dokuz parse/checker/HIR/runtime/yürütme/LSP/bellek yüzeyini
iki ısınma+25 turluk ham dağılım, p50/p95, JSON/Markdown ve sürümlü TSV
tarihçesine bağladı. Shared CI sonucu yalnız summary+90 günlük artefakttır;
hard eşik ancak sabit adanmış runner'da açıkça etkinleşir. B-040 kapandı.
K-149/ADR-046 bütün production Rust ağacını bugün 38 sorumluluk sahibine, exact
doğrudan kenar tabanına ve temel→adaptör katman yönüne bağladı. Morfoloji→
paket SHA-256 ve tedarik→runtime takvim ters bağımlılıkları `guvenlik` ve
`zaman` temel sahiplerine taşındı; B-057/V1-P0-32 kapandı. K-150/ADR-047
tanı↔kaynak bütçesi ve checker↔HIR SCC'lerini iki bağımsız model sahibiyle
kırdı. Son paket/registry/tedarik SCC'si önce tarih sonlu izinle görünür borç
yapıldı; K-160/ADR-059 saf paket modeli, resolver, registry taşıması,
verification ve yayın orkestrasyonu sahiplerine ayırarak bu borcu kapattı.
Production SCC ve izin sayısı sıfırdır; B-058/B-070 ve V1-P0-33 kapalıdır. Üçüncü dış
incelemenin K-151/ADR-048 adımı bütün workflow action'larını immutable SHA,
birebir pin kaydı ve kontrollü Dependabot PR'ına bağladı; B-059 kapandı.
K-152/ADR-049 performans tarihçesini tam Git SHA, ayrı milestone, temiz Git
ağacı, OS/CPU/RAM/Rust/release profili ve ölçüm başına gerçek örnekleme
semantiğine yükseltti. RSS'in 25 tur değil tek süreç-tepe görüntüsü olduğu
makine-okunur; eski K-148 sayıları exact üretici commit'ine bağlandı ve B-060
kapandı. K-153/ADR-050 in-process engine initialize ile gerçek dillsp process
spawn→stdio→capabilities maliyetini ayırdı; Tier-1 ikili testi ve CI ölçümü
hazırdır. Exact temiz `a2693d6…` uygulama commit'indeki 25 örnek process için
p50 1,557 ms/p95 1,997 ms tabanını verdi; B-061/K-153 kapandı. Bağlayıcı
makine sırasında K-154/ADR-051, 2k/5k/10k/20k tam-metin `didChange` eğrisini
ve p95 250/500/1000 ms ilk-aşım raporunu ekledi. Bugünkü invalidation sınırı
tam belge→tam lexer/parser→resolver/checker→typed-HIR yeniden kurulumudur;
incremental cache ve bu dilimde optimizasyon yoktur. Exact temiz 25 örnekli
`59580cd…` uygulama tabanında 2k/5k/10k/20k p95 sırasıyla 167,281 ms /
1.081,746 ms / 4.669,372 ms / 20.159,636 ms'dir; 250/500/1000 ms çizgilerinin
üçü de ilk kez 5k'da aşılır. B-062/K-154 kapandı. K-155/ADR-052 semantic
regresyon manifestini exact `fixed_by`, kanıtlıysa `introduced_by` ve garanti
sürümüyle v2'ye taşıdı; v1→v2 soy ağacını ve fixture'sız compiler bug fix'ini
fail-closed korur. K-155A/ADR-053 başlık regex'ini kaldırarak sabit başlangıçtan
sonraki bütün compiler kaynak commit'lerini explicit semantic sınıf, kanıt ve
gerekçeye bağladı; bugfix exact fixture ister. K-176/ADR-054 de strict form
çözümünü exact `32247c7…` uygulama commit'ine bağlı web fixture'ı ve semantic
beyanla kapattı. K-156/ADR-055 her hedefin coverage korpusunu cache dışı,
SHA-256 ve run/commit provenance'lı 90 günlük artefakta bağladı; review'lü
küçültme akışı kalıcı repo seed'ini korur. K-157/ADR-056 dört hedefi ayrı RC
işinde explicit AddressSanitizer'a bağladı; ilk exact taban 30'ar dakikada
toplam 136.789.564 yürütme, sıfır crash/timeout/bulgu ve 3/3 seçili Miri testi
üretti. K-158/ADR-057 tekil birincil sahipliği korurken kritik test
seçicilerinin gerçekten yürüttüğü ek fazları bildirip çapraz kanıtı mimari
aşağı akıştan ayırdı. B-063/B-064/B-065/B-066/B-067/B-068 kapandı; sırada
K-159/ADR-058 desteklenen Rust gömme sözünü exact `dil::api::v1` facade'ına
taşıdı; kök legacy modüller açıkça internal sınıflandı ve yeni ihracat allowlist
kapısına bağlandı. K-160/ADR-059 paket modelini davranıştan, resolver'ı taşıma
ve imzadan, registry'yi verification'dan ve yayın orkestrasyonunu güven
mekanizmasından ayırdı. B-069/B-070 kapandı ve CORE FREEZE başladı. Yeni
compiler özelliği gerçek dogfood ihtiyacı kanıtlanmadıkça reddedilir; sırada
K-161/K-162 insan kanıtı ve K-163 ilk gerçek Zee ürünü hattı vardır; K-163
F032 ile kapanmıştır.
K-160A bu sözü `core-freeze-beyanlari-v1.tsv` ve CI koruğuyla executable yaptı:
semantic feature yalnız dogfood/security/correctness sınıfında; dogfood ise
ürün, K-işi, reproducer, etkilenen proje, minimalite ve normatif kararın
tamamıyla geçer. B-071/V1-P0-35 kapandı. Eski `tedarik` cephesi K-167/ADR-064
uyumluluk politikasıyla DEP-004 olarak kaldırıldı; B-072 kapandı.
B-073 de ilk dogfood-kaynaklı compiler değişikliğinden önce kapandı. Append-only
ürün kaydı, exact harici ürün provenance'ı, etkin repo-içi kanıt kökü, gerçek
K-işi, kök-altı Zee dosyası ve karar belgesi referansı artık freeze koruğunda
zorunludur. Reproducer'ın ürün ihtiyacına semantik uygunluğu bilinçli olarak
insan review'unda kalır; CI kolay sahte metadata'yı daraltır ama insan hükmünü
taklit etmez.
K-163 bu sınırlar korunarak `legacy-panel` deposunun temiz
`codex/k-163-legacy-panel` dalında başladı. `43171b9 → cef5ae3` ürün hattı
495 satır Zee ile duyuru listeleme, Argon2id yönetici girişi, rol, CSRF CRUD,
JSON site ayarları ve slug doğrulamalı taslak/yayında sayfa yaşam döngüsünü
birleştirir. HTTP/eylem, görünüm ve sayfa deposu üç sorumluluk birimidir.
`dil denetle`, 7/7 hermetik test ve gerçek TCP içerik+ayar+sayfa provası
geçmiştir. İlk lifecycle provası son kayıt silinince boş CSV şemasının
kaybolduğunu buldu; mevcut dilde kanonik başlık yazımıyla kapatılıp hermetik
teste alındı. Dosya depoları geçici ürün adaptörüdür; PostgreSQL, migration,
medya ve template sürtünmeleri ölçülmeden compiler ihtiyacı sayılmaz. K-163'ü
500–1500 satırlık gerçek uygulama ve süreli ergonomi günlüğü kapanışa taşır.
K-163 dördüncü dilimde ilk kanıtlı core genişlemesini açtı. RFC-0026/ADR-060/
spec-25 ile PostgreSQL secretsiz exact loopback bildirimi, parameterized TEXT
bind, structured C025/23505, eylem transaction/savepoint'i ve değişmez
migration geçmişi tamamlandı. legacy panel kaynağı dosya slug ön-kontrolünden gerçek
PRIMARY KEY'e geçti; PostgreSQL 16.11'de apply→skip→hash reddi, injection
benzeri değer, UNIQUE dalı ve outer rollback gerçek koşuda geçti. Production
TLS, pool ve multi-process yarışı ayrı açık dogfood kanıtıdır.
Beşinci dilimin `43d04fc` ürün commit'i 509 Zee satırında ilk dayanıklılık
kırığını ölçtü. Bağlantı daha önce hiç kurulamamışsa kapasite geri geldiğinde
restart olmadan iyileşir; kurulmuş client backend sonlandırması sonrası yeniden
bağlanmıyordu. Ardındaki correctness değişikliği yalnız transaction dışı salt
okumaya kapalı-client invalidation, tek reconnect ve tek SELECT tekrarı verdi.
Gerçek PostgreSQL 16.11 provasında öldürülen backend'den sonraki ilk istek yeni
backend'e bağlandı ve sentinel'ı süreç restartı olmadan gördü; süreler, PID'ler
ve temizlik `78cce11` ürün commit'indedir. Write olumsuzu
otomatik tekrar ve satır üretmedi fakat C021 ile uygulamayı sonlandırdı;
COMMIT-kaybı F028'e kadar gerçek enjeksiyonla kanıtlanmamıştı. F027,
transaction sınırı C021'ini 503'e çevirip client'ı
geçersiz kılarak worker'ı sonraki bağımsız read/write için yaşattı; aynı write
tekrar edilmedi ve savepoint durumu sızmadı. Exact saha kaydı `00a659a` ürün
commit'indedir. F028 tipli `db.commit_unknown` → C027 hattını ekledi; wire
proxy COMMIT öncesi kesintide 0, uygulanmış COMMIT'in ReadyForQuery yanıtı
yutulduğunda 1 satır üretirken iki durumda da aynı 503, sıfır retry ve worker
survival gözlendi. Yeni bağlantıdaki iş anahtarı sorgusu ve UNIQUE, bilinçli
aynı-anahtar girişimini tek kayıtta tuttu. Gerçek pool ile medya+DB uzlaştırma
K-163'ün açık production kanıtıdır; exact F028 ürün kaydı `8a12848`
commit'indedir. 492 LOC tabanı;
modül/test/dokunulan dosya, bugfix süresi, sürtünme, workaround ve LSP p95 için
aynı yöntemli 1000+ LOC skor kartına bağlandı.
F029 ürün commit'i `b3cee9a`, 690 Zee satırı ve 4 modülde DB metadata ile
fiziksel dosyayı ayrı eylemlere bölen `hazırlanıyor → hazır/hatalı` protokolünü
kurdu. PostgreSQL `hazır` geçişi reddedildiğinde kalan dosya+metadata sonraki
uzlaştırmada başarıyla tamamlandı. Gerçek dizin çakışmalı dosya yazımı ise
metadata'yı `hazırlanıyor` bırakırken C013 ile worker'ı sonlandırdı. Bu bulgu
web'de request-local C013 → 503, sıfır retry ve worker survival correctness
sözünü açtı. Binary hash/upload ve fiziksel silme/orphan tarama F030'da;
production TLS/pool ise F031'de kapanmıştır. K-333/ADR-159 zee-cekirdek
oturumsuz CV yüklemesi için kabul anında içerik imzası okumayı (ilk 1–64
bayt, küçük harf onaltılık, `dosya-okuma`) açtı; tür tablosu üründe kalır,
antivirüs/polyglot ve içerik türü doğrulaması açık sınırdır. K-336/K-337/ADR-161
web ölçeğini tek komutluk çok işçi profiline (Unix, ortak dinleyici devri,
yeniden başlatma, sağlık uç noktası) ve açılışı `birincil süreç` ile tek
işçiye bağladı; K-341 aynı tekliği elle açılan ayrı portlu süreçlere (Windows
dahil, `.zee` süreç kilitleri) taşıdı. Süreç içi paralel yürütme ve Windows
devri açık sınırdır.
K-324/ADR-157 bu tek kodluk sözü genel istek-yerel hata sınırına çevirdi:
rotada C000 dışı her tanı 500/503/504 ile yalnız o isteği bitirir, worker
yaşar ve operatör stderr'de tek satırlık kayıt görür. K-327 aynı sözü yanıtın
socket'e yazımına genişletti: istemci kopması worker'ı düşürmez.
Zee `395b2e9` değişikliğinin ardından exact final ürün kanıtı `29d30c8` oldu:
C013 503/no-retry verirken worker sağlık isteğinde 200 kaldı; eksik dosya
metadata'sı `hatalı`ya, finalize reddiyle kalan kayıt process restartından
sonra `hazır`a uzlaştırıldı. Aynı kodlu tekrar UNIQUE ile reddedildi ve dosya
hash'i değişmedi. Böylece F029 metin-payload yaşam döngüsü kapandı.
F030, ürünün gerçek binary ihtiyacıyla RFC-0027/ADR-061/spec-26'yı açtı.
Native octet-stream 16 KiB parçalarla temp dosyaya ve SHA-256'ya akar;
no-clobber publish, idempotent silme, listeleme ve hash beklenen hataları
`Sonuç` olarak taşır. legacy panel 970 Zee LOC/4 modül/10 testte normal yaşam
döngüsünü ve temp, DB-hazırlama, rename, tombstone kesmelerinin restart
yakınsamasını PG16.11 üzerinde kanıtladı. F030 kapalıdır. K-329/ADR-061 eki
no-clobber publish'i ayrı bind mount'lar arasında da (rename `EXDEV`) hedef
klasöründe geçici kopya ve atomik adlandırmayla tamamlar. K-332 geçici
`.parca`'yı isteğe bağlar: reddedilen ya da rotaca taşınmayan yükleme istek
sonunda silinir, CSRF başlığı/oturum çerezi olmayan yükleme gövde okunmadan
403 alır. F031/ADR-062 pinned
CA+hostname, yanlış CA/IP reddi, 4 bağlantılık exhaustion, stale replacement,
idle/lifetime ve shutdown ölçümüyle production TLS/pool sınırını da gerçek
PG16.11 üzerinde kapattı. Organik 1000+ LOC bakım kontrolü F032'de kapanmıştır;
managed-provider rotasyonu ve çok-worker toplam bütçe release
tatbikatında açık kalır.
Exact ürün saha kaydı `977cd2a` commit'indedir.
F032/ADR-063 ürün kontrollü yanıtı en küçük yüzeyle açtı: durum yalnız
100..599 literalidir; dinamik response/header builder yoktur. legacy panel'nın
DB-bağımsız `/canli` rotası backend kapalıyken 200 kalırken `/hazir` 503 oldu,
PostgreSQL dönüşünde aynı worker 200'e iyileşti. F014'ün yayımlanmamış/yok
içerik için 200 workaround'u 404 ile emekli edildi. Ürün organik 1037 Zee
LOC/5 modül/12 teste ulaştı; gerçek workspace LSP full-change p95 41,416 ms,
10 dogfood commit'inde dosya medyanı 5,5'tir. Exact final ürün kanıtı
`bb8e1ac`tır. Böylece K-163/V1-P0-36 kapanır; managed-provider/çok-worker
tatbikatı K-169/K-173'e aktarılır; içerik/malware politikası K-170/ADR-066
ile kabul edilen sınır (GB-019) olarak kayıtlıdır.
B-001 çağrı sözdizimi ile B-002 gezme zihinsel modeli gerçek insan
kanıtı gelmeden kapatılmaz. K-494 bu araştırmaları v1.0.0 yayın koşullarından çıkardı.
# 40. Proje felsefesinin korunması
Bu projenin başarısı yalnız compiler’ın çalışması değildir. Başarı; Türkçe konuşan bir çocuğun yabancı syntax bariyerine takılmadan algoritmik düşünceyle tanışması, aynı dilin yıllar sonra onu terk etmeye zorlamaması ve ekosistemin tek bir şirketin kapalı ürünü haline gelmemesidir.
Her yeni özellik şu dört sorudan geçmelidir: Türkçe doğal mı? Deterministik mi? Öğrenilebilir mi? Profesyonel ölçekte savunulabilir mi? Dördünden biri hayırsa özellik yeniden tasarlanır.
# 41. İlk gerçek milestone
İlk kutlanacak milestone web sitesi, logo veya paket registry değildir. Tek bir dosya:
merhaba.dil
ve tek satır:
"Dünyaya merhaba" yaz
Bu dosya kendi lexer/parser/type checker zincirimizden geçip çalıştığında proje doğmuş sayılır. İkinci sembolik milestone, compiler’ın kendi dilinde yazılmış bir parçasını derlemesidir. Son büyük sembolik milestone ise kendi compiler’ının kendisini derlemesidir.
# 42. Son söz
Amaç yalnız yeni bir syntax üretmek değil; Türkçe konuşan insanların bilgisayara kendi dillerinin düşünme ritmiyle kesin talimat verebildiği, öğrenme ile profesyonel üretim arasındaki duvarı azaltan kalıcı bir teknik eser bırakmaktır.
Projenin temel cümlesi değişmez: Çocukların kullanabileceği bir dil yapacağız; çocuk dili yapmayacağız.

K-195 Windows dağıtımında statik CRT ve iki temiz klon üretimi uygular; exact `c7e3d04` kaynağında üç platform eş-hash/DLL/program/LSP kanıtı geçti. Native backend ve self-hosting tamamlanmış değildir.

K-195 ilk Windows çift-klon koşusu eş-hash kapısında kaldı; artefakt
üretilmedi. Yeni MSVC linker tarifi `/Brepro` ve provenance
`targetRustflags` alanını birlikte günceller; exact tekrar kanıtı gerekir.
Eş olmayan byte'lar ayrı `yayinlanamaz-surum-farki` tanısında saklanır,
sürüm/kurulum kümesine girmez. Benchmark tarihçesine yeni satır yazılmadı.

K-195 kapanma: `c7e3d04adf27905ade8b622d24bd76762123d2dc` kaynağındaki
[38244549913 tatbikatı](https://github.com/itwise-bilisim/zee/actions/runs/38244549913)
üç platformda geçti. Windows iki temiz klonda eş hash, dinamik CRT importu
yok ve kur/program/LSP/kaldır başarılı. İndirilen byte'lar metadata ile
ayrıca eşleştirildi; ham rapor/provenance kalıcı fixture'dadır. İlk Windows
reddi korunur. K-192 temiz Windows/macOS, minimum OS/linker-SDK kanıtı
ayrı açık kalır; native Zee backend ve self-hosting tamamlanmış değildir.

K-196 linker/SDK kayıt dilimi exact üç platform kanıtıyla kapandı: release iki klonun gerçek link
komutunu, program path/hash/version ve SDK referanslarını provenance'a
bağlar. Unix `-v`, MSVC `/VERBOSE:LIB` tarifte görünür; Python 3 build kanıtı
aracıdır, runtime bağımlılığı değildir. Eksik kanıt yayımlanmadan reddedilir.
Exact b153064 kaynağı/run 38252942210 üç platformda geçti; minimum OS/temiz Windows-macOS ve
bütün native C araçlarının kaydı tamamlanmış gösterilmez. Performans
baseline'ı/tarihçe satırı üretilmedi; ADR-045/049 kuralları korunur.

K-192 ek kanıt: exact `e0f5363` Linux ikilileri AlmaLinux 9.8 minimal
userland/glibc 2.34 üzerinde ağsız, read-only, ayrıcalıksız program ve LSP
provasını geçti; Rust paketleri/PATH araçları yok. [Ham rapor](temiz-almalinux-runtime-kaniti-2026-10-12.json).
Bu seçili amd64 emülasyon provası tüm dil IO davranışları, minimum kernel
ve temiz Windows/macOS garantisi değildir; K-192 kısmen açık kalır.

K-197 temiz Windows runtime provası exact kanıtıyla kapandı; exact release kaynağı/hash, immutable Nano Server image,
ContainerUser/network none/read-only bind ile program ve LSP denenir.
Nano Server program/LSP sonucu geçti; masaüstü/minimum OS ve bütün IO
desteği ayrı açıktır. Release/prova kaynak SHA'ları ayrı kaydedilir.
ADR-068/GB-034; spec/RFC/tanı/API/production Rust katmanları ve benchmark
tarihçesi değişmez.

K-197 kapanma: release c7e3d04, prova 27c0fa9/run 38253777857/job
114826470199. [Ham rapor](temiz-windows-runtime-kaniti-2026-10-12.json),
[defter](temiz-windows-platform-kaniti-v1.tsv); Nano Server 10.0.26100.33438
program/LSP geçti. Kurulum/kaldırma, desktop/minimum OS ve bütün IO ayrı.

K-196 kapanma: b153064/run 38252942210; iki klon eş hash ve gerçek
kur/program/LSP/kaldır üç platformda geçti. GCC 13.3.0, Apple Clang 21.0.0
+ SDK 26.5, MSVC FileVersion 14.51.36260.0 + SDK 10.0.26100.0 dört
link kaydında doğrulandı. Ham runtime/provenance ve artifact hash'leri
[platform defterinde](derleme-platform-kaniti-v1.tsv) korunur. K-192 minimum OS, bütün native C
araçları ve fiziksel temiz makine kanıtı ayrıca açıktır.

K-198 temiz Server Core kurulum/kaldırma dilimi exact kanıtla kapandı; exact source/
byte/script hash'leri, Türkçe boşluklu ContainerUser dizini, manifest
path/hash/source, program/LSP ve kaldırma yokluk kanıtı istenir. Gerçek
Windows koşusu geçti; desktop/minimum OS/fiziksel macOS ve bütün IO
tamamlanmış gösterilmez. ADR-068/GB-035. Spec/RFC/tanı/API, production
Rust katmanları, release dosya kümesi ve benchmark tarihçesi değişmez.

K-198 kapanma: release b153064/prova 33176cf/run 38255788989/job
114833388588; stock Server Core 10.0.26100.33438'de Rust kurulmadan
Türkçe dizine kur/program/LSP/kaldır geçti. [Ham rapor](temiz-windows-kurulum-kaniti-2026-10-12.json)
ve [kimlik/hash defteri](temiz-windows-platform-kaniti-v1.tsv) kalıcıdır.
ContainerUser/network none/read-only bind; host kernel, fiziksel/desktop
minimum OS ve tüm IO kapsamı ayrı açıktır.

K-199 Cargo compiler/wrapper pin düzeltmesi üç platform exact kanıtıyla kapandı: helper
exact kurulu rustc executable path/version'ını Cargo RUSTC'ye bağlar ve
wrapper/config seçimini boş değerle kapatır. Önce helper 1.93.1 bildirip
Cargo RUSTC ile 1.97.1 çağırabiliyordu. Resmî release/offline girişi
ambient compiler/wrapper seçimini korumaz; custom geliştirme wrapper
kendi Cargo çağrısıyla kullanılır. Gerçek küçük Cargo poisoned ENV/config
provası exact 22ea2b8/run 38259341995 üç platformda geçti. ADR-068/GB-036; dil spec/RFC/
tanı/API/production Rust kenarı ve release dosya kümesi değişmez.

K-199 kapanma: 22ea2b8/run 38259341995; Linux/macOS/Windows gerçek
Cargo/build-script/ikili Rust 1.93.1, empty wrappers ve temiz source
kanıtı [kalıcı defterde](rustc-pin-platform-kaniti-v1.tsv). Helper/prova/pin
hash'leri kaynakla ayrıca eşleşir. Tam Zee release ve bütün Cargo
profil/linker/native C ayarları bu dar probe'un kapsamı değildir.

K-200 macOS C/Rust deployment uyum kapısı kapalı: final minos 11.0
bildiren eski derlemede C nesnesi 27.0 idi. Resmî release exact Rust
default deployment'ını C/Rust'a ortak export eder; iki klon native .o
başlık/hash kanıtı provenance'a girer. Yerel sonrası 24/24 nesne 11.0
ve program/LSP geçti. Exact kaynak `44fba404c79762aff1698a07978c79ea069a59df`,
run 38263264133 üç platform iki-klon/kurulum/program/LSP/kaldırma kapısını
geçti; macOS a/b klonlarında ayrı ayrı 24 nesnenin minos değeri 11.0. Gerçek
macOS 11/minimum OS/tüm native alt süreç desteği değildir. ADR-068/GB-037;
spec/RFC/tanı/API/production Rust katmanı ve release dosya kümesi değişmez.

K-201 native C/archiver driver çağrı kaydı hazırdır; iki klonda compile ve
archive zorunlu, paket/argüman/executable path/hash ve sürüm sorgusu sonucu
provenance'a eklenir. Exact kaynak 25b6882/run 38349601833 üç platform release kanıtı geçti.
pkg-config/vcpkg, driver iç alt süreçleri ve minimum OS K-192'de ayrıca
açık kalır. Ayrıntı [derleme rehberinde](derleme-ve-bagimliliklar.md).

K-202: ana GitHub/CI deposu `merbay-erp/zee`; `itwise-bilisim/zee` yalnız
ayna ve repository Actions kapalıdır. SBOM/provenance yeni ana kaynak
URI kullanır; eski CI/fixture kanıtları tarihsel bağlantılarıyla korunur.

K-204: sır taramasının dört kamuya açık belge yanlış pozitifine yalnız
immutable fingerprint/kaynak satırı hash doğrulaması uygulandı; yeni
anahtar exit 1/REDACTED testi, default kurallar ve iki tarama korunur.
K-202 beyan sonrası türetilen kanıt özeti yenilendi.

13 Ekim [dış inceleme eşlemesi](dis-inceleme-2026-10-13.md) K-205 olarak
izlenir. PostgreSQL ön-limit sonuç toplama K-206, ad çözümleme/LSP maliyeti
K-207 dilimidir; gerçek kullanıcı kanıtı ve core freeze sınırı sürer.

K-207 başarılı ad çözümlemesini hash üyeliğine taşıdı; full ad listesi
yalnız A001 önerisinde üretilir, A002 ve exact-ad kararı değişmez. Oracle
26.624 karar, golden/morfoloji/LSP ve mimari kapıları geçti; exact önce/
sonra performans kanıtı açık. K-206 PG sonucu bellek deneyi GB-041 olarak
orta/açık kaydedildi; 16 MiB sonuç bütün driver belleği tavanı değildir.

K-207 ilk exact ölçümü: 29be85b → 94de420 aynı M4/Rust/release/25+2
koşulunda 20k p95 22.169,906 → 2.961,638 ms. Raw sample ve tarihçe
[ölçümlerde](olcumler.md). Kapsam maliyeti ve 1 sn hedefi açık;
incremental parser/cache veya genel platform SLA eklenmedi.


K-207 kapsam dilimi kapalı: temiz exact 9e80b69 release/25 örnek/2 ısınma
20k LSP p95 165,137 ms; aynı exact kaynakta 1800 sn/264.343 döngü soak
geçti. Derleyici RSS medyanı 8.144→8.160 KiB, LSP 19.088→17.568 KiB.
Ham örnek/çevre ve tarihçe [ölçümlerde](olcumler.md). 728/728 faz,
26.624 ad oracle ve 4.096 kapsam işlemi oracle karşılaştırması geçti.
K-207 KISMEN; full didChange ve incremental/cache kapasitesi açıktır.

K-206 native okuma akış toplamasına geçti: sonuç sınırından sonra çıktı
biriktirilmez; borrowed metin kopyalanmadan denetlenir. Hata önceliği ve
mevcut read retry/transaction/API korunur. Tek wire satırı/driver RSS
bütçesi GB-041'de açık; exact native kabul ve RSS kaydı aşağıdaki kapanışta saklıdır.

K-206 akış toplama dilimi kapalı: source f2ba654, temiz beyan/ölçüm
6463a7f; 731/731 faz ve gerçek native oracle/transaction kabulü geçti.
64×1 MiB sonuçta native süreç RSS 128,77→23,81 MiB, tek 64 MiB satırda
136,77→72,72 MiB; üç vakada sonraki sorgu başarılıdır. Bir örnek/sıfır
ısınma gözlemi, genel RSS garantisi değildir. [Ham kanıt](incelemeler/k206/README.md).
**K-206 KISMEN:** tek wire satırı/driver sınırı ve GB-041 açık kalır.

K-206 tedarik hazırlığı: upstream protokol Rust src byte'ları değişmeden
local patch kimliği compiler/fuzz lock ve doğrulanmış SPDX kaynak/tree
hash ile kaydedildi. GB-042 kapalı; GB-041/erken wire sınırı açık.
Offline vendor ve iki-clone release kabulü kapanış öncesi beklenir.

K-206 path patch iki-clone kabulünde reddedildi; yalnız kaynak kimliği
exact ana repo Git SHA pinine çevrildi. Protokol davranışı değişmedi.
SBOM yerel + Git blob tree hash eşitliği ve exact lock source ister;
v2 kayıt etkin, v1 tarihsel. Yeniden offline/release kanıtı beklenir.

K-206 dependency kimliği dilimi kapalı: source 9dae3e6, temiz beyan/
ikili üretimi ab8e97e. 735/735 faz, git pin/blob/tree SBOM, offline vendor
163 paket ve iki temiz klonda eş dil/dillsp SHA-256 geçti. Yerel macOS
kabulüdür; [ham kanıt](incelemeler/k206/source-identity/README.md).
Path kaynaklı başarısız iki-clone koşusu da saklanır. Protokol src byte'ları
upstream ile aynıdır; GB-041/32 MiB erken wire guard hâlâ açık kalır.

K-206 erken header kabul tasarımı: iki ayrı backend parser'ı kapsayan
typed 32 MiB aday yama bağımsız geçici crate'te 34/34 testle doğrulandı.
Aktif dependency pin değişmedi; üretimde mesaj sınırı etkin değildir.
Transaction durum temizliği, read retry engeli ve exact immutable kaynak
entegrasyonu açık; GB-041 kapatılmadı. [Kabul tasarımı](incelemeler/k206/frame-guard/README.md).

K-206 aday protokol kabulü clean c68af0f üzerinde kapandı: iki parser'da
34/34 bağımsız lib test, native 5 vaka, typed io cause ve kopan transaction
yazısının kalıcı olmaması doğrulandı. Ham JSON/log [kayıttadır](incelemeler/k206/frame-guard/README.md).
Bu yalnız adayın kabulüdür; aktif pin, Zee session/retry/RLS cleanup
entegrasyonu ve GB-041 açık kalır. Compiler fazı 735/735 geçti.

K-206 wire entegrasyonu: compiler/fuzz protokolü exact 1ffdb584 .2 kaynağına
pinlidir. İki parser'da 32 MiB length reddi, typed C025 verisi, read retry
engeli ve geçersiz transaction/request-local cleanup uygulanır. Gönderilmiş
COMMIT sonrası bağlantı kaybı C027 olarak korunur. Native loopback kabulü
okuma, büyük Notice üreten write, nested/RLS ve deferred COMMIT'i kapsar.
GB-041 bu kaynakta uygulandı; exact temiz kaynak, vendor/iki-clone ve
sürekli kapı kabulü henüz beklenir. Global RSS sözü verilmez.

K-206 wire security dilimi kapandı: source 7836b73, clean beyan/kanıt
a4e1045; native 13 vaka, 736/736 faz, offline vendor 163 ve iki-clone
release geçti. GB-041 kapalı; global RSS garantisi ve sürekli geniş
fault-proxy matrisi değildir. Exact ham kanıt
[buradadır](incelemeler/k206/frame-guard/README.md).

## K-208/K-209 — Zee çekirdek legacy giriş ve audit IP

Gerçek ürün talebi ve exact köken dogfood/zee-cekirdek altında korunur.
K-208 bcrypt $2a/$2b/$2y yalnız doğrulama (maliyet 4–14, 72 UTF-8 byte
sınırı), K-209 trusted `istemci adresi` Metin ifadesidir. Node vektör,
real worker proxy/socket/IPv6/spoofed XFF, CLI boş değer ve replay testleri
mevcuttur. RFC-0030 geçici kabul/ADR-082; yeni özet Argon2id kalır.
Ürün upgrade/migration/audit saklama işini kendi tarafında yapar.
K-174 syntax gözlem penceresi gerçek K-209 grammar değişikliği nedeniyle
2026-10-13–2026-11-10 olarak yeniden başladı; B-001/B-002 açık.
Tam faz, source beyanı ve vendor/release kapanışı beklenir.

K-208/K-209 kapandı: feature source 2c355ef, clean beyan/ikili kanıt
daaa3ea. 742/742 faz, Node crypto ve gerçek HTTP/CLI/trace kabulü,
167 paket offline vendor ve iki-clone binary eşitliği geçti.
[Ham kayıt](incelemeler/k208/README.md) yerel macOS kanıtıdır; V1
usability/RC/signed release ve sunucu dağıtımı değildir.

### ürün E özelliklerinin ana kaynak hattı — K-213

[ADR-086](../adr/086-site-hatlarinin-birlestirilmesi.md) mevcut ürün E
parola üretimi/TOTP/SMTP, rota birimi, görünüm, görsel ve gizli değer
yüzeylerini K-208/K-209 bcrypt/IP ile aynı hatta toplar. Ürün kabulü
dosya kontrolüyle değil bütün proje `dil dene .` ile alınır. Ham ürün E
şablonu normal katalog üretimini ister. Exact source/CI kapanışı beklenir;
canlı dağıtım ve otomatik parola göçü bu işte yapılmaz.

K-213 clean source kabulü: source e09493e, beyan/ikili/test 0531432;
769/769 faz, beş bütün proje 242/242, 187 paket offline vendor ve
macOS arm64 iki-clone eşliği geçti. Exact [kayıt](incelemeler/k213/README.md).
İlk Linux CI'ın test Git kimliği bağımlılığı düzeltildi; son uzak CI
kapanışı beklenir. Canlı dağıtım ve otomatik parola göçü açık kalır.

K-213 compiler gerçekleme/test/belge dilimi kapandı. Eski ürün E
sunucu hattı ile master aynı kaynak geçmişinde; ürün CI/sunucu pininin
bu kaynağa geçirilmesi ve canlı giriş/IP kabulü ürün tarafının işidir.
Otomatik bcrypt→Argon2 ürün göçü henüz uygulanmadı.

### K-214: Anonim açık depo kanıtı

Müşteri ve altyapı kimliği anonimleştirildi; yeni içerik hash politikasıyla
CI içinde denetlenir. Eski geçişler K-214 sırasında maskeli dökümle ayrı
karar bekledi; K-215 için kullanıcı temizliği onayladı. Tarihsel ölçümler
eski kaynak kimliklerini korur; yeniden açılış ve
GitHub PR önbelleği temizliği ayrıca onay/teyit ister. [Kayıt](incelemeler/k214/README.md).

### K-215: Önceki ürün geçişleri ve bağımsız yerel yama

K-214'te ayrı bırakılan geçişler kullanıcı onayıyla anonim kaynak soy ağacına
taşınır; eski fingerprint istisnaları kaldırılır ve ilk commit dahil tüm ata
geçmişi denetlenir. Compiler/fuzz PostgreSQL yaması path bağımlılığıdır;
derleme self Git deposu veya credential gerektirmez. SBOM gerçek build
commit'ini ve yerel paket baytlarını kayıtlı SHA-256 ile doğrular.
Tarihi ölçümler yeni kaynakta koşulmuş sayılmaz. GitHub PR refs/cache teyidi
ve yeniden açılış onayı açıktır; depo gizli kalır.

K-215 yerel makine doğrulaması tamam: 771/771 test, bütün yayımlanmış
ref geçmişinde sıfır gizlilik eşleşmesi ve iki temiz klon ikili eşitliği.
Güncel master uzak CI'ında altı iş hesap ödemesi/harcama limiti nedeniyle
başlamadı; test adımı sıfır. Linux/Windows ve uzak kapı kanıtı açık kalır.
[Hesap engeli kaydı](incelemeler/k215/ci-hesap-engeli.json) ve GitHub destek
teyidi tamamlanmadan yeniden açılış hazırlanmış sayılmaz.

### K-216: Git2 ve Gitsrv üzerinde koşular

Kullanıcı CI koşularını özel Git2/Gitsrv sistemine taşıdı. Ana GitHub kaynağı
merbay-erp/zee, Enterprise yalnız aynadır; ikisinde Actions kapalıdır.
Forgejo akışı tam Linux faz/kalite, gizlilik/sır, tedarik/offline vendor ve
WASM kapılarını exact seçili kaynakta çalıştırır; ilgisiz özel dal/etiket
almaz, PR kodu otomatik çalıştırılmaz. Uzak sonuç doğrulanınca kaydedilir;
Windows runtime kanıtı ve GitHub destek teyidi açık kalır.
[Karar](../adr/088-git2-gitsrv-kosulari.md).

## K-217 — Tek merkez ve dal incelemesi

Ürün talebi §2: site temiz içerik, issue formları, özel Forgejo MSVC
çapraz akışı ve incelenmiş action pinleri ana hatta uygulanır. Snapshot
compiler/CLI genişlemesi core freeze kanıt zinciri olmadığı için kapatılır.
Dal yedekleri özel; uzak silme ve CI teyidi henüz açıktır.
[Dal kararları](incelemeler/k217/README.md). Dil/spec/tanı/API değişmez.

### K-218 — Bellek oran backend'i

[ADR-089](../adr/089-bellek-oran-deposu.md) ile `--web-oran-deposu bellek`
güvenli proxy'de süreç başına oran sayacı seçer; varsayılan ortak dosya kotası
korunur. Oturum/revoke kalıcı paylaşılır. Çok worker ve restart ortak kota
vermez; proxy'de ortak limit gerekir. PostgreSQL ve §3/2 kota ayarı/tahliye
açıktır. Exact 1800 sn soak ve gerçek ürün yük kabulü kapanış kanıtına eklenir;
yalnız yerel ilk testlerle performans/sürüm hazır ilan edilmez.

K-217/K-218 kapanış (14.10.2026): §2 dalları temiz içerik/gerekçeli kapatma
ve exact lease silme ile tek master'da toplandı. Süreç başına bellek oran
seçimi gerçek ürün yükünde 54→2638 tek-worker ve 54→5079 iki-worker
istek/sn gözlemiyle, exact 1800 sn soak %0 RSS büyümesi ve Gitsrv #24
başarılı sürekli akışıyla kabul edildi. Kaynak 4e351d34, exact beyan 5a3cb270,
uzak kanıt 4077efe28; [tam kanıt](incelemeler/k218/README.md). Varsayılan
ortak kota ve kalıcı oturum paylaşımı korunur; explicit bellek seçiminde
proxy ortak saldırı bütçesi gerekir. Windows runtime/RC/usability ve
§3/2–5 açık kalır; bu değişiklik V1 hazır veya canlı yükseltme değildir.

### K-219 — Bellek oran ayarları

[ADR-090](../adr/090-web-oran-ayarlari.md) / RFC-0032 ile yalnız explicit
bellek backend’i için `--web-oran-siniri`, `--web-oran-kapasitesi` ve
`--web-oran-doluluk` eklenir. Varsayılan 100/60 sn, 32768 ve reddet;
en-eski yalnız uç nokta pencerelerini çıkarır, login/CSRF canlı sayaçları
korunur. Tahliye ile uç nokta kotası sıfırlanabilir; proxy ortak saldırı
bütçesi gerekir. Dosya backend’i ve kalıcı oturum paylaşımı değişmez.
Kod/test/spec aynı dilimdedir; exact 1800 sn soak, 786/786 yerel faz, ürün
kapasite yükü ve Gitsrv #26 kabulü [kanıt sayfasında](incelemeler/k219/README.md)
tamamlandı. Ürün sunucusu yükseltilmedi.

K-563 kapsamında [varsayılan doluluk kuralı](web-production-profili.md)
dosya ve bellek depoları için netleşti. Tablo doluyken mevcut sayaçlar
işler. Yeni anahtar için yer açılana kadar erişim sınırlı kalır.

### K-220 — Ürün HTTP POST ve başlıklar

[ADR-091](../adr/091-http-post-baslik-ve-gizli-ortam.md) / RFC-0033: native
HTTPS GET/POST, başlık ve metin gövde, açık 1..30000 ms süre; Metin sözlüğü
Sonucu (`durum`, `gövde`). Ortam sırları yalnız explicit ana proje listesiyle
okunur; yeni sır taşıyan işlem iz kaydında/replay’de kapalıdır. Kanonik HTTP
JSON helper bool/metin ayrımını korur. Eski GET ve Rust facade değişmez;
WASM yeni native adaptörü açmaz. Ürün Turnstile helper ve yerel TLS testleri
aynı dilimde; 801/801 yerel faz ve Gitsrv #29 [kabulü](incelemeler/k220/README.md) geçti.
Sunucu/ürün rotası ve otomatik kayıt/e-posta entegrasyonu ürün tarafındadır.

K-220 / K-174: exact gerçek ürün talebiyle üç contextual kalıp eklendi; syntax gözlem penceresi 14.10.2026–11.11.2026 olarak bilinçli yeniden başladı. Core freeze ve insan/RC kapıları sürer; V1 tamamlandı olarak gösterilmez.

## İnceleme §3/4 — HTML temizleyici ertelendi

14 Ekim 2026 ürün sahibinin güncel talebi: `cekirdek/kaynak/alanlar.dil` richtext alanı düz metindir; `guvenliParagraflar` satırları `html güvenlisi` ile kaçışlayıp sabit etiketler üretir. Ürün tarafının beş veritabanı taramasında HTML etiketli kayıt 0 olarak bildirilmiştir; AI içerik kaynağı yoktur. Mevcut satır içi biçim eksikliği ürün işlemiyle giderilebilir, bugün yeni dil yüzeyi açılmaz. Gerçek HTML içe aktarma kaynağı gelirse dosya kanıtıyla yeniden değerlendirilir. Sıradaki inceleme maddesi §3/5 LSP yeniden analiz maliyetidir.

### Ürünleşme K-221

A6(1) bilinmeyen CLI seçenek reddi minimal correctness dilimidir.
A6(2) genel config ve sürüm yöneticisi tamamlanmış değildir; K-174
syntax freeze, insan kanıtı ve RC kapıları açık kalır.

### Ürünleşme kabul matrisi

[39 işlik plan](urunlesme-plani.md) onaylı kapsamı ve gerçek durumları
ayırır. K-222 hermetik TLS/NULL, K-223 anonim helper, K-224 pilot/kanıt ve
K-225 doğrudan spec testleri aynı dalgada yürür. RC kapıları açık kalır.

K-226 build kimliği compiler anlamını genişletmez; yeni temel surum sahibi
ve CLI/LSP kenarları ADR-093/katman fixture'ıyla incelendi. Readiness,
canlı worker yükseltme ve V1/RC insan-platform kabulü ayrı açıktır.

K-229 biçimleyici --denetle CI dilimi tamamlanır; lint/artımlı LSP/JetBrains
kapasitesi bundan çıkarılmaz. Mevcut formatter/parser sınırı korunur.

K-228 göç planı mevcut PostgreSQL CLI kapasitesini tamamlar; canlı ürün
rol ve Python betik geçişi ayrı kabul ister, yeni genel DB API/ORM yoktur.

K-223 anonim rehash helper'ı gerçek PostgreSQL kampanyasında 7/7 native
vakayla ek kanıt taşır; live login/göç ve C027 ağ-fault kabulü açık kalır.

K-234 zee-ayar-1 runtime config mevcut host seçenekleriyle sınırlıdır;
unknown security ret/capability guard vardır. Genel ayar sistemi ve önceki
küçük sürüm rollback, gerçek ürün korpusu kanıtına bağlı açık kapasitedir.

K-232 MIME yerel typed/native e-posta kapasitesidir; genel binary değeri,
PDF işleme, queue, cron, provider retry ve canlı ürün kabulü değildir.
Core freeze ürün gerekçesi ve yeni contextual kalıp K-174'e kayıtlıdır.

K-233 yerel offline pin seçimi pilot kapasitesidir. Standart dil PATH
seçimi, rustup/kur-kullan/proje.kilit ve gerçek yayın anahtarı/dağıtım
entegrasyonu henüz açık; sentetik bundle release kanıtı gösterilmez.

K-236/GB-060 committed SMTP AUTH echo sızıntısını native/runtime C029
maskesiyle kapatır; üç gerçek hedefli test ve loopback `smtp` regression
kullanıcı hata metninde ham/geri çözülebilir credential bulunmadığını sınar.
Genel sır taint sistemi, P09 queue/retry, canlı SMTP/ürün kabulü veya
K-237 yanıt okuma bütçesi bu düzeltmeden tamamlanmış sayılmaz.

K-237/ADR-100/GB-061, beş helper ve native LF-yok corpus ile mevcut 16 KiB SMTP tahsis/tüketim açığını kapatır; K-236 maskesi korunur. P10/P34 için dar bytecap kanıtıdır. Queue/provider/ürün, global RSS/TLS iç tampon ve plain toplam deadline kapasitesi çıkarılmaz; immutable performans tarihçesi/iş yükü aynı, kalıcı state yoktur. Exact kaynak/provenance ve yeni uzak CI ayrı kayıttır.

K-238/ADR-101/GB-062 güncel RustSec nedeniyle iki lock'taki rustls'i
0.23.46ya taşır; ureq 3.4.0 ve production dil yüzeyi korunur. Dört advisory
standart ring config'te ayrı exploit kanıtı sayılmaz; iki-graph deny,
HTTP/tedarik ve offline vendor kabulü yeni exact kaynağa bağlanır.
P33 tam audit, P06/P30 signed release, platform/insan/ürün ve uzak CI
kapıları bundan kapanmaz; benchmark tarihçesi yeniden yazılmaz.

[14 Ekim teknik teslimi](urunlesme-sonucu-20261014.md) temiz
`2e970e47d59e2408eff836cdacef9bd0fe0b3028` kaynağında 887/893 faz
(0 başarısız, 6 dedicated atlama), native TLS/bütçe 5/5, göç 1/1, CAS 7/7
ve sürekli güvenlik/sır kabulünü taşır. [K-241 / ADR-102](../adr/102-surum-klonu-ve-build-kimligi.md)
sonrası [kanonik iki-klon/gerçek kimlik kanıtı](incelemeler/urunlesme-20261014/final-2e970e4/build-proof.json)
macOS'ta a/b/çıktı exact SHA, `dirty: false` ve eş hash kabulünü geçti;
P02 yerel kabul, P06 kısmi, P37 sürekli kalır. Yeni exact Linux/Windows,
imza ve RC kapıları ayrıca açıktır. a2b8557 dirty kimliği reddi ve e9145844
ara koşuları kendi SHA'larında tarihsel kalır; checksum JSON biçimi
düzeltmesinde yeni sır istisnası açılmadı. Takip belge commit'i test HEAD'i değildir.
39 plan maddesinin bütünü kapanmadı: gerçek ürün korpusu ve kabulü yanında
P09/P13/P14/P25 gibi eksik kod kapasitesi de açık kalır. Lisans bekletme,
sınırlı pilot ve insan/fiziksel/uzak CI/RC sınırları korunur.

### K-242 / K-243 — Yerel kanıt ve kaynak aracı devamı

[Devam raporu](urunlesme-devam-20261014.md) K-242 on bir native senaryoyu
(yedi TLS, dört owned loopback fault/kontrol) ayrı exact kaynak kanıtıyla
izler. C027 ve otomatik tekrar etmeme korunur; canlı login/ürün/provider,
RSS/full fault, fiziksel platform ve RC kabulü buradan çıkarılmaz.
K-243 kaynak ZIP tek snapshot, UTF8 ve canonical çıktı sınırını gerçek
Git testleriyle kapatır. Python3 stdlib araç bağımlılığıdır; compiler
semantiği, spec normları, public facade ve core freeze aynı kalır.
39 maddelik ürünleşme planının tam kabulü ve bekleyen dış kanıtlar açıktır.

K-244/GB-067 literal kaldırma yerel resmî geçici PowerShell macOS
koşusunda önce/sonra ve altı senaryo kanıtlıdır. Receipt/checksum/Zorla
aynı kalır; Windows Cargo dalı ve tatbikat aynı native fixture'a bağlıdır.
Yeni uzak CI, fiziksel Windows ve minimum OS bu yerel sonuçtan kapanmaz.

Temiz `316a313ed6798d084450097d79281dce7f3fc82d` devam kabulü
888/894 faz (0 başarısız, 6 dedicated atlama), ayrıca native 5 TLS/1 göç/11
parola-COMMIT ve Mac PowerShell6/6, sürekli güvenlik/sır ve exact1146
kaynak ZIP eşliğiyle tamamlandı. [Devam raporu](urunlesme-devam-20261014.md)
kapıları aynı SHA'ya bağlar; takip belge commit'i yeni teknik checkpoint
değildir. 2e970e4 iki-klon ikilileri tarihsel kalır; full ürün/insan/platform,
uzak CI/lisans/signed release ve RC sınırları açıktır.

K-248/ADR-108 gerçek LSP yüzde UTF-8 dosya yolu arızasını minimal byte
çözümü ve native stdio birim regresyonuyla giderir; exact source/provenance
ve temiz c67a69e faz kabulü tamamlandı. Yeni core özelliği veya platform kabulü yoktur.

K-245/P25 credential host pilotu (ADR-105/GB-068) mevcut env izinlerini
koruyan POSIX dosya köprüsüdür;14 actual vaka native allowlist/SMTP dahil
yürütülür. Temiz c67a69e host14 kabulü tamamlandı; Windows/systemd/canlı
ürün ve file-native sır inheritance sınırı tam P25 olarak kapanmaz.
K-339 (ADR-105 eki/GB-135) file-native dilimi kapatır: native CLI proje
gizli değer bağlarını `$CREDENTIALS_DIRECTORY` dosyasından nofollow, sahip/mod,
boyut ve çakışma denetimiyle doğrudan okur; değer çocuk ortamına dönüşmez.
Gerçek systemd unit kabulü, rotasyon ve Windows karşılığı açıktır.

K-246/P13 (ADR-106/GB-069) worker host identity+ayrı readiness ve sahipli
cleanup pilotudur; public launcher cleanup bug'ı temiz c67a69e üzerinde 25-vaka kabulüyle kapandı.
Tam request drain/reload/metrics açıktır; P14 socket devri çok işçi grubu
için K-343 (systemd soket etkinleştirmesi) ile kapandı, tek süreçli worker ve
re-exec devri açıktır.
K-247/P09 (ADR-107/GB-070) dar idempotent SQL queue helper'ıdır;11 native
PG crash/COMMIT observer ve16 validator temiz c67a69e kabulündedir. Canlı ürün adoptionı, SMTPretry ve full P08 açık kalır.

K-249/P21 (ADR-109/GB-071) tek anonim TR–EN article fragmenti, plain
Metin slotları ve sabit sözlüktür. Dört kaynak testi, yedi native CLI
snapshot/XSS/ret senaryosu mevcut grammar/API ile temiz c67a69e kabulündedir. Genel layout/i18n ve gerçek ürün/P08 kabulü açıktır.

K-245–K-249 [temiz pilot kabulü](urunlesme-pilot-k245-k249.md)
`c67a69e6ed9c24c4a540a55eeaaa986a348a2de3` üzerinde 895/901 faz,
0 başarısız/6 dedicated atlama; ayrıca 28 PostgreSQL, credential14,
supervisor25 ve iki Python sürümünde TR–EN7+4 ile kanıtlıdır. İki temiz
klondan Mac ARM64 ikilileri eş ve dirty=false; yeni sır istisnası yoktur.
Lisans/insan/fiziksel/tam ürün/uzak CI/RC kapıları ve genel P09/P13/P14/
P21/P25 kapsamı açık kalır. Takip belge commit'i test kaynağı değildir.

### K-252 mutlak SMTP bütçesi

Gerçek LF-siz slow-trickle correctness dilimi [ADR-110](../adr/110-smtp-mutlak-sure-butcesi.md) ile native plain/MIME ortak deadline kullanır. Bu düzeltme canlı SMTP sağlayıcı kabulü ya da yeni özellik değildir; exact ortak kabul henüz açıktır.

## K-250 — PostgreSQL statement fault kanıtı

[ADR-111](../adr/111-postgresql-statement-fault-kaniti.md): gerçek 40P01 ve
40001, no-retry sayaçları, outer rollback onayı ve bağımsız durable observer
iki native vakayla sınanır. Dedicated TLS kapısı yedi vakadır; COMMIT
belirsizliği ADR-103/C027 olarak kalır. Çalışma ağacı native7/strict9 geçti;
temiz exact ortak kabul ayrıca gereklidir; provider/full fault matrisi açık.

## K-251 — DB ve göç hazırlık probu

[ADR-112](../adr/112-db-goc-hazirlik-probu.md), mevcut CLI ile uygulama
sahipli tek seferlik DB+migration gate üretir. Native13/strict10 yerel aday
kabulü vardır; compiler özelliği yoktur. DB/worker nesli değişince yeniden
prob gerekir; continuous/TTL, request metrics/drain/config reload ve P14
socket devri açık kalır. Gerçek ürün/platform adoptionı ve exact ortak temiz
kabul ayrıca gereklidir.

## K-253 — Native Unix graceful shutdown

[ADR-113](../adr/113-native-web-sigterm-drain.md), gerçek B5 ürün ihtiyacını
anonim native listener reproducer'ına bağlar. Yeni grammar/CLI/API yoktur;
SIGTERM mevcut admitted handler'ı bitirir, yeni admission durur ve idle
listener kapanır. Supervisor default5s korunur, max60s/explicit55s fırsatı
vardır; dış grace sonunda KILL/cleanup sürer. Native4/guard3 ve eski host25
stage kanıtıdır; exact kaynak/beyan ve final soak1800s kabulü ayrıca gerekir.
Bu semantic-change/dogfood-change'dir; bug fixed_by kaydı icat edilmez.
Metrics, Windows signal drain, tüm backlog/P14 socket/overlap ve adoption açıktır.

## K-255 — P19 mevcut LSP ölçümü

**Yerel ölçüm dilimi kapalı.** Temiz021bff4 release25örnek/2ısınma
LSP2k–20k p95 7.490/18.227/53.784/177.321ms;
[actual raw proof](incelemeler/urunlesme-20261014/k255-lsp-olcum/measurement.json)
ve immutable tarihçe eklendi. Komşu yerel işler varken gözlemseldir, hard eşik
ve yeni baseline yoktur. Gerçek ürün200ms/cache/lint/JetBrains ve P19bütünü açık.

## K-254 — Ayrı SQL kira sahibi heartbeat

[ADR-114](../adr/114-ayri-sql-kira-heartbeat.md): mevcut SQL-only job satırı
handler'da kilitliyken ayrı lease satırı yenilenir. Lease30s/toplam120s/24renew;
immutable0002 geçişi, old-generation fencing ve mixedv1/v2 ret sınırı vardır.
Dedicated21 native+24validator stage kabulündedir; final exactclean ayrı.
Dispatcher/cron/SMTP non-idempotent etkiler ve gerçek katalog adoptionı açık.

## K-256 — TLS1.1 capable-positive kontrol

[ADR-115](../adr/115-tls11-capable-positive-kontrol.md): owned verifiedTLS1.1
positive connection+server gözlemi sonrasında native ret, dedicated8/strict14.
Yeni compiler özelliği/tanı yoktur; legacy cipher policy test contextiyle
sınırlıdır. Provider/full matrix/Windows/uzakCI ve final exactclean kabul ayrı.


## 15 Ekim 2026 temiz teknik kontrol noktası

[K-250–K-256 kontrol noktası](urunlesme-kontrol-noktasi-20261015.md)
exact temiz d42f147 üzerinde faz904/913 (0 başarısız/9 dedicated atlama),
ayrı PostgreSQL41, DB hazırlık13, native drain4, credential14, worker25 ve
iki Python sürümünde TR–EN7+4 kabulünü kaydeder. K-252 exact regression ve
beyan zinciriyle kapalıdır. K-253 mevcut admitted handler'ı SIGTERM sonrası
bitirir; final1800s soak hâlâ gereklidir. K-254 uzun handler heartbeat ve
K-256 verifiedTLS1.1 capable-positive ret kanıtı artık çalışma ağacı
adayı değil, bu exact kaynakta yerel kabuldür. Metrics/socket/dispatcher,
gerçek ürün, insan/platform ve RC/release kapıları açık kalır. Kaynak
kimliği daha sonraki belge veya özellik commit'lerine taşınmaz.

## K-262 — Mevcut web oran CLI argüman kayması

Temiz17b preexisting CLI bug kanıtlıdır: mevcut dört değerli oran seçeneği kaynak öncesi tüketilmediğinde APP_ARG yerine bellek görünür. K-262 dar kaynak öncesi skip onarımı, kaynak sonrası oran argümanları ve eski globalproxy sınırını korur. Yeni flag/grammar/export yoktur. Dar bugfix KAPALIDIR: kaynak commit `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179`, olumlu/olumsuz gerçek CLI testleri, ADR-121 ve `regression/v2.tsv` içindeki `web-oran-program-argumani` exact fixed_by kaydı semantic-bugfix/core-freeze correctness zincirini tamamlar. Final exact RC ve birleşik özellik kabul kapıları AÇIKTIR; bu kayıt sürüm veya ürün adoption kapanışı değildir.

## K-257–K-260 — Yerel aday kapasitesi, ürün kabulünden ayrı

Native request/PG pool metrikleri (dedicated8), SQL-only finite dispatcher
(native11), inherited TCP listener ve nesil hazırlığı (native17/quietFD16),
credential→tek metric FD köprüsü (7+2) aynı ürünleşme dalgasının dar kapasiteleridir.
ADR-116–119 sınırlı kabul durumundadır. Listener17 içinde gerçek argv oracle,
bozuk `zee.ayar`, metric seçenek sırası ve kapanmış metric reader kompozisyonu
vardır; FD16 erken stdio/control/metric/config aliases'i reddeder. GB-078–081
sınırları kaynak+test+kararla birlikte değerlendirilir.

Bu dalga yerel çalışma ağacı/adayı kabulüdür. Listener17/FD16, metrik8 dedicated,
credential7 model/subprocess+2 native ve dispatcher11 sayıları ayrı kampanyalara
aittir; Cargo/libtest toplamına eklenmez. Listener birleşim kanıtı pinlenmiş
`2caa26e55e50bf35b4220e4f6d16ac7273f337159243b6e97c8f2443581adbf8` ikilisinin
actual BuildJSON'unda `17b29da1b8321fe6dcc4d34bd2027c4c969bf406` tabanı ve
`dirty=true` taşır. Bu kimlik temiz kaynak kabulü değildir. Final exact temiz
ortak faz/native, 900 sn host tatbikatı, 1800 sn soak, dört hedef explicit ASAN
RC/Miri, imza/kurulum ve fiziksel platform kanıtı henüz bu yeni kaynağa alınmadı.
Önceki d42f147 temiz kabulü kendi tarihsel kaynağında kalır.

Native listener host tek kendi loopback TCP LISTEN socket'ini tutar; proxy,
SO_REUSEPORT veya yabancı PID/port benimsemesi değildir. Native ready channel
eski worker HTTP200'ünden ayrı, fresh generation receipt de ortak eski dosyadan
ayrıdır.1000 istek concurrency1/dört owned rollover ve ayrı sentetik loopback
istemcileriyle sınır içi kabul gördü; quota raise/reset/retry yapılmadı. Bu genel
zero5xx/refusal SLA değildir. Kalıcı `.zee/web-durumu-v1.json` kota ve revoke
paylaşımını korur; süreç belleği kota overlap profilinde reddedilir.

P09 gerçek catalog/SMTP effect adoptionı; P13 continuous/TTL/config reload ve
uzun işletim; P14 farklı kod/resource revision dağıtımı/live/platform; P25
file-native secret ve listener credential kompozisyonu açıktır.39 plan satırı,
insan/harici CI/fiziksel/RC kapıları ve frozen syntax takvimi kapanmış gösterilmez.
[Dispatcher](job-dispatcher.md) ve [listener](native-listener.md) rehberleri bu
kapsamın kullanım ve ret sınırlarını verir. K262 ayrı correctness dalgasıdır.

Güncel ek sınır: K263 owned-host cleanup dar düzeltmesi ac077e31 ile commitlendi; yukarıdaki yerel
aday makbuzları birleşik finalclean özellik kabulü değildir.
K262 dar source/argv düzeltmesi 7c56518c ve exact provenance4d8edeb2 ile kapalıdır; ortak özellik kabulü açıktır.

Kanonik güvenlik sırası: atomik K-263 owned-host cleanup düzeltmesi GB-077 ile `ac077e31e761e401eedc5140a8035fd02f2a19ba` kaynak commitinde tamamlandı; K-262 dar CLI bugfix `7c56518cbfc6f5c99ac56bfe7767b5bbdc106179` ve exact provenance `4d8edeb2a9f4453d2f28481ecd550bf8ba5f2032` ile kapandı. Ortak temiz özellik kabulü ayrıca beklenmektedir. Kaynak `54a8d6dc0efb060ae5644b37546da40ad03ee035` ile commitlenen özellik dilimlerinin kayıtları K-257/GB-078, K-258/GB-079, K-259/GB-080 ve K-260/GB-081’dir; ADR-116–119 numaraları korunur. Önceki immutable dış-stage makbuzlarının geçici GB etiketleri tarihsel kanıttır, kanonik yeni kayıt kimliği değildir. Finalclean/900sn host/1800sn soak/RC kabulü bu revizyonda ileri sürülmez.

## K-263 — Sahipli supervisor EPERM geçişi

K-263/ADR122/GB077 dar host correctness adayıdır: gerçek sahipli worker EPERM/WNOWAITNone geçişi artık tek mutlakgrace deadline içinde heldleader üzerinde gözlenir. Persistent ambiguity/returncode-set/ECHILD failclosed, canlı descendant temizliği ve foreigngroup sınırı korunur. Ayrı8 lifecycle testi +Cargo wrapper1 mevcutworker25 sayısını değiştirmez. Compiler source/API/grammar, performans/soak ve K262/featurewave kapsamı değişmez. Dar host source commit ac077e31e761e401eedc5140a8035fd02f2a19ba ve 905/914 faz kapısı tamamlandı; birleşik özellik finalclean gate AÇIKTIR; tamamlanmış release/adoption iddiası yoktur.

## K-264 — Kritik işlevlerde dar sorumluluk incelemesi

[ADR-123](../adr/123-kritik-islev-secici-taban-incelemesi.md) dört yeni kayıt ve yalnız govde tabanını gerekçeli kabul eder. Bütün diğer satır değerleri/eski kimlik/global paylar korunur; gerçek islev_egilimi denetimi64 kayıtla geçmiştir. Kaynak davranışı değişmez; fullclean/RC/soak/ürün kapıları ayrı açıktır. Mevcut olmayan parser/MIME kapsamı varmış gibi gösterilmez.

K-257–260 birleşim adayında seri tam faz 924/936 geçti, başarısız0/atlanan12; kaynak+belge93 dosya koşu boyunca aynı hashte kaldı. Ayrı fmt/clippy, katalog1+tazelik6, spec214 ve işlev64 kapıları geçti; sırtaraması/sürekli güvenlik temizdir. İlk başarısız koşu (paralel Cargo binary-pin değişimi ve korpus ürün politikası receipt yetkisi eksikliği) dış immutable kayıtta korunur. Bu sonuç finalclean, dedicated DB/native, 900sn host,1800sn soak veya RC kabulü değildir.

K-257–260 kaynak commit `54a8d6dc0efb060ae5644b37546da40ad03ee035` öncesi tam faz926/938 geçti, başarısız0/atlanan12; dondurulan97 kaynak+belge aynı kaldı. K-259 minimal `native-listener-late-eof` vakası introduced_by=- ve exact fixed_by bu SHA ile takip provenance dalgasında kaydedilir; gerçek Unix replay ayrı nonempty testtedir, Unix dışı native vaka açıkça ignored kalır. Semantic-change/dogfood-change beyanları K-259/ADR-118 ve gerçek B5/B6 provenance zincirine bağlanır. Bu kaynak/provenance kapanışı finalclean/native900/soak1800/RC veya ürün adoption kapanışı değildir.

## K-265 — Exact kaynak dış RC kanıtı

[ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) sourceS/historyE self-reference doğruluk boşluğunu explicit dış immutable paketle ele alır; kaynak eşdeğerliği/bypass yoktur. İzole25 sentetik protokol+9 kısa ownedprocess test dilimi, tam4ASAN2Miri/rawhash/initialsourcecorpus/erkenHEADpin/streamingdizinbütçesi negatiflerini kapsar. K-265 kaynak commit’i `1367ce1a7d0281d8a7f3d9307021afbc452da15f` ile kayıtlıdır: kaynak öncesi tam faz928/940 geçti, başarısız0/atlanan12; son EOF boşluğu düzeltmesi sonrası25 protokol testi yeniden geçti. Final gerçek cleanS uzunASAN/Miri kampanyası,900/1800/release/ürün adoption kapıları açıktır. Kullanıcı AGENTS değiştirilmez, exactsourceS ve append-only arşivE ayrımı açık tutulur.

## K-267 — Typed credential/native listener bileşimi

[ADR-125](../adr/125-credential-native-listener-kompozisyonu.md) mevcut D3/P25 ve B5/B6 ürün ihtiyacını dar Unix host profilinde birleştirir. Credential okumadan all-or-none FD/rol/socket/port/argv doğrulaması, native child tarafından devralınmayan ayrı startup FIFO ile PID/generation/binary kimliği ve varsayılan noinherit korunur. İki normal Cargo vakası model/subprocess5 ile gerçek native crypto/overlap/metrics/admission/cleanup5 kampanyalarını ayırır; alt-senaryolar eşsiz toplam diye sayılmaz. İzole dirty d53 kısa aday kanıtı final temiz kaynak kabulü değildir. P25 bütünü, Windows/systemd/file-native sır aktarımı, canlı benimseme ve 900/1800/RC kapıları açıktır. GB-083 bilinçli capability sınırını kaydeder; yeni grammar/compiler/public Rust API eklenmez.

K-267 doğrulama bakımı: macOS nativeTLS platform hazırlığı, mevcut SMTP IO
iptal testinin ölçülen kısmından önce tamamlanır; 60 ms IO bütçesi, iki saniye
takılma koruması ve sessiz peer değişmez. Production davranışı, tanı, test
sayısı ve normatif sözleşme değişmedi. Önceki iki tam matrisin aynı SMTP
korumasında kalması korunur; K-267 son tam faz koşusu 930/942 geçti, 0 kaldı, 12 atlandı; koşu boyunca 40 kaynak dosyası değişmedi. Final temiz kaynak ve uzun kabul kampanyaları ayrı kalır.

## K-268–K-270 — Dar host/araç/başlangıç dalgası

K-268/ADR-126/GB-084 sonlu timer37 hazırlığı; K-269/ADR-127/GB-085 kopyalanabilir site/panel2 mevcut CLI/HTTP pilotu; K-270/ADR-128/GB-086 yerel import/proje launcher14 ve korunmuş selector25. Yeni üç normal Cargo vakası gerçek alt-senaryolarıyla ayrı sayılır. Native Linux/systemd/SQL timer, gerçek kullanıcı/live ürün, production publisher/platform ve final temiz kaynak kampanyaları açık; P09/P23/P07 kısmi kalır. Yeni compiler/src/grammar/facade/dependency veya spec normatif madde yoktur; spec214 ve önceki source54/c86 maintenance/provenance, K267 kayıtları korunur.

[Timer](../docs/sonlu-dispatcher-timer.md), [başlangıç](../sablonlar/README.md), [yerel araç](../docs/derleyici-yerel.md).

K-268–270 ortak çalışma ağacı kabulü: dondurulan 41 dosya koşu boyunca
değişmeden tam faz matrisi **933/945 geçti, 0 başarısız, 12 explicit ignored**
sonucunu verdi; faz süreleri toplamı 376.425 saniyedir. Timer37, kopyalanan
site/panel2 ve yerel araç14 (eski seçici25 korunarak) normal Cargo kapısındadır.
Fmt/clippy/işlev64/spec214/mimari/SCC/API/uyumluluk/katalog/tazelik/tedarik,
sürekli güvenlik, kanonik sır taraması ve semantic/core-freeze korukları geçti.
Bu kayıt temiz exact kaynak/native Linux/systemd, 900/1800 saniye, ASAN/Miri,
kurulum veya sürüm kabulü değildir; ilgili açık sınırlar korunur.

## K-271–K-274 dar kapasite güncellemesi

P22/C5 için [K-271](owned-web-test-kiti.md) mevcut CLI üzerinde owned HTTP/session,
CSRF/public snapshot ve iki bağımsız fresh PG vaka izolasyonunu sağlar; bir HTTP
COMMIT'ini sonraki istekte geri alma veya source coverage iddiası yoktur.
P21/C4 [K-272](tr-en-list-detail.md) sabit typed HTML golden'dır, yeni gerçek ürün
korpusu değildir. P20 [K-273](yonetilen-moduller.md) yalnız yeni owned scaffold,
namespace/menu/content metadata ve retained journal/marker protokolüdür; SQL
execute/CRUD/DB lifecycle açık kalır. P13 K-274 default-off TTL ve finite readonly
DB watcher/config HUP dilimidir; sürekli service, systemd900s, fiziksel platform,
P08/ürün benimsenmesi ve finalclean/1800/RC ayrıca doğrulanır. Önceki K-268–270
kaynak/provenance ve yayın/installer sınırları bu kayıtla değiştirilmez.

## K-275 — Owned host PDF teknik dilimi

K-275/ADR-133/GB-091 sabit owned PDF host profili: mevcut Zee JSON örneği, exact ReportLab4.4.9/pypdf6.10.0/Pillow12.3.0, stdlib8 normal ve hostbackend8 explicitignored ayrımı. Sabit kaynak/font/notice, bounded job/output ve nofollow roller korunur. Finalclean S native emitter+backend8 ortak kohortu ayrı zorunludur; tarihsel dirty kanıt temiz S sayılmaz. P11/B3 Zee içinden invocation/resmi signedplugin, ürün/adoption/P08/platform ve proje lisansı açıktır; full900/1800/RC/soak/kurulum kabulü ileri sürülmez. Normal Cargo wrapper sadece stdlib/POSIX modelleridir; parser/CLI/runtime ek kapsamı icat edilmez.

### K-276–278: Linux taşıyıcı hazırlığı, native dış etki ve editör şablonu

K-276/[ADR-134](../adr/134-linux-ozel-paket-tasiyicisi.md) özel inert Linux taşıyıcı hazırlığıdır: normal wrapper
12 preflight +9 carrier model/negatifi yürütür. ELF header doğrulaması Linux
ABI/çalıştırma kanıtı değildir. İki temiz klon kanonik teslimi, final kaynak S
üzerinde gerçek .deb build/install/remove/user-prefix activation/container
kabulü ve yayıncı/lisans/imza/apt repository ayrı açıktır. Namespace/image
manifest önkoşulu tamamlanmış Zee container kabulüne dönüştürülmez.

K-277/[ADR-135](../adr/135-sabit-native-dis-etki-tuketicisi.md), mevcut SQL-only dispatcher'dan ayrı fixed owned
loopback native SQL→MIME SMTP→ack profilidir. Effect-start latch bilinen committed
olmadan SMTP başlatılmaz; owner/token/generation/lease korunur. Yalnız kanıtlı
pre-effect SQL reddi, sıfır send invocation ile toplam3/1–2sn backoff yapabilir.
C029/DATA/ackCOMMIT belirsizliği guard+exit3/manual incelemedir; SMTP otomatik
replay/exactly-once sözü yoktur. Bilinen completion sonrası görünür guard unlink
fakat final fsync hatası ayrı exit4'tür; olmayan guard yeni admission'ı engelliyor
denmez. Normal hazırlık8 ve explicit ignored native11 ayrı kapılardır. Kaynak
harness yalnız dört pinli fixture dosyasını kopyalar; ek SQL/.dil/FIFO alınmaz.
Tarihsel dirty aday kanıtı finalclean değildir. Gerçek B1/B2 katalog, sağlayıcı
Gmail/M365, K-275 PDF üretimiyle ürün entegrasyonu ve tam P09/P08 açıktır.

K-278/[ADR-136](../adr/136-jetbrains-yerel-lsp-sablonu.md) mevcut K-270 launcher'ını kullanan POSIX LSP4IJ veri
şablonudur; TextMate mevcut VS Code bundle'ından gelir. Npm bağımlılığı olmayan
elle yazılmış VS Code istemcisi için owned `dillsp` mutlak yolu açıkça seçilir;
IDE macro/tokenizer/kurulum/etkileşim/Windows kabulü henüz açık kalır. Şablon
installer/download/yeni grammar/capability/cache veya gerçek IDE kabulü eklemez.
[PDF/SMTP'den ayrı editör rehberi](../editors/jetbrains/README.md) bu sınırı korur.

### K-279: gerçek önceki küçük sürüm korpusu ve açık göç

[ADR-137](../adr/137-onceki-kucuk-surum-korpusu.md) gerçek v0.7.0 exact
`d08a947713ddc38d2163360c17d07fbffcb1213d` kaynağındaki33 golden girdisini
değişmeyen blob/SHA ile korur.32 directcheck eşliği ve15 saf runtime çıktısı
gerçek eski/yeni CLI'da sınandı; birim örneği K-086 publictype sözleşmesi için
yalnız birimde iki annotation satırıyla göç ister. Ham33 kaynak gizlice
yenilenmez. Normal iki Rust vakası49 modernCLI altkontrol+5 erken bootstrap
reddini yürütür;54 libtest veya gerçek anonim ürün/P08 kanıtı sayılmaz.

Eski CLI config capability JSON sunmadığı için mevcut BuildJSON/selector
reddi korunur; yeni `zee.ayar` için otomatik legacy rollback açılmaz. Native
çalışma altkümesi effect-free'dir; ağ/web/dosya/saat/rastgele/async/hardware
runtime örnekleri çalıştırılmaz. Sabit33 kaynakta provenance olarak duran bu örnekler
compiler bugfix/dogfood veya minOS/platform kabulü değildir.

Linux'ta e76 retained leader cleanup ölçümü komut başına yaklaşık3.001s'dir.
52 sınırlı komutun yaklaşık156s toplam bakım yükü için yalnız test harness
aggregate bütçesi120→240s seçildi; her native çağrı8s, owned cleanup/deadline/
capture, kaynak/output oracles ve production SLA/perf eşikleri değişmedi.
Bağımsız Mac49+5 replay ayrı; gerçek tam Linux ve temiz finalS kabulü ayrıca
gerekir. Tam P04/P05, ürün/kanal/platform/adoption açık kalır. [Rehber](onceki-kucuk-surum-korpusu.md).

K-271–K-279 commit öncesi birleşik kapısı (15 Ekim 2026): tam faz matrisi
**943/959 geçti, 0 başarısız, 16 explicit ignored**; faz süreleri toplamı
429.100 saniyedir. Koşu boyunca 1.477 kaynak/belge/fixture dosyası aynı hash'te
kaldı. Fmt, tüm hedeflerde Clippy, işlev64, spec214, katalog/tazelik,
katman/SCC/public API/uyumluluk/tedarik, gerçek Zee–Rust–Go çıktı eşliği,
sürekli güvenlik, semantic/core-freeze ve kanonik sır taraması geçti.
Üç yeni Rust test sarmalayıcısındaki sabit platform assertion'ı açık Unix
koşullu gövde ve desteklenmeyen platform panic'iyle kanonik biçime taşındı;
Unix vakaları ve üretim compiler davranışı değişmedi. İlk Clippy retleri
ayrı dış kayıtta korunur. Normal fazdaki16 dedicated atlama temiz kaynak
kampanyasında ayrıca yürütülmelidir; bu sonuç final temiz kaynak/native,
900 saniye işletim, 1800 saniye soak, ASan/Miri, paket/kurulum veya gerçek
ürün/platform/IDE/insan kabulü değildir. Yeni compiler/src, grammar, spec
normu, public Rust API veya production bağımlılık değişikliği yoktur.

## 15 Ekim 2026 — temiz S yerel kanıt güncellemesi

[15 Ekim S raporu](urunlesme-final-kabul-20261015.md) tamamlanmış dar S profillerini ve aynıS RC kabulünü kaydeder. Temiz S üzerinde dört ASAN hedefi ayrı ayrı1801sn geçti; lexer_parser7.117.460, morfoloji8.265.144, http_istegi11.194.063 ve wasm_abi9.011.299 yürütme kaydedildi. İki seçili Miri grubunda toplam3test(ondalık2,zaman1) geçti. Kanonik export/check ve aynı S güvenlik kapısı510.198758sn exit0 ile geçti; kapının118 Cargo/libtest grubunda943passed/0failed/16ignored vardır. GB082 yalnız bu exactS yerel protokol ve kanıt kapısı için kapalıdır; E kaynakS gibi kabul edilmez. Gerçek ürün/adoption/P08, katılımcı, fizikselWindows/minOS, signedPDFinvocation/generikdaemon/sourcebranchcoverage ve tamIDE açık kalır.

[RC sonuç makbuzu](incelemeler/urunlesme-20261014/final-8b49113/rc/FINAL-RESULT.json), [aynı-S kapı makbuzunun türetilmiş temsili](incelemeler/urunlesme-20261014/final-8b49113/rc/POST-GATE-RECEIPT.derived.json), [bağımsız kök incelemesi](incelemeler/urunlesme-20261014/final-8b49113/rc/root-independent-review.json).


### K-280: JetBrains tamamlama ve normal çıkış

15 Ekim 2026 owned IntelliJ IDEA2025.3.1/LSP4IJ0.21.0 POSIX profilinde
mevcut S8b49113 launcher ile gerçek completion isteği7, `sayi 7 ols` →
`sayi 7 olsun` uygulaması ve ardından boş LSP tanısı doğrulandı. Trace ayarı
uygulanırken shutdown5/yanıt/exit ayrıca görüldü. Normal Quit/Confirm Exit
sonrasında original süreç sahibi exit0 ve kapalı/toplanmış grubu kaydetti;
zorunlu sonlandırma gerekmedi. Son Quit protokol konsolu dışa aktarılmadı;
popup görünürlüğü ayrıca kanıtlanmadı. Önceki retler korunur. Dar IDE
etkileşim eksikliği kapalı; Windows/eklenti yayın kanalı/incremental/lint/
20k satır200ms ve tam P19 açık. [ADR-138](../adr/138-jetbrains-tamamlama-ve-duzenli-kapanis.md),
[kabul kaydı](incelemeler/urunlesme-20261014/k280-jetbrains/ACCEPTANCE.json).
Yeni kaynak dalgası bu S kanıtını kendi derleyici kabulü sayamaz.

## K-281–K-294 yeni teknik aday dalgası

Güncel kaynak/aday test/eksik kabul ayrımı [ikinci dalga kaydındadır](urunlesme-ikinci-dalga-20261015.md).
İmzalı PDF hostu, sürekli hizmetler, SQL modül yaşam döngüsü, kaynak kapsamı,
`dene` HTTP/DB köprüsü, editör eşitleme/cache/lint, TR–EN bileşimi ve içerik/medya
başlangıcı eklendi. Önceki S1/E1 kabulü bu yeni kaynağa aktarılmaz. K-294
regression follow-up ve temiz exact normal/dedicated/RC/Miri/soak kapıları
bitmeden dalga tamamlandı sayılmaz; C1/P33 araç retleri açık tutulur.

K-294 kaynak/provenance takibi: `382beed1d01440f6f9df28b5ac7a111fbe1f75ee`
exact `fixed_by` ile `native-metric-stdio-alias` minimal regresyonuna
bağlandı. Gerçek owned host ile nonempty native korpus testi dahil dokuz
semantic regresyon testi geçti; compiler/core-freeze beyanları kaydedildi.
Bu paragraf S3 öncesi takip kanıtıdır. GB-110 kapanışı ve actual temiz
RC/Miri/soak/native/JetBrains zinciri [S3 teknik kabulü](urunlesme-s3-kabul-20261015.md) raporundadır.

## K-295/K-296 — S2 kabulünün ardından yeni kaynak gereği

S2 `e35b617095e6a9d00915794d6adee90842238a5f` final kabul değildir.
macOS iki-klon paketi, canonical stdio probe'ları, TR/EN, signed-PDF9, SQL9,
starter14, kapsam, bridge4/19HTTP+negatif6 ve mixed-revision9 kanıtı korunur.
Linux dispatcher0/4 ve fault stale-gate oracle başarısızlığı K-295/K-296 olarak
ayrıldı. İlk worker-loss geçti; her iki başarısız native koşunun cleanup'ı temizdir.
S2 ASan/soak kampanyaları sahipli cancel-file ile erken kapatılmış, outer
handle'lar reaped olarak kaydedilmiştir; 30 dakika/1800 saniye kabulü sayılmaz.
Bu bölüm S3 öncesi aday kaydını korur; iki düzeltmenin actual temiz
ortak/native/RC/Miri/soak ve JetBrains kabulü [S3 teknik kabulü](urunlesme-s3-kabul-20261015.md) raporundadır. Compiler/grammar/tanı/yüzey/API/katman/bağımlılık
değişmedi; C1/P33 araç retleri ve insan/platform/ürün kabulü açık kalır.

## S3 — ikinci dalga temiz kaynak kabulü

Kaynak `66e4149e53451111d153f47283c219079a8d1cab` üzerinde ikinci dalganın native senaryoları, macOS/Linux için iki temiz klondan teslim ve sekizer kurulum testi, gerçek JetBrains tamamlama/biçimlendirme/tanı/kapanış akışı, 1.800 saniyelik soak, 1 ve 41 açık belge ölçümü, dört ASan hedefi ve seçili Miri testleri geçti. Kanonik kanıt dışa aktarımı ve denetimi ile aynı kaynakta güvenlik kapısı geçti: tam Cargo koşusunda 989 başarılı, 0 başarısız, 25 varsayılan dışı vaka. Bu 25 vaka ayrıca çalıştırılan kampanyalara eşlendi; alt senaryolar Cargo toplamına eklenmez. GB-110 exact regression/native26/RC zinciriyle kapalıdır.

[S3 teknik kabulü](urunlesme-s3-kabul-20261015.md), sonuçları ve önceki başarısız denemeleri ayrı kaydeder. E commitleri belge ve kanıtları kaydeder. C1/K-288 ve P33/K-293 araç retleri; artımlı HIR/type, gerçek ürün/provenance/adoption, insan/takvim, fiziksel Windows/minOS ve yayın/lisans/destek kapıları açıktır. Bu kayıt tam V1 ya da public signed release kabulü değildir.

## K-297 — ordinary LSP UTF-16 konum düzeltmesi

S3 raporundaki BMP dışı karakter sonrası hover/definition/rename ve tanı
konumu sınırı [ADR-153](../adr/153-lsp-utf16-konum-siniri.md) ile ele alındı.
İç kaynak aralıkları korunur, dönüşüm yalnız LSP sınırındadır. Yeni
olumlu/olumsuz LF/CRLF testleri ve minimal lsp-utf16 regression kipi eklendi;
exact kaynak `5b910fccad8e694fd26fabb58e1cc39adbfd65ea` ve `bmp-disi-konum`
fixed_by kaydıyla dar K-297 kapandı. Son tam faz 996 başarılı, 0 başarısız,
25 varsayılan dışı vaka; [kabul kaydı](lsp-utf16-kabul-20261015.md). Yeni cache,
grammar veya feature yoktur. S3 kanıtı tarihsel kaynağında kalır. İzleyen
[S4 yerel kabulü](urunlesme-s4-kabul-20261015.md) aynı yeni kaynakta ayrı RC/soak/IDE ve stdio
gecikme gözlemini kaydeder; artımlı HIR/type, gerçek ürün/UI/SLA ve tam P19/V1 açıktır.

Dış girdiler [kullanıcı teslim listesinde](urunlesme-kullanici-girdileri.md)
ayrıldı. Beş tam proje hazır değil, fiziksel cihaz yok; bu kapılar bekliyor.

## K-307 — dar SQL harness kabulü: dar kapsamda kapalı

K-307 / GB-116 dar kapsamda kapalı: Yeni exact kaynakta mevcut tek ignored Cargo sahibi ve SQL9 dar kabulü geçti; kaynak344 ve foreground PG özgün sahipliği bağımsız frozen kayıtla doğrulandı. Yeni exact ikinci kaynak tam15 kapısı geçti (1118.889 sn); gerçek tam faz998/1023 geçti,0 başarısız,25 ignored. İlk216d7 kaynak15 sonucu bu sonuca eklenmez. Temiz ikinci kaynak 9df1b4abb52372dce86c92255392032b6fa08574, tree e7de0cfc2dce9e9c271979cc963c9629c49263e8; sourcegate2 tested17 overlay ve sourcecommit2 özgün owner makbuzları eşleşti; kaynak344/production175 korundu. K307/GB116 dar kapanışı yalnız exact belge overlay son11 kapısı ve sonraki tested-overlay temiz kayıt commit’i ile iki özgün owner makbuzuna bağlıdır; bu metin kendi başına kapı/commit kanıtı değildir. Diğer dört PG tüketicisi ve genel P20 kısmi kalır.

Tarihsel ilk sticky dilimde baseline10, ayrı inert13 ve birleşik23 geçti; exact AST fakeTERM/fakecluster.close karşı örneği tek beklenen failure/exit1/reaped kaldı. Gerçek OS/PG sızıntısı gözlemi değildir. Foreground takip2 standalone23 ve birleşik ordinary24 de kendi özgün owner0/reaped/errors[]/cancelled[] makbuzlarıyla geçti. Birleşik24 önceki23+tek nested foreground23 hazırlık yöntemidir;47, yeni Cargo sahibi veya native vaka toplamı değildir.

**İlk kaynak diliminin gerçek ayrı kanıtı:** Tam15 kaynak kapısı ve tam faz998/0/25 geçti; temiz kaynak `216d7e1a2d3012d8bef7f55030d42d83045b3fff`, tree `002ca4938767884b12b0cb395e94142059eedfbd`. Kaynakgate1/commit1 ve özgün owner makbuzları kendi kaynaklarında korunur; bu ilk kaynak kabulü SQL foreground takip2 native9 veya ikinci kaynak kapısı yerine geçmez.

Backlog bağımlılık sırasındaki diğer dört PG tüketicisinin özgün foreground sahiplik/iptal kabulü ve ayrı açık teknik işler sürer; genel P20, ürün/adoption, fiziksel platform ve dış girdiler açık kalır.

## K-311 — effect harness lifecycle: dar kapsamda kapalı

K-311 / GB-120 dar kapsamda kapalı: effect native kabul harness’inin kalan özgün kaynak cleanup denemeleri, ilk hata kimliği, yapışkan iptal/publication ve plaintext PG sahipliği dar dilimi. Exact kaynak ea535fad3dbd4beb2dd7cd7e3b217c041686e89b tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/effect11/60need frozen kabulü; özgün plaintext PG/readiness/retained cleanup kanıtlandı, tüm inner host0 iddiası yok.

Child-free1 expectedFAIL, eski baseline8, ayrı lifecycle27/PG18, aynı yöntemleri içeren selected45 ve eski8+tek wrapper ordinary9 kendi kontrollü kayıtlarında korunur; nested sayılar Cargo/native toplamı değildir. Native11/60need/source14/plaintext loopback196608/no-replay korunur; bu teknik kabul ürün/provider exactly-once sözü değildir.

Bu dar effect kapanışı gerçekten tamamlanınca beş-harness PG takip kuyruğunda açık tüketici kalmaz; genelP09 ve39 plan statüsü, ürün/sağlayıcı/insan/fiziksel platform/dış girdiler değişmez. Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her kabul kendi exact başarılı deneme kayıtlarıyla izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belge kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler. Ayrıntılar [ADR-135](../adr/135-sabit-native-dis-etki-tuketicisi.md) ve [ortak raporda](urunlesme-k298-kabul-20261016.md).

## K-310 — metrics harness cleanup ve özgün PG/FD sahibi: dar kapsamda kapalı

K-310 / GB-119 dar kapsamda kapalı: Metrics native kabul harness cleanup/ilk hata, yapışkan iptal/publication ve özgün PG/worker/FD sahipliği dar dilimi. Exact kaynak 1130569460203049374e16146a955e208da9dd16 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta metrics8/29 require ve iki ayrı ignored Cargo sahibi frozen kabulü; özgün PG/readiness/FD/cleanup ve beş direct worker/two alias2 doğrulandı. Baseline15, child-free tek beklenen failure ve kontrollü standalone52/combined16 ayrı kapsamda korunur. Yalnız bu dar metrics kabulü gerçekten tamamlandığında effect tek açık PG tüketicisi kalır; genelP13 kısmi ve39plan statüsü mevcut değerlerindedir.

**Gerçek kaynak kabulü:** Exact kaynak 1130569460203049374e16146a955e208da9dd16, tree 98898300e2a5e1ecf8c77c88171dd12c3b69a2e0; tam15 kaynak kapısı 1220.731sn ve temiz tested-source commit/özgün owners doğrulandı. Aynı kaynak koşusunun tam faz998/1023 sonucu0 başarısız/25ignored ve22faz olarak frozen validator ile doğrulandı. K310 source4+OPENdocs11 atomik uygulama zinciriyle bağlıdır. Baseline15, standalone52(genericPG18+metrics34), ordinary16(eski15+tek52wrapper) ve native-driver pure28 ayrı kontrollü hazırlıklardır; Cargo/native toplamına eklenmez. Proposal1→2 yalnız Rust biçim değişikliğidir; Python model baytları değişmedi. Tarihsel ilk kaynak15 koşusu ilk12 komutu geçti; faz998/1023,0 başarısız/25ignored ayrı kayıttadır.13.diff-check native harness line540 dört trailing space nedeniyle exit2 verdi;14.secret-scan/15.security-continuous çalışmadı, özgün dış owner exit1/reaped oldu. Bu başarısız koşu kaynak kabulü değildir. Proposal2→3 yalnız bu dört whitespace baytını kaldırdı; native harness fullAST aynı, diğer iki Python/Rust/production175/shared helper değişmedi. P3 controlled modelleri ve başarılı yeni kaynak15/cleancommit yalnız kendi actual makbuzlarıyla değerlendirilir; önceki başarısız deneme kabul diye taşınmaz. İkinci kaynak15 denemesi ilk13 komutu geçti; phase22/998/1023/0failed/25ignored,clippy ve diff-check0 tarihsel ayrı sonuçlardır.14.secret-scan1 nedeniyle koşu başarısızdı,15.security-continuous çalışmadı; özgün dış owner1/reaped oldu. Public16 dosyalık redakte teşhisteki tek generic-api-key816 literal gerçek scripts/native-metrics.py public SHA256 kimliğiyle eşti, credential değildi. Proposal3→4 yalnız preflight named METRICS_SOURCE_SHA globali ve aynı selected hash verifier referansıdır; literalpublichash, native b5fd, diğer kaynaklar/production175/H/PG6e5 değişmez. P4 standalone52/.395sn ve combined16/.441sn özgün owner0/reaped kontrollü sonuçları actualpeer3 kayıtlarıyla ayrıdır, Cargo/native toplamı değildir. Erken default8.30.1/emptyignore taraması16proposed publicdosyada0bulgu verdi; taranan report öncekiNULLDRAFTnote idi, FILLEDnote/fullR/source15 kabulü değildir. Başarılı freshsource3 yalnız kendi tam15/cleancommit/owner makbuzlarıyla değerlendirilir; başarısız source1/source2 kabul diye taşınmaz.

**Gerçek metrics8 ve distinct nested libpool kabulü:** Yalnız bu exact kaynakta canonical ignored metrics Cargo sahibi ve onun çağırdığı mevcut exact ignored release lib pool Cargo sahibi geçti: iki ayrı Cargo sahibi, sekiz metrics gözlemi/29 require; native sürücü 159.862sn. Kaynak350/production175, consumed15+iki unchanged shared helper, iç11 sahipli komut/20 açık safe log ve public raw envanter frozen/root/peer ile bağlandı. Nested release pool120s ve TLSv1.2/local-loopback trust/sslmode=require+CA profili korundu. Aynı kaynak envanterindeki25ignored içinden bu iki sahibi çalıştı; kalan23 bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback ve özgün readiness probe kapanışı doğrulandı. Beş doğrudan worker özgün owner ile reaped; alias ve stderr-alias için beklenen exit2 doğrulandı, tüm worker/host için normal0 sonucu türetilmedi. FD/component kapanışı, private root kaldırılması, sticky cancellation ve ayrı tek-seferlik cleanup90 sınırı doğrulandı; toplam600 ve nested120 sınırları genişletilmedi. Private credential/CA/key/DSN/PHC/env/argv bytes veya hash’leri public kanıt değildir. Metrics mevcut public kapsamı beş direct native worker içerir; bunların ikisi alias beklenen ret yoludur; alias retleri dahil bütün worker/host/component için normal0 sonucu varsayılmaz. Özgün owner/reaped/PG/readiness/FD oracleları yalnız gerçek public makbuzlarının kapsamıyla değerlendirilir.

**Tarihsel kontrollü hazırlık:** Gerçek child-free exact finally karşı örneği1test/0.003sn tek beklenen failure/exit1/reaped olarak doğrulandı; static14b25 ve actualpeer8401 kayıtları exacteski8cb/finallyb757 baytlarına bağlıdır. Yalnız owner.close fake olayı görüldü; gerçek OS/FD/PG sızıntısı veya disktePASS gözlenmedi. Mevcut değişmeyen ordinary metrics baseline15 gerçek15test/0.002sn PASS/exit0/reaped/errors[]/cancelled[] verdi. Bu eski baseline kabulüdür; ayrı focused52/combined16 kontrollü yöntemler, kaynak15 veya metrics8/nestedlib native sonucu değildir. Standalone preflight52 yöntemi (korunan genericPG18+metrics34) gerçek0.424sn PASS/exit0/reaped/errors[]/cancelled[] verdi; özgün watcher0.526857375sn, ilk koşu. Bu kontrollü fake-boundary model sonucudur; gerçek PG veya metrics8/nestedlib native kabulü değildir. Birleşik ordinary16 yöntemi (korunan15+tek nested52 preflight wrapper) gerçek0.540sn PASS/exit0/reaped/errors[]/cancelled[] verdi; özgün watcher0.601194875sn, ilk koşu. İçteki52 yeniden toplamlanıp68Cargo/native testi sayılmaz; mevcut Rust ordinary sahibi aynı kalır. Dört kaynak/test dosyası P2 hazırlığında pinlidir: scripts/tests/native-metrics-test.py SHA256=ac4c84f9a2f9948883715f4c96c0bda70f5a02d6194e3bd493e270a66d8159a0 bytes=36531; scripts/tests/native-metrics-model-test.py SHA256=a7233ef5c711fdfb46697a584f663d41473709e311e360ba0c8dc25e99c1d1a3 bytes=5329; scripts/tests/metrics-pg-owner-preflight-test.py SHA256=0db506b67b448b34fcbf990f1fb8c3396e906940e11b65e3f6011abb3183ebcf bytes=52402; compiler/tests/native_metrik_host_testi.rs SHA256=0a8277ceb3908dfd19b50cef7a4140de078adc424c1e33ccd728ce1027f1fc99 bytes=4933. P1 staticpeer e537f73d ve actualmodelpeer 7f418546997cef115a41c75387b4f1957bb432a9c88fd43199029b70e0a56cbc; P2 yalnız Rust biçim delta review dda334664c824bff97336239dee51fb4936bbd91c42927db5090bed3eae1e95c. Kaynak/test/bu OPEN belgeler aynı atomik uygulama dilimidir; bu pinler tek başına kaynak15, temiz commit veya native kabulü değildir. Dört kaynak/test dosyası ve52/16 kontrollü sonuç pinlidir; source pin toplamı yalnız ayrıca doğrulanmış tam manifestten bağlanır, burada tahmin edilmez. Mevcut15 ordinary yöntemi ve mevcut Rust Cargo sahibi korunur; tek yeni nested preflight wrapper ile Rust beklentisi gerçek combined16 sonucuna bağlıdır. Gerçek değişmeyen baseline15/0.002sn PASS/exit0/reaped ayrı kayıttadır; standalone52/combined16 kontrollü kabulü veya native sonucu ile toplanmaz. Python model yöntemleri native vaka veya Cargo sahibi toplamına eklenmez.

Child-free exact eski finally fake owner.close karşı örneği tek beklenen failure/exit1/reaped olarak tarihsel kalır: kalan fake child/FD/PG/proof callback denemeleri atlanmıştı; gerçek OS/FD/PG sızıntısı veya diskte kalmış PASS gözlemi değildi. Değişmeyen ordinary baseline15/.002sn, standalone52=genericPG18+metrics34/.424sn ve combined16=korunan15+tek nested52 wrapper/.540sn ayrı kapsamlarıdır. Bunlar68 Cargo/native test değildir. P2 yalnız Rust biçim değişikliğidir; Python3 P1 ile bitexact, actual model kanıtı aynıdır.

Mevcut metrics8 gözlemi ve29require assertion;200/200/429/404/426/200 response/DB oracleı, actual4lease/5.waiter/timeout/recovery, bounded backpressure/noSIGPIPE, stdout/stderr alias sessiz ret, iki worker rollup ve credential designated metadata kompozisyonu korunur. Metrics TLSv1.2 sunucu/local+loopback-trust HBA/kendi CA ve client sslmode=require profili korunur; job35sn/scopedCOMMIT veya effect plaintext196608 profili taşınmaz. Shared native-pg-owner.py exact6e5f helper değişmez.

Outer mevcut ignored `native_metrik_http_pg_ve_fd_sahipligi` ile nested mevcut ignored `postgresql::havuz::testler::izole_pg_pool_metrikleri_wait_timeout_ve_donus_gercek_sinirlar` aynı actual source üzerinde iki distinct Cargo sahibidir;8gözlem8Cargo testi değildir. Nested release `--lib/--exact/--ignored` seçicisinin120sn bütçesi korunur. Yalnız gerçek aynı-kaynak ignored envanteri25 ve iki sahibin ayrı başarılı sonuçları doğrulandığında2/25 ve kalan23bu kampanyada çalışmadı denebilir; başka kaynak/faz sonuçları toplanmaz. Prebuild/no-run native kabulü değildir.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-3/PROOF.json` | `dc35cc4d5631aade4c08d8c6ca8e7008cabc666cd073a841e5d6e210ecb6ae81` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-controller-3.json` | `7b0062fd897f8429077116d769b7346f5a986c47cb85313a58b762b1a9c6ceff` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-commit-1.json` | `25da4ddfd0ca81e82f1c5fd4c7fd69d96ab19f9e7120b4230b7970b4ca81349d` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-commit-controller-1.json` | `47bb522fa812a9077d6a4c3ea99225b16a1a6ed48c049c18c2c3ef641dd26219` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-1/PROOF.json` | `2021432ed37dac8f01f1a2a5ae9a3e41a7da1ddb623d081c762ed3bb3ef0064b` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-controller-1.json` | `69ab8a04a3993e61faa63a433c9f36683d996dfa111a0b638f33644cc6be09fc` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-native-metrics8-1/native/proof.json` | `5a5231335ee084f9ea39bc3a32b91027ed50889ff3574b58a16e9f3402fe8e94` |
| root_native_audit | `/private/tmp/zee-k300/K310-NATIVE-ROOT-AUDIT-1.json` | `8fd5d7e89398830f8f374c20c36763ce9f11d85934e8711c824a23903719fef1` |
| native_peer_review | `/private/tmp/zee-k300/K310-NATIVE-PEER-REVIEW-1.json` | `f6992c6a02820299d5f11c495859f1b186c79d6455b8f6ae8652444f54c13c99` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-frozen-acceptance-1.json` | `2874488d10c7b6777d1261345996eb4e5547bc3da911f8dda65413de24ef1820` |
| source_pins | `/private/tmp/zee-k300/k310-source-pins-v3.json` | `8fd3c5f281eb8e7f347d74040a07a3bc642185816458a43eabe5b31dbb8399ba` |
| closure_template | `/private/tmp/zee-k300/K310-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `99540f4b2aefe94f10e5199c690bc1da0aa646971e6d6b5dcf7bdf7d3892a176` |
| closure_template_review | `/private/tmp/zee-k300/K310-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `f44e16a514962ed3b78563ff895cb16dd79d707a0e8172260931138c1a808bd5` |
| K310-METRICS-PROPOSAL2-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL2-INDEPENDENT-STATIC-REVIEW-1.json` | `dda334664c824bff97336239dee51fb4936bbd91c42927db5090bed3eae1e95c` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-1.json` | `7f418546997cef115a41c75387b4f1957bb432a9c88fd43199029b70e0a56cbc` |
| METRICS-NATIVE-CLEANUP-ACTUAL-COUNTEREXAMPLE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/METRICS-NATIVE-CLEANUP-ACTUAL-COUNTEREXAMPLE-INDEPENDENT-REVIEW-1.json` | `8401a089c646f72b53c6c591f035b6d69bb7225f389552d59ae8ee1556d22ae1` |
| K310-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `57b58279f1a29c35faa431eb8b797227b5b8b075a0b59fc3dd01f0c0d3d79329` |
| K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `a658e5a764a1caf0d2f9c1cb9017f89c23e9d940f1d6753fcd693bf1a4741ffc` |
| K310-METRICS-PROPOSAL3-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL3-INDEPENDENT-STATIC-REVIEW-1.json` | `59e7f4e8570b24c2d42fd05a30baa1c81b0c5319e54a899a9c3a12a0ca1f0399` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-2.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-2.json` | `c9cca289dc45b62ac2e1daed5da9e1d7cf3992346874abb7ce614c868dc6b664` |
| K310-P3-ACTUAL-MODELS-ROOT-REVIEW-1.json | `/private/tmp/zee-k300/K310-P3-ACTUAL-MODELS-ROOT-REVIEW-1.json` | `6f824c817464d9220e85965a8dd552c62c59eeae69202343552d0bcd160935a7` |
| K310-SOURCE15-ATTEMPT1-ROOT-FAILURE-AUDIT-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT1-ROOT-FAILURE-AUDIT-1.json` | `841d1b2eabbe7190eabdb0f58dae1ef05af5fb8e0d4db905edbdaf94f6bcabed` |
| K310-SOURCE15-ATTEMPT1-FAILURE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT1-FAILURE-INDEPENDENT-REVIEW-1.json` | `61e70c39523d33d94a8494b858162ab26015aeae29c1fcc03a3fbbb5cf6f8dab` |
| K310-FORMAT-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json` | `45bfbeb76b117f96216497fc06ed1d38c5e4649b33fb7c8a70fe9e84ba1ae430` |
| K310-FORMAT-FOLLOWUP-APPLICATION-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-APPLICATION-1.json` | `a2c8254541f0dee63b32ecb6b015503a81e2b6f749ff477ad14ab6d1c5e7289d` |
| K310-FORMAT-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-FORMAT-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `f350605fd3de178679675c2dbfb1fc72f3800628752ee930d9396d463449b214` |
| k310-metrics-proposal-4/PREPARATION.json | `/private/tmp/zee-k300/k310-metrics-proposal-4/PREPARATION.json` | `a6ffdebd90d9f2edc7b8b1a16cedf41425cb2f99fb2a197217d36a8f5d739dec` |
| K310-METRICS-PROPOSAL4-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-METRICS-PROPOSAL4-INDEPENDENT-STATIC-REVIEW-1.json` | `5b9576f7a48e1a1adc20129fba7aa491d6ffb625753bc34e2d6cc6320f86fdbf` |
| K310-MODEL-FIXTURE-PREPARATION-3.json | `/private/tmp/zee-k300/K310-MODEL-FIXTURE-PREPARATION-3.json` | `b625c646bc8bdd429d9d06cc1989a58050a78bb0110fbb598526c11347bef57f` |
| K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-3.json | `/private/tmp/zee-k300/K310-METRICS-MODELS-ACTUAL-INDEPENDENT-REVIEW-3.json` | `2f8e05bcf0c5fed4441cc9700445fa37894d043e79bdf679bdef6b6d923d7b5f` |
| K310-P4-EARLY-REDACTED-SCAN-1.json | `/private/tmp/zee-k300/K310-P4-EARLY-REDACTED-SCAN-1.json` | `e0a985151ee0891f0f4afb5885d77bfd5ffdbc64cf04d02386e01a104b2efd49` |
| K310-SOURCE-ATTEMPT2-PUBLIC-HASH-FOLLOWUP-DOCUMENT-FILLED-PREPARATION-2.json | `/private/tmp/zee-k300/K310-SOURCE-ATTEMPT2-PUBLIC-HASH-FOLLOWUP-DOCUMENT-FILLED-PREPARATION-2.json` | `2edffa553e26b9f71f8cee30691901b40b473374eef72abd499a9db25ae7d137` |
| K310-PUBLIC-HASH-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-SOURCE-TOOLS-DOCUMENT-CAS-INDEPENDENT-STATIC-REVIEW-1.json` | `09a117ead29ccd53b4b65bbae0f212800d105bb0e39ee6092abd662e0d916a80` |
| K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-1.json` | `c7040a7157dfe007fa6daef0bbe0d2b4440d8505f3b5b3ce4019407ca70e5a49` |
| K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-PUBLIC-HASH-FOLLOWUP-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `64698561b962971d15d9755c00c1bacf8d578096ffe670e3fb89aab20944d044` |
| K310-SOURCE15-ATTEMPT2-ROOT-FAILURE-AUDIT-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT2-ROOT-FAILURE-AUDIT-1.json` | `b2bff5608af534f36b29ca865854f57a56abba2cd98b48b7376872f4a262923e` |
| K310-SOURCE15-ATTEMPT2-FAILURE-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-SOURCE15-ATTEMPT2-FAILURE-INDEPENDENT-REVIEW-1.json` | `5ec4d3f3b78e948ae9e061b3802a646be36bbab711d68fa9c50bed2eaaf067e7` |
| K310-EARLY-SOURCE-PREFLIGHT-ROOT-AUDIT-1.json | `/private/tmp/zee-k300/K310-EARLY-SOURCE-PREFLIGHT-ROOT-AUDIT-1.json` | `83fc9f318014ce0c76ee81ee68fc0c7c57f53890f3255e4a151be95b45e662c1` |
| K310-EARLY-SOURCE-PREFLIGHT-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K310-EARLY-SOURCE-PREFLIGHT-ACTUAL-INDEPENDENT-REVIEW-1.json` | `7b9f7e7d2925eb3e9fc386f33cf00fbf053e9ff3991e47bb4f173dcb4264e478` |
| k310-public-hash-followup-controller-1.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-public-hash-followup-controller-1.json` | `2c5f28d75d75380707d0ac86e789df080d15331178c919fd5b6578916ffea634` |
| k310-source-attempt2-failed-PROOF.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-2/PROOF.json` | `e20d431d6befffe569e3aeb4b14fae41d585eac425c3add8bd95e720d015f0e3` |
| k310-source-gates-controller-2.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-source-gates-controller-2.json` | `15c379b19dd921174c9bf6a19f60d4dc7ec92902d71b5941363d052aa3958697` |
| k310-early-source-preflight-1-PROOF.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-early-source-preflight-1/PROOF.json` | `d4d62003530b9bf03464e14d306b5f88b7841e175cea56e1f6e6e644c20b476f` |
| k310-early-source-preflight-controller-1.json | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k310-early-source-preflight-controller-1.json` | `b9a4cd385609f7fed41325e096f0a80e18d6b2af03fa4a94486fa63d58815d50` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K310-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `a658e5a764a1caf0d2f9c1cb9017f89c23e9d940f1d6753fcd693bf1a4741ffc` |

Bu yalnız dar metrics dilimidir; gerçek kapanıştan sonra effect tek açık PG tüketicisi ve diğer açık teknik işler sürer.39plan statüsü korunur; P09/P13/P20/P23/P36 kısmi/P37sürekli, GB046/109 açık, GB115–118 kendi exact kaynaklarında kapalı geçmişi ve ürün/adoption/provider/fiziksel platform/dış proje/RCsoakIDE/C1K288P33K293 ret sınırları değişmez.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans ve compiler/LSP kalıcı durum değişmez. Ürün komutları/protokol/counter/göç yolu aynı olduğundan docs/native-metrics.md, ADR119/152 ve mevcut kaynak-pinli rehberler bilinçli unchanged tutulur; ADR116 dar harness sınırını taşır. PHC/parola/cookie/request/cert/key/DSN/credential özel baytları veya hash’leri public kayda alınmaz. Yalnız explicit public artifact role envanteri bağlanır; private runtime taranmaz, eski PID/kök/port benimsenmez.

## K-309 — job dispatcher harness cleanup ve özgün PG sahibi: dar kapsamda kapalı

K-309 / GB-118 dar kapsamda kapalı: Job SQL dispatcher native kabul harness cleanup/sticky iptal/publication ve özgün foreground PG sahipliği dar dilimi. Exact kaynak d3d6a9044f1646871954e0933fe1fe43ecd5ac96 tam15/temiz commit ve özgün owner makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/job11 frozen kabulü; özgün PG/readiness/cleanup ve yalnız ilk vaka iki host0 gözlemi doğrulandı. Baseline2, child-free tek beklenen failure ve kontrollü standalone44/ordinary3 ayrı kapsamda korunur. Diğer metrics/effect iki PG tüketicisi açık; genel P09 kısmi ve39plan statüsü mevcut değerlerindedir.

**Gerçek kaynak kabulü:** Exact kaynak d3d6a9044f1646871954e0933fe1fe43ecd5ac96, tree 1f055acaa194c9eb47c51f25c74f85cf8803b273; tam15 kaynak kapısı 1248.429sn ve temiz tested-source commit/özgün owners doğrulandı. Tam faz998/1023 geçti,0 başarısız,25ignored kendi kaynak koşusudur. K309 source4+OPENdocs11 gerçek atomik uygulama ve bağımsız makbuzlarıyla bağlıdır. Standalone44(genericPG18+job26), ordinary3(oldmask2+tek44wrapper), baseline2 ve native-driver pure15 hazırlığı ayrı kapsamlardır; Cargo/native toplamına eklenmez. İlk combined3 fixture1 eksik üç public import bağımlılığı nedeniyle2maskfailure/exit1/reaped kaldı; fixture2 kopyaları tamamlandı, Proposal3 baytları değişmedi; kaynak/native kusuru olarak gösterilmez.

**Gerçek native11 kabulü:** Yalnız bu exact kaynakta canonical tek ignored Cargo sahibi/mevcut job11 geçti; native sürücü 111.174sn. Kaynak348/production175,11case/32assertion/35s handler ve bağımsız heartbeat, TLSrequire ile scoped plaintextCOMMIT/no-replay ayrımı, fixture20 ve dokuz safe tool/raw kaydı frozen/root/peer ile bağlandı. PHC bahanesiyle gizli/atlanan komut boşluğu kabul edilmez; kalan24 ignored Cargo vakası bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback ve readiness özgün probe kapanışı doğrulandı; private runtime kaldırıldı, özgün dış owner0/reaped/errors[]/cancelled[] ve sahipli cleanup sınırları korundu. Host normal0/reaped/stderr0 makbuzları yalnız ilk vakadaki iki canonical-host-actor gözlemidir; tüm worker/host/component için bağımsız normal0 sonucu değildir. Public host0/reaped/stderr0 makbuzları yalnız ilk vakadaki iki canonical-host-actor gözlemini kapsar; tüm worker/host/component için bağımsız normal0 sonucu iddia edilmez. Diğer özgün sahipler için kapanış/reaped oracleları kendi kapsamındadır.

**Tarihsel kontrollü hazırlık:** Proposal3 dört harness/test kaynağı bağımsız static incelemede doğrulandı: korumalı handler kurulumu/restore, sticky iptal/ilk hata, bağımsız cleanup ve publication, özgün foreground PG/readiness adapter’ı. Mevcut11native vaka/32require assertion/35s heartbeat döngüsü ve TLSrequire/scopedCOMMIT ayrımı korundu. Bu kaynak/test/OPEN belge dilimi aynı atomik uygulama kapsamındadır; tam kaynak veya native kabul sonucu değildir. Gerçek standalone preflight44 (genericPG18+job-specific26) PASS/exit0/reaped, unittest0.331sn; yalnız inert sahiplik/cleanup/iptal/publication modelleridir, gerçek PG/native11 değildir. Değişmeyen mask baseline2/.099sn ayrı tarihsel kabul olarak korunur. Gerçek fixture2 combined ordinary3 PASS/exit0/reaped, unittest0.511sn: eski mask2+tek nested44 wrapper. İlk fixture1 koşusu3test/2maskfailure/exit1/reaped kaldı; root üç public production import bağımlılığını fixture’a ekledi, Proposal3 baytları değişmedi. Bu eksik fixture hazırlığı kaynak/native kusuru veya OS/PG sızıntısı değildir.44/3 sayıları toplanıp Cargo/native vaka yapılmaz. Exact Proposal3 `/private/tmp/zee-k300/k309-job-proposal-3/PREPARATION.json` SHA256 `2096a3744a2989830b6833748b7382dfd9f290a77fcd793f0139a2df250e6cbe`; static peer `29eed668c09d318f258d78a167df9525c6cc50a9af41161465ac475d91ee3070`; actual controlled peer `22ee3e73afa325c3aa2b5caacad725ac32d5f859ef42b6cf0c70029296268559`; fixture2 `a7c866f4914d02db9b17b4b118a66bee6e9d78c48ac4b16844c84c3b33b8e309`. Dört source pini: `scripts/tests/job-dispatcher-native-test.py`=`ef6a3ab8f990c3148a09d3234fe8b8075b9fd12083742059139df2599be5f49d`, `scripts/tests/job-dispatcher-mask-test.py`=`92357774ae9a09d55a366d844a33711564df5a924c237bdb9051135529a4b21a`, `scripts/tests/job-pg-owner-preflight-test.py`=`158af9ca7f2a97d4499c36c3af5ed5befc73380195da98bdf30d1a76b80d630f`, `compiler/tests/job_dispatcher_testi.rs`=`bda79d9307573127ee62eff6931b5dad363bbf4f2b6c3c73052d00c5f8d5a3d1`. Baseline/odaklı saf modeller/ordinary wrapper/native11 ayrı kanıt kapsamlarıdır; Python yöntemleri Cargo veya native vaka toplamına eklenmez.

Child-free exact AST fake probe.close karşı örneği tek beklenen failure/exit1/reaped olarak tarihsel kalır: cluster.close ve proof.write callback denemeleri atlanmıştı; gerçek OS/PG sızıntısı veya diskte kalmış PASS gözlemi değildi. Baseline mask2 ayrı kabul olarak korunur.

Mevcut11 case kimliği/32require/35s sabit handler, en az6bağımsız heartbeat ve eski30s süresinin aşılması korunur. CLI TLSrequire/ownedCA sınırı ile yalnız owned loopback host-component COMMIT fault fixture’ındaki plaintext profil ayrıdır; unknown COMMIT/sinyal/timeout replay/fail yazımı üretmez. Fixture20 ve privacy-safe public tool kaydı sırası/tam envanter kontrolü ayrı exact source/native sözleşmesine bağlıdır; PHC gizliliği gerekçesiyle gizli/atlanan komut boşluğu veya ham credential verisi kabul edilmez.

Yalnız bu exact kaynakta mevcut tek ignored Cargo sahibi/job11 sonucu kullanılabilir; kalan24 ignored Cargo vakası bu kampanyada çalışmış sayılmaz. K306 dispatcher4/HTTP7, K307 SQL9, K308 starter14 ve tarihsel job11 sonuçları kendi kaynaklarında kalır.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-gates-1/PROOF.json` | `0391ffe6ed48eb5cfa4bb87cb4eb3520a4cdb0b4fdb40bfc43cdeacf95a71d3f` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-gates-controller-1.json` | `2b719cbf8871dd4adbaf6f68256718b985843334b7368ea6ee277b8159aeeec6` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-commit-1.json` | `d6a0fc6a1dbf6011901434eedc7f375e470bf5ecb5033f5222f2cd558f39d8b9` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-source-commit-controller-1.json` | `9b85a6a205d8aa03d5b566b0f787fdb5365dda87bd9f42819a5c0b626e932614` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-1/PROOF.json` | `c1a13da0dee5cdd49b1924ae5f85d47fca56c59bed26eac5a884b68e53a01e44` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-controller-1.json` | `39b250307822f60c7a22a030862201e541fc3fec9ec3e66e45e861fbdf00cc4f` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-native-job11-1/native/proof.json` | `4892c0280317d206eac97ad2abe1491ecaa05cdd2bfc8875fe2bffcecaf387a0` |
| root_native_audit | `/private/tmp/zee-k300/K309-NATIVE-ROOT-AUDIT-1.json` | `4cfeb107b94d7cc62b877c74cffd622f13624d67795dda45bae4db95e112efe5` |
| native_peer_review | `/private/tmp/zee-k300/K309-NATIVE-PEER-REVIEW-1.json` | `f03d38cccc6bdb4e3b6446ef7818a03c484bc6ad9045a77da0d7f90a9b5b2dd1` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k309-frozen-acceptance-1.json` | `957b1bc09c54be91331d5eab10233f3fd3b410564e17a293cc3d4ab268a46714` |
| source_pins | `/private/tmp/zee-k300/k309-source-pins.json` | `e772138605af3354e93791740260897bad62a8d0ce13c7790101f2674eaf5f0c` |
| closure_template | `/private/tmp/zee-k300/K309-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `534d93dc60ae2739b4746ff1a08a3c7c800f9d32c8056438890ea1f8367dbe43` |
| closure_template_review | `/private/tmp/zee-k300/K309-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `72feb8424e1a7dac1a316585264da93cf8cb15f93fe424e2e0291b94b3fe34c2` |
| K309-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K309-ATOMIC-APPLICATION-ACTUAL-INDEPENDENT-REVIEW-1.json` | `eea7ebd5b15cee1dea16846f2ffacc5a7220e5d56a3bd817c75e18a29e670653` |
| K309-JOB-PROPOSAL3-ACTUAL-MODELS-INDEPENDENT-REVIEW-2.json | `/private/tmp/zee-k300/K309-JOB-PROPOSAL3-ACTUAL-MODELS-INDEPENDENT-REVIEW-2.json` | `22ee3e73afa325c3aa2b5caacad725ac32d5f859ef42b6cf0c70029296268559` |
| K309-NATIVE-JOB11-DRIVER-INDEPENDENT-STATIC-REVIEW-3.json | `/private/tmp/zee-k300/K309-NATIVE-JOB11-DRIVER-INDEPENDENT-STATIC-REVIEW-3.json` | `7af1483c3d4a857c4d021d791f8ab6c50bfb867edc0fb4776e307a32ae7fd985` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K309-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `9a9f30bd151ae85feafb77688d656a56ed6cc656fd992c06018a6554f1926dcf` |

Bu yalnız job diliminin dar kapanışıdır; metrics/effect iki PG tüketicisi açık kalır.39plan statüsü korunur; P09/P13/P20/P23/P36 kısmi/P37sürekli ve ürün/adoption/provider/fiziksel platform/dış proje/RCsoakIDE/C1K288P33K293 ret sınırları değişmez.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans ve compiler/LSP kalıcı durum değişmez. Ürün komutları/göç yolu değişmediğinden `docs/job-dispatcher.md`, ADR-114/126/139 ve mevcut kaynak-pinli rehberler bilinçli unchanged tutulur; ADR-117 dar harness güvenlik sınırını ve mevcut SQL-only pilot durumunu taşır. PHC/parola/cookie/request/cert/key/DSN/credential özel baytları veya hash’leri public kayda alınmaz; private runtime veya eski PID/kök aranmaz ve benimsenmez.

## K-308 — starter harness iptali ve özgün PG sahibi: dar kapsamda kapalı

K-308 / GB-117 dar kapsamda kapalı: Starter kabul harness sticky iptal/publication ve özgün foreground PG sahipliği dar dilimi. Exact kaynak 05e12f748503339ac18e92dabbe498c49437131e tam15/temiz commit makbuzlarıyla doğrulandı. Aynı exact kaynakta tek ignored Cargo/starter14 frozen9 ve özgün PG/readiness/host/dış owner kabulü doğrulandı. Diğer üç PG tüketicisi açık; P23 kısmi ve 39 plan statüsü kendi mevcut değerlerinde korunur.

**Gerçek kaynak kabulü:** Exact kaynak 05e12f748503339ac18e92dabbe498c49437131e, tree b7f024e38f43bfb92714aa8db210ccc32bf79d49; tam15 kaynak kapısı 1146.264sn ve temiz tested-source commit/özgün owners doğrulandı. Faz998/1023 geçti,0 başarısız,25ignored kendi tam kaynak koşusudur. İlk app1 değişiklik/makbuz öncesi manifest-local-shadow TypeError/exit1/reaped olarak korundu; üç localname düzeltmesinden sonra app2 source4+OPENdocs11 gerçek uygulandı. FakeFD16, native sürücü pure18 ve integration35 ayrı hazırlık sonuçlarıdır; native/Cargo toplamına eklenmez.

**Gerçek native14 kabulü:** Yalnız bu exact kaynakta canonical tek ignored Cargo sahibi/mevcut starter14 geçti; native sürücü 67.326sn. Kaynak346/production175, özgün native14 oracleları, typed release build ve exact tools/runtime pinleri frozen9/root/peer public raw kanıtlarıyla doğrulandı; kalan24 ignored Cargo vakası bu kampanyada çalışmadı.

PostgreSQL özgün foreground Popen normal SIGINT/observed_exit=exit=0/reaped/noFallback, readiness özgün probe kapanışı ve ayrı host front_terminal exit0/reaped/stderr0 doğrulandı; private runtime kaldırıldı. Ayrı dış original owner0/reaped/errors[]/cancelled[]; iç nativechild normal0 bağımsız makbuzu iddia edilmez. Host’un iç native child cleanup’ı mevcut kaynakta H.stop_owned sınırıdır; bağımsız per-worker normal0 public makbuzu veya yeni worker hook kabulü iddia edilmez. Mevcut starter14 SQL/HTTPS/kimlik/medya/pending oracleları korunur. Tarihsel S3 native14, K307 SQL9 ve K306 dispatcher4/HTTP7 kendi exact kaynaklarında kalır. Yalnız bu yeni exact kaynakta bir ignored Cargo sahibi/starter14 native kabulü kullanılabilir; kalan24 ignored Cargo vakası bu kampanyada çalışmış sayılmaz.

**Tarihsel kontrollü kanıt:** Proposal5 dört test-harness kaynak dosyası bağımsız statik incelemede doğrulandı: sticky ledger/korumalı handler/publication, foreground StarterPgCampaign ve private-root cleanup; native14 kayıt adları/eski assertion çokluğu/özgün host Popen ve ordinary8 korundu. Bu kaynak/test/belge dilimi aynı atomik uygulama kapsamındadır; temiz kaynak veya native kabul sonucu değildir. Gerçek P5 focused18 PASS/exit0/reaped, unittest0.153sn; ayrı PG preflight23 PASS/exit0/reaped (0.224sn). PG23 helper/consumer/preflight baytları P4=P5 olduğundan özgün ilk makbuz korunur, tekrar koşulmuş sayılmaz. İlk focused18 ve combined27 koşuları birer selector TypeError/exit1/reaped olarak tarihsel kalır; bu model seçimi hatası native/runtime/OS sızıntısı değildir. Gerçek P5 fixture2 birleşik ordinary27 PASS/exit0/reaped, unittest0.499sn; yapı old8+focused18+tek nested PG23 wrapper’dır. Public fixture10 kaynak kopyası exact doğrulandı. Üç kabul özgün dış owner errors[]/cancelled[] makbuzlarına bağlıdır;18/23/27 sonuçları toplanıp Cargo/native vaka veya mevcut14’ün yeniden kabulü sayılmaz. Exact Proposal5 `/private/tmp/zee-k300/k308-starter-proposal-5/PREPARATION.json` SHA-256 `cddda1f8bbcd3973fb045fa974c7a6aa927f3e485f2416d2882272f29b585b33`; bağımsız static peer `75b005a3e0e01ad4a073970a49643fc2b66e8f2cce970669cc33448bb48522f8`; actual-results peer `836b53ceb61ec95286b37e358c7d94de9ebf3be754e8ddd24ef73902c260aa4f`; selector düzeltme kaydı `6a9511ec68a6e9f8f702bb7bb865e443cdf22212e2c99a60ebe3252101c68589`. Dört source pini: `scripts/tests/starter-content-native.py`=`3dcb1da978a82ec9e2710d0d6de5e432a5c5fc2f4ce385c0ad79736fe3cbab50`, `scripts/tests/starter-content-test.py`=`93e7e23625eaf6a2732bcc99bdd86506e5e56a4d4238ba332d242e672cf1c80a`, `scripts/tests/starter-pg-owner-preflight-test.py`=`fd8c3d2b7e7c40feed710c93e410e3ce64f97535cf9a4213f43785acd70e4abe`, `compiler/tests/starter_content_testi.rs`=`d3471b0d129816c1e9c941409796172bb156a03fb905f53f979e9bb8d760d9d4`. Bu kayıtlar actual kaynak/test baytları ve bağımsız root/peer inceleme/özgün owner makbuzlarıyla bağlıdır. Ordinary baseline8, odaklı inert yöntemler ve birleşik ordinary wrapper sonucu ayrı kapsamdır; model sayıları Cargo/native sayısına eklenmez.

Shared `native-pg-owner.py` exact6e5f korunur. `ZEE_STARTER_NATIVE_OUT` yalnız internal ignored testin taze mutlak output seçimi olup ürün CLI/API kapasitesi açmaz;0700 geçici-root varsayılanı korunur.

PHC/parola/cookie/request/cert/key/DSN özel baytları veya bunların hash’leri public kanıta yazılmaz. Public proof/progress/loglar yalnız izinli yaşam döngüsü/sonuç metadata’sıdır; eski private runtime/kök/PID/credential aranmaz veya benimsenmez. Mevcut route/PHC/session/CSRF/media güvenlik oracleları dar test-harness düzeltmesiyle gevşetilmez.

**Kapanış önkoşulu:** Bu dar kapanış yalnız exact belge overlay’inde gerçek tam final11 kabulü ve onu kaydeden temiz kapanış commit’inin kendi özgün dış owner/public makbuzlarıyla geçerlidir. Her gerçek kabul kendi exact başarılı deneme kayıtları ve hash’leriyle izlenir; başarısız önceki deneme kapanış kanıtı değildir. Bu belgeler kendi kapanış commit SHA’sını üretmez; dış makbuzlar izler.

| Gerçek public kayıt | Konum | SHA-256 |
| --- | --- | --- |
| source_gate | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-gates-1/PROOF.json` | `4ce1698419f7d3aecdc2e13cbfdefaa159689e2d42e3acd79cdafae2e18471d8` |
| source_gate_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-gates-controller-1.json` | `a6f7950a3753c76839caaa818a9c9bcdda06101f65c3d33929ae89d9af732bb7` |
| source_commit | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-commit-1.json` | `d68bd9fd28a9bacafcdd5955b8c292ec99b3f0bc8b83c632de44c4c1e59abe29` |
| source_commit_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-source-commit-controller-1.json` | `df9be65ff3cd523f08a93617a973c679f1a4746be8e8489146951eb9b681bb97` |
| native_driver_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-1/PROOF.json` | `feb09e70e89b9946e30331c7ae3b044da0c77f9c5f48ce05c1ff0c18b376d558` |
| native_driver_owner | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-controller-1.json` | `08471af35cade3240e94f09028f37ea98b7f4389dc29afc973b77ca49fa41138` |
| native_inner_proof | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-native-starter14-1/native/proof.json` | `1b67d601d6f3fa2eb54c78a89c6041b2e7f8cf1ee5d5ac0629ebc7bbba1ca8d9` |
| root_native_audit | `/private/tmp/zee-k300/K308-NATIVE-ROOT-AUDIT-1.json` | `0fe921fc2c1994bae56773a1185a4fa6ca961a966ca502afc07e9de46d183b7b` |
| native_peer_review | `/private/tmp/zee-k300/K308-NATIVE-PEER-REVIEW-1.json` | `2acfbd8dba35ea13371407b288078f3df5c3277f33c83d11119b2dab2852c856` |
| frozen_acceptance | `/Users/mustafaerbay/.codex/zee-evidence/2026-10-14-urunlesme/k308-frozen-acceptance-1.json` | `9e7538a35c86a142bfe7de6892a490994c748a908e9ba3094967ba0ca4b5a1a4` |
| source_pins | `/private/tmp/zee-k300/k308-source-pins.json` | `2808178e2ebe9af8af556a7b3fc685d3005d23dd0eab763126dedeff2e762180` |
| closure_template | `/private/tmp/zee-k300/K308-CLOSURE-FINAL-SOURCE-TEMPLATE-1.json` | `e29d24881a61b806bb46eb16456d928c6cedaa9a293251fee8526e99d3595c08` |
| closure_template_review | `/private/tmp/zee-k300/K308-CLOSURE-TEMPLATE-SOURCE-BINDING-INDEPENDENT-REVIEW-1.json` | `e97aca7c28c26b83623c12b714d575b7e5f681c465762982bbed39ff1d67cca8` |
| K308-ATOMIC-APPLICATION2-ACTUAL-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-ATOMIC-APPLICATION2-ACTUAL-INDEPENDENT-REVIEW-1.json` | `f4668a08a0614528d8add1ed04570f76d7864b3ec82d3f6acd49f0f14306a2e1` |
| K308-CONTROLLED-RESULTS-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-CONTROLLED-RESULTS-INDEPENDENT-REVIEW-1.json` | `836b53ceb61ec95286b37e358c7d94de9ebf3be754e8ddd24ef73902c260aa4f` |
| K308-ATOMIC-LOCAL-SHADOW-CORRECTION-INDEPENDENT-REVIEW-1.json | `/private/tmp/zee-k300/K308-ATOMIC-LOCAL-SHADOW-CORRECTION-INDEPENDENT-REVIEW-1.json` | `81641b09dd35f20c1017cadadea211abac7a6a06402e026cd820a029c706e784` |
| native_driver_preparation_review | `/private/tmp/zee-k300/K308-NATIVE-DRIVER-ACTUAL-INERT-MODELS-INDEPENDENT-REVIEW-1.json` | `94dba2a083f1f565de1ce69c83a683ec0d5027466be7faaa74b25628e0e7a328` |

Diğer üç PG tüketicisi, P20/P23 kısmi ve diğer açık ürün/insan/platform/dış girdiler, RC/soak/IDE ve C1/K288/P33/K293 ret sınırları korunur; 39 plan statüsü değişmez. Yeni compiler özelliği yoktur.

Bilinçli etki incelemesi: production Rust175, compiler grammar/API/ABI/dependency/katman, spec normatif madde/RFC, kullanıcı tanısı/katalog, sabit performans iş yükü ve compiler/LSP kalıcı durum değişmez. Native tüketilen `docs/versioned/0.8/icerik-paneli.md` ürün komutları değişmediğinden bilinçli unchanged tutulur; kapanışta source-pinli rehber baytları değiştirilerek native kanıtı bayatlatılmaz. ADR-148 ve bu dar durum kayıtları atomik belge kapsamını taşır.

## 17 Ekim 2026 teknik kabul devamı

K-312 mevcut UTF-16/NFC/morfoloji davranışını dört birleşik LSP testiyle
korur; production özellik eklemez. Kullanıcıya ait canlı Zee ürünleri var;
eksik olan tam anonim korpus ve exact ikili/kaynak kabul kaydı ürün yokluğu
olarak yorumlanmaz. [Teknik kapanış](v1-teknik-kapanis-20261017.md).

K-313 iki yeni same-backend native test ve exact on-vaka/15-model koşucusuyla
mevcut tenant transaction bağlamı temizliğini korur. Production kaynak,
API/grammar, profil, retry veya kalıcı durum değişmez. Genel P31/ürün ve V1
sınırları [teknik kapanışta](v1-teknik-kapanis-20261017.md) ayrı izlenir.
