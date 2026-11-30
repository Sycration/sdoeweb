#!/usr/bin/env bash
# builds anonymized release binaries for every supported target into dist/
set -euo pipefail

cd "$(dirname "$0")/.."
root="$PWD"
NDK="${ANDROID_NDK_HOME:-$HOME/Android/ndk/android-ndk-r27c}"

export SOURCE_DATE_EPOCH=0
export ZERO_AR_DATE=1
export CARGO_ENCODED_RUSTFLAGS="$(printf '%s\x1f%s\x1f%s\x1f%s\x1f%s\x1f%s' \
  --remap-path-prefix="$root=/build" \
  --remap-path-prefix="${CARGO_HOME:-$HOME/.cargo}=/cargo" \
  --remap-path-prefix="$(rustc --print sysroot)=/rust" \
  --remap-path-prefix="$HOME=/home" \
  -Cstrip=symbols \
  -Ccodegen-units=1)"
export CARGO_TARGET_DIR="$root/target/release-build"

mkdir -p dist
rm -f dist/*

zigbuild_targets=(
  x86_64-unknown-linux-gnu.2.17
  aarch64-unknown-linux-gnu.2.17
  x86_64-pc-windows-gnu
  aarch64-pc-windows-gnullvm
  x86_64-apple-darwin
  aarch64-apple-darwin
)
ndk_targets=(x86_64 arm64-v8a)
ndk_triples=(x86_64-linux-android aarch64-linux-android)

pack() { # triple binary-name
  local out="dist/sdoeweb-$1"
  [[ "$2" == *.exe ]] && out+=".exe"
  cp "$CARGO_TARGET_DIR/${1}/release/$2" "$out"
  touch -d @0 "$out"
}

base_flags="$CARGO_ENCODED_RUSTFLAGS"
for t in "${zigbuild_targets[@]}"; do
  triple="${t%.2.17}"
  CARGO_ENCODED_RUSTFLAGS="$base_flags"
  # the windows gnullvm std needs libunwind provided by zig
  [[ "$triple" == aarch64-pc-windows-gnullvm ]] && CARGO_ENCODED_RUSTFLAGS+=$'\x1f-Clink-arg=-lunwind'
  export CARGO_ENCODED_RUSTFLAGS
  cargo zigbuild --release --locked --target "$t"
  case "$triple" in
    *windows*) pack "$triple" sdoeweb.exe ;;
    *) pack "$triple" sdoeweb ;;
  esac
done

export ANDROID_NDK_HOME="$NDK"
export CARGO_ENCODED_RUSTFLAGS="$base_flags"
for i in "${!ndk_targets[@]}"; do
  cargo ndk --platform 24 -t "${ndk_targets[$i]}" build --release --locked
  pack "${ndk_triples[$i]}" sdoeweb
done

( cd dist && sha256sum * > SHA256SUMS && touch -d @0 SHA256SUMS )
