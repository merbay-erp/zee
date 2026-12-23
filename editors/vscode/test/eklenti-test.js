// K-530: eklenti istemcisinin süreç yaşam döngüsü ve VS Code eşlemeleri.
// Sahte süreç ve sahte `vscode` modülüyle koşar; gerçek VS Code kabulü DEĞİLDİR.
//   node editors/vscode/test/eklenti-test.js
"use strict";
const assert = require("assert");
const { EventEmitter } = require("events");
const Module = require("module");
const path = require("path");
const { istemci_olustur, ISTEK_SURESI_MS, KAPANIS_SURESI_MS, YENIDEN_DENEME } = require("../istemci");

// --- sahte zamanlayıcı: süreler elle ilerletilir ---
function saat() {
  let simdi = 0;
  let sira = 0;
  const isler = new Map();
  return {
    setTimeout: (is, sure) => {
      isler.set(++sira, { is, an: simdi + sure });
      return sira;
    },
    clearTimeout: (kimlik) => isler.delete(kimlik),
    simdi: () => simdi,
    ilerlet(sure) {
      const hedef = simdi + sure;
      for (;;) {
        const sirada = [...isler.entries()].filter(([, k]) => k.an <= hedef).sort((a, b) => a[1].an - b[1].an)[0];
        if (!sirada) break;
        isler.delete(sirada[0]);
        simdi = sirada[1].an;
        sirada[1].is();
      }
      simdi = hedef;
    },
  };
}

// --- sahte süreç ---
function sahte_surec() {
  const surec = new EventEmitter();
  surec.stdin = new EventEmitter();
  surec.stdout = new EventEmitter();
  surec.stderr = new EventEmitter();
  surec.gelen = [];
  surec.olduruldu = false;
  surec.yazma_hatasi = null;
  surec.stdin.write = (metin) => {
    if (surec.yazma_hatasi) throw surec.yazma_hatasi;
    surec.gelen.push(JSON.parse(metin.slice(metin.indexOf("\r\n\r\n") + 4)));
  };
  surec.kill = () => {
    surec.olduruldu = true;
  };
  surec.yanitla = (mesaj) => {
    const govde = JSON.stringify(mesaj);
    surec.stdout.emit("data", Buffer.from(`Content-Length: ${Buffer.byteLength(govde)}\r\n\r\n${govde}`));
  };
  surec.yontemler = () => surec.gelen.map((m) => m.method);
  return surec;
}

function ortam(ek) {
  const s = saat();
  const surecler = [];
  const olaylar = [];
  const gunluk = [];
  const istemci = istemci_olustur({
    spawn: () => {
      if (ek && ek.spawn_hatasi) throw new Error("spawn EACCES");
      const surec = sahte_surec();
      surecler.push(surec);
      return surec;
    },
    yol: "dillsp",
    gunluk: (m) => gunluk.push(m),
    hazir: () => olaylar.push("hazir"),
    bitti: (b) => olaylar.push(b),
    bildirim: (method, params) => olaylar.push({ method, params }),
    setTimeout: s.setTimeout,
    clearTimeout: s.clearTimeout,
    simdi: s.simdi,
  });
  return { s, surecler, olaylar, gunluk, istemci };
}

const bir_tur = () => new Promise((coz) => setImmediate(coz));

async function hazirla(o) {
  o.istemci.baslat();
  const surec = o.surecler[o.surecler.length - 1];
  const ilk = surec.gelen[0];
  assert.strictEqual(ilk.method, "initialize");
  surec.yanitla({ jsonrpc: "2.0", id: ilk.id, result: { capabilities: {} } });
  await bir_tur();
  return surec;
}

const testler = [];
const test = (ad, is) => testler.push([ad, is]);

test("initialize yanıtından önce bildirim ve istek gitmez; sonra initialized gider", async () => {
  const o = ortam();
  o.istemci.baslat();
  const surec = o.surecler[0];
  assert.strictEqual(o.istemci.durum(), "baslatiliyor");
  assert.strictEqual(o.istemci.bildir("textDocument/didOpen", {}), false);
  assert.strictEqual(await o.istemci.iste("textDocument/hover", {}), null);
  assert.deepStrictEqual(surec.yontemler(), ["initialize"]);
  surec.yanitla({ jsonrpc: "2.0", id: surec.gelen[0].id, result: null });
  await bir_tur();
  assert.strictEqual(o.istemci.durum(), "hazir");
  assert.deepStrictEqual(surec.yontemler(), ["initialize", "initialized"]);
  assert.deepStrictEqual(o.olaylar, ["hazir"]);
});

test("süreç çıkınca bekleyen bütün istekler tam bir kez kapanır", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  let kapanan = 0;
  const sozler = [1, 2, 3].map(() => o.istemci.iste("textDocument/hover", {}).then((d) => (kapanan++, d)));
  assert.strictEqual(o.istemci.bekleyen_sayisi(), 3);
  surec.emit("exit", 1, null);
  surec.emit("exit", 1, null);
  surec.emit("error", new Error("geç hata"));
  assert.deepStrictEqual(await Promise.all(sozler), [null, null, null]);
  assert.strictEqual(kapanan, 3);
  assert.strictEqual(o.istemci.bekleyen_sayisi(), 0);
  assert.strictEqual(o.istemci.durum(), "bekliyor");
});

test("yanıt gecikirse istek süre aşımıyla kapanır; geç yanıt yok sayılır", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  const soz = o.istemci.iste("textDocument/hover", {});
  const kimlik = surec.gelen[surec.gelen.length - 1].id;
  o.s.ilerlet(ISTEK_SURESI_MS);
  assert.strictEqual(await soz, null);
  surec.yanitla({ jsonrpc: "2.0", id: kimlik, result: { contents: { value: "geç" } } });
  assert.strictEqual(o.istemci.bekleyen_sayisi(), 0);
  assert.strictEqual(o.istemci.durum(), "hazir");
});

test("iptal edilen istek kapanır ve sunucuya iptal bildirilir", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  let iptal_et;
  const soz = o.istemci.iste("textDocument/hover", {}, { iptal: { onCancellationRequested: (is) => (iptal_et = is) } });
  iptal_et();
  iptal_et();
  assert.strictEqual(await soz, null);
  assert.strictEqual(surec.yontemler().filter((m) => m === "$/cancelRequest").length, 1);
});

test("hata yanıtı null döner; geçersiz JSON ve başlıksız çerçeve akışı bozmaz", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  const hata = o.istemci.iste("textDocument/rename", {});
  surec.yanitla({ jsonrpc: "2.0", id: surec.gelen[surec.gelen.length - 1].id, error: { code: -32602 } });
  assert.strictEqual(await hata, null);
  surec.stdout.emit("data", Buffer.from("Content-Length: 3\r\n\r\n{{{"));
  surec.stdout.emit("data", Buffer.from("X-Baska: 1\r\n\r\n"));
  const soz = o.istemci.iste("textDocument/hover", {});
  const govde = JSON.stringify({ jsonrpc: "2.0", id: surec.gelen[surec.gelen.length - 1].id, result: { tamam: true } });
  const cerceve = Buffer.from(`Content-Length: ${Buffer.byteLength(govde)}\r\n\r\n${govde}`);
  surec.stdout.emit("data", cerceve.slice(0, 9));
  surec.stdout.emit("data", cerceve.slice(9));
  assert.deepStrictEqual(await soz, { tamam: true });
});

test("beklenmeyen çıkışta sınırlı gecikmeyle yeniden başlar ve hazir yeniden çağrılır", async () => {
  const o = ortam();
  let surec = await hazirla(o);
  surec.emit("exit", 1, null);
  assert.strictEqual(o.surecler.length, 1);
  o.s.ilerlet(YENIDEN_DENEME[0] - 1);
  assert.strictEqual(o.surecler.length, 1);
  o.s.ilerlet(1);
  assert.strictEqual(o.surecler.length, 2);
  surec = o.surecler[1];
  surec.yanitla({ jsonrpc: "2.0", id: surec.gelen[0].id, result: {} });
  await bir_tur();
  assert.deepStrictEqual(o.olaylar.filter((e) => e === "hazir").length, 2);
  assert.strictEqual(o.istemci.durum(), "hazir");
});

test("eski sürecin yanıtı yeni sürecin isteğini kapatmaz", async () => {
  const o = ortam();
  const eski = await hazirla(o);
  eski.emit("exit", 1, null);
  o.s.ilerlet(YENIDEN_DENEME[0]);
  const yeni = o.surecler[1];
  yeni.yanitla({ jsonrpc: "2.0", id: yeni.gelen[0].id, result: {} });
  await bir_tur();
  const soz = o.istemci.iste("textDocument/hover", {});
  const kimlik = yeni.gelen[yeni.gelen.length - 1].id;
  eski.yanitla({ jsonrpc: "2.0", id: kimlik, result: { kaynak: "eski" } });
  assert.strictEqual(o.istemci.bekleyen_sayisi(), 1);
  yeni.yanitla({ jsonrpc: "2.0", id: kimlik, result: { kaynak: "yeni" } });
  assert.deepStrictEqual(await soz, { kaynak: "yeni" });
});

test("art arda çıkışta deneme sınırı dolunca durur ve bir kez bildirir", async () => {
  const o = ortam();
  o.istemci.baslat();
  for (let i = 0; i < YENIDEN_DENEME.length; i++) {
    o.surecler[o.surecler.length - 1].emit("exit", 1, null);
    o.s.ilerlet(YENIDEN_DENEME[i]);
  }
  assert.strictEqual(o.surecler.length, YENIDEN_DENEME.length + 1);
  o.surecler[o.surecler.length - 1].emit("exit", 1, null);
  o.s.ilerlet(60000);
  assert.strictEqual(o.surecler.length, YENIDEN_DENEME.length + 1);
  assert.strictEqual(o.istemci.durum(), "basarisiz");
  assert.strictEqual(o.olaylar.filter((e) => e.yeniden === false).length, 1);
  assert.strictEqual(await o.istemci.iste("textDocument/hover", {}), null);
});

test("ikili bulunamazsa ya da spawn atarsa yeniden denenmez", async () => {
  const o = ortam();
  o.istemci.baslat();
  o.surecler[0].emit("error", Object.assign(new Error("yok"), { code: "ENOENT" }));
  o.s.ilerlet(60000);
  assert.strictEqual(o.surecler.length, 1);
  assert.strictEqual(o.istemci.durum(), "basarisiz");
  assert.deepStrictEqual(o.olaylar, [{ baslatilamadi: true, yeniden: false }]);
  const p = ortam({ spawn_hatasi: true });
  assert.strictEqual(p.istemci.baslat(), false);
  assert.strictEqual(p.istemci.durum(), "basarisiz");
});

test("yazma hatası (EPIPE) isteği kapatır, süreç olayı beklenir", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  surec.yazma_hatasi = Object.assign(new Error("write EPIPE"), { code: "EPIPE" });
  assert.strictEqual(await o.istemci.iste("textDocument/hover", {}), null);
  surec.stdin.emit("error", surec.yazma_hatasi);
  assert.strictEqual(o.istemci.bekleyen_sayisi(), 0);
  assert.ok(o.gunluk.some((m) => m.includes("EPIPE")));
});

test("normal kapanış: exit yalnız shutdown yanıtından sonra gider; yeniden başlatma olmaz", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  const kapanis = o.istemci.durdur();
  assert.deepStrictEqual(surec.yontemler().slice(-1), ["shutdown"]);
  assert.ok(!surec.yontemler().includes("exit"));
  surec.yanitla({ jsonrpc: "2.0", id: surec.gelen[surec.gelen.length - 1].id, result: null });
  await kapanis;
  assert.deepStrictEqual(surec.yontemler().slice(-2), ["shutdown", "exit"]);
  surec.emit("exit", 0, null);
  o.s.ilerlet(60000);
  assert.strictEqual(o.istemci.durum(), "kapali");
  assert.strictEqual(o.surecler.length, 1);
  assert.strictEqual(surec.olduruldu, false);
  assert.ok(!o.olaylar.some((e) => e && e.yeniden !== undefined));
});

test("shutdown yanıtı gelmezse exit gönderilmez, süreç sonlandırılır", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  const kapanis = o.istemci.durdur();
  o.s.ilerlet(KAPANIS_SURESI_MS);
  await kapanis;
  assert.ok(!surec.yontemler().includes("exit"));
  assert.strictEqual(surec.olduruldu, true);
});

test("stderr günlüğe gider ve bildirimler iletilir", async () => {
  const o = ortam();
  const surec = await hazirla(o);
  surec.stderr.emit("data", Buffer.from("uyarı satırı\n"));
  assert.ok(o.gunluk.includes("uyarı satırı"));
  surec.yanitla({ jsonrpc: "2.0", method: "textDocument/publishDiagnostics", params: { uri: "file:///a.dil", diagnostics: [] } });
  assert.strictEqual(o.olaylar[o.olaylar.length - 1].method, "textDocument/publishDiagnostics");
});

// --- yapıştırıcı katman: sahte vscode modülü ---
function sahte_vscode(guvenilir, ayarlar) {
  const kayitlar = {};
  const dinleyiciler = {};
  const uyarilar = [];
  const tani_kumesi = new Map();
  const kaydet = (ad) => (dil, saglayici) => ((kayitlar[ad] = saglayici), { dispose() {} });
  const olay = (ad) => (is) => ((dinleyiciler[ad] = is), { dispose() {} });
  class Range {
    constructor(a, b, c, d) {
      Object.assign(this, { a, b, c, d });
    }
  }
  const vscode = {
    DiagnosticSeverity: { Error: 0, Warning: 1, Information: 2, Hint: 3 },
    CompletionItemKind: { Text: 0, Keyword: 13, Function: 2 },
    Range,
    Diagnostic: class {
      constructor(range, message, severity) {
        Object.assign(this, { range, message, severity });
      }
    },
    CompletionItem: class {
      constructor(label, kind) {
        Object.assign(this, { label, kind });
      }
    },
    TextEdit: { replace: (range, newText) => ({ range, newText }) },
    Hover: class {},
    MarkdownString: class {},
    Location: class {},
    WorkspaceEdit: class {},
    Uri: { parse: (u) => u },
    window: {
      showWarningMessage: (m) => uyarilar.push(m),
      createOutputChannel: () => ({ appendLine() {}, dispose() {} }),
    },
    languages: {
      createDiagnosticCollection: () => ({
        set: (u, t) => tani_kumesi.set(u, t),
        delete: (u) => tani_kumesi.delete(u),
        clear: () => tani_kumesi.clear(),
        dispose() {},
      }),
      registerHoverProvider: kaydet("hover"),
      registerDefinitionProvider: kaydet("tanim"),
      registerRenameProvider: kaydet("ad"),
      registerCompletionItemProvider: kaydet("tamamlama"),
      registerDocumentFormattingEditProvider: kaydet("bicim"),
    },
    workspace: {
      isTrusted: guvenilir,
      textDocuments: [],
      getConfiguration: () => ({
        get: (ad, varsayilan) => ayarlar.workspaceValue || ayarlar.globalValue || varsayilan,
        inspect: () => ({ defaultValue: "dillsp", ...ayarlar }),
      }),
      onDidOpenTextDocument: olay("ac"),
      onDidChangeTextDocument: olay("degis"),
      onDidCloseTextDocument: olay("kapat"),
      onDidGrantWorkspaceTrust: olay("guven"),
    },
  };
  return { vscode, kayitlar, dinleyiciler, uyarilar, tani_kumesi };
}

function eklentiyi_yukle(sahte, surecler) {
  const asil = Module._load;
  const yol = path.join(__dirname, "..", "extension.js");
  delete require.cache[yol];
  Module._load = function (istek, ...kalan) {
    if (istek === "vscode") return sahte.vscode;
    if (istek === "child_process") {
      return {
        spawn: (ikili) => {
          const surec = sahte_surec();
          surec.ikili = ikili;
          surecler.push(surec);
          return surec;
        },
      };
    }
    return asil.call(this, istek, ...kalan);
  };
  try {
    return require(yol);
  } finally {
    Module._load = asil;
  }
}

test("tanı şiddeti ve tamamlama türü LSP değerinden eşlenir", async () => {
  const sahte = sahte_vscode(true, {});
  const eklenti = eklentiyi_yukle(sahte, []);
  assert.deepStrictEqual([1, 2, 3, 4, undefined, 9].map(eklenti.siddet_cevir), [0, 1, 2, 3, 0, 0]);
  assert.deepStrictEqual([14, 3, undefined, 0, 99].map(eklenti.tamamlama_turu), [13, 2, 0, 0, 0]);
});

test("güvenilmeyen çalışma alanı dil sunucusu yolunu seçemez", async () => {
  const guvensiz = eklentiyi_yukle(sahte_vscode(false, { workspaceValue: "/tmp/kotu", globalValue: "/kullanici/dillsp" }), []);
  assert.strictEqual(guvensiz.lsp_yolu(), "/kullanici/dillsp");
  const varsayilan = eklentiyi_yukle(sahte_vscode(false, { workspaceValue: "/tmp/kotu" }), []);
  assert.strictEqual(varsayilan.lsp_yolu(), "dillsp");
  const guvenli = eklentiyi_yukle(sahte_vscode(true, { workspaceValue: "/proje/dillsp" }), []);
  assert.strictEqual(guvenli.lsp_yolu(), "/proje/dillsp");
  const paket = require("../package.json");
  assert.deepStrictEqual(paket.capabilities.untrustedWorkspaces.restrictedConfigurations, ["dil.lspYolu"]);
  assert.strictEqual(paket.capabilities.untrustedWorkspaces.supported, "limited");
});

test("etkinleşince sağlayıcılar kaydolur, açık belge hazır olunca gönderilir, uyarı hata görünmez", async () => {
  const sahte = sahte_vscode(true, {});
  const belge = { languageId: "dil", version: 3, uri: { toString: () => "file:///a.dil" }, getText: () => "x 1 olsun" };
  sahte.vscode.workspace.textDocuments = [belge, { languageId: "markdown" }];
  const surecler = [];
  const eklenti = eklentiyi_yukle(sahte, surecler);
  eklenti.activate({ subscriptions: [] });
  assert.deepStrictEqual(Object.keys(sahte.kayitlar).sort(), ["ad", "bicim", "hover", "tamamlama", "tanim"]);
  const surec = surecler[0];
  assert.deepStrictEqual(surec.yontemler(), ["initialize"]);
  sahte.dinleyiciler.ac(belge);
  assert.deepStrictEqual(surec.yontemler(), ["initialize"]);
  surec.yanitla({ jsonrpc: "2.0", id: surec.gelen[0].id, result: {} });
  await bir_tur();
  assert.deepStrictEqual(surec.yontemler(), ["initialize", "initialized", "textDocument/didOpen"]);
  assert.strictEqual(surec.gelen[2].params.textDocument.text, "x 1 olsun");

  surec.yanitla({
    jsonrpc: "2.0",
    method: "textDocument/publishDiagnostics",
    params: {
      uri: "file:///a.dil",
      diagnostics: [
        { range: { start: { line: 0, character: 0 }, end: { line: 0, character: 1 } }, message: "uyarı", severity: 2, code: "L001" },
        { range: { start: { line: 1, character: 0 }, end: { line: 1, character: 1 } }, message: "hata", severity: 1, code: "A001" },
      ],
    },
  });
  assert.deepStrictEqual(sahte.tani_kumesi.get("file:///a.dil").map((t) => t.severity), [1, 0]);

  const bicim = sahte.kayitlar.bicim.provideDocumentFormattingEdits(belge, { tabSize: 4, insertSpaces: true });
  const istek = surec.gelen[surec.gelen.length - 1];
  assert.strictEqual(istek.method, "textDocument/formatting");
  surec.yanitla({ jsonrpc: "2.0", id: istek.id, result: [{ range: { start: { line: 0, character: 0 }, end: { line: 0, character: 9 } }, newText: "x 1 olsun\n" }] });
  assert.strictEqual((await bicim)[0].newText, "x 1 olsun\n");

  const tamamlama = sahte.kayitlar.tamamlama.provideCompletionItems(belge, { line: 0, character: 0 });
  const t = surec.gelen[surec.gelen.length - 1];
  surec.yanitla({ jsonrpc: "2.0", id: t.id, result: [{ label: "olsun", kind: 14 }, { label: "topla", kind: 3, detail: "işlem" }] });
  assert.deepStrictEqual((await tamamlama).map((o) => [o.label, o.kind, o.detail]), [["olsun", 13, undefined], ["topla", 2, "işlem"]]);

  const hover = sahte.kayitlar.hover.provideHover(belge, { line: 0, character: 0 });
  surec.emit("exit", 1, null);
  assert.strictEqual(await hover, null);
  assert.strictEqual(sahte.tani_kumesi.size, 0);
  assert.strictEqual(sahte.uyarilar.length, 0);
});

(async () => {
  let kalan = 0;
  for (const [ad, is] of testler) {
    try {
      await is();
      console.log(`geçti  ${ad}`);
    } catch (hata) {
      kalan++;
      console.log(`KALDI  ${ad}\n${hata.stack}`);
    }
  }
  console.log(`${testler.length - kalan}/${testler.length} geçti`);
  process.exit(kalan ? 1 : 0);
})();
