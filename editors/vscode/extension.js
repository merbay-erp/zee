// dillsp için elle yazılmış LSP istemcisi — npm bağımlılığı YOKTUR
// (proje felsefesi: ADR-001'in ruhu editör katmanında da sürer).
// Kapsam: tanılar, hover, tanıma git, yeniden adlandırma, tamamlama, biçimleme.
// Belge eşitleme: tam metin. Süreç yaşam döngüsü `istemci.js` içindedir (K-530).

const vscode = require("vscode");
const { spawn } = require("child_process");
const { istemci_olustur } = require("./istemci");

let istemci = null;
let tanilar = null;
let kanal = null;

// LSP DiagnosticSeverity (1–4) → VS Code. Bilinmeyen değer hata sayılır.
function siddet_cevir(siddet) {
  switch (siddet) {
    case 2:
      return vscode.DiagnosticSeverity.Warning;
    case 3:
      return vscode.DiagnosticSeverity.Information;
    case 4:
      return vscode.DiagnosticSeverity.Hint;
    default:
      return vscode.DiagnosticSeverity.Error;
  }
}

// LSP CompletionItemKind 1 tabanlı, VS Code 0 tabanlıdır.
function tamamlama_turu(tur) {
  return Number.isInteger(tur) && tur >= 1 && tur <= 25
    ? tur - 1
    : vscode.CompletionItemKind.Text;
}

function alan_cevir(alan) {
  return new vscode.Range(
    alan.start.line,
    alan.start.character,
    alan.end.line,
    alan.end.character
  );
}

// Güvenilmeyen çalışma alanı çalıştırılacak ikiliyi seçemez: yalnız kullanıcı
// düzeyindeki değer ya da varsayılan kullanılır.
function lsp_yolu() {
  const ayar = vscode.workspace.getConfiguration("dil");
  if (vscode.workspace.isTrusted !== false) return ayar.get("lspYolu", "dillsp");
  const ayrinti = ayar.inspect("lspYolu") || {};
  return ayrinti.globalValue || ayrinti.defaultValue || "dillsp";
}

const dil_mi = (belge) => belge.languageId === "dil";

function belge_bildir(method, belge) {
  const params = { textDocument: { uri: belge.uri.toString() } };
  if (method === "textDocument/didOpen") {
    params.textDocument.languageId = "dil";
    params.textDocument.version = belge.version;
    params.textDocument.text = belge.getText();
  }
  if (method === "textDocument/didChange") {
    params.textDocument.version = belge.version;
    params.contentChanges = [{ text: belge.getText() }];
  }
  istemci.bildir(method, params);
}

function acik_belgeleri_gonder() {
  for (const belge of vscode.workspace.textDocuments) {
    if (dil_mi(belge)) belge_bildir("textDocument/didOpen", belge);
  }
}

function bildirim_isle(method, params) {
  if (method !== "textDocument/publishDiagnostics" || !params) return;
  const { uri, diagnostics } = params;
  tanilar.set(
    vscode.Uri.parse(uri),
    (diagnostics || []).map((t) => {
      const tani = new vscode.Diagnostic(alan_cevir(t.range), t.message, siddet_cevir(t.severity));
      tani.code = t.code;
      tani.source = "dil";
      return tani;
    })
  );
}

function konum_params(belge, konum) {
  return {
    textDocument: { uri: belge.uri.toString() },
    position: { line: konum.line, character: konum.character },
  };
}

function istemciyi_kur() {
  let uyarildi = false;
  istemci = istemci_olustur({
    spawn,
    yol: lsp_yolu(),
    gunluk: (metin) => kanal.appendLine(metin),
    bildirim: bildirim_isle,
    hazir: acik_belgeleri_gonder,
    bitti: ({ baslatilamadi, yeniden }) => {
      tanilar.clear();
      if (yeniden || uyarildi) return;
      uyarildi = true;
      vscode.window.showWarningMessage(
        baslatilamadi
          ? "dillsp bulunamadı. `dil.lspYolu` ayarına doğrulanmış kurulumun mutlak yolunu ver."
          : "dillsp art arda sona erdi; yeniden başlatılmıyor. Ayrıntı \"dil\" çıktı kanalında."
      );
    },
  });
  istemci.baslat();
}

function activate(baglam) {
  tanilar = vscode.languages.createDiagnosticCollection("dil");
  kanal = vscode.window.createOutputChannel("dil");
  baglam.subscriptions.push(tanilar, kanal);
  istemciyi_kur();

  if (typeof vscode.workspace.onDidGrantWorkspaceTrust === "function") {
    baglam.subscriptions.push(
      vscode.workspace.onDidGrantWorkspaceTrust(async () => {
        await istemci.durdur();
        istemciyi_kur();
      })
    );
  }

  baglam.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((belge) => {
      if (dil_mi(belge)) belge_bildir("textDocument/didOpen", belge);
    }),
    vscode.workspace.onDidChangeTextDocument((olay) => {
      if (dil_mi(olay.document)) belge_bildir("textDocument/didChange", olay.document);
    }),
    vscode.workspace.onDidCloseTextDocument((belge) => {
      if (dil_mi(belge)) {
        belge_bildir("textDocument/didClose", belge);
        tanilar.delete(belge.uri);
      }
    }),
    vscode.languages.registerHoverProvider("dil", {
      async provideHover(belge, konum, iptal) {
        const sonuc = await istemci.iste("textDocument/hover", konum_params(belge, konum), { iptal });
        if (!sonuc || !sonuc.contents) return null;
        return new vscode.Hover(new vscode.MarkdownString(sonuc.contents.value));
      },
    }),
    vscode.languages.registerDefinitionProvider("dil", {
      async provideDefinition(belge, konum, iptal) {
        const sonuc = await istemci.iste("textDocument/definition", konum_params(belge, konum), { iptal });
        if (!sonuc || !sonuc.uri) return null;
        return new vscode.Location(vscode.Uri.parse(sonuc.uri), alan_cevir(sonuc.range));
      },
    }),
    vscode.languages.registerRenameProvider("dil", {
      async provideRenameEdits(belge, konum, yeniAd, iptal) {
        const params = konum_params(belge, konum);
        params.newName = yeniAd;
        const sonuc = await istemci.iste("textDocument/rename", params, { iptal });
        if (!sonuc || !sonuc.changes) return null;
        const duzenleme = new vscode.WorkspaceEdit();
        for (const [uri, degisiklikler] of Object.entries(sonuc.changes)) {
          for (const d of degisiklikler) {
            duzenleme.replace(vscode.Uri.parse(uri), alan_cevir(d.range), d.newText);
          }
        }
        return duzenleme;
      },
    }),
    vscode.languages.registerCompletionItemProvider("dil", {
      async provideCompletionItems(belge, konum, iptal) {
        const sonuc = await istemci.iste("textDocument/completion", konum_params(belge, konum), { iptal });
        const ogeler = Array.isArray(sonuc) ? sonuc : sonuc && Array.isArray(sonuc.items) ? sonuc.items : null;
        if (!ogeler) return null;
        return ogeler.map((oge) => {
          const tamamlama = new vscode.CompletionItem(oge.label, tamamlama_turu(oge.kind));
          if (typeof oge.detail === "string") tamamlama.detail = oge.detail;
          return tamamlama;
        });
      },
    }),
    vscode.languages.registerDocumentFormattingEditProvider("dil", {
      async provideDocumentFormattingEdits(belge, secenekler, iptal) {
        const sonuc = await istemci.iste(
          "textDocument/formatting",
          {
            textDocument: { uri: belge.uri.toString() },
            options: {
              tabSize: (secenekler && secenekler.tabSize) || 4,
              insertSpaces: !secenekler || secenekler.insertSpaces !== false,
            },
          },
          { iptal }
        );
        if (!Array.isArray(sonuc)) return null;
        return sonuc.map((d) => vscode.TextEdit.replace(alan_cevir(d.range), d.newText));
      },
    })
  );
}

function deactivate() {
  return istemci ? istemci.durdur() : undefined;
}

module.exports = { activate, deactivate, siddet_cevir, tamamlama_turu, lsp_yolu };
