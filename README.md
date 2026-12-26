# zee — Türkçe programlama dili

**Türkçe düşün. Türkçe yaz.**

zee, Türkçenin cümle yapısını temel alan bir programlama dilidir. Dosyalar
`.dil` uzantısını kullanır; komut satırı aracı `dil`, dil sunucusu `dillsp` adını taşır.
Adı **“ze”** diye okunur.

*Zeynep Eliz Erbay için. Kendi dilinde düşünüp kendi dilinde inşa edebilsin diye.*

```text
isim "Zeynep" olsun
"Merhaba " ile isim yaz

toplam 3 ile 7 nin toplamı olsun
toplam yaz
```

**Başla:** [Kurulum ve ilk proje](docs/baslangic.md) ·
[Örneklerle dil turu](docs/dil-turu.md) ·
[Örnek projeler](projeler/) ·
[Sürüm notları](docs/surumler.md) ·
[Lisans: MIT](LICENSE) ·
[Atıf](CITATION.cff) ·
[English quickstart](docs/quickstart-en.md)

## Mevcut durum

Güncel kararlı sürüm **[v1.2.1](https://github.com/merbay-erp/zee/releases/tag/v1.2.1)** 26 Aralık 2026'da yayımlandı (K-585).
Güvenlik ve veri doğruluğu düzeltmesi içerir; `v1.0.5`, `v1.1.0` ve `v1.2.0` kullananlar güncellesin.
İlk kararlı sürüm [v1.0.5](https://github.com/merbay-erp/zee/releases/tag/v1.0.5) 22 Aralık 2026'da çıkmıştı.
Kaynak ağacının sürümü **1.4.0-dev**; `v1.3.0` hazırlanıyor (K-587). Etiketsiz derleme `beta` kanalında.
`v1.0.0`–`v1.0.4` etiketleri yayımlanmadı.
Kararlı V1 için [kanıt durumu](docs/kararli-v1-kanitlari.md) ve
[sürüm kapıları](docs/v1-surum-kapilari.md) ayrı izlenir.

| Alan | Bugünkü durum |
|---|---|
| Dil ve araçlar | Lexer, parser, tür denetimi, yorumlayıcı, proje/paket araçları ve LSP çalışıyor. |
| Derleme | Bootstrap derleyici Rust ile yazılıyor; araç zinciri Rust **1.93.1** sürümüne sabit. |
| Çalıştırma | Derlenmiş `dil` ve `dillsp` için Rust kurulumu gerekmiyor; sistem kitaplığı gereksinimleri [platforma bağlı](docs/surum-runbook.md#sistem-gereksinimleri). |
| Asgari hedefler | Ubuntu 24.04 x86_64, macOS 15 arm64 ve Windows 10 22H2 x64 masaüstü. [Sistem denemeleri](docs/urunlesme-p29-cihaz-kabul.md) hangi sürümlerin sınandığını gösterir. |
| Yayın hazırlığı | Proje sahibi [Windows 10 sanal makinesindeki rc.5 denemesini](docs/urunlesme-p29-cihaz-kabul.md) kabul etti. Düzeltilmiş `kur.ps1` ile kurulum, CLI, LSP ve kaldırma geçti. `v1.0.5` için [yayın kabulü](docs/yayin-kabulu.md) tamamlandı: birleşen kaynağın bağımsız doğrulaması, RC imzası, üç nihai paket denemesi, sahibin son kararı ve değişmez GitHub yayını. |
| v1.0.5 kabul kapsamı | `v1.0.0`–`v1.0.4` etiketleri yayımlanmadı; ilk kararlı sürüm `v1.0.5` oldu (K-524, K-525). [K-494 ve K-503](docs/kararli-v1-kanitlari.md) yalnız bu sürüme uygulanır. Katılımcı oturumları, fiziksel Windows denemesi, bağımsız incelemeler, GB-109 ve GB-131'in kapanışı ile ürün ve sağlayıcı kabulleri yayını bekletmedi. Riskler açık kalır. |

**Zee kaynaklarını doğrudan native/WASM koduna derleyen backend ve
self-hosting henüz tamamlanmadı.** Mevcut playground, Rust derleyicisinin
WebAssembly sürümünü tarayıcıda çalıştırır.

Ayrıntılar: [Derleme ve bağımlılıklar](docs/derleme-ve-bagimliliklar.md) ·
[V1 sürüm kapıları](docs/v1-surum-kapilari.md) ·
[Öncelikli backlog](docs/oncelikli-backlog.md) ·
[Kabul ve teslim geçmişi](docs/kabul-gecmisi.md).

Ana geliştirme ve CI deposu [merbay-erp/zee](https://github.com/merbay-erp/zee);
Enterprise deposu yalnız aynadır.

## Kaynaktan hızlı başlangıç

Git, rustup ve platformunun C/linker araçları kurulu olmalı.
`compiler/rust-toolchain.toml` gerekli Rust sürümünü seçer.

```bash
git clone https://github.com/merbay-erp/zee.git
cd zee/compiler
cargo build --locked --release --bin dil --bin dillsp
```

Linux / macOS:

```bash
./target/release/dil çalıştır ../merhaba.dil
```

Windows PowerShell:

```powershell
.\target\release\dil.exe çalıştır ..\merhaba.dil
```

Çıktı: `Dünyaya merhaba`.

Doğrulanmış bir sürüm artefaktından kurulum için
[kurulum ve kaldırma rehberini](docs/surum-runbook.md#kullanıcı-kurulumu) izle.
Platform araçları ve bağımlılıkları [derleme rehberinde](docs/derleme-ve-bagimliliklar.md).

## İlk projen

`dil` PATH'e kurulduktan sonra:

```bash
dil yeni ilk-projem
dil çalıştır ilk-projem
dil denetle ilk-projem
dil dene ilk-projem
```

`proje.dil` giriş dosyasını, proje bilgilerini, bağımlılıkları ve dış dünya
yetkinliklerini tanımlar. Dosyayı doğrudan çalıştırmak da mümkündür:
`dil çalıştır merhaba.dil`.

## Dil neler sunuyor?

- **Türkçe cümleler:** `olsun`, `yaz`, koşullar, döngüler ve Türkçe eklerle ad çözümleme.
- **Veri ve işlemler:** tam sayılar, keyfî hassasiyetli ondalıklar, metin,
  listeler (1 tabanlı sıra erişimi: `harflerin 3. öğesi`), sözlükler, yapılar,
  işlemler ve desen eşleştirme.
- Geliştirme hattında `Baytlar` ile [dosyasız ikili aktarım](dogfood/urun-h/imap-ham-baytlar/ana.dil)
  ve dosyada 1 MiB'a kadar ham okuma ve yazma.
- **Hata yönetimi:** `Seçenek`, `Sonuç`, kaynak konumlu Türkçe tanılar ve öneriler.
- **Uygulamalar:** dosya, JSON/CSV, tarih/saat, HTTP istemcisi,
  deneysel web sunucusu ve PostgreSQL adaptörü. Geliştirme hattında
  [parola değişiminde toplu oturum iptali](docs/web-production-profili.md)
  henüz kaydedilmeyen eski girişleri de engeller.
- **Proje araçları:** yerel/registry paketleri, kilit dosyası, test blokları ve biçimleyici.
- **Editör desteği:** tanılar, tamamlama, hover, tanıma gitme ve Türkçe ekleri koruyan yeniden adlandırma.

Çalışan örnekler [golden/](golden/), Zee ile yazılmış kitaplıklar
[kitaplik/](kitaplik/), gerçek kullanım projeleri [dogfood/](dogfood/) içinde.
Özelliklerin sözdizimi ve sınırları [dil turunda](docs/dil-turu.md) açıklanıyor.

## Tarayıcıda dene

Kurulum gerekmeden: [zeedili.com](https://zeedili.com) üzerindeki
[30 dakikada Zee](https://zeedili.com/playground/) dersleri aynı derleyicinin
WebAssembly sürümünü tarayıcıda çalıştırır; kod sunucuya gönderilmez.
Çevrimdışı tek dosya için:

```bash
bash playground/olustur.sh
```

Üretilen `playground/zee-playground.html` dosyasını tarayıcıda aç.
Dosya üretildikten sonra internet bağlantısı gerektirmez.
Öğretmenler için [sınıf rehberi](docs/ogretmen-rehberi.md) mevcut.

## Geliştirme ve belgeler

| Aradığın bilgi | Belge |
|---|---|
| Tasarım ilkeleri ve yol haritası | [Manifesto](MANIFESTO.md) · [Master plan](docs/master-plan.md) |
| Dilin normatif davranışı ve kararları | [Spesifikasyon](spec/) · [RFC'ler](rfcs/) · [ADR'ler](adr/) |
| Derleme, dağıtım ve bağımlılıklar | [Derleme rehberi](docs/derleme-ve-bagimliliklar.md) · [Sürüm runbook'u](docs/surum-runbook.md) |
| Güvenlik ve dış dünya erişimi | [Güvenlik politikası](SECURITY.md) · [Yetkinlikler](docs/yetkinlik-ve-ag-guvenligi.md) |
| Paket yazma ve paylaşma | [Rehber](docs/paket-yazma.md) |
| Yapay zekâ araçları için tek dosya referans | [Markdown](docs/zee-dil-referansi.md) · [JSON](docs/zee-dil-referansi.json) |
| Testler ve doğrulama kanıtları | [Depo bütünlüğü](docs/depo-butunlugu.md) · [Faz matrisi](docs/faz-test-matrisi.md) · [Kanıt özeti](docs/kanit-ozeti.md) |
| Rust gömme ve tarayıcı arayüzü | [Public API](docs/public-api-politikasi.md) · [WASM ABI](docs/wasm-c-abi.md) |

Temel katkı kontrolleri (`compiler/` içinden):

```bash
cargo test --locked
cargo fmt --all -- --check
```

Katkıya başlarken [katkı rehberini](KATKI.md) oku. Değişikliğe özel test, belge ve güvenlik kapıları [AGENTS.md](AGENTS.md) içinde.
İşlerin sırası ve kapanma kanıtları [backlog'da](docs/oncelikli-backlog.md) tutulur.

<details>
<summary>Canlı depo sayıları</summary>

<!-- ZEE-DEPO-SAYILARI:BEGIN -->
<!-- `cd compiler && cargo run --bin depo_sayilari -- --yaz` üretir. Elle değiştirme. -->
### Canlı depo sayıları

| Ölçüm | Tek kaynaklı değer |
|---|---:|
| Golden program | **34/34** |
| Rust + doctest vakası | **2013** |
| Tanı kimliği | **203 etkin + 3 ayrılmış** |
| RFC | **56** (18 kabul, 30 geçici kabul, 8 taslak) |
| ADR | **189** (189 kabul) |
| Normatif spec bölümü | **32** |
<!-- ZEE-DEPO-SAYILARI:END -->

</details>

## Lisans

zee [MIT lisansıyla](LICENSE) yayımlanır: derleyici, dil sunucusu, standart
kitaplık, araçlar, belgeler ve örnekler okulda, evde ve işte ücretsiz
kullanılabilir, değiştirilebilir ve dağıtılabilir. Üçüncü taraf bileşenler
kendi lisanslarını korur. "zee" adı ve logosu kod lisansından ayrıdır:
[marka politikası](docs/marka-politikasi.md) ([ADR-154](adr/154-mit-lisansi.md),
[ADR-155](adr/155-marka-politikasi.md)).
