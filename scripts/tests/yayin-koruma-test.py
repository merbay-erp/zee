#!/usr/bin/env python3
"""K-507. Yerel GitHub yanıtlarıyla koruma denetimi. Ağa ve yayına erişmez."""
from copy import deepcopy
import os
from pathlib import Path
import runpy
import subprocess
import unittest
from unittest.mock import patch

ARAC = runpy.run_path(str(Path(__file__).resolve().parents[1] / "yayin-koruma.py"))
ENGEL = ARAC["Engel"]
DENETLE = ARAC["denetle"]
ORTAM = "/environments/zee-kararli"
POLITIKA = ORTAM + "/deployment-branch-policies"
SAHIP = {"type": "User", "login": "merbay-erp", "id": 222360662}


class Depo:
    def __init__(self):
        self.kimlik = {"full_name": "merbay-erp/zee", "owner": deepcopy(SAHIP),
                       "permissions": {"admin": True}}
        self.ortam = None
        self.politikalar = []
        self.kurallar = {}
        self.yazma = []
        self.yasak = set()

    def __call__(self, yol, yontem="GET", veri=None):
        yol = yol.partition("?")[0]
        if yol in self.yasak:
            raise ENGEL("HTTP 403")
        if yontem != "GET":
            self.yazma.append((yontem, yol))
        if yol == "":
            return deepcopy(self.kimlik)
        if yol == "/environments":
            liste = [self.ortam] if self.ortam else []
            return {"total_count": len(liste), "environments": deepcopy(liste)}
        if yol == ORTAM:
            if yontem == "PUT":
                if self.ortam:
                    raise AssertionError("mevcut ortamı ezme girişimi")
                self.ortam = {"id": 20, "name": "zee-kararli", **deepcopy(veri)}
                kisiler = [{"type": k["type"], "reviewer": {**SAHIP, "id": k["id"]}}
                           for k in self.ortam.pop("reviewers")]
                self.ortam["protection_rules"] = [{"type": "branch_policy"},
                    {"type": "required_reviewers", "reviewers": kisiler,
                     "prevent_self_review": self.ortam.pop("prevent_self_review")}]
            return deepcopy(self.ortam)
        if yol == POLITIKA:
            if yontem == "POST":
                self.politikalar.append(deepcopy(veri))
                return veri
            return {"total_count": len(self.politikalar), "branch_policies": deepcopy(self.politikalar)}
        if yol == "/rulesets":
            if yontem == "POST":
                yeni = {"id": len(self.kurallar) + 1, "source": "merbay-erp/zee",
                        "source_type": "Repository", **deepcopy(veri)}
                self.kurallar[str(yeni["id"])] = yeni
                return deepcopy(yeni)
            return deepcopy(list(self.kurallar.values()))
        if yol.startswith("/rulesets/") and yontem == "GET":
            return deepcopy(self.kurallar[yol.split("/")[-1]])
        raise AssertionError(f"beklenmeyen istek {yontem} {yol}")


class Koruma(unittest.TestCase):
    def setUp(self):
        # Kurulum yalnız bellek içi Depo ile sınanır.
        cevre = patch.dict(os.environ, {"GITHUB_ACTIONS": ""})
        cevre.start()
        self.addCleanup(cevre.stop)
        self.depo = Depo()

    def kur(self):
        DENETLE(self.depo, True)
        self.depo.yazma.clear()

    def test_eksikler_salt_okumada_bloke(self):
        with self.assertRaisesRegex(ENGEL, "ortam eksik.*etiket kuralı eksik"):
            DENETLE(self.depo)
        self.assertEqual([], self.depo.yazma)

    def test_kurulum_ayri_koruma_kurallari_ve_tekrar(self):
        DENETLE(self.depo, True)
        self.assertCountEqual(self.depo.yazma, [("PUT", ORTAM), ("POST", POLITIKA),
                                               ("POST", "/rulesets"), ("POST", "/rulesets")])
        self.assertIs(self.depo.ortam["can_admins_bypass"], False)
        self.assertIs(self.depo.ortam["protection_rules"][1]["prevent_self_review"], False)
        self.assertEqual(self.depo.politikalar, [{"name": "v*", "type": "tag"}])
        kilit, olustur = self.depo.kurallar.values()
        for k in (kilit, olustur):
            self.assertEqual(k["conditions"], {"ref_name": {"include": ["refs/tags/v*"], "exclude": []}})
            self.assertEqual((k["target"], k["enforcement"]), ("tag", "active"))
        self.assertEqual(kilit["bypass_actors"], [])
        self.assertCountEqual(kilit["rules"], [{"type": "update"}, {"type": "deletion"}])
        self.assertEqual(olustur["rules"], [{"type": "creation"}])
        self.assertEqual(olustur["bypass_actors"], [
            {"actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always"}])
        self.depo.yazma.clear()
        DENETLE(self.depo)
        DENETLE(self.depo, True)
        self.assertEqual(self.depo.yazma, [])

    def test_kosullu_put_412_ise_ortami_tekrar_oku_ve_ezme(self):
        def istek(yol, yontem="GET", veri=None):
            yanit = self.depo(yol, yontem, veri)
            if yontem == "PUT":
                raise ARAC["OnkosulEngeli"]("HTTP 412")
            return yanit

        DENETLE(istek, True)
        self.assertEqual(self.depo.yazma.count(("PUT", ORTAM)), 1)
        self.assertEqual(self.depo.yazma.count(("POST", POLITIKA)), 1)
        DENETLE(self.depo)

    def test_412_sonrasi_ortam_yoksa_veya_celisirse_dur(self):
        for yok in (True, False):
            self.depo = Depo()

            def istek(yol, yontem="GET", veri=None):
                yanit = self.depo(yol, yontem, veri)
                if yontem == "PUT":
                    if yok:
                        self.depo.ortam = None
                    else:
                        self.depo.ortam["can_admins_bypass"] = True
                    raise ARAC["OnkosulEngeli"]("HTTP 412")
                return yanit

            with self.assertRaises(ENGEL):
                DENETLE(istek, True)
            self.assertEqual(self.depo.yazma.count(("PUT", ORTAM)), 1)
            self.assertNotIn(("POST", POLITIKA), self.depo.yazma)

    def test_ortam_yetkisi_olmasa_da_etiket_korunur(self):
        self.depo.yasak.add(ORTAM)
        with self.assertRaisesRegex(ENGEL, "HTTP 403"):
            DENETLE(self.depo, True)
        self.assertEqual(self.depo.yazma, [("POST", "/rulesets"), ("POST", "/rulesets")])
        self.depo.yasak.clear()
        self.depo.yazma.clear()
        DENETLE(self.depo, True)
        self.assertEqual(self.depo.yazma, [("PUT", ORTAM), ("POST", POLITIKA)])

    def test_kismi_kurulumda_yalniz_eksik_etiket_kapsami(self):
        self.kur()
        self.depo.politikalar.clear()
        with self.assertRaises(ENGEL):
            DENETLE(self.depo)
        DENETLE(self.depo, True)
        self.assertEqual(self.depo.yazma, [("POST", POLITIKA)])

    def test_yonetici_atlamasi_belirsiz_veya_aciksa_dur(self):
        self.kur()
        del self.depo.ortam["can_admins_bypass"]
        with self.assertRaisesRegex(ENGEL, "can_admins_bypass okunamadı"):
            DENETLE(self.depo)
        for deger in (True, None, "false", 0):
            self.depo.ortam["can_admins_bypass"] = deger
            with self.assertRaisesRegex(ENGEL, "yönetici atlaması"):
                DENETLE(self.depo, True)
        self.assertEqual([], self.depo.yazma)

    def test_yalniz_sahip_onayi(self):
        self.kur()
        kural = self.depo.ortam["protection_rules"][1]
        sahip = kural["reviewers"][0]
        for kisiler in ([], [sahip, sahip], [{**sahip, "type": "Team"}],
                        [{**sahip, "reviewer": {**SAHIP, "id": 1}}],
                        [{**sahip, "reviewer": {**SAHIP, "login": "baska"}}]):
            kural["reviewers"] = kisiler
            with self.assertRaises(ENGEL):
                DENETLE(self.depo, True)
        self.assertEqual([], self.depo.yazma)

    def test_dal_veya_ek_kapsam_yasak(self):
        self.kur()
        for politikalar in ([{"name": "v*", "type": "branch"}], [{"name": "*", "type": "tag"}],
                            [{"name": "v*"}], self.depo.politikalar * 2):
            self.depo.politikalar = politikalar
            with self.assertRaises(ENGEL):
                DENETLE(self.depo, True)
        self.assertEqual([], self.depo.yazma)

    def test_koruma_eksigi_ve_ayricalikta_yazma_yok(self):
        self.kur()
        for no, fark in [
            ("1", {"source": "baska/zee"}), ("1", {"target": "branch"}),
            ("1", {"enforcement": "evaluate"}), ("1", {"rules": [{"type": "update"}]}),
            ("1", {"conditions": {"ref_name": {"include": ["refs/tags/v*"], "exclude": ["refs/tags/v1*"]}}}),
            ("1", {"rules": [{"type": "deletion"}, {"type": "update", "parameters": {
                "update_allows_fetch_and_merge": True}}]}),
            ("1", {"bypass_actors": [ARAC["YONETICI"]]}), ("2", {"bypass_actors": []}),
            ("2", {"bypass_actors": [{**ARAC["YONETICI"], "actor_id": 4}]}),
        ]:
            with self.subTest(no=no, fark=fark), patch.dict(self.depo.kurallar[no], fark):
                with self.assertRaises(ENGEL):
                    DENETLE(self.depo, True)
        del self.depo.kurallar["1"]["bypass_actors"]
        with self.assertRaisesRegex(ENGEL, "bypass_actors okunamadı"):
            DENETLE(self.depo)
        self.assertEqual([], self.depo.yazma)

    def test_kurulum_yalniz_yerel_yonetici(self):
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}), self.assertRaises(ENGEL):
            DENETLE(self.depo, True)
        self.depo.kimlik["permissions"]["admin"] = False
        with self.assertRaises(ENGEL):
            DENETLE(self.depo, True)
        self.assertEqual([], self.depo.yazma)

    def uygulama(self):
        return dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY=ARAC["DEPO"], GITHUB_REPOSITORY_ID="1425133154",
                    ZEE_KORUMA_UYGULAMA="zee-yayin-koruma", ZEE_KORUMA_KURULUM="193558021",
                    GH_TOKEN="is-ornegi", ZEE_KORUMA_TOKEN="uygulama-ornegi")

    def test_kimlik_ve_iki_ayri_erisim_zorunlu(self):
        oku = ARAC["koruma_okuyucusu"]
        for alan in self.uygulama():
            for deger in ("", "baska"):
                if alan in ("GH_TOKEN", "ZEE_KORUMA_TOKEN") and deger:
                    continue
                cevre = {**self.uygulama(), alan: deger}
                with self.subTest(alan=alan, deger=deger), self.assertRaises(ENGEL):
                    oku(cevre)
                self.assertNotIn("ZEE_KORUMA_TOKEN", cevre)
        with self.assertRaises(ENGEL):
            oku({**self.uygulama(), "ZEE_KORUMA_TOKEN": "is-ornegi"})
        self.assertIs(oku({}), ARAC["api"])

    def test_uygulama_yalniz_iki_kuralin_ayrintisini_okur(self):
        self.kur()
        cevre = self.uygulama()
        istekler = []

        def api(yol, *, koruma_token=None):
            istekler.append((yol, koruma_token))
            return self.depo(yol)

        oku = ARAC["koruma_okuyucusu"]
        with patch.dict(oku.__globals__, api=api):
            istek = oku(cevre)
            DENETLE(istek)
            self.assertNotIn("ZEE_KORUMA_TOKEN", cevre)
            self.assertEqual([("/rulesets/1", "uygulama-ornegi"), ("/rulesets/2", "uygulama-ornegi")],
                             [(y, t) for y, t in istekler if t])
            for kimlik in ("1", "2"):
                for bozuk in (None, False, {}, "", 0):
                    with patch.dict(self.depo.kurallar[kimlik], bypass_actors=bozuk), \
                            self.assertRaisesRegex(ENGEL, "bypass_actors"):
                        DENETLE(istek)
                with patch.dict(self.depo.kurallar[kimlik]):
                    del self.depo.kurallar[kimlik]["bypass_actors"]
                    with self.assertRaisesRegex(ENGEL, "bypass_actors"):
                        DENETLE(istek)
            self.depo.yasak.add("/rulesets/1")
            istekler.clear()
            with self.assertRaisesRegex(ENGEL, "HTTP 403"):
                DENETLE(istek)
            self.assertEqual([("/rulesets/1", "uygulama-ornegi")], [i for i in istekler if i[0] == "/rulesets/1"])
        self.assertEqual([], self.depo.yazma)

    def test_uygulama_erisimi_surec_ve_yol_siniri(self):
        api = ARAC["api"]
        with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, b"{}", b"")) as calistir:
            for yol, yontem, veri in [("/rulesets", "GET", None), ("/rulesets/1", "DELETE", None),
                                      ("/rulesets/2", "GET", {}), ("/rulesets/1?x", "GET", None),
                                      ("/immutable-releases", "PUT", None),
                                      ("/immutable-releases?x", "GET", None), ("/releases", "POST", None)]:
                with self.assertRaises(ENGEL):
                    api(yol, yontem, veri, koruma_token="uygulama-ornegi")
            calistir.assert_not_called()
            with patch.dict(os.environ, self.uygulama()):
                oku = ARAC["koruma_okuyucusu"](os.environ)
                oku("/rulesets/2")
                args, kwargs = calistir.call_args
                self.assertNotIn("uygulama-ornegi", str(args))
                self.assertEqual(kwargs["env"]["GH_TOKEN"], "uygulama-ornegi")
                self.assertNotIn("is-ornegi", kwargs["env"].values())
                self.assertNotIn("ZEE_KORUMA_TOKEN", os.environ)
                oku("/immutable-releases")
                self.assertEqual(calistir.call_args.kwargs["env"]["GH_TOKEN"], "uygulama-ornegi")
                oku("/environments")
                self.assertIsNone(calistir.call_args.kwargs["env"])
                self.assertEqual(os.environ["GH_TOKEN"], "is-ornegi")

    def test_yayin_degismezligi_okunmali_ve_acik_olmali(self):
        for sonuc in (None, {}, {"enabled": False}, {"enabled": 1}, {"enabled": "true"}):
            with self.assertRaises(ENGEL):
                ARAC["degismezlik"](lambda yol: sonuc)
        ARAC["degismezlik"](lambda yol: {"enabled": yol == "/immutable-releases"})

    def test_yanlis_sahip_veya_depo(self):
        self.depo.kimlik["owner"]["id"] += 1
        with self.assertRaises(ENGEL):
            DENETLE(self.depo, True)
        self.assertEqual([], self.depo.yazma)

    def test_api_erisimi_yoksa_bloke_ve_ham_yanit_gizli(self):
        sonuc = subprocess.CompletedProcess([], 1, b"", b"HTTP 403 ornek-hata-govdesi")
        with patch("subprocess.run", return_value=sonuc), self.assertRaises(ENGEL) as hata:
            DENETLE(ARAC["api"])
        self.assertIn("HTTP 403", str(hata.exception))
        self.assertNotIn("ornek-hata-govdesi", str(hata.exception))


if __name__ == "__main__":
    unittest.main()
