#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked --features desktop --target x86_64-pc-windows-gnu
flags=()
if [[ ${CORE:-0} == 1 ]]; then flags+=(-DCORE); fi
makensis -V2 "${flags[@]}" "-DOUT=${1:-$PWD/target/DISARGENCY-Windows-x64-Setup.exe}" windows/field.nsi
