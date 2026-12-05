# K-432 — Bellek içi MIME gövde çözümü ölçüm kesiti (ürün H, RFC-0048)

Bu anonim kesit etkin `urun-h` ürününe (bkz. [KOKEN](../KOKEN.md)) bağlıdır.
Ürün deposu özeldir; sunucu adı, alan adı, adres ve yerel yol taşınmaz
(ADR-087).

| Exact ürün dosyası (ürün commit'i `c729a6d951b2b9933fc12e0d2be2499fcc9f02e3`, 5 Aralık 2026) | Git blob | SHA-256 |
|---|---|---|
| `motor/kaynak/kodlamalar.dil` | `36239e9641976b2e72867aa8f01b8ab06fc13673` | `ab8bb66c5a12115e2e156efd7979d8c5cbb7201d85281048e245a51c15a5d1ba` |
| `motor/kaynak/mime.dil` | `25d5e2076c4cfafa8b729f2d5bf49b5d84ffa225` | `ac60d9f1c8598f76bed842106ca4ead3b68819e3e33d132b91ecf065a184c6a1` |
| `motor/kaynak/metin_yardimcilari.dil` | `3f3312fe722c582e9d4c1f9766eac51948eb71cd` | `c2bb115e1b80694989072a2b22b5ca8439e49cd97ff7e5769cf17da02a3c4cf4` |

## Sürtünme (ZM-F057 sonrası)

K-430 blok bütçesini ölçekleyince büyük kodlanmış gövdede C023 kopması
bitti; ama ürün gövdeyi saf Zee ile bayt bayt çözmeyi sürdürüyor: 531 KB
QP HTML gövdeli iletinin kabulü üretimde ≈45 sn, 458 KB base64 ≈70 sn,
176 KB QP ≈35 sn; SMTP süreci bu sürede CPU'yu doyuruyor ve eşzamanlı büyük
iletiler hizmeti kilitleyebiliyor. K-164 kataloğunda sınıf "yerleşik yüzey
eksik" (K-389 çözümü yalnız dosyaya yazar, K-402 base64 çözümü tek satır).

## Kesit

- [eski_cozucu.dil](eski_cozucu.dil): ürünün saf Zee çözücüsü, yukarıdaki
  üç dosyadan **birebir** alınmış işlemler (`ascii büyüt/küçült`,
  `kodun harfini bul` … `quoted printable baytlarını çöz`, `gövdeyi
  çöz`); yalnız başlık eklendi ve kanonik biçimleyici başlık girintisini
  düzeltti.
- [ana.dil](ana.dil): SMTP alıcısı gibi DATA'yı nokta bloğu olarak dosyaya
  alır, ürün gibi CR'yi atar; `ESKIQP`/`ESKIB64` eski çözücüyle,
  `YENIQP`/`YENIB64` RFC-0048 yerleşik kalıplarıyla çözer ve
  `250 <utf8 bayt> <sha256>` yanıtlar. İki proje testi aynı QP ve satırlı
  base64 gövdede eski ve yeni çözümün eşit metin verdiğini sınar
  (`dil dene`; korpus `zm-f057-govde-cozumu-olcumu`).
- [olc.py](olc.py): gerçek `dil` sürecini adlı dinleyici devriyle
  (fd 3, `127.0.0.1:47525`) başlatır, aynı gövdeyi iki yoldan gönderip
  kabul süresini ve yanıt eşitliğini ölçer.

## Ölçüm (5 Aralık 2026, Apple M4 Pro, release)

| Gövde | Kodlanmış bayt | Çözülen bayt | Eski (sn) | Yeni (sn) | Eşit |
|---|---:|---:|---:|---:|---|
| QP Türkçe HTML | 180 254 | 112 156 | 9,76 | 0,010 | evet |
| QP Türkçe HTML | 543 870 | 338 383 | 29,60 | 0,010 | evet |
| base64 Türkçe HTML | 469 048 | 342 763 | 30,89 | 0,020 | evet |

Gözlemseldir; performans tarihçesine yazılmaz. Yeniden üretmek için:

```sh
cd compiler && cargo build --release --locked && cd ..
python3 dogfood/urun-h/govde-cozumu/olc.py compiler/target/release/dil
```

## Ürün geçişi

`gövdeyi çöz` yerleşik kalıba geçer; küme etiketi normalleştirilip
`utf-8`/`us-ascii` → kalıp kümesiz, `iso-8859-1`/`latin1` → `latin1
olarak`, `iso-8859-9` → `latin5 olarak`, `windows-1254` → `cp1254
olarak`. Başarısız çözüm uyarıdır (`base64_bozuk` gibi); saf Zee yola
dönülmez. Eski çözücünün CR atma ve C0/C1 → U+FFFD süzgeci çözülmüş metne
ayrıca uygulanır.
