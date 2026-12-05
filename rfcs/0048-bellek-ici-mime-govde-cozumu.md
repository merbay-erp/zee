# RFC-0048 — Bellek içi MIME gövde çözümü ve quoted-printable kodlama

- **Durum:** **kabul, uygulandı** — 5 Aralık 2026. Proje sahibi (Mustafa)
  yerleşik bellek içi base64 ve quoted-printable çözümünü (tercihen kodlama
  da) açıkça onayladı; uygulama K-432 `dogfood-change` (`urun-h`) olarak
  [ADR-167](../adr/167-dosya-kodlanmis-icerik-ve-bellek-ozeti.md) K-432
  ekiyle açıldı. Normatif metin [spec/26 §Bellekteki MIME gövdesi](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md).
- **Tarih:** 5 Aralık 2026
- **İş:** K-432
- **Üst RFC:** [RFC-0043](0043-bayt-kodlama-ve-ozet-yuzeyi.md) (Dilim 1–2)
- **İlgili belgeler:** [spec/24](../spec/24-kaynak-guvenlik-profili.md),
  [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md),
  [spec/27](../spec/27-uyumluluk-ve-surumleme.md),
  [ADR-033](../adr/033-merkezi-kaynak-butcesi.md),
  [ADR-064](../adr/064-uyumluluk-kapisi.md),
  [ADR-165](../adr/165-ag-dinleyici-baglanti-yuzeyi.md) (K-430 eki)
- **Ürün kanıtı:** [`dogfood/urun-h/govde-cozumu`](../dogfood/urun-h/govde-cozumu/README.md)
  (ürün c729a6d'den birebir saf Zee çözücü + ölçüm) ve
  `dogfood/urun-h/korpus/zm-f057-bellek-ici-govde.dil`
- **Freeze sınıfı:** `dogfood-change` (semantic-change); ürün `urun-h`.

## Özet

Ürün H (üretim posta sunucusu) gelen iletinin MIME gövdesini saf Zee ile
bayt bayt çözüyor: `base64 baytlarını çöz` / `quoted printable baytlarını
çöz` bir `TamSayı` listesi kurar, `utf8 baytlarını çöz` ya da tek baytlık
küme tablosu bunu harf harf `Metin`e çevirir. K-430 adım bütçesini blok
boyuyla ölçekleyince C023 kopmaları bitti, ama maliyet yerinde kaldı:
üretimde 531 KB quoted-printable HTML gövdeli iletinin kabulü ≈45 sn,
458 KB base64 ≈70 sn, 176 KB QP ≈35 sn sürüyor ve SMTP süreci bu sürede
CPU'yu doyuruyor. Eşzamanlı birkaç büyük ileti hizmeti kilitler; gönderen
denetimindeki bir girdinin bayt başına yüzlerce Zee adımı harcatması bir
hizmet reddi yoludur.

Bu RFC yeni değer türü, yetkinlik ya da tanı kodu açmadan mevcut iyelik
`Ozellik` ailesine üç saf kalıp ekler:

```text
düz gövdenin mime base64 çözümünü almayı dene olsun                    # Sonuç<Metin>, UTF-8
düz gövdenin quoted_printable çözümünü almayı dene olsun               # Sonuç<Metin>, UTF-8
düz gövdenin mime base64 çözümünü latin5 olarak almayı dene olsun      # ISO-8859-9
düz gövdenin quoted_printable çözümünü cp1254 olarak almayı dene olsun # Windows-1254
kod metnin quoted_printable karşılığı olsun                            # Metin (toplam)
```

Küme kelimeleri kapalıdır: yazılmazsa UTF-8; `latin1` (ISO-8859-1),
`latin5` (ISO-8859-9), `cp1254` (Windows-1254). Ölçülen hızlanma aynı
gövdede üç dört basamaktır (§Ölçüm).

## Motivasyon

### Ürün sürtünmesi (ZM-F057 sonrası)

K-430 (ZM-F057) kapanışı, açık maddesini burada bırakır: "yerleşik bellek
içi QP/base64 → Metin çözücüsü ayrı RFC ister". Ürünün çağrı yerleri (depo
dışı, ürün commit'i `c729a6d951b2b9933fc12e0d2be2499fcc9f02e3`):

- `motor/kaynak/kodlamalar.dil` (blob `36239e9`): `base64 baytlarını çöz`,
  `quoted printable baytlarını çöz`, `utf8 baytlarını çöz`, `tek baytlık
  kümeyle çöz` (ISO-8859-1/-9, Windows-1254), `baytları kümeyle çöz`;
- `motor/kaynak/mime.dil` (blob `25d5e20`) `gövdeyi çöz`: aktarım kodlaması
  `base64` ise base64 → küme, `quoted-printable` ise QP → küme.

Bu işlemler depo içinde birebir
[`dogfood/urun-h/govde-cozumu/eski_cozucu.dil`](../dogfood/urun-h/govde-cozumu/eski_cozucu.dil)
olarak durur; ölçüm ve eşitlik testleri onları yerleşik çözümle aynı gövdede
koşar.

### Neden bugünkü dil yetmiyor

- `<kod>un base64 çözümünü almayı dene` (K-402) **tek satır** protokol
  alanı içindir: gömülü CR/LF/boşluk alfabe dışıdır (satır sonu kaçırma
  yüzeyi), çıktısı 1 MiB ve yalnız UTF-8'dir. MIME gövdesi 76 sütunda
  kırılır ve karakter kümesi taşıyabilir.
- `… quoted_printable|base64 çözerek <yol> dosyasına yazmayı dene` (K-389)
  çözümü yalnız **dosyaya** yazar; motor paketinin dosya yetkinliği yoktur
  ve çözülen gövdeyi yeniden `Metin` olarak okumak iki IO ve bir geçici dosya
  ister. QP'de satır sonu yalnız CRLF'dir; ürünün bellekteki ileti metni
  LF'lidir (`ileti_ayristirici.dil` CRLF → LF çevirir).
- Bellekte QP çözümü ve karakter kümesi dönüşümü hiç yoktur.

## Tasarım

### Yüzey

Üç kalıp, mevcut `X in <özellik>` iyelik ailesinin parçasıdır ve K-402'nin
`karşılığı` / `çözümünü almayı dene` ikilisini izler:

| Kalıp | Tür | Not |
|---|---|---|
| `<gövde>nin mime base64 çözümünü [<küme> olarak] almayı dene` | `Sonuç<Metin>` | RFC 2045 §6.8 |
| `<gövde>nin quoted_printable çözümünü [<küme> olarak] almayı dene` | `Sonuç<Metin>` | RFC 2045 §6.7 |
| `<metin>in quoted_printable karşılığı` | `Metin` | RFC 2045 §6.7, toplam |

Yeni kalıp kelimeleri: `mime`, `latin1`, `latin5`, `cp1254`. `olarak`,
`quoted_printable`, `çözümünü`, `karşılığı` mevcuttur. Kalıp bir `Metin`
nesnesi ister; başka tür derlemede T kodudur. Kapalı küme dışındaki ad
(`latin2`, `"iso-8859-9"` gibi tırnaklı metin) S015 ile önerili reddedilir;
sessizce UTF-8 sayılmaz.

### Anlam

- **base64:** K-389 MIME çözücüsü — CR, LF, boşluk ve sekme her yerde
  atlanır; alfabe dışı karakter, ortada ya da fazla dolgu, 4'e bölünmeyen
  uzunluk ve kanonik olmayan dolgu bitleri C032 (`alfabe`, `dolgu`,
  `uzunluk`).
- **quoted-printable:** K-389 katı çözücüsü; bellek kipinde satır sonu CRLF
  **ya da LF**'dir. Sert satır sonu girdideki biçimiyle (CRLF ya da LF)
  çıktıya geçer; `=` + satır sonu yumuşak satır sonudur; satır sonundaki
  boşluk/sekme atılır. Bozuk `=` dizisi (`kaçış`), çıplak CR (`satır_sonu`)
  ve yazdırılabilir ASCII dışı karakter (`alfabe`) C032'dir. Dosya kipi
  (K-389 `çözerek`) değişmez: orada çıplak LF de ret.
- **karakter kümesi:** UTF-8 katıdır (onarım yok, `utf8` + çözülmüş bayt
  konumu). Tek baytlık kümeler toplamdır, her bayt tek harftir:
  ISO-8859-1 bayt = kod noktası; ISO-8859-9 Latin-1'den altı konumda ayrılır
  (Ğ İ Ş ğ ı ş); Windows-1254 ISO-8859-9 + 0x80–0x9F için WHATWG
  `index-windows-1254` tablosudur (€ ‚ ƒ „ … † ‡ ˆ ‰ Š ‹ Œ ‘ ’ “ ” • – —
  ˜ ™ š › œ Ÿ; tanımsız 0x81, 0x8D–0x90, 0x9D–0x9E aynı değerli C1 harfi).
- **QP kodlama:** UTF-8 baytları; 33–126 (`=` hariç) aynen, satır sonundaki
  boşluk/sekme ve her diğer bayt büyük harf `=XY`; kodlanmış satır yumuşak
  satır sonu `=` dahil en çok 76 karakter; `=XY` bölünmez. Girdide CRLF varsa
  bütün satır sonları CRLF, yoksa LF yazılır; çıplak CR `=0D` olur.
  Gidiş-dönüş kanıtlıdır.

### Bütçe ve bellek

- **Adım:** çağrı başına bir değerlendirme (mevcut özellik sayımı); bayt
  başına adım harcanmaz. K-430 blok bütçesi değişmez.
- **Bellek:** girdi zaten spec/24 metin sınırındaki bir `Metin`dir. Ara
  bayt dizisi ve sonuç metni spec/24 metin sınırına (16 MiB,
  `KaynakSinirlari::metin_bayti`) bağlıdır; tek baytlık kümelerde UTF-8
  boyu (en çok 3×) ayırmadan önce hesaplanır. Aşım **yakalanabilir** C032
  `boyut_aşımı` Sonucudur: saldırgan denetimindeki gövde süreci ya da
  bağlantıyı düşürmez. Kodlamada çıktı boyu ayırmadan önce hesaplanır;
  aşım K-402 `base64 karşılığı` gibi C024 çalışma hatasıdır. Yeni
  `kaynak_sinirlari` alanı açılmadı; program sınırı değiştiremez.
- K-402 tek satır çözümünün 1 MiB tavanı değişmez: protokol alanı için
  doğru sınırdır; gövde için 1 MiB, ürünün izin verdiği büyük HTML
  bültenleri yavaş yola geri iterdi.

### Güvenlik ve DoS analizi

- Yavaş yol bir hizmet reddi yoludur: gönderen denetimindeki 500 KB gövde
  ~30–70 sn tek çekirdek tüketir. Yerleşik çözüm doğrusal ve Rust hızında;
  aynı gövde ≈10–20 ms'de kabul edilir (§Ölçüm). GB-197.
- Ürün geçişinde yerleşik çözüm **başarısız** olduğunda saf Zee yola geri
  dönülmemelidir: saldırgan bozuk tek bir bayt ekleyerek yavaş yolu
  yeniden seçtirebilir. Ürün başarısızlığı mevcut `base64_bozuk` gibi bir
  uyarıyla gösterir.
- Kesik girdi katı reddedilir: ürün gövdeyi bir bayt sınırında kesiyorsa
  kesim `=XY` kaçışının, base64 dörtlüsünün ya da çok baytlı UTF-8
  harfinin ortasına düşebilir ve bütün gövde C032 olur. Kesme, çözümden
  önce satır sınırına (QP) ya da 4 karakterin katına (base64) çekilmeli;
  hoşgörülü yol gerekiyorsa yalnız sınırlı bir kuyruğa uygulanmalıdır.
- QP içinde ham 8-bit bayt (RFC 2045 dışı) `alfabe` ile reddedilir; gerçek
  postada görülür. Ürün bunu da sınırsız yavaş yola düşürmemelidir.
- Hata mesajı ve verisi girdiyi ya da çözülmüş içeriği taşımaz (K-402 ile
  aynı); `konum` yalnız sayıdır.
- Kontrol karakteri politikası ürünündür: yerleşik çözüm CR, NUL ve C1
  harflerini olduğu gibi verir; ürünün eski çözücüsü CR'yi atıp C0/C1'i
  U+FFFD yapıyordu. Ürün aynı süzgeci çözülmüş metne uygular (ör.
  `yerine "" değişmişi`).
- Saflık: yetkinlik yok, IO izine olay yazılmaz, replay aynı çıktıyı verir.

### Tanılar

Yeni tanı kodu yok. Çalışma zamanı C032 `tür` kümesi değişmedi (`alfabe`,
`dolgu`, `uzunluk`, `kaçış`, `satır_sonu`, `utf8`, `boyut_aşımı`).
Derlemede bilinmeyen küme S015 (öneri: bilinen kümeler).

## Değerlendirilen seçenekler

1. **Yalnız bütçe artırmak** — K-430 yaptı; kopmaları bitirdi, CPU
   maliyetini ve DoS yolunu bırakır.
2. **Saf Zee optimizasyonu** — ürün tarafında tablo/aritmetik inceltmeleri
   sabit çarpanı küçültür; bayt başına onlarca adım ve `Metin` birleştirme
   maliyeti kalır. Dil özelliği olmadan karakter kümesi ve UTF-8 yine
   harf harf kurulur.
3. **Dosya üzerinden dolaşmak** (`çözerek … dosyasına yaz` + aralıklı
   metin okuma) — motor paketine `dosya-yazma` yetkinliği, geçici dosya
   yaşam döngüsü ve iki IO izi olayı ekler; QP LF girdiyi kabul etmez;
   karakter kümesi yine yoktur.
4. **`Baytlar` değer türü** — en genel çözüm ama yeni değer türü core
   freeze'in çok yüksek eşiğidir (RFC-0043 tür modeli C + D'yi seçti).
5. **Küme adını çalışma zamanı `Metin` argümanı yapmak** (`"iso-8859-9"
   olarak`) — iki argümanlı yeni ifade türü ve bilinmeyen küme için çalışma
   zamanı hatası ister; kapalı kelime kümesi derlemede denetlenir ve ürün
   zaten etiketi normalleştirip dallanıyor.
6. **Onarımlı UTF-8 (U+FFFD)** — RFC-0043 ilkesi katılıktır; onarım "aynı
   metnin iki bayt dizisi" süzgeç atlatmasını geri getirir. Açık bırakıldı.

Seçilen: 1 ile birlikte kalan maliyeti ortadan kaldıran en küçük yüzey —
üç özellik kalıbı, dört kelime, mevcut katı çözücülerin yeniden kullanımı.

## Uyumluluk

Önceden geçerli her program aynı anlamı korur: yeni kuyruklar daha önce
S015 idi. K-167/ADR-064 yüzeyi `compiler/tests/fixtures/dil-yuzeyi-v1.tsv`
dört `kalip` satırıyla (`1.0.0-dev`) büyür; syntax freeze özeti
(`docs/v1-syntax-freeze-v1.tsv`) bilinçli yenilenir.

## Ölçüm

[`dogfood/urun-h/govde-cozumu/olc.py`](../dogfood/urun-h/govde-cozumu/olc.py)
gerçek `dil` sürecini (release, adlı dinleyici devri) SMTP alıcısı gibi
koşturur; aynı DATA gövdesi `ESKI*` komutuyla ürünün saf Zee çözücüsüne,
`YENI*` komutuyla yerleşik çözüme gider; yanıttaki UTF-8 bayt + SHA-256
beklenenle karşılaştırılır. 5 Aralık 2026, Apple M4 Pro, release:

| Gövde | Kodlanmış bayt | Çözülen bayt | Eski (sn) | Yeni (sn) | Eşit |
|---|---:|---:|---:|---:|---|
| QP Türkçe HTML | 180 254 | 112 156 | 9,76 | 0,010 | evet |
| QP Türkçe HTML | 543 870 | 338 383 | 29,60 | 0,010 | evet |
| base64 Türkçe HTML | 469 048 | 342 763 | 30,89 | 0,020 | evet |

Yeni süreler nokta bloğunun alınmasını, dosya okumayı ve SHA-256'yı da
içerir. Üretim sunucusundaki eski süreler (45/70/35 sn) daha yavaş CPU'da
aynı büyüklüktedir. Bu satırlar gözlemseldir; performans tarihçesine
(`docs/performans-gecmisi-v2.tsv`) yazılmadı.

## Açık

- Onarımlı (U+FFFD) UTF-8 çözümü ve başka kümeler (ISO-8859-2/-15,
  KOI8-R, Shift_JIS…): ürün kaydı yok.
- RFC 2047 encoded-word (`=?küme?Q|B?…?=`) başlık çözümü: kısa başlıklar
  saf Zee'de ucuzdur; ürün kaydıyla ayrı ek.
- `mime base64 karşılığı` (76 sütun satırlı kodlama): giden ekler dosyadan
  K-396/K-408 ile kodlanıyor; bellekte ihtiyaç kaydı yok.
- Ürünün geçişi (ürün deposunda, bu RFC dışı).
