#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --features desktop
out=${1:-"$PWD/target/DISARGENCY-Linux-x86_64.tar.gz"}
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
app=$root/DISARGENCY
mkdir -p "$app"/{models,scripts}
cp assets/OFL.txt "$app"
cp target/release/{field,libdisargency.so} LICENSE GUIDE.md "$app"
cp vendor/tinyasr/LICENSE "$app/LICENSE-tinyasr"
cp models/{en-es-it-pt.tzf,hi-mr-ur.tzf,silero_vad.onnx,tinylid.bin} "$app/models"
if [[ ${CORE:-0} != 1 ]]; then cp models/{ar,fr-de}.tzf "$app/models/"; fi
cp scripts/{install-extras.sh,language.py,sync.py} "$app/scripts"
cat > "$app/Start" <<'LAUNCH'
#!/bin/sh
set -eu
umask 077
cd "$(dirname "$0")"
exec ./field
LAUNCH
chmod +x "$app/Start"
epoch=${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct 2>/dev/null || echo 0)}
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$epoch" \
    --mode='u+rwX,go-rwx' -C "$root" -czf "$out" DISARGENCY
