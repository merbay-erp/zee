# `unsafe` envanteri ve gerekçe kapısı (K-463)

Derleyici ve çalışma zamanı kaynağında (`compiler/src`) `unsafe` yalnız
işletim sistemi çağrıları için kullanılır: tanımlayıcı devri ve doğrulaması,
sinyal kaydı, dosya kilidi, atomik taşıma, güvenli dosya açma ve dosya
öznitelikleri. Dil değerlerinin belleğine dokunan `unsafe` yoktur.

12 Aralık 2026 sayımı: **22 dosyada 146 kullanım** (blok, `unsafe fn`,
`unsafe impl`, `unsafe extern`). Exact kayıt:
[`compiler/tests/fixtures/unsafe-envanteri-v1.tsv`](../compiler/tests/fixtures/unsafe-envanteri-v1.tsv).

| Sınıf | Kullanım | Dosyalar |
|---|---|---|
| tanımlayıcı devri | 47 | `cli/adli_dinleyici.rs`, `web_listener.rs`, `web_metrikleri.rs` |
| güvenli dosya açma | 20 | `guvenlik/sir_dizini.rs`, `guvenlik/veri_koku.rs` |
| süreç ve sinyal | 15 | `cli/web_isci_grubu.rs` |
| dosya öznitelikleri | 13 | `kalici_dosya.rs`, `kalici_dosya/metadata.rs` |
| sinyal | 11 | `web_kapanis.rs` |
| dosya kilidi ve taşıma | 10 | `kalici_dosya/platform.rs` |
| test düzeneği | 9 | `guvenlik/sir_dizini/testler.rs`, `main.rs` |
| güvenli dosya oluşturma | 6 | `kalici_dosya/ozel.rs` |
| dosya kilidi | 4 | `kaynak_sinirlari/degistirme_penceresi.rs` |
| ölçüm | 2 | `bin/olcum.rs` |
| süreç sınırı | 2 | `cli/cekirdek_dokumu.rs` |
| kimlik sorgusu | 2 | `cli/kapsam.rs`, `cli/web_test_kit.rs` |
| atomik taşıma | 2 | `kalici_dosya/cozulmus.rs` |
| olay bekleme | 1 | `cli/ag_baglantisi.rs` |
| dosya kimliği | 1 | `eposta/mime/dosya.rs` |
| tanımlayıcı bayrağı | 1 | `kaynak_sinirlari/okuma/bagsiz_okuma.rs` |

K-570 kapsamında Windows'ta ilk yerleştirme ve taşıma, üzerine yazma
bayrağı almayan aynı `MoveFileExW` çağrısını paylaşır. Linux ve macOS
mevcut ham kopya yordamını kullanır. Blok sayısı değişmedi.

## Kapılar

1. **Gerekçe zorunlu.** `compiler/Cargo.toml` içinde
   `clippy::undocumented_unsafe_blocks = "deny"`: her `unsafe` bloğu ve
   `unsafe impl` hemen üstünde `// SAFETY:` yorumu taşır. CI clippy'yi üç
   platformda `-D warnings` ile koşar; gerekçesiz blok derlemeyi durdurur.
   Testler de kapsamdadır.
2. **Envanter birebir.**
   `mimari_sinir_testi::unsafe_envanteri_kaynakla_birebirdir` dosya kümesini
   ve dosya başına sayıyı kaynaktan sayıp kayıtla karşılaştırır. Yeni `unsafe`
   ekleyen ya da kaldıran iş, satırı sınıfı ve açıklamasıyla aynı committe
   günceller.
3. `dns_teli` ve `dns_istemcisi` modülleri `#![forbid(unsafe_code)]` taşır.

## Bilinçli sınırlar

- **Miri kapsamı genişletilmedi.** Sürüm adayı kapısı Miri'yi iki saf
  modülde koşar (`ondalik`, `zaman`). Buradaki kullanımların tamamı işletim
  sistemi çağrısıdır; Miri bunları yürütemez. Bu kodun koruması platform
  testleri (üç işletim sistemi), süreç düzeyi regresyon testleri ve
  AddressSanitizer'lı fuzz koşularıdır.
- Sayım metin taramasıdır: yorum dışındaki `unsafe {`, `unsafe fn`,
  `unsafe impl`, `unsafe extern` biçimlerini sayar. Makro içinde üretilen
  `unsafe` sayılmaz (bugün yok).
- Gerekçe yorumunun doğruluğunu araç denetlemez; yorum inceleme içindir.
- Bağımlılıkların `unsafe` kullanımı bu envanterin dışındadır;
  `compiler/third_party` altındaki yamalı paketlerde `unsafe` yoktur.
- Linux ve Windows'a özgü blokların gerekçeleri o platformların CI
  clippy'sinde denetlenir; yerelde yalnız macOS dalı derlenir.
