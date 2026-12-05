#!/usr/bin/env python3
"""K-432 (RFC-0048) ölçümü: aynı DATA gövdesinin kabul süresi, eski saf Zee
çözücü (ürün c729a6d'den birebir) ile yerleşik bellek içi çözüm.

Kullanım (depo kökünden):
    cd compiler && cargo build --release --locked
    python3 dogfood/urun-h/govde-cozumu/olc.py compiler/target/release/dil

`dil` süreci systemd soket etkinleştirmesi gibi fd 3'te 127.0.0.1:47525
dinleyicisini devralır (K-376); istemci DATA bloğunu gönderip `250` yanıtına
kadar geçen süreyi ölçer ve yanıttaki UTF-8 bayt sayısı + SHA-256'yı
beklenenle karşılaştırır. Gövdeler üretimdeki ölçümlerin boylarındadır:
176 KB ve 531 KB quoted-printable, 458 KB base64 Türkçe HTML.
"""

import base64
import hashlib
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

KOK = Path(__file__).resolve().parent
ADRES = ("127.0.0.1", 47525)
PARAGRAF = (
    "<p>Değerli müşterimiz, şubemizdeki işlemlerinizi güvenle sürdürebilmeniz "
    "için ödeme çizelgenizi güncelledik; ağır yük taşıyan özgün gümüş çiçekli "
    "çekmeceler İğdır ve Çorum şubelerinde.</p>\n"
)


def html(hedef_bayt: int, kodla) -> tuple[str, bytes]:
    """Kodlanmış boyu hedefe en yakın Türkçe HTML ve DATA bloğu."""
    adet = 1
    while True:
        metin = "<html><body>\n" + PARAGRAF * adet + "</body></html>\n"
        blok = kodla(metin)
        if len(blok) >= hedef_bayt:
            return metin, blok
        adet = max(adet + 1, int(adet * hedef_bayt / len(blok)))


def qp(metin: str) -> bytes:
    cikti, sutun = bytearray(), 0
    for b in metin.encode():
        if b == 0x0A:
            cikti += b"\r\n"
            sutun = 0
            continue
        parca = bytes([b]) if (b == 0x20 or 0x21 <= b <= 0x7E) and b != 0x3D else b"=%02X" % b
        if sutun + len(parca) > 75:
            cikti += b"=\r\n"
            sutun = 0
        cikti += parca
        sutun += len(parca)
    return bytes(cikti)


def b64(metin: str) -> bytes:
    kod = base64.b64encode(metin.encode())
    return b"".join(kod[i : i + 76] + b"\r\n" for i in range(0, len(kod), 76))


def data_blogu(govde: bytes) -> bytes:
    blok = bytearray()
    for satir in govde.splitlines(keepends=True):
        if satir.startswith(b"."):
            blok += b"."
        blok += satir
    if not blok.endswith(b"\r\n"):
        blok += b"\r\n"
    return bytes(blok) + b".\r\n"


def baslat(dil: str) -> subprocess.Popen:
    dinleyici = socket.socket()
    dinleyici.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    dinleyici.bind(ADRES)
    dinleyici.listen(16)
    fd = dinleyici.fileno()

    def devret():
        os.dup2(fd, 3)

    ortam = {k: v for k, v in os.environ.items() if k != "NOTIFY_SOCKET"}
    surec = subprocess.Popen(
        [
            "/bin/sh",
            "-c",
            'LISTEN_PID=$$ LISTEN_FDS=1 LISTEN_FDNAMES=smtp_v4 exec "$0" "$@"',
            dil,
            "çalıştır",
            str(KOK),
        ],
        cwd=KOK,
        env=ortam,
        pass_fds=(fd,),
        preexec_fn=devret,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    dinleyici.close()
    return surec


def satir(akis) -> str:
    return akis.readline().decode().rstrip("\r\n")


def olc(komut: str, metin: str, govde: bytes) -> tuple[float, bool]:
    with socket.create_connection(ADRES, timeout=900) as baglanti:
        akis = baglanti.makefile("rb")
        assert satir(akis).startswith("220"), komut
        baglanti.sendall(komut.encode() + b"\r\n")
        assert satir(akis).startswith("354"), komut
        bas = time.monotonic()
        baglanti.sendall(data_blogu(govde))
        yanit = satir(akis)
        sure = time.monotonic() - bas
        beklenen = f"250 {len(metin.encode())} {hashlib.sha256(metin.encode()).hexdigest()}"
        baglanti.sendall(b"QUIT\r\n")
        satir(akis)
    return sure, yanit == beklenen


def main() -> int:
    dil = sys.argv[1] if len(sys.argv) > 1 else "dil"
    if os.sep in dil:
        dil = str(Path(dil).resolve())
    durumlar = [
        ("QP", 176 * 1024, qp),
        ("QP", 531 * 1024, qp),
        ("B64", 458 * 1024, b64),
    ]
    surec = baslat(dil)
    try:
        time.sleep(1)
        print("kodlama\tkodlanmış_bayt\tçözülen_bayt\teski_sn\tyeni_sn\thızlanma\teşit")
        for ad, hedef, kodla in durumlar:
            metin, govde = html(hedef, kodla)
            eski, eski_dogru = olc("ESKI" + ad, metin, govde)
            yeni, yeni_dogru = olc("YENI" + ad, metin, govde)
            print(
                f"{ad}\t{len(govde)}\t{len(metin.encode())}\t{eski:.2f}\t{yeni:.3f}"
                f"\t{eski / yeni:.0f}x\t{eski_dogru and yeni_dogru}"
            )
    finally:
        surec.terminate()
        _, hata = surec.communicate(timeout=60)
        if hata.strip():
            sys.stderr.write(hata.decode(errors="replace")[-2000:])
    return 0


if __name__ == "__main__":
    sys.exit(main())
