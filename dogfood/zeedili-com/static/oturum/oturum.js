// K-320: zee kullanılabilirlik oturum yürütücüsü (docs/usability-kiti.md, protokol K016-1).
// Veriler yalnız bu tarayıcıda (localStorage) tutulur; sunucuya hiçbir şey gönderilmez.
// Çıktı docs/usability-sonuclari/katilimci-sablonu.md biçimindeki anonim Markdown dosyasıdır.
(function () {
  "use strict";

  var KIMLIKLER = ["C01", "C02", "C03", "C04", "C05", "C06", "C07", "C08", "C09", "C10", "P01", "P02", "P03", "P04", "P05"];
  // Dengeli atama: her kart sırası beşer kişiye; profesyoneller üç sıraya dağılır.
  var SIRALAR = {
    C01: "A-B-C", C02: "B-C-A", C03: "C-A-B", C04: "A-B-C", C05: "B-C-A", C06: "C-A-B", C07: "A-B-C", C08: "B-C-A",
    C09: "C-A-B", C10: "A-B-C", P01: "B-C-A", P02: "C-A-B", P03: "A-B-C", P04: "B-C-A", P05: "C-A-B"
  };
  var KARTLAR = {
    A: { satir: "ortalama notlar için ortalamayı hesapla olsun", kural: "Sonuç adı başta, çağrı ortada; satır `olsun` ile biter." },
    B: { satir: "notlar için ortalamayı hesapla, sonucu ortalama olsun", kural: "Önce çağrı yazılır; `sonucu ... olsun` bölümü dönen değere ad verir." },
    C: { satir: "ortalama (notlar için ortalamayı hesapla) olsun", kural: "Sonuç adı başta; çağrı parantezin içinde, satır `olsun` ile biter." }
  };
  var K180_SATIRLAR = ["kelimelerin 3. öğesi yaz", "kelimelerin üçüncü öğesi yaz", "kelimelerin sıra. öğesi yaz"];
  // K-180 için her seçenek her konumda beş kez görünür. Bir K-016 kart
  // sırasına atanan beş katılımcının K-180 gösterim sıraları farklıdır.
  var K180_SIRALAR = {
    C01: "231", C02: "321", C03: "132", C04: "213", C05: "312",
    C06: "321", C07: "132", C08: "123", C09: "213", C10: "312",
    P01: "132", P02: "123", P03: "321", P04: "213", P05: "231"
  };
  var G1 = "yapı Kutu\n    adet TamSayı\n\nkutular boş liste olsun\nbir yeni Kutu olsun\nbirin adedi 1 olsun\nkutulara biri ekle\nher kutu için\n    kutunun adedi 9 olsun\nkutuların json metni yaz";
  var G2 = "sayılar 1, 2, 3 listesi olsun\nher sayı için\n    sayı 7 olsun\nsayıların json metni yaz";
  var G3 = "sayılar 1, 2 listesi olsun\nyedek sayılar olsun\nher sayı için\n    sayı 7 olsun\nyedeğin json metni yaz";

  // Bir bölüm içinde aynı süre işler. Alt sayfalarda yalnız onaylanmış yanıtlarla ilerlenir.
  var BOLUMLER = [
    ["Katılımcı", 0, ["kurulum"]],
    ["1 Isınma", 2, ["isinma"]],
    ["2 K-016 serbest", 3, ["serbest"]],
    ["3 K-016 kartlar", 8, ["ilk1", "icice1", "kural1", "ilk2", "icice2", "kural2", "ilk3", "icice3", "kural3", "tercih"]],
    ["4 Sesli okuma", 7, ["okuma"]],
    ["5 K-180 sıra", 3, ["serbest180", "kor180", "taban180"]],
    ["6 K-093 gezme", 7, ["ilk093", "sonra093", "istek", "g3"]],
    ["7 Yazma görevi", 5, ["yazma"]],
    ["8 Kapanış", 2, ["kapanis"]],
    ["Bitir", 0, ["bitir"]]
  ];
  var ADIMLAR = BOLUMLER.flatMap(function (b) { return b[2]; });
  var kok = document.getElementById("kok");
  var disaAktar = document.getElementById("disaAktar");
  var veri, adim, alanlar, kayit, sureBaslangic, sureHedef;

  function sifirla(kimlik) {
    var bugun = new Date();
    bugun.setMinutes(bugun.getMinutes() - bugun.getTimezoneOffset());
    veri = { kimlik: kimlik, tarih: bugun.toISOString().slice(0, 10) };
    adim = "kurulum";
    sureBaslangic = null;
    kayit = null;
  }
  function bolum() { return BOLUMLER.find(function (b) { return b[2].includes(adim); }); }
  function sonraki(a) {
    var yeni = ADIMLAR[ADIMLAR.indexOf(a) + 1];
    if (yeni === "istek" && !cocukMu()) return "g3";
    if (yeni === "g3" && d("k093.G3.gosterildi") === "hayır") return "yazma";
    return yeni;
  }
  function anahtar() { return "zee-oturum-k477-" + veri.kimlik; }
  function uyari(mesaj) { document.getElementById("uyari").textContent = mesaj; }
  function al(yol) { return veri[yol]; }
  function kac(s) { return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]; }); }
  function cocukMu() { return veri.kimlik.charAt(0) === "C"; }


  // Aynı tanımlar hem görünür formu hem de devam kaydını doğrular.
  function metin(yol, etiket, istegeBagli) {
    alanlar.set(yol, { etiket, istegeBagli });
    return '<label>' + kac(etiket) + (istegeBagli ? ' (isteğe bağlı)' : '') +
      '<textarea autocomplete="off" spellcheck="false" data-k="' + yol + '" placeholder="Birebir yaz, kişisel bilgi yazma">' +
      kac(al(yol)) + '</textarea></label>';
  }
  function secim(yol, etiket, secenekler) {
    alanlar.set(yol, { etiket, secenekler });
    var h = '<label>' + kac(etiket) + '</label><div class="secenekler">';
    secenekler.forEach(function (s) {
      h += '<label><input autocomplete="off" type="radio" name="' + yol + '" data-k="' + yol + '" value="' + kac(s) + '"' + (al(yol) === s ? " checked" : "") + '>' + kac(s) + '</label>';
    });
    return h + '</div>';
  }
  function puan(yol, etiket) { return secim(yol, etiket, ["1", "2", "3", "4", "5"]); }
  function oku(baslik, metinler) { return '<div class="oku"><b>' + kac(baslik) + '</b>' + metinler + '</div>'; }
  function goster(m, kod) { return '<div class="goster' + (kod ? " kod" : "") + '">' + kac(m) + '</div>'; }
  function programKodu(kod) {
    var satirlar = kod.split("\n").filter(function (s) { return !/^\s*#/.test(s); });
    while (satirlar.length && !satirlar[0].trim()) satirlar.shift();
    return satirlar.join("\n").replace(/\s+$/, "");
  }
  function secenekler180() {
    return K180_SIRALAR[veri.kimlik].split("").map(function (no) { return K180_SATIRLAR[Number(no) - 1]; });
  }

  function adimHtml(a) {
    alanlar = new Map();
    if (a === "kurulum") {
      var sec = '<label>Anonim kimlik<select autocomplete="off" id="kimlik"><option value="">— seç —</option>';
      KIMLIKLER.forEach(function (k) { sec += '<option' + (veri.kimlik === k ? " selected" : "") + '>' + k + '</option>'; });
      sec += '</select></label>';
      var h = '<div class="kart"><h2>Katılımcı</h2><p>C01–C10 için 8–14 yaş, P01–P05 için profesyonel. İsim, okul, e-posta ya da ses ve görüntü kaydetme.</p>' +
        '<p>Önce <a href="onam.html" target="_blank" rel="noopener">onam formunu</a> uygula. Katılımcı istediği an durabilir. İmzalı belge uygulayıcıda kalır.</p>' + sec;
      if (!veri.kimlik) return h + '</div>';
      alanlar.set("tarih", { etiket: "Tarih" });
      return h + secim("onam", cocukMu() ? "Veli veya vasi onamı ve çocuğun sözlü onayı alındı" : "Katılımcı onayı alındı", ["evet", "hayır"]) +
        '<label>Tarih (YYYY-AA-GG)<input type="text" autocomplete="off" data-k="tarih" value="' + kac(veri.tarih) + '"></label>' +
        secim("yas", cocukMu() ? "Yaş grubu" : "Rol", cocukMu() ? ["8–10", "11–14"] : ["profesyonel"]) +
        '<p class="not">Onayladığın her sayfa yalnız bu tarayıcıda saklanır. Aynı kodla devam etmek için onamı yeniden doğrula. Mevcut yanıtların üzerine yazılmaz.</p></div>';
    }
    if (a === "isinma") {
      return '<div class="kart"><h2>Isınma · 2 dk</h2>' + oku("Oku", '“Bilgisayara Türkçe komut veren bir dil deniyoruz. Doğru cevap yok; takıldığın her yer bizim hatamız, senin değil.”') + '</div>';
    }
    if (a === "serbest") {
      return '<div class="kart"><h2>K-016 serbest üretim · 3 dk</h2><p class="not">Hiç çağrı örneği göstermeden yazdır. Satırı düzeltme, Zee kuralı öğretme.</p>' +
        oku("Görev 1", '“<code>notlar</code> listesinin ortalamasını hesaplayan işlemi çağır ve sonucu <code>ortalama</code> adlı değere bağla.”') +
        metin("k016.serbestBag", "Değere bağlama için birebir yazdığı satır") +
        oku("Görev 2", '“<code>selamla</code> işlemini <code>"Ayşe"</code> ve <code>10</code> ile çağır; bu işlem değer döndürmüyor.”') +
        metin("k016.serbestCumle", "İki argümanlı cümle çağrısı için birebir yazdığı satır") +
        metin("k016.serbestNot", "Uygulayıcı notu (yönlendirme yapmadan)", true) + '</div>';
    }

    if (/^(ilk|icice|kural)[123]$/.test(a)) {
      var no = a.slice(-1);
      var kart = KARTLAR[SIRALAR[veri.kimlik].split("-")[Number(no) - 1]];
      var y = "k016.kart." + no;
      var bas = '<div class="kart"><h2>Kart ' + no + '</h2>' + goster(kart.satir, true);
      if (a.startsWith("ilk")) {
        return bas + oku("Sor", "“Bu ne yapar?”") + metin(y + ".ilk", "Birebir açıklama") +
          secim(y + ".ilkDogru", "İlk açıklama doğru zihinsel model mi?", ["doğru", "yanlış", "kısmen"]) + '</div>';
      }
      if (a.startsWith("icice")) {
        return bas + oku("Sor", "“Bu çağrının sonucunu başka bir işleme doğrudan vermek istersen nasıl yazarsın?”") +
          metin(y + ".icice", "İç içe kullanım için yazdığı veya yazamıyorsa söylediği (birebir)") +
          secim(y + ".iciceOldu", "İç içe kullanım yazılabildi mi?", ["evet", "hayır"]) + '</div>';
      }
      return bas + oku("Kural cümlesi (yalnız bunu oku)", kac(kart.kural)) +
        oku("Yeni görev", '“<code>fiyatlar</code> listesinin medyanını hesapla ve sonucu <code>medyan</code> adına bağla.”') +
        metin(y + ".sonra", "Öğretim sonrası yazdığı/açıkladığı (birebir)") +
        secim(y + ".sonraDogru", "Öğretim sonrası doğru zihinsel model mi? (çağrılan işlem + bağlanan ad)", ["doğru", "yanlış", "kısmen"]) +
        '<div class="izgara"><div>' + puan(y + ".dogal", "Doğallık 1–5") + '</div><div>' + puan(y + ".anlasilir", "Anlaşılırlık 1–5") + '</div><div>' + puan(y + ".secerim", "Yazarken seçerim 1–5") + '</div></div>' +
        metin(y + ".gerekce", "Birebir gerekçe") +
        metin(y + ".kendi", "“Hiçbiri, ben şöyle yazardım” yanıtı", true) + '</div>';
    }
    if (a === "tercih") {
      var tercihler = ["Kart 1", "Kart 2", "Kart 3", "hiçbiri"];
      var ornekler = SIRALAR[veri.kimlik].split("-").map(function (k, i) {
        return '<b>Kart ' + (i + 1) + '</b>' + goster(KARTLAR[k].satir, true);
      }).join("");
      return '<div class="kart"><h2>Son tercihler</h2>' + ornekler + oku("Oku", "“Her soruda farklı bir kart seçebilirsin.”") +
        secim("k016.sonDogal", "En doğal", tercihler) + secim("k016.sonAnlasilir", "En anlaşılır", tercihler) +
        secim("k016.sonYazarken", "Yazarken seçerim", tercihler) + metin("k016.sonNeden", "Birebir nedeni") +
        metin("k016.kendi", "“Hiçbiri” ise kendi yazımı veya açıklaması", true) + '</div>';
    }
    if (a === "okuma") {
      var o = '<div class="kart"><h2>Sesli okuma · 7 dk</h2><p class="not">Satırı önce okusun, sonra “sence bu ne yapar?” Cevabı yaz. Yorum satırları gösterilmez.</p></div>';
      window.OTURUM_PROGRAMLARI.forEach(function (p) {
        if (p.yalniz_profesyonel && cocukMu()) return;
        var y = "okuma.p" + p.no;
        o += '<div class="kart"><h2>' + "Program " + kac(p.no) + '</h2>' + goster(programKodu(p.kod), true) +
          metin(y + ".yanit", "“Sence bu ne yapar?” (birebir)") + metin(y + ".takildi", "Takıldığı satırlar / yanlış tahmin (birebir)", true) + '</div>';
      });
      return o;
    }
    if (a === "serbest180") {
      return '<div class="kart"><h2>K-180 sıra erişimi</h2>' +
        oku("Serbest üretim (öğretmeden)", '“Elinde <code>kelimeler</code> diye bir liste var; üçüncü kelimeyi ekrana yazdıran tek satırı yaz.”') +
        metin("k180.serbest", "Birebir yazdığı satır") + '</div>';
    }
    if (a === "kor180") {
      var sira = secenekler180();
      return '<div class="kart"><h2>K-180 kör tercih</h2>' + oku("Sor", "“Sana en doğal geleni seç, neden?”") +
        secim("k180.kor", "Seçtiği satır", sira) + metin("k180.neden", "Nedeni (birebir)") + '</div>';
    }
    if (a === "taban180") {
      return '<div class="kart"><h2>K-180 taban sorusu</h2>' +
        oku("Sor", '“<code>elma, armut, kiraz</code> listesinde <code>2. öğesi</code> sence hangisi?”') +
        secim("k180.taban", "Cevabı", ["armut", "kiraz", "diğer"]) + metin("k180.tabanNot", "“Diğer” ise birebir", true) + '</div>';
    }
    if (a === "ilk093" || a === "sonra093") {
      var ilk = a === "ilk093";
      function kartG(ad, kod, a1, a2) {
        var yol = "k093." + ad + (ilk ? ".ilk" : ".sonra");
        return '<div class="kart"><h2>Kart ' + ad + '</h2>' + goster(kod, true) +
          '<p><b>A</b> <code>' + kac(a1) + '</code> · <b>B</b> <code>' + kac(a2) + '</code></p>' +
          secim(yol, ilk ? "İlk tahmin (öğretmeden)" : "Tek cümleden sonra tahmin", ["A", "B", "diğer"]) +
          metin(yol + "Neden", "“Neden?” (birebir, diğer seçildiyse tahmini de yaz)") + '</div>';
      }
      return '<div class="kart"><h2>K-093 gezme kartları</h2>' +
        (ilk ? '<p>G1 ve G2 için ayrı ayrı son satırın çıktısını sor. Kural öğretme, doğru ya da yanlış deme.</p>' :
          oku("Yalnız bu cümleyi oku ve yeniden sor", "“Her öğe için dediğinde, döngü adının tur sonundaki değeri listedeki aynı yere geri konur; listenin bir kopyası ayrı değerdir.”")) +
        '</div>' + kartG("G1", G1, '[{"adet":1}]', '[{"adet":9}]') + kartG("G2", G2, "[1,2,3]", "[7,7,7]");
    }
    if (a === "istek") {
      return '<div class="kart"><h2>Ek kart</h2>' +
        secim("k093.G3.gosterildi", "Çocuk ek kartı görmek istiyor mu?", ["evet", "hayır"]) + '</div>';
    }
    if (a === "g3") {
      return '<div class="kart"><h2>Kart G3</h2>' + goster(G3, true) + '<p><b>A</b> <code>[1,2]</code> · <b>B</b> <code>[7,7]</code></p>' +
        secim("k093.G3.cevap", "Cevabı", ["A", "B", "diğer"]) +
        metin("k093.G3.neden", "Gerekçe (birebir, diğer seçildiyse tahmini de yaz)") + '</div>';
    }
    if (a === "yazma") {
      var gorev = cocukMu() ? "“Yaşını soran, 10'dan büyükse 'abisin/ablasın', değilse 'kardeşsin' diyen programı yaz.”"
        : "“Bir liste sayının ortalamasını alan işlemi tanımla ve çağır; sıfır bölme durumunu hatasını döndür ile ele al.”";
      return '<div class="kart"><h2>Genel yazma görevi · 5 dk</h2>' + oku("Görev", gorev) +
        metin("yazma.metin", "Yazdığı program / icat ettiği sözdizimi (ALTIN DEĞERİNDE — birebir)") + '</div>';
    }
    if (a === "kapanis") {
      return '<div class="kart"><h2>Kapanış · 2 dk</h2>' + oku("Sor", "“En garip gelen satır hangisiydi?”") +
        metin("kapanis.garip", "En garip satır ve birebir nedeni") +
        '<div class="izgara"><div>' + puan("kapanis.dogal", "Doğal 1–5") + '</div><div>' + puan("kapanis.anlasilir", "Anlaşılır 1–5") + '</div><div>' + puan("kapanis.tekrar", "Tekrar ister mi 1–5") + '</div></div>' +
        metin("kapanis.ekNot", "Serbest ek not (kişisel bilgi temizlenmiş)", true) + '</div>';
    }
    return '<div class="kart"><h2>Bitir</h2><p>Katılımcı ayrıldıktan sonra önizlemeyi tek başına denetle. Ad, okul, iletişim bilgisi veya kişiyi tanımlayabilecek ayrıntı varsa kaydı sil. Onam formunu ekleme.</p>' +
      '<details><summary>Uygulayıcı için önizleme</summary><pre>' + kac(markdown()) + '</pre></details>' +
      '<label><input id="anonim" type="checkbox" autocomplete="off"> Tüm yanıtları gözden geçirdim, kişisel bilgi yok.</label>' +
      '<p><code>' + kac(dosyaAdi()) + '</code> dosyasını indirdikten sonra cihazdaki kaydı sil. İndirilmiş dosyalar ayrıca silinir.</p>' +
      '<button id="indir2" disabled>Formu indir (.md)</button></div>';
  }

  function hata(a) {
    if (!KIMLIKLER.includes(veri.kimlik) || veri.onam !== "evet") return "Anonim kodu seç ve gerekli onamı al. Onam olmadan oturuma başlanamaz.";
    for (var [k, alan] of alanlar) {
      var v = veri[k];
      if (alan.istegeBagli && v === undefined) continue;
      if (typeof v !== "string" || (!alan.istegeBagli && !v.trim()) || (alan.secenekler && !alan.secenekler.includes(v))) {
        return "Yanıtı kontrol et → " + alan.etiket;
      }
      if (!alan.secenekler && k !== "tarih" && (/[^\s@]@[^\s@]+\.[^\s@]/.test(v) || /(?:\d[ .()-]*){10,}/.test(v))) {
        return "İletişim bilgisine benzeyen kısmı kaldır → " + alan.etiket;
      }
    }
    if (a === "kurulum") {
      var tarih = new Date(veri.tarih + "T00:00:00Z");
      if (!/^\d{4}-\d{2}-\d{2}$/.test(veri.tarih) || isNaN(tarih.getTime()) || tarih.toISOString().slice(0, 10) !== veri.tarih)
        return "Geçerli bir tarih gir (YYYY-AA-GG).";
    }
    if (a === "tercih" && ["sonDogal", "sonAnlasilir", "sonYazarken"].some(function (k) {
      return d("k016." + k) === "hiçbiri";
    }) && !d("k016.kendi").trim()) return "“Hiçbiri” yanıtı için kendi yazımını veya açıklamasını kaydet.";
    if (a === "taban180" && d("k180.taban") === "diğer" && !d("k180.tabanNot").trim()) return "Diğer yanıtını birebir kaydet.";
    return "";
  }

  // Doğrulanmamış kaydın gelecek sayfaları açmasına veya alan eklemesine izin verme.
  function devamEt(metin) {
    var yeni = veri;
    try {
      var eski = JSON.parse(metin);
      if (eski.protokol !== "K016-1" || eski.veri.kimlik !== yeni.kimlik || eski.veri.yas !== yeni.yas) throw Error();
      veri = eski.veri;
      var izinli = new Set(["kimlik"]);
      var a = "kurulum";
      while (a !== eski.adim && a !== "bitir") {
        adimHtml(a);
        if (hata(a)) throw Error();
        alanlar.forEach(function (_, k) { izinli.add(k); });
        a = sonraki(a);
      }
      if (a === "kurulum" || a !== eski.adim || Object.keys(veri).some(function (k) { return !izinli.has(k); })) throw Error();
      kayit = metin;
      adim = a;
      ciz();
    } catch (e) {
      veri = yeni;
      adim = "kurulum";
      kayit = null;
      ciz();
      uyari("Kayıt eksik veya uyumsuz. Üzerine yazılmadı. Doğru kodu seç ya da kullanılamayan kaydı sil.");
    }
  }

  function ilerle() {
    if (adim === "bitir") return;
    var sorun = hata(adim);
    if (sorun) return uyari(sorun);
    var yeni = sonraki(adim);
    try {
      var son = localStorage.getItem(anahtar());
      if (adim === "kurulum" && son !== null) {
        if (confirm("Bu kodda kayıt var. Aynı katılımcı ve oturum ise kayıtlı tarihle devam et.")) devamEt(son);
        return;
      }
      if (son !== kayit) return uyari("Kayıt başka bir sekmede değişti veya silindi. Sayfayı yeniden aç.");
      var metin = JSON.stringify({ protokol: "K016-1", adim: yeni, veri });
      localStorage.setItem(anahtar(), metin);
      kayit = metin;
    } catch (e) {
      return uyari("Cihaza kaydedilemedi. Devam etmeden tarayıcı depolamasını kontrol et veya kâğıt kullan.");
    }
    if (!bolum()[2].includes(yeni)) sureBaslangic = null;
    adim = yeni;
    ciz();
  }

  function ciz() {
    var b = bolum();
    var nav = '<div class="adimlar yazdirma-yok">';
    BOLUMLER.forEach(function (s) {
      nav += '<button disabled' + (s === b ? ' class="aktif" aria-current="step"' : "") + '>' + kac(s[0]) + '</button>';
    });
    var alt = '<div class="ust yay yazdirma-yok">' +
      (veri.kimlik ? '<button class="tehlike" id="sil">Oturumu bırak ve bu kodun kaydını sil</button>' : "") +
      (b[1] ? '<button class="ikincil" id="sureBaslat">Süreyi başlat (' + b[1] + ' dk)</button>' : "") +
      (veri.kimlik && adim !== "bitir" ? '<button id="ileri">Onayla ve ilerle →</button>' : "") + '</div>';
    kok.innerHTML = nav + '</div>' + adimHtml(adim) + '<p role="alert" id="uyari"></p>' + alt;
    document.getElementById("durum").textContent = (veri.kimlik ? veri.kimlik + " · " : "") + "K016-1 · Yalnız bu cihazda · Onaylanan sayfalar kilitlenir";
    disaAktar.disabled = true;
    window.scrollTo(0, 0);
  }

  function yanit(e) {
    var t = e.target;
    var k = t.getAttribute("data-k");
    if (alanlar.has(k) && (t.type !== "radio" || t.checked)) veri[k] = t.value;
  }
  kok.addEventListener("input", yanit);
  kok.addEventListener("change", function (e) {
    var t = e.target;
    if (adim === "kurulum" && t.id === "kimlik") {
      sifirla(KIMLIKLER.includes(t.value) ? t.value : "");
      ciz();
    } else if (adim === "bitir" && t.id === "anonim") {
      disaAktar.disabled = document.getElementById("indir2").disabled = !t.checked;
    } else yanit(e);
  });
  kok.addEventListener("click", function (e) {
    var id = e.target.id;
    if (id === "ileri") ilerle();
    else if (id === "sureBaslat") { sureBaslangic = Date.now(); sureHedef = bolum()[1] * 60; }
    else if (id === "indir2") indir();
    else if (id === "sil" && veri.kimlik && confirm(veri.kimlik + " için bu tarayıcıdaki oturum kayıtları silinsin mi? İndirilen dosyaları ayrıca sil.")) {
      try {
        localStorage.removeItem(anahtar());
        localStorage.removeItem("zee-oturum-" + veri.kimlik);
      } catch (e) {
        return uyari("Silme doğrulanamadı. Tarayıcı ayarlarından bu sitenin verilerini temizle.");
      }
      sifirla("");
      ciz();
    }
  });
  disaAktar.addEventListener("click", indir);

  setInterval(function () {
    var el = document.getElementById("sure");
    if (!sureBaslangic) { el.textContent = "--:--"; return; }
    var gecen = Math.floor((Date.now() - sureBaslangic) / 1000), kalan = sureHedef - gecen;
    var m = Math.floor(Math.abs(kalan) / 60), s = Math.abs(kalan) % 60;
    el.textContent = (kalan < 0 ? "+" : "") + m + ":" + (s < 10 ? "0" : "") + s;
    el.className = "sure" + (kalan < 0 ? " asti" : "");
  }, 500);

  function dosyaAdi() { return (veri.tarih || "YYYY-AA-GG") + "-" + (veri.kimlik || "C__") + ".md"; }
  function d(yol) { var v = al(yol); return v == null || v === "" ? "" : String(v).replace(/\r/g, ""); }
  // Birebir yanıt Markdown biçimi, bağlantısı veya yeni bir form alanı oluşturmasın.
  function blok(v) {
    if (!v) return " —";
    var uzunluk = 2;
    for (var dizi of v.matchAll(/~+/g)) uzunluk = Math.max(uzunluk, dizi[0].length);
    var sinir = "~".repeat(uzunluk + 1);
    return "\n\n" + sinir + "text\n" + v + "\n" + sinir + "\n";
  }
  function tercih(yol) {
    var v = d(yol);
    return v === "hiçbiri" ? v : SIRALAR[veri.kimlik].split("-")[Number(v.slice(-1)) - 1];
  }

  function markdown() {
    var L = [];
    L.push("# Anonim usability katılımcı formu", "");
    L.push("- Katılımcı kimliği: `" + veri.kimlik + "`", "- Tarih: `" + d("tarih") + "`", "- Yaş grubu/rol (kişisel ayrıntı yok): " + d("yas"),
      "- Kart sırası: `" + SIRALAR[veri.kimlik] + "`", "- Protokol sürümü: `K016-1`", "- Onam/izin süreci uygulandı: `" + (d("onam") || "boş") + "`",
      "- Kayıt aracı: zeedili.com oturum yürütücüsü (K-320/K-477)", "");
    L.push("## K-016 — gösterim öncesi serbest üretim", "");
    L.push("- Değere bağlama için birebir yazdığı satır:" + blok(d("k016.serbestBag")));
    L.push("- İki argümanlı cümle çağrısı için birebir yazdığı satır:" + blok(d("k016.serbestCumle")));
    L.push("- Uygulayıcı notu (yönlendirme yapmadan):" + blok(d("k016.serbestNot")), "");
    L.push("## K-016 — kör kart sonuçları", "");
    ["A", "B", "C"].forEach(function (k) {
      var y = "k016.kart." + (SIRALAR[veri.kimlik].split("-").indexOf(k) + 1);
      L.push("### Kart " + k, "");
      L.push("- İlk açıklama (birebir):" + blok(d(y + ".ilk")));
      L.push("- İlk / öğretim sonrası: " + (d(y + ".ilkDogru") || "boş") + " / " + (d(y + ".sonraDogru") || "boş"));
      L.push("- Öğretim sonrası yazdığı (birebir):" + blok(d(y + ".sonra")));
      L.push("- İç içe kullanım: " + (d(y + ".iciceOldu") || "boş") + " —" + blok(d(y + ".icice")));
      L.push("- Doğal / anlaşılır / yazarken seçerim: " + (d(y + ".dogal") || "-") + " / " + (d(y + ".anlasilir") || "-") + " / " + (d(y + ".secerim") || "-"));
      L.push("- Birebir gerekçe:" + blok(d(y + ".gerekce")));
      L.push("- Kendi yazımı varsa:" + blok(d(y + ".kendi")), "");
    });
    L.push("- Son tercihler — doğal / anlaşılır / yazarken: " + tercih("k016.sonDogal") + " / " + tercih("k016.sonAnlasilir") + " / " + tercih("k016.sonYazarken"));
    L.push("- Son tercihlerin birebir nedeni:" + blok(d("k016.sonNeden")));
    L.push("- “Hiçbiri” ise kendi yazımı:" + blok(d("k016.kendi")), "");
    L.push("## K-093 — gezme kartları", "");
    ["G1", "G2"].forEach(function (g) {
      L.push("- " + g + " ilk / öğretim sonrası — gerekçe: " + (d("k093." + g + ".ilk") || "-") + " / " + (d("k093." + g + ".sonra") || "-") +
        " — ilk:" + blok(d("k093." + g + ".ilkNeden")) + " sonra:" + blok(d("k093." + g + ".sonraNeden")));
    });
    L.push("- G3 (gösterildiyse) — gerekçe: " + (!cocukMu() || d("k093.G3.gosterildi") === "evet" ? (d("k093.G3.cevap") || "-") : "gösterilmedi") + " —" + blok(d("k093.G3.neden")), "");
    L.push("## K-180 — sıra erişimi", "");
    L.push("- Serbest üretim (birebir):" + blok(d("k180.serbest")));
    L.push("- Kör tercih gösterim sırası: " + secenekler180().join(" | "));
    L.push("- Kör tercih: " + (d("k180.kor") || "-") + " — nedeni:" + blok(d("k180.neden")));
    L.push("- Taban sorusu: " + (d("k180.taban") || "-") + blok(d("k180.tabanNot")), "");
    L.push("## Sesli okuma", "");
    window.OTURUM_PROGRAMLARI.forEach(function (p) {
      if (p.yalniz_profesyonel && cocukMu()) return;
      L.push("- `" + p.dosya + "` — yanıt:" + blok(d("okuma.p" + p.no + ".yanit")) + " takıldığı:" + blok(d("okuma.p" + p.no + ".takildi")));
    });
    L.push("", "## Yazma görevi (" + (cocukMu() ? "çocuk" : "profesyonel") + ")", "");
    L.push(blok(d("yazma.metin")), "");
    L.push("## Genel", "");
    L.push("- En garip satır ve birebir nedeni:" + blok(d("kapanis.garip")));
    L.push("- Kapanış puanları — doğal / anlaşılır / tekrar ister mi: " + (d("kapanis.dogal") || "-") + " / " + (d("kapanis.anlasilir") || "-") + " / " + (d("kapanis.tekrar") || "-"));
    L.push("- Serbest ek not (kişisel bilgi temizlenmiş):" + blok(d("kapanis.ekNot")), "");
    return L.join("\n");
  }

  function indir() {
    if (adim !== "bitir" || veri.onam !== "evet" || !document.getElementById("anonim").checked) return;
    try {
      if (localStorage.getItem(anahtar()) !== kayit) return uyari("Kayıt değişti veya silindi. Sayfayı yeniden aç.");
    } catch (e) {
      return uyari("Cihazdaki kayıt doğrulanamadı. Tarayıcı depolamasını kontrol et.");
    }
    var b = new Blob([markdown()], { type: "text/markdown;charset=utf-8" });
    var a = document.createElement("a"); a.href = URL.createObjectURL(b); a.download = dosyaAdi();
    document.body.appendChild(a); a.click(); setTimeout(function () { URL.revokeObjectURL(a.href); a.remove(); }, 500);
  }

  if (!Array.isArray(window.OTURUM_PROGRAMLARI) ||
      window.OTURUM_PROGRAMLARI.map(function (p) { return p.no; }).join() !== "01,02,05,06,08,12,14,23,32,07,26" ||
      !window.OTURUM_PROGRAMLARI.every(function (p) { return p.kod && p.yalniz_profesyonel === (p.no === "26"); })) {
    kok.textContent = "Okuma programları yüklenemedi. Oturuma başlamadan sayfayı yeniden aç.";
    return;
  }
  sifirla("");
  ciz();
})();
