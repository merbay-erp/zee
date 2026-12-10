#!/usr/bin/env bash
# K-454: yalnız kurulum kaydındaki, özeti değişmemiş dosyaları siler. Uygulamanın
# sonradan oluşturduğu dosyalar kalır ve listelenir.
#   scripts/uygulama-kaldir.sh --hedef KLASÖR [--kayit SİLİNENLER.tsv]
set -euo pipefail

hedef="" kayit=""
while [[ $# -gt 0 ]]; do
    [[ $# -ge 2 ]] || { echo "Eksik değer: $1" >&2; exit 2; }
    case "$1" in
        --hedef) hedef="$2" ;;
        --kayit) kayit="$2" ;;
        *) echo "Kullanım: scripts/uygulama-kaldir.sh --hedef KLASÖR [--kayit DOSYA]" >&2; exit 2 ;;
    esac
    shift 2
done
[[ -n "$hedef" && -f "$hedef/KURULUM.tsv" ]] || { echo "Kurulum kaydı yok: $hedef/KURULUM.tsv" >&2; exit 1; }
kurulum="$hedef/KURULUM.tsv"
[[ "$(head -n 1 "$kurulum")" == "# zee-uygulama-kurulumu-1" ]] || { echo "Kurulum kaydı şeması bilinmiyor." >&2; exit 1; }
[[ -z "$kayit" || ! -e "$kayit" ]] || { echo "$kayit zaten var; üzerine yazılmaz." >&2; exit 1; }

ozet_hesapla() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi
}

# Önce bütün dosyalar denetlenir; biri değişmişse hiçbiri silinmez.
while IFS=$'\t' read -r yol ozet; do
    [[ "$yol" == \#* ]] && continue
    case "/$yol/" in
        */../* | //*) echo "Kurulum kaydı yolu güvensiz." >&2; exit 1 ;;
    esac
    if [[ -e "$hedef/$yol" ]] && [[ ! -f "$hedef/$yol" || "$(ozet_hesapla "$hedef/$yol")" != "$ozet" ]]; then
        echo "$yol kurulumdan sonra değişmiş; hiçbir dosya silinmedi." >&2; exit 1
    fi
done < "$kurulum"
silinen="$(mktemp)"
trap 'rm -f -- "${silinen:?}"' EXIT
while IFS=$'\t' read -r yol ozet; do
    [[ "$yol" == \#* || ! -f "$hedef/$yol" ]] && continue
    rm -f -- "${hedef:?}/${yol:?}"
    printf '%s\t%s\n' "$yol" "$ozet" >> "$silinen"
done < "$kurulum"
rm -f -- "${kurulum:?}"
printf 'KURULUM.tsv\t-\n' >> "$silinen"
find "${hedef:?}" -depth -type d -empty -exec rmdir -- {} \;
[[ -z "$kayit" ]] || cp -- "$silinen" "$kayit"
echo "Kaldırıldı: $(wc -l < "$silinen" | tr -d ' ') dosya."
if [[ -d "$hedef" ]]; then
    echo "Uygulamanın oluşturduğu dosyalar bırakıldı:"
    find "$hedef" -type f
fi
