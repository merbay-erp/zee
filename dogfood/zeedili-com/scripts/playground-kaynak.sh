#!/usr/bin/env bash
# Playground ikilisini belirleyen kaynakların Git nesne kimlikleri (K-597).
set -euo pipefail
DEPO_KOKU="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)"
for yol in compiler/src compiler/Cargo.toml compiler/Cargo.lock; do
  kimlik="$(git -C "$DEPO_KOKU" rev-parse --verify "HEAD:$yol")"
  echo "$kimlik  $yol"
done
