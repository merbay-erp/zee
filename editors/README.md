# Editör entegrasyonları

## dillsp — LSP sunucusu

Hazır pakette gelir: `kur.sh` ve `kur.ps1`, `dil` ile birlikte `dillsp`
ikilisini de aynı klasöre kurar (Unix'te varsayılan `~/.local/bin`). Kurulum
adımları [başlangıç rehberindedir](../docs/baslangic.md#1-kur-bir-kez).
Kaynaktan derlemek istersen: `cd compiler && cargo build --locked --release`
→ `compiler/target/release/dillsp`.
Sunduğu yetenekler: canlı Türkçe tanılar (çoklu, RFC-0010), kalıp kelime
tamamlama, **hover**, **tanıma git** ve **YENİDEN ADLANDIRMA**. Definition ve
F2, K-120'den beri başarılı checker'ın `SymbolId`/`IslemId`/`YapiId` HIR
bağını kullanır: ayrı kapsamdaki aynı yazıma dokunmaz; yerel sembol eklerini
Türkçe uyumla yeniden giydirir (`sayaç→puan`, `sayacı→puanı`); çok kelimeli
işlem adını tek parça değiştirir. Hatalı/belirsiz belgede metin tahmini yapmaz.
Açık belge dışındaki tanım için yarım WorkspaceEdit üretmez; çok-dosyalı
rename dosya kimlikli span kapısına kadar fail-closed kalır.
Ayrıntılı sözleşme [semantic gezinme rehberindedir](../docs/lsp-semantic-gezinme.md).
Birimleri kaynağın klasöründen, yerel paketleri `proje.dil`/`proje.kilit`
grafiğinden çözer.

K-107 güvenlik sınırı: gelen JSON-RPC çerçevesi en çok 8 KiB başlık ve 8 MiB
gövde taşır; tam bir `Content-Length` zorunludur. JSON en çok 128 iç içelik ve
100.000 değer düğümü kabul eder; geçersiz Unicode vekili ya da kaçışsız kontrol
karakteri reddedilir. K-138 sayıları kayıpsız RFC 8259 lexeme'i olarak taşır,
duplicate nesne alanını reddeder ve `-32700/-32600/-32601/-32602` ayrımını
uygular; kimliksiz bildirime response yazmaz. Tam okunmuş UTF-8 dışı gövde
parse error alır ve sonraki çerçeve işlenir. Bozuk çerçevede `dillsp` akışı
tahmin etmeyip kapanır; editör process'i yeniden başlatabilir. Ayrıntı:
[LSP JSON-RPC bakım profili](../docs/lsp-json-rpc-profili.md).

### Helix (`~/.config/helix/languages.toml`)

```toml
[language-server.dillsp]
command = "dillsp"

[[language]]
name = "dil"
scope = "source.dil"
file-types = ["dil"]
comment-token = "#"
indent = { tab-width = 4, unit = "    " }
language-servers = ["dillsp"]
```

### Neovim (0.10+, `init.lua`)

```lua
vim.filetype.add({ extension = { dil = "dil" } })
vim.api.nvim_create_autocmd("FileType", {
  pattern = "dil",
  callback = function()
    vim.lsp.start({ name = "dillsp", cmd = { "dillsp" } })
  end,
})
```

### VS Code

[vscode/](vscode/) sözdizimi renklendirmesi ve elle yazılmış LSP istemcisi verir;
npm bağımlılığı yoktur. Owned `dillsp` ikilisinin mutlak yolunu `dil.lspYolu`
ayarında belirt; kurulum ve protokol kapsamı kendi README'sindedir.

### JetBrains

[jetbrains/](jetbrains/) mevcut K-270 proje launcher'ına bağlanan dar POSIX
LSP4IJ kullanıcı şablonudur. Sözdizimi mevcut VS Code TextMate bundle'ından
alınır; yeni grammar/plugin indirme yoktur. IDE/plugin kurulum ve etkileşim,
boşluklu macro önizlemesi ve Windows kabulü henüz açıktır.
