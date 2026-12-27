# Kararlı V1 için kanıt durumu

18 Aralık 2026 · K-477–K-509 · [39 işin kaydı](urunlesme-plan-v1.tsv) · [Sürüm kapıları](v1-surum-kapilari.md)

**İlk kararlı sürüm [v1.0.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.5) 22 Aralık 2026'da yayımlandı (K-525).**
Aşağıdaki kayıtlar bu yayına giden kararları ve önceki denemeleri tarih
sırasıyla tutar; eski "NO-GO" cümleleri yazıldıkları günün durumudur.

## K-592 · v1.3.0 yayımlandı

**27 Aralık 2026.** Kaynak `7e2964ef9359851d75e7fc529f8a71c4ee0e00e1`.
[v1.3.0](https://github.com/merbay-erp/zee/releases/tag/v1.3.0) beşinci kararlı sürümdür; K-498, K-581, K-582, K-584 ve
K-586 değişikliklerini taşır.

- **RC kanıtı:** 13 ASan hedefi ve iki Miri grubu aynı kaynakta geçti; kanıt
  paketi manifest özeti `5428a3a4d03a7b3b76c3565b9e4ece52ed9cc2e81586292769c1752392dc1311`.
  Güvenlik kapısı `--surum-adayi` ile geçti (1958 test geçti, 38 atlandı).
  Atlanan testlerden üç PostgreSQL 16.15 testi ayrıca koşuldu ve geçti; dış
  etki testi ilk koşuda, paralel derleme sınanan ikiliyi yenilediği için
  düştü, tek başına yinelenince 11/11 geçti.
- **Prova ve kabul:** prova çalışması `52002610410`; master kabulü geçti.
- **Üretim:** çalışma `52004041774`. Üretim dördüncü denemede tamamlandı; ilk üç deneme yalnız GitHub macOS makinesi bulunamadığı için iptal oldu, hiçbir test düşmedi. Kabul
  artefaktı `17937592601`, küme özeti
  `bb4f5bf6bdfd65c1ed9d36ce5856a1cb5a394f479762c2c10249584fb611681c`.
- **P29:** Ubuntu 24.04.5 x86_64, Windows 10 22H2 (19045.2006) ve macOS 15.6.1
  arm64 sanal makinelerinde imza, kurulum, sürüm, program, dil sunucusu ve
  kaldırma adımları geçti. Ubuntu ve Windows makinelerinde ağ bağdaştırıcısı
  yoktu. Windows'ta betikler yine yalnız `CurrentUser` kapsamında geçici
  `RemoteSigned` ilkesiyle çalıştı; ilke deneme sonunda geri alındı. Teslim
  çalışması `52068071106`, rapor özeti
  `29610e2ee6c791f43ff2329be58b1c3bf7a6392ae69612b56029874a077012e3`.
  Fiziksel cihaz kanıtı değildir.
- **Yayın:** sahip `YAYIN` kararını verdi. Yayın kimliği `499249233`,
  `2026-12-27T06:28:33Z`, değişmez. Makbuz `ZEE-MAKBUZ-1.json`, özeti
  `ba9a8a4c6d3928ec2ff128da98d8e9e4559fe5dfacbf58fe627ca4f73f3e0018`.
- **Yayın sonrası:** yayından indirilen üç arşiv küme özetleriyle eşleşti;
  `yayin-islemi.py --yayin-id` doğrulaması çıkış 0 verdi.

**Açık kalanlar:** K-585'tekilerle aynıdır: katılımcı oturumları, fiziksel
Windows denemesi, bağımsız güvenlik ve kriptografi incelemeleri, GB-109 ve
GB-131, ürün ve sağlayıcı kabulleri. Yayın işi hâlâ yinelenemez.

## K-587 · v1.3.0 hazırlığı

**26 Aralık 2026.** Proje sahibi sıradaki kararlı sürümün `v1.3.0` olmasına
karar verdi ve K-502, K-494, K-499, K-503 kapsamını bu sürüm için aynen
onayladı. Aşağıda önceki sürümler için yazılan kapsam `v1.3.0` için de okunur.
Muafiyetler başarılı test sayılmaz; riskler açık kalır. Bütün kabuller yeni
kaynakta baştan alındı ve sürüm 27 Aralık'da yayımlandı (K-592).

## K-585 · v1.2.1 yayımlandı

**26 Aralık 2026.** Kaynak `040310bab9358168f74bcda397e788c7c4215dff`.
[v1.2.1](https://github.com/merbay-erp/zee/releases/tag/v1.2.1) dördüncü kararlı sürümdür; GB-242, GB-243 ve K-572
düzeltmelerini taşır.

- **RC kanıtı:** 13 ASan hedefi ve iki Miri grubu aynı kaynakta geçti; kanıt
  paketi manifest özeti `6938239ec790e27f563414601f65ed7698de35c022b850ad9bfb481facc34604`.
  Güvenlik kapısı `--surum-adayi` ile geçti (1938 test geçti, 38 atlandı).
  Atlanan testlerden üç PostgreSQL 16.15 testi ayrıca koşuldu ve geçti.
- **Prova ve kabul:** prova çalışması `51899840269`; master kabulü ilk
  denemede geçti.
- **Üretim:** çalışma `51903163888`, bütün işler ilk denemede geçti. Kabul
  artefaktı `17896380213`, küme özeti
  `d4bcbee9d3dd48af291a0d982d1543fc98746a21d9d370cd13b789a41fe50875`.
- **P29:** Ubuntu 24.04.5 x86_64, Windows 10 22H2 (19045.2006) ve macOS 15.6.1
  arm64 sanal makinelerinde imza, kurulum, sürüm, program, dil sunucusu ve
  kaldırma adımları geçti. Ubuntu ve Windows makinelerinde ağ bağdaştırıcısı
  yoktu. Windows'ta betikler yine yalnız `CurrentUser` kapsamında geçici
  `RemoteSigned` ilkesiyle çalıştı; ilke deneme sonunda geri alındı. Teslim
  çalışması `51908719487`, rapor özeti
  `8ce5917a7f877ee149ad5e13ddabc4025625e2a4197605296fd19cfb97c37d29`.
  Fiziksel cihaz kanıtı değildir.
- **Yayın:** sahip `YAYIN 1` kararını verdi; yayın işi ilk denemede geçti.
  Yayın kimliği `498121484`, `2026-12-26T06:38:12Z`, değişmez. Makbuz
  `ZEE-MAKBUZ-1.json`, özeti
  `e9aa2d33b3905622527f08adbbe0d8f0b7a26ca4a6d0a1603391ef0a8577985e`.
- **Yayın sonrası:** yayından indirilen üç arşiv küme özetleriyle eşleşti;
  `yayin-islemi.py --yayin-id` doğrulaması çıkış 0 verdi.

**Açık kalanlar:** K-576'dakilerle aynıdır: katılımcı oturumları, fiziksel
Windows denemesi, bağımsız güvenlik ve kriptografi incelemeleri, GB-109 ve
GB-131, ürün ve sağlayıcı kabulleri. Yayın işi hâlâ yinelenemez.

## K-580 · v1.2.1 hazırlığı

**25 Aralık 2026.** Proje sahibi sıradaki kararlı sürümün `v1.2.1` olmasına
karar verdi ve K-502, K-494, K-499, K-503 kapsamını bu sürüm için aynen
onayladı. Aşağıda önceki sürümler için yazılan kapsam `v1.2.1` için de okunur.
Muafiyetler başarılı test sayılmaz; riskler açık kalır. Bütün kabuller yeni
kaynakta baştan alındı ve sürüm 26 Aralık'ta yayımlandı (K-585).

## K-576 · v1.2.0 yayımlandı

**25 Aralık 2026.** Kaynak `bda81a3423d346e8cf93adaf065d90dfec5c0a73`.
[v1.2.0](https://github.com/merbay-erp/zee/releases/tag/v1.2.0) üçüncü kararlı sürümdür ve GB-241 düzeltmesini taşır.

- **RC kanıtı:** 13 ASan hedefi ve iki Miri grubu aynı kaynakta geçti; kanıt
  paketi manifest özeti `61da3cbd8e1e65ebc9808fbf86ce4ce9c7599910d6e76fe0cdc51885d311c309`.
  Güvenlik kapısı `--surum-adayi` ile geçti (1934 test geçti, 37 atlandı).
- **Prova ve kabul:** prova çalışması `51772175398`. Master kabulü önce durdu:
  CI'nın kısmi yinelemesi ölçüm raporunu eski denemede bırakmıştı. İlgili iş
  yinelendi, iki eski rapor yedeklenip silindi; kabul ardından geçti.
- **Üretim:** çalışma `51781505386`. GitHub iki denemede macOS makinesi
  vermedi; başarısız iş yoktu. Yalnız iptal edilen işler yinelendi (K-519) ve
  küme üçüncü denemede mühürlendi. Kabul artefaktı `17850475849`, küme özeti
  `ef7124903c762a13d55e19d9897f007a57ab73d7160b225e8bd663423d80b5cb`.
- **P29:** Ubuntu 24.04.5 x86_64, Windows 10 22H2 (19045.2006) ve macOS 15.6.1
  arm64 sanal makinelerinde imza, kurulum, sürüm, program, dil sunucusu ve
  kaldırma adımları geçti. Ubuntu ve Windows makinelerinde ağ bağdaştırıcısı
  yoktu. Windows'ta betikler yine yalnız `CurrentUser` kapsamında geçici
  `RemoteSigned` ilkesiyle çalıştı; ilke deneme sonunda geri alındı. Teslim
  çalışması `51792410111`, rapor özeti
  `b281365a738716570f925fdeb6979cad749a2140f20e07558e5deac6e4ac7c48`.
  Fiziksel cihaz kanıtı değildir.
- **Yayın:** sahip `YAYIN 1` kararını verdi; yayın işi ilk denemede geçti.
  Yayın kimliği `497355942`, `2026-12-25T13:34:03Z`, değişmez. Makbuz
  `ZEE-MAKBUZ-1.json`, özeti
  `74b032f64505f50ff8af66138f0599f24f839c583fbfb3044b6d651630afdeba`.
- **Yayın sonrası:** yayından indirilen üç arşiv küme özetleriyle eşleşti;
  `yayin-islemi.py --yayin-id` doğrulaması çıkış 0 verdi.

**Açık kalanlar:** K-555'tekilerle aynıdır: katılımcı oturumları, fiziksel
Windows denemesi, bağımsız güvenlik ve kriptografi incelemeleri, GB-109 ve
GB-131, ürün ve sağlayıcı kabulleri. Yayın işi hâlâ yinelenemez.

## K-562 · v1.2.0 hazırlığı

**25 Aralık 2026.** Proje sahibi sıradaki kararlı sürümün `v1.2.0` olmasına
karar verdi ve K-502, K-494, K-499, K-503 kapsamını bu sürüm için aynen
onayladı. Aşağıda önceki sürümler için yazılan kapsam `v1.2.0` için de okunur.
Muafiyetler başarılı test sayılmaz; riskler açık kalır. Bütün kabuller yeni
kaynakta baştan alındı ve sürüm aynı gün yayımlandı (K-576).

## K-555 · v1.1.0 yayımlandı

**24 Aralık 2026.** Kaynak `f90941df0e15465001902a7849d4232700639b9b`.
[v1.1.0](https://github.com/merbay-erp/zee/releases/tag/v1.1.0) ikinci kararlı sürümdür.

- **RC kanıtı:** ASan hedefleri ve iki Miri grubu aynı kaynakta geçti; kanıt
  paketi manifest özeti `4661ead1a1c6912d489c4717a126912499d3d9aca2ddede85bbe3e85b39f19fb`.
  Güvenlik kapısı `--surum-adayi` ile geçti.
- **Prova ve kabul:** prova çalışması `51562335287`; master kabulü ve salt
  okunur koruma denetimi geçti.
- **Üretim:** çalışma `51565475178`. GitHub üç denemede macOS makinesi
  vermediği için işler iptal edildi; başarısız iş yoktu. Her seferinde yalnız
  iptal edilen işler yinelendi (K-519) ve küme dördüncü denemede mühürlendi.
  Kabul artefaktı `17765783604`, küme özeti
  `5933dfde4efc8e4a2888f4ef88d2bfbfeb3df0d82cf8ae744dc3aece81e7b76d`.
- **P29:** Ubuntu 24.04.5 x86_64, Windows 10 22H2 (19045.2006) ve macOS 15.6.1
  arm64 sanal makinelerinde imza, kurulum, sürüm, program, dil sunucusu ve
  kaldırma adımları geçti. Ubuntu ve Windows makinelerinde ağ bağdaştırıcısı
  yoktu. Windows'ta betikler yine yalnız `CurrentUser` kapsamında geçici
  `RemoteSigned` ilkesiyle çalıştı; ilke deneme sonunda geri alındı. Teslim
  çalışması `51589146053`, rapor özeti
  `f129a3693ede09048dabdad812cc170ab5f6aff771391b1ce3cbfa6e354ce9be`.
  Fiziksel cihaz kanıtı değildir.
- **Yayın:** sahip `YAYIN 1` kararını verdi; yayın işi ilk denemede geçti.
  Yayın kimliği `496116764`, `2026-12-24T12:58:57Z`, değişmez. Makbuz
  `ZEE-MAKBUZ-1.json`, özeti
  `8553b0f8ffa94b0c3a4b1bc8b3fc1c604c89534d69a8419de6d6b536b9a915c2`.
- **Yayın sonrası:** yayındaki özet listesi kabul paketindekiyle bayt bayt
  aynıdır; `yayin-islemi.py --yayin-id` doğrulaması çıkış 0 verdi.

**Açık kalanlar:** katılımcı oturumları, fiziksel Windows denemesi, bağımsız
güvenlik ve kriptografi incelemeleri, GB-109 ve GB-131, ürün ve sağlayıcı
kabulleri (K-494, K-499, K-503 kapsamı). Yayın işi hâlâ yinelenemez. Windows
varsayılan yürütme ilkesiyle kurulum kabul kapsamında değildir.

## K-543 · v1.1.0 hazırlığı

**24 Aralık 2026.** Proje sahibi sıradaki kararlı sürümün `v1.1.0` olmasına
karar verdi ve K-494, K-499, K-503 kapsamını bu sürüm için aynen onayladı.
Aşağıda önceki sürümler için yazılan kapsam `v1.1.0` için de okunur. Riskler
açık kalır. Bütün kabuller yeni kaynakta baştan alındı ve sürüm aynı gün yayımlandı (K-555).

## K-525 · v1.0.5 yayımlandı

**22 Aralık 2026.** Kaynak `3972f2bfbc5d9e5376b29ad6d1bdd41c94ec6f00`.

- **RC kanıtı:** 13 ASan hedefi ve iki Miri grubu aynı kaynakta geçti; kanıt
  paketi manifest özeti `524c102584e070f1219ae57082a4b9203ebea92135799aa184782d4982eae4da`.
  Güvenlik kapısı `--surum-adayi` ile geçti. İlk kampanya denemesi, makinenin
  uykuya geçmesi üç hedefte yavaş birim kaydı ürettiği için geçersiz sayıldı ve
  baştan koşuldu.
- **Prova ve kabul:** prova çalışması `51115501023`; master kabulü ve salt
  okunur koruma denetimi geçti.
- **Üretim:** çalışma `51118831285`. İlk denemede macOS tatbikat işi GitHub
  makine vermediği için iptal edildi; başarısız iş yoktu. Yalnız iptal edilen iş
  yinelendi (K-519) ve küme ikinci denemede mühürlendi (K-521 kaydı canlıda ilk
  kez kullanıldı). Kabul artefaktı `17577055859`, küme özeti
  `7265542ff8281e13a2342f8d00d261a69955f2a72f174a2298b5c6b8d9115600`.
- **P29:** Ubuntu 24.04.5 x86_64, Windows 10 22H2 (19045.2006) ve macOS 15.6.1
  arm64 sanal makinelerinde imza, kurulum, sürüm, program, dil sunucusu ve
  kaldırma adımları geçti. Ubuntu ve Windows makinelerinde ağ bağdaştırıcısı
  yoktu. Teslim çalışması `51135311949`, rapor özeti
  `d1e4e16f0ca49c109c99fecb93ff104e072ea4504751e6dc1b72e7dc6a1f7045`.
  Fiziksel cihaz kanıtı değildir.
- **Yayın:** sahip `YAYIN 1` kararını verdi; yayın işi ilk denemede geçti
  (K-523 beklemeleri canlıda ilk kez çalıştı). Yayın kimliği `493327704`,
  `2026-12-22T18:28:03Z`, değişmez. Makbuz `ZEE-MAKBUZ-1.json`, özeti
  `71d81cae0c9038a4d63c30f4fe164a0eacb8f6e6d3fc18379a1cfe98e4bd84b1`.
- **Yayın sonrası:** üç arşiv oturum açmadan indirildi ve
  `ZEE-PAKETLERI.sha256` ile eşleşti; `yayin-islemi.py --yayin-id` doğrulaması
  çıkış 0 verdi.

**Açık kalanlar:** katılımcı oturumları, fiziksel Windows denemesi, bağımsız
güvenlik ve kriptografi incelemeleri, GB-109 ve GB-131, ürün ve sağlayıcı
kabulleri (K-494, K-499, K-503 kapsamı). Yayın işi hâlâ yinelenemez.

## K-524 · İlk kararlı sürüm v1.0.5

**22 Aralık 2026.** `v1.0.4` etiketi `258b3012` kaynağına gönderildi. Kampanya,
kapı, prova, etiket yetkisi ve üretim ilk denemede geçti; küme mühürlendi.
Ubuntu 24.04, Windows 10 22H2 ve macOS 15 raporları teslim edildi ve sahip
yayın kararını verdi. Yayın işi taslağı oluşturduktan sonra listede bulamadı
ve durdu; paket yüklenmedi ([K-523](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Boş taslak GitHub'da gizli durur. Proje sahibi ilk kararlı sürümün `v1.0.5`
olmasına karar verdi; K-494, K-499 ve K-503 aynı kapsamla geçerlidir. Aşağıda
önceki etiketler için yazılan kapsam `v1.0.5` olarak okunur. Bütün kabuller
yeni kaynakta baştan alınır. O gün kararlı yayın için **NO-GO** sürüyordu.

## K-522 · İlk kararlı sürüm v1.0.4

**21 Aralık 2026.** `v1.0.3` etiketi `f6bfdf23` kaynağına gönderildi. Fuzz
kampanyası, güvenlik kapısı ve etiket yetkisi geçti. GitHub macOS tatbikatına
makine vermeyince iş K-519 ile yinelendi ve üç platformun paketleri, imzaları
ve tatbikatları geçti. Mühürleme, GitHub'ın yinelenen denemede önceki onayı
göstermemesi yüzünden durdu ve küme oluşmadı ([K-521](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)).
Proje sahibi ilk kararlı sürümün `v1.0.4` olmasına karar verdi; K-494, K-499
ve K-503 aynı kapsamla `v1.0.4` için geçerlidir. Aşağıda daha önceki
etiketler için yazılan kapsam `v1.0.4` olarak okunur. Bütün kabuller yeni
kaynakta baştan alınır. Kararlı yayın için **NO-GO** sürüyor.

## K-518 · İlk kararlı sürüm v1.0.3

**21 Aralık 2026.** `v1.0.2` etiketi `13adb00e` kaynağına gönderildi. Kaynağın
fuzz kampanyası, güvenlik kapısı ve etiket yetkisi geçti; Linux ve Windows
paketleri üretildi. GitHub iki macOS işine makine vermediği için küme
oluşmadı ve etiket yayınsız kaldı. Üretim yolu
[K-519](../adr/156-yayin-kanali-ve-yayinci-anahtari.md) ile düzeltildi.
Proje sahibi ilk kararlı sürümün `v1.0.3` olmasına karar verdi; K-494,
K-499 ve K-503 kararlarını aynı kapsamla `v1.0.3` için onayladı. Aşağıda
`v1.0.2`, `v1.0.1` ya da `v1.0.0` için yazılan kapsam artık `v1.0.3` olarak
okunur. Bütün kabuller yeni kaynakta baştan alınır.
Kararlı yayın için **NO-GO** sürüyor.

## K-517 · İlk kararlı sürüm v1.0.2

**21 Aralık 2026.** `v1.0.1` etiketi `5271d391` kaynağına gönderildi,
paketleri üretildi ve üç sistemdeki kurulum denemesi geçti. Yayın işi
master'ın etiket kaynağında kalmasını ister; etiketten sonra master'a
birleştirme yapıldığı için bu koşul sağlanamaz ve etiket yayınsız kaldı.
Proje sahibi ilk kararlı sürümün `v1.0.2` olmasına karar verdi; K-494,
K-499 ve K-503 kararlarını aynı kapsamla `v1.0.2` için onayladı.
K-515'te ve aşağıda `v1.0.1` ya da `v1.0.0` için yazılan kapsam artık
`v1.0.2` olarak okunur. Bütün kabuller yeni kaynakta baştan alınır.
Kararlı yayın için **NO-GO** sürüyor.

## K-515 · İlk kararlı sürüm v1.0.1

**20 Aralık 2026.** `v1.0.0` etiketi `f56784c6` kaynağına gönderildi ve
paketleri üretildi. Aynı gün iç inceleme iki yüksek bulgu gösterdi
([GB-233 ve GB-234](guvenlik-bulgulari-v1.tsv)); yayın onayı verilmedi
ve etiket yayınsız kaldı. Kaynak ağacı 1.0.1'e geçti. Proje sahibi
K-494, K-499 ve K-503 kararlarını aynı kapsamla `v1.0.1` için onayladı.
Aşağıda "yalnız v1.0.0" diye geçen kapsam bu tarihten sonra `v1.0.1`
olarak okunur. `v1.0.1` için bütün kabuller yeni kaynakta baştan alınır.
Kararlı etiket ve yayın için **NO-GO** sürüyor.

## K-509 · Bash 3.2 regresyonu

Bash 3.2.57'de [15 koşulun](yayin-kabulu.md) her birinde geçersiz
girdi düzeltmeden önce sonraki komuta ulaştı. Düzeltmeden sonra aynı
girdiler 1 ile durdu, geçerli girdiler 0 ile tamamlandı. Yerel sınama
P30'u kapatmaz. Kararlı etiket ve yayın için **NO-GO** sürüyor.

18 Aralık'ta aynı 15 koşula ait 60 sınamanın yanında, iki Bash kipinde
20 kurulum senaryosu da geçti. Toplam 100 sınamada geçersiz etiket,
SHA veya ortam için beklenen mesaj ve erken çıkış doğrulandı.
Bu sonuçlar yerel regresyon kapsamındadır.

## K-508 · Zorunlu yaşam döngüsü

**NO-GO.** [Bağımsız inceleme](k508-master.md) ve
[dokuz koşullu matris](yayin-kabulu.md) P30'un parçasıdır.
GitHub'da değişmez yayınlar açıldı. İlk [imzacı kaydı](rc-imzacilari-v1.json) eklendi. Yeni RC,
kararlı etiket, nihai paketler, üç P29 kabulü, yayın için sahip
kararı ve kalıcı makbuz bekleniyor. Deneme verileri bu satırları kapatmaz.

## K-507 · Yayın kabulü

**BLOCKED.** [Yayın kabulü](yayin-kabulu.md) kaynak ve paket kararlarını
ayırır. Yalnızca yeni etiketin gönderildiği çalışmanın son işi yayın
yapabilir. Elle tetiklenen derleme yayın yetkisi vermez.

| Aşama | Kabul koşulu | Durum |
|---|---|---|
| Kaynak | Aynı temiz commit ve Git ağacı için geçerli [RC kanıtı](rc-kaniti.md), başarılı sürüm adayı kapısı ve CI | Nihai kaynakta doğrulama bekleniyor |
| Etiket | GitHub korumaları ve proje sahibinin kaynak onayı | Yönetici denetimi geçti, kaynak onayı bekleniyor |
| Paketler | Yeni etiket olayında üç platformda imzalı üretim, beş kurulum raporu ve bellek sınaması | Etiket sonrası |
| P29 | Her nihai arşivin kendi SHA-256 değeri, kaynak, etiket, çalışma ve deneme kimliğiyle eşleşen üç sistem raporu | Üç kabul de bekleniyor |
| Yayın | Korumalı ortamda proje sahibinin bu paket kümesine onayı ve son bütünlük denetimi | Bekliyor |

16 Aralık'ta yönetici sorgusuyla `zee-kararli` ortamının yalnız
`v*` etiketlerine açık olduğu, tek onaylayıcının `merbay-erp`
olduğu ve yönetici atlamasının kapatıldığı doğrulandı.
[29669788](https://api.github.com/repos/merbay-erp/zee/rulesets/29669788)
etiket güncellemeyi ve silmeyi istisnasız engeller.
[29669789](https://api.github.com/repos/merbay-erp/zee/rulesets/29669789)
etiket oluşturmayı depo yöneticisiyle sınırlar.
[İlk canlı prova](https://github.com/merbay-erp/zee/actions/runs/49739978025)
iki kuralın istisnalarını okuyamadığı için durdu. Yalnız Zee'ye kurulan
[koruma uygulaması](yayin-kabulu.md) ile [gerçek Actions provası](https://github.com/merbay-erp/zee/actions/runs/49747716193)
iki kuralı eksiksiz doğruladı. [GB-230](guvenlik-bulgulari-v1.tsv)
kapandı. Bu çalışma hiçbir paketi sınamadı veya yayımlamadı.

[PR #223 ve #224 kayıtları](k508-master.md) kendi birleşmelerini kapsar.
İmzacı kaydını taşıyan master için altı iş, dört CI arşivi, koruma
provası, canlı anahtar eşleşmesi ve dış RC kapısı ayrıca doğrulanır.
Etiket yetkisi verilmedi.

P29 için Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10 22H2 x64
masaüstünde imzalı arşivler sınanır. [CI provaları](derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
ve aşağıdaki rc.5 sonuçları kendi kapsamlarında kalır. Günlük denetim
sonucu RC kabulüne dönüştürülmez. K-494, K-499 ve K-503 değişmedi.

## K-506 · Windows 10 istemcisinde kurulum ve kaldırma

15 Aralık 2026'da lisanslı Windows 10 22H2 x64 sanal makinesinde
(`19045.2006`) imzalı rc.5 paketi (`3fe51d56`) ve düzeltilmiş
[`kur.ps1`](../scripts/kur.ps1) ile [teknik deneme](urunlesme-p29-windows-10-20261215.json)
geçti. ISO'dan kopyalanan dosyalardaki `ReadOnly` özelliği kaldırmayı
engellemişti. Kurucu bu özelliği yalnız SHA-256 değerini doğruladığı
hazırlık kopyasından kaldırıyor. Kaynak paket değişmedi.

Kullanıcının onayıyla `CurrentUser` kapsamında geçici olarak
`RemoteSigned` uygulandı. Denemeden sonra önceki `Restricted` ilkesi
geri yüklendi. İmza, kurulum ve manifest doğrulandı. Program
“Dünyaya merhaba” yazdı. CLI ile LSP aynı derlemeyi bildirdi,
`didOpen` sonrasında `A001` alındı. Kaldırma sonrasında iki ikili
ve manifest kalmadı.

Bu sonuç varsayılan ilkeyle kurulum başarısı göstermiyor. Kurucu
düzeltmesi henüz yayımlanmadı.

**15 Aralık 2026 · Proje sahibi kabulü.** [P29](urunlesme-p29-cihaz-kabul.md)
kapsamındaki onay yalnız ağa bağlı bu sanal makinede, boş geçici dizinde,
geçici `RemoteSigned` ilkesiyle sınanan imzalı rc.5 ikililerini ve
düzeltilmiş kurucuyu kapsar. Ham JSON, onaydan önceki
`sahip-incelemesi-gerekli` durumunu korur. Nihai paketler kendi
kaynaklarıyla ayrıca sınanacak ve onaylanacak.

## K-502 · Asgari sistemler

Proje sahibi 15 Aralık 2026'da v1.0.0 için Ubuntu 24.04 x86_64 ve
macOS 15 arm64 hedeflerini onayladı. K-496'daki Windows 10 22H2 x64
masaüstü hedefi korunur. [P29 ölçümleri](urunlesme-p29-cihaz-kabul.md)
yalnız sınanan derlemeleri kapsar. Windows 10 değerlendirme ortamında
lisans süresi uyarısı ve etkin `Restricted` ilkesi yeniden görüldü.
[K-505](urunlesme-p29-cihaz-kabul.md) incelemesinde ilk kurulumun
betik ilkesi nedeniyle durduğu 4100 numaralı olaydan doğrulandı.
K-505 oturumunda aynı ilke geçerliydi. O aşamada kurulum tekrarlanmadı.
Windows Server ve kapsayıcı sonuçları istemci kabulü sağlamaz.

## K-503 · Yalnız v1.0.0 için kabul kararı

15 Aralık 2026'da proje sahibi aşağıdaki koşulları yalnız **kararlı
v1.0.0** yayını için kaldırdı. Hiçbiri başarılı bir inceleme veya test
olarak sayılmaz. Daha sonraki sürümlerde bu muafiyet uygulanmaz.

| Yayını bekletmeyen koşul | Kalan risk ve takip |
|---|---|
| Bağımsız güvenlik ve kriptografi incelemeleri | Bağımsız değerlendirme raporu yok. Uygulama ve bütünleştirme kusurları gözden kaçmış olabilir. |
| [GB-109](urunlesme-acik-incelemeler.md) kapanışı | K-293 kapsamındaki dosya yetkinliği incelemesinin bir bölümü eksik. P33 açık kalır. |
| [GB-131](../adr/087-acik-depo-urun-gizliligi.md) kapanışı | K-334 kapsamındaki eski uzak referansların ve önbelleklerin temizlendiği doğrulanmadı. Geçmiş kimlik izleri erişilebilir kalabilir. |
| Ürün ve sağlayıcı kabulleri | Gerçek geçiş, geri dönüş ve teslim sonuçları eksik. K-497'deki aralıklı bekleme ve bağlantı kopmasının nedeni açık. K-498 talepleri ayrıca izleniyor. |

[GB-229](guvenlik-bulgulari-v1.tsv) bu kararı kaydeder. GB-109 ve
GB-131 açık kalır. Kritik ve yüksek bulgu yasağı, otomatik kontroller,
P29, nihai kaynak testi, imza, yayın onayı ve [sürüm sırası](surum-runbook.md)
korunur. K-494 ve K-499 kararları kendi kapsamlarında geçerlidir.
Bu karar etiket veya dağıtım izni vermez.

## K-504 · 1.0.0 beta hazırlık kanıtı

[PR #220](https://github.com/merbay-erp/zee/pull/220) ile birleşen
`3cc3a95cca83d502ed0dce2fac4ce43ebca1893f` için 15 Aralık'ta
aşağıdaki sonuçlar alındı. Kaynak değiştiğinde yeni SHA kendi
kanıtlarını üretir.

| Denetim | Sonuç |
|---|---|
| P01 kaynak ve geri yükleme | Git yedeğinden temiz klon açıldı. Git bütünlük denetimi geçti. 2.920 dosyanın içerikleri Git ve manifestle eşleşti. İki kaynak ZIP'inin SHA-256 değeri `686ff02cd8e68d29abc7b6e31bce4cef94a90be254e5291d5a3bbf3b1b20d0e8`. |
| P02 tekrarlanabilirlik | Fiziksel macOS 26.6.2 arm64'te iki temiz klon aynı CLI ve LSP özetlerini üretti. İki macOS CI ortamı da kendi arasında eşleşti. Yerel ve CI özetleri farklı. Rust 1.93.1 aynı, SDK sürümleri sırasıyla 27.2 ve 26.5. Farkın tek nedeni belirlenmedi. |
| P05 veri geçişi | İmzalı rc.5 ve CI beta ikilileriyle iki anonim proje iki geçici PostgreSQL 16.11 kümesinde ayrı ayrı sınandı. Her turda 12 başarılı çağrı, beklenen dört C026 reddi ve üç doğrulanmış yedekten geri yükleme var. İki tur eşleşti. |
| P06 kurulum ve geri dönüş | macOS 26.6.2 arm64'te aynı geçici dizinde rc.5 → beta → rc.5. Her turda üzerine yazma reddi, CLI, LSP, A001, yabancı dosyaların korunması ve kaldırma geçti. İlk ve son rc.5 ikilileri ve manifestleri eşleşti. Beta imzasızdı. |
| [Üç platform](https://github.com/merbay-erp/zee/actions/runs/49498905026) | Her platformda 22 faz geçti. Yerel macOS'ta 1.871 başarılı, 0 hata, 37 atlanan test. Aynı kaynağın 37 ortam testi ayrıca macOS 27, Linux 4 ve Windows 6 olarak geçti. |
| [Kurulum](https://github.com/merbay-erp/zee/actions/runs/49498958114) | Üç ana platformda ikişer temiz derleme eşleşti. Ubuntu 24.04 ve macOS 15 de aynı ikilileri kullandı. Beş ortamda kurulum, program, CLI ve LSP kimliği, editör tanısı ve kaldırma geçti. Windows ortamı Server 2025 idi. |
| [Linux bellek deneyi](https://github.com/merbay-erp/zee/actions/runs/49498934380) | 1.800 saniyede 360 örnek, 10.550 derleme ve LSP döngüsü. Son pencerede tek örnek vardı. Resmî RSS farkı derleyicide +8 KiB, dil sunucusunda −44 KiB. Isınmadan sonraki ilk tam pencere ile son tam pencere karşılaştırıldığında +136 ve −44 KiB. Her ikisi de sınır içinde. |
| Miri | `nightly-2026-08-31` ile ondalık grubunda iki, zaman grubunda bir test geçti. Tek başına RC kampanyası kanıtı sağlamaz. |

## K-501 · İmzalı adayın ek CI kanıtı

[Ubuntu 24.04 ve macOS 15.8.3](urunlesme-p29-cihaz-kabul.md) üzerinde
rc.5 paketleri yeniden kuruldu, program ve LSP sınandı, kaldırma geçti.
Bu sonuçlar asgari sistem kararı veya kararlı yayın kabulü sağlamaz.

## K-497 · Ürün aktarımı

[İki ayrı gözlem](oncelikli-backlog.md) kararlı sürüm kararında
değerlendirilecek. Dört ilgili test geçti. IMAP APPEND beklemesinin ve
SMTP DATA son yanıtındaki kopmanın kök nedeni açık. Alınan örnekte
TLS tamponu ölçülmedi. Ürün ekibinin bildirdiği sonuçlar tekrar
doğrulamasından ayrı tutulur.

## K-496 · Platform ve paket denetimleri

Windows alt hedefi [Windows 10 22H2 x64](urunlesme-p29-cihaz-kabul.md).
Sanal makine kabul edilir. Sunucu ve kapsayıcı sonuçları ayrı tutulur.
İmzalı rc.5 paketi için ağsız Ubuntu 24.04.5 denemesi ve macOS 26.6.2
tekrarı geçti. Windows 10 `19045.2006` üzerinde imza, doğrudan CLI ve
LSP denemesi geçti. İlk PowerShell kurulum çağrısı 1 ile sonlandı. O turda
kaldırma sınanmadı. Bu ölçümler yalnız rc.5 ikililerini kapsar.

14 Aralık rc.5 Linux ve macOS arşivlerindeki dört ikilinin dosya kipi
`0644` idi. [Kurucu](../scripts/kur.sh) bu dosyaları `0755` ile kurar.
Yeni [arşiv denetimi](../scripts/yayin-arsivleri.py) özgün arşivleri izin
nedeniyle reddetti. Aynı 21 dosya Unix ikililerine çalıştırma izni
verilerek yerelde yeniden paketlendiğinde denetim geçti. Yayımlanmış
dosyalar değiştirilmedi. Kararlı sürüm için yeni [tatbikat ve yayın
sırası](surum-runbook.md) kendi kaynağında uygulanacak.

## K-494 · v1.0.0 için kabul kapsamı

15 Aralık 2026'da proje sahibi iki koşulu **yalnız kararlı v1.0.0**
için kaldırdı. Bu karar hem etiket öncesi değerlendirmede hem yayın
aşamasında geçerlidir. Önceki tarihli kayıtlarda bu koşullar o günün
kapsamını gösterir.

- **P27.** 10 öğrenci ve 5 profesyonel ile oturum yapılması ve bu
  oturumlara bağlı dil kararları yayını bekletmez. V1-P0-07 ve V1-P1-05
  bu sürüm için muaftır. Çağrı yazımı ve gezme davranışı değişmez.
  RFC-0006 ve RFC-0019 için kullanıcı doğrulaması henüz yoktur.
- **P29.** Fiziksel Windows x86_64 denemesi aranmaz. Windows CI,
  desteklenen en düşük sistem sürümleri, üç platformun paketleri,
  imzaları ve kurulum tatbikatı kapsamda kalır. Konteyner denemeleri
  yalnız kendi ortamlarını kanıtlar.

Muafiyetler test başarısı olarak sayılmaz. [Karar günlüğü](../kararlar/gunluk.md)
ve [sürüm sırası](surum-runbook.md) aynı kapsamı izler. Dış inceleme ve ürün kabulü için K-503 geçerlidir.
Nihai kaynağın doğrulanması ve yayın kararı ayrıca gerekir.

Aşağıdaki tablo teknik ilerlemeyi izler. K-503 kapsamındaki açık işler
v1.0.0 yayınını bekletmez.

| Kapı | Doğrulanan kapsam | Kalan iş |
|---|---|---|
| P27, V1-P0-07 ve V1-P1-05 | [Onamlı oturum aracı](usability-kiti.md) ve [15 sentetik formun sayımı](usability-sonuclari/ozet-sablonu.md) | v1.0.0 için muaf. Gerçek katılım 0/10 öğrenci ve 0/5 profesyonel. Araştırma açık. |
| P28 | [14 Ekim–11 Kasım gözlemi](urunlesme-p28-k481.md) 135 commit üzerinde doğrulandı. | Sonraki ekler ayrı. K-499 uyarınca v1.0.0 için ek süre aranmaz. İnsan verisi sözdizimini değiştirirse K-174 yeniden başlar. |
| P29 | [Ubuntu, Mac ve iki Windows konteyneri](urunlesme-p29-cihaz-kabul.md), üç platformda CI tatbikatı ve [Windows 10 istemcisinde rc.5 ile kurulum ve kaldırma](urunlesme-p29-windows-10-20261215.json). Proje sahibi Windows 10 rc.5 ortam kaydını onayladı. | Son paketlerin asgari sistemlerde doğrulanması |
| P05, P31, P34 | [Geçişler, PostgreSQL ve hizmet kesintileri](urunlesme-k479-yerel-kabul-20261214.md). [Altı paketle rc.4 ve rc.5](urunlesme-p08-kabul-20261019.md) her turda 343/343 geçti. K-493 ile iki anonim örnekte üç PostgreSQL yedeği geri yüklendi. | Ürün ve kanal geçişi, geri dönüş, gerçek sağlayıcı, sistem çözümleyicisi ve P33 dahil kalan hata senaryoları |
| P33 ve güvenlik | K-362 ve K-363 ile beş alanın dördü. GB-217 için [iki Linux hizmeti](../adr/193-isletim-sistemi-izolasyonu.md) geçti. [Bulgu kaydı](guvenlik-bulgulari-v1.tsv) önem ve durum bilgisini taşır. | GB-109 dosya yetkinliği incelemesi, bağımsız güvenlik değerlendirmesi, GB-131 için yönetilen ref ve önbellek teyidi. Süreç içi yalıtım ve diğer sistemler bu ölçümün dışında. |
| P08, P24 ve P39 | [Beş anonim ürün](urunlesme-p08-kabul-20261019.md), [sınırlı pilot](urun-destek-politikasi.md), MIT, [sabit yayıncı ve imzalı kanal](../adr/156-yayin-kanali-ve-yayinci-anahtari.md) | Kararlı paketin kanıtı ve duyurusu sürüm gününe aittir. Pilotun kapsamı aynı kalır. |
| P01, P02, P06 ve P30 | Aşağıdaki rc.5 kaynak, imza ve dağıtım kayıtları | Kararlı kaynak için [sürüm sırası](surum-runbook.md) yeniden işletilir. |

P06 ile P30'un birbirine bağlı iki aşaması vardır. **Etiket öncesi** P06 için
dağıtım provası, K-494 sonrası P29 kapsamı, güvenilir anahtar ve geri
dönüş kanıtı incelenir. P30 için K-503 kapsamı dışındaki koşullar ve nihai
kaynak denetimleri sağlanmalı, proje sahibi etiketi onaylamalıdır.
**Etiket sonrasında** aynı SHA için iki temiz klon, kurulum, bellek
ve imza denetimleri geçince üç arşiv P29 kabulüne sunulur. Proje
sahibinin son onayından ve bütünlük kontrolünden sonra yayın işi
aynı arşivleri yeniden paketlemeden yükler.
P06'nın kararlı dağıtım kaydı ve P30'un yayın sonucu bunun ardından yazılır.
Ön sürüm yayını bu iki sonucu sağlamaz.

## 15 Aralık · Oturum ve yayın hazırlığı

K-490 ve K-492 ile [tarayıcı testi](../dogfood/zeedili-com/scripts/oturum-test.mjs)
15 indirmeyi bellekte [sayım testine](../scripts/tests/oturum-sayimi-test.mjs)
verir. UTC, İstanbul, Los Angeles ve Kiritimati saatlerinde yıl geçişi
ve kayıtlı tarihle devam sınandı. Örneklem eşiğinde alt gruplardan
birinin başarısız olması, eksik profesyonel G3 ve mükerrer kimlik de
sınandı. K-180'de aynı kişinin aynı yüzey için iki yanıtı tek kez
sayılır. K-386 kararı geriye dönük ölçümden ayrıdır.

K-491 ile [sürüm geçişinde](surum-runbook.md) iki kilitte de yalnız
`dil` sürümünün değiştiği yalıtılmış kopyada doğrulandı.
[Dış paket akışının](rc-kaniti.md) kısa denemesinde sentetik veri
kullanıldı. [İmza doğrulaması](tekrar-uretilebilir-surum.md) üç gerçek
rc.5 paketini kabul etti ve bozulmuş kopyayı reddetti. Yeni sürüm
numarası veya etiket oluşturulmadı.

GB-131 için 15 Aralık'ta uzak depodaki doğrudan uçlar
[K-334 eşlemesinin](incelemeler/k334/README.md) eski kimlikleriyle
karşılaştırıldı. 217 PR referansında dokuz eşleşme görüldü. 63 dal ve
16 etiket ucunda doğrudan eşleşme görülmedi. #220 sonrasındaki
tekrarda 220 PR ucunda yine dokuz eşleşme vardı. 67 dal ve 16 etikette
doğrudan eşleşme yoktu. Özel destek taslağı güncellendi ve gönderilmedi. Bu anlık sayım nesne
soyunu veya önbellekleri kapsamaz. GitHub teyidi alınmadı.

## K-480 · rc.5 kaynağı ve arşiv deneyi

Kaynak ve etiketin hedefi `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090`.
Temiz klonda iki kez [kaynak arşivi](../scripts/temiz-kaynak-arsivi.sh)
üretildi. Bayt karşılaştırması geçti. [Eşleme aracı](../scripts/kaynak-ci-esleme.py)
2.892 kaydın yol ve içeriklerini karşılaştırdı. Etiketin Git bundle dosyası
doğrulandı, ondan yeni bir klon açıldı. Tam SHA, temiz çalışma ağacı ve
`git fsck --full --strict` denetlendi. Geri yüklenen klon aynı eşleme
raporunu üretti.

| Ölçüm | SHA-256 |
|---|---|
| Her iki ZIP | `49c13faa9a0c177042ef4a7ca1e975157eac1021c067363c0d4124f5581dbff8` |
| Git ve ZIP içerik listesi | `5d70868b53639866e033a8184ab9b48c3e8564e38e1d9f689773dbdcd94ca3c3` |
| Git bundle | `6c1138f48de33d460ce76ba1fc887614e23eea13eff16b82b11d1cf66026cf9a` |
| Yedi koşunun durum kaydı | `f29e84869c5f2a7c2996f96dd359f0285656474d921c3f7370e87954b8d61107` |

GitHub'dan aynı SHA için tamamlanmış ve başarılı yedi koşu okundu.
[Derleyici](https://github.com/merbay-erp/zee/actions/runs/49276734272),
[açık depo](https://github.com/merbay-erp/zee/actions/runs/49276734379),
[tedarik](https://github.com/merbay-erp/zee/actions/runs/49276734307),
[ASan ve Miri](https://github.com/merbay-erp/zee/actions/runs/49276775541),
[bellek](https://github.com/merbay-erp/zee/actions/runs/49326618495),
[paketler](https://github.com/merbay-erp/zee/actions/runs/49326620061)
ve [kurulum tatbikatı](https://github.com/merbay-erp/zee/actions/runs/49336862696)
kimlikleri artan sırayla `zee-ci-kaydi-1` biçiminde kaydedildi. Eşleme
aracı verilen kayıtları denetler. İş günlüklerini okumaz. Yedi başarılı
koşu seçilmesi, diğer denemelerin de geçtiğini göstermez.

[K-475 kaydında](fuzz-rc.md) tam sürüm denetimi, ilk başarısız denemeler
ve macOS makineleri arasındaki fark açıklanır. Her platformda aynı koşucudaki
iki temiz klon eş ikili üretti. İki farklı Mac'in dosya özetleri farklıydı.
K-484 denetimi ayrıca üç yayımlanmış paketin altı ikilisini, SHA-256
kayıtlarını, yayıncı imzalarını, SBOM ve provenance eşliğini doğruladı.
Ed25519 imzasının doğrudan kapsamı `SHA256SUMS` dosyasıdır.

## K-482 · Ürün H teslim kararı

Birleştirilen ürün ağacı ile test kopyası arasında Git farkı yoktu. Ürünün
derleyici pini rc.5 kaynağıyla eşleşti. [Mac paketindeki](urunlesme-p29-macos-20261214.json)
imzalı `dil` kullanıldı. Geçici dizin, yerel DNS ve SMTP uçları, geçici
sertifikalar ve sentetik iletiyle, dış ağ erişimi kapalıyken 23/23 vaka
geçti. Bunların 14'ü teslim kararı, dokuzu IMAP ve bağlantı davranışıydı.

| Teslim vakaları | Sonuç |
|---|---|
| Örtük MX, CNAME sonrası örtük MX, DANE-EE ve açık MX ile SPKI | Dört durumda beklenen hedefe tek sentetik gövde teslim edildi. |
| Eksik özet, yanlış ad, eşleşmeyen çapa | Üç ret. SMTP zarfı ve gövdesi gönderilmedi. |
| Örtük ve açık MX'te AD yok, yalnız TLSA yanıtında AD yok | Üç durumda da MTA-STS uygulandı ve teslim ertelendi. MX doğrulanmamışsa TLSA sorgusu yapılmadı. |
| Geçici TLSA ve MX hatası, NXDOMAIN, Null MX | İki geçici hata ve iki kalıcı ret. Adres sorgusu ve teslim yok. |

[GB-219](../adr/169-dns-stub-cozucu-ve-tel-bicimi-siniri.md) ürün göçü
ve yerel teslim sınaması kapsamında kapandı. [RFC-0044 B4](../rfcs/0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md)
için internet üzerinden gerçek sağlayıcıya teslim, bağımsız DNSSEC zinciri
ve alıcı doğrulaması açıktır. Önceki 182 test takımı ayrı bir hazırlık
koşusuna aittir. Bu tekrara eklenmedi.

## K-489 · Windows ve üç platformlu tatbikat

[İki Windows denemesi](urunlesme-p29-cihaz-kabul.md) rc.5 tatbikatının
`3fe51d56` kaynaklı ikililerini kullandı. Nano Server program ve LSP'yi,
Server Core ayrıca kurulumu, manifesti ve kaldırmayı doğruladı. İlk
denemeler Docker hizmetine erişirken durdu. Başarı sonuçları ikinci
denemelerden gelir.

[Yayınsız geliştirme tatbikatı](https://github.com/merbay-erp/zee/actions/runs/49371423059)
`0102f0761118e25b9cc770623aa21d6301bc0343` üzerinde çalıştı. Windows ve Linux
ilk seferde tamamlandı. macOS için iki kez makine atanamadı, üçüncü deneme
geçti. Üç arşivin GitHub SHA-256 değerleri, içlerindeki kaynak kimliği ve
altı ikilinin `SHA256SUMS` kayıtları eşleşti. Üç çalışma ortamı raporu da
programı ve LSP oturumunu doğruladı. Bu işlem etiket ya da yayın üretmedi.

## Diğer plan maddeleri

- P03 davranışı ve P32'nin temiz depoya geçişi kayıtlı. P04, P07, P09–P16
  ve P18–P23 için ürün, sağlayıcı ve kullanıcı sınırları [planda](urunlesme-plan-v1.tsv)
  ayrı tutulur. P25'in hizmet kimliği ve sır yönetimi kanıtı üretimde
  bütün ürünlerin geçişini göstermez.
- P17, P26 ve P38 gerçek ihtiyaç kararını bekler. P35'te liste sıra
  erişimi [K-386 ile uygulandı](../rfcs/0029-liste-sira-erisimi.md).
  İnsan kartı geriye dönük anlaşılabilirlik ölçümüdür.
- P36'nın [37 ortam testi](p36-ignored-kampanyasi-20261214.md)
  `5f60c9b6` üzerinde geçti. K-487 ile `0102f076` üzerinde macOS 27/27,
  Linux ilk denemede 3/4, ikinci denemede 4/4 geçti. İlk HTTP hatasının
  nedeni açık. Windows'ta faz raporu geçti, altı testin tekil kaydı bu
  kaynakta yok. `51266b8a` üzerinde yeni Windows raporuyla birlikte
  macOS 27/27, Linux 4/4 ve Windows 6/6 tek tek doğrulandı.
- P37 her değişiklikte tekrar işletilir. `0102f076` üzerinde
  [Ubuntu işinde](https://github.com/merbay-erp/zee/actions/runs/49371233272/job/151944299136)
  1.872 test geçti, 35 test atlandı. PostgreSQL TLS, göç ve parola
  geçişi raporları aynı temiz kaynağa bağlıydı. [K-483 ölçümü](../adr/193-isletim-sistemi-izolasyonu.md)
  iki hizmette de proje köküne yazmanın reddedildiğini doğruladı.
  [K-488](../adr/087-acik-depo-urun-gizliligi.md) geçmişteki tekrarlı
  satırların HMAC eşleşmesini tek taramayla sınırlar. Süre aşımı
  hâlâ başarısız sonuçtur.
