# Build and test

Use stable Rust 1.101, a C toolchain and Git. See [Signing](SIGNING.md) for Android upgrade keys, the Windows publisher workflow and the Apple distribution profile. Download the eight-language pack with `bash scripts/models.sh` while online. The script checks the upstream archives against pinned SHA-256 digests. No weights, credentials or signing keys are tracked on main.

## Windows x64 installer

Use an x86-64 Linux build host with MinGW-w64 GCC (POSIX), NSIS 3.11 with amd64-unicode support and Rust. Confirm `x86_64-w64-mingw32-gcc` and `makensis` are on PATH. The script builds the Windows executable and embeds the model files with the guide and licenses.

```sh
rustup target add x86_64-pc-windows-gnu
bash scripts/package-windows.sh
```

The output is `target/DISARGENCY-Windows-x64-Setup.exe`. Use a clean Windows account or isolated Wine prefix for installer tests. Check installation, offline WAV transcription, save, unlock, upgrade, and uninstallation with a synthetic notebook.

## Linux desktop

```sh
cargo build --release --locked --features desktop
cargo run --release --locked --features desktop --bin field
bash scripts/package-linux.sh
```

Use X11 or XWayland with OpenGL. The archive is written to target. Run the extracted Start executable from a trusted directory. See [the guide](GUIDE.md) for optional models and network setup. Desktop developers running the sync tool from source must copy target/release/libdisargency.so to the project root first.

## Android ARM64

Use JDK 21, SDK platform 35, build-tools 35.0.0 and NDK r27c on Linux x86-64. Set ANDROID_HOME and ANDROID_NDK_HOME to your installations.

```sh
rustup target add aarch64-linux-android
export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export CC_aarch64_linux_android=aarch64-linux-android26-clang
export AR_aarch64_linux_android=llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android26-clang
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --locked --release --lib --target aarch64-linux-android
```

For a debug APK with Gradle 8.9, run the following.

```sh
mkdir -p android/src/main/{jniLibs/arm64-v8a,assets}
cp target/aarch64-linux-android/release/libdisargency.so android/src/main/jniLibs/arm64-v8a/
cp assets/{field.png,phrases.tsv} models/{en-es-it-pt.tzf,hi-mr-ur.tzf,ar.tzf,fr-de.tzf,silero_vad.onnx,tinylid.bin} android/src/main/assets/
gradle -p android assembleDebug
```

For the published build method, extract [JNA 5.16.0 AAR](https://repo.maven.apache.org/maven2/net/java/dev/jna/jna/5.16.0/jna-5.16.0.aar) to a clean directory and set JNA to its absolute path. Set KEYSTORE to your own single-key keystore and PASSWORD_FILE to its private password file outside the repository. This method uses javac, D8, AAPT2, zipalign and apksigner directly.

```sh
export BUILD_TOOLS="$ANDROID_HOME/build-tools/35.0.0"
export ANDROID_JAR="$ANDROID_HOME/platforms/android-35/android.jar"
bash scripts/package-android.sh
```

## iOS simulator

Download the [1.0 simulator ZIP](https://github.com/WARRAICH-11/DISARGENCY/releases/download/v1.0.0/DISARGENCY-iOS-Simulator.zip) and its [checksum](https://github.com/WARRAICH-11/DISARGENCY/releases/download/v1.0.0/DISARGENCY-iOS-Simulator.zip.sha256) on an Apple Silicon Mac with Xcode and a compatible iOS Simulator runtime. This build targets arm64 Simulator and cannot be installed on an iPhone. Open Simulator and boot one iPhone before running these commands in the download directory.

```sh
shasum -a 256 -c DISARGENCY-iOS-Simulator.zip.sha256
ditto -x -k DISARGENCY-iOS-Simulator.zip ./DISARGENCY-iOS
xcrun simctl install booted ./DISARGENCY-iOS/Disargency.app
xcrun simctl launch booted org.disargency.field
```

Use a fictional note for testing. Save a multilingual encounter and verify it after reopening the app. The [iOS workflow](.github/workflows/ios.yml) and [Swift bridge check](ios/Tests/BridgeCheck.swift) document how to repeat the automated checks from source.

## iOS source

Use macOS, Xcode, XcodeGen and a physical ARM64 test device. Configure a signing team and a unique bundle identifier in Xcode. The iOS workflow also provides an unsigned device build, a simulator launch check and a Swift test that calls Rust with the packaged models. It verifies synthetic WAV transcription and a multilingual encrypted round-trip.

```sh
rustup target add aarch64-apple-ios
cargo build --release --locked --lib --target aarch64-apple-ios
(cd ios && xcodegen generate && open Disargency.xcodeproj)
```

## Verification

Run from the repository root after fetching models. The speech smoke test uses the bundled synthetic fixture. Regenerating optional voice examples needs FFmpeg with flite. HTTPS tests use a temporary self-signed certificate and a loopback server. The optional voice test requires the extra models.

```sh
python3 tests/version.py
python3 tests/score.py
cargo fmt --check
cargo test --locked --features desktop -- --include-ignored
cargo build --locked --features desktop
cargo build --locked --release --features desktop
python3 scripts/smoke.py --release
python3 tests/sync_test.py
python3 tests/https_test.py
bash scripts/install-extras.sh
for voice in slt kal; do
  ffmpeg -loglevel error -f lavfi -i "flite=text='I need clean drinking water and a safe place to sleep tonight. Please meet me near the old school.':voice=$voice" -ar 16000 "$voice.wav"
done
.venv/bin/python tests/voices.py slt.wav kal.wav
```

The host mobile bridge test uses speech from three separate recordings. Provide mono 16 kHz PCM16 WAV files in Urdu, English and Arabic, plus the original Argos English to Spanish v1.0 model and the pinned Arabic archive fetched by the model script. It checks automatic and manual transcription, file integrity, Unicode persistence, repeated handoff and sync preconditions.

```sh
python3 tests/mobile.py translate-en_es-1_0.argosmodel models/ar.tzf.gz ur.wav en.wav ar.wav
```

To reproduce the [release checks](VERIFICATION.md), put the Android, Linux and Windows downloads and SHA256SUMS in one directory. Include the optional iOS simulator ZIP and its .sha256 file to validate the Apple bundle and bundled models too. Install the Windows build in a clean account or Wine prefix. With Python 3.10+ and the pinned models available, compare the installation and archives against this checkout.

```sh
python3 tests/release.py /path/to/downloads /path/to/installed/DISARGENCY
```

See [Speech accuracy](ACCURACY.md#reproduction) for the 120-recording comparison. For the GitHub Actions definitions run `actionlint`. Use `bash -n scripts/sign-ios.sh` for a shell syntax check. These checks cannot establish that a signing identity is valid.

Before a field pilot, test permissions, lifecycle interruptions, accessibility, local dialects, low storage and power loss on physical devices. Obtain independent clinical, safeguarding and security review. No real records in test reports or issues.
