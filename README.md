# DISARGENCY

Offline field notes for a responder working without a network. Capture a short conversation, verify the details with the person, then record the reported concern, meeting point and next action. The notebook works without models or an account on desktop.

**Engineering prototype. Use synthetic data only.** No medical decisions, translation, speaker identification or emergency dispatch. Never delay care for data entry. See the [master product prompt](MASTER_PROMPT.md) for design goals and release gates.

## Try the desktop app

Use a recent stable Rust toolchain with a C compiler and an OpenGL desktop (X11 or XWayland on Linux). From the repository root run

```sh
cargo run --locked --release --features desktop --bin field
```

Choose a long unique passphrase. The notebook lives at `./field.sqlite`. Keep the working directory consistent. There is no password reset. Try “Needs drinking water”, “West gate”, “Meet the water team”. Confirm review, save, lock and reopen. Search for “gate” in Notebook.

### Add speech before going offline

Run `bash scripts/models.sh` with curl, gzip and sha256sum or shasum. It downloads and verifies tinylid, Silero VAD and one English/Spanish/Italian/Portuguese pack. The application itself makes no network requests. For other compatible packs, decompress the upstream model under `models/<language-code>.tzf` and verify its provenance. Installed models are trusted inputs.

Expand Voice notes and enter a mono PCM16 16 kHz WAV path (120 seconds maximum). Leave the language blank or specify a supported code like `es`. Desktop imports existing files. It does not record or remove them.

Silero finds speech spans. Tinylid estimates one language for the clip. The matching tinyasr model decodes each span. Times indicate pauses, **not speaker changes**. Add speaker labels manually. Record separate clips when switching languages. The percentage estimates language only. Verify names, negations, numbers and locations. In a synthetic English test, “and a safe place” became “in a safe place” despite a 94% language estimate. Use an interpreter when needed. Many scripts require additional fonts or shaping support.

### Hand off a notebook

On desktop, open Handoff. Confirm permission to share **every note** and export to a new file such as `team-01.bundle`. Use a fresh long transfer passphrase and deliver it via a separate trusted channel. Import on another desktop with the transfer passphrase. The receiving notebook keeps its own key. Reimporting the same file adds zero notes.

The queue is a grow-only set CRDT of immutable records with random IDs. Merges are transactional. A different body with an existing ID aborts the import. There is no server, acknowledgement, deletion, withdrawal or correction propagation. Export includes previously imported records. Large transfers are loaded into memory. Use only small trusted bundles.

### Security boundaries

Argon2id derives keys from passphrases with random salts. XChaCha20-Poly1305 authenticates and encrypts each payload before SQLite insertion and encrypts the transfer separately. SQLite metadata, IDs, counts, ordering and sizes remain visible. This does not detect record removal or rollback. No sender signature, secure memory wiping, hardware key storage or automatic lock. A compromised or unlocked device can disclose data. Mobile temporary recordings may survive a crash. Backups, screenshots and keyboards need device-specific review. No independent security or clinical evaluation.

## Mobile development builds

Both clients use the Rust library through `field_call` and `field_free`. They support short microphone clips, manual intake and local notebook review. Transfer operations exist in Rust but have no mobile UI. **Native clients are unverified source builds.** Use a test device. Install models first. Run commands from repository root.

**Android arm64** requires JDK 17, Android SDK 35, NDK, Gradle 8.9 and cargo-ndk. Set ANDROID_HOME and ANDROID_NDK_HOME.

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -p 26 -o android/src/main/jniLibs build --release --lib
mkdir -p android/src/main/assets
cp models/{en-es-it-pt.tzf,silero_vad.onnx,tinylid.bin} android/src/main/assets/
gradle -p android assembleDebug
```

**iOS arm64** requires macOS, Xcode, XcodeGen and device signing.

```sh
rustup target add aarch64-apple-ios
cargo build --release --lib --target aarch64-apple-ios
(cd ios && xcodegen generate && open Disargency.xcodeproj)
```

Choose a signing team, unique bundle ID and physical device. Before any pilot test permission denial, backgrounding, interrupted writes, low storage, noisy multilingual speech and recovery across both platforms.

## Verify

```sh
cargo test --locked --features desktop
# With models installed
cargo test --locked --features desktop -- --include-ignored
cargo build --locked --features desktop
# Linux host with Python 3 and FFmpeg with flite
python3 scripts/smoke.py
```

The smoke test exercises mobile PCM and WAV requests through the actual shared library, then saves and reads a synthetic note. It does not exercise native permissions, UI or microphones.

## Attribution

Apache-2.0. The vendored Rust source, headers and documentation come from [dkaraush/tinyasr at c2e03f2](https://github.com/dkaraush/tinyasr/tree/c2e03f26442ab2e4b9e14c3919a85eede2f86d84). See [upstream licensing and attribution](vendor/tinyasr/README.md#license). Model weights are downloaded separately. Review dependency and model terms before distributing binaries.
