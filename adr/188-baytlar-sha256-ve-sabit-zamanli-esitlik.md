# ADR-188 — `Baytlar` SHA-256'sı ve sabit zamanlı eşitlik

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-460, GB-212; [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
  Dilim A (ilk parça); [ADR-185](185-baytlar-deger-turu.md), ADR-059 (core freeze)

## Bağlam

Ürün J uçtan uca anahtar kurulumunun Zee referans ucunu yazıyor. Kurulumun ilk
iki adımı gizli anahtar gerektirmez: bir uç, açık anahtarını ve rastgele
değerini etiketle birleştirip SHA-256 **taahhüdü** yayımlar; karşı uç,
sonradan açıklanan değerlerden aynı özeti hesaplar ve ilkiyle karşılaştırır.

Zee'de `sha256 özeti` yalnız `Metin`in UTF-8 baytlarını özetler ve 64 hane
onaltılık `Metin` verir. Ürün baytları onaltılık metin olarak taşıdığından bu
kalıp yanlış girdiyi (hanelerin kendisini) özetler. İki `Baytlar`ın eşitliği
ise ilk farklı baytta dönen düz karşılaştırmaydı.

## Karar

1. `<baytlar>ın sha256 baytları` 32 baytlık `Baytlar` verir. Saftır:
   yetkinlik istemez, IO izine olay yazmaz. `Metin` için T014'tür; metnin
   özeti `sha256 özeti` olarak kalır.
2. İki `Baytlar`ın eşitliği sabit zamanlıdır: boylar eşitse süre içerikten
   bağımsızdır. Farklı boy hemen "eşit değil"dir; boy gizli sayılmaz.
   Gözlemlenen sonuç değişmez; yeni kalıp ya da kelime yoktur.
3. Karşılaştırma `subtle` paketinin `ConstantTimeEq` uygulamasıdır. Paket
   kilit dosyasında zaten vardır (aynı sürüm); yalnız doğrudan bağımlılık
   kenarı eklenir.
4. Özet, depodaki bağımlılıksız SHA-256 uygulamasını kullanır (içerik kimliği
   için zaten kullanılan, FIPS 180-4 vektörleriyle sınanan işlev). Böylece
   özellik WASM hedefinde de aynı sonucu verir.

## Gerekçe

- **Ayrı kalıp yerine davranış:** "sabit zamanlı eşitse" gibi ikinci bir
  kalıp, kullanıcının güvenli olanı seçmeyi unutmasına yol açardı. `Baytlar`
  ikili protokol verisidir; taahhüt, etiket ve belirteç karşılaştırması olağan
  kullanımdır.
- **Akışlı özet yok:** ürün girdiyi tek seferde birleştirir (83–243 bayt).
- **Çıktı `Baytlar`:** özet başka özetin, türetmenin ve karşılaştırmanın
  girdisidir; onaltılık metne yalnız açıkça çevrilir.

## Elenenler

- `sha256 özeti`ni `Baytlar` için de tanımlamak: aynı kalıp türe göre `Metin`
  ya da `Baytlar` dönerdi.
- Sabit zamanlı karşılaştırmayı elle yazmak: derleyici iyileştirmeleri erken
  çıkış üretebilir; `subtle` bunu engelleyecek biçimde yazılmıştır.
- `sha2` paketiyle özetlemek: yalnız yerel hedeflerde bağlıdır; WASM
  derlemesinde özellik eksik kalırdı.

## Sonuçlar

- Ürünün taahhüt ve döküm adımları `Baytlar` ile yazılabilir
  (`dogfood/urun-j/korpus/j010-taahhut.dil`).
- Sabit zamanlılık kaynak düzeyinde bir garantidir; donanım ve yorumlayıcının
  öteki adımları (değerlerin okunması, dallanma) için süre sözü verilmez.
  Bu sınır GB-212'de kayıtlıdır.
- `Metin` eşitliği değişmedi. Gizli değerler için ayrı sır değeri RFC-0051
  Dilim A'nın ikinci parçasıdır.
- Sağlayıcı kararı yalnız bu iki ilkel içindir; anahtar anlaşması, türetme ve
  şifreleme için sağlayıcı ADR'si ayrıca yazılır.
