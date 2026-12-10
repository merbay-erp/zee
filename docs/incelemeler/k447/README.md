# K-447 — Uzun ömürlü web süreci ölçümü

**Durum: ölçüm bekliyor.** Araç hazır; temiz commit'ten release ikiliyle ve boş
makinede alınmış sonuç henüz yok. Gözlemseldir: ADR-045/049 tabanı ve
`performans-gecmisi-v2.tsv` değişmez, eşik uygulanmaz.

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
