<p align="center"><img src="assets/field.png" width="100%" alt="Field worker overlooking a mountain valley and a camp beside a river"></p>

<h1 align="center">DISARGENCY</h1>

<p align="center"><strong>Offline field notes for humanitarian teams</strong><br>Capture a conversation, confirm what someone needs and hand off an encrypted notebook.</p>

<p align="center">
<a href="https://raw.githubusercontent.com/WARRAICH-11/DISARGENCY/23098479f620ad15498d86eeb7f5769a06236c65/v0.2.0/DISARGENCY-Android-arm64.apk"><img src="assets/android.svg" width="212" alt="Download Android ARM64 APK"></a>
<a href="https://raw.githubusercontent.com/WARRAICH-11/DISARGENCY/23098479f620ad15498d86eeb7f5769a06236c65/v0.2.0/DISARGENCY-Linux-x86_64.tar.gz"><img src="assets/linux.svg" width="212" alt="Download Linux x86-64 desktop app"></a>
<a href="https://github.com/WARRAICH-11/DISARGENCY/archive/refs/heads/main.zip"><img src="assets/source.svg" width="212" alt="Download complete source ZIP"></a>
</p>

<p align="center"><a href="SHA256SUMS">Verify downloads</a> · <a href="GUIDE.md">Field guide</a> · <a href="BUILD.md">Build from source</a> · <a href="https://github.com/WARRAICH-11/DISARGENCY/issues">Report a problem</a></p>

> **0.2.0 evaluation release · Synthetic data only.** The Linux app was exercised on a virtual display. The Android APK passed signing and alignment checks and awaits testing on physical devices. DISARGENCY has no clinical or independent security validation. It does not diagnose, rank urgency or dispatch help.

## Work through a handoff

A visitor needs water and a place to rest. With permission, a responder records a short conversation or types the request, confirms a safe meeting point and agrees on a next step. The next team imports the encrypted notes without needing a network or an account.

Both downloads include **English, Spanish, Italian, Portuguese, French and German** speech models. The application processes audio locally. Language estimates can be wrong. Check the transcript with the speaker and use an interpreter whenever meaning is uncertain.

<p align="center"><img src="assets/desktop.png" width="780" alt="Linux intake screen showing a fictional request for water and a meeting point"></p>

## Choose a platform

| Capability | Linux x86-64 | Android ARM64 | iOS source |
|---|---|---|---|
| Typed intake and encrypted note storage | Yes | Yes | Implemented |
| Microphone transcription | FFmpeg and PulseAudio | Native | Implemented |
| WAV import and language override | Yes | — | — |
| Six-language phrasebook | Yes | Yes | — |
| Encrypted file exchange | Yes | Yes | — |
| Anonymous voice grouping for WAV | Optional model | — | — |
| English to Spanish translation | Optional model | — | — |
| HTTPS snapshot sync | Optional command line | — | — |

**Android** · Verify the APK checksum, install it on a compatible test device and grant microphone access only when recording. The APK is signed with an evaluation key.

**Linux** · Extract the archive to a private writable folder and run `./Start`. Use X11 or XWayland with OpenGL. Keep the folder together because it holds the local notebook. [Install optional tools and configure transfers](GUIDE.md).

## How it works

- **Speech** uses [tinyasr](https://github.com/dkaraush/tinyasr) with Silero voice activity detection and tinylid. Pause boundaries are approximate. Optional speaker labels are anonymous estimates.
- **Storage** uses Argon2id and XChaCha20-Poly1305 to encrypt individual records before writing them to SQLite. Metadata remains visible.
- **Handoff** merges immutable records as a grow-only set. Repeating an import adds no duplicates. Transfers include every record. Deletions and withdrawals do not propagate.
- **Source** includes the [shared Rust engine](src/lib.rs), [egui desktop client](src/main.rs), [Android client](android), [iOS client](ios), [build tools](scripts) and [tests](tests). Model downloads are separate from the source archive.

## Contribute

Use fictional data in reports. Include the platform, build, language and steps needed to reproduce the problem. Reports on transcription errors, accessibility and interrupted handoffs are particularly helpful.

[Apache 2.0](LICENSE) · [Vendored tinyasr license and attribution](vendor/tinyasr/README.md#license) · [JNA](https://github.com/java-native-access/jna) · Optional language tools use [Argos Translate](https://www.argosopentech.com/), [CTranslate2](https://github.com/OpenNMT/CTranslate2) and [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx).
