#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -m venv .venv
.venv/bin/python -m pip install ctranslate2==4.9.5 sentencepiece==0.2.3 sherpa-onnx==2.0.4
mkdir -p models/en_es
cd models
curl --retry 2 -fsSL https://argos-net.com/v1/translate-en_es-1_0.argosmodel -o translation.zip
echo "d698d0ef87ad70d5d184b7fa6965905bf4368f09a2bb9ffb165a79bac96af0c4  translation.zip" | sha256sum -c -
unzip -oq translation.zip 'en_es/model/*' 'en_es/sentencepiece.model' 'en_es/README.md'
curl --retry 2 -fsSL https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx -o speaker.tmp
echo "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b  speaker.tmp" | sha256sum -c -
mv speaker.tmp speaker.onnx
