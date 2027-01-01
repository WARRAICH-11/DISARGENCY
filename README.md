<p align="center"><img src="assets/field.png" width="100%" alt="Field worker overlooking a mountain valley with a camp beside a river"></p>

<h1 align="center">DISARGENCY</h1>

<p align="center"><strong>Offline field notes for humanitarian teams</strong><br>Record a conversation, confirm the request and hand off an encrypted notebook.</p>

<p align="center">
<a href="https://github.com/WARRAICH-11/DISARGENCY/releases/download/v0.3.0/DISARGENCY-Windows-x64-Setup.exe"><img src="assets/windows.svg" width="205" alt="Download Windows x64 installer"></a>
<a href="https://github.com/WARRAICH-11/DISARGENCY/releases/download/v0.3.0/DISARGENCY-Android-arm64.apk"><img src="assets/android.svg" width="205" alt="Download Android ARM64 APK"></a>
<a href="https://github.com/WARRAICH-11/DISARGENCY/releases/download/v0.3.0/DISARGENCY-Linux-x86_64.tar.gz"><img src="assets/linux.svg" width="205" alt="Download Linux x86-64 desktop app"></a>
<a href="https://github.com/WARRAICH-11/DISARGENCY/archive/refs/tags/v0.3.0.zip"><img src="assets/source.svg" width="205" alt="Download the complete source code ZIP"></a>
</p>

<p align="center"><a href="https://github.com/WARRAICH-11/DISARGENCY/releases/tag/v0.3.0">Release notes</a> · <a href="SHA256SUMS">SHA-256 checksums</a> · <a href="GUIDE.md">Field guide</a> · <a href="BUILD.md">Build and test</a> · <a href="VERIFICATION.md">Test results</a></p>

> **0.3.0 evaluation release** · Use fictional records only. Clinical, safeguarding and independent security reviews are outstanding. DISARGENCY does not assign urgency, diagnose conditions or dispatch help.

## Speak in your own language

**Urdu (اردو), English and Arabic (العربية)** work offline in every full installer above. Spanish, Italian, Portuguese, French and German are included too. Choose a language directly or use Auto for one language per clip. Select Urdu explicitly if Auto confuses it with Hindi. Transcripts remain in the original language.

A visitor asks for drinking water. With permission, a responder records the request, confirms a meeting point and agrees on a next step. The receiving team can import the encrypted notes without an account or a network.

<p align="center"><img src="assets/desktop.png" width="760" alt="Windows intake screen with an example request for clean drinking water in Urdu, English and Arabic"></p>

## Get started

| Platform | Installation |
|---|---|
| Windows x64 | Check the [installer hash](SHA256SUMS), run the unsigned EXE and open DISARGENCY from the Start menu. Updates and uninstall preserve the notebook in `%LOCALAPPDATA%\DISARGENCY`. |
| Android 8+ ARM64 | Verify and install the evaluation-signed APK. Microphone permission is optional for typed intake and file import. |
| Linux x86-64 | Extract the archive into a private writable folder and run `./Start`. Use X11 or XWayland with OpenGL. Live capture requires FFmpeg with PulseAudio. |
| iPhone and iPad | [Build the SwiftUI client](BUILD.md#ios-source) with Xcode and an Apple signing team. There is no signed iOS download. |

Use a long, unique notebook passphrase and keep it safe. There is no password reset. Record up to 30 seconds or import a mono 16 kHz PCM16 WAV up to two minutes long. Check the language, wording, negations and meeting point with the speaker before saving.

## What stays on the device

- [tinyasr](https://github.com/dkaraush/tinyasr), tinylid and Silero run locally. Optional voice groups are estimates within a single recording. Pauses can occur in the middle of someone’s turn.
- The eight-language phrasebook works offline. Short English-to-Spanish translations require a separate [optional pack](GUIDE.md#optional-language-tools). Ask an interpreter to verify the result.
- Argon2id and XChaCha20-Poly1305 protect note contents before SQLite storage. Record IDs, counts, order and sizes remain visible. Temporary audio can survive an interrupted capture.

## Hand off a notebook

Share **every saved record** only with permission. Export an encrypted file and send its transfer passphrase separately, or configure a team-controlled [HTTPS endpoint](GUIDE.md#optional-https-sync). Exchange is explicit. No hosted server or automatic upload is included. Imports merge immutable records without duplicates. Deletions and withdrawals do not propagate.

## Source and testing

[Shared Rust engine](src/lib.rs) · [Windows and Linux](src/main.rs) · [Android](android) · [iOS](ios) · [Test suite](tests) · [Build scripts](scripts)

The source archive includes the client code, Windows installer definition and vendored speech library. Download the pinned model weights separately with `bash scripts/models.sh` before building. Use fictional examples when [reporting issues](https://github.com/WARRAICH-11/DISARGENCY/issues).

[Apache 2.0](LICENSE) · [tinyasr attribution](vendor/tinyasr/README.md#license) · [Noto fonts](assets/OFL.txt) · [JNA](https://github.com/java-native-access/jna) · [Argos Translate](https://www.argosopentech.com/) · [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx)
