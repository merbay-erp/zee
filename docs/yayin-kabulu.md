# K-507 · Kararlı yayın kabulü

**Durum BLOCKED.** Etiket oluşturulmadı. Yönetici sorgusu ortam ve etiket kurallarını doğruladı.
Yayın işinin kendi yetkileriyle doğrulama, gerçek RC kabulü, kaynak kararı
ve pakete bağlı üç sistem kabulü henüz bekleniyor.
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

## Etiket öncesi

1. [Koruma denetimi](../scripts/yayin-koruma.py) varsayılan olarak yalnız
   GitHub API'sini okur. Yerel yönetici için `--uygula` eksik ortamı ve
   kuralları kurar. Var olan çelişkili ayarı değiştirmez. Tek inceleyici
   depo sahibi `merbay-erp` (222360662), ortam `zee-kararli`, kapsam yalnız
   `v*` etiketleridir. Sahip kendi başlattığı çalışmayı onaylayabilir.
   Yönetici atlaması kapalıdır. Etiket oluşturma istisnası yalnız yöneticiye
   aittir. Etiket güncellemeye veya silmeye izin verilmez.
   Etiketten önce `surum-adayi` akışının `yalniz_koruma` seçeneğiyle
   aynı okuma yetkilerini doğrula. Bu kip derleme, imza veya yayın yapmaz.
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
yanıtı da engeldir. Özellikle GitHub'ın
[kural istisnalarını saklaması](https://docs.github.com/en/rest/repos/rules#get-a-repository-ruleset)
boş istisna listesi sayılmaz. Yönetici denetimi gerçek işin yetkileriyle
yapılan denetimin yerine geçmez.

## Sınama

P0-06 için [yetki](../scripts/tests/yayin-yetkisi-test.py),
[koruma](../scripts/tests/yayin-koruma-test.py),
[cihaz](../scripts/tests/p29-cihaz-test.py) ve
[son denetim](../scripts/tests/yayin-kabul-test.py) testleri yalıtılmış
örneklerle çalışır. CI'ın bu testleri geçmesi gerçek onay sağlamaz.
P0-07 kapsamında [ADR-156](../adr/156-yayin-kanali-ve-yayinci-anahtari.md)
ve [sürüm günü sırası](surum-runbook.md) birlikte uygulanır.
