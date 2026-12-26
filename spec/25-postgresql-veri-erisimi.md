# 25 — PostgreSQL veri erişimi

Normatif kaynak: RFC-0026, ADR-060, ADR-062. Durum: **TANIMLI — K-163/F031 TLS ve sınırlı havuz profili**.

## Proje bildirimi

PostgreSQL kullanan proje `veritabanı` yetkinliğini ve şu üç alanı birlikte
bildirmek ZORUNDADIR:

```zee
veritabanı_hedefi "postgresql://127.0.0.1:5432/uygulama" olsun
veritabanı_bağlantı_değişkeni "UYGULAMA_DATABASE_URL" olsun
veritabanı_göçleri "göçler" olsun
```

Çok tenantlı web projesi ayrıca isteğe bağlı
`veritabanı_istek_bağlamı "şema.işlev" olsun` alanını bildirir. Korumalı rota
yetkilendirildikten sonra runtime, yalnız doğrulanmış sunucu oturumundaki
kullanıcıyı bu security-definer işleve verir. İşlevin tek `tenant_id` UUID
satırı aynı bağlantıda `app.tenant_id` transaction-local ayarına çevrilir.
Rota okumaları bu request transaction'ını paylaşır; uygulama eylemleri onun
içinde savepoint olarak kalır. Public rotada bağlam kurulmaz. Resolver reddi,
eksik/çoklu satır ve geçersiz UUID fail-closed 503'tür; istemci tenant seçemez.

Hedef kullanıcı/parola/query taşıyamaz; kanonik küçük ASCII DNS adı, IPv4,
`localhost` veya `::1` kabul edilir. Ortam değişkenindeki URL tek TCP hostla
exact hedefe eşleşmek ZORUNDADIR; `hostaddr` hostname doğrulamasını atlatamaz.
Loopback hedefte açık `sslmode=disable`, bütün hedeflerde açık
`sslmode=require` kullanılabilir; örtük `prefer` reddedilir. Migration yolu
relative ve proje içinde olmalıdır.

`sslmode=require`, `<BAĞLANTI_DEĞİŞKENİ>_TLS_CA_PEM` ortam değişkeninde PEM
kök sertifika ister. Sistem kökleri bu profilde kapalıdır; yalnız bildirilen
kök güvenilir sayılır. TLS en az 1.2 ve sürücü hostname doğrulaması ZORUNLUDUR.
CA boş veya 256 KiB'dan büyük olamaz.

## Bağlantı havuzu

Request-bound tenant transaction'ı başarılı yanıttan önce commit edilir;
rota hatası, zaman aşımı veya yanıtsız bitişte rollback edilir. En dış uygulama
eylemi bu transaction'ı commit etmez, yalnız savepoint'i tamamlar. Böylece
`set_config(..., true)` havuzdaki sonraki isteğe taşınmaz.

Her Zee worker'ı en çok 4 PostgreSQL bağlantısı açar. Checkout bütçesi 2
saniye, boş bağlantı ömrü 30 saniye, azami bağlantı ömrü hedefi 300 saniyedir.
Aktif kira yarıda kesilmez; süresi dolan bağlantı bırakıldıktan sonra en geç
30 saniyelik bakım çevriminde emekliye ayrılır. Her checkout sağlık
kontrolünden geçer. Transaction tek kirayı BEGIN'den
COMMIT/ROLLBACK'e kadar tutar; transaction dışı sorgu kirayı işlem sonunda
havuza bırakır. Deployment toplam bağlantı bütçesi `worker sayısı × 4` olarak
ayrıca hesaplanmalıdır.

Havuz tükenmesi ve TLS/bağlantı kurma hatası `dil göçür` yolunda C026'dır;
uygulama okuma ve değişikliğinde aynı hata yakalanabilir C025 Hata değeridir
(K-371 belge düzeltmesi, davranış değişmedi). Hata zinciri en fazla
dört neden ve 512 karakter taşır. Worker kapanırken boş bağlantılar kapanır;
aktif kira yarıda kesilmez ve son sahibi bıraktığında kapanır.

## Sorgular

- `"SQL" sorgusunu parametreler ile okumayı dene`, iki argümanlı typed
  intrinsic'tir. Parametreler `Metin listesi`, sonuç
  `Sonuç<List<Metin sözlüğü>>`dür.
- `"SQL" sorgusunu parametreler ile değiştirmeyi dene`, aynı bind kuralıyla
  `Sonuç<TamSayı>` döndürür ve yalnız eylem içinde geçerlidir.
- Parametreyi SQL metnine birleştirmek adaptör davranışı OLAMAZ. Her parametre
  extended-query protokolünde ayrı `TEXT` değeri olarak bind edilmelidir.
- `okumayı dene` sütunları non-null metin olmak ZORUNDADIR. Farklı PostgreSQL tipi
  `::text`, NULL olasılığı `COALESCE` ile sorguda açıkça çözülür.
- ZORUNLU (K-452, RFC-0049 G): `"SQL" sorgusunu parametreler ile json olarak
  okumayı dene` aynı bind, sınır, son tarih, yeniden bağlanma ve dönüş türünü
  (`Sonuç<List<Metin sözlüğü>>`) taşır; her hücre değerin kanonik JSON metnidir
  ve spec/26'daki JSON okumalarıyla açılır. NULL `null`; `text`, `varchar`,
  `char`, `name` ve `uuid` JSON metni; `smallint`, `integer`, `bigint` ve
  `numeric` JSON sayısı (`numeric` ölçeği korunur); `boolean` `true`/`false`
  olur. Tür kümesi kapalıdır: başka tür ve sonlu olmayan `numeric` sütun adını
  taşıyan C025'tir; zaman, `json` ve kayan nokta sorguda açıkça `::text` yapılır.
  Seçilmeyen sütun sözlükte yoktur, NULL sayılmaz. IO izinde ayrı olaydır.
- Veritabanı reddi `C025` Hata değeridir. PostgreSQL sağlıyorsa `sqlstate`,
  `kısıt` ve `tablo` Hata verisinde korunur.

Değişiklik application/state write etkisidir; GET/HEAD rotasında ve eylem
dışında reddedilir. İç içe eylem savepoint'tir. Aynı eylemde kalıcı dosya ile
PostgreSQL yazısı YASAKTIR.

Transaction dışında başlayan bir okuma, ilk sorgu bağlantı düzeyinde başarısız
olur ve sürücü client'ı kapalı olarak işaretlerse adaptör eski client'ı atıp
en fazla bir kez yeniden bağlanmalı ve aynı parametreli SELECT'i yeniden
çalıştırmalıdır. SQL reddi, yanıt mesajı boyut reddi, açık transaction içindeki okuma, lock/stream/cursor
işi, ikinci başarısızlık, değişiklik ve COMMIT otomatik yeniden DENENEMEZ.
COMMIT sırasında bağlantı kaybı işlemin gerçekleşip gerçekleşmediğini
belirsiz bırakır. PostgreSQL adaptörü structured hata verisinde
`hata_sinifi=db.commit_unknown` taşır; transaction sınırı bunu kararlı C027'ye
çevirir. Mesaj belirsizliği, otomatik tekrar yapılmadığını ve uzlaştırma
gerektiğini açıkça bildirmelidir.

Eylem sınırındaki PostgreSQL bağlantı hatası client'ı geçersiz kılmalı;
transaction/savepoint durumu sonraki isteğe taşınmamalıdır. Web adaptörü C021'i
503'e çevirip worker'ı ayakta tutar. Aynı write kendiliğinden tekrar edilmez;
sonraki bağımsız read veya write yeni bağlantıyla başlayabilir. CLI/web dışı
çağrıda C021 normal çalışma tanısı olarak yayılmayı sürdürür.

COMMIT sonucu belirsiz olan dar sınıf C021 DEĞİLDİR: web'de C027 anlamlı 503,
CLI'da C027 tanısıdır. İstemci “commit olmadı” varsayamaz. Uygulama kararlı bir
iş anahtarıyla sonucu okumalı; kayıt varsa başarılı sonucu benimsemeli, yoksa
ürün politikasına göre yeni bir girişim başlatmalıdır. UNIQUE iş anahtarı aynı
yan etkinin iki kez oluşmasını engelleyebilir; bu genel otomatik retry izni
değildir.

Etkin son tarih varken PostgreSQL okuma ve değişikliği kalan süreyle sunucuda sınırlanmak **ZORUNDADIR** (K-375, [RFC-0042](../rfcs/0042-postgresql-sorgu-son-tarihi.md)). Adaptör ifadeden önce aynı transaction'da `SET LOCAL statement_timeout` ve `lock_timeout`'u kalan milisaniyeye (yukarı yuvarlanmış, en az 1) ayarlar; açık transaction yoksa tek okumalık `BEGIN … COMMIT` kullanır, oturum düzeyinde ayar yapmaz. Transaction içindeki son tarihli okuma da değişiklik gibi sorgu savepoint'i taşır; iptal yalnız o ifadeyi geri alır. Son tarih dolduğu için gelen `57014`/`55P03` iptali `C025` değerine dönüşmez, son tarihin sahibine `Ç001` olarak gider (`yetişmezse`, web'de 504); dönüşte süresi dolmuş sorgu da değere dönüşmez. Süresi dolmadan gelen `55P03` (`NOWAIT`) olağan `C025`'tir. Son tarih yoksa süre ayarı yapılmaz; transaction dışındaki okumaya ek round trip eklenmez.

ZORUNLU (K-586): İstek transaction'ı geri alınamazsa bağlantı havuza açık transaction'la dönmez ve isteğin yerel transaction durumu bırakılır; sonraki istek yeni bağlantıyla başlar.

Son tarih iptali bağlantı kaybı sayılmaz: iptal edilen transaction dışı okuma otomatik yeniden **DENENEMEZ**. COMMIT son tarih bütçesiyle iptal edilmesi **YASAKTIR**; adaptör COMMIT öncesi zaman aşımlarını varsayılana döndürür, COMMIT hatası yukarıdaki C027/`db.commit_unknown` kuralında kalır. Son tarih bloğu bitip transaction sürerse sonraki süresiz ifade eski bütçeyi taşıyamaz. İptal sonrası havuz bağlantısı `ROLLBACK` onayıyla temiz döner ya da kapalıysa havuzdan atılır; IO izi bütçeyi kaydetmez.

ZORUNLU (K-577): Açık transaction içindeki her okuma ve değişiklik kendi sorgu savepoint'ini taşır. Yakalanan `C025` yalnız o ifadeyi geri alır; aynı eylemin ya da isteğin önceki yazmaları korunur ve transaction sonraki ifadeler için kullanılabilir kalır. Son tarih olup olmaması bunu değiştirmez.

ZORUNLU (K-577): Bir eylem ya da istek, ancak COMMIT gerçekten uygulandıysa tamamlanmış sayılır. Adaptör COMMIT'i yalnız sağlıklı ve açık transaction'da çalıştırır. Transaction daha önceki bir hata yüzünden iptal durumundaysa geri alınır ve C021 verilir; hiçbir yazma kalıcı değildir. Transaction'ın açık olmadığı anlaşılırsa sonuç belirsizdir ve C027 verilir.

## Migration

`dil göçür [proje]`, yalnız `NNNN_aciklama.sql` düzenli dosyalarını sürüm
sırasıyla tek transaction içinde uygular. Sürüm pozitif ve tekil, açıklama
küçük ASCII/sayı/alt çizgi olmalıdır. Kendi `BEGIN`, `COMMIT`, `ROLLBACK` veya
`SAVEPOINT` komutunu taşıyan migration reddedilir.

Bu yasak yalnız üst seviye SQL komutlarına uygulanır. Tek/çift tırnaklı
içerik, satır ve iç içe blok yorumları ile dollar-quoted işlev/trigger
gövdelerindeki aynı sözcükler transaction komutu değildir ve reddedilemez.
Denetimin bu içerikleri ayırması, üst seviyedeki transaction sınırını
gevşetmemelidir.

Uygulayıcı `_zee_gocleri` tablosunda sürüm, ad ve içerik SHA-256'sını tutar ve
transaction-scoped advisory lock alır. Aynı ağaç ikinci koşuda atlanır.
Uygulanmış dosyanın kaybolması veya aynı sürümün ad/içerik değiştirmesi C026 ile
fail-closed durur.

## Kaynak ve iz sınırı

Sorgu 64 KiB; parametre sayısı 100; tek parametre 64 KiB; sonuç 10.000 satır,
100 sütun ve 16 MiB; migration tek dosya 1 MiB, toplam 8 MiB sınırını AŞAMAZ.
Bu değerlerin tek sahibi `KaynakSinirlari.veritabani()`dir.

ZORUNLU (K-391, [ADR-168](../adr/168-istek-boyut-sinirlari-ve-govde-asimi.md)):
`veritabanı_parametre_sınırı N olsun` (65 536 ≤ N ≤ 4 194 304, yalnız
veritabanı bildirimiyle; aksi P022) gerçek adaptörde tek parametre tavanını
N bayta yükseltir. Bütün parametrelerin bayt toplamı her durumda
`100 × 64 KiB = 6 400 KiB`'ı aşamaz (varsayılanın örtük en kötü değeri);
sorgu metni, parametre sayısı ve sonuç sınırları değişmez. Aşım bugünkü gibi
sorgu gönderilmeden C025'tir. Gerekçe: parametreler istek belleğinde zaten
metin olarak durur (16 MiB metin, 64 MiB heap); toplam tavan sunucuya giden
tek mesajın ve IO izinin en kötü boyunu değiştirmez. 4 MiB üstü içerik dosyaya
(spec/26 `.parca`) aittir; akışlı SQL parametresi AÇIKTIR.

Okuma, değişiklik, değerler ve structured hata `zee-io-izi\t1` içine kanonik
sırada yazılır. Replay aynı SQL/parametreleri exact eşleştirir ve dış
veritabanına bağlanamaz.

Yeniden bağlanma karar matrisi
`compiler/tests/fixtures/postgresql-recovery-v1.tsv` ile sürümlüdür. K-163
gerçek PostgreSQL 16.11 kanıtında canlı backend sonlandırıldıktan sonraki ilk
transaction-dışı okuma, süreç yeniden başlamadan yeni backend'e bağlanmış ve
aynı sentinel satırını görünür kılmıştır. Yazı olumsuzunda backend kaybından
sonra otomatik tekrar veya satır oluşmamış; F027 worker survival'ı kapatmıştır.
F028 wire-level proxy'si COMMIT'i iletmeden kesilen durumda 0, COMMIT
ReadyForQuery yanıtı yutulan durumda 1 satır üretmiş; iki durumda da aynı
C027/503 görünmüş, worker yaşamış ve otomatik retry olmamıştır.

F031 saha profili pinned deney CA'sıyla gerçek hostname/CA reddini, dört
bağlantılık exhaustion sınırını, stale backend atımını, idle cleanup'ı,
300 saniye + bakım çevrimi sonunda lease dönüşünde lifetime yenilemeyi ve kontrollü worker
kapanışını kanıtlamıştır. Hermetik CI aynı havuz invariants'ını sahte manager
üzerinden zorlar. K-222 ayrı gerçek PostgreSQL kapısı kendi geçici CA/key
ve cluster'ında doğru CA/hostname/TLS 1.2, yanlış CA/SAN ve NULL/non-text
reddini dört sıfır-atlamalı vakada zorlar. Default faz bu gerçek-fixture
vakalarını ignored olarak raporlar; dedicated sürekli Linux koşucusu eksik
ortamı veya eksik/atlanan testleri reddeder. Bağımsız TLS 1.1 downgrade
reddi ve managed-provider saha kapsamı bu kabulün dışında kalır.

## Açık sınır

Managed-provider sertifika rotasyonu, birden çok worker'ın toplam bütçe provası,
async driver, PostgreSQL dışı veritabanı, genel ORM/schema DSL ve production
migration işletimi AÇIKTIR.

## Backend mesaj sınırı

TANIMLI: backend mesajının dört baytlık length alanı dahil, bir baytlık tag
hariç uzunluğu en fazla 32 MiB'dır. İki backend ayrıştırma girişi de aşımı
gövde tamamlanmadan ve büyük reserve yapılmadan reddeder. Bu ret C025
verisinde `hata_sinifi=db.response_frame_limit`, `sinir_bayt` ve
`bildirilen_bayt` taşır; otomatik read retry yapılmaz. Açık transaction'ın
kirası bırakılır ve işlem yerel geri almaya kadar geçersiz kalır; read,
write, BEGIN ve COMMIT başka bağlantıda sürdürülmez. Yerel geri alma
derinlik/request bağlamını temizler, fakat sunucu onayı yoksa başarı
bildirmez ve `geri_alma_onayi=false` taşır. Gerçekten gönderilen COMMIT
sonrası bağlantı kaybı mevcut C027/db.commit_unknown sınıfında kalır.

32 MiB wire sınırı 16 MiB uygulama sonuç bütçesinden ayrıdır; DataRow
overhead'i nedeniyle 32 MiB TEXT hücresi wire sınırını aşar. Bu sayı global
RSS, bütün sürücü kuyrukları veya TLS record boyutu garantisi değildir.

## Göç durum ve kuru çalışma (K-228)

`dil göçür --durum|--kuru [proje]` REPEATABLE READ READ ONLY transaction'da
uygulanmış metadata ile aynı kaynak dosyalarını karşılaştırmak ZORUNDADIR.
Tablo yoksa oluşturmak, migration DDL/DML'i veya apply lock'u yürütmek
YASAKTIR. Durum bütün adımları, kuru yalnız bekleyeni ad/sürüm/SHA/durum
olarak gösterir; değiştirilmiş ad/hash ve kayıp dosya reddedilir. Default
apply tek transaction/advisory lock sözleşmesini korur.

## İleri kayıt toleransı (K-407)

`dil göçür [--durum|--kuru] --ileri-kayitlara-izin [proje]` yalnız şu şekli
tolere etmek ZORUNDADIR ([ADR-181](../adr/181-goc-ileri-kayit-toleransi.md)):
ağaçtaki bütün göçler aynı sürüm, ad ve SHA-256 ile uygulanmış ve ağaçta
olmayan her kaydın sürümü ağaçtaki en yüksek sürümden büyük. Bu durumda
migration SQL'i yürütmek ya da kaydı değiştirmek YASAKTIR; ileri kayıtlar
`surum\tileri\tad\tsha256` satırıyla raporlanır ve komut başarıyla biter.
Bayraksız çağrı, değişmiş ad/özet, en yüksek sürümün altındaki kayıp dosya
ve ileri kayıt varken bekleyen göç C026 olarak kalır.
