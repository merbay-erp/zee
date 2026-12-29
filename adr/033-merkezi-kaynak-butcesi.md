# ADR-033 — Merkezî ve değişmez kaynak bütçesi

- **Durum:** kabul
- **Tarih:** 2 Eylül 2026
- **İlgili kayıt:** K-129/K-130/K-131/K-132, B-025, RFC-0025, spec/24
- **Karar sahipleri:** çekirdek ekip

## Bağlam

Zee'nin ağ, LSP, registry, paket ve IO trace katmanlarında tek tek güvenlik
limitleri vardı; fakat kaynak metni, token üretimi, runtime adımı, normal çıktı,
koleksiyon büyümesi, eşzamanlı görevler ve toplam LSP belge belleği ortak bir
politikanın sahibi değildi. Bir katmanın sınırlı olması, başka bir katmanın host
belleğini veya CPU'yu tüketmesini engellemiyordu.

Çağrı derinliği C019 ile zaten 500'de kontrollü biçimde kesiliyordu. Bu karar
mevcut korumayı yeniden icat etmez; onu dağınık sabit olmaktan çıkarıp diğer
kaynaklarla aynı sözleşmeye bağlar.

## Karar

1. `KaynakSinirlari` resmî güvenli profilin tek değişmez değer nesnesidir.
   Kullanıcı kaynağı veya proje bildirimi bu limitleri yükseltemez.
2. Tek kaynak 8 MiB, token akışı 1 milyon; tek proje 4.096 `.dil` dosyası ve
   toplam 128 MiB kaynakla sınırlıdır. Dosya boyutu mümkünse metadata'dan,
   her durumda `limit+1` bounded reader ile tahsis büyümeden önce doğrulanır.
3. Bir çalışma 10 milyon cümle adımı, 500 çağrı derinliği, koleksiyon başına
   1 milyon öğe, eşzamanlı grup başına 1.024 görev taşır.
4. Normal dil çıktısı çalışma/istek başına 16 MiB ve 100 bin olayla sınırlıdır.
   Aşan olay dış IO'ya gönderilmeden C023 üretir. Uzun yaşayan web sunucusunda
   her istek yeni çalışma/çıktı/heap zarfı alır. K-323: rota içindeki C023/C024
   yalnız o isteği taslak geri alınmış 503 ile bitirir; worker süreci çıkmaz.
   Aksi hâlde tek ağır istek bütün worker'ı düşürüp sonraki istekleri 503'e
   çeviriyordu (kullanılabilirlik DoS'u).
5. Dil programının metin dosyası okuması ve atomik append/rollback ön-okuması
   16 MiB ile sınırlıdır.
6. LSP en çok 256 açık belge, toplam 128 MiB belge metni ve bir mesaj için
   8 MiB outbound JSON taşır. Reddedilen belge eski sunucu durumunu değiştirmez;
   istemci S045 tanısı veya JSON-RPC kaynak hatası görür.
7. Kaynak/token aşımı S045; runtime adım/çıktı/koleksiyon/görev aşımı C023
   kimliğini kullanır. Sessiz truncate, sınırsız fallback ve host panic yasaktır.
8. K-130 tek metni 16 MiB, çalışma/istek başına muhafazakâr saklanan değer
   tahsisini yaklaşık 64 MiB ve süreç-geneli inbound+outbound ağ bağlantısını
   64 ile sınırlar. Metin/değer aşımı ayrı append-only C024 kimliğidir.
   K-566 ile Ondalık hane sayısı yalnız son adımda `usize` sınırına
   doyurulur. Ara çarpımı hedef sözcük boyunda doyurmak 32 bitte uzun
   sayıların metin maliyetini eksik sayıyordu.
9. K-131 davranış değerlerini değiştirmeden HTTP/ağ, web oturumu, IO izi,
   LSP, paket/registry, tanı ve kalıcı dosya limitlerini domain görünümlerine
   ayırır. Eski sabit adları gerekirse API uyumu için yalnız bu görünümlere
   bağlı alias olabilir; ikinci sayısal sahip YASAKTIR.
10. K-132 bütün LSP outbound JSON yollarını tek 8 MiB sınırlı yazıcıdan
    üretir. Her ham/biçimli/kaçışlı parça eklenmeden önce ölçülür; kısmi gövde,
    bütçesiz `join` ve tamamlandıktan sonra ölçülen dev yanıt YASAKTIR.

## Açık sınır

Saklama fişi gerçek allocator/RSS telemetrisi değildir: değerlerin yaklaşık
dinamik grafiğini, ortam yazımlarını ve görev klonlarını güvenli tarafta fazla
sayar; silme veya yeniden bağlamada bütçeyi geri vermez. Böylece canlı grafiğe
üst sınır olur, fakat profiler sözü vermez. K-323: `x x ile y olsun` yeniden
bağlama değil yerinde büyümedir; soldaki kopya hiç kurulmaz ve yalnız kapasite
artışı sayılır. İade veya "yalnız canlı değeri say" seçenekleri bu kararın
iade-yok ilkesini bozacağı ve eski kopyalama işini O(n²) bırakacağı için
reddedildi; yerinde büyüme hem sayımı hem gerçek kopyalama işini doğrusal yapar.
Diğer biçimler (`x y ile x olsun`, ara değişken) eski muhafazakâr sayımı korur;
C024 önerisi liste + `birleşmişi` kalıbını gösterir. Domain sabit göçü tamamdır. LSP
outbound JSON'u da üretim sırasında bütçelidir; bu sınırla B-025 kapanmıştır.
Duvar-saati ve iptal anındaki yan etki invariant'ları B-026'da ayrıca izlenir.

## Ek — Bağlantı görevinde birim başına bütçe (24 Kasım 2026, K-388)

Adlı dinleyici bağlantı görevi (ADR-165) web isteğinin bağlantıdaki
karşılığıdır: görev taze adım/çıktı/heap zarfıyla başlar ve zarf her
protokol birimi sınırında yeniden kurulur. Sınır, girdi tüketen ya da
süresini dolduran okuma dönüşüdür (spec/12 §9). Bu ek iade-yok ilkesini
değiştirmez: birim içinde atılan değer zarftan geri alınmaz ve tek birimde
64 MiB aşımı yine C024'tür. Kök neden (ZM-F035): K-381 yalnız başarılı
okumada yeniliyordu; IDLE yoklamasının `zaman_aşımı` dönüşü ve girdi tüketen
retler aynı zarfı oturum boyunca taşıyordu, uzun oturum bu yüzden C024 ile
düşüyordu. "Atılan değeri iade et" (canlı değer ölçümü) seçeneği bu
ADR'deki gerekçeyle yine reddedildi; anında dönen `kapandı` gibi sonuçlar
sınır sayılmaz, çünkü onları yok sayan döngü yenilenen bütçeyle adım
sınırından kaçardı.

## Ek — Düşen değerin iadesi (24 Kasım 2026, K-393)

ADR-171 bu ADR'nin iade-yok ilkesini değiştirir: zarf artık düşen değerin
payını iade eder ve canlı saklanan değerlerin muhafazakâr üst sınırıdır.
Üst sınır sözü korunur: yerinde büyüyen her yol gerçek kapasite artışını
tüketir, iade tüketimdeki ölçüyü aşamaz ve kalan zarf 64 MiB'ı geçemez.
Yukarıdaki "silme veya yeniden bağlamada bütçeyi geri vermez" açık sınırı ve
K-388 ekindeki "birim içinde atılan değer zarftan geri alınmaz" cümlesi bu
tarihten sonra geçerli değildir; gerekçe ve kanıt ADR-171'dedir.

## Ek — Blok birimi adımı blok boyuyla ölçeklenir (2 Aralık 2026, K-430)

Profil yeni `blok_bayti_adimi` (1024) görünümünü taşır: bağlantıdan dosyaya
alınan blok ya da literal biriminin adım bütçesi 10 M taban artı alınan
bayt başına 1024 adımdır (ADR-165 K-430 eki, spec/24). Sayı yine yalnız bu
profilde durur; program, paket ya da `proje.dil` yükseltemez. Heap ve çıktı
zarfı değişmez.

## Kanıt

- 8 MiB üstü bellek kaynağı S045 ile reddedilir;
- 100 bin üstü yazma olayı C023 ile dışarı taşmadan kesilir;
- 1.024 üstü eşzamanlı görev grubu gelecekleri kurulmadan C023 olur;
- 16 MiB üstü sparse veri dosyası içerik tahsis edilmeden reddedilir;
- 256 üstü LSP belgesi depoya eklenmez ve 8 MiB üstü outbound gövde `-32001`
  JSON-RPC hatasına dönüşür;
- mevcut C019 özyineleme testi aynı merkezî 500 değerini tüketmeye devam eder.
- 16 MiB üstü birleştirme ve keyfî hassasiyetli sayı/para metni tahsisten önce
  C024 olur; saklanan değer ve görev ortamı klonları yaklaşık 64 MiB zarfı
  aşamaz;
- 64 bağlantı izni doluyken yeni izin reddedilir, bırakılan izin yeniden alınır.
- K-323: rotada C023/C024 aşan istek 503 alır, sonraki istek aynı worker'da
  200 döner (`web_testi`); 50.000 turluk kendine metin ekleme heap zarfına
  takılmaz, 16 MiB metin ve 64 MiB değer sınırları korunur
  (`kaynak_sinirlari_testi`).
- Mimari sahiplik testi on bir tüketici modülün sayısal limiti ortak profilden
  okuduğunu ve domain modüllerinin ilanlı satır bütçesinde kaldığını doğrular.
- LSP sınırlı yazıcı sınırdaki parçayı kabul edip bir bayt fazlasını append
  etmeden reddeder; kaçış genişlemesi, `-32001` dönüşümü ve bütün outbound
  yolların yeniden ayrıştırılabilen JSON üretmesi regresyonla doğrulanır.
