# P28 · K-174 sözdizimi gözlemi

14 Aralık 2026 · K-481 · ZEE-004

**14 Ekim–11 Kasım 2026 gözlemi geçti.** [ADR-096](../adr/096-ekli-eposta-ve-mime.md)
ile K-232 sonrasında yeniden başlayan dört haftada ana hattaki 111 commit ve
birleşmiş dallardaki 24 ek commit aynı 111 kalıp, 17 koşul ve 25 komut satırını
taşıdı. [K-174 kaydındaki](v1-syntax-freeze-v1.tsv) başlangıç, bitiş, dosya,
seçili yüzeyler ve özet de 135 kayıtta aynı kaldı.

**rc.5 için yeni bir dört haftalık gözlem kanıtı yok.** K-333 ile 12 Kasım'da
`onaltılık` eklendi. Aralık ekleri arasında K-473'ün `ham` ve K-390/K-397'nin
`yanıtını` kalıpları da var. K-174 kaydında K-333 notu yeni bir pencere açma
kararını proje yönetimine bırakır. Bu ölçüm o kararı vermez. P27 insan
çalışması, çekirdek değişiklik kısıtı ve P30 sürüm kabulü ayrı kalır.

## 15 Aralık 2026 · K-499 kararı

Proje sahibi, K-333 sonrasındaki ekler için yalnız `v1.0.0` hazırlığında
yeniden dört hafta beklenmesini istemedi. [K-174 kaydındaki](v1-syntax-freeze-v1.tsv)
tarihler ve tarihsel ölçüm korunur. Bu karar rc.5 veya 1.0.0 için yeni
bir gözlem sonucu sağlamaz. Sözdizimi değişikliklerini sınırlayan kurallar
ve [yayın koşulları](surum-runbook.md) yürürlüktedir.

## 15 Aralık 2026 · Son değişim

14 Aralık saat 11.39.15'te `6aed954a11053631ad599b62d102b9baaad6af80`
ile `datagram` eklendi. Bu kayıt dahil
`80e34224caa5ebadca1ca1d6bdc7be9322e071c3` ucuna kadar 14 commit'in
her birinde 209 kalıp, 17 koşul ve 25 komut satırı rc.5 ile aynı özeti
verdi. Ana dala giriş 14 Aralık saat 14.33.38'de rc.5 ile oldu.
Ana hattaki üç commit bu 14 kayda dahildir. Bu kısa aralık yeni bir
dört haftalık gözlem kararı veya kanıtı oluşturmaz.

15 Aralık'ta aynı başlangıçtan `b672fba1addeab54b184b03e3c736491d0202f6b`
birleşimine kadar yeniden ölçtük. Altısı ana hatta olmak üzere 21 commit
aynı özeti verdi. 11 Kasım sonuna kıyasla 98 kalıp eklendi. Koşul ve
komut sayıları değişmedi.

Bu son ölçüm için tam geçmişte tek bir özetin 21 kez çıktığını ve alttaki
rc.5 satırıyla eşleştiğini denetle.

```bash
(
  set -eo pipefail
  ilk=6aed954a11053631ad599b62d102b9baaad6af80
  son=b672fba1addeab54b184b03e3c736491d0202f6b
  git rev-list --ancestry-path "$ilk^..$son" |
    while read -r sha; do
      git show "${sha}:compiler/tests/fixtures/dil-yuzeyi-v1.tsv" |
        awk -F '\t' '$1 == "kalip" || $1 == "kosul" || $1 == "komut"' |
        shasum -a 256
    done | sort | uniq -c
)
```

## Git geçmişindeki sınırlar

Saatler İstanbul saatidir. Denetim, rc.5'in ataları arasından Git'in commit
zamanını kullanarak 14 Ekim'deki K-232 dahil 11 Kasım gününün sonuna kadar
olan kayıtları seçer. 28 gün 11 Kasım saat 15.55.08'de doldu.

| Olay | Tarih ve saat | Commit |
|---|---|---|
| K-232, başlangıç | 14 Ekim 15.55.08 | `280d4dafbd9ba6030850189f6adb3d11ea46cfc8` |
| Pencere içindeki son kayıt | 29 Ekim 00.25.38 | `f63914f0aca4c5df25472eb9aa75fdd97ea0ed4c` |
| Pencere sonrası ilk kayıt, K-333 | 12 Kasım 11.21.17 | `cd0a51ca2f317bb558062ffb52e1cb1b898450ae` |
| Ana hattaki sonraki birleştirme | 12 Kasım 12.16.18 | `691b1d48dc6781a5fcbf95b153cc9da5b49d83a8` |
| Denetlenen geçmişin ucu | v1.0.0-rc.5 | `3fe51d56b6f2f1deda571fe2d45a457c6a1ca090` |

29 Ekim'deki son kayıt hem K-333'ün hem sonraki ana hat birleştirmesinin
ilk ebeveynidir. Arada bu geçmişe girmiş başka commit yoktur. Ölçüm yerel
çalışma kopyalarını veya birleşmemiş dalları kapsamaz.

## Yeniden doğrulama

Tam Git geçmişi bulunan depo kökünde çalıştırın.

```sh
python3 -I -B scripts/p28-pencere.py
python3 -I -B scripts/tests/p28-pencere-test.py
(cd compiler && cargo test --locked --test uyumluluk_testi)
```

[Denetleyici](../scripts/p28-pencere.py) her commit'ten hem K-174 kaydını
hem [yüzey dosyasını](../compiler/tests/fixtures/dil-yuzeyi-v1.tsv) okur.
[Uyumluluk testiyle](../compiler/tests/uyumluluk_testi.rs) aynı biçimde ilk
alanı `kalip`, `kosul` veya `komut` olan satırları dosya sırasıyla, her biri LF
ile sonlanacak şekilde SHA-256 hesabına katar. Bu ölçüm kayıtlı sözdizimi
yüzeyini kapsar. Tüm ayrıştırıcı davranışını veya tanı kodlarını sınamaz.

| Kapsam | Seçili satır | SHA-256 |
|---|---:|---|
| 135 kayıt, her biri | 153 | `b007f7d62ddb0806f9accda3128f496642e48c82584e96798d0ebbf17084837c` |
| K-333 | 154 | `0134139c7934ec2ba0200a95e01f971b1a1e28ad72e976b1c46599d2dec86d86` |
| rc.5 | 251 | `f4f1798536ba8594fcf4ded3524e6be0f52b88a3b0e5a83e07b83bd377338ef7` |

[Beş sınama](../scripts/tests/p28-pencere-test.py) gerçek geçmişi ve bellek
üzerinde değiştirilmiş girdileri kullanır. Yan dalda tek commit süren ekleme,
üç yüzeyden birinin değişmesi, tarih kısaltma, tarihsel kanıta rc.5 özetini
koyma ve kayıp kayıt reddedilir. CRLF ve kapsam dışı bir API satırı sonucu
değiştirmez. Rust uyumluluk testi ayrıca çalışma ağacındaki güncel kaydı sınar.
