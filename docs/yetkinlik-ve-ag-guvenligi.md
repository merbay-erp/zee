# Yetkinlik ve ağ güvenliği

Zee projeleri dış dünyaya varsayılan olarak kapalı başlar. İzin, kaynak
dosyasındaki bir satırla gizlice değil, projeyi çalıştıran kişinin görebildiği
`proje.dil` bildirimiyle açılır.

## En küçük örnekler

Yalnız proje içindeki bir dosyayı okumak:

```zee
yetkinlikler "dosya-okuma" listesi olsun
ağ_hedefleri boş liste olsun
```

Bir HTTPS API'sine bağlanmak:

```zee
yetkinlikler "ağ" listesi olsun
ağ_hedefleri "https://api.example.com" listesi olsun
```

Yerel geliştirme sunucusuna düz HTTP ile bağlanmak:

```zee
yetkinlikler "ağ", "yerel-ağ" listesi olsun
ağ_hedefleri "http://127.0.0.1:8080" listesi olsun
```

Web uygulaması çalıştırmak:

```zee
yetkinlikler "ağ-sunucusu", "web-oturumu", "kriptografi" listesi olsun
ağ_hedefleri boş liste olsun
```

`ağ-sunucusu` inbound sunucu, `ağ` outbound istemcidir; biri diğerini açmaz.

Yerel PostgreSQL dogfood profili:

```zee
yetkinlikler "veritabanı" listesi olsun
veritabanı_hedefi "postgresql://127.0.0.1:5432/uygulama" olsun
veritabanı_bağlantı_değişkeni "UYGULAMA_DATABASE_URL" olsun
veritabanı_göçleri "göçler" olsun
```

Bağlantı URL'si kaynakta tutulmaz. Loopback geliştirme açık
`sslmode=disable` kullanabilir. Uzak production hedefi kanonik DNS/IP bildirimi,
exact eşleşen `sslmode=require` URL'si ve
`<BAĞLANTI_DEĞİŞKENİ>_TLS_CA_PEM` içinde sabit CA ister. Sistem kökleri,
`hostaddr` ve örtük `prefer` kullanılmaz. Worker başına 4 bağlantılık sınır ve
ayrıntılı işletim kuralları [PostgreSQL TLS/havuz profilindedir](postgresql-tls-havuz-profili.md).

## MX kaydı bulunmadığında

`proje.dil` içinde yalnız yerel doğrulayıcı çözücüyü bildirin.

```zee
yetkinlikler "dns" listesi olsun
dns_çözücü "127.0.0.1:53" olsun
dns_dnssec "zorunlu" olsun
```

`AD için MX yanıtını almayı dene` aynı sorgudan durum, doğrulama,
kanonik ad ve kayıtları verir. [Çalışan örnekte](../dogfood/urun-h/korpus/zm-r006-bos-mx.dil)
yalnız `kayıt_yok` durumunda alanın kendisi örtük MX adayı olur.
`alan_yok` durumunda ve hedefi `.` olan Null MX kaydında bu adım atlanır.
Geçici hata C033'tür. `bilgi` kipinde doğrulama daima yanlıştır.
Ayrı TLSA yanıtı MX yanıtının doğrulamasını göstermez.
[Ayrıntılı sözleşme](../spec/31-dns-ve-posta-kimlik-dogrulama.md).

### Giden bağlantıda DANE-TA

İstemci STARTTLS çağrısında MX adını kullanın. `zincir_*` alanlarına
sunucu ilgisiz bir CA da ekleyebilir. [DANE-TA örneği](../dogfood/urun-h/korpus/zm-f041-dane-ta.dil)
doğrulanmış MX ve TLSA yanıtlarıyla `dane_ta_sha256` veya
`dane_ta_spki_sha256` alanında birebir eşleşme arar. Bu alanlar yalnız
o MX için doğrulanmış sertifika yolunun çapalarını taşır. Eski
izlerde ve uygun yol bulunamadığında boş kalırlar. PKIX sonucu bugün de
`doğrulandı` alanındadır. [Sınırlar](../adr/173-giden-tcp-ve-istemci-starttls.md).

## Neyi korur?

- T054 programın istemediğin bir dış dünya yetkisini kullanacağını çalışmadan
  önce, gerçek kaynak bölgesinde gösterir.
- P015 bozuk izin listesini veya ana uygulamadan daha güçlü olmak isteyen
  paketi proje yüklenirken durdurur.
- Ağ hedefi tam şema+host+port ile eşleşir. Redirect kapalıdır; DNS sonucu
  private/loopback/metadata veya IANA özel-kullanım/geçiş öneklerine kayarsa
  bağlantı kurulmaz.
- Public internet için HTTPS zorunludur. Düz HTTP ve yerel ağ bilinçli ikinci
  onay ister.
- Proje dosya erişimi kök dışına çıkan `..`, mutlak yol ve sembolik bağ
  kaçışını reddeder.
- Binary yaşam döngüsünde listeleme/SHA-256 `dosya-okuma`; no-clobber atomik
  taşıma ve idempotent silme `dosya-yazma` ister. Temp ve final yollar aynı
  proje-kökü/canonical symlink sınırından kaçamaz.

## Profil farkları

`dil çalıştır proje-klasörü` manifesti birebir uygular. `dil çalıştır
--güvenli dosya.dil` çocuk profili olarak yalnız yerel dosyaları açar.
Bildirimsiz tek dosya, eski geliştirici akışını kırmamak için daha geniştir;
yine de public olmayan ağ ve düz HTTP açılmaz.

`AgHedefi` ve `yetkinlik/origin.rs`, şema+DNS/IPv4/IPv6+port kimliğinin tek
sahibidir. K-139'dan itibaren `--web-proxy` production origin'i ile inbound
`Host`, `Forwarded host` ve unsafe `Origin` doğrulaması da bu parser'ı yeniden
kullanır. Böylece outbound allowlist ile web proxy aynı origin yazımına farklı
anlam veremez. Web profili yalnız HTTPS ve loopback proxy bağlantısını kabul
eder; ayrıntı [web production profili](web-production-profili.md) içindedir.

Bu katman, aynı makinedeki kötü niyetli başka bir sürece karşı container
değildir ve paket başına ayrı tenant sağlamaz. Güvenilmeyen kodu güçlü bir OS
sandbox/container içinde çalıştırmak hâlâ host uygulamanın sorumluluğudur.
