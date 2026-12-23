// dillsp süreç istemcisi: yaşam döngüsü, çerçeveleme ve bekleyen istekler (K-530).
// VS Code'a bağımlı değildir; `extension.js` yapıştırıcıdır. npm bağımlılığı YOKTUR.
//
// Durumlar: kapali → baslatiliyor → hazir → duruyor → kapali
//           (beklenmeyen çıkış: → bekliyor → baslatiliyor, sınırlı sayıda; sonra basarisiz)
//
// Sözleşme:
// - `initialize` yanıtı gelmeden belge bildirimi gönderilmez; yanıttan sonra
//   `initialized` gider ve `hazir` geri çağrısı açık belgeleri yeniden gönderir.
// - Her bekleyen istek tam bir kez kapanır: yanıt, süre aşımı, iptal ya da sürecin
//   bitmesi. Süreç bitince hiçbir istek askıda kalmaz.
// - Eski sürecin çıktısı yeni sürecin isteğini kapatamaz (nesil sayacı).
// - `shutdown` yanıtı görülmeden `exit` gönderilmez.

const ISTEK_SURESI_MS = 10000;
const KAPANIS_SURESI_MS = 2000;
const YENIDEN_DENEME = [500, 1000, 2000, 4000];
const SAGLIKLI_SURE_MS = 60000;
const EN_BUYUK_CERCEVE = 32 * 1024 * 1024;

function istemci_olustur(bagimlilik) {
  const { spawn, yol, gunluk, hazir, bitti } = bagimlilik;
  const kur = bagimlilik.setTimeout || setTimeout;
  const boz = bagimlilik.clearTimeout || clearTimeout;
  const simdi = bagimlilik.simdi || Date.now;

  let durum = "kapali";
  let surec = null;
  let nesil = 0;
  let siradaki = 1;
  let deneme = 0;
  let baslangic = 0;
  let yeniden = null;
  let baslatma_kimligi = null;
  let kapanis_kimligi = null;
  const bekleyenler = new Map(); // kimlik -> { coz, sayac }

  const yaz = (metin) => {
    if (gunluk) gunluk(metin);
  };

  function kapat_bekleyeni(kimlik, deger) {
    const kayit = bekleyenler.get(kimlik);
    if (!kayit) return false;
    bekleyenler.delete(kimlik);
    boz(kayit.sayac);
    kayit.coz(deger);
    return true;
  }

  function hepsini_kapat() {
    for (const kimlik of [...bekleyenler.keys()]) kapat_bekleyeni(kimlik, null);
  }

  function ham_gonder(mesaj) {
    if (!surec) return false;
    const govde = JSON.stringify(mesaj);
    try {
      surec.stdin.write(`Content-Length: ${Buffer.byteLength(govde, "utf8")}\r\n\r\n${govde}`);
      return true;
    } catch (hata) {
      yaz(`dillsp'ye yazılamadı: ${hata.message || hata}`);
      return false;
    }
  }

  function bekleyen_ac(kimlik, sure) {
    return new Promise((coz) => {
      const sayac = kur(() => {
        if (kapat_bekleyeni(kimlik, null)) yaz(`istek ${kimlik} süre aşımına uğradı`);
      }, sure);
      bekleyenler.set(kimlik, { coz, sayac });
    });
  }

  function baslat() {
    if (durum === "baslatiliyor" || durum === "hazir" || durum === "duruyor") return true;
    boz(yeniden);
    yeniden = null;
    const benim = ++nesil;
    let cocuk;
    try {
      cocuk = spawn(yol, [], { stdio: ["pipe", "pipe", "pipe"] });
    } catch (hata) {
      durum = "basarisiz";
      yaz(`dillsp başlatılamadı: ${hata.message || hata}`);
      if (bitti) bitti({ baslatilamadi: true, yeniden: false });
      return false;
    }
    surec = cocuk;
    durum = "baslatiliyor";
    baslangic = simdi();

    let tampon = Buffer.alloc(0);
    let bitis_goruldu = false;
    const bitir = (neden, baslatilamadi) => {
      if (bitis_goruldu || benim !== nesil) return;
      bitis_goruldu = true;
      const istenen = durum === "duruyor";
      surec = null;
      hepsini_kapat();
      if (istenen) {
        durum = "kapali";
        return;
      }
      yaz(`dillsp sona erdi: ${neden}`);
      if (simdi() - baslangic >= SAGLIKLI_SURE_MS) deneme = 0;
      if (baslatilamadi || deneme >= YENIDEN_DENEME.length) {
        durum = "basarisiz";
        if (bitti) bitti({ baslatilamadi, yeniden: false });
        return;
      }
      durum = "bekliyor";
      const sure = YENIDEN_DENEME[deneme++];
      if (bitti) bitti({ baslatilamadi: false, yeniden: true });
      yeniden = kur(() => {
        yeniden = null;
        if (durum === "bekliyor") baslat();
      }, sure);
    };

    cocuk.on("error", (hata) => bitir(`hata: ${hata.message || hata}`, hata && hata.code === "ENOENT"));
    cocuk.on("exit", (kod, sinyal) => bitir(sinyal ? `sinyal ${sinyal}` : `çıkış kodu ${kod}`, false));
    cocuk.stdin.on("error", (hata) => yaz(`dillsp girişi kapandı: ${hata.message || hata}`));
    if (cocuk.stderr) cocuk.stderr.on("data", (parca) => yaz(parca.toString("utf8").trimEnd()));
    cocuk.stdout.on("data", (parca) => {
      if (benim !== nesil) return;
      tampon = Buffer.concat([tampon, parca]);
      for (;;) {
        const ayrac = tampon.indexOf("\r\n\r\n");
        if (ayrac < 0) return;
        const eslesme = /Content-Length: (\d+)/i.exec(tampon.slice(0, ayrac).toString("utf8"));
        if (!eslesme) {
          tampon = tampon.slice(ayrac + 4);
          continue;
        }
        const uzunluk = parseInt(eslesme[1], 10);
        if (uzunluk > EN_BUYUK_CERCEVE) {
          yaz("dillsp çerçevesi sınırı aşıyor; süreç durduruluyor");
          tampon = Buffer.alloc(0);
          try {
            cocuk.kill();
          } catch (_) {
            /* süreç zaten bitmiş olabilir */
          }
          return;
        }
        if (tampon.length < ayrac + 4 + uzunluk) return;
        const govde = tampon.slice(ayrac + 4, ayrac + 4 + uzunluk).toString("utf8");
        tampon = tampon.slice(ayrac + 4 + uzunluk);
        let mesaj;
        try {
          mesaj = JSON.parse(govde);
        } catch (_) {
          yaz("dillsp geçersiz JSON gönderdi; ileti atlandı");
          continue;
        }
        mesaj_isle(mesaj);
      }
    });

    baslatma_kimligi = siradaki++;
    const kimlik = baslatma_kimligi;
    bekleyen_ac(kimlik, ISTEK_SURESI_MS).then((sonuc) => {
      if (benim !== nesil || durum !== "baslatiliyor") return;
      if (sonuc === null) {
        yaz("dillsp initialize yanıtı vermedi");
        try {
          cocuk.kill();
        } catch (_) {
          /* süreç zaten bitmiş olabilir */
        }
        return;
      }
      durum = "hazir";
      ham_gonder({ jsonrpc: "2.0", method: "initialized", params: {} });
      if (hazir) hazir(sonuc);
    });
    ham_gonder({ jsonrpc: "2.0", id: kimlik, method: "initialize", params: {} });
    return true;
  }

  function mesaj_isle(mesaj) {
    if (mesaj && mesaj.id !== undefined && mesaj.method === undefined) {
      let deger = mesaj.result === undefined ? null : mesaj.result;
      // Başlatma ve kapanış yanıtı `null` sonuçla da "yanıt geldi" sayılır; hata yanıtı sayılmaz.
      const ozel = mesaj.id === baslatma_kimligi || mesaj.id === kapanis_kimligi;
      if (mesaj.error) deger = null;
      else if (ozel && deger === null) deger = {};
      kapat_bekleyeni(mesaj.id, deger);
      return;
    }
    if (mesaj && typeof mesaj.method === "string" && bagimlilik.bildirim) {
      bagimlilik.bildirim(mesaj.method, mesaj.params);
    }
  }

  function bildir(method, params) {
    if (durum !== "hazir") return false;
    return ham_gonder({ jsonrpc: "2.0", method, params });
  }

  function iste(method, params, secenek) {
    if (durum !== "hazir") return Promise.resolve(null);
    const kimlik = siradaki++;
    const soz = bekleyen_ac(kimlik, (secenek && secenek.sure) || ISTEK_SURESI_MS);
    if (!ham_gonder({ jsonrpc: "2.0", id: kimlik, method, params })) kapat_bekleyeni(kimlik, null);
    const iptal = secenek && secenek.iptal;
    if (iptal && typeof iptal.onCancellationRequested === "function") {
      iptal.onCancellationRequested(() => {
        if (kapat_bekleyeni(kimlik, null)) {
          ham_gonder({ jsonrpc: "2.0", method: "$/cancelRequest", params: { id: kimlik } });
        }
      });
    }
    return soz;
  }

  function oldur(cocuk) {
    try {
      cocuk.kill();
    } catch (_) {
      /* süreç zaten bitmiş olabilir */
    }
  }

  async function durdur() {
    boz(yeniden);
    yeniden = null;
    if (!surec || (durum !== "hazir" && durum !== "baslatiliyor")) {
      if (durum !== "duruyor") durum = "kapali";
      return;
    }
    const cocuk = surec;
    const hazirdi = durum === "hazir";
    durum = "duruyor";
    if (hazirdi) {
      kapanis_kimligi = siradaki++;
      const soz = bekleyen_ac(kapanis_kimligi, KAPANIS_SURESI_MS);
      ham_gonder({ jsonrpc: "2.0", id: kapanis_kimligi, method: "shutdown" });
      const yanit = await soz;
      // `exit` yalnız `shutdown` yanıtı görüldüyse gider; görülmediyse süreç sonlandırılır.
      if (yanit !== null && surec === cocuk) ham_gonder({ jsonrpc: "2.0", method: "exit" });
      else if (surec === cocuk) oldur(cocuk);
    } else {
      oldur(cocuk);
    }
    kur(() => {
      if (surec === cocuk) {
        try {
          cocuk.kill();
        } catch (_) {
          /* süreç zaten bitmiş olabilir */
        }
      }
    }, KAPANIS_SURESI_MS);
  }

  return {
    baslat,
    bildir,
    iste,
    durdur,
    durum: () => durum,
    bekleyen_sayisi: () => bekleyenler.size,
  };
}

module.exports = { istemci_olustur, ISTEK_SURESI_MS, KAPANIS_SURESI_MS, YENIDEN_DENEME };
