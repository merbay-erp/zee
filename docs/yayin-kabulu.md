# K-507 · Kararlı yayın kabulü

**Yayın BLOCKED.** GB-230 koruma provası geçti. Etiket oluşturulmadı.
Birleştirme sonrası nihai kaynak, o kaynağın RC kabulü, pakete bağlı
üç sistem kabulü ve sahip kararları bekleniyor.
Bu sayfa bir yayın makbuzu değildir.

Kararlı sürüm için GitHub'da bir etiket göndermek yayın izni vermez.
[İş akışı](../.github/workflows/surum-adayi.yml) onaydan sonra yeni
derleme veya paketleme yapamaz. Denenen arşivlerin baytları korunur.

## Kabul matrisi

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
[Koruma denetimi](../scripts/yayin-koruma.py) bu belirteci yalnız iki
`GET /rulesets/{id}` isteğinde kullanır. Nihai sahip onayından sonra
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
   iki kuralın okunabildiğini doğrula. Bu kip derleme, imza veya yayın yapmaz.
   Başarı doğrulanmadan etiket gönderme.
2. [Dış RC paketini](rc-kaniti.md) ve güvenilir SHA-256 değerini aynı temiz
   kaynakta değerlendir. [Yerel kabul aracı](../scripts/yayin-yetkisi.py)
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
   bu görevde kullanılmaz. Anahtar ve işletim ortamı sahibi tarafından
   doğrulanmadan etiket bekler. İmza güvenilen imzacının beyanını doğrular.
   Uzaktaki işin yerel kapıyı yeniden çalıştırdığı anlamına gelmez.
4. Yerel aracın çıktısı açıklamalı etiketin tam mesajıdır. Ayrı imza
   alanı `zee-rc-etiket-v1` kaynak, Git ağacı, etiket, depo, RC manifest
   özeti, CI çalışma ve deneme numaraları ile açık sahip kararını bağlar.
   Gerçek RC paketi GitHub'a yüklenmez. Proje sahibi yalnız imzalı
   makbuzu inceledikten ve izin verdikten sonra etiketi gönderebilir.
   Yeni etiket olayı, yetkili hesap, yerel ve uzak nesne, imza, CI ve
   korumalar uyuşmazsa işlem durur. Değişen kaynak için süreç baştan yürür.

## Paket ve üç sistem raporu

`paketle` imzaları ve prova kayıtlarını denetler. 90 günlük
`kabul-<run_id>-<run_attempt>` artefaktında `kume.json`, özgün girdiler,
tatbikat kayıtları ve `yayin/` altındaki üç arşiv ile dış özet listesi
bulunur. Üzerine yazma kapalıdır. `kume.json` ham SHA-256 değeri iş
özetinde görünür. Dosya, RC yetki zarfının özetini, kaynak SHA'sını,
ağacı, etiketi, çalışmayı, denemeyi ve üç arşivin SHA-256 değerini
taşır. Her deneme ayrı değerlendirilir. Açık depodaki Actions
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
   başlatır. `uretim` ve `deneme` özgün çalışmayı belirtir. `raporlar` üç
   platform adını ilgili rapor nesnesine eşleyen tek JSON nesnesidir.
   Teslim yeniden denetimden sonra tek bir `raporlar.json` saklar. Hata
   varsa yeni teslim yapılır. Teslimin kendi çalışma numarasını, küme
   özetini ve rapor özetini kaydet. Bu işin yayın yetkisi yoktur.

## Son onay ve aynı baytların yüklenmesi

Sahip, üç rapordaki sistem, temiz ortam, ikili, imza, sürüm ve kaldırma
sonuçlarını inceleyerek **özgün etiket çalışmasının** bekleyen
`zee-kararli` dağıtımını değerlendirir. Olumlu kararın açıklama biçimi
`P29 <küme SHA-256> <teslim çalışma numarası> <raporlar SHA-256>` olur.
Köşeli yer tutucular yerine doğrulanan değerler yazılır. Açıklama
boşsa, başka hesaba veya başka kümeye aitse yayın durur. Etiket öncesi
izin bu onay yerine geçmez. Kararlı olmayan `vX.Y.Z-rc.N` için ortam
kararı `ON-SURUM <küme SHA-256>` biçimindedir. Bu yol yalnız ön sürüm
işaretli yayın yapar ve kararlı P29 kabulü sağlamaz.

[Yayın işi](../scripts/yayin-kabul.py) teslim çalışmasının depo, sahip,
iş akışı, etiket, kaynak ve başarı bilgilerini inceler. Üç raporu ve
imzalı arşivleri tekrar doğrular. Yalnız bu iş `contents: write` ister.
Etiket, kaynak veya kurallardaki değişiklikte yayın durur. Eksik API
yanıtı da engeldir. Gizlenen istisnalar boş liste sayılmaz. Yönetici
denetimi iş akışındaki denetimin yerine geçmez.

## Sınama

P0-06 için [yetki](../scripts/tests/yayin-yetkisi-test.py),
[koruma](../scripts/tests/yayin-koruma-test.py),
[cihaz](../scripts/tests/p29-cihaz-test.py) ve
[son denetim](../scripts/tests/yayin-kabul-test.py) testleri yalıtılmış
örneklerle çalışır. CI'ın bu testleri geçmesi gerçek onay sağlamaz.
P0-07 kapsamında [ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)
ve [sürüm günü sırası](surum-runbook.md) birlikte uygulanır.

## K-507 · P1 yayın yaşam döngüsü incelemesi

16 Aralık 2026 · Açık konular, yayını güvenle durdurma ve sürdürme
üzerindeki etkilerine göre sıralandı. Bu değerlendirme kabul koşullarını
ve K-494, K-499, K-503 kararlarının kapsamını değiştirmez.

| Öncelik | Konu | Mevcut denetim | Açık kalan konu |
|---|---|---|---|
| 1 | RC anahtarının değişimi ve iptali | [Etiket yetkisi](../scripts/yayin-yetkisi.py) tek bir güvenilir Ed25519 açık anahtarını kullanır. | Anahtar geçmişi, iptal zamanı ve değişiklik sırasında bekleyen onayların durumu kayıtlı değil. |
| 2 | Yarım kalan yayın | [Yayın işi](../.github/workflows/surum-adayi.yml) yükleme öncesinde kümeyi doğrular. | Yükleme kesilirse GitHub'da hangi dosyaların kaldığını ve işlemin nereden sürdürülebileceğini belirleyen bir adım yok. |
| 3 | Tekrarlanan işlemin sonucu (idempotency) | [Son denetim](../scripts/yayin-kabul.py) çalışma ve deneme numaralarını eşleştirir. Önceki kümenin onayı yeni denemede geçmez. | Yanıt alınamadığında aynı etiket ve aynı baytlarla tamamlanmış bir yayını tanıyıp başarıyı doğrulayan bir yol yok. |
| 4 | Eşzamanlı çalışmalar | [P29 teslimi](../.github/workflows/p29-teslim.yml) ayrı çalışma kimliği taşır. Sahip onayı tek teslimi seçer. | Aynı etikete ait çalışmaları sıraya alan bir `concurrency` tanımı yok. |
| 5 | Artefakt süresinin dolması | [Küme](../.github/workflows/surum-adayi.yml) ve [raporlar](../.github/workflows/p29-teslim.yml) ayrı ayrı 90 gün saklanır. Eksik indirme yayını durdurur. | Süre dolmadan kalıcı arşivleme ve süre dolunca kabulü yeniden başlatma adımları tanımlı değil. |
| 6 | Kalıcı nihai yayın makbuzu | İş `gh release create` ile biter. [Sürüm günü kaydı](surum-runbook.md) operatöre aittir. | Yüklenen dosyaların özetlerini geri okuyup yayın kimliği, kaynak, RC, küme ve P29 ile birleştiren kalıcı makbuz yok. |
| 7 | Sahip onayının izi | [Onay denetimi](../scripts/yayin-kabul.py) ortamda tek sahip onayı arar. Kararı küme özeti, teslim numarası ve rapor özetiyle eşleştirir. | Onaylayan, karar zamanı ve özgün karar kaydı kalıcı yayın kaydına otomatik aktarılmıyor. |
