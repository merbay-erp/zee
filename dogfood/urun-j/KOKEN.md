# ürün J ürün kökeni — K-448

Harici ürün: sunucuları uzaktan izleyen, bütünüyle zee ile yazılan özel ürün.
Web uygulaması, JSON-RPC konuşan makine uç noktası ve HTTPS ile bağlanan
küçük bir ajandan oluşur.

Ürün henüz sürüm denetiminde değildir; bu yüzden harici commit kimliği
yoktur. `docs/dogfood-projeleri-v1.tsv` içindeki `koken_commit`, aynanın
üzerine kurulduğu dil commit'idir (`00f72efb`, 10 Aralık 2026). Ürün kaynağı
bu tarihte okundu; kaynak dosyaların SHA-256 değerleri:

| Ürün dosyası | SHA-256 | Aynadaki karşılığı |
|---|---|---|
| `ajan/protokol.dil` | `ca13fbc1b957a7cc698c3fbe8c371dff6269d59f02accb5e5e0f1881d32d217e` | `korpus/j002-json-alan-elle.dil`, `korpus/j002-json-alan.dil` |
| `ajan/ana.dil` | `5d24283c4d11edcc31adc24353913c4012dbf9fb56f13153e317b0d60cf8166d` | RFC-0049 gereksinimleri |
| `kaynak/api.dil` | `85bf1c3230eadd32b6c828dc2a76ec152fe796b5d69332961e8a56fceef7aa30` | RFC-0049 gereksinimleri |
| `kaynak/api_deposu.dil` | `c2c018e4b0278bdd7861d5ca99025e8256c380cff5520d6060bbfb159a84cac7` | RFC-0049 gereksinimleri |

Aynadaki dosyalar hermetik küçültmedir: ürün adı, alan adı, araç adları,
sunucu adresi ve müşteri bilgisi taşınmaz (ADR-087).
