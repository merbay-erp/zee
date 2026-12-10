#!/usr/bin/env python3
"""K-441 yamalı bağımlılık denetimi: ağsız biçim/sürüm testleri; `--ag` ile
gerçek cargo-deny'nin uyarılı üst sürümü reddettiği olumsuz kontrol."""
import importlib.util
import pathlib
import sys
import tempfile
import unittest

KOK = pathlib.Path(__file__).resolve().parents[2]
ozellik = importlib.util.spec_from_file_location('yama', KOK / 'scripts/yamali-bagimlilik-denetle.py')
Y = importlib.util.module_from_spec(ozellik)
ozellik.loader.exec_module(Y)
AG = '--ag' in sys.argv
INDEKS = '\n'.join('{"vers":"%s","yanked":%s}' % k for k in [
    ('0.6.9', 'false'), ('0.6.13', 'false'), ('0.6.14', 'true'), ('0.7.0-rc.1', 'false')])


class Yama(unittest.TestCase):
    def test_depo_kayitlari_gecerli_ve_incelenmis(self):
        yama = Y.yamalar(KOK)
        incelenen = {k[0] for k in Y.satirlar(KOK / Y.INCELEMELER,
                                             '# zee-yamali-bagimlilik-incelemeleri-1', 5)}
        self.assertEqual(incelenen, set(yama))

    def test_son_surum_sayisal_geri_cekilmemis_ve_kararli(self):
        self.assertEqual(Y.son_surum(INDEKS), '0.6.13')

    def test_incelenmemis_ust_surum_bildirilir(self):
        yeni = INDEKS + '\n{"vers":"99.0.0","yanked":false}'
        self.assertEqual(len(Y.ust_surum_denetle(KOK, Y.yamalar(KOK), lambda _: yeni)), 1)

    def test_bozuk_yama_kaydi_reddedilir(self):
        with tempfile.TemporaryDirectory() as gecici:
            dosya = pathlib.Path(gecici) / Y.YAMALAR
            dosya.parent.mkdir(parents=True)
            for metin in ('', '# baska\n', '# zee-local-dependency-patches-2\n',
                          '# zee-local-dependency-patches-2\nkotu"ad\t1\t1\t1\t1.0.0\t1\t1\t1\n'):
                dosya.write_text(metin)
                with self.assertRaises(ValueError):
                    Y.yamalar(pathlib.Path(gecici))

    @unittest.skipUnless(AG, 'ağ ister: --ag')
    def test_uyarili_ust_surum_gercek_cargo_deny_ile_reddedilir(self):
        self.assertFalse(Y.advisory_denetle({'postgres-protocol': '0.6.11'}))


if __name__ == '__main__':
    unittest.main(argv=[a for a in sys.argv if a != '--ag'])
