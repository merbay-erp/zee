#!/usr/bin/env bash
# K-602: indirilmiş yayın paketinden `dil` ikilisini çıkarır.
#   paket-dogrula.sh <paket.tar.gz> <sha256> <vX.Y.Z> <hedef ikili>
# Paket açılmadan önce bütün özeti çağıranın sabitlediği değerle karşılaştırılır.
# Uyuşmazlıkta hiçbir dosya yazılmaz.
set -euo pipefail

hata() { echo "HATA: $*" >&2; exit 1; }

[[ $# -eq 4 ]] || hata "kullanım: paket-dogrula.sh <paket.tar.gz> <sha256> <vX.Y.Z> <hedef ikili>"
paket="$1" beklenen="$2" surum="$3" hedef="$4"
[[ "$beklenen" =~ ^[0-9a-f]{64}$ ]] || hata "paket-sha256 64 küçük onaltılık hane olmalı"
[[ "$surum" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || hata "paket-surum vX.Y.Z biçiminde olmalı"
[[ -f "$paket" ]] || hata "paket bulunamadı"

if command -v sha256sum >/dev/null 2>&1; then
    gercek="$(sha256sum "$paket" | awk '{print $1}')"
else
    gercek="$(shasum -a 256 "$paket" | awk '{print $1}')"
fi
[[ "$gercek" == "$beklenen" ]] || hata "paket özeti uyuşmuyor: beklenen $beklenen, gelen $gercek"

alan="$(mktemp -d "$(dirname "$hedef")/.paket.XXXXXX")"
trap 'rm -rf "$alan"' EXIT
# Yalnız adı bilinen iki üye, içeriği akıtılarak alınır; arşivin yolları kullanılmaz.
tar -xzOf "$paket" ./dil > "$alan/dil" 2>/dev/null || hata "pakette dil ikilisi yok"
kaynak="$(tar -xzOf "$paket" ./GIT_SHA 2>/dev/null)" || hata "pakette GIT_SHA yok"
[[ "$kaynak" =~ ^[0-9a-f]{40}$ ]] || hata "paketteki GIT_SHA 40 haneli değil"
[[ -s "$alan/dil" ]] || hata "paketteki dil ikilisi boş"
chmod 0755 "$alan/dil"
cikti="$("$alan/dil" sürüm 2>&1)" || hata "paketteki dil çalışmadı"
[[ "$cikti" == "dil ${surum#v} (${kaynak:0:12},"* ]] || hata "ikilinin sürümü ya da kaynağı paketle uyuşmuyor: ${cikti%%$'\n'*}"
mv -f "$alan/dil" "$hedef"
echo "Yayın paketi doğrulandı: $surum, kaynak $kaynak"
