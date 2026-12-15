# Usability oturum özeti

[Oturum kitine](../usability-kiti.md) göre yalnız onamlı, eksiksiz ve
anonim gerçek formları say. Pilotları, sentetik denemeleri ve başka
protokol sürümlerini dışarıda tut. Eksik yanıtı tahmin etme, eksik
örneklemle eşik kararı verme. İmzalı belgeleri ekleme.

| Örneklem denetimi | Kayıt |
|---|---|
| Tarih aralığı ve anonim formların konumu | ____ |
| Protokol sürümü | `K016-1` |
| Çocuk (8–14 yaş, C01–C10) ve profesyonel (P01–P05), her kod bir kez | `__/10` ve `__/5` |
| Onam ve izin süreci denetlenen formlar | `__/15` |
| Eksik veya dışarıda kalan form sayısı ve anonim gerekçesi | ____ |
| K-016 kart sırası A-B-C / B-C-A / C-A-B | `__/5`, `__/5`, `__/5` |

## K-016 işlem çağrısı

[Karar paketi §5](../k016-cagri-karar-paketi.md) uyarınca öğretimden sonra
hem çağrılan işlemi hem bağlanan sonuç adını doğru açıklayanları say.
`kısmen` yanıtı doğru sayılmaz. Son yazma tercihini formdaki son tercihlerin
üçüncü alanından al. Kartların 1–5 puanlarını oya çevirme. `hiçbiri` diyenler
paydada kalır.

| Ölçüt | A | B | C | Hiçbiri | En az |
|---|---:|---:|---:|---:|---:|
| Öğretim sonrası doğru — toplam | | | | — | 12/15 |
| Öğretim sonrası doğru — çocuk | | | | — | 7/10 |
| Öğretim sonrası doğru — profesyonel | | | | — | 4/5 |
| Son tercih — en doğal | | | | | — |
| Son tercih — en anlaşılır | | | | | — |
| Son tercih — yazarken seçerim, toplam | | | | | 9/15 |
| Son tercih — yazarken seçerim, çocuk | | | | | 6/10 |
| Son tercih — yazarken seçerim, profesyonel | | | | | 3/5 |

Aşağıdaki hücrelere prototipin kanıt bağlantısını veya açık kalan eksiği yaz.
Yedi bağlamın tümü aynı genel çağrı kuralıyla ifade edilebilmeli.

| Teknik kanıt | A | B | C |
|---|---|---|---|
| Değere bağlama | | | |
| Cümle çağrısı | | | |
| İç içe ifade | | | |
| Doğrudan dönüş | | | |
| Özyineleme | | | |
| Tanım sırasından bağımsızlık | | | |
| Birden çok belirtecin tek argüman olarak ayrıştırılması | | | |
| Golden örnekte tek AST | | | |
| Karşı örnekte güvenilir tanı | | | |
| Biçimlendirip yeniden ayrıştırınca aynı AST | | | |

- Serbest üretimde yinelenen kalıplar ve sayıları ____
- Kart sırasının etkisi ve alt grupların ayrıştığı noktalar ____
- Sayılar ve teknik kanıtlarla gerekçelendirilmiş karar, V1-P0-07 durumu ____

Tüm koşulları geçen A, RFC-0006 için tam kabul adayıdır. C için ayrıca
RFC-0021 revizyonu ve göç planı gerekir. B tek başına iç içe ifade sağlamaz.
B doğal tercih eşiğini geçerse RFC-0021 yeniden açılır. Eşikler karşılanmazsa
veya gruplar ayrışırsa K-016 açık kalır.

## K-093 gezme ve değer semantiği

G1 ve G2 çiftlerini aynı kişinin aynı aşamadaki yanıtlarından say.
Çocukların isteğe bağlı G3 yanıtlarını profesyonel sayımına katma.

| Ölçüt | Kişi | Önceden belirlenen sonuç |
|---|---:|---|
| İlk G1/G2 = B/B | `__/15` | En az 10 ve sonraki satırda en az 13 ise değer-sonuç modeli desteklenir. |
| Öğretim sonrası G1/G2 = B/B | `__/15` | İlk B/B eşiğiyle birlikte değerlendirilir. |
| İlk G1/G2 = B/A | `__/15` | En az 10 ise alternatif yeniden açılır, kod değişmeden ikinci oturum yapılır. |
| Profesyonel G3 = B | `__/5` | En az 3 ise kopya ve paylaşılan referans açıklaması yeniden ele alınır. |

- RFC-0019 kararı ve gerekçesi, V1-P1-05 durumu (iki seçenek de eşiği geçmezse açık) ____
- G3 için ayrı açıklama kararı ____

## K-180 sıra erişimi

Aynı yüzeyi hem yazan hem seçen kişiyi o yüzey için **bir kez** say.
Farklı yüzeyler yazıp seçen kişi iki ayrı satıra girer. Her satırda tekil
kişi sayısını `serbest + kör − her ikisi` olarak hesapla.

| Yüzey | Serbest | Kör | Her ikisi | En az birinde, tekil kişi |
|---|---:|---:|---:|---:|
| 1. `kelimelerin 3. öğesi yaz` | | | | `__/15` |
| 2. `kelimelerin üçüncü öğesi yaz` | | | | `__/15` |
| 3. `kelimelerin sıra. öğesi yaz` | | | | `__/15` |

- Serbest üretimleri sınıflandırma gerekçesi, diğer yazımlar ve sayıları ____
- Gösterim sıralarına göre kişi sayıları 123 `__/2`, 132 `__/3`, 213 `__/3`, 231 `__/2`, 312 `__/2`, 321 `__/3`
- Taban yanıtları, armut `__/15`, kiraz `__/15`, diğer `__/15`
- En az 10/15 tekil kişiye ulaşan yüzeyler ve armut için 12/15 eşiğinin sonucu ____
- RFC-0029 ile karşılaştırma ve varsa aykırı bulgunun kaydı ____

K-386 sonrasında bu ölçüm geriye dönük doğrulamadır. Dil değişikliği yeni
RFC gerektirir. Bu sayılar K-016 ve K-093 kararlarına katılmaz.

## İzlenebilir değişiklikler

- Sesli okuma ve yazma görevinde takılmalar, yeni kalıplar ve günlük kayıtları ____
- RFC, spec ve gerekiyorsa göç adımları ____
- Parser, biçimlendirici, LSP, golden, karşı örnek ve testler ____
- README, sürüm notu, V1 kapısı ve backlog ____
