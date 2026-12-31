# 26 — Binary yükleme ve dosya yaşam döngüsü

Bu bölüm K-163/F030 dogfood gereksiniminin açtığı native web ve kalıcı dosya
sözleşmesini tanımlar (RFC-0027, ADR-061).

## Binary HTTP gövdesi

`Content-Type: application/octet-stream` taşıyan native HTTP isteği en çok
16 MiB olabilir. Adaptör gövdeyi bütünüyle belleğe ALMAZ; 16 KiB parçalarla
göreli IO kökündeki (spec/07 K-382: giriş kaynağının klasörü) `.zee/yuklemeler` dizininde `0600` izinli, benzersiz `.parca`
dosyasına yazar ve SHA-256'yı aynı akışta hesaplar. Başarılı framing sonunda
rota isteği şu alanları görür:

- `yukleme_gecici_yolu`: göreli IO köküne göre güvenli geçici yol (`.zee/yuklemeler/<64 hex>.parca`);
- `yukleme_sha256`: küçük harfli 64 haneli SHA-256;
- `yukleme_bayti`: onluk byte sayısı.

ZORUNLU (K-561): `yukleme_` ile başlayan alan adları çalışma zamanına ayrılmıştır; rota bu adları yalnız çalışma zamanının o istekte yazdığı değerlerle görür. Denetim ayrıştırılmış alan adında yapılır: rota sözlüğünü kuran ayırıcı çifti böler, adı `+` ve yüzde çözümünden geçirir ve çözülmüş ad bu önekle başlıyorsa istek rota gövdesi çalışmadan 400 ile reddedilir, `.parca` bırakmaz. Karşılaştırma harf duyarlıdır ve yalnız ada bakar; değer denetlenmez. Sorgu her uçta ve her yöntemde form olarak açılır ve denetlenir. Gövde yalnız form olarak açıldığı yerde denetlenir: web rotasının metin gövdesi (bildirilen `Content-Type` ne olursa olsun) ve multipart metin alanları. Web rotasında JSON ya da düz metin türüyle gelen gövde de form olarak açılır; ayrılmış ad rota sözlüğünde oluşacağı için aynı 400 yanıtını alır. Makine ve DAV gövdesi form olarak açılmaz, içeriği aranmaz ve rota sözlüğüne alan yazmaz. Binary yüklemede `X-Zee-CSRF` değeri iç forma kodlanarak yazılır; başlık değeri alan ekleyemez.

K-561 kanıtı: `form_yukleme_testi` (`ayrilmis_` önekli iki test; form gövdesi, bir ya da iki baytı yüzde kodlu ad, JSON ve düz metin türüyle web rotası, sorgu, binary ve multipart yüklemenin sorgusu ve multipart metin alanı 400 alır; büyük harfli ad ayrılmış sayılmaz ve ayrılmış alanın yerine geçmez; değerde geçen önek ve kodlu `&` reddedilmez), `makine_anahtari_testi::gercek_worker_makine_govdesini_form_olarak_acmaz` (içinde alan adı biçiminde metin geçen JSON gövde 200 alır ve sözlükte ad oluşmaz, sorgu 400 alır) ve `web_testi::dav_govdesi_form_olarak_acilmaz_ayrilmis_ad_olusmaz`.

Unsafe rota CSRF belirtecini tek `X-Zee-CSRF` başlığından alır. Birden çok
`Content-Type`, sınırı aşan `Content-Length`, kısa/fazla gövde ve okuma son
tarihi mevcut fail-closed HTTP reddini korur.

K-332 uyarınca `GET`/`HEAD` dışındaki binary yükleme tek ve boş olmayan
`X-Zee-CSRF` başlığı ile boş olmayan oturum çerezi taşımıyorsa, gövde okunmadan
ve diske hiç akmadan `403` ile reddedilmek ZORUNDADIR; yorumlayıcı bu isteği
zaten reddedeceği için ön kapı rota eşleşmesinden önce çalışır. Belirtecin
oturumla sabit zamanlı karşılaştırılması rota denetiminde kalır.

Geçici `.parca` dosyası isteğe aittir ve native adaptör onu silmek ZORUNDADIR:
akış yarıda kalırsa (kısa gövde, okuma son tarihi, yazma/fsync hatası) hemen;
tamamlanmış yükleme ise istek bittiğinde — CSRF/oturum/Origin reddi, oran
sınırı, 404/405, rota tanısı ya da rotanın dosyayı taşımadan yanıt vermesi
dahil. Rota dosyayı aynı istekte taşıdıysa silme etkisizdir; geçici yol
sonraki isteklerde geçerli değildir. Yalnız süreç istek ortasında sonlanırsa
(ölümcül tanı, sinyal, çökme) dosya yetim kalır ve aşağıdaki yaş tabanlı
süpürmeye düşer.

Native web worker, `sunucu başlat` dinleyiciyi kurduktan sonra ve çalışırken
en sık 5 dakikada bir, `.zee/yuklemeler` altında yalnız runtime adlandırmasına
(64 küçük onaltılık karakter + `.parca`) uyan, sembolik bağ olmayan ve son
değişikliği 30 dakikadan (K-391 öncesi 15) eski normal dosyaları silmek ZORUNDADIR. Eşik, canlı
bir yüklemenin son yazımından sonra yaşayabileceği en uzun sürenin (gövde okuma
son tarihi, rota çalıştırma bütçesi ve yanıt yazımı) en az on katıdır; aynı
kökü paylaşan başka worker'ın canlı yüklemesi kilit olmadan korunur ve
eşzamanlı süpürmeler birbirini bozmaz. Başka adlı dosyaya, alt dizine, bağa ve
gelecek tarihli dosyaya dokunmak YASAKTIR; tek tur en çok 10 000 girdi inceler.

## Multipart form yüklemesi — K-378

Normatif kaynak: [RFC-0041](../rfcs/0041-ikili-yanit-ve-ek-akisi.md) katman B,
[ADR-163](../adr/163-ikili-yanit-multipart-ve-ek-turu-kaydi.md). JavaScript'siz
HTML formu (`enctype="multipart/form-data"`, gizli `_csrf` alanı dosya
alanından önce) tek dosya yükleyebilir.

- Yol yalnız proje bildirimiyle açılır: `çok_parçalı_yükleme doğru olsun`
  (`web-oturumu` yetkinliği ZORUNLU, aksi P015; mantıksal olmayan değer P001).
  Bildirimsiz projede ve `GET`/`HEAD` isteğinde multipart gövde bugünkü gibi
  64 KiB metin/form yolunda kalır. `application/octet-stream` + `X-Zee-CSRF`
  yolu her iki durumda da değişmez. Bu seçim TANIMLIDIR.
- `Content-Type` tek ve `multipart/form-data` olmak; tek `boundary`
  parametresi (RFC 2046 karakterleri, 1–70) taşımak ZORUNDADIR; başka ya da
  yinelenen parametre 400'dür. `Content-Length` 16 MiB + 64 KiB'ı aşarsa gövde
  okunmadan 413 döner. Oturum çerezi yoksa gövde okunmadan 403 döner.
- Gövde tek geçişte, belleğe alınmadan ayrıştırılır. En çok 8 parça, tam bir
  dosya parçası; parça başlık bloğu ≤ 8 KiB ve ≤ 8 satır; yalnız
  `Content-Disposition: form-data; name=…[; filename=…|filename*=UTF-8''…]` ve
  isteğe bağlı `Content-Type` tanınır. `Content-Transfer-Encoding`, bilinmeyen
  başlık ya da parametre, başlık katlaması, yinelenen alan adı, `yukleme_` ile
  başlayan alan adı, UTF-8 olmayan ya da NUL taşıyan (K-516) metin alanı, 1 KiB'ı aşan
  önsöz/sonsöz, sınırdan sonra CRLF/`--` dışı bayt, iki dosya ve
  kapanış sınırı olmadan biten gövde YASAKTIR (400). 16 MiB'ı aşan dosya 413.
- K-391 ([ADR-168](../adr/168-istek-boyut-sinirlari-ve-govde-asimi.md)):
  metin alanları sıradan form alanıdır. Dosya parçası isteğe bağlıdır;
  yalnız metin alanlı form kabul edilir ve rotaya urlencoded formla aynı
  `istek` alanlarını verir. Alan başına tavan yoktur; bütün metin alanı
  değerlerinin ham UTF-8 bayt toplamı isteğin form bütçesini (64 KiB ya da
  spec/11 §5 rota bazlı geniş bütçe) aşarsa
  akış 413 ile durur. Türkçe metin bu yolda yüzde kaçışıyla şişmez. Dosyasız
  formda CSRF yorumlayıcının olağan `_csrf` form denetimindedir. Bu sözleşme
  ZORUNLUDUR.
- `_csrf` metin alanı dosya parçasından önce gelmek ve oturumun belirteciyle
  sabit zamanlı eşleşmek ZORUNDADIR; aksi hâlde dosya baytı diske hiç
  yazılmadan 403 döner (oturum gövdeden önce yüklenir; başarısız deneme CSRF
  oran sınırına sayılır). Bu yolda `X-Zee-CSRF` başlığı yok sayılır.
- Dosya parçası yukarıdaki binary gövdeyle aynı yükleyiciye akar (`.parca`,
  `0600`, SHA-256, istek sonu silme, yaş süpürmesi); red yanıtından ve
  spec/11 §5 gövde aşımı rotasından önce kısmi dosya silinir. Dosya
  parçası varsa rota bugünkü üç alana ek olarak `yukleme_dosya_adi`
  (doğrulanmış basename; geçersizse boş — CR/LF, tırnak, yön karakteri, `..`)
  ve `yukleme_bildirilen_tur` (beyan edilen tür; güvenilmez, ASCII ≤ 127 bayt
  ya da boş) alanlarını ve diğer metin alanlarını `istek` sözlüğünde görür.
  Dosya adı hiçbir koşulda disk yoluna girmez. Bu sözleşme ZORUNLUDUR.
- K-391 Dilim 2: multipart gövdesinin okuma son tarihi bağlantı kabulünden
  `10 sn + alınan bayt / 128 KiB/s`'dir. Bütçe yalnız gerçekten alınan baytla
  büyür (bayt damlatan istemci süre kazanamaz) ve `10 sn + Content-Length /
  128 KiB/s` ile (en çok 146 sn) sınırlıdır; başlık bloğu 10 sn mutlak kalır.
  Bu kural ZORUNLUDUR. Urlencoded ve `application/octet-stream` gövdesi 10 sn
  mutlak kalır (spec/11 §5).

## Beklenen dosya işlemleri

```text
kaynak dosyasını hedef yoluna atomik taşımayı dene
yol dosyasını silmeyi dene
dizin yolundaki dosyaları listelemeyi dene
yol dosyasının sha256 özetini almayı dene
yol dosyasının ilk N baytını onaltılık okumayı dene
```

İlk iki ifade `TamSayı sonucu`, listeleme `Metin listesi sonucu`, özetleme
`Metin sonucu` döndürür. Beklenen IO arızaları C013 kodlu `Hata` değeridir;
worker'ı düşürmez. Taşıma var olan hedefi ASLA ezmez ve aynı dosya sistemi
içindeki rename görünürlük sınırını kullanır. Silme bulunmayan hedefte başarılı
`0`, sildiğinde `1` döndürür. Listeleme yalnız dizinin doğrudan normal
dosyalarını, göreli ve sıralı verir; symlink/dizin döndürmez. Özetleme en çok
32 MiB'ı akışla okur (K-401; önce yükleme tavanı 16 MiB idi).

ZORUNLU (K-570): Taşıma, hedef adını yalnız boşsa alır. İlk denetimden sonra
başka bir yazar hedefi oluşturursa doğrudan taşıma da aygıtlar arası kopyanın
son adımı da C013 ile sonuçlanır. Kaynak ve diğer yazarın dosyası korunur,
geçici kopya kaldırılır. Sistem bu koşulu tek adımda uygulayamıyorsa
taşıma başarısız olur.

ZORUNLU (K-401): Eylem dışındaki taşıma geri alma kaydı tutmaz ve içeriği
belleğe OKUMAZ; boyut sınırı yoktur, 16 MiB veri okuma sınırını aşan dosya da
taşınır. Eylem içindeki taşıma geri alma için içeriği kilit altında okur ve
16 MiB veri okuma sınırına bağlı kalır; aşan dosya C013 verir, kaynak yerinde
kalır ve hedef oluşmaz. No-clobber ve proje kökü kuralları iki kipte de
aynıdır.

K-329 uyarınca kaynak ile hedef ayrı bağlama noktalarındaysa (`rename`
`EXDEV` verir; ör. systemd `ReadWritePaths=` her yolu ayrı bind mount eder)
runtime taşımayı hedef klasöründeki geçici dosyaya akışlı kopya, kaynağın
izin/sahip/ACL/xattr bilgisi ve fsync, aynı klasörde atomik adlandırma, hedef
klasörü fsync ve en son kaynağın silinmesiyle tamamlamak ZORUNDADIR. Hedef
yine tek adımda bütün olarak görünür; yayından önceki arızada geçici dosya
silinir ve kaynak korunur, kaynak silinemezse yayımlanan hedef geri çekilir.
EXDEV dışındaki arızalar ve no-clobber reddi bugünkü C013 sonucunu verir.
Geri düşüş kopya maliyetini taşır; yükleme dizini ile hedefi aynı bağlama
altında tutmak hızlı yoldur.

K-333 (RFC-0036, ADR-159) uyarınca imza okuması dosyanın ilk N baytını
küçük harf, ayraçsız onaltılık `Metin sonucu` olarak verir; dosya daha
kısaysa olan kadarını, boş dosyada `""` döndürür. N TamSayı olmak
ZORUNDADIR (aksi T034 tür hatası) ve 1 ile 64 arasında olmak ZORUNDADIR;
dışındaki değer dosyaya dokunmadan C013 başarısız Sonuç verir. Yol kuralı
özetlemeyle aynıdır; normal dosya olmayan hedef C013 ile reddedilir. Okuma
`dosya-okuma` yetkinliğine bağlıdır ve IO izinde `dosya_ilk_baytlari` olayı
exact yol + N argümanıyla yer alır. İmza eşleşmesi içeriğin zararsız olduğunu
kanıtlamaz; tür tablosu ve karşılaştırma ürünün sorumluluğundadır.

Bu işlemler sırasıyla `dosya-yazma`/`dosya-okuma` yetkinliklerine bağlıdır,
IO trace/replay'de exact argüman ve sonuçla yer alır ve eylem savepoint'ini
korur. Aynı eylem içinde PostgreSQL ve dosya yazımı yine YASAKTIR.

## Kodlanmış içerik ve aralıklı okuma — K-389

Normatif kaynak: RFC-0043 Dilim 1, ADR-167.

ZORUNLU (K-389): `<yol> dosyasının <konum> baytından <n> baytını metin olarak
okumayı dene` ve `… base64 okumayı dene` `konum` ≥ 0 ve 1 ≤ `n` ≤ 1 048 576
TamSayılarını ister; dışındaki değer dosyaya dokunmadan C013 başarısız Sonuç
verir. Dosya sonu aşılırsa olan kadarı, konum dosya sonundaysa `""` döner.
Okuma `dosya-okuma` yetkinliğine ve özetlemeyle aynı yol kuralına bağlıdır;
normal dosya olmayan hedef C013'tür.

YASAK (K-389): Metin kipinde geçersiz UTF-8'i `U+FFFD` ile onarmak ya da
atlamak. Aralık çok baytlı diziyi bölerse ya da içerik UTF-8 değilse sonuç
C032 `tür: utf8`, `konum` = ilk geçersiz baytın dosya içi konumudur; ikili
ya da 8bit içerik `base64 okumayı dene` ile RFC 4648 §4 dolgulu base64
`Metin` olarak alınır.

ZORUNLU (K-389): `<içerik> base64 çözerek <yol> dosyasına yazmayı dene` ve
`quoted_printable` biçimi içeriği IO'dan önce bütünüyle çözer; çözme hatası
hedefe dokunmadan C032'dir ve `Hata` verisi `tür` (`alfabe`, `dolgu`,
`uzunluk`, `kaçış`, `satır_sonu`, `boyut_aşımı`) ile varsa girdi içi `konum`
taşır; mesaj girdinin kendisini taşımaz. MIME base64'te yalnız CR, LF,
boşluk ve sekme atlanır; dolgu zorunlu ve yalnız sondadır; kanonik olmayan
dolgu bitleri reddedilir. Quoted-printable'da `=XY` büyük/küçük onaltılıktır,
`=`+CRLF yumuşak satır sonudur, satır sonu boşluk/sekmesi atılır, sert CRLF
aynen yazılır; bozuk `=` dizisi, çıplak CR/LF ve yazdırılabilir ASCII dışı
karakter katı rettir. Çağrı başına çözülen çıktı 1 MiB'ı aşamaz ve ayırmadan
önce denetlenir.

ZORUNLU (K-389): `yazmayı dene` yeni dosya yazar; var olan hedef (dosya,
dizin ya da sembolik bağ) kilit altında görülürse ezilmeden C013 `hedef
dosyası zaten var` döner. `eklemeyi dene` spec/08 eklemesiyle aynı kilitli,
atomik oku-birleştir-değiştir modelidir ve hedef yoksa oluşturur. İkisi de
hedefin toplam boyutunu 32 MiB (33 554 432 bayt; K-395 öncesi bu bölümün 16
MiB yükleme/özet tavanı) ile sınırlar; tam sınıra ulaşan çağrı kabul edilir,
aşan çağrı hiçbir bayt yazmaz. Dosya yanıtı ve dosya özeti tavanları da
K-401 ile 32 MiB'tır; yükleme tavanı 16 MiB kalır. Başarı `Metin sözlüğü sonucu` `yol`, `sha256`
(hedefin bütün içeriği) ve `bayt` (toplam) verir — A2c ve web yükleme
tutamağıyla aynı biçim; `yol` dosya yanıtına ve SMTP ek listesine doğrudan
verilir. İşlem `dosya-yazma` yetkinliğine bağlıdır. Eylem içinde `yazmayı
dene` savepoint'e yeni dosya olarak kaydedilir ve geri almada silinir;
`eklemeyi dene` eylem içinde C013'tür; aynı eylemde PostgreSQL yazımıyla
birlikte kullanım YASAKTIR.

ZORUNLU (K-408): `<kaynak> dosyasını base64 satırlarıyla <hedef> dosyasına
eklemeyi dene` kaynak dosyanın RFC 2045 satırlı base64 kodlamasını (spec/12
§9 A2d biçimi: son satır dışında tam 76 karakter, her satır CRLF ile biter)
hedefin sonuna ekler ve `Sonuç<TamSayı>` olarak yazılan bayt sayısını verir:
b kaynak boyuysa e = 4·⌈b/3⌉, T = e + 2·⌈e/76⌉; boş kaynak 0 bayt ekler.
Hedefe eklenen baytlar aynı kaynağın `bağlantıya aktarmayı dene` çıktısıyla
bayt bayt aynıdır. Kodlanmış içerik Zee `Metin`i olmaz ve değer zarfına
sayılmaz; kaynak parçalarla akışla okunur. Ekleme `eklemeyi dene` ile aynı
kilitli, atomik oku-birleştir-değiştir modelidir (spec/08): var olan hedef
içeriği korunur ve okuyucu eski ya da yeni bütünü görür. Kaynak en çok
32 MiB (33 554 432 bayt), hedefin eklemeden sonraki toplamı en çok 32 MiB
olabilir; tam sınıra ulaşan çağrı kabul edilir, aşan çağrı, eylem içindeki
çağrı, kaynağı ya da hedefi normal dosya olmayan çağrı ve okuma sırasında
boyu değişen kaynak hiçbir bayt yayımlamadan C013'tür. Kaynak `dosya-okuma`
(`veri:` yolunda `veri-okuma`), hedef `dosya-yazma` (`veri:` yolunda
`veri-yazma`) ister; iki yol da proje dosya sınırından ya da paylaşılan veri
kökünden ayrı ayrı denetlenir. IO izine `dosyaya_base64_satirlari_ekle`
olayı yalnız `[kaynak, hedef]` yolları ve yazılan bayt sayısıyla girer;
içerik ize yazılmaz.

TANIMLI (K-389): `<metin>in sha256 özeti` UTF-8 baytlarının SHA-256'sını 64
küçük harf onaltılık `Metin` olarak verir (satır sonu dönüşümü yok); saf ve
yetkinliksizdir, aynı içerikli dosyanın `sha256 özetini almayı dene`
sonucuna eşittir. Metin dışı nesne derlemede tür hatasıdır.

AÇIK (K-389): Çağrılar arası yarım base64 dörtlüsü saklanmaz; akışlı
eklemede her çağrı tam dörtlülerden, QP'de tam satırlardan oluşmalıdır.

## Veri köküne ham kopya — K-423

ZORUNLU (K-423): `KAYNAK dosyasını HEDEF dosyasına akışla kopyalamayı dene`,
Linux ve macOS'ta en çok 32 MiB ham baytı yeni bir `veri:` dosyasına
aktarır. `Sonuç<TamSayı>` tamamlanan bayt sayısıdır. Kaynağa
`dosya-okuma` veya `veri-okuma`, hedefe `veri-yazma` gerekir. Kaynak,
bağ izlenmeden açılmış normal ve tek sert bağlı dosya olmalıdır. Hedef
ezilmeden bütün içerik eşzamanlandıktan sonra bir adlandırmayla görünür,
kaynak kalır. Hedefin azami izni 0640'tır ve `umask` daha dar izin
verebilir. Hedef grubu dosya sistemi tarafından belirlenir. Yerel hedef,
taşma ve okuma sırasında boy değişimi C013 ile reddedilir. İz yalnız iki
uygulama yolunu ve işlem sonucunu taşır.

ZORUNLU (K-426): Eylem içinde aynı ham kopya en çok 16 MiB kaynağa
uygulanır. Eylem başarısız olursa yeni hedef, aynı bütünlük denetimli
geri alma yoluyla kaldırılır. Araya başka yazar girmişse onun verisi
ezilmez. Aynı eylemde PostgreSQL yazımı ve ham dosya kopyası birleştirilmez.
Sınır aşımında hedef oluşturulmadan C013 döner.

ZORUNLU (K-423, K-422): Ham kopya hedefi her zaman `veri:` yaprağı
olduğundan işlem veri kökü tek-bağ kipinde koşar. Hedef klasördeki yazma
kilidi bağ izlenmeden ve bloklamadan açılan, normal ve tek sert bağlı
dosya olmalıdır; aksi hâlde C013 döner ve hedef oluşmaz. Geçici dosya
yalnız yeni yaratılır, yayım var olan hedefi (sert bağlı dış dosya dahil)
ne ezer ne okur. Yayım sonrası geri çekme yalnız dizin girdisini kaldırır.

## Bellekteki metin ↔ bayt — K-402

Normatif kaynak: RFC-0043 Dilim 2, ADR-167 eki (K-402).

TANIMLI (K-402): `<metin>in utf8 bayt sayısı` metnin UTF-8 kodlamasındaki
oktet sayısını `TamSayı` olarak verir (`"ç"` 2, `"😀"` 4, `""` 0);
`uzunluğu` harf (Unicode skaler değer) saymayı sürdürür. SMTP/IMAP oktet
sınırları bu değerle denetlenir.

ZORUNLU (K-402): `<metin>in base64 karşılığı` metnin UTF-8 baytlarını
RFC 4648 §4 standart alfabesiyle, dolgu (`=`) her zaman yazılarak, satır
kırmadan kodlar ve toplamdır. Çıktı spec/24 metin sınırını aşacaksa
ayırmadan önce C024 çalışma hatası olur.

ZORUNLU (K-402): `<kod>un base64 çözümünü almayı dene` tek satır protokol
alanını (AUTH PLAIN, IMAP AUTHENTICATE) katı çözer ve `Sonuç<Metin>` verir.
Dolgu zorunludur; alfabe dışı karakter (CR, LF, boşluk, sekme dahil),
ortada ya da fazla dolgu, 4'e bölünmeyen uzunluk ve kanonik olmayan dolgu
bitleri C032 başarısız Sonuç'tur (`tür`: `alfabe`, `dolgu`, `uzunluk`;
`konum` girdi içi bayt konumu). Çözülen çıktı 1 MiB'ı aşamaz ve ayırmadan
önce denetlenir (`boyut_aşımı`). Çözülen baytlar katı UTF-8 olmalıdır;
geçersiz dizi `U+FFFD` ile onarılmaz, C032 `tür: utf8` ve ilk geçersiz
baytın konumunu verir. NUL ve BOM geçerli UTF-8'dir, olduğu gibi çözülür.
Hata mesajı ve verisi girdiyi ya da çözülmüş içeriği taşımaz.

TANIMLI (K-402): `<harf>in kod noktası` tek bir Unicode skaler değerden
oluşan `Metin`in sayısal değerini `TamSayı` olarak verir. Boş ya da çok
harfli metin programcı hatasıdır ve C032 çalışma hatası olur (`harfleri`
ile ayrılmış öğede oluşmaz).

ZORUNLU (K-402): `<sayı>nın kod noktası harfini almayı dene` 0–1 114 111
aralığında ve vekil aralığı (55 296–57 343) dışındaki değer için tek harfli
`Metin` başarısı, diğer her değer için C032 `tür: kod_noktası` başarısız
Sonuç verir. NUL (0) ve CR (13) gibi kaçışla yazılamayan karakterler bu
yolla üretilir.

ZORUNLU (K-402): Bu bölümün ve `sha256 özeti`nin dönüşümleri saftır:
yetkinlik istemez, IO izine olay yazmaz, replay'de aynı girdiye aynı
çıktıyı verir. Metin (kod noktası harfinde TamSayı) dışı nesne derlemede
tür hatasıdır.

AÇIK (K-402): `base64url` ürün kanıtı olmadığından açılmadı (DKIM anahtar/özet
biçimleri K-390 host yüzeyindedir). Onaltılık dönüşüm ve ham bayt değeri K-459
ile açıldı (aşağıda); dosya içeriği Zee'ye yine dosya tutamağıyla taşınır.

## Baytlar değer türü — K-459

Normatif kaynak: RFC-0050 Dilim A, ADR-185 (K-459).

TANIMLI (K-459): `Baytlar` 0–255 oktetlerin sıralı, değişmez değeridir. Atama,
parametre geçişi ve dönüş gözlemlenebilir biçimde kopyadır (spec/17).
`boş baytlar` 0 baytlık değerdir. İşlem imzasında `Baytlar`, `Baytlar sonucu`
ve `Baytlar seçeneği` yazılır. `Baytlar` liste öğesi, sözlük değeri, yapı
alanı ve `göre` konusu OLAMAZ; her biri derleme tanısıdır.

ZORUNLU (K-459): `"<haneler>" onaltılık baytları` yalnız metin değişmezinden
kurulur ve biçimi derlemede denetlenir. Bozuk değişmez ve değişmez olmayan
nesne S015'tir; çalışma anı girdisi `onaltılık baytlarını almayı dene` ister.

ZORUNLU (K-459): `<kod>un onaltılık baytlarını almayı dene` `Sonuç<Baytlar>`
verir ve katıdır: yalnız `0-9a-fA-F` hane çiftleri ve çiftler ARASINDA tek
boşluk kabul edilir. Tek sayıda hane, alfabe dışı karakter, baştaki ya da
sondaki boşluk ve çift boşluk C032 `tür: biçim` ve ilk hatalı baytın
`konum`uyla başarısız Sonuç'tur. Boş metin boş `Baytlar`dır.

ZORUNLU (K-459): `<kod>un base64 baytlarını almayı dene` K-402'nin tek satır
katı base64 kurallarıyla çözer ve `Sonuç<Baytlar>` verir; çözülen baytların
UTF-8 olması GEREKMEZ.

ZORUNLU (K-459): `<baytlar>ın utf8 metnini almayı dene` katı UTF-8 çözer ve
`Sonuç<Metin>` verir. Geçersiz dizi `U+FFFD` ile onarılmaz; C032 `tür: utf8`
ve ilk geçersiz baytın konumu döner. NUL ve BOM geçerlidir.

TANIMLI (K-459): `<metin>in utf8 baytları` (`Baytlar`), `<baytlar>ın bayt
sayısı` (`TamSayı`), `<baytlar>ın onaltılık karşılığı` (küçük harfli,
ayırıcısız `Metin`) ve `<baytlar>ın base64 karşılığı` (dolgulu RFC 4648 §4)
toplamdır. İki `Baytlar`ın eşitliği bayt bayt eşitliktir; büyüklük
karşılaştırması ve başka türle eşitlik T001'dir.

ZORUNLU (K-459): Bütün parçaları `Baytlar` olan `ile` zinciri parçaların
sırayla birleşimi olan `Baytlar`ı verir. En az bir parçası başka türden olan
zincir metne birleşir; `Baytlar` parçası zincire değer metniyle katılır.

ZORUNLU (K-459): Tek `Baytlar` değeri 16 MiB'ı AŞAMAZ. Birleştirme ve kodlama
çıktısının boyu ayırmadan ÖNCE denetlenir; aşım C024 çalışma hatasıdır.
Çözülen içerik aynı tavanla sınırlıdır.

YASAK (K-459): `Baytlar`ın değer metni içeriği göstermez: `yaz`, `metni` ve
karışık `ile` zinciri yalnız `<N bayt>` özetini taşır. İçerik metne yalnız
açık `onaltılık karşılığı` ya da `base64 karşılığı` ile çıkar.
`<yol> dosyasına <baytlar> yaz` T025'tir. Hata mesajı ve verisi girdiyi ya da
çözülen içeriği taşımaz.

ZORUNLU (K-459): Bu bölümün dönüşümleri saftır: yetkinlik istemez ve IO izine
olay yazmaz.

ZORUNLU (K-459): `<baytlar>ın <konum> baytından <biçim> okumayı dene`
`Sonuç<TamSayı>` verir. Konum sıfır tabanlıdır. Biçim `u8`, `u16be` ya da
`u32be`dir: 1, 2 ya da 4 baytlık işaretsiz, büyük uçlu (ağ sırası) tamsayı.
Değer her zaman `0 ≤ değer < 2³²` aralığındadır; negatife dönmez. Bilinmeyen
biçim S015 derleme tanısıdır.

ZORUNLU (K-459): `<baytlar>ın <konum> baytından <n> baytını okumayı dene`
`Sonuç<Baytlar>` verir: kaynağın `[konum, konum + n)` aralığının kopyası.
`n = 0` geçerlidir ve `konum` içeriğin boyuna eşit olabilir.

ZORUNLU (K-459): Konumlu okuma aralığı okumadan ÖNCE denetler ve sınır dışına
erişmez. `konum + boy` içeriğin boyunu aşarsa C032 `tür: eksik` ve `konum`
(içeriğin boyuyla sınırlı istenen konum); konum ya da bayt sayısı negatifse
C032 `tür: aralık` başarısız Sonuç döner. Toplam taşması `eksik`tir. Dilim
yalnız var olan baytlar kadar yer ayırır; bildirilen boy belleği büyütemez.
Hata çalışma hatası değildir ve içeriği taşımaz.

ZORUNLU (K-459): Konumlu okumada kaynak `Baytlar`, konum ve bayt sayısı
`TamSayı` OLMAK ZORUNDADIR; başka tür T017'dir. Okuma saftır.

ZORUNLU (K-459): `<sayı>nın <biçim> baytlarını almayı dene` `Sonuç<Baytlar>`
verir: `TamSayı` değerin `u8`, `u16be` ya da `u32be` biçimindeki 1, 2 ya da 4
baytlık işaretsiz, büyük uçlu yazımı. Yazılan değer aynı biçimle konumlu
okununca geri gelir. Bilinmeyen biçim S015, `TamSayı` olmayan değer T014'tür.
Yazım saftır.

ZORUNLU (K-459): Yazımda değer biçimin aralığında değilse (negatif ya da
`256^boy` ve üstü) sonuç C032 `tür: aralık` başarısız Sonuçtur. Değer
kırpılmaz ve sarmalanmaz; hata değeri taşımaz ve çalışma hatası değildir.

TANIMLI (K-459): Kendisiyle başlayan `Baytlar` birleştirmesiyle yeniden
bağlanan değişken (`x x ile y olsun`) yerinde büyür; kural spec/24'teki metin
kuralının eşidir. Sağ parçalar `Birlestir` sırasıyla ve büyümeden ÖNCE bir kez
değerlendirilir; toplam boy ayırmadan önce 16 MiB ile denetlenir; zarftan
yalnız tampon kapasitesindeki artış tüketilir ve döngü birikimi doğrusal
kalır. Bütçe tükenirse değişken değişmeden C024 üretilir. Büyüme gözlemlenemez:
kopya ve çağıranın değeri değişmez. `Baytlar` değişkenine metin bağlamak
T002'dir.

ZORUNLU (K-460): `<baytlar>ın sha256 baytları` girdinin SHA-256 özetini (FIPS
180-4) 32 baytlık `Baytlar` olarak verir. Özet ham baytlar üzerindedir; metnin
`sha256 özeti` değişmez ve aynı girdinin UTF-8 baytları için aynı değerin
onaltılık yazımıdır. `Metin` üzerinde `sha256 baytları` T014'tür. Özellik
saftır: yetkinlik istemez ve IO izine olay yazmaz.

ZORUNLU (K-460): İki `Baytlar`ın eşitliği sabit zamanlıdır: boylar eşitse
karşılaştırma süresi içerikten ve ilk farklı baytın yerinden bağımsızdır.
Farklı boy eşit değildir ve boy gizli sayılmaz. Eşitliğin sonucu bayt bayt
eşitliktir; `Baytlar` için büyüklük karşılaştırması yoktur.

ZORUNLU (K-460): `<n> rastgele bayt` işletim sisteminin kriptografik
üretecinden `n` baytlık `Baytlar` verir. `n` `TamSayı`dır ve 1–65 536
aralığındadır; aralık dışı boy, üretecin yanıt vermemesi ve kapalı
`kriptografi` yetkinliği çalışmayı C028 ile durdurur. Zayıf kaynağa, saate ya
da tohumlu üretece düşmek YASAKTIR. Playground üretmez (C028).

TANIMLI (K-460): Deterministik `zee-io-1` profilinde rastgele baytlar
sayaçtan türetilir: aynı program aynı baytları üretir ve ardışık çağrılar
farklı değer verir. IO izi `rastgele_baytlar` olayına boyu ve üretilen
baytları yazar; yeniden oynatma aynı değeri verir. Hermetik değerler gizlilik
sağlamaz.

TANIMLI (K-460): `Sır` 1–255 baytlık, değişmez anahtar malzemesidir.
`<n> rastgele sır` işletim sisteminin kriptografik üretecinden (`kriptografi`
yetkinliği), `<baytlar>ın sırrı` bir `Baytlar`ın kopyasından `Sır` verir;
`<sır>ın ifşa edilmiş baytları` içeriği `Baytlar` olarak veren tek çıkıştır.
Dönüşümler saftır. Boy dışı giriş, üretecin yanıt vermemesi ve kapalı
yetkinlik çalışmayı C028 ile durdurur.

ZORUNLU (K-460): `Sır`ın değer metni `<sır>`dır: içeriği de boyu da
göstermez. `Sır`ı yazmak, `ile` zincirine katmak ve dosyaya göndermek T071
derleme hatasıdır. `Sır` liste öğesi, sözlük değeri ve yapı alanı olamaz;
yalnız `Sonuç` ve `Seçenek` içinde taşınabilir (`Sır sonucu`, `Sır seçeneği`).
İşlem parametresi ve dönüş türü olabilir.

ZORUNLU (K-460): İki `Sır`ın eşitliği sabit zamanlıdır ve içerikle boya
bakar. `Sır` ile `Baytlar` eşitliği ve `Sır` üzerinde büyüklük karşılaştırması
T001'dir; `Baytlar` özellikleri `Sır`a uygulanamaz (T014).

ZORUNLU (K-460): `Sır`ın tamponu düşerken sıfırlanır; her kopya ayrı
tampondur ve ayrı sıfırlanır.

ZORUNLU (K-460): IO izi `rastgele_sir` olayına yalnız boyu ve başarı durumunu
yazar; içerik ize YAZILMAZ. Bu olayı taşıyan iz yeniden oynatılamaz: oynatıcı
C028 ile durur ve başka bir değer üretmez. Deterministik `zee-io-1` profilinde
sır sayaçtan türetilir ve gizlilik sağlamaz.

ZORUNLU (K-460): `<özel> <karşı açık> ile x25519 ortak sırrını almayı dene`
RFC 7748 X25519 ortak sırrını `Sonuç<Sır>` olarak verir. Özel anahtar `Sır`,
karşı açık anahtar `Baytlar`dır; biri 32 bayt değilse sonuç C035
`tür: uzunluk`, ortak sır sıfırsa (düşük dereceli açık anahtar) C035
`tür: zayıf_anahtar` başarısız Sonuçtur. `<özel>in x25519 açık anahtarı` 32
baytlık `Baytlar` verir; özel anahtar 32 bayt değilse çalışma C028 ile durur.

ZORUNLU (K-460): `<girdi> <tuz> <bilgi> ile <n> baytlık hkdf sırrını almayı
dene` RFC 5869 HKDF-SHA256 çıktısını `Sonuç<Sır>` olarak verir. Girdi `Sır`,
tuz ve bilgi `Baytlar`dır ve boş olabilir; `n` 1–255 dışındaysa sonuç C035
`tür: uzunluk`tur.

ZORUNLU (K-460): `<sır>ın <k> baytından <n> baytlık sırrı` sırrın sıfır
tabanlı `k` konumundan `n` baytını ayrı bir `Sır` olarak verir; sırrın
sınırları dışına taşan ya da boş dilim çalışmayı C028 ile durdurur.

TANIMLI (K-460): Anahtar anlaşması, türetme ve sır dilimi saftır: IO izine
olay yazmaz, hata değeri girdi ya da çıktı içeriği taşımaz. `kriptografi`
yetkinliği ister. Playground anahtar anlaşması ve türetme yapmaz (C028).

ZORUNLU (K-460): `<anahtar> <nonce> <ek> <açık> ile chacha20 mühürlemeyi
dene` RFC 8439 ChaCha20-Poly1305 ile mühürler ve şifreli metni, sonunda 16
baytlık etiketle, `Sonuç<Baytlar>` olarak verir. Anahtar 32 baytlık `Sır`,
nonce 12 baytlık `Baytlar`, ek veri ve açık metin `Baytlar`dır ve boş
olabilir. Anahtar ya da nonce boyu yanlışsa, ya da çıktı `Baytlar` tavanını
aşacaksa sonuç C035 `tür: uzunluk`tur.

ZORUNLU (K-460): `<anahtar> <nonce> <ek> <mühür> ile chacha20 açmayı dene`
mührü doğrular ve açık metni `Sonuç<Baytlar>` olarak verir. Doğrulanamayan
mühür C035 `tür: doğrulama` başarısız Sonuçtur: yanlış anahtar, nonce, ek
veri, bozuk ya da kırpılmış şifreli metin ve etiket aynı hatayı verir ve
açık metnin hiçbir baytı dönmez.

TANIMLI (K-460): Mühürleme ve açma saftır: IO izine olay yazmaz, hata değeri
girdi ya da çıktı içeriği taşımaz. `kriptografi` yetkinliği ister.

AÇIK (K-460): Sabit zamanlılık karşılaştırma adımının sözüdür; değerlerin
okunması, dallanma ve donanım için süre sözü verilmez. Rastgele bayt
`Baytlar`dır: düşerken sıfırlanmaz ve ize açık yazılır. `Sır`ın sıfırlanması
en iyi çabadır: yığındaki ara kopyaları, kayıtçıları ve takas alanını
kapsamaz, bellek kilitlenmez; `<baytlar>ın sırrı` kaynağı sıfırlamaz ve
`ifşa edilmiş baytları`nın döndüğü değer korunmaz. Eğri aritmetiğinin ve
HMAC'in süre davranışı sağlayıcı paketlerin sözüdür; dil açık anahtarın karşı
uca ait olduğunu doğrulamaz. Dil aynı anahtarla nonce tekrarını önlemez;
nonce'u ürün kurar. Açılan metin `Baytlar`dır ve sıfırlanmaz; akışlı
mühürleme yoktur (ADR-188/190/191/192).

AÇIK (K-459): Durum tutan okuyucu, uzunluk önekli alan okuma ve yazımı, küçük
uçlu, işaretli ve 64 bit biçimler ürün kanıtı olmadığından açılmadı
(ADR-186/187). Yapı alanı ve `base64url` açılmadı.

## Bağlantı ve dosyada sınırlı Baytlar G/Ç — K-473

TANIMLI (K-473): `bağlantıdan N baytı ham okumayı dene` o anki bağlantıda
tam N baytlık `Sonuç<Baytlar>` verir. Ardındaki baytları tüketmez. Negatif
N için C030 `geçersiz`, `bağlantı_satır_sınırı` aşılırsa okumadan
`boyut_aşımı` döner. İlk bayttan önce EOF `kapandı`, bir kısım geldikten
sonra EOF `eksik`, süre bitimi `zaman_aşımı` verir. Bu üç durumda
okuma yönü kapanır. N sıfırsa boş Baytlar döner ve bütçe yenilenmez.

ZORUNLU (K-473): `bağlantıya P baytlarını yazmayı dene` yalnız `Baytlar`
alır. `bağlantı_satır_sınırı` üzeri C030 `boyut_aşımı` verir. Başarıda
CRLF eklemeden sıraya giren bayt sayısı `Sonuç<TamSayı>` ile döner.
64 KiB kuyrukta yer yoksa görev bekler. Kısa yazımda yalnız kalan bölüm
yazılır. Yazma payı kabul edilen bayt başına bir kez işler. Sıfır bayt
pay vermez. İki bağlantı kalıbı da spec/12 §9 görev ve yetkinliklerine tabidir.

TANIMLI (K-473): `Y dosyasının K baytından N baytını ham okumayı dene`
sıfır tabanlı konumdan en çok N baytlık `Sonuç<Baytlar>` verir. Sona
taşınca kalan, sonda ve ötesinde boş değer döner. K negatifse, K + N
TamSayı sınırını aşarsa veya N 1–1.048.576 dışında ise dosya açılmadan
C013 döner. `P baytlarını Y dosyasına yazmayı dene` en çok 1 MiB
`Baytlar` değerini yeni dosyaya atomik yazar. Başarıda `yol`, `sha256`,
`bayt` içeren Metin sözlüğü Sonucu verir. Hedef varsa C013 döner ve
içerik korunur. K-389 yol ve okuma/yazma izinleri geçerlidir.

ZORUNLU (K-473): Ham G/Ç izi, içerik yerine uzunluk ve SHA-256 taşır.
Yazımı oynatmak aynı baytları gerektirir. Başarılı ham okumayı yeniden
oynatma, içerik izde bulunmadığından açık hatayla durur.

## Bellekteki MIME gövdesi — K-432

Normatif kaynak: RFC-0048, ADR-167 K-432 eki.

ZORUNLU (K-432): `<gövde>nin mime base64 çözümünü almayı dene` satırlı
MIME base64 gövdesini (RFC 2045 §6.8) çözer ve `Sonuç<Metin>` verir. CR,
LF, boşluk ve sekme her yerde atlanır; başka alfabe dışı karakter, ortada
ya da fazla dolgu, 4'e bölünmeyen uzunluk ve kanonik olmayan dolgu bitleri
C032 başarısız Sonuç'tur (`tür`: `alfabe`, `dolgu`, `uzunluk`; `konum`
girdi içi bayt konumu).

ZORUNLU (K-432): `<gövde>nin quoted_printable çözümünü almayı dene`
quoted-printable gövdeyi (RFC 2045 §6.7) çözer ve `Sonuç<Metin>` verir.
Satır sonu CRLF ya da LF'dir; sert satır sonu girdideki biçimiyle çıktıya
geçer, `=` ve ardından satır sonu yumuşak satır sonudur, satır sonundaki
boşluk ve sekme atılır. Bozuk `=` dizisi (`kaçış`), çıplak CR
(`satır_sonu`) ve yazdırılabilir ASCII dışı karakter (`alfabe`) C032
başarısız Sonuç'tur. Dosyaya çözerek yazma (K-389) CRLF katılığını korur.

ZORUNLU (K-432): İki çözümde de karakter kümesi kalıpta yazılmazsa UTF-8
katıdır: geçersiz dizi `U+FFFD` ile onarılmaz, C032 `tür: utf8` ve
çözülmüş baytlardaki ilk geçersiz konumu verir. `latin1 olarak`
(ISO-8859-1: bayt = kod noktası), `latin5 olarak` (ISO-8859-9: Latin-1'den
0xD0 Ğ, 0xDD İ, 0xDE Ş, 0xF0 ğ, 0xFD ı, 0xFE ş) ve `cp1254 olarak`
(Windows-1254: ISO-8859-9 ve 0x80–0x9F için WHATWG `index-windows-1254`)
toplamdır; her bayt tek harftir. Başka küme adı derlemede S015'tir.

ZORUNLU (K-432): Çözülen bayt dizisi ve sonuç metni spec/24 metin sınırını
aşamaz; tek baytlık kümede sonuç boyu ayırmadan önce hesaplanır. Aşım
çalışma hatası değil C032 `tür: boyut_aşımı` başarısız Sonuç'tur. Hata
mesajı ve verisi girdiyi ya da çözülmüş içeriği taşımaz.

ZORUNLU (K-432): `<metin>in quoted_printable karşılığı` metnin UTF-8
baytlarını quoted-printable'a kodlar ve toplamdır: 33–126 (`=` hariç)
aynen, satır sonundaki boşluk/sekme ve diğer her bayt büyük harf `=XY`
yazılır; kodlanmış satır yumuşak satır sonu dahil en çok 76 karakterdir ve
`=XY` bölünmez. Girdide CRLF varsa bütün satır sonları CRLF, yoksa LF
yazılır; çıplak CR `=0D` olur. Çıktı `quoted_printable çözümü` ile aynı
metne döner. Çıktı spec/24 metin sınırını aşacaksa ayırmadan önce C024
çalışma hatası olur.

ZORUNLU (K-432): Bu bölümün dönüşümleri saftır: yetkinlik istemez, IO
izine olay yazmaz, adım bütçesinden bayt başına değil çağrı başına pay
alır. `Metin` dışı nesne derlemede tür hatasıdır.

AÇIK (K-432): Onarımlı UTF-8, başka karakter kümeleri, RFC 2047 başlık
çözümü ve bellekte satırlı base64 kodlama ürün kaydı olmadığından
açılmadı.

## Bellekte JSON okuma ve URL bileşeni — K-448

Normatif kaynak: RFC-0049 dilim A.

ZORUNLU (K-448): `<belge>nin json <istenen> almayı dene` RFC 8259 JSON
belgesinin tamamını doğrular ve `Sonuç` verir. `istenen` kapalı kümedir:
`türünü` (`Metin`: `nesne`, `dizi`, `metin`, `sayı`, `mantıksal`, `boş`),
`alanlarını` (`Sözlük<Metin>`), `öğelerini` (`Liste<Metin>`), `metnini`
(çözülmüş `Metin`), `tam sayısını` (`TamSayı`), `ondalığını` (`Ondalık`).
Başka istek önerili S015, `Metin` dışı nesne T014'tür.

ZORUNLU (K-448): Alan ve öğe değerleri boşluksuz kanonik JSON metnidir: alan
sırası ve sayı yazımı korunur, metin en kısa kaçışla yazılır. Kanonik metin
kaynaktan uzun olamaz ve aynı kalıpla yeniden okunur. Bulunmayan alan
sözlükte yer almaz; `null` alan yer alır ve türü `boş`tur.

ZORUNLU (K-448): Tam sayı yalnız kesirsiz ve üssüz yazımdan, 64 bit aralıkta
okunur. Ondalık kayıpsızdır; 128 karakteri ya da mutlak değeri 128'i aşan
üssü olan sayı reddedilir. İkili kayan nokta kullanılmaz.

ZORUNLU (K-448): Ret C016 kodlu başarısız `Sonuç`tur; Hata verisinin `tür`
değeri `biçim`, `yinelenen_alan` (her derinlikte), `derinlik_aşımı` (64
düzey), `düğüm_aşımı` (65.536 değer), `boyut_aşımı` (1 MiB),
`tür_uyuşmazlığı` ya da `aralık`tır. Belge biçimi hatalarında `konum` sıfır
tabanlı bayt konumudur. Mesaj ve veri belgeden parça taşımaz.

ZORUNLU (K-448): `<metin>in url karşılığı` metnin UTF-8 baytlarını RFC 3986
§2.3 ayrılmamış kümesi (`A-Z a-z 0-9 - . _ ~`) dışında büyük onaltılık
`%XX` ile kodlar; boşluk `%20`, `+` `%2B` olur. Sonuç tek sorgu ya da yol
bileşenidir, bütün bir URL'ye uygulanmaz. Çıktı spec/24 metin sınırını
aşacaksa ayırmadan önce C024 çalışma hatası olur.

ZORUNLU (K-448): JSON okuma ve URL kodlama saftır: yetkinlik istemez ve IO
izine olay yazmaz. K-220 `HTTP JSON sözlüğünü okumayı dene` kalıbının
yetkinliği ve çıktısı değişmez.

AÇIK (K-448): JSON Schema, akışlı okuma ve URL çözme ürün kaydı olmadığından
açılmadı.

## Açık sınır

Dosya sistemi ile PostgreSQL arasında dağıtık ACID sözü yoktur. Ürün
`hazırlanıyor → hazır/hatalı` ile `siliniyor` durumlarını, iş anahtarını ve
restart uzlaştırmasını kurmak zorundadır. Birden çok dosya alanı, iç içe
`multipart/mixed`, antivirüs/içerik türü doğrulaması, production TLS/proxy yük limiti ve nesne deposu bu bölümün
sözü değildir.
