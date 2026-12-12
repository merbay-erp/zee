# ADR-193 — İşletim sistemi izolasyonu: süreç içi sandbox ertelendi, dağıtım katmanı uyumu korunur

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-465, GB-217; [ADR-031](031-merkezi-yetkinlik-ve-outbound-istemci.md)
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
   sistem çağrılarını yasaklayan profilde (`SystemCallFilter=@system-service
   ~@privileged @resources`) olağan yol öldürülmez. Bu uyumu bozan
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
- Dağıtım rehberinde tek, sınanmış bir systemd sertleştirme profili
  yayımlamak ayrı iştir (açık).

## Kanıt

Kısmi. Kanıtlanan üç dar noktadır:

- `mimari_sinir_testi::unsafe_envanteri_kaynakla_birebirdir`: sandbox
  çağrısı (birinci karar) envantere girmeden eklenemez;
- `kalici_dosya` sahiplik birim testleri: sahip aynıyken sahiplik çağrısı
  yapılmaz (K-376);
- `dosya_yaniti_testi` içindeki K-440 çekirdek dökümü sınırı.

Sıkı profil altında uçtan uca CI koşusu yoktur; ölçüm ADR-162'de bir kez
gerçek systemd üzerinde yapılmıştır. Güvenlik sınırı GB-217 olarak
kayıtlıdır.
