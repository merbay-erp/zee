#!/usr/bin/env python3
"""K-508. Yalıtılmış GitHub yanıtlarıyla saklama, karar ve toparlama zincirini sına."""
from copy import deepcopy
from datetime import datetime, timedelta, timezone
from pathlib import Path
import runpy
import unittest
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[1]
ARAC = runpy.run_path(str(SCRIPTS / "yayin-omru.py"))
ISLEM = runpy.run_path(str(SCRIPTS / "yayin-kabul.py"))["islem_denetle"]
KORUMA = ARAC["KORUMA"]
SAHIP = dict(type="User", login=KORUMA["SAHIP"], id=KORUMA["SAHIP_ID"])
ORTAM = dict(id=17, name=ARAC["ORTAM"], can_admins_bypass=False)
SHA, KUME, KABUL, TESLIM, RAPOR = "1" * 40, "2" * 64, "3" * 64, "4" * 64, "5" * 64
SIMDI = datetime(2026, 2, 1, 12, tzinfo=timezone.utc)
ONAYLAR = "/actions/runs/55/approvals"
P29 = f"P29 66 200 {TESLIM} {RAPOR}"


def tarih(dakika=0, saniye=0):
    return (SIMDI + timedelta(minutes=dakika, seconds=saniye)).strftime("%Y-%m-%dT%H:%M:%SZ")


def deneme_yolu(no):
    return f"/actions/runs/55/attempts/{no}/jobs?per_page=100"


def arsiv(run, ad, kimlik, ozet, dakika, etiket):
    kaynak = dict(id=run, repository_id=ARAC["DEPO_ID"], head_repository_id=ARAC["DEPO_ID"],
                  head_sha=SHA, head_branch=etiket)
    return dict(id=kimlik, name=ad, digest="sha256:" + ozet, workflow_run=kaynak, size_in_bytes=4096,
                created_at=tarih(dakika), expires_at=tarih(dakika + 90 * 1440), expired=False)


class Omur(unittest.TestCase):
    def setUp(self):
        saat = patch.dict(ARAC["kararlar"].__globals__, simdi=lambda: SIMDI)
        saat.start()
        self.addCleanup(saat.stop)
        self.hazirla()

    def hazirla(self, deneme=1, etiket="v0.0.0"):
        self.bag = dict(sha=SHA, etiket=etiket, run_id="55", run_attempt="1")
        self.env = dict(GITHUB_RUN_ATTEMPT=str(deneme), KABUL_ID="100", KABUL_SHA=KABUL)
        self.kabul = arsiv(55, "kabul-55-1", 100, KABUL, -180, etiket)
        self.teslim = arsiv(66, "p29-66", 200, TESLIM, -120, etiket)
        ortak = dict(head_branch=etiket, head_sha=SHA, actor=SAHIP, triggering_actor=SAHIP,
                     repository=dict(full_name=KORUMA["DEPO"], id=ARAC["DEPO_ID"]))
        self.uretim = dict(ortak, path=".github/workflows/surum-adayi.yml", id=55, event="push",
                           run_attempt=deneme, status="in_progress", conclusion=None)
        self.p29 = dict(ortak, path=".github/workflows/p29-teslim.yml", id=66, event="workflow_dispatch",
                        run_attempt=1, status="completed", conclusion="success")
        self.yanitlar = {
            "/actions/runs/55": self.uretim, "/actions/runs/66": self.p29,
            "/actions/runs/55/artifacts?per_page=100": dict(total_count=1, artifacts=[self.kabul]),
            "/actions/runs/66/artifacts?per_page=100": dict(total_count=1, artifacts=[self.teslim]),
            "/environments/" + ORTAM["name"]: ORTAM, ONAYLAR: [],
        }
        self.onaylar = self.yanitlar[ONAYLAR]
        for no in range(1, deneme + 1):
            karar = "YAYIN" if no == 1 else "TOPARLA"
            ek = "ON-SURUM" if "-rc." in etiket else P29
            dakika = -52 + 20 * (no - 1)
            yorum = f"{karar} {no} {tarih(dakika)} {SHA} {KUME} 100 {KABUL} {ek}"
            self.onaylar.append(dict(environments=[ORTAM], state="approved", user=SAHIP, comment=yorum))
            if no < deneme:
                islem = dict(id=700 + no, name="yayinla", run_id=55, run_attempt=no, status="completed",
                             head_sha=SHA, head_branch=etiket, conclusion="failure",
                             started_at=tarih(dakika + 1), completed_at=tarih(dakika + 10))
                self.yanitlar[deneme_yolu(no)] = dict(total_count=1, jobs=[islem])

    def api(self, yol):
        return deepcopy(self.yanitlar[yol])

    def kararlar(self, kume=KUME):
        return ARAC["kararlar"](self.api, self.bag, kume, self.env, ISLEM)

    def reddet(self, hedef, *farklar):
        for fark in farklar:
            with self.subTest(fark=fark), patch.dict(hedef, fark), self.assertRaises(ValueError):
                self.kararlar()

    def test_ilk_yayin_ve_kesintilerden_sonra_ayni_kume_ve_teslim(self):
        for no in (1, 2, 3):
            with self.subTest(deneme=no):
                self.hazirla(no)
                self.onaylar.reverse()  # REST sırası karar sırası olmayabilir.
                kabul, teslim, kararlar = self.kararlar()
                self.assertEqual(kabul, dict(id=100, ad="kabul-55-1", run_id=55, sha256=KABUL, boyut=4096,
                                           olusturma=tarih(-180), bitis=tarih(90 * 1440 - 180)))
                self.assertEqual(teslim, dict(id=200, ad="p29-66", run_id=66, sha256=TESLIM, boyut=4096,
                                            olusturma=tarih(-120), bitis=tarih(90 * 1440 - 120), rapor_sha256=RAPOR))
                self.assertEqual([k["deneme"] for k in kararlar], list(range(1, no + 1)))
                for i, karar in enumerate(kararlar):
                    self.assertEqual(karar, dict(deneme=i + 1, yorum=self.onaylar[-i - 1]["comment"],
                                                sahip=SAHIP["login"], sahip_id=SAHIP["id"],
                                                ortam_id=ORTAM["id"], zaman=tarih(-52 + 20 * i)))

    def yinelenen(self, uretim, yayin=1):
        """Kümeyi `uretim` numaralı deneme üretir; öncekilerde yalnız iptal edilen iş vardır."""
        self.hazirla(yayin)
        toplam = uretim + yayin - 1
        self.bag["run_attempt"] = str(uretim)
        self.env["GITHUB_RUN_ATTEMPT"] = str(toplam)
        self.uretim["run_attempt"] = toplam
        self.kabul["name"] = f"kabul-55-{uretim}"
        for no in range(yayin - 1, 0, -1):
            kayit = self.yanitlar.pop(deneme_yolu(no))
            kayit["jobs"][0]["run_attempt"] = no + uretim - 1
            self.yanitlar[deneme_yolu(no + uretim - 1)] = kayit
        for no in range(1, uretim):
            isler = [dict(name=ad, run_id=55, run_attempt=no, status="completed", head_sha=SHA,
                          head_branch=self.bag["etiket"], conclusion=sonuc)
                     for ad, sonuc in (("yetki", "success"), ("uretim (macos-arm64)", "cancelled"),
                                       ("paketle", "skipped"), ("yayinla", "skipped"))]
            self.yanitlar[deneme_yolu(no)] = dict(total_count=len(isler), jobs=isler)

    def test_yalniz_iptal_edilen_uretim_yinelenir_ve_karar_sirasi_korunur(self):
        for uretim, yayin in ((2, 1), (2, 3), (3, 2), (5, 1)):
            with self.subTest(uretim=uretim, yayin=yayin):
                self.yinelenen(uretim, yayin)
                kabul, _, kararlar = self.kararlar()
                self.assertEqual(kabul["ad"], f"kabul-55-{uretim}")
                self.assertEqual([k["deneme"] for k in kararlar], list(range(1, yayin + 1)))
        self.yinelenen(6)
        with self.assertRaisesRegex(ValueError, "üretim denemesi"):
            self.kararlar()

    def test_basarisiz_uretim_veya_baslayan_paketleme_yinelenemez(self):
        self.yinelenen(3)
        self.reddet(self.bag, *[dict(run_attempt=x) for x in ("0", "1", "2", "4", "03", "")])
        self.reddet(self.env, dict(GITHUB_RUN_ATTEMPT="2"), dict(GITHUB_RUN_ATTEMPT="4"))
        for no in (1, 2):
            liste = self.yanitlar[deneme_yolu(no)]
            yetki, uretim, paketle, yayinla = liste["jobs"]
            self.reddet(uretim, *[dict(conclusion=x) for x in ("failure", "timed_out", "success", "neutral", None)],
                        dict(status="in_progress"), dict(head_sha="f" * 40), dict(head_branch="master"),
                        dict(run_id=56), dict(run_id="55"))
            self.reddet(yetki, dict(conclusion="failure"))
            for is_ in (paketle, yayinla):
                self.reddet(is_, *[dict(conclusion=x) for x in ("success", "failure", "cancelled")],
                            dict(name="baska"))
            self.reddet(liste, dict(total_count=5), dict(total_count=True), dict(total_count=0, jobs=[]),
                        dict(total_count=5, jobs=liste["jobs"] + [paketle]))
        # Önceki denemeden kalan küme varsa hangisinin onaylandığı belirsizdir.
        eski = dict(self.kabul, id=99, name="kabul-55-1")
        self.reddet(self.yanitlar["/actions/runs/55/artifacts?per_page=100"],
                    dict(total_count=2, artifacts=[eski, self.kabul]))

    def test_on_surum_p29_kararina_donusmez(self):
        self.reddet(self.onaylar[0], dict(comment=self.onaylar[0]["comment"].replace(P29, "ON-SURUM")))
        self.hazirla(2, etiket="v0.0.0-rc.9")
        del self.yanitlar["/actions/runs/66"], self.yanitlar["/actions/runs/66/artifacts?per_page=100"]
        self.assertIsNone(self.kararlar()[1])
        for karar in self.onaylar:
            karar["comment"] = karar["comment"].replace("ON-SURUM", P29)
        with self.assertRaisesRegex(ValueError, "ön sürüm"):
            self.kararlar()

    def test_toparlama_onay_gecmisini_atlayamaz_veya_tekrarlayamaz(self):
        self.hazirla(3)
        ilk, ikinci, son = self.onaylar
        self.reddet(self.yanitlar, *[{ONAYLAR: liste} for liste in (
            [], [son], [ilk, son], [ilk, ilk, son], [ilk, ikinci, ikinci], [ilk, ikinci, son, son])])
        self.reddet(ilk, dict(comment=ilk["comment"].replace("YAYIN", "TOPARLA")))
        self.reddet(son, *[dict(comment=son["comment"].replace("TOPARLA 3", yeni))
                           for yeni in ("YAYIN 3", "TOPARLA 0", "TOPARLA 4", "TOPARLA 03")])
        self.reddet(self.env, dict(GITHUB_RUN_ATTEMPT="1"), dict(GITHUB_RUN_ATTEMPT="51"))
        self.reddet(self.bag, dict(run_attempt="3"), dict(sha="." * 40))

    def test_toparlama_eksik_veya_basarili_isten_surdurulemez(self):
        self.hazirla(3)
        for no in (1, 2):
            liste = self.yanitlar[deneme_yolu(no)]
            islem = liste["jobs"][0]
            for durum in ("cancelled", "timed_out"):
                with patch.dict(islem, conclusion=durum):
                    self.assertEqual(len(self.kararlar()[2]), 3)
            self.reddet(liste, dict(total_count=2), dict(total_count=True), dict(total_count=0, jobs=[]),
                        dict(total_count=2, jobs=[islem, islem]))
            self.reddet(islem, dict(name="paketle"), dict(run_attempt=7), dict(run_attempt=True),
                        dict(run_id=88), dict(run_id=55.0),
                        dict(conclusion="success"), dict(conclusion="skipped"), dict(status="in_progress"),
                        dict(head_sha="f" * 40), dict(head_branch="master"))
        self.reddet(liste, dict(total_count=2, jobs=[islem, dict(islem, name="paketle")]))

    def test_karar_gecerlilik_penceresi_ve_deneme_sirasi(self):
        yorum = self.onaylar[0]["comment"]
        for an in (tarih(), tarih(-60)):
            with patch.dict(self.onaylar[0], comment=yorum.replace(tarih(-52), an)):
                self.assertEqual(self.kararlar()[2][0]["zaman"], an)
        self.reddet(self.onaylar[0], *[dict(comment=yorum.replace(tarih(-52), an))
                    for an in (tarih(-60, -1), tarih(0, 1), "2026-02-29T00:00:00Z", "2026-02-01T11:08:00+00:00")])
        self.hazirla(3)
        ilk, ara, son = self.onaylar
        self.reddet(ilk, dict(comment=ilk["comment"].replace(tarih(-52), tarih(-121))))
        self.reddet(ara, dict(comment=ara["comment"].replace(tarih(-32), tarih(-45))))
        self.reddet(son, dict(comment=son["comment"].replace(tarih(-12), tarih(-25))))
        self.reddet(self.yanitlar[deneme_yolu(1)]["jobs"][0], dict(completed_at=tarih(-53)),
                    dict(completed_at=tarih(1)), dict(completed_at="dun"))

    def test_ortam_sahip_ve_ozgun_karar_metni(self):
        karar = self.onaylar[0]
        self.reddet(karar, dict(state="rejected"), dict(environments=[]),
                    dict(environments=[ORTAM, ORTAM]), dict(environments=[dict(ORTAM, id=9)]),
                    dict(environments=[dict(ORTAM, name="zee-koruma")]), dict(user=dict(SAHIP, id=7)),
                    dict(user=dict(SAHIP, type="Bot")), dict(user=dict(SAHIP, login="baska")),
                    dict(comment=""), dict(comment=f"P29 {KUME} 66 {RAPOR}"))
        for eski, yeni in ((SHA, "a" * 40), (KUME, "b" * 64), (" 100 ", " 300 "), (KABUL, "c" * 64),
                           (" 200 ", " 201 "), (TESLIM, "d" * 64), (RAPOR, "kisa"), (P29, "P29")):
            self.reddet(karar, dict(comment=karar["comment"].replace(eski, yeni)))
        with self.assertRaisesRegex(ValueError, "küme"):
            self.kararlar("ozet")

    def test_toparlamada_teslim_ve_rapor_ozeti_degismez(self):
        self.hazirla(2)
        ikinci = self.onaylar[1]
        for eski, yeni in (("P29 66", "P29 67"), (" 200 ", " 201 "), (TESLIM, "d" * 64), (RAPOR, "e" * 64)):
            self.reddet(ikinci, dict(comment=ikinci["comment"].replace(eski, yeni)))
        self.reddet(self.p29, dict(run_attempt=2), dict(status="waiting"), dict(conclusion="failure"),
                    dict(head_sha="a" * 40), dict(head_branch="v0.0.1"))
        self.reddet(self.teslim, dict(created_at=tarih(-181), expires_at=tarih(100)),
                    dict(created_at=tarih(-51), expires_at=tarih(100)))

    def test_artefakt_kokeni_boyutu_ve_ozeti(self):
        for a in (self.kabul, self.teslim):
            self.reddet(a, dict(id=0), dict(id=True), dict(id=333), dict(size_in_bytes=0),
                        dict(size_in_bytes=True), dict(size_in_bytes=-1), dict(digest="eksik"),
                        dict(digest="sha256:" + "a" * 64), dict(name=a["name"].upper()))
            self.reddet(a["workflow_run"], dict(id=99), dict(head_branch="master"), dict(head_sha="f" * 40),
                        dict(repository_id=12), dict(head_repository_id=12))
        self.reddet(self.env, dict(KABUL_SHA="6" * 64), dict(KABUL_ID="101"))

    def test_saklama_ust_siniri_ve_son_saniye(self):
        for a, bas in ((self.kabul, -180), (self.teslim, -120)):
            self.reddet(a, dict(expired=True), dict(expired=0), dict(created_at=tarih(1)),
                        dict(expires_at=tarih()), dict(expires_at=tarih(-1)), dict(expires_at="yok"),
                        dict(expires_at=tarih(90 * 1440 + bas, 1)))
            with patch.dict(a, expires_at=tarih(0, 1)):
                self.assertIsNotNone(self.kararlar()[1])

    def test_tekil_ve_tam_liste_eksik_veride_kapali(self):
        for run in (55, 66):
            yol = f"/actions/runs/{run}/artifacts?per_page=100"
            liste = self.yanitlar[yol]
            a = liste["artifacts"][0]
            self.reddet(liste, dict(total_count=0, artifacts=[]), dict(total_count=2), dict(total_count=True),
                        dict(total_count=2, artifacts=[a, dict(a, name=a["name"].upper())]),
                        dict(total_count=101, artifacts=[a] * 101))
            for alan in ("workflow_run", "digest", "expires_at", "id"):
                with self.subTest(alan=alan), patch.dict(a), self.assertRaises(KeyError):
                    del a[alan]
                    self.kararlar()


if __name__ == "__main__":
    unittest.main()
