#!/usr/bin/env bash
# Uzak komutlardaki değerler bilerek istemci tarafında genişletilir; biçimleri
# aşağıda doğrulanır.
# shellcheck disable=SC2029
# zeedili.com içerik dağıtımı — yerel taraf.
#
# Kullanım:
#   DIL_BIN=<dil> dagit.sh [--kuru] <host>
#   ZEE_SUNUCU=<host> DIL_BIN=<dil> dagit.sh [--kuru]
#
# <host> bir SSH bağlantı adıdır (ssh yapılandırmandaki takma ad); açık depoya
# yazılmaz. Akış:
#   1. yerel kapılar: scripts/dogrula.sh, scripts/belgeleri-uret.sh
#   2. rsync (… .zee hariç) → <host> üzerinde her koşuda yeni açılan, adı önceden
#      bilinmeyen klasör (dağıtım kullanıcısının evi; koşu bitince silinir)
#   3. sunucuda sudo deploy/sunucu-kur.sh: yedek, içerik, sahiplik, denetle,
#      zeedili.service yeniden başlatma, yerel hazırlık (hata → yedeğe dönüş)
#   4. scripts/canli-dogrula.sh; düşerse sunucu-kur.sh --geri-al ile yedeğe dönülür
#
# --kuru: yerel kapıları ve aktarımı çalıştırmaz; yerel önkoşulları denetler,
# sunucuda salt okur `sunucu-kur.sh --kuru` önkoşul denetimini (drop-in'deki
# dil ikilisi, birim bayrakları, site kökü) koşar ve planı yazar.
set -euo pipefail

BETIK_KOKU="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
SITE_KOKU="$(cd -- "$BETIK_KOKU/.." && pwd)"
DEPO_KOKU="$(cd -- "$SITE_KOKU/../.." && pwd)"
# shellcheck source=dogfood/zeedili-com/scripts/uzak-klasor.sh
source "$BETIK_KOKU/uzak-klasor.sh"

hata() {
  echo "dagit.sh: HATA: $*" >&2
  exit 1
}

KURU=0
SUNUCU=""
while (($#)); do
  case "$1" in
    --kuru) KURU=1 ;;
    -h | --yardim)
      sed -n '5,21p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    -*) hata "bilinmeyen seçenek: $1 (yardım: --yardim)" ;;
    *)
      [[ -z "$SUNUCU" ]] || hata "tek hedef host verilebilir."
      SUNUCU="$1"
      ;;
  esac
  shift
done
SUNUCU="${SUNUCU:-${ZEE_SUNUCU:-}}"
[[ -n "$SUNUCU" ]] || hata "hedef host yok: 'dagit.sh <host>' ya da ZEE_SUNUCU=<host> ver."
[[ "$SUNUCU" != -* && "$SUNUCU" != *[[:space:]]* ]] || hata "geçersiz host: '$SUNUCU'"

export DIL_BIN="${DIL_BIN:-$DEPO_KOKU/compiler/target/release/dil}"
[[ -x "$DIL_BIN" ]] || hata "dil ikilisi yok ya da çalıştırılamaz: $DIL_BIN (DIL_BIN=<dil> ver ya da 'cargo build --release')."
for komut in ssh rsync curl dig python3 node xmllint; do
  command -v "$komut" >/dev/null 2>&1 || hata "gerekli komut yok: $komut"
done
for dosya in scripts/dogrula.sh scripts/belgeleri-uret.sh scripts/canli-dogrula.sh deploy/sunucu-kur.sh; do
  [[ -f "$SITE_KOKU/$dosya" ]] || hata "eksik dosya: $SITE_KOKU/$dosya"
done

ZAMAN="$(date -u +%Y%m%dT%H%M%SZ)"

if [[ "$KURU" -eq 1 ]]; then
  echo "[kuru] yerel: DIL_BIN=$DIL_BIN bash scripts/dogrula.sh; bash scripts/belgeleri-uret.sh"
  echo "[kuru] aktarım: rsync -az --delete --delete-excluded --exclude .zee ./ $SUNUCU:<yeni-klasör>/"
  echo "[kuru] sunucu: sudo bash <yeni-klasör>/deploy/sunucu-kur.sh --zaman $ZAMAN <yeni-klasör>"
  echo "[kuru] sonra: bash scripts/canli-dogrula.sh (düşerse sunucu-kur.sh --geri-al $ZAMAN); <yeni-klasör> silinir"
  echo "[kuru] sunucu önkoşul denetimi (salt okur):"
  ssh "$SUNUCU" "bash -s -- --kuru --zaman '$ZAMAN'" <"$SITE_KOKU/deploy/sunucu-kur.sh" ||
    hata "sunucu önkoşulları sağlanmıyor (yukarıdaki sunucu-kur.sh iletisine bak)."
  echo "[kuru] tamam; hiçbir şey değiştirilmedi."
  exit 0
fi

bash "$BETIK_KOKU/dogrula.sh" || hata "scripts/dogrula.sh başarısız; dağıtım yapılmadı."
bash "$BETIK_KOKU/belgeleri-uret.sh" || hata "scripts/belgeleri-uret.sh başarısız; dağıtım yapılmadı."

uzak_klasor_ac "$SUNUCU" || hata "$SUNUCU üzerinde aktarım klasörü açılamadı."
trap uzak_klasor_sil EXIT
UZAK_KUR="$UZAK_KOK/deploy/sunucu-kur.sh"
rsync -az --delete --delete-excluded --exclude .zee "$SITE_KOKU/" "$SUNUCU:$UZAK_KOK/" ||
  hata "aktarım başarısız: $SUNUCU:$UZAK_KOK"
ssh -t "$SUNUCU" "sudo bash '$UZAK_KUR' --zaman '$ZAMAN' '$UZAK_KOK'" ||
  hata "sunucu-kur.sh başarısız; sunucu betiği yedeğe döndüyse çıktısında 'Geri alındı' yazar."

if ! bash "$BETIK_KOKU/canli-dogrula.sh"; then
  echo "dagit.sh: canlı doğrulama düştü; yedeğe dönülüyor ($ZAMAN)." >&2
  ssh -t "$SUNUCU" "sudo bash '$UZAK_KUR' --geri-al '$ZAMAN'" ||
    hata "geri alma da başarısız; elle müdahale gerekli (yedek zamanı $ZAMAN)."
  hata "canlı doğrulama başarısız; içerik $ZAMAN yedeğine geri alındı."
fi
echo "zeedili.com dağıtımı tamam ($SUNUCU, yedek zamanı $ZAMAN)."
