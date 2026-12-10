# Zee uygulamasını yerel pakete koymak (K-454)

`dil paketle` yalnız `.dil` kaynağı taşıyan kitaplık paketidir
([spec/18](../spec/18-paket-yayini.md)). Son kullanıcıya verilecek uygulama için
bu örnek yol, sürümü sabit `dil` ikilisini ve bildirilen varlıkları tek imzalı
arşivde toplar. Yeni CLI komutu yoktur.

## Paketle

Uygulama klasöründe pakete girecek dosyaları say; listede olmayan girmez:

```text
# paket-varliklari.txt
ana.dil
proje.dil
gocler/001-ilk.sql
```

```bash
python3 -I scripts/uygulama-paketi.py --uygulama scripts/fixtures/yerel-paket-ornegi --artefakt surum --platform macos --anahtar yayin_anahtari --cikti paket
```

`--artefakt` indirilen Zee sürüm klasörüdür; önce
`scripts/imza-dogrula.sh` ile yayıncı imzasını doğrula. Paketleyici ikiliyi
`SHA256SUMS` ile karşılaştırır. `--anahtar` senin Ed25519 SSH anahtarındır
(`ssh-keygen -t ed25519`). Pakete girmez.

Aynı girdiler aynı arşivi ve aynı imzayı verir. Sıkıştırılmış baytlar Python'un
zlib sürümüne bağlıdır; eşitliği aynı Python sürümüyle karşılaştır.

| Paket dosyası | İçerik |
|---|---|
| `ENVANTER.tsv` | ad, sürüm, platform, Zee kaynak SHA'sı; her dosyanın yolu, boyutu, SHA-256'sı |
| `calisma-zamani/dil` | sabit çalışma zamanı |
| `uygulama/…` | bildirilen varlıklar |
| `X.sig` (arşivin yanında) | `zee-uygulama-paketi` alanında SSH imzası |

## Kur, çalıştır, kaldır

Alıcının `allowed_signers` dosyası (`KİMLİK ssh-ed25519 AAAA…`) paketle birlikte
değil, ayrı bir kanaldan gelmelidir. Yoksa imza yalnız bozulmayı gösterir.

```bash
bash scripts/uygulama-kur.sh --paket paket/selam-0.1.0-macos.tar.gz --imzacilar imzacilar --imzaci ornek --hedef "$HOME/Uygulamalar/selam"
```

```bash
"$HOME/Uygulamalar/selam/baslat"
```

```bash
bash scripts/uygulama-kaldir.sh --hedef "$HOME/Uygulamalar/selam" --kayit silinenler.tsv
```

Windows'ta aynı adımlar `uygulama-kur.ps1` (`-Paket -Imzacilar -Imzaci -Hedef`),
`baslat.ps1` ve `uygulama-kaldir.ps1` (`-Hedef -Kayit`) iledir. Kurulum yönetici
izni istemez; OpenSSH'in `ssh-keygen` aracı gerekir.

- Kurulum önce imzayı, sonra her dosyanın özetini denetler. Yabancı imza,
  envanter dışı dosya, dışarı çıkan yol ya da dolu hedef kurulumu durdurur ve
  artık bırakmaz.
- `KURULUM.tsv` sürümü, doğrulanan imzacıyı, paket özetini ve kurulan dosyaları
  kaydeder.
- Kaldırma yalnız bu dosyaları siler ve `--kayit` ile listeler. Biri
  değişmişse hiçbirini silmez. Uygulamanın sonradan yazdığı dosyalar kalır.

## Kapsam dışı

Hizmet kaydı, otomatik güncelleme, yayıncı kimliği, Apple notarization,
Authenticode ve mağaza dağıtımı ürünün işidir. İşletim sistemi, internetten
inen imzasız ikili için uyarı gösterebilir.

## Kanıt

`scripts/tests/uygulama-paketi-test.py` gerçek ikiliyle paketler, kurar,
çalıştırır ve kaldırır; ret yollarını da sınar. `uygulama_paketi_testi` onu üç
platform CI'ında, `kurulum-tatbikati` ise sürüm ikilisiyle koşar. 10 Aralık
2026'da macOS arm64'te, `ubuntu-24.04` ve `windows-latest` CI koşucularında
geçti. Aynı gün `248dd543` kaynağından üretilen sürüm ikilisiyle
[tatbikat](https://github.com/merbay-erp/zee/actions/runs/48615118914) üç
platformda da geçti; bu ikili yayımlanmış bir sürüm değildir.
