#!/usr/bin/env bash
# Android build-tools 35, platform 35, JDK 21 and extracted JNA AAR.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_JAR:?}" "${BUILD_TOOLS:?}" "${JNA:?}" "${KEYSTORE:?}" "${PASSWORD_FILE:?}"
export PATH="$BUILD_TOOLS:$PATH"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work"/{classes,lib/arm64-v8a,assets}
java -m jdk.compiler/com.sun.tools.javac.Main -source 8 -target 8 -bootclasspath "$ANDROID_JAR:$BUILD_TOOLS/core-lambda-stubs.jar" -cp "$JNA/classes.jar" -d "$work/classes" android/src/main/java/org/disargency/Intake.java
d8 --release --min-api 26 --lib "$ANDROID_JAR" --output "$work" "$JNA/classes.jar" "$work"/classes/org/disargency/*.class
sed 's/<manifest /<manifest package="org.disargency" android:versionCode="4" android:versionName="1.0.0" /' android/src/main/AndroidManifest.xml >"$work/AndroidManifest.xml"
aapt2 compile --dir android/src/main/res -o "$work/res.zip"
aapt2 link -I "$ANDROID_JAR" --manifest "$work/AndroidManifest.xml" --min-sdk-version 26 --target-sdk-version 35 -o "$work/app.apk" "$work/res.zip"
if [[ ${CORE:-0} != 1 ]]; then cp models/{ar,fr-de}.tzf "$work/assets/"; fi
cp assets/{phrases.tsv,field.png} models/{tinylid.bin,silero_vad.onnx,en-es-it-pt.tzf,hi-mr-ur.tzf} "$work/assets/"
cp "$JNA/jni/arm64-v8a/libjnidispatch.so" target/aarch64-linux-android/release/libdisargency.so "$work/lib/arm64-v8a/"
(cd "$work"; zip -q app.apk classes.dex assets/*; zip -0q app.apk lib/arm64-v8a/*)
zipalign -P 16 -f 4 "$work/app.apk" "$work/aligned.apk"
apk=${1:-"$PWD/target/disargency-arm64.apk"}
apksigner sign --ks "$KEYSTORE" --ks-pass "file:$PASSWORD_FILE" --out "$apk" "$work/aligned.apk"
verification=$(apksigner verify --verbose --print-certs "$apk")
printf '%s\n' "$verification"
if [[ -n "${EXPECTED_SIGNER:-}" ]]; then
  signer=$(awk '/^Signer #1 certificate SHA-256 digest:/ {print $NF}' <<<"$verification")
  [[ "$signer" == "$EXPECTED_SIGNER" ]] || { echo "Unexpected APK signing certificate" >&2; exit 1; }
fi
zipalign -c -P 16 4 "$apk"
aapt dump badging "$apk" | head -n 18 || test $? -eq 141
