# DISARGENCY 1.0.0 verification

## What the tests establish

| Target | Result |
|---|---|
| [Windows Server 2025](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53086481616) | The runner verified the installer hash, installed 0.3, upgraded to 1.0, confirmed the exact installed executable hash and registry version, reinstalled and removed the app. A notebook fixture survived. |
| Windows under Wine | A clean installation matched the expected binary. One initial silent installation over an existing prefix retained an older executable. A repeatable 0.3 to 1.0 upgrade then installed the correct executable and preserved the notebook hash. The 1.0 window opened. Close the running app before installing and check the installed version. |
| [Android 15](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53086481801) | The ARM64 APK passed v2/v3 signature and 16 KiB ZIP alignment checks. The emulator created a record on 0.3, installed 1.0 in place and reopened it. A clean 1.0 install switched between Urdu, Arabic and English, saved a fictional note, restarted and reopened the note. |
| Linux x86-64 | The extracted archive launched under X11. A fictional Urdu, English and Arabic encounter was saved and displayed in the notebook. The packaged shared library passed WAV and PCM, Unicode round-trip, duplicate import, translation and transfer checks. |
| [iOS](https://github.com/WARRAICH-11/DISARGENCY/actions/runs/53086274995) | Xcode built the unsigned ARM64 device application, checked the privacy manifest and asset catalog, then installed and launched the simulator app. A separate Swift program running in the iOS simulator used the installed models. It recognized English speech from a synthetic WAV, persisted a trilingual record, exported and reimported it without duplication and reopened its text. Physical devices and full UI interaction remain untested. |

## Transcription

The [matched comparison](ACCURACY.md) used 120 public recordings across three languages, with 36 used to compare decoder settings and 84 for the reported rates. All three rates fell. The change for Arabic was small. Errors in short samples included word substitutions and changed place names. A separate low-volume test showed that near-silent English was particularly unreliable. Confirm all details with the speaker.

## Data and transfer

- The [Rust tests](tests/offline.rs) exercised missing review, incorrect passwords, damaged bundles, invalid bridge inputs, waveform format checks, silence and extremely quiet audio. A conflicting record rolled back the whole merge.
- The [loopback HTTPS test](tests/https_test.py) exchanged Urdu and Arabic notes across two notebooks. It covered revoked access, the wrong transfer password, repeat merges and stale writes. No remote production store was tested.
- The [mobile interface test](tests/mobile.py) exercised automatic WAV recognition, manual PCM, corrupt pack rejection, optional English-to-Spanish translation, repeated import and sharing checks on a Linux host.
- The optional Linux voice model separated two synthetic voices in a three-utterance sequence. This does not validate speaker identification, overlapping speech or performance with actual participants.
- The [release comparison](tests/release.py) checked the guides and matched all six speech resources across Android, Windows and Linux. Workflow definitions passed actionlint. Signing workflows have not been run with real Apple or Microsoft credentials.

## Remaining deployment checks

The [signing guide](SIGNING.md) details the missing publisher credentials. Public downloads are for offline note taking. There is no certification for medical triage. Use fictional notes until the intended deployment completes independent clinical, safeguarding and security review. Test on physical hardware with local dialects, crowded rooms, denied permissions, interruptions, backup recovery, accessibility tools, low storage and power loss. Verify numbers, negatives and meeting points manually. Do not upload real intake data to issues.

[Build and repeat the tests](BUILD.md#verification)
