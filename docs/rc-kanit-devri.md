# RC kanıtının devri ve bağımsız inceleme

Bir RC paketini incelerken önce **hangi kaynağın hangi kanıtla sınandığını**
belirleyin. Bu belge, teslim alınmış dosyaların incelenmesini kapsar.
[Master kabulü](k508-master.md), RC teknik kabulü, etiket izni ve
[nihai yayın kararı](yayin-kabulu.md) ayrı kayıtlardır.

## Teslim kaydı

**Teslim eden**, özgün paketi, makbuzu ve ham kayıtları depo dışında korur.
**İnceleyen**, kaynak kimliğini ve beklenen özeti teslim edilen dosyalardan
bağımsız olarak doğrular. Aşağıdaki tabloyu her teslim için ayrı doldurun.
Bu tablo insan incelemesinin kaydıdır. Paketin içine eklemeyin.
Araçlar teslim kanalını, kişilerin kimliğini ve yedeklemeyi otomatik
olarak doğrulamaz.

| Alan | Kayda geçirilecek bilgi |
|---|---|
| Kaynak S | Depo, tam commit SHA'sı, Git ağacı, temiz kaynak durumu ve karşılaştırılan master |
| Üretim | Sorumlu kişi, çalışma kimliği ve deneme, ortam, başlangıç ve bitiş zamanı (UTC) |
| Teslim | Teslim eden ve alan, UTC zamanı, paket ve ham kayıtların korunduğu konum |
| Beklenen özet | Özgün `manifest.json` dosyasının SHA-256 değeri, özeti bildiren kişi, bildirim zamanı ve güvenilen kaydın kimliği |
| İnceleme | İnceleyen, tarih, hesaplanan özet, doğrulayıcı çıktısı ve çıkış kodu, köken incelemesinin dayanağı |
| Sonuç | Bütünlük, köken ve sürüm adayı kapısı için ayrı ayrı geçti, reddedildi veya bekliyor kararı, kapı günlüğü ve varsa ret gerekçesi |
| Saklama | Sorumlu, erişim kapsamı, yedek konumu, son geri okuma tarihi ve saklama sonunu belirleyen olay |

Teslim eden, özgün makbuzdaki `manifest_sha256` değerini paket aktarımından
ayrı ve kimliği doğrulanmış bir kanaldan bildirir. Örneğin proje sahibinin
erişimi denetlenen karar kaydında S ile özeti birlikte saklayın. İnceleyen
bu kaynağı, makbuzu ve paketten hesapladığı değeri karşılaştırır. Aynı
dizinden gelen iki dosya birlikte değiştirilebilir. Kimin ürettiğini,
ortamı ve çalışma geçmişini incelemeden yalnız özet eşliğiyle kabul vermeyin.

## Var olan paketi doğrulama

Temiz inceleme ağacının HEAD ve Git ağacını teslim kaydındaki S ile
karşılaştırın. Güncel aday için uzak master da S olmalı. Tarihsel bir
paketi kendi kaynak sürümündeki doğrulayıcıyla inceleyin ve sonucunu
tarihsel olarak işaretleyin.

Aşağıdaki salt okuma denetimi için `PAKET` özgün paket dizininin fiziksel
mutlak yolu, `BEKLENEN` bağımsız kayıttaki ön eksiz 64 küçük onaltılık
hanedir. Kaynak kökünde çalışır. Girdilerdeki programları çalıştırmaz.

```sh
python3 -I -B scripts/rc-kaniti.py check --framework-root "$PWD" \
  --bundle "${PAKET:?paket dizini eksik}" --sha256 "${BEKLENEN:?güvenilir özet eksik}"
```

| Gözlenen sonuç | Anlamı ve işlem |
|---|---|
| `exported-not-release-gate-pass` | Dışa aktarma makbuzu var. Bağımsız denetim ve teknik kabul henüz bekliyor. |
| `validated-integrity-and-policy` ve çıkış 0 | `zee-rc-evidence-check-1` kaydında kaynak, manifest ve dosyalar ilgili kurallarla eşleşti. Çıktıyı ve özeti saklayın. |
| `owned-local-reviewed-not-authenticated` | Doğrulayıcının köken sınırı. Üreticinin kimliğini ve ortamını insan incelemesiyle ayrıca kayda geçirin. |
| Doğrulayıcı çıkışı 2, başka bir hata veya eksik çıktı | Kabulü durdurun. Özgün dosyaları ve hata kaydını koruyun. Beklenen özeti hatalı paketten yeniden belirlemeyin. |
| Sürüm adayı kapısı | Aynı S ve dış paket için tam kapı sonucu ayrıca aranır. Çıkış 0 teknik koşulu karşılar. Başka sonuçta veya kayıt yoksa etiket bekler. |

[Kanıt sözleşmesi](rc-kaniti.md) gereği geçersiz dış paketin yerine
tarihçe veya CI arşivi kullanılamaz. Yerel dosya denetimi özel anahtar,
parola, erişim belirteci veya etiket yetkisi istemez. Teslim kaydına
gizli değerleri ve özel makine yollarını yazmayın.

## Saklama, kayıp ve arşiv sırası

- **Yerel kanıt.** Teslim sorumlusu paketi, makbuzu, günlükleri, inceleme
  kaydını ve kapı sonucunu birlikte saklar. Erişimi sorumlu ve inceleyiciyle
  sınırlar. Ayrı bir konumdaki korumalı yedeği aynı güvenilir özetle geri
  okuyarak denetler. Yedek geri alındığında denetimi tekrarlar.
- **Süre.** Yerel paket için otomatik bir gün sınırı tanımlı değil.
  Aday açık olduğu sürece kayıtları saklayın. Yeniden inceleme veya
  toparlama sürüyorsa kayıtları korumaya devam edin. Aday geri çekildiğinde ya da yayın makbuzu bağımsız olarak
  doğrulandığında saklama kararını proje sahibiyle kayda geçirin. Bu olaylar
  otomatik silme izni vermez. [Kabul ve P29 ZIP'lerinin](yayin-kabulu.md)
  en çok 90 günlük ömrü ve gerçek `expires_at` sınırı ayrı uygulanır.
- **Kayıp.** Özgün baytlar, bağımsız özet veya köken doğrulanamıyorsa
  kabulü durdurun. Yedek yalnız aynı baytların yeniden incelenmesini sağlar.
  Süresi dolan yayın girdisinin yerine geçmez. Kaynak değiştiyse tüm
  kabulleri yeni kaynakta yenileyin. Başarısız denemenin kaydını koruyun.
- **Arşiv.** [ADR-124](../adr/124-exact-kaynak-dis-rc-kaniti.md) uyarınca
  S'nin doğrulanmış sonuçları sonraki arşiv commit'ine (E) S kimliğiyle
  eklenir. S'yi güncel master olarak gerektiren denetimler, yayın veya
  toparlama sürerken E'yi ve diğer değişiklikleri ayrı dalda tutun. Ancak
  S'nin bu işlemleri sonuçlandığında veya aday geri çekildiğinde arşivin
  birleştirilmesini değerlendirin. E yeni bir kaynaktır. Belge değişikliği
  bile S'nin kabulünü E'ye taşımaz.

[Sürüm sırası](surum-runbook.md) uyarınca teknik
kabulden sonra bile proje sahibinin aynı kaynak ve etiket için açık
kararı beklenir. Nihai kararlı yayın kararı ancak imzalı paketler ve
üç P29 raporu incelendikten sonra verilebilir.
