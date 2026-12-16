# K-508 · PR #223 birleşmesinin bağımsız denetimi

**16 Aralık 2026.** [PR #223](https://github.com/merbay-erp/zee/pull/223)
için koşullu birleştirme ve ardından yalnız master koruma provası
onaylandı. Kararlı etiket ve yayın için **NO-GO** devam ediyor.

## Birleştirme öncesi fark

| Nesne | Tam Git kimliği |
|---|---|
| [Canlı koruma provası](https://github.com/merbay-erp/zee/actions/runs/49747716193/job/153251285479) | `3ca63d461beba5bace6eb25e8917d0de63a974e9` |
| Son PR ucu, ikinci ebeveyn | `8cd817d55520f918a2b184719bb76357ff0cf3b8` |
| Önceki master, ilk ebeveyn | `82c153d94860d9acc590c3811b459967f8cd24ac` |
| [Birleşme](https://github.com/merbay-erp/zee/commit/b652b1784fecc26b998fcc5a71dac0d9e8d7b7c6) | `b652b1784fecc26b998fcc5a71dac0d9e8d7b7c6` |
| Son PR ucu ve birleşmenin ortak Git ağacı | `9300329d92a0d878a3d5f3b0ee83bc8c563397ce` |

[İki uç arasındaki fark](https://github.com/merbay-erp/zee/compare/3ca63d461beba5bace6eb25e8917d0de63a974e9...8cd817d55520f918a2b184719bb76357ff0cf3b8)
yedi Markdown dosyası ve `docs/guvenlik-bulgulari-v1.tsv` ile sınırlı.
TSV, çalışan güvenlik testinin girdisidir. GB-230 satırına doğrulama
kanıtı eklendi ve durumu `acik` değerinden `kapali` değerine geçti.
Önem derecesi orta kaldı. Eşik, muafiyet, politika, çalıştırılabilir
kod, iş akışı veya yayın mekanizması değişmedi.

```sh
a=3ca63d461beba5bace6eb25e8917d0de63a974e9
b=8cd817d55520f918a2b184719bb76357ff0cf3b8
git diff --name-status "$a" "$b"
git diff --binary --full-index "$a" "$b" | shasum -a 256
for kaynak in "$a" "$b"
do
  git ls-tree -rz "$kaynak" -- .github compiler scripts adr rfcs spec | shasum -a 256
done
```

Farkın SHA-256 değeri
`6902e718489c970253a8e79a75006ef8bbfc197eafe31a7d7941924689763438`.
Her iki kapsamın 1.311 Git girdisi için aynı SHA-256 elde edildi.
`dff6fbfc745b87f0ffc91aada4b1f8a873832bf1614484ba17a8d908a112d913`.

## Uygulama ve kimlik bilgileri

Birleşme öncesi GitHub uygulaması, kurulum ve ortam kayıtları incelendi.
`zee-yayin-koruma` kurulumu `193558021` yalnız `merbay-erp/zee` içindir.
Metadata okuma ve Administration yazma izni var. İkincisi depo
ayarlarını değiştirebilir. Contents veya yayın yazma yetkisi yok.
Webhook kapalı, istemci sırrı yok. Bir etkin özel anahtar var.
İlk anahtar iptal edildi ve yerel indirme kaldırıldı. Depo veya kullanıcı
belirtecine geçiş yolu yok. Uygulama anahtarının saklandığı iki ortamda
tek yetkili inceleyici `merbay-erp`, yönetici atlaması kapalı.
`zee-kararli` yalnız `v*` etiketlerine, `zee-koruma` ayrıca `master`
dalına açık. PR dalının geçici izni kaldırıldı.

Birleşme öncesi 12 kontrol geçti. GitHub 16 Aralık 2026 08:43:59 UTC'de
beklenen son PR ucunu birleştirdi. [Master provasında](https://github.com/merbay-erp/zee/actions/runs/49756291908/job/153279840174)
sahibin yalnız bu çalışmaya verdiği karar iletildi. İki kuralın
`bypass_actors` listeleri doğrulandı. Her iki provada da iş sonunda
kurulum belirtecinin iptali kayda geçti. Üretim, kurulum, bellek,
paketleme ve yayın atlandı. Bu denetim K-508'de eklenen değişmezlik
kontrolünü içermiyordu. Ayrı yönetici GET sorgusunda
`enabled=false` ve `enforced_by_owner=false` okundu. Ayar değiştirilmedi.

## Birleşme sonrası zorunlu kontroller

[Ürün gizliliği](https://github.com/merbay-erp/zee/actions/runs/49756251454)
ve [tedarik](https://github.com/merbay-erp/zee/actions/runs/49756251457)
işleri geçti. [Platform denemesindeki macOS işi](https://github.com/merbay-erp/zee/actions/runs/49756251574/job/153279691940)
ARM64 kapasitesi nedeniyle 15 dakika içinde koşucu alamadı. GitHub işi
ilk testten önce iptal etti. Windows ve Linux geçti. Aynı kaynağın
üç ZIP'i indirilip boyut ve SHA-256 değerleri karşılaştırıldı.
[İlk denemenin kayıtları](incelemeler/k508/49756251574-1.json)
yalnız geçmişe aittir. Üç platformun birlikte doğrulanması için
[aynı çalışma](https://github.com/merbay-erp/zee/actions/runs/49756251574)
aynı SHA'da yeniden başlatıldı.

## Altı iş ve dört ZIP doğrulandı

| Akış | Deneme | Zorunlu iş | Sonuç |
|---|---|---|---|
| acik-depo | 1 | [urun-gizliligi · 153279691189](https://github.com/merbay-erp/zee/actions/runs/49756251454/job/153279691189) | Geçti |
| ci | 2 | [test (macos-latest) · 153291038509](https://github.com/merbay-erp/zee/actions/runs/49756251574/job/153291038509) | Geçti |
| ci | 2 | [test (ubuntu-24.04) · 153291038408](https://github.com/merbay-erp/zee/actions/runs/49756251574/job/153291038408) | Geçti |
| ci | 2 | [test (windows-latest) · 153291037859](https://github.com/merbay-erp/zee/actions/runs/49756251574/job/153291037859) | Geçti |
| tedarik | 1 | [rust-bagimliliklari · 153279691412](https://github.com/merbay-erp/zee/actions/runs/49756251457/job/153279691412) | Geçti |
| tedarik | 1 | [sir-taramasi · 153279691858](https://github.com/merbay-erp/zee/actions/runs/49756251457/job/153279691858) | Geçti |

Her ZIP doğrudan GitHub API üzerinden indirildi. Dosya boyutu ve SHA-256
ile birlikte faz raporlarının sonucu ve performans raporunun kaynak,
çalışma, deneme ve temiz ağaç kayıtları doğrulandı.

| Artefakt | ID | Bayt | SHA-256 |
|---|---|---|---|
| `faz-test-matrisi-macos-latest` | 16981107089 | 7240 | `9ee01cb938f67e31eccaa4fd67d43468313516400376b8e0f781805816ee5a83` |
| `faz-test-matrisi-ubuntu-24.04` | 16980338825 | 16098 | `0612718159a892f78351e310a6baee13677fe528014ca6d0b58ab1d40b39cfec` |
| `faz-test-matrisi-windows-latest` | 16980897721 | 6713 | `ae61dee31c5d3ce459beb0449bd7042070e079b2bacaff993dfa34b89969154e` |
| `performans-b652b1784fecc26b998fcc5a71dac0d9e8d7b7c6` | 16981117629 | 6441 | `286d43dd84f93712ac502209ab24d44ff38a64c98b30c99e9b83c1f0c2dae04e` |

[Makine kaydı](incelemeler/k508/master-223.json) bütün kimlik ve süreleri içerir.
Kanonik beyanın SHA-256 değeri
`2095531fb365347e3e7492cc502caca068f9c96f27837a76d8348fbcdabdc5ea`.

Bu gözlem, K-508 çalışmaları sürerken değiştirilmeyen Git nesnelerinden
alındı. `temiz=false` mevcut çalışma dizininde K-508 değişiklikleri olduğunu
belirtir. Yerel RC imza kapısı yalnız temiz checkout kabul eder.
Bu rapor bir RC imza izni vermez.

```sh
python3 -I -B scripts/master-kabul.py --git-nesnesi \
  --sha b652b1784fecc26b998fcc5a71dac0d9e8d7b7c6 --pr 223 --prova 49756291908
```

Yerel K-508 sınamasında 13 Python dosyasında 180 test geçti.
Faz matrisinde 22 fazın tamamı geçti. 1.871 vaka başarılı, 37 vaka
atlandı, başarısız vaka yok. Negatif ve kesinti sınamaları bellek
içindedir. Canlı GitHub yayını veya taslağı üretilmedi.

CI çıktıları dış RC kabulü veya yayın paketleri olarak kullanılamaz.
K-508 birleştiğinde [kabul sırası](yayin-kabulu.md) yeni kaynak
kimliği için baştan uygulanır.
