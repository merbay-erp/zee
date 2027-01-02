# Kanıt özeti

Bu sayfa `dogfood/kanit-ozeti` Zee ürünü tarafından depo kayıt defterlerinden üretilir (K-164/ADR-072) ve elle düzenlenmez. Yenilemek için: `cd compiler && cargo run --locked -- çalıştır ../dogfood/kanit-ozeti/kaynak/ana.dil`. CI aynı komutu koşar ve bu dosya bayatsa kırılır.

## Semantic regresyon korpusu

Kaynak: `regression/v2.tsv`

| Faz | Vaka |
| --- | --- |
| checker | 17 |
| cli | 10 |
| concurrency | 2 |
| hir | 5 |
| lsp | 2 |
| morphology | 2 |
| parser | 8 |
| runtime | 44 |
| security | 41 |

| Tanı | Vaka |
| --- | --- |
| A001 | 2 |
| A002 | 2 |
| C002 | 3 |
| C003 | 1 |
| C036 | 1 |
| S004 | 2 |
| S005 | 3 |
| S007 | 1 |
| S015 | 1 |
| S030 | 1 |
| T002 | 3 |
| T006 | 1 |
| T011 | 1 |
| T017 | 1 |
| T034 | 1 |
| T036 | 2 |
| T054 | 2 |
| T062 | 1 |
| - | 102 |

Toplam 131 vaka; `-` tanısız çalışma/eşzamanlılık vakasıdır. Tam 40 karakterlik `fixed_by` commit'i taşıyan vaka: 131/131.

## Güvenlik bulguları

Kaynak: `docs/guvenlik-bulgulari-v1.tsv`

| Önem | Kapalı | Kabul | Açık | Toplam |
| --- | --- | --- | --- | --- |
| kritik | 1 | 0 | 0 | 1 |
| yuksek | 24 | 0 | 0 | 24 |
| orta | 85 | 19 | 2 | 106 |
| dusuk | 90 | 30 | 1 | 121 |

Kapı: açık kritik/yüksek bulgu 0 → **GEÇTİ** (ADR-066 sürekli kapı koşulu).
Toplam bulgu: 252.

## Spec maddeleri

Kaynak: `docs/spec-madde-kaniti-v1.tsv`

| Bölüm | Kanıtlı | Kısmi | Açık | Toplam | Kanıt % |
| --- | --- | --- | --- | --- | --- |
| spec/01-sozcukleme.md | 8 | 0 | 0 | 8 | 100 |
| spec/02-dizim.md | 8 | 0 | 0 | 8 | 100 |
| spec/03-adlar-ve-kapsam.md | 13 | 0 | 1 | 14 | 92 |
| spec/04-turler.md | 22 | 0 | 0 | 22 | 100 |
| spec/05-degerlendirme.md | 10 | 0 | 0 | 10 | 100 |
| spec/06-hata-modeli.md | 7 | 0 | 0 | 7 | 100 |
| spec/07-birimler.md | 23 | 1 | 2 | 26 | 88 |
| spec/08-kalici-dosya.md | 10 | 1 | 0 | 11 | 90 |
| spec/09-son-tarih-ve-iptal.md | 1 | 0 | 0 | 1 | 100 |
| spec/10-disari-acik-islem-sozlesmesi.md | 4 | 0 | 0 | 4 | 100 |
| spec/11-uygulama-eylemleri-ve-web-adaptoru.md | 50 | 0 | 0 | 50 | 100 |
| spec/12-web-guvenlik-profili.md | 114 | 0 | 10 | 124 | 91 |
| spec/13-surumlu-morfoloji-profili.md | 8 | 0 | 1 | 9 | 88 |
| spec/14-yapilandirilmis-eszamanlilik.md | 2 | 0 | 0 | 2 | 100 |
| spec/15-yapilandirilmis-hata-degeri.md | 5 | 1 | 1 | 7 | 71 |
| spec/16-keyfi-hassasiyetli-ondalik.md | 3 | 0 | 0 | 3 | 100 |
| spec/17-deger-semantigi-ve-gezme.md | 11 | 0 | 0 | 11 | 100 |
| spec/18-paket-yayini.md | 13 | 1 | 0 | 14 | 92 |
| spec/19-registry-metadata-guveni.md | 10 | 0 | 0 | 10 | 100 |
| spec/20-ifade-grameri.md | 11 | 0 | 0 | 11 | 100 |
| spec/21-deterministik-io-izi.md | 6 | 0 | 0 | 6 | 100 |
| spec/22-deterministik-io-profili.md | 4 | 1 | 0 | 5 | 80 |
| spec/23-yetkinlik-ve-outbound-guvenligi.md | 58 | 4 | 3 | 65 | 89 |
| spec/24-kaynak-guvenlik-profili.md | 12 | 0 | 0 | 12 | 100 |
| spec/25-postgresql-veri-erisimi.md | 16 | 0 | 1 | 17 | 94 |
| spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md | 76 | 4 | 6 | 86 | 88 |
| spec/27-uyumluluk-ve-surumleme.md | 11 | 2 | 1 | 14 | 78 |
| spec/28-gorunum-blogu.md | 2 | 0 | 0 | 2 | 100 |
| spec/29-test-kapsami.md | 5 | 0 | 0 | 5 | 100 |
| spec/30-editor-analizi-ve-lint.md | 12 | 0 | 1 | 13 | 92 |
| spec/31-dns-ve-posta-kimlik-dogrulama.md | 43 | 0 | 3 | 46 | 93 |
| spec/32-ikilik-kayan-nokta.md | 23 | 2 | 0 | 25 | 92 |
| **Toplam** | 601 | 17 | 30 | 648 | 92 |

## Dogfood ürünleri ve korpusu

Kaynak: `docs/dogfood-projeleri-v1.tsv + dogfood/korpus-v1.tsv`

| Ürün (durum) | Kök |
| --- | --- |
| legacy-panel (active) | dogfood/legacy-panel |
| kanit-ozeti (active) | dogfood/kanit-ozeti |
| kelime-avi (active) | dogfood/kelime-avi |
| zee-erp (active) | dogfood/zee-erp |
| zee-cekirdek (active) | dogfood/zee-cekirdek |
| urun-e (active) | dogfood/urun-e |
| zeedili-com (active) | dogfood/zeedili-com |
| urun-g (active) | dogfood/urun-g |
| urun-h (active) | dogfood/urun-h |
| urun-i (active) | dogfood/urun-i |
| urun-j (active) | dogfood/urun-j |
| urun-l (active) | dogfood/urun-l |
| urun-m (active) | dogfood/urun-m |

| Ürün | denetle | calistir | proje | basarili | basarisiz | Toplam |
| --- | --- | --- | --- | --- | --- | --- |
| kanit-ozeti | 11 | 11 | 1 | 13 | 10 | 23 |
| kelime-avi | 2 | 2 | 1 | 3 | 2 | 5 |
| legacy-panel | 6 | 4 | 0 | 7 | 3 | 10 |
| urun-e | 1 | 0 | 0 | 1 | 0 | 1 |
| urun-g | 1 | 0 | 0 | 1 | 0 | 1 |
| urun-h | 42 | 9 | 3 | 41 | 13 | 54 |
| urun-i | 2 | 0 | 0 | 2 | 0 | 2 |
| urun-j | 4 | 14 | 0 | 17 | 1 | 18 |
| urun-l | 0 | 2 | 0 | 2 | 0 | 2 |
| urun-m | 0 | 3 | 0 | 3 | 0 | 3 |
| zeedili-com | 0 | 0 | 1 | 1 | 0 | 1 |
| zee-cekirdek | 16 | 1 | 5 | 22 | 0 | 22 |
| zee-erp | 2 | 0 | 0 | 2 | 0 | 2 |

Toplam korpus vakası: 144.

## Deprecation kayıtları

Kaynak: `docs/deprecation-kayitlari-v1.tsv`

| Durum | Kayıt |
| --- | --- |
| kaldirildi | 4 |

| Yüzey / sınıf | Kayıt |
| --- | --- |
| ic / kaldirma | 1 |
| tani / kaldirma | 3 |

Toplam kayıt: 4.

## Uzun soak tarihçesi

Kaynak: `docs/soak-gecmisi-v1.tsv`

| Sonuç | Koşu |
| --- | --- |
| gecti | 17 |

Son koşu: `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` (2026-12-14, linux-x86_64, 1800 sn): derleyici %1, dillsp %0 RSS büyümesi → gecti.

## Compiler değişiklik ve core freeze beyanları

Kaynak: `docs/compiler-degisiklik-beyanlari-v1.tsv + docs/core-freeze-beyanlari-v1.tsv`

| Değişiklik sınıfı | Beyan |
| --- | --- |
| maintenance | 204 |
| semantic-bugfix | 78 |
| semantic-change | 125 |

| Freeze sınıfı | Beyan |
| --- | --- |
| bugfix | 15 |
| correctness | 64 |
| dogfood-change | 88 |
| maintenance | 201 |
| security | 35 |

Toplam: 407 compiler değişiklik beyanı, 403 core freeze beyanı.
