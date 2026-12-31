# K-508 · Yayın yaşam döngüsü ve kabulü

**İlk kararlı sürüm [v1.0.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.5) bu akışla 22 Aralık 2026'da yayımlandı
(K-525).** Aşağıdaki açılış kaydı 17 Aralık durumudur: o gün kararlı etiket ve
yayın için NO-GO vardı. 17 Aralık 2026'da değişmez
yayınlar açıldı. [PR #224 kabulü](k508-master.md) yalnız `19e9e77f`
kaynağını kapsar. İlk [RC imzacısı](rc-imzacilari-v1.json) için kayıt
eklendi. Bu kaydı taşıyan master üzerinde CI, koruma provası,
bağımsız kabul ve dış RC denetimi yeniden yapılır.

K-515 ile `v1.0.0` etiketi yayınsız kaldı: paketleri üretildi, yayın onayı
verilmedi. K-517 ile `v1.0.1` de yayınsız kaldı: etiketten sonra master'a
birleştirme yapıldığı için yayın işinin güncel master koşulu sağlanamaz.
K-518 ile `v1.0.2` de yayınsız kaldı: GitHub macOS makinesi vermediği için
paket kümesi oluşmadı. K-522 ile `v1.0.3` de yayınsız kaldı: küme mühürlenemedi
(K-521). K-524 ile `v1.0.4` de yayınsız kaldı: yayın işi taslağı listede
bulamadı (K-523). İlk kararlı sürüm `v1.0.5`tir; bu belgedeki bütün aşamalar yeni
kaynakta baştan yürütüldü ve sürüm 22 Aralık 2026'da yayımlandı (K-525). Eski etiketlerin çalışmaları
onaylanmaz ve yeniden başlatılmaz.
Kararlı etiket gönderildikten sonra yayın doğrulanana kadar master'a
hiçbir değişiklik birleştirilmez; sürüm geçişi ve site kaydı da bekler.

Kararlı sürüm için GitHub'da bir etiket göndermek yayın izni vermez.
[İş akışı](../.github/workflows/surum-adayi.yml) onaydan sonra yeni
derleme veya paketleme yapamaz. Denenen arşivlerin baytları korunur.

## K-509 · Unix denetimlerinin yerel sınaması

`python3 -I -B scripts/tests/bash-durus-test.py` komutu Unix tedarik
denetiminde çalışır. Sistem Bash'i ile hem `set -e` hem `set +e` sınanır.

| Kapsam | Her kipteki örnekler | İki kipte toplam |
|---|---|---:|
| 11 araç zinciri ve 4 kurulum koşulu tek tek | Her koşula bir kabul ve bir ret | 60 |
| Gerçek kurulum adımlarının başındaki kontroller | 4 kabul ve 16 ret | 40 |

İkinci grup etiket ile SHA'yı birlikte, Ubuntu ve macOS denetimlerini
gerçek `if/else` içinde sınar. Sistem bilgileri sentetiktir. Kabulde sonraki
komut çalışır ve sonuç 0 olur. Rette ilgili hata mesajı standart hata
akışına yazılır, sonuç 1 olur ve sonraki komut çalışmaz. Test API çağrısı
ve kurulum yapmaz. Ubuntu ve macOS CI işleri bu grubu ayrıca çalıştırır.
Gerçek RC ve cihaz kabulleri ayrıca gerekir.

## Kabul matrisi

| Zorunlu koşul | Uygulanan denetim ve kanıt | Canlı durum |
|---|---|---|
| 1. RC rotasyonu ve iptali | [Kayıt ve V2 imzası](../scripts/yayin-yetkisi.py), [geçmiş ve iptal testleri](../scripts/tests/yayin-yetkisi-test.py) | İlk etkinleştirme kaydı var. Canlı eşleşme ayrıca doğrulanır |
| 2. Kesinti | [Özgün taslağı eşleştirme](../scripts/yayin-islemi.py) ve her denemede yeni sahip kararı | Yalnız yalıtılmış sınama |
| 3. Yinelenen işlem | Yüklenmiş dosyaları indirip karşılaştırma, doğrulanmış nihai sonucu yazmadan okuma | Yalnız yalıtılmış sınama |
| 4. Eşzamanlılık | [Depo kilidi](../.github/workflows/surum-adayi.yml), [iş akışı testi](../compiler/tests/yayin_imzasi_testi.rs), uzak çakışmada durma | İş akışı denetlendi |
| 5. Kalıcı makbuz | Dış özet, değişmez GitHub dosyaları ve salt okuma denetimi | Ayar açık, makbuz yok |
| 6. Sahip kararları | [İnceleme geçmişi](../scripts/yayin-omru.py), kaynak ve ZIP kimlikleri, [uçtan uca sınama](../scripts/tests/yayin-kabul-test.py) | Yayın izni yok |
| 7. Ömür ve yeniden kabul | [Süre sınırları](../scripts/tests/yayin-omru-test.py), eksik ya da süresi dolmuş kayıtta durma | Nihai arşiv yok |
| 8. Negatif senaryolar | [Kesinti testleri](../scripts/tests/yayin-islemi-test.py), yükleme ve görünürlük yanıt kaybı, eksik dosya, çakışma ve değişen karar | Yalnız yalıtılmış sınama |
| 9. Birleşme sonrası bağımsız kabul | [Kaynak ve CI denetimi](../scripts/master-kabul.py), [aykırı kayıtlar](../scripts/tests/master-kabul-test.py) | #224 geçti. Yeni kaynak kendi kanıtını gerektirir |

### İlk imzacı · 17 Aralık 2026

Sahibin izni yalnız imzacı oluşturma ve kaydını kapsar. RC için ayrı
bir Ed25519 anahtarı üretildi. OpenSSH ile [yerel denetleyici](../scripts/yayin-yetkisi.py)
aynı parmak izini verdi. Parolalı anahtarın yerel aracıya tekrar
yüklenmesi, `zee-rc-selftest-v1` alanında deneme imzası ve değiştirilen
iletinin reddi doğrulandı. Aracı kapatıldı. Etiket beyanı imzalanmadı.

Kayıt hazırlanırken depoda `ZEE_RC_ACIK_ANAHTAR` yoktu. Birleşmeden
sonra açık anahtarı master'daki ilk olayla karşılaştır. Değişkeni
yalnız bu eşleşme geçerliyse oluştur. Geri okunan değer, yerel açık
anahtar ve güncel master kaydı birlikte doğrulanmadan imzacıyı kullanma.

### Korunan K-507 kapıları

| Kimlik | Aşama | Zorunlu denetim | Eksikse |
|---|---|---|---|
| P0-03 | Etiket öncesi | Temiz commit ve ağaç, dış RC paketinin gerçek kapı sonucu, adayın CI işleri ve etiket için açık sahip yetkisi | Etiket bekler |
| P0-01 | Paketleme | Aynı Git kaynağının iki klonu, üç imza, beş kurulum raporu, bellek, kaynak beyanı, SBOM ve arşivler | Küme oluşmaz |
| P0-02 | P29 | Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10 22H2 x64 istemcide aynı imzalı arşivler, üç rapor ve sahip incelemesi | Yayın durur |
| P0-04 | Yetki | Etiket korumaları, zorunlu ortam incelemesi, yönetici atlamasının kapalı olması, tam küme için sahip kararı | BLOCKED |
| P0-05 | Yükleme öncesi | Etiket, SHA, ağaç, RC, çalışma ve deneme, paketler, imzalar, raporlar ve onay yeniden eşleşir | Yayın durur |

K-494, K-499 ve K-503 kararları yalnız 1.0.0 için
[mevcut kapsamda](surum-runbook.md) geçerlidir. GB-109 ve GB-131 açık kalır.
Yeni kaynak için önceki commit'in RC sonucu veya onayı kullanılamaz.

## GB-230 · Etiket korumalarına erişim

[İlk prova](https://github.com/merbay-erp/zee/actions/runs/49739978025)
iki kuralın `bypass_actors` alanını okuyamayınca durdu.
[GitHub bu alanı](https://docs.github.com/en/rest/repos/rules#get-a-repository-ruleset)
yalnız kurala yazma yetkisi olanlara gösterir.

**16 Aralık 2026 · PASS.** [Actions çalışması 49747716193](https://github.com/merbay-erp/zee/actions/runs/49747716193)
ilk denemesinde `3ca63d461beba5bace6eb25e8917d0de63a974e9` commit'ini
ve `f83e1cc9cb3a483be088ef86b022e59c3e3bddeb` Git ağacını kullandı.
[Yetki işi 153251285479](https://github.com/merbay-erp/zee/actions/runs/49747716193/job/153251285479)
`Contents: read` ile çalıştı. GitHub'ın onay geçmişinde `merbay-erp`
yalnız `zee-koruma` için kayıtlıdır. Proje sahibinin bu çalışmaya verdiği
açık karar Codex aracılığıyla iletildi. Denetim `zee-kararli` ortamını
ve iki etiket kuralının istisnalarını doğruladı. İş sonunda uygulama
belirteci iptal edildi. Derleme, kurulum, bellek, paketleme ve yayın
işleri atlandı. Çalışma artefakt üretmedi.

`zee-yayin-koruma` uygulaması yalnız `merbay-erp/zee` deposunda kurulu
(kurulum `193558021`). `Metadata: read` ve `Administration: write`
izinleri vardır. İkinci izin depo ayarlarını değiştirebilir. Uygulamanın
içerik, yayın veya iş akışı yetkisi yoktur. `ZEE_KORUMA_APP_KEY` yalnız
sahip incelemesi gerektiren `zee-koruma` ve `zee-kararli` ortamlarındadır.

Etiket gönderiminde ve `yalniz_koruma` provasında `yetki` işi
`zee-koruma` ortamında proje sahibinin açık onayını bekler.
Bu ortam `v*` etiketlerini ve prova için `master` dalını kapsar.
PR #223 dalının tek seferlik prova izni iş bittikten sonra kaldırıldı.
Bu inceleme yalnız koruma erişimine izin verir. RC kabulü, P29 kabulü
ve nihai yayın onayı ayrı kalır.

Resmî `actions/create-github-app-token` eylemi yalnız `zee` deposu
için `Administration: write` ister ve iş sonunda belirteci iptal eder.
[Koruma denetimi](../scripts/yayin-koruma.py) bu belirteci iki
`GET /rulesets/{id}` isteğinde ve K-508 ile
[`GET /immutable-releases`](https://docs.github.com/en/rest/repos/repos#check-if-immutable-releases-are-enabled-for-a-repository)
isteğinde kullanır. Yalnız `enabled=true` geçerlidir. Nihai sahip onayından sonra
`yayinla` yeni bir belirteçle bu denetimi tekrarlar. Diğer GitHub
işlemleri işin kendi yetkileriyle yürür. Uygulama kimliği, kurulum,
erişim veya kural bilgisi doğrulanamazsa iş durur. Kişisel erişim
belirtecine geçilmez.

## Etiket öncesi

1. [Koruma denetimi](../scripts/yayin-koruma.py) varsayılan olarak yalnız
   GitHub API'sini okur. Yerel yönetici için `--uygula` eksik ortamı ve
   kuralları kurar. Var olan çelişkili ayarı değiştirmez. Tek inceleyici
   depo sahibi `merbay-erp` (222360662), ortam `zee-kararli`, kapsam yalnız
   `v*` etiketleridir. Sahip kendi başlattığı çalışmayı onaylayabilir.
   Yönetici atlaması kapalıdır. Etiket oluşturma istisnası yalnız yöneticiye
   aittir. Etiket güncellemeye veya silmeye izin verilmez.
   Etiketten önce `surum-adayi` akışının `yalniz_koruma` seçeneğiyle
   iki kuralın ve değişmezlik ayarının okunabildiğini doğrula.
   Prova `master` dalında başlatılmalı. `zee-koruma` kararının açıklamasına
   `PROVA <tam SHA> <çalışma ID>` yaz. Temiz birleşme kaynağında
   `python3 -I -B scripts/master-kabul.py --sha SHA --pr PR_NO --prova RUN_ID`
   ile PR ilişkisini, iki Git ebeveynini, ağaç eşliğini, altı zorunlu işi,
   dört CI ZIP'inin baytlarını ve prova kararını denetle.
   `--git-nesnesi` yalnız gözlem raporu üretir. Bu kip derleme, imza veya yayın yapmaz.
   Başarı doğrulanmadan etiket gönderme.
2. [Dış RC paketini](rc-kaniti.md) ve güvenilir SHA-256 değerini aynı temiz
   kaynakta değerlendir. Özetin kaynağını ve köken incelemesini
   [teslim kaydına](rc-kanit-devri.md#teslim-kaydı) yaz. [Yerel kabul aracı](../scripts/yayin-yetkisi.py)
   `--sha`, `--etiket`, `--paket` (mutlak yol), `--ozet`, `--acik`
   (açık anahtar dosyası), `--onay` (tam `ETİKET@SHA`) ve `--cikti`
   (yeni, depo dışı dosya) ister. Araç etiket oluşturmaz. Gerçek
   `guvenlik-kapisi.sh --surum-adayi` dış paketi, Clippy'yi, testleri ve
   korukları denetler. Başarılı çıkıştan sonra yönetici denetimi ve
   aynı SHA'nın master push olayındaki `ci`, `tedarik`, `acik-depo`
   sonuçları ile zorunlu altı iş kontrol edilir. Yerel kaynak ve uzak
   master yeniden karşılaştırılır. Günlük çalışma, rc.5 veya yalnız
   manifest özeti kabul sağlamaz.
3. Güven sınırı yerel RC sonucunu onaylayan imzacıdır. Proje sahibi
   yalnız bu iş için yetkilendirdiği Ed25519 açık anahtarını
   `ZEE_RC_ACIK_ANAHTAR` Actions depo değişkenine kaydeder. Biçim
   `ssh-ed25519` ve tek boşluktan sonra açıklamasız Base64 değeridir.
   Özel anahtar yerel imza aracısında kalır. Paket yayıncı anahtarı
   bu görevde kullanılmaz. [İmzacı kaydını](rc-imzacilari-v1.json)
   yalnız sonuna olay ekleyerek güncelle. Her olayda birden başlayan
   ardışık `sira`, `islem`, UTC saniye biçiminde `zaman` ve açık anahtarın
   `ssh-keygen -lf` ile doğrulanmış `SHA256:…` biçiminde `parmak_izi`
   alanı bulunur. Zamanlar artar ve gelecekte olamaz. İlk kayıt
   `etkinlestir` olmalıdır. CI geçmişi Git tabanıyla karşılaştırır.

   **İptal veya rotasyon.** Devam eden işleri durdur, depo değişkenini
   kaldır ve ilgili anahtarı yerel imza aracısından çıkar. Etkin iz için
   `iptal` ekle. Rotasyonda farklı, daha önce kullanılmamış iz için
   `etkinlestir` ekle. Değişikliği inceleyip master'a birleştir. Yeni
   anahtarın depo değişkenini bağımsız doğruladıktan sonra güncelle.
   İptal edilmiş iz yeniden kullanılamaz. Kuyruğa alınmış iş eski değişkeni
   görebildiğinden yalnız değişkeni silmeye güvenme. Her aşamada canlı
   master ve imzacı geçmişi tekrar karşılaştırılır. İptal veya değişiklik
   önceki kabulü durdurur. Yeni kaynak için RC dahil bütün kabulleri yenile.

   Anahtar ve işletim ortamı sahibi tarafından
   doğrulanmadan etiket bekler. İmza güvenilen imzacının beyanını doğrular.
   Uzaktaki işin yerel kapıyı yeniden çalıştırdığı anlamına gelmez.
4. Yerel aracın çıktısı açıklamalı etiketin tam mesajıdır. Ayrı imza
   alanı `zee-rc-etiket-v2` etkinleştirme kaydını, master kabul özetini, kaynağı, Git ağacını, etiket, depo, RC manifest
   özeti, CI çalışma ve deneme numaraları ile açık sahip kararını bağlar.
   Gerçek RC paketi GitHub'a yüklenmez. Proje sahibi yalnız imzalı
   makbuzu inceledikten ve izin verdikten sonra etiketi gönderebilir.
   Yeni etiket olayı, yetkili hesap, yerel ve uzak nesne, imza, CI ve
   korumalar uyuşmazsa işlem durur. Değişen kaynak için süreç baştan yürür.
5. Etiket çalışmasındaki `zee-koruma` kararına
   `ETIKET RUN_ID ETİKET SHA RC_SHA` yaz. Son değer, etiket mesajındaki
   kanonik JSON zarfının son satır sonu hariç SHA-256 değeridir. İmzalı
   zarfı ve kaynağı inceledikten sonra verilen bu izin üretime özgüdür.

## Paket ve üç sistem raporu

`paketle` imzaları ve prova kayıtlarını denetler. 90 günlük
`kabul-<run_id>-<run_attempt>` artefaktında `kume.json`, özgün girdiler,
tatbikat kayıtları ve `yayin/` altındaki üç arşiv ile dış özet listesi
bulunur. Üzerine yazma kapalıdır. `kume.json` ham SHA-256 değeri iş
özetinde görünür. Dosya, RC yetki zarfının özetini, kaynak SHA'sını,
ağacı, etiketi, çalışmayı, denemeyi ve üç arşivin SHA-256 değerini
taşır. Bir etiketten yalnız bir küme üretilir. Üretim yalnız işler iptal
edildiyse ve `paketle` hiç başlamadıysa yinelenir ([K-519](#kesinti-saklama-ve-yeniden-kabul)). Açık depodaki Actions
artefaktları [okuma erişimi bulunan kullanıcılara açıktır](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts).
Gizli veri, özel anahtar veya kişisel kayıt ekleme.

1. [P29 sistem denemelerini](derleme-ve-bagimliliklar.md#p29-sistem-denemeleri)
   fiziksel veya sanal makinelerde yap. Her sistem için yalnız hedefin
   özgün arşivini ve `ZEE-PAKETLERI.sha256` dosyasını ayrı dizine al.
   [Arşiv okuyucu](../scripts/p29-arsiv.py) bu dizin, etiket, SHA,
   platform adı ve yeni hedef dizini ister. Platform adları
   `linux-x86_64`, `macos-arm64` ve `windows-x86_64` değerleridir.
2. [Sistem denetleyicisine](../scripts/p29-cihaz.py) doğru sistem seçeneği,
   açılmış dizin, doğrulanmış SHA, güvenilir OpenSSL yolu ve yeni raporla
   birlikte `--kume` için özgün `kume.json`, `--arsiv` için ilgili
   `.tar.gz` dosyasını ver. Windows'ta arşiv okuyucu normal dosyalar
   üretir. Denemeden önce açılmış paketi salt okunur ortama taşı
   veya iki kaynak ikilisinin ReadOnly özniteliğini etkinleştir.
   İkisi de salt okunur kalmalıdır. Başta ve sonda arşiv içeriğiyle karşılaştırılır.
   Eski tekil cihaz raporu, Windows Server veya CI provası yeterli olmaz.
3. Proje sahibi aynı etiket üzerinden [P29 teslimini](../.github/workflows/p29-teslim.yml)
   başlatır. `uretim` çalışmayı, `deneme` kümeyi üreten denemeyi belirtir. `raporlar` üç
   platform adını ilgili rapor nesnesine eşleyen tek JSON nesnesidir.
   Teslim yeniden denetimden sonra tek bir `raporlar.json` saklar. Hata
   varsa yeni teslim yapılır. Teslimin kendi çalışma numarasını, küme
   özetini ve rapor özetini kaydet. Bu işin yayın yetkisi yoktur.

## Son onay ve yayın

Proje sahibi özgün etiket çalışmasının bekleyen `zee-kararli` incelemesinde
tek satır kullanır. Aşağıdaki yerler doğrulanmış değerlerle doldurulur.
`UTC` sahibi tarafından beyan edilen karar zamanıdır. Biçimi
`YYYY-MM-DDTHH:MM:SSZ` olur. [GitHub onay geçmişinde](https://docs.github.com/en/rest/actions/workflow-runs#get-the-review-history-for-a-workflow-run)
kullanıcı, ortam, karar ve açıklama bulunur. API ayrı bir karar zamanı
sağlamaz. Son karar en çok bir saat geçerlidir. Süreyi aşmış, gelecekteki,
teslimden önceki, başka hesaba ait veya yinelenen karar kabul edilmez.

```text
YAYIN 1 UTC SHA KÜME KABUL_ID KABUL_SHA P29 TESLİM_ID P29_ID P29_SHA RAPOR_SHA
```

- `SHA` tam Git commit, `KÜME` kanonik `kume.json` SHA-256 değeridir.
- `KABUL_ID` ve `KABUL_SHA` özgün Actions ZIP'inin ID ve SHA-256 değeridir.
- `TESLİM_ID` P29 çalışması, `P29_ID` ve `P29_SHA` onun ZIP kimliği ve
  özeti, `RAPOR_SHA` ise kanonik `raporlar.json` özetidir. Özetler
  ön eksiz 64 küçük onaltılık hanedir. İki işin özetlerini ve
  [Actions kayıtlarını](https://docs.github.com/en/rest/actions/artifacts)
  karşılaştır. Üç ölçümün zamanı kümenin oluşumuyla P29 teslimi arasında
  olmalıdır. P29 işinin kendi onayı veya test sonucu yayın izni sağlamaz.
- Yalnız `vX.Y.Z-rc.N` ön sürümünde `P29` ile başlayan tüm bölüm yerine
  tek `ON-SURUM` sözcüğü kullanılır. Bu karar kararlı yayında geçmez.

[Yayın denetleyicisi](../scripts/yayin-kabul.py) çalışma kökenini,
onayları, depoyu, etiket nesnesini, RC imzasını, master'ı, dosyaları
ve raporları tekrar doğrular. Yazma izni yalnız `yayinla` işindedir.
Koruma uygulamasını kullanan iki ayrı kontrol adımının sonucu beş
dakikayla, ilgili aşamayla, doğrulanan verilerle ve son aşamada uzak
makbuzla sınırlıdır. Yükleme adımları yalnız işin GitHub erişimini alır.
Kurulum belirteci iş sonunda iptal edilir.

Önce gizli taslağa yalnız eksik dosyalar yüklenir. Her ad, boyut, GitHub
özeti ve geri indirilen bayt karşılaştırılır. Makbuz hazırlandıktan sonra
ayrı kontrol yapılır. Son adım yeni varlık ekleyemez. Yalnız aynı eksiksiz
taslak görünür yapılır. [Değişmezlik](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases),
etiket ve içerik tekrar okunmadan başarı kaydedilmez.

## Kesinti, saklama ve yeniden kabul

**Paketlemeden önceki kesinti (K-519).** GitHub makine vermediği için iptal
edilen üretimde aynı çalışmada "Re-run failed jobs" seçilir; "Re-run all
jobs" seçilmez, çünkü etiket yetkisi yinelenemez. En fazla beş deneme
yapılır. Herhangi bir iş başarısız olduysa veya süresi dolduysa yineleme
reddedilir: nedeni giderilir, yeni kaynak ve yeni etiketle baştan başlanır.
`kabul-<run_id>-<deneme>` artefaktı oluştuktan sonra üretim yinelenemez.
Kararlar kümeyi üreten denemeden sayılır; üretim ikinci denemede bitse de
ilk yayın kararı `YAYIN 1` olur.

**Yinelenen denemede onaylar (K-521).** GitHub yeniden çalıştırılan denemede
önceki denemelerin ortam onaylarını göstermez. `v1.0.3` bu yüzden paketlenemedi.
Etiket iznini yalnız ilk denemedeki `yetki` işi GitHub'dan okur ve iş çıktısına
yazar. Sonraki işler bu kaydı taşır. Onay görünüyorsa kayıtla birebir aynı
olmalıdır. İlk denemede onay görünmüyorsa iş durur.

1. Etiket çalışmaları ve toparlama aynı [depo kilidini](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)
   paylaşır. Etkin iş otomatik iptal edilmez. Bekleyen bir işin yerini
   yenisi alabilir. P29 teslimi ayrı etiket kilidinde salt okunur çalışır.
   Sistemin dışından elle değişiklik yapma. Yönetici müdahalesi ile son
   GitHub yazısı arasında atomik işlem yoktur.
2. Ağ veya yanıt kaybında dur. Hazırlık adımının özetinde makbuzun
   SHA-256 değeri bulunur. Bu değer tek başına görünürlüğü ispatlamaz.
   Son yazma yanıtı kaybolduysa beşinci adımdaki salt okunur denetimi
   bu değerle yap. İlk olarak yayın, taslak ve varlıkları
   incele. Aynı tamamlanmış değişmez yayın doğrulanırsa tekrar yazma.
   Yabancı taslak, çift kayıt, `starter`, eksik geçmiş, ek dosya, değişen
   bayt veya okunamayan bilgi engeldir. Otomatik silme, düzeltme, geçersiz
   kararı değiştirme veya üzerine yazma yoktur.
3. **`yayinla` yinelenmez (K-521).** Yayın kararı, kümeyi üreten denemede
   tek `YAYIN 1` onayıyla verilir. Önceki yayın denemesinin kararı GitHub'dan
   okunamadığı için `TOPARLA` zinciri doğrulanamaz ve kapalıdır. Yayın işi
   başarısız olursa yeni kaynak ve yeni etiketle baştan başlanır. Taslak
   oluştuysa 2. maddedeki salt okunur denetimle durum kaydedilir; silme yok.
   Yinelenebilir yayın, önceki kararı değişmez bir kayda bağlayan ayrı bir
   tasarım ve canlı prova ister (açık iş).
4. Kabul ve P29 ZIP'leri en çok 90 gün saklanır. Gerçek bitiş
   `expires_at` ile sınırlıdır. İş özeti, ham ZIP'ler ve özetleri süre
   dolmadan sahip tarafından kayıt altına alınır. Harici kopya yayın
   girdisi olamaz. Çalışma, kaynak, anahtar, onay veya artefakt kaybında
   ve süre aşımında eski etiketi yeniden kullanma. Yeni kaynak ve yeni
   etiket için ilk aşamadan başla. Gerçek RC, ilk üretim, üç P29 raporu
   ve ayrı sahip onaylarının tamamını yenile.
5. Kalıcı `ZEE-MAKBUZ-N.json` dosyası önceki makbuzları, dört dosyanın
   kimlik ve özetlerini, Git kaynağını, RC imzacısını, master kabul
   özetini, kararlı yayında üç P29 raporunu ve karar zincirini içerir.
   Son makbuzun SHA-256 değeri ve yayın ID'sini iş özetinden bağımsız bir
   kayda geçir. [Salt okunur doğrulama](../scripts/yayin-islemi.py)
   için `python3 -I -B scripts/yayin-islemi.py --yayin-id ID --makbuz-sha256 OZET`
   çalıştır. Bu denetim dışarıda saklanan özete güvenir. Süreli Actions
   kayıtlarına ihtiyaç duymadan etiketi, o tarihteki RC imzasını,
   dosyaları ve görünür değişmez yayını doğrular. Eski bir imzacıya
   yeni yetki vermez.

[ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md) ve
[sürüm günü sırası](surum-runbook.md) birlikte uygulanır.
