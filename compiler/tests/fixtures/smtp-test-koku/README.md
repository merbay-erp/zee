# SMTP sınama kökü kümesi (K-552)

Bu küme yalnız `compiler/tests/smtp_teslim_sonucu_testi.rs` içindeki loopback
STARTTLS vakaları için 24 Aralık 2026'da üretildi. Gerçek sunucu, kişi, kurum
ya da sır içermez. Adlar yalnız `localhost`, loopback adresleri,
`example.invalid` ve "zee sinama" genel adıdır. PKCS12 parolası herkesçe
bilinen `zee-fixture`tir; içlerindeki özel anahtarlar bu yüzden açıktır ve
üretimde kullanılamaz. Kökün özel anahtarı üretim bitince silindi. Doğrulama
hiçbir testte kapatılmaz; kök yalnız `e_posta_test_güven_kökü` bildirimiyle
tek loopback hedefinde güvenilir olur.

| Dosya | İçerik | Geçerlilik | Beklenen sonuç |
|---|---|---|---|
| `kok.pem` | Kök sertifika (anahtarsız) | 1 Aralık 2026 – 1 Aralık 2046 | güven kökü |
| `gecerli.p12` | Yaprak (`localhost` ve loopback adresleri) | 1 Aralık 2026 – 31 Aralık 2027 | ileti gönderilir |
| `yanlis-ad.p12` | Yaprak yalnız `example.invalid` adını taşır | 1 Aralık 2026 – 31 Aralık 2027 | `aşama` `tls` reddi |
| `suresi-dolmus.p12` | Doğru adlı yaprak | 1 Ocak 2025 – 1 Şubat 2025 | `aşama` `tls` reddi |

## Yenileme tarihi: 31 Aralık 2027

macOS istemcisi 397 günden uzun ömürlü sunucu sertifikasını reddeder; geçerli
yapraklar bu yüzden 395 günlüktür. **31 Aralık 2027'den sonra `gecerli.p12`
vakası kırılır** ve küme yenilenmelidir. O tarihten sonra `yanlis-ad.p12`
ayrıca süre yüzünden de reddedilir; vaka yeşil kalır ama ad denetimini tek
başına kanıtlamaz.

`bash uret.sh <boş klasör> [başlangıç YYYYMMDD]` kümeyi OpenSSL 3.4 ya da
yenisiyle yeniden üretir; ağa çıkmaz. Her koşu yeni anahtar üretir, bu yüzden
SHA-256 değerleri değişir. Yenilenen her `.p12` önce kendi commit'iyle depoya
girer, ardından `docs/sentetik-tls-fixture-v1.tsv` kaydındaki hash ve kaynak
commit alanı tek tek güncellenir. Kayıt ve
`scripts/sir-yanlis-pozitif-denetle.py` içindeki liste yalnız tam yol taşır;
joker ya da dizin istisnası verilmez (GB-240).
