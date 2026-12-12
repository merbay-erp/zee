# ADR-185 — `Baytlar` değer türü: değişmez, içeriği görünmeyen, sınırlı

- **Durum:** kabul (12 Aralık 2026)
- **Tarih:** 12 Aralık 2026
- **İlgili kayıt:** K-459, GB-208; [RFC-0050](../rfcs/0050-sinirli-baytlar.md)
  Dilim A; ADR-167 (bellekteki metin ↔ bayt), ADR-046 (katman mimarisi),
  ADR-059 (core freeze)

## Bağlam

Zee'de ham bayt dizisi için değer türü yoktu. Ürün J ikili çerçevesini
onaltılık metin olarak taşıyor, metni harflerine ayırıp her haneyi 16 harflik
alfabede arıyor ve baytları `TamSayı` listesinde tutuyordu (F007,
`dogfood/urun-j/korpus/j007-cerceve-onaltilik-elle.dil`). Hane, uzunluk ve boy
denetimi ürün kodundaydı; bayt başına iki arama ve bir liste öğesi harcanıyordu.
K-402 dönüşümleri yalnız geçerli UTF-8 için doğrudur, ikili içeriği taşıyamaz.

## Karar

1. `Baytlar` yeni bir değer türüdür: 0–255 oktetlerin sıralı, değişmez dizisi.
   Değer semantiği spec/17 ile aynıdır; paylaşım dil içinden gözlemlenemez.
2. Bütün Dilim A yüzeyi mevcut iyelik/özellik ailesindedir (saf `Ozellik`):
   yetkinlik istemez, IO izine olay yazmaz. Yeni cümle, koşul, komut ve tanı
   kodu yoktur. Üç yeni kalıp kelimesi: `baytlar`, `baytları`, `baytlarını`.
3. Çözme hataları yeni kod yerine C032'yi kullanır; onaltılık için yeni `tür`
   değeri `biçim`dir. RFC taslağındaki ayrı C0NN kodu açılmadı: aynı hata
   ailesi, aynı `tür` + `konum` sözleşmesi.
4. Değer metni içeriği göstermez (`<N bayt>`). İçerik metne yalnız açık
   `onaltılık karşılığı` ya da `base64 karşılığı` ile çıkar. Dosyaya doğrudan
   yazım derleme tanısıdır (T025).
5. `ile` zinciri tür yönlüdür: bütün parçalar `Baytlar` ise sonuç `Baytlar`,
   aksi hâlde eskisi gibi metindir. RFC taslağındaki ayrı `birleşimi` kalıbı
   açılmadı.
6. Onaltılık değişmez (`"0a ff" onaltılık baytları`) derlemede denetlenir;
   çalışma anı girdisi yalnız `… baytlarını almayı dene` ile `Sonuç` olarak
   çözülür.
7. `Baytlar` yalnız `Sonuç` ve `Seçenek` içinde taşınır. Liste öğesi, sözlük
   değeri, yapı alanı ve `göre` konusu olamaz.
8. Tek değer spec/24 metin tavanıyla (16 MiB) sınırlıdır; çıktı boyu ayırmadan
   önce denetlenir.

## Gerekçe

- **Değişmezlik:** paylaşımlı değiştirilebilir tampon, serbest bırakılmış
  tamponu okuma ve iki görevin aynı tamponu görmesi sorunlarını dile taşırdı.
- **Görünmeyen içerik:** bayt değerleri çoğu zaman anahtar, belirteç ya da
  kullanıcı verisidir. `yaz paket` içeriği gösterseydi günlüğe sızma tek
  satırlık bir kaza olurdu.
- **C032'nin yeniden kullanımı:** ürün hata sınıfını zaten `tür` alanından
  okuyor; ikinci bir kod aynı kararı iki yerde yazdırırdı.
- **Tür yönlü `ile`:** RFC'nin Dilim C örneği (`paket paket ile … olsun`) zaten
  bunu varsayıyordu; ayrı kalıp aynı işi iki yazımla yaptırırdı. Karışık
  zincirin metne düşmesi K-004 davranışını değiştirmez.
- **Kapsayıcı sınırı:** liste ve sözlük üretimi (JSON, CSV, sıralama) bayt
  öğesi için tanımsızdır; ürün kanıtı olmadan açılmadı.

## Elenenler

- Liste\<TamSayı\> üzerinde yardımcı kalıplar: bayt başına 16+ bayt bellek,
  aralık denetimi yine ürün kodunda kalırdı.
- Değişmezde biçim denetimini çalışma anına bırakmak: bozuk değişmez ancak o
  satır koşulunca görülürdü.
- Dilim alma (`paketin 4 baytından 8 baytı`): iki ifade argümanı yeni AST
  düğümü ister; okuyucuyla birlikte Dilim B'ye bırakıldı.

## Sonuçlar

- `ayristirici → kodlama` kenarı eklendi (`sozdizimi` → `temel`): değişmezin
  biçimi tek uygulamayla denetlenir. `kodlama` bağımlılıksızdır; yeni SCC ve
  ters katman geçişi yoktur.
- `x x ile y olsun` `Baytlar` için yerinde büyümez; döngüyle paket kurmak
  karesel kopyalar. Dilim C bunu kapatır.
- Web yanıtı ve `yaz` `Baytlar` için `<N bayt>` gönderir; bağlantı ve dosyayla
  bayt alışverişi Dilim D'dir.
- Alan okuma (u16/u32) yoktur; ürün J üst bilgisini Dilim B gelene dek eski
  yolla çözer.
