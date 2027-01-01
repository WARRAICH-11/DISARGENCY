"""Generate a paired low microphone level condition from the same 120 clips."""
from array import array
from pathlib import Path
import shutil
import sys
import wave

source, destination = map(Path, sys.argv[1:])
destination.mkdir(parents=True, exist_ok=True)
for refs in source.glob("*.refs"):
    shutil.copy(refs, destination)
for path in source.glob("??-*.wav"):
    with wave.open(str(path)) as src:
        assert src.getparams()[:3] == (1, 2, 16000)
        samples = array("h", src.readframes(src.getnframes()))
        if sys.byteorder == "big":
            samples.byteswap()
        # Fixed -36 dB, requantized to PCM16. No simulated background noise.
        quiet = array("h", (round(x * 10**(-36/20)) for x in samples))
        if sys.byteorder == "big":
            quiet.byteswap()
        with wave.open(str(destination / path.name), "wb") as out:
            out.setparams(src.getparams())
            out.writeframes(quiet.tobytes())
