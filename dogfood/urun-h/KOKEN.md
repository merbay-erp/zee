# ürün H ürün kökeni — K-355

Harici ürün: ürün deposu (özel), bütünüyle zee ile yazılması hedeflenen
e-posta sunucusu (SMTP/IMAP). Ürün sahibi ayrı Rust/Go servis motorunu
reddetti; ağ yetkinliği eksikleri [RFC-0039](../../rfcs/0039-ag-sunucusu-yetkinligi.md)
çatı taslağındadır.

Exact ürün commit'i: `91fcfc76a81f08b7551bf0e78c35c972d376e695`
(21 Kasım 2026; ilk ürün commit'i `d15e27ce5ac4017c73874684a31178e09aa7b9c3`).
Bu commit'te ürün Zee kaynağı saf SMTP komut durum makinesi (soket yok),
ASCII metin yardımcıları ve stdio deneme aracıdır; durum makinesi testleri
`dil dene` ile 19/19 geçer (dil `357a93c`, 21 Kasım 2026). Ürünün kendi
sürtünme kaydı on madde taşır; bu klasördeki adlar `K-355/F001–F010`
dilimleridir.

| Vaka | Ürün kaynağı | Bugünkü sonuç |
|---|---|---|
| `korpus/f009-dinleyici-yok.dil` | ürün reproducer'ı (dinleyici) | S036; K-381 sonrası temiz derlenir |
| `korpus/zm-r006-mx-sorgusu-yok.dil` | ZeeMail korpusu ZM-R006 (ürün commit `7f7b1fe48035ccff1fe4c78810b19e00234ca8ac`, SHA-256 `b645c2230562c1cd37e4eae221b916ad75a69f801946038753036e5a50f97d08`; alan adı anonim) | S015; K-390 (RFC-0044 B1a) sonrası temiz derlenir |
| `korpus/zm-f042-dkim-imza-yok.dil` | ZeeMail sürtünmesi ZM-F042 (ürün commit'i `850d86b494839a817bf2137fd36cebd9b3c880db`, `zeemail/docs/dogfood/zm-f042-yeniden-uretim.dil` SHA-256 `2ab1b5728933575d6693f709e470392accf70754c2c3de23cb80dde3f777f23b` blob `e732f3f6…`; `surtunmeler.md` satır 62; ürünün `\r\n` sabiti LF yazıldı, kalıp K-397 ile anlaşılan son biçimde) | S015; K-397 Dilim 2 (RFC-0044 B3) sonrası temiz derlenir |
| `korpus/zm-f046-dkim-govde-dosyadan.dil` | ZeeMail sürtünmesi ZM-F046 (ürün commit'i `d6705f1925da787c7ffba4b494e287f3ca34e02e`, gözlem `cb047c5`; `zeemail/docs/dogfood/surtunmeler.md` satır 66 SHA-256 `5c704d4ed9ba8c1aa7364376d6d723aef7697d96a75f3efdf197248c0b421aac` blob `53213249…`; `zm-f046-yeniden-uretim.dil` SHA-256 `2a8859482f06ef482d618b1d7751bf76ca3fc386486b3fad26042532643d577d` blob `aa0b8978…`, birebir) | S015; K-397 Dilim 2 (ADR-174 §8) sonrası temiz derlenir |
| `korpus/zm-f049-ekli-govde-dosyada.dil` | ZeeMail sürtünmesi ZM-F049 (ürün commit'i `e524850b080e6920df30760ac1803a51a5ed0a2c`; `zeemail/docs/dogfood/surtunmeler.md` blob `d9f9ce8eeb13af4df5dacc1fbc2a1fcef686d9b9`; etkilenen `disteslim-hizmet/kaynak/ana.dil` blob `8fe6693f8abae28f7488425fbad6bead5640fb27` (yalnız eksiz ileti imzalanıyor) ve `disteslim/kaynak/ana.dil` blob `28fba7bb395075ad1d2cffe6ac174a57ca53bc1c` (ek parçaları yalnız bağlantıya akıyor); uçtan uca `disteslim-deneme/dene.sh` blob `9543bf953c691874e1c0033729af9ab4889d71ab`) | kalıp yok; K-408 sonrası temiz |
| `korpus/zm-f043-dkim-dogrulama-yok.dil` | ZeeMail sürtünmesi ZM-F043 (ZM-F024/F025'e bağlı; ürün commit'i `1fe6a524dcf910aea3b26f2e2c68485d2fdeead1`, `zeemail/docs/dogfood/surtunmeler.md` SHA-256 `17fc1cad8a9db447a389bcc739bfeec4d54a4890cc528087d139f53c2c5a986c` blob `98e22df1…` satır 44/45/63; ürün yeniden üretimi `zm-f043-yeniden-uretim.dil` SHA-256 `169b9bafd51d5a373c1659eb6cbcaa8458b7da8a2a1701b03803296db753a65b`; alan adı anonim) | S015; K-390 (RFC-0044 B1b/B2b) sonrası temiz derlenir |
| `korpus/f004-cr-kacisi-yok.dil` | ürün reproducer'ı (çıplak CR) | S040 |
| `korpus/f001-yerel-ayarli-buyuk-harf.dil` | ürün reproducer'ı (harf katlama) | `MAİL FROM:<A@B.TEST>` |
| `korpus/f001-ascii-katlama-elle.dil` | ürünün ASCII metin yardımcısı | `MAIL FROM:<A@B.TEST>` |
| `korpus/zm-r004-uzunluk-oktet-saymaz.dil` | ürün reproducer'ı ZM-R004 (ürün commit'i `7f7b1fe48035ccff1fe4c78810b19e00234ca8ac`, blob `60e565e7…`; K-402 ikinci satırı ekledi) | `1\|2` (K-402 `utf8 bayt sayısı`) |
| `korpus/zm-f023-auth-plain.dil` | ürün commit'i `23af030781a40696f803f90709356f94c04631e4`, `motor/kaynak/smtp_gonderim.dil` (blob `9aba5391…`) AUTH PLAIN çözümünün küçültmesi; kullanıcı ve parola yer tutucu | S015; K-402 sonrası `AGF5…` ve 3 parça |
| `korpus/zm-f023-imap-literal-oktet.dil` | aynı commit, `imap/kaynak/ana.dil` (blob `25cf0e4e…`) literal bayt sayımı; metin ürünün ölçüm örneği | S015; K-402 sonrası `14\|18` |
| `korpus/zm-f023-rfc2047-emoji.dil` | aynı commit, `motor/kaynak/ileti_olustur.dil` (blob `40aefd2a…`) ve `kodlamalar.dil` (blob `3ee434b5…`) kod noktası/base64 tablosu; konu ürünün örneği | S015; K-402 sonrası `😀 Fatura`, 128512, gidiş-dönüş |
| `korpus/zm-f057-bellek-ici-govde.dil` ve `govde-cozumu/` | ürün commit'i `c729a6d951b2b9933fc12e0d2be2499fcc9f02e3`, `motor/kaynak/kodlamalar.dil` (blob `36239e96…`), `mime.dil` (blob `25d5e207…` `gövdeyi çöz`), `metin_yardimcilari.dil` (blob `3f3312fe…`); saf Zee gövde çözücüsü `govde-cozumu/eski_cozucu.dil` içinde birebir, gövdeler ürünün ölçüm boylarında sentetik Türkçe HTML | S015; K-432 (RFC-0048) sonrası dört gövde biçimi ve C032, eski/yeni eşitlik testleri, 531 KB QP 29,6 sn → 0,01 sn |
| `korpus/zm-r005-bellekte-sha256.dil` | ürün reproducer'ı ZM-R005 (aynı commit, blob `f994eaab…`) | S015; K-389 sonrası gerçek SHA-256 |
| `korpus/zm-f030-yumusak-parametre.dil` | ZeeMail sürtünmesi ZM-F030 (ürün commit `a180e0c3b38384ca1b27c324811db71dc0dbe8ce`, `imap/kaynak/ana.dil` blob `26863c63…`, SHA-256 `f48c444ea345452534b9015d9952b2fb449d3e5738489c886baf52d96b9413cf`; `klasörleri listele` `kalıbı` yerine `deseni`) | A001; K-398 (ADR-175) sonrası `doğru`, `yanlış`, `doğru` |
| `ek-cikarma/ana.dil` | ürün ek çıkarma kesiti (ZM-F034, ürün commit'i `4f8c67cf6de936d1f17a689598f65cdca2bb4918`) | S015; K-389 sonrası temiz |
| `paylasilan-depo/alici/ana.dil`, `paylasilan-depo/web/ana.dil` | ürün paylaşılan ek deposu kesiti (ZM-F038, ürün commit'i `35df031accc4d010ed1ca3db1f2c479df40f2916`) | P001; K-394 sonrası temiz |
| `imap-govde-base64/ana.dil` | ürün IMAP FETCH gövde akışı kesiti (ZM-F040, ürün commit'leri `171f6b2a8dc5fcbb2f42c4f769f94a8ced968eca`, `c455cc8d1780ade481adc44752700bf6c9fdef8c`) | S015; K-396 sonrası temiz |
| `takvim-yayini/ana.dil` | ürün webmail takvim yayını rotası kesiti (ZM-F048, ürün commit'i `b75db4c7a460652f24c5d96d60817593587fbc70`) | S037; K-406 sonrası temiz |
| `korpus/rfc0040-*.dil`, `korpus/zm-f027-istemci-ip.dil`, `zm-f050-*/` | ZeeMail korpus adayları (ürün commit'i `a39356ded33f0058aacaa0f3e93bd685c745a6ce`, vakalar `ef71d39faf79a7ff15ecb4af2fae3f351eb2a270`; birebir, blob ve SHA-256 [dav-reproducer.md](dav-reproducer.md)) | S036, S015, S037, T050, T060, T062, P015 (açık) |

Reproducer'lar ürün kodundan hermetik küçültmedir; sunucu adı, alan adı,
adres, yerel yol ve ürünün geri kalan kaynağı taşınmaz (ADR-087). Etkilenen
ürün kaynakları SMTP oturum durum makinesi ve ASCII metin yardımcılarıdır.
Ürün kaydı compiler değişikliği getirmez; RFC-0039'un her alt RFC'si bu
kökü kanıt olarak anar.

## K-473, ZM-ZEE-02 — IMAP literal'inin ham baytlarını taşıma

Ürün H’nin özel deposunda `7a0f5dfa7356e9441de012058ebdaacdb75da166` commit’indeki dosyaların Git nesneleri üzerinden alınan özetler aşağıdadır. `docs/plan/rekabet-durum.md` satır 56 ve 68 bu isteği ZEE-02 olarak izler.

| Kaynak | Gözlem | SHA-256 |
|---|---|---|
| `imap/kaynak/ana.dil:44–68` | En çok 8192 baytlık bellekte okuma geçersiz UTF-8'i reddeder. | `2fb1360ad879243f1632e523d49ae5f9ea19a758033d27d35e6ed1fcef2dfac9` |
| `imap/kaynak/imap_ileti.dil:63–125,192–210` | Bir ile üç bayt arasındaki yarım UTF-8 ucu base64'ten geçici dosyaya çözülür. Dosya doğrulanıp bağlantıya aktarılır ve silinir. Ayrı CR ve LF de dosyadan gönderilir. | `6ddf809214ea656e840a5f2caf826fd64b9b10a7a8753a6ce50041b2aba51beb` |
| `imap/kaynak/imap-literal-cr.bin` | Tek bayt `0d`. | `9d1e0e2d9459d06523ad13e28a4093c2316baafe7aec5b25f30eba2e113599c4` |
| `imap/kaynak/imap-literal-lf.bin` | Tek bayt `0a`. | `01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b` |
| `docs/plan/rekabet-durum.md` | Ürün gereksinimi ve ilgili protokol sınırları. | `e5f81ae2c8e9fdfb437088a07da0ab9ea7dd606ca97ac418347b76c8f28a0a12` |

[Küçültme](imap-literal-baytlari/ana.dil) bu iki ürün yolunu tek bağlantıda
birleştirir. Boy satırı, ilk baytı ayırma, dosya özeti karşılaştırması ve
`A2 NOOP` sınama içindir. Gerçek ileti veya hesap verisi içermez.
[Çalıştırma ve kapsam](imap-literal-baytlari/README.md).
[Doğrudan sürüm](imap-ham-baytlar/ana.dil) aynı ürün ihtiyacını dosya
yetkisi olmadan sınar. İki küçültme de depo içindeki uyarlamalardır.

## K-390 ve K-397 — Boş MX listesinde doğrulama bilgisi

ZeeMail 0.4.0 isteği için incelenen ürün commit'i
`5aa0a58afe86842eb33095f3195d6d84a3b1e6bc`. SHA-256 değerleri bu
commit'teki Git nesnelerinin içeriğinden hesaplandı.

| Kaynak | Gözlem | SHA-256 |
|---|---|---|
| `disteslim/kaynak/ana.dil:66–94,356–388` | MX satırlarından öncelik ve hedef alınıyor. Planın DNSSEC bilgisi TLSA satırlarından geliyor. | `f3390591a2506e5114aeaa6107b47fd8d19372bb4becc6bf7e7def28a22a6c4b` |
| `motor/kaynak/smtp_istemci.dil:383–401` | Örtük MX ve Null MX farklı durumlar. | `7b8a3d8fab468fa5ad5257d4df2b5ab5bdbbbaa361b7faed22ae8c986504bd6d` |
| `motor/kaynak/giden_tls.dil:212–264` | Kullanılabilir TLSA ve DNSSEC bilgisi, DANE ve STS kollarının seçiminde kullanılıyor. | `36086c685505e077c1b1aed8a8212f27bcde520f18b0fe9e8f3714bbec9fb2ea` |

[Küçültme](korpus/zm-r006-bos-mx.dil) tek adayı ve yalnız başka bir ada
izin veren STS ilkesini sabitler. Boş MX listesinde TLSA doğrulaması
tek başına STS denetimini kaldırmaz. `DANE denetle` çıktısı yalnızca
sonraki denetimi seçer. `AD için MX yanıtını almayı dene` sayesinde
NODATA halinde yanıtın doğrulaması ve kanonik adı aynı sorgudan okunur.
NXDOMAIN, Null MX ve farklı hedefe bu aday için TLSA sorgusu yapılmaz.
Gerçek teslim ve üründe uygulanan ilkenin doğrulanması açık (GB-219).

```sh
cd compiler
cargo test --locked --test dns_surec_testi --test dns_testi
```

## K-397 — DANE-TA ve MX adına doğrulanmış çapa (GB-223)

[Çapa denetimi](korpus/zm-f041-dane-ta.dil) yukarıdaki
`motor/kaynak/giden_tls.dil` ihtiyacına ve ZM-F041 giden STARTTLS
akışına dayanan depo içi küçültmedir. Bir TLSA kaydını, iki ayrı
DNS doğrulama sonucunu ve o MX'in STARTTLS raporunu alır. Deneme
sertifikaları yerelde üretilir. [Süreç testi](../../compiler/tests/giden_baglanti_surec_testi.rs)
örneği gerçek TLS oturumunda çalıştırır. DNS doğrulama değerlerini
bu test sabit verir. TLSA eşleşmesi yoksa teslim komutu göndermez.
İnternet teslimi ve gerçek ürünün geçişi kapsam dışındadır.

```sh
cd compiler
cargo test --locked --test giden_baglanti_surec_testi --test giden_baglanti_testi dane_ta_
```

## ZM-ZEE-04, koleksiyon ve zamanlama (K-364, 14 Aralık 2026)

Ürün H kaynağı `7a0f5dfa7356e9441de012058ebdaacdb75da166` için dosya
içeriğinin SHA-256 değerleri aşağıdadır. [DAV kanıtı](dav-reproducer.md)
ürün kimlik çözümünü ve eksik yöntemlerin sınırını açıklar.

| Ürün dosyası | SHA-256 |
|---|---|
| `dav/kaynak/ana.dil` | `ebd91bd6f207d5644b976bf95d9aad122e7bb015d08d98cafefaab46866789f5` |
| `docs/plan/rekabet-durum.md` | `e5f81ae2c8e9fdfb437088a07da0ab9ea7dd606ca97ac418347b76c8f28a0a12` |
| `docs/isletim/dav.md` | `2b9ef45edf6d70fcaf339184109881c127a2a695df826c809a01f2943565836b` |

## K-471, ZM-ZEE-05 — IMAP yanıtında yazma ilerlemesi

Ürün H'nin `7a0f5dfa7356e9441de012058ebdaacdb75da166` commit'indeki Git
nesnelerinin içeriğinden hesaplanan SHA-256 değerleri aşağıdadır.

| Ürün kaynağı | Gereksinim | SHA-256 |
|---|---|---|
| `docs/plan/rekabet-durum.md:59,71` | Yazma ilerlemesi durunca ayrı sürede kapatma ve üç milyon satırlık gerçek soket denemesi | `e5f81ae2c8e9fdfb437088a07da0ab9ea7dd606ca97ac418347b76c8f28a0a12` |
| `imap/proje.dil:20` | Okuma için 1800 saniye boşta süresi | `af1a8d7353edec521eb96c0f7071b99a626919c2c4824c68a471c2c6abe9451d` |
| `imap/kaynak/imap_ileti.dil:212–247` | Satır yazma hatasında kapatma ve her 500 bin satırdan sonra adım bütçesi için kısa okuma | `6ddf809214ea656e840a5f2caf826fd64b9b10a7a8753a6ce50041b2aba51beb` |

[IMAP küçültmesi](imap-yazma-suresi/ana.dil) tek bir FETCH yanıtı üretir.
Gerçek posta ve SQL kullanmaz. Yanıtın arasına bir okuma girmez. Test
dinleyicinin adını ve yerel bağlantı noktasını değiştirir. Okumayan
istemci için [projedeki](imap-yazma-suresi/proje.dil) 1800 ve 2 saniyeyi,
ilerleyen istemci için 1 ve 4 saniyeyi kullanır. İki durumda da başka bir
istemcinin NOOP komutu çalışır. İkinci test release profilinde üç milyon
satırı sıra, UID ve CRLF dahil karşılaştırır, tek bitiş satırı ve EOF ister.
Günlük debug koşusu 150 bin satır kullanır.

```sh
cd compiler
cargo test --locked --release --test ag_baglantisi_surec_testi --test ag_baglantisi_tls_testi --bin dil yazma_suresi_
```

Bu depo içi deneme ürünün kendi kurulumunda yapılacak kabulün yerini
tutmaz. Ürün sürümünün yükseltilmesi ve geçici okumanın kaldırılması
ürün ekibinin doğrulamasını bekliyor.

## K-404 — Parola değişiminde yarışan web oturumları

Ürün H için incelenen commit `5aa0a58afe86842eb33095f3195d6d84a3b1e6bc`.
Özetler bu commit'teki Git nesnelerinin içeriğinden hesaplandı.

| Dosya | Gözlem | SHA-256 |
|---|---|---|
| `web/kaynak/rota_posta.dil:1461–1487` | Kanonik adres ve Argon2id doğrulamasından sonra ara MFA rolü ya da normal oturum açılıyor. | `87b1b45c7fe89da50319b9b883ff75d3b20684f39a5ee67b8ab7645258abddd0` |
| `web/kaynak/rota_ayarlar.dil:497–530` | Değişim sonrası diğer oturumlar tek tek iptal ediliyor ve geçerli oturum döndürülüyor. | `629cc304695be802776ff4c1403797457d6d868cad07cf9cfc21f70743841085` |
| `web/kaynak/rota_parola.dil:86–115` | Sıfırlama tamamlanınca listedeki bütün oturumlar iptal ediliyor. | `5eec1329604827a808c94e1f04b634bf97b86d0f3a30c0b800e337a799f89550` |

[Küçültme](korpus/k404-oturum-iptali.dil) tek sentetik kullanıcı ve
geçici bir PHC dosyası kullanır. Sınama, müşteri verisi kullanmadan iki
gerçek `dil` sürecini aynı oturum deposuna bağlar. Birinci sırada eski
parola doğrulandıktan sonra giriş durur. Diğer işçi parolayı değiştirir
ve giriş 503 ile çerezsiz reddedilir. İkinci sırada toplu iptal
hazırlandıktan sonra giriş tamamlanır. İptal kaydedilince eski oturum
iki işçide de 401 alır. Yeni parola ve başka kullanıcı çalışır.

```sh
cd compiler
cargo test --locked --test web_cok_surec_testi k404
```

Üründeki PostgreSQL satır kilidi, MFA akışı, tek kullanımlık sıfırlama
jetonu ve yeni çağrının ürüne taşınması bu sınamanın dışında kalır.
[Geçiş rehberi](../../docs/web-production-profili.md) bağımsız kayıtların
uzlaştırmasını açıklar.

## K-498 — Takvim zamanlama başlıkları

Ürün H için incelenen commit `1bc2b68eb50969ee74bfcfa6626a8f305e4f3a3d`.
Özetler bu commit'teki dosya içeriğinden hesaplandı.

| Dosya | Gözlem | SHA-256 |
|---|---|---|
| `dav/kaynak/ana.dil` | PUT ve DELETE yalnız `If-Match` ve `If-None-Match` okuyor, yanıta yalnız `ETag` yazıyor; dil öbür başlıkları açmadığı için zamanlama koşulu yazma işlevine ulaşmıyor. | `18b21b360cfddcb46f20239b304500e9954163479627859e2f5c381909b7f5fa` |
| `web/gocler/0233_dav_zamanlama_etiket.sql` | Yazma işlevi koşulu ve yanıt tercihini `Metin` olarak alıyor: eksik başlık boş, etiket tek ve güçlü, tercih `T` ya da `F`; başka biçim 400. | `058a9d5f5266170be41667735c09312a9fec8abeaf6301a4681e7bc5df914486` |
| `web/araclar/dav-zamanlama-etiket-sinama.py` | HTTP kabulü GET ve PUT yanıtında `Schedule-Tag`, bayat etikette 412, bozuk değerde 400 bekliyor; bir PUT yanıtında `ETag` yokken `Schedule-Tag` var. | `d240df15733cda552c625b241b2386eac278fcdcb94f6143db471796b1b88f2d` |

[Küçültme](korpus/k498-zamanlama-basliklari.dil) veritabanı yerine sabit
etiket kullanır; müşteri verisi taşımaz. Ürünün sınaması MOVE ve COPY
kullanmadığı için bu yöntemler dilimin dışında kaldı.

```sh
cd compiler
cargo test --locked --test web_testi k498
```

Ürünün rotalarını yeni başlıklara geçirmesi ve kendi HTTP kabulünü koşması
bu depodaki sınamanın dışındadır.
