# DISARGENCY 1.0 · Field notebook guide

DISARGENCY is an offline transcription notebook. Use fictional records until your organisation completes its own security, clinical and safeguarding reviews. It does not determine urgency, diagnose conditions or contact emergency services.

## Start offline

**Windows x64** · Run `DISARGENCY-Windows-x64-Setup.exe` from the official release. The installer is unsigned. Verify its SHA-256 checksum before opening it. It installs for the current user, creates Start menu and desktop shortcuts and registers an uninstaller. It keeps the encrypted notebook at `%LOCALAPPDATA%\DISARGENCY\field.sqlite` when you uninstall. Use Windows microphone privacy settings to allow desktop recording. A mono 16 kHz input is required.

**Linux x86-64** · Extract the archive into a private, writable directory. Launch `./Start` on a recent Linux system with X11 or XWayland and OpenGL. Keep the directory together. The launcher opens `field.sqlite` beside the executable. Moving or replacing the directory can make a different notebook appear. FFmpeg with PulseAudio support is needed for live microphone input. WAV import and typed intake work without it.

**Android ARM64** · Verify the APK checksum before installing. Use Android 8 or later on a 64-bit ARM device. Permit microphone access only if recording. After granting permission, tap Record again. Clear and close before handing over the device. Uninstalling can delete the notebook. The APK retains the original 0.3 signing certificate for upgrade compatibility. Export a backup before updating. Leaving the app clears the view, including unsaved text.

**iPhone and iPad** · Build from source with Xcode and an Apple development team. The repository includes a SwiftUI client. No signed iOS installer is included. Backgrounding clears the draft and view. The app excludes local notes from device backups. Save and export a separate encrypted handoff before changing devices.

Use a long, unique passphrase. No password recovery is available. The desktop locks after five minutes of inactivity and discards the draft. On shared devices use Lock, Clear or Close before handing over the device. Keep the app open until a transfer finishes.

## Record Urdu, English or Arabic

The full release files include the models. No sign-in or model download is needed. Choose **Urdu** (اردو), **English** or **Arabic** (العربية) before recording, or let Auto estimate the language of a single clip. Choose Urdu explicitly if automatic detection selects Hindi. Auto compares the eight supported languages. Select a language explicitly when uncertain. Use a new clip when changing languages. Mixed-language speech and regional accents need extra review. The conversation stays in the original language. The optional translation pack only translates English to Spanish.

The other transcription languages in the selector are French, German, Spanish, Italian and Portuguese. The offline phrasebook contains eight fixed questions in all eight languages. The separate compact test builds omit Arabic and French/German weights. In those builds select the language and download its pack or import the matching verified `.tzf.gz` file before going offline.

## Practice a handoff

1. Create a notebook. Ask separately for recording, storage and sharing permission. Use fictional details such as “Water refill”, “West gate” and “Meet supply team”.
2. Speak for up to 30 seconds or type directly. WAV import accepts mono 16 kHz signed PCM16 up to 120 seconds. The source WAV remains on disk. Language detection estimates one language per clip. On desktop use the right-to-left reading view to verify Urdu and Arabic after editing.
3. Compare the draft against the original. Confirm negations, needs and locations with an interpreter. Time markers follow decoded phrases. If audio is too quiet, move closer and record again. Amplification cannot recover words lost in the original recording. A 94% English language estimate still produced a word substitution during testing. Never treat the percentage as transcript accuracy.
4. Confirm review and save. Check the notebook. Records are immutable and cannot be retracted from another device.
5. Handoff exports **all records**, including previous imports. Use a new destination and separate transfer passphrase. Export and sync reject the notebook password as a transfer password. Share that passphrase through a different trusted channel. Import on the receiving device. Repeating the import should add zero records. Keep transfers under 16 MiB. Verify receipt with the other person before removing any copy.

## Optional language tools

For short English phrases, obtain the original [Argos English to Spanish model](https://argos-net.com/v1/translate-en_es-1_0.argosmodel) while connected. The client accepts only the pinned v1.0 model. On desktop open Phrasebook, expand the optional model settings and enter the file path. On mobile use Install English to Spanish and choose the file. Translate from the conversation field. Check the result with an interpreter before using it.

Anonymous voice grouping uses acoustic similarity within a clip. Enable it only with permission. Labels can split one person or group several together. They cannot establish identity or separate overlapping speech. Linux users can install optional CAM++ WAV grouping and CTranslate2 translation with `bash scripts/install-extras.sh` in the extracted directory. This requires Python 3.12 with venv and pip, curl, sha256sum and unzip. Review third-party model terms before use.

## Optional HTTPS sync

Open Handoff, enter a separate transfer password, HTTPS object URL and device token, then confirm that every record may be exchanged. The token is for the server and the password encrypts the bundle locally. Only connect to an approved endpoint. Use a dedicated object per team. Linux also supports the command line. Close the app and run `python3 scripts/sync.py https://your-host.example/team/notebook.bundle` from the extracted directory. Avoid simultaneous local jobs.

The operator provides an authenticated HTTPS object store with GET, PUT, strong ETags and atomic If-Match and If-None-Match enforcement. A missing object must return 404. Disable public access and redirects. Issue one token per device and revoke lost device tokens on the server. No server is provisioned by this app. Revoking transport access cannot recall copied data or rotate a compromised transfer secret.

Sync reads the encrypted object, merges its records locally, and conditionally publishes the encrypted union. On a write conflict run again. Successful imports remain local if a later upload fails. A successful PUT confirms server acceptance only. If interrupted, move any residual handoff.bundle aside before retrying.

## Security limits

Argon2id and per-record XChaCha20-Poly1305 protect note payloads. SQLite identifiers, counts, order and sizes remain visible. Bundles are separately encrypted. Grow-only set merging rejects conflicts but does not detect deletion or rollback. There are no sender signatures, hardware-bound keys, assured memory erasure, retention controls or remote wipe. Mobile temporary audio may survive interruptions. Protect the entire device, backups and input methods. No real case data should be collected until local review and independent validation are complete.

## Credits

DISARGENCY and tinyasr are distributed under Apache 2.0. See LICENSE and LICENSE-tinyasr in the Linux archive. Speech models and source come from https://github.com/dkaraush/tinyasr at c2e03f26442ab2e4b9e14c3919a85eede2f86d84. Optional models come from Argos Translate and the sherpa-onnx speaker recognition model collection. Source and issue tracker are at https://github.com/WARRAICH-11/DISARGENCY.
