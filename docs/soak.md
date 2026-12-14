# Uzun soak rehberi

K-173/ADR-069'un işletim sözleşmesi. Araç `compiler/src/bin/soak.rs`,
tarihçe [`soak-gecmisi-v1.tsv`](soak-gecmisi-v1.tsv), workflow
`.github/workflows/soak.yml`.

## Koşu

```bash
cd compiler
cargo build --locked --release --bin dillsp
cargo run --locked --release --bin soak -- --sure-sn 1800 --pencere-sn 60 \
  --dillsp target/release/dillsp --rapor target/soak.md \
  --gecmis ../docs/soak-gecmisi-v1.tsv     # yalnız temiz çalışma ağacında
```

Koşucu süre boyunca golden korpusunu derler, sabit programı yürütür ve gerçek
`dillsp` sürecine içeriği değişen 2.000 satırlık `didChange` gönderir; her 5
saniyede iki sürecin RSS'ini örnekler.

## Karar

Isınma penceresi atılır. Isınma sonrası ilk pencere medyanı ile son pencere
medyanı karşılaştırılır; bir süreç hem %10 hem 32 MiB'ı aşarsa **KALDI**.
Rapor bütün örnekleri tablo olarak taşır; tarihçe satırı exact Git SHA,
platform, rustc, süre, pencere, dönem sayıları, medyanlar ve sonucu taşır.

## Beşinci adayın kaynak ölçümü (K-475)

14 Aralık 2026'da `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090`
üzerinde macOS arm64 ve Rust 1.93.1 ile 1.800 saniye boyunca 17.767 derleme
ve 17.767 LSP döngüsü tamamlandı. Isınma sonrasındaki ilk ve son
60 saniyelik pencerelerde derleyicinin medyan RSS değeri 21.536 KiB'dan
20.832 KiB'a, dil sunucusununki 24.656 KiB'dan 21.616 KiB'a indi.
İki süreç de [bellek sınırını](soak-gecmisi-v1.tsv) geçti.

Aynı etikette [Linux x86_64 koşusu](https://github.com/merbay-erp/zee/actions/runs/49326618495)
360 örnekte 10.632 derleme ve 10.632 LSP döngüsü tamamladı. Medyan
değerler derleyicide 18.612 → 18.752 KiB, dil sunucusunda
12.448 → 10.788 KiB oldu. İki süreç de geçti.

## K-404 sonrası ölçüm

**14 Aralık 2026.** Ortak oturum deposu değişikliğinin ardından
temiz `9c3aa71f4211c83fda947270edeafbecc7b22813` kopyasında macOS
arm64 ve Rust 1.93.1 ile 1.800 saniye ölçüm yapıldı. 60 saniyelik
pencerelerle 16.538 derleme ve 16.538 LSP döngüsü tamamlandı.
Isınma sonrasındaki ilk ve son RSS medyanları derleyicide
20.752 → 20.928 KiB, dil sunucusunda 22.080 → 22.544 KiB
oldu. İki süreç de kapıyı geçti. [Tarihçe](soak-gecmisi-v1.tsv)
ölçülen kaynağı gösterir. Oturum yarışları iki süreçli web testlerinde
sınanır. Bu ölçüm derleyici ve dil sunucusunu kapsar.

## Sınır

Kapı sızıntı eğilimini ölçer, mutlak bellek bütçesini değil (spec/24).
Süreler shared CI'da gürültülüdür ve karar girdisi değildir. Windows'ta `ps`
yoktur; koşu Unix Tier-1 platformlarında tanımlıdır.


K-207 kapsam dilimi kapalı: temiz exact 9e80b69 release/25 örnek/2 ısınma
20k LSP p95 165,137 ms; aynı exact kaynakta 1800 sn/264.343 döngü soak
geçti. Derleyici RSS medyanı 8.144→8.160 KiB, LSP 19.088→17.568 KiB.
Ham örnek/çevre ve tarihçe [ölçümlerde](olcumler.md). 728/728 faz,
26.624 ad oracle ve 4.096 kapsam işlemi oracle karşılaştırması geçti.
K-207 KISMEN; full didChange ve incremental/cache kapasitesi açıktır.

K-214 geçmiş düzeltmesi: yukarıdaki kaynak referansları anonim dal kimliğine
eşlenmiştir. Ham ölçüm/log/ikili/provenance kayıtları ölçülen özgün SHA
kimliğini korur; bu eşleme yeni ölçüm veya yeni ikili kabulü değildir.

## S3 yerel kabul kanıtı

[Exact S3 kabulü ve açık sınırlar](urunlesme-s3-kabul-20261015.md) gerçek canonical/native/IDE ve ortak kapıları bağlar; genel ürün/platform/yayın kabulü değildir.

## S4 kaynak kabulü

[S4 ayrı kaynak kaydı](urunlesme-s4-kabul-20261015.md) `4b7dd76ad5e10bdf1b16bded82b3ea20ad55a9e2`
üzerindeki güncel yerel kanıtı ve açık sınırları gösterir. Önceki S3 sonuçları
tarihsel kalır; genel ürün/platform/yayın veya tam P19 kabulü değildir.
