# P29 işletim sistemi ve cihaz denemeleri

**15 Aralık 2026 · K-502.** Proje sahibi kararlı `v1.0.0` için
**Ubuntu 24.04 x86_64** ve **macOS 15 arm64** asgari hedeflerini onayladı.
K-496'da belirlenen **Windows 10 22H2 x64 masaüstü istemcisi** hedefi
korundu. Bu karar sürüm ailelerini belirler. Bütün yama sürümleri sınanmadı.

[K-494](kararli-v1-kanitlari.md)
yalnız kararlı `v1.0.0` için fiziksel Windows kabulünü yayın koşullarından
çıkardı. 22H2 denemesi sanal makinede yapılabilir. Windows Server,
kapsayıcı ve CI sonuçları istemci denemesi olarak sayılmaz.

[Microsoft sürüm bilgilerine](https://learn.microsoft.com/en-us/windows/release-health/release-information)
göre Windows 10 22H2'nin derleme numarası 19045'tir. Normal destek
14 Ekim 2025'te sona erdi. Zee'nin uyumluluk hedefi işletim sisteminin
destek süresini uzatmaz. Deneme, genişletilmiş güvenlik güncellemesi
(ESU) kapsamını doğrulamaz.

| Hedef | İmzalı rc.5 denemesi |
|---|---|
| Windows 10 22H2 x64 istemcisi | Düzeltilmiş kurucuyla imzalı rc.5 paketi kuruldu, çalıştırıldı ve kaldırıldı. Proje sahibi K-506 kapsamını kabul etti. |
| Ubuntu 24.04 x86_64 | 24.04.5 üzerinde ağsız sanal makinede ve 24.04'te CI'da geçti. |
| macOS 15 arm64 | İmzalı paket macOS 15.8.3'te CI'da geçti. Fiziksel Mac denemesi 26.6.2'de geçti. |

[v1.0.0-rc.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)
ikilileri `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` kaynağından gelir.
Windows denemesinde kullanılan kurucu aşağıda ayrıca tanımlanmıştır. Nihai paketlerin [sürüm sırasına](surum-runbook.md) göre yeniden
sınanması gerekir.

## K-508 · Süreli kayıt ve kalıcı makbuz

Kararlı kabulde üç ölçümü [özgün kümenin](yayin-kabulu.md) oluşumundan
sonra ve rapor tesliminden önce UTC saatle kaydet. Her rapor yayımlanacak
makbuzda kalır. Kullanıcı, makine adı veya serbest metin ekleme. Süresi
dolmuş ya da kaybolmuş kaydı önceki rc.5 kanıtıyla tamamlama.

## K-507 · Kararlı paket kabulü

Her asgari sistemde aynı üretim çalışmasının imzalı arşivini sına.
[Sistem denemesi](derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
için arşivi ve paket kümesinin kaydını koru. Kaynak SHA, Git ağacı,
etiket, çalışma, deneme veya arşiv özeti farklıysa rapor kabul edilmez.
Üç raporu ve paket kümesini proje sahibinin incelemesine sun.
Rapordaki `sahip-incelemesi-gerekli` durumunu koru. [Nihai onay](yayin-kabulu.md)
ayrı kaydedilir. Yayında yalnızca sınanan arşivler kullanılabilir.

## K-506 · Windows 10 kurulum ve kaldırma sonucu

**15 Aralık 2026.** Proje sahibi [Windows 10 raporunu](urunlesme-p29-windows-10-20261215.json)
bu denemenin kapsamıyla kabul etti. Raporun otomatik üretilen
`sahip-incelemesi-gerekli` alanı korunur. Bu kayıt ayrıca yapılan
incelemenin sonucudur. Kabul, imzalı rc.5 paketini ve bu çalışmadaki
düzeltilmiş [kurucuyu](../scripts/kur.ps1) kapsar. Kararlı paketin
ve varsayılan ilkeyle kurulumun kabulü kapsam dışındadır.

K-505 sonrasında aynı Windows 10 Enterprise Evaluation 22H2 x64
`10.0.19045.2006` sanal makinesinde lisans etkinleşti. Ağ bağdaştırıcısı
bağlıydı. İkililer yerel, salt okunur ISO'dan alındı. Yükseltilmemiş
oturumda boş geçici dizinler ve Rust araçları içermeyen PATH kullanıldı.
Proje sahibinin yalnız bu deneme için verdiği izinle açık kullanıcıya
geçici `RemoteSigned` ilkesi uygulandı. Her çalıştırmanın sonunda
`CurrentUser` değeri `Undefined` olarak geri yüklendi. Ayrı PowerShell
sürecinde etkin ilke yeniden `Restricted` olarak doğrulandı. Makine ve
grup ilkeleri değişmedi. Bu istisna genel kurulum talimatlarını değiştirmez.

1. İlk lisanslı çalıştırmada kurulum ve manifest denetimi geçti. Kaynağın
   `ReadOnly` özelliği hedefe de taşındığı için `kaldir.ps1` sırasında
   `dil.exe` silinemedi. PowerShell 4100 olayı `RemoveFileSystemItemUnAuthorizedAccess`
   hatasını kaydetti. Bu hata, önceki betik yükleme reddinden ayrıdır.
2. [K-506 düzeltmesi](../adr/071-kurulum-kaldirma-sozlesmesi.md) yalnız
   SHA-256 doğrulamasını geçen hazırlık kopyasındaki salt okunur işaretini
   temizler. İki kaynak dosyanın salt okunur kaldığı doğrulandı.
   Kaldırma betiği ve manifestin değişmiş dosyaları koruma kuralı aynıdır.
3. Aynı medyayla tekrarlandığında imza, kurulum, sürüm, örnek program,
   dil sunucusu ve kaldırma 0 ile çıktı. CLI `Dünyaya merhaba` yazdı.
   LSP aynı derleme kimliğini ve `didOpen` için tek `A001` tanısını
   bildirdi. Manifest ve iki ikilinin kaldırıldığı doğrulandı.

| Deneme dosyası | SHA-256 |
|---|---|
| VM'de üretilen anonim JSON ve depodaki kopyası | `1c764a3cad20b3ac87cbba37cc93a5f3f8a5c5c8cf326a9bd411216009fb0123` |
| Düzeltilmiş `kur.ps1` | `3a956beb551001950515aa73a280e51fe80351d1986e573b16a918a456812330` |
| Değişmeyen `kaldir.ps1` | `e733822766ff14b78784bd33841d6fd20be539206528622fbaa667bceedde0c4` |
| Medyadaki P29 denetleyicisi | `793e6dc9d3ef4e7af6a2f2ca451b38a471b9cad0bf5cb9d9f4d62fcac0f475e4` |

## K-502 · 1.0.0 beta kurulum tatbikatı

15 Aralık 2026'da [beş ortamda kurulum ve kaldırma](https://github.com/merbay-erp/zee/actions/runs/49498958114)
geçti. Denenen kaynak `3cc3a95cca83d502ed0dce2fac4ce43ebca1893f`.
CLI ve dil sunucusu aynı derleme kimliğini bildirdi. Sürüm `1.0.0`,
kanal `beta`, çalışma ağacı `dirty=false` idi.

| Ortam | Koşu artefaktı | `calisma-ortami.json` SHA-256 |
|---|---|---|
| Linux x86_64, glibc 2.43 | 16859608067 | `bda4f111962ff7845211adc209354af6679774aafe2d667c44f98dd9ac628aab` |
| Ubuntu 24.04 x86_64, glibc 2.39 | 16858668508 | `02bf8a1655afc4b8fa0700b1f33537f9547ace017061f502fa316c2553bdabf2` |
| macOS 26.7.3 arm64 | 16858744419 | `1a8faf94171b86ead55133e2ed1ec34e515a602326c9e58a675f5c9940f47dd5` |
| macOS 15.8.3 arm64 | 16860016731 | `5b935675880095d9517b69a098e9afd14bb1ea91a620ce2571187a02d9b54854` |
| Windows Server 2025 x64 | 16860240101 | `d940ba35a5352149e01e016ee73f47d8cb49cc56ff79947ae232aa36ee9d66f7` |

Ubuntu 24.04 ve macOS 15.8.3 koşuları, ilgili platformun ana işinde üretilen
iki ikiliyi yeniden derlemeden sınadı. Dosya özetleri ana işle eşleşti.
Windows Server sonucu yalnız sunucu ortamını kapsar. [K-503 kapsamındaki
muafiyetler](kararli-v1-kanitlari.md) Windows istemcisinde kurulum ve
kaldırma koşulunu veya otomatik yayın denetimlerini kaldırmaz.

## K-501 · İmzalı rc.5 için iki ek kurulum denemesi

15 Aralık 2026'da [GitHub Actions koşusu](https://github.com/merbay-erp/zee/actions/runs/49494296184)
Ubuntu 24.04 x86_64 ve macOS 15.8.3 arm64 üzerinde geçti.
Denetleyici `7cc40b8898fb9840655cecf2421b520b74a02c8b` kaynağından
çalıştı. Denenen ikililer ise yayımlanmış `v1.0.0-rc.5` arşivlerindeki
`3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` derlemesine ait.

İki ortamda da yayıncı imzası ve dosya özetleri doğrulandı. Kurulu CLI
`1.0.0-dev`, `development` ve `dirty=false` bildirdi. Örnek program
`Dünyaya merhaba` yazdı. Dil sunucusu aynı derleme kimliğini ve
`didOpen` için tek `A001` tanısını verdi. Kaldırma sonunda manifest ve
iki ikili kalmadı. Raporlardaki ikili özetleri imzalı paketlerle eşleşti.

| Ortam | Koşu artefaktı | `calisma-ortami.json` SHA-256 |
|---|---|---|
| Ubuntu 24.04 | 16856063903 | `7081e3e3499355e7125a486bec9a3fed83b2af15d3b515686c5af5552a2358ed` |
| macOS 15.8.3 | 16856128834 | `dba2304d8c4691c3b24c5e7784eb7841014a484c2feda232e9a0f4c2e88c8f22` |

Bu CI sonuçları imzalı adayın çalıştığı iki ortamı gösterir. Asgari
hedefleri proje sahibi K-502 ile belirledi. Kararlı paketlerin kabulü
kendi kaynaklarında ayrıca yapılır.

## Yayımlanmış Unix paketlerini CI'da tekrar sınama

[Kurulum tatbikatında](../.github/workflows/kurulum-tatbikati.yml)
`signed-unix` seçeneği, yeni derleme yapmadan Ubuntu 24.04 ve macOS 15
üzerinde yayımlanmış paketi sınar. `--ref` denetim aracının sürümünü,
`source_tag` ve `source_sha` sınanan paketi seçer. GitHub CLI ile
depo kökünden rc.5 tekrarı için şu komutu çalıştırabilirsiniz.

```bash
gh workflow run kurulum-tatbikati.yml --ref master -f mode=signed-unix \
  -f source_tag=v1.0.0-rc.5 -f source_sha=3fe51d56b6f2f1deda571fe2d45a457c6a1ca090
```

Etiketin hedefi, [arşiv listesi ve dosyaları](../scripts/p29-arsiv.py),
yayıncı imzası ve ikili özetleri kurulumdan önce denetlenir. Koşu
kimliğinde aracın commit'i, rapordaki `git_sha` alanında sınanan kaynak
vardır. Bu kip yayın veya fiziksel cihaz kabulü yapmaz.

## K-496 · Windows 10 22H2 x64

15 Aralık 2026'da ağ bağlantısı olmayan bir sanal makinede Windows 10
Enterprise Evaluation `10.0.19045.2006` kullanıldı. Sorgu, x64 masaüstü
istemcisini ve `22H2` sürümünü doğruladı. Masaüstünde değerlendirme
lisansının süresinin dolduğu uyarısı görüldü. Bu ortamda deneme durduruldu.

**İlk deneme.** P29 bu çalıştırmada PowerShell çıkış kodu 1 ile
durdu. Olay kaydında `kur.ps1` için bir çağrı, `kaldir.ps1` için sıfır
çağrı bulundu. İlk çalıştırmada alt sürecin hata metni saklanmadı.
K-505 incelemesinde neden Windows olay günlüğünden doğrulandı.
İlke değişmedi ve kabul raporu üretilmedi. Sonraki denemelerde
[araç](../scripts/p29-cihaz.py) sürüm sorgusu, kurulum ve kaldırma
hatalarını ayrı bildirir. Alt sürecin çıktısını ve yerel yolları yazmaz.

Ayrı bir denemede doğrulanmış paketteki iki ikili doğrudan çalıştırıldı.
Geçici kullanıcı dizini ve yalnız Windows sistem dizinlerinden oluşan
PATH kullanıldı. Bu ölçüm kurucu, manifest veya kaldırma sonucunu kapsamaz.

| Kontrol | Gözlem |
|---|---|
| İmza ve paket | Ed25519, iki ikilinin SHA-256 özetleri ve kaynak beyanı doğrulandı. `SHA256SUMS` özeti `551c47b917fdc88c25e9b2579668e87b601a6ba25ce141821b0c98df048c2e3e`. |
| CLI | `1.0.0-dev`, rc.5 kaynağı ve `dirty=false`. Örnek program `Dünyaya merhaba` ve satır sonu üretti. |
| LSP | CLI ile aynı derleme, `didOpen` için aynı URI'de tek `A001`, başarılı kapanış. Doğrudan çalıştırma denemesi 0 ile çıktı. |

## K-505 · Windows 10 kurulumunun durma nedeni

15 Aralık 2026'da aynı sanal makinenin iki olay günlüğü karşılaştırıldı.
Saatler UTC cinsindendir. Aşağıdaki kayıtlar ilk denemeye aittir.

| Saat | Günlük ve olay | Gözlem |
|---|---|---|
| 07:26:02 | Windows PowerShell, 400 | `-File` ile `kur.ps1` çağrıldı. |
| 07:26:03 | Microsoft-Windows-PowerShell/Operational, 4100 | `kur.ps1` yüklenemedi. Hata `UnauthorizedAccess`, açıklama `running scripts is disabled`. |

PowerShell kurulum betiğini çalıştırmadan durdu. Etkin ilke
[`Restricted`](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_execution_policies?view=powershell-5.1)
idi. Kurulmuş bir paket ve sınanacak bir kaldırma manifesti oluşmadı.
İmzalı rc.5 arşivindeki yedi dosya ile medyadaki kopyalarının SHA-256
özetleri eşleşti. Medyadaki `kur.ps1` ve `kaldir.ps1` de `710b050e`
kaynağıyla eşleşti. Medya, aşama adlarını eklemeden önceki P29
denetleyicisini içeriyor.

K-506 öncesindeki kontrolde Windows 10 Enterprise Evaluation 22H2
`19045.2006` için `slmgr /xpr` bildirim durumunu gösterdi.
[`0xC004F009`](https://learn.microsoft.com/en-us/troubleshoot/windows-server/licensing-and-activation/troubleshoot-activation-error-codes)
lisans için tanınan sürenin dolduğunu bildiriyor. Bu ayrı bir önkoşul.
Yeni PowerShell oturumunda da `Restricted` etkindi. Güvenlik ve ağ
ayarları değiştirilmedi. Kurulum tekrarlanmadı, kaldırma sınanmadı.

Standart kurulum denemesi, geçerli lisanslı bir istemcide ve mevcut ilkenin betiklere
izin verdiği bir ortamda [Windows denemesinin](#windows-10-22h2-x64)
başarıyla tamamlanmasını gerektirir. Güvenlik ayarlarını değiştirmeyin.

## K-496 · Ubuntu 24.04.5

15 Aralık 2026'da standart kullanıcıyla, ağ bağlantısı olmayan QEMU TCG
x86_64 sanal makinesinde Linux `6.8.0-155-generic` ve glibc 2.39 kullanıldı.
[Anonim raporda](urunlesme-p29-ubuntu-20261215.json) dağıtım sürümü `24.04`,
çekirdek sürümü sayısal bölümüyle `6.8.0-155` olarak kayıtlıdır.

Ed25519 imzası ve iki ikilinin SHA-256 özetleri doğrulandı. Geçici dizine
kurulan `dil` örnek programda `Dünyaya merhaba` yazdı. `dillsp` aynı
derleme kimliğini bildirdi ve `didOpen` sonrasında `A001` tanısını verdi.
Kaldırma sonunda iki ikili ve manifest silindi. Altı adımın çıkış kodu 0.
Bu deneme fiziksel cihaz, asgari Linux çekirdeği veya performans kanıtı
sağlamaz. `zee-v1.0.0-rc.5-linux-x86_64.tar.gz` arşivinin SHA-256 özeti
`d63ff36e6d612baa030eb83804638e8510fc62504c414b4525453cf9638e66d1`.

## K-478 · macOS 26.6.2

14 Aralık 2026'da imzalı rc.5 paketini fiziksel Mac'te sınadık.
15 Aralık'ta aynı paketle deneme tekrar geçti. Bu sonuç macOS 15
denemesini kapsamaz.

[Anonim kayıtta](urunlesme-p29-macos-20261214.json) tam CLI/LSP özetleri,
yayıncı anahtarı kimliği, provenance özeti ve çıkış kodları yer alır.
`zee-v1.0.0-rc.5-macos-arm64.tar.gz` arşivinin SHA-256 özeti
`b69761a198e4157f7bb389063750260245bb19417e57e0c032b201773b645db3`.

| Deneme | Gözlem |
|---|---|
| macOS arm64 | 26.6.2 (25G83), fiziksel Mac, sanallaştırma belirtisi yok |
| Temiz oturum | Başlangıçta boş HOME ve TMPDIR, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`. Cargo, rustc, rustup ve brew bu PATH'te yok. |
| İmza ve kurulum | Ed25519 ve iki SHA-256 doğrulandı. `kur.sh` geçici dizine iki ikili kurdu. Manifest ile kurulu dosya özetleri uyuştu. |
| `dil sürüm --json` | `1.0.0-dev`, yukarıdaki tam kaynak SHA, `dirty=false` |
| `dil çalıştır merhaba.dil` | `Dünyaya merhaba` ve satır sonu |
| `dillsp` stdio | `initialize` yanıtında CLI ile aynı derleme. `initialized` ve `textDocument/didOpen` sonrasında `bilinmeyeni yaz` için aynı URI'de `A001`. `shutdown` yanıtı `null`, `exit` başarılı. |
| `kaldir.sh` | İki ikili ve manifest silindi. Tüm adımlar 0 ile çıktı. |

Boş kullanıcı diziniyle yapılan bu deneme, sıfırdan işletim sistemi kurulumunu
veya daha eski sürümleri kapsamaz. Pakette karantina işareti yoktu.
[19 Ekim kaydındaki](urunlesme-p29-macos-fiziksel-20261019.md) karantina
senaryosunu tekrarlamadık. Apple noter onayı veya Developer ID iddiası yok.

## K-489 · Windows kapsayıcılarında rc.5 provası

14 Aralık 2026'da Nano Server ve Server Core kapsayıcılarında
[rc.5 kurulum tatbikatının](https://github.com/merbay-erp/zee/actions/runs/49336862696)
`dil.exe` ve `dillsp.exe` dosyaları çalıştırıldı. Kaynak ve her iki prova
aynı `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` commit'ini kullandı.
İki dosyanın SHA-256 özetleri [tatbikat raporuyla](../compiler/tests/fixtures/calisma-ortami-v1/3fe51d56b6f2f1deda571fe2d45a457c6a1ca090/windows.json)
ve imzalı rc.5 paketindeki özetlerle eşleşti.

| Ortam | İlk deneme | İkinci deneme |
|---|---|---|
| [Nano Server](https://github.com/merbay-erp/zee/actions/runs/49380787222/job/151980637487) · K-197 | `docker info` 30 saniyede yanıt vermedi. | [Program ve LSP geçti.](temiz-windows-runtime-kaniti-2026-12-14.json) |
| [Server Core](https://github.com/merbay-erp/zee/actions/runs/49380792756/job/151979369144) · K-198 | Docker API bağlantısı için gereken adlandırılmış kanal bulunamadı. | [Kurulum, program, LSP, kaldırma ve kapsayıcı temizliği geçti.](temiz-windows-kurulum-kaniti-2026-12-14.json) |

İki ortamda da Windows sürümü `10.0.26100.33438` idi. Ağ kapalıydı.
`ContainerUser` hesabı, salt okunur bağlanan girdi dizinini kullandı.
PATH içinde Rust araçları yoktu. Program `Dünyaya merhaba` yazıp 0 ile çıktı.
LSP, `initialize` yanıtında temiz rc.5 kaynak kimliğini bildirdi.
`shutdown` ve `exit` başarılıydı. Server Core'da `Zee Türkçe` dizinine
kurulan iki dosyanın manifestindeki özetler ve kaynak kimliği doğrulandı.

[Kanıt defteri](temiz-windows-platform-kaniti-v1.tsv) iki başarılı provanın
ZIP ve rapor özetlerini ayrı tutar. Kapsayıcılar ana sistemin çekirdeğini
paylaşır. Bu provalar fiziksel Windows masaüstünde kurulumu, `didOpen`
tanısını veya desteklenen en eski işletim sistemi sürümünü sınamadı.

## Sistem sürümünü sınama

Güvenilir bir K-496 kaynak kopyasında depo kökünden çalışın. Her sistem
için ilgili rc.5 arşivinin SHA-256 özetini karşılaştırın ve arşivi
boş bir dizine açın. Standart kullanıcı oturumu, 64 bit Python 3.10+
ve paket dizini dışında güvenilir bir OpenSSL 3+ kurulumunu kullanın.
Örneklerdeki paket ve OpenSSL yollarını kendi dizinlerinize uyarlayın.
Rapor için var olmayan bir dosya seçin.

### Windows 10 22H2 x64

`zee-v1.0.0-rc.5-windows-x86_64.tar.gz` arşivinin SHA-256 özeti
`7a6b80b830db7c8b7da9b4fcb8dec2403e162806a08ab94e1d57c0dc3f637587`.
Windows PowerShell'de çalıştırın.

```powershell
py -3 -I -B scripts/p29-cihaz.py --windows-10-22h2 --artefakt C:\Zee\rc5 --sha 3fe51d56b6f2f1deda571fe2d45a457c6a1ca090 --openssl "C:\Program Files\OpenSSL-Win64\bin\openssl.exe" --rapor "$HOME\p29-windows-10-22h2.json"
```

Bu kip `ProductType=1`, x64 mimarisi, `10.0.19045`, `DisplayVersion=22H2`
ve sayısal güncelleme numarasını (UBR) arar. Üretici, cihaz modeli
ve sanallaştırma bilgilerini sorgulamaz.

### Ubuntu 24.04 x86_64

Bu kip Ubuntu 24.04 ve glibc 2.39 gerektirir.

```sh
python3 -I -B scripts/p29-cihaz.py --ubuntu-24-04 \
  --artefakt "$HOME/zee-rc5-linux-x86_64" \
  --sha 3fe51d56b6f2f1deda571fe2d45a457c6a1ca090 \
  --openssl /usr/bin/openssl --rapor "$HOME/p29-ubuntu-24-04.json"
```

### macOS 15 arm64

`sw_vers` tarafından bildirilen sürüm 15.x olmalıdır.

```sh
python3 -I -B scripts/p29-cihaz.py --macos-15 \
  --artefakt "$HOME/zee-rc5-macos-arm64" \
  --sha 3fe51d56b6f2f1deda571fe2d45a457c6a1ca090 \
  --openssl /opt/homebrew/opt/openssl@3/bin/openssl --rapor "$HOME/p29-macos-15.json"
```

## Kanıtı değerlendirme

[Denetleyici](../scripts/p29-cihaz.py) [yayıncı anahtarıyla](yayinci-anahtari-v1.txt)
`SHA256SUMS` imzasını ve iki ikilinin özetini doğrular. `provenance.intoto.json`
içindeki kaynak, hedef, iki klon beyanı ve dosya özetleri ayrıca
karşılaştırılır. Yeni sürümde `--sha` için bağımsız doğrulanmış
etiketin tam kaynak SHA'sını kullanın.

Araç boş ev ve geçici dizinler açar. Kurulum, program, CLI/LSP ve kaldırma
sınamaları Rust araçları PATH dışında tutularak yapılır. PowerShell ilkesi
veya karantina engelinde durun. Güvenlik ayarlarını değiştirmeyin.

- Üç sürüm seçeneğinden yalnız birini verin. Her biri fiziksel veya sanal
  makinede çalışır. Rapor `fiziksel_cihaz_kaniti` alanında `false` taşır.
  Bilinen CI ve kapsayıcı işaretleri reddedilir. CI tatbikatı ayrı izlenir.
- Sürüm seçeneği verilmezse önceki fiziksel Mac veya Windows denemesi
  çalışır. Bu kip sanallaştırma belirtisinde durur. Bazı fiziksel Windows
  cihazlarında da hypervisor etkin olabilir. Sonuç bu durumda belirsiz kalır.
- Başarı kaydı tüm adımlar geçince `sahip-incelemesi-gerekli` durumuyla
  oluşturulur. Ortamı, sürümü ve test kapsamını ayrıca doğrulayın.
  Yalnız anonim JSON ve kapsamı paylaşın. Kullanıcı adı, cihaz kimliği,
  kişisel yol veya ham günlük eklemeyin.
- Windows paketinin imzası ve özetleri doğrulandı. macOS üzerinde PowerShell
  ile kurulum, manifest ve kaldırma geçti. Bu denemede `.exe` çalıştırılmadı.
- [Olumlu ve olumsuz testler](../scripts/tests/p29-cihaz-test.py) için
  `python3 -I -B scripts/tests/p29-cihaz-test.py` çalıştırın.
  Gerekiyorsa test için `ZEE_OPENSSL` ile güvenilir OpenSSL 3+ yolunu verin.
