// K-477. Gerçek tarayıcı betiklerinin olaylarını sürer. Sentetik yanıt ve indirmeler bellekte kalır.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createContext, runInContext } from "node:vm";

import { sayimiSina } from "../../../scripts/tests/oturum-sayimi-test.mjs";

const betikler = ["programlar.js", "oturum.js"].map(ad =>
  readFileSync(new URL("../static/oturum/" + ad, import.meta.url), "utf8"));

// K-490. Aynı iki yerel anı her saat diliminde ve her çalıştırma gününde sına.
const yilSonu = new Date(2026, 11, 31, 23, 59, 59).getTime();
const yeniYil = new Date(2027, 0, 1).getTime();

function sayfa(depo = new Map(), an = yilSonu) {
  class Saat extends Date {
    constructor(...args) { super(...(args.length ? args : [an])); }
    static now() { return an; }
  }
  const eleman = () => ({
    addEventListener(tur, islev) { this[tur] = islev; },
    getAttribute(ad) { return this[ad] ?? null; }
  });
  const kok = eleman();
  const dom = { kok, durum: eleman(), disaAktar: eleman() };
  Object.defineProperty(kok, "innerHTML", {
    set(html) {
      this.html = html;
      for (const id of ["uyari", "anonim", "indir2"]) dom[id] = html.includes('id="' + id + '"') ? eleman() : null;
    }
  });
  const dosyalar = [];
  let icerik;
  const ortam = createContext({
    Date: Saat,
    window: { scrollTo() {} }, setTimeout() {}, setInterval() {}, confirm: () => true,
    document: {
      getElementById: ad => dom[ad],
      createElement: ad => {
        assert.equal(ad, "a");
        return { click() { dosyalar.push({ ad: this.download, icerik }); } };
      },
      body: { appendChild() {} }
    },
    Blob, URL: { createObjectURL(blob) { icerik = blob; return "blob:test"; } },
    localStorage: {
      setItem: (k, v) => depo.set(k, v), getItem: k => depo.get(k) ?? null, removeItem: k => depo.delete(k)
    }
  });
  for (const kod of betikler) runInContext(kod, ortam);
  assert.equal(ortam.window.ZEE_OTURUM, undefined);
  function olay(tur, alan) {
    // Yeniden çizimi ilk HTML ile değil, formun düzenlenmiş haliyle karşılaştır.
    if (alan["data-k"] === "tarih" || (alan.type === "radio" && alan.checked)) {
      kok.html = kok.html.replace(/data-k="([^"]+)" value="([^"]*)"(?: checked)?/g, (tam, k, deger) => {
        if (alan["data-k"] !== k) return tam;
        if (k === "tarih") return 'data-k="tarih" value="' + alan.value + '"';
        return 'data-k="' + k + '" value="' + deger + '"' + (alan.value === deger ? " checked" : "");
      });
    }
    kok[tur]({ target: Object.assign(eleman(), alan) });
  }
  function gir(k, deger) { olay("input", { "data-k": k, value: deger }); }
  function doldur(degerler = {}) {
    const gorulen = new Set();
    for (const [, k, tercih] of kok.html.matchAll(/data-k="([^"]+)"(?: value="([^"]+)")?/g)) {
      if (gorulen.has(k)) continue;
      gorulen.add(k);
      const deger = degerler[k] ?? tercih ?? "örnek " + k;
      if (tercih && k !== "tarih") olay("change", { "data-k": k, value: deger, type: "radio", checked: true });
      else gir(k, deger);
    }
  }
  function ileri() { olay("click", { id: "ileri" }); }
  function durdur(uyari) {
    const once = kok.html;
    dom.uyari.textContent = "";
    ileri();
    assert.equal(kok.html, once);
    assert.ok(dom.uyari.textContent);
    if (uyari) assert.match(dom.uyari.textContent, uyari);
    dom.disaAktar.click();
    assert.equal(dosyalar.length, 0);
  }
  function kur(kod, degerler) {
    olay("change", { id: "kimlik", value: kod });
    doldur(degerler);
  }
  return {
    depo, dosyalar, olay, gir, doldur, ileri, durdur, kur,
    get html() { return kok.html; },
    get durum() { return dom.durum.textContent; },
    indir() { dom.disaAktar.click(); },
    dogrula() {
      dom.anonim.checked = true;
      kok.change({ target: Object.assign(dom.anonim, { id: "anonim" }) });
      assert.equal(dom.disaAktar.disabled, false);
    }
  };
}

const satirlar = {
  A: "ortalama notlar için ortalamayı hesapla olsun",
  B: "notlar için ortalamayı hesapla, sonucu ortalama olsun",
  C: "ortalama (notlar için ortalamayı hesapla) olsun"
};
const ogretim = "döngü adının tur sonundaki değeri";
const siralar = {
  ABC: ["C01", "C04", "C07", "C10", "P03"],
  BCA: ["C02", "C05", "C08", "P01", "P04"],
  CAB: ["C03", "C06", "C09", "P02", "P05"]
};

const secenekler180 = [
  "kelimelerin 3. öğesi yaz", "kelimelerin üçüncü öğesi yaz", "kelimelerin sıra. öğesi yaz"
];
const siralar180 = new Map();
const formlar = [];

async function tamamla(kod, sira) {
  const cocuk = kod.startsWith("C");
  const g3 = !cocuk || kod === "C01";
  const s = sayfa();
  s.kur(kod);
  assert.match(s.html, /data-k="tarih" value="2026-12-31"/);
  assert.equal(s.depo.size, 0);
  s.ileri();
  assert.match(s.html, /Bilgisayara Türkçe/);
  s.ileri();
  assert.match(s.html, /serbest üretim/);
  s.olay("click", { "data-adim": 9 });
  s.durdur();
  assert.doesNotMatch(s.html, /ortalamayı hesapla olsun|sonucu ortalama olsun|Program 12/);
  s.doldur({ "k016.serbestBag": " \t" });
  s.durdur();
  s.gir("k016.serbestBag", "ornek@example.invalid");
  s.durdur();
  s.gir("k016.serbestBag", "000 000 00 00");
  s.durdur();
  s.gir("k016.serbestBag", "ilk deneme");
  s.ileri();

  for (const [i, aday] of [...sira].entries()) {
    assert.ok(s.html.includes("Kart " + (i + 1)));
    assert.doesNotMatch(s.html + s.durum, /Kart [ABC]|[ABC]-[ABC]-[ABC]|Kural cümlesi|başka bir işleme|medyan|Program 12/);
    for (const [harf, satir] of Object.entries(satirlar)) assert.equal(s.html.includes(satir), harf === aday);
    s.durdur();
    s.doldur();
    s.ileri();
    assert.match(s.html, /başka bir işleme/);
    assert.doesNotMatch(s.html, /Kural cümlesi|medyan|ilkDogru/);
    s.durdur();
    s.doldur();
    s.ileri();
    assert.match(s.html, /Kural cümlesi/);
    assert.ok(s.html.includes(satirlar[aday]));
    assert.match(s.html, /medyan/);
    assert.doesNotMatch(s.html, /ilkDogru|iciceOldu/);
    s.gir("k016.serbestBag", "eski yanıt değişmesin");
    s.doldur({ ["k016.kart." + (i + 1) + ".dogal"]: "6" });
    s.durdur();
    s.doldur();
    s.ileri();
  }
  assert.doesNotMatch(s.html, /Kart [ABC]|[ABC]-[ABC]-[ABC]|Program 12/);
  s.doldur({ "k016.sonAnlasilir": "hiçbiri", "k016.kendi": "" });
  s.durdur();
  s.doldur({ "k016.sonAnlasilir": "Kart 2", "k016.sonYazarken": "Kart 3" });
  s.ileri();
  assert.match(s.html, /Program 12[\s\S]*Program 14/);
  assert.doesNotMatch(s.html, /# Sınanan/);
  assert.equal(s.html.includes("Program 26"), !cocuk);
  s.doldur();
  s.ileri();
  assert.doesNotMatch(s.html, /kelimelerin 3\. öğesi|kiraz/);
  s.doldur();
  s.ileri();
  assert.match(s.html, /kelimelerin 3\. öğesi/);
  assert.doesNotMatch(s.html, /kiraz/);
  const gosterim = [...s.html.matchAll(/data-k="k180.kor" value="([^"]+)"/g)].map(x => x[1]);
  assert.deepEqual([...gosterim].sort(), [...secenekler180].sort());
  siralar180.set(kod, gosterim);
  s.doldur({ "k180.kor": "listede olmayan seçenek" });
  s.durdur();
  s.doldur();
  s.ileri();
  s.doldur({ "k180.taban": "diğer", "k180.tabanNot": "" });
  s.durdur();
  s.gir("k180.tabanNot", "başka cevap");
  s.ileri();

  assert.match(s.html, /Kart G1[\s\S]*Kart G2/);
  assert.ok(!s.html.includes(ogretim));
  assert.doesNotMatch(s.html, /k093\.G1\.sonra|yedek sayılar/);
  s.doldur({ "k093.G2.ilkNeden": "" });
  s.durdur();
  assert.ok(!s.html.includes(ogretim));
  s.gir("k093.G2.ilkNeden", "gerekçe");
  s.ileri();
  assert.ok(s.html.includes(ogretim));
  assert.doesNotMatch(s.html, /k093\.G1\.ilk|yedek sayılar/);
  s.doldur({ "k093.G1.sonra": "B" });
  s.ileri();
  if (cocuk) {
    assert.doesNotMatch(s.html, /yedek sayılar/);
    s.durdur();
    s.doldur({ "k093.G3.gosterildi": g3 ? "evet" : "hayır" });
    s.ileri();
  }
  assert.equal(s.html.includes("yedek sayılar"), g3);
  if (g3) {
    s.durdur();
    s.doldur();
    s.ileri();
  }
  assert.ok(s.html.includes(cocuk ? "Yaşını soran" : "sıfır bölme"));
  s.doldur({ "yazma.metin": "~~~\n</pre><img src=x>\n~~~" });
  s.ileri();
  s.doldur();
  s.ileri();
  assert.match(s.html, /önizleme/);
  assert.doesNotMatch(s.html, /<img src=x>/);
  s.indir();
  s.olay("click", { id: "indir2" });
  assert.equal(s.dosyalar.length, 0);

  const devam = sayfa(s.depo, yeniYil);
  devam.kur(kod);
  assert.match(devam.html, /data-k="tarih" value="2027-01-01"/);
  devam.ileri();
  devam.indir();
  assert.equal(devam.dosyalar.length, 0);
  devam.dogrula();
  devam.indir();
  assert.equal(devam.dosyalar.length, 1);
  const dosya = devam.dosyalar[0];
  assert.equal(dosya.ad, "2026-12-31-" + kod + ".md");
  const md = await dosya.icerik.text();
  formlar.push({ ad: dosya.ad, icerik: md });
  assert.match(md, /^- Tarih: `2026-12-31`$/m);
  assert.match(md, /ilk deneme/);
  assert.doesNotMatch(md, /eski yanıt değişmesin/);
  assert.ok(md.includes([...sira].join("-")));
  assert.ok(md.includes("yazarken: " + [...sira].join(" / ")));
  for (const [i, aday] of [...sira].entries()) {
    const sonuc = md.split("### Kart " + aday)[1].split("###")[0];
    assert.ok(sonuc.includes("örnek k016.kart." + (i + 1) + ".ilk"));
  }
  assert.ok(md.includes(gosterim.join(" | ")));
  assert.ok(md.includes("Kör tercih: " + gosterim[0] + " — nedeni:"));
  assert.match(md, /G1 ilk \/ öğretim sonrası — gerekçe: A \/ B/);
  assert.equal(md.includes("gösterilmedi"), !g3);
  assert.equal(md.includes("golden/26-"), !cocuk);
  assert.ok(md.includes("~~~~text\n~~~\n</pre><img src=x>\n~~~\n~~~~"));
  devam.olay("click", { id: "sil" });
  assert.equal(s.depo.size, 0);
  s.dogrula();
  s.indir();
  assert.equal(s.dosyalar.length, 0);
}

for (const [sira, kodlar] of Object.entries(siralar)) {
  for (const kod of kodlar) await tamamla(kod, sira);
}

sayimiSina(formlar);

// Kâğıt ve tarayıcı uygulamasındaki K-180 sıraları aynı olmalı.
const kit = readFileSync(new URL("../../../docs/usability-kiti.md", import.meta.url), "utf8");
const atamalar = new Set();
for (const [, sira, kodlar] of kit.matchAll(/^\| ([1-3] → [1-3] → [1-3]) \| ([CP0-9, ]+) \|$/gm)) {
  const beklenen = sira.split(" → ").map(no => secenekler180[Number(no) - 1]);
  for (const kod of kodlar.split(", ")) {
    assert.ok(!atamalar.has(kod));
    assert.deepEqual(siralar180.get(kod), beklenen);
    atamalar.add(kod);
  }
}
assert.equal(atamalar.size, 15);

// K-180 seçeneklerinin konumu, K-016 kart sırasına göre sabit kalmamalı.
for (const kodlar of Object.values(siralar)) {
  assert.equal(new Set(kodlar.map(k => siralar180.get(k).join("|"))).size, 5);
}
for (const satir of secenekler180) {
  for (const konum of [0, 1, 2]) {
    const kodlar = [...siralar180.keys()].filter(k => siralar180.get(k)[konum] === satir);
    assert.equal(kodlar.length, 5, satir + " konum " + (konum + 1));
    assert.ok([1, 2].includes(kodlar.filter(k => k.startsWith("P")).length));
  }
}

for (const kod of ["C01", "P01"]) {
  for (const onam of ["", "hayır", "uygulanamaz"]) {
    const s = sayfa();
    s.kur(kod, { onam });
    s.durdur();
    assert.equal(s.depo.size, 0);
  }
}
for (const kod of ["C11", "C00", "P06", "__proto__", ""]) {
  const s = sayfa();
  s.kur(kod);
  s.durdur();
  assert.equal(s.depo.size, 0);
}
for (const alan of [{ tarih: "2026-02-29" }, { tarih: "../a" }, { yas: "profesyonel" }]) {
  const s = sayfa();
  s.kur("C05", alan);
  s.durdur();
  assert.equal(s.depo.size, 0);
}

const ilk = sayfa();
ilk.kur("P02", { tarih: "2024-02-29" });
ilk.ileri();
ilk.ileri();
const [[anahtar, taslak]] = ilk.depo;
const kesinti = sayfa(ilk.depo, yeniYil);
kesinti.kur("P02");
kesinti.ileri();
assert.match(kesinti.html, /serbest üretim/);
kesinti.doldur();
kesinti.ileri();
assert.equal(JSON.parse(kesinti.depo.get(anahtar)).veri.tarih, "2024-02-29");
const kayit = JSON.parse(taslak);
for (const bozuk of [
  "{", "null", JSON.stringify({ ...kayit, adim: "bitir" }),
  ...[{ kimlik: "P01" }, { onam: "hayır" }, { tarih: "2026-02-29" }, { "k016.serbestBag": "gelecek yanıt" }].map(alan =>
    JSON.stringify({ ...kayit, veri: { ...kayit.veri, ...alan } }))
]) {
  const s = sayfa(new Map([[anahtar, bozuk]]));
  s.kur("P02", { tarih: "2026-12-14" });
  s.durdur(/Kayıt eksik veya uyumsuz/);
  assert.equal(s.depo.get(anahtar), bozuk);
}
const engelli = sayfa({ get() { throw Error("depolama yok"); } });
engelli.kur("C04", { tarih: "2026-12-14" });
engelli.durdur(/Cihaza kaydedilemedi/);
ilk.olay("click", { id: "sil" });
assert.equal(ilk.depo.size, 0);
console.log("K-477 oturum kapısı geçti. 15 sentetik akış, onam, aşama kilitleri, devam, silme ve anonim form sınandı.");
