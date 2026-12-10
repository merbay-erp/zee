# ADR-183 — Çalışma zamanı ve alan modüllerinin sınırı

- **Durum:** kabul (10 Aralık 2026); ilk dilim (posta/DKIM) uygulandı, kalan aileler karar bekliyor
- **Tarih:** 10 Aralık 2026
- **İlgili kayıt:** K-444; ADR-046 katman yönü, ADR-059 core freeze

## Bağlam

Dış inceleme, dil çekirdeğiyle web, posta ve veritabanı gibi alan işlevlerinin
aynı crate'te büyüdüğünü söyledi. 10 Aralık 2026 kaynağında ölçülen durum:

- `ayristirici`, `cozumleyici` ve `hir`, dolaylı olarak bile posta, DNS,
  PostgreSQL, web güvenliği ya da yorumlayıcıya bağlı değildir. Sahipler arası
  çevrim izni yoktur.
- `yorumlayici` 21 iç modüle doğrudan bağlıdır. Yedisi alan modülüdür:
  `ag_satiri`, `dkim_imza`, `dkim_kripto`, `dns_teli`, `eposta`,
  `kamu_son_ekleri`, `web_guvenligi`.
- Dış dünya arayüzü `GirdiCikti` tek trait'te 77 işlev taşır.
- `main.rs` 8.214 satırdır; native adaptörün büyük bölümü oradadır.

Yani dil çekirdeği ayrıdır; sıkışan yer yorumlayıcı ile dış dünya arasıdır.
Maliyeti şudur: yeni bir posta ilkeli yorumlayıcıyı, 77 işlevli arayüzü, bütün
adaptörleri ve `main.rs`'i birlikte değiştirir.

## Seçenekler

1. **Bugünkü gibi kal.** Riski yok; maliyet her alan işiyle büyür.
2. **Şimdi birden çok crate'e böl.** Sınırı derleyici zorlar. Sürüm, SBOM,
   tekrar üretilebilir derleme, fuzz ve katman kapılarının hepsi aynı anda
   değişir; V1 öncesinde yararı ölçülmemiş büyük bir taşımadır.
3. **Tek crate'te mantıksal sınırı daralt, taşımayı küçük dilimlerle yap.**

## Karar: 3

1. V1'e kadar tek crate kalır; toplu taşıma yapılmaz.
2. `GirdiCikti` işlevleri aile trait'lerine ayrılır (dosya, ağ/bağlantı, posta,
   DNS, veritabanı, web, kriptografi). Yorumlayıcı alan modülünün türlerini
   değil aile arayüzünün türlerini görür.
3. `main.rs` içindeki native adaptör aynı ailelere göre `cli/` altına taşınır.
4. Her dilim tek aileyi taşır, davranış değiştirmez ve ayrı PR'dır. İlk aile
   posta/DKIM'dir: doğrudan alan kenarlarının üçü ondadır.
5. Yeni alan işlevi `main.rs`'e ya da ana trait'e eklenmez; ailesine girer.

Ölçüt, katman fixture'ı ve satır sayımıyla izlenir:

| Ölçü | Bugün | Hedef |
|---|---:|---:|
| `yorumlayici` → alan modülü doğrudan kenarı | 7 | 0 |
| Tek trait'teki en çok işlev | 77 | 20 |
| `main.rs` satırı | 8.214 | 3.000 |

Crate bölünmesi ancak V1 sonrasında, aileler ayrıldıktan sonra ve ölçülmüş bir
gerekçeyle (derleme süresi, WASM boyutu ya da ayrı sürümleme ihtiyacı) yeniden
değerlendirilir.

## Sonuçlar

- Kullanıcı, dil yüzeyi ve `dil::api::v1` etkilenmez.
- Dilimler `maintenance` sınıfındadır; performans tabanı ve IO izi biçimi
  değişmemelidir, her dilimde ölçülür.
- rc sürecindeki kaynağa karışmamak için ilk dilim v1.0.0-rc.3 yayınından sonra
  başlar.

## İlk dilim ve sonraki karar

Proje sahibi posta/DKIM diliminin V1'den önce, v1.0.0-rc.3 yayınından sonra
denenmesini onayladı. Kalan aileler bu dilimin farkı ve riski görüldükten sonra
ayrıca karara bağlanır.

### Posta/DKIM diliminin sonucu (10 Aralık 2026)

`posta_ailesi` modülü beş işlevli `PostaIo` trait'ini, gönderim ve ret türlerini
ve saf DKIM işlemlerini taşır; `GirdiCikti` onu üst trait olarak ister. Kurumsal
alan işlevi de bu ailededir, bu yüzden üç değil dört doğrudan kenar kalktı.
Adaptör gövdeleri değişmeden taşındı; native kısım `cli/posta.rs` dosyasındadır.

| Ölçü | Dilimden önce | Sonra |
|---|---:|---:|
| `yorumlayici` → alan modülü doğrudan kenarı | 7 | 3 |
| `GirdiCikti` işlevi | 80 | 75 |
| `main.rs` satırı | 8.258 | 8.033 |

"Önce" sütunu, karardan sonra eklenen K-448…K-452 işlevlerini içerir. Kalan
kenarlar `ag_satiri`, `dns_teli` ve `web_guvenligi`dir. `mimari_sinir_testi` ana
trait'in 75 işlevi aşmasını ve posta işlevinin geri dönmesini reddeder.

Görülen maliyet: `GirdiCikti` yazan her adaptör, posta desteklemese de boş bir
`impl PostaIo` ister (bu dilimde playground ve bir test adaptörü). Varsayılan
reddi olan işlevde unutulan yönlendirme derleme hatası vermez; taşıma bu yüzden
gövdelerin birebir karşılaştırmasıyla denetlendi.
