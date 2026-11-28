# ADR-170 — Paylaşılan veri kökü: `veri_kökü`, `veri:` öneki ve ayrı okuma/yazma yetkinliği

- **Durum:** kabul
- **Tarih:** 24 Kasım 2026
- **İlgili kayıt:** K-394, [RFC-0045](../rfcs/0045-paylasilan-veri-koku.md),
  K-382 (takip önerisi), ADR-031 (merkezî yetkinlik), ADR-059 (core
  freeze), ADR-064 (dil yüzeyi), ADR-067 (dogfood korpusu), ADR-105
  (credential kaynağı), ADR-163 (dosya yanıtı), ADR-167 (çözerek yazma),
  spec/07, spec/08, spec/23, GB-168

## Bağlam

`urun-h` posta ürününün alıcı/gönderim/IMAP hizmetleri ve web paneli ayrı
Zee projeleridir (ayrı PostgreSQL rolleri, en az ayrıcalık). Hizmetler
K-389 ile ekleri bayt-kesin dosyaya çözebiliyor; web aynı eki RFC-0041
dosya yanıtıyla sunmalı (ZM-F038). Proje dosya sınırı (spec/07 K-382,
spec/23) her projeyi kendi `proje.dil` klasörüne kapatır; `..`, mutlak yol
ve kök dışı canonical hedefli bağ reddedilir. Geçici çözümler (hizmetleri
web köküne taşımak, ekleri `bytea` saklamak) en az ayrıcalığı ya da 16 MiB
eki bozar.

Core freeze yeni yüzeyi varsayılan olarak reddeder. Ürün kaydı etkin,
reproducer depo içinde (`dogfood/urun-h/paylasilan-depo/`), yeni tür,
grammar ya da kalıp gerekmiyor.

## Karar

1. **Bildirim.** `proje.dil` isteğe bağlı `veri_kökü "AD" olsun` alanı
   kökün mutlak yolunu taşıyan ortam değişkeninin / systemd credential'ın
   adını (A-Z, 0-9, _; ≤ 128 bayt) bildirir. Değer K-339 kaynak kuralıyla
   (credential dizini, yoksa ortam; ikisi birden ret) her `veri:`
   çağrısında okunur.
2. **Yetkinlikler.** Yeni `veri-okuma` ve `veri-yazma`. `veri_kökü` en az
   biriyle, ana projede onlar da yalnız `veri_kökü` ile bulunur; aksi **P023**.
   Kök yalnız ana projeden gelir: paket `veri-*` ihtiyacını kökü olmadan
   bildirir (P015 alt küme), `veri_kökü` bildiremez (P023); paketin `veri:`
   yolları ana projenin köküne çözülür. Kütüphane paketi tek başına
   denetlenirken P023 beklenir; tanı önerisi kök projeden (ya da test kök
   projesinden) denetlemeyi gösterir.
   `dosya-*` veri kökünü, `veri-*` proje dosyalarını açmaz. Bildirimsiz
   tek dosya profilleri ve `--güvenli` kipi `veri-*` içermez. Statik T054
   dosya gereksinimini aynı yönlü `veri-*` ile de karşılanmış sayar; kesin
   yol sınıfı ve yetkinlik çalışma zamanında her çağrıda denetlenir.
3. **Yol.** `veri:` öneki her kipte ayrılmıştır. Sonrası `/` ayrılmış,
   boş olmayan, `.`/`..`/ters bölü/iki nokta/denetim karakteri taşımayan
   bileşenlerdir (bileşen ≤ 255, toplam ≤ 1024 bayt).
4. **Kök doğrulaması.** Mutlak, `/` değil, `.`/`..` yok; `/`'den her bileşen
   `openat(O_DIRECTORY|O_NOFOLLOW)` ile açılır (yolda bağ yok); kök ve üst
   klasörlerin sahibi root ya da etkin kullanıcı; üst klasörler grup/diğer
   yazamaz (yapışkan bit hariç). Linux'ta `fs.protected_hardlinks` açık
   olmalı.
5. **Yürüyüş ve ata değişmezi.** Kök altındaki klasörler `O_NOFOLLOW` ile
   açılır; yaprağın doğrudan üst klasörü dışındaki her klasör (kök dahil)
   root/etkin kullanıcıya ait ve grup/diğer yazamaz. Paylaşılan yazma
   yalnız son klasörde olur; böylece hiçbir başka kullanıcı ara bileşeni
   doğrulama ile kullanım arasında değiştiremez.
6. **Yaprak.** Bağ reddedilir; var olan yaprak normal dosyadır. Okuma
   `O_NOFOLLOW|O_NONBLOCK` ile açılan tanıtıcıdan yapılır; tanıtıcı
   `S_ISREG` ve `st_nlink == 1` olmalıdır. Bu, okuma, aralıklı okuma,
   SHA-256, ilk bayt, dosya yanıtı, e-posta eki ve bağlantıya aktarımda
   aynıdır.
7. **Kalıcı yazım katmanı (spec/08).** Kilit dosyası ve kilit altındaki iç
   okumalar (ekleme, çözerek ekleme — K-395 32 MiB tavanlı okuma dahil —,
   eylem yedeği, taşıma/silme izi, geri alma) unix'te
   `O_NOFOLLOW|O_NONBLOCK` ile açılır ve normal dosya ister. Bu, bir eş
   yazarın yaprağı iki kez değiştirerek (bağ → normal dosya) kök dışı
   içeriği paylaşılan hedefe kopyalatmasını kapatır. Yayın zaten
   `rename`dir (bağı izlemez).
8. **Kapsam.** Desteklenen: okuma ailesi, dosya yanıtı, e-posta eki,
   bağlantıya aktarma, yazma/ekleme, çözerek yazma/ekleme, taşıma (veri↔veri,
   proje↔veri; EXDEV'de K-332 kopyası), silme, eylem savepoint'i.
   Desteklenmeyen (açık ret): dizin listeleme, görsel küçültme, bağlantı
   blok dosyası ve `.zee/yuklemeler` geçici dizini. Windows/wasm: yok.
9. **Kipler.** Tek dosya, `--deneysel-web dosya.dil` ve `--güvenli`:
   `veri:` reddedilir, yerel dosya oluşturulmaz. `dil dene`: hermetik
   tablo, yol metni anahtar. IO izi yol metnini taşır, kök yolunu taşımaz.
10. **İletiler.** Kökün mutlak yolunu taşımaz; ortam adı ve `veri:` yolu
    yeterlidir.

## Sonuçlar

- Ayrı kullanıcılarla koşan hizmetler aynı veri alt ağacını paylaşır;
  okuyan hizmet yazarlara karşı korunur (RFC-0045 §Tehdit T1–T10).
- Aynı köke yazan hizmetler o alt ağaç için tek bütünlük alanıdır;
  birbirinin dosyasını ezebilir/silebilir. İçerik adresli ad ve no-clobber
  yazım önerilir.
- Ata değişmezi işletmeden yerleşim ister (kök root:root 0755, paylaşılan
  son klasör grup yazılabilir). Yanlış izin fail-closed ret verir.
- macOS'ta çekirdek hard-link koruması yoktur; okuyucu korunur, yazarın iç
  okuması için kalan risk RFC-0045'te yazılıdır (geliştirme platformu).
- `veri:` ile başlayan proje dosya adları artık proje klasöründe aranmaz
  (envanterde kullanım yok). Eylem içinde bağ olan yaprağı taşıma/silme
  izi C013 verir (önceden bağı izliyordu).

## Kanıt

`compiler/tests/veri_koku_testi.rs`, `compiler/src/guvenlik/veri_koku/testler.rs`,
`dogfood/urun-h/paylasilan-depo/`, spec/07 §Paylaşılan veri kökü, spec/08,
spec/23, hata kataloğu P023, GB-168.

## Ek — ham veri dosyası kopyası (K-423, ZM-F052)

ZeeMail özel SMTP blok dosyasını okuyucu hizmetlerin eriştiği `veri:`
köküne yatırır. Blok dosyasının 0600 metadata'sıyla taşınması ayrı
IMAP/web kullanıcılarını engelliyordu. Dil düzeyinde base64 pencere döngüsü
girdi ve dönüşüm değerlerini oturum boyunca tutuyordu.

Ham kopya kaynak okunmasını ve yeni veri hedefi yazımını ayrı yetkinliklerle
denetler. Kaynak tanıtıcısı düzenli ve tek bağlıdır. Kullanılan geçici dosya
hedef klasöründe 0640 üst sınırlı yaratma iznine tabidir. İçerik parçalarla
aktarılır. Bayt sayısı doğrulandıktan sonra dosya fsync edilir ve Linux
`RENAME_NOREPLACE` ya da macOS `RENAME_EXCL` ile yayımlanır. Kaynağın
metadata'sı yeni dosyaya taşınmaz. Kaynak dosya korunur. Uygulama
içerik adresini oluşturmadan önce kendi beklediği SHA-256'yı denetler.

Dosya düzeni, sınırlı akış ve retler [spec/26](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
ile gerçek süreç sınamasına bağlıdır. K-423 eylem içindeki geri alma
sözleşmesini genişletmez.


## K-426 — Web yüklemesi için eylem içinde ham kopya

ZeeMail ZM-F054, istekle sahipliği sınırlandırılan 0600 geçici eki
tarayıcı için ayrı veri köküne aktarır. Web rotası dosya yazımını
eylem sınırından çağırır. Kopya en çok 16 MiB; hedef ezilmez, kaynak
kalır. İçerik doğrulanıp yayımlandıktan sonra eylem mevcut tam içerik
geri alma kaydını tutar. Kaynak boyu değişirse veya dosya ile PostgreSQL
yazımı aynı eyleme girerse işlem reddedilir. Eylem dışındaki 32 MiB
akış yolu ayrı kalır. Eylem kopyasında üst dizin eşzamanlaması yayım sonrası
başarısız olursa yeni hedef aynı yazıcı kilidi altında geri çekilir. Hedef
silinemiyorsa hata ve yayımlanan içerik eyleme aktarılır. Eylem başarısız
olduğunda mevcut içerik karşılaştırmalı geri almayı kullanır.
[Normatif davranış](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md#veri-köküne-ham-kopya--k-423).
