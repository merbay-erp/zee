# Zee dil referansı (1.4.0-dev)

<!-- `python3 scripts/dil-referansi.py --yaz` üretir. Elle değiştirme. -->

Yapay zekâ araçlarına tek parça bağlam olarak verilmek içindir. Normatif kaynak
`spec/` klasörüdür; bu sayfa ondan bağımsız kural koymaz. Aynı içerik JSON olarak
[zee-dil-referansi.json](zee-dil-referansi.json) dosyasındadır.

## Temel kurallar

- Cümlenin türünü son kelimesi belirler: `"Merhaba" yaz`, `yaş 10 olsun`.
- Parantez, noktalı virgül ve sembolik işleç yoktur; işlemler kelimeyle yazılır.
- Bloklar 4 boşluk girintiyle kurulur; sekme hatadır (S003).
- Yorum `#` ile başlar. Metin sabiti çift tırnaktadır.
- Ondalık ayırıcı virgüldür: `3,14`. Liste ayracı virgül ve boşluktur: `3, 14 listesi`.
- Ad, hâl eki alarak kullanılır: `sayı` için `sayıyı`, `sayının`, `sayıya`. Kök kapsamdaki adla eşleşir.
- Türler: TamSayı, Ondalık, Metin, Mantıksal, Tarih, Saat, Süre, Hata, Baytlar ve `yapı` türleri; `T listesi`, `T sözlüğü`, `T seçeneği`, `T sonucu`. Tür ilk değerden çıkar ve değişmez.
- Beklenen hata değerdir: `... dene` Sonuç üretir; `değeri` yalnız `başarılıysa`, `hatası` yalnız `başarısızsa` dalında okunur (T036).
- Projede dış dünya `proje.dil` yetkinliği ister: `dosya-okuma`, `dosya-yazma`, `ağ`, `veritabanı`, `kriptografi` gibi. `ağ` ayrıca `ağ_hedefleri` listesi ister. Tek dosyada dış ağ kapalıdır; `--izin ağ` açar (T054).
- Emin olmadığın kalıbı uydurma: `dil denetle --json <dosya>` ile doğrula ve tanının önerisini uygula.

## Kalıplar

- **yaz**: Cümleyi bitirir: değeri ekrana (ya da `X dosyasına`) yazar. `"Merhaba" ile isim yaz`
- **olsun**: Ad tanımlar ya da var olan ada atar; tür ilk değerden çıkar ve sonra değişmez. `yaş 10 olsun`
- **ise**: Koşul dalı açar; koşul yüklem-sonludur (`...se/...sa`). `yaş 8 veya daha büyükse`
- **değilse**: Bir `... ise` bloğunun aksi dalı; `değilse <koşul>` ile zincirlenir. `değilse tahmin gizliden büyükse`
- **tekrarla**: Döngü açar: `10 kez tekrarla` ya da `bildi doğru olana kadar tekrarla`.
- **için**: İki iş görür: `her sayı için` (gezinme) ve `4 için karesini hesapla` (işlem çağrısı).
- **sürece**: Koşullu döngü: `sayaç 0 dan büyük olduğu sürece`.
- **sor**: Kullanıcıya sorar; cevap `yanıt` adına gelir. `"Adın ne?" diye sor`
- **yanıt**: Son `diye sor` cevabı. Sayı gerekiyorsa: `yanıtın sayısı`.
- **ile**: Değerleri birleştirir: metinde ekleme, aritmetik kalıpta ilk terim, çağrıda ayraç.
- **işlem**: İşlem tanımı açar; başlangıç parametresi `... al`dır. Birim/paket sözleşmesinde `... <Tür> olarak al` ve ardından `<Tür> döndürür` ya da `değer döndürmez` yazılır; değer `... döndür` ile çıkar. `işlem karesini hesapla`
- **eylem**: HTTP protokolünden bağımsız, açık imzalı uygulama iş kuralı ve transaction sınırı tanımlar. Web, CLI ya da görevden aynı biçimde çağrılır. `eylem notu kaydet`
- **al**: İşlem parametresi bildirir. Başlangıç: `sayıyı al`; açık API: `sayıyı Ondalık olarak al`.
- **döndür**: İşlemden değer döndürür. `yok döndür` Seçenek, `"..." hatasını döndür` Sonuç üretir. Yapılandırılmış biçim: `"KOD" kodlu "mesaj" hatasını döndür`.
- **kodlu**: Kararlı etiketli Hata üretir. Kod A-Z ile başlar; A-Z, 0-9 ve `_` kullanır. `"DOSYA_YOK" kodlu "Dosya bulunamadı" hatasını döndür`
- **nedeniyle**: Yeni bir Hata'yı başka bir Hata ile sararak neden zinciri kurar.
- **verisiyle**: Hata'ya Metin sözlüğü biçiminde makinece okunabilir bağlam ekler.
- **kodu**: Hata'nın kararlı etiketini verir; `göre` ile eşlenebilir. `hatanın kodu`
- **sınıfı**: Hata'nın karar sınıfını verir: `geçici`, `kalıcı`, `sınır`, `güvenlik`, `kapanış` ya da `belirsiz` (programın kendi hatası). `hatanın sınıfı`
- **yapı**: Alanları türleriyle bildirilen kayıt türü tanımlar; `yeni <Ad>` ile kurulur.
- **yeni**: Bir yapıdan değer oluşturur. `ayşe yeni Öğrenci olsun`
- **test**: Test bloğu açar; `dil dene` (ve playground) koşar. Doğrulama: `... olmalı`.
- **olmalı**: Test doğrulaması: `kare 16 ya eşit olmalı`. Tutmazsa D001 beklenen/bulunanı gösterir.
- **ekle**: Listeye öğe ekler ya da dosya sonuna satır ekler. `sayılara 5 ekle`
- **artır**: Sayıyı yerinde artırır. `toplamı notla artır`
- **azalt**: Sayıyı yerinde azaltır. `sayacı 1 azalt`
- **böl**: Bölme cümlesi: `ortalamayı toplamı adede böl`.
- **göre**: Desen eşleştirme açar; kollar `"kare" ise`, varsayılan `değilse`.
- **dene**: Başarabilir işi Sonuç'a çevirir: `dosyasını okumayı dene`, `sayısını almayı dene`.
- **varsa**: Seçenek sorgusu; bu dalda `değeri` erişimi güvenlidir (T036 daraltması).
- **başarılıysa**: Sonuç sorgusu; bu dalda `değeri` güvenlidir, `değilse` dalında `hatası`.
- **yok**: Değerin yokluğu (Seçenek). Koleksiyon boşluğu ayrıdır: `boşsa`.
- **kullan**: Kaynak bağlar: `hesap_araclari birimini kullan` aynı klasördeki dosyayı, `grafik paketini kullan` proje bağımlılığını alır (RFC-0009).
- **bitir**: `programı bitir` — programı o noktada sonlandırır.
- **bekle**: `yarım saniye bekle` ya da eşzamanlı bloktan sonra `hepsini bekle`.
- **listesi**: Liste sabiti: `3, 7, 1, 9 listesi`. Virgülden sonra boşluk liste ayracıdır.
- **sil**: Listeden ilk eşleşen öğeyi ya da sözlükten anahtarı siler; yoksa sessizdir. `sayılardan 5 i sil`
- **yönlendir**: Web: tarayıcıyı başka adrese gönderir (303). `"/liste" adresine yönlendir`
- **çerezine**: Web: yanıtla Set-Cookie gönderir; okumak için rota içinde `çerezler` sözlüğü hazırdır. `"oturum" çerezine kimlik yaz`
- **herkese**: Durum değiştiren rotanın açık erişim politikasıdır; CSRF yine zorunludur. `herkese açık`
- **önbelleklenebilir**: GET/HEAD rotasının açık politikası: oturum/CSRF/çerez kullanmayan 200 yanıtı paylaşılan önbelleğe `public, max-age=0, s-maxage=N` ile açar; Set-Cookie'li yanıt `no-store` kalır. `herkese açık önbelleklenebilir 300 saniye`
- **makine**: POST rotasının açık politikası: CSRF/Origin istemeyen makine ucu (ör. Outlook autodiscover). Oturum, çerez ve CSRF belirteci derlemede yasaktır (T061), yanıt Set-Cookie taşımaz; gövde yalnız XML/JSON, en çok 8 KiB. `makine anahtarı gerekli` aynı ucu Bearer kimliğiyle korur. `herkese açık makine uç noktası`
- **oturum**: Kimliği doğrulanmış kullanıcı isteyen rota politikasıdır. `kullanıcı ile web oturumlarını iptal etmeyi dene` aynı kullanıcının bekleyen eski girişlerini de reddeder. Geçerli oturumu döndürmek için ardından `oturuma al` kullanılır. `oturum gerekli`
- **yetkisi**: Sunucu tarafı rozet denetimi yapan rota politikasıdır. `"yönetici" yetkisi gerekli`
- **istemci**: Handler için oran sınırıyla aynı trusted IP metni. `ip istemci adresi olsun`
- **birincil**: Açılış işinin sahibi mi: tek süreçte ve çok işçi grubunun ilk birincil işçisinde doğru, ikincil/yeniden başlatılan işçide yanlış. `açılış_sahibi birincil süreç olsun`
- **belirteci**: Form için sunucu oturumuna bağlı CSRF değeri üretir. `csrf csrf belirteci olsun`
- **doğrulanıyorsa**: Parolayı Argon2id veya maliyeti 4–14 olan legacy bcrypt özetiyle doğrular; düz parola karşılaştırması yapmaz. `verilen özet ile doğrulanıyorsa`
- **rolüyle**: Başarılı girişte yeni, döndürülmüş sunucu oturumu açar. `"Zeynep" kullanıcısını "yönetici" rolüyle oturuma al`
- **HTTP**: Native HTTPS GET/POST: başlık ve gövdeyle, süre milisaniye; Metin sözlüğü Sonucu. `sonuç adres "POST" başlıklar gövde 5000 ile HTTP isteğini dene olsun`
- **JSON**: HTTP JSON alanları kanonik JSON metni olarak Metin sözlüğü Sonucu’nda döner; bool true ile metin true ayrıdır. `sonuç metin HTTP JSON sözlüğünü okumayı dene olsun`
- **ortam**: Yalnız ana projenin http_gizli_değişkenleri listesinde izinli adı okur; iz kaydında kapalıdır. `sonuç "TURNSTILE_SECRET" gizli ortam değerini okumayı dene olsun`
- **isteğini**: HTTP istek adaptörünün başarısızlığı Sonuç olur; yeni çağrı eylem transaction’ında kapalıdır.
- **sözlüğünü**: HTTP JSON nesnesini sınırlı, kanonik değerli Metin sözlüğü Sonucu olarak okur.
- **argon2**: Parolanın Argon2id PHC özetini üretir (kriptografi yetkinliği); düz parola saklanmaz. `özet parolanın argon2 özeti olsun`
- **totp**: 160 bit Base32 TOTP gizli anahtarı üretir; otpauth bağlantısında kullanılır. `gizli yeni totp anahtarı olsun`
- **adımını**: Doğrulanan TOTP kodunun 30 saniyelik zaman adımını TamSayı Sonucu olarak verir; son kabul edilen adımdan büyük değilse kod yeniden kullanılmıştır. `giriş kod gizli anahtarıyla totp adımını almayı dene olsun`
- **anahtarıyla**: RFC 6238 TOTP kodunu adaptörün saatiyle ±30 saniye penceresinde doğrular. `kod gizli anahtarıyla doğrulanıyorsa`
- **göndermeyi**: SMTP ile düz metin e-posta gönderir (ağ yetkinliği + `e_posta_bağlantı_değişkeni`); geri alınamaz, eylem içinde kullanılmaz. `sonuç alıcı konu gövde ile ileti göndermeyi dene olsun`
- **ekli**: SMTP MIME e-posta: Metin alıcı/konu/gövde/HTML/yanıt-adresi/bağlantı ve Metin yol listesi. Boş bağlantı proje ortam ayarını kullanır; ekler için dosya-okuma gerekir. Geri alınamaz; eylem ve iz kaydı kapalıdır. `sonuç alıcı konu düz html yanıt ekler bağlantı ile ekli ileti göndermeyi dene olsun`
- **görünüm**: `<ad> görünüm olsun` + girintili HTML ağacı: her satır `etiket öznitelik değer …`, `"sabit"`, `metin ifade` (kaçışlı) ya da `ham ifade` (kaçışsız); sonuç Metin. `form_html görünüm olsun form method "post" action adres input type "email" name "eposta" value eposta`
- **üzerinden**: E-postayı ortam değişkeni yerine verilen SMTP bağlantı metniyle gönderir (panelden ayarlanan SMTP); ağ hedefi denetimi aynen uygulanır. `sonuç alıcı konu gövde ile bağlantı üzerinden ileti göndermeyi dene olsun`
- **rotalarını**: Birimin üst düzey rotalarını bu satırın yerine, kendi sırasıyla ana programa katar (rota birimleri; büyük ana.dil'i bölmek için). Birimin tanımları da alınır. `panel_guvenlik rotalarını kullan`
- **parolası**: RFC-0047: `yeni uygulama parolası` — cihaz başına uygulama parolası (kriptografi + `uygulama_parolası_anahtarları`); `{görünen, önek, özet}` sözlüğü. `görünen` yalnız bir kez gösterilir, depoya önek ve özet yazılır. Yalnız oturumlu, durum değiştiren rotada ya da rota dışı kodda üretilir (T063); IO izi kaydı açıkken üretilmez. `parola yeni uygulama parolası olsun`
- **şifrelenmişi**: Gizli değeri XChaCha20-Poly1305 ile şifreler (kriptografi yetkinliği + `gizli_anahtar_değişkeni`); çıktı `zee1:` metnidir, veritabanında saklanabilir. `sifreli parolanın gizli şifrelenmişi olsun`
- **çözmeyi**: `zee1:` metnini gizli anahtarla çözer; anahtar farklı ya da veri bozuksa başarısız Sonuç. `sonuç sifreli gizli çözmeyi dene olsun`
- **yanıtını**: Tek MX sorgusunun sonucunu alır (`dns` yetkinliği). Başarıda yanıtın durumu (`var`, `kayıt_yok`, `alan_yok`), doğrulaması (Mantıksal), kanonik_adı ve kayıtları okunabilir. Geçici hata C033. `sonuç "ornek.test" için MX yanıtını almayı dene olsun`
- **sorgulamayı**: Bildirilmiş loopback çözücüye DNS sorgusu (`dns` yetkinliği, `dns_çözücü`, `dns_dnssec`): MX, TXT, TLSA ya da adres (A + AAAA) → kayıt başına satırlı Metin sözlük listesi Sonucu (`ad`, `ttl`, `doğrulanmış` + türe özgü alanlar). Kayıt/alan yoksa boş liste; geçici hata C033 `tür` verisiyle. `kayıtlar "ornek.test" için MX kayıtlarını sorgulamayı dene olsun`
- **kurumsal**: Alan adının RFC 7489 kurumsal alanı (DMARC hizalaması): proje `kamu_son_ekleri` listesi + bir etiket, küçük harfli; ad geçersizse ya da kamu son ekinin kendisiyse boş Metin. `dns` yetkinliği; liste exact SHA-256 ile açılışta yüklenir. `kök gönderen_alanı alanının kurumsal alanı olsun`
- **datagram**: Adla devralınan UDP dinleyicisinde her paket için ayrı bir görev başlatır. `datagram` tam Baytlar yüküdür. `bağlantı` sözlüğü gönderen adres ve kapısını taşır. Yalnız gönderene tek bir ham bayt yanıtı yazılabilir. `"medya_v4" dinleyicisinde datagram geldiğinde`
- **dinleyicisinde**: Adlı dinleyiciden (proje.dil `dinleyiciler`, systemd soket devri) kabul edilen her bağlantı için bloğu taze ortamda koşar; blok `bağlantı` Sözlüğünü (dinleyici, uzak_adres, uzak_kapı, yerel_kapı) görür. `ağ-dinleyici` yetkinliği ister. `"smtp_v4" dinleyicisinde bağlantı geldiğinde`
- **bağlantıdan**: O anki bağlantıdan CRLF ile biten tek satırı okur → Metin Sonucu; çıplak CR/LF, uzun satır, kodlama, zaman aşımı, kapanma ve kapanış C030 Hata verisinde `tür` ile ayrılır. `komut bağlantıdan satır okumayı dene olsun`
- **bağlantıda**: STARTTLS: ara bellekte bekleyen düz metin yoksa o anki bağlantıyı TLS'e yükseltir → Metin Sonucu (sürüm ve şifre takımı); aynı pakette gelen komut varsa bağlantı kapanır (`tür=tls`). Önce protokolün hazır satırını yaz. `sonuç bağlantıda TLS başlatmayı dene olsun`
- **bloğunu**: SMTP DATA gövdesini (nokta doldurma çözülür, yalnız birebir CRLF.CRLF biter) belleğe almadan `0600` geçici dosyaya akıtır → Sözlük Sonucu (`yol`, `sha256`, `bayt`); çıplak CR/LF `satır_sonu`, sınır `boyut_aşımı` (blok sonlandırıcıya kadar tüketilir, dosya silinir). `ileti bağlantıdan nokta bloğunu dosyaya almayı dene olsun`
- **ham**: Bağlantıda tam sayıda bayt okur. Dosyada 1 MiB'a kadar pencere okur ve dosya sonunda kalan baytları verir. İkisi de Sonuç<Baytlar> döndürür. `okuma bağlantıdan 5 baytı ham okumayı dene olsun` `okuma yol dosyasının 0 baytından 5 baytını ham okumayı dene olsun`
- **baytı**: `bağlantıdan n baytı ham okumayı dene` tam n baytı bellekte Baytlar olarak verir. Dosyaya alma biçimi IMAP literal'inin tam n baytını geçici dosyaya akıtır → Sözlük Sonucu (`yol`, `sha256`, `bayt`); n `bağlantı_blok_sınırı`nı aşarsa hiç bayt okunmadan `boyut_aşımı`. `ek bağlantıdan uzunluk baytı dosyaya almayı dene olsun`
- **parçasını**: O anki bağlantıya satır sonu EKLEMEDEN yazar (ör. IMAP `+ `); CR/LF/NUL reddedilir, satır sonunu yalnız `satırını yaz` üretir. Cümle biçiminde hata görevi bitirir, `… yazmayı dene` Sonuç verir. `bağlantıya "+ " parçasını yaz`
- **satırlarıyla**: Dosyayı RFC 2045 base64 satırları olarak (76 karakter + CRLF, son satır dahil) belleğe almadan bağlantıya akıtır → TamSayı Sonucu (yazılan bayt = e + 2·⌈e/76⌉, e = 4·⌈b/3⌉); `dosya-okuma`/`veri-okuma` ister. Aralıklı biçim `satırlarının K baytından N baytını` kodlanmış çıktıda konumlanır (IMAP `BODY[n]<K.N>`). Aynı satırlar `… satırlarıyla "<hedef>" dosyasına eklemeyi dene` ile hedef dosyanın sonuna akar (K-408; `dosya-yazma`/`veri-yazma`, kaynak ve hedef ≤ 32 MiB, spec/08 atomik ekleme). `n yol dosyasını base64 satırlarıyla bağlantıya aktarmayı dene olsun`
- **aktarmayı**: Dosyayı belleğe almadan bağlantıya akıtır → TamSayı Sonucu (kuyruğa alınan bayt); `dosya-okuma` da ister, `bağlantı_blok_sınırı`nı aşan dosya `boyut_aşımı`. `sonuç bağlantıya yol dosyasını aktarmayı dene olsun`
- **öğesi**: Listede 1 tabanlı sıra ile öğenin kopyası (RFC-0029); sıra tek ad ya da TamSayı sabitidir, aralık dışı C031. Olmayabilecek öğe için `… öğesini almayı dene` → Sonuç (`SIRA_DISI`). `harf harflerin sıra. öğesi olsun`
- **bağlanmayı**: Giden TCP: `ağ` + proje.dil `ağ_hedefleri` içindeki `tcp://<konak>:<kapı>` ya da `tcp://*:25` (yalnız public IP) hedefine bağlanır → Sözlük Sonucu (`uzak_adres`, `uzak_kapı`, `yerel_kapı`); ad bir kez çözülür, bağlantı denetlenen IP'ye açılır. Başarıda görevin bağlantısı olur ve satır/parça/blok kalıpları onun üzerinde çalışır. Ret `tür`: hedef_yasak, çözülemedi, bağlanamadı, zaman_aşımı, zaten_bağlı, sınır, geçersiz. `sonuç "mx1.alici.ornek:25" adresine bağlanmayı dene olsun`
- **istemcisi**: Giden bağlantıda istemci STARTTLS → Sözlük Sonucu (`doğrulandı` evet/hayır, `doğrulama_hatası`, `sürüm`, `takım`, `sunucu_adı`, `sertifika_sha256`, `spki_sha256`, `zincir_sha256`, `zincir_spki_sha256`, `dane_ta_sha256`, `dane_ta_spki_sha256`). DANE-TA alanlarında yalnız bu ad için sertifika yolu doğrulanan çapa adayları bulunur. DNSSEC ve TLSA eşleşmesi ayrıca denetlenir. PKIX hatası el sıkışmayı durdurmaz ama açıkça raporlanır (DANE/fırsatçı TLS); MTA-STS `enforce` için `doğrulandı` denetlenmeli. `tls bağlantıda TLS istemcisi başlatmayı dene "mx1.alici.ornek" ile olsun`
- **bağlantıya**: O anki bağlantıya bir satır yazar; CRLF'yi çalışma zamanı ekler, CR/LF/NUL içeren metin reddedilir. Cümle biçiminde hata bağlantı görevini C030 ile bitirir, `... yazmayı dene` Sonuç verir. `bağlantıya "220 hazır" satırını yaz`
- **türünde**: Dosya yanıtının kayıtlı içerik türü (application/pdf, image/png, text/csv, application/zip, OOXML, application/xml, application/x-apple-aspen-config, application/octet-stream …); kayıtta olmayan tür C013 Sonucu. K-406 metin yanıtında (`metnini … türünde gönder`) yalnız metin satırları, başka tür S037. `sonuç yol dosyasını "application/pdf" türünde "fatura.pdf" adıyla ek olarak göndermeyi dene olsun`
- **metnini**: K-406: bellekteki metni kayıtlı metin türüyle (text/plain, text/csv, text/calendar, text/vcard, application/xml, doğrulanan application/json) 200 yanıtı olarak gönderir; nosniff + no-store + sandbox CSP, ek (attachment) yok, gövde bayt bayt aynı. RFC-0047: `… türünde <durum> durumuyla gönder` durumu kapalı kümeden seçer (200, 201, 207, 400, 403, 404, 409, 412, 415). Rotayı bitirir; başka tür ya da durum S037. `xml metnini "application/xml" türünde 207 durumuyla gönder`
- **adıyla**: Dosya yanıtında tarayıcıya önerilen ad; çalışma zamanı `Content-Disposition: attachment` + RFC 6266 `filename*` kurar, CR/LF, tırnak, yol ve yön karakterli ad C013. `sonuç yol dosyasını "text/csv" türünde "kişiler.csv" adıyla ek olarak göndermeyi dene olsun`
- **onaltılık**: Dosyanın ilk 1–64 baytını küçük harf onaltılık Metin Sonucu olarak okur (dosya-okuma); içerik imzası denetimi içindir, dosya daha kısaysa olan kadar. `imza yol dosyasının ilk 8 baytını onaltılık okumayı dene olsun`
- **baytından**: Baytlar için: `paketin K baytından u16be okumayı dene` (alan) ya da `… N baytını okumayı dene` (dilim), yetkinliksiz. Dosyanın verilen bayt konumundan en çok 1 MiB'lık aralığını okur (dosya-okuma): `metin olarak` katı UTF-8 Metin, `base64` ikili içeriği base64 Metin olarak verir; dosya sonunda olan kadar. `bölüm yol dosyasının 0 baytından 65536 baytını metin olarak okumayı dene olsun`
- **base64**: Kodlama adı: aralıklı okumada ikili içeriği RFC 4648 base64 Metin olarak verir; `çözerek` kalıbında MIME base64'ü (CRLF/boşluk atlanır, dolgu zorunlu) baytlara çözer. `ek parça base64 çözerek yol dosyasına yazmayı dene olsun`
- **quoted_printable**: Kodlama adı: RFC 2045 quoted-printable gövdeyi baytlara çözer; yumuşak satır sonu birleşir, bozuk `=` dizisi C032 `kaçış`. Bellekte `gövdenin quoted_printable çözümünü [latin1|latin5|cp1254 olarak] almayı dene` → Sonuç<Metin> (CRLF ya da LF satır sonu); `metnin quoted_printable karşılığı` UTF-8 metni QP'ye kodlar. `ek parça quoted_printable çözerek yol dosyasına yazmayı dene olsun`
- **alanlarını**: JSON nesnesinin alanlarını Metin sözlüğü Sonucu olarak verir; her değer kanonik JSON metnidir ve aynı kalıpla yeniden okunur. Yetkinlik istemez; bozuk belge C016. `kök belgenin json alanlarını almayı dene olsun`
- **öğelerini**: JSON dizisinin öğelerini kanonik JSON metni listesi Sonucu olarak verir; yetkinlik istemez. `okuma düğümün json öğelerini almayı dene olsun`
- **türünü**: JSON değerinin türü: nesne, dizi, metin, sayı, mantıksal ya da boş (null). `tür düğümün json türünü almayı dene olsun`
- **ondalığını**: JSON sayısını kayıpsız Ondalık Sonucu yapar; tam sayı için `json tam sayısını`. `tutar düğümün json ondalığını almayı dene olsun`
- **url**: Metni tek URL sorgu ya da yol bileşeni olarak yüzde kodlar (RFC 3986); bütün bir adrese uygulanmaz. `kod aramanın url karşılığı olsun`
- **mime**: Satırlı MIME base64 gövdesi (CR/LF/boşluk/sekme atlanır, dolgu zorunlu): `gövdenin mime base64 çözümünü [latin1|latin5|cp1254 olarak] almayı dene` → Sonuç<Metin>; UTF-8 varsayılan ve katı, sonuç ≤ 16 MiB, bozuk girdi C032 (`tür`, `konum`); yetkinlik istemez. `düz gövdenin mime base64 çözümünü latin5 olarak almayı dene olsun`
- **çözerek**: Kodlanmış Metni (base64 ya da quoted_printable) çözüp dosyaya bayt-kesin yazar (dosya-yazma): `yazmayı dene` yeni dosya (var olan hedef ezilmez), `eklemeyi dene` sona ekler; sonuç `yol`/`sha256`/`bayt` sözlüğüdür. Bozuk kodlama C032. `ek parça base64 çözerek "ek.bin" dosyasına eklemeyi dene olsun`
- **özeti**: Metnin UTF-8 baytlarının SHA-256 özeti: 64 küçük harf onaltılık Metin; dosya özetiyle aynı biçim, yetkinlik istemez. `özet gövdenin sha256 özeti olsun`
- **utf8**: Metnin UTF-8 oktet sayısı (TamSayı): `uzunluğu` harf sayar, bu bayt sayar — SMTP/IMAP oktet sınırları için; yetkinlik istemez. `oktet satırın utf8 bayt sayısı olsun`
- **karşılığı**: Metnin UTF-8 baytlarının dolgulu RFC 4648 base64'ü (Metin, satır kırmadan); yetkinlik istemez. `kod alanın base64 karşılığı olsun`
- **çözümünü**: Tek satır base64'ü katı çözer → Sonuç<Metin>: dolgu zorunlu, boşluk/satır sonu yok, çıktı ≤ 1 MiB ve geçerli UTF-8; bozuk girdi C032 (`tür`, `konum`), mesaj girdiyi taşımaz. `düz kodun base64 çözümünü almayı dene olsun`
- **noktası**: `harfin kod noktası` tek harfin Unicode değeri (TamSayı; tek harf değilse C032 çalışma hatası); `sayının kod noktası harfini almayı dene` ters yön → Sonuç<Metin> (vekil ve 1114111 üstü C032). `nul 0 kod noktası harfini almayı dene olsun`
- **küçültmeyi**: Görseli azami kenara küçültüp .jpg/.png/.webp olarak yazar; büyütmez. `sonuç kaynak görselini hedef dosyasına 1600 piksele küçültmeyi dene olsun`
- **imzasını**: DKIM imzasını (`b=`) Zee'nin kanonikleştirdiği veri ve `p=` açık anahtarıyla doğrular (`kriptografi`): `rsa-sha256` (1024–4096 bit) ya da `ed25519-sha256`; veride satır sonu `\n` yazılır, imza girdisinde CRLF olur. Başarı `doğrulandı`/`algoritma`/`anahtar_biti` sözlüğü; `rsa-sha1`, kısa/uzun/iptal anahtar ve bozuk imza C034. İmzalamak için: `veri verisi için "<credential>" özel anahtarıyla "ed25519-sha256" olarak imzalamayı dene` (`dkim_anahtarları`; kâhin denetimi, C034). `sonuç b dkim imzasını veri verisi için p anahtarıyla a olarak doğrulamayı dene olsun`
- **gövdesinin**: DKIM gövde özeti (`bh=`): Zee'nin kanonikleştirdiği gövdenin SHA-256'sı, base64 (`kriptografi`). Satır sonunu `\n` yaz; özet CRLF baytları üzerinde alınır, gövdede CR varsa yürütme C034 ile durur. Boş simple gövde `"\n"`, boş relaxed gövde `""`dir. Büyük ya da ham CRLF ileti için dosyadan akışlı: `blok dosyasının <baş> baytından "relaxed" kipinde dkim gövde özetini almayı dene` (simple/relaxed, ≤ 32 MiB). `bh gövde gövdesinin dkim gövde özeti olsun`
- **baytlar**: `boş baytlar` 0 baytlık Baytlar değeridir (RFC-0050). Baytlar değişmez oktet dizisidir; `yaz` içeriği değil `<N bayt>` özetini gösterir, yetkinlik istemez. `paket boş baytlar olsun`
- **baytları**: `"0a ff" onaltılık baytları` derleme anında denetlenen Baytlar değişmezidir; `metnin utf8 baytları` metnin UTF-8 oktetlerini Baytlar olarak verir. `a ile b` iki Baytlar'ı birleştirir; `paketin sha256 baytları` ham baytların 32 baytlık SHA-256 özetidir. İki Baytlar'ın eşitliği sabit zamanlıdır. `paket "0a ff 00" onaltılık baytları olsun`
- **baytlarını**: `bağlantıya paket baytlarını yazmayı dene` ham bayt sayısını, `paket baytlarını yol dosyasına yazmayı dene` yeni dosyanın bilgilerini Sonuç ile verir. Metni katı çözer → Sonuç<Baytlar>: `kodun onaltılık baytlarını almayı dene` (çift hane, çiftler arası en çok tek boşluk) ya da `kodun base64 baytlarını almayı dene` (dolgulu, tek satır); bozuk girdi C032 (`tür`, `konum`), mesaj girdiyi taşımaz. Tamsayı için: `boyun u32be baytlarını almayı dene` büyük uçlu yazar; biçime sığmayan değer C032 `aralık` Sonucudur, kırpılmaz. `sonuç telin onaltılık baytlarını almayı dene olsun`
- **sır**: `32 rastgele sır` işletim sistemi üretecinden 1–255 baytlık Sır verir (kriptografi yetkinliği). Sır yazılamaz, listeye konamaz ve düşerken sıfırlanır (K-460).
- **sırrı**: `paketin sırrı` bir Baytlar'ın kopyasını Sır yapar (1–255 bayt). Kaynak Baytlar yerinde kalır ve sıfırlanmaz (K-460).
- **ifşa**: `anahtarın ifşa edilmiş baytları` Sır'ın içeriğini Baytlar olarak verir: tek bilinçli çıkış. Dönen değer artık korunmaz (K-460).
- **edilmiş**: `anahtarın ifşa edilmiş baytları` Sır'ın içeriğini Baytlar olarak verir: tek bilinçli çıkış (K-460).
- **x25519**: `özelin x25519 açık anahtarı` 32 baytlık açık anahtarı verir; `özel karşı_açık ile x25519 ortak sırrını almayı dene` → Sonuç<Sır> (RFC 7748). Zayıf açık anahtar C035 `tür: zayıf_anahtar`dır (K-460).
- **hkdf**: `girdi tuz bilgi ile 68 baytlık hkdf sırrını almayı dene` → Sonuç<Sır> (RFC 5869, SHA-256). Girdi Sır, tuz ve bilgi Baytlar; çıktı 1–255 bayt (K-460).
- **ortak**: `özel karşı_açık ile x25519 ortak sırrını almayı dene` iki ucun aynı değeri hesapladığı ortak sırrı verir → Sonuç<Sır> (K-460).
- **sırrını**: `... x25519 ortak sırrını almayı dene` ve `... baytlık hkdf sırrını almayı dene` Sonuç<Sır> verir; değer `başarılıysa` dalında alınır (K-460).
- **baytlık**: `türevin 0 baytından 32 baytlık sırrı` sırrın bir dilimini ayrı Sır olarak verir; `... 68 baytlık hkdf sırrını almayı dene` çıktı boyunu belirtir (K-460).
- **chacha20**: `anahtar nonce ek açık ile chacha20 mühürlemeyi dene` ve `anahtar nonce ek mühür ile chacha20 açmayı dene` → Sonuç<Baytlar> (RFC 8439 ChaCha20-Poly1305). Anahtar 32 baytlık Sır, nonce 12 bayt; aynı anahtarla aynı nonce iki kez kullanılmaz (K-460).
- **mühürlemeyi**: `anahtar nonce ek açık ile chacha20 mühürlemeyi dene` açık metni şifreler ve ek veriyle birlikte doğrulanır kılar; 16 baytlık etiket çıktının sonundadır (K-460).
- **açmayı**: `anahtar nonce ek mühür ile chacha20 açmayı dene` mührü doğrulayıp açar; doğrulanamazsa C035 `tür: doğrulama` döner ve açık metin verilmez (K-460).
- **u8**: Baytlar içinden tek baytlık işaretsiz tamsayı okur → Sonuç<TamSayı> (RFC-0050). Konum sıfır tabanlıdır; sınır dışı okuma C032 `eksik` Sonucudur, yetkinlik istemez. `sürüm paketin 0 baytından u8 okumayı dene olsun`
- **u16be**: Baytlar içinden 2 baytlık işaretsiz, büyük uçlu (ağ sırası) tamsayı okur → Sonuç<TamSayı> (RFC-0050). Konum sıfır tabanlıdır; sınır dışı okuma C032 `eksik` Sonucudur. `tür paketin 2 baytından u16be okumayı dene olsun`
- **u32be**: Baytlar içinden 4 baytlık işaretsiz, büyük uçlu (ağ sırası) tamsayı okur → Sonuç<TamSayı> (RFC-0050); değer 0..4294967295 aralığındadır, negatife dönmez. `boy paketin 24 baytından u32be okumayı dene olsun`
- **kayan**: `kayan 3,14` bir Kayan64 (binary64) sabitidir; özel değerler `kayan sonsuz`, `kayan eksi sonsuz`, `kayan sayı değil`. `Ondalık` ile örtük karışmaz (T072, K-588).
- **kayan32**: `kayan32 3,14` bir Kayan32 (binary32) sabitidir; `değerin kayan32 yaklaşığı` Ondalık, TamSayı ya da Kayan64'ü tek yuvarlamayla çevirir (K-588).
- **kayan64**: `değerin kayan64 yaklaşığı` Ondalık ya da TamSayı değeri en yakın Kayan64'e yuvarlar (K-588).
- **yaklaşığı**: `değerin kayan64 yaklaşığı` ve `değerin kayan32 yaklaşığı` kayıplı dönüşümdür: tek yuvarlama yapar, eşitlikte çifte gider (K-588).
- **genişletilmişi**: `darın genişletilmişi` Kayan32 değeri kayıpsız Kayan64 yapar (K-588).
- **eksilisi**: `değerin eksilisi` Kayan değerin işaretini çevirir; `0,0` için `-0,0` verir (K-588).
- **küçüğü**: `a ile b nin küçüğü` aynı türden iki Kayan değerin küçüğüdür; biri `sayı değil` ise sonuç `sayı değil`dir (K-588).
- **büyüğü**: `a ile b nin büyüğü` aynı türden iki Kayan değerin büyüğüdür; biri `sayı değil` ise sonuç `sayı değil`dir (K-588).
- **sonsuz**: `kayan sonsuz` ve `kayan eksi sonsuz` Kayan özel değerleridir; JSON'a ve onluğa çevrilmez (C037, K-588).
- **sonluysa**: `değer sonluysa` Kayan değer sonsuz ya da `sayı değil` olmadığında doğrudur (K-588).
- **işareti**: `değerin işareti eksiyse` Kayan değerin işaret bitini sorar; `-0,0` için doğru, `sayı değil` için yanlıştır (K-588).
- **eksiyse**: `değerin işareti eksiyse` Kayan değerin işaret bitini sorar (K-588).

## Çalışan örnekler

Her örnek depo testlerinde sınanır. 24 ve 27 dış ağ kullanır; tek dosya olarak
`--izin ağ` ister. Birim kullanan 31, yanındaki `hesap_araclari.dil` ile çalışır.

### golden/01-merhaba-dunya.dil

```text
# 01 — Merhaba Dünya
# İlk milestone programı. Tek satır, tırnak dışında hiç noktalama yok.
# Sınanan: metin sabiti + "yaz" (nesne→eylem akışı, K-002).

"Dünyaya merhaba" yaz
```

### golden/02-degiskenler.dil

```text
# 02 — Değişkenler ve yazma
# Sınanan: "olsun" ile değer bağlama (K-003), "ile" ile metin birleştirme (K-004),
# Türkçe karakterli tanımlayıcılar (ç ğ ı İ ö ş ü).

isim "Ayşe" olsun
yaş 10 olsun
şehir "İzmir" olsun

"Benim adım " ile isim yaz
isim ile " " ile yaş ile " yaşında" yaz
isim ile " " ile şehir ile " şehrinde yaşıyor" yaz
```

### golden/03-girdi-alma.dil

```text
# 03 — Kullanıcıdan girdi alma
# Sınanan: "diye sor" ve son yanıtı taşıyan "yanıt" değeri (K-007).
# AÇIK: "yanıt" adı 24-http-istemcisi ile çakışıyor — bkz. günlük K-007.

"Adın ne?" diye sor
ad yanıt olsun

"Merhaba " ile ad yaz
```

### golden/04-hesap-makinesi.dil

```text
# 04 — Hesap makinesi (v0.1 kabul programı)
# Sınanan: dört işlem kalıpları — genitif yapı (K-008),
# metinden sayıya dönüşüm: "yanıtın sayısı" (K-009).

"Birinci sayı?" diye sor
birinci yanıtın sayısı olsun

"İkinci sayı?" diye sor
ikinci yanıtın sayısı olsun

toplam birinci ile ikincinin toplamı olsun
fark birinci ile ikincinin farkı olsun
çarpım birinci ile ikincinin çarpımı olsun
bölüm birincinin ikinciye bölümü olsun

"Toplam: " ile toplam yaz
"Fark: " ile fark yaz
"Çarpım: " ile çarpım yaz
"Bölüm: " ile bölüm yaz
```

### golden/05-kosullar.dil

```text
# 05 — Koşullar ve zincirleme
# Sınanan: "... ise / değilse" (K-005), zincir: "değilse <koşul> ise",
# karşılaştırma kalıpları: "veya daha büyükse" = >= (K-010).

puan 85 olsun

puan 90 veya daha büyükse
    "Pekiyi" yaz
değilse puan 70 veya daha büyükse
    "İyi" yaz
değilse puan 50 veya daha büyükse
    "Orta" yaz
değilse
    "Geçmedi" yaz
```

### golden/06-donguler.dil

```text
# 06 — Döngüler
# Sınanan: "N kez tekrarla", "1 den 100 e kadar her sayı için" (aralık),
# "olduğu sürece" = while (K-006). Sayı sabitlerinde ekler ayrı yazılır: "1 den" (K-011).

10 kez tekrarla
    "Merhaba" yaz

1 den 100 e kadar her sayı için
    sayı çiftse
        sayıyı yaz

sayaç 3 olsun
sayaç 0 dan büyük olduğu sürece
    sayacı yaz
    sayacı 1 azalt
```

### golden/07-sayi-tahmini.dil

```text
# 07 — Sayı tahmini oyunu (v0.1 kabul programı)
# Sınanan: rastgele sayı, "olana kadar tekrarla" = until (K-006),
# koşul zinciri + girdi + dönüşüm birlikte.

gizli 1 ile 100 arasında rastgele sayı olsun
bildi yanlış olsun

bildi doğru olana kadar tekrarla
    "Tahminin?" diye sor
    tahmin yanıtın sayısı olsun

    tahmin gizliden küçükse
        "Daha büyük söyle" yaz
    değilse tahmin gizliden büyükse
        "Daha küçük söyle" yaz
    değilse
        "Bildin!" yaz
        bildi doğru olsun
```

### golden/08-listeler.dil

```text
# 08 — Listeler
# Sınanan: liste sabiti "3, 7, 1, 9 listesi" (K-012), "ekle",
# "adedi/ilki/sonu" erişimleri, çoğuldan tekile gezinme:
# "her sayı için" → gezilen koleksiyon "sayılar" (K-013).

sayılar 3, 7, 1, 9 listesi olsun
sayılara 5 ekle

"Adet: " ile sayıların adedi yaz
"İlk: " ile sayıların ilki yaz
"Son: " ile sayıların sonu yaz

her sayı için
    sayıyı yaz
```

### golden/09-liste-isleme.dil

```text
# 09 — Liste işleme: süzme ve toplam
# Sınanan: boş liste, döngü içinde biriktirme ("toplamı notla artır"),
# koşulla süzüp başka listeye ekleme.
# NOT: "not" tanımlayıcısı ile mantıksal değilleme çakışabilir — bkz. günlük K-014.

notlar 45, 90, 72, 38, 100 listesi olsun

geçenler boş liste olsun
toplam 0 olsun

her not için
    toplamı notla artır
    not 50 veya daha büyükse
        geçenlere notu ekle

"Toplam: " ile toplam yaz
"Geçen sayısı: " ile geçenlerin adedi yaz
```

### golden/10-sozlukler.dil

```text
# 10 — Sözlükler
# Sınanan: "boş sözlük", anahtar-değer atama/okuma: "yaşların X değeri" (K-015),
# üyelik: "yaşlarda X varsa", sözlük üzerinde gezinme: "yaşlardaki her ad için".

yaşlar boş sözlük olsun

yaşların "Ayşe" değeri 10 olsun
yaşların "Ali" değeri 12 olsun

yaşlarda "Ayşe" varsa
    "Ayşe " ile yaşların "Ayşe" değeri ile " yaşında" yaz

yaşlardaki her ad için
    ad ile ": " ile yaşların ad değeri yaz
```

### golden/11-metin-islemleri.dil

```text
# 11 — Metin işlemleri
# Sınanan: metin özellikleri (uzunluğu, büyük/küçük harflisi, kelimeleri),
# "içeriyorsa" koşulu.

cümle "Türkçe düşün, Türkçe yaz" olsun

"Uzunluk: " ile cümlenin uzunluğu yaz
cümlenin büyük harflisi yaz
cümlenin küçük harflisi yaz

cümle "Türkçe" içeriyorsa
    "Geçiyor" yaz

kelimeler cümlenin kelimeleri olsun
her kelime için
    kelimeyi yaz
```

### golden/12-islem-tanimi.dil

```text
# 12 — İşlem tanımı (master plandaki örnek, bölüm 6)
# Sınanan: "işlem <eylem cümlesi adı>", parametre bildirimi "sayıları al",
# "sonucu döndür". İşlem ÇAĞRISI sözdizimi AÇIK KARARDIR (K-016).

işlem ortalamayı hesapla
    sayıları al

    toplam 0 olsun
    her sayı için
        toplamı sayıyla artır

    sonucu toplamı sayıların adedine böl
    sonucu döndür

notlar 80, 90, 100 listesi olsun

# AÇIK (K-016): aşağıdaki çağrı biçimi geçici öneridir.
ortalama notlar için ortalamayı hesapla olsun
ortalamayı yaz
```

### golden/13-islem-parametreleri.dil

```text
# 13 — Parametreli işlem
# Sınanan: birden çok parametre ("adı al" / "yaşı al"), değer döndürmeyen işlem,
# çok argümanlı çağrı — AÇIK (K-016).

işlem selamla
    adı al
    yaşı al

    yaş 18 den küçükse
        "Merhaba genç " ile ad yaz
    değilse
        "Merhaba " ile ad yaz

"Ayşe" ve 10 ile selamla
"Mustafa" ve 35 ile selamla
```

### golden/14-not-ortalamasi.dil

```text
# 14 — Not ortalaması (v0.1 kabul programı)
# Sınanan: işlem + liste + koşul birlikte; uçtan uca küçük program.

işlem ortalamayı hesapla
    sayıları al

    toplam 0 olsun
    her sayı için
        toplamı sayıyla artır

    sonucu toplamı sayıların adedine böl
    sonucu döndür

notlar 70, 85, 90, 60 listesi olsun
ortalama notlar için ortalamayı hesapla olsun

"Ortalama: " ile ortalama yaz
ortalama 50 veya daha büyükse
    "Geçtin" yaz
değilse
    "Kaldın" yaz
```

### golden/15-secenek-turu.dil

```text
# 15 — Seçenek türü: değer var ya da yok
# Sınanan: null yerine Seçenek<T> — "yok döndür", "varsa/yoksa" kontrolü,
# "bulunanın değeri" ile içteki değere erişim (K-017).

işlem ilk çift sayıyı bul
    sayıları al

    her sayı için
        sayı çiftse
            sayıyı döndür
    yok döndür

sayılar 3, 7, 8, 11 listesi olsun
bulunan sayılar için ilk çift sayıyı bul olsun

bulunan varsa
    "Bulundu: " ile bulunanın değeri yaz
değilse
    "Çift sayı yok" yaz
```

### golden/16-sonuc-ve-hata.dil

```text
# 16 — Sonuç türü ve hata yönetimi
# Sınanan: beklenen hatalar Sonuç<T,Hata> ile taşınır — "…meyi dene" ifadesi
# Sonuç üretir (K-018); "başarılıysa", "sonucun değeri / sonucun hatası".

sonuç "veriler.txt" dosyasını okumayı dene olsun

sonuç başarılıysa
    sonucun değerini yaz
değilse
    "Okunamadı: " ile sonucun hatası yaz
```

### golden/17-dosya-okuma.dil

```text
# 17 — Dosya okuma
# Sınanan: dosyanın satırları üzerinde gezinme. Hata durumunda varsayılan
# davranış (panic mi Sonuç mu?) AÇIK — bkz. günlük K-018.

satırlar "siir.txt" dosyasının satırları olsun

her satır için
    satırı yaz

"Toplam " ile satırların adedi ile " satır" yaz
```

### golden/18-dosya-yazma.dil

```text
# 18 — Dosya yazma
# Sınanan: "yaz" eyleminin hedef alması — "X dosyasına yaz" (K-019).
# Hedefsiz "yaz" ekrana yazar; "ekle" dosyanın sonuna ekler.

"günlük.txt" dosyasına "Bugün hava güzeldi" yaz
"günlük.txt" dosyasına "Yarın da güzel olsun" ekle

"Günlük kaydedildi" yaz
```

### golden/19-csv-analizi.dil

```text
# 19 — CSV analizi
# Sınanan: tablo verisi okuma, satırın sütun değerine erişim
# ("satırın not değeri" — sözlük erişimiyle aynı kalıp, K-015).
# Revizyon (1 Eyl, K-062): hücreler artık METİN okunur — gerçek tablolar
# isim taşır; sayı gereken sütun `değerin sayısı` ile bilinçli çevrilir.

tablo "notlar.csv" dosyasından okunan tablo olsun

toplam 0 olsun
tablodaki her satır için
    ham satırın "not" değeri olsun
    puan hamın sayısı olsun
    toplamı puanla artır

ortalamayı toplamı tablonun adedine böl
"Ortalama: " ile ortalama yaz
```

### golden/20-json-verisi.dil

```text
# 20 — JSON verisi
# Sınanan: JSON okuma ve alan erişimi — sözlük kalıbıyla aynı: "kişinin ad değeri".
# v0 kısıtı: düz (iç içe olmayan) nesne + metin değerler; tür bağlama Faz 2.
# Revizyon (31 Ağu): sayısal alan yerine metin alanlar (Sözlük<Metin,Metin>).

kişi "kisi.json" dosyasından okunan veri olsun

"Ad: " ile kişinin "ad" değeri yaz
"Şehir: " ile kişinin "şehir" değeri yaz
```

### golden/21-tarih-ve-saat.dil

```text
# 21 — Tarih ve saat
# Sınanan: Tarih/Saat/Süre türleri, "bugünün yılı" gibi özellik erişimi,
# tarih aritmetiği: "1 gün sonrası".

bugün bugünün tarihi olsun
şimdi şu anın saati olsun

"Bugün: " ile bugün yaz
"Yıl: " ile bugünün yılı yaz
"Saat: " ile şimdi yaz

yarın bugünün 1 gün sonrası olsun
"Yarın: " ile yarın yaz
```

### golden/22-yapilar.dil

```text
# 22 — Yapılar
# Sınanan: "yapı" tanımı, açık tür bildirimi (public yüzeyde tür yazılır),
# "yeni" ile oluşturma, iyelik ekiyle alan erişimi: "ayşenin adı" (K-020).

yapı Öğrenci
    ad Metin
    yaş TamSayı

ayşe yeni Öğrenci olsun
ayşenin adı "Ayşe" olsun
ayşenin yaşı 10 olsun

ayşenin adı ile " " ile ayşenin yaşı ile " yaşında" yaz
```

### golden/23-desen-eslestirme.dil

```text
# 23 — Desen eşleştirme
# Sınanan: "X e göre / ... ise" eşleştirme yüzeyi (K-021), varsayılan kol "değilse".
# Exhaustiveness denetimi tür sistemine bağlanacak (master plan bölüm 8).

şekil "kare" olsun

şekle göre
    "daire" ise
        "Köşesi yok" yaz
    "kare" ise
        "4 köşesi var" yaz
    "üçgen" ise
        "3 köşesi var" yaz
    değilse
        "Bu şekli tanımıyorum" yaz
```

### golden/24-http-istemcisi.dil

```text
# 24 — HTTP istemcisi
# Sınanan: ağ isteği ifadesi "adresinden gelen yanıt", durum kodu ve gövde erişimi.
# NOT: "yanıt" adı girdi almadaki (03) örtük "yanıt" ile çakışıyor —
# burada bilerek "cevap" kullanıldı; çözüm K-007'de tartışılıyor.

cevap "https://ornek.dev/durum" adresinden gelen yanıt olsun

"Durum: " ile cevabın durum kodu yaz
cevabın gövdesini yaz
```

### golden/25-web-sunucusu.dil

```text
# 25 — Deneysel mini web sunucusu yüzeyi (master plan bölüm 6, K-082)
# Sınanan: "8080 kapısında sunucu başlat", olay bloğu:
# "GET X adresine istek geldiğinde", "yanıtını gönder" (K-022/K-087).
# Gerçek TCP yalnız `dil çalıştır --deneysel-web ...` ile localhost'ta açılır.

8080 kapısında sunucu başlat

GET "/durum" adresine istek geldiğinde
    "çalışıyor" yanıtını gönder

GET "/selam" adresine istek geldiğinde
    "Merhaba ziyaretçi" yanıtını gönder
```

### golden/26-paralel-gorevler.dil

```text
# 26 — Eşzamanlı görevler (RFC-0011/spec-14 gerçeklemesi)
# Revizyon (31 Ağu): master plandaki örnekte "sonucu döndür" tanımsızdı
# (K-023). RFC-0011 §1 kuralı: eşzamanlı bloktaki her satır bir görev
# bağlamasıdır; adlar "hepsini bekle"den SONRA sıradan değerdir, önce
# erişim derleme hatasıdır (T033).
# K-090: `hepsini bekle` görevleri kaynak sıralı tek-thread scheduler'da
# ilerletir; bu iki saf görev bekleme noktası taşımadan aynı dilimde tamamlanır.

işlem profili getir
    kimi al
    birleşik kim ile " profili" olsun
    birleşiği döndür

işlem faturaları getir
    kimi al
    birleşik kim ile " faturaları" olsun
    birleşiği döndür

eşzamanlı olarak
    profil "Ayşe" için profili getir
    faturalar "Ayşe" için faturaları getir

hepsini bekle
profil yaz
faturalar yaz
```

### golden/27-zaman-asimi.dil

```text
# 27 — Zaman aşımı ve iptal
# Sınanan: sahipli işbirlikli iptal — "5 saniye içinde ... yetişmezse"
# (K-023/K-085); süre dolunca kalan gövde çalışmaz.
# Süre sabitleri: "5 saniye", "yarım saniye" (29'da).

5 saniye içinde
    veri "https://ornek.dev/rapor" adresinden gelen yanıt olsun
    verinin gövdesini yaz
yetişmezse
    "Zaman aşımı, sonra tekrar dene" yaz
```

### golden/28-cli-araci.dil

```text
# 28 — CLI aracı
# Sınanan: komut satırı argümanları, "boşsa" kontrolü, "programı bitir" (K-024).

argümanlar komut satırından gelenler olsun

argümanlar boşsa
    "Kullanım: selamla <isim> <isim> ..." yaz
    programı bitir

her argüman için
    "Merhaba " ile argüman yaz
```

### golden/29-esp32-led.dil

```text
# 29 — ESP32: kapı sensörü ve LED (master plandaki örnek, bölüm 17)
# Sınanan: fiziksel dünya kalıpları — sensör okuma koşulu, eyleyici komutları,
# "yarım saniye bekle". Donanım isimleri kart tanım paketinden gelir.

kapı açıksa
    kırmızı ışığı yak
değilse
    yeşil ışığı yak

10 kez tekrarla
    mavi ışığı yak
    yarım saniye bekle
    mavi ışığı söndür
    yarım saniye bekle
```

### golden/30-testler.dil

```text
# 30 — Test yazma
# Sınanan: "test <açıklama>" bloğu, doğrulama kalıbı "... olmalı" (K-025).
# NOT: işlem adında "al" kullanmaktan kaçınıldı ("karesini al" deseydik
# parametre bildirimi "sayıyı al" ile çakışırdı — bkz. günlük K-014).

işlem karesini hesapla
    sayıyı al
    sonucu sayı ile sayının çarpımı olsun
    sonucu döndür

test "kare doğru hesaplanır"
    kare 4 için karesini hesapla olsun
    kare 16 ya eşit olmalı

test "sıfırın karesi sıfırdır"
    kare 0 için karesini hesapla olsun
    kare 0 a eşit olmalı
```

### golden/31-birimler.dil

```text
# 31 — Birimler (korpus genişletmesi, RFC-0009 §2)
# Sınanan: "X birimini kullan" — tanımlar görünür, üst düzey kapsüllü,
# birim testleri "dil dene" kapsamında.

hesap_araclari birimini kullan

etiket 49,90 olsun
öde etiket için kdvli fiyatı hesapla olsun
"Ödenecek: " ile öde ile " lira" yaz
```

### golden/32-ondalik-market.dil

```text
# 32 — Ondalık market hesabı (korpus genişletmesi, RFC-0013)
# Sınanan: bitişik virgül (3,14), onluk tam aritmetik (0,1+0,2=0,3 sözü),
# tam kısmı / yuvarlanmışı, TamSayı→Ondalık örtük genişleme.

kilo 2,5 olsun
birim_fiyat 19,99 olsun
tutar kilo ile birim_fiyatın çarpımı olsun

"Tutar: " ile tutar ile " lira" yaz
"Yuvarlak: " ile tutarın yuvarlanmışı ile " lira" yaz

kontrol 0,1 ile 0,2 nin toplamı olsun
kontrol 0,3 e eşitse
    "Ondalıklar tam: sürpriz yok" yaz
```

### golden/33-acik-islem-imzasi.dil

```text
# 33 — Açık işlem imzası (K-083/K-086)
# Sınanan: açık parametre + `<Tür> döndürür`; public sözleşme çağrı sırasından
# bağımsızdır.

işlem yarısını bul
    sayıyı Ondalık olarak al
    Ondalık döndürür
    sonuç sayının 2 ye bölümü olsun
    sonucu döndür

tam_sonuç 5 için yarısını bul olsun
ondalık_sonuç 7,0 için yarısını bul olsun

tam_sonucu yaz
ondalık_sonucu yaz
```

### golden/34-liste-sira-erisimi.dil

```text
# 34 — Liste sıra erişimi (RFC-0029, K-386)
# Sınanan: "harflerin 3. öğesi" (sabit sıra), "sayıların orta. öğesi"
# (değişken sıra), 1 tabanlı sayım, "… öğesini almayı dene" → Sonuç ve
# sıra erişimli ikili arama (her yoklama O(1), arama O(log n)).

harfler "z", "e", "e" listesi olsun
"Üçüncü harf: " ile harflerin 3. öğesi yaz

sayılar 3, 8, 15, 21, 34, 42, 57, 63, 70, 88 listesi olsun
aranan 57 olsun
alt 1 olsun
üst sayıların adedi olsun
bulunan 0 olsun
adım 0 olsun
alt üstten büyük olana kadar tekrarla
    adımı 1 artır
    toplam alt ile üst ün toplamı olsun
    orta toplamın 2 ye bölümü olsun
    değer sayıların orta. öğesi olsun
    değer aranana eşitse
        bulunan orta olsun
        alt üst ile 1 in toplamı olsun
    değilse değer aranandan küçükse
        alt orta ile 1 in toplamı olsun
    değilse
        üst orta ile 1 in farkı olsun
aranan ile " → " ile bulunan ile ". sırada, " ile adım ile " adımda" yaz

deneme sayıların 11. öğesini almayı dene olsun
deneme başarısızsa
    hata denemenin hatası olsun
    "Yok: " ile hatanın mesajı yaz
```

## Yazılmaması gerekenler

- [A01 — İngilizce anahtar kelime karışımı](../anti-ornekler/A01-ingilizce-karisimi.md)
- [A02 — Çeviri makyajı (if→eğer katmanı)](../anti-ornekler/A02-ceviri-makyaji.md)
- [A03 — Sembol çorbası](../anti-ornekler/A03-sembol-corbasi.md)
- [A04 — Serbest doğal dil / niyet tahmini](../anti-ornekler/A04-serbest-dogal-dil.md)
- [A05 — Belirsiz kapsam ve iki okunuşlu cümle](../anti-ornekler/A05-belirsiz-kapsam.md)
- [A06 — Girinti yerine parantezli blok](../anti-ornekler/A06-parantezli-blok.md)
- [A07 — Büyük/küçük harf ve İ/ı tuzakları](../anti-ornekler/A07-buyuk-kucuk-harf-tuzagi.md)
- [A08 — Homoglyph / confusable tanımlayıcı](../anti-ornekler/A08-homoglyph.md)
- [A09 — "AI anlar" varsayımı](../anti-ornekler/A09-ai-yorumu.md)
- [A10 — Türkçe keyword, İngilizce API yüzeyi](../anti-ornekler/A10-ingilizce-api-yuzeyi.md)
- [A11 — Nokta ile ondalık yazımı](../anti-ornekler/A11-nokta-ondalik.md)

## Tanılar

| Kod | Ne oldu | Çözüm |
|---|---|---|
| S001 | Beklenmeyen karakter (sembolik işleç, parantez...) | Kalıpları kelimelerle yaz; bkz. anti-örnek A03/A06 |
| S002 | Metin sabiti kapanmadan satır bitti | Kapatan `"` ekle |
| S003 | Girintide sekme (tab) | 4 boşluk kullan (RFC-0003) |
| S004 | Cümle tanınmadı — satır bilinen bir eylemle bitmiyor | Desteklenen kalıplar öneride listelenir; işlem çağrısıysa işlem önce tanımlanmalı; gövde dışına düşen `sayıyı al` parametre satırında öneri satırı işlem başlığının altına almayı söyler |
| S005 | Girinti hizası hiçbir açık blokla eşleşmiyor | Satırı bloklardan birinin hizasına getir; üstünde onu açan bir blok satırı yoksa üstteki satırın hizasına al (K-598) |
| S006 | Sayı TamSayı sınırından büyük | Daha küçük değer kullan (i64 sınırı) |
| S007 | Blok bekleyen satırdan sonra girinti yok | Alt satırları 4 boşluk içeriden yaz |
| S008 | `olsun` tanımında ad ya da değer eksik | Örnek: `isim "Ayşe" olsun` |
| S009 | Döngü biçimi tanınmadı | `10 kez tekrarla` ya da `... olana kadar tekrarla` |
| S010 | `için` döngüsü tanınmadı | `her sayı için` ya da `1 den 100 e kadar her sayı için` |
| S011 | Koşullu döngü biçimi | `<koşul> olduğu sürece` |
| S012 | Artır/azalt eksik parça | `toplamı sayıyla artır` · `sayacı 1 azalt` |
| S013 | Değer bekleniyordu | İfade konumu boş kalmış |
| S014 | `ile`nin önü/arkası boş | `a ile b` biçiminde iki taraf da dolu olmalı |
| S015 | İki değer yan yana, kalıp yok | Araya `ile` koy ya da bilinen kalıp kullan (`sayıların adedi`) |
| S016 | Koşul tanınmadı | Örnekler: `yaş 8 veya daha büyükse` · `sayı çiftse` |
| S017 | Soru biçimi | `"Adın ne?" diye sor` |
| S018 | Ekleme cümlesi eksik parça | `sayılara 5 ekle` |
| S019 | İşlem çağrısında ayraç yok | Argümanlardan sonra `için` ya da `ile` gelir |
| S020 | Çağrı argümanı tek değer değil | Argümanları `ve` ile ayır: `"Ayşe" ve 10 ile selamla` |
| S021 | işlem/yapı/test tanımı yanlış yerde | Tanımlar en dış düzeyde olmalı |
| S022 | İşlem adı geçersiz | Ad yalnız kelimelerden oluşur: `işlem ortalamayı hesapla` |
| S023 | Bölme cümlesi eksik parça | `sonucu toplamı adede böl` |
| S024 | Eşleştirme biçimi | Başlık `şekle göre`; kollar `"kare" ise` / `değilse` |
| S025 | Yapı tanımı biçimi | `yapı Öğrenci` + alanlar `yaş TamSayı` |
| S026 | Test bloğu biçimi | `test "toplama doğru çalışır"` |
| S027 | Sonlandırma biçimi | `programı bitir` ya da `programı 1 ile bitir` (çıkış kodu, K-069) |
| S028 | Türkçe/Latin dışı karakter (homoglyph koruması) | Tanı kod noktasını gösterir (örn. Kiril а = U+0430); yalnız Türkçe/Latin harf kullan |
| S029 | Birleştirici im (U+0300–U+036F) | Birleşik karakteri kullan: g + ˘ değil ğ (RFC-0002 §2) |
| S030 | `ve` ile `veya` aynı koşulda karıştı | Öncelik parantezsiz belirsizdir: tek tür bağlaç kullan ya da koşulu ayrı `ise` basamaklarına böl (K-027) |
| S031 | `değilse` tek başına | `değilse` bir `... ise` bloğunun hemen ardından, aynı hizada gelir |
| S032 | **ayrılmış** — eski 9 hane Ondalık sınırı | K-092 keyfî hassasiyet kararıyla üretimden kaldırıldı; kod başka anlamda kullanılamaz |
| S033 | Boşluk-virgül-rakam dizisi belirsiz | Ondalıksa bitişik yaz (`3,14`); liste ayracıysa virgülden sonra boşluk bırak (`3, 14`) |
| S041 | Yönlendirme biçimi | `"/liste" adresine yönlendir` (K-051) |
| S042 | Silme biçimi | `sayılardan 5 i sil` · `defterden "elma" yı sil` (K-059) |
| S040 | Bilinmeyen kaçış dizisi | Metinde yalnız \" (tırnak), \\\\ (ters bölü) ve \\n (yeni satır) geçerli |
| S034 | Birim/paket kullanımı biçimi | `hesaplar birimini kullan` — aynı klasördeki dosyayı; `grafik paketini kullan` — proje bağımlılığını alır |
| S035 | Sunucu açma biçimi | `8080 kapısında sunucu başlat` |
| S036 | Olay/zaman aşımı bloğu biçimi | `"/durum" adresine istek geldiğinde` · `yetişmezse` tek başına satır |
| S037 | Yanıt gönderme biçimi | `"çalışıyor" yanıtını gönder` veya `"hazır değil" yanıtını 503 durumuyla gönder`; durum kaynakta görünen 100..599 literalidir. K-384: adı `gönder` ile biten işlemi cümle olarak çağırınca öneri çakışan işlemi anar — işleme başka ad ver. K-406: `takvim metnini "text/calendar" türünde gönder` türü tırnaklı literal ve yalnız `text/plain`, `text/csv`, `text/calendar`, `text/vcard`, `application/xml`, `application/json` (gövdesi doğrulanır, K-449); HTML/SVG/betik, ikili tür ya da değişken tür S037 — ikili içerik için dosya yanıtı kullan. RFC-0047: `xml metnini "application/xml" türünde 207 durumuyla gönder` durumu yalnız 200, 201, 207, 400, 403, 404, 409, 412, 415 literalidir; başka durum (204, 3xx, 5xx) ya da değişken S037 — gövdesiz yanıt için `"" yanıtını 204 durumuyla gönder` |
| S038 | Eşzamanlı blok biçimi | `eşzamanlı olarak` + girintide `<ad> <ifade>` görev satırları |
| S039 | Işık komutu biçimi | `kırmızı ışığı yak` / `mavi ışığı söndür` |
| S043 | Web güvenlik cümlesi biçimi | Rota önsözünü, oturum açmayı veya kapatmayı tanıda gösterilen tam kalıpla yaz |
| S044 | Yapılandırılmış hata biçimi/kodu geçersiz | `"DOSYA_YOK" kodlu "Dosya bulunamadı" hatasını döndür`; neden önce, veri sonra yazılır |
| S045 | Kaynak metni ya da token akışı güvenli profil sınırını aştı | Kaynağı sorumluluğu açık daha küçük birimlere böl |
| S046 | Görünüm bloğu satırı biçimi geçersiz | Satır `etiket ad değer …`, `"sabit"`, `metin ifade` ya da `ham ifade` olmalı; öznitelikler çift, çocuklar öğe altında (K-212) |
| S047 | Lint: erişilemeyen cümle veya sabit koşul dalı | Kesin `döndür`/`programı bitir` sonrasını ya da literal yanlış dalı gözden geçir; uygun dala taşı veya kaldır. Rota gövdesinde `yanıtını gönder`/`yönlendir` rotayı bitirir (K-403): sonrası ulaşılamaz, yanıttan sonra yapılacak işi yanıttan önceye taşı. Yalnız isteğe bağlı uyarıdır |
| S048 | Lint: rotanın yanıt üretmeyen yolu olabilir | Her dala yanıt veya yönlendirme ekle. Örnek: `değilse` altında `"Geçersiz istek" yanıtını 400 durumuyla gönder`. Belirsiz çağrı etkisinde tahmin yapılmaz; yalnız isteğe bağlı uyarıdır |
| S049 | Sıra eki noktası RFC-0029 kalıbına oturmuyor | Kalıp `<liste>nin <sıra>. öğesi` ya da `… öğesini almayı dene`; sıra tek ad ya da TamSayı sabitidir, hesaplanan sırayı önce bir ada ver: `konum sıra ile 1 in toplamı olsun` (K-386). Bitişik olmayan, `öğe…` öncesi olmayan ya da `3.14` gibi nokta S001 kalır |
| S050 | Makine uç noktası `herkese açık makine uç noktası` dışında yazılmış | Rotanın ilk satırı tam olarak `herkese açık makine uç noktası` olmalı; oturumlu/yetkili rota ya da tek başına `makine uç noktası` makine ucu olamaz (K-405); Bearer kimlikli uç `makine anahtarı gerekli` ile başlar (K-449) |
| S051 | Okunamayan ya da hesaplanmış istek başlığı adı | `isteğin "<ad>" başlığı` yalnız tırnaklı `"Depth"`, `"If-Match"`, `"If-None-Match"`, `"If-Schedule-Tag-Match"`, `"Schedule-Reply"` okur (büyük/küçük harf duyarsız); öteki başlıkları çalışma zamanı işler (RFC-0047, ADR-182, K-498) |
| S052 | Güven başlığı okuma girişimi | `Authorization`, `Cookie`, `Forwarded`, `X-Forwarded-For`, `Host`, `Origin`, `X-Zee-CSRF` Zee'ye kapalıdır; kimlik `dav istemcisi gerekli` ile çalışma zamanından gelir, `oturumun "kullanıcı" değeri` ile oku (RFC-0047, ADR-182) |
| S053 | Yanıta ETag dışında başlık yazma girişimi | Keyfi başlık yazımı yoktur; yalnız `yanıta "ETag" başlığını <ifade> olarak ekle` ve zamanlama nesnesinde aynı kalıpla `"Schedule-Tag"` (K-498); `Allow`, `DAV`, `WWW-Authenticate`, `Retry-After` gibi başlıkları çalışma zamanı yazar (RFC-0047, ADR-182) |
| A001 | Ad bu kapsamda tanımlı değil | Önce `<ad> <değer> olsun`; tanı tanımlı adları listeler. K-384: işlemde örtük `bağlantı` Sözlüğü görünmez (alanı parametre olarak geçir); adı yerleşik `yaz` ile biten işlemi cümle olarak çağırınca tanı çakışan işlemi anar — işleme başka ad ver. K-439: `özetini al` parametreyi `özetin` adıyla bağlar; gövdede `özeti` için parametre satırına da `özeti al` yaz |
| A002 | Ad birden çok köke çözülüyor (belirsizlik) | Adlardan birini değiştir — belirsizlik dilde hatadır. K-398: parametre gövdede sözlük köküyle (`başlık … olsun`) yeniden atandıktan sonra K-398 öncesi yumuşamış yazımla (`başlığ`) başvurmak da A002'dir; parametre için sözlük kökünü yaz, ayrı yerele başka ad ver |
| A003 | `her X için` gezilecek listeyi bulamadı | Kapsamda `Xlar`/`Xler` adlı liste olmalı (örtük çoğul, K-013) |
| A004 | **ayrılmış** — eski ad çözümleme yuvası | Bu kod yeni bir anlam için kullanılamaz |
| A005 | Aynı adla ikinci işlem tanımı | İşlem adları benzersizdir |
| A006 | Aynı adla ikinci yapı tanımı | Yapı adları benzersizdir |
| A007 | `yeni <Ad>` — yapı tanımlı değil | Yapıyı kullanmadan önce tanımla |
| A008 | Ad iki kaynaktan geliyor (birim çakışması) | Sessiz gölgeleme yoktur: adlardan birini değiştir ya da tek kaynakta topla (RFC-0009). Aynı tanımın elmas yoldan iki kez gelmesi çakışma değildir (ADR-072) |
| A009 | Birimler döngüsel kullanıyor | Ortak tanımları üçüncü bir birime taşı |
| A010 | Birim yüklenemedi | Aynı klasörde adı birebir `<ad>.dil` olan dosya olmalı; yalnız büyük/küçük harfi farklı dosya (`Çay.dil`) bağlanmaz (RFC-0009 §4, K-363) |
| A011 | Paket yüklenemedi | Paketi `yerel_bağımlılıklar` listesine ekle, ardından `dil kilitle .` çalıştır |
| A012 | Lint: ad tanımlanıyor ama okunmuyor | Adı kullan veya gereksiz bağlamayı kaldır; değer ifadesinin etkisini incelemeden satırı silme. Örnek: `adet 3 olsun` ardından `adedi yaz`. Yalnız `--lint`/LSP lint açıkken uyarıdır |
| T001 | Karşılaştırma tür uyuşmazlığı | Büyüklük sayılar arasında; eşitlik aynı türler arasında |
| T002 | Değerin türü değiştirilmeye çalışıldı | Tür sonradan değişmez; yeni ad kullan. Döngü adı ve `diye sor` cevabının `yanıt` adı da dıştaki aynı adı günceller (K-590). K-398: `başlığı al` parametresi `başlık` adıyla bağlanır; gövdedeki `başlık … olsun` artık parametreye atamadır, öneri bunu söyler — yerel değere başka ad ver |
| T003 | Tekrar adedi TamSayı değil | `10 kez tekrarla` |
| T004 | Aralık uçları TamSayı değil | `1 den 100 e kadar` |
| T005 | ise/döngü/olmalı koşul istiyor | Koşul kalıbı kullan (K-010) |
| T006 | Artır/azalt sayı istiyor | Hedef sayı tutan bir değişken, miktar sayı olmalı |
| T007 | Çift/tek sorgusu TamSayı ister | — |
| T008 | Aritmetik sayılar arasında | Metni sayıya çevir: `<metnin> sayısı` |
| T009 | `sayısı` kalıbı Metin ister | — |
| T010 | Rastgele uçları TamSayı değil | `1 ile 100 arasında rastgele sayı` |
| T011 | Liste öğe türü uyuşmazlığı | Bir listenin bütün öğeleri aynı türden; değerle silme yalnız sayı ve metin listelerinde |
| T012 | Ekleme hedefi liste değil | Önce `boş liste olsun` |
| T013 | `her ... için` kaynağı liste/sözlük değil | — |
| T014 | Özellik bu türe uygulanamaz | adedi/ilki/sonu → liste; uzunluğu/kelimeleri → metin; yılı → tarih |
| T015 | Çağrı argüman sayısı yanlış | İşlemin parametre sayısına bak |
| T016 | Checker semantic kaydı bulunamadı | İşlem/sembol/yapı/HIR iç tutarlılık hatası olabilir — bildir (özyineleme v0.2'de serbest) |
| T017 | Argüman türleri işlem imzasına uymuyor | Çıkarımlı imzayı aynı türle çağır; public API'de `<ad> <Tür> olarak al` sözleşmesine uy |
| T018 | Dönüş türleri tutarsız | Tek tür döndür; `yok` + tür → Seçenek olur |
| T019 | Değer döndürmeyen işlem ifade konumunda | İşleme `... döndür` ekle ya da cümle olarak çağır |
| T020 | `döndür` işlem dışında | Yalnız işlem gövdesinde geçerli |
| T021 | Sözlük işlemi tür uyuşmazlığı | v0: anahtar Metin; değer türü sözlüğün türüne uymalı |
| T022 | Metin işlemi Metin ister | harflisi/içeriyorsa |
| T023 | `varsa` Seçenek ister | Seçenek, `yok döndür` içeren işlemden doğar |
| T024 | değeri/hatası/başarılıysa yanlış türde | Seçenek ya da Sonuç üzerinde kullan |
| T025 | Dosya yolu Metin değil | — |
| T026 | `göre` eşleştirme türleri | Konu TamSayı/Metin; kollar konuyla aynı türde |
| T027 | Yapı alanının türü tanınmadı | Kullanılabilir: TamSayı, Ondalık, Metin, Mantıksal |
| T028 | Yapı alanı yok / yanlış tür veya salt okunur MX alanına atama | MX yanıtında yalnız `durum`, `doğrulama`, `kanonik_ad` ve `kayıtlar` okunur |
| T029 | `gün sonrası` Tarih + TamSayı ister | — |
| T030 | `boşsa` liste/sözlük/metin ister | — |
| T031 | ve/veya parçası ya da `değilse` içi koşul değil | Her parça Mantıksal olmalı |
| T032 | Hata mesajı Metin değil | `"sıfıra bölünmez" hatasını döndür` (RFC-0008 §4.1) |
| T033 | Görev sonucuna erken erişim | Eşzamanlı görev adları `hepsini bekle`den sonra kullanılır (RFC-0011 §1) |
| T034 | Ağ/süre/sunucu kalıbı tür uyuşmazlığı | Kapı TamSayı, yol/adres Metin, `içinde`/`bekle` Süre ister. Rota adresi ve dinleyici adı tırnak içinde doğrudan yazılır (K-589) |
| T035 | Özyinelemeden önce temel durum yok | Temel durumu üste yaz: önce bir dalda döndür, sonra özyinelemeli adım |
| T036 | Korumasız Seçenek/Sonuç erişimi | `değeri` ancak `varsa`/`başarılıysa`, `hatası` ancak `başarısızsa` dalında (RFC-0008 §4.2); ad yeniden atanınca yeniden kontrol et (K-558) |
| T037 | Bir işlemde açık ve çıkarımlı parametre türleri karışık | Bütün parametreleri `<ad> <Tür> olarak al` yaz ya da hepsini çıkarımlı bırak |
| T038 | Açık parametre türü tanınmadı | Örn. `TamSayı`, `Ondalık listesi`, `Metin sözlüğü` ya da tanımlı bir yapı adı kullan |
| T039 | Birim/paket işleminin public sözleşmesi eksik | Bütün parametre türlerini ve `<Tür> döndürür` / `değer döndürmez` satırını yaz |
| T040 | Açık dönüş türü tanınmadı | Örn. `TamSayı döndürür`, `Metin seçeneği döndürür` ya da `değer döndürmez` |
| T041 | Bildirilen dönüş ile gövde uyuşmuyor | Dönüş bildirimi ve bütün `döndür` dalları aynı türü üretmeli |
| T042 | Değer döndüren işlemin bir yolu gövde sonuna düşebilir | Her koşul/eşleştirme yolunda döndür veya sona ortak dönüş ekle |
| T043 | Eylemin açık girdi/dönüş sözleşmesi eksik | Bütün girdileri türleriyle yaz; dönüş türünü ya da değer döndürmediğini bildir |
| T044 | Eylem HTTP adaptörüne bağımlı | Yanıt/yönlendirme/çerezi rotada bırak; eylem yalnız iş kuralını taşısın |
| T045 | GET/HEAD durum değiştirebilir | Uygulama yazımını POST/PUT/PATCH/DELETE rotasından açık bir eylemle çağır. K-404 toplu oturum iptalini CSRF doğrulanan rotanın gövdesinde yap. |
| T046 | Rota uygulama durumunu doğrudan ya da yazıcı işlemle değiştiriyor | Yazmayı açık imzalı bir eylem içine taşı |
| T047 | Aynı yöntem ve yol birden çok rotaya bağlı | Her yöntem+yol çiftini yalnız bir kez tanımla |
| T048 | Eylem geri alınamayan ekran/girdi/donanım etkisi taşıyor | Bu etkiyi çağıran adaptöre taşı; eylemde transaction destekli kaynakları kullan |
| T049 | Durum değiştiren rota açık erişim politikası taşımıyor | İlk satıra `herkese açık`, `oturum gerekli` ya da `"rol" yetkisi gerekli` yaz |
| T050 | Rota güvenlik önsözü yanlış yerde veya yinelenmiş | Tek erişim politikasını ilk satıra, zorunlu alanları hemen arkasına koy |
| T051 | Eşzamanlı görev grubunun sözcüksel sahipliği kapanmadı ya da boş birleştirme yapıldı | Her `eşzamanlı olarak` grubunu aynı kapsamda tek `hepsini bekle` ile kapat; açık görevlerle dönme/bitirme |
| T052 | Hata nedeni/verisi yanlış türde ya da yeniden yayma zenginleştiriliyor | Neden `Hata`, veri `Metin sözlüğü` olmalı; zenginleştirmek için yeni kodlu hata ile sar |
| T053 | Gezilen kaynak koleksiyonun kendisi değiştiriliyor ya da aynı kaynak iç içe geziliyor | Öğeyi döngü adıyla güncelle; ekleme/silmeyi ayrı listede toplayıp gezme bitince uygula |
| T054 | Program çalışma politikasında açılmayan yetkinliği ya da outbound origin'i kullanıyor | Yetkiyi ve gerekiyorsa tam şema+host+port hedefini `proje.dil` içinde bilinçli olarak bildir; tek dosya kipinde dış ağ varsayılan kapalıdır, `dil çalıştır --izin ağ dosya.dil` ile açılır (K-387) |
| T055 | Görünüm metni/özniteliği Metin (ya da bayrak için Mantıksal) değil | Sayıyı metne çevir; bayrak öznitelik için `doğru`/`yanlış` ver |
| T056 | Önbelleklenebilir rota politikası GET/HEAD dışı rotada | Durum değiştiren rotada `herkese açık` yaz; önbellek iznini salt-okuma GET/HEAD rotasına taşı (K-335) |
| T057 | Önbelleklenebilir rota oturum, CSRF belirteci ya da çerez kullanıyor | Gövdede ya da çağırdığı işlemde olabilir; oturuma bağlı parçayı ayrı rotaya taşı ya da `önbelleklenebilir` iznini kaldır; paylaşılan yanıt kimliğe bağlanamaz (K-335) |
| T058 | Sıra ile öğe erişiminde tür uyuşmuyor: nesne liste değil, listenin öğe türü belli değil ya da sıra TamSayı değil | Sıra 1, 2, 3 gibi TamSayıdır (metinse önce `metnin sayısı`); metnin harfleri için `metnin harfleri` listesini al; boş başlayan listeye önce öğe ekle ya da `… öğesini almayı dene` kullan (K-386) |
| T059 | Sabit sıra 1'den küçük | Sıra 1 tabanlıdır: ilk öğe `listenin 1. öğesi` (ya da `listenin ilki`), son öğe `listenin sonu`; 0 ve negatif sıra yoktur (K-386) |
| T060 | Makine uç noktası POST dışı rotada ya da sabit öneksiz yolda değil | Makine ucunu `POST "/tam/yol" adresine istek geldiğinde` biçiminde sabit, öneksiz yollu ayrı bir rota yap; adaptör yolu gövdeyi okumadan tanır (K-405) |
| T061 | Makine uç noktası oturum, CSRF belirteci ya da çerez kullanıyor | Gövdede ya da çağırdığı işlemde olabilir; CSRF'siz rota tarayıcı kimliğine ulaşamaz, oturuma bağlı işi ayrı CSRF korumalı rotaya taşı (K-405) |
| T062 | `isteğin ham gövdesi` makine uç noktası rotası dışında okunuyor | Gövdeyi makine rotasında `gövde isteğin ham gövdesi olsun` ile al, işleme argüman olarak geçir; sıradan rotada form alanlarını `istek` sözlüğünden oku (K-405) |
| T063 | `yeni uygulama parolası` herkese açık, salt okuma (GET/HEAD) ya da makine/önbellekli rotada üretiliyor | Parolayı `"kullanıcı" yetkisi gerekli` ya da `oturum gerekli` ile başlayan POST/PUT/PATCH/DELETE (CSRF korumalı) rotasında ya da rota dışı kodda üret; gövdede ya da çağrılan işlemde olabilir (RFC-0047 E, ADR-182) |
| T064 | PROPFIND, REPORT, MKCALENDAR, MKCOL ya da PROPPATCH rotası `dav istemcisi gerekli` dışında | Rotanın ilk satırına `dav istemcisi gerekli` yaz. Bu yöntemler yalnız kimlikli DAV istemci rotalarında kullanılabilir (RFC-0047, ADR-182) |
| T065 | `dav istemcisi gerekli` PATCH rotasında, sabit olmayan yolda ya da başka sınıfla çakışan POST yolunda | Desteklenen bir DAV yöntemiyle sabit tam yol ya da önek kullan. Zamanlama POST yolunu web ve makine POST yollarından ayır (RFC-0047, ADR-182) |
| T066 | DAV istemci rotası çerez oturumu, CSRF belirteci ya da çerez kullanıyor | Gövdede ya da çağırdığı işlemde olabilir; kimliği `oturumun "kullanıcı" değeri` ile oku, oturum/çerez/CSRF işini ayrı CSRF korumalı rotaya taşı (RFC-0047, ADR-182) |
| T067 | DAV kimlik çözücüsü bildirilmemiş, tanımsız ya da salt okuma değil | Proje kipinde `dav_kimlik_çözücüsü "kimlik_coz" olsun` yaz; işlem iki Metin parametreli, değer döndüren ve durum/web etkisiz olmalı, kayıt yoksa sözlüğün alanlarını boş bırak (RFC-0047, ADR-182) |
| T068 | DAV istek başlığı `dav istemcisi gerekli` rotası dışında okunuyor | Başlığı DAV rotasının kendi gövdesinde `derinlik isteğin "Depth" başlığı olsun` ile al ve işleme argüman olarak geçir; işlem, eylem ve rota dışı kod başlık okuyamaz (RFC-0047, ADR-182) |
| T069 | ETag DAV rotası dışında ya da bir rotada iki kez yazılıyor | ETag'i DAV rotasının kendi gövdesinde, yanıttan önce bir kez yaz; değer güçlü entity-tag (`"..."`) olmalı, `W/` ve CR/LF içeren değer çalışma zamanında C022 (RFC-0047, ADR-182) |
| T070 | Makine anahtarı çözücüsü bildirilmemiş, tanımsız ya da salt okuma değil | Proje kipinde `makine_anahtarı_çözücüsü "anahtar_coz" olsun` yaz; işlem tek Metin parametreli (anahtarın SHA-256 özeti), değer döndüren ve durum/web etkisiz olmalı; `özet` ve `kimlik` alanlı sözlük, kayıt yoksa boş sözlük döndürür (K-449, ADR-184) |
| T071 | Sır yazılıyor, metne katılıyor ya da dosyaya gönderiliyor | Sır değeri içeriğini göstermez. İçerik gerçekten dışarı çıkacaksa açıkça yaz: `anahtarın ifşa edilmiş baytları` (K-460) |
| T072 | İki farklı sayı türü karıştı; en az biri `Kayan32` ya da `Kayan64` | Kayan türleri `Ondalık`, `TamSayı` ve birbirleriyle örtük karışmaz. Birini açıkça dönüştür: `değerin kayan64 yaklaşığı`, `değerin kayan32 yaklaşığı`, `değerin genişletilmişi` ya da `değerin ondalığını almayı dene` (K-588) |
| T073 | Kayan sabiti türün en büyük değerini aşıyor | Daha küçük bir sayı yaz, `kayan32` yerine `kayan` kullan ya da sonsuz istiyorsan `kayan sonsuz` yaz (K-588) |
| C000 | İç tutarlılık hatası; AST/HIR invariant ihlalinde faz ve yapısal düğüm yolu da gösterilir | Derleyici hatasıdır — lütfen bildir |
| C001 | Değer bulunamadı | (İç duruma yakın; görülmesi beklenmez) |
| C002 | TamSayı taşması | Değerleri küçült; taşma sessizce sarmalanmaz (RFC-0001 §7) |
| C003 | Sıfıra bölme | Önce böleni kontrol et |
| C004 | Metin sayıya çevrilemedi | `sayısı` yalnız rakam içeren metni çevirir |
| C005 | Soruya verilecek girdi kalmadı | Etkileşimsiz koşuda girdi sayısı sorulardan az |
| C006 | Rastgele aralığı ters | Alt uç üstten büyük olamaz |
| C007 | Boş listenin ilki/sonu | Önce `adedi` ile kontrol et |
| C008 | Boş Seçenek'in değeri (çalışma zamanı savunması) | Normalde T036 derlemede yakalar; görülürse bildir |
| C009 | Sonuç'un yanlış tarafı (iç savunma — korumasız erişim derlemede T036 ile yakalanır) | başarılıysa → değeri; değilse → hatası |
| C010 | Sözlükte anahtar yok | Önce `sözlükte <anahtar> varsa` |
| C011 | Biçimleyici token güvencesi bozuldu | Dosya yazılmadı; derleyici hatasıdır — bildir |
| C012 | Dosya okunamadı (düz biçim) | Hata yönetilecekse `... okumayı dene` ile Sonuç al |
| C013 | Dosyaya yazılamadı | Yol/izin, var olan no-clobber hedef ve owner/group/ACL/xattr desteğini kontrol et. K-473 ham dosya penceresinde konum, taşma ve 1 MiB sınırını denetle. `... dene` yaşam döngüsü yüzeyleri de bu kararlı dosya hata ailesini yapılandırılmış Hata olarak döndürür; doğrudan yazma arızasında web adaptörü ayrıntı sızdırmayan 503 ile worker'ı yaşatır. Ayrı bağlama noktaları arasındaki taşıma (EXDEV) hata değildir; runtime kopya + atomik adlandırmayla tamamlar (K-329). İmza okumasında (`ilk N baytını onaltılık okumayı dene`, K-333) 1–64 dışı bayt sayısı, normal dosya olmayan hedef ve proje sınırı reddi de C013'tür. Dosya yanıtında (`… adıyla ek olarak göndermeyi dene`, K-378) kayıtsız içerik türü, geçersiz ad (CR/LF, tırnak, yön karakteri, yol), proje sınırı, sembolik bağ/dizin, 32 MiB aşımı (K-401 öncesi 16 MiB) ve yanıtı zaten belirlenmiş istek yanıt yazılmadan C013 başarısız Sonuç'tur. Aralıklı okumada (`… baytından … baytını metin olarak|base64 okumayı dene`, K-389) negatif konum, 1–1048576 dışı bayt sayısı ve normal dosya olmayan hedef; çözerek yazmada (`… çözerek … dosyasına yazmayı|eklemeyi dene`) var olan hedef (`hedef dosyası zaten var`), 32 MiB toplam tavanı (K-395 öncesi 16 MiB), eylem içinde ekleme ve proje sınırı reddi de C013'tür; kodlama hatası C032. Satırlı base64 eklemede (`… dosyasını base64 satırlarıyla … dosyasına eklemeyi dene`, K-408) 32 MiB kaynak tavanı, 32 MiB hedef toplam tavanı, normal dosya olmayan kaynak/hedef, okuma sırasında boyu değişen kaynak, eylem içinde çağrı ve kaynak/hedef proje sınırı reddi hiçbir bayt yayımlanmadan C013'tür. Atomik yazım arızasının iletisi düştüğü adımı (ör. `yazma kilidi`, `ReplaceFileW`) taşır (K-351). Proje kipinde göreli yol giriş dosyasının klasöründen çözülür (spec/07); hedef klasör yoksa ileti `hedef klasör "…" yok`, kaynak yoksa `"…" bulunamadı` der, `dosya yolu güvenle çözülemedi` yalnız yokluk dışı çözüm hatasıdır (K-382). Paylaşılan veri kökünde (`veri:`, K-394) eksik `veri_kökü` ortam/credential değeri, göreli/bağlı/başkalarınca yazılabilir kök, `..`/mutlak/boş bileşenli yol, ara ya da yaprak sembolik bağ, çok hard-link'li okuma, paylaşılan yazılabilir ata klasörü, `veri-*` yetkinlik reddi ve desteklenmeyen işlem (listeleme, görsel küçültme) de C013'tür; ileti kökün mutlak yolunu taşımaz |
| C014 | **ayrılmış** — eski çalışma zamanı yuvası | Bu kod yeni bir anlam için kullanılamaz |
| C015 | CSV biçim hatası (boş dosya ya da sütun sayısı uyuşmazlığı) | Başlık satırı + eşit hücreli veri satırları (K-062: hücreler Metin okunur) |
| C016 | JSON biçim hatası | `dosyasından okunan veri` yalnız düz nesne okur; iç içe belge için `belgenin json alanlarını almayı dene` kullan. Bu kalıpta hata başarısız `Sonuç`tur; `tür` değerine bak (K-448): `biçim`, `yinelenen_alan`, `derinlik_aşımı` (64), `düğüm_aşımı` (65.536), `boyut_aşımı` (1 MiB), `tür_uyuşmazlığı` (istenen türde değil; önce `json türünü` sor), `aralık` |
| C017 | Sunucu kurulamadı | Kapı boşta mı? Düşük kapılar (<1024) yönetici ister |
| C018 | Ağ isteği başarısız | HTTPS adresini, proje yetkinliğini, tam origin allowlist'ini, DNS sonucunu ve zaman aşımını denetle; düz HTTP yalnız açık `yerel-ağ` içindir. `HTTP isteğini dene` hatasında `hatanın verisi` `tür` taşır (K-450): `istek_reddi`, `kaynak_sınırı`, `ad_çözümleme`, `bağlantı`, `tls`, `zaman_aşımı`, `yanıt_boyutu`, `geçersiz_yanıt`. `tls` türünde `neden` de vardır (K-546): `bilinmeyen_yayıncı` (sunucu ara sertifikayı göndermiyor ya da kök tanınmıyor; `openssl s_client` ile sunulan zinciri say), `ad_uyuşmuyor`, `süresi_dolmuş`, `henüz_geçerli_değil`, `iptal`, `geçersiz_sertifika`, `el_sıkışma`; klasik GET aynı nedeni metnin sonunda `[tls: …]` ile verir |
| C019 | Çağrı derinliği 500'ü aştı | Özyinelemeli adım her seferinde temel duruma yaklaşmalı |
| C020 | Çıkış kodu 0–255 dışında | `programı 0 ile bitir` … `programı 255 ile bitir` (K-069) |
| C021 | Eylem transaction'ı başlatılamadı, tamamlanamadı ya da geri alınamadı | Kalıcı kaynağın yol/izin/bağlantı durumunu denetle; write'ı otomatik tekrarlama. Web adaptörü isteği 503 ile kapatıp worker'ı yaşatır; CLI tanıyı yayar |
| C022 | Web güvenlik adaptörü işlemi reddetti | Güvenli oturum/CSRF desteğini ve başlığa yazılan çerez ya da yerel yönlendirme değerini denetle. Rotadaki ret yalnız o isteği 500 ile bitirir; oturum deposunun yeni kaydı reddetmesi (kapasite, depo IO, kilit) ise C022 değil 503 `web güvenlik durumu güvenle kaydedilemedi` yanıtıdır (spec/12, K-370). İstemcinin yanıt yazımı sırasında kopması C022 değildir: stderr'e tek satır yazılır, worker yaşar (K-327) |
| C023 | Çalışma adımı, çıktı, koleksiyon ya da eşzamanlı görev kaynak bütçesi aşıldı | Sonsuz döngüyü düzelt; işi, çıktıyı veya koleksiyonu daha küçük sonlu parçalara böl |
| C024 | Metin ya da saklanan değer heap bütçesi aşıldı | Zarf canlı saklanan değerleri sayar; düşen değerin payı iade edilir (K-393). Büyük metin ve değer grafiklerini daha küçük çalışma adımlarına böl; canlı tuttuğun liste/sözlük birikimini küçült; döngüde metin biriktirirken parçaları listeye ekleyip sonda `parçaların "" ile birleşmişi` kullan. Web rotasında aşım yalnız o isteği 503 ile bitirir |
| C025 | PostgreSQL sorgusu veya değişikliği başarısız | Hatanın `sqlstate`, `kısıt` ve `tablo` verisini incele; sorgu ve parametreyi düzelt. NULL ve sayı sütunu için `json olarak okumayı dene` kullan (K-452). `db.response_frame_limit` için yanıtı küçült; geçersiz transaction’ı temizleyip yeni bir işlem başlat |
| C026 | PostgreSQL migration veya bağlantı işlemi başarısız | Exact hedefi, `sslmode`, pinned CA ortam değişkenini, havuz kapasitesini ve değişmez migration geçmişini doğrula |
| C027 | COMMIT sonucu istemci tarafından doğrulanamadı; otomatik tekrar güvenli değil | Aynı write'ı körlemesine tekrarlama. Yeni bağlantıda kararlı iş anahtarıyla sonucu uzlaştır; varsa mevcut sonucu benimse, yoksa ürünün idempotency politikasına göre yeni girişim başlat |
| C028 | Kriptografi adaptörü parola özeti ya da TOTP anahtarı üretemedi | `totp adımını almayı dene` Sonucunda kodun doğrulanmadığını bildirir (K-451); `kriptografi` yetkinliğini aç; `<n> rastgele bayt` boyu 1–65536 dışındaysa ya da işletim sistemi üreteci yanıt vermezse de bu koddur (K-460); sır boyu 1–255 dışındaysa, rastgele sır üreten koşu izden yeniden oynatılmak istenirse, X25519 özel anahtarı 32 bayt değilse ve sır dilimi sınır dışına taşarsa da C028'dir; playground üretmez; web'de giriş kovası aşımı C028 değil 429/503 yanıtıdır (spec/12 §5, K-365); "gizli değeri okunamadı" nedeninde systemd credential dosyasını/dizinini spec/23 §K-339'a göre düzelt |
| C029 | E-posta gönderimi başarısız veya teslim sonucu belirsiz; SMTP/host ayrıntıları maskelenir | `e_posta_bağlantı_değişkeni`, exact `ağ_hedefleri`, alıcı ve ekli iletide readonly dosya/başlık sınırlarını denetle; başarısız `dene` sonucu teslim edilmedi garantisi değildir, otomatik tekrar yapma. K-545: Hata verisinin `tür` değerine bak. `geçici_ret` (4xx) ve `kalıcı_ret` (5xx) kesin rettir ve `kod` taşır; `teslim_belirsiz` ileti sonundan sonra yanıt alınamadığını söyler, yineleme alıcıya aynı iletiyi iki kez ulaştırabilir; `bağlantı`, `tls`, `protokol`, `geçersiz`, `ek_reddi` ve `sınır` iletinin sunucuya teslim edilmediği durumlardır. `aşama` gönderimin durduğu adımı verir |
| C030 | Ağ bağlantısı işlemi başarısız ya da bağlantı kalıbı bağlamı dışında | Okuma/yazma ret Sonuç'unda Hata verisinin `tür` değerine bak: `kapandı`, `zaman_aşımı`, `satır_uzun`, `satır_sonu` (çıplak CR/LF), `kodlama`, `kapanıyor` (SIGTERM), `yazılamadı`, `tls` (STARTTLS reddi: aynı pakette gelen düz metin — bağlantı kapanır —, zaten TLS, kimlik yok, el sıkışma başarısız); K-473 ham okumasında ilk bayttan önce EOF `kapandı`, kısmi veriden sonra EOF `eksik` verir. Yarım akışta yeniden komut okuma. K-384 blok/bayt/aktarım: `boyut_aşımı` (`bağlantı_blok_sınırı` ya da bellekte satır sınırı; nokta bloğu sonlandırıcıya kadar tüketilir, literal hiç okunmaz; base64 aktarımında ayrıca 32 MiB kaynak dosya tavanı, bayt yazılmaz), `geçersiz` (negatif bayt sayısı, 1 sn'den kısa okuma süresi), `dosya` (blok dosyası açılamadı/yazılamadı, aktarılacak dosya yok, normal değil ya da dosya sınırı dışında); K-396 satırlı base64 aktarımı (`… dosyasını base64 satırlarıyla bağlantıya aktarmayı dene`, aralıklı `… satırlarının K baytından N baytını …`) aynı türleri kullanır, negatif konum/bayt sayısı `geçersiz`, kodlanmış çıktının sonunu aşan konum hata değil 0 bayttır. Zaman aşımı bağlantıyı kapatmaz; yarıda kalan blok okuma yönünü kapatır (sonraki okumalar `kapandı`). Protokolün uygun yanıtını yaz. `bağlantıya … satırını yaz` cümlesinin hatası yalnız o bağlantıyı kapatır. Kayıtsız dinleyici, ikinci blok, web sunucusuyla birlikte kullanım ve blok dışı kullanım yürütmeyi durdurur (K-381). K-397 giden bağlantı (`adresine bağlanmayı dene`, ADR-173): `hedef_yasak` (`ağ` kapalı, hedef `ağ_hedefleri` `tcp://` listesinde değil, joker 25 dışında ya da çözülen IP'lerden biri public değil/IPv4-mapped — hiç bağlantı açılmaz), `çözülemedi`, `bağlanamadı`, `zaman_aşımı` (bağlanma en çok 30 sn), `zaten_bağlı` (görevin açık giden bağlantısı var; önce `bağlantıyı kapat`), `sınır` (süreçte 16 giden bağlantı), `geçersiz` (`<ana>:<kapı>` biçimi değil; dinleyici görevinde giden bağlantı; TLS istemcisinde sunucu adı ASCII DNS adı değil). İstemci TLS'inde `tls` ayrıca STARTTLS yanıtından sonra gelen şifresiz veriyi (bağlantı kapanır) ve el sıkışma hatasını kapsar; sertifika doğrulama hatası ret değildir, başarı sözlüğünde `doğrulandı=hayır` + `doğrulama_hatası` olarak döner |
| C031 | Listede o sırada öğe yok (sıra 1 ile adet aralığı dışında) | Sırayı `listenin adedi` ile sınırla ya da olmayabilecek öğe için `listenin sıra. öğesini almayı dene` kullan; ret Sonuç'unda Hata kodu `SIRA_DISI` (K-386) |
| C032 | Kodlanmış içerik çözülemedi | `Hata` verisinin `tür` değerine bak (K-389, RFC-0043 Dilim 1): `alfabe` (base64 alfabesi dışında ya da QP'de yazdırılabilir ASCII dışı karakter), `dolgu` (ortada/fazla dolgu, kanonik olmayan dolgu bitleri), `uzunluk` (4'e bölünmeyen base64 — dolgu zorunlu), `kaçış` (QP `=` ardından iki onaltılık hane yok), `satır_sonu` (QP'de çıplak CR/LF), `utf8` (aralıklı metin okumada geçersiz UTF-8 ya da bölünen çok baytlı dizi; ikili içerik için `base64 okumayı dene`), `boyut_aşımı` (çağrı başına çözülen çıktı 1 MiB'ı aşıyor; parçalara bölüp `eklemeyi dene` kullan). `konum` ilk hatalı baytın girdi (utf8'de dosya) içi konumudur; mesaj girdiyi taşımaz. Hedef dosyaya dokunulmamıştır. K-402 (Dilim 2): `base64 çözümünü almayı dene` tek satır alanında CR/LF/boşluk/sekmeyi de `alfabe` sayar, çözülen baytlar geçersiz UTF-8 ise `utf8` ve girdi içi konum; `kod noktası harfini almayı dene` aralık dışı ya da vekil değerde `kod_noktası`; `harfin kod noktası` boş ya da çok harfli metinde yakalanamaz çalışma hatasıdır (metni `harfleri` ile ayır) K-459 (RFC-0050 Dilim A): `onaltılık baytlarını almayı dene` tek sayıda hane, alfabe dışı karakter, baştaki/sondaki ya da çift boşlukta `biçim` verir; `base64 baytlarını almayı dene` K-402 kurallarıyla çözer ama UTF-8 istemez; `utf8 metnini almayı dene` geçersiz dizide `utf8` verir. `Baytlar` çözümünde tavan 16 MiB'tır. Konumlu okuma (`paketin K baytından u16be okumayı dene`, `… N baytını okumayı dene`) içeriğin dışına taşarsa `eksik` (`konum` istenen konumdur), konum ya da bayt sayısı negatifse `aralık` verir; önce `paketin bayt sayısı` ile boyu denetle. Tamsayı yazımı (`boyun u32be baytlarını almayı dene`, Dilim C) değer negatifse ya da biçime sığmıyorsa `aralık` verir; değer kırpılmaz, yazmadan önce aralığı denetle. |
| C033 | DNS sorgusu geçici olarak başarısız (RFC-0044 B1) | Hata verisinin `tür` değerine bak: `zaman_aşımı` (5 sn ya da son tarihin kalanı), `sunucu_hatası` (SERVFAIL — DNSSEC doğrulaması başarısız yanıt dahil —, FORMERR, NOTIMP), `ret` (REFUSED), `ağ` (yerel çözücüye ulaşılamadı ya da `dns_çözücü` bildirilmedi), `boyut_aşımı` (64 kayıt, 4 KiB TXT/TLSA, 8 CNAME), `bütçe`, `geçersiz_ad` (ASCII harf/rakam/`-`/`_`, etiket 1–63, ≤ 253 oktet; paket gönderilmez), `bozuk_yanıt`. Geçici hata "kayıt yok" değildir: posta akışında `451 4.4.3` gibi yeniden dene yanıtı ver. Liste sorgularında kayıt yok/alan yok başarılı boş listedir. `MX yanıtını almayı dene` bu durumları `kayıt_yok` ve `alan_yok` olarak ayırır (K-390/K-397) |
| C034 | Posta kimlik doğrulama ilkeli girdiyi reddetti ya da kamu son ek listesi yok (RFC-0044 B1b/B2b) | DKIM doğrulama ret `Sonuç`unda Hata verisinin `tür` değerine bak: `algoritma_reddedildi` (`rsa-sha1`, RFC 8301), `algoritma_bilinmiyor` (yalnız `rsa-sha256`, `ed25519-sha256`), `anahtar_iptal` (boş `p=`), `anahtar_bozuk` (SPKI/PKCS#1 DER ya da 32 baytlık Ed25519 değil), `anahtar_kısa` (< 1024 bit), `anahtar_uzun` (> 4096 bit), `imza_bozuk` (`b=` base64 değil ya da boyu anahtara uymuyor), `veri_bozuk` (veride CR: satır sonunu `\n` yaz, imza girdisinde CRLF olur). Bunlar DKIM `permerror`dır; imzanın tutmaması ret değil, başarı sözlüğünde `doğrulandı=yanlış` (DKIM `fail`) olarak döner. `kurumsal alanı` proje `kamu_son_ekleri` bildirmeden kullanılırsa yürütme C034 ile durur: listeyi `dns` bildirimiyle birlikte ekle. `dkim gövde özeti` CR içeren gövdede yürütmeyi C034 ile durdurur: kanonik gövdede satır sonunu `\n` yaz (K-390). DKIM imzası (`imzalamayı dene`, K-397) ret `tür` değerleri: `geçersiz` (imza girdisi kâhin önlemini geçmedi: son alan boş `b=` ile biten DKIM-Signature, `v=1`, `bh=` dolu, `h=` `from` içerir, `l=` yok, tek From ve alanı `d=` altında; mesaj nedeni söyler), `anahtar_uyuşmuyor` (`d=`/`s=`/`a=` bildirime uymuyor), `anahtar_bilinmiyor` (ad `dkim_anahtarları`nda yok ya da anahtar yüklenmedi, ör. `dil dene`), `anahtar_dns_uyuşmuyor` ve `anahtar_iptal` (K-413: açılışta DNS'te yayımlanan `p=` uymadığı ya da boş olduğu için anahtar devre dışı; DNS kaydını düzelt, süreci yeniden başlat). Dosyadan gövde özeti (`dosyasının <baş> baytından <kip> kipinde dkim gövde özetini almayı dene`) ret `tür` değerleri: `geçersiz` (kip `simple`/`relaxed` değil ya da baş dosya dışında), `veri_bozuk` (LF'siz CR), `sınır` (gövde 32 MiB üstü), `dosya` (yok, okunamaz ya da izin dışı) |
| C035 | Kripto ilkeli girdiyi reddetti (RFC-0051 Dilim B–C) | `Hata` verisinin `tür` değerine bak: `uzunluk` (X25519 anahtarı 32 bayt değil, HKDF çıktısı 1–255 bayt dışında, ChaCha20 anahtarı 32 ya da nonce 12 bayt değil, mühürlenecek veri çok büyük), `zayıf_anahtar` (karşı ucun açık anahtarı ortak sır üretmiyor; bağlantıyı reddet), `doğrulama` (mühür açılamadı: anahtar, nonce, ek veri ya da mühür uyuşmuyor; veriyi kullanma). Hata içerik taşımaz (K-460) |
| C036 | İşlem değer döndürmeden bitti, ama değeri bekleniyordu | Her koşul yolunda değer döndür ya da işlemin sonuna ortak bir `döndür` ekle; `<Tür> döndürür` bildirimi bu durumu derlemede T042 ile yakalar (K-582) |
| C037 | Sonlu olmayan Kayan değer (`sonsuz`, `sayı değil`) onluğa, tam sayıya ya da JSON'a çevrilemez | Önce `değer sonluysa` ile sına; `ondalığını almayı dene` ve `tam kısmını almayı dene` bu durumu başarısız `Sonuç` olarak verir (K-588) |
| C038 | Süreçte subnormal sayıları sıfırlayan işlemci kipi açık; program yürütülmedi | Zee'yi başlatan programda "flush to zero" ve "denormals are zero" kiplerini kapat (K-588) |
| D001 | `olmalı` koşulu tutmadı | Tanı beklenen/bulunan değerleri gösterir; `dil dene` testte raporlar |
| P001 | `proje.dil` bilinmeyen/tekrarlı alan ya da değer tanımı dışında cümle içeriyor | `proje`, `sürüm`, `morfoloji`, `giriş`, `yetkinlikler`, `ağ_hedefleri`, `yerel_bağımlılıklar`, registry root alanları ve `uzak_bağımlılıklar` alanlarını kullan |
| P002 | Zorunlu proje alanı eksik | Eksik `proje`, `sürüm` veya `giriş` satırını ekle |
| P003 | Proje adı ya da `X.Y.Z` sürümü geçersiz | Boş olmayan ad ve üç sayılı sürüm kullan: `0.1.0` |
| P004 | Giriş mutlak, proje dışına çıkan veya `.dil` olmayan yol | Proje içinde kalan göreli `.dil` yolu kullan |
| P005 | Yerel bağımlılık listesi ya da yollarından biri geçersiz | Göreli proje klasörlerini Metin listesiyle yaz: `yerel_bağımlılıklar "../ortak" listesi olsun` |
| P006 | Yerel bağımlılık klasörü/bildirimi okunamadı | Yolun `proje.dil` taşıyan erişilebilir bir zee projesi olduğunu doğrula |
| P007 | Bağımlılık döngüsü, yinelenen paket adı veya kaynakta kullanılamayan paket adı | Döngüyü kır; her pakete benzersiz, küçük harfli tek Türkçe/Latin tanımlayıcı ad ver (başka alfabe harfi, birleştirici im yok — K-363) |
| P008 | `proje.kilit` eksik ya da kaynak/bildirim grafiğiyle uyuşmuyor | Değişikliği incele, sonra `dil kilitle .` çalıştır |
| P009 | Paket/proje girişi güvenli ve gerçek bir `.dil` kaynağına çözülemedi | Girişi proje içindeki sembolik bağ olmayan bir kaynağa yönelt |
| P010 | Kaldırılmak istenen paket en az bir proje kaynağında hâlâ kullanılıyor | Önce `<ad> paketini kullan` satırını ve pakete bağlı çağrıları kaldır |
| P011 | Projenin sabitlediği morfoloji profili bu derleyicide desteklenmiyor | Derleyiciyi/projeyi uyumlu sürüme getir; v1 için `morfoloji "zee-tr-1" olsun` kullan |
| P012 | Yayıncı anahtarı veya tekrar üretilebilir paket/imza/SBOM/provenance zinciri üretilemedi | Anahtar izin/biçimini, kaynak paket limitlerini ve yerel bağımlılık/sembolik bağ olmadığını denetle; ayrıntı fail-closed nedeni gösterir. Proje adı küçük harfli tek Türkçe/Latin tanımlayıcı olmalı (iç P007); dosya/klasör adı Windows aygıt adı (`CON`, `NUL`, `COM1`…) olamaz, nokta/boşlukla bitemez (K-366) |
| P013 | Registry root/metadata imzası, eşik, sürüm, süre, kanonik biçim, üst rol boyut/özet bağı veya kalıcı geçmiş doğrulanamadı | Registry kök sabitlemesini ve rol metadata zincirini yenile; doğrulanmayan aynayı/cache durumunu kullanma |
| P014 | Exact hedef bulunamadı; targets yayıncı/paket bağı uyuşmadı; sürüm yanked ya da etkin kritik duyurudan etkilendi | Doğru exact sürüm/yayıncıyı seç; yanked/duyuru baypasını yalnız açık gerekçe ve kilit kaydıyla uygula |
| P015 | Yetkinlik listesi/hedefi geçersiz ya da paket üst projenin iznini aşıyor | Yetkinliği ve tam origin'i ana `proje.dil` içinde açıkça onayla; public ağda HTTPS kullan |
| P016 | Registry HTTPS taşıması, içerik-adresli cache veya atomik kalıcı durum işlemi başarısız | Origin/root pin/cache yolunu denetle; bozuk nesneyi kullanma ve güvenilir aynadan yeniden doğrula |
| P017 | Uzak bağımlılık exact `ad@X.Y.Z` değil ya da HTTPS registry/root sabitlemesi eksik/geçersiz | Exact sürüm, HTTPS origin, pozitif root sürümü ve ağ dışı `sha256:` root özetini birlikte bildir |
| P018 | `dinleyiciler` öğesinde TCP için `<ad> <adres>:<kapı>`, UDP için `<ad> udp <adres>:<kapı>` biçimi bozuk, ad veya aynı taşıma türünde adres/kapı yinelenmiş, kapı 0, IPv6 kapsamlı ya da IPv4 eşlemeli, 64'ten fazla öğe | Her dinleyiciyi `"smtp_v4 0.0.0.0:25"` biçiminde, systemd `FileDescriptorName=` ile aynı tekil adla yaz; çift yığında aileye ayrı ad ver |
| P019 | `e_posta_ek_türleri` boş, Metin listesi değil, ek türü kaydında olmayan (makro/yürütülebilir/betik dahil) ya da yinelenen tür | Listeyi kanonik adlarla yaz (pdf, png, jpeg, webp, txt, csv, ics, docx, xlsx, pptx, zip); liste kümeyi tam belirler, varsayılanları da yaz; makro taşıyan ve yürütülebilir türler açılamaz |
| P020 | Bağlantı ayarı (`bağlantı_sınırı`, `uzak_adres_bağlantı_sınırı`, `bağlantı_satır_sınırı`, `bağlantı_boşta_süresi`, `bağlantı_yazma_süresi`, `bağlantı_ömrü`, `bağlantı_dolu_yanıtı`, `bağlantı_blok_sınırı`) aralık dışı, sabit değil, kibar ret satırı ASCII/CR-LF kuralını bozuyor ya da `dinleyiciler` bildirimi yok | Aralıkları tanıdaki gibi yaz; uzak adres sınırı genel sınırı aşamaz; ret satırını en çok 512 baytlık yazdırılabilir ASCII yaz |
| P021 | TLS bildirimi bozuk: `tls_sertifika_değişkeni` / `tls_anahtar_değişkeni` eksik, aynı ya da A-Z/0-9/_ dışı ad; `tls_dinleyicileri` kimliksiz, `dinleyiciler`de olmayan ya da yinelenen ad | Zincir ve anahtar için iki ayrı credential/ortam adı yaz (değerin kendisini değil); implicit TLS dinleyicilerini `dinleyiciler`deki TCP adlarıyla yaz |
| P022 | Boyut ayarı geçersiz: `gövde_aşımı_rotası` ya da `geniş_gövde_rotaları` ögesi `/` ile başlamıyor, 256 baytı aşıyor, sorgu/parça/yüzde/boşluk/denetim karakteri taşıyor ya da yinelenmiş; `geniş_gövde_rotaları` ile `geniş_gövde_sınırı` birlikte değil ya da sınır 65 537–1 048 576 dışında; `veritabanı_parametre_sınırı` 65 536–4 194 304 dışında ya da veritabanı bildirimi yok | Sorgusuz mutlak yol yaz (`gövde_aşımı_rotası "/ileti/cok-buyuk" olsun`; `/` ile biten geniş rota öneklidir); geniş rotaları ve sınırı birlikte, SQL tavanını veritabanı bildirimiyle yaz |
| P023 | Paylaşılan veri kökü bildirimi bozuk: `veri_kökü` A-Z/0-9/_ dışı ya da 128 baytı aşan ad, `veri-okuma`/`veri-yazma` yetkinliği olmadan `veri_kökü`, ana projede `veri_kökü` olmadan `veri-*` yetkinliği ya da paketin `veri_kökü` bildirmesi (kök yalnız ana projeden gelir) | Yolu değil kökün mutlak yolunu taşıyan ortam değişkeninin / systemd credential'ın adını yaz (`veri_kökü "UYGULAMA_DEPO" olsun`); yalnız okuyan hizmete `veri-okuma`, yazan hizmete ayrıca `veri-yazma` ekle; `veri-*` kullanan kütüphane paketi tek başına denetlenirken P023 beklenir: paketi kullanan kök projeden ya da paketi yerel bağımlılık olarak alıp `veri_kökü` bildiren bir test kök projesinden denetle |

## Normatif bölümler

- [01 — Sözcükleme](../spec/01-sozcukleme.md)
- [02 — Dizim](../spec/02-dizim.md)
- [03 — Adlar ve kapsam](../spec/03-adlar-ve-kapsam.md)
- [04 — Türler](../spec/04-turler.md)
- [05 — Değerlendirme](../spec/05-degerlendirme.md)
- [06 — Hata modeli](../spec/06-hata-modeli.md)
- [07 — Birimler ve projeler](../spec/07-birimler.md)
- [08 — Kalıcı dosya IO](../spec/08-kalici-dosya.md)
- [09 — Son tarih ve işbirlikli iptal](../spec/09-son-tarih-ve-iptal.md)
- [10 — Dışa açık işlem sözleşmesi](../spec/10-disari-acik-islem-sozlesmesi.md)
- [11 — Uygulama eylemleri ve web adaptörü](../spec/11-uygulama-eylemleri-ve-web-adaptoru.md)
- [12 — Web güvenlik profili](../spec/12-web-guvenlik-profili.md)
- [13 — Sürümlü morfoloji profili](../spec/13-surumlu-morfoloji-profili.md)
- [14 — Yapılandırılmış eşzamanlılık](../spec/14-yapilandirilmis-eszamanlilik.md)
- [15 — Yapılandırılmış Hata değeri](../spec/15-yapilandirilmis-hata-degeri.md)
- [16 — Keyfî hassasiyetli Ondalık](../spec/16-keyfi-hassasiyetli-ondalik.md)
- [17 — Değer Semantiği ve Gezme](../spec/17-deger-semantigi-ve-gezme.md)
- [18 — Tekrar Üretilebilir Paket Yayını](../spec/18-paket-yayini.md)
- [19 — Registry Metadata Güven Zinciri](../spec/19-registry-metadata-guveni.md)
- [20 — İfade grameri ve katman önceliği](../spec/20-ifade-grameri.md)
- [21 — Deterministik IO izi](../spec/21-deterministik-io-izi.md)
- [22 — Deterministik IO profili](../spec/22-deterministik-io-profili.md)
- [23 — Yetkinlik ve outbound ağ güvenliği](../spec/23-yetkinlik-ve-outbound-guvenligi.md)
- [24 — Kaynak güvenlik profili](../spec/24-kaynak-guvenlik-profili.md)
- [25 — PostgreSQL veri erişimi](../spec/25-postgresql-veri-erisimi.md)
- [26 — Binary yükleme ve dosya yaşam döngüsü](../spec/26-binary-yukleme-ve-dosya-yasam-dongusu.md)
- [27 — Uyumluluk ve sürümleme](../spec/27-uyumluluk-ve-surumleme.md)
- [28 — Görünüm bloğu (TANIMLI — K-212, ADR-085)](../spec/28-gorunum-blogu.md)
- [Kaynak karar kapsamı](../spec/29-test-kapsami.md)
- [Editör analizi ve isteğe bağlı lint](../spec/30-editor-analizi-ve-lint.md)
- [31 — DNS sorgusu ve posta kimlik doğrulama](../spec/31-dns-ve-posta-kimlik-dogrulama.md)
- [32 — İkilik kayan nokta](../spec/32-ikilik-kayan-nokta.md)
