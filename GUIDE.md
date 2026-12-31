# DISARGENCY 0.2 · Field notebook guide

Use fictional encounters only. This evaluation build has no clinical, security or safeguarding certification. It does not determine urgency, diagnose conditions or contact emergency services.

## Start offline

**Linux x86-64** · Extract the archive into a private, writable directory. Launch `./Start` on a recent Linux system with X11 or XWayland and OpenGL. Keep the directory together. The launcher opens `field.sqlite` beside the executable. Moving or replacing the directory can make a different notebook appear. FFmpeg with PulseAudio support is needed for live microphone input. WAV import and typed intake work without it.

**Android ARM64** · Verify the APK checksum before installing. Use Android 8 or later on a 64-bit ARM device. Permit microphone access only if recording. After granting permission, tap Record again. Clear and close before handing over the device. Uninstalling can delete the notebook. This evaluation signing key is workspace-local and future signing continuity is not guaranteed.

Use a long, unique passphrase. No password recovery is available. The desktop locks after five minutes of inactivity and discards the draft. Mobile users should close the app manually.

## Practice a handoff

1. Create a notebook. Ask separately for recording, storage and sharing permission. Use fictional details such as “Water refill”, “West gate” and “Meet supply team”.
2. Speak for up to 30 seconds or type directly. Desktop WAV import accepts mono 16 kHz signed PCM16 up to 120 seconds. The source WAV remains on disk. Language detection estimates one language per clip. On desktop the codes en, es, it, pt, fr and de override detection.
3. Compare the draft against the original. Confirm negations, needs and locations with an interpreter. Time markers follow pauses. A 94% English language estimate still produced a word substitution during testing. Never treat the percentage as transcript accuracy.
4. Confirm review and save. Check the notebook. Records are immutable and cannot be retracted from another device.
5. Handoff exports **all records**, including previous imports. Use a new destination and separate transfer passphrase. Share that passphrase through a different trusted channel. Import on the receiving device. Repeating the import should add zero records. Keep transfers under 16 MiB. Verify receipt with the other person before removing any copy.

## Optional Linux language tools

While connected, run `bash scripts/install-extras.sh` in the extracted directory. Requires Python 3.12 with venv and pip, curl, sha256sum and unzip. This downloads CTranslate2, SentencePiece, sherpa-onnx and two pinned model files. Verify third-party license terms for your use. Runtime processing is local.

- English to Spanish translates the conversation field using an Argos model. Use short passages. Output is appended for correction and can introduce or omit meaning.
- WAV voice grouping uses CAM++ embeddings on pause-separated segments, with up to six anonymous labels per clip. Obtain consent before enabling. It cannot establish identity, separate overlaps or reliably match people across clips. Voice features are computed in memory. Labels remain in the editable draft.
- All six languages have fixed phrasebook entries without extras. They require interpreter review.

## Optional HTTPS sync for Linux

From the extracted directory, close the app and run `python3 scripts/sync.py https://your-host.example/team/notebook.bundle`. Enter the device bearer token, local password and shared transfer passphrase at the prompts. Only connect to an endpoint approved for the entire notebook. Do not run multiple local sync jobs together. Use a dedicated object per team.

The operator provides an authenticated HTTPS object store with GET, PUT, strong ETags and atomic If-Match and If-None-Match enforcement. A missing object must return 404. Disable public access and redirects. Issue one token per device and revoke lost device tokens on the server. No server is provisioned by this app. Revoking transport access cannot recall copied data or rotate a compromised transfer secret.

Sync reads the encrypted object, merges its records locally, and conditionally publishes the encrypted union. On a write conflict run again. Successful imports remain local if a later upload fails. A successful PUT confirms server acceptance only. If interrupted, move any residual handoff.bundle aside before retrying.

## Security limits

Argon2id and per-record XChaCha20-Poly1305 protect note payloads. SQLite identifiers, counts, order and sizes remain visible. Bundles are separately encrypted. Grow-only set merging rejects conflicts but does not detect deletion or rollback. There are no sender signatures, hardware-bound keys, assured memory erasure, retention controls or remote wipe. Mobile temporary audio may survive interruptions. Protect the entire device, backups and input methods. No real case data should be collected until local review and independent validation are complete.

## Credits

DISARGENCY and tinyasr are distributed under Apache 2.0. See LICENSE and LICENSE-tinyasr in the Linux archive. Speech models and source come from https://github.com/dkaraush/tinyasr at c2e03f26442ab2e4b9e14c3919a85eede2f86d84. Optional models come from Argos Translate and the sherpa-onnx speaker recognition model collection. Source and issue tracker are at https://github.com/WARRAICH-11/DISARGENCY.
