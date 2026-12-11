# K-447 — Uzun ömürlü web süreci ölçümü

**Durum: ölçüldü (11 Aralık 2026).** Sonuç aşağıdadır. Gözlemseldir:
ADR-045/049 tabanı ve `performans-gecmisi-v2.tsv` değişmez, eşik uygulanmaz.

## Yöntem

[`olcum.py`](olcum.py), [`yuk.dil`](yuk.dil) programını `--web-proxy` profilinde
1, 4 ve 8 işçiyle başlatır. Üç rota ölçülür: küçük yanıt (`/sade`), 200 satırlık
sayfa (`/liste`) ve 10.000 turluk döngü (`/hesap`). Her rota 1, 8, 32 ve 128
eşzamanlı istemciyle kapalı döngüde koşar; istek/sn, p50, p95, p99, en uzun süre,
durum kodları ve süreç ağacının toplam belleği yazılır. Ardından istek yollamayan
bağlantıların etkisi ve 30 dakikalık sürekli yük ölçülür.

```sh
cd compiler && cargo build --locked --release --bin dil
python3 -I -B ../docs/incelemeler/k447/olcum.py target/release/dil <çıktı.json>
```

## Sınır

- İstemci ve sunucu aynı makinededir; istemci Python ile yazılıdır ve `/sade`
  rotasında üst sınırı istemci belirleyebilir.
- TLS proxy'si, veritabanı ve gerçek ağ yoktur. Oran sınırı bellektedir;
  varsayılan kalıcı depo her istekte diske yazdığı için daha yavaştır.
- Her istek yeni bağlantı açar; backend yanıtı `Connection: close` ile bitirir.

## Sonuç

Kaynak `248dd5437fcc771eece8acc0a491713b02686596` (temiz ağaç), `cargo build
--locked --release` ikilisi (SHA-256 `12c51367…5078`). macOS 26.6 arm64,
14 çekirdek, fişte. Ölçülen süreç ağacı dışındaki işlemci kullanımı her 5 sn
örneklendi; koşu ancak bu yükün ortancası ≤ 1,5 ve p90 ≤ 2,5 çekirdekse
geçerli sayıldı. Bu koşuda ortanca 0,58, p90 1,45 çekirdekti. Aynı gece daha
yüklü makinede alınan iki koşu bu sınırı aştığı için kullanılmadı.

Her hücre 10 saniyelik ölçümün istek/sn ve p99 süresidir (ms). Toplam
43.491.757 isteğin hepsi 200 döndü.

| Rota | İstemci | 1 işçi | 4 işçi | 8 işçi |
|---|---:|---:|---:|---:|
| `/sade` | 1 | 14.762 / 0,1 | 13.044 / 0,1 | 11.227 / 0,1 |
| `/sade` | 8 | 35.079 / 0,3 | 31.064 / 0,3 | 25.440 / 0,4 |
| `/sade` | 32 | 35.624 / 1,1 | 31.810 / 1,2 | 25.922 / 1,4 |
| `/sade` | 128 | 35.319 / 6,0 | 30.885 / 6,5 | 25.663 / 8,2 |
| `/liste` | 1 | 4.602 / 0,3 | 4.427 / 0,3 | 3.954 / 0,3 |
| `/liste` | 8 | 5.717 / 1,5 | 21.628 / 0,4 | 22.385 / 0,4 |
| `/liste` | 32 | 5.724 / 5,9 | 21.672 / 1,6 | 27.087 / 1,3 |
| `/liste` | 128 | 5.804 / 28,7 | 21.634 / 7,3 | 27.218 / 8,4 |
| `/hesap` | 1 | 287 / 3,8 | 289 / 3,8 | 280 / 4,0 |
| `/hesap` | 8 | 300 / 28,0 | 1.166 / 8,3 | 2.110 / 4,3 |
| `/hesap` | 32 | 300 / 109,3 | 1.179 / 30,6 | 2.175 / 22,6 |
| `/hesap` | 128 | 301 / 429,1 | 1.176 / 111,3 | 2.157 / 66,0 |

- **Ölçekleme.** Hesap ağırlıklı `/hesap` rotası işçi sayısıyla ölçeklenir:
  32 istemcide 1 işçi 300, 4 işçi 1.179, 8 işçi 2.175 istek/sn; p99 109 →
  31 → 23 ms. `/liste` 4 işçide 21,7 bine, 8 işçide 27 bine çıkar.
  `/sade` istemci tarafından sınırlanır (Python istemci ~35 bin/sn); işçi
  arttıkça düşmesi aynı makinedeki süreçlerin istemciyle yarışmasıdır.
- **Bellek.** Süreç ağacının toplam RSS'i 1 işçide 14–16 MiB (2 süreç), 4
  işçide 45 MiB (5), 8 işçide 83 MiB (9): işçi başına yaklaşık 10 MiB.
- **30 dakikalık yük.** 4 işçi, `/liste`, 16 istemci, 60 sn'lik 30 dilim:
  38.484.008 istek, hepsi 200. Dilim başına 21.269–21.386 istek/sn, p99
  0,79–0,80 ms, en uzun istek 118,6 ms. RSS ilk iki dilimde 44,4 MiB,
  sonra 39,0–39,2 MiB'da sabit kaldı; büyüme yok.
- **İstek yollamayan bağlantılar.** 4 işçili süreçte 0 ve 1 boş bağlantı
  varken yeni istek 0,4–1,0 ms'de yanıtlandı; 4 boş bağlantı dört işçiyi de
  tuttuğu için yeni istek 11,8 sn bekledi, 16 boş bağlantıda istemcinin süresi
  doldu. Bu, belgelenen 10 sn istek okuma sınırı ve ardından gelen 2 sn'lik
  boşaltmayla uyumludur; hata değildir. Üretimde bu yüzden tamponlayan reverse
  proxy zorunludur ([web üretim profili](../../web-production-profili.md)).
