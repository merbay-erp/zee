#!/usr/bin/env python3
"""K-481. K-174 penceresini rc.5'e ulaşan Git geçmişinden doğrula."""

from datetime import datetime, timedelta, timezone
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import subprocess
import sys

DEPO = Path(__file__).resolve().parents[1]
K232 = "280d4dafbd9ba6030850189f6adb3d11ea46cfc8"
SON = "f63914f0aca4c5df25472eb9aa75fdd97ea0ed4c"
K333 = "cd0a51ca2f317bb558062ffb52e1cb1b898450ae"
SONRAKI_BIRLESME = "691b1d48dc6781a5fcbf95b153cc9da5b49d83a8"
RC5 = "3fe51d56b6f2f1deda571fe2d45a457c6a1ca090"
KAYIT = "docs/v1-syntax-freeze-v1.tsv"
YUZEY = "compiler/tests/fixtures/dil-yuzeyi-v1.tsv"
PENCERE_OZETI = "b007f7d62ddb0806f9accda3128f496642e48c82584e96798d0ebbf17084837c"
ISTANBUL = timezone(timedelta(hours=3))  # 2026 Ekim ve Kasım
BASLANGIC = datetime(2026, 10, 14, 15, 55, 8, tzinfo=ISTANBUL)
BITIS = BASLANGIC + timedelta(weeks=4)


def git(*komut, girdi=None):
    return subprocess.run(
        ["git", "--no-replace-objects", *komut], cwd=DEPO, input=girdi,
        stdout=subprocess.PIPE, check=True,
    ).stdout


def aralik(secenek, sonraki, adet):
    # --since/--until dal kesebilir. Bütün çizgeyi okuyup 11 Kasım gününün
    # sonuna kadar olan kayıtları Git committer zamanına göre seç.
    cikti = git("rev-list", "--timestamp", "--reverse", secenek, f"{K232}^..{RC5}")
    zamanlar = {}
    for satir in cikti.decode("ascii").splitlines():
        saniye, sha = satir.split()
        zamanlar[sha] = datetime.fromtimestamp(int(saniye), ISTANBUL)
    if zamanlar.get(K232) != BASLANGIC or min(zamanlar.values()) != BASLANGIC:
        raise ValueError("K-232 başlangıcı doğrulanamadı")
    ic = [sha for sha, an in zamanlar.items() if an.date() <= BITIS.date()]
    dis = [sha for sha, an in zamanlar.items() if an.date() > BITIS.date()]
    if len(ic) != adet or ic[0] != K232 or ic[-1] != SON:
        raise ValueError(f"{secenek} gözlem aralığı eksik veya farklı")
    if not dis or min(dis, key=zamanlar.get) != sonraki:
        raise ValueError(f"{secenek} pencere sonrası sınırı doğrulanamadı")
    if git("rev-parse", sonraki + "^1").decode().strip() != SON:
        raise ValueError(f"{sonraki} ilk ebeveyni pencerenin son kaydı olmalı")
    return ic


def belgeler(kimlikler):
    # Tek işlemde, çalışma ağacına yazmadan iki dosyanın her sürümünü al.
    yollar = [f"{sha}:{ad}" for sha in kimlikler for ad in (KAYIT, YUZEY)]
    girdi = "".join(yol + "\n" for yol in yollar).encode("ascii")
    akis = BytesIO(git("cat-file", "--batch", girdi=girdi))
    for yol in yollar:
        baslik = akis.readline().split()
        if len(baslik) != 3 or baslik[1] != b"blob":
            raise ValueError(f"{yol} dosyası okunamadı")
        boyut = int(baslik[2])
        icerik = akis.read(boyut)
        if len(icerik) != boyut or akis.read(1) != b"\n":
            raise ValueError(f"{yol} eksik Git çıktısı")
        yield icerik


def dogrula(sha, kayit, yuzey, beklenen):
    # uyumluluk_testi.rs ile aynı satır sırası ve LF sonlandırması.
    secili = ("kalip\t", "kosul\t", "komut\t")
    satirlar = yuzey.decode().replace("\r\n", "\n").split("\n")
    ozet = sha256(b"".join(
        satir.encode() + b"\n" for satir in satirlar if satir.startswith(secili)
    )).hexdigest()
    if ozet != beklenen:
        raise ValueError(f"{sha} kalıp/koşul/komut özeti farklı ({ozet})")
    alanlar = [s for s in kayit.decode().splitlines() if s and not s.startswith("#")]
    if alanlar != [
        "karar\tK-174", f"baslangic\t{BASLANGIC.date()}", f"bitis\t{BITIS.date()}",
        f"yuzey_fixture\t{YUZEY}", "dondurulmus_yuzeyler\tkalip,kosul,komut",
        f"dondurulmus_sha256\t{ozet}",
    ]:
        raise ValueError(f"{sha} K-174 gözlem kaydı farklı")


def denetle():
    ana = aralik("--first-parent", SONRAKI_BIRLESME, 111)
    tumu = aralik("--ancestry-path", K333, 135)
    if not set(ana).issubset(tumu):
        raise ValueError("ana hattın tümü gözlem aralığında olmalı")
    ozetler = dict.fromkeys(tumu, PENCERE_OZETI)
    # K-333 ile rc.5 kapsam dışıdır. İkisini ayrı özetleriyle doğrula.
    ozetler[K333] = "0134139c7934ec2ba0200a95e01f971b1a1e28ad72e976b1c46599d2dec86d86"
    ozetler[RC5] = "f4f1798536ba8594fcf4ded3524e6be0f52b88a3b0e5a83e07b83bd377338ef7"
    akis = belgeler(ozetler)
    for sha, beklenen in ozetler.items():
        dogrula(sha, next(akis), next(akis), beklenen)
    return (
        f"P28 {BASLANGIC.date()}–{BITIS.date()} geçti. "
        f"Ana hat {len(ana)}, dallar dahil {len(tumu)}. SHA-256 {PENCERE_OZETI}\n"
        f"rc.5 pencere sonrasında değişti. SHA-256 {ozetler[RC5]}. "
        "Bu yüzey için dört haftalık gözlem kanıtlanmadı."
    )


if __name__ == "__main__":
    try:
        print(denetle())
    except (OSError, ValueError, subprocess.CalledProcessError) as hata:
        sys.exit(f"P28 doğrulanamadı. Tam Git geçmişini ve kayıtları denetleyin. {hata}")
