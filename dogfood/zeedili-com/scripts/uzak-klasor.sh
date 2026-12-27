# shellcheck shell=bash
# Uzak komuttaki yol bilerek istemci tarafında genişletilir; biçimi doğrulanır.
# shellcheck disable=SC2029
# Dağıtım betiklerinin uzak aktarım klasörü (dagit.sh ve yayina-al.sh okur).
#
# Aktarılan betikler sudo ile çalışır. Klasör bu yüzden /tmp gibi ortak yazılabilir
# bir yerde ve bilinen bir adla açılmaz: her koşuda mktemp ile, dağıtım
# kullanıcısının evinde ve yalnız ona açık doğar, koşu bitince silinir.

UZAK_SUNUCU=""
UZAK_KOK=""
UZAK_KALIP='^/[A-Za-z0-9._/-]*/\.zeedili-aktarim\.[A-Za-z0-9]{8}$'

uzak_klasor_ac() {
  local yol
  # shellcheck disable=SC2016 # $HOME uzak kullanıcının evidir.
  yol="$(ssh "$1" 'umask 077 && mktemp -d "$HOME/.zeedili-aktarim.XXXXXXXX"')" || return 1
  [[ "$yol" =~ $UZAK_KALIP && "$yol" != *..* ]] || {
    echo "beklenmeyen aktarım klasörü yolu: '$yol'" >&2
    return 1
  }
  UZAK_SUNUCU="$1"
  UZAK_KOK="$yol"
}

uzak_klasor_sil() {
  [[ -n "$UZAK_KOK" ]] || return 0
  ssh "$UZAK_SUNUCU" "rm -rf -- '$UZAK_KOK'" ||
    echo "UYARI: aktarım klasörü silinemedi, elle sil: $UZAK_SUNUCU:$UZAK_KOK" >&2
  UZAK_KOK=""
}
