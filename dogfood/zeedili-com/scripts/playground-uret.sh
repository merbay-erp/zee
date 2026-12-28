#!/usr/bin/env bash
set -euo pipefail

BETIK_KOKU="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
SITE_KOKU="$(cd -- "$BETIK_KOKU/.." && pwd)"
DEPO_KOKU="$(cd -- "$SITE_KOKU/../.." && pwd)"
HEDEF="$DEPO_KOKU/compiler/target/wasm32-unknown-unknown/release/dil.wasm"
CIKTI_KLASORU="$SITE_KOKU/static/playground"

# K-597: ikilinin hangi kaynaktan çıktığı kaydedilir; kaydedilmemiş kaynakla üretilmez.
if [[ -n "$(git -C "$DEPO_KOKU" status --porcelain -- compiler/src compiler/Cargo.toml compiler/Cargo.lock)" ]]; then
  echo "compiler kaynağında commit'lenmemiş değişiklik var; önce commit'leyin." >&2
  exit 1
fi

cd "$DEPO_KOKU/compiler"
# Çevrimdışı playground ile aynı yol eşlemesini kullan.
CARGO_ENCODED_RUSTFLAGS="$(printf '%s\037%s' \
  "--remap-path-prefix=$DEPO_KOKU=/zee" \
  "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo")"
export CARGO_ENCODED_RUSTFLAGS
cargo rustc --locked --release --target wasm32-unknown-unknown --lib \
  --crate-type cdylib -- -C link-arg=-zstack-size=16777216

install -d -m 0755 "$CIKTI_KLASORU"
install -m 0644 "$HEDEF" "$CIKTI_KLASORU/dil.wasm"
(cd "$CIKTI_KLASORU" && shasum -a 256 dil.wasm > dil.wasm.sha256)
node "$DEPO_KOKU/scripts/wasm-abi-denetle.mjs" "$CIKTI_KLASORU/dil.wasm"
bash "$BETIK_KOKU/playground-kaynak.sh" > "$SITE_KOKU/playground-kaynak.txt"

echo "zeedili.com playground WASM varlığı ve SHA-256 kaydı üretildi."
