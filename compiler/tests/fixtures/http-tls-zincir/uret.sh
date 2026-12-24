#!/usr/bin/env bash
# K-546: HTTPS ret nedeni sınama kümesini yeniden üretir. Ağa çıkmaz.
# Kullanım: bash uret.sh <boş çıktı klasörü>
# OpenSSL 3.4 ya da yenisi gerekir (`x509 -not_before/-not_after`).
# Kök ve ara anahtar yalnız geçici klasörde yaşar, üretim bitince silinir;
# her koşu yeni anahtar ve yeni SHA-256 verir (README.md, "Yenileme").
set -euo pipefail
cikti="${1:?Kullanım: bash uret.sh <boş çıktı klasörü>}"
mkdir -p "$cikti"
[[ -z "$(ls -A "$cikti")" ]] || { echo 'Çıktı klasörü boş olmalı.' >&2; exit 2; }
cikti="$(cd "$cikti" && pwd)"
umask 077
is="$(mktemp -d)"
trap 'rm -rf "$is"' EXIT
cd "$is"

GECERLI=(-not_before 20261201000000Z -not_after 20461201000000Z)
PAROLA='zee-fixture'
q() { openssl "$@" 2>/dev/null; }

q req -x509 -newkey rsa:2048 -nodes -keyout kok.key -out kok.pem "${GECERLI[@]}" \
    -subj '/CN=zee sinama zincir koku' \
    -addext 'basicConstraints=critical,CA:TRUE' -addext 'keyUsage=critical,keyCertSign,cRLSign'
q req -newkey rsa:2048 -nodes -keyout ara.key -out ara.csr -subj '/CN=zee sinama ara yayinci'
printf 'basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign,cRLSign\n' > ara.ext
q x509 -req -in ara.csr -CA kok.pem -CAkey kok.key -CAcreateserial -out ara.pem \
    -extfile ara.ext "${GECERLI[@]}"

# yaprak <ad> <CN> <SAN> <ara sertifika p12'ye girsin mi: evet|hayir> <tarih seçenekleri…>
yaprak() {
    local ad="$1" cn="$2" san="$3" ara="$4"
    shift 4
    q req -newkey rsa:2048 -nodes -keyout "$ad.key" -out "$ad.csr" -subj "/CN=$cn"
    printf 'basicConstraints=CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\nsubjectAltName=%s\n' "$san" > "$ad.ext"
    q x509 -req -in "$ad.csr" -CA ara.pem -CAkey ara.key -CAcreateserial -out "$ad.pem" \
        -extfile "$ad.ext" "$@"
    local zincir=()
    [[ "$ara" == evet ]] && zincir=(-certfile ara.pem)
    # macOS ve Windows içe aktarımının okuduğu eski PKCS12 şifrelemesi.
    q pkcs12 -export -passout "pass:$PAROLA" -inkey "$ad.key" -in "$ad.pem" \
        ${zincir[@]+"${zincir[@]}"} -certpbe PBE-SHA1-3DES -keypbe PBE-SHA1-3DES -macalg sha1 \
        -out "$cikti/$ad.p12"
}

YEREL='DNS:localhost,IP:127.0.0.1'
yaprak tam localhost "$YEREL" evet "${GECERLI[@]}"
# Aynı yaprak ve anahtar; yalnız ara sertifika pakete girmez.
q pkcs12 -export -passout "pass:$PAROLA" -inkey tam.key -in tam.pem \
    -certpbe PBE-SHA1-3DES -keypbe PBE-SHA1-3DES -macalg sha1 -out "$cikti/eksik-ara.p12"
yaprak yanlis-ad example.invalid 'DNS:example.invalid' evet "${GECERLI[@]}"
yaprak suresi-dolmus localhost "$YEREL" evet -not_before 20250101000000Z -not_after 20250201000000Z
yaprak henuz-gecerli-degil localhost "$YEREL" evet -not_before 20900101000000Z -not_after 20991231000000Z
cp kok.pem "$cikti/kok.pem"

openssl verify -CAfile kok.pem -untrusted ara.pem tam.pem yanlis-ad.pem >&2
(cd "$cikti" && shasum -a 256 kok.pem ./*.p12)
