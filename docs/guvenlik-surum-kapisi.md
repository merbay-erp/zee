# Güvenlik sürüm kapısı rehberi

K-170/ADR-066'nın işletim sözleşmesi. Politika kök
[SECURITY.md](../SECURITY.md), kayıt
[guvenlik-bulgulari-v1.tsv](guvenlik-bulgulari-v1.tsv), betik
`scripts/guvenlik-kapisi.sh`.

## K-503 · 15 Aralık 2026

[Kapsam kararı](kararli-v1-kanitlari.md) yalnız `v1.0.0` için bağımsız
güvenlik ve kriptografi incelemelerini, GB-109 ve GB-131'in kapanışını,
ürün ve sağlayıcı kabullerini yayın önkoşullarından çıkardı. Riskler
açık kalır. GB-109 ve GB-131 kayıtları `acik` durumunu ve takip işlerini
korur. Muafiyet bir inceleme sonucu veya başarılı test sayılmaz.

CI, bulgu kayıt kuralları, sürekli güvenlik kapısı ve nihai kaynak
için sürüm adayı denetimi aynen uygulanır. [Sürüm sırasındaki](surum-runbook.md)
platform kabulü, yayın onayı ve yayıncı imzası şartları korunur.

## Kayıt satırı

`kimlik	tarih	kaynak	onem	yuzey	ozet	durum	kapanis	karar`

- `kimlik` ardışık `GB-NNN`; `tarih` ISO `YYYY-MM-DD`.
- `kaynak`: `inceleme|fuzz|dogfood|advisory|drift|saha`.
- `onem`: `kritik|yuksek|orta|dusuk` (sözlük SECURITY.md'dedir).
- `durum`: `acik` (hedef K-işi zorunlu; kritik/yüksek olamaz), `kapali`
  (kapanış K-işi günlük/backlog'da gerçek), `kabul` (kapanış `-`, karar
  normatif spec/ADR yolu; kritik kabul edilemez).
- `ozet` en az 30 karakter; `karar` var olan `adr/`, `spec/`, `rfcs/` ya da
  `docs/` Markdown yolu.

## Akış

- Yeni bulgu: `acik` satırı + hedef K-işi; kritik/yüksekse düzeltme aynı
  dalgada zorunludur, aksi halde CI kırmızıdır.
- Düzeltme: regresyon vakası (ADR-044), K-işi ve satırın `kapali` olması aynı
  incelemede.
- Bilinçli sınır: `kabul` + normatif karar yolu; sınır değişirse satır yeni
  bulguya dönüşmez, yeni satır açılır.

## Komutlar

```bash
bash scripts/guvenlik-kapisi.sh --surekli      # tedarik workflow'u her push'ta
bash scripts/guvenlik-kapisi.sh --surum-adayi  # etiket öncesi, temiz ağaçta
```

Dış paket verilmediğinde sürüm adayı kipi aynı HEAD için
`docs/fuzz-rc-gecmisi-v1.tsv` içinde RC
hedeflerinin her birinin (10 Aralık 2026'dan beri 13 hedef, liste
`scripts/guvenlik-kapisi.sh` ve [RC fuzz rehberi](fuzz-rc.md)) ≥1800 saniyelik
`gecti` satırını ister. Liste aday checkout'undaki betikten gelir; eski
adayların daha kısa listeli kanıtı kendi commit'lerinde geçerli kalır; K-157 kampanyası aynı
commit'te koşulmadan etiket kesilemez. Etiket sonrası sürüm ikilisi yalnız
[tekrar üretilebilir artefakt](tekrar-uretilebilir-surum.md) akışından gelir.

## K-265 explicit dış RC kanıtı

Yeni aday için [kanıt devri ve inceleme kaydı](rc-kanit-devri.md)
beklenen özetin nereden alındığını ve hangi kaynak için hangi sonucun
görüldüğünü gösterir. Bağımsız dosya denetimi ile tam kapı sonucunu
ayrı kaydedin. Her ikisi de etiket ve yayın kararlarından önce gelir.

[Dış kanıt sözleşmesi](rc-kaniti.md) ve [ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md)
paketi temiz kaynak S'ye bağlar. Geçersiz dış pakette kapı durur.
Tarihçeye sonradan eklenen kayıt S'nin kimliğini korur. Arşiv commit'i
E kendi kabulünü gerektirir. Kısa entegrasyon testleri RC kabulü sağlamaz.
