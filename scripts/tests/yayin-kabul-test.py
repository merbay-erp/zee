#!/usr/bin/env python3
"""K-507. Geçici test anahtarı ve yapay paketlerle kabul zinciri. Ağ, Git ve yayın yok."""
from copy import deepcopy
from datetime import datetime, timedelta, timezone
from functools import partial
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import Mock, patch

TESTLER = Path(__file__).resolve().parent
ARAC = runpy.run_path(str(TESTLER.parent / "yayin-kabul.py"))
KORUMA = ARAC["KORUMA"]
ISLEM = runpy.run_path(str(TESTLER / "yayin-islemi-test.py"))
DEPO = runpy.run_path(str(TESTLER / "yayin-koruma-test.py"))
ORNEK = runpy.run_path(str(TESTLER / "yayin-kumesi-test.py"))
CIHAZ = runpy.run_path(str(TESTLER.parent / "p29-cihaz.py"))
KODLA, OZET = ARAC["kodla"], ARAC["ozet"]
TEST_SHA, AGAC, RC = ORNEK["SHA"], "2" * 40, "3" * 64
ETIKET = "v0.0.0"
SAHIP = DEPO["SAHIP"]
LINUX, MAC, WIN = ARAC["PLATFORMLAR"]


def arsivle(paket, yol):
    with tarfile.open(yol, "w:gz", format=tarfile.GNU_FORMAT) as tar:
        for dosya in paket.iterdir():
            uye = tar.gettarinfo(str(dosya), arcname="./" + dosya.name)
            uye.mode = 0o755 if dosya.name in ("dil", "dillsp") else 0o644
            with dosya.open("rb") as f:
                tar.addfile(uye, f)


def listele(dizin):
    (dizin / "ZEE-PAKETLERI.sha256").write_bytes(b"".join(
        f"{OZET(yol.read_bytes())}  {yol.name}\n".encode() for yol in sorted(dizin.glob("*.tar.gz"))))


def paketleri_imzala(ssl, kok, paketler):
    """Gerçek doğrulama betiği yalnız geçici dizindeki test anahtarına güvenir."""
    gizli = kok / "test.pem"
    subprocess.run([ssl, "genpkey", "-algorithm", "ED25519", "-out", gizli], check=True, timeout=10)
    acik = subprocess.check_output([ssl, "pkey", "-in", gizli, "-pubout", "-outform", "DER"], timeout=10)[-32:]
    kimlik = "sha256:" + OZET(acik)
    (kok / "docs/yayinci-anahtari-v1.txt").write_text(f"kimlik {kimlik}\nacik {acik.hex()}\n", encoding="ascii")
    for paket in paketler:
        veri = (paket / "SHA256SUMS").read_bytes()
        girdi = kok / "test-verisi"
        girdi.write_bytes(b"zee-surum-v1\0" + veri)
        imza = subprocess.check_output([ssl, "pkeyutl", "-sign", "-inkey", gizli, "-rawin", "-in", girdi], timeout=10)
        belge = dict(sema="zee-surum-imza-v1", dosya="SHA256SUMS", sha256=OZET(veri),
                     acik_anahtar=acik.hex(), anahtar_kimligi=kimlik, ed25519=imza.hex())
        (paket / "SHA256SUMS.zee-imza").write_bytes(json.dumps(belge, indent=2).encode())
    gizli.unlink()


def sistem_raporu(ad, paket, arsiv, kume, ssl):
    # Yalnız işletim sistemi ve kurulu programlar sentetik. Arşiv ve imza doğrulamaları çalışır.
    profil, hedef, _ = ARAC["P29"]["HEDEFLER"][ad]
    surum = {LINUX: "Ubuntu 24.04 / Linux 6.8.0-1 / glibc 2.39", MAC: "15.8.3", WIN: "10.0.19045.1"}[ad]
    sonuc = dict(program="Dünyaya merhaba\n", lsp_cli_ayni_derleme=True, didOpen="A001",
                 derleme=dict(schema="zee-build-v1", version=ETIKET[1:], source_sha=TEST_SHA,
                              source_date="2025-01-01", channel="stable", dirty=False))
    if ad == WIN:
        sonuc.update(kaynak_salt_okunur=True, kurulu_salt_okunur_degil=True)

    def calistir(komut, *args, **kwargs):
        if komut[0] == "/usr/bin/xattr":
            return b""
        if komut[0] != ssl:
            raise AssertionError("beklenmeyen cihaz işlemi")
        return CIHAZ["run"](komut, *args, **kwargs)

    with patch.dict(CIHAZ["test_device"].__globals__, device=Mock(return_value=(hedef, surum)),
                    install_test=Mock(return_value=sonuc), run=calistir):
        return CIHAZ["test_device"](paket, TEST_SHA, ssl, profile=profil, kume_path=kume, archive=arsiv)


class Kabul(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        ornek = ORNEK["Yayin"]()
        ornek.setUp()
        cls.addClassCleanup(ornek.doCleanups)
        dizin = ornek.kok.parent
        cls.temel = dizin / "kabul"
        cls.temel.mkdir()
        cls.betik = dizin / "scripts"
        for yol in (cls.betik, dizin / "docs", dizin / "compiler", cls.temel / "yayin"):
            yol.mkdir()
        (dizin / "compiler/Cargo.toml").write_text(f'[package]\nversion = "{ETIKET[1:]}"\n', encoding="ascii")
        shutil.copyfile(TESTLER.parent / "imza-dogrula.sh", cls.betik / "imza-dogrula.sh")
        for islev in (ARAC["imzalar"], ARAC["P29"]["imza_bilgisi"], CIHAZ["KABUL"]["imza_bilgisi"]):
            cevre = patch.dict(islev.__globals__, SCRIPTS=cls.betik)
            cevre.start()
            cls.addClassCleanup(cevre.stop)

        cls.bag = dict(sema="zee-yayin-kumesi-1", sha=TEST_SHA, tree=AGAC, etiket=ETIKET,
                       run_id="55", run_attempt="1", rc_sha256=RC)
        ssl = Path(os.environ.get("ZEE_OPENSSL") or shutil.which("openssl") or "")
        for ad, hedef in ARAC["KUME"]["HEDEFLER"].items():
            paket = ornek.kok / f"surum-{TEST_SHA}-{ad}"
            ornek.yaz(paket, hedef, ETIKET[1:])
            yol = paket / "provenance.intoto.json"
            veri = json.loads(yol.read_bytes())
            veri["predicate"]["buildDefinition"]["externalParameters"]["sourceDateEpoch"] = 1735689600
            yol.write_bytes(KODLA(veri))
        ornek.kok.rename(cls.temel / "indirilen")
        ornek.prova.rename(cls.temel / "tatbikat")
        for yol in (cls.temel / "tatbikat").glob("*/calisma-ortami.json"):
            veri = json.loads(yol.read_bytes())
            veri["prova"]["derleme"]["source_date"] = "2025-01-01"
            yol.write_bytes(KODLA(veri))
        paketler = {ad: ARAC["hedef"](cls.temel, cls.bag, ad) for ad in ARAC["PLATFORMLAR"]}
        paketleri_imzala(ssl, dizin, paketler.values())
        yayin = cls.temel / "yayin"
        for ad, paket in paketler.items():
            arsivle(paket, yayin / f"zee-{ETIKET}-{ad}.tar.gz")
        listele(yayin)
        # Geçici anahtarın çıktısı resmî yayın kanıtı olarak günlüğe düşmesin.
        with patch("subprocess.run", new=partial(subprocess.run, capture_output=True)):
            cls.kume = ARAC["paket_bagi"](cls.temel, cls.bag)
        kume = cls.temel / "kume.json"
        kume.write_bytes(KODLA(cls.kume))
        cls.kume_sha = OZET(kume.read_bytes())
        cls.raporlar = {ad: sistem_raporu(ad, paket, yayin / f"zee-{ETIKET}-{ad}.tar.gz", kume, ssl)
                        for ad, paket in paketler.items()}

    def setUp(self):
        gecici = tempfile.TemporaryDirectory()
        self.addCleanup(gecici.cleanup)
        self.kok = Path(gecici.name).resolve() / "kabul"
        shutil.copytree(self.temel, self.kok)
        self.rapor = self.kok.parent / "teslim/raporlar.json"
        self.rapor.parent.mkdir()
        self.rapor.write_bytes(KODLA(self.raporlar))
        self.depo = DEPO["Depo"]()
        with patch.dict(os.environ, GITHUB_ACTIONS=""):
            KORUMA["denetle"](self.depo, True)  # Yalnız bellekteki Depo örneği.
        self.depo.yazma.clear()
        self.addCleanup(self.assertEqual, self.depo.yazma, [])
        self.an = datetime.now(timezone.utc).replace(microsecond=0)
        self.onay = dict(environments=[dict(id=self.depo.ortam["id"], name=KORUMA["ORTAM"], can_admins_bypass=False)],
                         state="approved", user=SAHIP, comment=self.yorum())
        ortak = dict(head_branch=ETIKET, head_sha=TEST_SHA, actor=SAHIP, triggering_actor=SAHIP,
                     repository={"full_name": KORUMA["DEPO"]})
        self.uretim = dict(ortak, path=".github/workflows/surum-adayi.yml", event="push", id=55,
                           run_attempt=1, status="waiting", conclusion=None)
        self.teslim = dict(ortak, path=".github/workflows/p29-teslim.yml", event="workflow_dispatch",
                           id=66, run_attempt=1, status="completed", conclusion="success")
        self.yanitlar = {"/actions/runs/55/approvals": [self.onay], "/actions/runs/55": self.uretim,
                         "/actions/runs/66": self.teslim, f"/commits/{ETIKET}": {"sha": TEST_SHA}}
        def zip_kaydi(run, ad, kimlik, ozet, fark):
            kaynak = dict(id=run, repository_id=1425133154, head_repository_id=1425133154,
                          head_sha=TEST_SHA, head_branch=ETIKET)
            bas = self.an - timedelta(minutes=fark)
            kayit = dict(id=kimlik, name=ad, digest="sha256:" + ozet, workflow_run=kaynak, size_in_bytes=100,
                         created_at=bas.strftime("%Y-%m-%dT%H:%M:%SZ"), expired=False,
                         expires_at=(bas + timedelta(days=90)).strftime("%Y-%m-%dT%H:%M:%SZ"))
            self.yanitlar[f"/actions/runs/{run}/artifacts?per_page=100"] = dict(total_count=1, artifacts=[kayit])

        zip_kaydi(55, "kabul-55-1", 100, "4"*64, 60)
        zip_kaydi(66, "p29-66", 101, "5"*64, 0)
        ortam = dict(id=30, name="zee-koruma", can_admins_bypass=False)
        self.etiket_izni = dict(environments=[ortam], state="approved", user=SAHIP,
                               comment=f"ETIKET 55 {ETIKET} {TEST_SHA} {RC}")
        self.yanitlar["/environments/zee-koruma"] = ortam
        self.yanitlar["/actions/runs/55/approvals"].append(self.etiket_izni)
        self.yanitlar["/immutable-releases"] = {"enabled": True}
        self.env = dict(GITHUB_REF_NAME=ETIKET, GITHUB_REF="refs/tags/" + ETIKET, GITHUB_SHA=TEST_SHA,
                        GITHUB_REPOSITORY=KORUMA["DEPO"], GITHUB_ACTOR_ID=str(SAHIP["id"]),
                        GITHUB_ACTOR=SAHIP["login"], GITHUB_TRIGGERING_ACTOR=SAHIP["login"],
                        GITHUB_RUN_ID="66", GITHUB_RUN_ATTEMPT="1", GITHUB_EVENT_NAME="workflow_dispatch",
                        GITHUB_STEP_SUMMARY=str(self.kok.parent / "ozet"), URETIM="55", DENEME="1", KABUL_ID="100", KABUL_SHA="4"*64,
                        RAPORLAR=self.rapor.read_text("ascii"), RUNNER_TEMP=str(self.kok.parent))
        self.imzalar = []
        calistir = subprocess.run

        def yalniz_imza(komut, **kwargs):
            self.assertEqual(komut[:2], ["bash", self.betik / "imza-dogrula.sh"])
            self.imzalar.append(komut[2].name)
            return calistir(komut, capture_output=True, **kwargs)

        for gecis in (patch("subprocess.run", yalniz_imza), patch.dict(ARAC["YETKI"], git=Mock(return_value=AGAC))):
            gecis.start()
            self.addCleanup(gecis.stop)

    def api(self, yol):
        if yol in self.yanitlar:
            return deepcopy(self.yanitlar[yol])
        return self.depo(yol)

    def izin_kaydi(self, yorum=None):
        return ARAC["OMUR"]["izin_kaydi"](dict(sahip_id=SAHIP["id"], ortam_id=30,
                                               yorum=yorum or f"ETIKET 55 {ETIKET} {TEST_SHA} {RC}"))

    def yorum(self):
        return (f"YAYIN 1 {self.an:%Y-%m-%dT%H:%M:%SZ} {TEST_SHA} {self.kume_sha} 100 "
                f"{'4'*64} P29 66 101 {'5'*64} {OZET(self.rapor.read_bytes())}")

    def son(self):
        ARAC["korumalari_denetle"](self.api)
        return ARAC["son"](self.kok, self.bag, self.kume_sha, self.env, api=self.api)

    def test_teslim_ve_son_ayni_baytlar_ile_uc_imzayi_yeniden_denetler(self):
        def dosyalar():
            return {p: OZET(p.read_bytes()) for p in self.kok.rglob("*") if p.is_file()}

        once = dosyalar()
        self.rapor.unlink()
        ARAC["teslim"](self.kok, self.env, api=self.api)
        (self.kok.parent / "raporlar.json").rename(self.rapor)
        self.assertEqual(self.rapor.read_bytes(), KODLA(self.raporlar))
        self.son()
        self.assertEqual(self.imzalar, [f"surum-{TEST_SHA}-{ad}" for ad in ARAC["PLATFORMLAR"]] * 2)
        self.assertEqual(dosyalar(), once)

    def test_eksik_p29_veya_ayni_rapor_baska_sistemde(self):
        for ad in ARAC["PLATFORMLAR"]:
            eksik = dict(self.raporlar)
            eksik.pop(ad)
            for veri in [eksik, {**eksik, ad: next(iter(eksik.values()))}]:
                self.rapor.write_bytes(KODLA(veri))
                self.onay["comment"] = self.yorum()
                with self.subTest(ad=ad), self.assertRaisesRegex(ValueError, "P29"):
                    self.son()
        self.rapor.unlink()
        with self.assertRaisesRegex(ValueError, "P29"):
            self.son()

    def test_rapor_sonradan_degismis_veya_kume_ile_uyusmuyor(self):
        degisen = deepcopy(self.raporlar)
        degisen[WIN]["kume"]["run_attempt"] = "2"
        self.rapor.write_bytes(KODLA(degisen))
        with self.assertRaisesRegex(ValueError, "onay özeti"):
            self.son()
        self.onay["comment"] = self.yorum()
        with self.assertRaisesRegex(ValueError, "P29"):
            self.son()

    def test_eksik_ve_farkli_ortam_veya_sahip_onayi(self):
        for yanit in ([], [self.onay] * 2,
                      [{**self.onay, "environments": [dict(id=self.depo.ortam["id"], name=KORUMA["ORTAM"])]}],
                      [{**self.onay, "environments": [{**self.onay["environments"][0], "can_admins_bypass": True}]}], [{**self.onay, "state": "rejected"}],
                      [{**self.onay, "environments": [dict(id=99, name=KORUMA["ORTAM"])]}],
                      [{**self.onay, "user": {**SAHIP, "id": 99}}],
                      [{**self.onay, "comment": self.yorum().replace(self.kume_sha, "a" * 64)}],
                      [{**self.onay, "comment": f"ON-SURUM {self.kume_sha}"}]):
            with patch.dict(self.yanitlar, {"/actions/runs/55/approvals": yanit}), self.assertRaises(ValueError):
                self.son()
        self.assertFalse(self.imzalar)

    def test_korumalar_okunamazsa_yayin_yok(self):
        for engel in (KORUMA["ORTAM_YOLU"], "/rulesets/1", "/immutable-releases", "/actions/runs/55/approvals"):
            def izin_yok(yol):
                if yol == engel:
                    raise KORUMA["Engel"]("HTTP 403")
                return self.api(yol)

            with self.subTest(engel=engel), self.assertRaisesRegex(KORUMA["Engel"], "HTTP 403"):
                ARAC["korumalari_denetle"](izin_yok)
                ARAC["son"](self.kok, self.bag, self.kume_sha, self.env, api=izin_yok)
        del self.depo.ortam["can_admins_bypass"]
        with self.assertRaisesRegex(KORUMA["Engel"], "can_admins_bypass"):
            self.son()
        self.depo.ortam["can_admins_bypass"] = False
        del self.depo.kurallar["1"]["bypass_actors"]
        with self.assertRaisesRegex(KORUMA["Engel"], "bypass_actors"):
            self.son()
        self.assertFalse(self.imzalar)

    def test_uretim_ve_teslim_calismasi_kaynagi_denemesi_sahibi(self):
        for islem in (self.uretim, self.teslim):
            denetle = self.son if islem == self.teslim else lambda: ARAC["teslim"](self.kok, self.env, api=self.api)
            for fark in (dict(id=77), dict(event="schedule"), dict(path=".github/workflows/baska.yml"),
                         dict(head_sha="8" * 40), dict(head_branch="v1.0.1"), dict(run_attempt=3),
                         dict(actor={**SAHIP, "id": 99}), dict(triggering_actor={**SAHIP, "id": 99})):
                with self.subTest(islem=islem["id"], fark=fark), patch.dict(islem, fark), self.assertRaises(ValueError):
                    denetle()
        for deneme in (2, 3, True):
            with patch.dict(self.uretim, run_attempt=deneme), self.assertRaises(ValueError):
                self.son()
        self.assertFalse((self.kok.parent / "raporlar.json").exists())

    def test_kume_kaynak_agac_etiket_calisma_deneme_ve_rc_baglari(self):
        for alan, fark in (("sha", "9"*40), ("tree", "a"*40), ("etiket", "v1.0.1"),
                           ("run_id", "88"), ("run_attempt", "2"), ("rc_sha256", "4"*64)):
            with self.subTest(alan=alan), self.assertRaises(ValueError):
                ARAC["kume_denetle"](self.kok, {**self.bag, alan: fark}, self.kume_sha)
        eksik = dict(self.bag)
        del eksik["rc_sha256"]
        with self.assertRaises(ValueError):
            ARAC["kume_denetle"](self.kok, eksik, self.kume_sha)
        with patch.dict(self.yanitlar[f"/commits/{ETIKET}"], sha="0"*40), self.assertRaisesRegex(ValueError, "etiket"):
            self.son()

    def test_rc_kabul_reddi_sonraki_asamalari_durdurur(self):
        with patch.dict(ARAC["YETKI"], kaynak_denetle=Mock(side_effect=ValueError("RC kabulü eksik"))):
            for komut in ("on", "muhur", "onay", "once", "hazirla", "son", "tamamla"):
                with self.subTest(komut=komut), self.assertRaisesRegex(ValueError, "RC kabulü eksik"):
                    ARAC["main"](komut, self.env)
        self.assertFalse(self.imzalar)

    def akis(self):
        # Üç arşiv ve imza gerçekten denetlenir. API ve etiket olayı yalnız test belleğindedir.
        depo = ISLEM["Depo"]()
        cevre = dict(self.env, GITHUB_EVENT_NAME="push", GITHUB_RUN_ID="55", GITHUB_ACTIONS="true",
                     GITHUB_REPOSITORY_ID="1425133154", GH_TOKEN="deneme", ON_RC=RC,
                     KUME_SHA=self.kume_sha, URETIM_DENEME="1", ZEE_RC_ACIK_ANAHTAR="test",
                     ETIKET_IZNI=self.izin_kaydi(),
                     GITHUB_OUTPUT=str(self.kok.parent / "cikti"))
        yerel = dict(sha=TEST_SHA, tree=AGAC, clean=True)
        beyan = dict(master_sha256="7"*64, manifest_sha256="8"*64, imzaci={"islem": "etkinlestir"})
        for arac in (
            patch.dict(ARAC["main"].__globals__, API=self.api),
            patch.dict(ARAC["YETKI"], kaynak_denetle=Mock(return_value=(yerel, RC)),
                       etiket_beyani=Mock(return_value=beyan)),
            patch.dict(KORUMA, koruma_okuyucusu=Mock(return_value=self.api)),
            patch.dict(ARAC["ISLEM"]["yayinla"].__globals__, http=depo,
                       etiket_denetle=Mock(), build_opener=Mock(side_effect=AssertionError("ağ yasak"))),
            patch.dict(os.environ, cevre),
        ):
            arac.start()
            self.addCleanup(arac.stop)

        def adim(komut):
            cikti = Path(cevre["GITHUB_OUTPUT"])
            cikti.write_bytes(b"")
            ARAC["main"](komut, cevre)
            sonuc = dict(s.split("=", 1) for s in cikti.read_text().splitlines())
            if komut in ("once", "son"):
                cevre.update(KONTROL_ZAMANI=sonuc["zaman"], KONTROL=sonuc["kontrol"])
            if komut == "hazirla":
                cevre["TASLAK"] = sonuc["taslak"]
            return sonuc

        return depo, cevre, adim

    def test_etiket_izni_baska_rc_kaynak_veya_calisma_icin_gecmez(self):
        depo, cevre, adim = self.akis()
        for fark in ({"state": "rejected"}, {"user": {**SAHIP, "id": 7}},
                     {"comment": self.etiket_izni["comment"].replace(RC, "0"*64)},
                     {"comment": self.etiket_izni["comment"].replace(TEST_SHA, "9"*40)},
                     {"comment": self.etiket_izni["comment"].replace("ETIKET 55", "ETIKET 56")}):
            with patch.dict(self.etiket_izni, fark), self.assertRaises(ValueError):
                adim("onay")
        self.assertFalse(depo.yazma)

    def test_yinelenen_uretimde_on_kapali_ve_muhur_gecmisi_denetler(self):
        depo, cevre, adim = self.akis()
        cevre["GITHUB_RUN_ATTEMPT"] = "2"
        with self.assertRaisesRegex(ValueError, "yetkisi yinelenemez"):
            adim("on")
        isler = [dict(name=ad, run_id=55, status="completed", head_sha=TEST_SHA, head_branch=ETIKET, conclusion=sonuc)
                 for ad, sonuc in (("uretim", "failure"), ("paketle", "skipped"), ("yayinla", "skipped"))]
        self.yanitlar["/actions/runs/55/attempts/1/jobs?per_page=100"] = dict(total_count=3, jobs=isler)
        (self.kok / "kume.json").unlink()
        with self.assertRaisesRegex(ValueError, "başarısız üretim"):
            adim("muhur")
        self.assertFalse((self.kok / "kume.json").exists())
        isler[0]["conclusion"] = "cancelled"
        # GitHub yinelenen denemede önceki denemenin ortam onaylarını göstermez (K-521).
        self.yanitlar["/actions/runs/55/approvals"].remove(self.etiket_izni)
        for kayit in (None, "", self.izin_kaydi(f"ETIKET 56 {ETIKET} {TEST_SHA} {RC}"),
                      self.izin_kaydi().replace("30", "31")):
            with patch.dict(cevre, ETIKET_IZNI=kayit or ""), self.assertRaises(ValueError):
                adim("muhur")
        self.assertFalse((self.kok / "kume.json").exists())
        sonuc = adim("muhur")
        kume = json.loads((self.kok / "kume.json").read_bytes())
        self.assertEqual(kume, dict(self.kume, run_attempt="2"))
        self.assertEqual(sonuc["kume"], OZET(KODLA(kume)))
        self.assertFalse(depo.yazma)

    def test_ilk_denemede_onay_kaydi_bos_olamaz(self):
        """Boş onay geçmişi yalnız yinelenen üretimde olağandır; ilk denemede ret."""
        _, cevre, adim = self.akis()
        self.yanitlar["/actions/runs/55/approvals"].remove(self.etiket_izni)
        for komut in ("muhur", "onay"):
            with self.subTest(komut=komut), self.assertRaisesRegex(ValueError, "koruma izni"):
                adim(komut)
        self.yanitlar["/actions/runs/55/approvals"].append(self.etiket_izni)
        with patch.dict(cevre, ETIKET_IZNI=self.izin_kaydi().replace("ETIKET 55", "ETIKET 56")), \
                self.assertRaisesRegex(ValueError, "izni kaydı"):
            adim("onay")

    def test_kabulden_makbuza_ayni_onay_ve_ayni_baytlar(self):
        depo, cevre, adim = self.akis()
        self.assertEqual(adim("onay"), {"teslim": "66", "rapor_id": "101"})
        adim("once")
        adim("hazirla")
        self.assertTrue(depo.yayin["draft"])
        self.assertFalse(any(y == "PATCH" for y, _ in depo.yazma))
        ozet = Path(cevre["GITHUB_STEP_SUMMARY"])
        self.assertIn("görünürlük doğrulanmadı", ozet.read_text())
        self.assertIn(json.loads(cevre["TASLAK"])["makbuz_sha256"], ozet.read_text())
        adim("son")
        adim("tamamla")
        self.assertFalse(depo.yayin["draft"])
        self.assertEqual(sum(y == "PATCH" for y, _ in depo.yazma), 1)
        taslak = json.loads(cevre["TASLAK"])
        varlik = {v["name"]: depo.veri[v["id"]] for v in depo.varliklar}
        for yol in (self.kok / "yayin").iterdir():
            self.assertEqual(varlik[yol.name], yol.read_bytes())
        makbuz = varlik[taslak["makbuz"]]
        self.assertEqual(OZET(makbuz), taslak["makbuz_sha256"])
        self.assertEqual(json.loads(makbuz)["onaylar"][0]["yorum"], self.onay["comment"])

    def test_asama_kaydi_tekrar_kullanilamaz_ve_son_karar_geri_cekilebilir(self):
        depo, cevre, adim = self.akis()
        adim("once")
        with patch.dict(cevre, KONTROL_ZAMANI="1"), self.assertRaises(ValueError):
            adim("hazirla")
        with patch.dict(cevre, ZEE_KORUMA_TOKEN="test"), self.assertRaises(ValueError):
            adim("hazirla")
        self.assertFalse(depo.yazma)
        adim("hazirla")
        with self.assertRaises(ValueError):
            adim("tamamla")
        with patch.dict(self.yanitlar["/immutable-releases"], enabled=False), self.assertRaises(KORUMA["Engel"]):
            adim("son")
        adim("son")
        with patch.dict(cevre, TASLAK="{}"), self.assertRaises(ValueError):
            adim("tamamla")
        self.onay["state"] = "rejected"
        with self.assertRaises(ValueError):
            adim("tamamla")
        self.assertTrue(depo.yayin["draft"])
        self.assertFalse(any(y == "PATCH" for y, _ in depo.yazma))

    def test_yanlis_paket_ozeti_veya_baska_kume(self):
        yeni = deepcopy(self.kume)
        yeni["paketler"][MAC] = "7" * 64
        ham = KODLA(yeni)
        (self.kok / "kume.json").write_bytes(ham)
        with self.assertRaisesRegex(ValueError, "küme özeti"):
            self.son()
        with self.assertRaisesRegex(ValueError, "paketler"):
            ARAC["kume_denetle"](self.kok, self.bag, OZET(ham))

    def test_arsiv_dis_ozet_yenilense_bile_ayni_baytlari_ister(self):
        yayin = self.kok / "yayin"
        yol = yayin / f"zee-{ETIKET}-{WIN}.tar.gz"
        ham = bytearray(yol.read_bytes())
        ham[4] ^= 1  # gzip zaman damgası değişir. İçerik ve imza aynıdır.
        yol.write_bytes(ham)
        with self.assertRaisesRegex(ValueError, r"ZEE-PAKETLERI\.sha256"):
            self.son()
        listele(yayin)
        with self.assertRaisesRegex(ValueError, "paketler"):
            self.son()

    def test_gecersiz_imza_gercek_imza_aracinda_reddedilir(self):
        yol = ARAC["hedef"](self.kok, self.bag, LINUX) / "SHA256SUMS.zee-imza"
        veri = json.loads(yol.read_bytes())
        veri["ed25519"] = "0" * 128
        yol.write_bytes(json.dumps(veri, indent=2).encode())
        with self.assertRaises(subprocess.CalledProcessError):
            self.son()
        self.assertEqual(len(self.imzalar), 1)

    def test_son_asamada_sbom_ve_provenance_yeniden_denetlenir(self):
        paket = ARAC["hedef"](self.kok, self.bag, LINUX)
        for ad in ("sbom.spdx.json", "provenance.intoto.json"):
            yol = paket / ad
            once = yol.read_bytes()
            veri = json.loads(once)
            if ad == "sbom.spdx.json":
                veri["@graph"][0]["software_packageVersion"] = "1.0.1"
            else:
                veri["predicate"]["buildDefinition"]["externalParameters"]["gitCommit"] = "9" * 40
            yol.write_bytes(KODLA(veri))
            with self.subTest(ad=ad), self.assertRaisesRegex(ValueError, "SBOM|provenance"):
                self.son()
            yol.write_bytes(once)
        self.assertFalse(self.imzalar)


if __name__ == "__main__":
    unittest.main()
