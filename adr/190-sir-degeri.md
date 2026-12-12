# ADR-190 — Sır değeri

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-460, GB-214; [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
  Dilim A; [ADR-188](188-baytlar-sha256-ve-sabit-zamanli-esitlik.md),
  [ADR-189](189-kriptografik-rastgele-bayt.md), ADR-059 (core freeze)

## Bağlam

Ürün J'nin uçları anahtar malzemesi tutar: kurulumdan türetilen oturum
anahtarı ve onu doğrulayan karşılaştırma. Bu malzeme `Baytlar` içinde
taşınırsa üç sorun kalır: tampon düşerken sıfırlanmaz (GB-208, GB-210 ve
GB-213'te bilinçli sınır), `onaltılık karşılığı` ile tek satırda metne çıkar
ve IO izine açık yazılır.

## Karar

1. Yeni değer türü `Sır`: 1–255 baytlık, değişmez anahtar malzemesi.
2. Üç kalıp:
   - `<n> rastgele sır` → `Sır` (işletim sistemi üreteci, `kriptografi`
     yetkinliği);
   - `<baytlar>ın sırrı` → `Sır` (kopyalar; saf);
   - `<sır>ın ifşa edilmiş baytları` → `Baytlar` (tek bilinçli çıkış; saf).
3. Tampon düşerken ve her kopya ayrı ayrı sıfırlanır (`zeroize`).
4. İki `Sır`ın eşitliği sabit zamanlıdır (`subtle`, ADR-188 ile aynı
   karşılaştırma). Büyüklük karşılaştırması ve `Baytlar` ile eşitlik yoktur.
5. `Sır` yazılamaz, `ile` zincirine giremez ve dosyaya gidemez: T071.
   Çalışma zamanı ayrıca değer metnini `<sır>` verir; boyu da göstermez.
6. `Sır` liste öğesi, sözlük değeri, yapı alanı, `Sonuç` ya da `Seçenek`
   içeriği olamaz. İşlem parametresi ve dönüş türü olabilir.
7. Boy dışı giriş ve üretim hatası C028'dir.
8. IO izi `rastgele_sir` olayına yalnız boyu ve başarı durumunu yazar.
   İçerik izde olmadığı için bu olayı taşıyan iz yeniden oynatılamaz:
   oynatıcı C028 ile durur, sessizce başka değer üretmez.
9. Hermetik `zee-io-1` profilinde sır sayaçtan türetilir (gizli değildir).

## Gerekçe

- **Kapsayıcı yasağı türle sağlanır:** `Sır` kapsayıcıların kabul ettiği
  veri türleri kümesine hiç girmez; ayrı denetim listesi tutulmaz. JSON,
  sorgu parametresi, uygulama durumu ve hata verisi bu kümeden beslendiği
  için sır onlara ulaşamaz.
- **Çift güvence:** T071 derlemede yakalar; atlanan bir yol kalsa bile değer
  metni içeriği taşımaz.
- **`Sonuç` yok, çalışma hatası var:** boy hatası program hatasıdır; üretecin
  yanıt vermemesi sürdürülebilir bir durum değildir (ADR-189 ile aynı).
- **255 bayt:** tek HKDF-SHA256 çağrısının çıktı sınırından küçük, simetrik
  ve eğrisel anahtarlar için fazlasıyla yeterli; değer gövdesinin dışında
  bütçe hesabı gerektirmez.
- **İz yeniden oynatması reddedilir:** içerik yazılsaydı iz dosyası anahtar
  kasası olurdu; sessizce yeni değer üretmek ise kayıtlı IO ile uyuşmayan
  yanıltıcı bir koşu verirdi.

## Bilinçli sınırlar

- Sıfırlama "en iyi çaba"dır: yığındaki ara kopyaları, kayıtçıları ve takas
  alanını kapsamaz; bellek kilitlenmez (`mlock` yok).
- `<baytlar>ın sırrı` kaynağı sıfırlamaz; `ifşa edilmiş baytları`nın döndüğü
  `Baytlar` artık korunmaz.
- Sıfırlamanın kendisi sınamada gözlenmez (serbest bırakılan belleği okumak
  güvenli Rust'ta mümkün değildir); söz denetlenmiş pakete dayanır.
- Eşzamanlı göreve geçen sır kopyalanır; her kopya ayrı sıfırlanır.
- Sırrı tüketen ilkeller (anahtar anlaşması, türetme, şifreleme) bu kararda
  yoktur; RFC-0051 Dilim B–C.
- `Sonuç<Sır>` bu kararda yoktur, çünkü başarısız olabilen bir sır üreticisi
  henüz yoktur. RFC-0051 Dilim B'nin anahtar anlaşması ve türetmesi başarısız
  olabilir; `Sonuç` taşıyıcısı o dilimde, kendi kararıyla açılır.

## Elenenler

- `Baytlar`a "gizli" bayrağı: tür ayrımı olmadan sızıntı yolları derlemede
  yakalanamaz.
- Sır boyunu veren özellik: boy çoğu zaman gizli değildir, ama değer metni ve
  hata iletileri için tek kural ("hiçbir şey göstermez") daha sağlamdır.
- İzde içeriğin şifreli saklanması: anahtar yönetimi sorununu ize taşır.

## Sonuçlar

- Yeni kalıp kelimeleri: `sır`, `sırrı`, `ifşa`, `edilmiş`. Yeni tanı: T071.
- `zeroize` kilitli ağaçtaki aynı sürümle doğrudan bağımlılık oldu; ağaca
  yeni paket girmedi.
- Ürün aynası: `dogfood/urun-j/korpus/j012-oturum-sirri.dil`.
