# RFC süreci

Dil değişikliği RFC ister (master plan bölüm 25). Şablon: [0000-sablon.md](0000-sablon.md).

## Planlanan ilk RFC'ler (master plan bölüm 37)

| No | Başlık | Durum | Beslendiği günlük kayıtları |
|---|---|---|---|
| RFC-0001 | [Dil Manifestosu ve Tasarım İlkeleri](0001-dil-manifestosu.md) | **kabul** | — |
| RFC-0002 | [Lexical ve Unicode Kuralları](0002-lexical-ve-unicode.md) | **geçici kabul** | K-001, K-011, K-014, K-089, A07, A08 |
| RFC-0003 | [Girinti ve Blok Modeli](0003-girinti-ve-blok.md) | **geçici kabul** | A06 |
| RFC-0004 | [Değer Tanımı ve Kapsam](0004-deger-tanimi-ve-kapsam.md) | **geçici kabul** (K-034) | K-003, K-011, K-020 |
| RFC-0005 | [Koşullar ve Mantıksal İfadeler](0005-kosullar-ve-mantiksal.md) | **geçici kabul** (K-097 katman sırası) | K-005, K-010, K-027, K-097, A03 |
| RFC-0006 | [İşlemler ve Parametreler](0006-islemler-ve-parametreler.md) | **geçici kabul** (K-086 tam public imza; K-121 sıra-bağımsız yerel çıkarım; K-096 usability kapısı) | K-016, K-032, K-083, K-086, K-096, K-121 |
| RFC-0007 | [Temel Tür Sistemi](0007-temel-tur-sistemi.md) | **geçici kabul** | K-009, K-014 |
| RFC-0008 | [Seçenek ve Sonuç](0008-secenek-ve-sonuc.md) | **geçici kabul** (daraltma + yapılandırılmış Hata) | K-017, K-018, K-030, K-091 |
| RFC-0009 | [Modül ve Paket Modeli](0009-modul-ve-paket.md) | **geçici kabul** (birim + proje + yerel/exact registry paket, kilit v3 + public kaynak ABI) | K-029, K-076, K-078, K-086, K-095, K-135, K-136 |
| RFC-0010 | [Hata ve Tanılama Standardı](0010-hata-ve-tanilama.md) | **kabul** (K-113 recovery, K-114 kimlik fixture'ı) | K-026, K-113, K-114 |
| RFC-0011 | [Structured Concurrency](0011-structured-concurrency.md) | **geçici kabul** (K-085 deadline; K-090 scheduler+sahiplik; K-124 bağımsız conformance; K-133/K-134 iptal güvenliği) | K-023, K-085, K-090, K-124, K-133, K-134 |
| RFC-0012 | [FFI ve Tehlikeli Sınır](0012-ffi-ve-tehlikeli-sinir.md) | **taslak** (K-125 örtük binary float yasağı bağlı; FFI gerçeklenmedi) | A10, K-125, ADR-029, B-012 |
| RFC-0013 | [Ondalık Sayılar](0013-ondalik-sayilar.md) | **geçici kabul** (K-092 keyfî hassasiyet; K-125 binary sınırı) | K-028, K-092, K-125, ADR-029 |
| RFC-0014 | [Standart Kitaplık](0014-standart-kitaplik.md) | **taslak — çalışan prototip ekli** | K-046, K-048, RFC-0002 §6.3 |
| RFC-0015 | [Uygulama Eylemleri ve Web Güvenlik Sınırı](0015-uygulama-eylemleri.md) | **geçici kabul — K-087 eylem, K-088 profil, K-176 strict form, K-163/F032 sabit HTTP durumu** | K-081, K-087, K-088, K-163, K-176, ADR-010/054/063 |
| RFC-0016 | [Atomik Kalıcı Dosya Sözleşmesi](0016-atomik-kalici-dosya.md) | **geçici kabul** (K-128 metadata koruması; güç-kesintisi/disk-dolu kapısı açık) | K-019, K-084, K-128, B-048, V1-P0-04/30 |
| RFC-0017 | [Web Oturumu, Yetki, CSRF ve Güvenilir Proxy](0017-web-oturum-ve-csrf.md) | **geçici kabul** (K-134 request transaction; K-137 ortak depo/rate-limit; K-185 doğrulanmış rota oturumu; K-188 güvenli listeleme/iptal, K-404 kullanıcı bazlı toplu iptal) | K-082, K-088, K-134, K-137, K-185, K-188, K-404, ADR-076, ADR-079, V1-P0-03 |
| RFC-0018 | [Sürümlü Morfoloji Profili](0018-surumlu-morfoloji-profili.md) | **geçici kabul** (K-120 semantic LSP, K-122 immutable kayıt, K-123 bağımsız conformance) | K-011, K-072, K-089, K-111, K-120, K-122, K-123, V1-P1-02 |
| RFC-0019 | [Değer Semantiği ve Gezme İmleci](0019-deger-semantigi-ve-gezme-imleci.md) | **geçici kabul** (makine kanıtı; usability bekliyor) | K-034, K-060, K-074, K-093, V1-P1-05 |
| RFC-0020 | [Paket Yayını ve Registry Güven Zinciri](0020-paket-yayini-ve-registry-guveni.md) | **geçici kabul** (K-094 yayın; K-095 metadata; K-117 kanonik yol; K-135 taşıma/cache/offline; K-136 exact proje/kilit/CLI) | K-094, K-095, K-117, K-135, K-136, V1-P1-07/08, ADR-006/028 |
| RFC-0021 | [İfade Grameri Büyüme Mimarisi](0021-ifade-grameri-mimarisi.md) | **geçici kabul** (K-097 katmanlar, K-119 formatter eşdeğerliği) | K-004, K-008, K-010, K-016, K-027, K-038, K-097, K-119 |
| RFC-0022 | [Deterministik IO Trace/Replay](0022-deterministik-io-izi.md) | **geçici kabul** (K-115 şema-1 + CLI; `zee-io-1` ilişkisi K-116) | K-115, K-116, B-027, V1-P0-25 |
| RFC-0023 | [Sürümlü Deterministik IO Profili](0023-deterministik-io-profili.md) | **geçici kabul** (`zee-io-1`, K-116) | K-116, B-028, V1-P0-26 |
| RFC-0024 | [Merkezî Yetkinlik ve Outbound Ağ Güvenliği](0024-merkezi-yetkinlik-ve-outbound-guvenligi.md) | **geçici kabul** (K-127) | K-127, B-023/B-024/B-049, V1-P0-29 |
| RFC-0025 | [Merkezî Kaynak Bütçesi](0025-merkezi-kaynak-butcesi.md) | **geçici kabul** (K-129/K-130/K-131/K-132/K-143; B-025/B-056 kapalı) | K-105, K-107, K-129/K-130/K-131/K-132/K-143, B-025/B-056, V1-P0-31/V1-P1-11 |
| RFC-0026 | [PostgreSQL Veri Erişimi](0026-postgresql-veri-erisimi.md) | **geçici kabul** (K-163/F031 TLS ve sınırlı havuz profili) | K-163, B-073, ADR-060/062 |
| RFC-0027 | [Binary Yükleme ve Dosya Yaşam Döngüsü](0027-binary-yukleme-ve-dosya-yasam-dongusu.md) | **geçici kabul** (K-163/F030 dogfood) | K-163, ADR-061 |
| RFC-0028 | [Uyumluluk ve Deprecation Politikası](0028-uyumluluk-ve-deprecation-politikasi.md) | **geçici kabul** (K-167 yürütülebilir kapı; edition sözdizimi açık) | K-167, B-072, ADR-064 |
| RFC-0029 | [Listede sıra ile öğe erişimi](0029-liste-sira-erisimi.md) | **kabul** — **uygulandı** (K-386 `dogfood-change`, ADR-166; yalnız okuma, 1 tabanlı) | K-180, K-164/F010, K-179, K-355/F002, ADR-074 |

**Durum özeti (5 Eylül 2026, K-167):** 28 RFC — 2 kabul (0001, 0010),
24 geçici kabul (RFC-0020'nin yayın, metadata doğrulama, taşıma/cache/offline ve
exact proje/kilit/CLI katmanları çalışır), 2 taslak: 0012 (FFI — Faz
4/5) ve 0014 (standart kitaplık — çalışan prototiple).
Kural: bir RFC ancak yüzeyi gerçeklenmiş VE regression testine bağlanmışsa
geçici kabule geçer; tam kabul usability kapısından geçmeyi bekler.

| RFC-0030 | [Legacy parola ve istemci adresi](0030-legacy-parola-ve-istemci-adresi.md) | **geçici kabul** (K-208/K-209) | ADR-082, spec/12 |

### ürün E özelliklerinin ana kaynak hattı — K-213

[ADR-086](../adr/086-site-hatlarinin-birlestirilmesi.md) mevcut ürün E
parola üretimi/TOTP/SMTP, rota birimi, görünüm, görsel ve gizli değer
yüzeylerini K-208/K-209 bcrypt/IP ile aynı hatta toplar. Ürün kabulü
dosya kontrolüyle değil bütün proje `dil dene .` ile alınır. Ham ürün E
şablonu normal katalog üretimini ister. Exact source/CI kapanışı beklenir;
canlı dağıtım ve otomatik parola göçü bu işte yapılmaz.

| RFC-0031 | [Bellek oran backend’i](0031-bellek-oran-deposu.md) | **geçici kabul** (K-218) | ADR-089, spec/12 |

| RFC-0032 | [Bellek oran sınırı ve doluluk ayarları](0032-web-oran-ayarlari.md) | **geçici kabul** (K-219) | ADR-090, spec/12 |

| RFC-0033 | [Ürün HTTP POST ve başlıklar](0033-http-post-baslik-ve-gizli-ortam.md) | **geçici kabul** (K-220) | ADR-091, spec/23 |

| RFC-0034 | [Ekli e-posta](0034-ekli-eposta.md) | **kabul** (K-232) |
| RFC-0035 | [Web rotasında çalışma hatası yalıtımı ve operatör günlüğü](0035-web-rota-hata-yalitimi.md) | **geçici kabul** (K-324; ADR-157) |
| RFC-0036 | [Yüklenen dosyanın ilk baytlarını onaltılık okuma](0036-dosya-imzasi-okuma.md) | **kabul** (K-333; ADR-159) |
| RFC-0037 | [Herkese açık rota için önbellek başlığı sözleşmesi](0037-rota-onbellek-basligi.md) | **kabul** (K-335; ADR-160) |
| RFC-0038 | [Resmî çok işçi web profili ve açılış birincilliği](0038-cok-isci-web-profili.md) | **kabul** (K-336/K-337; ADR-161) |
| RFC-0039 | [Zee ağ sunucusu yetkinliği (çatı RFC)](0039-ag-sunucusu-yetkinligi.md) | **taslak** (K-354; katman başına dogfood kapısı) — Aşama A1 adlı dinleyici devri **kabul edildi ve uygulandı** (K-376, ADR-162); Aşama A2 tasarımı tamamlandı, A2a bağlantı yüzeyi ve A2b sunucu TLS'i **uygulandı** (K-381, ADR-165), A2c blok okuma ve bayt-kesin akış **uygulandı** (K-384, ADR-165 A2c eki), A2d satırlı base64 aktarımı ve kodlanmış aralık **uygulandı** (K-396, ADR-172; dosya hedefli ayna K-408, ADR-172 eki), ayrı yazma ilerleme süresi **uygulandı** (K-471, ADR-165 eki) |
| RFC-0040 | [Web adaptöründe WebDAV/CalDAV/CardDAV senkron istemci yüzeyi](0040-webdav-caldav-carddav-adaptoru.md) | **taslak** (K-364; core freeze sonrası, katman başına dogfood kapısı) — ilk alt RFC [RFC-0047](0047-dav-istemci-rotasi-ilk-dilim.md) kabul, uygulandı (ADR-182) |
| RFC-0041 | [Web adaptöründe ikili dosya yanıtı, multipart yükleme ve SMTP ek türü kaydı](0041-ikili-yanit-ve-ek-akisi.md) | **kabul** (K-373 taslak, K-378 `dogfood-change`, ADR-163) — A, B ve C **uygulandı** |
| RFC-0042 | [PostgreSQL sorgusunun son tarihe bağlanması](0042-postgresql-sorgu-son-tarihi.md) | **kabul, uygulandı** (K-371 taslak, K-375 correctness; spec/25 ZORUNLU/YASAK) |
| RFC-0043 | [Bayt, kodlama ve özet yüzeyi](0043-bayt-kodlama-ve-ozet-yuzeyi.md) | **kabul — Dilim 1 ve 2 uygulandı** (K-389/ADR-167: aralıklı okuma, base64/QP çözerek yazma, bellekte SHA-256; K-402/ADR-167 eki: UTF-8 bayt sayısı, metin↔base64, kod noktası); onaltılık ve base64url açık |
| RFC-0044 | [DNS, posta kimlik doğrulama ve teslim güvenliği](0044-dns-posta-kimlik-dogrulama-ve-teslim-guvenligi.md) | **taslak** (K-383; B1 DNS+DNSSEC+PSL, B2 SPF/DKIM/DMARC/ARC, B3 DKIM imzası, B4 MTA-STS/DANE/TLS-RPT; aşama başına `dogfood-change`) — Aşama B1a DNS stub çözücü **kabul edildi ve uygulandı** (K-390, ADR-169, B4 için ayrıntılı MX yanıtı K-390/K-397, yeni üretim crate'i yok); B1b PSL ve B2b DKIM doğrulama ilkeli **kabul edildi ve uygulandı** (K-390, ADR-177); Aşama B4a giden TCP + istemci STARTTLS ve B4c DANE-TA çapa yolları K-397/ADR-173 ile, Aşama B3 DKIM imza ilkeli K-397 Dilim 2/ADR-174 ile uygulandı; B2a/B2c/B2d dil yüzeyi gerekmeden kapandı (ürün Zee'de çözdü, 27.11) |
| RFC-0045 | [Paylaşılan veri kökü (`veri_kökü`, `veri:` öneki)](0045-paylasilan-veri-koku.md) | **kabul — en küçük dilim uygulandı** (K-394 `dogfood-change`, ZM-F038, ADR-170; K-422 tek-bağ eki, ZM-F051); listeleme, görsel, Windows açık |
| RFC-0046 | [Makine uç noktası: CSRF'siz, kimliksiz POST rotası](0046-makine-uc-noktasi.md) | **kabul, uygulandı** (K-405 `dogfood-change`, ZM-F047, ADR-179); kimlikli DAV muafiyeti ve türlü metin yanıtı açık |
| RFC-0047 | [DAV istemci rotası: RFC-0040'ın ilk dilimi (A + dar B + dar C + E + F)](0047-dav-istemci-rotasi-ilk-dilim.md) | **kabul, uygulandı** (K-364 `dogfood-change`, proje sahibi kararı 28 Kasım 2026; [ADR-182](../adr/182-dav-istemci-rotasi-ilk-dilim.md) dört dilim ve ZM-ZEE-04 yöntemleri. Saha kabulü ürünle) |
| RFC-0048 | [Bellek içi MIME gövde çözümü ve quoted-printable kodlama](0048-bellek-ici-mime-govde-cozumu.md) | **kabul, uygulandı** (K-432 `dogfood-change`, ZM-F057 sonrası, proje sahibi kararı 5 Aralık 2026; ADR-167 K-432 eki, spec/26); onarımlı UTF-8, başka kümeler ve RFC 2047 başlık çözümü açık |
| RFC-0049 | [Makine istemcisi yüzeyleri](0049-makine-istemcisi-yuzeyleri.md) | **kabul, dilim A–G uygulandı** (K-448…K-452 `dogfood-change`, ürün J, proje sahibi kararı 10 Aralık 2026; spec/11, spec/12, spec/23, spec/25, spec/26, ADR-184) |
| RFC-0050 | [Sınırlı baytlar ve ikili paket okuma/yazma](0050-sinirli-baytlar.md) | **kısmi kabul** (K-459 `dogfood-change`, ürün J; Dilim A `Baytlar` değer türü, Dilim B konumlu okuma ve Dilim C tamsayı yazımı uygulandı, ADR-185/186/187, Dilim D RFC-0053 ile uygulandı) |
| RFC-0051 | [Kripto ilkelleri: sır değeri, anahtar anlaşması, türetme ve kimlik doğrulamalı şifreleme](0051-kripto-ilkelleri.md) | **kabul** (K-460 `dogfood-change`, ürün J; Dilim A–C uygulandı: `Baytlar` SHA-256'sı, sabit zamanlı eşitlik, rastgele bayt, sır değeri, X25519, HKDF-SHA256 ve ChaCha20-Poly1305; ADR-188–192) |
| RFC-0052 | [Hata sınıfları: yakalanabilir hatalarda ortak karar alanı](0052-hata-siniflari.md) | **kabul** (K-462, ADR-194; `hatanın sınıfı` gerçeklendi; kod düzeyinde kaba kalan sınıflar spec/15 §3a'da açık) |
| RFC-0053 | [Bağlantı ve dosyada sınırlı Baytlar G/Ç](0053-sinirli-bayt-gc.md) | **kabul edildi ve uygulandı** (K-473, RFC-0050 Dilim D, ürün H, ADR-165/167 ve GB-221). Doğrudan ağ ve dosya G/Ç. |
| RFC-0054 | [Adla devralınmış UDP datagramları](0054-adli-udp-datagramlari.md) | **kabul, uygulandı** (K-376 UDP eki, ürün J F010, ADR-162, GB-226). Gönderenle sınırlı tek yanıt. DTLS açık. |
| RFC-0055 | [Sayısal altyapı: ikilik kayan nokta, tipli diziler ve sayısal ilkeller](0055-sayisal-altyapi.md) | **taslak; Dilim A geliştirme hattında gerçeklendi (K-588, ADR-195), öbür dilimler başlamadı** (ADR-029 madde 2 daraltması, `Kayan32`/`Kayan64`, tipli diziler, matematik işlevleri, üreteç, küçük uçlu G/Ç, bütçe; core freeze sürer, dilim başına `dogfood-change`) |
| RFC-0056 | [SMTP teslim sonucu: kesin ret ile belirsiz teslimin ayrımı](0056-smtp-teslim-sonucu.md) | **Dilim A kabul, uygulandı** (K-545, ürün L F001). C029 `tür`, `aşama`, `kod` taşır. Kararlı ileti kimliği (Dilim B) açık. |
