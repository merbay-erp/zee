// Ders sayfası betiğini sahte bir sayfada sürer: çapa değişimi, pano ve
// indirme onayları. Derleyici sahtedir; WASM yüklenmez.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createContext, runInContext } from "node:vm";

const betik = readFileSync(new URL("../static/playground.js", import.meta.url), "utf8");
const stil = readFileSync(new URL("../static/playground.css", import.meta.url), "utf8");

function eleman(ek = {}) {
  return {
    dataset: {}, olaylar: {}, nitelikler: {}, cocuklar: [], textContent: "", value: "",
    classList: { toggle() {} },
    addEventListener(tur, islev) { this.olaylar[tur] = islev; },
    setAttribute(ad, deger) { this.nitelikler[ad] = deger; },
    removeAttribute(ad) { delete this.nitelikler[ad]; },
    replaceChildren(...yeni) { this.cocuklar = yeni; },
    querySelectorAll() { return this.cocuklar; },
    cloneNode() { return this; },
    remove() {}, select() { this.secildi = true; },
    ...ek
  };
}

function sayfa({ cap = "", pano = "var" } = {}) {
  const parcalar = new Map();
  const dersler = Array.from({ length: 3 }, (_, i) => ({
    dataset: { baslik: `Başlık ${i + 1}` },
    content: { cloneNode: () => ({ querySelector: secici =>
      secici === ".ders-kaynak" ? { textContent: `kaynak ${i + 1}` } :
      secici === ".ders-govde" ? eleman() : null }) }
  }));
  const tezgah = {
    querySelector(secici) {
      if (!parcalar.has(secici)) parcalar.set(secici, eleman());
      return parcalar.get(secici);
    },
    querySelectorAll: () => dersler
  };
  const alan = eleman({ selectionStart: 0 });
  let kaynak = "";
  const yazilan = [];
  const indirilen = [];
  const pencere = { olaylar: {}, addEventListener(tur, islev) { this.olaylar[tur] = islev; } };
  const konum = { hash: cap, href: "https://ornek.test/playground/" + cap };
  pencere.ZeeMotor = {
    attachEditor: () => ({ textarea: alan, get: () => kaynak, set: deger => { kaynak = deger; } }),
    ready: () => false, load: () => new Promise(() => {}),
    playgroundUrl: () => "#kod=abc", decode: () => "paylaşılan"
  };
  const ortam = createContext({
    window: pencere, location: konum, Blob,
    URL: Object.assign(function (yol, taban) { return new URL(yol, taban); },
      { createObjectURL: () => "blob:test", revokeObjectURL() {} }),
    history: { replaceState(_, __, adres) { konum.hash = String(adres).replace(/^[^#]*/, ""); } },
    navigator: { clipboard: { writeText: metin => pano === "var"
      ? (yazilan.push(metin), Promise.resolve()) : Promise.reject(new Error("reddedildi")) } },
    document: {
      querySelector: secici => (secici === "[data-zee-workbench]" ? tezgah : null),
      createElement: ad => (ad === "a" ? { click() { indirilen.push(this.download); } } : eleman()),
      addEventListener() {}
    }
  });
  runInContext(betik, ortam);
  const durum = parcalar.get("#zee-engine-status");
  return {
    kaynak: () => kaynak, durum, yazilan, indirilen, alan,
    baslik: () => parcalar.get("#zee-example-title").textContent,
    tikla: secici => parcalar.get(secici).olaylar.click(),
    noktalar: () => parcalar.get("#ders-yolu").cocuklar,
    capaDegistir(yeni) { konum.hash = yeni; pencere.olaylar.hashchange(); }
  };
}

// 1. Çapa: elle değişen #ders-N dersi açar; geçersiz çapa açık dersi bozmaz.
{
  const s = sayfa({ cap: "#ders-3" });
  assert.equal(s.kaynak(), "kaynak 3");
  s.capaDegistir("#ders-2");
  assert.equal(s.kaynak(), "kaynak 2");
  assert.equal(s.baslik(), "Başlık 2");
  for (const gecersiz of ["#ders-0", "#ders-4", "#ders-99", "#ders-x", "#baska", ""]) {
    s.capaDegistir(gecersiz);
    assert.equal(s.kaynak(), "kaynak 2", `çapa ${gecersiz} dersi değiştirmemeli`);
  }
  // Ders düğmesi gibi: düzenlenmiş kod sorulmadan dersin örneğiyle değişir.
  s.noktalar()[0].olaylar.click();
  assert.equal(s.kaynak(), "kaynak 1");
  s.capaDegistir("#ders-3");
  assert.equal(s.kaynak(), "kaynak 3");
}

// 2. Dokunma hedefi: ders noktaları en az 44 CSS pikseli.
assert.match(stil, /\.ders-yolu button \{ width: max\(2\.75rem, 44px\); height: max\(2\.75rem, 44px\);/);

// 3. Onaylar: kopyala, paylaş ve indir durum satırına yazar; pano reddi hatadır.
{
  const s = sayfa();
  await s.tikla("#zee-copy");
  assert.deepEqual(s.yazilan, ["kaynak 1"]);
  assert.equal(s.durum.textContent, "Kod kopyalandı");
  assert.equal(s.durum.dataset.state, "ready");
  await s.tikla("#zee-share");
  assert.equal(s.yazilan[1], "https://ornek.test/playground/#kod=abc");
  assert.equal(s.durum.textContent, "Bağlantı kopyalandı");
  s.tikla("#zee-download");
  assert.deepEqual(s.indirilen, ["ders-1.dil"]);
  assert.equal(s.durum.textContent, "ders-1.dil indirildi");
}
{
  const s = sayfa({ pano: "yok" });
  await s.tikla("#zee-copy");
  assert.equal(s.durum.textContent, "Pano kullanılamadı; kod seçildi, elle kopyala");
  assert.equal(s.durum.dataset.state, "error");
  assert.equal(s.alan.secildi, true);
  await s.tikla("#zee-share");
  assert.equal(s.durum.textContent, "Pano kullanılamadı; bağlantı adres çubuğunda");
  assert.equal(s.durum.dataset.state, "error");
}

// Tohum gerçek motor ve gerçek WASM ile u64 olarak taşınır (K-599).
{
  const oku = yol => readFileSync(new URL(yol, import.meta.url));
  const pencere = {};
  const ortam = createContext({
    window: pencere, performance, TextEncoder, TextDecoder, WebAssembly, Response,
    fetch: async () => new Response(oku("../static/playground/dil.wasm"), { headers: { "content-type": "application/wasm" } })
  });
  runInContext(oku("../static/zee-motor.js").toString("utf8"), ortam);
  await pencere.ZeeMotor.load();
  const kos = tohum => pencere.ZeeMotor.run('6 kez tekrarla\n    1 ile 100 arasında rastgele sayı yaz\n', "", tohum).output;
  assert.equal(kos("9007199254740995"), "56\n66\n40\n42\n65\n59");
  assert.equal(kos("9007199254740996"), "69\n84\n12\n2\n85\n44");
  assert.equal(kos(""), kos("1"));
  for (const gecerli of ["0", "18446744073709551615", 7]) kos(gecerli);
  for (const bozuk of ["18446744073709551616", "1,5", "1.5", "-1", "1e3", "abc"]) {
    assert.throws(() => kos(bozuk), /Tohum 0 ile 18446744073709551615/, bozuk);
  }
}

console.log("playground betiği: tohum, çapa, dokunma hedefi ve onay sınamaları geçti.");
