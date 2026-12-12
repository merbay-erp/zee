#!/usr/bin/env python3
"""K-442: makine okunur Zee dil referansı (`zee-dil-referansi-1`).

Tek doğruluk kaynağı bu dosyalar değildir; referans her zaman editör
açıklamaları, hata kataloğu, golden örnekler, karşı örnekler ve spec
başlıklarından üretilir. Çıktılar:
  docs/zee-dil-referansi.json  araçlar için
  docs/zee-dil-referansi.md    yapay zekâ bağlamına tek parça vermek için

  --yaz      iki dosyayı yeniler
  --denetle  dosyalar kaynakla aynı değilse çıkış 1
"""
import json
import pathlib
import re
import sys

KOK = pathlib.Path(__file__).resolve().parent.parent
JSON_YOLU = 'docs/zee-dil-referansi.json'
MD_YOLU = 'docs/zee-dil-referansi.md'
SEMA = 'zee-dil-referansi-1'

KURALLAR = [
    'Cümlenin türünü son kelimesi belirler: `"Merhaba" yaz`, `yaş 10 olsun`.',
    'Parantez, noktalı virgül ve sembolik işleç yoktur; işlemler kelimeyle yazılır.',
    'Bloklar 4 boşluk girintiyle kurulur; sekme hatadır (S003).',
    'Yorum `#` ile başlar. Metin sabiti çift tırnaktadır.',
    'Ondalık ayırıcı virgüldür: `3,14`. Liste ayracı virgül ve boşluktur: `3, 14 listesi`.',
    'Ad, hâl eki alarak kullanılır: `sayı` için `sayıyı`, `sayının`, `sayıya`. Kök kapsamdaki adla eşleşir.',
    'Türler: TamSayı, Ondalık, Metin, Mantıksal, Tarih, Saat, Süre, Hata, Baytlar ve `yapı` türleri; `T listesi`, `T sözlüğü`, `T seçeneği`, `T sonucu`. Tür ilk değerden çıkar ve değişmez.',
    'Beklenen hata değerdir: `... dene` Sonuç üretir; `değeri` yalnız `başarılıysa`, `hatası` yalnız `başarısızsa` dalında okunur (T036).',
    'Projede dış dünya `proje.dil` yetkinliği ister: `dosya-okuma`, `dosya-yazma`, `ağ`, `veritabanı`, `kriptografi` gibi. `ağ` ayrıca `ağ_hedefleri` listesi ister. Tek dosyada dış ağ kapalıdır; `--izin ağ` açar (T054).',
    'Emin olmadığın kalıbı uydurma: `dil denetle --json <dosya>` ile doğrula ve tanının önerisini uygula.',
]


def oku(yol):
    return (KOK / yol).read_text(encoding='utf-8')


def baslik(metin):
    return next(s[2:].strip() for s in metin.splitlines() if s.startswith('# '))


def kaliplar():
    kaynak = oku('compiler/src/lsp/aciklamalar.rs')
    metin = r'"(?:[^"\\]|\\.)*"'
    bildirilen = int(re.search(r'KELIME_ACIKLAMALARI: \[\(&str, &str\); (\d+)\]', kaynak)[1])
    tablo = kaynak[kaynak.index('KELIME_ACIKLAMALARI'):]
    tablo = tablo[:tablo.index('\n];')]
    ciftler = re.findall(rf'\(\s*({metin}),\s*({metin}),?\s*\)', tablo)
    if len(ciftler) != bildirilen:
        raise ValueError(f'kalıp açıklaması sayısı {len(ciftler)}, bildirilen {bildirilen}')
    return [{'kelime': json.loads(k), 'aciklama': json.loads(a)} for k, a in ciftler]


def tanilar():
    sonuc = []
    for satir in oku('docs/hata-katalogu.md').splitlines():
        es = re.fullmatch(r'\| ([SATCDPÇ]\d{3}) \| (.*?) \| (.*) \|', satir)
        if es:
            sonuc.append({'kod': es[1], 'ne_oldu': es[2], 'cozum': es[3]})
    kodlar = [t['kod'] for t in sonuc]
    if len(kodlar) < 100 or len(set(kodlar)) != len(kodlar):
        raise ValueError('hata kataloğu eksik ya da yinelenen kodla okundu')
    return sonuc


def ornekler():
    yollar = sorted((KOK / 'golden').glob('[0-9][0-9]-*.dil'))
    if not yollar:
        raise ValueError('golden örnek yok')
    return [{'dosya': f'golden/{y.name}', 'kaynak': y.read_text(encoding='utf-8')} for y in yollar]


def bolumler(klasor, desen):
    return [{'dosya': f'{klasor}/{y.name}', 'baslik': baslik(y.read_text(encoding='utf-8'))}
            for y in sorted((KOK / klasor).glob(desen))]


def uret():
    surum = re.search(r'(?m)^version = "([^"]+)"', oku('compiler/Cargo.toml'))[1]
    veri = {
        'sema': SEMA,
        'dil_surumu': surum,
        'kurallar': KURALLAR,
        'kaliplar': kaliplar(),
        'ornekler': ornekler(),
        'karsi_ornekler': bolumler('anti-ornekler', 'A*.md'),
        'tanilar': tanilar(),
        'spec': bolumler('spec', '[0-9][0-9]-*.md'),
    }
    return json.dumps(veri, ensure_ascii=False, indent=1) + '\n', markdown(veri)


def markdown(veri):
    s = [f'# Zee dil referansı ({veri["dil_surumu"]})', '',
         '<!-- `python3 scripts/dil-referansi.py --yaz` üretir. Elle değiştirme. -->', '',
         'Yapay zekâ araçlarına tek parça bağlam olarak verilmek içindir. Normatif kaynak',
         '`spec/` klasörüdür; bu sayfa ondan bağımsız kural koymaz. Aynı içerik JSON olarak',
         '[zee-dil-referansi.json](zee-dil-referansi.json) dosyasındadır.', '',
         '## Temel kurallar', '']
    s += [f'- {k}' for k in veri['kurallar']]
    s += ['', '## Kalıplar', '']
    for k in veri['kaliplar']:
        s.append(f'- **{k["kelime"]}**: ' + ' '.join(k['aciklama'].split()))
    s += ['', '## Çalışan örnekler', '',
          'Her örnek depo testlerinde sınanır. 24 ve 27 dış ağ kullanır; tek dosya olarak',
          '`--izin ağ` ister. Birim kullanan 31, yanındaki `hesap_araclari.dil` ile çalışır.', '']
    for o in veri['ornekler']:
        s += [f'### {o["dosya"]}', '', '```text', o['kaynak'].rstrip('\n'), '```', '']
    s += ['## Yazılmaması gerekenler', '']
    s += [f'- [{a["baslik"]}](../{a["dosya"]})' for a in veri['karsi_ornekler']]
    s += ['', '## Tanılar', '', '| Kod | Ne oldu | Çözüm |', '|---|---|---|']
    s += [f'| {t["kod"]} | {t["ne_oldu"]} | {t["cozum"]} |' for t in veri['tanilar']]
    s += ['', '## Normatif bölümler', '']
    s += [f'- [{b["baslik"]}](../{b["dosya"]})' for b in veri['spec']]
    return '\n'.join(s) + '\n'


def ana():
    if sys.argv[1:] not in (['--yaz'], ['--denetle']):
        print(__doc__, file=sys.stderr)
        return 2
    cikti = dict(zip((JSON_YOLU, MD_YOLU), uret()))
    if sys.argv[1] == '--yaz':
        for yol, metin in cikti.items():
            (KOK / yol).write_text(metin, encoding='utf-8', newline='\n')
    bayat = [y for y, m in cikti.items()
             if not (KOK / y).is_file() or (KOK / y).read_bytes() != m.encode()]
    if bayat:
        print('Bayat dil referansı:', *bayat, '`python3 scripts/dil-referansi.py --yaz` çalıştır.',
              sep='\n', file=sys.stderr)
        return 1
    print('Dil referansı güncel: ' + ', '.join(cikti))
    return 0


if __name__ == '__main__':
    sys.exit(ana())
