#!/usr/bin/env bash
# block-esp build script
# run this once inside the block-esp/ folder
# needs: macOS (for iOS target) or Linux (for desktop test build)

set -e

# install rust if missing
if ! command -v cargo &>/dev/null; then
  echo "[*] installing rust..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi

# add iOS target if missing
if ! rustup target list --installed | grep -q "aarch64-apple-ios"; then
  echo "[*] adding aarch64-apple-ios target..."
  rustup target add aarch64-apple-ios
fi

echo "[*] building..."
cargo build --release --target aarch64-apple-ios

echo ""
echo "[+] done."
echo "[+] mod dylib at: target/aarch64-apple-ios/release/libblock_esp.dylib"
echo "[+] drop libblock_esp.dylib + horizon-mod.toml into horizon's mods folder"
