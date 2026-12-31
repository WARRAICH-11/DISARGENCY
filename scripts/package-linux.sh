#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --features desktop
out=${1:-"$PWD/target/DISARGENCY-Linux-x86_64.tar.gz"}
root=$(mktemp -d)
app=$root/DISARGENCY
mkdir -p "$app"/{models,scripts}
cp target/release/{field,libdisargency.so} LICENSE GUIDE.md "$app"
cp vendor/tinyasr/LICENSE "$app/LICENSE-tinyasr"
cp models/{en-es-it-pt.tzf,fr-de.tzf,silero_vad.onnx,tinylid.bin} "$app/models"
cp scripts/{install-extras.sh,language.py,sync.py} "$app/scripts"
cat > "$app/Start" <<'LAUNCH'
#!/bin/sh
set -eu
umask 077
cd "$(dirname "$0")"
exec ./field
LAUNCH
chmod +x "$app/Start"
tar -C "$root" -czf "$out" DISARGENCY
