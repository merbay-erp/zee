# ADR-184 — Bearer anahtarlı makine ucunun güven sınırı

- **Durum:** kabul (10 Aralık 2026)
- **Tarih:** 10 Aralık 2026
- **İlgili kayıt:** K-449, GB-203; [RFC-0049](../rfcs/0049-makine-istemcisi-yuzeyleri.md)
  dilim B ve C; ADR-179 makine ucu, ADR-182 DAV kimliği

## Bağlam

`herkese açık makine uç noktası` kimlik başlığını okuyamaz. Ürün J bu yüzden
`Authorization` değerini ters vekilde istek gövdesine taşıyordu: anahtar Zee
metni oluyor, günlüğe ve hata yanıtına sızabiliyor, vekil ayarı da kimlik
doğrulamasının parçası hâline geliyordu.

## Karar

1. `makine anahtarı gerekli`, makine ucunun bütün kurallarını (POST, sabit
   yol, ham gövde, 8 KiB, çerezsiz, CSRF'siz) taşıyan ayrı bir rota
   politikasıdır.
2. Ham anahtarı yalnız native adaptör görür ve hemen SHA-256 ile özetler.
   Programa, IO izine, günlüğe ve yanıta yalnız özet ulaşabilir.
3. Kaydı projenin bildirdiği salt okuma işlem bulur. Karar runtime'dadır:
   kayıttaki `özet` sabit zamanda karşılaştırılır, `kimlik` boş olamaz.
4. Yinelenen `Authorization`, başka şema ve 32 karakterden kısa değer
   kimliksiz sayılır. Başarısız denemeler DAV kimliğinin kovalarını paylaşır.

## Gerekçe

Anahtar yüksek entropili rastgele değerdir; parola gibi yavaş özet gerekmez.
Anahtarlı HMAC (uygulama parolası) ayrı bir sunucu sırrı ister ve ürünün
veritabanında duran `sha256 özeti` kayıtlarını geçersiz kılardı.

Genel bir `isteğin "Authorization" başlığı` okuması elendi: ham sır Zee değeri
olurdu ve S052 sınırı delinirdi.

## Sonuçlar

- Anahtarın rastgele üretilmesi ürünün sorumluluğudur; runtime entropiyi
  ölçemez, yalnız kısa değeri reddeder.
- Aynı istemci adresinden gelen başarısız denemeler o adresteki geçerli
  istemciyi de bir dakikaya kadar 429 ile bekletebilir (DAV ile aynı sınır).
- Kapsam ve yetki denetimi `oturum` sözlüğündeki alanlarla rotada yapılır.
