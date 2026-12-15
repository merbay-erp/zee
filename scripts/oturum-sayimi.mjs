// K-492. Yalnız K-477 yürütücüsünün anonim Markdown çıktısını çevrimdışı sayar.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const kimlikler = "C01 C02 C03 C04 C05 C06 C07 C08 C09 C10 P01 P02 P03 P04 P05".split(" ");
const siralar = ["A-B-C", "B-C-A", "C-A-B"];
const gosterimler = "231 321 132 213 312 321 132 123 213 312 132 123 321 213 231".split(" ");
const yuzeyler = ["kelimelerin 3. öğesi yaz", "kelimelerin üçüncü öğesi yaz", "kelimelerin sıra. öğesi yaz"];
const programlar = [
  "01-merhaba-dunya", "02-degiskenler", "05-kosullar", "06-donguler", "08-listeler",
  "12-islem-tanimi", "14-not-ortalamasi", "23-desen-eslestirme", "32-ondalik-market",
  "07-sayi-tahmini", "26-paralel-gorevler"
];

class FormHatasi extends Error {}

function denetle(kosul, mesaj) {
  if (!kosul) throw new FormHatasi(mesaj);
}

function oku(ad, icerik) {
  const es = /^(\d{4}-\d\d-\d\d)-(C0[1-9]|C10|P0[1-5])\.md$/.exec(ad);
  denetle(es, "Dosya adı YYYY-AA-GG-C01.md biçiminde olmalı.");
  const [, tarih, kod] = es;
  const an = new Date(tarih + "T00:00:00Z");
  denetle(!isNaN(an) && an.toISOString().slice(0, 10) === tarih, "Geçersiz takvim tarihi.");
  const cocuk = kod.startsWith("C");
  const i = kimlikler.indexOf(kod);
  const sira = siralar[i % 3];
  const satirlar = icerik.replaceAll("\r\n", "\n").split("\n");
  let konum = 0;
  function bekle(kosul) {
    denetle(kosul, kod + " formunda eksik veya hatalı alan, satır " + konum + ".");
  }
  function satir() {
    while (satirlar[konum] === "") konum++;
    bekle(konum < satirlar.length);
    return satirlar[konum++];
  }
  function tam(metin) { bekle(satir() === metin); }
  function alan(desen) {
    const sonuc = desen.exec(satir());
    bekle(sonuc);
    return sonuc.slice(1);
  }
  // Yanıtın içindeki başlık, tercih veya Markdown çiti yeni alan açamaz.
  function blok(zorunlu = true) {
    const [cit] = alan(/^(~{3,})text$/);
    const bas = konum;
    while (konum < satirlar.length && satirlar[konum] !== cit) {
      bekle(!satirlar[konum].includes(cit));
      konum++;
    }
    bekle(konum < satirlar.length);
    const yanit = satirlar.slice(bas, konum++).join("\n").trim();
    bekle(!zorunlu || yanit.length > 0);
    // K-477'nin kaba iletişim filtresini dışa aktarımdan sonra da uygula.
    bekle(!/[^\s@]@[^\s@]+\.[^\s@]/.test(yanit) && !/(?:\d[ .()-]*){10,}/.test(yanit));
    return yanit;
  }
  function metin(etiket, zorunlu = true) {
    const s = satir();
    if (!zorunlu && s === etiket + " —") return;
    bekle(s === etiket);
    return blok(zorunlu);
  }

  tam("# Anonim usability katılımcı formu");
  tam("- Katılımcı kimliği: `" + kod + "`");
  tam("- Tarih: `" + tarih + "`");
  const [rol] = alan(/^- Yaş grubu\/rol \(kişisel ayrıntı yok\): (8–10|11–14|profesyonel)$/);
  bekle(cocuk ? rol !== "profesyonel" : rol === "profesyonel");
  tam("- Kart sırası: `" + sira + "`");
  tam("- Protokol sürümü: `K016-1`");
  tam("- Onam/izin süreci uygulandı: `evet`");
  tam("- Kayıt aracı: zeedili.com oturum yürütücüsü (K-320/K-477)");
  tam("## K-016 — gösterim öncesi serbest üretim");
  metin("- Değere bağlama için birebir yazdığı satır:");
  metin("- İki argümanlı cümle çağrısı için birebir yazdığı satır:");
  metin("- Uygulayıcı notu (yönlendirme yapmadan):", false);
  tam("## K-016 — kör kart sonuçları");
  const dogru = [];
  for (const kart of "ABC") {
    tam("### Kart " + kart);
    metin("- İlk açıklama (birebir):");
    const [sonra] = alan(/^- İlk \/ öğretim sonrası: (?:doğru|yanlış|kısmen) \/ (doğru|yanlış|kısmen)$/);
    if (sonra === "doğru") dogru.push(kart);
    metin("- Öğretim sonrası yazdığı (birebir):");
    alan(/^- İç içe kullanım: (?:evet|hayır) —$/);
    blok();
    alan(/^- Doğal \/ anlaşılır \/ yazarken seçerim: [1-5] \/ [1-5] \/ [1-5]$/);
    metin("- Birebir gerekçe:");
    metin("- Kendi yazımı varsa:", false);
  }
  const son = alan(/^- Son tercihler — doğal \/ anlaşılır \/ yazarken: ([ABC]|hiçbiri) \/ ([ABC]|hiçbiri) \/ ([ABC]|hiçbiri)$/);
  metin("- Son tercihlerin birebir nedeni:");
  metin("- “Hiçbiri” ise kendi yazımı:", son.includes("hiçbiri"));

  tam("## K-093 — gezme kartları");
  const tahminler = ["G1", "G2"].map(kart => {
    const [g, ilk, sonra] = alan(/^- (G[12]) ilk \/ öğretim sonrası — gerekçe: (A|B|diğer) \/ (A|B|diğer) — ilk:$/);
    bekle(g === kart);
    blok();
    metin(" sonra:");
    return [ilk, sonra];
  });
  const [g3, bos] = alan(/^- G3 \(gösterildiyse\) — gerekçe: (A|B|diğer|gösterilmedi) —( —)?$/);
  if (g3 === "gösterilmedi") bekle(cocuk && bos);
  else {
    bekle(!bos);
    blok();
  }

  tam("## K-180 — sıra erişimi");
  const serbest = metin("- Serbest üretim (birebir):");
  const gosterim = [...gosterimler[i]].map(n => yuzeyler[n - 1]).join(" | ");
  tam("- Kör tercih gösterim sırası: " + gosterim);
  const [kor] = alan(/^- Kör tercih: (.+) — nedeni:$/);
  bekle(yuzeyler.includes(kor));
  blok();
  const [taban, eksik] = alan(/^- Taban sorusu: (armut|kiraz|diğer)( —)?$/);
  if (eksik) bekle(taban !== "diğer");
  else blok(taban === "diğer");

  tam("## Sesli okuma");
  for (const program of cocuk ? programlar.slice(0, -1) : programlar) {
    metin("- `golden/" + program + ".dil` — yanıt:");
    metin(" takıldığı:", false);
  }
  tam("## Yazma görevi (" + (cocuk ? "çocuk" : "profesyonel") + ")");
  blok();
  tam("## Genel");
  metin("- En garip satır ve birebir nedeni:");
  alan(/^- Kapanış puanları — doğal \/ anlaşılır \/ tekrar ister mi: [1-5] \/ [1-5] \/ [1-5]$/);
  metin("- Serbest ek not (kişisel bilgi temizlenmiş):", false);
  bekle(satirlar.slice(konum).every(s => !s));
  return { kod, cocuk, sira, dogru, son, g3, tahminler, serbest, kor, taban };
}

export function say(dosyalar) {
  denetle(dosyalar.length === 15, "Tam 15 anonim form gerekiyor.");
  const formlar = dosyalar.map(({ ad, icerik }) => oku(ad, icerik));
  denetle(new Set(formlar.map(f => f.kod)).size === 15, "Aynı katılımcı kodu tekrarlanamaz.");
  const adet = kosul => formlar.filter(kosul).length;
  const dagilim = Object.fromEntries(siralar.map(s => [s, adet(f => f.sira === s)]));
  function grup(kosul) {
    const toplam = adet(kosul);
    const cocuk = adet(f => f.cocuk && kosul(f));
    return { toplam, cocuk, profesyonel: toplam - cocuk };
  }
  const k016 = {};
  for (const kart of "ABC") {
    const model = grup(f => f.dogru.includes(kart));
    const yazarken = grup(f => f.son[2] === kart);
    k016[kart] = {
      model, yazarken, dogal: adet(f => f.son[0] === kart), anlasilir: adet(f => f.son[1] === kart),
      modelEsigi: model.toplam >= 12 && model.cocuk >= 7 && model.profesyonel >= 4,
      tercihEsigi: yazarken.toplam >= 9 && yazarken.cocuk >= 6 && yazarken.profesyonel >= 3
    };
  }
  k016.hicbiri = {
    yazarken: grup(f => f.son[2] === "hiçbiri"),
    dogal: adet(f => f.son[0] === "hiçbiri"), anlasilir: adet(f => f.son[1] === "hiçbiri")
  };
  const tahmin = (tur, g2) => adet(f => f.tahminler[0][tur] === "B" && f.tahminler[1][tur] === g2);
  const ilkBB = tahmin(0, "B"), ilkBA = tahmin(0, "A"), sonraBB = tahmin(1, "B");
  const profesyonelG3B = adet(f => !f.cocuk && f.g3 === "B");
  const k093 = {
    ilkBB, ilkBA, sonraBB, profesyonelG3B,
    modelEsigi: ilkBB >= 10 && sonraBB >= 13, alternatifEsigi: ilkBA >= 10,
    aciklamaIncelemesi: profesyonelG3B >= 3
  };
  const k180 = {
    yuzeyler: yuzeyler.map(yuzey => ({
      yuzey, serbest: adet(f => f.serbest === yuzey), kor: adet(f => f.kor === yuzey),
      herIkisi: adet(f => f.serbest === yuzey && f.kor === yuzey),
      tekil: adet(f => f.serbest === yuzey || f.kor === yuzey)
    })),
    gosterimler: Object.fromEntries([...new Set(gosterimler)].sort().map(s =>
      [s, adet(f => gosterimler[kimlikler.indexOf(f.kod)] === s)])),
    serbestInceleme: adet(f => !yuzeyler.includes(f.serbest)),
    taban: Object.fromEntries(["armut", "kiraz", "diğer"].map(t => [t, adet(f => f.taban === t)]))
  };
  return { kapsam: "K016-1 sayımı. Onam, teknik kanıt ve karar insan incelemesi gerektirir.",
    dagilim, k016, k093, k180 };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    denetle(process.argv.length === 3, "Kullanım: node scripts/oturum-sayimi.mjs DİZİN");
    const dizin = process.argv[2];
    const dosyalar = readdirSync(dizin, { withFileTypes: true }).filter(d => /\.md$/i.test(d.name));
    denetle(dosyalar.length === 15 && dosyalar.every(d => d.isFile()), "Dizinde tam 15 normal Markdown dosyası gerekiyor.");
    const ozet = say(dosyalar.map(({ name: ad }) => ({
      ad, icerik: new TextDecoder("utf-8", { fatal: true }).decode(readFileSync(join(dizin, ad)))
    })));
    console.log(JSON.stringify(ozet, null, 2));
  } catch (hata) {
    // Sistem hataları yol, dosya adı veya form metni içerebilir.
    console.error(hata instanceof FormHatasi ? hata.message : "Dosyalar UTF-8 olarak okunamadı.");
    process.exitCode = 1;
  }
}
