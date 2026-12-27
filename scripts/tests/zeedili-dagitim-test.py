#!/usr/bin/env python3
"""zeedili.com dağıtım betikleri: olumlu/olumsuz, hermetik sınamalar.

`scripts/dagit.sh` ve `deploy/sunucu-kur.sh` sahte ssh/systemctl/sudo/curl/id
komutlarıyla geçici dizinlerde koşar; hiçbir sunucuya bağlanmaz, root istemez.
Sınanan sözleşme: ikili drop-in ExecStart'tan okunur, sabit /opt yolu yoktur,
eksik önkoşul açık iletiyle düşer, --kuru hiçbir şey değiştirmez, yedekten
sonraki her hata içeriği yedekten geri yükler.
"""
import getpass
import hashlib
import base64
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SITE = ROOT / "dogfood/zeedili-com"
DAGIT = SITE / "scripts/dagit.sh"
KUR = SITE / "deploy/sunucu-kur.sh"
DEPLOY = SITE / "deploy"
UZAK = SITE / "scripts/uzak-klasor.sh"
BAYRAKLAR = ("çalıştır --web-proxy https://zeedili.com --web-worker-port 8126 "
             "--web-isci-sayisi 4 --web-systemd-soketi {site}")
JSON_LD = '{"@type":"SoftwareApplication","softwareVersion":"9.9.9"}'


def yaz(yol, metin, calistir=False):
    yol.parent.mkdir(parents=True, exist_ok=True)
    yol.write_text(metin, encoding="utf-8")
    if calistir:
        yol.chmod(yol.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


class Ortam:
    """Sahte sunucu: drop-in, site kökü, yedek kökü ve stub komutlar."""

    def __init__(self, kok, root=True, denetle_basarili=True, canli=True):
        self.kok = Path(kok)
        self.kok.mkdir(parents=True, exist_ok=True)
        self.bin = self.kok / "bin"
        self.gunluk = self.kok / "komutlar.log"
        self.site = self.kok / "srv/zeedili"
        self.yedek = self.kok / "yedek"
        self.kaynak = self.kok / "release"
        self.dropin = self.kok / "etc/zeedili.service.d/dil.conf"
        self.nginx = self.kok / "etc/nginx/zeedili.com"
        self.dil = self.kok / "usr/local/lib/zee/dil-abc1234"
        self.gunluk.write_text("", encoding="utf-8")
        g = self.gunluk
        yaz(self.dil, f"""#!/usr/bin/env bash
echo "dil $*" >>'{g}'
[[ "$1" == denetle ]] && exit {0 if denetle_basarili else 3}
exit 0
""", True)
        self.bayraklar = BAYRAKLAR.format(site=self.site)
        yaz(self.dropin, f"[Service]\nExecStart=\nExecStart={self.dil} {self.bayraklar}\n")
        # Canlı içerik + işçi durumu
        yaz(self.site / "proje.dil", "eski\n")
        yaz(self.site / "eski.txt", "eski\n")
        yaz(self.site / ".zee/durum", "canli-durum\n")
        # Aktarılmış sürüm
        yaz(self.kaynak / "proje.dil", "yeni surum\n")
        yaz(self.kaynak / "static/site.css", "body{}\n")
        sayfa = f"<html><script type='application/ld+json'>{JSON_LD}</script></html>"
        stublar = {
            "id": """if [[ "${1:-}" == -u ]]; then echo %s; else exit 0; fi""" % (0 if root else 1000),
            "chown": f"""echo "chown $*" >>'{g}'""",
            "sudo": f"""echo "sudo $*" >>'{g}'
[[ "$1" == -u ]] && shift 2
exec "$@\"""",
            "systemctl": f"""echo "systemctl $*" >>'{g}'
case "$1" in
  show) cat "$ZEE_TEST_EXEC" ;;
  is-active) exit 0 ;;
  *) exit 0 ;;
esac""",
            "curl": f"""echo "curl ${{@: -1}}" >>'{g}'
[[ "{'1' if canli else '0'}" == 1 ]] || exit 7
case "${{@: -1}}" in
  */canli) exit 0 ;;
  */) printf '%s' "{sayfa.replace('"', '\\"')}" ;;
esac""",
            "nginx": f"""echo "nginx $*" >>'{g}'""",
        }
        for ad, govde in stublar.items():
            yaz(self.bin / ad, "#!/usr/bin/env bash\n" + govde + "\n", True)
        self.exec_dosyasi = self.kok / "exec.txt"
        self.exec_yaz(f"{{ path={self.dil} ; argv[]={self.dil} {self.bayraklar} ; }}")

    def exec_yaz(self, metin):
        self.exec_dosyasi.write_text(metin + "\n", encoding="utf-8")

    def env(self, **ek):
        e = dict(os.environ)
        e.update({
            "PATH": f"{self.bin}:{os.environ['PATH']}",
            "ZEE_SITE_KULLANICI": getpass.getuser(),
            "ZEE_DIL_DROPIN": str(self.dropin),
            "ZEE_YEDEK_KOKU": str(self.yedek),
            "ZEE_NGINX_HEDEF": str(self.nginx),
            "ZEE_HAZIRLIK_DENEME": "2",
            "ZEE_TEST_EXEC": str(self.exec_dosyasi),
        })
        e.update(ek)
        return e

    def kur(self, *arg, **ek):
        return subprocess.run(["bash", str(KUR), *arg], env=self.env(**ek),
                              capture_output=True, text=True, timeout=60)

    def komutlar(self):
        return self.gunluk.read_text(encoding="utf-8")


ZAMAN = "20261207T101500Z"


class SunucuKur(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def ortam(self, **kw):
        return Ortam(self.tmp.name, **kw)

    def test_kaynakta_sabit_opt_yolu_yok(self):
        for yol in [*DEPLOY.iterdir(), DAGIT, SITE / "scripts/yayina-al.sh"]:
            metin = yol.read_text(encoding="utf-8")
            self.assertNotIn("/opt/zee", metin, yol)

    def test_kuru_ikiliyi_dropinden_okur_ve_hicbir_sey_degistirmez(self):
        o = self.ortam(root=False)
        r = o.kur("--kuru", "--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn(f"dil ikilisi (drop-in {o.dropin}): {o.dil}", r.stdout)
        self.assertIn(f"{o.dil} denetle {o.site}", r.stdout)
        self.assertFalse(o.yedek.exists())
        self.assertEqual((o.site / "proje.dil").read_text(), "eski\n")
        self.assertNotIn("restart", o.komutlar())
        self.assertNotIn("chown", o.komutlar())

    def test_kuru_aktarilmamis_kaynakta_bilgi_verir(self):
        o = self.ortam(root=False)
        r = o.kur("--kuru", str(o.kok / "yok"))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("kaynak henüz aktarılmadı", r.stdout)

    def test_root_olmadan_gercek_kosu_reddedilir(self):
        o = self.ortam(root=False)
        r = o.kur(str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("root yetkisiyle", r.stderr)

    def test_dropin_yoksa_acik_hata(self):
        o = self.ortam()
        o.dropin.unlink()
        r = o.kur("--kuru", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("dil drop-in'i okunamıyor", r.stderr)

    def test_dropin_ikilisi_calistirilamazsa_acik_hata(self):
        o = self.ortam()
        o.dil.unlink()
        r = o.kur("--kuru", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("dil ikilisi yok ya da çalıştırılamaz", r.stderr)

    def test_dropin_execstart_bos_ise_acik_hata(self):
        o = self.ortam()
        o.dropin.write_text("[Service]\nExecStart=\n", encoding="utf-8")
        r = o.kur("--kuru", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("boş olmayan ExecStart yok", r.stderr)

    def test_site_koku_dropin_execstartindan_okunur(self):
        o = self.ortam()
        r = o.kur("--site-koku")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(r.stdout.strip(), str(o.site))
        r = o.kur("--kuru", str(o.kaynak))
        self.assertIn(f"site kökü: {o.site}", r.stdout)

    def test_dropin_site_koku_tasimiyorsa_acik_hata(self):
        o = self.ortam()
        o.dropin.write_text(f"[Service]\nExecStart={o.dil} çalıştır --web-worker-port 8126\n",
                            encoding="utf-8")
        r = o.kur("--kuru", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("site kökü belirlenemedi", r.stderr)

    def test_site_koku_ortamla_ezilebilir(self):
        o = self.ortam()
        baska = o.kok / "baska-kok"
        baska.mkdir()
        r = o.kur("--site-koku", ZEE_SITE_KOKU=str(baska))
        self.assertEqual(r.stdout.strip(), str(baska))

    def test_site_koku_yoksa_acik_hata(self):
        o = self.ortam()
        shutil.rmtree(o.site)
        r = o.kur("--kuru", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("site kökü yok", r.stderr)

    def test_etkin_execstart_dropin_ikilisini_tasimiyorsa_red(self):
        o = self.ortam()
        o.exec_yaz(f"{{ path=/eski/dil ; argv[]=/eski/dil {o.bayraklar} ; }}")
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("daemon-reload", r.stderr)
        self.assertFalse(o.yedek.exists())

    def test_k343_bayragi_eksikse_hicbir_sey_degismeden_red(self):
        o = self.ortam()
        o.exec_yaz(f"{{ path={o.dil} ; argv[]={o.dil} çalıştır --web-worker-port 8126 ; }}")
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("--web-isci-sayisi", r.stderr)
        self.assertFalse(o.yedek.exists())
        self.assertEqual((o.site / "proje.dil").read_text(), "eski\n")

    def test_kaynak_dizini_verilmezse_hicbir_sey_degismeden_red(self):
        o = self.ortam()
        r = o.kur("--zaman", ZAMAN)
        self.assertEqual(r.returncode, 1)
        self.assertIn("kaynak dizini yok", r.stderr)
        self.assertFalse(o.yedek.exists())

    def test_gecersiz_zaman_reddedilir(self):
        o = self.ortam()
        r = o.kur("--kuru", "--zaman", "../x", str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("zaman biçimi", r.stderr)

    def test_basarili_dagitim_yedekler_tasir_denetler_yeniden_baslatir(self):
        o = self.ortam()
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 0, r.stderr + r.stdout + o.komutlar())
        yedek = o.yedek / f"zeedili-icerik-{ZAMAN}"
        self.assertEqual((yedek / "proje.dil").read_text(), "eski\n")
        self.assertFalse((yedek / ".zee").exists())
        self.assertEqual((o.site / "proje.dil").read_text(), "yeni surum\n")
        self.assertFalse((o.site / "eski.txt").exists())
        self.assertEqual((o.site / ".zee/durum").read_text(), "canli-durum\n")
        k = o.komutlar()
        self.assertIn(f"sudo -u {getpass.getuser()} {o.dil} denetle {o.site}", k)
        self.assertIn(f"dil denetle {o.site}", k)
        self.assertLess(k.index("denetle"), k.index("systemctl restart zeedili.service"))
        self.assertNotIn("/.zee", "".join(l for l in k.splitlines() if l.startswith("chown")))
        self.assertIn("Nginx sitesi yok", r.stdout)

    def test_nginx_csp_hashi_calisan_sayfadan_yenilenir(self):
        o = self.ortam()
        eski = "'sha256-ESKIhashESKIhash='"
        yaz(o.nginx, f'add_header X "script-src \'self\' {eski}; style-src \'self\'";\n# elle\n')
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 0, r.stderr + r.stdout)
        beklenen = "sha256-" + base64.b64encode(hashlib.sha256(JSON_LD.encode()).digest()).decode()
        metin = o.nginx.read_text()
        self.assertIn(f"'{beklenen}'", metin)
        self.assertNotIn(eski, metin)
        self.assertIn("# elle", metin)
        self.assertIn("nginx -t", o.komutlar())
        self.assertIn("systemctl reload nginx", o.komutlar())

    def test_denetle_duserse_yedege_donulur(self):
        o = self.ortam(denetle_basarili=False)
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("dil denetle başarısız", r.stderr)
        self.assertIn("Geri alındı", r.stdout)
        self.assertEqual((o.site / "proje.dil").read_text(), "eski\n")
        self.assertEqual((o.site / "eski.txt").read_text(), "eski\n")
        self.assertEqual((o.site / ".zee/durum").read_text(), "canli-durum\n")

    def test_hazirlik_duserse_yedege_donulur_ve_acik_hata(self):
        o = self.ortam(canli=False)
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("hazır olmadı", r.stderr)
        self.assertEqual((o.site / "proje.dil").read_text(), "eski\n")

    def test_ayni_yedek_zamani_ikinci_kez_kullanilamaz(self):
        o = self.ortam()
        self.assertEqual(o.kur("--zaman", ZAMAN, str(o.kaynak)).returncode, 0)
        r = o.kur("--zaman", ZAMAN, str(o.kaynak))
        self.assertEqual(r.returncode, 1)
        self.assertIn("yedek zaten var", r.stderr)

    def test_geri_al_yedegi_geri_yukler(self):
        o = self.ortam()
        self.assertEqual(o.kur("--zaman", ZAMAN, str(o.kaynak)).returncode, 0)
        r = o.kur("--geri-al", ZAMAN)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual((o.site / "proje.dil").read_text(), "eski\n")
        self.assertEqual((o.site / ".zee/durum").read_text(), "canli-durum\n")

    def test_geri_al_yedek_yoksa_acik_hata(self):
        o = self.ortam()
        r = o.kur("--geri-al", ZAMAN)
        self.assertEqual(r.returncode, 1)
        self.assertIn("yedek yok", r.stderr)


class Dagit(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.o = Ortam(Path(self.tmp.name) / "sunucu", root=False)
        g = self.o.gunluk
        self.yerel = Path(self.tmp.name) / "yerel"
        # ssh: komutu yerelde koşar (salt okur --kuru için); rsync ve yerel
        # kapı araçları yalnız günlüğe yazar.
        yaz(self.yerel / "ssh", f"""#!/usr/bin/env bash
echo "ssh $*" >>'{g}'
shift
exec bash -c "$1"
""", True)
        for ad in ("rsync", "dig", "node", "xmllint"):
            yaz(self.yerel / ad, f"#!/usr/bin/env bash\necho \"{ad} $*\" >>'{g}'\n", True)
        yaz(self.yerel / "dil", "#!/usr/bin/env bash\nexit 0\n", True)

    def dagit(self, *arg, **ek):
        env = self.o.env(**ek)
        env["PATH"] = f"{self.yerel}:{env['PATH']}"
        env.setdefault("DIL_BIN", str(self.yerel / "dil"))
        env.pop("ZEE_SUNUCU", None)
        env.update({k: v for k, v in ek.items()})
        return subprocess.run(["bash", str(DAGIT), *arg], env=env,
                              capture_output=True, text=True, timeout=60)

    def test_host_yoksa_acik_hata(self):
        r = self.dagit("--kuru")
        self.assertEqual(r.returncode, 1)
        self.assertIn("hedef host yok", r.stderr)

    def test_bilinmeyen_secenek_reddedilir(self):
        r = self.dagit("--zorla", "ornek-host")
        self.assertEqual(r.returncode, 1)
        self.assertIn("bilinmeyen seçenek", r.stderr)

    def test_dil_ikilisi_yoksa_acik_hata(self):
        r = self.dagit("--kuru", "ornek-host", DIL_BIN=str(self.yerel / "yok"))
        self.assertEqual(r.returncode, 1)
        self.assertIn("dil ikilisi yok", r.stderr)

    def test_kuru_arguman_hostla_sunucu_onkosullarini_okur_aktarmaz(self):
        r = self.dagit("--kuru", "ornek-host")
        self.assertEqual(r.returncode, 0, r.stderr + r.stdout)
        self.assertIn("ornek-host:<yeni-klasör>/", r.stdout)
        self.assertNotIn("mktemp", self.o.komutlar())
        self.assertIn(f"dil ikilisi (drop-in {self.o.dropin}): {self.o.dil}", r.stdout)
        self.assertIn("hiçbir şey değiştirilmedi", r.stdout)
        k = self.o.komutlar()
        self.assertIn("ssh ornek-host bash -s -- --kuru", k)
        self.assertNotIn("rsync", k)
        self.assertNotIn("restart", k)
        self.assertFalse(self.o.yedek.exists())

    def test_kuru_ortam_degiskeni_hostu(self):
        r = self.dagit("--kuru", ZEE_SUNUCU="baska-host")
        self.assertEqual(r.returncode, 0, r.stderr + r.stdout)
        self.assertIn("ssh baska-host", self.o.komutlar())

    def test_kuru_sunucu_onkosulu_dusunce_acik_hata(self):
        self.o.dropin.unlink()
        r = self.dagit("--kuru", "ornek-host")
        self.assertEqual(r.returncode, 1)
        self.assertIn("dil drop-in'i okunamıyor", r.stderr)
        self.assertIn("sunucu önkoşulları sağlanmıyor", r.stderr)


class UzakKlasor(unittest.TestCase):
    """Aktarım klasörü: tahmin edilemez, yalnız sahibine açık, sonunda silinir."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.kok = Path(self.tmp.name).resolve()
        self.ev = self.kok / "ev"
        self.ev.mkdir()
        self.gunluk = self.kok / "ssh.log"
        yaz(self.kok / "bin/ssh", f"""#!/usr/bin/env bash
echo "$*" >>'{self.gunluk}'
shift
[[ -n "${{SAHTE_YOL:-}}" && "$1" == *mktemp* ]] && {{ printf '%s\\n' "$SAHTE_YOL"; exit 0; }}
HOME='{self.ev}' exec bash -c "$1"
""", True)

    def kos(self, govde, **ek):
        env = dict(os.environ, PATH=f"{self.kok / 'bin'}:{os.environ['PATH']}", **ek)
        return subprocess.run(["bash", "-c", f"set -euo pipefail\nsource '{UZAK}'\n{govde}"],
                              env=env, capture_output=True, text=True, timeout=60)

    def test_klasor_yalniz_sahibine_acik_ve_her_kosuda_farkli(self):
        r = self.kos('uzak_klasor_ac h; echo "$UZAK_KOK"; uzak_klasor_ac h; echo "$UZAK_KOK"')
        self.assertEqual(r.returncode, 0, r.stderr)
        yollar = [Path(y) for y in r.stdout.split()]
        self.assertEqual(len(set(yollar)), 2)
        for yol in yollar:
            self.assertEqual(yol.parent, self.ev)
            self.assertEqual(stat.S_IMODE(yol.stat().st_mode), 0o700)

    def test_kosu_dusse_de_klasor_silinir_ve_cikis_kodu_korunur(self):
        for kod in (0, 3):
            r = self.kos(f'uzak_klasor_ac h; trap uzak_klasor_sil EXIT\n'
                         f'touch "$UZAK_KOK/betik"; exit {kod}')
            self.assertEqual(r.returncode, kod, r.stderr)
            self.assertEqual(list(self.ev.iterdir()), [])

    def test_beklenmeyen_yol_kabul_edilmez_ve_silinmez(self):
        for yol in ("/", "/tmp/zeedili-release", "", "/ev/../.zeedili-aktarim.AAAAAAAA",
                    "/ev/.zeedili-aktarim.A'; id '"):
            with self.subTest(yol=yol):
                self.gunluk.write_text("", encoding="utf-8")
                r = self.kos("trap uzak_klasor_sil EXIT; uzak_klasor_ac h", SAHTE_YOL=yol or " ")
                self.assertNotEqual(r.returncode, 0)
                self.assertNotIn("rm -rf", self.gunluk.read_text(encoding="utf-8"))

    def test_iki_betik_de_ortak_klasoru_kullanir_ve_tmp_yolu_yok(self):
        for betik in (DAGIT, SITE / "scripts/yayina-al.sh"):
            metin = betik.read_text(encoding="utf-8")
            self.assertLess(metin.index("uzak_klasor_ac "), metin.index("trap uzak_klasor_sil EXIT"))
            self.assertLess(metin.index("trap uzak_klasor_sil EXIT"), metin.index("\nrsync -az"))
        for yol in [*DEPLOY.iterdir(), *(SITE / "scripts").glob("*.sh"), SITE / "README.md"]:
            self.assertNotIn("/tmp/zeedili", yol.read_text(encoding="utf-8"), yol)


class Statik(unittest.TestCase):
    def test_shellcheck(self):
        if shutil.which("shellcheck") is None:
            self.skipTest("shellcheck yok")
        betikler = sorted(map(str, [*DEPLOY.glob("*.sh"), DAGIT, UZAK, SITE / "scripts/yayina-al.sh"]))
        r = subprocess.run(["shellcheck", *betikler], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_bash_sozdizimi(self):
        for betik in [*DEPLOY.glob("*.sh"), *(SITE / "scripts").glob("*.sh")]:
            r = subprocess.run(["bash", "-n", str(betik)], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, f"{betik}: {r.stderr}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
