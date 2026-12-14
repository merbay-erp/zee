# urun-j — uzaktan izleme dogfood ürünü (K-448)

Gerçek ürün özeldir; bu klasör [RFC-0049](../../rfcs/0049-makine-istemcisi-yuzeyleri.md)
makine istemcisi yüzeylerinin depo içi kanıt aynasıdır. Köken:
[KOKEN.md](KOKEN.md).

| Sürtünme | Kanıt | RFC-0049 dilimi |
|---|---|---|
| F001: kimlik başlığı gövdeye, düz metin yanıt JSON türüne ters vekilde dönüştürülüyor | `korpus/j001-makine-ucu.dil` | B ve C (K-449, uygulandı) |
| F002: ajan gelen JSON alanının tırnağını ve biçimini harf harf denetliyor; iç içe belge için sunucu SQL'e (`jsonb`) gidiyor | `korpus/j002-json-alan-elle.dil`, çözüm `korpus/j002-json-alan.dil` | A (K-448, uygulandı) |
| F003: ajan süre aşımını, yanlış sertifikayı ve yoğunluk yanıtını aynı genel iletiye indiriyor; gerçek istemci yerel CA ile sınanamıyor | `korpus/j003-yeniden-dene.dil`, `compiler/tests/http_test_koku_testi.rs` | D ve E (K-450, uygulandı) |
| F004: kullanıcı metni sorgu dizgisine güvenle konamıyor, arama bağlantısı formla dolanıyor | `korpus/j004-url-bileseni.dil` | A (K-448, uygulandı) |
| F005: TOTP doğrulaması adımı vermediği için hesap her girişten sonra 90 saniye bekletiliyor | `korpus/j005-totp-adimi.dil` | F (K-451, uygulandı) |
| F006: sorgular sayacı `::text` yapıyor, eksik zamanı SQL'de kullanıcı metnine çeviriyor | `korpus/j006-null-ve-sayac.dil` | G (K-452, uygulandı) |
| F007: ikili çerçeve onaltılık metin olarak taşınıyor; ürün her haneyi alfabede arayıp baytları `TamSayı` listesinde tutuyor, hane ve boy denetimi ürün kodunda | `korpus/j007-cerceve-onaltilik-elle.dil`, çözüm `korpus/j007-cerceve-onaltilik.dil` | [RFC-0050](../../rfcs/0050-sinirli-baytlar.md) A (K-459, uygulandı); alan okuma B ile geldi: `korpus/j008-ustbilgi-alanlari.dil`; çerçeve kurma C ile geldi: `korpus/j009-cerceve-kurma.dil` |
| F008: uçtan uca anahtar kurulumunun Zee referans ucu ilkel çıktılarını (taahhüt, açık anahtar, türetilmiş anahtar) işlem girdisi olarak alıyor; `sha256 özeti` onaltılık haneleri özetliyor, karşılaştırma erken çıkan metin eşitliği, anahtar malzemesi onaltılık `Metin` | `korpus/j010-taahhut.dil`, `korpus/j011-kurulum-rastgelesi.dil`, `korpus/j012-oturum-sirri.dil`, `korpus/j013-anahtar-kurulumu.dil`, `korpus/j014-cerceve-muhru.dil` | [RFC-0051](../../rfcs/0051-kripto-ilkelleri.md) A ilk parça (K-460, uygulandı: `Baytlar` SHA-256'sı, sabit zamanlı eşitlik ve rastgele bayt: `korpus/j011-kurulum-rastgelesi.dil`; sır değeri: `korpus/j012-oturum-sirri.dil`; anahtar anlaşması ve türetme: `korpus/j013-anahtar-kurulumu.dil`; mühürleme: `korpus/j014-cerceve-muhru.dil`); A–C uygulandı |
| F009: uçlar hatadan sonra dört karardan birini veriyor (yeniden dene, bitir, güvenlik reddi, sessiz kapanış); Zee iskeleti bunun için HTTP hatasında sekiz, bağlantı hatasında on altı `tür` değerini tek tek sayıyor ve tabloda olmayan değer sessizce `geçici` oluyor | `korpus/j015-hata-sinifi-karari.dil` | [RFC-0052](../../rfcs/0052-hata-siniflari.md) (K-462, uygulandı) |
| F010. Akış okuması ayrı paketlerin sınırını ve her göndericinin kapısını veremez | [datagram/ana.dil](datagram/ana.dil) | [RFC-0054](../../rfcs/0054-adli-udp-datagramlari.md) (K-376, UDP devri ve tek yanıt) |

Dil yüzeyi gerektirmeyen rapor maddeleri: [platform kasası](../../docs/platform-kasasi.md)
(K-453), [yerel uygulama paketi](../../docs/yerel-uygulama-paketi.md) (K-454),
[masaüstü ve taşıma tablosu](../../docs/platform-ve-tasima-destegi.md) (K-455).

Korpus vakaları `dogfood/korpus-v1.tsv` içindedir. K-164 kataloğundaki
F001–F016 dil ve tanı sürtünmeleriyle örtüşen madde yoktur.
