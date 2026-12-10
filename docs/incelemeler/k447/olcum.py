"""K-447 gözlemsel ölçüm: uzun ömürlü web sürecinde gecikme, hacim ve bellek.

Kullanım: python3 -I -B olcum.py <dil-ikilisi> <çıktı.json> [--sure SN] [--uzun SN]
Kapalı döngü: her istemci yanıtı alınca yeni bağlantıyla sıradaki isteği yollar.
Gözlemseldir (ADR-045/049 tabanı değil); eşik uygulanmaz.
"""
import argparse, collections, hashlib, json, multiprocessing as mp, os, platform
import shutil, signal, socket, subprocess, tempfile, threading, time

BURASI = os.path.dirname(os.path.abspath(__file__))
KAYNAK = os.path.join(BURASI, "yuk.dil")
ISTEMCI_SURECI = 6


def ozet(yol):
    with open(yol, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def bos_kapi():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def istek(kapi, yol, n):
    t = time.perf_counter()
    with socket.create_connection(("127.0.0.1", kapi), timeout=30) as s:
        s.sendall(f"GET {yol} HTTP/1.1\r\nHost: urun.test\r\nForwarded: for=203.0.113.{n % 200 + 1};"
                  "proto=https;host=urun.test\r\nConnection: close\r\n\r\n".encode())
        veri = b""
        while parca := s.recv(65536):
            veri += parca
    bas, _, govde = veri.partition(b"\r\n\r\n")
    boy = next((int(x.split(b":")[1]) for x in bas.split(b"\r\n")
                if x.lower().startswith(b"content-length:")), -1)
    durum = bas.split(b" ", 2)[1].decode() if bas.startswith(b"HTTP/") else "bozuk"
    return (durum if len(govde) == boy else "eksik"), time.perf_counter() - t


def istemci_sureci(kapi, yol, dizi, baslangic, bitis, kuyruk):
    sonuc, kilit = [], threading.Lock()

    def dongu(no):
        yerel, n = [], no * 37
        time.sleep(max(0, baslangic - time.time()))
        while time.time() < bitis:
            n += 1
            try:
                yerel.append(istek(kapi, yol, n))
            except OSError as h:
                yerel.append((type(h).__name__, None))
        with kilit:
            sonuc.extend(yerel)

    isler = [threading.Thread(target=dongu, args=(i,)) for i in dizi]
    [i.start() for i in isler]; [i.join() for i in isler]
    kuyruk.put(sonuc)


def yuk(kapi, yol, esz, sure):
    surec = min(esz, ISTEMCI_SURECI)
    kuyruk, baslangic = mp.Queue(), time.time() + 1.0
    isler = [mp.Process(target=istemci_sureci, args=(kapi, yol, range(i, esz, surec), baslangic,
             baslangic + sure, kuyruk)) for i in range(surec)]
    [i.start() for i in isler]
    hepsi = [x for _ in isler for x in kuyruk.get(timeout=sure + 120)]
    gecen = time.time() - baslangic
    [i.join() for i in isler]
    lat = sorted(s for d, s in hepsi if d == "200")
    yuzde = lambda p: round(lat[min(len(lat) - 1, int(len(lat) * p))] * 1000, 2) if lat else None
    return {"yol": yol, "eszamanlilik": esz, "istek": len(hepsi), "istek_sn": round(len(lat) / gecen, 1),
            "p50_ms": yuzde(.5), "p95_ms": yuzde(.95), "p99_ms": yuzde(.99),
            "azami_ms": round(lat[-1] * 1000, 2) if lat else None,
            "durumlar": dict(collections.Counter(d for d, _ in hepsi))}


def bellek(kok_pid):
    """Yönetici ve işçilerin toplam RSS'i (KiB) ve süreç sayısı."""
    cocuk, rss = collections.defaultdict(list), {}
    for satir in subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], capture_output=True,
                                text=True, check=True).stdout.splitlines():
        p, u, r = map(int, satir.split()); cocuk[u].append(p); rss[p] = r
    agac, sira = [], [kok_pid]
    while sira:
        p = sira.pop(); agac.append(p); sira += cocuk[p]
    return {"rss_kib": sum(rss.get(p, 0) for p in agac), "surec": len(agac)}


class Sunucu:
    def __init__(self, dil, isci):
        self.kok, self.kapi = tempfile.mkdtemp(prefix="zee-k447-"), bos_kapi()
        shutil.copy(KAYNAK, os.path.join(self.kok, "yuk.dil"))
        self.kayit = open(os.path.join(self.kok, "stderr"), "w+")
        self.p = subprocess.Popen(
            [dil, "çalıştır", "--web-proxy", "https://urun.test", "--web-worker-port", str(self.kapi),
             "--web-isci-sayisi", str(isci), "--web-oran-deposu", "bellek", "--web-oran-siniri",
             "1000000", "yuk.dil"], cwd=self.kok, stdout=subprocess.DEVNULL, stderr=self.kayit)

    def __enter__(self):
        son = time.time() + 20
        while True:
            try:
                if istek(self.kapi, "/sade", 0)[0] == "200":
                    return self
            except OSError:
                pass
            if time.time() > son or self.p.poll() is not None:
                self.kayit.seek(0); hata = self.kayit.read()[-800:]; self.__exit__()
                raise SystemExit(f"sunucu hazır olmadı: {hata}")
            time.sleep(.05)

    def __exit__(self, *_):
        if self.p.poll() is None:
            self.p.send_signal(signal.SIGTERM)
        self.cikis = self.p.wait(60); self.kayit.close(); shutil.rmtree(self.kok, True)


def bekleyen_baglanti(dil, isci, adet):
    """İstek yollamayan `adet` bağlantı açıkken sıradan isteğin gecikmesi."""
    with Sunucu(dil, isci) as s:
        bos = [socket.create_connection(("127.0.0.1", s.kapi)) for _ in range(adet)]
        time.sleep(.2)
        try:
            durum, sure = istek(s.kapi, "/sade", 1)
        except OSError as h:
            durum, sure = type(h).__name__, None
        [b.close() for b in bos]
    return {"isci": isci, "bekleyen": adet, "durum": durum,
            "gecikme_ms": sure and round(sure * 1000, 1)}


def main():
    a = argparse.ArgumentParser(); a.add_argument("dil"); a.add_argument("cikti")
    a.add_argument("--sure", type=float, default=10); a.add_argument("--uzun", type=float, default=1800)
    a = a.parse_args(); dil = os.path.abspath(a.dil)
    yuk_basi, senaryolar = os.getloadavg(), []
    for isci in (1, 4, 8):
        with Sunucu(dil, isci) as s:
            for yol in ("/sade", "/liste", "/hesap"):
                yuk(s.kapi, yol, 4, min(2, a.sure))  # ısınma, kayda girmez
            bas, olcumler = bellek(s.p.pid), []
            for yol in ("/sade", "/liste", "/hesap"):
                for esz in (1, 8, 32, 128):
                    olcumler.append(yuk(s.kapi, yol, esz, a.sure) | bellek(s.p.pid))
                    print(isci, olcumler[-1], flush=True)
        senaryolar.append({"isci": isci, "isinma_sonrasi": bas, "olcumler": olcumler, "cikis": s.cikis})
    bekleyen = [bekleyen_baglanti(dil, 4, n) for n in (0, 1, 4, 16)]
    print(bekleyen, flush=True)
    uzun = None
    if a.uzun:
        with Sunucu(dil, 4) as s:
            dilim, parcalar = min(60, a.uzun), []
            while len(parcalar) * dilim < a.uzun:
                parcalar.append(yuk(s.kapi, "/liste", 16, dilim) | bellek(s.p.pid))
                print("uzun", len(parcalar), parcalar[-1], flush=True)
        uzun = {"isci": 4, "dilim_sn": dilim, "parcalar": parcalar, "cikis": s.cikis}
    surum = subprocess.run([dil, "sürüm", "--json"], capture_output=True, text=True, check=True).stdout
    with open(a.cikti, "w") as f:
        json.dump({"schema": "zee-k447-olcum-1", "build": json.loads(surum), "binary_sha256": ozet(dil),
                   "workload_sha256": ozet(KAYNAK), "olcum_sha256": ozet(os.path.abspath(__file__)),
                   "platform": platform.platform(), "cpu_sayisi": os.cpu_count(),
                   "python": platform.python_version(), "sure_sn": a.sure, "yuk_ortalamasi_basi": yuk_basi,
                   "yuk_ortalamasi_sonu": os.getloadavg(), "senaryolar": senaryolar,
                   "bekleyen_baglanti": bekleyen, "uzun_kosu": uzun}, f, ensure_ascii=False, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
