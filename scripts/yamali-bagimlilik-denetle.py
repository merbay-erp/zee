#!/usr/bin/env python3
"""K-441: depo içi yamalı crate'lerin üst kaynak güvenlik ve sürüm denetimi.

cargo-deny, `path` kaynaklı crate'i RustSec ile eşleştirmez. Bu betik her yamalı
crate'in dayandığı üst sürümü crates.io bağımlılığı olan geçici bir projeye yazar
ve aynı cargo-deny'yi onun üzerinde koşar.

  --advisory    üst sürümün RustSec uyarısı varsa çıkış 1 (her güvenlik kapısı)
  --ust-surum   incelenmemiş yeni üst sürüm varsa çıkış 1 (günlük zamanlı koşu)
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.request

KOK = pathlib.Path(__file__).resolve().parent.parent
YAMALAR = 'compiler/third_party/patches-v2.tsv'
INCELEMELER = 'docs/yamali-bagimlilik-incelemeleri-v1.tsv'
AD = re.compile(r'[a-z0-9][a-z0-9_-]{3,63}')
SURUM = re.compile(r'\d+\.\d+\.\d+')


def satirlar(yol, baslik, alan):
    metin = yol.read_text(encoding='utf-8').splitlines()
    if not metin or metin[0] != baslik:
        raise ValueError(f'{yol.name}: beklenen biçim {baslik}')
    kayitlar = [s.split('\t') for s in metin[1:] if s and not s.startswith('#')]
    if any(len(k) != alan for k in kayitlar):
        raise ValueError(f'{yol.name}: her satır {alan} alan taşımalı')
    return kayitlar


def yamalar(kok):
    sonuc = {}
    for k in satirlar(kok / YAMALAR, '# zee-local-dependency-patches-2', 8):
        if not AD.fullmatch(k[0]) or not SURUM.fullmatch(k[4]) or k[0] in sonuc:
            raise ValueError(f'{YAMALAR}: geçersiz ya da yinelenen kayıt {k[0]!r}')
        sonuc[k[0]] = k[4]
    if not sonuc:
        raise ValueError(f'{YAMALAR}: kayıt yok')
    return sonuc


def advisory_denetle(yama):
    with tempfile.TemporaryDirectory(prefix='zee-yama-') as gecici:
        proje = pathlib.Path(gecici)
        (proje / 'src').mkdir()
        (proje / 'src/lib.rs').write_text('')
        (proje / 'deny.toml').write_text('[advisories]\nignore = []\n')
        (proje / 'Cargo.toml').write_text(
            '[package]\nname = "zee-yama-denetimi"\nversion = "0.0.0"\nedition = "2021"\n'
            'publish = false\n\n[dependencies]\n'
            + ''.join(f'{ad} = "={surum}"\n' for ad, surum in sorted(yama.items())))
        subprocess.run(['cargo', 'generate-lockfile', '--quiet'], cwd=proje, check=True)
        return subprocess.run(['cargo', 'deny', '--locked', 'check', '-D', 'warnings',
                               'advisories'], cwd=proje).returncode == 0


def yol(ad):
    return f'{ad[:2]}/{ad[2:4]}/{ad}'


def son_surum(indeks):
    surumler = [k['vers'] for k in map(json.loads, indeks.splitlines())
                if not k['yanked'] and SURUM.fullmatch(k['vers'])]
    return max(surumler, key=lambda s: tuple(map(int, s.split('.'))))


def indeks_oku(ad):
    with urllib.request.urlopen(f'https://index.crates.io/{yol(ad)}', timeout=30) as yanit:
        return yanit.read(4 * 1024 * 1024).decode()


def ust_surum_denetle(kok, yama, oku=indeks_oku):
    incelenen = {k[0]: k[1] for k in satirlar(
        kok / INCELEMELER, '# zee-yamali-bagimlilik-incelemeleri-1', 5)}
    eksik = []
    for ad in sorted(yama):
        son = son_surum(oku(ad))
        if incelenen.get(ad) != son:
            eksik.append(f'{ad}: üst sürüm {son}, son incelenen {incelenen.get(ad, "yok")}')
    return eksik


def ana():
    secenek = argparse.ArgumentParser(description=__doc__)
    secenek.add_argument('--advisory', action='store_true')
    secenek.add_argument('--ust-surum', action='store_true')
    secim = secenek.parse_args()
    if not (secim.advisory or secim.ust_surum):
        secenek.error('--advisory ya da --ust-surum gerekli')
    yama = yamalar(KOK)
    if secim.advisory and not advisory_denetle(yama):
        print('Yamalı crate üst sürümünde RustSec uyarısı var; docs/tedarik-zinciri.md '
              '"Yamalı bağımlılık" adımlarını uygula.', file=sys.stderr)
        return 1
    if secim.ust_surum:
        eksik = ust_surum_denetle(KOK, yama)
        if eksik:
            print('İncelenmemiş üst sürüm:', *eksik, f'Karar kaydı: {INCELEMELER}',
                  sep='\n', file=sys.stderr)
            return 1
    print('Yamalı bağımlılıklar temiz: ' + ', '.join(f'{a} {s}' for a, s in sorted(yama.items())))
    return 0


if __name__ == '__main__':
    sys.exit(ana())
