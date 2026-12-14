# ADR-173 — Giden TCP, `ağ_hedefleri` `tcp://` politikası ve istemci STARTTLS

- **Durum:** kabul — K-397 Dilim 1 (RFC-0044 B4a) uygulandı
- **Tarih:** 24 Kasım 2026
- **İlgili kayıt:** K-397, `urun-h` (ZeeMail `zeemail/disteslim`), RFC-0044
  ("Uygulama kararı — K-397"), RFC-0024 / spec/23 (outbound yetkinlik),
  ADR-165 (bağlantı yüzeyi), ADR-059 (core freeze), ADR-064 (dil yüzeyi),
  ADR-038 (tedarik zinciri), K-387 (tek dosya ağı), GB kaydı (giden TCP)

## Bağlam

ZeeMail başka kurumlara posta teslim etmek zorunda. ZeeOS'ta 25 kapısına
çıkış yalnız `zeemail_disteslim` hizmetine açıktır. Teslim motoru Zee'dedir
(SMTP istemci durum makinesi, MX sırası, yeniden deneme, MTA-STS/DANE/TLS-RPT
kararı, DSN). Dilde eksik olanlar şunlardır: hedefi önceden bilinmeyen public
bir IP'ye giden TCP, o bağlantıda istemci STARTTLS ve DANE için sertifika
özetleri. Bugün dışarıya yalnız HTTP(S) istemcisi ile K-210 aktarıcı SMTP'si
çıkabiliyor, ikisi de tam origin listesiyle sınırlı.

Hedefler saldırganın denetleyebildiği MX kayıtlarından gelir. Keyfî IP'ye
giden TCP yüksek riskli bir yüzeydir: SSRF ve DNS yeniden bağlama bu kararın
çekirdeğidir.

## Karar

1. **Politika `ağ` + `ağ_hedefleri` ile kurulur; yeni yetkinlik açılmaz.**
   Bu, RFC-0044 taslağındaki `smtp-teslim` yetkinliğinden bilinçli bir
   sapmadır (RFC-0044 "Uygulama kararı"). İki yeni bildirim biçimi vardır:
   - `tcp://<konak>:<kapı>` tam hedeftir. Kapı zorunludur, varsayılanı yoktur.
     Çözülen IP spec/23 kuralına uyar: `yerel-ağ` ile yerel adrese de
     gidilebilir, metadata her profilde yasaktır.
   - `tcp://*:25` joker hedeftir ve **yalnız 25 kapısında** yazılabilir.
     Joker yalnız public IP'ye izin verir; `yerel-ağ` açık olsa bile
     genişlemez.
   - Joker yalnız bildirimde tanınır. İstek adresinde `*` reddedilir;
     böylece `https://mta-sts.*/…` isteği joker bildirimiyle birebir
     eşleşemez.
2. **Tek çözümleme, denetlenen adrese sabitleme.**
   `YetkinlikPolitikasi::giden_tcp_hedefini_coz` saf bir fonksiyondur. Gerçek
   host ve hermetik adaptör bu aynı kodu çağırır.
   - Ad çözücüye en çok bir kez gider; en çok 16 adres değerlendirilir.
   - Adreslerden **biri bile** izinsizse hedef reddedilir. Bu fail-closed
     kural HTTP istemcisinin `PolitikaliCozucu` kuralıyla aynıdır.
   - IPv4-mapped (`::ffff:0:0/96`) her profilde reddedilir.
   - Soket yalnız dönen `SocketAddr`'a açılır; host adı ikinci kez çözmez.
   - Public sayılmayan aralıklar spec/23'teki listedir (RFC-0044 tablosu).
3. **Yüzey.**
   - `"<ana>:<kapı>" adresine bağlanmayı dene` →
     `Sonuç<Sözlük>{uzak_adres, uzak_kapı, yerel_kapı}`.
   - Ret C030'dur; `tür` şunlardan biridir: `geçersiz`, `hedef_yasak`,
     `çözülemedi`, `bağlanamadı`, `zaman_aşımı`, `zaten_bağlı`, `sınır`.
   - Başarılı bağlantı görevin bağlantısı olur (ADR-165 "bağlantı değer
     değildir"). A2/A2c kalıplarının tamamı onun üzerinde çalışır.
   - Bağlantı kalıpları derlemede `ağ-dinleyici` **ya da** `ağ` ile
     karşılanır. Runtime kapısı aynıdır: giden bağlanma `ağ` ister, açık
     bağlantının işlemleri iki yetkinlikten birini ister.
4. **Görev kapsamı.**
   - Görev başına aynı anda bir giden bağlantı olur; ikincisi `zaten_bağlı`
     döner, `bağlantıyı kapat` yuvayı boşaltır.
   - Dinleyici görevi giden bağlantı açamaz (`geçersiz`), yani gelen
     oturumun bağlantısı sessizce değiştirilemez.
   - Eşzamanlı görevlerin her biri üst görevden başlayan kendi yuvasını
     taşır ve bitişte kendi açtığı giden bağlantıyı kapatır.
   - Her program koşusu kendi kapsamında başlar ve sonunda açık kalan giden
     bağlantıları kapatır, böylece aynı thread'deki `dene`/LSP/test
     koşuları birbirine sızmaz.
5. **Bütçeler.**
   - Bağlanma süresi `min(Zee son tarihi, 30 sn)`.
   - Okuma, yazma ve el sıkışma mevcut bağlantı ayarlarıyla sınırlıdır
     (boşta süresi, satır sınırı, 64 KiB giden ve TLS tamponu).
   - Süreç başına en çok 16 açık giden bağlantı (`sınır`).
   - Giden bağlantılar dinleyicinin kabul sınırlarına sayılmaz.
6. **İstemci STARTTLS.** Yüzey
   `bağlantıda TLS istemcisi başlatmayı dene "<ad>" ile` →
   `Sonuç<Sözlük>{doğrulandı, doğrulama_hatası, sürüm, takım, sunucu_adı,
   sertifika_sha256, spki_sha256, zincir_sha256, zincir_spki_sha256,
   dane_ta_sha256, dane_ta_spki_sha256}`.
   - Sunucu tarafıyla aynı `rustls`/`ring` sağlayıcısı ve sürüm/takım
     politikası kullanılır; kökler `webpki-roots 1.0.10` (kilitli ağaçta,
     doğrudan bağımlılığa yükseltildi).
   - PKIX sonucu el sıkışmayı durdurmaz, ayrı alan olarak döner. DANE-EE(3)
     ve fırsatçı TLS el sıkışmanın tamamlanmasını ister; MTA-STS `enforce`
     için ürün `doğrulandı = evet` olmadan teslim etmez.
   - `KayitliDogrulayici`, `verify_server_cert` sonucunu ve doğrulama anını kaydeder.
     El sıkışma imzaları `WebPkiServerVerifier`'a bırakılır ve atlanmaz:
     karşı taraf raporlanan SPKI'nin özel anahtarına sahiptir.
   - Hata adları: `ad_uyuşmuyor`, `süresi_dolmuş`, `henüz_geçerli_değil`,
     `bilinmeyen_yayıncı`, `iptal`, `geçersiz_sertifika`. Uç sertifika olarak
     kullanılan CA (`CA:TRUE`'lu kendinden imzalı yaprak) bu sonuncuya düşer.
   - Zincir en çok 10 sertifika olabilir; oturum sürdürme ve 0-RTT kapalıdır.
   - Sunucu adı ASCII DNS adı olmalıdır (IP, sonda nokta, tek etiket →
     `geçersiz`).
   - `220`'den sonra ara bellekte düz metin varsa (CVE-2011-1575 sınıfı)
     yükseltme yapılmaz, bağlantı kapanır, `tür=tls` döner.
   - SPKI, `dil::ag_satiri::x509` adlı sınırlı DER yürüyücüsüyle çıkarılır:
     belirsiz uzunluk ve kanonik olmayan uzunluk yok, en çok 64 KiB, panik
     yok, `unsafe` yok.
7. **MTA-STS ilke indirmesi.** Mevcut HTTP istemcisi yeterlidir: yönlendirme
   kapalı, çözümleme sonrası IP denetimi, PKIX, gövde ve süre sınırı zaten
   var. Tek ek `https://mta-sts.*` jokeridir ve yalnız şu koşullarda eşleşir:
   443 kapısı, `mta-sts.` önekli bir DNS adı, birebir
   `/.well-known/mta-sts.txt` yolu (sorgu yok), yalnız public IP.
8. **Deterministik IO.**
   - Giden bağlanma `baglanti_islemi [0, baglan, adres, son] → giden …`
     olarak kodlanır, istemci TLS'i `tls_istemci` kaydı olarak.
   - Replay ağa gitmez.
   - Hermetik adaptörde betiklenmiş sahte sunucu, sahte çözücü ve sahte TLS
     kaydı vardır. Sahte kayıttaki ad istenen addan farklıysa sonuç
     `ad_uyuşmuyor` olur.
9. **Test kökü yalnız hata ayıklama derlemesinde.** `ZEE_TEST_TLS_KOKLERI`
   (PEM yolu) yalnız `debug_assertions` ile okunur; sürüm ikilisi bu
   değişkeni hiç okumaz.

## K-397 B4c — Sunulan çapalara yol doğrulaması (GB-223, 14 Aralık 2026)

Bir sunucu zincirin sonuna ilgisiz bir CA ekleyebilir. Bu nedenle
`zincir_sha256` ile `zincir_spki_sha256` yalnız sunulan sertifikaları
gösterir. Ürün TLSA kullanım 2 için bu listelerden güven kararı veremez.

- Tamamlanan el sıkışmasında yaprağın imzasına ek olarak istenen DNS adı
  doğrulanır. En çok 10 sertifikada, yaprak dışındaki en çok 9 aday
  denenir. Aynı sertifika tek kez sınanır. Yaprağın anahtarı çapa olamaz.
  Yükseltme boyunca TLS kayıtlarını yalnız el sıkışma okuyucusu işler.
  Böylece 11. sertifikanın reddi uygulama okuyucusunda kaybolmaz ve
  istemci eşin zaman aşımını beklemeden kapanır.
- Her aday için DER yürüyücüsü açık `basicConstraints CA=TRUE` ve varsa
  `keyUsage keyCertSign` arar. Rustls güven çapası oluştururken tek başına
  bu yetkiyi aramadığından denetim önce yapılır.
- Her aday yalnız kendisini içeren geçici bir `RootCertStore` içinde,
  kalan aracılarla aynı doğrulama anında sınanır. Rustls'in
  `verify_server_cert_signed_by_trust_anchor` denetimi yapraktan o
  çapaya kadar geçmelidir. Sistem, PKIX ve diğer bağlantıların depolarına
  yazılmaz. Çapa kendi başına bir güven girdisidir. Çapanın kendi
  imzası, süresi veya iptal durumu hakkında ek güvence verilmez.
- Başarılı adaylar sunum sırasıyla `dane_ta_sha256` ve
  `dane_ta_spki_sha256` alanlarında çift olarak döner. Bu işlem PKIX
  sonucunu değiştirmez. MX ve o MX'in TLSA kayıtları ayrı ayrı
  doğrulanmadan bu çiftler teslim yetkisi vermez.
- Eski on alanlı `tls_istemci` izlerinde iki yeni alan da boştur.
  Yeni izde çapa çiftinin sunulan zincirdeki sırası ve adı denetlenir.
  İz oynatma sertifika yolunu tekrar doğrulamaz.

[Gerçek STARTTLS testleri](../compiler/tests/giden_baglanti_surec_testi.rs)
geçerli kök ve aracı, eksik aracı, ilgisiz CA, yetkisiz aynı anahtar,
yanlış ad ve süresi dolmuş yaprağı sınar. [Ürün H örneği](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil)
iki seçici için eşleşmeyi uygular. İnternette teslim kanıtı açık kalır.

## El sıkışma sırasında okuma sahipliği (K-397, GB-220)

14 Aralık 2026. Yükseltme sürerken okunabilirlik bildirimi yalnız TLS
el sıkışmasını ilerletir. Uygulama okuyucusu el sıkışma hatasını tüketirse
eş TLS uyarısını aldığı halde iki taraf TCP kapanışını bekleyebilir.
On sertifika sınırı aşılınca istemci hata döndürür ve bağlantıyı kapatır.
[Regresyon](../docs/semantic-regresyon-korpusu.md) uyarı sonrasında
sunucunun soketi açık tutmasını ve istemcinin kapatmasını sınar.

## Reddedilen seçenekler

- **Yeni `smtp-teslim` yetkinliği.** İkinci bir outbound politika noktası
  açardı (RFC-0024 tek nokta ilkesi). Kapı kısıtı joker biçimiyle aynı
  güvenceyi verir.
- **Joker her kapıda.** Ham TCP'yi keyfî hizmete açardı (6379, 22). Bugünkü
  ürün ihtiyacı yalnız 25'tir.
- **Karışık yanıtta yalnız public adresi seçmek.** Saldırganın denetlediği
  DNS'te karışık yanıt şüphelidir; HTTP istemcisiyle tutarlı fail-closed
  kural seçildi.
- **PKIX başarısızlığında el sıkışmayı kesmek (yalnız katı kip).** DANE-EE
  ve fırsatçı TLS kullanılamaz hâle gelirdi. Açık alan, ürün politikasının
  okuyacağı yerdir.
- **`native-tls` istemcisi.** Özel doğrulayıcı ve SPKI erişimi yok
  (RFC-0044 B4).

## Sonuçlar

- `ağ_hedefleri` K-167 yüzeyi genişler (`tcp://` şeması ve iki joker); iki
  yeni kalıp eklenir. Tanı kodu yeni değildir (C030 `tür` değerleri).
- Güvenlik sınırı GB kaydıyla izlenir. Kalan riskler: public internette
  keyfî bir 25 kapısına bağlanma (hizmetin işi; oran ürün kuyruğunda) ve
  ürünün `doğrulandı` alanını okumaması (ürün testleri).
- Ürün yolu MX → IP → bağlanmadır: MX ve adres kayıtları K-390 B1a
  loopback doğrulayıcı çözücüsünden (ADR-169) gelir, ürün `"<ip>:25"` ya da
  `"[<ipv6>]:25"` verir. IP değişmezi ikinci bir ad çözümü yapmaz ve aynı
  public IP denetiminden geçer (`urun-h/giden-teslim` kesiti). Host adı
  verilirse çözüm işletim sisteminin engelleyen çözücüsüyle yapılır; süresi
  OS'a bağlıdır, yine bağlanma bütçesiyle sınırlıdır.
- Fuzz: `x509_spki` hedefi (K-411, 26 Kasım 2026) RC fuzz kapısındadır.
  Yürüyücü saldırgan baytını yalnız rustls/webpki kabul ettikten sonra
  görür; yine de her RC adayında 30–60 dakika AddressSanitizer altında,
  ayrı yazılmış referans DER okuyucusuyla diferansiyel çalışır. Birim
  testleri kesik, bozuk, kanonik olmayan ve rastgele çevrilmiş DER'i kapsar.
- Soak gerekmez: süreç içi önbellek yoktur. Kök deposu süreç başına bir kez
  kurulan sabit `OnceLock`'tur; bağlantı durumu bağlantıyla yaşar.

## Ek — K-428: okuma beklerken bekleyen çıktının boşaltılması (2 Aralık 2026)

**Bulgu (ZeeMail ZM-F056).** Ubuntu 24.04'te RTT'si ~180 ms olan bir MX'e
STARTTLS sonrası ~880 KB ileti `… satırını yaz` ve `… base64 satırlarıyla
bağlantıya aktarmayı dene` ile gönderilirken yazım yarıda kalıyordu: çekirdek
kuyruğu boş (`bytes_sent ≈ bytes_acked`), süreç yalnız
`poll([{fd, POLLIN}], 1, 250)` döngüsündeydi ve beş dakika sonra
`baglanti_koptu 354` görüldü. Yerel alıcıda (RTT ≈ 0) sorun yoktu.

**Kök neden.** Yazma ve aktarım, son parça sokete sığmasa da başarıyla
döner; kalan bayt düz `giden` tamponunda ya da rustls'in gönderilmemiş
kaydında (`wants_write`) kalır. Ardından yanıt okunurken scheduler'sız
programın engelleyici beklemesi (`engelle`) yalnız `POLLIN` istiyor ve
hazırlıkta yalnız okuyordu; karşı taraf gövdenin kalanını beklediği için
hiçbir zaman okunabilirlik gelmiyor, kalan çıktı hiç gönderilmiyordu.
Dinleyici reaktörü her turda boşalttığı için asılmıyordu, ancak düz tamponu
yazılabilirlik maskesine katmadığından en çok 250 ms'lik turlarla
ilerliyordu. Açık K-381'deki engelleyici beklemeden gelir; K-397 giden
bağlantı ve istemci STARTTLS'iyle (ad84995) üretim yoluna çıktı.

**Karar.** Bekleyen çıktı (düz tampon ya da TLS kaydı) varken her bekleme
yolu (`engelle`, reaktör `ilgi`) okunabilirliğin yanında yazılabilirliği de
ister. Hazırlıkta önce boşaltılır, okuma bekleniyorsa ve soket okunabilirse
sonra doldurulur; boşaltma hatası bağlantıyı kırık sayar. Yalnız
yazılabilirlik gelirse okuma bekleyen görev uyandırılmaz, engelleyici bekleme
aynı son anla sürer; okuma/yazma zaman aşımı ve boşta süresi semantiği
değişmez. Yeni kalıp, tanı, CLI ya da `dil::api::v1` yüzeyi yoktur.

**Reddedilen.** (1) Her okuma çağrısının başında ayrıca `bosalt`: bekleme
yolu zaten boşalttığı için gereksiz; tek başına da yetmez (çekirdek kuyruğu
boşaldıktan sonra yeniden denenmez). (2) Yazma/aktarımın çıktı tamamen
çekirdeğe geçene dek dönmemesi: geri basınç sözleşmesini (64 KiB giden
tampon, çağrının başından mutlak bütçe) değiştirir ve yanıtla bindirmeli
(pipelining) akışı yavaşlatır.

**Kanıt.** `compiler/tests/giden_baglanti_surec_testi.rs`:
`starttls_sonrasi_yavas_aliciya_buyuk_govde_yanit_beklerken_bosalir`
(düzeltme öncesi `yanıt hatası: zaman_aşımı` ile kırmızı),
`duz_tcp_yavas_aliciya_buyuk_govde_yanit_beklerken_bosalir`,
`yavas_alici_govde_ortasinda_kapatirsa_hata_doner_asili_kalmaz`; spec/12
yeni ZORUNLU maddesi; regresyon vakası
`regression/runtime/giden-tls-geri-basinc-bosaltma.dil`.
