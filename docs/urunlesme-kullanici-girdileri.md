# Ürünleşme: kullanıcı girdileri ve açık kapılar

15 Ekim 2026 başlayan çalışma. [K-298 dar yerel kabulü](urunlesme-k298-kabul-20261016.md),
[tarihsel S4 kabulü](urunlesme-s4-kabul-20261015.md),
[tarihsel S3 teknik kabulü](urunlesme-s3-kabul-20261015.md) ve
[39 maddelik plan](urunlesme-plan-v1.tsv) için teslim listesi. Bu belge yeni
ürün, yayın veya destek kararı vermez; eksik kanıtı tamamlanmış göstermez.

Beş tam anonim proje 19 Ekim 2026'da hazırlandı ve ölçüldü (P08 kanıtlı).
P29'un [19 Ekim Mac deneyi](urunlesme-p29-macos-fiziksel-20261019.md)
[rc.5 ile tekrarlandı](urunlesme-p29-cihaz-kabul.md). Sınırlı pilot, MIT
ve yayıncı kararı yürürlükte.

**15 Aralık 2026 · [K-494 kararı](kararli-v1-kanitlari.md).** Yalnız
kararlı `v1.0.0` yayını için 10 öğrenci ve 5 profesyonelin oturum
formları ile fiziksel Windows kabul kaydı istenmiyor. İki çalışma
için de başarı kaydı oluşturulmadı.

**15 Aralık 2026 · [K-502 ve K-503](kararli-v1-kanitlari.md).** Asgari
sistemler belirlendi. Yalnız `v1.0.0` yayını için bağımsız güvenlik
ve kriptografi incelemeleri, GB-109 ile GB-131'in kapanışı, ürün ve
sağlayıcı kabulleri önkoşul olmaktan çıktı. Bu alanlar açık risk
olarak izlenir. [K-497 ve K-498](oncelikli-backlog.md) açık kalır.

## Öncelik ve teslim özeti

| Öncelik | Kapı | Kullanıcıdan gereken | Hazır olduğunda yapılacak |
|---|---|---|---|
| Teslim edildi | P08 gerçek ürün korpusu | Mevcut beş paket için yeni girdi gerekmiyor. | Yalnız değişen ürün veya pin için denetim tekrarlanır. |
| Muaf | P27 katılımcı oturumları | Kararlı `v1.0.0` için teslim gerekmiyor. | Araştırma yapılırsa yalnız gerçek ve onamlı sonuçlarla toplam ve alt grup sayımları yapılır. |
| rc.5 ortamı kabul edildi | P29 platform kabulü | Proje sahibi [Windows 10 22H2 x64 deneme kaydını](urunlesme-p29-windows-10-20261215.json) 15 Aralık 2026'da bu sanal makine için kabul etti. | [Sistem denemeleri](urunlesme-p29-cihaz-kabul.md), CI ve nihai paketler kaynak, ikili ve ortam bilgileriyle ayrı doğrulanır. |
| v1.0.0 için muaf | Ürün ve sağlayıcı kabulü (P09–P16, P20–P25 dahil) | Pilot çalışma yapılırsa seçilen ürünün anonim kaynağı, test ortamı ve beklenen davranış gerekir. | İlgili mevcut teknik dilimin gerçek üründeki olumlu/olumsuz kabulü ve geri dönüş sınırı doğrulanır. |
| Yayın aşamasında | P06/P24/P30/P39 | Sabit yayıncı ve GitHub Releases kanalı seçildi. Kararlı paket kabulü açık. | [Sürüm sırası](surum-runbook.md) ve aynı kaynağın kapıları izlenir. |

P08 paketleri ürün uyumluluğu ve ölçüm çalışmaları için kullanılabilir.
[P30 için](yayin-kabulu.md) proje sahibi RC ve CI denetimlerinden
geçen kaynağın etiketlenmesini onaylar. Üç asgari sistemdeki P29
raporlarını inceleyip sınanan imzalı paket kümesi için ayrıca yayın
onayı verir. Kaynak ya da paket değişirse önceki onay kullanılamaz.
[K-504'teki yerel geçişler](kararli-v1-kanitlari.md) yalnız sınanan
beta kaynağını ve rc.5 paketlerini kapsar.

## P08: beş site ve çekirdek teslim kartı

**19 Ekim 2026: teslim edildi ve ölçüldü — [P08 kabulü](urunlesme-p08-kabul-20261019.md).**
Aşağıdaki tablo bir teslim formudur; yer tutucular sonuç veya provenance
sayılmaz. Her ürün için gerçek değerlerle doldurulur. Kaynak ve veriler
anonimleştirilmiş olmalı; müşteri/alan/sunucu kimliği veya canlı sır içermez.
Özgün ürüne ilişkin exact köken bağı özel ürün kaydında korunur.

| Anonim ürün kimliği | Tam paket/kök yolu | Exact ürün commit'i | Compiler pini | Giriş/proje kökü | Beklenen `denetle` ve `dene` sonucu |
|---|---|---|---|---|---|
| site-a | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |
| site-b | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |
| site-c | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |
| site-d | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |
| site-e | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |
| cekirdek | `<mutlak-yerel-yol>` | `<40-haneli-SHA>` | `<exact-SHA/kilit>` | `<paket-içi-kök>` | `<exit/tanı; N/N>` |

Her paket için ek çalışma notu:

| Alan | Doldurulacak değer |
|---|---|
| Kaynak kökeni | `<anonim paket ile exact ürün commit'inin ilişkisi; özel köken kaydının konumu>` |
| Kurulum/üretim adımı | `<gerekli gerçek komut veya yok; üretilen katalog/medya dahil>` |
| Test komutları | `<çalışma diziniyle exact denetle/dene komutu>` |
| Gerekli servis/veri | `<PostgreSQL sürümü, anonim şema/fixture veya yok>` |
| Ortam sözleşmesi | `<değişken adları ve test değerlerinin nasıl sağlandığı; canlı sır yok>` |
| Beklenen sonuç | `<başarı/ret, tanı veya çıktı, gerçek N/N sayısı; bilinen sınırlar>` |
| Ürün davranışı | `<bu paketin hangi gerçek kullanımını doğrulayacağız>` |

Mevcut küçük örnekler veya eski test toplamları beş tam ürün kabulüne
aktarılmaz. Süre/RSS burada tahminle doldurulmaz; gerçek koşuda ölçülür.
Tam dış ürün kaynağı doğrudan `dogfood/` altına kopyalanmaz.
[Dogfood rehberi](dogfood-korpusu.md) tam dış kaynakla depo içi sürtünme
kanıtını ayırır; [ürün kaydı](dogfood-projeleri-v1.tsv) exact kökeni,
[korpus manifesti](../dogfood/korpus-v1.tsv) tekil kanıt vakalarını izler.

## P27: insan çalışması

[Oturum kiti](usability-kiti.md) kişi başı yaklaşık 33–38 dakika için hazırdır.
Araştırmanın hedefi 8–14 yaşlarında **10 öğrenci** ve **5 profesyonel**
ile görüşmektir. Çalışma yapılırsa aşağıdaki kayıt ve onam koşulları
geçerlidir.

| Teslim | Kullanılacak dosya | Beklenen içerik |
|---|---|---|
| 15 anonim katılımcı formu | [Katılımcı şablonu](usability-sonuclari/katilimci-sablonu.md) | `C01..C10`, `P01..P05`; tarih, rol/yaş grubu, kart sırası, protokol sürümü, ilk/öğretim sonrası yanıtlar ve birebir gerekçe |
| Oturum özeti | [Özet şablonu](usability-sonuclari/ozet-sablonu.md) | Tamamlanan/eksik form, toplam ve alt grup sayımları; önceden ilan edilen eşik sonucu |
| Gizlilik ve kayıt düzeni | [Sonuç arşivi kuralları](usability-sonuclari/README.md) | Çocuk için gerekli onam/izin uygulanması; kişisel veri içermeyen yazılı kayıt |

Örnek dosya adı `YYYY-MM-DD-C01.md` olur. İsim, e-posta, okul, yüz veya ses/video
kaydı depoya konmaz. Sonuçlar görülünce protokol veya eşik değiştirilmez.
Eksik veri başarı lehine yorumlanmaz. Muafiyet araştırma sonucuna veya
dil tercihine kanıt sağlamaz.

## P29 platform kayıtları

K-502 ile `v1.0.0` için asgari hedefler Ubuntu 24.04 x86_64, macOS 15
arm64 ve K-496'da seçilen Windows 10 22H2 x64 masaüstü istemcisidir.
Windows için [denetleyiciyi](urunlesme-p29-cihaz-kabul.md)
fiziksel veya sanal makinede `--windows-10-22h2` ile çalıştırın.
Windows Server, CI ve kapsayıcı sonuçları bu kaydın yerine geçmez.
Yalnız anonim JSON ile denemenin kapsamını paylaşın. Kullanıcı adı,
cihaz kimliği, kişisel dizin veya ham günlük eklemeyin.

[Mac deneyi](urunlesme-p29-macos-fiziksel-20261019.md) imzalı rc.5
ile macOS 26.6.2'de tekrarlandı. [Ubuntu 24.04.5 kaydı](urunlesme-p29-ubuntu-20261215.json)
ağsız bir sanal makineden alındı. [İmzalı rc.5 ile iki CI denemesi](urunlesme-p29-cihaz-kabul.md)
Ubuntu 24.04 ve macOS 15.8.3'te geçti.

Windows 10'da ilk denemede CLI ve LSP doğrudan çalıştı. PowerShell
`kur.ps1` çağrısında 1 ile çıktı. Olay günlüğü, `Restricted` ilkesinin
betiği engellediğini doğruladı (K-505). Bu sırada değerlendirme lisansı
için süre uyarısı da vardı.

15 Aralık 2026'da lisansı etkin Windows 10 22H2 x64 sanal makinesinde
(19045.2006) [K-506 denemesi](urunlesme-p29-windows-10-20261215.json)
geçti. Ağ bağlantısı vardı. Deneme boş ev ve geçici dizinlerle
başladı. Kullanıcı onayıyla `CurrentUser` kapsamında geçici olarak
`RemoteSigned` uygulandı. Deneme sonunda önceki `Restricted` ilkesi
geri yüklendi. İmzalı rc.5 paketi salt okunur ISO'dan düzeltilmiş
`kur.ps1` ile kuruldu. Manifest, örnek program, CLI ve LSP kimlik
eşliği, `didOpen` için `A001` ve kaldırma doğrulandı.

Proje sahibi 15 Aralık 2026'da yalnız bu ortamda imzalı rc.5
ikilileriyle ve düzeltilmiş kurucuyla alınan sonucu kabul etti.
İnceleme öncesinde üretilen JSON'daki `sahip-incelemesi-gerekli` alanı
korundu. Bu kabul kararlı paketleri kapsamaz.

| Alan | İncelenecek bilgi |
|---|---|
| Ortam | İşletim sistemi sürümü, mimari, fiziksel veya sanal makine |
| Temiz çalışma | Başlangıç dizinleri ve Rust araçları olmadan kullanılan PATH |
| Paket | Kaynak SHA, CLI/LSP özetleri, imza ve derleme kaydı |
| Sonuç | Kurulum, program, LSP tanısı ve kaldırma çıkış kodları |

Nihai paketler [sürüm sırasına](surum-runbook.md) göre yeniden sınanır.
[Platform defteri](derleme-platform-kaniti-v1.tsv) geçmiş CI sonuçlarını,
[derleme rehberi](derleme-ve-bagimliliklar.md) araç zincirini ve
kanıt sınırlarını açıklar.

## P32 ve ürün staging girdileri

P32 ve GB-046 temiz yeni depoya geçişle kapandı. Eski özel depo için
destek taslağı tarihsel kayıttır. Daha sonraki GB-131 için GitHub tarafından
yönetilen referans ve önbelleklerin durumu [K-334](oncelikli-backlog.md)
kapsamında ayrı teyit gerektirir.

Gerçek ürün kabulü için bir ürün seçildiğinde şu kısa kart doldurulur:

| Alan | Doldurulacak değer |
|---|---|
| Ürün ve exact kaynak | `<P08 anonim kimliği/paket yolu ve commit>` |
| Hedef dilim | `<ör. SMTP, PDF katalog, login/form, göç, TR–EN veya starter>` |
| Sağlayıcı/ortam | `<staging kimliği ve ilgili servis; varsa sentetik hesap/alıcı>` |
| İzinli işlem sınırı | `<hangi test etkileri kabul kapsamında>` |
| Beklenen davranış | `<olumlu/olumsuz sonuç ve ürünün açık sınırı>` |
| Geri dönüş kabulü | `<ürün sahibinin yedek/geri dönüş ve göç kabulü>` |

Canlı parola, API anahtarı veya müşteri verisi bu karta yazılmaz. Mevcut
[sınırlı pilot destek politikası](urun-destek-politikasi.md) ve
[credential başlatma rehberi](credential-baslat.md) korunur. Ürün sahibi canlı
yükseltme/veri göçü/geri dönüş kabulünün sahibidir. Staging erişimi genel
üretim değişikliği veya dışarı mesaj gönderme yetkisi sayılmaz.

## Kullanıcı girdisiyle kapanmayan açık sınırlar

- **P28 gözlemi** [K-481 ile doğrulandı](urunlesme-p28-k481.md).
  14 Ekim–11 Kasım 2026 tarihleri arasındaki sonuç sonradan eklenen
  kalıpları kapsamaz. K-499 ile v1.0.0 için yeni dört hafta aranmaz.
- **C1/K-288 ve P33/K-293:** araç güvenlik incelemesi retleri nedeniyle
  [açık incelemelerde](urunlesme-acik-incelemeler.md) kalır. Kullanıcıdan ek
  dosya veya tekrar izin istemekle çözülmüş sayılmaz; farklı araç/ajana
  yönlendirilerek ret aşılmaz.
- **P19 teknik kapsam:** BMP dışı sorgu/tanı aralıkları [K-297](lsp-utf16-kabul-20261015.md)
  ile kapandı; [K-298](urunlesme-k298-kabul-20261016.md) a57290f kaynağında native UTF-16 ve
  dar gerçek IDE işlev kabulünü yeniledi. Dört stdio p95'i 200 ms altında,
  en ağır kohort189,885667 ms ölçüldü. Bu shared gözlemsel hedeftir; UI gecikmesi
  veya genel SLA değildir. Aynı kaynağın ikinci RSS ve RC kabulü geçti; K-298 dar kapsamı kapalıdır. Artımlı HIR/tür,
  UI/gerçek ürün ve platform teknik kapsamı açık kalır; yalnız gerçek ürün
  ölçümü P08 girdisine bağlıdır. Bunların tümü kullanıcı girdisi eksikliği sayılmaz.
- **Destek iddiaları:** genel FFI/hostile PDF sandbox, sağlayıcılar için genel
  exactly-once, DB+FS atomikliği, bütün HTTP işlemleri için rollback, genel
  üretim SLA'sı ve zero downtime mevcut yerel kabulün kapsamına girmez.
  Bunlar teslim kartı doldurularak veya test sonucu yeniden adlandırılarak
  vaat edilmez.
- P17 depolama/IAM, P26 HTML temizleyicisi ve P38 backend ertelendi.
  P35'te [liste sıra erişimi uygulandı](../rfcs/0029-liste-sira-erisimi.md).
  İnsan kartı geriye dönük ölçüm için korundu.

Lisans, yayıncı ve dağıtım kanalı kararı yürürlükte. Hazır
teknik çalışmaları sürdürmek için kullanıcıdan şimdi yeni bir LTS süresi,
sabit yayın takvimi veya genel SLA seçmesi istenmez.
