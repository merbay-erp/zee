# ADR-191 — X25519 anahtar anlaşması, HKDF-SHA256 türetmesi ve sağlayıcı

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-460, GB-215; [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
  Dilim B; [ADR-190](190-sir-degeri.md) (sır değeri), ADR-059 (core freeze)

## Bağlam

Ürün J'nin iki ucu geçici anahtar çiftleriyle ortak sır kurar ve ondan iki
yön anahtarı ile bir doğrulama girdisi türetir. Referans uç iskeleti bu
çıktıları işlem girdisi olarak alıyordu; Zee'de hesaplanamıyordu. RFC-0051
sağlayıcı seçimini ayrı karara bıraktı.

## Karar

### Yüzey

1. `<özel>in x25519 açık anahtarı` → `Baytlar` (32). Özel anahtar 32 baytlık
   `Sır`dır; başka boy çalışma hatasıdır (C028).
2. `<özel> <karşı açık> ile x25519 ortak sırrını almayı dene` → `Sonuç<Sır>`
   (RFC 7748). Özel ya da açık anahtar 32 bayt değilse C035 `tür: uzunluk`;
   ortak sır sıfırsa (düşük dereceli açık anahtar) C035 `tür: zayıf_anahtar`.
3. `<girdi> <tuz> <bilgi> ile <n> baytlık hkdf sırrını almayı dene` →
   `Sonuç<Sır>` (RFC 5869, SHA-256). Girdi `Sır`, tuz ve bilgi `Baytlar`dır ve
   boş olabilir; `n` 1–255 dışındaysa C035 `tür: uzunluk`.
4. `<sır>ın <k> baytından <n> baytlık sırrı` → `Sır`. Konum sıfır tabanlıdır;
   sınır dışı dilim çalışma hatasıdır (C028).
5. Dördü de saftır: IO adaptörüne gitmez, IO izine olay yazmaz. `kriptografi`
   yetkinliği ister (derlemede denetlenir).
6. `Sır` artık `Sonuç` ve `Seçenek` içinde taşınabilir (`Sır sonucu`,
   `Sır seçeneği`); liste, sözlük ve yapı yasağı sürer (ADR-190'ın açık
   bıraktığı nokta).
7. Playground (WASM) anahtar anlaşması ve türetme yapmaz: C028.

### Sağlayıcı

| İlkel | Paket | Not |
|---|---|---|
| X25519 | `curve25519-dalek` 5.1.0 (`MontgomeryPoint::mul_clamped`, `mul_base_clamped`) | `ed25519-dalek` üzerinden zaten kilitli |
| HMAC-SHA256 | `hmac` 0.13.0 + `sha2` 0.11.0 | PostgreSQL SCRAM üzerinden zaten kilitli; `sha2` zaten doğrudan |
| Sabit zamanlı sıfır denetimi | `subtle` | ADR-188 |
| Ara değerlerin sıfırlanması | `zeroize` | ADR-190 |

Ağaca yeni paket girmedi; iki paket yalnız doğrudan bağımlılık oldu. HKDF
RFC 5869 bileşimi `hmac` üzerinde depoda yazıldı (çıkar + genişlet, ~30
satır) ve resmî vektörlerle sınanır.

## Gerekçe

- **Yeni paket yok:** `x25519-dalek` ve `hkdf` aynı işi daha kısa yazdırırdı,
  ama ikisi de tedarik zincirine yeni düğüm ekler. Eğri aritmetiği ve HMAC
  denetlenmiş paketlerde kalır; depodaki kod yalnız bileşimdir.
- **`ring` elendi:** anahtar anlaşmasında özel anahtarı içe almaya izin
  vermez; ürünün sabit sınama vektörü ve RFC 7748 vektörleri yeniden
  üretilemezdi.
- **Depodaki bağımlılıksız SHA-256 HMAC için kullanılmadı:** o uygulama
  bütünlük özetleri içindir; anahtarlı kullanımda denetlenmiş paket seçildi.
- **Sıfır ortak sır reddedilir:** RFC 7748 §6.1'in önerdiği denetim; karşı uç
  düşük dereceli nokta göndererek oturum anahtarını bilinen bir değere
  zorlayamaz.
- **`Sonuç` ve çalışma hatası ayrımı:** karşı uçtan gelen veri (açık anahtar)
  ve hesaplanan boy yakalanabilir hatadır; programın kendi sabitleri (kendi
  özel anahtarının boyu, dilim sınırları) program hatasıdır.
- **Ayrı anahtar çifti türü yok:** özel anahtar `32 rastgele sır`dır; açık
  anahtar ondan türetilir.

## Bilinçli sınırlar

- Sabit zamanlılık sağlayıcı paketlerin sözüdür; depoda ölçülmez.
- Dil, açık anahtarın karşı uca ait olduğunu doğrulamaz; kimlik doğrulama
  ürünün protokolündedir (taahhüt ve doğrulama kodu).
- HKDF tek çağrıda en çok 255 bayt verir (sır değerinin sınırı).
- Kimlik doğrulamalı şifreleme bu kararda yoktur; RFC-0051 Dilim C.

## Elenenler

- `x25519-dalek`, `hkdf` paketleri (yeni bağımlılık), `ring` (yukarıda).
- Anahtar çifti için sözlük ya da yapı dönüşü: sır kapsayıcıya giremez.
- HKDF'nin çıkar ve genişlet adımlarını ayrı kalıplar yapmak: ürün ikisini
  hep birlikte kullanır; ara anahtar dile sızmamalı.
- `Baytlar` dönen ortak sır: anahtar malzemesi sır değerinden çıkmamalı.

## Sonuçlar

- Yeni kalıp kelimeleri: `x25519`, `hkdf`, `ortak`, `sırrını`, `baytlık`.
  Yeni tanı: C035. Yeni tür yazımları: `Sır sonucu`, `Sır seçeneği`.
- Ürün aynası: `dogfood/urun-j/korpus/j013-anahtar-kurulumu.dil`.
