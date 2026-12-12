# RFC-0051 — Kripto ilkelleri: sır değeri, anahtar anlaşması, türetme ve kimlik doğrulamalı şifreleme

- **Durum:** **kısmi kabul** — Dilim A'dan `Baytlar` SHA-256'sı, sabit zamanlı
  eşitlik ([ADR-188](../adr/188-baytlar-sha256-ve-sabit-zamanli-esitlik.md))
  rastgele bayt ([ADR-189](../adr/189-kriptografik-rastgele-bayt.md)) ve sır
  değeri ([ADR-190](../adr/190-sir-degeri.md)) uygulandı: Dilim A tamam.
  Dilim B (X25519 ve HKDF-SHA256) sağlayıcı kararıyla birlikte uygulandı
  ([ADR-191](../adr/191-anahtar-anlasmasi-ve-turetme.md)). Dilim C
  (ChaCha20-Poly1305) uygulandı
  ([ADR-192](../adr/192-kimlik-dogrulamali-sifreleme.md), spec/26): üç dilim
  de tamam. Aşağıdaki taslak metin tarihçe içindir; her biri kendi
  ADR, spec ve testleriyle uygulanır.
- **Tarih:** 12 Aralık 2026
- **İş:** K-460
- **İlgili belgeler:** [RFC-0050](0050-sinirli-baytlar.md) (`Baytlar`),
  [ADR-185](../adr/185-baytlar-deger-turu.md),
  [ADR-187](../adr/187-tamsayi-yazimi-ve-yerinde-buyume.md),
  [spec/24](../spec/24-kaynak-guvenlik-profili.md),
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md),
  [docs/intrinsic-yetkinlik-modeli.md](../docs/intrinsic-yetkinlik-modeli.md)
- **Ürün kanıtı:** ürün J'nin Zee referans ucu ve sabit vektörü (12 Aralık 2026)
- **Freeze sınıfı:** `dogfood-change` adayı; ürün `urun-j`

## Özet

Zee bugün kriptografiyi yalnız kapalı, tek amaçlı yüzeylerle sunar: parola
özeti (`argon2`), TOTP, uygulama anahtarıyla `şifrelenmişi`, DKIM doğrulaması,
metnin ve dosyanın SHA-256 özeti. Bir protokolün uçtan uca anahtar kurulumunu
yazmak için gereken yapı taşlarının çağrılabilir yüzeyi yoktur: X25519 anahtar
anlaşması, HKDF-SHA256, ChaCha20-Poly1305, `Baytlar` üzerinde SHA-256,
kriptografik rastgele bayt ve sabit zamanlı karşılaştırma.

Bu RFC bu altı ilkeli ve onların taşıdığı anahtar malzemesi için bir **sır
değeri** önerir. İlkel yazılmaz: denetlenmiş bir sağlayıcı sarılır. Dil
kullanıcıya algoritma parametresi seçtirmez; her kalıp tek, sabit bir yapıyı
adlandırır.

| Dilim | İçerik | Durum |
|---|---|---|
| A | `Sır` değeri, rastgele bayt, `Baytlar` SHA-256'sı, sabit zamanlı eşitlik | **uygulandı**: özet ve eşitlik (ADR-188), rastgele bayt (ADR-189), sır değeri (ADR-190) |
| B | X25519 anahtar çifti ve ortak sır, HKDF-SHA256 türetme | taslak |
| C | ChaCha20-Poly1305 mühürleme ve açma | taslak |

## Hedef olmayanlar

- Yeni algoritma, parametre seçimi (tur sayısı, etiket boyu) ya da "kendi
  şifreni kur" yüzeyi.
- İmza (Ed25519, ECDSA/ES256), RSA, AES-GCM, CBOR/COSE. Ayrı ürün kanıtı ister.
- TLS'in yerine geçmek. Taşıma güvenliği mevcut TLS yüzeylerindedir.
- Anahtar deposu, anahtar yenileme protokolü, kuantum sonrası değişim.
- Protokolün kendisi (taahhüt, döküm, kısa doğrulama kodu): ürün kodudur.

## Ürünün kullanımı (tasarımın dayanağı)

Ürün J'nin anahtar kurulumu şunları ister:

1. İki uç birer X25519 anahtar çifti üretir, 32 baytlık açık anahtarları ve
   32 baytlık rastgele değerleri değiş tokuş eder.
2. Bir uç, açık anahtarını görmeden önce SHA-256 taahhüdüyle bağlanır; karşı
   uç taahhüdü **sabit zamanlı** karşılaştırır.
3. X25519 ortak sırrı hesaplanır. Sıfır ortak sır (düşük dereceli açık
   anahtar) kurulumu bitirir.
4. HKDF-SHA256 ile (tuz: döküm özeti, bilgi: sabit etiket) 68 bayt türetilir:
   yön başına birer 32 baytlık anahtar ve 4 baytlık doğrulama kodu girdisi.
5. Yük ChaCha20-Poly1305 ile mühürlenir: 12 baytlık nonce'u ürün çerçeve
   alanlarından kurar, 32 baytlık üst bilgi ek doğrulanmış veridir, etiket 16
   bayttır. Açma başarısızlığı ayırt edilebilir bir hatadır.

Ürünün referans ucu sabit bir vektörü bayt bayt yeniden üretir. Bunun için
özel anahtarın ve rastgele değerlerin **sınamada** dışarıdan verilebilmesi
gerekir.

## Dilim A — sır değeri ve temel ilkeller

### `Sır` değeri

Anahtar malzemesi `Baytlar` içinde taşınırsa üç sorun kalır: bellek düşerken
sıfırlanmaz (GB-208 ve GB-210'da bilinçli sınır), `onaltılık karşılığı` ile
tek satırda metne çıkar ve günlüğe, JSON'a, veritabanına yazılabilir.

```text
anahtar 32 rastgele sır olsun                    # Sır (32 bayt)
anahtar paketin sırrı olsun                      # Baytlar → Sır (kopyalar)
açık anahtarın ifşa edilmiş baytları olsun       # Sır → Baytlar, bilinçli çıkış
```

Önerilen normatif metin:

- TANIMLI: `Sır` 1–255 baytlık, değişmez, değer semantikli anahtar
  malzemesidir (255: tek HKDF çağrısının anlamlı üst sınırı için yeterli). Değer metni `<sır>`dır; boyu göstermez.
- ZORUNLU: `Sır` düşerken ve üzerine yazılırken tamponu sıfırlanır. Kopyalar
  ayrı tampondur ve ayrı sıfırlanır.
- YASAK: `Sır` liste öğesi, sözlük değeri, yapı alanı, uygulama durumu, JSON
  alanı, sorgu parametresi, dosya içeriği, `yaz` çıktısı ya da hata verisi
  olamaz. Görev ortamına klonlanması açık sorudur.
- ZORUNLU: `Sır`dan `Baytlar`a geçiş yalnız `ifşa edilmiş baytları` ile olur;
  bu kalıp derleme çıktısında ve lint'te aranabilir tek kaçış noktasıdır.
- ZORUNLU: İki `Sır`ın ve iki `Baytlar`ın eşitliği sabit zamanlıdır (boylar
  eşitse içerikten bağımsız süre). Büyüklük karşılaştırması yoktur.
- AÇIK: Sıfırlama, çalışma zamanının ara kopyalarını (yığın, kayıtçı, takas
  alanı) kapsamaz; garanti "en iyi çaba"dır ve öyle belgelenir. Belleğin
  kilitlenmesi (`mlock`) bu RFC'nin dışındadır.

Sabit zamanlı eşitlik için yeni kalıp önerilmez: `Baytlar` eşitliği bugün de
bayt bayt eşitliktir; yalnız uygulaması erken çıkmayan karşılaştırmaya
değişir. Gözlemlenen sonuç aynıdır. `Baytlar` eşitliği **uygulandı**
(ADR-188, `subtle`); `Sır` eşitliği de aynı karşılaştırmadır.

`Sır` **uygulandı** (ADR-190, K-460). Uygulamada kesinleşenler: yazma, metne
katma ve dosyaya gönderme T071; boy ve üretim hatası C028; kapsayıcı yasağı
tür düzeyinde (`Sonuç` ve `Seçenek` dahil); iz `rastgele_sir` olayına yalnız
boy ve durum yazar ve o iz yeniden oynatılamaz; eşzamanlı göreve geçen sır
kopyalanır ve her kopya ayrı sıfırlanır.

### Rastgele bayt

```text
değer 32 rastgele bayt olsun      # Baytlar
anahtar 32 rastgele sır olsun     # Sır
```

- ZORUNLU: Kaynak işletim sisteminin kriptografik üretecidir; üreteç yanıt
  vermezse çalışma hatasıdır, zayıf kaynağa düşülmez.
- ZORUNLU: `kriptografi` yetkinliği ister. IO izine yalnız boy yazılır;
  yeniden oynatma içeriği üretmez.
- ZORUNLU: Boy 1–255 (sır) ve 1–65 536 (bayt) aralığındadır; değişmez boy
  derlemede denetlenir.
- Sınama: deterministik IO profilinde değerler sayaçtan türetilir; üretim
  kipinde dışarıdan rastgele değer verilemez.

`<n> rastgele bayt` **uygulandı** (ADR-189, K-460): boy 1–65 536, hata C028,
iz olayı `rastgele_baytlar`. Uygulamada iz baytları açık yazar; `rastgele sır`
sır değeriyle gelir ve ize içerik yazmaz.

### `Baytlar` SHA-256'sı

```text
özet paketin sha256 baytları olsun    # Baytlar (32)
```

Metindeki `sha256 özeti` (64 hane onaltılık `Metin`) değişmez. Yetkinlik
istemez; saf ve deterministiktir. **Uygulandı** (ADR-188, K-460): özet
depodaki bağımlılıksız FIPS 180-4 uygulamasıdır ve WASM hedefinde de aynıdır.

## Dilim B — anahtar anlaşması ve türetme

**Uygulandı** (ADR-191, K-460). Uygulamada kesinleşenler, aşağıdaki taslak
metinden farklarıyla:

- Argümanlar yan yana yazılır, sonra `ile` gelir: `özel karşı_açık ile x25519
  ortak sırrını almayı dene`, `girdi tuz bilgi ile 68 baytlık hkdf sırrını
  almayı dene` (taslaktaki `ve` ve virgül işlem çağrısıyla karışıyordu).
- Ayrı anahtar çifti kalıbı yoktur: özel anahtar `32 rastgele sır`dır.
- Hata kodu C035'tir (`tür: uzunluk`, `tür: zayıf_anahtar`).
- Sır dilimi `Sonuç` değil `Sır` verir; sınır dışı dilim C028'dir.
- Sağlayıcı: `curve25519-dalek` ve `hmac` + `sha2`; ağaca yeni paket girmedi.

```text
çift yeni x25519 anahtar çifti olsun                              # Sözlük değil: aşağıya bak
açık özelin x25519 açık anahtarı olsun                            # Baytlar (32)
ortak özel ve karşı_açık ile x25519 ortak sırrını almayı dene olsun   # Sonuç<Sır>
türev ortak, tuz ve bilgi ile 68 baytlık hkdf sırrını almayı dene olsun   # Sonuç<Sır>
anahtar türevin 0 baytından 32 baytlık sırrı olsun                # Sır dilimi
```

- TANIMLI: Özel anahtar 32 baytlık `Sır`dır (`32 rastgele sır`); ayrı bir
  anahtar çifti türü açılmaz. Açık anahtar `Baytlar`dır.
- ZORUNLU: Ortak sır sıfırsa (düşük dereceli açık anahtar) sonuç C0NN
  `tür: zayıf_anahtar` başarısız Sonuçtur. Açık anahtar 32 bayt değilse
  `tür: uzunluk`tur.
- ZORUNLU: HKDF RFC 5869'dur (SHA-256). Çıktı tek `Sır`dır; boyu 1–255
  bayttır. Ürün 68 bayt türetir: ilk 64 bayt iki yön anahtarıdır (`Sır`
  dilimi), son 4 bayt açık doğrulama kodunun girdisidir ve yalnız
  `ifşa edilmiş baytları` ile `Baytlar`a çıkar.
- ZORUNLU: Tuz ve bilgi `Baytlar`dır; boş olabilir. Girdi anahtar malzemesi
  `Sır`dır.
- `Sır` dilimi yalnız `Sır` verir; konum ve boy `Baytlar` dilimiyle aynı
  kuralla denetlenir.

## Dilim C — kimlik doğrulamalı şifreleme

**Uygulandı** (ADR-192, K-460). Uygulamada kesinleşenler, aşağıdaki taslak
metinden farklarıyla:

- Argümanlar yan yana yazılır, sonra `ile` gelir: `anahtar nonce ek açık ile
  chacha20 mühürlemeyi dene`, `anahtar nonce ek mühür ile chacha20 açmayı dene`.
- Hata kodu C035'tir (`tür: doğrulama`, `tür: uzunluk`).
- Sağlayıcı zaten doğrudan bağımlılık olan `chacha20poly1305` paketidir.

```text
mühür anahtar, nonce, ek ve açık ile chacha20 mühürlemeyi dene olsun   # Sonuç<Baytlar>: şifreli ‖ etiket
açık anahtar, nonce, ek ve mühür ile chacha20 açmayı dene olsun        # Sonuç<Baytlar>
```

- TANIMLI: Yapı RFC 8439 ChaCha20-Poly1305'tir: 32 baytlık anahtar (`Sır`), 12
  baytlık nonce (`Baytlar`), 16 baytlık etiket çıktının sonundadır.
- ZORUNLU: Açma doğrulanamazsa sonuç C0NN `tür: doğrulama` başarısız
  Sonuçtur ve açık metnin hiçbir baytı döndürülmez. Yanlış anahtar, bozuk
  şifreli metin, bozuk etiket ve farklı ek veri aynı hatayı verir.
- ZORUNLU: Anahtar ya da nonce boyu yanlışsa `tür: uzunluk`tur; hata içerik
  taşımaz.
- ZORUNLU: Açık metin ve çıktı `Baytlar` tavanıyla (16 MiB) sınırlıdır.
- BİLİNÇLİ SINIR: Dil aynı anahtarla nonce tekrarını önleyemez; nonce'u ürün
  kurar. Belge ve tanı önerisi bunu açıkça söyler. Sayacı kendisi tutan
  durumlu bir "mühür akışı" değeri elenen seçenektir (aşağıda).

## Tanı

Tek yeni çalışma tanısı C0NN ("kripto işlemi reddedildi") önerilir; `tür`
değerleri `doğrulama`, `zayıf_anahtar`, `uzunluk`tur. Hata verisi anahtar,
nonce, açık metin ya da şifreli metin taşımaz. Derleme tanıları: `Sır`ın
yasak bağlamda kullanımı, aralık dışı değişmez boy.

## Sağlayıcı

Ayrı ADR ister. Ön değerlendirme:

| Aday | Durum | Not |
|---|---|---|
| RustCrypto (`chacha20poly1305`, `curve25519-dalek`, `hmac`, `sha2`, `subtle`, `zeroize`) | hepsi bugün kilit dosyasında | `gizli şifrele` zaten XChaCha20-Poly1305'i buradan kullanıyor. HKDF için ya `hkdf` paketi (yeni bağımlılık, tedarik incelemesi) ya da `hmac` üzerinde RFC 5869 bileşimi; X25519 için `curve25519-dalek` doğrudan ya da `x25519-dalek` (yeni bağımlılık). |
| `ring` | kilit dosyasında (TLS üzerinden) | Anahtar anlaşması yalnız tek kullanımlık özel anahtar sunar; özel anahtar içe alınamadığından ürünün sabit vektörü yeniden üretilemez. |

Karar ölçütleri: bağımsız denetim geçmişi, sabit zamanlı uygulama, RustSec
kayıtları, WASM hedefinde derlenme, SBOM ve çevrimdışı vendor etkisi.

## Güvenlik değerlendirmesi

| Tehdit | Önlem |
|---|---|
| Anahtarın günlüğe ya da veritabanına sızması | `Sır` değer metni `<sır>`; yasak bağlamlar derleme tanısı; tek kaçış `ifşa edilmiş baytları` |
| Düşük dereceli açık anahtar | sıfır ortak sır reddi (`zayıf_anahtar`) |
| Doğrulanmamış açık metnin kullanılması | açma başarısızsa çıktı yok |
| Zamanlama ile taahhüt/etiket tahmini | sabit zamanlı eşitlik; etiket karşılaştırması sağlayıcıda |
| Zayıf rastgelelik | yalnız işletim sistemi üreteci; hata durumunda zayıf kaynağa düşme yok |
| Nonce tekrarı | dil önleyemez; bilinçli sınır, GB kaydı ve belge |
| Hata iletisinde içerik | hata verisi yalnız `tür` taşır |
| Yetkinliksiz kullanım | rastgele üretim ve anahtar işlemleri `kriptografi` yetkinliği ister |

Her dilim `docs/guvenlik-bulgulari-v1.tsv` kaydı ve kötüye kullanım testleri
ister: aynı nonce ile iki mühür (belgelenen davranış), sıfır anahtar, kısa
etiket, kesilmiş şifreli metin, yanlış ek veri.

## Elenenler

- **Algoritma adını metin argümanı yapmak** (`"chacha20-poly1305"`): yazım
  hatası derlemede yakalanamaz ve parametre seçimi kullanıcıya kalır.
- **Durumlu mühür akışı** (nonce sayacını dil tutar): ürünün nonce'u çerçeve
  alanlarından kurulur; atlanan sıra kabul edildiğinden sayaç dilde tutulamaz.
- **Anahtarı `Baytlar`da bırakmak:** sıfırlama ve sızma sınırları karşılanmaz.
- **İlkelleri dilde yazmak:** denetlenmemiş kripto; karar gereği yok.
- **Tek "kanal kur" kalıbı:** protokol ürünündür; dil yalnız yapı taşı verir.

## Ürün kanıtı

Kanıt 12 Aralık 2026'da geldi. Ürün ekibi, başka dillerdeki iki ucun yanına
aynı sabit vektörü bayt bayt üreten bir **Zee referans ucu** yazıyor. İskelet
bugünkü dille yazılabilen kısmı (kurulum çerçeveleri, ek doğrulanmış veri,
nonce, doğrulama kodu biçimi, sıra ve tekrar kuralı) tamamlar; altı ilkelin ve
sır değerinin kullanılacağı yerler girdi ve çıktı boylarıyla işaretlidir.
İlkel çıktıları ilkeller gelene dek işlem girdisidir. Köken kaydı (kaynak
özeti, vektör özeti) uygulama dilimiyle birlikte
[`dogfood/urun-j/KOKEN.md`](../dogfood/urun-j/KOKEN.md) dosyasına yazılır.

Ürünün bildirdiği kullanım:

- SHA-256 yalnız birleştirilmiş `Baytlar` üzerinde, tek seferde (akışlı özet
  gerekmez).
- X25519 özel anahtarı oturum başına bir kez üretilir, tek değişimde
  kullanılır, saniyeler içinde bırakılır. Ham bayttan içe alma yalnız sabit
  vektör sınamasındadır; dışa verme gerekmez.
- HKDF tek çağrıdır (68 bayt).
- Mühürleme anahtarları oturum boyunca yaşar; nonce'u gönderen uç sayaçtan
  kurar. Açık veri 1–1 520 bayttır. Açma hatası tek, ayırt edilemez Sonuçtur.
- Sabit zamanlı eşitlik tek yerdedir (32 baytlık taahhüt).
- Rastgele değer uç başına 32 bayttır; sınamada dışarıdan verilir.
- Sır değerinden beklenen: sıfırlama, sızmama, eşitliğin yalnız sabit
  zamanlı olması ve ham bayttan açık adlı içe alma.

Açık depoya ürün adı, protokol adı, etiket dizgileri ve gerçek vektörler
girmez; ayna yer tutucularla küçültülür.

## Kabul testleri (uygulandığında)

- RFC 7748 (X25519), RFC 5869 (HKDF) ve RFC 8439 (ChaCha20-Poly1305) resmî
  vektörleri; bilinen düşük dereceli noktalar.
- Kötüye kullanım testleri (yukarıda) ve `Sır`ın yasak bağlamlarının her biri
  için derleme tanısı.
- Kâhin: mühürle → aç gidiş dönüşü; tek bit bozulmada `doğrulama`; hata
  verisinde girdi baytı yok.
- Sıfırlama: `Sır` düştükten sonra tamponun sıfır olduğunu gösteren birim
  testi (sağlayıcı düzeyinde) ve Miri koşusu.
- Ürün aynası `dogfood/urun-j/korpus/` altında; gerçek vektör koşusu ürün
  deposunda.

## Açık sorular

1. `Sır` tavanı 255 bayt yeterli mi? Ürün 68 bayt kullanıyor.
2. `Sır` görev ortamına klonlanabilir mi, uygulama durumunda yaşayabilir mi?
   Uzun ömürlü oturum anahtarı için gerekebilir.
3. Sınamada özel anahtarın dışarıdan verilmesi üretim kipinde nasıl
   engellenir? Öneri: `paketin sırrı` üretimde de geçerlidir (anahtar bir
   yerden gelmek zorunda), ama rastgele üretimin yerine geçirilmesi yalnız
   sınama fikstürüyle olur.
4. İkinci ürünün istekleri (ES256 doğrulama, CBOR/COSE) ayrı RFC mi?
5. Kalıp adları: `chacha20 mühürlemeyi dene` yerine Türkçe bir ad
   (`kimlikli şifrelemeyi dene`) kullanılabilirlik kartıyla karar verilir.
