#!/usr/bin/env bash
# K-552: SMTP sınama kökü kümesini yeniden üretir. Ağa çıkmaz.
# Kullanım: bash uret.sh <boş çıktı klasörü> [başlangıç YYYYMMDD]
# OpenSSL 3.4 ya da yenisi gerekir (`x509 -not_before/-not_after`).
# Geçerli yapraklar 395 gün yaşar: macOS istemcisi daha uzun ömürlü sunucu
# sertifikasını reddeder. Kök anahtarı yalnız geçici klasörde yaşar ve silinir;
# her koşu yeni anahtar ve yeni SHA-256 verir (README.md, "Yenileme").
set -euo pipefail
cikti="${1:?Kullanım: bash uret.sh <boş çıktı klasörü> [başlangıç YYYYMMDD]}"
bas="${2:-20261201}"
mkdir -p "$cikti"
[[ -z "$(ls -A "$cikti")" ]] || { echo 'Çıktı klasörü boş olmalı.' >&2; exit 2; }
cikti="$(cd "$cikti" && pwd)"
umask 077
is="$(mktemp -d)"
trap 'rm -rf "$is"' EXIT
cd "$is"

son="$(python3 -c 'import sys,datetime as d; print((d.datetime.strptime(sys.argv[1],"%Y%m%d")+d.timedelta(days=395)).strftime("%Y%m%d"))' "$bas")"
GECERLI=(-not_before "${bas}000000Z" -not_after "${son}000000Z")
PAROLA='zee-fixture'
q() { openssl "$@" 2>/dev/null; }

q req -x509 -newkey rsa:2048 -nodes -keyout kok.key -out kok.pem \
    -not_before "${bas}000000Z" -not_after 20461201000000Z \
    -subj '/CN=zee sinama smtp koku' \
    -addext 'basicConstraints=critical,CA:TRUE' -addext 'keyUsage=critical,keyCertSign,cRLSign'

# yaprak <ad> <CN> <SAN> <tarih seçenekleri…>
yaprak() {
    local ad="$1" cn="$2" san="$3"
    shift 3
    q req -newkey rsa:2048 -nodes -keyout "$ad.key" -out "$ad.csr" -subj "/CN=$cn"
    printf 'basicConstraints=CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\nsubjectAltName=%s\n' "$san" > "$ad.ext"
    q x509 -req -in "$ad.csr" -CA kok.pem -CAkey kok.key -CAcreateserial -out "$ad.pem" \
        -extfile "$ad.ext" "$@"
    # macOS ve Windows içe aktarımının okuduğu eski PKCS12 şifrelemesi.
    q pkcs12 -export -passout "pass:$PAROLA" -inkey "$ad.key" -in "$ad.pem" \
        -certpbe PBE-SHA1-3DES -keypbe PBE-SHA1-3DES -macalg sha1 -out "$cikti/$ad.p12"
}

YEREL='DNS:localhost,IP:127.0.0.1,IP:::1'
yaprak gecerli localhost "$YEREL" "${GECERLI[@]}"
yaprak yanlis-ad example.invalid 'DNS:example.invalid' "${GECERLI[@]}"
yaprak suresi-dolmus localhost "$YEREL" -not_before 20250101000000Z -not_after 20250201000000Z
cp kok.pem "$cikti/kok.pem"

openssl verify -CAfile kok.pem gecerli.pem yanlis-ad.pem >&2
echo "Geçerli yaprakların bitişi: $son" >&2
(cd "$cikti" && shasum -a 256 kok.pem ./*.p12)
