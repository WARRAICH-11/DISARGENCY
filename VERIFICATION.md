# DISARGENCY 0.3.0 verification

This release is for evaluation with fictional notes. The checks below demonstrate specific workflows. Physical device microphones, noisy intake settings, local dialects, interruptions and accessibility still need field testing. Clinical, safeguarding and independent security reviews remain open.

## Speech

The shared Rust engine processed two public [Google FLEURS](https://huggingface.co/datasets/google/fleurs) clips per language as 16 kHz mono PCM16 WAVs. Auto selected the expected language on these six clips. Choosing each language manually also returned text. The [mobile bridge test](tests/mobile.py) exercised one clip per language through both automatic WAV and manual PCM calls on Linux.

| Language | FLEURS split and example IDs | Observed limitation |
|---|---|---|
| Urdu (اردو) | ur_pk test, 1806 and 1930 | Some words differed from the reference in spelling and spacing. A separate synthetic Urdu example lost words. |
| English | en_us validation, 1548 and 1620 | “Javanese” became “Japanese” several times in one passage. |
| Arabic (العربية) | ar_eg validation, 1606 and 1619 | The recognizer changed the place name كازا برانكا to كذا برانكا. |

These are functional checks on a few recordings. They do not establish a word error rate for the target population. Language confidence describes the language choice alone. Ask the speaker to verify names, quantities, negations and locations even when this percentage is high.

## Platform checks

| Build | Checks completed |
|---|---|
| [Windows x64](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53081549562) | Windows Server 2025 verified the installer hash, installed twice, checked for the program and speech models and uninstalled. A test file in the notebook location survived upgrade and removal. Under Wine, the desktop UI imported speech and saved and reopened a fictional note. |
| [Android ARM64](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53081831571) | The full APK passed v2 and v3 signature verification and 16 KiB ZIP alignment. On an Android 15 emulator, the UI test selected Urdu, Arabic and English, saved a fictional note, stopped the app and reopened the note. |
| Linux x86-64 | The desktop launched under X11. The Rust engine and C interface passed speech, storage, handoff and sync tests on Linux. |
| [iPhone and iPad](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53081186975) | Xcode linked an unsigned ARM64 device build. The simulator job installed and launched the app on an iPhone simulator and checked that its process was still running eight seconds later. Device signing and end-to-end iOS intake are unverified. |

The [release check](tests/release.py) compared all six speech resources in the installed Windows app, Android APK and Linux archive against the pinned local models. All matched. It also checked the release file hashes, desktop guides and bundled Android phrases.

## Storage and transfer

The [Rust tests](tests/offline.rs) covered silence, malformed bridge requests, required review, notebook unlock, duplicate imports and damaged bundles. The [HTTPS test](tests/https_test.py) used a temporary loopback server with two separate notebooks. The Rust client merged Urdu and Arabic records, rejected a revoked token and wrong transfer password, and imported zero new records on repeat. The Python client also rejected a stale write. No third-party sync service was involved.

See [Build and test](BUILD.md#verification) to repeat these checks. Please keep real intake data out of bug reports and test fixtures.
