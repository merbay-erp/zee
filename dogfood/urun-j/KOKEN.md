# ürün J ürün kökeni — K-448

Harici ürün: sunucuları uzaktan izleyen, bütünüyle zee ile yazılan özel ürün.
Web uygulaması, JSON-RPC konuşan makine uç noktası ve HTTPS ile bağlanan
küçük bir ajandan oluşur.

Ürün henüz sürüm denetiminde değildir; bu yüzden harici commit kimliği
yoktur. `docs/dogfood-projeleri-v1.tsv` içindeki `koken_commit`, aynanın
üzerine kurulduğu dil commit'idir (`00f72efb`, 10 Aralık 2026). Ürün kaynağı
bu tarihte okundu; kaynak dosyaların SHA-256 değerleri:

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| `ajan/protokol.dil` | `ca13fbc1b957a7cc698c3fbe8c371dff6269d59f02accb5e5e0f1881d32d217e` | `korpus/j002-json-alan-elle.dil`, `korpus/j002-json-alan.dil` |
| `ajan/ana.dil` | `5d24283c4d11edcc31adc24353913c4012dbf9fb56f13153e317b0d60cf8166d` | RFC-0049 gereksinimleri |
| `kaynak/api.dil` | `85bf1c3230eadd32b6c828dc2a76ec152fe796b5d69332961e8a56fceef7aa30` | RFC-0049 gereksinimleri |
| `kaynak/api_deposu.dil` | `c2c018e4b0278bdd7861d5ca99025e8256c380cff5520d6060bbfb159a84cac7` | RFC-0049 gereksinimleri |

Aynadaki dosyalar hermetik küçültmedir: ürün adı, alan adı, araç adları,
sunucu adresi ve müşteri bilgisi taşınmaz (ADR-087).

## K-459 — ikili çerçeve (F007)

Ürün 12 Aralık 2026'da sürüm denetimindedir; kaynak
`fcc4a482e0a09c7360f2892099d9ab7948f2e928` commit'inde okundu. `koken_commit`
alanı değişmedi (ayna yine aynı taban üzerindedir).

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| aktarım denetimi kaynağı | `5c27264ff19b1d8e8580a2dcb3cdc82ca10f926dea0894cd7a4e83abea410847` | `korpus/j007-cerceve-onaltilik-elle.dil`, `korpus/j007-cerceve-onaltilik.dil` |
| paket yardımcıları kaynağı (hane değeri) | `978195949392a010d911acbd154cdf06cd16d3f96b656208839f157a750d9f50` | `korpus/j007-cerceve-onaltilik-elle.dil` |

Ürün çerçevesi 32 baytlık, alanları büyük uçlu bir üst bilgi ve yük taşır.
Aynadaki üst bilgi yer tutucudur: sihirli değer, alan adları ve hata kodları
ürününkiler değildir. Ürünün makine okunur vektörleri alan değerlerini taşır;
Dilim B (alan okuma) aynı iki kaynağın alan okuma işlemlerinden küçültüldü:
`korpus/j008-ustbilgi-alanlari.dil`. Dilim C (çerçeve kurma) paket
yardımcıları kaynağının alan ekleme işlemlerinden küçültüldü:
`korpus/j009-cerceve-kurma.dil`; çıktısı j008'in okuduğu çerçeveyle aynıdır.
Gerçek vektörlerin koşusu ürün deposunda yapılır; açık depoya girmez.

## K-460 — anahtar kurulumu (F008)

Ürün kaynağı 12 Aralık 2026'da `577f209782a10ea90b4abfeb10b2a54dac331e41`
commit'inde okundu.

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| referans uç iskeleti | `5cf2aca724e790f2179dce3d3d1bd826bd4e934ccdadc73714d161772102dd4f` | `korpus/j010-taahhut.dil`, `korpus/j011-kurulum-rastgelesi.dil`, `korpus/j012-oturum-sirri.dil`, `korpus/j013-anahtar-kurulumu.dil`, `korpus/j014-cerceve-muhru.dil` |
| sabit vektör dosyası | `f88800c1fad661c7e3eaaca90bd0c84f964a937bd330287075f9c907c5434919` | ürün deposunda koşar |

İskelet, bugünkü dille yazılamayan altı ilkeli ve sır değerini kullanılacakları
yerde boylarıyla işaretler; ilkel çıktıları o güne dek işlem girdisidir.
Aynadaki etiket, anahtar ve rastgele değer yer tutucudur; ürünün etiket
dizgileri ve vektörleri açık depoya girmez. RFC-0051 Dilim A'nın ilk parçası
(özet ve karşılaştırma) taahhüt adımından küçültüldü.

## K-462 — hata kararı (F009)

Ürün kaynağı 12 Aralık 2026'da `27aac4f58cf6e223a6ce4a5b25a5e6f951960ca2`
commit'inde okundu ([RFC-0052](../../rfcs/0052-hata-siniflari.md) "Ürün J"
bölümleri).

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| karar iskeleti | `188e2e434d696d685d54564a5a9bd1f6f9080ac1f0bf2bed081bc082f91b6ad2` | `korpus/j015-hata-sinifi-karari.dil` |
| iskelet giriş dosyası | `17749373ea262a1c5a46c22c7009f22cede960ec7e14240d3964db3f4cb2133b` | aynada yok |
| iskelet proje bildirimi | `3b7836e85f126b88b0173f7bace98061402e1f8affdb7ba175eaa5a70a94ed7a` | aynada yok |

`korpus/j015-hata-sinifi-karari.dil` ürün dosyasından küçültülmedi: karar
tablosunun dile düşen satırlarından (kalıcı, güvenlik, belirsiz) yazıldı ve
hataları ağ olmadan üretir. İskelet `hatanın sınıfı` çıkmadan yazıldığından
`tür` değerlerini tek tek sayar; ürün onu yeni sürüme kadar değiştirmiyor.

## K-376 UDP eki — datagram sınırı (ürün J F010)

14 Aralık 2026'da okunan harici kaynak
`cd23998e53ca088c38d580a659d6486eee80fd47`. Ayna tabanı değişmedi.

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| Adlı TCP devri kullanan hizmetin giriş kaynağı | `05959162defe67bd153420dd8871a1cbc46f50f59e2a27accb34ca47f2f51eda` | [datagram/ana.dil](datagram/ana.dil) |
| Paket yardımcıları | `978195949392a010d911acbd154cdf06cd16d3f96b656208839f157a750d9f50` | J008 üst bilgi ve yük uzunluğu |
| Ürünün çalışma ve eksik yetenekler kaydı | `79a631252c9e771f1c9b6b4b5c267cb2f8434230e26b5419c88b062e2240503f` | UDP taşıma gereksinimi |

Ürün bugün adla devralınan TCP/TLS akışını kullanır. Ürünün ikinci
taşıma profili için UDP ve DTLS gereksinimi kayıtlıdır. İşletim sistemi
tarafındaki ADR096 ve ADR103 ayrı UDP devrini ve doğrulanmamış gönderene
en çok üç kat yanıt bütçesini tanımlar. Küçültme, mevcut girişin adla
devrini ve J008'in yer tutucu çerçevesini tek UDP paketinde birleştirir.
Yankı yalnız yerel sınamada kullanılır. Ürün adı, protokol sabitleri ve
müşteri verileri aktarılmadı. K-164 kataloğundaki sıra erişimi F010 ile
aynı sorun değildir. Ürün deposunda UDP veya DTLS kabulü bekleniyor.

Kurulu rc.4 aynı projeyi `P018` ile, tek başına `ana.dil` kaynağını
`S036` ile reddetti. Yeni bildirim ve blok [RFC-0054](../../rfcs/0054-adli-udp-datagramlari.md)
ile denetlendi. Gerçek yerel soketler iki kaynaktan gelen yüklerin
sınırlarını ve yalnız gönderene tek yanıtı doğrular.
