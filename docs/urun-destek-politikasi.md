# Ürün desteği — sınırlı pilot

14 Ekim 2026 kullanıcı kararı; K-224. Zee V1 öncesindedir. Destek modeli
**sınırlı pilot** olarak seçildi: kayıtlı ürünün doğrulanmış kullanımını,
güvenlik düzeltmelerini ve mevcut uyumluluk sözünü izler. Kod 19 Ekim 2026'dan
beri MIT lisanslıdır ([ADR-154](../adr/154-mit-lisansi.md)); LTS süresi, altı haftalık yayın takvimi veya genel
üretim SLA'sı ilan edilmedi.

## Destek kapsamı

| Hat | Pilot kapsamı | Sınır |
|---|---|---|
| `1.0.0-dev` (son aday [v1.0.0-rc.5](surumler.md)) | Kabul edilen exact commit ve kayıtlı ürün/proje fixture'ı | Aynı sürüm yazısını taşıyan başka commit aynı ikili/kabul değildir. |
| Önceki `v0.x` etiketleri | Tarihsel kaynak ve göç karşılaştırması | Sürekli yama veya LTS desteği ilan edilmedi. |
| `1.0.0` hazırlığı | Etiketsiz `beta` derlemesi. Mevcut pilot kapsamı korunur. | Kararlı yayın tarihi ve destek süresi henüz yok. |

Pilot kabul kaydı exact compiler SHA'sını, ürün pini/anonim provenance'ı,
platformu, çalışma kipini, olumlu/olumsuz testleri ve açık sınırları taşır.
Ürün sahibi canlı yükseltme, parola/veri göçü, yedek ve geri dönüş kabulünün
sahibidir. Bir compiler testi canlı ürün yükseltmesi veya fiziksel platform
kabulü yerine geçmez.

Yerel kaynak kabulü, uzak commit durumu, platform runtime, iki temiz klonlu
artefakt ve canlı staging sonuçları ayrı kaydedilir. Görünür CI başarı işareti
okunmamış adım günlüğü/artefakt içeriği veya Windows runtime kanıtı değildir.

## Güvenlik ve uyumlulukla yayın

- Güvenlik bildirimi [SECURITY.md](../SECURITY.md) içindeki özel pilot
  kanalını izler. İlk inceleme hedefi 3 iş günüdür; SLA değildir. Kritik/yüksek
  açık bulgu kapanmadan CI ve sürüm etiketi geçmez.
- Uyumluluk yüzeyi [K-167 politikası](uyumluluk-politikasi.md) ve
  [spec/27](../spec/27-uyumluluk-ve-surumleme.md) ile korunur. Yeni yüzey veya
  kaldırma, sürümlü envanter/deprecation kaydı ve kabul kanıtı ister.
- Core freeze ve [öncelikli backlog](oncelikli-backlog.md) geçerlidir.
  Pilot talebi tek başına yeni grammar veya geniş API gerekçesi değildir;
  gerçek ürün ihtiyacı, minimal reproducer ve test/karar zinciri gerekir.
- Yayımlanan ikili [iki temiz klon](tekrar-uretilebilir-surum.md),
  SBOM/provenance/imza ve [sürüm runbook'u](surum-runbook.md) kapılarını geçer.
  [K-494](kararli-v1-kanitlari.md) yalnız kararlı `v1.0.0` için 10 öğrenci
  ve 5 profesyonelle oturumları ve fiziksel Windows kabulünü yayın
  koşullarından çıkardı. Diğer platform, ürün, güvenlik, fuzz ve Miri
  denetimleri ile yayın onayı gerekir.

## Erişim, lisans ve açık kanıt

Ana kaynak 19 Ekim 2026'dan beri herkese açıktır ve kod MIT lisanslıdır
([LICENSE](../LICENSE), [ADR-154](../adr/154-mit-lisansi.md)). Temiz yeni depoya
yalnız taranmış master ve etiketler taşındı; eski depo gizli arşivdedir ve
eski PR refs/cache nesneleri yeni depoya geçmedi (GB-046 kapalı). Açık deponun
sonraki tarihçe yeniden yazımına ait ref/önbellek teyidi
[K-334](oncelikli-backlog.md) kapsamında açıktır. Güvenlik bildirimi
[SECURITY.md](../SECURITY.md) içindeki özel formla yapılır.

Bağımlılık/font lisansları Zee kaynakları için ayrıca lisans tahsisi sayılmaz;
[marka politikası](marka-politikasi.md) ADR-155 ile yürürlüktedir.

[K-496 platform denemelerinde](urunlesme-p29-cihaz-kabul.md) Windows için
seçilen alt hedef **Windows 10 22H2 x64 masaüstü istemcisidir**. Sanal
makinede de sınanabilir. Bu sürümde kabul henüz açık. Ubuntu 24.04 x86_64
ve macOS 15 arm64 ek CI hedefleridir. Bu iki sistem için asgari sürüm
taahhüdü verilmedi.

## Değişiklik ve bakım

Pilot kapsamı büyütülmeden önce ürün/provenance kaydı, testler, güvenlik ve
uyumluluk etkisi, kabul platformu ve geri dönüş yolu güncellenir. Destek
modeli, lisans veya düzenli yayın takvimi değişirse bu politika aynı değişiklikte
yenilenir; tamamlanmamış vaat tamamlanmış kapasite olarak yazılmaz.
