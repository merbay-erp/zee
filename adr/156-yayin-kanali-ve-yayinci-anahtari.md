# ADR-156 — Resmî yayın kanalı ve yayıncı anahtarı

- **Durum:** kabul edildi
- **Tarih:** 19 Ekim 2026
- **İlgili:** ADR-068, ADR-071, ADR-102, ADR-154, ADR-155, P24, P30, V1-P1-25

## Bağlam

`surum-artefakti` iki temiz klonda eş SHA-256, SBOM, provenance ve
`zee-surum-imza-v1` Ed25519 imzası üretebiliyordu; ancak güvenilen yayıncı
anahtarı, imzasız yayını reddeden bir kanal ve kullanıcının derleme yapmadan
imzayı doğrulayabileceği bir yol yoktu.

## Karar

- **Yayıncı anahtarı:** kimliği ve açık anahtarı [docs/yayinci-anahtari-v1.txt](../docs/yayinci-anahtari-v1.txt)
  içinde sabittir. Özel anahtar açık deponun `ZEE_SURUM_ANAHTARI` Actions
  sırrındadır; şifreli yedeği proje sahibindedir. Anahtar dönüşü yeni bir ADR ve
  yeni sabit dosyayla yapılır.
- **Kanal:** `v*` etiketi `surum-adayi` iş akışında Linux x86_64, macOS arm64 ve
  Windows x86_64 için GitHub'ın kendi makinelerinde iki temiz klonda derler ve
  imzalar. `yayinla` işi her platformun imzasını sabit anahtara karşı
  `scripts/imza-dogrula.sh` ile doğrular; imzasız ya da doğrulanamayan artefakt
  varsa yayın yapılmaz. Paketler ve `ZEE-PAKETLERI.sha256` GitHub Releases'e konur.
  Elle tetikleme derler ve imzalar, yayınlamaz.
- **Kullanıcı doğrulaması:** `bash scripts/imza-dogrula.sh <klasör>` yalnız
  OpenSSL 3+ ile alan ayrımlı (`zee-surum-v1\0`) Ed25519 imzasını ve ardından
  her dosyanın özetini denetler.

## K-484 ve K-485 · 14 Aralık 2026

Yeni bir `v*` etiketinin push olayı kurulum tatbikatını ve bellek
ölçümünü aynı kaynaktan çağırır. Üç platformun üretimi, kurulumları ve
bellek sınaması başarılı olmadan yayın işi çalışmaz. Elle başlatılan
derleme etikette de yayın yapmaz. Sürüm etiketi, kaynak ve kanal eşliği
[ADR-093](093-deterministik-build-kimligi.md) ile tanımlıdır.

[Yayın kümesi denetimi](../scripts/yayin-kumesi.py) her hedef için iki
ikilinin özetini tatbikat raporu ve iki temiz klonun kaydıyla eşleştirir.
Eksik veya fazladan dosya, yanlış kaynak, sürüm, hedef, SBOM ya da
provenance eşleşmesi yayını durdurur. Ed25519 imzası `SHA256SUMS`
dosyasını kapsar. Diğer dosyaların tutarlılık kontrolü ayrı bir adımdır.
Paketler yüklenmeden önce etiketin hâlâ aynı commit'e çözüldüğü denetlenir.

## Sonuçlar

P24'ün güvenilir imza ve kanal koşulu ön sürümlerde doğrulandı.
[rc.5 kaydı](../docs/kararli-v1-kanitlari.md) üç platformu kapsar.
K-494 ile v1.0.0 için fiziksel Windows denemesi zorunlu olmaktan çıktı.
P30 açık kalır. Windows paketinin imza ve kanal denetimleri korunur.
Kanıt: `compiler/tests/yayin_imzasi_testi.rs`.
