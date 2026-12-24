# HTTPS ret nedeni sınama zinciri (K-546)

Bu küme yalnız `compiler/tests/http_test_koku_testi.rs` içindeki loopback
vakaları için 24 Aralık 2026'da üretildi. Gerçek sunucu, kişi, kurum ya da sır
içermez. Adlar yalnız `localhost`, `127.0.0.1`, `example.invalid` ve "zee
sinama" genel adlarıdır. PKCS12 parolası herkesçe bilinen `zee-fixture`tir;
içlerindeki özel anahtarlar bu yüzden açıktır ve üretimde kullanılamaz.
Kökün ve ara yayıncının özel anahtarı üretim bitince silindi; bu zincirle
yeni sertifika imzalanamaz. Doğrulama hiçbir testte kapatılmaz; kök yalnız
`http_test_güven_kökü` bildirimiyle tek loopback hedefinde güvenilir olur.

| Dosya | İçerik | Geçerlilik | Beklenen sonuç |
|---|---|---|---|
| `kok.pem` | Kök sertifika (anahtarsız) | 1 Aralık 2026 – 1 Aralık 2046 | güven kökü |
| `tam.p12` | Yaprak (`localhost`, `127.0.0.1`) ve ara sertifika | 1 Aralık 2026 – 1 Aralık 2046 | 200 |
| `eksik-ara.p12` | Aynı yaprak ve anahtar, ara sertifika yok | 1 Aralık 2026 – 1 Aralık 2046 | `bilinmeyen_yayıncı` |
| `yanlis-ad.p12` | Yaprak yalnız `example.invalid` adını taşır | 1 Aralık 2026 – 1 Aralık 2046 | `ad_uyuşmuyor` |
| `suresi-dolmus.p12` | Doğru adlı yaprak | 1 Ocak 2025 – 1 Şubat 2025 | `süresi_dolmuş` |
| `henuz-gecerli-degil.p12` | Doğru adlı yaprak | 1 Ocak 2090 – 31 Aralık 2099 | `henüz_geçerli_değil` |

Güvenilmeyen kök vakası `tam.p12`yi kök bildirmeden ya da ilgisiz bir kökle
(`../http-post-tls/yabanci-ca.pem`, `../http-post-tls/ca.pem`) sunar; yeni
dosya gerektirmez.

## Zamana dayanıklılık

Geçerli sertifikalar (kök, ara, üç yaprak) **1 Aralık 2046**'da biter; o
tarihten sonra `tam.p12` vakası 200 yerine `süresi_dolmuş` verir ve küme
yenilenmelidir. `suresi-dolmus.p12` 2025'te bitti, `henuz-gecerli-degil.p12`
2090'da başlar; ikisi de sabit tarihlidir. 2090'dan sonra o vaka geçerli hale
gelir.

## İptal vakası yok

İstemci CRL ya da OCSP sorgulamaz; `iptal` nedeni uçtan uca üretilemez ve
bu kümede iptal edilmiş sertifika yoktur. Eşleme yalnız birim düzeyinde
sınanır (`compiler/src/ag_istemcisi/tasima_testleri.rs`).

## Windows

Zincirin tam gönderildiği iki vaka Windows'ta yok sayılır:
`zincir_tam_gonderilince_denetimli_get_200_alir` (`tam.p12`, 200) ve
`zincir_yanlis_ad_ad_uyusmuyordur` (`yanlis-ad.p12`, `ad_uyuşmuyor`). İkisi
Linux ve macOS'ta koşar; öteki beş `zincir_` vakası üç platformda koşar.

Kaynaktan okunan: sınama sunucusu `native-tls` ile kurulur ve Windows'ta
Schannel kullanır. `native-tls` 0.2.18 `src/imp/schannel.rs` içinde
`from_pkcs12` (satır 66–94) kimlik dosyasından yalnız özel anahtarı olan
tek sertifikayı alır; `accept` (satır 353–361) yalnız o sertifikayı verir
ve zincirin eksik olabileceğini kendi notunda söyler. İstemci ise üç
platformda aynı koddur (rustls).

CI'da ölçülen: Windows'ta bu iki vaka `bilinmeyen_yayıncı` verdi; kökün
yaprağı doğrudan imzaladığı `gercek_cli_bildirilen_ca_ve_dogru_adla_baglanir`
aynı koşuda geçti, yani sınama kökü Windows'ta uygulanıyor.

Çıkarım, Windows'ta doğrulanmadı: sunucu ara sertifikayı göndermediği için
istemci zinciri köke bağlayamıyor. Kısıt sınama sunucusundadır.

## Yenileme

`bash uret.sh <boş klasör>` kümeyi OpenSSL 3.4 ya da yenisiyle yeniden
üretir; ağa çıkmaz. Her koşu yeni anahtar üretir, bu yüzden dosyaların
SHA-256 değerleri değişir. Yenilenen her `.p12` önce kendi commit'iyle
depoya girer, ardından `docs/sentetik-tls-fixture-v1.tsv` kaydındaki hash ve
kaynak commit alanı tek tek güncellenir. Kayıt ve
`scripts/sir-yanlis-pozitif-denetle.py` içindeki liste yalnız tam yol taşır;
joker ya da dizin istisnası verilmez (GB-239).
