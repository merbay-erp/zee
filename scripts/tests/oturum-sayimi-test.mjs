import assert from "node:assert/strict";
import { say } from "../oturum-sayimi.mjs";

// dogfood/zeedili-com/scripts/oturum-test.mjs gerçek indirme yolunu bellekte sürer.
export function sayimiSina(formlar) {
  const ozet = say(formlar);
  assert.equal(ozet.k016.A.model.toplam, 15);
  assert.equal(ozet.k016.A.yazarken.toplam, 5);
  assert.equal(ozet.k180.serbestInceleme, 15);
  assert.equal(ozet.k180.taban.diğer, 15);
  assert.deepEqual(ozet.k180.gosterimler, { 123: 2, 132: 3, 213: 3, 231: 2, 312: 2, 321: 3 });
  assert.equal(JSON.stringify(ozet).includes("örnek"), false);
  assert.deepEqual(say([...formlar].reverse().map(f => ({
    ...f, icerik: f.icerik.replaceAll("\n", "\r\n")
  }))), ozet);

  // Formun içindeki sahte alanı yapısal bir yanıt sanma.
  const yer = "ilk deneme";
  function degistir(kod, eski, yeni, kaynak = formlar) {
    const sonuc = kaynak.map(f => f.ad.endsWith(kod + ".md")
      ? { ...f, icerik: f.icerik.replace(eski, yeni) } : f);
    assert.ok(sonuc.some((f, i) => f.icerik !== kaynak[i].icerik));
    return sonuc;
  }
  assert.deepEqual(say(degistir("C01", yer, "- Son tercihler — doğal / anlaşılır / yazarken: A / A / A")), ozet);
  assert.deepEqual(say(degistir("C01", "örnek k016.serbestNot", " \t")), ozet);
  assert.throws(() => say(formlar.slice(1)), /15 anonim/);
  assert.throws(() => say([...formlar, formlar[0]]), /15 anonim/);
  assert.throws(() => say([formlar[1], ...formlar.slice(1)]), /tekrarlanamaz/);
  assert.throws(() => say(formlar.map(f => ({ ...f, ad: f.ad.replace("12-31", "02-30") }))), /takvim/);
  for (const [eski, yeni] of [
    ["K016-1", "K016-2"], ["`evet`", "`hayır`"], ["`C01`", "`P01`"],
    ["`2026-12-31`", "`2027-01-01`"], ["8–10", "profesyonel"], ["A-B-C", "B-C-A"],
    ["doğru / doğru", "doğru / boş"], ["1 / 1 / 1", "1 / 1 / 6"],
    ["A / B / C", "A / B / boş"], ["G1 ilk", "G2 ilk"],
    ["Kör tercih gösterim sırası: kelimelerin üçüncü", "Kör tercih gösterim sırası: kelimelerin 3."],
    ["Kör tercih: kelimelerin", "Kör tercih: başka"], ["başka cevap", " "],
    ["örnek okuma.p01.yanit", ""], ["~~~~text", "~~~text"], ["## Genel", "## Genel\n## Genel"],
    [yer, "ornek@example.invalid"], [yer, "000 000 00 00"], [yer, "  "]
  ]) assert.throws(() => say(degistir("C01", eski, yeni)), /hatalı alan/);
  assert.throws(() => say(degistir("P01", /G3 \(gösterildiyse\)[^]*?## K-180/,
    "G3 (gösterildiyse) — gerekçe: gösterilmedi — —\n\n## K-180")), /hatalı alan/);

  // Eşik sınırları. Tüm kartların puanı 1, tercih yalnız son yazma alanında.
  const yuzey = "kelimelerin 3. öğesi yaz";
  const sinir = [...formlar].sort((a, b) => a.ad.localeCompare(b.ad)).map(({ ad, icerik }, i) => ({
    ad,
    icerik: icerik
      .replace("doğru / doğru", [8, 9, 14].includes(i) ? "doğru / kısmen" : "yanlış / doğru")
      .replace(/yazarken: .+/, "yazarken: C / B / " + (i < 6 || (i >= 10 && i < 13) ? "A" : "hiçbiri"))
      .replace("G1 ilk / öğretim sonrası — gerekçe: A / B", "G1 ilk / öğretim sonrası — gerekçe: B / B")
      .replace("G2 ilk / öğretim sonrası — gerekçe: A / A",
        "G2 ilk / öğretim sonrası — gerekçe: " + (i < 10 ? "B" : "A") + " / " + (i < 13 ? "B" : "diğer"))
      .replace("G3 (gösterildiyse) — gerekçe: A", "G3 (gösterildiyse) — gerekçe: " + (i < 13 ? "B" : "A"))
      .replace("örnek k180.serbest", i < 8 ? yuzey : "başka")
      .replace(/- Kör tercih: .+ — nedeni:/, "- Kör tercih: " + (i >= 5 && i < 10 ? yuzey : "kelimelerin sıra. öğesi yaz") + " — nedeni:")
      .replace("Taban sorusu: diğer", "Taban sorusu: " + (i < 12 ? "armut" : "kiraz"))
  }));
  const { k016, k093, k180 } = say(sinir);
  assert.deepEqual(k016.A, {
    model: { toplam: 12, cocuk: 8, profesyonel: 4 }, yazarken: { toplam: 9, cocuk: 6, profesyonel: 3 },
    dogal: 0, anlasilir: 0, modelEsigi: true, tercihEsigi: true
  });
  assert.equal(k016.hicbiri.yazarken.toplam, 6);
  assert.equal(k016.B.anlasilir, 15);
  assert.equal(k016.C.dogal, 15);
  assert.deepEqual(k093, { ilkBB: 10, ilkBA: 5, sonraBB: 13, profesyonelG3B: 3,
    modelEsigi: true, alternatifEsigi: false, aciklamaIncelemesi: true });
  assert.deepEqual(k180.yuzeyler[0], { yuzey, serbest: 8, kor: 5, herIkisi: 3, tekil: 10 });
  assert.deepEqual(k180.taban, { armut: 12, kiraz: 3, diğer: 0 });
  const kaydir = (kimden, kime) => say(degistir(kimden, "C / B / A", "C / B / B",
    degistir(kime, "C / B / hiçbiri", "C / B / A", sinir))).k016.A;
  for (const aday of [kaydir("C01", "P04"), kaydir("P01", "C07")]) {
    assert.equal(aday.yazarken.toplam, 9);
    assert.equal(aday.tercihEsigi, false);
  }
  const eksik = say(degistir("P01", "yanlış / doğru", "doğru / kısmen",
    degistir("C09", "doğru / kısmen", "doğru / doğru", sinir))).k016.A;
  assert.equal(eksik.model.toplam, 12);
  assert.equal(eksik.modelEsigi, false);
  assert.throws(() => say(degistir("C07", "örnek k016.kendi", " ", sinir)), /hatalı alan/);
  const alternatif = say(sinir.map(f => ({ ...f, icerik: f.icerik
    .replace("G2 ilk / öğretim sonrası — gerekçe: B", "G2 ilk / öğretim sonrası — gerekçe: A")
  }))).k093;
  assert.equal(alternatif.modelEsigi, false);
  assert.equal(alternatif.alternatifEsigi, true);
  assert.equal(say(degistir("P01", "gösterildiyse) — gerekçe: B", "gösterildiyse) — gerekçe: A", sinir)).k093.aciklamaIncelemesi, false);
  assert.equal(say(degistir("P01", "G2 ilk / öğretim sonrası — gerekçe: A / B", "G2 ilk / öğretim sonrası — gerekçe: A / A", sinir)).k093.modelEsigi, false);
  console.log("K-492 anonim sayım geçti. K-016 alt grupları, K-093 çiftleri, K-180 tekil sayımı ve bozuk formlar sınandı.");
}
