#!/usr/bin/env python3
"""K-508. Git nesneleriyle GitHub'ın birleştirme, master CI ve koruma kayıtlarını karşılaştır."""
import argparse
from datetime import datetime, timedelta, timezone
import hashlib
import io
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
import zipfile
import zlib

ROOT = Path(__file__).resolve().parents[1]
KORUMA = runpy.run_path(str(ROOT / "scripts/yayin-koruma.py"))
RC = runpy.run_path(str(ROOT / "scripts/rc-kaniti.py"))
API, DEPO, DEPO_ID = KORUMA["api"], KORUMA["DEPO"], int(KORUMA["DEPO_ID"])
ORTAM = "zee-koruma"
SISTEMLER = ("ubuntu-24.04", "macos-latest", "windows-latest")
CI = {
    "ci": {f"test ({ad})" for ad in SISTEMLER},
    "tedarik": {"rust-bagimliliklari", "sir-taramasi"},
    "acik-depo": {"urun-gizliligi"},
}
PROVA = "surum-adayi"
ATLANAN = {"tekrar-uretilebilir-surum", "kurulum", "bellek", "paketle", "yayinla"}
ADIM = "Etiket kuralları için yalnız Zee kurulumunu kullan"
DENETIM = "Yayın işinin erişimiyle korumaları denetle"
ETIKET = "Yeni etikette aynı kaynağın RC makbuzu, sahip, CI ve korumalar"
BUTCE = 16 * 1024 * 1024


def iste(kosul, neden):
    if not kosul:
        raise ValueError(neden)


def sayi(deger):
    iste(type(deger) is int and deger > 0, "pozitif tamsayı gerekli")
    return deger


def zaman(deger):
    tarih = datetime.strptime(deger, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    iste(tarih.strftime("%Y-%m-%dT%H:%M:%SZ") == deger, "GitHub UTC saniyesi gerekli")
    return tarih


def ozet(veri):
    return hashlib.sha256(veri).hexdigest()


def kodla(veri):
    return json.dumps(veri, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def depo(veri):
    return veri["full_name"] == DEPO and sayi(veri["id"]) == DEPO_ID


def birlesme(api, sha, pr):
    iste(re.fullmatch("[a-f0-9]{40}", sha), "tam Git SHA gerekli")
    # İki ebeveyn ve PR ucuyla birebir aynı içerik. Yerel replace ref'lerini kullanma.
    yerel = RC["query"](ROOT, "--no-replace-objects", "rev-parse", sha, sha + "^{tree}",
                        sha + "^@", sha + "^2^{tree}").decode().splitlines()
    iste(len(yerel) == 5 and yerel[0] == sha and yerel[1] == yerel[4], "yerel merge veya PR ağacı")
    master = api("/commits/master")
    iste(master["sha"] == sha and master["commit"]["tree"]["sha"] == yerel[1]
         and [p["sha"] for p in master["parents"]] == yerel[2:4], "master ebeveynleri veya ağaç")
    kayitlar = api(f"/commits/{sha}/pulls?per_page=100")
    iste(len(kayitlar) == 1, "tek birleşmiş PR gerekli")
    # REST 2026-03-10 merge_commit_sha alanını kaldırdı. SHA'ya bağlı PR'ı
    # ayrıca numarasıyla al, her iki yanıtı Git ebeveynleriyle karşılaştır.
    iliski = kayitlar[0]
    no = sayi(iliski["number"])
    veri = api(f"/pulls/{no}")
    iste((pr is None or sayi(pr) == no) and sayi(veri["number"]) == no and veri["merged"] is True
         and iliski["state"] == veri["state"] == "closed" and iliski["merged_at"] == veri["merged_at"]
         and veri["base"]["ref"] == "master" and depo(veri["base"]["repo"])
         and iliski["base"]["sha"] == veri["base"]["sha"] == yerel[2]
         and iliski["head"]["sha"] == veri["head"]["sha"] == yerel[3], "PR kökeni")
    return dict(sha=sha, tree=yerel[1], taban=yerel[2], uc=yerel[3], pr=no, tarih=veri["merged_at"])


def kosu(api, kaynak, ad):
    sha = kaynak["sha"]
    olay = "workflow_dispatch" if ad == PROVA else "push"
    yanit = api(f"/actions/workflows/{ad}.yml/runs?branch=master&event={olay}&head_sha={sha}&per_page=1")
    # Eski yeşil çalışmaya geri dönme. En son prova geçmezse yeni prova gerekir.
    toplam = sayi(yanit["total_count"])
    iste((ad == PROVA or toplam == 1) and len(yanit["workflow_runs"]) == 1, f"{ad} çalışması belirsiz")
    kayit = yanit["workflow_runs"][0]
    iste(depo(kayit["repository"]) and depo(kayit["head_repository"]) and kayit["head_sha"] == sha
         and kayit["head_branch"] == "master" and kayit["event"] == olay
         and kayit["path"] == f".github/workflows/{ad}.yml" and kayit["status"] == "completed"
         and kayit["conclusion"] == "success" and zaman(kayit["created_at"]) >= zaman(kaynak["tarih"]),
         f"{ad} master çalışması kaynağa ait ve başarılı olmalı")
    if ad == PROVA:
        iste(KORUMA["sahip_mi"](kayit["actor"]) and KORUMA["sahip_mi"](kayit["triggering_actor"])
             and kayit["run_attempt"] == 1, "prova için yeni sahip çalışması gerekli")
    return [sayi(kayit["id"]), sayi(kayit["run_attempt"])]


def isler(api, sha, ad, run, deneme):
    yanit = api(f"/actions/runs/{run}/attempts/{deneme}/jobs?per_page=100")
    liste = yanit["jobs"]
    beklenen = ATLANAN | {"yetki"} if ad == PROVA else CI[ad]
    iste(sayi(yanit["total_count"]) == len(liste) == len(beklenen)
         and {j["name"] for j in liste} == beklenen, f"{ad} eksik veya fazla iş")
    sonuc = {}
    for islem in liste:
        isim = islem["name"]
        durum = "skipped" if isim in ATLANAN else "success"
        iste(sayi(islem["run_id"]) == run and sayi(islem["run_attempt"]) == deneme
             and islem["head_sha"] == sha and islem["head_branch"] == "master"
             and islem["status"] == "completed" and islem["conclusion"] == durum, f"{isim} sonucu")
        if isim == "yetki":
            adimlar = islem["steps"]
            for gerekli, sonuc_adi in ((ADIM, "success"), (DENETIM, "success"), ("Post " + ADIM, "success"),
                                       (ETIKET, "skipped")):
                iste([a["conclusion"] for a in adimlar if a["name"] == gerekli] == [sonuc_adi],
                     f"prova adımı {gerekli}")
        sonuc[isim] = dict(id=sayi(islem["id"]), sonuc=durum, baslangic=islem["started_at"],
                           bitis=islem["completed_at"])
    return sonuc


def onay(api, sha, run):
    ortam = api(f"/environments/{ORTAM}")
    kimlik = sayi(ortam["id"])
    kapsam = ortam["deployment_branch_policy"]
    politikalar = KORUMA["liste"](api, f"/environments/{ORTAM}/deployment-branch-policies", "branch_policies")
    iste(kapsam["protected_branches"] is False and kapsam["custom_branch_policies"] is True
         and len(politikalar) == 2 and {(k["type"], k["name"]) for k in politikalar}
         == {("branch", "master"), ("tag", "v*")}, "koruma ortamı yalnız master ve v* için")
    kurallar = [k for k in ortam["protection_rules"] if k["type"] == "required_reviewers"]
    iste(ortam["name"] == ORTAM and ortam["can_admins_bypass"] is False and len(kurallar) == 1
         and len(kurallar[0]["reviewers"]) == 1, "koruma provasının ortamı")
    kisi = kurallar[0]["reviewers"][0]
    iste(kisi["type"] == "User" and KORUMA["sahip_mi"](kisi["reviewer"]), "koruma inceleyicisi")
    liste = api(f"/actions/runs/{run}/approvals")
    iste(len(liste) == 1 and liste[0]["state"] == "approved" and KORUMA["sahip_mi"](liste[0]["user"]),
         "tek sahip onayı gerekli")
    izin = liste[0]["environments"]
    iste(len(izin) == 1 and izin[0]["name"] == ORTAM and sayi(izin[0]["id"]) == kimlik
         and izin[0]["can_admins_bypass"] is False, "onayın ortamı")
    metin = liste[0]["comment"]
    iste({sha, str(run)} <= set(metin.split()), "prova onayı tam kaynak ve çalışma kimliği taşımalı")
    return dict(ortam=ORTAM, ortam_id=kimlik, sahip_id=KORUMA["SAHIP_ID"], yorum_sha256=ozet(metin.encode()))


def indir(kimlik):
    # Yanıttaki URL'ye gitme. GitHub'ın sabit Actions uç noktasından sadece ZIP baytlarını al.
    komut = ["gh", "api", "--hostname", "github.com", "--method", "GET",
             "-H", "X-GitHub-Api-Version: 2026-03-10", f"/repos/{DEPO}/actions/artifacts/{kimlik}/zip"]
    return subprocess.run(komut, check=True, capture_output=True, timeout=60).stdout


def rapor(veri, ad, sha, run, deneme):
    # Arşiv diske açılmaz. Matris ve ölçüm dosyasını kimlikleriyle birlikte denetle.
    with zipfile.ZipFile(io.BytesIO(veri)) as arsiv:
        iste(len(arsiv.namelist()) == len(set(arsiv.namelist()))
             and sum(g.file_size for g in arsiv.infolist()) <= BUTCE, "CI ZIP üyeleri veya boyutu")
        if ad.startswith("performans-"):
            sonuc = RC["decode"](arsiv.read("performans.json"))
            iste(sonuc["git_sha"] == sha and sonuc["git_dirty"] is False
                 and sonuc["kayit"] == f"ci-{run}-{deneme}" and sonuc["milestone"] == "shared-ci",
                 "performans kaynak kimliği")
        else:
            metin = arsiv.read("faz-test-matrisi.md").decode()
            iste(metin.startswith("# Zee faz test sonucu\n\n- Sonuç: **GEÇTİ**\n")
                 and re.search(r"^\- Toplam: .*?, 0 kaldı, [0-9]+ atlandı$", metin, re.MULTILINE),
                 "başarılı faz matrisi gerekli")


def artefaktlar(api, sha, ad, run, deneme, gorevler):
    yanit = api(f"/actions/runs/{run}/artifacts?per_page=100")
    liste = yanit["artifacts"]
    beklenen = {}
    if ad == "ci":
        beklenen = {f"faz-test-matrisi-{os}": f"test ({os})" for os in SISTEMLER}
        beklenen[f"performans-{sha}"] = "test (ubuntu-24.04)"
    iste(type(yanit["total_count"]) is int and yanit["total_count"] == len(liste) == len(beklenen)
         and {a["name"] for a in liste} == set(beklenen)
         and len({sayi(a["id"]) for a in liste}) == len(liste), f"{ad} artefakt kümesi")
    sonuc = {}
    for kayit in liste:
        isim = kayit["name"]
        islem = gorevler[beklenen[isim]]
        uretici = kayit["workflow_run"]
        iste(sayi(uretici["id"]) == run and uretici["head_sha"] == sha and uretici["head_branch"] == "master"
             and sayi(uretici["repository_id"]) == sayi(uretici["head_repository_id"]) == DEPO_ID,
             "artefakt kaynağı")
        tarih, son = zaman(kayit["created_at"]), zaman(kayit["expires_at"])
        iste(kayit["expired"] is False and zaman(islem["baslangic"]) <= tarih <= zaman(islem["bitis"])
             and tarih <= datetime.now(timezone.utc) < son <= tarih + timedelta(days=90), "artefakt ömrü")
        iste(sayi(kayit["size_in_bytes"]) <= BUTCE, "CI ZIP boyutu")
        veri = indir(kayit["id"])
        iste(len(veri) == kayit["size_in_bytes"] and kayit["digest"] == "sha256:" + ozet(veri),
             f"{isim} ZIP boyutu veya özeti farklı")
        rapor(veri, isim, sha, run, deneme)
        sonuc[isim] = {k: kayit[k] for k in ("id", "size_in_bytes", "digest", "created_at", "expires_at")}
    return sonuc


def incele(sha, api, pr, prova, temiz):
    kaynak = birlesme(api, sha, pr)
    kimlikler, gorevler, arsivler = {}, {}, {}
    for ad in (*CI, PROVA):
        run, deneme = kosu(api, kaynak, ad)
        if ad == PROVA and prova is not None:
            iste(sayi(prova) == run, "son prova farklı")
        kimlikler[ad] = [run, deneme]
        gorevler[ad] = isler(api, sha, ad, run, deneme)
        arsivler.update(artefaktlar(api, sha, ad, run, deneme, gorevler[ad]))
    iste(len({k[0] for k in kimlikler.values()}) == len(kimlikler), "yinelenen çalışma")
    ids = [j["id"] for grup in gorevler.values() for j in grup.values()]
    iste(len(set(ids)) == len(ids), "yinelenen iş")
    karar = onay(api, sha, kimlikler[PROVA][0])
    # İndirmeler sürerken yenilenen deneme veya süresi biten kanıt kabul edilemez.
    for ad, kimlik in kimlikler.items():
        iste(kosu(api, kaynak, ad) == kimlik, f"{ad} doğrulama sırasında değişti")
    iste(all(zaman(a["expires_at"]) > datetime.now(timezone.utc) for a in arsivler.values()),
         "doğrulama sırasında artefakt süresi doldu")
    son_prova = kimlikler.pop(PROVA)
    dal = api("/git/ref/heads/master")
    iste(dal["ref"] == "refs/heads/master" and dal["object"]["type"] == "commit"
         and dal["object"]["sha"] == sha, "master değişti")
    beyan = dict(sema="zee-master-kabul-1", depo=DEPO, kaynak=kaynak, temiz=temiz, ci=kimlikler,
                 isler=gorevler, artefaktlar=arsivler, prova=son_prova, onay=karar)
    return dict(beyan=beyan, sha256=ozet(kodla(beyan)))


def denetle(kaynak, api=API, *, pr=None, prova=None):
    """İmzalı beyana yalnız temiz, değişmemiş HEAD doğrulaması girebilir."""
    try:
        iste(kaynak["clean"] is True and kaynak == RC["identity"](ROOT), "yerel kaynak")
        sonuc = incele(kaynak["sha"], api, pr, prova, True)
        iste(kaynak["tree"] == sonuc["beyan"]["kaynak"]["tree"]
             and kaynak == RC["identity"](ROOT), "doğrulama sırasında kaynak değişti")
        return sonuc
    except (KeyError, OSError, TypeError, AttributeError, IndexError, zipfile.BadZipFile, zlib.error, RuntimeError,
            subprocess.SubprocessError, KORUMA["Engel"]) as hata:
        raise ValueError("master kabul kaydı eksik veya okunamadı") from hata


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--sha", required=True)
    p.add_argument("--pr", type=int)
    p.add_argument("--prova", type=int, required=True)
    p.add_argument("--git-nesnesi", action="store_true", help="Yalnız Git nesnesi raporu, RC kabulü sağlamaz")
    args = p.parse_args()
    if args.git_nesnesi:
        sonuc = incele(args.sha, API, args.pr, args.prova, False)
    else:
        kaynak = RC["identity"](ROOT)
        iste(kaynak["sha"] == args.sha, "yerel kaynak SHA")
        sonuc = denetle(kaynak, pr=args.pr, prova=args.prova)
    print(kodla(sonuc).decode())


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, TypeError, AttributeError, IndexError, zipfile.BadZipFile, zlib.error, RuntimeError,
            subprocess.SubprocessError, KORUMA["Engel"]) as hata:
        sys.exit(f"BLOCKED — {hata}")
