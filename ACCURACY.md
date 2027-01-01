# Speech accuracy in 1.0

Automatic detection now considers the eight supported languages. Quiet input receives bounded gain before speech detection. The default decoder uses full-phrase context through pauses. Optional speaker grouping still processes separate turns with nonoverlapping audio boundaries. Record one language per clip and confirm the result with its speaker.

## Matched comparison

This test compares the 0.3.0 and 1.0.0 Linux shared libraries on the same public [Google FLEURS](https://huggingface.co/datasets/google/fleurs) validation recordings using the mobile C interface. It uses original-language Auto mode, no speaker grouping. Word error rate counts word substitutions, insertions and omissions divided by reference words. Lower is better. A failed decode counts as deleting every reference word.

| Language | Clips | Reference words | 0.3 errors | 1.0 errors | 0.3 WER | 1.0 WER | Expected language returned in 1.0 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Urdu | 28 | 730 | 195 | 95 | 26.71% | 13.01% | 28/28 |
| English | 28 | 608 | 43 | 37 | 7.07% | 6.09% | 28/28 |
| Arabic | 28 | 526 | 64 | 62 | 12.17% | 11.79% | 27/28 |

The Arabic difference is just two errors. This small comparison cannot establish a reliable gain across dialects. Urdu benefited from avoiding wrong-language output. Scores include language selection, speech detection and transcription together. The data are read speech. They do not validate crisis conversations, noisy clinics or medical terminology.

## Low-volume stress test

The same 84 clips were attenuated by 36 dB and rounded back to 16-bit PCM. This simulates extreme loss of signal level. It does not simulate a crowd or microphone noise.

| Language | 0.3 WER | 1.0 WER |
|---|---:|---:|
| Urdu | 50.68% | 12.47% |
| English | 84.38% | 77.80% |
| Arabic | 22.43% | 11.79% |

The English clips were already quiet. After attenuation, the median absolute peak was only 3.5 units on a 32,768-unit scale. Amplification cannot restore lost detail. A near-silent recording now prompts a retake. If an important detail is unclear, confirm it verbally or type it manually. Treat all language percentages as estimates of language selection only.

## Reproduction

The [fetcher](tests/fleurs_data.py) selects rows 3–42 inclusive from ur_pk, en_us and ar_eg at a pinned dataset revision. The first 12 clips per language were used to compare decoder beam widths 4 and 8. Width 4 made one fewer English error and tied in Urdu and Arabic. The remaining 28 clips per language produced the table above. The near-silence warning was added after the stress test and the results were rerun. The [scorer](tests/score.py) applies Unicode NFKC and case folding, maps Arabic kaf and yeh variants, removes combining marks, apostrophes, formatting and elongation marks, splits punctuation and compares whitespace-delimited tokens. It compares against the raw transcription without converting digits to words.

On Linux with Python 3.10+, FFmpeg, curl and the pinned speech models installed, run these commands from the source root. Point OLD and NEW to the extracted 0.3.0 and 1.0.0 Linux app directories.

```sh
python3 tests/score.py
python3 tests/fleurs_data.py target/fleurs
python3 tests/quiet.py target/fleurs target/quiet
for sample in target/fleurs target/quiet; do
  for app in "$OLD" "$NEW"; do
    python3 tests/benchmark.py "$app/libdisargency.so" "$sample" 12 40 auto
  done
done
```

The model archives and recordings require connectivity during setup. The comparison runs offline. No test recordings are published with these results.
