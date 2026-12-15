# Masaüstü yetenekleri ve taşıma profilleri (K-455)

Bu sayfa 1.0.0 hazırlığındaki desteği anlatır. "Yok" yazan işlev için Zee'de
çağrılabilir kalıp, yetkinlik ya da izin isteği bulunmaz.

## Masaüstü, medya ve oturum

| İşlev | Linux | macOS | Windows | İzin modeli | Asgari sürüm |
|---|---|---|---|---|---|
| Ekran yakalama, çoklu ekran | yok | yok | yok | — | — |
| Klavye ve fare girdisi okuma ya da üretme | yok | yok | yok | — | — |
| Ses yakalama ve çalma | yok | yok | yok | — | — |
| Kamera, gerçek zamanlı görüntü ve ses | yok | yok | yok | — | — |
| Masaüstü oturumu ve boşta kalma süresi | yok | yok | yok | — | — |

Zee işletim sisteminden bu izinleri istemez; bu nedenle izin reddinin ya da geri
çekilmesinin Zee'de sonucu da yoktur. Bu işleri yapan ürün ayrı bir yerel
bileşen kullanır ve iznini kendisi yönetir. Destek eklenirse ekran, ses ve girdi
ayrı yetkinlikler olur; önce RFC ve tehdit modeli gerekir.

`donanım` yetkinliği sensör ve ışık adaptörüdür; masaüstü girdisi vermez.

### Çalışma zamanının asgari sürümü

Proje sahibi 15 Aralık 2026'da [K-502](urunlesme-p29-cihaz-kabul.md) ile
`v1.0.0` için Ubuntu 24.04 x86_64 ve macOS 15 arm64 asgari hedeflerini
onayladı. Windows için K-496'da seçilen masaüstü istemcisi geçerli.
Bu hedefler sürüm ailelerini belirtir. Denemeler yalnız aşağıda belirtilen
ortamları kapsar. Kararlı paketlerin kabulü ayrıca yapılacak.

| Asgari hedef | Doğrulanan kapsam | Açık kalan |
|---|---|---|
| Ubuntu 24.04 x86_64 | İmzalı rc.5 [24.04.5 sanal makinesinde](urunlesme-p29-ubuntu-20261215.json) geçti. rc.5 ve 1.0.0 beta, Ubuntu 24.04 CI ortamında geçti. | Kararlı paketin kabulü. Diğer dağıtımlar ve en düşük çekirdek sürümü için taahhüt yok. |
| macOS 15 arm64 | rc.5 ve 1.0.0 beta, macOS 15.8.3 üzerinde CI'da geçti. İmzalı rc.5 fiziksel Mac'te 26.6.2 üzerinde de çalıştı. | Kararlı paketin kabulü. İkili başlığındaki 11.0 hedefi macOS 11'de çalışmayı kanıtlamaz. |
| Windows 10 22H2 x64 masaüstü | Proje sahibi [19045.2006 sanal makinesindeki rc.5 denemesini](urunlesme-p29-cihaz-kabul.md) kabul etti. İmzalı ikililer, düzeltilmiş kurucu ve geçici `RemoteSigned` ilkesiyle kurulum, CLI, LSP ve kaldırma geçti. Beta tatbikatı Windows Server 2025'te geçti. | Kararlı paketin kabulü. |

[K-494](kararli-v1-kanitlari.md) ile fiziksel Windows denemesi yalnız
kararlı `v1.0.0` için isteğe bağlıdır. Paketlerin [derleme ve bağımlılık
sınırları](derleme-ve-bagimliliklar.md) ayrıca geçerlidir.

## Taşıma profilleri

| Profil | Protokol | Karşı tarafın doğrulanması | İstemci kimliği |
|---|---|---|---|
| Giden HTTP istemcisi | HTTPS; `http://` yalnız bildirilen hedefe | zincir ve sunucu adı zorunlu; tek loopback hedefe test kökü eklenebilir (K-450) | başlıkta gizli değer |
| Web sunucusu | HTTP; HTTPS'i önündeki ters vekil sonlandırır | vekil profiline bağlı | oturum, Bearer ya da uygulama parolası |
| Adlı dinleyici | TCP, doğrudan TLS ya da STARTTLS; TLS 1.2 ve 1.3 | sunucu kendi sertifikasını sunar | uygulama protokolünde |
| Giden TCP | TCP, STARTTLS; TLS 1.2 ve 1.3 | sonuç `doğrulandı` alanında raporlanır, hata bağlantıyı **kesmez**; kararı program verir | uygulama protokolünde |
| E-posta gönderimi | SMTPS ya da zorunlu STARTTLS; en az TLS 1.2 | zincir ve sunucu adı zorunlu; düz metin yalnız loopback | SMTP AUTH |
| PostgreSQL | `sslmode=require`, en az TLS 1.2; `disable` yalnız loopback | yalnız bildirilen kök ve sunucu adı | veritabanı parolası |

Sözleşmeler: [spec/12](../spec/12-web-guvenlik-profili.md),
[spec/23](../spec/23-yetkinlik-ve-outbound-guvenligi.md),
[spec/25](../spec/25-postgresql-veri-erisimi.md).

### Karşılıklı TLS, WSS ve yamux

| Protokol | Durum |
|---|---|
| Karşılıklı TLS (istemci sertifikası) | Hiçbir profil desteklemez. Dinleyici sertifika istemez, istemciler sunmaz. |
| WebSocket (`ws`, `wss`) | Yok |
| yamux | Yok |
| Bu protokolleri kullanan eski istemcilerle uyumluluk | **Doğrulanmadı.** Test vektörü yoktur. |

İstemci sertifikası gereken yerde doğrulamayı ters vekil yapabilir. Vekilin Zee'ye
ilettiği başlık kendi başına kimlik kanıtı değildir. Uygulamaya yalnız vekil
erişebilmelidir.

Davranış kanıtı: `ag_baglantisi_tls_testi`, `giden_baglanti_surec_testi`,
`http_test_koku_testi`, `smtp_mime_testi` ve `postgresql_testi`.
