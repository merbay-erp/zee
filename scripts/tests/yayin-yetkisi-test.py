#!/usr/bin/env python3
"""K-507. Yapay depo ve geçici anahtarlarla yayın yetkisi protokolü. Git'e ve ağa erişmez."""
import base64
from copy import deepcopy
from functools import partial
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

ARAC = runpy.run_path(str(Path(__file__).resolve().parents[1] / "yayin-yetkisi.py"))
ORTAK = ARAC["yerel"].__globals__
SHA = "1" * 40
KAYNAK = {"sha": SHA, "tree": "2" * 40, "clean": True}
ETIKET = "v0.0.0-rc.999"
NESNE = "3" * 40
OZET = "4" * 64
DEPO = "test-ornek/yayin-denemesi"
ISLER = {
    "ci": ["test (ubuntu-24.04)", "test (macos-latest)", "test (windows-latest)"],
    "tedarik": ["rust-bagimliliklari", "sir-taramasi"],
    "acik-depo": ["urun-gizliligi"],
}
CI = {ad: [no, 2] for no, ad in enumerate(ISLER, 10)}


class Yetki(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # İmzalar yalnız bu sınama sürecinde yaşar. Sistemin SSH aracısına başvurulmaz.
        gecici = tempfile.TemporaryDirectory()
        cls.addClassCleanup(gecici.cleanup)
        cls.kok = Path(gecici.name).resolve()
        cevre = patch.dict(os.environ, {"GITHUB_ACTIONS": "", "SSH_AUTH_SOCK": "", "SSH_AGENT_PID": ""})
        cevre.start()
        cls.addClassCleanup(cevre.stop)
        for ad in ("deneme", "baska"):
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", cls.kok / ad],
                           check=True, timeout=15, stdin=subprocess.DEVNULL)
        cls.acik = (cls.kok / "deneme.pub").read_text("ascii").strip()
        cls.baska = (cls.kok / "baska.pub").read_text("ascii").strip()

    def setUp(self):
        sahte = patch.dict(ORTAK, {"ROOT": self.kok, "DEPO": DEPO, "GIT": Mock(return_value=KAYNAK),
                                   "git": Mock(return_value=NESNE)})
        sahte.start()
        self.addCleanup(sahte.stop)
        self.olay = {"created": True, "deleted": False, "ref": f"refs/tags/{ETIKET}",
                     "sender": {"type": "User", "login": ARAC["SAHIP"], "id": ARAC["KORUMA"]["SAHIP_ID"]}}
        self.env = {
            "GITHUB_REPOSITORY": DEPO, "GITHUB_SHA": SHA, "GITHUB_REF_NAME": ETIKET,
            "GITHUB_REF": self.olay["ref"], "GITHUB_EVENT_NAME": "push",
            "GITHUB_ACTOR_ID": str(self.olay["sender"]["id"]), "GITHUB_ACTOR": ARAC["SAHIP"],
            "GITHUB_TRIGGERING_ACTOR": ARAC["SAHIP"], "GITHUB_EVENT_PATH": str(self.kok / "olay.json"),
            "ZEE_RC_ACIK_ANAHTAR": self.acik,
        }
        self.nesne = {"tag": ETIKET, "object": {"type": "commit", "sha": SHA}, "message": ""}
        self.api = {f"/commits/{ETIKET}": {"sha": SHA},
                    f"/git/ref/tags/{ETIKET}": {"object": {"type": "tag", "sha": NESNE}},
                    f"/git/tags/{NESNE}": self.nesne}
        for ad, (no, deneme) in CI.items():
            yol = f"/actions/workflows/{ad}.yml/runs?branch=master&event=push&head_sha={SHA}&per_page=1"
            islem = {"id": no, "run_attempt": deneme, "event": "push", "head_branch": "master",
                     "head_sha": SHA, "status": "completed", "conclusion": "success",
                     "path": f".github/workflows/{ad}.yml", "repository": {"full_name": DEPO}}
            self.api[yol] = {"workflow_runs": [islem]}
            isler = [{"name": isim, "conclusion": "success", "head_sha": SHA, "run_id": no}
                     for isim in ISLER[ad]]
            self.api[f"/actions/runs/{no}/attempts/{deneme}/jobs?per_page=100"] = {
                "total_count": len(isler), "jobs": isler}
            if ad == "ci":
                self.islem, self.isler = islem, isler

    def zarf(self, alan="zee-rc-etiket-v1"):
        veri = ARAC["beyan"](KAYNAK, ETIKET, OZET, CI)
        self.assertEqual(veri["depo"], DEPO)
        imza = subprocess.check_output(
            ["ssh-keygen", "-Y", "sign", "-f", self.kok / "deneme", "-n", alan],
            input=ARAC["kodla"](veri), timeout=15, stderr=subprocess.PIPE)
        return {"beyan": veri, "imza": base64.b64encode(imza).decode("ascii")}

    def denetle(self):
        Path(self.env["GITHUB_EVENT_PATH"]).write_text(json.dumps(self.olay), encoding="ascii")
        # Beklenen olumsuz imza sonuçları CI günlüğünde test arızası gibi görünmesin.
        with patch("subprocess.run", new=partial(subprocess.run, stderr=subprocess.PIPE)):
            return ARAC["kaynak_denetle"](self.env, self.api.__getitem__)

    def yerel_ret(self, onay, hata):
        args = SimpleNamespace(sha=SHA, etiket=ETIKET, ozet=OZET, onay=onay, paket=self.kok / "yok",
                               acik=self.kok / "deneme.pub", cikti=self.kok / "olmamali")
        # Başarı taklit edilmez. Dış kapı sınırında yalnız ret üretilir.
        koruma = Mock()
        with patch.object(Path, "cwd", return_value=self.kok), \
                patch("subprocess.run", side_effect=subprocess.CalledProcessError(1, "test")) as kapi, \
                patch("subprocess.check_output") as imzala, \
                patch.dict(ORTAK["KORUMA"], {"denetle": koruma}), self.assertRaises(hata):
            ARAC["yerel"](args)
        imzala.assert_not_called()
        koruma.assert_not_called()
        self.assertFalse(args.cikti.exists())
        return kapi

    def test_yerel_kapi_reddi_makbuz_uretmez(self):
        kapi = self.yerel_ret(f"{ETIKET}@{SHA}", subprocess.CalledProcessError)
        kapi.assert_called_once_with(["bash", "scripts/guvenlik-kapisi.sh", "--surum-adayi",
                                     "--rc-kanit", self.kok / "yok", "--rc-kanit-sha256", OZET], check=True)

    def test_yerel_acik_izin_yoksa_kapiya_bile_gitmez(self):
        for onay in ("", "evet", f"{ETIKET}@{NESNE}", f"v0.0.1@{SHA}"):
            with self.subTest(onay=onay):
                self.yerel_ret(onay, ValueError).assert_not_called()

    def test_tek_kullanimlik_anahtarla_protokol(self):
        zarf = self.zarf()
        self.nesne["message"] = json.dumps(zarf) + "\n"
        self.assertEqual(self.denetle(), (KAYNAK, ARAC["ozet"](ARAC["kodla"](zarf))))
        ORTAK["git"].assert_called_once_with("rev-parse", self.env["GITHUB_REF"])

    def test_eksik_makbuz(self):
        for metin in ("", "{}", '{"beyan": {}}', '{"sonuc":"gecti"}'):
            with self.subTest(metin=metin), self.assertRaises((ValueError, KeyError)):
                self.nesne["message"] = metin
                self.denetle()

    def test_imzali_beyan_baska_kaynak_etiket_veya_ci_icin_gecmez(self):
        zarf = self.zarf()
        for anahtar, deger in (("kaynak", {**KAYNAK, "sha": NESNE}),
                               ("kaynak", {**KAYNAK, "tree": NESNE}), ("etiket", "v0.0.1"),
                               ("ci", {**CI, "ci": [11, 2]}), ("ci", {**CI, "ci": [10, 1]}),
                               ("sahip", "baska"), ("karar", "bekle"), ("sonuc", "bekle"),
                               ("depo", "test-ornek/baska"), ("manifest_sha256", "kisa")):
            with self.subTest(anahtar=anahtar), self.assertRaises(ValueError):
                farkli = deepcopy(zarf)
                farkli["beyan"][anahtar] = deger
                self.nesne["message"] = json.dumps(farkli)
                self.denetle()

    def test_imza_ve_alan_veya_manifest_uyusmuyor(self):
        bozuk = self.zarf()
        bozuk["imza"] = base64.b64encode(b"bozuk").decode("ascii")
        degisen = self.zarf()
        degisen["beyan"]["manifest_sha256"] = "5" * 64
        for zarf in (bozuk, degisen, self.zarf("baska-alan")):
            self.nesne["message"] = json.dumps(zarf)
            with self.assertRaises(subprocess.CalledProcessError):
                self.denetle()

    def test_eksik_ve_yanlis_dogrulama_anahtari(self):
        self.nesne["message"] = json.dumps(self.zarf())
        del self.env["ZEE_RC_ACIK_ANAHTAR"]
        with self.assertRaisesRegex(ValueError, "imzacısı"):
            self.denetle()
        self.env["ZEE_RC_ACIK_ANAHTAR"] = self.baska
        with self.assertRaises(subprocess.CalledProcessError):
            self.denetle()

    def test_imzaci_depo_kaydiyla_eslesmeli(self):
        kayit = {"name": "ZEE_RC_ACIK_ANAHTAR", "value": self.acik}
        api = Mock(return_value=kayit)
        ARAC["imzaci"](self.acik, api)
        api.assert_called_once_with("/actions/variables/ZEE_RC_ACIK_ANAHTAR")
        with self.assertRaises(ValueError):
            ARAC["imzaci"](self.baska, api)
        with self.assertRaises(KeyError):
            ARAC["imzaci"](self.acik, Mock(return_value={}))

    def test_ci_olay_kaynagi_ve_zorunlu_isler(self):
        for hedef, fark in [(self.islem, {"head_sha": NESNE}), (self.islem, {"head_branch": ETIKET}),
                            (self.islem, {"event": "pull_request"}), (self.islem, {"conclusion": "failure"}),
                            (self.islem, {"repository": {"full_name": "test-ornek/baska"}}),
                            (self.isler[0], {"head_sha": NESNE}), (self.isler[0], {"run_id": 15}),
                            (self.isler[0], {"conclusion": "skipped"}), (self.isler[0], {"name": "baska"})]:
            with self.subTest(fark=fark), patch.dict(hedef, fark), self.assertRaisesRegex(ValueError, "ci "):
                self.denetle()

    def test_tetikleyen_ve_olay_sahibi_ayri_dogrulanir(self):
        for anahtar, deger in [("GITHUB_ACTOR", "baska"), ("GITHUB_TRIGGERING_ACTOR", "baska"),
                               ("GITHUB_ACTOR_ID", "1"), ("GITHUB_EVENT_NAME", "workflow_dispatch"),
                               ("GITHUB_REF", "refs/heads/master")]:
            with self.subTest(anahtar=anahtar), patch.dict(self.env, {anahtar: deger}), \
                    self.assertRaisesRegex(ValueError, "yetkili etiket"):
                self.denetle()
        for fark in ({"created": False}, {"deleted": True}, {"sender": {**self.olay["sender"], "id": 1}}):
            with patch.dict(self.olay, fark), self.assertRaisesRegex(ValueError, "yeni etiket"):
                self.denetle()

    def test_etiket_nesnesi_ve_kaynak_degismemeli(self):
        ref = self.api[f"/git/ref/tags/{ETIKET}"]["object"]
        for hedef, fark in [(self.env, {"GITHUB_SHA": NESNE}), (self.api[f"/commits/{ETIKET}"], {"sha": NESNE}),
                            (ref, {"type": "commit"}), (ref, {"sha": SHA}), (self.nesne, {"tag": "v0.0.1"}),
                            (self.nesne["object"], {"sha": NESNE}), (self.nesne["object"], {"type": "tag"})]:
            with self.subTest(fark=fark), patch.dict(hedef, fark), self.assertRaisesRegex(ValueError, "etiket"):
                self.denetle()


if __name__ == "__main__":
    unittest.main()
