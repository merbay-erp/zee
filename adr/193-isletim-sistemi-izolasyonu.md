# ADR-193 — İşletim sistemi izolasyonu: süreç içi sandbox ertelendi, dağıtım katmanı uyumu korunur

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-465, K-483, GB-217, [ADR-031](031-merkezi-yetkinlik-ve-outbound-istemci.md)
  (yetkinlik), [ADR-162](162-adli-dinleyici-devri-ve-hizmet-bildirimi.md)
  (hizmet profili ölçümü), K-376, K-440, ADR-059

## Bağlam

Zee programının dış dünyaya erişimi iki katmanda sınırlanır:

1. **Dil katmanı (var).** `proje.dil` yetkinlikleri ve ağ hedefleri her
   çağrıda çalışma zamanında denetlenir (ADR-031). Bu, programın *istediği*
   işlemi sınırlar.
2. **İşletim sistemi katmanı (dilin dışında).** Çalışma zamanının kendisinde
   bir hata (bellek güvenliği, bağımlılık açığı, yetkinlik denetimini atlayan
   kusur) dil katmanını geçersiz kılar. Buna karşı tek savunma çekirdeğin
   uyguladığı sınırdır.

Bugün çalışma zamanı kendi sürecine çekirdek düzeyi sandbox kurmaz: seccomp,
Landlock, macOS sandbox profili ya da Windows AppContainer/iş nesnesi
çağrısı yoktur. Yaptığı tek kendi kendini sınırlama, anahtar taşıyan süreçte
çekirdek dökümünü kapatmaktır (K-440). İkinci katmanı bugün dağıtım kurar:
gerçek ürünler systemd birimlerinde `SystemCallFilter`, `ProtectSystem` ve
benzeri yönergelerle çalışır; çalışma zamanı bu profillerde ölmemek için
uyarlanmıştır (K-376: sahip aynıyken `fchown` çağrılmaz).

Soru: çalışma zamanı kendi sandbox'ını kurmalı mı?

## Karar

1. **Süreç içi sandbox V1'de yoktur.** Çalışma zamanı seccomp, Landlock,
   macOS sandbox ya da Windows AppContainer kurmaz. Bu bir eksik olarak
   kayıtlıdır, güvenlik sözü olarak verilmez.
2. **İşletim sistemi izolasyonu dağıtımın sorumluluğudur.** Belgelenen yol
   systemd hizmet sertleştirmesidir.
3. **Çalışma zamanı sıkı hizmet profiliyle uyumlu kalır.** Ayrıcalıklı
   sistem çağrılarını yasaklayan profilde (`SystemCallFilter=@system-service`
   ardından `SystemCallFilter=~@privileged @resources`) olağan yol öldürülmez.
   Bu uyumu bozan
   değişiklik hatadır ve regresyon vakasıyla düzeltilir.
4. **Yeniden açma koşulu.** Süreç içi sandbox ancak şu üçü birlikte varsa
   RFC ile gündeme gelir: gerçek bir üründe systemd'nin karşılayamadığı
   ihtiyaç, yetkinlik bildiriminden sistem çağrısı kümesine exact eşleme
   tasarımı, üç Tier-1 platformda davranışın nasıl denetleneceği.

## Elenen seçenekler

| Seçenek | Neden elendi |
|---|---|
| seccomp-bpf süzgeci (Linux) | İzin listesi libc, TLS sağlayıcısı ve çözümleyici sürümüyle değişir; yanlış liste üretimde SIGSYS demektir (K-376 bunu bir kez yaşattı). Yalnız Linux. |
| Landlock (Linux) | Çekirdek sürümüne göre kademeli yetenek; dosya yetkinliği yol tabanlı değil işlem tabanlı olduğundan eşleme tasarımı yok. Yalnız Linux. |
| macOS sandbox profili | Destekli genel API yok (`sandbox_init` kullanımdan kalkmış); App Sandbox imzalı paket ister. |
| Windows AppContainer / iş nesnesi | Ayrı kurulum ve ACL modeli; öteki platformlarla ortak bir eşleme yok. |
| Yetkinlikten otomatik sandbox türetmek | En çekici seçenek, ama platform başına farklı güç verir; "yetkinlik = çekirdek sınırı" sözü üç platformda tutulamaz. |

Ortak gerekçe: çekirdek dondurulmuştur (ADR-059) ve bu iş için gerçek ürün
ihtiyacı kayıtlı değildir; ürünler ihtiyacı systemd ile karşılıyor.

## Sonuçlar

- Tehdit modeli açık kalır: çalışma zamanında kod yürütme elde eden
  saldırgan, dağıtım profili yoksa sürecin kullanıcısının bütün haklarına
  sahiptir. Sertleştirilmemiş dağıtım bu riski taşır.
- macOS ve Windows'ta belgelenmiş bir işletim sistemi izolasyon yolu
  yoktur; bu platformlar geliştirme ve küçük kurulum içindir.
- [Dağıtım rehberi](../docs/adli-dinleyici-devri.md) web ve bağlantı
  hizmetleri için aynı sıkı profili tanımlar. K-483 ile proje dizininde
  yalnız `.zee` yazılabilir. Ürünlerin ek veri dizinleri ile özel birim
  ayarları bu profilin kapsamı dışında kalır.

## Kanıt

Çalışma zamanı tarafındaki üç denetim korunur.

- `mimari_sinir_testi::unsafe_envanteri_kaynakla_birebirdir`: sandbox
  çağrısı (birinci karar) envantere girmeden eklenemez;
- `kalici_dosya` sahiplik birim testleri: sahip aynıyken sahiplik çağrısı
  yapılmaz (K-376);
- `dosya_yaniti_testi` içindeki K-440 çekirdek dökümü sınırı.

### K-483 dağıtım deneyi (14 Aralık 2026)

[Önceki Ubuntu koşusu](https://github.com/merbay-erp/zee/actions/runs/49354235199)
`7e5da7ba19200bb231de23cb75dca522db0c7485` üzerinde gerçek systemd
255.4 ile çalıştı. HTTP 200, bağlantı hizmeti, iki olumsuz dinleyici
deneyi ve temiz kapanış geçti. [Linux artefaktının](https://github.com/merbay-erp/zee/actions/runs/49354235199/artifacts/16795010148)
SHA-256 özeti `0d44295f3502587137041e643e241e40e5df45b2b44f416cc6b99703f727e532`.
Bu sürümde proje kökü de yazılabiliyordu.

K-483 ile Ubuntu 24.04 işinde
[şablon ve rapor testleri](../scripts/tests/systemd-siki-profil-test.py)
ile [gerçek hizmet deneyi](../scripts/systemd-adli-soket-olcumu.py)
birlikte zorunludur. Her iki hizmetle de kaynak dizininde yazma reddi,
`.zee` içine yazma, ana sürecin ayrıcalıksız kimliği, boş capability
kümeleri, `NoNewPrivs` ve etkin seccomp süzgeci aranır.

[Ubuntu işi](https://github.com/merbay-erp/zee/actions/runs/49371233272/job/151944299136)
`0102f0761118e25b9cc770623aa21d6301bc0343` üzerinde
`systemd 255 (255.4-1ubuntu8.19)` ile geçti. Web ve bağlantı hizmetlerinde
proje köküne yazma `EROFS` ile reddedildi, `.zee` içine yazma başarılıydı.
Her ana süreçte dört kullanıcı kimliği aynı ve sıfırdan farklıydı.
Beş capability kümesi de boştu. İki süreçte de `NoNewPrivs=1`,
`Seccomp=2` ve `Seccomp_filters=22` görüldü. İki olumsuz dinleyici
deneyi de geçti. Filtre sayısı bu koşunun gözlemidir.

| Kayıt | SHA-256 |
|---|---|
| [Linux arşivi](https://github.com/merbay-erp/zee/actions/runs/49371233272/artifacts/16799398742) | `93761df434805d1a7b237bbc8811ac2a2ef3f92d534e34633918efc13e5af752` |
| `k376-systemd/systemd-adli-soket-olcumu.json` | `7bea1bbe3de7c043f75892e94e62f73d206c7d8b2df6da92444989237b64a0d1` |

GB-217 bu iki Linux dağıtım örneği kapsamında kapandı. Süreç içi
yalıtım ertelenmiş durumda. Özel birimler, sertleştirilmemiş dağıtımlar,
macOS ve Windows aynı güvenceden yararlanmaz.
