# ADR-195 — İkilik kayan nokta ayrı kullanıcı türüdür

- **Durum:** kabul (26 Aralık 2026)
- **Tarih:** 26 Aralık 2026
- **İlgili kayıt:** K-588, RFC-0055 Dilim A, ADR-029 (madde 2'yi daraltır), ADR-059

## Bağlam

`Ondalık` toplama ve çarpmada kesindir; yinelenen çarpımda hane sayısı büyür.
Sayısal iş sabit genişlikli bir tür ister. ADR-029 madde 2 ikilik kayan
noktayı kullanıcı türü olarak yasaklıyordu.

## Karar

1. ADR-029 madde 2 yerine şu geçer: "İkilik kayan nokta, `Ondalık`tan kesin
   ayrı iki kullanıcı türü (`Kayan32`, `Kayan64`) olarak bulunur. `Ondalık`
   ile bu türler arasında ve bu türlerin kendi arasında örtük dönüşüm
   YASAKTIR."
2. ADR-029'un 1, 3, 4, 5 ve 6. maddeleri FFI için aynen kalır. 3 ve 4 dil içi
   dönüşüme de uygulanır: kayıplı dönüşümün adında `yaklaşığı` geçer; ikilikten
   onluğa ya da tam sayıya geçiş `Sonuç` verir. `kısa ondalığı` sonlu
   olmayan değerde C037 çalışma hatasıdır.
3. Madde 5'in istediği IEEE ayrıntıları spec/32'de tanımlanır. Bu, FFI
   köprüsünü açmaz.
4. `Ondalık` semantiği değişmez.
5. Sahip kararı (26 Aralık 2026): subnormali sıfırlayan işlemci kipi
   kapatılmaz. Zee kodu yürüten her iş parçacığının başında sınanır; açıksa
   program yürütülmeden açık hatayla durur. Bu, RFC-0055 5. bölümdeki
   "kapatmak ZORUNDADIR" cümlesinden bilinçli ayrılıktır; yazmaca `unsafe`
   yazmayı gereksiz kılar.
6. Sahip kararı (26 Aralık 2026): `sayı değil` üreten her işlem tek kanonik
   desen verir ve işareti sorulunca yanlış döner. x86_64 ile arm64 aynı
   işlemde farklı işaret üretebildiği için bit eşitliği başka türlü sağlanmaz.
7. Sahip kararı (26 Aralık 2026): bugün başka anlamı olan yazımlar yeni anlamı
   yalnız Kayan nesnede alır; iki anlam birden mümkünse derleme hatasıdır.
   Kayan, sözlük değeri olamaz; liste öğesi, yapı alanı, `Seçenek` ve `Sonuç`
   değeri olabilir.

## Sonuçlar

- İki sayı dünyası yan yana durur; sınır her geçişte kaynakta görünür.
- `ffi_sinir_testi.rs` "envanterde binary float yok" yerine "örtük köprü yok"
  sözünü sınar. Kesin onluk aritmetik sınaması aynen kalır.
- Yeni yazımlar uyumluluk yüzeyine girer (ADR-064).
- Tipli dizi, matematik işlevi ve üreteç bu kararın dışındadır.
