# K-563 ortam testleri · 29 Aralık 2026

**macOS’ta çalışabilen 28 testin tamamı geçti.** Tam Cargo koşusunda
1.981 test geçti, 0 test başarısız oldu ve 38 test atlandı. Bu 38 test
ayrıca incelendi. Altı Windows ve dört Linux testi bu kaynakta açık kaldı.
Faz matrisindeki 22 fazın sonuçları bu sayılara eklenmedi.

## Kaynak ve kapsam

- Git kaynağı `34ce25af47eedef2d5382b78491f3967d21e2548`, ağaç `0166f39689d107bbd8913ce0e1c3f0b7ebfc897e`.
- macOS 26.6.2 arm64, Rust 1.93.1, `release` profili ve PostgreSQL 16.15.
- Sınanan `dil` ikilisinin SHA-256 değeri `b3e1e643b7bb767999a80b6bf16eaa85fcb6b40820dcf3fdab2f88d233693e2e`.
- Tam Cargo günlüğünün SHA-256 değeri `e158dca2a1ceabe3b2a787d08d940063b21207408570ac7416f0fb02b10fea2b`.

[Önceki listede](p36-ignored-20261214.tsv) `51266b8a` ile başlayan
37 satırın hedef ve test adları bu kaynakta da yer alıyor.
Yeni vaka `postgresql_testi` hedefindeki
`izole_tls_eylemde_yakalanan_okuma_hatasi_yazmayi_dusurmez_commit_dogrulanir`.
38 çift hedefe ve tam test adına göre sıralanıp her satır
`hedef<TAB>test<LF>` biçiminde UTF-8 ile yazıldığında SHA-256 değeri
`210710a3f0a114917681f8950e27650b097c99045c6c948833bba126fbea158a` olur.

## Tekrar ve sayım

[Ortam hazırlığı ve komutlar](p36-ignored-kampanyasi-20261214.md#tekrar-koşma)
bu koşu için de geçerli. Yerel TLS ve göç koşucuları boş geçici kümeler
oluşturdu. Her iki koşucunun Cargo çağrısı da `--release` ile çalıştı.
PDF testlerinde Python 3.12.14, ReportLab 4.4.9, pypdf 6.10.0 ve
Pillow 12.3.0 kullanıldı. Diğer Python testleri 3.13.3 ile çalıştı.

Her hedef ve test adı bir kez sayıldı. Havuz testi, metrik testinin
başlattığı ayrı libtest sürecinde çalıştı. Karma sürüm ve SQL/SMTP
testlerinin ilk denemelerinde yalıtım, alt süreçlerin geçici dizin
oluşturmasını engelledi. Her testin kendi yeni geçici dizinine yazma
izni verildi. İki test de aynı ikiliyle baştan çalıştırıldı. Tabloda
bu iki testin son başarılı tekrarları yer alıyor. SQL/SMTP testindeki
`SIGKILL` sonrasında kalan geçici proje, sahipliği ve dört dosyasının
içeriği doğrulanarak koşunun özel dizinine alındı.

| Kapsam | Geçen | Yerel test günlüğünün SHA-256 değeri |
|---|---:|---|
| PostgreSQL ve TLS | 13 | `983d6af8452f83c90c430ea1b182548e4bde239ca6481fffdd69affba724bd83` |
| Veritabanı göç planı | 1 | `bf37ef008adca884ae99e63b9c6106ef6c3c78b96d78ce73da2d830a32c2cc16` |
| Bağlantı havuzu | 1 | `0b5449eda845db48d851f0420dabb46b0e5e461e4a702c9afb234093fcd21062` |
| HTTP ve PostgreSQL metrikleri | 1 | `04305d4c7bdf6cc17ed941e42f70aa087e157542505d9b72bfa6bdaf55fd2ed4` |
| İş dağıtımı | 1 | `6a9598d5e4400f00ec9ffba5c88bbb5c4b054dccc6ad3a2b03bc74e1eaaeac22` |
| SQL modülünün yaşam döngüsü | 1 | `cce15214ca908e2266b7932b67ec9fe62fac9dd48568aa22586b53cf5df73d3f` |
| SQL ve SMTP işlemlerinin yinelenmemesi | 1 | `6b43c6fc913dfc4505c7bc400b61c6d41c7a45aae27db491c77c092e2149f0f2` |
| HTTP ve PostgreSQL yalıtımı | 1 | `bb717f3898b2361216f0a741b94dabee20e63ffaa384c90a60f54d1c67096267` |
| Birim ve web testlerinde kaynak kapsamı | 1 | `e0db3a316dbf8d04cf5e8ffcc1595fd231e25cd0eba6f686cc6306e05541e051` |
| İçerik yönetimi ve medya | 1 | `7622e143bc7541fdd66725ad651a7d737dd60bbf0beeb6f2d9a6345ed3249d3e` |
| Hazırlık kaydının geçerlilik süresi | 1 | `15181998f90484a0b873d088ba632c79c720906e5bcaf0d60a4f40f1c1c2dd02` |
| Farklı sürümler arasında geçiş | 1 | `e4361ad4558c23ece84c3c1f1acc6fc12fb4dce3755f33412ca6a77fcefcaaea` |
| İşçi kaybı ve hizmet durumu | 1 | `7a47285d63149cab57ad166b2e82ef6dbbb01d5b66d9e5498f2f43a7e444ccee` |
| PDF üretimi | 1 | `647d96337bb00e25e48255a0bbb9f0c56b2612d3bd3c754720be208c3adbf0c5` |
| İmzalı PDF eklentisiyle istek ve yanıt | 1 | `f00f4ab966842fc872c4a49bce77d5e78de11946c2254793d7f2d804170f6c3f` |
| 20.081 satırlık projede LSP düzenlemesi | 1 | `a47cc5d5ce20ab58594e3581af861ffe741fd8e37b078b700f951d8f2dd06879` |

## Başka işletim sistemi gerektiren testler

- Windows’ta üç `ReplaceFileW` birim testi ve üç gerçek süreç regresyonu kaldı.
- Linux’ta aygıtlar arası taşıma, işçi kapanışı ve iki systemd hizmet
  testi kaldı. Bunlar ayrı bir `/dev/shm`, `ptrace` ve kullanıcıya ait
  systemd oturumu gerektiriyor.

Önceki sürümlerin bu iki platformdaki sonuçları K-563 için kullanılmadı.
