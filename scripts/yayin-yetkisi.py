#!/usr/bin/env python3
"""K-507/508. Yerel kapıyı, master kabulünü ve etkin RC imzacısını aynı etikete bağla."""
import argparse
import base64
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
KORUMA = runpy.run_path(str(SCRIPTS / "yayin-koruma.py"))
API = KORUMA["api"]
DEPO = KORUMA["DEPO"]
SAHIP = KORUMA["SAHIP"]
ALAN = "zee-rc-etiket-v2"
KAYIT = "docs/rc-imzacilari-v1.json"
YAYINCI = "docs/yayinci-anahtari-v1.txt"
GIT = runpy.run_path(str(SCRIPTS / "rc-kaniti.py"))["identity"]
CI = {
    "ci": {"test (ubuntu-24.04)", "test (macos-latest)", "test (windows-latest)"},
    "tedarik": {"rust-bagimliliklari", "sir-taramasi"},
    "acik-depo": {"urun-gizliligi"},
}


def iste(ok, neden):
    if not ok:
        raise ValueError(neden)


def tekil(ciftler):
    d = dict(ciftler)
    iste(len(d) == len(ciftler), "yinelenen JSON alanı")
    return d


def oku(veri):
    return json.loads(veri, object_pairs_hook=tekil, parse_constant=lambda _: iste(False, "JSON sayı"))


def kodla(veri):
    return json.dumps(veri, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def ozet(veri):
    return hashlib.sha256(veri).hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, timeout=30).decode().strip()


def etiket_denetle(ad):
    iste(re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-rc\.[0-9]+)?", ad), "sürüm etiketi")


def ci_denetle(sha, api=API):
    # Aynı SHA'ya sonradan gelen etiket CI'ı, master üzerindeki kabulün yerine geçemez.
    ids = {}
    for ad, beklenen in CI.items():
        yol = f".github/workflows/{ad}.yml"
        liste = api(f"/actions/workflows/{ad}.yml/runs?branch=master&event=push&head_sha={sha}&per_page=1")
        islem = liste["workflow_runs"][0]
        iste(islem["path"] == yol and islem["event"] == "push" and islem["head_branch"] == "master"
             and islem["head_sha"] == sha and islem["status"] == "completed"
             and islem["conclusion"] == "success" and islem["repository"]["full_name"] == DEPO,
             f"{ad} kaynak veya sonuç")
        kimlik, deneme = islem["id"], islem["run_attempt"]
        isler = api(f"/actions/runs/{kimlik}/attempts/{deneme}/jobs?per_page=100")
        iste(isler["total_count"] == len(isler["jobs"])
             and beklenen <= {j["name"] for j in isler["jobs"] if j["conclusion"] == "success"
                             and j["head_sha"] == sha and j["run_id"] == kimlik},
             f"{ad} zorunlu CI işleri")
        ids[ad] = [kimlik, deneme]
    return ids


def parmak_izi(acik):
    # OpenSSH, SHA-256'yı SSH tel biçimindeki açık anahtar üzerinden hesaplar.
    iste(re.fullmatch(r"ssh-ed25519 [A-Za-z0-9+/]{68}", acik), "RC imzacısı tanımsız")
    ham = base64.b64decode(acik.split()[1], validate=True)
    iste(ham[:-32] == b"\x00\x00\x00\x0bssh-ed25519\x00\x00\x00\x20", "RC Ed25519 anahtar biçimi")
    yayinci = re.findall(r"^acik ([0-9a-f]{64})$", (ROOT / YAYINCI).read_text(encoding="utf-8"), re.M)
    iste(len(yayinci) == 1 and yayinci[0] != ham[-32:].hex(), "paket yayıncı anahtarı kullanılamaz")
    return "SHA256:" + base64.b64encode(hashlib.sha256(ham).digest()).decode().rstrip("=")


def gecmis(ham):
    veri = oku(ham)
    iste(type(veri) is dict and set(veri) == {"sema", "olaylar"} and veri["sema"] == "zee-rc-imzacilari-v1"
         and type(veri["olaylar"]) is list, "RC imzacı geçmişi")
    bicim = "%Y-%m-%dT%H:%M:%SZ"
    onceki, simdi = "", datetime.now(timezone.utc).strftime(bicim)
    kullanilan, etkin = set(), None
    for sira, olay in enumerate(veri["olaylar"], 1):
        iste(type(olay) is dict and set(olay) == {"sira", "islem", "zaman", "parmak_izi"}
             and type(olay["sira"]) is int and olay["sira"] == sira, "RC imzacı sırası")
        zaman, iz = olay["zaman"], olay["parmak_izi"]
        iste(datetime.strptime(zaman, bicim).strftime(bicim) == zaman and onceki < zaman <= simdi,
             "RC işlem zamanı")
        onceki = zaman
        # Dolgusuz Base64 biçimindeki 32 baytın son karakterinde iki boş bit kalır.
        iste(re.fullmatch(r"SHA256:[A-Za-z0-9+/]{42}[AEIMQUYcgkosw048]", iz), "RC parmak izi")
        if olay["islem"] == "etkinlestir":
            iste(etkin is None and iz not in kullanilan, "RC anahtarı zaten etkin veya iptal edilmiş")
            kullanilan.add(iz)
            etkin = iz
        else:
            iste(olay["islem"] == "iptal" and iz == etkin, "yalnız etkin RC anahtarı iptal edilebilir")
            etkin = None
    return veri["olaylar"]


def kayit_oku():
    yol = ROOT / KAYIT
    iste(not yol.is_symlink() and yol.is_file() and yol.stat().st_size <= 1024 * 1024, "RC kayıt dosyası")
    return yol.read_bytes()


def gecmis_denetle(taban):
    if taban == "0" * 40:
        taban = git("rev-parse", "--verify", "refs/remotes/origin/master^{commit}")
    iste(re.fullmatch("[0-9a-f]{40}", taban), "RC geçmiş tabanı")
    yeni = gecmis(kayit_oku())
    if git("ls-tree", taban, "--", KAYIT):
        eski = gecmis(git("show", f"{taban}:{KAYIT}"))
        iste(yeni[:len(eski)] == eski, "RC imzacı geçmişi değiştirilemez")
    else:
        # İlk geçişte yalnız boş kayıt eklenebilir. Silinen dosya yeniden başlatılamaz.
        iste(not yeni and not git("log", "-1", "--format=%H", taban, "--", KAYIT),
             "RC imzacı geçmişi eksik")


def etkin_imzaci(sha, acik, api):
    # Actions değişkeni kuyruğa alınırken okunmuş olabilir. Yetkiyi her defasında
    # canlı master'daki kayıtla kesiştir. Eski bir etiket beklerken iptal edilmiş olabilir.
    iz = parmak_izi(acik)
    ham = kayit_oku()
    olaylar = gecmis(ham)
    iste(olaylar and olaylar[-1]["islem"] == "etkinlestir" and olaylar[-1]["parmak_izi"] == iz,
         "etkin RC imzacısı uyuşmuyor")
    uzak = api(f"/contents/{KAYIT}?ref={sha}")
    iste(uzak["type"] == "file" and uzak["path"] == KAYIT and uzak["encoding"] == "base64"
         and base64.b64decode(uzak["content"].replace("\n", ""), validate=True) == ham,
         "yerel ve uzak RC imzacı geçmişi farklı")
    master = api("/git/ref/heads/master")
    iste(master["ref"] == "refs/heads/master" and master["object"]["type"] == "commit"
         and master["object"]["sha"] == sha, "güncel master kaynağı gerekli")
    return olaylar[-1]


def master_kabulu(kaynak, ci, api):
    kabul = runpy.run_path(str(SCRIPTS / "master-kabul.py"))["denetle"](kaynak, api)
    iste(kodla(kabul["beyan"]["ci"]) == kodla(ci), "master kabulü ve CI çalışmaları farklı")
    return kabul["sha256"]


def beyan(kaynak, etiket, manifest, ci, master_sha256, imzaci):
    etiket_denetle(etiket)
    iste(re.fullmatch("[0-9a-f]{64}", manifest), "RC manifest SHA-256")
    iste(re.fullmatch("[0-9a-f]{64}", master_sha256), "master kabul SHA-256")
    return dict(sema=ALAN, depo=DEPO, kaynak=kaynak, etiket=etiket, manifest_sha256=manifest,
                master_sha256=master_sha256, imzaci=imzaci,
                kapi="surum-adayi", sonuc="gecti", ci=ci, karar="etikete-izin", sahip=SAHIP)


def dogrula(zarf, kaynak, etiket, ci, acik, master_sha256, etkin):
    # Yalnız güvenilen yerel kapı imzacısı. Etiketin içinden açık anahtar alınmaz.
    iste(parmak_izi(acik) == etkin["parmak_izi"], "RC imzacısı farklı")
    veri = beyan(kaynak, etiket, zarf["beyan"]["manifest_sha256"], ci, master_sha256, etkin)
    iste(kodla(zarf["beyan"]) == kodla(veri) and set(zarf) == {"beyan", "imza"}, "RC kabul bağları")
    with tempfile.TemporaryDirectory() as gecici:
        izin, imza = Path(gecici) / "izin", Path(gecici) / "imza"
        izin.write_text(f"{SAHIP} {acik}\n", encoding="ascii")
        imza.write_bytes(base64.b64decode(zarf["imza"], validate=True))
        subprocess.run(["ssh-keygen", "-Y", "verify", "-f", izin, "-I", SAHIP, "-n", ALAN, "-s", imza],
                       input=kodla(veri), check=True, timeout=20, stdout=subprocess.DEVNULL)
    return ozet(kodla(zarf))


def imzaci(acik, api=API):
    parmak_izi(acik)
    kayit = api("/actions/variables/ZEE_RC_ACIK_ANAHTAR")
    iste(kayit["name"] == "ZEE_RC_ACIK_ANAHTAR" and kayit["value"] == acik,
         "yerel ve depodaki RC imzacıları farklı")


def yerel(args):
    iste(not os.getenv("GITHUB_ACTIONS") and Path.cwd().resolve() == ROOT, "yerel depo kökü")
    kaynak = GIT(ROOT)
    iste(args.sha == kaynak["sha"] and args.onay == f"{args.etiket}@{args.sha}", "açık etiket izni")
    etiket_denetle(args.etiket)
    iste(args.paket.is_absolute() and re.fullmatch("[0-9a-f]{64}", args.ozet), "dış paket ve özet")
    # Mevcut kapı dış paketi testlerden önce ve sonra doğrular. Başarı taklidi için
    # harici exit, günlük, JSON sonucu veya atlama parametresi kabul edilmez.
    subprocess.run(["bash", "scripts/guvenlik-kapisi.sh", "--surum-adayi",
                    "--rc-kanit", args.paket, "--rc-kanit-sha256", args.ozet], check=True)
    KORUMA["denetle"](API)
    KORUMA["degismezlik"](API)
    ci = ci_denetle(args.sha)
    master = master_kabulu(kaynak, ci, API)
    iste(GIT(ROOT) == kaynak, "kaynak değişti")
    # Yalnız açık anahtar yolu. İmzalama yerel imza aracısında kalır.
    acik = args.acik.read_text(encoding="ascii").strip()
    imzaci(acik)
    etkin = etkin_imzaci(args.sha, acik, API)
    veri = beyan(kaynak, args.etiket, args.ozet, ci, master, etkin)
    imza = subprocess.check_output(["ssh-keygen", "-Y", "sign", "-f", args.acik, "-n", ALAN],
                                   input=kodla(veri), timeout=120)
    zarf = {"beyan": veri, "imza": base64.b64encode(imza).decode()}
    dogrula(zarf, kaynak, args.etiket, ci, acik, master, etkin)
    imzaci(acik)
    iste(GIT(ROOT) == kaynak and etkin_imzaci(args.sha, acik, API) == etkin, "imza sırasında kaynak değişti")
    with args.cikti.open("xb") as dosya:
        dosya.write(kodla(zarf) + b"\n")


def kaynak_denetle(env, api=API):
    sha, etiket = env["GITHUB_SHA"], env["GITHUB_REF_NAME"]
    etiket_denetle(etiket)
    iste(env["GITHUB_REPOSITORY"] == DEPO and env["GITHUB_REF"] == f"refs/tags/{etiket}"
         and env["GITHUB_EVENT_NAME"] == "push" and env["GITHUB_ACTOR_ID"] == str(KORUMA["SAHIP_ID"])
         and env["GITHUB_ACTOR"] == env["GITHUB_TRIGGERING_ACTOR"] == SAHIP, "yetkili etiket olayı")
    olay = oku(Path(env["GITHUB_EVENT_PATH"]).read_bytes())
    iste(olay["created"] is True and olay["deleted"] is False and olay["ref"] == env["GITHUB_REF"]
         and KORUMA["sahip_mi"](olay["sender"]), "yeni etiket olayı")
    kaynak = GIT(ROOT)
    iste(kaynak["sha"] == sha and api(f"/commits/{etiket}")["sha"] == sha, "kaynak ve etiket")
    zarf = etiket_zarfi(env, api)
    ci = ci_denetle(sha, api)
    master = master_kabulu(kaynak, ci, api)
    acik = env.get("ZEE_RC_ACIK_ANAHTAR", "")
    etkin = etkin_imzaci(sha, acik, api)
    return kaynak, dogrula(zarf, kaynak, etiket, ci, acik, master, etkin)


def etiket_zarfi(env, api):
    sha, etiket = env["GITHUB_SHA"], env["GITHUB_REF_NAME"]
    etiket_denetle(etiket)
    ref = api(f"/git/ref/tags/{etiket}")["object"]
    iste(ref["type"] == "tag" and ref["sha"] == git("rev-parse", env["GITHUB_REF"]), "açıklamalı etiket")
    nesne = api("/git/tags/" + ref["sha"])
    iste(nesne["tag"] == etiket and nesne["object"]["type"] == "commit"
         and nesne["object"]["sha"] == sha, "etiket nesnesi")
    return oku(nesne["message"])


def etiket_beyani(env, rc, api=API):
    # Yalnız kaynak_denetle'nin aynı çağrıda doğruladığı zarfın alanlarını kullan.
    zarf = etiket_zarfi(env, api)
    iste(ozet(kodla(zarf)) == rc, "etiket beyanı değişti")
    return zarf["beyan"]


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False,
                                epilog="Yalnız imzacı geçmişini denetlemek için --gecmis-taban TAM_SHA kullanın.")
    if sys.argv[1:2] and sys.argv[1].partition("=")[0] == "--gecmis-taban":
        p.add_argument("--gecmis-taban", required=True, help="Geçmişi Git tabanıyla karşılaştır")
        gecmis_denetle(p.parse_args().gecmis_taban)
        print("PASS — RC imzacı geçmişi korundu")
        return
    for key in ("sha", "etiket", "ozet", "onay"):
        p.add_argument("--" + key, required=True)
    for key in ("paket", "acik", "cikti"):
        p.add_argument("--" + key, type=Path, required=True)
    yerel(p.parse_args())


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, IndexError, TypeError, subprocess.SubprocessError,
            KORUMA["Engel"]) as hata:
        sys.exit(f"BLOCKED — {hata}")
