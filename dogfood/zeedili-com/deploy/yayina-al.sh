#!/usr/bin/env bash
set -euo pipefail

# zeedili.com ilk yayın ve sertifika kapısı (sunucu tarafı, root).
#
# Kullanım: yayina-al.sh <kaynak-dizini>
#   ZEE_CF_KIMLIGI   özel certbot Cloudflare kimlik dosyası (zorunlu)
#   ZEE_ORIGIN_IP    origin adresi, son HTTPS denetimi için (zorunlu)
#   ZEE_DIL_IKILISI  sürümlü dil ikilisi (ör. /usr/local/lib/zee/dil-<sha7>) ve
#   ZEE_SITE_KOKU    site kökü; ikisi yalnız dil drop-in'i henüz yoksa
#                    (ilk kurulum) zorunludur. Drop-in varsa ikisi de oradan okunur.
#
# 80/443 yalnız Cloudflare'e açıktır; DNS kayıtları Cloudflare proxy'li olmalıdır.
# Bu yüzden HTTP-01 değil, DNS-01 kullanılır; yenileme de aynı yoldan olur.
# Var olan birimler ve drop-in değiştirilmez (canlıdaki yerel ayarlar korunur);
# içerik dağıtımı sunucu-kur.sh'tadır.

hata() {
  echo "yayina-al.sh: HATA: $*" >&2
  exit 1
}

[[ "$(id -u)" -eq 0 ]] || hata "root yetkisiyle çalıştırılmalı."

KAYNAK_KOKU="${1:-}"
[[ -n "$KAYNAK_KOKU" ]] || hata "kaynak dizini yok: yayina-al.sh <kaynak-dizini>"
SITE_KOKU="${ZEE_SITE_KOKU:-}"
SITE_KULLANICI="${ZEE_SITE_KULLANICI:-zeedili}"
DROPIN="${ZEE_DIL_DROPIN:-/etc/systemd/system/zeedili.service.d/dil.conf}"
NGINX_HEDEF=/etc/nginx/sites-available/zeedili.com
CF_KIMLIGI="${ZEE_CF_KIMLIGI:-}"
ORIGIN_IP="${ZEE_ORIGIN_IP:-}"
KUR="$KAYNAK_KOKU/deploy/sunucu-kur.sh"

[[ -n "$CF_KIMLIGI" ]] || hata "özel Cloudflare kimlik dosyasını ZEE_CF_KIMLIGI ile belirt."
[[ -f "$CF_KIMLIGI" ]] || hata "Cloudflare kimlik dosyası yok: $CF_KIMLIGI"
[[ -n "$ORIGIN_IP" ]] || hata "özel origin adresini ZEE_ORIGIN_IP ile belirt."
[[ -f "$KAYNAK_KOKU/proje.dil" && -f "$KUR" ]] || hata "kaynak eksik (proje.dil, deploy/sunucu-kur.sh): $KAYNAK_KOKU"
for komut in certbot nginx systemctl curl openssl getent; do
  command -v "$komut" >/dev/null 2>&1 || hata "gerekli komut yok: $komut"
done
ILK_KURULUM=0
if [[ ! -f "$DROPIN" ]]; then
  ILK_KURULUM=1
  [[ -n "${ZEE_DIL_IKILISI:-}" ]] || hata "dil drop-in'i yok ($DROPIN); sürümlü ikiliyi ZEE_DIL_IKILISI ile ver."
  [[ "$ZEE_DIL_IKILISI" == /* && -x "$ZEE_DIL_IKILISI" ]] || hata "ZEE_DIL_IKILISI mutlak ve çalıştırılabilir olmalı: $ZEE_DIL_IKILISI"
  [[ "$SITE_KOKU" == /?* && "$SITE_KOKU" != *[[:space:]]* ]] || hata "ilk kurulumda site kökünü ZEE_SITE_KOKU ile mutlak yol olarak ver."
else
  SITE_KOKU="$(ZEE_SITE_KOKU="$SITE_KOKU" ZEE_DIL_DROPIN="$DROPIN" bash "$KUR" --site-koku)"
fi

for ad in zeedili.com www.zeedili.com; do
  [[ -n "$(getent ahostsv4 "$ad" | awk 'NR==1{print $1}')" ]] || hata "DNS hazır değil: $ad çözülmüyor."
done

certbot certonly --dns-cloudflare \
  --dns-cloudflare-credentials "$CF_KIMLIGI" \
  --dns-cloudflare-propagation-seconds 30 \
  --cert-name zeedili.com \
  --domains zeedili.com,www.zeedili.com \
  --non-interactive --agree-tos --keep-until-expiring

if ! id "$SITE_KULLANICI" >/dev/null 2>&1; then
  useradd --system --home-dir "$SITE_KOKU" --shell /usr/sbin/nologin "$SITE_KULLANICI"
fi
install -d -o "$SITE_KULLANICI" -g "$SITE_KULLANICI" -m 0755 "$SITE_KOKU"
install -d -o "$SITE_KULLANICI" -g "$SITE_KULLANICI" -m 0700 "$SITE_KOKU/.zee"

for birim in zeedili.socket zeedili.service; do
  if [[ ! -f "/etc/systemd/system/$birim" ]]; then
    install -m 0644 "$KAYNAK_KOKU/deploy/$birim" "/etc/systemd/system/$birim"
  fi
done
if [[ "$ILK_KURULUM" -eq 1 ]]; then
  install -d -m 0755 "$(dirname -- "$DROPIN")"
  # K-343: işçi grubu ve soket bayrakları; sunucu-kur.sh aynı bayrakları denetler.
  {
    printf '[Service]\n'
    printf 'WorkingDirectory=%s\n' "$SITE_KOKU"
    printf 'ReadWritePaths=%s/.zee\n' "$SITE_KOKU"
    printf 'ExecStart=\n'
    printf 'ExecStart=%s çalıştır --web-proxy https://zeedili.com --web-worker-port 8126 --web-oran-deposu bellek --web-oran-doluluk en-eski --web-isci-sayisi 4 --web-systemd-soketi %s\n' \
      "$ZEE_DIL_IKILISI" "$SITE_KOKU"
  } >"$DROPIN"
  chmod 0644 "$DROPIN"
fi
systemctl daemon-reload
systemctl enable zeedili.socket zeedili.service
if ! systemctl is-active --quiet zeedili.socket; then
  # Tek seferlik geçiş: eski tek süreçli worker 8126'yı kendisi tutuyorsa soket
  # bağlanamaz. Yalnız bu ilk geçişte kısa bir kesinti olur.
  systemctl stop zeedili.service
  systemctl start zeedili.socket
fi

ZEE_SITE_KOKU="$SITE_KOKU" ZEE_DIL_DROPIN="$DROPIN" bash "$KUR" "$KAYNAK_KOKU"

ANA_SAYFA="$(curl --fail --silent --max-time 3 \
  -H 'Host: zeedili.com' \
  -H 'Forwarded: for=127.0.0.1;proto=https;host=zeedili.com' \
  http://127.0.0.1:8126/)"
JSON_LD="$(printf '%s' "$ANA_SAYFA" | sed -n "s/.*<script type='application\/ld+json'>\(.*\)<\/script>.*/\1/p")"
[[ -n "$JSON_LD" ]] || hata "çalışan sayfadan JSON-LD içeriği çıkarılamadı."
JSON_LD_HASH="sha256-$(printf '%s' "$JSON_LD" | openssl dgst -sha256 -binary | openssl base64 -A)"

sed -e "s|__JSON_LD_HASH__|'$JSON_LD_HASH'|g" -e "s|__SITE_KOKU__|$SITE_KOKU|g" \
  "$KAYNAK_KOKU/deploy/nginx.zeedili.conf" >"$NGINX_HEDEF"
ln -sfn "$NGINX_HEDEF" /etc/nginx/sites-enabled/zeedili.com
nginx -t
systemctl reload nginx

curl --fail --silent --show-error --max-time 10 \
  --resolve "zeedili.com:443:$ORIGIN_IP" \
  https://zeedili.com/canli >/dev/null
echo "zeedili.com origin HTTPS yayını ve sertifikası doğrulandı."
