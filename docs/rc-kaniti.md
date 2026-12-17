# Exact kaynak için dış RC kanıtı — K-265

[ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) uyarınca temiz kaynak
S için üretilen kanıt, depo dışında S'ye bağlı bir pakette doğrulanır.
S'nin kendi SHA'sı önceden bilinemediği için bu kayıt sonraki arşiv
commit'i E'ye eklenir. E, S'nin doğrulamasını devralmaz.

**Mevcut paketi inceleyen kişi** [kanıt devri ve bağımsız inceleme](rc-kanit-devri.md)
rehberindeki teslim kaydını, salt okuma denetimini ve sonuç tablosunu
kullanır. [Master kabulü](k508-master.md) ayrıca doğrulanır.

`scripts/rc-kampanyasi.py` yalnız macOS arm64 üzerinde
`nightly-2026-08-31` ve `cargo-fuzz 0.13.2` ile çalışır. Üretici araç ve
makine bilgilerini, kendi özetini ve kaynak kimliğini kaydeder. Ana depo
ile klon başta ve sonda aynı temiz S'de kalmalıdır. On üç hedefin her biri
AddressSanitizer ile 1.800 saniye çalışır. Aynı anda en çok iki hedef
çalışır ve her hedefin dış zaman aşımı 2.400 saniyedir. İki Miri
filtresi de test bulmalı, tüm testler atlanmadan geçmelidir. Bu denetim
Windows'u, en düşük işletim sistemi sürümlerini veya tüm crate'in Miri
altında çalışmasını kapsamaz.

## Kampanya, dış paket ve güvenlik kapısı

Bu komutlar gerçek uzun kampanyayı başlatır. Yalnız onaylanmış kaynağın
40 haneli Git SHA'sını `S` değişkenine atadıktan sonra depo kökünden
Bash ile çalıştır. `$HOME` altında bu kullanıcıya ait, depo dışındaki yeni
üst dizinin fiziksel yolunu kullan. `kampanya` ve `paket` alt dizinlerini
önceden oluşturma. İkisini ilgili araçlar oluşturur.

```bash
(
  set -eu
  umask 077
  depo="$(pwd -P)"
  test "$(git rev-parse HEAD)" = "${S:?Onaylanmış kaynak SHA gerekli}"
  dis="$(mktemp -d "$HOME/zee-rc.XXXXXXXX")"
  dis="$(cd "$dis" && pwd -P)"
  kampanya="$dis/kampanya"
  paket="$dis/paket"
  printf 'Kanıt dizini %s\n' "$dis"

  python3 -I -B scripts/rc-kampanyasi.py --repo "$depo" --source-sha "$S" \
    --out "$kampanya" --execute-approved-stable-sha
  python3 -I -B scripts/rc-kaniti.py export --framework-root "$depo" \
    --campaign "$kampanya" --output "$paket" > "$dis/makbuz.json"
  cat "$dis/makbuz.json"
  ozet="$(python3 -I -B -c 'import json, sys
print(json.load(sys.stdin)["manifest_sha256"])' < "$dis/makbuz.json")"
  bash scripts/guvenlik-kapisi.sh --surum-adayi \
    --rc-kanit "$paket" --rc-kanit-sha256 "$ozet"
)
```

Makbuzdaki `manifest_sha256` paketin 64 haneli manifest özetidir.
Dışa aktarma tek başına güvenlik kapısını geçirmez. Kapı, paketi ve
kaynağı yeniden doğrular, tedarik denetimlerini, clippy, tam test ve
korukları çalıştırır. Geçersiz bir dış paket verilirse depodaki
tarihçeye dönülmez. Makbuzu, kampanya kayıtlarını ve paketi birlikte
sakla.

## Kanıt sınırları

`zee-rc-evidence-1` yalnız kökeni incelenmiş yerel üretimi kabul eder.
On üç ASan hedefinin ve iki Miri grubunun komutları sabittir.
Her ASan hedefi için gerçek süre istenen süreden kısa olamaz ve
3.600 saniyeyi aşamaz.
Doğrulayıcı ham istatistikleri ve çıkış kodlarını, korpus, sonuç ve
günlük özetlerini denetler. Başlangıç korpusu S'nin Git nesneleriyle
eşleşmelidir. Hedef, sözlük ve `fuzz-target` yolları aynı kampanya
köküne ait olmalıdır. Kayda geçmiş bu yollar yeniden açılmaz.

Doğrulayıcı sembolik bağları izlemez ve yalnız normal dosyaları okur.
Dizin ağacının sınırı 200.000 girdi ve 32 düzeydir. Okunan dosyalar
tek tek en fazla 64 MiB, toplamda en fazla 256 MiB olabilir. Doğrulama
okunan baytların bellekteki kopyasını kullanır. Sınırı aşan paket
reddedilir.

Üretici `campaign-proof.json` içine `schema: zee-local-asan-miri-campaign-3`,
`target_policy: zee-rc-fuzz-hedefleri-13` ve sıralı `target_set` yazar.
Doğrulayıcı üçünü de birebir arar ve sonucunda `campaign_schema` ile
`target_policy` alanlarını döndürür. En çok sekiz hedefli `campaign-1`
ve on hedefli `campaign-2` paketleri ayrı bir hata ile reddedilir.
Bu [tarihsel paketler](fuzz-rc.md#tarihsel-kayıtlar-hangi-kurala-göre-doğrulanır)
yalnız kendi kaynak commit'indeki `scripts/rc-kaniti.py` ile doğrulanır.

Özetler bütünlüğü denetler. Günlüklerin hangi süreçte üretildiği ayrıca
incelenmelidir. Bu şema CI makbuzunu kabul etmez. İş akışından indirilen
ham RC kayıtları tek başına yerel paketin yerini tutmaz.

Gerçek güvenlik kapısı geçtikten sonra etiket, iki klon, SBOM ve kaynak
beyanı aynı S'ye bağlanır. Proje kuralları gereği aynı toplu teslimde
sonraki E commit'i tarihçeye S kimliğiyle yeni satırlar ekler.
[Arşiv sırası](rc-kanit-devri.md#saklama-kayıp-ve-arşiv-sırası) gereği
S'nin güncel master olarak kalması gereken aşamalarda E ayrı dalda bekler.

[Protokol testleri](../scripts/tests/rc-kaniti-test.py) 28 sentetik
vakayı, [koşucu testleri](../scripts/tests/rc-kampanyasi-test.py)
9 kısa istatistik ve süreç denetimi vakasını kapsar. Temiz son kaynağın
ASan ve Miri kampanyası, 900 saniyelik makine deneyi, 1.800 saniyelik
bellek deneyi ve ürün kabulleri ayrıca gerekir.
