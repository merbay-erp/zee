# urun-h — e-posta sunucusu dogfood ürünü (K-355)

Ürün H, protokol motorları dahil bütünüyle zee ile yazılması hedeflenen bir
e-posta sunucusudur. Gerçek ürün özel depodadır; bu klasör
[RFC-0039](../../rfcs/0039-ag-sunucusu-yetkinligi.md) ağ sunucusu
yetkinliğinin depo içi kanıt aynasıdır. Köken: [KOKEN.md](KOKEN.md).

| Sürtünme | Kanıt | RFC-0039 katmanı |
|---|---|---|
| TCP dinleyicisi yok, tek bağlantı yüzeyi HTTP rotası (S036; K-381 ile çözüldü) | `korpus/f009-dinleyici-yok.dil` | A |
| Metin kaçışında `\r` yok, çıplak CR denetimi yazılamaz (S040) | `korpus/f004-cr-kacisi-yok.dil` | A (çalışma zamanı değişmezi) |
| Yerleşik büyük harf Türkçe yerel ayarlı (`MAİL`), ASCII katlama yok | `korpus/f001-yerel-ayarli-buyuk-harf.dil`, çözüm `korpus/f001-ascii-katlama-elle.dil` | D adayı |
| Adlı systemd soketi ve `Type=notify` yok; on soket sırasız geliyor (K-376, çözüldü: A1) | `dinleyici-devri/` | A1 (uygulandı) |
| Zee kodu adlı dinleyiciden bağlantı kabul edemiyor, satır okuma istem basıyor (F009/F010; K-381, çözüldü: A2a) | `baglanti-yankisi/`, `korpus/f009-dinleyici-yok.dil` | A2a (uygulandı) |
| Eski parolayla doğrulanmış ve henüz kaydedilmemiş giriş listeye yansımıyor (K-404, GB-225) | [Parola yarışı](korpus/k404-oturum-iptali.dil) ve [ürün kökeni](KOKEN.md) | Ortak depoda iki sırada sınandı. Ürüne aktarım açık. |
| Web arayüzü ek indiremiyor, JS'siz dosya yükleyemiyor, PDF/görsel dışı ek gönderemiyor (ZM-F022; K-378, çözüldü: RFC-0041 A, B, C) | `ek-akisi/` | RFC-0041 A, B, C (uygulandı) |
| Webmail e-posta istemcisi autoconfig XML'ini ve Apple yapılandırma profilini kayıtlı türle sunamıyor (ZM-F033; K-385, çözüldü: ADR-163 eki) | `istemci-yapilandirma/` | RFC-0041 A (tür kaydı satırı) |
| Bellekteki takvim metni `text/calendar` ile verilemiyor; GET rotası dosya yazamadığından takvim yayını `text/plain` iniyor (ZM-F048; K-406, çözüldü: ADR-163 eki) | `takvim-yayini/` | RFC-0041 A (tür kaydı, metin yanıtı) |
| Gelen iletinin ekleri çıkarılamıyor: blok dosyası parça parça okunamıyor, base64/QP gövde bayt olarak yazılamıyor, bellekte SHA-256 yok (ZM-F034/ZM-F024; K-389, çözüldü: RFC-0043 Dilim 1) | `ek-cikarma/`, `korpus/zm-r005-bellekte-sha256.dil` | D (RFC-0043 Dilim 1) |
| Ekleri yazan hizmetler ile sunan web ayrı proje kökleri; proje dosya sınırı paylaşılan depoyu engelliyor (ZM-F038; K-394, çözüldü: RFC-0045) | `paylasilan-depo/` | G (veri kökü yazımı) |
| Ubuntu 22.04'te ayrıcalıksız hizmet `fs.protected_hardlinks`'i okuyamadığından veri kökü C013 ile reddediliyor, ekli ileti saklanamıyor (ZM-F051; K-422, çözüldü: ADR-170 eki, tek-bağ yazımı) | `regression/security/veri-koku-sert-bag-ekleme.dil` | G (veri kökü yazımı) |
| Dosyayı bağlantıya RFC 2045 base64 satırlarıyla akıtan yüzey yok; 57 baytlık okuma döngüsü 16 MB ekte 29,6 sn + C024 (ZM-F040; K-396, çözüldü: RFC-0039 A2d) | `imap-govde-base64/` | G (yerleşik yüzey eksik) |
| `uzunluğu` harf sayar, UTF-8 oktet saymaz; IMAP literal/AUTH PLAIN/RFC 2047 bayt ve kod noktası işleri U+0000–04FF tablosuyla, tablo dışında U+FFFD ya da `?` (ZM-F023; K-402, çözüldü: RFC-0043 Dilim 2) | `korpus/zm-r004-uzunluk-oktet-saymaz.dil`, `korpus/zm-f023-*.dil` | D (RFC-0043 Dilim 2) |
| Türkçe-yoğun uzun ileti urlencoded formda 64 KiB'ı aşıp rota çalışmadan 413 alıyor (ZM-F037; K-391, çözüldü: ADR-168 Dilim 1); rota bazında 256 KiB form (ADR-168 Dilim 2) | `ileti-boyutu/` | RFC-0041 B (multipart metin alanı) |
| İleti gövdesi tek SQL parametresinin 64 KiB sınırı yüzünden 20 000 harflik parçalara bölünüyor (ZM-F036; K-391, çözüldü: ADR-168 Dilim 2) | `ileti-govdesi-sql/` | spec/25 kaynak sınırı |
| DNS sorgusu (MX/TXT/TLSA) yok; dış teslim, SPF/DKIM/DMARC ve DANE yanıtları dışarıdan verilen boş sözlükten geliyor (ZM-R006, S015; K-390, çözüldü: RFC-0044 B1a) | `korpus/zm-r006-mx-sorgusu-yok.dil` | RFC-0044 B1a (uygulandı) |
| Boş MX yanıtının durumunu ve doğrulamasını aynı sorgudan okuma (K-390/K-397, GB-219) | [STS örneği](korpus/zm-r006-bos-mx.dil) ve [kökeni](KOKEN.md) | RFC-0044 B4 (ayrıntılı MX uygulandı, ürün teslimi açık) |
| MX adına geçerli bir yol kurulan güven çapalarını seçme (K-397, GB-223) | [DANE-TA örneği](korpus/zm-f041-dane-ta.dil) ve [kökeni](KOKEN.md) | RFC-0044 B4c, yerel STARTTLS sınandı, internet teslimi açık |
| IMAP yanıtında okuma ve yazmanın aynı süreyi kullanması (ZM-ZEE-05, K-471) | [Üç milyon satırlık FETCH](imap-yazma-suresi/ana.dil) ve [köken](KOKEN.md) | ADR-165, GB-224. TCP ve TLS sınandı, ürün kurulumu açık |
| İkili IMAP parçaları için dosya oluşturma maliyeti (K-473) | [İki parçalı literal](imap-literal-baytlari/README.md) ve [dosyasız aktarım](imap-ham-baytlar/ana.dil) | RFC-0053 uygulandı, TCP ve TLS 1.2/1.3 |
| Giden ileti DKIM imzasız çıkıyor; imza ilkeli yok (ZM-F042, S015; K-397 Dilim 2, çözüldü: RFC-0044 B3, anahtar `dkim_anahtarları` + credential) | `korpus/zm-f042-dkim-imza-yok.dil` | RFC-0044 B3 (uygulandı, ADR-174) |
| 256 KiB üstü gövdenin DKIM `bh=`'si hesaplanamıyor; 400 KB ekli imzalı ileti İstenmeyen'e düşüyor, ekli giden ileti imzalanamıyor (ZM-F046, S015; K-397 Dilim 2, çözüldü: dosyadan akışlı simple/relaxed gövde özeti) | `korpus/zm-f046-dkim-govde-dosyadan.dil` | RFC-0044 B3 (uygulandı, ADR-174 §8) |
| Ekli giden iletinin gövdesi tek dosyada kurulamıyor (ek parçaları yalnız SMTP'ye akarken oluşuyor); dosyadan `bh=` alınamadığından ekli dış ileti imzasız gidiyor (ZM-F049, kalıp yok; K-408, çözüldü: ADR-172 eki, satırlı base64'ü dosyaya akışla ekleme) | `korpus/zm-f049-ekli-govde-dosyada.dil` | G (yerleşik yüzey eksik) |
| Kurumsal alan (PSL) ve DKIM imza doğrulaması yok; DMARC hizalaması ve gelen imza denetimi yapılamıyor (ZM-F043, ZM-F024/F025, S015; K-390, çözüldü: RFC-0044 B1b/B2b; CRLF'li gövde özeti açık) | `korpus/zm-f043-dkim-dogrulama-yok.dil` | RFC-0044 B1b/B2b (uygulandı) |
| CalDAV/CardDAV istemcisi için yöntem (PROPFIND/REPORT, S036), istek başlığı (`Depth`, S015), 207 + XML türü (S037), ETag (S015), çerezsiz Basic (S015) ve CSRF'siz kimlikli PUT/ham gövde (T050/T060/T062) yok (RFC-0040; K-364, açık) | `korpus/rfc0040-*.dil`, köken [dav-reproducer.md](dav-reproducer.md) | RFC-0040 A, B, C, E, F (taslak) |
| ZM-ZEE-04 koleksiyon ve zamanlama kutusu için MKCALENDAR, PROPPATCH, MKCOL ve DAV POST (K-364, yöntem desteği tamamlandı) | [Sahip denetimli rotalar](korpus/zm-zee-04-dav-yazma.dil), [kanıt](dav-reproducer.md) | RFC-0047, ADR-182 eki |
| Takvim davetinin zamanlama etiketi rotada okunamıyor ve yazılamıyor (S051, S053; K-498, ilk dilim çözüldü) | [Zamanlama başlıkları](korpus/k498-zamanlama-basliklari.dil) ve [köken](KOKEN.md) | ADR-182 eki. Ürünün HTTP kabulü, MOVE ve COPY açık |
| Web rotası istemci IP'sini göremiyor; form alanı saldırgan denetiminde (ZM-F027, S015; açık, ADR-036 güvenilir vekil modeli) | `korpus/zm-f027-istemci-ip.dil` | web adaptörü (RFC-0040 dışı) |
| STARTTLS sonrası yüksek RTT'li MX'e ~880 KB DATA gövdesi yarıda kalıyor; yanıt beklenirken rustls kaydı/giden tampon boşalmıyor, 5 dk sonra `baglanti_koptu 354` (ZM-F056; K-428, çözüldü: ADR-173 eki) | `regression/runtime/giden-tls-geri-basinc-bosaltma.dil` | B4a (giden teslim) |
| DATA bloğu sonrası saf Zee QP/base64 + UTF-8 çözümü ~40–50 KB kodlanmış Türkçe gövdede 10 M adım bütçesini aşıyor, `C023 satır 1` ile bağlantı kapanıyor, ileti alınamıyor (ZM-F057; K-430, çözüldü: ADR-165 eki, blok baytına doğrusal adım bütçesi) | `regression/runtime/blok-birimi-adim-butcesi.dil` | A2c (blok okuma) |
| `dkim_anahtarları` 16 öğe tavanı çok kiracılı kurulumu durduruyordu (ZM-F050, P015; K-424, çözüldü: ADR-174 eki, 128 öğe); credential tekilliği bilinçli sınır olarak kalır | `zm-f050-dkim-16-ustu/`, `zm-f050-dkim-ortak-credential/` | RFC-0044 B3 sınırı |
| K-430 sonrası gelen gövde yine saf Zee ile bayt bayt çözülüyor: 531 KB QP ≈45 sn, 458 KB base64 ≈70 sn CPU, eşzamanlı büyük iletilerle hizmet reddi yolu (ZM-F057 sonrası; K-432, çözüldü: RFC-0048, ölçümde 29,6 sn → 0,01 sn) | `govde-cozumu/`, `korpus/zm-f057-bellek-ici-govde.dil` | D (RFC-0048) |

Sürtünmelerin K-164 kataloğuyla karşılaştırması `kararlar/gunluk.md` K-355
kaydındadır. Korpus vakaları `dogfood/korpus-v1.tsv` içinde exact
beklentiyle kayıtlıdır.
