#!/usr/bin/env bash
# Uzak komutlardaki değerler bilerek istemci tarafında genişletilir; biçimleri
# aşağıda doğrulanır.
# shellcheck disable=SC2029
# zeedili.com ilk yayın ve sertifika — yerel taraf.
#
# Kullanım: DIL_BIN=<dil> yayina-al.sh <host>   (ya da ZEE_SUNUCU=<host>)
# Sunucuda deploy/yayina-al.sh'a aktarılanlar: ZEE_CF_KIMLIGI, ZEE_ORIGIN_IP ve
# dil drop-in'i henüz yoksa ZEE_DIL_IKILISI ve ZEE_SITE_KOKU. Sonraki içerik dağıtımları dagit.sh.
set -euo pipefail

BETIK_KOKU="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
SITE_KOKU="$(cd -- "$BETIK_KOKU/.." && pwd)"
DEPO_KOKU="$(cd -- "$SITE_KOKU/../.." && pwd)"
# shellcheck source=dogfood/zeedili-com/scripts/uzak-klasor.sh
source "$BETIK_KOKU/uzak-klasor.sh"
# Yerel/kurumsal çözücü negatif yanıtı önbellekte tutabilir; herkese açık çözücü sorulur.
COZUCU="${ZEE_DNS_COZUCU:-1.1.1.1}"

hata() {
  echo "yayina-al.sh: HATA: $*" >&2
  exit 1
}

SUNUCU="${1:-${ZEE_SUNUCU:-}}"
[[ -n "$SUNUCU" ]] || hata "hedef host yok: 'yayina-al.sh <host>' ya da ZEE_SUNUCU=<host> ver."
[[ "$SUNUCU" != -* && "$SUNUCU" != *[[:space:]]* ]] || hata "geçersiz host: '$SUNUCU'"
export DIL_BIN="${DIL_BIN:-$DEPO_KOKU/compiler/target/release/dil}"
[[ -x "$DIL_BIN" ]] || hata "dil ikilisi yok ya da çalıştırılamaz: $DIL_BIN (DIL_BIN=<dil> ver)."
[[ -n "${ZEE_CF_KIMLIGI:-}" ]] || hata "sunucudaki Cloudflare kimlik dosyasını ZEE_CF_KIMLIGI ile ver."
[[ -n "${ZEE_ORIGIN_IP:-}" ]] || hata "origin adresini ZEE_ORIGIN_IP ile ver."
for deger in "$ZEE_CF_KIMLIGI" "$ZEE_ORIGIN_IP" "${ZEE_DIL_IKILISI:-}" "${ZEE_SITE_KOKU:-}"; do
  [[ "$deger" =~ ^[A-Za-z0-9._/:-]*$ ]] || hata "geçersiz karakter içeren değer: '$deger'"
done

bash "$BETIK_KOKU/dogrula.sh"
bash "$BETIK_KOKU/belgeleri-uret.sh"

for ad in zeedili.com www.zeedili.com; do
  if [[ -z "$(dig +short @"$COZUCU" A "$ad" | head -1)" ]]; then
    hata "$ad henüz çözülmüyor (Cloudflare'de proxy'li A kaydı gerekir)."
  fi
done

uzak_klasor_ac "$SUNUCU" || hata "$SUNUCU üzerinde aktarım klasörü açılamadı."
trap uzak_klasor_sil EXIT
rsync -az --delete --delete-excluded --exclude .zee "$SITE_KOKU/" "$SUNUCU:$UZAK_KOK/"
ssh -t "$SUNUCU" "sudo env ZEE_CF_KIMLIGI='$ZEE_CF_KIMLIGI' ZEE_ORIGIN_IP='$ZEE_ORIGIN_IP' ZEE_DIL_IKILISI='${ZEE_DIL_IKILISI:-}' ZEE_SITE_KOKU='${ZEE_SITE_KOKU:-}' bash '$UZAK_KOK/deploy/yayina-al.sh' '$UZAK_KOK'"

bash "$BETIK_KOKU/canli-dogrula.sh"
