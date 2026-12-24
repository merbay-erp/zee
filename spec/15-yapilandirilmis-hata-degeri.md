# 15 — Yapılandırılmış Hata değeri

Normatif kaynak: RFC-0008 §3 (geçici kabul), K-091. Durum: **TANIMLI**.

## 1. Değer ve tür

`Sonuç<T>` gösterimi kaynakta tek başarı türü parametresi taşır; hata tarafı
her zaman `Hata`dır. `Hata` birinci sınıf, değişmez bir değerdir ve şu dört
alanı ZORUNLU olarak taşır:

- `kodu: Metin` — `[A-Z][A-Z0-9_]*` biçiminde kararlı etiket;
- `mesajı: Metin` — kullanıcıya gösterilebilir Türkçe açıklama;
- `nedeni: Seçenek<Hata>` — yoksa `yok`, varsa bir alt hata;
- `verisi: Sözlük<Metin, Metin>` — ekleme sırası korunan bağlam.

`Hata`, açık işlem parametresi/dönüşü ve `Hata seçeneği` gibi kapsayıcı tür
yazımlarında kullanılabilir. `sonucun hatası` ifadesinin statik türü Hata'dır;
bu erişim yalnız `başarısızsa` daraltması altında güvenlidir (T036).

## 2. Üretim ve yeniden yayma

Normatif dizim:

```text
<mesaj> hatasını döndür
<KOD> kodlu <mesaj> hatasını [<Hata> nedeniyle] [<Metin sözlüğü> verisiyle] döndür
```

- Eski biçim `GENEL` kodlu, nedensiz ve boş verili Hata üretir.
- `<KOD>` bir metin sabitidir; biçimi S044 ile derlemede doğrulanır.
- Mesaj Metin değilse T032; neden Hata ya da veri Metin sözlüğü değilse T052
  üretilir.
- Neden ve veri birlikteyse kaynak sırası `nedeniyle` → `verisiyle`dir.
- Bir Hata, `<hata> hatasını döndür` ile bütün alanları korunarak yeniden
  yayılabilir. Bu biçime neden/veri eklemek T052'dir; zenginleştirme yeni kodlu
  bir Hata'nın eski Hata'yı neden olarak sarmasıyla yapılır.
- Hata değerleri değişmez ve yalnız yeni hata eski nedeni sarabilir; bu yüzden
  neden zinciri döngü içeremez.

## 3. Erişim, eşleme ve gösterim

`hatanın kodu`, `hatanın mesajı`, `hatanın nedeni`, `hatanın verisi` alanların
normatif erişimleridir; `hatanın sınıfı` türetilmiş erişimdir (§3a). Kod sıradan Metin olduğundan `göre / ise` ile eşlenir.
Neden Seçenek olduğundan `varsa` ile daraltılmadan `değeri` alınamaz.

Geriye uyumluluk ZORUNLUDUR:

- `hata yaz`, `"Hata: " ile hata yaz` ve `hatanın metni` yalnız mesajı verir;
- K-091 öncesi `"..." hatasını döndür` kaynakları aynı kullanıcı çıktısını
  üretir;
- yapılandırılmış alanlar ancak açık erişimle görünür.

`hatanın json metni` şu sabit anahtar sırasında serileşir: `kod`, `mesaj`,
`neden`, `veri`. Neden yoksa JSON `null`, veri yoksa `{}` yazılır. İç içe
neden aynı kuralla özyinelemeli serileşir; veri ekleme sırasını korur.

## 3a. Hata sınıfı (K-462, RFC-0052)

ZORUNLU (K-462): `hatanın sınıfı` bir Metin verir ve değeri şu kapalı
kümedendir: `geçici`, `kalıcı`, `sınır`, `güvenlik`, `kapanış`, `belirsiz`.
Sınıf hata değerinde saklanmaz; `kod` ve `verisi` içindeki `tür`den
türetilir. `hatanın kodu`, `hatanın verisi`, `hatanın json metni` ve `yaz`
çıktıları bu erişimden etkilenmez.

| Sınıf | Anlam | Beklenen karar |
|---|---|---|
| `geçici` | Aynı istek sonra başarılı olabilir | geri çekilerek yeniden dene |
| `kalıcı` | Aynı istek aynı biçimde yine başarısız olur | vazgeç; girdiyi ya da yapılandırmayı düzelt |
| `sınır` | Yerel kaynak ya da boyut sınırı aşıldı | vazgeç ya da küçült; hemen yineleme |
| `güvenlik` | Doğrulama, kimlik ya da güven reddi | vazgeç; veriyi kullanma |
| `kapanış` | Karşı uç ya da süreç kapanıyor | hata sayma; sessizce bitir |
| `belirsiz` | Programın kendi hatası ya da tabloda olmayan çift | program karar verir |

ZORUNLU (K-462): çalışma zamanının ürettiği `kod`/`tür` çiftlerinin sınıfı
aşağıdaki tablodadır. Tabloda olmayan çift ve programın `hatasını döndür`
ile ürettiği hata `belirsiz`dir; hiçbir hata sessizce `geçici` sayılmaz.

Örneğin `"C029" kodlu "dolu" hatasını döndür` yeni bir program hatası üretir.
Sınıfı `belirsiz`dir. Aynı kural, program `verisi` içinde bir çalışma zamanı
`tür`ü verdiğinde de geçerlidir. Var olan bir Hata'nın §2'deki gibi aynen
yeniden yayılması kökenini korur. Yeni bir hata eski hatayı sararsa her
birinin sınıfı ayrı okunur (K-472).

| Kod | `geçici` | `kalıcı` | `sınır` | `güvenlik` | `kapanış` |
|---|---|---|---|---|---|
| C030 | `zaman_aşımı`, `yazılamadı`, `çözülemedi`, `bağlanamadı` | `satır_sonu`, `kodlama`, `dosya`, `geçersiz`, `zaten_bağlı`, `eksik` | `boyut_aşımı`, `satır_uzun`, `sınır` | `tls`, `hedef_yasak` | `kapandı`, `kapanıyor` |
| C018 | `zaman_aşımı`, `bağlantı`, `ad_çözümleme` | `istek_reddi`, `geçersiz_yanıt`; `tür`süz | `kaynak_sınırı`, `yanıt_boyutu` | `tls` | |
| C033 | `zaman_aşımı`, `sunucu_hatası`, `ağ` | `ret`, `geçersiz_ad`, `bozuk_yanıt` | `boyut_aşımı`, `bütçe` | | |
| C032 | | `alfabe`, `dolgu`, `uzunluk`, `satır_sonu`, `kaçış`, `utf8`, `biçim`, `eksik`, `aralık`, `kod_noktası` | `boyut_aşımı` | | |
| C016 | | `biçim`, `yinelenen_alan`, `tür_uyuşmazlığı`, `aralık`; `tür`süz | `boyut_aşımı`, `düğüm_aşımı`, `derinlik_aşımı` | | |
| C034 | | `algoritma_bilinmiyor`, `anahtar_bozuk`, `anahtar_uzun`, `imza_bozuk`, `veri_bozuk`, `anahtar_bilinmiyor`, `geçersiz`, `dosya`, `desteklenmiyor` | `sınır` | `algoritma_reddedildi`, `anahtar_iptal`, `anahtar_kısa`, `anahtar_uyuşmuyor`, `anahtar_dns_uyuşmuyor`, `yetkinlik` | |
| C035 | | `uzunluk` | | `doğrulama`, `zayıf_anahtar` | |
| C013, C022, `DOSYA_OKUMA`, `SAYI_BICIMI`, `ONDALIK_BICIMI`, `SIRA_DISI` | | hepsi | | | |
| C028 | | | | hepsi | |
| C029 | `geçici_ret`, `bağlantı` | `kalıcı_ret`, `geçersiz`, `ek_reddi`, `protokol` | `sınır` | `tls` | |

TANIMLI (K-462): PostgreSQL hatası (C025) `hata_sinifi` taşıyorsa
`db.response_frame_limit` `sınır`, öteki değerler `kalıcı`dır. Taşımıyorsa
SQLSTATE sınıfına bakılır: `08`, `40`, `53`, `57` ve `55P03` `geçici`; `28`
ve `42501` `güvenlik`; `54` `sınır`; öteki bütün SQLSTATE değerleri `kalıcı`.
SQLSTATE de yoksa (bağlantı düzeyi hata) `geçici`dir.

AÇIK (K-462): sınıf kod düzeyinde kaba kalan yerler ayrışmaz: C030 `kapandı`
olağan kapanışı da kopmayı da kapsar; C033 `ağ` çözücüye ulaşılamamayı da
eksik `dns_çözücü` bildirimini de kapsar. Ayrım yeni `tür` ister ve ürün
kanıtına bağlıdır. C029 K-545 ile ayrıştı (spec/23 "SMTP teslim sonucu"):
`teslim_belirsiz` ve `tür` taşımayan C029 tabloda yoktur, sınıfları
`belirsiz`dir. İşletim sistemi
düzeyi ayrımlar, hata sayaçları ve yeni koşul yüklemi yoktur.

## 4. Yerleşik kodlar

V1 çekirdeğinin beklenen hata kodları:

| Üretici | Kod |
|---|---|
| Eski `<mesaj> hatasını döndür` | `GENEL` |
| `dosyasını okumayı dene` | `DOSYA_OKUMA` |
| `sayısını almayı dene` | `SAYI_BICIMI` |
| `ondalığını almayı dene` | `ONDALIK_BICIMI` |

Bu kodlar programların eşleme sözleşmesidir. Bir kodun anlamını değiştirmek ya
da kaldırmak kırıcı değişikliktir; sürüm notu ve semver incelemesi ister.

## 5. Tanıdan ayrım

`Hata`, programın yönetebildiği beklenen dünya hatasıdır. S/A/T/C/D/Ç kodlu
`Tani` derleyici/runtime raporudur; kaynak konumu ve öneri taşır, `Sonuç` içine
örtük çevrilmez. Aynı `kod + mesaj` fikrini paylaşmaları iki katmanın
karıştırıldığı anlamına gelmez.

## 6. Conformance kanıtı

Bir gerçekleme en az şunları aynı anda kanıtlamalıdır:

- kod/mesaj erişimi ve `göre` eşlemesi;
- neden zincirini Seçenek daraltmasıyla açma;
- Metin sözlüğü verisinin korunması ve deterministik JSON;
- üç yerleşik `dene` kodu ile `GENEL` geriye uyumu;
- Hata yeniden yayılırken bütün yapının korunması;
- geçersiz kod için S044, yanlış neden/veri için T052;
- eski Sonuç programlarının aynı insan çıktısını üretmesi.
