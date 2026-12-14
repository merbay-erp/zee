# ADR-150 — K-292 native worker fault ve kontrollü resolver-call hazırlığı

- **Durum:** [S3](../docs/urunlesme-s3-kabul-20261015.md) (`66e4149e53451111d153f47283c219079a8d1cab`): iki native worker-loss/stale-gate vakası ile dar yerel kabul; kontrollü Python resolver native DNS iptali veya tam fault kabulü değildir.
P34 genel fault matrisi ile P13 whole-unit crash dar kanıtı ayrılır. Tek owned
native worker SIGKILL olduğunda diğer native worker'ın aynı retained Supervisor
owner'ıyla kapanması, foreign survival ve yeni liveness200 worker'ların eski true
gate'i ödünç alamaması gerçek native iki ayrı vaka olarak istenir.

Üretim lifecycle/native DNS değiştirilmez. Test-only Python resolver dependency
injection yalnız kendi fresh child'ında call noktasında stall oluşturur. DB helper'ın
gerçek timeout/cancel/selector-fault cleanup'ı böyle ölçülür; bu native DNS veya
UDP resolver kabulü değildir. Sistem DNS'inin native iptal sınırı açık kalır;
global resolver, preload, kernel, provider veya platform ayarı değiştirilmez.

[Rehber](../docs/service-fault-wave.md), actual kısa süreç hazırlıkları ve ayrı
native koşucu aynı dilimdedir. Unknown CLI path/argv sızdırmadan reddedilir.
GB-108, faz, backlog, plan ve uyumluluk kayıtları aynı dilimde güncellendi.
Compiler/grammar/API/cache veya soak ölçütü değişmez; full P34 ve live adoption
bu iki native vaka veya controlled stall sayılarıyla tamamlanmış gösterilemez.

## K-296 — deduplikasyonlu state olayı yerine gerçek liveness oracle

S2 release kabulünde worker-loss vakası geçti; stale-gate vakası aynı ready=false
durumunda yeni state olayı beklediği için kırıldı. Supervisor state'i yalnız
readiness değişince yayımlar; üretim davranışı korunur. Native koşucu iki worker'ın
Build kimliği doğrulanmış HTTP200 liveness'ını doğrudan owned Supervisor probe
ile gözler. Startup reddi, hiç ready=true olayı olmaması, eski gate bayt/mtime
değişmezliği ve bütün owned handle kapanışları birlikte zorunlu kalır. Yalnız
test oracle düzeltilmiştir; native DNS veya production lifecycle genişlemez.
S3 temiz native kabulünde iki vaka geçti.

## S3 kanıtı

[İkinci dalga exact S3 kabulü](../docs/urunlesme-s3-kabul-20261015.md) bu kararla ilgili actual kohortu ve açık sınırları kaydeder. C1/P33 retleri ve ürün/insan/platform kapıları bu bağlantıyla kapanmaz.

## K-299 — Kabul hazırlığı ve cleanup sırasında iptal

Üretim worker/Supervisor/lifecycle değişmez. Native kabul Campaign kurucusu child
başlatmaz; prepare ilk H.run/clean_exact öncesi handler kurar ve caller finally
kapsamındadır. Borrowed fixture kurucusu hata verirse yalnız kendi temporary'si
temizlenir. Cleanup iptali H.CANCELLED'i sıfırlamaz ve passed receipt'e dönüşmez;
sentinel ve worker grupları ilk Popen sahipliğiyle kapanır. Dış owner nested
cleanup için yeterli grace ayırır; PID keşfi/adoption yapılmaz.

Üç yeni vaka ile stdlib10 geçti. Kaynak `8178920e03fed782a817d1864b8280fcb80812a3` üzerindeki ayrı
native kampanya: kanonik test-wrapper köküyle temiz C2 üzerinde 2/2 iç vaka geçti. C2 öncesi gate4: 13 adım geçti; tam faz 998/1023 geçti, 0 başarısız, 25 atlanan
GB-111: kapalı; toplu commit öncesi son belge kapısı gerekli; yalnız K-299 kabul koşucusu kapsamı.
[Kayıt](../docs/kabul-kosuculari-yasam-dongusu-20261016.md) actual makbuzları,
önceki başarısız kapıları ve PDF dilimini bağlar. S3 native2 tarihsel kalır;
kontrollü Python testleri native DNS veya tam fault kanıtı olmaz.

## K-479 · DNS yanıtı bekleyen sürecin iptali

[İki yerel deneyde](../docs/urunlesme-k479-yerel-kabul-20261214.md) Zee
DNS istemcisinin MX sorgusu UDP ve TCP üzerinde gözlendi. Yanıt bekleyen
`dil` sürecini başlatan yardımcı, iptal sırasında çocuğunu durdurdu ve
çıkışını topladı. İki vaka da geçti. Bu kanıt, üst sürecin yönettiği
iptalle sınırlıdır. Çalışma zamanının sistem `getaddrinfo` çağrısını
kesebilmesi ve P34'ün diğer kesinti senaryoları açık kalır.
