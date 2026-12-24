// K-530: istemcinin gerçek `dillsp` ikilisiyle birlikte çalışması.
//   node editors/vscode/test/gercek-sunucu-test.js <dillsp yolu>
"use strict";
const assert = require("assert");
const { spawn } = require("child_process");
const { istemci_olustur } = require("../istemci");

const yol = process.argv[2];
if (!yol) {
  console.error("Kullanım: gercek-sunucu-test.js <dillsp yolu>");
  process.exit(2);
}

(async () => {
  const tanilar = [];
  let cocuk = null;
  let hazir_coz;
  const hazir = new Promise((coz) => (hazir_coz = coz));
  const istemci = istemci_olustur({
    spawn: (...a) => (cocuk = spawn(...a)),
    yol,
    gunluk: (m) => console.log(`günlük: ${m}`),
    hazir: hazir_coz,
    bitti: (b) => console.log("bitti", b),
    bildirim: (method, params) => method === "textDocument/publishDiagnostics" && tanilar.push(params),
  });
  assert.strictEqual(istemci.baslat(), true);
  const yetenek = await hazir;
  assert.strictEqual(yetenek.capabilities.documentFormattingProvider, true);
  const cikis = new Promise((coz) => cocuk.on("exit", (kod) => coz(kod)));

  const uri = "file:///tmp/eklenti-deneme.dil";
  istemci.bildir("textDocument/didOpen", { textDocument: { uri, languageId: "dil", version: 1, text: "bilinmeyeni yaz\n" } });
  for (let i = 0; i < 100 && !tanilar.length; i++) await new Promise((c) => setTimeout(c, 20));
  assert.ok(tanilar.length, "tanı bildirimi gelmeli");
  const ilk = tanilar[tanilar.length - 1].diagnostics[0];
  assert.ok(ilk && Number.isInteger(ilk.severity), "tanı şiddeti sayı olmalı");

  const tamamlama = await istemci.iste("textDocument/completion", { textDocument: { uri }, position: { line: 0, character: 0 } });
  assert.ok(Array.isArray(tamamlama) && tamamlama.length && tamamlama[0].kind === 14);

  istemci.bildir("textDocument/didChange", { textDocument: { uri, version: 2 }, contentChanges: [{ text: "\"merhaba\"     yaz\n" }] });
  const bicim = await istemci.iste("textDocument/formatting", { textDocument: { uri }, options: { tabSize: 4, insertSpaces: true } });
  assert.ok(Array.isArray(bicim) && bicim.length === 1, "biçimleme tek düzenleme döndürmeli");
  assert.strictEqual(bicim[0].newText, "\"merhaba\" yaz\n");

  await istemci.durdur();
  assert.strictEqual(await cikis, 0, "shutdown → exit sonrası çıkış kodu 0 olmalı");
  assert.strictEqual(istemci.durum(), "kapali");
  console.log(`gerçek sunucu: tanı ${ilk.code} şiddet ${ilk.severity}, tamamlama ${tamamlama.length}, biçim ${bicim ? bicim.length : "null"}, çıkış 0`);
})().catch((hata) => {
  console.error(hata.stack);
  process.exit(1);
});
