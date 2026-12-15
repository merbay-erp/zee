# P29 fiziksel cihaz denemesi

**15 Aralık 2026 · [K-494 kararı](kararli-v1-kanitlari.md).** Fiziksel
Windows x86_64 kabulü yalnız kararlı `v1.0.0` yayını için zorunlu
tutulmuyor. Fiziksel Windows denemesi için başarı kaydı yok.
Desteklenen en eski işletim sistemi sürümleri, Windows dahil platform
ve CI kontrolleri ile nihai paketlerin doğrulanması P29 kapsamında
zorunlu olmaya devam ediyor.

**K-478 · 14 Aralık 2026.** [İmzalı v1.0.0-rc.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.0-rc.5)
paketini proje sahibinin fiziksel Mac'inde yeniden sınadık.
O tarihte fiziksel Windows x86_64 kabulü açıktı. Bu deneme yalnız
`3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` kaynağını kapsar.
Kararlı V1 için seçilecek paket ayrıca sınanmalıdır.

## macOS sonucu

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

## Windows üzerinde tek komutla deneme

İsteğe bağlı fiziksel cihaz denemesinde x86_64 masaüstü Windows'ta
standart kullanıcı oturumunu ve güvenilir bir Zee kaynak kopyasını
kullanın. 64 bit Python 3.10+, sistem Windows PowerShell ve güvenilir
bir OpenSSL 3+ gereklidir. Python ile OpenSSL denetim araçlarıdır.
Normal kurulum [sürüm rehberinde](surum-runbook.md) anlatılır.
`zee-v1.0.0-rc.5-windows-x86_64.tar.gz` arşivinin SHA-256 özetini
`7a6b80b830db7c8b7da9b4fcb8dec2403e162806a08ab94e1d57c0dc3f637587`
ile karşılaştırın. Arşivi boş bir dizine açın. Depo kökünde aşağıdaki komuttaki
paket ve OpenSSL yollarını kendi dizinlerinizle değiştirin.

```powershell
py -3 -I -B scripts/p29-cihaz.py --artefakt C:\Zee\rc5 --sha 3fe51d56b6f2f1deda571fe2d45a457c6a1ca090 --openssl "C:\Program Files\OpenSSL-Win64\bin\openssl.exe" --rapor p29-windows.json
```

[Denetleyici](../scripts/p29-cihaz.py), [yayıncı anahtarı](yayinci-anahtari-v1.txt)
ile `SHA256SUMS` imzasını ve iki ikilinin özetini doğrular. İmza kapsamı
`SHA256SUMS` dosyasıdır. `provenance.intoto.json` içindeki kaynak, hedef,
iki klon beyanı ve dosya özetleri ayrıca karşılaştırılır. Yeni sürümde
`--sha` için bağımsız doğrulanmış etiketin tam kaynak SHA'sını kullanın.

Araç boş ev ve geçici dizinler açar. Windows PATH'inde yalnız sistem dizinleri
vardır. `kur.ps1`, yukarıdaki CLI/LSP denemesi ve `kaldir.ps1` geçici alanda
çalışır. macOS arm64 üzerinde aynı seçeneklerle `python3` ve Mac paketini
kullanın. Başarı kaydı yalnız tüm adımlar geçtiğinde yeni dosyaya yazılır.
PowerShell ilkesi, sanallaştırma koruması veya karantina engelinde durun,
güvenlik ayarlarını değiştirmeyin.

## Kanıtı değerlendirme

- Windows paketinin imzası ve özetleri doğrulandı. macOS üzerinde PowerShell
  ile kurulum, manifest ve kaldırma geçti. Bu denemede `.exe` çalıştırılmadı.
- CI, bilinen sanal ortam işaretleri, Windows sunucusu, farklı işlemci mimarisi
  ve hypervisor bildirimi reddedilir. Windows'ta bazı fiziksel cihazlarda da
  hypervisor etkin olabilir. Bu durumda sonuç belirsiz kalır.
- Donanım kontrolü tek başına fiziksel cihazı kanıtlayamaz. Kayıt
  `sahip-incelemesi-gerekli` durumundadır. Cihaz sahibi fiziksel cihazda
  çalıştırıldığını, işletim sistemi sürümünü ve temiz ortamı ayrıca doğrular.
  VM veya kapsayıcı kaydı fiziksel cihaz kanıtı sayılmaz. Yalnız anonim
  JSON ve bu kapsamı paylaşın. Kullanıcı adı, cihaz kimliği, kişisel
  yol veya ham günlük eklemeyin.
- [Olumlu ve olumsuz testler](../scripts/tests/p29-cihaz-test.py) için
  `python3 -I -B scripts/tests/p29-cihaz-test.py` çalıştırın.
  Gerekiyorsa test için `ZEE_OPENSSL` ile güvenilir OpenSSL 3+ yolunu verin.
