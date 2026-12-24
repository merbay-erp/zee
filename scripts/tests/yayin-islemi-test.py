#!/usr/bin/env python3
"""K-508. Yayın geçişleri ve yanıt kayıpları yalnız bellek içindeki depoda çalışır."""
from copy import deepcopy
from io import BytesIO
import os
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import Mock, patch
from urllib.error import HTTPError

ARAC = runpy.run_path(str(Path(__file__).resolve().parents[1] / "yayin-islemi.py"))
KODLA, OZET, OKU = ARAC["kodla"], ARAC["ozet"], ARAC["oku"]
YAYINLA, DOGRULA = ARAC["yayinla"], ARAC["dogrula"]
SAHIP, BOT = "merbay-erp", dict(login="github-actions[bot]", id=41898282, type="Bot")
ETIKET, SHA, TREE, NESNE = "v0.0.0", "1" * 40, "2" * 40, "3" * 40
ZARF = KODLA({"beyan": {"ci": {}, "manifest_sha256": "e" * 64}})


def raporlar(kume):
    return {ad: dict(kume=deepcopy(kume)) for ad in kume["paketler"]}


def karar(no, kume):
    zaman = f"2026-01-01T10:00:0{no}Z"
    tur = "YAYIN" if no == 1 else "TOPARLA"
    ek = "ON-SURUM" if "-rc." in kume["etiket"] else f"P29 66 80 {'b' * 64} {OZET(KODLA(raporlar(kume)))}"
    yorum = f"{tur} {no} {zaman} {SHA} {OZET(KODLA(kume))} 70 {'a' * 64} {ek}"
    return dict(deneme=no, yorum=yorum, sahip=SAHIP, sahip_id=222360662, ortam_id=88, zaman=zaman)


class Depo:
    def __init__(self):
        self.yayin = None
        self.varliklar = []
        self.veri = {}
        self.yazma = []
        self.kes = None
        self.ek = []
        self.etiket = ETIKET
        self.nesne = NESNE
        self.agac = TREE
        self.zarf = ZARF
        self.gecikme = 0   # yeni taslağın listede görünmediği okuma sayısı
        self.varlik_gecikme = 0   # son yüklenen dosyanın listede görünmediği okuma sayısı
        self.yok = 0     # yeni taslağın kendi adresinde bulunamadığı okuma sayısı
        self.bayat = 0   # görünür kılınan yayının hâlâ taslak göründüğü okuma sayısı
        self.plan = []   # sıradaki doğrudan okumalar: "404" ya da None
        self.ara = 0     # görünür ama henüz değişmez okunmayan yanıt sayısı
        self.bayat_ek = {}   # bayat yanıta karışan yabancı alanlar
        self.yazi_ek = None  # görünür kılma yazısının yanıtına karışan alanlar
        self.sonradan = []  # taslak yazıldıktan sonra listede beliren yabancı kayıtlar

    def __call__(self, yol, yontem="GET", veri=None, *, sinir=None):
        if yontem == "GET":
            if yol == f"/git/ref/tags/{self.etiket}":
                return {"object": dict(type="tag", sha=self.nesne)}
            if yol == f"/git/tags/{NESNE}":
                return dict(tag=self.etiket, object=dict(type="commit", sha=SHA), message=self.zarf)
            if yol == f"/git/commits/{SHA}":
                return dict(sha=SHA, tree=dict(sha=self.agac))
            if yol == "/releases?per_page=100&page=1":
                if self.gecikme > 0 and self.yayin:
                    self.gecikme -= 1
                    return deepcopy(self.ek)
                return deepcopy(([self.yayin] if self.yayin else []) + self.ek)
            if yol == "/releases/33":
                if self.yok > 0 or (self.plan and self.plan.pop(0) == "404"):
                    self.yok = max(self.yok - 1, 0)
                    raise ValueError("GitHub GET başarısız (404)")
                if self.bayat > 0 and not self.yayin["draft"]:
                    self.bayat -= 1
                    return {**deepcopy(self.yayin), "draft": True, "immutable": False,
                            "published_at": None, **self.bayat_ek}
                if self.ara > 0 and not self.yayin["draft"]:
                    self.ara -= 1
                    return dict(deepcopy(self.yayin), immutable=False, published_at=None)
                return deepcopy(self.yayin)
            if yol == "/releases/33/assets?per_page=100&page=1":
                if self.varlik_gecikme > 0 and self.varliklar:
                    self.varlik_gecikme -= 1
                    return deepcopy(self.varliklar[:-1])
                return deepcopy(self.varliklar)
            if yol.startswith("/releases/assets/") and sinir:
                return self.veri[int(yol.split("/")[-1])]
            raise AssertionError(f"beklenmeyen okuma {yol}")
        self.yazma.append((yontem, yol))
        if yontem == "POST" and yol == "/releases":
            assert not self.yayin and veri["draft"] is True
            self.yayin = dict(veri, id=33, author=deepcopy(BOT), published_at=None, immutable=False,
                              upload_url=ARAC["YUKLE"] + "/releases/33/assets{?name,label}")
            yanit = self.yayin
            self.ek = self.ek + self.sonradan
        elif yontem == "POST" and yol.startswith("/releases/33/assets?name="):
            ad = yol.split("=")[-1]
            assert self.yayin["draft"] and ad not in {v["name"] for v in self.varliklar}
            no = len(self.veri) + 100
            yanit = dict(name=ad, id=no, uploader=deepcopy(BOT), size=len(veri), state="uploaded",
                         digest="sha256:" + OZET(veri))
            self.varliklar.append(yanit)
            self.veri[no] = veri
        elif yontem == "PATCH" and yol == "/releases/33":
            assert self.yayin["draft"] and veri == {"draft": False} and len(self.varliklar) >= 5
            self.yayin.update(draft=False, immutable=True, published_at="2026-01-01T10:00:10Z")
            yanit = self.yayin if self.yazi_ek is None else {**self.yayin, **self.yazi_ek}
        else:
            raise AssertionError(f"yasak yazma {yontem} {yol}")
        if self.kes == len(self.yazma):
            raise OSError("yazma yanıtı kayboldu")
        return deepcopy(yanit)


class Islem(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.kok = Path(tmp.name)
        self.dizin = self.kok / "yayin"
        self.dizin.mkdir()
        self.kume = dict(sema="zee-yayin-kumesi-1", sha=SHA, tree=TREE, etiket=ETIKET,
                         run_id="55", run_attempt="1", rc_sha256=OZET(ZARF), paketler={})
        satirlar = []
        for ad in ARAC["ARSIV"]["PLATFORMLAR"]:
            dosya = f"zee-{ETIKET}-{ad}.tar.gz"
            veri = ad.encode()
            (self.dizin / dosya).write_bytes(veri)
            self.kume["paketler"][ad] = OZET(veri)
            satirlar.append(f"{OZET(veri)}  {dosya}\n")
        (self.dizin / "ZEE-PAKETLERI.sha256").write_bytes("".join(satirlar).encode())
        self.kimlik = dict(etiket_nesnesi=NESNE, kabul=dict(id=70, run_id=55, sha256="a" * 64),
                           p29=dict(id=80, run_id=66, sha256="b" * 64, raporlar=raporlar(self.kume),
                                    rapor_sha256=OZET(KODLA(raporlar(self.kume)))),
                           master_sha256="d" * 64, manifest_sha256="e" * 64,
                           rc_acik="ornek", imzaci=dict(islem="etkinlestir"))
        self.kimlik["etiket_izni"] = dict(sahip_id=222360662, ortam_id=77,
                                           yorum=ARAC["OMUR"]["etiket_yorumu"](self.kume))
        self.onaylar = [karar(1, self.kume)]
        self.son = Mock(return_value=None)
        self.depo = Depo()
        self.env = dict(GITHUB_ACTIONS="true", GITHUB_REPOSITORY="merbay-erp/zee",
                        GITHUB_REPOSITORY_ID="1425133154", GITHUB_EVENT_NAME="push",
                        GITHUB_REF=f"refs/tags/{ETIKET}", GITHUB_SHA=SHA, GITHUB_RUN_ID="55",
                        GITHUB_RUN_ATTEMPT="1", GH_TOKEN="ornek")
        self.imza = Mock(return_value=OZET(ZARF))
        for cevre in (patch.dict(os.environ, self.env, clear=True),
                      patch.dict(ARAC["YETKI"], dogrula=self.imza),
                      patch.dict(YAYINLA.__globals__, http=self.depo,
                                 build_opener=Mock(side_effect=AssertionError("ağ yasak")))):
            cevre.start()
            self.addCleanup(cevre.stop)

    def hazirla(self):
        return YAYINLA(self.kok, self.kume, self.kimlik, self.onaylar, None, asama="hazirla")

    def tamamla(self):
        return YAYINLA(self.kok, self.kume, self.kimlik, self.onaylar, self.son, asama="tamamla")

    def tekrar(self):
        self.onaylar.append(karar(len(self.onaylar) + 1, self.kume))
        os.environ["GITHUB_RUN_ATTEMPT"] = str(len(self.onaylar))

    def test_iki_asama_geri_okuma_ve_yazmasiz_tekrar(self):
        sonuc = self.hazirla()
        self.assertTrue(self.depo.yayin["draft"])
        self.assertEqual(6, len(self.depo.yazma))
        with self.assertRaisesRegex(ValueError, "kalıcı yayın"):
            DOGRULA(33, sonuc["makbuz_sha256"])
        self.assertEqual(sonuc, self.tamamla())
        self.son.assert_called_once_with(sonuc)
        makbuz = OKU(self.depo.veri[104])
        self.assertEqual(makbuz["kimlik"], self.kimlik)
        self.assertEqual(makbuz["kume"], self.kume)
        self.assertEqual(len(makbuz["varliklar"]), 4)
        self.assertEqual(sonuc, self.hazirla())
        self.assertEqual(sonuc, self.tamamla())
        with patch.dict(os.environ, {}, clear=True):
            self.assertEqual(sonuc, DOGRULA(33, sonuc["makbuz_sha256"]))
        self.assertEqual(7, len(self.depo.yazma))

    def test_her_post_sonrasi_kesinti_ve_yeni_kararla_surdurme(self):
        for kes in range(1, 7):
            with self.subTest(kes=kes):
                self.depo.__init__()
                self.depo.kes = kes
                self.onaylar = [karar(1, self.kume)]
                os.environ["GITHUB_RUN_ATTEMPT"] = "1"
                with self.assertRaises(OSError):
                    self.hazirla()
                onceki = dict(self.depo.veri)
                with self.assertRaisesRegex(ValueError, "toparlama"):
                    self.hazirla()
                self.assertEqual(kes, len(self.depo.yazma))
                self.tekrar()
                with self.assertRaises(ValueError):
                    self.tamamla()
                sonuc = self.hazirla()
                self.assertEqual("ZEE-MAKBUZ-2.json", sonuc["makbuz"])
                self.assertEqual(sonuc, self.tamamla())
                self.assertEqual(sonuc, DOGRULA(33, sonuc["makbuz_sha256"]))
                for no, veri in onceki.items():
                    self.assertEqual(veri, self.depo.veri[no])
                kayit = OKU(self.depo.veri[max(self.depo.veri)])
                self.assertEqual(self.onaylar, kayit["onaylar"])
                if kes == 6:
                    self.assertEqual(OZET(onceki[104]), kayit["varliklar"]["ZEE-MAKBUZ-1.json"]["sha256"])
                    with self.assertRaises(ValueError):
                        DOGRULA(33, OZET(onceki[104]))

    def test_yeni_taslak_listeye_gec_yansirsa_beklenir(self):
        """K-523: v1.0.4 yayını, taslak listede henüz görünmediği için durdu."""
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.gecikme = 3
            sonuc = self.hazirla()
            self.assertEqual(sonuc["yayin_id"], 33)
            self.assertEqual(uyku.call_count, 3)
            self.assertEqual(self.depo.yazma.count(("POST", "/releases")), 1)

    def test_yuklenen_dosya_listeye_gec_yansirsa_beklenir_yabanci_dosyada_beklenmez(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.varlik_gecikme = 2
            self.assertEqual(self.hazirla()["yayin_id"], 33)
            self.assertEqual(uyku.call_count, 2)
            self.assertEqual(len(self.depo.varliklar), 5)
        self.setUp()
        uyku = Mock()
        yabanci = dict(name="starter.zip", id=900, uploader=deepcopy(BOT), size=1, state="uploaded",
                       digest="sha256:" + "f" * 64)
        ozgun = Depo.__call__

        def araya_gir(depo, yol, yontem="GET", veri=None, *, sinir=None):
            yanit = ozgun(depo, yol, yontem, veri, sinir=sinir)
            if yontem == "POST" and "ZEE-PAKETLERI" in yol:
                depo.varliklar.insert(0, yabanci)
            return yanit

        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)), patch.object(Depo, "__call__", araya_gir):
            with self.assertRaises((ValueError, AssertionError)):
                self.hazirla()
            self.assertEqual(uyku.call_count, 0)
            self.assertFalse(any("MAKBUZ" in yol for _, yol in self.depo.yazma))

    def test_yeni_yazi_kendi_adresine_gec_yansirsa_beklenir(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.yok = 2
            self.assertEqual(self.hazirla()["yayin_id"], 33)
            self.assertEqual(uyku.call_count, 2)
            self.depo.bayat = 3
            self.tamamla()
            self.assertEqual(uyku.call_count, 5)
            self.assertFalse(self.depo.yayin["draft"])
            self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)

    def test_gorunen_okumadan_sonraki_okuma_yine_bulamazsa_beklenir(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.plan = [None, "404", "404"]
            self.assertEqual(self.hazirla()["yayin_id"], 33)
            self.assertEqual(uyku.call_count, 2)
            self.assertEqual(self.depo.yazma.count(("POST", "/releases")), 1)

    def test_gorunur_ama_henuz_degismez_okunmayan_yayin_beklenir(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.hazirla()
            self.depo.bayat, self.depo.ara = 1, 2
            self.tamamla()
            self.assertEqual(uyku.call_count, 3)
            self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)

    def test_yazi_yaniti_eski_durumu_donerse_okumayla_uzlasir(self):
        # K-528: yazı kabul edildi, yanıtı sonucu geç gösteriyor. Yeniden yazılmaz.
        for ek in (dict(immutable=False), dict(immutable=False, published_at=None),
                   dict(draft=True, immutable=False, published_at=None)):
            self.setUp()
            uyku = Mock()
            with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
                self.hazirla()
                self.depo.yazi_ek, self.depo.ara = ek, 2
                sonuc = self.tamamla()
                self.assertEqual(uyku.call_count, 2, ek)
                self.assertTrue(self.depo.yayin["immutable"])
                self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)
                self.tekrar()
                self.assertEqual(sonuc, self.tamamla())
                self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)

    def test_yazi_yaniti_yabanciysa_veya_okuma_uzlasmazsa_durur(self):
        for ek in (dict(id=44), dict(tag_name="v9.9.9"), dict(draft="false"),
                   dict(author=dict(login="yabanci", type="User", id=7))):
            self.setUp()
            uyku = Mock()
            with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
                self.hazirla()
                self.depo.yazi_ek = ek
                with self.assertRaises(ValueError):
                    self.tamamla()
                self.assertEqual(uyku.call_count, 0, ek)
                self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)
        self.setUp()
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.hazirla()
            self.depo.yazi_ek, self.depo.ara = dict(immutable=False), 10 ** 6
            with self.assertRaisesRegex(ValueError, "yayın değişmez değil"):
                self.tamamla()
            self.assertEqual(uyku.call_count, ARAC["LISTE_DENEMESI"] - 1)
            self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)

    def test_bayat_yanit_yabanciysa_beklenmez_ve_sure_dolarsa_durur(self):
        for ek in (dict(tag_name="v9.9.9"), dict(id=44), dict(draft="true"),
                   dict(author=dict(login="yabanci", type="User", id=7))):
            self.setUp()
            uyku = Mock()
            with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
                self.hazirla()
                self.depo.bayat, self.depo.bayat_ek = 10 ** 6, ek
                with self.assertRaises(ValueError):
                    self.tamamla()
                self.assertEqual(uyku.call_count, 0, ek)
        for alan in ("bayat", "ara"):
            self.setUp()
            uyku = Mock()
            with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
                self.hazirla()
                setattr(self.depo, alan, 10 ** 6)
                with self.assertRaisesRegex(ValueError, "yayın"):
                    self.tamamla()
                self.assertEqual(uyku.call_count, ARAC["LISTE_DENEMESI"] - 1)
                self.assertEqual([y for y, _ in self.depo.yazma].count("PATCH"), 1)

    def test_gercek_istemci_404_iletisi_bekleme_kosuluyla_ayni(self):
        """Bekleme koşulu hata iletisine bağlıdır; ileti değişirse bu test kırılır."""
        hata = HTTPError("https://api.github.com/x", 404, "yok", {}, BytesIO(b""))
        ac = Mock(side_effect=hata)
        with patch.dict(YAYINLA.__globals__, http=ARAC["http"],
                        build_opener=Mock(return_value=Mock(open=ac))):
            with self.assertRaises(ValueError) as yakalanan:
                ARAC["http"]("/releases/33")
        self.assertEqual(str(yakalanan.exception), "GitHub GET başarısız (404)")

    def test_kendi_adresinde_sure_dolarsa_veya_baska_hata_gelirse_durur(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.yok = 10 ** 6
            with self.assertRaisesRegex(ValueError, "404"):
                self.hazirla()
            self.assertEqual(uyku.call_count, ARAC["LISTE_DENEMESI"] - 1)
            self.assertEqual(self.depo.yazma, [("POST", "/releases")])
        self.setUp()
        uyku = Mock()
        ozgun = Depo.__call__

        def sunucu_hatasi(depo, yol, yontem="GET", veri=None, *, sinir=None):
            if yontem == "GET" and yol == "/releases/33":
                raise ValueError("GitHub GET başarısız (500)")
            return ozgun(depo, yol, yontem, veri, sinir=sinir)

        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)), patch.object(Depo, "__call__", sunucu_hatasi):
            with self.assertRaisesRegex(ValueError, "500"):
                self.hazirla()
            self.assertEqual(uyku.call_count, 0)

    def test_liste_suresi_dolarsa_veya_yabanci_kayit_gorunurse_durur(self):
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.gecikme = 10 ** 6
            with self.assertRaisesRegex(ValueError, "tekil taslak"):
                self.hazirla()
            self.assertEqual(uyku.call_count, ARAC["LISTE_DENEMESI"] - 1)
            # Yalnız taslak yazıldı; paket ve makbuz yüklenmedi.
            self.assertEqual(self.depo.yazma, [("POST", "/releases")])
        self.setUp()
        uyku = Mock()
        with patch.dict(YAYINLA.__globals__, time=Mock(sleep=uyku)):
            self.depo.gecikme = 10 ** 6
            self.depo.sonradan = [dict(id=44, tag_name=ETIKET)]
            with self.assertRaisesRegex(ValueError, "tekil taslak"):
                self.hazirla()
            self.assertEqual(uyku.call_count, 0)

    def test_taslak_oncesi_kesintiden_sonra_yeni_onay_zorunlu(self):
        self.tekrar()
        self.onaylar[1]["yorum"] = self.onaylar[0]["yorum"]
        with self.assertRaisesRegex(ValueError, "sahip kararı"):
            self.hazirla()
        self.assertFalse(self.depo.yazma)
        self.onaylar[1] = karar(2, self.kume)
        sonuc = self.hazirla()
        self.assertEqual(sonuc["makbuz"], "ZEE-MAKBUZ-2.json")
        self.assertEqual(sonuc, self.tamamla())
        self.assertEqual(sonuc, DOGRULA(33, sonuc["makbuz_sha256"]))

    def test_on_surum_isareti_ve_etiket_nesnesi(self):
        etiket = ETIKET + "-rc.1"
        for yol in self.dizin.glob("*.tar.gz"):
            yol.rename(self.dizin / yol.name.replace(ETIKET, etiket))
        liste = self.dizin / "ZEE-PAKETLERI.sha256"
        liste.write_bytes(liste.read_bytes().replace(ETIKET.encode(), etiket.encode()))
        self.kume["etiket"] = self.depo.etiket = etiket
        os.environ["GITHUB_REF"] = "refs/tags/" + etiket
        self.kimlik["etiket_izni"] = dict(sahip_id=222360662, ortam_id=77,
                                           yorum=ARAC["OMUR"]["etiket_yorumu"](self.kume))
        self.onaylar = [karar(1, self.kume)]
        with self.assertRaisesRegex(ValueError, "ön sürüm"):
            self.hazirla()
        self.kimlik["p29"] = None
        sonuc = self.hazirla()
        self.assertTrue(self.depo.yayin["prerelease"])
        self.depo.yayin["target_commitish"] = "master"
        self.assertEqual(sonuc, self.tamamla())
        self.depo.yayin["prerelease"] = False
        with self.assertRaisesRegex(ValueError, "yayın kimliği"):
            DOGRULA(33, sonuc["makbuz_sha256"])

    def test_patch_yaniti_kayipsa_yeni_yazma_yok(self):
        sonuc = self.hazirla()
        self.depo.kes = 7
        with self.assertRaises(OSError):
            self.tamamla()
        self.assertFalse(self.depo.yayin["draft"])
        self.tekrar()
        self.assertEqual(sonuc, self.hazirla())
        self.assertEqual(sonuc, self.tamamla())
        self.assertEqual(7, len(self.depo.yazma))

    def test_kapi_kapandi_veya_son_anda_taslak_degisti(self):
        self.hazirla()
        self.son.side_effect = ValueError("onay geri çekildi")
        with self.assertRaisesRegex(ValueError, "geri çekildi"):
            self.tamamla()
        self.son.side_effect = lambda sonuc: self.depo.varliklar[0].update(id=99)
        with self.assertRaisesRegex(ValueError, "son denetimde"):
            self.tamamla()
        self.assertTrue(self.depo.yayin["draft"])
        self.assertEqual(6, len(self.depo.yazma))

    def test_yabanci_taslak_cift_kayit_ve_degisen_kabul(self):
        self.hazirla()
        self.tekrar()
        self.depo.ek = [deepcopy(self.depo.yayin)]
        with self.assertRaisesRegex(ValueError, "birden çok"):
            self.hazirla()
        self.depo.ek = []
        for kayit, fark in [
            (self.depo.yayin, dict(author={"id": 1, "login": "baska", "type": "User"})),
            (self.depo.yayin, dict(body="yabancı taslak")),
            (self.depo.yayin, dict(upload_url="https://example.org")),
            (self.depo.yayin, dict(prerelease=True)),
            (self.kimlik["etiket_izni"], dict(yorum="yanlış")),
            (self.kimlik["kabul"], dict(id=71)), (self.kimlik["p29"], dict(sha256="1" * 64)),
            (self.kimlik, dict(master_sha256="0" * 64)), (self.onaylar[0], dict(yorum="değişti")),
        ]:
            with self.subTest(fark=fark), patch.dict(kayit, fark), self.assertRaises(ValueError):
                self.hazirla()
        self.assertEqual(6, len(self.depo.yazma))

    def test_starter_eksik_fazla_yinelenen_ve_ayni_boyutta_farkli_baytlar(self):
        self.hazirla()
        ilk = self.depo.varliklar[0]
        for fark in [dict(state="starter"), dict(digest=""), dict(size=True), dict(name="yabanci"),
                     dict(uploader=dict(BOT, id=1)), dict(digest="sha256:" + "1" * 64)]:
            with self.subTest(fark=fark), patch.dict(ilk, fark), self.assertRaises(ValueError):
                self.tamamla()
        for varliklar in [self.depo.varliklar[:-1], self.depo.varliklar[1:],
                          self.depo.varliklar + [ilk], self.depo.varliklar + [dict(ilk, id=99, name="ek")]]:
            with patch.object(self.depo, "varliklar", varliklar), self.assertRaises(ValueError):
                self.tamamla()
        for no, ham in self.depo.veri.items():
            with patch.dict(self.depo.veri, {no: bytes(len(ham))}), self.assertRaises(ValueError):
                self.tamamla()
        self.son.assert_not_called()
        self.assertEqual(6, len(self.depo.yazma))

    def test_degisen_olay_yerel_paket_ve_uygulama_erisimi(self):
        for fark in [dict(GITHUB_EVENT_NAME="workflow_dispatch"), dict(GITHUB_RUN_ID="66"),
                     dict(GITHUB_RUN_ATTEMPT="2"), dict(GITHUB_REF="refs/heads/master"),
                     dict(ZEE_KORUMA_TOKEN="ornek"), dict(GH_TOKEN="")]:
            with self.subTest(fark=fark), patch.dict(os.environ, fark), self.assertRaises(ValueError):
                self.hazirla()
        with self.assertRaises(ValueError):
            self.tamamla()
        (self.dizin / "ZEE-PAKETLERI.sha256").write_bytes(b"")
        with self.assertRaises(ValueError):
            self.hazirla()
        self.assertFalse(self.depo.yazma)

    def test_salt_okumada_guvenilir_ozet_git_ve_degismezlik_zorunlu(self):
        sonuc = self.hazirla()
        self.tamamla()
        with self.assertRaises(ValueError):
            DOGRULA(33, "0" * 64)
        for alan, deger in [("nesne", "8" * 40), ("zarf", b"{}"), ("agac", "1" * 40)]:
            with patch.object(self.depo, alan, deger), self.assertRaises(ValueError):
                DOGRULA(33, sonuc["makbuz_sha256"])
        with patch.dict(self.depo.yayin, immutable=False), self.assertRaises(ValueError):
            DOGRULA(33, sonuc["makbuz_sha256"])
        self.imza.return_value = "0" * 64
        with self.assertRaisesRegex(ValueError, "RC imzası"):
            DOGRULA(33, sonuc["makbuz_sha256"])
        self.assertEqual(7, len(self.depo.yazma))


class Aktarim(unittest.TestCase):
    def test_http_hatasi_yeniden_denenmez_ve_icerik_yazilmaz(self):
        ac = Mock()
        http = ARAC["http"]
        with patch.dict(http.__globals__, build_opener=Mock(return_value=ac)), \
                patch.dict(os.environ, GITHUB_ACTIONS="true", GH_TOKEN="ornek"):
            for kod in (302, 403, 422, 502):
                ac.open.reset_mock()
                ac.open.side_effect = HTTPError("https://uploads.github.com", kod, "ornek", {}, BytesIO(b"ornek"))
                with self.assertRaisesRegex(ValueError, str(kod)) as hata:
                    http("/releases/33/assets?name=ornek", "POST", b"test")
                self.assertNotIn("ornek", str(hata.exception))
                ac.open.assert_called_once()
                istek = ac.open.call_args.args[0]
                self.assertEqual(istek.host, "uploads.github.com")
                self.assertEqual(istek.data, b"test")

    def test_302_ikili_istekte_yalniz_github_alanina_belirtecsiz(self):
        ac = Mock()
        http = ARAC["http"]
        with patch.dict(http.__globals__, build_opener=Mock(return_value=ac)), \
                patch.dict(os.environ, GITHUB_ACTIONS="true", GH_TOKEN="ornek"):
            for alan in ["release-assets.githubusercontent.com", "example.org"]:
                yanit = BytesIO(b"ok")
                yanit.status = 200
                ac.open.reset_mock()
                ac.open.side_effect = [HTTPError("https://api.github.com", 302, "Found",
                                                 {"Location": "https://" + alan + "/asset"}, None), yanit]
                if alan == "example.org":
                    with self.assertRaises(ValueError):
                        http("/releases/assets/100", sinir=2)
                    ac.open.assert_called_once()
                else:
                    self.assertEqual(http("/releases/assets/100", sinir=2), b"ok")
                    ilk, ikinci = ac.open.call_args_list
                    self.assertEqual(ilk.args[0].get_header("Authorization"), "Bearer ornek")
                    self.assertFalse(ikinci.args[0].has_header("Authorization"))


if __name__ == "__main__":
    unittest.main()
