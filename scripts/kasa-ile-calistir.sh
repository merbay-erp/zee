#!/usr/bin/env bash
# K-453 (RFC-0049): macOS Anahtar Zinciri'ndeki tek genel parola kaydını okur ve
# yalnız başlatılan programın ortamına verir. Değer yazdırılmaz, argümana girmez.
#   scripts/kasa-ile-calistir.sh --ad AJAN_ANAHTARI --kayit HİZMET --hesap HESAP [--kasa YOL] -- KOMUT...
# Çıkış: 2 kullanım, 3 kayıt yok, 4 izin yok ya da kasa kilitli, 5 değer
# kullanılamaz; başlatılan programın çıkış kodu olduğu gibi döner.
set -euo pipefail

kullanim() {
    echo "Kullanım: scripts/kasa-ile-calistir.sh --ad ORTAM_ADI --kayit HİZMET --hesap HESAP [--kasa YOL] -- KOMUT..." >&2
    exit 2
}

# `security -g` değeri stderr'e `password: "…"` ya da yazılamayan bayt varsa
# `password: 0x…` biçiminde yazar; kayıt özellikleri stdout'ta kalır ve atılır.
# shellcheck disable=SC2069 # stdout bilerek atılır, yalnız stderr yakalanır
kasadan_oku() {
    if [[ -n "$kasa" ]]; then
        /usr/bin/security find-generic-password -s "$kayit" -a "$hesap" -g "$kasa" 2>&1 >/dev/null
    else
        /usr/bin/security find-generic-password -s "$kayit" -a "$hesap" -g 2>&1 >/dev/null
    fi
}

calistir() {
    local ad="" kayit="" hesap="" kasa="" ham="" kod=0 deger
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --) shift; break ;;
            --ad | --kayit | --hesap | --kasa)
                [[ $# -ge 2 && -n "$2" ]] || kullanim
                case "$1" in
                    --ad) ad="$2" ;;
                    --kayit) kayit="$2" ;;
                    --hesap) hesap="$2" ;;
                    --kasa) kasa="$2" ;;
                esac
                shift 2 ;;
            *) kullanim ;;
        esac
    done
    [[ -n "$ad" && -n "$kayit" && -n "$hesap" && $# -gt 0 ]] || kullanim
    [[ "$ad" =~ ^[A-Z][A-Z0-9_]{0,63}$ ]] || { echo "Ortam adı büyük ASCII harf, rakam ve _ taşımalı." >&2; exit 2; }
    case "$ad" in
        PATH | HOME | SHELL | USER | IFS | ENV | BASH_ENV | CREDENTIALS_DIRECTORY | LD_* | DYLD_* | LC_*)
            echo "Bu ortam adı ayrılmıştır." >&2; exit 2 ;;
    esac
    # Aynı ad ortamda da varsa öncelik seçilmez (K-339 ile aynı kural).
    [[ -z "${!ad+var}" ]] || { echo "Bu ad ortamda zaten tanımlı; tek kaynak bırak." >&2; exit 2; }

    ham="$(kasadan_oku)" || kod=$?
    case "$kod" in
        0) ;;
        44) echo "Kasada bu hizmet ve hesapla kayıt yok." >&2; exit 3 ;;
        36 | 51 | 128) echo "Kasa okuma izni verilmedi ya da kasa kilitli." >&2; exit 4 ;;
        *) echo "Kasa okunamadı (security çıkış kodu $kod)." >&2; exit 4 ;;
    esac
    case "$ham" in
        'password: "'*'"') deger="${ham#password: \"}"; deger="${deger%\"}" ;;
        *) echo "Kasadaki değer boş ya da yazdırılabilir ASCII değil." >&2; exit 5 ;;
    esac
    ham=""
    [[ -n "$deger" && "${#deger}" -le 65536 && "$deger" != *$'\n'* ]] || {
        echo "Kasadaki değer boş, çok satırlı ya da 64 KiB üstünde." >&2; exit 5; }
    export "$ad=$deger"
    deger=""
    exec "$@"
}

# Test, `kasadan_oku`yu değiştirmek için dosyayı kaynak olarak okur.
[[ "${BASH_SOURCE[0]}" != "$0" ]] || calistir "$@"
