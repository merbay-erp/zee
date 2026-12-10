# ADR-083 — Site E dogfood'u: parola özeti, TOTP, SMTP ve görsel küçültme yüzeyleri

- **Durum:** kabul
- **Tarih:** 9 Eylül 2026
- **İlgili kayıt:** K-210, `dogfood/urun-e`, K-174 (syntax freeze), spec/11, spec/12, spec/23

## Bağlam

`dogfood/urun-e` zee ile yazılan ilk müşteri sitesidir (Site E, ürün E
Gıda grubu; gerçek ürün `adminpanelzee` çatalı). K-163 legacy panel panelinin
"Desteklenmeyen" listesindeki dört madde burada gerçek müşteri ihtiyacı olarak
tekrar etti ve zee v0.7 ile kapanamadı:

1. Yönetici tarayıcıda parola belirleyemiyor; PHC üretimi `dil parola-özeti`
   CLI köprüsüne bağlı (P0-03 açık farkı).
2. İki adımlı doğrulama yok; panelde "Kullanılamıyor" rozetiyle duruyor.
3. İletişim formu mesajları e-posta bildirimi üretemiyor (SMTP istemcisi yok).
4. Yüklenen görseller küçültülemiyor; müşteri her görseli elle hazırlıyor.

Aynı ihtiyaçlar iki bağımsız üründe (legacy panel, ürün E) tekrar ettiği için K-180'deki
"tek üründeki sürtünme anekdot, iki üründe tekrar eden sürtünme tasarım
problemidir" ölçütünü karşılar. Ürün sahibi 9 Eylül 2026'da bu dört yüzeyin
freeze penceresi içinde açılmasına açıkça karar verdi; K-174 kaydı bu ADR ile
bilinçli olarak güncellendi.

## Karar

Dört yüzey merkezi intrinsic kaydına (ADR-011) yeni kimliklerle eklenir; AST
büyümez, her yüzey mevcut yetkinlik ve etki modelinden geçer:

| Kaynak yüzeyi | Kimlik | Yetkinlik | Etki | Dönüş |
|---|---|---|---|---|
| `<parola>nın argon2 özeti` | `guvenlik.parola_ozeti` | kriptografi | saf | Metin (PHC) |
| `yeni totp anahtarı` | `guvenlik.totp_anahtari` | kriptografi | saf | Metin (Base32, 160 bit) |
| `<kod> <gizli> anahtarıyla doğrulanıyorsa` | `guvenlik.totp_dogrula` | kriptografi | saf | Mantıksal |
| `<alıcı> <konu> <gövde> ile ileti göndermeyi dene` | `iletisim.eposta_gonder` | ağ | **geri alınamaz** | TamSayı Sonucu |
| `<alıcı> <konu> <gövde> ile <bağlantı> üzerinden ileti göndermeyi dene` | `iletisim.eposta_gonder_baglantili` | ağ | **geri alınamaz** | TamSayı Sonucu |
| `<metin>in gizli şifrelenmişi` | `guvenlik.gizli_sifrele` | kriptografi | saf | Metin (`zee1:` XChaCha20-Poly1305) |
| `<şifreli> gizli çözmeyi dene` | `guvenlik.gizli_coz` | kriptografi | saf | Metin Sonucu |
| `<kaynak> görselini <hedef> dosyasına <N> piksele küçültmeyi dene` | `gorsel.kucult` | dosya-yazma | dış yazma | TamSayı Sonucu (yazılan bayt) |

- **Bağlantılı gönderim (9 Eylül 2026 eki):** ürün E paneli SMTP ayarlarını yönetici
  arayüzünden (veritabanı) düzenlemek istedi; ortam değişkeni tek yol olunca
  panel "mail ayarları" sunamıyordu. `... ile <bağlantı> üzerinden ileti
  göndermeyi dene` bağlantı metnini değerden alır; `smtps://`/`smtp://` şema,
  `ağ_hedefleri` allowlist'i, çözülmüş IP denetimi ve oran sınırı ortam
  değişkeni yoluyla birebir aynıdır. IO izinde bağlantı yalnız SHA-256 parmak
  iziyle kaydedilir (parola taşır); `eposta_gonder` olayı 4 alanlıdır, bağlantı
  verilmediğinde ilk alan boştur. Hermetik profil bağlantıyı yalnız ayrıştırır.
- **Gizli değer şifreleme (9 Eylül 2026 eki 3):** panelden girilen SMTP parolası
  veritabanında düz metin kalıyordu (inceleme P0-2). `gizli şifrelenmişi` /
  `gizli çözmeyi dene` XChaCha20-Poly1305 (`chacha20poly1305 0.10`, RustCrypto,
  cargo-deny lisans kapısı temiz) ile kimlik doğrulamalı şifreler; anahtar
  yalnız proje bildirimindeki `gizli_anahtar_değişkeni` ortam değişkeninden
  (64 hex, `dil gizli-anahtar`) gelir, uygulama koduna girmez. Şifreli metin
  `zee1:` önekli base64 (nonce ‖ veri ‖ etiket). Hermetik profil sabit anahtar
  ve tohumlu nonce ile deterministiktir. IO izi argümanı parmak iziyle, sonucu
  değerle tutar; `gizli_coz` içeren iz dosyaları sır taşır — operatör artefaktı
  olarak korunmalıdır. Yetkinlik yeni bir ad almaz: `kriptografi` + anahtar
  değişkeni birlikte kapıdır.
- Argon2id üretimi `argon2 0.6` (zaten bağımlılık) ile CSPRNG tuzlu PHC'dir.
  `zee-io-1` hermetik profilinde tuz tohumlu sayaçtan gelir; aynı program aynı
  özeti üretir ve `doğrulanıyorsa` ile doğrulanır. Web isteğinde giriş oran
  sınırı (`Giris`, "parola") uygulanır; playground üretmez (C028).
- TOTP RFC 6238/HMAC-SHA1/Base32 bağımlılıksız gerçeklenir; adaptörün saati
  (native: sistem saati, hermetik: sabit `zaman`) ±1 adım pencere verir.
  Sabit zamanlı karşılaştırma; bozuk anahtar/kod `yanlış`.
- SMTP istemcisi bağımlılıksızdır (RFC 5321/5322/2047): `smtps://` implicit
  TLS, `smtp://` STARTTLS zorunlu, düz metin yalnız loopback. Sır proje
  bildiriminde değil `e_posta_bağlantı_değişkeni` ortam değişkenindedir;
  sunucu `ağ_hedefleri` exact origin allowlist'ine `smtps://host:465` olarak
  girer ve K-127 DNS sonrası IP kapısından geçer. Gönderim `IntrinsicEtkisi::
  GeriAlinamaz`dır: eylem içinde T048, rota/CLI adaptöründe serbest.
- Görsel küçültme `image 0.25` (jpeg/png/webp, cargo-deny temiz) ile süreç
  içindedir: 16 MiB kaynak, 64 MP piksel, 8192 kenar sınırı; hedef biçimi
  uzantıdan (`.jpg` kalite 82, `.png`, `.webp` kayıpsız); büyütme yapılmaz.
  Yol politikası dosya-okuma/dosya-yazma sınırlarıdır.
- `AgSemasi` `smtp`/`smtps` alır; bildirimsiz geliştirici ağında yalnız
  şifreli şemalar (https, smtps) kendiliğinden izinlidir.

## Kanıt ve açık sınır

`compiler/tests/urun_e_yetkinlik_testi.rs` lowering, hermetik davranış,
yetkinlik kapısı olumsuzu, T048 ve tür olumsuzlarını taşır; `guvenlik.rs`
RFC 6238/2202/4648 ve `eposta.rs` RFC 2047 vektörleri birim testtedir;
`dogfood/urun-e` `dil dene` ile hermetik koşar. Gerçek SMTP sunucusuna
gönderim ve gerçek tarayıcı 2FA akışı ürün deposunda doğrulanır.

Açılmayanlar: HTML/ek dosyalı e-posta, SMTP oturum havuzu, TOTP dışı 2FA
(WebAuthn), görsel kırpma/filigran, kayıplı WebP kodlama. Bunlar yeni ürün
kanıtı olmadan CORE FREEZE altında kapalıdır.

K-213 tedarik birleşimi: XChaCha kitaplığı exact `chacha20poly1305=0.11.0`
(`alloc,zeroize`, default özellikler kapalı) ile bcrypt/Argon2/PostgreSQL'in
ortak cipher/crypto-common sürüm hattına taşındı. MSRV 1.85, sabit Zee
Rust 1.93.1 ile uyumludur; [resmî manifest](https://docs.rs/crate/chacha20poly1305/0.11.0/source/Cargo.toml).
Image exact 0.25.10, iki lock'ta flate2 1.1.9; PNG ve flate2 aynı
miniz_oxide 0.8.9'u kullanır. `multiple-versions=deny` ve istisnaları
değiştirilmedi. Yeni sürümle 0.10.1 üretimli eski sentetik `zee1:`
şifreli metin bayt bayt eşit üretilir ve çözülür; yanlış anahtar/bozulma
reddi aynı testte korunur. SBOM/provenance ve iki-clone/offline kabulü
yeni exact graph'tan üretilir.

## Ek — K-410: `zee1:` gövdesi tek katı base64 çözücüyle (26 Kasım 2026)

Gizli değerin kendi base64 kodlayıcı/çözücüsü kaldırıldı; `zee1:` gövdesi
RFC-0043'ün tek iç uygulamasıyla (`compiler/src/kodlama.rs`) yazılır ve
okunur (spec/23 §Gizli değer biçimi). Kodlama çıktısı bayt bayt aynıdır.
Çözmede bir sıkılaştırma vardır: eski çözücü iki gevşek biçimi kabul
ediyordu — kanonik olmayan dolgu bitli ikinci yazım (aynı baytlara çözülen,
ör. `…Zh==`) ve ortada dolgu taşıyan birleşik dörtlüler (ör. `Zg==Zg==`);
ikisi de artık `gizli değer base64 biçimi bozuk` ile reddedilir
(eşdeğerlik testi `k410_eski_yazici_ve_okuyucuyla_esdeger`, regresyon
`regression/runtime/gizli-kanonik-olmayan-dolgu.dil`). Zee yalnız kanonik
biçim ürettiğinden ürettiği her değer eskisi gibi çözülür; reddedilen yalnız
elle değiştirilmiş biçimdir. Gerekçe: bir şifreli değerin tek yazımı olur
(karşılaştırma/önbellek anahtarı olarak kullanılan değerde iki yazım
yoktur) ve SMTP/gizli değer/protokol alanları aynı katı kuralları paylaşır
(GB-182).

## Ek — K-451: doğrulanan kodun zaman adımı (10 Aralık 2026)

Yalnız evet/hayır sonucu veren doğrulama, kodun yeniden kullanımını önlemek
isteyen ürünü (ürün J) her girişten sonra hesabı 90 saniye bekletmeye
zorluyordu. `totp adımını almayı dene` eşleşen adımı verir; ürün
`son_adım < yeni_adım` koşullu tek güncellemeyle aynı kodu bir kez kabul eder ve
sonraki adımı bekletmez. Kalıcı durum runtime'a alınmadı: hesap deposu
ürünündür ve çok süreçte atomiklik veritabanındadır. Oran kovası koşul kalıbıyla
ortaktır, ikinci yüzey ek deneme hakkı açmaz. Koşul kalıbının davranışı aynıdır.
Kanıt: `compiler/tests/totp_adimi_testi.rs`, GB-205.
