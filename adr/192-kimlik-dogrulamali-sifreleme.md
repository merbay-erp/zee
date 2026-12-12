# ADR-192 — ChaCha20-Poly1305 ile kimlik doğrulamalı şifreleme

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-460, GB-216; [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
  Dilim C; [ADR-190](190-sir-degeri.md) (sır değeri),
  [ADR-191](191-anahtar-anlasmasi-ve-turetme.md) (anahtar anlaşması), ADR-059

## Bağlam

Ürün J'nin iki ucu oturum anahtarlarını Zee'de kurabiliyor (ADR-191), ama
çerçeve yükünü şifreleyemiyor ve doğrulayamıyordu. Ürün her çerçevede yükü
oturum anahtarıyla mühürler; çerçeve üst bilgisi şifrelenmez ama doğrulanır.

## Karar

1. `<anahtar> <nonce> <ek> <açık> ile chacha20 mühürlemeyi dene` →
   `Sonuç<Baytlar>`: şifreli metin, sonunda 16 baytlık etiket (RFC 8439
   ChaCha20-Poly1305).
2. `<anahtar> <nonce> <ek> <mühür> ile chacha20 açmayı dene` →
   `Sonuç<Baytlar>`: doğrulanmış açık metin.
3. Anahtar 32 baytlık `Sır`, nonce 12 baytlık `Baytlar`, ek veri ve yük
   `Baytlar`dır; ek veri ve açık metin boş olabilir.
4. Açma doğrulanamazsa sonuç C035 `tür: doğrulama` başarısız Sonuçtur. Yanlış
   anahtar, nonce, ek veri, bozuk ya da kırpılmış şifreli metin ve etiket aynı
   hatayı verir; açık metnin hiçbir baytı dönmez.
5. Anahtar ya da nonce boyu yanlışsa, ya da mühürlenecek veri `Baytlar`
   tavanını (16 MiB, etiket dahil) aşıyorsa C035 `tür: uzunluk`.
6. İkisi de saftır: IO adaptörüne gitmez, IO izine olay yazmaz; hata değeri
   içerik taşımaz. `kriptografi` yetkinliği ister.
7. Sağlayıcı zaten doğrudan bağımlılık olan `chacha20poly1305` 0.11.0'dır
   (gizli değer deposu aynı paketin XChaCha20 türünü kullanır); bağımlılık
   değişmedi. Paket her hedefte derlendiğinden playground da destekler.

## Gerekçe

- **Tek adlı açma hatası:** hatanın nedeni (anahtar mı, etiket mi, ek veri
  mi) saldırgana bilgi verir; ürün yalnız "reddet" kararını verir.
- **Etiket sonda, ayrı değer değil:** tel biçimi budur; ürün mührü tek alan
  olarak taşır. Ayrı etiket dönüşü yanlışlıkla doğrulanmamış kullanıma kapı
  açardı.
- **Nonce'u ürün kurar:** ürünün nonce'u çerçeve alanlarından (akış ve sıra)
  türer ve atlanan sıra kabul edilir; dilde sayaç tutulamaz.
- **Anahtar `Sır`, çıktı `Baytlar`:** mühür tele gider, açık metin uygulama
  verisidir; ikisi de korunan anahtar malzemesi değildir.
- **XChaCha20 açılmadı:** ürünün teli 12 baytlık nonce kullanır; ikinci yapı
  ürün ihtiyacı olmadan yüzeyi büyütürdü.

## Bilinçli sınırlar

- **Nonce tekrarını dil önleyemez.** Aynı anahtarla aynı nonce iki kez
  kullanılırsa gizlilik ve bütünlük bozulur; sorumluluk üründedir. Rastgele
  12 baytlık nonce uzun ömürlü anahtarda güvenli değildir; sayaç kullanılır.
- Açık metin `Baytlar`dır ve sıfırlanmaz; gizli yük taşıyan ürün bunu bilir.
- Süre davranışı sağlayıcı paketin sözüdür; depoda ölçülmez.
- Akışlı (parçalı) mühürleme yoktur; yük tek `Baytlar` değeridir.

## Elenenler

- Durumlu mühür akışı (nonce sayacı dilde): yukarıda.
- Algoritma adını metin argümanı yapmak: yazım hatası derlemede yakalanmaz.
- Açık metni `Sır` döndürmek: yük anahtar malzemesi değildir; 255 bayt sınırı
  da yükü taşımaz.
- AES-GCM: üründe yok; donanım desteği olmayan hedefte sabit zamanlılığı
  zayıftır.

## Sonuçlar

- Yeni kalıp kelimeleri: `chacha20`, `mühürlemeyi`, `açmayı`. Yeni tanı yok
  (C035'e `tür: doğrulama` eklendi).
- RFC-0051'in üç dilimi de uygulandı.
- Ürün aynası: `dogfood/urun-j/korpus/j014-cerceve-muhru.dil`.
