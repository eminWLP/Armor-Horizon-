#!/usr/bin/env bash
# Açık kaynak referans depolarını commit SHA'larına sabitleyerek reference/ altına indirir.
# Kullanım: bash tools/fetch_references.sh [isim]
# Lisans ve kullanım kuralları: docs/REFERANS_KAYNAKLARI.md
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/reference"
mkdir -p "$DEST"
MANIFEST=(
  "godot-3d-multiplayer-template|https://github.com/devmoreir4/godot-3d-multiplayer-template.git|51b2614fbd92e4c79a3353832256d41d79a6cf4a"
  "tanks-of-freedom-ii|https://github.com/P1X-in/tanks-of-freedom-ii.git|5d3329c2faa01e7767fbf45d73880258948eeea2"
  "gdext|https://github.com/godot-rust/gdext.git|a800399f6ae5017544a17bbb67e37c71168f404c"
  "bevy|https://github.com/bevyengine/bevy.git|d2a69a45b5ccdf3918ca5a778685b2d9dba68b71"
  "lightyear|https://github.com/cBournhonesque/lightyear.git|95ab999b288f4285a7ae53c7da85e67081534891"
  "bevy_replicon|https://github.com/projectharmonia/bevy_replicon.git|a5fad57b381f290b449522e4062c8bc9d530e798"
  "rapier|https://github.com/dimforge/rapier.git|475caa3ff4646fd9a796b67d14116256f4962bc7"
  "tungstenite-rs|https://github.com/snapview/tungstenite-rs.git|0110ba3bcd13f68624f15190a238045ff73fb8cf"
  "tracing|https://github.com/tokio-rs/tracing.git|8d4d4d6ceaba222a1fcf94d98f030d2970a26611"
  "client_rust|https://github.com/prometheus/client_rust.git|25b0609ea17316f7ab642943edab88d81fedecfb"
  "three.js|https://github.com/mrdoob/three.js.git|cc8517e9738b8bda0cf9601220c1424687698505"
  "recastnavigation|https://github.com/recastnavigation/recastnavigation.git|9f4ce64458dfae86e1239c525ddc219c4e9e06f1"
  "OwnWar|https://github.com/demindiro/OwnWar.git|a2a500991b786aed95977051fe91ac06699ff25e"
  "cargo-deny|https://github.com/EmbarkStudios/cargo-deny.git|ca5cb8e071ac185c86e4fd970b0d59d043e707b5"
  "cargo-llvm-cov|https://github.com/taiki-e/cargo-llvm-cov.git|72dbaf99c6db8ca85e6f85bf01796a679a3f6d23"
  "cargo-mutants|https://github.com/sourcefrog/cargo-mutants.git|6c720ae82a1784b84cfa06066f7b0d59ed1798d0"
  "cargo-fuzz|https://github.com/rust-fuzz/cargo-fuzz.git|5712ff1ddc90a6a05c126fc4f97cb5ec5057a884"
)
fetch_one() {
  local name="$1" url="$2" sha="$3"
  local dir="$DEST/$name"
  if [ -d "$dir/.git" ] && [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null || true)" = "$sha" ]; then
    echo "zaten güncel: $name @ ${sha:0:12}"
    return 0
  fi
  rm -rf "$dir"
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" remote add origin "$url"
  git -C "$dir" fetch -q --depth 1 origin "$sha"
  git -C "$dir" checkout -q FETCH_HEAD
  echo "indirildi: $name @ ${sha:0:12}"
}
for entry in "${MANIFEST[@]}"; do
  IFS='|' read -r name url sha <<< "$entry"
  if [ -z "${1:-}" ] || [ "$1" = "$name" ]; then
    fetch_one "$name" "$url" "$sha"
  fi
done
