#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
mkdir -p models
cd models
fetch(){
 curl -fsSL --retry 3 "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models/$1.gz" -o "$1.gz"
 if command -v sha256sum >/dev/null; then echo "$2  $1.gz" | sha256sum -c -; else echo "$2  $1.gz" | shasum -a 256 -c -; fi
 gzip -dc "$1.gz" > "$1.tmp"
 mv "$1.tmp" "$1"
}
fetch tinylid.bin 3c5a84e8ef21c8245f07a9fe1f3ea2c0bf1366b2a2db7ecc26668d491ecf8e79
fetch silero_vad.onnx 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13
fetch en-es-it-pt.tzf 7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20
fetch fr-de.tzf bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226
fetch hi-mr-ur.tzf 5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840
fetch ar.tzf 5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4
