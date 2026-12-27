# Spec maddesi ↔ test kanıtı drift raporu

<!-- `cd compiler && cargo run --locked --bin spec_drift -- --rapor-yaz` üretir. Elle değiştirme. -->

Bu rapor K-171/ADR-065 kapısının güncel görünümüdür. Madde; `spec/` altında ZORUNLU/ZORUNDA/YASAK/TANIMLI/AÇIK işaretçisi taşıyan paragraf, liste öğesi ya da başlıktır. Kimlik dosya adı + sadeleştirilmiş metnin parmak izidir; metin değişince kimlik değişir ve kanıt yeniden incelenir.

| Bölüm | Madde | Kanıtlı | Kısmi | Açık |
|---|---:|---:|---:|---:|
| `spec/01-sozcukleme.md` | 8 | 8 | 0 | 0 |
| `spec/02-dizim.md` | 7 | 7 | 0 | 0 |
| `spec/03-adlar-ve-kapsam.md` | 13 | 12 | 0 | 1 |
| `spec/04-turler.md` | 18 | 18 | 0 | 0 |
| `spec/05-degerlendirme.md` | 10 | 10 | 0 | 0 |
| `spec/06-hata-modeli.md` | 7 | 7 | 0 | 0 |
| `spec/07-birimler.md` | 26 | 23 | 1 | 2 |
| `spec/08-kalici-dosya.md` | 11 | 10 | 1 | 0 |
| `spec/09-son-tarih-ve-iptal.md` | 1 | 1 | 0 | 0 |
| `spec/10-disari-acik-islem-sozlesmesi.md` | 4 | 4 | 0 | 0 |
| `spec/11-uygulama-eylemleri-ve-web-adaptoru.md` | 49 | 49 | 0 | 0 |
| `spec/12-web-guvenlik-profili.md` | 122 | 112 | 0 | 10 |
| `spec/13-surumlu-morfoloji-profili.md` | 9 | 8 | 0 | 1 |
| `spec/14-yapilandirilmis-eszamanlilik.md` | 2 | 2 | 0 | 0 |
| `spec/15-yapilandirilmis-hata-degeri.md` | 7 | 5 | 1 | 1 |
| `spec/16-keyfi-hassasiyetli-ondalik.md` | 2 | 2 | 0 | 0 |
| `spec/17-deger-semantigi-ve-gezme.md` | 11 | 11 | 0 | 0 |
| `spec/18-paket-yayini.md` | 14 | 13 | 1 | 0 |
| `spec/19-registry-metadata-guveni.md` | 10 | 10 | 0 | 0 |
| `spec/20-ifade-grameri.md` | 11 | 11 | 0 | 0 |
| `spec/21-deterministik-io-izi.md` | 6 | 6 | 0 | 0 |
| `spec/22-deterministik-io-profili.md` | 5 | 4 | 1 | 0 |
| `spec/23-yetkinlik-ve-outbound-guvenligi.md` | 65 | 58 | 4 | 3 |
| `spec/24-kaynak-guvenlik-profili.md` | 12 | 12 | 0 | 0 |
| `spec/25-postgresql-veri-erisimi.md` | 17 | 16 | 0 | 1 |
| `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md` | 85 | 75 | 4 | 6 |
| `spec/27-uyumluluk-ve-surumleme.md` | 14 | 11 | 2 | 1 |
| `spec/28-gorunum-blogu.md` | 2 | 2 | 0 | 0 |
| `spec/29-test-kapsami.md` | 5 | 5 | 0 | 0 |
| `spec/30-editor-analizi-ve-lint.md` | 13 | 12 | 0 | 1 |
| `spec/31-dns-ve-posta-kimlik-dogrulama.md` | 46 | 43 | 0 | 3 |
| `spec/32-ikilik-kayan-nokta.md` | 25 | 23 | 2 | 0 |
| **Toplam** | **637** | **590** | **17** | **30** |

## Kısmi kanıtlı maddeler

- `spec/07-birimler.md#533cdfd1a42d5de3` — TANIMLI: Çalışan programın göreli dosya IO kökü giriş kaynağının klasörü… — K-382: çalıştır <proje>/<giriş dosyası> ve başka çağıran klasörde veri giriş klasöründe; proje kökü dokunulmaz. Worker/işçi grubu/systemd soketi aynı KaynakGirdisi::gercek_io yolundan geçer ama alt klasör girişli gerçek worker yükleme testi yok.
- `spec/08-kalici-dosya.md#532a9e61aa1fe70f` — - Dayanıklılık/kilit primitive'leri bulunmayan platform işlemi reddetmek… — Primitive'siz platform reddi yalnız desteklenen üç platformda derlenen koda bağlı; böyle bir platform CI matrisinde yok.
- `spec/15-yapilandirilmis-hata-degeri.md#30fd5391835c896c` — TANIMLI (K-462): PostgreSQL hatası (C025) `hata_sinifi` taşıyorsa `db.re… — K-462 ve K-472. C025 ve SQLSTATE sınıfları birim testinde, programın C025 üretmesi dil testinde sınanır. Canlı PostgreSQL kanıtı açık.
- `spec/18-paket-yayini.md#2af407978947e1d4` — Üretici dört dosyayı yazmadan önce bütün kümeyi tüketici doğrulayıcıyla … — Yazmadan önce tam doğrulama ve yarım küme reddi kanıtlı; süreç çökmesi ortasında yarım küme senaryosu enjekte edilmiyor (söz de verilmiyor).
- `spec/22-deterministik-io-profili.md#d68db0760744fd45` — Profilin bu gözlemlerinden birini kıran değişiklik yeni profil kimliği, … — Snapshot gözlem değişikliğini yakalar; yeni profil kimliği/RFC zorunluluğu süreç kuralıdır, makinece yalnız snapshot farkıyla görünür.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#71e173dd906a6963` — TANIMLI (K-546): `tür` `tls` olduğunda `verisi` ayrıca `neden` taşır: `b… — Bilinmeyen yayıncı (gönderilmeyen ara sertifika, güvenilmeyen kök), ad uyuşmazlığı, süresi dolmuş ve henüz geçerli olmayan sertifika gerçek ikili ve loopback TLS sunucusuyla; istemci CRL/OCSP sorgulamadığı için iptal, ayrıca geçersiz sertifika ve el sıkışma eşlemesi yalnız birim düzeyinde.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#efdf4171bca6c987` — ZORUNLU (K-545, RFC-0056): Düz metin, bağlantılı ve ekli ileti kalıpları… — Bağlantılı kalıp aynı adaptör yolunu kullanır ama ayrı vakası yok; `tls`, `ek_reddi` ve `sınır` türleri ile `tls` aşaması uçtan uca sınanmadı.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#ceaccb06a348ecd4` — YASAK (K-545): Sunucunun yanıt metni, hedef adres, alıcı, konu, gövde, k… — Her vakada sunucu metni, parola, alıcı ve hedef adres çıktıda aranır. Yeniden gönderimin olmadığı ayrı bir vakayla ölçülmedi; taşıyıcıda tekrar döngüsü yoktur.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#591e270023c9b87c` — ZORUNLU: Bağlanma `min(Zee son tarihi, 30 sn)` ile sınırlıdır. Görev baş… — K-397: görev başına tek bağlantı, dinleyicide ret, eşzamanlı görev kapatma kanıtlı; 30 sn bağlanma tavanı ve 16 bağlantı sınırı kod sabitidir (ag_satiri), ayrı zaman/sınır testi yok.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#b44fb7912ee54312` — ZORUNLU (K-460): İki `Baytlar`ın eşitliği sabit zamanlıdır: boylar eşits… — K-460/GB-212: sonucun bayt bayt eşitlik olduğu (ilk bayt, son bayt, boy, boş) ve karşılaştırmanın subtle üzerinden yapıldığı kanıtlı; sürenin içerikten bağımsızlığı ölçümle sınanmıyor (paylaşımlı koşucuda güvenilir zaman ölçümü yok), uygulama denetlenmiş pakete bağlıdır.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#4fab39a5b2274cea` — ZORUNLU (K-460): İki `Sır`ın eşitliği sabit zamanlıdır ve içerikle boya … — K-460/ADR-190: sonuç doğruluğu, Baytlar ile eşitlik ve büyüklük T001, Baytlar özellikleri T014 sınanır. Sürenin içerikten bağımsızlığı ölçülmez; söz ADR-188 ile aynı denetlenmiş karşılaştırmaya dayanır.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#10b83fd042017608` — ZORUNLU (K-460): `Sır`ın tamponu düşerken sıfırlanır; her kopya ayrı tam… — K-460/ADR-190: kopyanın ayrı tampon olduğu ve sıfırlama çağrısının tamponu boşalttığı sınanır. Serbest bırakılan belleğin içeriği güvenli Rust'ta okunamadığı için düşüş anındaki sıfırlama gözlenmez; söz denetlenmiş pakete ve Drop uygulamasına dayanır.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#3e483d9320c8c17d` — TANIMLI (K-460): Anahtar anlaşması, türetme ve sır dilimi saftır: IO izi… — K-460/ADR-191: ize olay yazılmaması, yetkinlik kaydı ve hata verisinin yalnız tür taşıması kanıtlı; playground C028 kolu yalnız WASM derleme denetimiyle (cargo check) korunur, çalıştırılarak sınanmaz.
- `spec/27-uyumluluk-ve-surumleme.md#73679cd4ede675fe` — ZORUNLU (K-534): `dirty=false` yalnız çalışma ağacı durumu okunmuş ve bo… — K-534: kural build.rs ile paylaşılan işlevde sınanır; Git'siz gerçek derleme scripts/tests/build-kimligi-test.py içinde koşar, o test bu kayıtta exact Rust işlevi olarak gösterilemez.
- `spec/27-uyumluluk-ve-surumleme.md#15d606bdb76e4dc1` — - Kaldırılan biçim sessizce kabul edilmez: derleyici tanı üretir ve öner… — Henüz kaldırılmış bir kullanıcı yüzeyi yok; tanı+öneri kanıtı ilk DEP kaldırmasında regresyon korpusuna eklenecek.
- `spec/32-ikilik-kayan-nokta.md#337a4eaa0b4e6c9c` — ZORUNLU (K-588): Subnormaller tam desteklenir; "sıfıra yuvarla" ve "subn… — K-588: C038 kararı ve iletisi sınandı; kipi gerçekten açık süreç sınanmadı (unsafe yazmaç yazması ister)
- `spec/32-ikilik-kayan-nokta.md#02a1f6e3f23d88f5` — ZORUNLU (K-588): Bu bölümdeki her işlemin sonucu Linux x86_64, macOS arm… — K-588: Yalnız macOS arm64 görüldü; Linux x86_64 ve Windows x86_64 CI koşusu bekleniyor

## Açık maddeler

- `spec/03-adlar-ve-kapsam.md#548b78fc716d5ccb` — AÇIK (K-398): iki adımlı geri çevrim (`kaybı → kayıp`, `kaydı → kayıt`),… — K-398: sözlüksüz kural iki adımlı geri çevrimi, l/m sonlu ünlü düşmesini (-lı sıfatlarıyla çakışır) ve iyelik+belirtme çakışmasını ayırt edemez; sözlük ya da zee-tr-2 kararı ister.
- `spec/07-birimler.md#5a223c7685111c87` — AÇIK: Göreli IO kökünü proje klasörüne taşıyan bir bildirim alanı yoktur… — K-382/K-394: göreli IO kökü taşınmaz; projeler arası paylaşılan veri K-394 veri_kökü (mutlak, işletimce verilen kök) ile açıldı.
- `spec/07-birimler.md#ea02c119dae2926d` — AÇIK: Veri kökünde dizin listeleme, görsel küçültme, bağlantı blok dosya… — K-394: listeleme ve görsel küçültme açık ret iletisi verir (veri_kokunde_yazma_tasima_silme_ve_okuma_ailesi_calisir listeleme reddini sınar); Windows/wasm yok.
- `spec/12-web-guvenlik-profili.md#f0003f30d3695cf6` — AÇIK: Parola ve TOTP doğrulaması aşımda rotaya `yanlış` döndürüp rotayı … — K-368 kapsamı dışı: aşımı Zee koduna ayrı değerle göstermek ya da rotayı kesmek GirdiCikti bool sözleşmesini ve IO izi şemasını değiştirir; ZM-F021 hesap kilidi sayacı etkisi bu madde altında izlenir.
- `spec/12-web-guvenlik-profili.md#2e5226f743e35a39` — AÇIK (K-400): Host'u `127.0.0.1` ya da `localhost` olarak yeniden yazan … — K-400: Host yeniden yazan yerel proxy/tünel çalışma zamanınca ayırt edilemez; operatör kuralı ve filo süreç denetimi (25.11.2026: hiçbir üretim sürecinde --deneysel-web yok) ile kapsanır.
- `spec/12-web-guvenlik-profili.md#5d930da7687a2f1e` — AÇIK: Windows'ta paylaşılan dinleyici devri yoktur; `--web-isci-sayisi` … — Windows paylaşılan dinleyici devri, dengeli dağılım, ağ dosya sistemi ve çok hostlu birincillik açık (K-340 `zee.ayar` alanını, K-341 tek makinede elle kurulumda tek birincili bu maddeden çıkardı); Windows'taki çıkış 2 reddi web_cok_surec_testi::isci_grubu_gecersiz_birlesimleri_ve_platform_siniri_reddedilir cfg(windows) vakasıyla Windows CI'da koşar.
- `spec/12-web-guvenlik-profili.md#7d0a6fe0548a82d0` — AÇIK: TCP kabulü §9’daki bağlantı bloğu, UDP alımı bu bölümdeki datagram… — K-381: çok işçi grubuna adla aktarım ve HTTP dinleyicisinin adlı devirden alınması açık; bloksuz dinleyici K-376 gibi tutulur.
- `spec/12-web-guvenlik-profili.md#1cbfffe0b684d7eb` — AÇIK: Bağlantı görevi içindeki PostgreSQL, dosya ve HTTP çağrıları ile b… — Katman C, bağlantılar arası uyandırma, Unix dışı ret, RSS ölçümü ve ham dosyanın kısmi aktarımı açık (base64 kodlu kısmi getirme K-396 A2d). K-388: birimler arası canlı değer birikimi ve birim içi atılan değer iadesi açık.
- `spec/12-web-guvenlik-profili.md#d0c68c44c7c98c4b` — AÇIK: `Vary`, ETag/koşullu istek, `stale-while-revalidate` ve önbellek t… — K-335 kapsamı dışı; Vary/ETag/purge ve sorgu anahtarı ön kapının sorumluluğundadır.
- `spec/12-web-guvenlik-profili.md#fb4d5c0671986673` — AÇIK: Dil XML ayrıştırmaz; ürün XML gövdeyi metin işlemleriyle işler. JS… — K-405/RFC-0046: XML ayrıştırma ve sayım koruması ürün sorumluluğu; JSON K-448 ile okunur.
- `spec/12-web-guvenlik-profili.md#256d49c963ac1435` — AÇIK: Anahtarın rastgele üretilmesi, süresi, iptali ve kapsam denetimi ü… — Ürün sorumluluğu ve sözleşme dışı kimlik akışları; dil davranışı yoktur.
- `spec/12-web-guvenlik-profili.md#38977a718837f94f` — AÇIK: Kova eşikleri adaydır; başarılı kova eşiği ürünle iOS/Thunderbird … — RFC-0047 kabul ölçütleri 3-4: ölçüm ürünle; dilim C'de yapılmadı.
- `spec/12-web-guvenlik-profili.md#a969792eb3d50575` — AÇIK: Kaynak değişmezindeki bir betiği gövdeye yansıtan istemci o betiği… — K-379 kapsamı dışı: özet CSP'nin genel sınırı (yalnız geliştirici betikleri); öznitelikli script özetlenmez; durum yanıtı satır içi betik izni taşımaz.
- `spec/13-surumlu-morfoloji-profili.md#8a414db8b5ca5b82` — AÇIK: `zee-tr-1` `â`, `î`, `û` harflerini ünlü saymaz. Bu harfleri taşıy… — K-367: düzeltme uyumluluk kaydını değiştirir (53.248 üretimin 10.306'sı, 2.865 çözüm kümesi); zee-tr-1 içinde yapılamaz, zee-tr-2 adayı (RFC + yeni kayıt + kilit geçişi + edition). Çözücü doğru yazımı kabul eder.
- `spec/15-yapilandirilmis-hata-degeri.md#131f102395b3d309` — AÇIK (K-462): sınıf kod düzeyinde kaba kalan yerler ayrışmaz: C030 `kapa… — K-462: ayrım yeni tür ve ürün kanıtı ister; ADR-194 Sonuçlar. C029 K-545 ile ayrıştı.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#3b9c7e750f2955c6` — AÇIK (K-545): Ağa çıkmadan verilen ayar, yetkinlik ve bütçe retleri tek … — K-545: kararlı ileti kimliği RFC-0056 Dilim B; yerel ret ayrımı ürün kanıtı bekler.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#15b3c0c87713d1ae` — AÇIK: Gerçek systemd servis kurulumu ile canlı kabul, çalışan süreçte ro… — K-339 kapsamı dışı; canlı systemd servis kabulü ve rotasyon ürün/işletim tarafında.
- `spec/23-yetkinlik-ve-outbound-guvenligi.md#6d2ba776755d2562` — AÇIK: Host adı verilirse çözümleme işletim sisteminin engelleyen çözücüs… — K-397: MX → IP yolu ürün kodunda B1a çözücüsüyle (dogfood urun-h/giden-teslim); OS çözücü yolu, TLSA eşlemesi, eşleme türü 0/2 ve gerçek internet teslim kanıtı bu bölümün sözü değil
- `spec/25-postgresql-veri-erisimi.md#f94f82cb0245cf0a` — Managed-provider sertifika rotasyonu, birden çok worker'ın toplam bütçe … — K-169/K-173 release tatbikatı ve çok-worker toplam bütçe provası bekliyor; async driver, PostgreSQL dışı DB ve ORM vaat edilmiyor.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#c542d15269525148` — AÇIK (K-389): Çağrılar arası yarım base64 dörtlüsü saklanmaz; akışlı ekl… — K-389: çağrılar arası yarım base64 dörtlüsü bilinçli olarak tutulmaz (K-173 uzun ömürlü durum yok); akışlı eklemede tam dörtlü/tam satır.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#618a71eaaf81e888` — AÇIK (K-402): `base64url` ürün kanıtı olmadığından açılmadı (DKIM anahta… — K-402/K-459: base64url için ürün sürtünme kaydı yok (DKIM K-390 host yüzeyinde); onaltılık ve ham bayt K-459 ile açıldı.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#317ace214b1fa2e0` — AÇIK (K-460): Sabit zamanlılık karşılaştırma adımının sözüdür; değerleri… — K-460/ADR-188–192: süre sözü yalnız karşılaştırma adımınadır; rastgele bayt sıfırlanmaz ve ize açık yazılır; sır sıfırlaması en iyi çabadır; eğri, HMAC ve şifre süresi sağlayıcının sözüdür; dil açık anahtar sahibini doğrulamaz ve nonce tekrarını önlemez; açılan metin sıfırlanmaz; akışlı mühürleme yok.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#4c66e88cf066c36e` — AÇIK (K-459): Durum tutan okuyucu, uzunluk önekli alan okuma ve yazımı, … — K-459/ADR-186/187: durum tutan okuyucu, uzunluk öneki, öteki biçimler, yapı alanı ve base64url ürün kanıtı bekler.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#119abb6eb135a6ee` — AÇIK (K-432): Onarımlı UTF-8, başka karakter kümeleri, RFC 2047 başlık ç… — K-432: ürün kaydı yok; RFC-0048 Açık bölümü.
- `spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#42aaaa375b51c45b` — AÇIK (K-448): JSON Schema, akışlı okuma ve URL çözme ürün kaydı olmadığı… — K-448: ürün kaydı yok; RFC-0049 Açık bölümü.
- `spec/27-uyumluluk-ve-surumleme.md#285d87941dc0c3ba` — 1.0 sonrasında dondurulmuş yüzeylerde kırıcı değişiklik yalnız yeni ana … — Edition alanının `proje.dil` sözdizimi ayrı RFC ister; 1.0 öncesi bağlayıcı yalnız RFC-0028 çerçevesidir.
- `spec/30-editor-analizi-ve-lint.md#38480ce75d9537ab` — Kapsam ve performans (AÇIK) — K-287: artımlı HIR ve genel gerçek ürün gecikmesi açık; tarihsel S3 66e4149e53451111d153f47283c219079a8d1cab kaynağındaki kabul korunur. S4 4b7dd76ad5e10bdf1b16bded82b3ea20ad55a9e2 kaynağında ayrı 1800sn RSS ve lint açık/kapalı 1/41 belge stdio gözlemi vardır; 41 belge lint açık p95 223,698ms ile 200ms hedefi açıktır, UI/ürün SLA'sı değildir.
- `spec/31-dns-ve-posta-kimlik-dogrulama.md#b95bf73acf9e78bf` — AÇIK: MX dışındaki sorgularda yanıt düzeyinde durum, doğrulama ve kanoni… — K-390: diğer sorgularda ayrıntı, statik bölge, PTR, SRV ve SVCB, U-label, süreç/oturum bütçesi B2 açık.
- `spec/31-dns-ve-posta-kimlik-dogrulama.md#127befa58277c7a2` — AÇIK: Başlık ayrıştırıcısı, `Authentication-Results`, SPF, DMARC, ARC (R… — K-390: B2a/B2c–B2e, dil dene listesi, IDN ve DMARCbis açık (psl ve dkim_anahtari fuzz hedefleri K-418/K-419 ile gecelik koşuya, 27 Kasım 2026'da RC kapısına alındı).
- `spec/31-dns-ve-posta-kimlik-dogrulama.md#d3928f56d8f67042` — AÇIK: `dil dkim-denetle` komutu (K-415, backlog adayı) ve gerçek alıcıda… — K-415 backlog adayı; gerçek alıcı dkim=pass yöntemi K-416 (docs/dkim-alici-kaniti.md), kayıt satırı yok; açılış p= denetimi K-413, fuzz K-411 ile kapandı.

## Sürüklenme

Yok: her normatif madde kayıtlı, her kayıt var olan bir maddeye ve var olan test işlevine bağlı.

Sürüklenme otomatik bir semantik hüküm değildir: kayıtsız madde kanıt ister, bayat kayıt ya silinir ya yeni kimliğe taşınır; seçicinin maddeyi gerçekten kanıtladığı kod incelemesinde değerlendirilir.
