#!/usr/bin/env python3
"""K-538 (AUD-027): test koşusundan önce ortam güvenlik önkoşulunu ölçer.

Önkoşul karşılanmıyorsa testlerin düşmesi ürün hatası değildir; bu araç
durumu ayrı sınıflandırır ve çıkış kodu 3 ile durur. Hiçbir ayarı değiştirmez.
Karar, derleyicinin `guvenlik/veri_koku.rs::koruma_karari` kuralının aynısıdır.
"""

import argparse
import errno
import json
import os
import sys

SEMA = "zee-ortam-onkosulu-1"
UYUMSUZ_CIKIS = 3


def sert_bag_korumasi(proc_koku):
    yol = os.path.join(proc_koku, "sys", "fs", "protected_hardlinks")
    kayit = {"ad": "fs.protected_hardlinks", "yol": yol}
    try:
        with open(yol, "rb") as dosya:
            ham = dosya.read(64)
    except OSError as hata:
        if hata.errno in (errno.EACCES, errno.EPERM):
            return dict(kayit, durum="bilinmiyor", deger=None,
                        aciklama="okuma izni yok; ürün tek-bağ kipinde çalışır")
        if hata.errno in (errno.ENOENT, errno.ENOTDIR):
            return dict(kayit, durum="saglanmadi", deger=None,
                        aciklama="/proc bağlı değil; veri kökü reddedilir")
        return dict(kayit, durum="saglanmadi", deger=None,
                    aciklama=f"okunamadı ({hata.strerror})")
    deger = ham.decode("ascii", "replace").strip()
    if deger == "0":
        return dict(kayit, durum="saglanmadi", deger=deger,
                    aciklama="çekirdek koruması kapalı; veri kökü reddedilir")
    return dict(kayit, durum="saglandi", deger=deger, aciklama="çekirdek koruması açık")


def olc(platform, proc_koku):
    if platform.startswith("linux"):
        denetimler = [sert_bag_korumasi(proc_koku)]
    else:
        denetimler = [{"ad": "fs.protected_hardlinks", "yol": None, "durum": "uygulanmaz",
                       "deger": None, "aciklama": "yalnız Linux önkoşulu"}]
    uyumsuz = any(d["durum"] == "saglanmadi" for d in denetimler)
    return {"schema": SEMA, "platform": platform, "denetimler": denetimler,
            "sonuc": "uyumsuz" if uyumsuz else "uygun"}


def main():
    ayristirici = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ayristirici.add_argument("--proc", default="/proc", help="proc dosya sistemi kökü")
    ayristirici.add_argument("--platform", default=sys.platform, help="sys.platform değeri")
    ayristirici.add_argument("--rapor", help="JSON raporun yazılacağı yeni dosya")
    secenekler = ayristirici.parse_args()
    # Çıktı Türkçe taşır; Windows'un varsayılan kod sayfasına bırakılmaz.
    for akis in (sys.stdout, sys.stderr):
        akis.reconfigure(encoding="utf-8", newline="\n")
    rapor = olc(secenekler.platform, secenekler.proc)
    metin = json.dumps(rapor, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    if secenekler.rapor:
        with open(secenekler.rapor, "x", encoding="utf-8", newline="\n") as dosya:
            dosya.write(metin)
    sys.stdout.write(metin)
    if rapor["sonuc"] == "uyumsuz":
        for denetim in rapor["denetimler"]:
            if denetim["durum"] == "saglanmadi":
                print(f"ORTAM UYUMSUZLUĞU (ürün hatası değil): {denetim['ad']}: "
                      f"{denetim['aciklama']}.", file=sys.stderr)
        print("Bu ortamda test sonucu kabul sayılmaz; desteklenen bir Linux ortamında "
              "yeniden koş. Çekirdek ayarını gevşetme ve testleri atlama.", file=sys.stderr)
        return UYUMSUZ_CIKIS
    return 0


if __name__ == "__main__":
    sys.exit(main())
