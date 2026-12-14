# Önceki küçük sürüm korpusu — K-279/P04/P05

Gerçek `v0.7.0` kaynak kimliği `d08a947713ddc38d2163360c17d07fbffcb1213d`dir.
Ayrı temiz klonda Rust1.93.1 ile derlenen eski CLI, 33 eski golden kaynağı
üzerinde denendi. [Fixture manifesti](../compiler/tests/fixtures/onceki-kucuk-surum-v07/manifest.json)
her dosyanın exact Git blob ve SHA-256 kaydını tutar. Özel ürün korpusu veya
beş anonim tam site yerine geçmez.

Çalışma adayıyla karşılaştırmada 32/33 denetleme exit sonucu aynı kaldı (K-387 sonrası 30/33; aşağıya bakın).
`31-birimler.dil`, eski `hesap_araclari.dil` birimi açık parametre/dönüş türü
bildirmediğinden mevcut T039 ile reddedilir. Bu yeni değişiklik değildir:
[K-086 kararı](../spec/10-disari-acik-islem-sozlesmesi.md)
`2a59b9e49a07f142efa2f65d34d76872c26f8479` kaynak commit'indedir. Göç yalnız
birimde `fiyatı al` yerine `fiyatı Ondalık olarak al` ve `Ondalık döndürür`
yazar. Ana program değişmez; göçten sonra denetleme ve eski runtime çıktısı
birebir geçer. Ham korpusun tamamı değişmeden uyumlu gösterilmez.

K-387 (24 Kasım 2026) ile ikinci bilinçli kırılma kayıtlıdır:
`24-http-istemcisi.dil` ve `27-zaman-asimi.dil` bildirimsiz tek dosyada dış
ağ kullandığı için artık T054 ile reddedilir (30/33 aynı). Manifest bu iki
satırda `security_break` taşır; betik T054 tanısını ve aynı dosyanın `dil denetle --izin ağ` göç
yoluyla exit 0 verdiğini ayrıca doğrular. Karar spec/23 "Tek dosya kipinde
dış ağ — K-387", ADR-031 eki, GB-161.

Sabit 15 saf programda gerçek eski/yeni çalışma çıktıları eşittir. Girdi,
rastgelelik, dosya, saat, ağ, web, donanım ve async örnekleri bu runtime
altkümesinde yürütülmez; 33 dosyanın denetlemesi ayrıdır. Normal Cargo testi
33 denetleme +15 saf runtime +1 bilinen göç vakasını (49 alt kontrol) gerçek
aday CLI'da tekrarlar. İkinci test, kaynak/FIFO/duplicate manifest/ek dosya/
helper bozukluğunun native çalışmadan reddini beş gerçek subprocess ile sınar.
Bunlar iki Cargo vakasıdır; 54 yeni libtest vakası değildir. POSIX sahipli
süreç profili Windows'ta açıkça atlanır; çalışmış gösterilmez.

Eski gerçek 0.7 CLI `sürüm --ayar-semasi` sorgusunda exit0 olsa da normal
metin yazar; `zee-config-capability-1` JSON sözleşmesini sunmaz. Bu olumlu
rollback kabulü değildir. Mevcut seçici, legacy BuildJSON'u daha önceki
kimlik kapısında reddeder; config sorgusunun mevcut olması ayrıca gerekir.
Eski ikilinin kimliğini taklit eden shim ya da güvenli fallback yoktur.
Yeni `zee.ayar` taşıyan projeyi 0.7'ye otomatik geçirmek desteklenmez.
Mevcut [ayar rehberi](zee-ayar.md) ve [uyumluluk politikası](uyumluluk-politikasi.md)
korunur. Kanal yayınları, production trust, gerçek ürün/minOS/remote CI ve
final temiz kaynak kabulü ayrı kapılardır. İlk dış deneme current40b kirli
ikiliye aittir; temiz eski kaynak ile temiz yeni kaynak aynı şey değildir.

Test: `cd compiler && cargo test --locked --test onceki_kucuk_surum_testi`.
Compiler/grammar/spec normu, production Rust, supported API, dependency,
katman grafı ve performans iş yükü değiştirilmez. GB-095 bilinçli eski
config-reader/rollback sınırıdır; yeni compiler bugfix kaydı icat edilmez.

Linux üzerinde exact e76 helper ile gerçek `/usr/bin/true` çağrısı 3,001 saniye
tüketir: WNOWAIT ile tutulan bitmiş leader, grup temizliği sırasında görünür
kalır ve mevcut üç saniye grace süresi biter. Bu testte 52 komut vardır;
toplam test kampanya bütçesi bu nedenle 240 saniyedir. Komut başına sekiz
saniye ve sahipli temizlik davranışı değişmez; production timeout, SLA veya
benchmark eşiği gevşetilmez. Bu ölçüm tam Linux korpus kabulü değildir.

## 15 Ekim 2026 — temiz S yerel kanıt güncellemesi

S common macOS ve gerçek Debian12 ARM64 Linux replay’i modern49+bootstrap5 altkontrolü geçti. [Son rapor](urunlesme-final-kabul-20261015.md) eski33 kaynak/15 saf çıktı ve K-086 annotation göçünü korur. Eski capability non-JSON olduğu için selector legacy rollback açmaz; tam ürün/kanal kabulü değildir.

## K-479 · 14 Aralık 2026 makbuz düzeltmesi

[İki gerçek ikiliyle tekrarda](urunlesme-k479-yerel-kabul-20261214.md)
ilk denetim sonucu `exit` alanında kalır. İki T054 vakasının `--izin ağ`
ile tekrar sonucu ayrı `migration_exit` alanına yazılır. Eski makbuzda
izinli tekrar ilk sonucu örttüğünden güncel uyumluluk sayısı o alandan
türetilmemelidir. Doğrudan kabul 30/33, açık geçişle kabul 3/3'tür.
[Altı anonim paketin rc.4 ve rc.5 ölçümü](urunlesme-p08-kabul-20261019.md)
ayrı bir ürün deneyidir.
