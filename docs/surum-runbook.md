# Sürüm runbook'u

K-169/ADR-071'in bağlayıcı sürüm günü sırası. Her adım makine kapısıdır;
atlanmaz.

1. **Uyumluluk ve sürüm kaydını önce hazırla.** Bu sürümde giren veya
   kaldırılan yüzeyi `docs/deprecation-kayitlari-v1.tsv` ve
   `compiler/tests/fixtures/dil-yuzeyi-v1.tsv` içinde denetle. Sürüm
   notunu `docs/surumler.md` içinde yayın öncesinde “hazırlanıyor” olarak
   işaretle. Kararlı sürüm için `X.Y.Z` seç. `vX.Y.Z-rc.N` için
   `X.Y.Z-dev` kullanılabilir. Aşağıdaki [sürüm geçişini](#sürüm-geçişi)
   tamamla ve değişiklikleri kaynak S dondurulmadan önce Git’e kaydet.
2. **Temiz kaynak ve kapılar.** `bash scripts/guvenlik-kapisi.sh --surum-adayi`
   aynı HEAD için RC fuzz kanıtını, clippy, tam test ve korukları denetler.
   Yeni S için [dış RC kanıtını](rc-kaniti.md) doğrulayan kapı
   [K-508 etiket yetkisinin](yayin-kabulu.md) içinde çalışır. Teslim alınan
   paketi önce [devir rehberine](rc-kanit-devri.md) göre incele. Ayrıca `tani_kalitesi`, `spec_drift`,
   `islev_egilimi` ve faz matrisi geçmelidir. Kapı ile etiket arasında S
   değişirse yeni kaynak için kanıtları ve kontrolleri yenile.
3. **Etiket öncesi kabul.** [P29 sistem kayıtlarını](derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
   ve [sürüm kararlarını](kararli-v1-kanitlari.md) incele. Platform
   kabulü, CI, teknik güvenlik kontrolleri, nihai kaynak denetimleri
   ve yayın onayı tamamlanmadan etiket atma. Son paketleri 4–6.
   adımlarda aynı kaynaktan doğrula. Cargo sürümü `X.Y.Z` olsa da
   etiketsiz hazırlık derlemesinin kanalı `beta` kalır.

   **GB-230 koruma provası.** `master` üzerinde `surum-adayi` akışını
   `yalniz_koruma` ile başlat. Proje sahibi `zee-koruma` ortamında
   [uygulamanın erişimini](yayin-kabulu.md) ayrıca onaylar. Bu prova RC,
   P29 veya yayın onayı vermez. İki kuralın atlama izinleri okunup
   doğrulanmadan etiket gönderme. Onay açıklamasına `PROVA`, tam
   master SHA ve çalışma numarasını ayrı sözcüklerle yaz.
   [Bağımsız doğrulayıcıyı](../scripts/master-kabul.py) temiz S üzerinde
   `--sha S --pr PR_NO --prova RUN_ID` ile çalıştır ve özeti sakla.
   Değişmez GitHub yayınları etkin değilse, imzacı geçmişi veya depo
   değişkeni eksikse dur. Yeni S, güncel anahtar ve yeni dış RC kanıtı
   olmadan eski yetkiyi taşıma.

   **Yalnız v1.0.0 için 15 Aralık 2026 kararları**

   K-515 ile proje sahibi 20 Aralık 2026'da bu kararları aynı kapsamla
   `v1.0.1` için, K-517 ile 21 Aralık 2026'da `v1.0.2` için,
   K-518 ve K-522 ile aynı gün `v1.0.3` ve `v1.0.4` için, K-524 ile
   22 Aralık 2026'da `v1.0.5` için, K-543 ile 24 Aralık 2026'da
   `v1.1.0` için, K-562 ile 25 Aralık 2026'da `v1.2.0` için,
   K-580 ile aynı gün `v1.2.1` için, K-587 ile 26 Aralık 2026'da
   `v1.3.0` için onayladı.
   `v1.0.0`–`v1.0.4` etiketleri yayınsız kaldı; aşağıdaki maddeler ilk
   kararlı sürüm `v1.0.5`, ardından `v1.1.0`, `v1.2.0`, `v1.2.1` ve
   `v1.3.0` için uygulanır.

   - K-502 ile asgari hedefler Ubuntu 24.04 x86_64, macOS 15 arm64
     ve Windows 10 22H2 x64 masaüstü istemcisidir. K-506 ile imzalı
     rc.5 paketinin [Windows 10 kurulum ve kaldırma denemesi](urunlesme-p29-cihaz-kabul.md)
     sanal makinede geçti. Proje sahibi bu ortamın rc.5 kaydını kabul
     etti. Nihai paket kabulü bekleniyor. Windows Server raporu masaüstü
     kabulünü karşılamaz.
   - K-494 ile 10 öğrenci ve 5 profesyonelle oturum ve fiziksel Windows
     denemesi muaftır. [K-499](urunlesme-p28-k481.md) ile K-333 sonrası
     yeni dört haftalık gözlem aranmaz.
   - K-503 ile bağımsız güvenlik ve kriptografi incelemeleri, GB-109 ve
     GB-131'in kapanışı, ürün ve sağlayıcı kabulleri yayın önkoşullarından
     çıkarıldı. Açık riskleri koru. Muafiyetleri başarılı test olarak
     kaydetme. [Otomatik güvenlik kapısı](guvenlik-surum-kapisi.md)
     ve yayıncı imzası zorunludur.
   - K-500 gereği kalan koşullar tamamlanıp proje sahibi yayını
     onaylayana kadar etiketi beklet. K-504'teki
     `3cc3a95c` beta provasını yalnız o kaynak için değerlendir.
     Nihai paketler 4–6. adımlardaki denetimlerden ayrıca geçmelidir.
4. **Etiket ve derleme.** Temiz S'ye yerel `vX.Y.Z` etiketi koyduktan
   sonra `ZEE_RELEASE_TAG` değerini bu etikete ayarlayarak
   [iki temiz klonu ve kararlı kanalı doğrula](tekrar-uretilebilir-surum.md#yerel-üretim).
   Yalnızca [sahip yetkisini](yayin-kabulu.md) içeren açıklamalı etiketi
   gönder. Etiket çalışmasında da `zee-koruma` için açık sahip onayı
   gerekir. `surum-adayi` ardından etiket nesnesini, imzalı RC makbuzunu,
   CI kayıtlarını ve GitHub korumalarını denetler. Başarılı olursa üç
   platformun üretimini, kurulum ve bellek işlerini aynı kaynaktan başlatır.
   Elle derleme yalnız dalda yapılır. Etikette elle üretim ve yayın yoktur.
5. **Tatbikat ve bellek.** Linux, macOS ve Windows'ta kurulum,
   program, LSP ve kaldırma sınanır. Aynı Linux ve macOS ikilileri
   Ubuntu 24.04 x86_64 ve macOS 15 arm64 üzerinde de kurulur ve sınanır.
   [Unix tatbikatı](../adr/071-kurulum-kaldirma-sozlesmesi.md) hedefle
   uyuşmayan ortamda kurulumdan önce durur. Elle seçilen `signed-unix`
   kipinde etiket `vX.Y.Z` veya `vX.Y.Z-rc.N` biçiminde olmalıdır.
   Kaynak SHA tam 40 karakterden oluşmalı ve yalnızca `0–9` ile `a–f`
   içermelidir. Hatalı biçimde ilk API çağrısı yapılmaz.
   Beş `zee-calisma-ortami-1` raporunda derleme kimliği ortak olmalıdır.
   Her ortamda Rust araçları PATH dışındayken program çıktısı, CLI ile
   LSP kimlik eşliği ve `didOpen` sonrasında aynı belge için tek `A001`
   tanısı aranır. Linux bellek deneyi 1.800 saniyedir. Başarısız işte
   neden giderilmeden yayın yoktur. Kaynak değişirse ikinci adıma dön.
   GitHub bir üretim işine makine vermeyip iptal ederse yalnız iptal
   edilen işler [K-519 koşullarıyla](yayin-kabulu.md#kesinti-saklama-ve-yeniden-kabul)
   aynı çalışmada yinelenir. Başarısız iş bu yolla geçilemez.
6. **Paket ve yayın.** `paketle` üç başarılı işin ardından [yayın kümesini](../scripts/yayin-kumesi.py)
   beş raporla karşılaştırır. Her platformun `dil` ve `dillsp` özetleri
   ilgili tatbikatlarla eşleşmelidir. Windows ikililerinin son eki
   `.exe` olur. İki ikilinin yanında `GIT_SHA`, `SHA256SUMS`,
   `SHA256SUMS.zee-imza`, `sbom.spdx.json` ve `provenance.intoto.json`
   bulunur. Her imza sabit [yayıncı anahtarıyla](yayinci-anahtari-v1.txt)
   doğrulanır. Unix ikililerine `0755` izni verilir. Paketlemeden sonra
   [arşiv denetimi](../scripts/yayin-arsivleri.py) üç arşivin özetlerini,
   izinleri ve arşiv başına yedi dosyanın içeriğini doğrular.
   Aynı çalışma ve deneme için değişmez artefaktın `kume.json` kaydını sakla.
   [Üç P29 raporunu](yayin-kabulu.md) bu kümenin imzalı arşivleriyle al.
   Proje sahibi raporları inceleyip `zee-kararli` ortamında tam kümeyi ve
   rapor teslimini onaylamalı. `yayinla` bu onaydan sonra iki etiket
   kuralını yeni bir uygulama belirteciyle okur. Kaynak, korumalar, imza,
   rapor, arşiv, RC ve yetki eşliğini yeniden doğruladıktan sonra üç
   arşivi ve `ZEE-PAKETLERI.sha256` dosyasını yeniden üretmeden
   önce taslağa yükler. [K-508 karar biçimini ve kesinti sırasını](yayin-kabulu.md)
   izle. `yayinla` yinelenmez; başarısız yayın yeni sürüm ister (K-521). Kayıp, çakışma veya süre aşımında dur. Aynı etiketi
   değiştirme. [ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)
   gereği makbuz ve kabul tekrar doğrulanmadan görünürlük açılamaz.
7. **Kayıt.** Yayın ve tatbikat kimliklerini, imza ve paket kanıtını S'ye
   bağla. İş özetindeki sayısal yayın ID ve son makbuz SHA-256 değerini
   ayrı bir kalıcı kayda geçir. Temiz bir ortamdan
   `python3 -I -B scripts/yayin-islemi.py --yayin-id ID --makbuz-sha256 OZET`
   ile doğrula. Başarısızsa sonucu belirsiz kaydet, otomatik geri alma
   veya yeni yayın yapma. Yayımlanan sürümü tarihli başlıkla kaydet ve README'deki son
   yayın bağlantısını güncelle. Yayın doğrulandıktan sonra, daha önce
   değil, geliştirme hattını [uyumluluk politikasına](uyumluluk-politikasi.md#sürüm-kesimi)
   göre `X.(Y+1).0-dev` serisine geçir. Aşağıdaki adımları bu seri için
   tekrarla. Bu takip commit'i etiketin kaynağı olarak kaydedilmez.

## Sürüm geçişi

Hem etikete hazırlıkta hem sonraki geliştirme serisine geçişte
seçilen sürümü üç yerde güncelle (K-491).

- `compiler/Cargo.toml` içinde `[package]` sürümü.
- `compiler/fuzz/Cargo.toml` içinde `[dependencies.dil]` sürümü.
  Tam eşitlik işaretini koru (örneğin `version = "=1.0.0"`).
  `dil-fuzz` paketinin kendi sürümünü değiştirme.
- Kök `README.md` içindeki “Kaynak ağacının sürümü” satırı.

Bağımlılıklar yerel Cargo önbelleğinde hazırken depo kökünden çalıştır.
`compiler/Cargo.lock` ile `compiler/fuzz/Cargo.lock` farklarında yalnız
`dil` paketinin sürümü değişmelidir.

```bash
(cd compiler && cargo update --offline -p dil &&
  cargo update --offline --manifest-path fuzz/Cargo.toml -p dil)
git diff -- compiler/Cargo.lock compiler/fuzz/Cargo.lock
```

Farkı inceledikten sonra dil referansını ve çevrimdışı playground'u
yenile. `playground_testi` gömülü Wasm dosyasının geçerliliğini, ABI
sürümünü ve Cargo sürümüyle eşliğini denetler (K-429). Üretilen
dosyaları aynı değişiklikte kaydet. Site derleyicisini de yenile.
Site ve çevrimdışı playground aynı yol eşlemesiyle derlenir. Kurulum
örneği ile yol haritasında kaynak sürümünü ve son yayımlanan etiketi
ayrı göster. [Site denetimlerini](../dogfood/zeedili-com/README.md)
çalıştır. Hazırlık aşamasında canlı dağıtım yapılmaz.

```bash
python3 scripts/dil-referansi.py --yaz
python3 scripts/dil-referansi.py --denetle
bash playground/olustur.sh
bash dogfood/zeedili-com/scripts/playground-uret.sh
(cd compiler && cargo run --locked --bin depo_sayilari -- --yaz &&
  cargo test --locked --test uyumluluk_testi --test tedarik_kapisi_testi \
    --test playground_testi --test dokuman_tazelik_testi)
```

## Kullanıcı kurulumu

Hazır paketi indirme ve açma adımları [başlangıç rehberinde](baslangic.md#1-kur-bir-kez),
güncel sürümün kopyalanabilir komutları [kurulum sayfasındadır](https://zeedili.com/indir/).
Aşağıdaki komutlar kaynak arşivinin kökünden çalışır; `~/İndirilenler/zee-surum`
platform arşivinin açıldığı klasördür.

```bash
bash scripts/imza-dogrula.sh ~/İndirilenler/zee-surum      # önce imza (OpenSSL 3+; macOS: brew install openssl@3)
bash scripts/kur.sh --artefakt ~/İndirilenler/zee-surum      # ~/.local/bin
dil sürüm
bash scripts/kaldir.sh
```

Windows: `powershell -File scripts/kur.ps1 -Artefakt <klasör>` ve
`scripts/kaldir.ps1`. Betikler yalnız `SHA256SUMS` ile doğrulanan `dil`/`dillsp`
ikililerini kurar, var olan dosyanın üzerine yazmaz ve yalnız kendi
manifestindeki dosyaları kaldırır. Windows'un varsayılan `Restricted` yürütme
ilkesi betikleri çalıştırmaz; ayrıntı [K-506 kaydındadır](#k-506--windowsta-salt-okunur-kurulum-ortamı).
Editör bağı için `editors/README.md`.

İmzanın yanında kaynak kimliğini, SBOM'u ve provenance kaydını da tek adımda
denetlemek için (K-540; Python 3 ve OpenSSL 3+):

```bash
python3 scripts/surum-dogrula.py ~/İndirilenler/zee-surum --beklenen-surum 1.3.0
```

Araç önce `imza-dogrula.sh` ile imzayı ve ikili özetlerini, sonra `GIT_SHA`,
`provenance.intoto.json` ve `sbom.spdx.json` kayıtlarının imzalı özetlerle ve
birbirleriyle tutarlılığını denetler. **Sınır:** imza yalnız `SHA256SUMS`
dosyasını kapsar. SBOM, provenance ve kaynak kimliği imzalı değildir; araç
bunların imzalı ikililere bağlandığını gösterir, ikilinin o commit'ten
derlendiğini kanıtlamaz. Çıkış kodu 0 geçti, 1 ret, 2 doğrulama aracı eksik.

### Sistem gereksinimleri

İkililer Rust istemez ama işletim sisteminin kitaplıklarına dinamik bağlıdır.
"Rust gerekmez", "her dağıtımda tek başına çalışır" demek değildir.

| Platform | Sınanan asgari sistem | Linux'ta gereken kitaplıklar |
|---|---|---|
| Linux x86_64 | Ubuntu 24.04 (glibc 2.39) | `dil`: `libc.so.6` (glibc ≥ 2.39), `libm.so.6`, `libgcc_s.so.1`, `libssl.so.3`, `libcrypto.so.3` (OpenSSL 3). `dillsp`: `libc.so.6`, `libm.so.6`, `libgcc_s.so.1`. |
| macOS arm64 | macOS 15 | - |
| Windows x64 | Windows 10 22H2 | - |

Tablodaki Linux satırı `v1.0.5` paketinin ikililerinden okunmuştur. Ubuntu
24.04'te bu kitaplıklar `libc6`, `libgcc-s1` ve `libssl3t64` paketleriyle
gelir. Daha eski glibc taşıyan dağıtımlar (örneğin Debian 12, Ubuntu 22.04)
bu paketin `dil` ikilisini çalıştıramaz; orada kaynaktan derle. Bu hedeflerin
dışındaki sistemler denenmemiştir.

`kur.sh`, SHA-256 özeti doğrulanmış ikilinin kitaplıklarını `ldd` ile
denetler. Eksik kitaplık varsa hiçbir dosya kurmadan adını yazar ve durur
(K-535). `ldd` yoksa denetim atlanır. Denetim yalnız bulunamayan kitaplığı
yakalar; kitaplık var ama glibc sürümü eskiyse hata ilk çalıştırmada görülür.

### K-506 — Windows'ta salt okunur kurulum ortamı

İmzalı rc.5 paketi Windows 10'da ISO'dan kurulduğunda ikililerin
`ReadOnly` özelliği kurulu kopyalara geçti ve normal kaldırma başarısız
oldu. [ADR-071](../adr/071-kurulum-kaldirma-sozlesmesi.md) uyarınca
yeni `kur.ps1`, önce geçici kopyanın SHA-256 özetini doğrular, ardından
o kopyanın salt okunur özelliğini kaldırır. Önceden kurulmuş dosyaların
özniteliklerini değiştirmez.

15 Aralık 2026'da lisanslı Windows 10 22H2 x64 sanal makinesindeki
[tekrar denemesi](urunlesme-p29-windows-10-20261215.json) 19045.2006
derlemesinde geçti. Ağ bağlantısı açıktı. Başlangıçta kullanıcı için
ayrılan ev dizini ve geçici dizin boştu. İmzalı rc.5 ikilileri düzeltilmiş `kur.ps1` ile
kuruldu. Manifest, örnek program, CLI ve LSP kimlik eşliği, `didOpen`
sonrası `A001` tanısı ve normal kaldırma doğrulandı. Kullanıcı onayıyla
`CurrentUser` kapsamında geçici olarak `RemoteSigned` uygulandı. Deneme
sonunda `Restricted` geri yüklendi.

Proje sahibi 15 Aralık 2026'da P29 kanıtını yalnız bu sanal makinede,
bu geçici ilkeyle, imzalı rc.5 ikilileri ve düzeltilmiş kurucu için
kabul etti. JSON kaydı deneme anındaki inceleme durumunu korur. Kabul
`Restricted` altında kurulumu, nihai paketleri veya yayın onayını kapsamaz.

Nihai denemede imzası doğrulanmış paketi salt okunur ortamdan boş
hedefe kur. Kaynakların salt okunur kaldığını, kurulu `dil.exe` ve
`dillsp.exe` kopyalarında `ReadOnly` özelliğinin kapalı olduğunu ve
özetlerin eşleştiğini doğrula. Programı ve LSP'yi sına. Normal
`kaldir.ps1` çağrısının başarıyla sonuçlandığını, iki ikilinin ve manifestin
kaldırıldığını kaydet. Önceki denemenin sonuçlarını ayrı tut.

## K-194 kurulum hata sınırı

İkililerin tamamı geçici alanda kopyalanıp SHA-256 ile doğrulanmadan hedefe
ikili yayımlanmaz. Hedefte yabancı dosya/kırık sembolik bağ ve yinelenen
checksum kaydı reddedilir. Yayınlama hatasında bu koşunun oluşturduğu
ikili dosyalar geri alınır; manifest en son yayımlanır ve yollar mutlak olur.
Manifest UTF-8/BOM'suz/LF'tir; PowerShell kaldırma açık UTF-8 okur, Türkçe
karakterli hedef/veri yolları gerçek ikili testindedir. Windows PowerShell
5.x kaynak kodlamasının gerekçesi [Microsoft kodlama belgesindedir](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding).
Unix dosya sistemi hard-link desteklemelidir; Windows File.Move var olan
hedefi ezmez. Güç kaybı/SIGKILL sonrası uzlaştırma Unix'te K-542 ile gelir
(aşağıda); Windows `kur.ps1` için yoktur.
`kurulum_testi` artık Windows'ta da gerçek ikililerle ret/kur/kaldır akışını
çalıştırır; platform sonuçları [backlog](oncelikli-backlog.md) durumuyla izlenir.

### K-542 — yarıda kesilen kurulumun uzlaştırılması (Unix)

`kur.sh` her şeyden önce veri klasöründe `kurulum-v1.yarim` günlüğünü açar,
yayımlayacağı ikilileri adları ve özetleriyle oraya yazar ve günlüğü en son
siler. Süreç öldürülür ya da güç kesilirse günlük kalır. Günlük varken yeni
kurulum başlamaz ve şunu ister:

```bash
bash scripts/kur.sh --uzlastir                 # --hedef/--veri kurulumdakiyle aynı
```

| Kesildiği an | Kesimden sonra | Uzlaştırma sonucu |
|---|---|---|
| Hazırlık ve doğrulama sırasında | hedefte ikili yok | artıklar silinir; kurulu sürüm yok |
| İkililer yayımlanırken | ikililerin bir kısmı ya da tamamı var, manifest yok | günlükteki özeti tutan ikililer silinir; kurulu sürüm yok |
| Manifest yayımlandıktan sonra | ikililer ve manifest tam | yalnız artıklar silinir; yeni sürüm kurulu |

Uzlaştırma yalnız günlükte adı ve özeti kayıtlı ikilileri siler; özeti
tutmayan ya da sembolik bağ olan dosyaya dokunmaz ve bunu söyler. Günlükteki
süreç hâlâ yaşıyorsa ya da `--hedef` günlüktekinden farklıysa hiçbir şeye
dokunmadan durur. Kanıt: `kurulum_testi::yarida_kesilen_kurulum_her_kesitte_uzlastirilir`
(gerçek SIGKILL, beş kesim noktası). **Sınırlar:** betik var olan kurulumun
üzerine yazmadığı için yerinde yükseltme ve "eski sürüme dönüş" bu sözleşmede
yoktur; sürüm değiştirmek kaldırıp yeniden kurmaktır. Günlük ve ikililer
`fsync` ile diske zorlanmaz; gerçek güç kesintisinde dosya sisteminin kendi
garantisi geçerlidir ve bu durum denenmedi. Süreç numarası başka bir sürece
yeniden verilmişse uzlaştırma "hâlâ çalışıyor" diyerek durur; o süreç bitince
yeniden denenir. Ürünlerin veri ve veritabanı geri dönüşü bu betiğin işi değildir.

GB-032/K-194: `GIT_SHA` varsa exact 40 küçük hex olmak zorundadır; eksik
legacy metadata yalnız `-` kaydı üretir. Hedef/veri yollarında TAB/CR/LF
reddedilir; kanonik fiziksel yol da denetlenir. Bu alanlar manifest satırı
ve sahiplik kaydı oluşturamaz. Bilinçli yerel manifest değiştirme ve aynı
kullanıcı kimliğiyle düşman süreçlere karşı OS sandbox'ı vaat edilmez.

### K-244 — PowerShell literal kaldırma yolları

`kaldir.ps1`, manifestin varlığını ve kayıtlı dosyaların varlık/hash değerini
`-LiteralPath` ile denetler; dosyaları ve manifesti aynı literal yolla siler.
`bin[1]` gibi bir kurulum yolu wildcard eşleşmesi olarak yorumlanmaz. Aynı
hash'e sahip `bin1` kardeşindeki yabancı dosyalar ve kardeş manifest korunur.
Değişmiş hash zorlamasız kaldırmayı bütün dosyalar silinmeden reddeder;
`-Zorla` yalnız hash reddini kaldırır, manifestteki literal yol kapsamını
genişletmez. Eksik/bilinmeyen şemalı manifest silme etkisinden önce reddedilir.

`scripts/tests/kurulum-literal-yol-test.ps1` sahipli geçici alanda altı vaka
çalıştırır: normal, Unicode, köşeli parantez ve aynı hash'li yabancı kardeş,
değişmiş hash ile bütün dosyaların korunması, literal zorla kaldırma ve
eksik/bozuk şema reddi. Sentetik ikili baytları çalıştırılmaz; her koşu geçici
alanını kaldırır. Windows'ta mevcut `kurulum_testi` gerçek ikili vakası ve
tatbikatın Windows adımı bu native PowerShell kampanyasını çağırır; yeni
libtest vakası yoktur. Kaynak UTF-8 BOM ve PowerShell 5.1 sözdizimi korunur.

Yerel macOS arm64 PowerShell 7.5.11 provasındaki önceki betik, kurulu iki
dosyayı bırakıp aynı hash'li yabancı kardeşteki iki dosyayı silerek hatayı
yeniden üretti; literal düzeltmeyle altı vaka geçti. Runtime resmî Microsoft
release tar'ı ve yayımlanmış checksum dosyasından exact SHA-256 ile doğrulandı,
yalnız geçici portable dizinde çalıştı. Bu semantik kanıt fiziksel Windows,
PowerShell 5.1 çalıştırma, minimum OS veya uzak CI kabulü değildir; bu sonuçlar
ayrı kanıt ister. [ADR-071](../adr/071-kurulum-kaldirma-sozlesmesi.md).

K-195: Windows MSVC üretimi de `scripts/surum-artefakti.sh` ile iki temiz klon ister. Statik CRT tarifi provenance alanlarında görülmeli ve çalışma ortamı kapısı dinamik CRT importunu reddetmelidir. Eski tek-derleme tatbikat artefaktı tekrar üretilebilir sürüm yerine kullanılamaz.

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

Tarihsel K-196 Linux tatbikatı kuruluş koşucusunda başlamadan kuyrukta
kalmıştı. O sıradaki linux_runner geçişi K-217 ile kaldırıldı; GitHub
workflow'ları sabit hosted hedefler taşır ve mevcut repo Actions'ı kapalıdır.
Kurum işi özel Git2/Gitsrv akışında yürür (ADR-080/088). Önceki run/SHA
kanıtları tarihsel kalır; güncel çapraz derleme gerçek Windows runtime
kabulü yerine konmaz.

K-197 ayrı temiz Windows provasını mevcut successful release ile başlat:

```sh
gh workflow run kurulum-tatbikati.yml --ref codex/zee-derleme-bagimlilik -f mode=clean-windows -f source_run=38244549913 -f source_sha=c7e3d04adf27905ade8b622d24bd76762123d2dc
```

Source_run/source_sha aynı depodaki incelenmiş exact release'e ait olmalı;
90 günlük artefakt süresi dolduğunda yeni successful release kimliği
kullanılır. Bu kip iki-klon üretimini tekrarlamaz, ready byte'ları temiz
Nano Server'da sınar. Varsayılan/tag kipinde üç platform release tatbikatı
sürer. Prova kaynak SHA'sı release SHA'sından ayrı kayıttadır.

K-196 kapanma: b153064/run 38252942210; iki klon eş hash ve gerçek
kur/program/LSP/kaldır üç platformda geçti. GCC 13.3.0, Apple Clang 21.0.0
+ SDK 26.5, MSVC FileVersion 14.51.36260.0 + SDK 10.0.26100.0 dört
link kaydında doğrulandı. Ham runtime/provenance ve artifact hash'leri
[platform defterinde](derleme-platform-kaniti-v1.tsv) korunur. K-192 minimum OS, bütün native C
araçları ve fiziksel temiz makine kanıtı ayrıca açıktır.

K-198 aynı stock Server Core container'ında kur/program/LSP/kaldır:

```sh
gh workflow run kurulum-tatbikati.yml --ref codex/zee-derleme-bagimlilik -f mode=clean-windows-install -f source_run=38252942210 -f source_sha=b1530641a3f902047b57ad6e7c0c004ec5f1c420
```

Kaynak kendi incelenmiş successful release koşusudur; release ve prova
commit'i farklı olabilir ve ayrı kaydedilir. Server Core run 38255788989/job 114833388588
kur/program/LSP/kaldır kapısını geçti ve K-198 bu kapsamda kapandı. Masaüstü/minimum OS/fiziksel macOS ayrı.

K-199 compiler/wrapper ENV/config gerçek küçük Cargo provası:

```sh
gh workflow run kurulum-tatbikati.yml --ref codex/zee-derleme-bagimlilik -f mode=toolchain-probe
```

Üç GitHub platformunda mevcut exact 1.93.1 kurulumu kullanılır; depsiz
probe network/offline Cargo ile derlenir. Resmî release/offline helper
RUSTC'yi exact kurulu executable'a bağlar ve wrapper'ları kapatır.
Custom compiler/wrapper geliştirme resmi release'in dışında kendi
Cargo çağrısıyla yapılır. Tam Zee release, tüm Cargo profil/linker ve
native C envanteri bu küçük probe'un kapsamı değildir.

K-200 macOS release caller deployment ENV'ını kullanmaz; exact Rust
default'unu C/Rust için ortak uygular ve a/b native .o başlıklarını
provenance'a kaydeder. Üst minos/yanlış platform/eksik toplam native
kanıt yayımlamayı durdurur. Bu target başlığı gerçek minimum OS
çalıştırma/desktop desteği değildir; o kapı ayrıca korunur.

K-202: ana GitHub/CI deposu `merbay-erp/zee`; `itwise-bilisim/zee` yalnız
ayna ve repository Actions kapalıdır. SBOM/provenance yeni ana kaynak
URI kullanır; eski CI/fixture kanıtları tarihsel bağlantılarıyla korunur.

### K-216 — Git2 / Gitsrv tarihsel CI koşusu

14 Aralık 2026'da resmî kanal GitHub Actions kullanıyor. Aşağıdaki
özel ayna akışı tarihsel bağlamı gösterir.

K-216 döneminde GitHub Actions kapalıydı, ana kaynak GitHub'da,
Enterprise yalnız aynadır. Özel Git2'de `ci/zee-gitsrv` dalına exact
kaynak gönderimi veya `zee-ci.yml` manuel başlatması Linux kapılarını
çalıştırır. Git2 erişim adresi/kimliği özel ortamda kalır. Örnek:

```sh
git push git2 HEAD:refs/heads/ci/zee-gitsrv
```

`.forgejo/workflows/zee-ci.yml` yalnız seçili dalın tam geçmişini alır;
PR kodu ve ilgisiz özel dallar çekilmez. İki action SHA'sı ayrı
`docs/forgejo-actions-pinleri-v1.tsv` envanterinde resmî kaynağa bağlıdır.
Faz/kalite, gizlilik/sır, tedarik/offline vendor, WASM ve eşiksiz shared
performans gözlemi aynı kaynakta çalışır; raporlar 90 günlük özel artefakt
olur. Uzak başarısızlık veya başlamamış iş geçiş sayılmaz. Windows runtime
ve release candidate fuzz/Miri/kurulum kanıtları bu Linux CI'ın yerine
geçmez; ilgili sürüm runbook kapıları ayrıca korunur. [ADR-088](../adr/088-git2-gitsrv-kosulari.md).

K-241 üretici kabulünde iki klonun derleme öncesi/sonrası temizliği ve
gerçek ikililerin exact SHA/`dirty: false` kimliği ayrıca zorunludur.
Build logu/native raporu kaynak klonuna yazılmaz. Eş hash'e rağmen kirli
kimlik veya değiştirilmiş klon sürüm kümesi yaratmadan reddedilir;
`--kirli-kabul` yalnız caller'ın HEAD'ini üretir. [ADR-102](../adr/102-surum-klonu-ve-build-kimligi.md).

## K-265 explicit dış RC kanıtı

[Exact kaynak dış kanıt rehberi](rc-kaniti.md) ve [ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) temiz S’ye bağlı dış paketi tanımlar. Explicit geçersiz paket fallback yapmaz; etiket/build S’de, append-only arşiv commit’i E’de S kimliğini korur. Default tracked yolun self-reference sınırı açıkça korunur. Gerçek uzun kampanya henüz bu kısa entegrasyon testlerinden tamamlanmış sayılamaz.

## 15 Ekim 2026 — S kanıtı ve E arşivi

Kaynak S=`8b49113c413f62b35d4b251ed31068524d2fe26c`, sonraki belge/kanıt commit’i E’dir. Temiz S üzerinde dört ASAN hedefi ayrı ayrı1801sn geçti; lexer_parser7.117.460, morfoloji8.265.144, http_istegi11.194.063 ve wasm_abi9.011.299 yürütme kaydedildi. İki seçili Miri grubunda toplam3test(ondalık2,zaman1) geçti. Kanonik export/check ve aynı S güvenlik kapısı510.198758sn exit0 ile geçti; kapının118 Cargo/libtest grubunda943passed/0failed/16ignored vardır. GB082 yalnız bu exactS yerel protokol ve kanıt kapısı için kapalıdır; E kaynakS gibi kabul edilmez.

İlk producer PASS paketinin HTTP dış702.404sn/raw1921sn ve WASM dış695.844sn/raw1914sn süre uyuşmazlığı nedeniyle export reddi korunur. Recovery ayrı kampanyadır; eski dalganın sonuçlarıyla birleştirilmez. Duvar saati ve monotonik saat kayıtları ayrıdır.

[RC sonuç makbuzu](incelemeler/urunlesme-20261014/final-8b49113/rc/FINAL-RESULT.json), [aynı-S kapı makbuzunun türetilmiş temsili](incelemeler/urunlesme-20261014/final-8b49113/rc/POST-GATE-RECEIPT.derived.json), [bağımsız kök incelemesi](incelemeler/urunlesme-20261014/final-8b49113/rc/root-independent-review.json). Gate `--surum-adayi --rc-kanit PATH --rc-kanit-sha256 HASH` ile aynı temiz S’de gerçekten exit0 verdi; bundle SHA256 `5e174eb9179e79e75b5127e12c1760b65d448704256ad69dbfa3abd5b343805c`. S source/runtime before/end pinleri değişmedi.

Tracked fuzz ve soak geçmişine root yalnız doğrulanmış actual S satırlarını append eder; eski koşular değiştirilmez. E S gibi test edilmiş/etiketlenebilir kabul edilmez; S için üretilmiş releaseartefaktı ve tag kimliği S kalır. İmza/yayın/tag/push yapılmadı. Bütün ürün/insan/platform/IDE kapıları bu dar kabulden çıkarılmaz.

Linux411external/127metadata(120raw+7derived) ayrımı korunur; final RC metadata assembly sonrasında root current arşiv manifestini tamamlar. [Güncel dar S raporu](urunlesme-final-kabul-20261015.md).
