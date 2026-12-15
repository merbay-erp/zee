# P08 — anonim beş site ve çekirdek ürün korpusu kabulü (19 Ekim 2026)

**K-315 · P08/A5.** Beş gerçek, üretimde çalışan Zee sitesi ve paylaşılan çekirdek
kökü anonim tam paket olarak hazırlandı ve exact derleyiciyle iki platformda
ölçüldü. Paketler depoya kopyalanmaz ([dogfood rehberi](dogfood-korpusu.md)); özgün
ürüne köken bağı (ürün deposu, commit, paket kökü) özel ürün kaydında tutulur.

## Paketler

| Anonim kimlik | Tam paket (yerel) | Dosya | paket_sha256 (MANIFEST.sha256 özeti) |
|---|---|---|---|
| site-a | `zee-urun-korpusu/p08-20261019/site-a` | 174 | `3e7a90e8d0b0ddf2b650d4fa581fd1e8a2dfd29e5897f92e141f40d4b30524e6` |
| site-b | `zee-urun-korpusu/p08-20261019/site-b` | 265 | `ba1fe5ad64c5f6a399c9f447af1bab0f911a8ccf98b3359adf4b19e69c5d7749` |
| site-c | `zee-urun-korpusu/p08-20261019/site-c` | 241 | `2ec808c00e6a74abaab70d044e41caf3505d90096fa8e15a021713d03d11578d` |
| site-d | `zee-urun-korpusu/p08-20261019/site-d` | 305 | `6d1631b50599098035a887a50d34cc4d742680f01bbedf661d8dca36eb771315` |
| site-e | `zee-urun-korpusu/p08-20261019/site-e` | 203 | `0b494e347e76fca18ed457e8b145b98292c4805960d214f875c50df870a8f598` |
| cekirdek | `zee-urun-korpusu/p08-20261019/cekirdek` | 151 | `4829e0529c7e5a484727232b2dc63d7cdd5fe355e76d4db61b9a8ed308559272` |

Arşiv `p08-20261019.tgz` sha256 `f2dd94c9c69038846fae094a816cbb50534283860993c363306a01ff69cb901f`.
Her paket, ürünün üretimde dağıtılmış exact commit'indeki üretilmiş tam ağacıdır
(kaynak, göçler, statik dosyalar, dağıtım şablonları, betikler, testler).

## Anonimleştirme

Marka ve kod öneki, alan adı, e-posta, gerçek telefon (testlerin sentetik
numaraları korunur), yer adı, sunucu adı/yolu/IP ve görseller (aynı adla yer
tutucu; yazı tipleri korunur) tutarlı biçimde değiştirildi. Doğrulama:

- [Açık depo kapısı](acik-depo-politikasi-v2.json) (o tarihte v1 SHA-256 listesi; K-334 HMAC'e geçirdi) sözlüğü: altı pakette **0** eşleşme.
- Gitleaks 8.30.1 `dir`: altı pakette **0** bulgu.
- Davranış eşliği: özgün ve anonim ağaçta `denetle` exit 0 ve `dene` sayıları aynı.

## Derleyici pini

Kaynak `2746606f2fdb4f0acdbbc5a0d6fbb29e44b7e057` (üretimde çalışan sürüm).
macOS arm64 ikili sha256 `aca48ae77f79f080b55356933378f40c819fecdd6af4ea7c1524dc37c42ed194`;
Linux x86_64 üretim ikilisi sha256 `3c3b724a9110c1f852b013f01964cc9699f0f6e6553564baa72451d218e15d18`.

## Sonuç (üçer koşu; süre medyan, RSS azami)

| Paket | denetle | dene N/N | macOS süre denetle/dene | macOS RSS KiB | Linux süre denetle/dene | Linux RSS KiB |
|---|---|---|---|---|---|---|
| site-a | exit 0 | 50/50 | 0.59 / 0.29 sn | 54768 | 2.01 / 0.95 sn | 42888 |
| site-b | exit 0 | 65/65 | 0.70 / 0.36 sn | 56800 | 2.46 / 1.25 sn | 47468 |
| site-c | exit 0 | 64/64 | 0.80 / 0.40 sn | 62816 | 2.73 / 1.29 sn | 49212 |
| site-d | exit 0 | 71/71 | 0.75 / 0.38 sn | 63520 | 2.58 / 1.18 sn | 51064 |
| site-e | exit 0 | 53/53 | 0.62 / 0.31 sn | 57168 | 2.08 / 1.00 sn | 44864 |
| cekirdek | exit 0 | 40/40 | 0.43 / 0.22 sn | 49232 | 1.37 / 0.65 sn | 35288 |

Toplam **343/343** test, iki platformda aynı. macOS Apple Silicon geliştirici makinesi;
Linux üretim sunucusu (Ubuntu, çekirdek 6.8). Süreler gözlemseldir, SLA değildir.

## Paketlerde gerçek kullanım (exact kaynakta sayım)

| Dilim | Kanıt (beş site) | Not |
|---|---|---|
| P10 e-posta | Her sitede `ekli ileti göndermeyi dene` (K-232: düz+HTML, Reply-To, cid gömülü görsel) form bildirimlerinde | Düz kalıp kullanılmıyor; katalog PDF eki zee dışı servisle gönderiliyor |
| P12 göç | 24–32 göç dosyası/paket, üretim dağıtımında `dil göçür` | Üretimde göç Python sarmalayıcıyla tetikleniyor |
| P13/P14 web | 80–88 rota/paket, üretimde `--web-proxy` worker | Sistem servis yöneticisi altında |
| P15 parola | Argon2id panel kimliği, 2FA | Canlı giriş |
| P16 form | 44–50 POST rotası; CSRF + form belirteci + tuzak alan | Turnstile kullanılmıyor |
| P20 modül SQL | 3–6 modül göçü/paket (1xxx/2xxx) | Modül mağazası |
| P21 TR–EN | 39–72 `/en/` rota/bağlantı | İki dilli siteler |
| P22 test | 42–73 `test` bloğu/paket | Ürün testleri `dene` ile koşar |
| P25 sır | Panel SMTP parolası `gizli_anahtar_değişkeni` ile şifreli | Sağlayıcı sırrı panelde |

Bu tablo kullanım kanıtıdır; ilgili maddelerin sağlayıcı, platform, insan ve
SLA sınırlarını kapatmaz.

## K-486 · İki imzalı adayla kaynak uyumluluğu, 14 Aralık 2026

Yukarıdaki anonim arşivin ve altı manifestin SHA-256 değerleri doğrulandı.
Her turda arşiv yeni bir geçici dizine açıldı. Yalnız dosya ve dizin
girdileri kabul edildi. Manifestlerdeki 1.339 dosyanın tam kümesi ve
içerik özetleri çalışmadan önce ve sonra eşleşti. macOS arm64 üzerinde
boş bir kullanıcı dizini ve kapalı ağ ile yalnız `dil denetle` ve
`dil dene` çalıştırıldı. Paketlerdeki dağıtım betikleri çalıştırılmadı.

İki ikili için yayıncı imzası, paket özetleri, etiketin hedefi ve
`dil sürüm --json` içindeki kaynak ile `dirty=false` doğrulandı.

| Aday | Kaynak | macOS arm64 dil SHA-256 |
|---|---|---|
| rc.4 | `df5b20594d8a23ed993bacff8951586b09437b4c` | `6f41cc2711023a2cbfc7c316f1c6b4f521f5384158b2769bf1523eba70cb43e0` |
| rc.5 | `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` | `36122947307b9aa39c5176ff8bd4924b51ba8c2d970ab40dd1c85af27086e2cd` |

| Sıra | Denetleme | site-a | site-b | site-c | site-d | site-e | Çekirdek | Toplam |
|---|---|---|---|---|---|---|---|---|
| 1 · rc.4 | 6/6 | 50 | 65 | 64 | 71 | 53 | 40 | 343/343 |
| 2 · rc.5 | 6/6 | 50 | 65 | 64 | 71 | 53 | 40 | 343/343 |
| 3 · rc.4 tekrarı | 6/6 | 50 | 65 | 64 | 71 | 53 | 40 | 343/343 |

Her turda 12 komutun tamamı 0 döndü. Projeler tablo sırasıyla ele alındı.
Her projede önce `denetle`, sonra `dene` için stdout ve ardından stderr
baytlarının SHA-256 değeri hesaplandı. Bu 12 küçük harfli özetin her birini
LF ile bitirip birleştirince üç turda aynı SHA-256 elde edildi.
`e1824c49a09713ae9e538011ccf9bc1e9da2ebba3f6042264ec5a3f529ca0d94`.

P05 için bu deney aynı kaynak paketlerinin iki imzalı adayla çalıştığını
gösterir. Üçüncü tur rc.5'in yazdığı oturum deposunu veya bir veritabanını
devralmadı. Özellikle toplu iptal sonrası biçim 2 için [geri dönüş
sınırı](web-production-profili.md) sürer. Sağlayıcı ve canlı geçiş kabulü açıktır.

## K-493 · 15 Aralık 2026 · İki imzalı adayla kalıcı veri deneyi

K-486'nın yukarıdaki altı paketiyle aynı rc.4 ve rc.5 macOS arm64
ikili dosyaları kullanıldı. Her iki pakette resmî yayıncı imzası ve iki
dosya özeti yeniden doğrulandı. Kullanılan `dil` dosyaları imzalı
paketlerdekilerle bayt bayt eşleşti. Bu kez veriler iki aday arasında
korundu. İki anonim kesit, `80e34224caa5ebadca1ca1d6bdc7be9322e071c3`
kaynağındaki kopyalarıyla eşleştirildi.

İki ayrı geçici PostgreSQL 16.11 kümesinde aynı deney tekrarlandı.
Her turda 16 çağrıdan 12'si sıfırla, dördü beklendiği gibi C026 ve
çıkış 1 ile bitti. [Sonuç kaydı](incelemeler/k493/sonuc.json)
iki turda da aynı SHA-256 değerini verdi.
`ae99aeea6a4c040372f318575d5e90b77bfe41f3c9fb50e7f35eda693b846871`
Her `output` alanı standart çıktı ile hata çıktısının bu sırada
birleştirilip iki ucundaki boşluklar alındıktan sonraki UTF-8 özetidir.
Her çalıştırmada değişen zamanlar ve yedek dosyaları özete katılmaz.

### Deneyin tekrarı

Yalnız bu deney için açılan boş kümede geri döngü adresi ve boş bir
port kullan. Aşağıdaki geçici proje kopyalarında hedef portunu değiştir.
`defter` ve `zee_job_prototype` veritabanlarını ayrı oluştur. Proje
bildirimindeki bağlantı değişkenini ilgili yerel veritabanının sahibi
için yalnız komut süresince ver. Uzak sunucu veya ürün verisi kullanma.
Her yedeği `pg_dump -Fc` ile al ve `pg_restore -e` ile ayrı bir boş
veritabanına yükle. Geri yüklenen kopyada göç geçmişinin `surum`,
`ad`, `sha256` ve `uygulandi` alanlarını sürüm sırasıyla karşılaştır.

**[Defter](../dogfood/urun-i/defter-geri-donus/n/proje.dil)**
[ADR-181](../adr/181-goc-ileri-kayit-toleransi.md) kapsamındaki
genişleyen şema ile sınandı. `n` yalnız 0001'i, `n1` ayrıca 0002'yi
taşır. Yazma için geçici `ana.dil` dosyasının sonuna `kayit "A" ile
notu kaydet olsun` ya da `kayit "B" ve "etiket" ile notu kaydet olsun`
çağrısını ekle. `kayit başarılıysa` dalında `"yazildi" yaz`, diğer dalda
`"hata" yaz` çalıştır. Dönüşte ilk çağrıyı C ile tekrarla.

| Sıra | İşlem | Gözlem |
|---|---|---|
| 1 | rc.4 `göçür n`, `çalıştır n` ve ilk yedek | 0001 uygulandı. A yazıldı. |
| 2 | rc.5 `göçür --kuru n1`, `göçür n1` ve `çalıştır n1` | Plan geçmişi değiştirmedi. 0002 uygulandı. B etiketli yazıldı. |
| 3 | rc.4 `göçür n`, `--durum` ve `--kuru` kiplerini sırayla dene. Her kipte önce bayraksız çalıştır, sonra `--ileri-kayitlara-izin` ekle. | Bayraksız üç deneme C026 verdi. Bayraklı üç denemede bir ileri kayıt görüldü ve yeni göç uygulanmadı. Her çağrıda iki göç kaydı korundu. |
| 4 | rc.4 `çalıştır n` ve rc.5 `göçür n1` | C yazıldı. İki göç de günceldi. |
| 5 | İlk yedeği ayrı bir veritabanına yükle | Yalnız A vardı ve etiket sütunu yoktu. |
| 6 | Son yedeği al ve başka bir boş veritabanına yükle | Sırasıyla A/NULL, B/etiket, C/NULL ve iki göç kaydı korundu. |

**[İş kuyruğunda](../dogfood/zee-cekirdek/is-kuyrugu/README.md)** rc.4
ile yalnız 0001'i uygula. Tek bir `leased` iş ekle. Anahtar `ornek`,
revizyon ve nesil 1, yük `sira`, evre `reserved`, sentetik kira ve
son tarih 1 Ocak 2025 saat 00.00 UTC olsun. Yedeği al. rc.5 ile
[0002'yi](../dogfood/zee-cekirdek/is-kuyrugu/gocler/0002_kira_sahibi.sql)
uygula. İş satırı değişmedi. Yeni kira satırında nesil, sahip ve kira
değeri aynı kaldı. Hem bitiş hem uzatma sınırı eski son tarihle eşleşti.
rc.4 ile 0001 ağacına dönüldüğünde C026 alındı. Yedekten geri yüklenen
kopyada eski iş satırı ile 0001 kaydı aynıydı ve yeni kira tablosu yoktu.
İki sürümün işçileri birlikte çalıştırılmadı.

Üç geri yüklemenin her biri seçilen yedeğin kendi durumunu korudu.
Eski yedek alındıktan sonraki yazmaları taşımaz. Deney gerçek ürün
kesintisini, kullanıcı oturum deposunu, canlı sağlayıcıyı veya veri
kaybı olmadan geri dönüşü kanıtlamaz. P05 ve P30 açık kalır.
