# Katkı rehberi

Zee'ye hata bildirimi, belge düzeltmesi ya da kod katkısı yapmak isteyen için
kısa yol. Bağlayıcı kuralların tamamı [AGENTS.md](AGENTS.md) içindedir; bu
sayfa oraya giden haritadır ve yeni kural koymaz.

## Önce bilmen gerekenler

- **Çekirdek dondurulmuştur.** Yeni dil özelliği varsayılan olarak
  reddedilir; yalnız gerçek bir üründe yaşanmış ihtiyaç, en küçük değişiklik
  ve kanıt zinciriyle değerlendirilir. Hata düzeltmesi, güvenlik ve doğruluk
  işi açıktır. İş sırası [backlog'dadır](docs/oncelikli-backlog.md).
- **Dil Türkçedir.** Kaynak, tanılar, belgeler ve commit iletileri Türkçe
  yazılır.
- **Depo açıktır.** Kayıtlara sır, müşteri, sunucu ya da kişi bilgisi yazma;
  örnekleri anonimleştir. CI bunu `urun-gizliligi` ve `sir-taramasi`
  işleriyle denetler.
- **Güvenlik açığını issue olarak açma.** [SECURITY.md](SECURITY.md)
  içindeki özel bildirim kanalını kullan.

## Bildirim açmak

Boş issue kapalıdır; üç şablondan biri seçilir: geliştirme isteği, hata,
iyileştirme. İyi bir hata bildirimi en küçük `.dil` kaynağını, beklenen ve
görülen çıktıyı, `dil sürüm` çıktısını ve işletim sistemini içerir.

## Kaynaktan derleme ve test

Kurulum [README'deki hızlı başlangıçtadır](README.md#kaynaktan-hızlı-başlangıç).
Her değişiklikten önce `compiler/` içinden:

```bash
cargo test --locked
```

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --locked --all-targets -- -D warnings
```

Tam test koşusu on dakika kadar sürer. CI aynı kapıları Linux, macOS ve
Windows'ta koşar; üçü de yeşil olmadan değişiklik birleşmez.

## Değişikliğin türüne göre ek yükümlülük

| Ne değiştirdin | Aynı değişiklikte ne ister |
|---|---|
| Derleyici hatası düzeltmesi | `regression/` altında tek arızaya indirgenmiş `.dil` vakası ve `regression/v2.tsv` kaydı |
| `compiler/src` altında herhangi bir şey | `docs/compiler-degisiklik-beyanlari-v1.tsv` ve `docs/core-freeze-beyanlari-v1.tsv` satırı |
| Yeni ya da değişen tanı | `docs/hata-katalogu.md`, tanı kalitesi raporu |
| `spec/` altında normatif madde | `docs/spec-madde-kaniti-v1.tsv` içinde exact test kanıtı |
| Kalıp kelimesi, CLI komutu, tanı kodu | `compiler/tests/fixtures/dil-yuzeyi-v1.tsv` satırı |
| `unsafe` bloğu | hemen üstünde `// SAFETY:` gerekçesi ve [envanter](docs/unsafe-envanteri.md) satırı |
| Kullanıcıya görünen davranış | `docs/surumler.md` kaydı |
| Yeni test | faz matrisi sahibi (`faz_test_matrisi --denetle`) |
| Güvenlik bulgusu ya da sınırı | `docs/guvenlik-bulgulari-v1.tsv` içinde `GB-NNN` satırı |

Sayılar (test, tanı, RFC, ADR) elle yazılmaz:
`cargo run --bin depo_sayilari -- --yaz` üretir.

## Karar belgeleri

- **RFC** (`rfcs/`): dil yüzeyini ya da kullanıcıya görünen davranışı
  değiştiren öneri. Taslak olarak girer; kabul ayrı karardır.
- **ADR** (`adr/`): mimari ya da güvenlik sınırı kararı ve elenen
  seçenekler.
- **Spec** (`spec/`): çalışan normatif davranış. Gerçeklenmemiş özellik
  spec'e tamamlanmış gibi yazılmaz; kısmi gerçekleme açık sınırıyla yazılır.

## Birleştirme

Değişiklik dal üzerinden pull request ile gelir ve merge commit ile birleşir;
yayımlanmış geçmiş yeniden yazılmaz. İnceleme süresi için verilmiş bir söz
yoktur.
