#!/usr/bin/env bash
# K-454: imzası ve envanteri doğrulanan Zee uygulama paketini yeni bir klasöre kurar.
#   scripts/uygulama-kur.sh --paket X.tar.gz --imzacilar allowed_signers --imzaci KİMLİK --hedef YENİ_KLASÖR
# `allowed_signers` paketten değil, yayıncının ayrı kanalından alınır.
set -euo pipefail

paket="" imzacilar="" imzaci="" hedef=""
while [[ $# -gt 0 ]]; do
    [[ $# -ge 2 ]] || { echo "Eksik değer: $1" >&2; exit 2; }
    case "$1" in
        --paket) paket="$2" ;;
        --imzacilar) imzacilar="$2" ;;
        --imzaci) imzaci="$2" ;;
        --hedef) hedef="$2" ;;
        *) echo "Bilinmeyen seçenek: $1" >&2; exit 2 ;;
    esac
    shift 2
done
[[ -f "$paket" && -f "$paket.sig" && -f "$imzacilar" && -n "$imzaci" && -n "$hedef" ]] || {
    echo "Kullanım: scripts/uygulama-kur.sh --paket X.tar.gz --imzacilar DOSYA --imzaci KİMLİK --hedef YENİ_KLASÖR (X.tar.gz.sig yanında olmalı)" >&2
    exit 2; }
[[ ! -e "$hedef" && ! -L "$hedef" ]] || { echo "$hedef zaten var; üzerine kurulmaz." >&2; exit 1; }

ozet_hesapla() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi
}

ust="$(dirname -- "$hedef")"
mkdir -p -- "$ust"
gecici="$(mktemp -d "$ust/.zee-paket-XXXXXX")"
trap 'rm -rf -- "${gecici:?}"' EXIT
# İmza ve açma aynı özel kopya üzerindedir; denetimden sonra dosya değiştirilemez.
cp -- "$paket" "$gecici/paket"
cp -- "$paket.sig" "$gecici/imza"
ssh-keygen -Y verify -f "$imzacilar" -I "$imzaci" -n zee-uygulama-paketi -s "$gecici/imza" \
    < "$gecici/paket" >/dev/null 2>&1 || { echo "RET: paket imzası bu imzacıyla doğrulanmadı." >&2; exit 1; }
if tar -tzf "$gecici/paket" | grep -Eq '^/|(^|/)\.\.(/|$)'; then
    echo "RET: paket yolu güvensiz." >&2; exit 1
fi
mkdir "$gecici/acik"
tar -xzf "$gecici/paket" -C "$gecici/acik" --no-same-owner
set -- "$gecici/acik"/*
[[ $# -eq 1 && -d "$1" && -f "$1/ENVANTER.tsv" ]] || { echo "RET: paket düzeni geçersiz." >&2; exit 1; }
kok="$1"
[[ "$(head -n 1 "$kok/ENVANTER.tsv")" == "# zee-uygulama-paketi-1" ]] || { echo "RET: envanter şeması bilinmiyor." >&2; exit 1; }
[[ -z "$(find "$kok" ! -type f ! -type d)" ]] || { echo "RET: paket yalnız düzenli dosya taşır." >&2; exit 1; }
adet=0
while IFS=$'\t' read -r yol bayt ozet; do
    [[ "$yol" == \#* ]] && continue
    [[ -f "$kok/$yol" && "$(wc -c < "$kok/$yol" | tr -d ' ')" == "$bayt" && "$(ozet_hesapla "$kok/$yol")" == "$ozet" ]] || {
        echo "RET: envanterle uyuşmayan dosya: $yol" >&2; exit 1; }
    adet=$((adet + 1))
done < "$kok/ENVANTER.tsv"
[[ "$(find "$kok" -type f | wc -l | tr -d ' ')" -eq $((adet + 1)) ]] || { echo "RET: pakette envanter dışı dosya var." >&2; exit 1; }
printf '#!/bin/sh\nkok="$(cd -- "$(dirname -- "$0")" && pwd)"\ncd -- "$kok/uygulama" && exec "$kok/calisma-zamani/dil" calistir . "$@"\n' > "$kok/baslat"
chmod 755 "$kok/baslat"
{
    echo "# zee-uygulama-kurulumu-1"
    sed -n '2p' "$kok/ENVANTER.tsv"
    echo "# imzaci=$imzaci paket_sha256=$(ozet_hesapla "$gecici/paket")"
    grep -v '^#' "$kok/ENVANTER.tsv" | cut -f1,3
    for ek in ENVANTER.tsv baslat; do printf '%s\t%s\n' "$ek" "$(ozet_hesapla "$kok/$ek")"; done
} > "$kok/KURULUM.tsv"
mv -- "$kok" "$hedef"
echo "Kuruldu: $adet paket dosyası. Başlat: $hedef/baslat"
