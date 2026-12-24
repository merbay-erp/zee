# VS Code eklentisi — Türkçe Programlama Dili (.dil)

`.dil` dosyaları için:

- sözdizimi renklendirme, `#` yorum kısayolu (Cmd+/), tırnak tamamlama,
  blok kelimelerinden sonra otomatik girinti;
- **canlı Türkçe tanılar** (yazarken altını çizer, kod + öneriyle),
- **hover** (kalıp kelimesine açıklama + örnek; ada, tanım satırı),
- **tanıma git** (`SymbolId`/`IslemId`/`YapiId` HIR bağıyla doğru kapsama),
- **yeniden adlandırma (F2)** — yalnız seçilen semantic kimlik; ekler Türkçe
  uyumla yeniden giydirilir, çok kelimeli işlem adı birlikte değişir
  (`sayaç`→`puan` ⇒ `sayacı`→`puanı`; K-072); başka dosyadaki tanım için
  eksik tek-dosya düzenlemesi üretmez,
- **tamamlama** (kalıp kelimeleri),
- **belgeyi biçimlendir** (`dillsp` biçimleyicisi; kaydederken biçimleme VS
  Code'un kendi `editor.formatOnSave` ayarıyla açılır).

Uyarılar uyarı, hatalar hata olarak görünür. Dil sunucusu beklenmedik biçimde
kapanırsa eklenti sınırlı sayıda yeniden başlatır, açık belgeleri yeniden
gönderir ve bekleyen istekleri kapatır; ayrıntı "dil" çıktı kanalındadır.
Güvenilmeyen çalışma alanında `dil.lspYolu` yalnız kullanıcı ayarından okunur.

LSP istemcisi elle yazılmıştır ([extension.js](extension.js)) — npm
bağımlılığı YOKTUR; protokol birlikte-çalışması gerçek `dillsp` ikilisine
karşı test edilmiştir.

## Kurulum (marketplace'e çıkmadan)

1. [Kanonik teslim/kurulum](../../docs/surum-runbook.md) ile sahipli prefix'e
   kurulan `dillsp` ikilisinin mutlak yolunu VS Code ayarlarına açıkça ver:

```json
{
  "dil.lspYolu": "/absolute/owned/prefix/bin/dillsp"
}
```

Örnekteki yolu kendi doğrulanmış kurulumuna göre değiştir. Geliştirme için ayrı
owned checkout'ta `cd compiler && cargo build --locked --release --bin dillsp`
sonrası `compiler/target/release/dillsp` mutlak yolu da seçilebilir; bu kanonik
iki temiz klon teslim/kurulum kabulü yerine geçmez. Global PATH veya ayrıcalıklı
kopyalama gerekmez. Eksik/bozuk seçimi başka bir compiler ile değiştirme.

2. Paketi üret ve kur (depo kökünde; yalnız Python 3 ister, npm gerekmez):

```bash
python3 scripts/vsix-uret.py --cikti /tmp/zee-vsix
code --install-extension /tmp/zee-vsix/zee-dil.dil-vscode-0.2.0.vsix
```

Üretim tekrarlanabilirdir: aynı kaynak her koşuda bayt bayt aynı arşivi verir
ve yanına `.sha256` dosyası yazılır. Paket imzalı değildir; kimliği bu özet ve
üretildiği kaynak commit'idir. Geliştirirken klasörü doğrudan da
bağlayabilirsin: `ln -s "$(pwd)" ~/.vscode/extensions/zee-dil.dil-vscode-0.2.0`.

VS Code'u yeniden başlat; `.dil` dosyası aç.

## Sürüm uyumu

| Eklenti | `dillsp` | Kanıt |
|---|---|---|
| 0.2.0 | 1.0.5 (macOS arm64 yayın ikilisi) | `test/gercek-sunucu-test.js`, 23 Aralık 2026, elle |
| 0.2.0 | geliştirme (`master`) | aynı test, her CI koşusunda (Linux) |

Eklenti yalnız LSP'nin başlatma, tam metin eşitleme, tanı, hover, tanıma git,
yeniden adlandırma, tamamlama ve biçimleme iletilerini kullanır; `dil` CLI'ına
doğrudan bağlı değildir. Tabloda olmayan eşleşme denenmemiştir. Güncel
1.1.0 yayın ikilisi, daha eski `dillsp` sürümleri ve Linux/Windows yayın
ikilileri bu tabloya girmedi.

## Kapsam notları

- TextMate grammar'ı ayrıştırıcıyla birebir aynı kelime kümesini kullanır;
  yeni kalıp eklenince [syntaxes/dil.tmLanguage.json](syntaxes/dil.tmLanguage.json)
  güncellenmelidir (kaynak: `compiler/src/ayristirici.rs`).
- Belge eşitleme tam metindir (textDocumentSync: 1) — dosyalar küçükken
  (eğitim ölçeği) doğru ve basit olan bu.
- Yeniden adlandırma mevcut semantic sözleşmeyle sunulur. Artımlı eşitleme bu
  istemciye eklenmiş sayılmaz.
- Testler: `node editors/vscode/test/eklenti-test.js` sahte süreç ve sahte
  `vscode` modülüyle; `node editors/vscode/test/gercek-sunucu-test.js <dillsp>`
  gerçek ikiliyle koşar; `python3 scripts/tests/vsix-uret-test.py` paketin
  içeriğini ve tekrarlanabilirliğini denetler. Gerçek VS Code Extension Host
  kabulü ve ikinci bir LSP istemcisiyle deneme yapılmadı; paket Marketplace'te
  yayımlı değildir ve sürüm arşivlerine girmez.
