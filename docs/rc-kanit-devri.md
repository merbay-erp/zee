# RC kanıtının devri ve bağımsız inceleme

Bir RC paketini incelerken önce **hangi kaynağın hangi kanıtla sınandığını**
belirle. Bu rehber, teslim alınmış dosyaların incelenmesini kapsar. Paketin
üretimi [dış kanıt sözleşmesinde](rc-kaniti.md) anlatılır. Master kabulü, RC
teknik kabulü, etiket izni ve [yayın kararı](yayin-kabulu.md) ayrı kayıtlardır;
biri diğerinin yerine geçmez.

## Teslim kaydı

**Teslim eden** özgün paketi, makbuzu ve ham kayıtları depo dışında korur.
**İnceleyen** kaynak kimliğini ve beklenen özeti, teslim edilen dosyalardan
bağımsız bir kayıttan alır. İki rolü aynı kişi üstleniyorsa bunu kayda yaz;
böyle bir inceleme ikinci bir kişinin incelemesi sayılmaz.

Aşağıdaki tabloyu her teslim için ayrı doldur ve paketin içine ekleme.
Araçlar teslim kanalını, kişilerin kimliğini ve yedeklemeyi doğrulamaz.

| Alan | Kayda geçirilecek bilgi |
|---|---|
| Kaynak S | Depo, tam commit SHA'sı, Git ağacı ve ağacın temiz olduğu |
| Üretim | Sorumlu kişi, ortam, başlangıç ve bitiş zamanı (UTC) |
| Teslim | Teslim eden ve alan, zaman (UTC), paketin ve ham kayıtların yeri |
| Beklenen özet | Özgün `manifest.json` dosyasının SHA-256 değeri, bildiren kişi, zamanı ve alındığı kayıt |
| İnceleme | İnceleyen, tarih, doğrulayıcı çıktısı ve çıkış kodu, köken incelemesinin dayanağı |
| Sonuç | Bütünlük, köken ve sürüm adayı kapısı için ayrı ayrı geçti, reddedildi veya bekliyor |
| Saklama | Sorumlu, erişim kapsamı, yedeğin yeri ve son geri okuma tarihi |

Teslim eden, makbuzdaki `manifest_sha256` değerini paketten ayrı ve kimliği
doğrulanmış bir kanaldan bildirir. Aynı dizinden gelen paket ve makbuz birlikte
değiştirilebilir; bu yüzden ikisinin uyuşması tek başına yeterli değildir.
Özet eşliği üreticiyi, ortamı ve çalışma geçmişini de göstermez.

## Paketi doğrulama

Temiz inceleme ağacının HEAD'i teslim kaydındaki S olmalıdır. Tarihsel bir
paketi [kendi kaynak commit'indeki](fuzz-rc.md#tarihsel-kayıtlar-hangi-kurala-göre-doğrulanır)
doğrulayıcıyla incele ve sonucunu tarihsel olarak işaretle.

`PAKET` paket dizininin mutlak yolu, `BEKLENEN` bağımsız kayıttaki 64 küçük
onaltılık hanedir. Komut kaynak kökünde çalışır, dosyaları yalnız okur.

```sh
python3 -I -B scripts/rc-kaniti.py check --framework-root "$(pwd -P)" \
  --bundle "${PAKET:?paket dizini eksik}" --sha256 "${BEKLENEN:?beklenen özet eksik}"
```

| Gözlenen sonuç | Anlamı |
|---|---|
| `exported-not-release-gate-pass` | Paket yeni dışa aktarıldı. Denetim ve teknik kabul bekliyor. |
| `validated-integrity-and-policy`, çıkış 0 | Kaynak, manifest ve dosyalar kurallarla eşleşti. Çıktıyı sakla. |
| `owned-local-reviewed-not-authenticated` | Araç üreticinin kimliğini doğrulamadı. Kökeni ayrıca incele. |
| Çıkış 2, başka bir hata veya eksik çıktı | Kabulü durdur. Dosyaları ve hatayı koru. Beklenen özeti bu paketten yeniden türetme. |

Bu denetim [sürüm adayı kapısının](guvenlik-surum-kapisi.md) yerine geçmez.
Etiket için aynı S ve aynı paketle tam kapının da çıkış 0 vermesi gerekir.
Geçersiz bir dış paketin yerine tarihçe veya CI arşivi kullanılamaz.

Teslim kaydına parola, özel anahtar, erişim belirteci veya özel makine yolu
yazma. Doğrulama bunların hiçbirini istemez.

## Saklama, kayıp ve arşiv

- **Saklama.** Paketi, makbuzu, günlükleri, inceleme kaydını ve kapı sonucunu
  birlikte sakla. Ayrı bir yerde yedek tut ve yedeği aynı beklenen özetle geri
  okuyarak denetle. Yerel paket için otomatik bir süre sınırı yoktur. Aday
  açıkken veya yayın incelenirken kayıtlar korunur. Yayının doğrulanması ya da
  adayın geri çekilmesi silme izni vermez; bu karar proje sahibinindir.
  GitHub'daki kabul ve P29 arşivlerinin [ayrı süre sınırı](yayin-kabulu.md#kesinti-saklama-ve-yeniden-kabul) vardır.
- **Kayıp.** Özgün baytlar, bağımsız özet veya köken doğrulanamıyorsa kabulü
  durdur. Yedek yalnız aynı baytların yeniden incelenmesini sağlar. Kaynak
  değiştiyse kabulleri yeni kaynakta baştan yürüt. Başarısız denemenin
  kaydını silme.
- **Arşiv.** [ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) uyarınca S'nin
  sonuçları sonraki arşiv commit'i E'ye S kimliğiyle eklenir. E yeni bir
  kaynaktır; S'nin kabulünü devralmaz. Kararlı etiket gönderildikten sonra
  yayın doğrulanana kadar master'a hiçbir değişiklik birleştirilmez. E de bu
  süre boyunca ayrı dalda bekler.
