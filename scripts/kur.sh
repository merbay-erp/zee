#!/usr/bin/env bash
# K-169/ADR-071, K-194: ikililerin tamamı geçici alanda doğrulanır;
# yayınlama hatasında bu koşunun oluşturduğu dosyalar geri alınır.
#   scripts/kur.sh --artefakt KLASÖR [--hedef ~/.local/bin] [--veri ~/.local/share/zee]
# K-542: kurulum bir günlükle (kurulum-v1.yarim) çerçevelenir. Süreç öldürülür ya
# da güç kesilirse günlük kalır ve kurulum durur; uzlaştırma yarım kalanı geri
# alır ya da tamamlanmış kurulumun artıklarını temizler:
#   scripts/kur.sh --uzlastir [--hedef ~/.local/bin] [--veri ~/.local/share/zee]
set -euo pipefail

artefakt=""
hedef="${HOME}/.local/bin"
veri="${HOME}/.local/share/zee"
uzlastir=0
while [[ $# -gt 0 ]]; do
    case "$1" in
        --artefakt) artefakt="$2"; shift 2 ;;
        --hedef) hedef="$2"; shift 2 ;;
        --veri) veri="$2"; shift 2 ;;
        --uzlastir) uzlastir=1; shift ;;
        *) echo "Kullanım: scripts/kur.sh --artefakt KLASÖR [--hedef BIN] [--veri VERİ] | --uzlastir [--hedef BIN] [--veri VERİ]" >&2; exit 2 ;;
    esac
done

ozet_hesapla() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi
}

# K-542: günlükten yarım kurulumu geri alır. Yalnız günlükte adı ve özeti
# kayıtlı, hedefin doğrudan içindeki ikilileri ve kendi hazırlık artıklarını
# siler; özeti tutmayan ya da sembolik bağ olan dosyaya dokunmaz.
yarim_kurulumu_uzlastir() {
    local gunluk="$veri/kurulum-v1.yarim" manifest="$veri/kurulum-v1.tsv"
    local tur a b surec="" kayitli_hedef="" tam=0 hazirlik_kayitli=0 gecici_kayitli=0 i yol silinen=0
    local adlar=() ozetler=()
    if [[ ! -e "$gunluk" && ! -L "$gunluk" ]]; then
        echo "Uzlaştırılacak yarım kurulum yok."
        return 0
    fi
    [[ -f "$gunluk" && ! -L "$gunluk" ]] || { echo "Kurulum günlüğü normal dosya değil: $gunluk" >&2; return 1; }
    while IFS=$'\t' read -r tur a b; do
        case "$tur" in
            surec) surec="$a" ;;
            hedef) kayitli_hedef="$a" ;;
            hazirlik) hazirlik_kayitli=1 ;;
            gecici) gecici_kayitli=1 ;;
            dosya) ozetler+=("$a"); adlar+=("$b") ;;
            son) tam=1 ;;
        esac
    done < "$gunluk"
    if [[ "$surec" =~ ^[0-9]+$ ]] && kill -0 "$surec" 2>/dev/null; then
        echo "Kurulum süreci ($surec) hâlâ çalışıyor görünüyor; bitmesini bekle. Uzlaştırma yapılmadı." >&2
        return 1
    fi
    if [[ -z "$kayitli_hedef" ]]; then
        # Başlık tamamlanmadan kesilmiş: hazırlık bile başlamadı.
        rm -f "$gunluk"
        rmdir "$veri" 2>/dev/null || true
        echo "Uzlaştırıldı: kurulum başlamadan kesilmiş; kurulu sürüm yok."
        return 0
    fi
    if [[ "$kayitli_hedef" != "$hedef" ]]; then
        echo "Günlük başka hedef için: $kayitli_hedef (verilen: $hedef). --hedef ile aynı klasörü ver." >&2
        return 1
    fi
    if [[ ! -e "$manifest" && "$tam" -eq 1 && ${#adlar[@]} -gt 0 ]]; then
        for i in "${!adlar[@]}"; do
            case "${adlar[$i]}" in dil | dil.exe | dillsp | dillsp.exe) ;; *) continue ;; esac
            [[ "${ozetler[$i]}" =~ ^[0-9a-f]{64}$ ]] || continue
            yol="$hedef/${adlar[$i]}"
            [[ -e "$yol" || -L "$yol" ]] || continue
            if [[ -f "$yol" && ! -L "$yol" && "$(ozet_hesapla "$yol")" == "${ozetler[$i]}" ]]; then
                rm -f "$yol"
                silinen=$((silinen + 1))
            else
                echo "Not: $yol bu kurulumun dosyası değil; dokunulmadı." >&2
            fi
        done
    fi
    yol="$hedef/.zee-kurulum.hazirlik"
    if [[ -d "$yol" && ! -L "$yol" ]]; then
        if [[ "$hazirlik_kayitli" -eq 1 ]]; then rm -rf "$yol"; else rmdir "$yol" 2>/dev/null || true; fi
    fi
    yol="$veri/.zee-kurulum-manifest.gecici"
    if [[ -f "$yol" && ! -L "$yol" ]] && [[ "$gecici_kayitli" -eq 1 || ! -s "$yol" ]]; then rm -f "$yol"; fi
    rm -f "$gunluk"
    if [[ -e "$manifest" ]]; then
        echo "Uzlaştırıldı: kurulum tamamlanmıştı; artıklar temizlendi. Kurulu sürüm: $manifest"
    else
        rmdir "$veri" 2>/dev/null || true
        echo "Uzlaştırıldı: yarım kurulum geri alındı ($silinen ikili silindi); kurulu sürüm yok."
    fi
}

if [[ "$uzlastir" -eq 1 ]]; then
    [[ -z "$artefakt" ]] || { echo "--uzlastir ile --artefakt birlikte verilmez." >&2; exit 2; }
    if [[ -d "$hedef" ]]; then hedef="$(cd -P "$hedef" && printf '%s/' "$PWD")"; hedef="${hedef%/}"; fi
    if [[ -d "$veri" ]]; then veri="$(cd -P "$veri" && printf '%s/' "$PWD")"; veri="${veri%/}"; fi
    yarim_kurulumu_uzlastir
    exit $?
fi
[[ -n "$artefakt" && -d "$artefakt" ]] || { echo "Sürüm artefakt klasörü gerekli (--artefakt)." >&2; exit 2; }
[[ -f "$artefakt/SHA256SUMS" ]] || { echo "Artefaktta SHA256SUMS yok; doğrulanamayan ikili kurulmaz." >&2; exit 1; }

# K-535: ikili Rust istemez ama sistem kitaplıklarına dinamik bağlıdır. Eksik
# kitaplık, kurulumdan önce ve adıyla söylenir. Yalnız SHA-256'sı doğrulanmış
# kopya incelenir; `ldd` yoksa ya da dosya dinamik ikili değilse denetim atlanır.
kitaplik_denetle() {
    local eksik
    command -v ldd >/dev/null 2>&1 || return 0
    eksik="$(ldd "$1" 2>/dev/null | awk '$2 == "=>" && $3 == "not" && $4 == "found" {print $1}' | sort -u | tr '\n' ' ' || true)"
    eksik="${eksik% }"
    [[ -n "$eksik" ]] || return 0
    echo "$2 bu sistemde çalışamaz; eksik sistem kitaplığı: $eksik" >&2
    echo "Gereken kitaplıklar: docs/surum-runbook.md, \"Sistem gereksinimleri\". Kurulum iptal." >&2
    return 1
}

manifest_yolu_denetle() {
    local yol
    for yol in "$@"; do
        case "$yol" in
            *$'\t'* | *$'\r'* | *$'\n'*) echo "Kurulum yolu TSV kontrol karakteri içeremez." >&2; return 1 ;;
        esac
    done
}
manifest_yolu_denetle "$hedef" "$veri"
git_sha="-"
if [[ -f "$artefakt/GIT_SHA" ]]; then
    git_sha="$(cat "$artefakt/GIT_SHA")"
    [[ "$git_sha" =~ ^[0-9a-f]{40}$ ]] || { echo "GIT_SHA exact 40 küçük hex olmalı." >&2; exit 1; }
fi

manifest="$veri/kurulum-v1.tsv"
if [[ -e "$manifest" || -L "$manifest" ]]; then
    echo "Önce var olan kurulumu kaldır: scripts/kaldir.sh --veri $veri" >&2
    exit 1
fi
mkdir -p "$hedef" "$veri"
# Manifestte yollar çalışma dizininden bağımsızdır.
hedef="$(cd -P "$hedef" && printf '%s/' "$PWD")"
hedef="${hedef%/}"
veri="$(cd -P "$veri" && printf '%s/' "$PWD")"
veri="${veri%/}"
manifest_yolu_denetle "$hedef" "$veri"
manifest="$veri/kurulum-v1.tsv"
gunluk="$veri/kurulum-v1.yarim"
if [[ -e "$gunluk" || -L "$gunluk" ]]; then
    echo "Yarım kalmış ya da süren bir kurulum kaydı var: $gunluk" >&2
    echo "Önce uzlaştır: scripts/kur.sh --uzlastir --hedef $hedef --veri $veri" >&2
    exit 1
fi
hazirlik=""
gecici_manifest=""
gunluk_acildi=0
kurulan_yollar=()
kurulacak_adlar=()
kurulacak_ozetler=()
tamamlandi=0

temizle() {
    local sonuc="$?" dosya
    trap - EXIT
    if [[ "$tamamlandi" -ne 1 && ${#kurulan_yollar[@]} -gt 0 ]]; then
        for dosya in "${kurulan_yollar[@]}"; do rm -f "$dosya"; done
    fi
    [[ -z "$hazirlik" ]] || rm -rf "$hazirlik"
    [[ -z "$gecici_manifest" ]] || rm -f "$gecici_manifest"
    # Günlük en son silinir: buraya kadar gelinmişse geri alma ya da kurulum tamdır.
    [[ "$gunluk_acildi" -ne 1 ]] || rm -f "$gunluk"
    exit "$sonuc"
}
trap temizle EXIT
# Günlük her şeyden önce ve var olanı ezmeden açılır; aynı anda ikinci kurulumu da durdurur.
( set -o noclobber; printf '# zee-kurulum-gunlugu-1\nsurec\t%s\nhedef\t%s\n' "$$" "$hedef" > "$gunluk" ) 2>/dev/null || {
    echo "Kurulum günlüğü açılamadı: $gunluk" >&2; exit 1; }
gunluk_acildi=1
mkdir "$hedef/.zee-kurulum.hazirlik" 2>/dev/null || {
    echo "$hedef/.zee-kurulum.hazirlik zaten var; kurulum başlatılmadı." >&2; exit 1; }
hazirlik="$hedef/.zee-kurulum.hazirlik"
printf 'hazirlik\n' >> "$gunluk"
( set -o noclobber; : > "$veri/.zee-kurulum-manifest.gecici" ) 2>/dev/null || {
    echo "$veri/.zee-kurulum-manifest.gecici zaten var; kurulum başlatılmadı." >&2; exit 1; }
gecici_manifest="$veri/.zee-kurulum-manifest.gecici"
printf 'gecici\n' >> "$gunluk"
printf '# zee-kurulum-1\n# dosya\tsha256\tkaynak_git_sha\n' >> "$gecici_manifest"

while IFS= read -r satir || [[ -n "$satir" ]]; do
    [[ -z "$satir" ]] && continue
    beklenen="${satir%%  *}"
    ad="${satir##*  }"
    case "$ad" in dil | dil.exe | dillsp | dillsp.exe) ;; *) continue ;; esac
    [[ "$beklenen" =~ ^[0-9a-f]{64}$ ]] || { echo "SHA256SUMS özeti geçersiz: $ad" >&2; exit 1; }
    if [[ -e "$hazirlik/$ad" ]]; then
        echo "SHA256SUMS içinde yinelenen ad: $ad" >&2; exit 1
    fi
    kaynak="$artefakt/$ad"
    [[ -f "$kaynak" ]] || { echo "Artefaktta $ad yok." >&2; exit 1; }
    if [[ -e "$hedef/$ad" || -L "$hedef/$ad" ]]; then
        echo "$hedef/$ad zaten var; kaldırmadan üzerine yazılmaz." >&2; exit 1
    fi
    install -m 0755 "$kaynak" "$hazirlik/$ad"
    bulunan="$(ozet_hesapla "$hazirlik/$ad")"
    if [[ "$bulunan" != "$beklenen" ]]; then
        echo "SHA-256 uyuşmuyor: $ad (beklenen $beklenen, bulunan $bulunan); kurulum iptal." >&2
        exit 1
    fi
    # macOS: tarayıcıdan inen artefaktın karantina işareti ad-hoc imzalı ikiliyi Gatekeeper'a
    # öldürtür (SIGKILL). Yalnız SHA-256 doğrulanmış kopyadan, yalnız bu işaret kaldırılır.
    if [[ "$(uname -s)" == Darwin ]] && command -v xattr >/dev/null 2>&1; then
        xattr -d com.apple.quarantine "$hazirlik/$ad" 2>/dev/null || true
    fi
    kitaplik_denetle "$hazirlik/$ad" "$ad"
    kurulacak_adlar+=("$ad")
    kurulacak_ozetler+=("$bulunan")
    printf '%s\t%s\t%s\n' "$hedef/$ad" "$bulunan" "$git_sha" >> "$gecici_manifest"
done < "$artefakt/SHA256SUMS"
if [[ ${#kurulacak_adlar[@]} -eq 0 ]]; then
    echo "SHA256SUMS içinde dil/dillsp girdisi yok." >&2; exit 1
fi

# Yayından önce ne yayımlanacağı günlüğe yazılır; `son` satırı listenin tam olduğunu söyler.
{
    for i in "${!kurulacak_adlar[@]}"; do
        printf 'dosya\t%s\t%s\n' "${kurulacak_ozetler[$i]}" "${kurulacak_adlar[$i]}"
    done
    printf 'son\n'
} >> "$gunluk"
for ad in "${kurulacak_adlar[@]}"; do
    # Hard link aynı hedef dosya sisteminde oluşturulur; var olan dosya ezilmez.
    [[ ! -e "$hedef/$ad" && ! -L "$hedef/$ad" ]] || { echo "$hedef/$ad zaten var; kaldırmadan üzerine yazılmaz." >&2; exit 1; }
    ln "$hazirlik/$ad" "$hedef/$ad"
    kurulan_yollar+=("$hedef/$ad")
done
# Manifestin yayınlanması da no-clobber'dır ve kendi veri dosya sistemindedir.
[[ ! -e "$manifest" && ! -L "$manifest" ]] || { echo "Kurulum manifesti zaten var." >&2; exit 1; }
ln "$gecici_manifest" "$manifest"
tamamlandi=1
echo "Kuruldu (${#kurulan_yollar[@]} ikili) → $hedef; manifest: $manifest"
case ":$PATH:" in *":$hedef:"*) ;; *) echo "Not: $hedef PATH içinde değil; kabuğuna ekle." ;; esac
