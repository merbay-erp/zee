#!/usr/bin/env bash
# zeedili.com içerik dağıtımı — sunucu tarafı (root).
#
# Kullanım:
#   sunucu-kur.sh [--zaman <T>] <kaynak-dizini>
#   sunucu-kur.sh --kuru [--zaman <T>] [<kaynak-dizini>]
#   sunucu-kur.sh --geri-al <T>
#   sunucu-kur.sh --site-koku          (drop-in'den çözülen site kökünü yazar)
#
# Akış: önkoşullar → /var/backups/zeedili-icerik-<T> yedeği → site köküne
# rsync → sahiplik → `dil denetle` (site kullanıcısıyla) → zeedili.service
# yeniden başlatma → 127.0.0.1:8126/canli hazırlığı. Yedekten sonraki herhangi
# bir adım düşerse içerik yedekten geri yüklenir ve hizmet yeniden başlatılır.
#
# dil ikilisi ve site kökü sabit yoldan değil, systemd drop-in'indeki
# ExecStart'tan okunur: ilk sözcük sürümlü ikili (/usr/local/lib/zee/dil-<sha7>),
# `--web-systemd-soketi <yol>` site köküdür (ZEE_SITE_KOKU ile ezilebilir).
#
# --kuru: yalnız okur; önkoşulları ve drop-in'i denetler, yapılacak adımları
# yazar, hiçbir şeyi değiştirmez. Root gerektirmez.
set -euo pipefail

SITE_KOKU="${ZEE_SITE_KOKU:-}"
SITE_KULLANICI="${ZEE_SITE_KULLANICI:-zeedili}"
HIZMET="${ZEE_HIZMET:-zeedili.service}"
SOKET="${ZEE_SOKET:-zeedili.socket}"
DROPIN="${ZEE_DIL_DROPIN:-/etc/systemd/system/zeedili.service.d/dil.conf}"
YEDEK_KOKU="${ZEE_YEDEK_KOKU:-/var/backups}"
CANLI_URL="${ZEE_CANLI_URL:-http://127.0.0.1:8126/canli}"
HAZIRLIK_DENEME="${ZEE_HAZIRLIK_DENEME:-120}"
NGINX_HEDEF="${ZEE_NGINX_HEDEF:-/etc/nginx/sites-available/zeedili.com}"

hata() {
  echo "sunucu-kur.sh: HATA: $*" >&2
  exit 1
}

kullanim() {
  sed -n '2,20p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

KURU=0
GERI_AL=""
ZAMAN=""
KAYNAK_KOKU=""
SITE_KOKU_YAZ=0
while (($#)); do
  case "$1" in
    --kuru) KURU=1 ;;
    --site-koku) SITE_KOKU_YAZ=1 ;;
    --zaman)
      [[ $# -ge 2 ]] || hata "--zaman bir değer ister."
      ZAMAN="$2"
      shift
      ;;
    --geri-al)
      [[ $# -ge 2 ]] || hata "--geri-al yedek zamanı ister (ör. 20261207T101500Z)."
      GERI_AL="$2"
      shift
      ;;
    -h | --yardim)
      kullanim
      exit 0
      ;;
    -*) hata "bilinmeyen seçenek: $1" ;;
    *)
      [[ -z "$KAYNAK_KOKU" ]] || hata "tek kaynak dizini verilebilir."
      KAYNAK_KOKU="$1"
      ;;
  esac
  shift
done
if [[ -z "$KAYNAK_KOKU" && "$KURU" -eq 0 && -z "$GERI_AL" && "$SITE_KOKU_YAZ" -eq 0 ]]; then
  hata "kaynak dizini yok: sunucu-kur.sh [--zaman <T>] <kaynak-dizini>"
fi
ZAMAN="${ZAMAN:-${GERI_AL:-$(date -u +%Y%m%dT%H%M%SZ)}}"
[[ "$ZAMAN" =~ ^[0-9]{8}T[0-9]{6}Z$ ]] || hata "zaman biçimi YYYYAAGGTSSDDSSZ olmalı: '$ZAMAN'."
YEDEK="$YEDEK_KOKU/zeedili-icerik-$ZAMAN"
NGINX_YEDEK="$YEDEK_KOKU/zeedili-nginx-$ZAMAN.conf"

# Drop-in'deki son boş olmayan ExecStart: ilk sözcüğü dil ikilisi,
# --web-systemd-soketi bağımsız değişkeni site köküdür. DIL ve SITE_KOKU'yu yazar.
dropin_oku() {
  [[ -r "$DROPIN" ]] || hata "dil drop-in'i okunamıyor: $DROPIN (ExecStart=<dil-ikilisi> çalıştır ... içermeli)."
  local satir exec="" ikili kelime onceki="" dropin_site=""
  while IFS= read -r satir || [[ -n "$satir" ]]; do
    satir="${satir#"${satir%%[![:space:]]*}"}"
    if [[ "$satir" == ExecStart=* ]]; then
      satir="${satir#ExecStart=}"
      satir="${satir#[-@:+!]}"
      if [[ -n "${satir// /}" ]]; then exec="$satir"; fi
    fi
  done <"$DROPIN"
  [[ -n "$exec" ]] || hata "$DROPIN içinde boş olmayan ExecStart yok."
  ikili="${exec%% *}"
  [[ "$ikili" == /* ]] || hata "drop-in ExecStart ikilisi mutlak yol değil: '$ikili'."
  [[ -x "$ikili" ]] || hata "drop-in'deki dil ikilisi yok ya da çalıştırılamaz: $ikili"
  for kelime in $exec; do
    if [[ "$onceki" == --web-systemd-soketi ]]; then dropin_site="$kelime"; fi
    onceki="$kelime"
  done
  DIL="$ikili"
  if [[ -z "$SITE_KOKU" ]]; then
    [[ -n "$dropin_site" ]] || hata "drop-in ExecStart '--web-systemd-soketi <site-kökü>' taşımıyor; site kökü belirlenemedi ($DROPIN)."
    SITE_KOKU="$dropin_site"
  fi
  [[ "$SITE_KOKU" == /?* && "$SITE_KOKU" != *[[:space:]]* ]] || hata "site kökü mutlak yol olmalı: '$SITE_KOKU'."
}

ortak_onkosullar() {
  local komut
  for komut in rsync systemctl curl find openssl; do
    command -v "$komut" >/dev/null 2>&1 || hata "gerekli komut yok: $komut"
  done
  id "$SITE_KULLANICI" >/dev/null 2>&1 || hata "site kullanıcısı yok: $SITE_KULLANICI (ilk kurulum: deploy/yayina-al.sh)."
  dropin_oku
  [[ -d "$SITE_KOKU" ]] || hata "site kökü yok: $SITE_KOKU (ilk kurulum: deploy/yayina-al.sh)."
}

# K-343: işçi grubu ve soket bayrakları etkin ExecStart'ta olmalı; drop-in'deki
# ikili de etkin birimde görünmeli (daemon-reload unutulmuşsa yakalanır).
birim_onkosullari() {
  local etkin bayrak
  etkin="$(systemctl show --property=ExecStart --value "$HIZMET" 2>/dev/null || true)"
  [[ -n "$etkin" ]] || hata "$HIZMET etkin ExecStart okunamadı (systemctl cat $HIZMET)."
  [[ "$etkin" == *"$DIL"* ]] || hata "$HIZMET etkin ExecStart drop-in'deki ikiliyi ($DIL) taşımıyor; 'systemctl daemon-reload' gerekli olabilir."
  for bayrak in --web-isci-sayisi --web-systemd-soketi "--web-worker-port 8126"; do
    [[ "$etkin" == *"$bayrak"* ]] || hata "$HIZMET etkin ExecStart '$bayrak' taşımıyor (drop-in'i denetle: $DROPIN)."
  done
  systemctl is-active --quiet "$SOKET" || hata "$SOKET etkin değil; ilk kurulum/geçiş deploy/yayina-al.sh ile yapılır."
}

kaynak_onkosullari() {
  if [[ "$KURU" -eq 1 && ! -d "$KAYNAK_KOKU" ]]; then
    KAYNAK_KOKU="${KAYNAK_KOKU:-<kaynak-dizini>}"
    echo "[kuru] kaynak henüz aktarılmadı: $KAYNAK_KOKU (gerçek koşuda dagit.sh aktarır)."
    return 0
  fi
  [[ -d "$KAYNAK_KOKU" ]] || hata "kaynak dizini yok: $KAYNAK_KOKU"
  [[ -f "$KAYNAK_KOKU/proje.dil" ]] || hata "kaynakta proje.dil yok: $KAYNAK_KOKU"
  [[ -f "$KAYNAK_KOKU/static/site.css" ]] || hata "kaynakta static/site.css yok: $KAYNAK_KOKU"
  [[ ! -e "$KAYNAK_KOKU/.zee" ]] || hata "kaynak .zee çalışma durumu taşıyor; aktarımda dışlanmalı: $KAYNAK_KOKU/.zee"
}

# .zee çalışan işçilerin kalıcı web durumudur; işçiler orada atomik geçici
# dosya yazıp yeniden adlandırır. Özyinelemeli chown canlı trafikte bu
# dosyalarla yarışabileceği için .zee budanır.
sahiplik() {
  find "$SITE_KOKU" -path "$SITE_KOKU/.zee" -prune -o \
    -exec chown "$SITE_KULLANICI:$SITE_KULLANICI" {} +
}

hazirlik() {
  local i
  for ((i = 0; i < HAZIRLIK_DENEME; i++)); do
    if curl --fail --silent --max-time 1 \
      -H 'Host: zeedili.com' \
      -H 'Forwarded: for=127.0.0.1;proto=https;host=zeedili.com' \
      "$CANLI_URL" >/dev/null; then
      systemctl is-active --quiet "$HIZMET" && systemctl is-active --quiet "$SOKET" && return 0
    fi
    sleep 0.25
  done
  return 1
}

# Sayfadaki satır içi JSON-LD (softwareVersion içerir) içerikle değişebilir;
# CSP script-src'deki SHA-256 hash'i her dağıtımda çalışan sayfadan yenilenir.
# Nginx dosyasının geri kalanı (canlıdaki elle ayarlar dahil) değiştirilmez.
json_ld_hash() {
  local sayfa json
  sayfa="$(curl --fail --silent --max-time 3 \
    -H 'Host: zeedili.com' \
    -H 'Forwarded: for=127.0.0.1;proto=https;host=zeedili.com' \
    "${CANLI_URL%/canli}/")" || return 1
  json="$(printf '%s' "$sayfa" | sed -n "s/.*<script type='application\/ld+json'>\(.*\)<\/script>.*/\1/p")"
  [[ -n "$json" ]] || return 1
  printf 'sha256-%s\n' "$(printf '%s' "$json" | openssl dgst -sha256 -binary | openssl base64 -A)"
}

nginx_hash_yenile() {
  if [[ ! -f "$NGINX_HEDEF" ]]; then
    echo "Nginx sitesi yok ($NGINX_HEDEF); CSP hash'i atlandı (ilk yayın: deploy/yayina-al.sh)."
    return 0
  fi
  local yeni eski_sayisi
  yeni="$(json_ld_hash)" || hata "çalışan sayfadan JSON-LD hash'i çıkarılamadı."
  if grep -Fq "'$yeni'" "$NGINX_HEDEF"; then
    echo "Nginx CSP JSON-LD hash'i güncel."
    return 0
  fi
  eski_sayisi="$(grep -Eo "'sha256-[A-Za-z0-9+/=]+'" "$NGINX_HEDEF" | sort -u | wc -l | tr -d ' ')"
  [[ "$eski_sayisi" -eq 1 ]] || hata "$NGINX_HEDEF içinde tek bir 'sha256-…' CSP hash'i bekleniyordu ($eski_sayisi bulundu); elle güncelle."
  command -v nginx >/dev/null 2>&1 || hata "gerekli komut yok: nginx"
  cp -p "$NGINX_HEDEF" "$NGINX_YEDEK"
  local gecici
  gecici="$(mktemp)"
  sed -E "s|'sha256-[A-Za-z0-9+/=]+'|'$yeni'|" "$NGINX_HEDEF" >"$gecici"
  cat "$gecici" >"$NGINX_HEDEF"
  rm -f "$gecici"
  nginx -t || hata "nginx -t yeni CSP hash'iyle başarısız."
  systemctl reload nginx
  echo "Nginx CSP JSON-LD hash'i yenilendi: $yeni"
}

geri_yukle() {
  [[ -d "$YEDEK" ]] || hata "yedek yok: $YEDEK"
  echo "Geri alınıyor: $YEDEK → $SITE_KOKU" >&2
  rsync -a --delete --exclude .zee "$YEDEK/" "$SITE_KOKU/"
  sahiplik
  if [[ -f "$NGINX_YEDEK" ]]; then
    cp -p "$NGINX_YEDEK" "$NGINX_HEDEF"
    nginx -t && systemctl reload nginx
  fi
  systemctl restart "$HIZMET"
  hazirlik || hata "geri alma sonrası $CANLI_URL hazır değil; elle müdahale gerekli (yedek: $YEDEK)."
  echo "Geri alındı: $YEDEK"
}

if [[ "$SITE_KOKU_YAZ" -eq 1 ]]; then
  dropin_oku
  printf '%s\n' "$SITE_KOKU"
  exit 0
fi

if [[ "$KURU" -eq 0 && "$(id -u)" -ne 0 ]]; then
  hata "root yetkisiyle çalıştırılmalı (sudo); salt okuma denetimi için --kuru."
fi

if [[ -n "$GERI_AL" ]]; then
  ortak_onkosullar
  if [[ "$KURU" -eq 1 ]]; then
    [[ -d "$YEDEK" ]] || hata "yedek yok: $YEDEK"
    echo "[kuru] rsync -a --delete --exclude .zee $YEDEK/ $SITE_KOKU/"
    echo "[kuru] chown $SITE_KULLANICI ($SITE_KOKU, .zee hariç); systemctl restart $HIZMET"
    exit 0
  fi
  geri_yukle
  exit 0
fi

ortak_onkosullar
birim_onkosullari
kaynak_onkosullari
[[ ! -e "$YEDEK" ]] || hata "yedek zaten var: $YEDEK (farklı --zaman ver)."

if [[ "$KURU" -eq 1 ]]; then
  cat <<PLAN
[kuru] önkoşullar tamam; dil ikilisi (drop-in $DROPIN): $DIL
[kuru] site kökü: $SITE_KOKU
[kuru] 1. yedek:     rsync -a --exclude .zee $SITE_KOKU/ $YEDEK/
[kuru] 2. içerik:    rsync -a --delete --exclude .zee $KAYNAK_KOKU/ $SITE_KOKU/
[kuru] 3. sahiplik:  chown $SITE_KULLANICI:$SITE_KULLANICI ($SITE_KOKU, .zee hariç)
[kuru] 4. denetim:   sudo -u $SITE_KULLANICI $DIL denetle $SITE_KOKU
[kuru] 5. yeniden:   systemctl restart $HIZMET
[kuru] 6. hazırlık:  $CANLI_URL
[kuru] 7. nginx:     CSP JSON-LD hash'i çalışan sayfadan ($NGINX_HEDEF; değiştiyse nginx -t + reload)
[kuru] hata olursa:  sunucu-kur.sh --geri-al $ZAMAN
PLAN
  exit 0
fi

install -d -m 0700 "$YEDEK_KOKU"
rsync -a --exclude .zee "$SITE_KOKU/" "$YEDEK/"
echo "Yedek alındı: $YEDEK"

GERI_ALINACAK=1
son_durum() {
  local durum=$?
  if [[ "$durum" -ne 0 && "${GERI_ALINACAK:-0}" -eq 1 ]]; then
    GERI_ALINACAK=0
    echo "sunucu-kur.sh: dağıtım düştü (çıkış $durum); yedeğe dönülüyor." >&2
    set +e
    (geri_yukle)
    set -e
  fi
  exit "$durum"
}
trap son_durum EXIT

rsync -a --delete --exclude .zee "$KAYNAK_KOKU/" "$SITE_KOKU/"
sahiplik
sudo -u "$SITE_KULLANICI" "$DIL" denetle "$SITE_KOKU" || hata "dil denetle başarısız: $SITE_KOKU"
systemctl restart "$HIZMET"
hazirlik || hata "$HIZMET yeniden başlatıldı ama $CANLI_URL hazır olmadı."
nginx_hash_yenile

GERI_ALINACAK=0
echo "zeedili.com içeriği dağıtıldı (yedek: $YEDEK, ikili: $DIL)."
