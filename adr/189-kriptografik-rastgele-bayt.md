# ADR-189 — Kriptografik rastgele bayt

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-460, GB-213; [RFC-0051](../rfcs/0051-kripto-ilkelleri.md)
  Dilim A; [ADR-188](188-baytlar-sha256-ve-sabit-zamanli-esitlik.md),
  ADR-083 (kriptografi yetkinliği), ADR-059 (core freeze)

## Bağlam

Ürün J'nin anahtar kurulumunda her uç 32 baytlık bir rastgele değer üretir ve
taahhüde katar. Zee'de kriptografik rastgelelik yalnız kapalı yüzeylerin
içindeydi (TOTP anahtarı, oturum ve CSRF belirteci, parola tuzu); `1 ile 100
arasında rastgele sayı` tohumlu, oyun amaçlı üreteçtir ve güvenlik için
kullanılamaz. Ürün iskeleti bu yüzden rastgele değeri dışarıdan alıyordu.

## Karar

1. `<n> rastgele bayt` `n` baytlık `Baytlar` verir. `n` `TamSayı`dır; 1–65 536
   aralığı dışındaki boy çalışmayı C028 ile durdurur.
2. Kaynak yalnız işletim sisteminin kriptografik üretecidir (`getrandom`,
   zaten doğrudan bağımlılık). Üreteç yanıt vermezse C028'dir; zayıf kaynağa,
   saate ya da tohumlu üretece düşülmez.
3. `kriptografi` yetkinliği ister (merkezi iç işlev kaydı
   `guvenlik.rastgele_baytlar`). Yetkinlik kapalıyken C028'dir.
4. Deterministik `zee-io-1` profilinde (`dil dene`, hermetik testler) baytlar
   sayaçtan SHA-256 ile türetilir: aynı program aynı baytları üretir. Bu
   değerler gizlilik sağlamaz ve yalnız sınama içindir.
5. IO izi olayı `rastgele_baytlar` boyu ve üretilen baytları onaltılık yazar;
   yeniden oynatma aynı değeri verir.
6. Playground (WASM) üretmez: C028.
7. IO işlevi ana `GirdiCikti` arayüzüne değil yeni `KriptoIo` ailesine girer
   (`kripto_ailesi` modülü; ADR-183 kuralı). Sonraki kripto IO işlevleri de
   bu aileye eklenir; saf ilkeller IO değildir.

## Gerekçe

- **`Sonuç` değil çalışma hatası:** üretecin yanıt vermemesi programın
  sürdürebileceği bir durum değildir; "başarısızsa zayıf rastgele kullan"
  dalını yazdırmamak için yüzey hata dalı sunmaz. TOTP anahtarı üretimi de
  böyledir.
- **Boy tavanı 65 536:** ürün 32 bayt kullanır; tavan tek çağrıda tükenen
  belleği sınırlar ve daha büyük ihtiyaç döngüyle karşılanır.
- **Yeni kelime yok:** `rastgele` ve `bayt` var olan kelimelerdir.

## Bilinçli sınırlar

- Üretilen değer `Baytlar`dır: düşerken sıfırlanmaz ve IO izine açık yazılır.
  Açık rastgele değerler (kurulum değeri, tuz, kimlik) içindir. Anahtar
  malzemesi için sır değeri ve `<n> rastgele sır` RFC-0051'in sonraki
  parçasıdır; o güne dek bu kalıpla üretilen baytlar anahtar olarak
  kullanılırsa iz dosyası anahtarı taşır.
- Dil üretecin sağlığını ölçmez; işletim sistemine güvenir.

## Elenenler

- Tohumlu üreteci (`rastgele sayı`) bayt için genişletmek: tahmin edilebilir.
- Onaltılık `Metin` döndürmek: ürün ham baytı özetler ve çerçeveye koyar.
- Üretimde dışarıdan tohum ya da sabit değer vermek: sınama, değeri işlem
  girdisi yaparak ya da hermetik profille yapılır.

## Sonuçlar

- Ürünün kurulum değeri Zee'de üretilir
  (`dogfood/urun-j/korpus/j011-kurulum-rastgelesi.dil`).
- `zee-io-1` profiline yeni bir hermetik gözlem eklendi; var olan gözlemler
  değişmedi (`docs/deterministik-io-profili.md`).
