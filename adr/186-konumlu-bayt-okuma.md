# ADR-186 — Konumlu bayt okuma: durumsuz, sınır denetimli, `Sonuç` dönen

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-459, GB-209; [RFC-0050](../rfcs/0050-sinirli-baytlar.md)
  Dilim B; [ADR-185](185-baytlar-deger-turu.md) (`Baytlar` değer türü),
  ADR-059 (core freeze)

## Bağlam

RFC-0050 Dilim B taslağı durum tutan bir `BaytOkuyucu` öneriyordu: adlı bir
değişkenin konumunu ilerleten okumalar, on dört tamsayı biçimi, uzunluk önekli
alan ve atlama. Ürün J'nin kaynağı ise alanları **mutlak konumdan** okuyor:
`baytlar ve 6 ile u16Oku`, `baytlar ve 24 ile u32Oku`. Üst bilgi sabit
yerleşimlidir (32 bayt), bütün alanlar işaretsiz ve büyük uçludur; yük,
üst bilgideki boy alanıyla dilimlenir. Okuyucunun çözdüğü sorun (akışta sırayla
ilerleme) üründe yoktur.

## Karar

1. Okuma durumsuzdur ve `Baytlar` değerinin üzerinde saf bir ifadedir:
   `paketin K baytından <biçim> okumayı dene` (`Sonuç<TamSayı>`) ve
   `paketin K baytından N baytını okumayı dene` (`Sonuç<Baytlar>`).
2. Konum sıfır tabanlıdır (K-389 dosya aralığı ve protokol belgeleriyle aynı).
3. Biçimler yalnız ürünün kullandıklarıdır: `u8`, `u16be`, `u32be`.
4. Sınır dışı okuma C032 `eksik`, negatif konum/boy C032 `aralık` Sonucudur;
   çalışma hatası ya da Rust paniği değildir. Yeni tanı kodu yoktur.
5. Ayrı `bayt_okuyucu` fuzz hedefi açılmadı; çekirdek işlevler var olan
   `kodlama` hedefinin kâhinine eklendi (kararlı testte de koşar).

## Gerekçe

- **Görünür konum:** her okuma konumunu kaynakta taşır; gizli imleç yoktur.
  Atomiklik kendiliğinden gelir, çünkü değişen durum yoktur.
- **Asgari yüzey:** yeni değer türü, cümle ve yetkinlik gerekmez; var olan
  `baytından … baytını … okumayı dene` kelimeleri (K-389) yeniden kullanılır.
  Yeni kelimeler yalnız üç biçim adıdır.
- **Uzunluk önekli alan gereksizleşir:** dilim kaynağın içinde kaldığından
  düşmanca bir boy alanı bellek büyütemez; ürün boyu okur, sınırıyla
  karşılaştırır, sonra dilimler.
- **Yalnız `Sonuç`:** sınır dışı okumayı çalışma hatası yapan ikinci bir kalıp
  (liste öğesindeki gibi) açılmadı. Ürün boyu bir kez denetleyip iki küçük
  yardımcı işlemle (`u16 oku`, `u32 oku`) bugünkü çağrı biçimini korur.

## Elenenler

- `BaytOkuyucu` değer türü: adlı değişkeni değiştiren ifade, on beşten fazla
  yeni kelime ve yeni bir tür; ürün kanıtı yok.
- Küçük uçlu, işaretli ve 64 bit biçimler: kanıt yok. `u64` ayrıca `i64`
  üst sınırı için özel hata ister.
- Biçimi metin argümanı yapmak (`"u16be"`): yazım hatası derlemede
  yakalanamazdı.

## Sonuçlar

- Dört alan okuyan ürün kodu dört `Sonuç` üretir; daraltma `başarılıysa`
  dalı ister. Yardımcı işlem bu tekrarı tek yere toplar
  (`dogfood/urun-j/korpus/j008-ustbilgi-alanlari.dil`).
- Akış halinde, değişken uzunluklu kayıt dizisi okuyan bir ürün konumu kendisi
  taşır. Böyle bir ürün kanıtı gelirse okuyucu yeniden değerlendirilir.
- Yazım yönü (tamsayıyı bayta çevirme) Dilim C'dedir; ürün çerçeveyi kurarken
  eski yolu kullanmayı sürdürür.
