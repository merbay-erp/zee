#!/usr/bin/env python3
"""K-508. Yerel, yazmasız GitHub taklidiyle bağımsız master kabulünün olumsuz sınırları."""
from copy import deepcopy
from datetime import datetime, timedelta, timezone
import io
import json
from pathlib import Path
import runpy
import subprocess
import unittest
from unittest.mock import Mock, patch
import zipfile

ARAC = runpy.run_path(str(Path(__file__).resolve().parents[1] / "master-kabul.py"))
DENETLE = ARAC["denetle"]
ORTAK = DENETLE.__globals__
SHA, AGAC, TABAN, UC = (str(i) * 40 for i in range(1, 5))
KAYNAK = dict(sha=SHA, tree=AGAC, clean=True)
DEPO = dict(full_name="merbay-erp/zee", id=1425133154)
SAHIP = dict(type="User", id=222360662, login="merbay-erp")
KORUMA = dict(id=90, name="zee-koruma", can_admins_bypass=False)
ISLER = {
    "ci": ["test (ubuntu-24.04)", "test (macos-latest)", "test (windows-latest)"],
    "tedarik": ["rust-bagimliliklari", "sir-taramasi"],
    "acik-depo": ["urun-gizliligi"],
    "surum-adayi": ["yetki", "tekrar-uretilebilir-surum", "kurulum", "bellek", "paketle", "yayinla"],
}
PR, PROVA = 63, 13
ADIM = "Etiket kuralları için yalnız Zee kurulumunu kullan"
SONUC = "# Zee faz test sonucu\n\n- Sonuç: **GEÇTİ**\n- Toplam: **10/10 geçti**, 0 kaldı, 0 atlandı\n"
OLCUM = {"git_sha": SHA, "git_dirty": False, "kayit": "ci-10-1", "milestone": "shared-ci"}


def arsiv(isim, veri):
    bellekte = io.BytesIO()
    with zipfile.ZipFile(bellekte, "w") as dosya:
        dosya.writestr(isim, veri)
    return bellekte.getvalue()


def zaman(dakika):
    deger = datetime.now(timezone.utc) + timedelta(minutes=dakika)
    return deger.strftime("%Y-%m-%dT%H:%M:%SZ")


class Master(unittest.TestCase):
    def setUp(self):
        self.git = Mock(return_value=("\n".join([SHA, AGAC, TABAN, UC, AGAC]) + "\n").encode())
        self.kimlik = Mock(return_value=KAYNAK)
        self.icerik = {}
        self.indir = Mock(side_effect=self.icerik.__getitem__)
        degisim = patch.dict(ORTAK, {"RC": dict(ARAC["RC"], identity=self.kimlik, query=self.git),
                                     "indir": self.indir})
        degisim.start()
        self.addCleanup(degisim.stop)
        self.master = dict(sha=SHA, commit={"tree": {"sha": AGAC}}, parents=[{"sha": TABAN}, {"sha": UC}])
        self.pr = dict(number=PR, state="closed", merged=True, merged_at=zaman(-12),
                       base=dict(repo=DEPO, ref="master", sha=TABAN), head=dict(sha=UC))
        self.onay = dict(state="approved", user=SAHIP, comment=f"PROVA {SHA} {PROVA}",
                         environments=[dict(KORUMA)])
        kural = {"type": "required_reviewers", "reviewers": [dict(type="User", reviewer=SAHIP)]}
        self.ortam = dict(KORUMA, protection_rules=[kural],
                          deployment_branch_policy=dict(protected_branches=False, custom_branch_policies=True))
        self.politikalar = dict(total_count=2, branch_policies=[dict(type="branch", name="master"),
                                                               dict(type="tag", name="v*")])
        self.api = {
            "/commits/master": self.master,
            "/git/ref/heads/master": {"ref": "refs/heads/master", "object": {"type": "commit", "sha": SHA}},
            f"/commits/{SHA}/pulls?per_page=100": [deepcopy(self.pr)],
            f"/pulls/{PR}": self.pr,
            f"/actions/runs/{PROVA}/approvals": [self.onay],
            "/environments/zee-koruma": self.ortam,
            "/environments/zee-koruma/deployment-branch-policies?per_page=100&page=1": self.politikalar,
        }
        self.kosular, self.isler = {}, {}
        for no, (ad, isimler) in enumerate(ISLER.items(), 10):
            olay = "workflow_dispatch" if no == PROVA else "push"
            yol = f"/actions/workflows/{ad}.yml/runs?branch=master&event={olay}&head_sha={SHA}&per_page=1"
            kaynak = dict(head_sha=SHA, head_branch="master", status="completed", run_attempt=1)
            kosu = dict(kaynak, id=no, event=olay, path=f".github/workflows/{ad}.yml", actor=SAHIP,
                        triggering_actor=SAHIP, repository=DEPO, head_repository=DEPO,
                        created_at=zaman(-10), conclusion="success")
            self.api[yol] = dict(total_count=1, workflow_runs=[kosu])
            self.kosular[ad] = kosu
            isler = []
            for i, isim in enumerate(isimler):
                sonuc = "skipped" if no == PROVA and isim != "yetki" else "success"
                isler.append(dict(kaynak, id=100*no+i, name=isim, conclusion=sonuc, run_id=no,
                                  started_at=zaman(-9), completed_at=zaman(-4), steps=[]))
            self.isler[ad] = isler
            self.api[f"/actions/runs/{no}/attempts/1/jobs?per_page=100"] = dict(total_count=len(isler), jobs=isler)
            self.api[f"/actions/runs/{no}/artifacts?per_page=100"] = dict(total_count=0, artifacts=[])
        self.adimlar = self.isler["surum-adayi"][0]["steps"]
        for ad in (ADIM, "Yayın işinin erişimiyle korumaları denetle", "Post " + ADIM):
            self.adimlar.append(dict(name=ad, conclusion="success"))
        self.adimlar.append(dict(name="Yeni etikette aynı kaynağın RC makbuzu, sahip, CI ve korumalar",
                                 conclusion="skipped"))
        self.kayitlar = self.api["/actions/runs/10/artifacts?per_page=100"]
        self.zipler = self.kayitlar["artifacts"]
        for i, etiket in enumerate(["ubuntu-24.04", "macos-latest", "windows-latest", "performans"]):
            isim = f"performans-{SHA}" if i == 3 else f"faz-test-matrisi-{etiket}"
            kaynak = dict(id=10, head_branch="master", head_sha=SHA, repository_id=DEPO["id"],
                          head_repository_id=DEPO["id"])
            self.zipler.append(dict(id=i+1, name=isim, workflow_run=kaynak, expired=False,
                                    created_at=zaman(-6), expires_at=zaman(24*60*89)))
            if i == 3:
                self.yenile(i, arsiv("performans.json", json.dumps(OLCUM)))
            else:
                self.yenile(i, arsiv("faz-test-matrisi.md", SONUC))
        self.kayitlar["total_count"] = len(self.zipler)

    def yenile(self, sira, veri):
        self.icerik[sira+1] = veri
        self.zipler[sira].update(size_in_bytes=len(veri), digest="sha256:" + ARAC["ozet"](veri))

    def calistir(self, pr=PR, prova=PROVA):
        return DENETLE(KAYNAK, self.api.__getitem__, pr=pr, prova=prova)

    def boz(self, kayit, **alanlar):
        for alan, deger in alanlar.items():
            with self.subTest(alan=alan, deger=deger), patch.dict(kayit, {alan: deger}), self.assertRaises(ValueError):
                self.calistir()

    def test_salt_okunur_yeniden_olcum_ve_kararli_ozet(self):
        once = self.calistir()
        self.zipler.reverse()
        self.isler["ci"].reverse()
        self.assertEqual(once, DENETLE(KAYNAK, self.api.__getitem__))
        self.assertEqual(once["sha256"], ARAC["ozet"](ARAC["kodla"](once["beyan"])))
        self.assertEqual(once["beyan"]["ci"], {"ci": [10, 1], "tedarik": [11, 1], "acik-depo": [12, 1]})
        self.assertEqual(self.indir.call_count, 8)
        self.onay["comment"] += " tekrar"
        self.assertNotEqual(once["sha256"], self.calistir()["sha256"])

    def test_gozlem_ozeti_kabul_yerine_gecmez(self):
        rapor = ARAC["incele"](SHA, self.api.__getitem__, PR, PROVA, False)
        self.assertIs(rapor["beyan"]["temiz"], False)
        self.assertNotEqual(rapor["sha256"], self.calistir()["sha256"])
        self.kimlik.return_value = dict(KAYNAK, clean=False)
        with self.assertRaises(ValueError):
            self.calistir()

    def test_master_kaymasi_ve_ikinci_ebeveyn(self):
        self.boz(self.master, sha=TABAN, parents=[{"sha": UC}, {"sha": TABAN}], commit={"tree": {"sha": UC}})
        self.boz(self.pr, state="open", merged=False, head=dict(sha=TABAN), base=dict(self.pr["base"], ref="diger"))
        for dizi in ([SHA, AGAC, UC, AGAC], [SHA, AGAC, TABAN, UC, TABAN]):
            self.git.return_value = "\n".join(dizi).encode()
            with self.assertRaises(ValueError):
                self.calistir()

    def test_pr_ve_prova_secimi(self):
        with self.assertRaises(ValueError):
            self.calistir(pr=PR+1)
        with self.assertRaises(ValueError):
            self.calistir(prova=PROVA-1)

    def test_denetim_sirasinda_degisen_kaynak(self):
        self.kimlik.side_effect = [KAYNAK, dict(KAYNAK, sha=UC)]
        with self.assertRaises(ValueError):
            self.calistir()
        self.api["/git/ref/heads/master"]["object"]["sha"] = UC
        self.kimlik.side_effect = None
        with self.assertRaisesRegex(ValueError, "master değişti"):
            self.calistir()

    def test_zorunlu_ci_son_deneme_ve_tam_isler(self):
        for ad in ISLER:
            self.boz(self.kosular[ad], head_branch="v1.0.0", head_sha=UC, event="pull_request", conclusion="failure",
                     path=".github/workflows/diger.yml", status="in_progress", created_at=zaman(-20),
                     head_repository=dict(DEPO, id=9), run_attempt=True)
            self.boz(self.isler[ad][0], head_sha=UC, run_id=999, run_attempt=2, status="queued",
                     conclusion="skipped", name="degisti")
        self.boz(self.isler["ci"][1], id=self.isler["ci"][0]["id"], name=self.isler["ci"][0]["name"])

    def test_olcum_sururken_ci_yenilenirse_dur(self):
        def oku(kimlik):
            self.kosular["ci"]["run_attempt"] = 2
            return self.icerik[kimlik]

        self.indir.side_effect = oku
        with self.assertRaisesRegex(ValueError, "doğrulama sırasında değişti"):
            self.calistir()

    def test_provada_uretim_eski_deneme_ve_atlanan_koruma_olamaz(self):
        self.boz(self.kosular["surum-adayi"], run_attempt=2, actor=dict(SAHIP, id=3),
                 triggering_actor=dict(SAHIP, login="baska"))
        for islem in self.isler["surum-adayi"][1:]:
            self.boz(islem, conclusion="success")
        for adim in self.adimlar:
            self.boz(adim, conclusion="success" if adim["conclusion"] == "skipped" else "skipped")
        self.api[f"/actions/runs/{PROVA}/artifacts?per_page=100"] = self.kayitlar
        with self.assertRaises(ValueError):
            self.calistir()

    def test_ortamda_gecici_dal_veya_genis_kapsam_kalamaz(self):
        self.boz(self.politikalar["branch_policies"][0], name="*", type="tag")
        self.boz(self.ortam["deployment_branch_policy"], custom_branch_policies=False, protected_branches=True)

    def test_sahip_ortam_ve_karar(self):
        self.boz(self.onay, user=dict(SAHIP, id=2), state="rejected", comment=f"{SHA} 1{PROVA}",
                 environments=[dict(KORUMA, can_admins_bypass=True)])
        self.boz(self.ortam, id=1, can_admins_bypass=True, protection_rules=[])
        self.api[f"/actions/runs/{PROVA}/approvals"].append(self.onay)
        with self.assertRaises(ValueError):
            self.calistir()

    def test_artefakt_sayisi_olcu_ve_uretici(self):
        self.boz(self.kayitlar, total_count=5, artifacts=self.zipler[1:])
        self.boz(self.zipler[0], digest="sha256:" + "0"*64, size_in_bytes=True,
                 name=self.zipler[1]["name"], id=self.zipler[1]["id"])
        self.boz(self.zipler[0]["workflow_run"], head_sha=UC, repository_id=3, head_repository_id=3, id=11)
        self.icerik[1] += b"!"
        with self.assertRaises(ValueError):
            self.calistir()

    def test_sure_dolumu_uretim_penceresi_ve_uzatilmis_saklama(self):
        self.boz(self.zipler[0], expired=True, expires_at=zaman(-1), created_at=zaman(-10))
        self.boz(self.zipler[0], expires_at=zaman(91*24*60), created_at=zaman(-1))

    def test_bozuk_zip_eksik_matris_ve_baska_kosunun_olcumu(self):
        for veri in (b"zip", arsiv("eksik.md", SONUC), arsiv("faz-test-matrisi.md", SONUC.replace("0 kaldı", "1 kaldı"))):
            self.yenile(0, veri)
            with self.assertRaises(ValueError):
                self.calistir()
        self.yenile(0, arsiv("faz-test-matrisi.md", SONUC))
        for olcum in (dict(OLCUM, git_dirty=True), dict(OLCUM, git_sha=UC), dict(OLCUM, kayit="ci-10-2")):
            self.yenile(3, arsiv("performans.json", json.dumps(olcum)))
            with self.assertRaises(ValueError):
                self.calistir()

    def test_erisilemeyen_kanit_reddedilir(self):
        self.indir.side_effect = subprocess.TimeoutExpired("gh", 60)
        with self.assertRaises(ValueError):
            self.calistir()
        with self.assertRaises(ValueError):
            DENETLE(KAYNAK, Mock(side_effect=ARAC["KORUMA"]["Engel"]("HTTP 403")))


if __name__ == "__main__":
    unittest.main()
