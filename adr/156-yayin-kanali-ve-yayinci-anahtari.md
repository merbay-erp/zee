# ADR-156 — Resmî yayın kanalı ve yayıncı anahtarı

- **Durum:** kabul edildi
- **Tarih:** 19 Ekim 2026
- **İlgili:** ADR-068, ADR-071, ADR-102, ADR-154, ADR-155, P24, P30, V1-P1-25

## Bağlam

`surum-artefakti` iki temiz klonda eş SHA-256, SBOM, provenance ve
`zee-surum-imza-v1` Ed25519 imzası üretebiliyordu; ancak güvenilen yayıncı
anahtarı, imzasız yayını reddeden bir kanal ve kullanıcının derleme yapmadan
imzayı doğrulayabileceği bir yol yoktu.

## Karar

- **Yayıncı anahtarı:** kimliği ve açık anahtarı [docs/yayinci-anahtari-v1.txt](../docs/yayinci-anahtari-v1.txt)
  içinde sabittir. Özel anahtar açık deponun `ZEE_SURUM_ANAHTARI` Actions
  sırrındadır; şifreli yedeği proje sahibindedir. Anahtar dönüşü yeni bir ADR ve
  yeni sabit dosyayla yapılır.
- **Kanal:** `v*` etiketi `surum-adayi` iş akışında Linux x86_64, macOS arm64 ve
  Windows x86_64 için GitHub'ın kendi makinelerinde iki temiz klonda derler ve
  imzalar. `yayinla` işi her platformun imzasını sabit anahtara karşı
  `scripts/imza-dogrula.sh` ile doğrular; imzasız ya da doğrulanamayan artefakt
  varsa yayın yapılmaz. Paketler ve `ZEE-PAKETLERI.sha256` GitHub Releases'e konur.
  Elle tetikleme derler ve imzalar, yayınlamaz.
- **Kullanıcı doğrulaması:** `bash scripts/imza-dogrula.sh <klasör>` yalnız
  OpenSSL 3+ ile alan ayrımlı (`zee-surum-v1\0`) Ed25519 imzasını ve ardından
  her dosyanın özetini denetler.

## K-484 ve K-485 · 14 Aralık 2026

Yeni bir `v*` etiketinin push olayı kurulum tatbikatını ve bellek
ölçümünü aynı kaynaktan çağırır. Üç platformun üretimi, kurulumları ve
bellek sınaması başarılı olmadan yayın işi çalışmaz. Elle başlatılan
derleme etikette de yayın yapmaz. Sürüm etiketi, kaynak ve kanal eşliği
[ADR-093](093-deterministik-build-kimligi.md) ile tanımlıdır.

[Yayın kümesi denetimi](../scripts/yayin-kumesi.py) her hedef için iki
ikilinin özetini tatbikat raporu ve iki temiz klonun kaydıyla eşleştirir.
Eksik veya fazladan dosya, yanlış kaynak, sürüm, hedef, SBOM ya da
provenance eşleşmesi yayını durdurur. Ed25519 imzası `SHA256SUMS`
dosyasını kapsar. Diğer dosyaların tutarlılık kontrolü ayrı bir adımdır.
Paketler yüklenmeden önce etiketin hâlâ aynı commit'e çözüldüğü denetlenir.

## K-496 · 15 Aralık 2026

İki temiz klondaki eşitlik, paketlemeden sonra kullanıcıya ulaşacak
dosyaların izinlerini ve hedef sistemde çalıştığını göstermez.
14 Aralık'ta yayımlanan rc.5 Unix arşivlerinde `dil` ve `dillsp`
izinleri `0644` idi. [Kurulum betiği](../scripts/kur.sh) ikisini
`0755` ile kurar. Yeni kontroller geçmiş yayınlara uygulanmaz.

- [Kurulum tatbikatı](../.github/workflows/kurulum-tatbikati.yml)
  Linux, macOS ve Windows raporlarına Ubuntu 24.04 ve macOS 15
  raporlarını ekler. İki ek sistemde ana tatbikatın ikilileri
  kullanılır. Beş raporun derleme kimliği ortak olmalı ve her
  platformun ikili özetleri yayın paketiyle eşleşmelidir. Her ortamda
  CLI ile LSP aynı derlemeyi bildirmeli, `didOpen` sonrasında aynı
  belgede tek `A001` tanısı alınmalıdır.
- [P29 sistem değerlendirmesi](../docs/derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
  imzalı paketleri Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10
  22H2 x64 istemcide ayrıca ele alır. Sanal makine kabul edilir.
  Windows Server tatbikatı masaüstü istemci kabulü sağlamaz.
- [Yayın arşivi denetimi](../scripts/yayin-arsivleri.py) paketleme
  sonrasında üç arşivi ve dış özet listesini doğrular. Arşiv başına
  yedi dosyanın içeriği doğrulanmış girdilerle aynı olmalı ve Unix
  ikililerinin izni `0755` olmalıdır. Eşleşme sağlanmadan yükleme
  yapılmaz. Yayıncı imzasının kapsamı değişmez.

## K-502 ve K-503 · 15 Aralık 2026

[K-502](../docs/urunlesme-p29-cihaz-kabul.md) ile v1.0.0 için asgari
hedefler Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10 22H2 x64
masaüstü istemcisidir. Bu karar sırasında Windows 10 kurulumu ve
kaldırması henüz doğrulanmamıştı.

[K-503](../docs/guvenlik-surum-kapisi.md) yalnız v1.0.0 için bağımsız
güvenlik ve kriptografi incelemelerini, GB-109 ve GB-131'in kapanışını,
ürün ve sağlayıcı kabullerini yayın önkoşullarından çıkardı. Açık riskler
izlenir. CI, otomatik denetimler, yayın onayı ve sabit anahtarla imza
doğrulaması zorunludur. [K-504 beta provası](../docs/kararli-v1-kanitlari.md)
`3cc3a95c` kaynağını kapsar. Kararlı paketin kendi imzası, tatbikat ve
arşiv sonuçları ayrıca doğrulanır.

## K-506 · 15 Aralık 2026

[Windows 10 istemcisinde](../docs/urunlesme-p29-cihaz-kabul.md) imzalı
rc.5 paketi salt okunur ISO'dan düzeltilmiş `kur.ps1` ile kuruldu.
Kurucu yalnız özeti doğrulanan hazırlık kopyasını yazılabilir yapar.
Yayıncı imzasının kapsamı ve paket içeriği değişmedi. Sanal makinede
geçici `RemoteSigned` ilkesiyle CLI, LSP ve kaldırma geçti. Önceki
`Restricted` ilkesi geri yüklendi. Ağ bağlıydı. Deneme boş ev ve
geçici dizinlerle başladı. Proje sahibi yalnız bu ortamdaki imzalı
rc.5 ikilileri ve düzeltilmiş kurucu için sonucu kabul etti. Kararlı
paketlerin kabulü açık kalır.

## Sonuçlar

P24'ün güvenilir imza ve kanal koşulu ön sürümlerde doğrulandı.
[rc.5 kaydı](../docs/kararli-v1-kanitlari.md) üç platformu kapsar.
K-494 ile v1.0.0 için fiziksel Windows denemesi zorunlu olmaktan çıktı.
P30 açık kalır. Windows paketinin imza ve kanal denetimleri korunur.
Denetimler `compiler/tests/yayin_imzasi_testi.rs`,
[yayın kümesi](../scripts/tests/yayin-kumesi-test.py) ve
[arşiv testleri](../scripts/tests/yayin-arsivleri-test.py) ile sınanır.

## K-507 · 16 Aralık 2026 · Kabul edilen arşivleri yayımla

K-484 ve K-496 ile denetlenen beş CI raporu, üç asgari sistemde imzalı
arşivlerin sahibi tarafından incelendiğini göstermez. Eski akışın aynı
işte paketleme ve yayın yapması bu inceleme için bekleme noktası
bırakmıyordu. Dış RC kabulü de yalnız sürüm günündeki denetime bağlıydı.

[Kararlı yayın kabulü](../docs/yayin-kabulu.md) iki kararı ayırır.

- Etiket öncesi yerel kapı mevcut [ADR-124](124-exact-kaynak-dis-rc-kaniti.md)
  sözleşmesini uygular. Yetkili imzacı yalnız kapı, korumalar ve ana dal CI
  sonuçları doğrulanınca aynı kaynağı ve etiketi onaylar. Açıklamalı etiket
  bu beyanı taşır. İmza alanı ve güvenilen açık anahtar paket imzasından
  ayrıdır. Günlük koşular, başka bir SHA veya bir CI makbuzu dış RC
  kanıtı yerine geçmez.
- Yeni etiketin gönderildiği çalışmada yazma izni olmayan paketleme işi
  üç arşiv, SHA-256 listesi ve küme kimliğini saklar. Kimlik kaynak ve ağaç,
  etiket, çalışma ve deneme, RC beyan özeti ve her arşivin SHA-256
  değerinden oluşur. Önceki denemenin onayı yeni kümeye taşınamaz.
- Üç sistemdeki [P29 incelemesi](../docs/derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
  ve `zee-kararli` ortamındaki sahip onayı kararlı dağıtım için zorunludur.
  Elle rapor teslimi yayın yapamaz. Yetkili son iş, yalnız sahip kararının
  belirttiği kümeyi ve raporları yükleme öncesinde yeniden denetler.
  Yeniden derleme veya paketleme yapılmaz. API yanıtı ya da zorunlu
  alan eksikse yayın engellenir. Yönetici atlaması kapalı olmalıdır.

Paket imzasının kapsamı ve mevcut yayıncı anahtarı değişmedi. Etiket
koruması ve ortam incelemesi bu iş akışındaki yayını sınırlar. Depo
yöneticisinin GitHub dışındaki yetkilerini iptal etmez. İş akışının
canlı erişim kanıtı [GB-230](../docs/guvenlik-bulgulari-v1.tsv) ile izlenir.

### K-507 · Koruma kimliği

[GitHub kural API'si](https://docs.github.com/en/rest/repos/rules#get-a-repository-ruleset)
okuyucuya kuralı gösterse de `bypass_actors` alanını gizleyebilir. Eksik,
bozuk veya beklenenden farklı istisna listesi her iki denetimde yayını
durdurur. İlk [Actions denemesi](https://github.com/merbay-erp/zee/actions/runs/49739978025)
salt okuma izniyle bu sınırı gösterdi.

Yalnız bu depoya kurulan özel uygulama zorunlu metadata okuma izni ve
kurala yazma erişimini sağlayan `Administration: write` taşır. Bu erişim
depo ayarlarını değiştirebilir. Uygulamaya içerik veya iş akışı yazma
izni verilmez. Kişisel erişim belirteci kullanılmaz. Sahip, anahtara erişen
iki ortamı ve tam kaynak kimliğini inceleyerek onaylar. Ön denetimin
`zee-koruma` onayı son pakete izin vermez.

Her iş [sabitlenmiş eylemle](../docs/github-actions-pinleri-v1.tsv) kendi
kurulum belirtecini alır. Betik bu yetkiyi sadece kural ayrıntılarını
okuyan GET çağrılarıyla sınırlar. Yayıncı işin yükleme adımına uygulama
belirteci aktarılmaz. Bu ayrımın sınırı, sahip incelemesinden geçen iş
akışına ve aynı işte çalıştırılan koda duyulan güvendir.

## K-508 · 16 Aralık 2026 · Kabulün ömrü ve kesintiye dayanıklı yayın

**Kabul edildi.** Kararlı etiket ve yayın kararı açık kalıyor.
K-507'nin salt kural ayrıntısı iznine yalnız değişmez yayın ayarını
okuyan `GET /immutable-releases` eklenir. GitHub uygulamasının
kurulum kapsamı ve izinleri değişmez. Kontrol süreci ile dosya
yükleyen süreç aynı belirteci alamaz. GitHub'da değişmezlik kapalıysa
veya durumu okunamazsa iş durur. İş akışı ayarı değiştiremez.

İki ebeveynli master birleşmesi, PR ucu ile ağaç eşliği, altı iş,
dört doğrulanmış CI arşivi ve sahip onaylı koruma provası
[bağımsız kabulün](../scripts/master-kabul.py) girdileridir. Başka bir
kaynak, deneme veya prova o kabulü geçersiz kılar. Yerel RC kapısı
aynı kaynağın kabul özetini, etkinleştirme olayını ve dış manifesti
`zee-rc-etiket-v2` alanında imzalar. Anahtarın açık kısmı depo
değişkeninden, parmak izi sürümlenen [geçmişten](../docs/rc-imzacilari-v1.json)
gelir. İptal kaydı yeni master gerektirir. Önceki kaynak için bekleyen
işlemler durur. İmza ile kapı arasındaki güven sınırı yetkili yerel
imzacı ve incelemeli kaynak geçmişidir.

Bir etiketten yalnız bir küme üretilebilir (K-519). Depo genelinde
tek bir etiket çalışması ilerler. Yayın kararı aynı SHA, küme, taşıma
kimlikleri ve kararlı sürümde P29 raporlarına bağlıdır. K-521 ile yayın
işinin yinelenmesi (toparlama) kapatıldı. Ayrı üretim, geçmiş kararı
kullanma, varlık silme ve üzerine yazma yolu yoktur.

Görünürlükten önce üç arşiv, dış özet listesi, onaylar ve makbuz
geri okunur. Makbuz dosyaları önceki denemeleri bağlar. Son makbuzun
dışarıda tutulan özeti, Actions verileri silinse bile bağımsız okumaya
izin verir. Makbuz gizliyken hazırlanır. Sonucun kanıtı için
GitHub'daki görünürlük ve değişmezlik de doğrulanmalıdır.

[GB-231](../docs/guvenlik-bulgulari-v1.tsv) canlı kabulü izler.
GitHub'ın depo ayarları ve yayın için ortak bir atomik işlemi yoktur.
İş akışı dışından yetkili bir yönetici son denetimle görünürlük
değişimi arasına girebilir. Fark veya yanıt kaybında başarı kaydedilmez.
Yayımlanmış olabilecek veri otomatik silinmez. Kalıcı kaydı kontrol et
ve [kesinti sırasını](../docs/yayin-kabulu.md) izle.

## K-519 · 21 Aralık 2026 · Yarıda kesilen üretimin yinelenmesi

**Kabul edildi.** `v1.0.2` üretiminde GitHub iki macOS işine makine
vermedi ve işleri iptal etti. Üretim yalnız ilk denemede yapılabildiği,
etiket de silinemediği için sağlam kaynak yayımlanamaz kaldı.

Aynı etiket çalışmasında "başarısız işleri yeniden çalıştır" ile üretim
en fazla beş denemeye kadar sürdürülebilir. [Denetim](../scripts/yayin-omru.py)
önceki her denemenin iş listesini GitHub'dan okur ve şunları ister:

- Bütün işler bitmiş, sonuçları yalnız başarı, iptal veya atlama.
- En az bir iş iptal edilmiş.
- `paketle` ve `yayinla` atlanmış, yani küme üretimi hiç başlamamış.

Tek bir başarısız veya süresi dolmuş iş yinelemeyi kapatır. Tekrar
üretilebilirlik, kurulum veya bellek hatası yeniden denenerek geçilemez;
yeni kaynak ve yeni etiket gerekir. Paketleme başladıktan sonra da yeni
küme üretilemez. Koşul mühürlemeden önce, P29 tesliminde ve her yayın
aşamasında yeniden okunur; çalışmada ikinci bir `kabul-` artefaktı ret
nedenidir. Etiket öncesi yetki yinelenmez: başlangıçtaki RC özeti
mühürlemede baştan doğrulanan özetle karşılaştırılır.

`kume.json` kendisini üreten denemeyi taşır. Yayın kararları 1'den
başlar; yayın işinin yinelenmesi kümenin deneme numarasını değiştirmez.
Sınır: iptalin nedeni GitHub kaydından ayırt edilemez. Yetkili sahibin
elle iptal ettiği iş de yinelenebilir; bu durumda da bütün işler başarıyla
bitmeden küme oluşmaz.

Reddedilen seçenekler: etiketi silip yeniden atmak, denetimi kaldırmak
ve başarısız işlerin de yinelenmesine izin vermek.

## K-528 · 23 Aralık 2026 · Görünür kılma yazısının yanıtı

**Kabul edildi.** Bağımsız inceleme (AUD-001) şu yolu sahte sunucuyla
gösterdi: görünür kılma isteği kabul ediliyor, yanıtı yayını henüz değişmez
göstermiyor; iş "yayın değişmez değil" ile duruyor, oysa yayın görünür olmuş
oluyor. Gerçek GitHub'da gözlenmedi.

- Yazının yanıtında yalnız kendi kaydımız olduğu denetlenir: kimlik, yayıncı
  ve içerik. Farklı kimlik ya da içerik beklenmeden durdurur.
- Görünürlük ve değişmezlik, K-523'ün sınırlı okumasından beklenir. Süre
  dolarsa iş yine durur; tam denetim gevşemez.
- Yazı en çok bir kez gönderilir. Belirsiz yanıtta yeniden yazılmaz.

Canlı prova yapılmadı; bir sonraki etiket deneme ortamı olarak kullanılmaz.

## K-529 · 23 Aralık 2026 · İmza doğrulamanın araç önkoşulu

**Kabul edildi.** `scripts/imza-dogrula.sh` onaltılık alanları `xxd` ile
çeviriyordu; araç yoksa betik 127 ile çıkıyor, bu imza reddinden ayırt
edilmiyordu (AUD-004). Dönüşüm artık Bash içinde yapılır. Önkoşul Bash ve
OpenSSL 3'tür; onaltılık olmayan alan açık `RET` iletisiyle reddedilir.
Windows'ta uçtan uca doğrulama bu değişiklikte sınanmadı.

## K-592 · 27 Aralık 2026 · Beşinci canlı yayın

`v1.3.0` aynı zincirle yayımlandı. Üretim dördüncü denemede tamamlandı; ilk üç deneme yalnız GitHub macOS makinesi bulunamadığı için iptal oldu, hiçbir test düşmedi.
Zincirde değişiklik yapılmadı.

## K-585 · 26 Aralık 2026 · Dördüncü canlı yayın

`v1.2.1` aynı zincirle yayımlandı. Master kabulü, üretim ve yayın işi ilk
denemede geçti; yineleme gerekmedi. Zincirde değişiklik yapılmadı.

## K-576 · 25 Aralık 2026 · Üçüncü canlı yayın

`v1.2.0` aynı zincirle yayımlandı. macOS makinesi iki denemede verilmedi;
yalnız iptal edilen işler yinelendi ve küme üçüncü denemede mühürlendi.
Yayın işi ilk denemede geçti. Etiketten önce master kabulü bir kez durdu:
CI'da yalnız bir iş yinelendiği için ölçüm raporunun deneme numarası koşunun
numarasından geride kalmıştı. İlgili iş yinelendi, iki eski rapor yedeklenip
silindi ve kabul geçti. Kısmi yinelemenin kabulle uyumu açık iştir.

## K-555 · 24 Aralık 2026 · İkinci canlı yayın

`v1.1.0` aynı zincirle yayımlandı. Üretimde macOS makinesi üç denemede
verilmedi; yalnız iptal edilen işler yinelendi ve küme dördüncü denemede
mühürlendi. Etiket izni ilk denemedeki kayıttan taşındı (K-521). Beş deneme
sınırı (K-519) bu yayında bir deneme payıyla yetti; sınırın yeterliliği tek
ölçümle kanıtlanmış sayılmaz. Yayın işinin yinelenmesi açık kalır.

## K-525 · 22 Aralık 2026 · İlk canlı yayın

`v1.0.5` bu zincirle yayımlandı. Üretimde yalnız kapasite yüzünden iptal
edilen iş yinelendi ve küme ikinci denemede mühürlendi; etiket izni ilk
denemedeki kayıttan taşındı (K-521). Yayın işi ilk denemede taslağı, dosyaları
ve görünür kılmayı tamamladı (K-523). Tek bir yayında beklemelerin kaç kez
devreye girdiği ölçülmedi. Yayın işinin yinelenmesi açık kalır.

## K-523 · 22 Aralık 2026 · Liste gecikmesi

**Kabul edildi.** `v1.0.4` üretimi ilk denemede mühürlendi, üç sistem raporu
teslim edildi ve sahip yayın kararını verdi. Yayın işi taslağı oluşturdu,
ardından yayın listesinde aradı ve bulamadı: "tekil taslak oluşmadı". Paket
yüklenmedi, hiçbir şey görünür olmadı. Taslak daha sonra listede göründü; en
olası neden GitHub'ın yeni kaydı listeye gecikmeyle yansıtmasıdır. Bu yol
canlıda ilk kez çalıştı.

- Yeni taslak önce kendi adresinden okunur ve kimliği denetlenir. Ardından
  liste en çok 13 kez, 5 saniye arayla okunur.
- Yüklemelerden sonraki dosya listesi denetimleri aynı kuralı kullanır.
- Taslağın kendi adresinden ilk okunuşu yalnız "bulunamadı" yanıtında, görünür
  kılma sonrasındaki okuma yalnız yayın hâlâ taslak görünürken aynı sınırla
  beklenir. Başka hata kodunda beklenmez.
- Görünür kılma sonrasında beklenen yanıt, yayının görünür **ve** değişmez
  okunmasıdır. Aradaki her yanıtta kimlik, yayıncı ve içerik denetlenir;
  yalnız kendi kaydımızın eski görünümü beklenir, yabancı yanıtta durulur.
- Taslak oluştuktan sonraki ikinci doğrudan okuma da aynı sınırla bekler: bir
  okumanın görmesi sonrakinin de göreceğini garanti etmez.
- Bekleme koşulu istemcinin "bulunamadı" iletisine bağlıdır; bir test gerçek
  istemcinin bu iletiyi ürettiğini sabitler.

**Açık.** Bekleme deneme sayısıyla sınırlıdır, toplam süreyle değil; her
istek 90 saniyeye kadar sürebilir. GitHub'ın görünürlük ve değişmezlik
alanlarını aynı anda yansıtıp yansıtmadığı ölçülmedi.
- Bekleme yalnız eksik kayıt içindir. Listede yabancı, fazla ya da farklı bir
  kayıt görünürse beklenmeden durulur. Süre dolarsa da durulur.
- Yazma istekleri yinelenmez; kural yalnız okumayı kapsar.

**Ölçüm.** Yayımlanamayan `v1.0.4` çalışmasında yayın işi yeniden başlatıldı
ve sahip ortam onayını ölçüm amacıyla verdi. İş ilk adımda kendini reddetti,
yazma yapılmadı. Görülenler: yinelenen denemede önceki onaylar listelenmez;
o denemeye verilen onay listelenir; önceki denemenin iş sonuçları okunabilir.

**Açık.** Yayın işi yinelenemez (K-521). Taslak ve makbuz zinciri ilk yayın
kararına bağlıdır ve o karar sonraki denemede GitHub'dan okunamaz. Güvenli
yineleme, önceki kararları ayrı bir kayıtla taşıyan yeni bir zincir ister.

## K-521 · 21 Aralık 2026 · Yinelenen denemede onay kaydı

**Kabul edildi.** `v1.0.3` üretiminde GitHub macOS tatbikatına makine vermedi.
K-519 ile yalnız o iş yinelendi ve bütün işler geçti. Ancak mühürleme
"tek koruma izni" diyerek durdu: GitHub, yeniden çalıştırılan denemede önceki
denemelerin ortam onaylarını onay geçmişi uç noktasında göstermiyor. Tek
denemeli çalışmalarda aynı uç nokta onayı gösterir. K-519 testleri bu
davranışı yanlış modellemişti; canlı kayıt düzeltmenin kaynağıdır.

- Etiket iznini yalnız ilk denemedeki `yetki` işi GitHub'dan okur ve doğrular.
  Doğrulanan izin kanonik JSON olarak iş çıktısına yazılır. GitHub başarılı
  işin çıktısını yinelenen denemeye taşır (`v1.0.3` kaydında görüldü).
- Mühürleme, P29 kararı ve yayın bu kaydı ister. Onay görünüyorsa kayıtla
  birebir eşleşmelidir. Kayıt beklenen tek biçime (sahip, koruma ortamı,
  `ETIKET` metni) eşit olmalıdır. Onay listesinin boş gelmesi yalnız
  yinelenen üretimde kabul edilir.
- Yayın kararı yalnız o denemede görünen tek `YAYIN 1` onayıdır. Önceki
  yayın kararları okunamadığından toparlama zinciri doğrulanamaz; yayın işi
  yinelenmez. Yinelenebilir yayın ayrı tasarım ve canlı prova ister.

Güven sınırı: iş çıktısı yalnız etiketlenmiş iş akışının `yetki` adımınca
yazılabilir. Bu, aynı iş akışına ve koda duyulan güvenle sınırlıdır.
Reddedilen seçenek: izni sonraki denemede yeniden istemek; GitHub başarılı
`yetki` işini yinelemez ve "hepsini yeniden çalıştır" etiket yetkisini
yeniden doğuramaz.

## K-509 · Bash 3.2'de hata çıkışı (17 Aralık 2026)

Bash 3.2.57'de tek başına başarısız olan `[[ ... ]]` sonrasında
`set -e` açıkken de sonraki komut çalışabiliyor. Bu komutun başarısı
önceki hatayı gizleyebilir. [Araç zinciri testindeki](../scripts/tests/rust-arac-zinciri-test.sh)
11 ara denetim ve [Unix tatbikatındaki](../.github/workflows/kurulum-tatbikati.yml)
dört denetim bu nedenle hatada açıkça `exit 1` ile durur. Etiket ve SHA biçimi
yalnız elle başlatılan `signed-unix` adımında, sistem ve mimari ise
her iki Unix tatbikatında kurulumdan önce sınanır. Yayın kümesindeki
bağımsız rapor denetimi korunur.

18 Aralık'ta kurulum denetimleri, hangi koşulun sağlanmadığını
standart hata akışına yazacak şekilde güncellendi. [K-509 testi](../scripts/tests/bash-durus-test.py)
her koşulu ayrı ayrı, ayrıca kurulumun iki komut bloğunu gerçek dallanma
sırasıyla sınar. [ADR-071](071-kurulum-kaldirma-sozlesmesi.md) uyarınca
geçersiz girdide ilk API çağrısına veya kuruluma geçilmez.
