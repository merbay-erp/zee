# Gizli değeri platform kasasından vermek (K-453)

Zee gizli değeri bildirilen adla süreç ortamından ya da systemd credential
dosyasından okur ([spec/23](../spec/23-yetkinlik-ve-outbound-guvenligi.md),
K-339). macOS ve Windows'ta iki başlatıcı, kasadaki **tek** kaydı okuyup yalnız
başlattığı programın ortamına verir. Dil yüzeyi değişmez.

| Sistem | Kasa | Yol |
|---|---|---|
| Linux (systemd) | `LoadCredential` / `LoadCredentialEncrypted` | doğrudan `dil`; K-339 |
| macOS | Anahtar Zinciri, genel parola kaydı | `scripts/kasa-ile-calistir.sh` |
| Windows | Kimlik Bilgisi Yöneticisi, genel kayıt | `scripts/kasa-ile-calistir.ps1` |

Linux masaüstü anahtarlığı (Secret Service) için başlatıcı yoktur.

## Kullanım

Projede yalnız ad bildirilir:

```text
http_gizli_değişkenleri "AJAN_ANAHTARI" listesi olsun
```

macOS'ta kaydı bir kez ekle. `-w` sonda değersiz yazılınca parola sorulur ve
kabuk geçmişine girmez:

```bash
security add-generic-password -s ornek-ajan -a yerel -T /usr/bin/security -w
```

```bash
bash scripts/kasa-ile-calistir.sh --ad AJAN_ANAHTARI --kayit ornek-ajan --hesap yerel -- dil çalıştır proje
```

Windows'ta kaydı Kimlik Bilgisi Yöneticisi'nde "Genel kimlik bilgisi" olarak
ekle, sonra:

```powershell
powershell -File scripts\kasa-ile-calistir.ps1 -Ad AJAN_ANAHTARI -Kayit ornek-ajan -Program dil.exe çalıştır proje
```

## Sonuçlar

| Çıkış | Anlam |
|---|---|
| 2 | Eksik seçenek, geçersiz ya da ayrılmış ad, ad ortamda zaten tanımlı |
| 3 | Kasada kayıt yok |
| 4 | İzin verilmedi, kasa kilitli ya da okunamadı |
| 5 | Değer boş, çok satırlı ya da yazdırılabilir ASCII değil |
| diğer | Başlatılan programın kendi çıkış kodu |

Program da 2–5 ile çıkabilir. Başlatıcı bu durumda standart hataya neden
yazmaz.

## Sınırlar

- Değer ekrana, argümana ya da dosyaya yazılmaz. Başlatılan programın
  ortamındadır; aynı kullanıcının yeterli izinli süreçleri ve programın kendi
  alt süreçleri onu görebilir.
- macOS'ta `-T /usr/bin/security` izni, aynı kullanıcıyla çalışan her betiğin
  `security` aracıyla bu kaydı sorusuz okumasına açar. İzni vermezsen sistem
  her okumada sorar; reddedersen çıkış 4'tür.
- İzni geri çekmek sonraki başlatmayı etkiler. Çalışan süreç aldığı değeri
  tutar; anahtarı sunucuda da iptal et.

## Kanıt

`compiler/tests/platform_kasasi_testi.rs` gerçek `dil çalıştır` ile sentetik
değer kullanır. macOS kolu geçici bir anahtar zinciriyle 10 Aralık 2026'da
geçti; kayıt yokluğu gerçek kasada, izin reddi ve kilit kodları sahte okuyucuyla
sınandı. Windows kolu geçici bir genel kayıtla aynı gün `windows-latest` CI
koşucusunda geçti; fiziksel bir Windows masaüstünde denenmedi.
