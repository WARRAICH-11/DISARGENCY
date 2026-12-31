"""Supply two synthetic voices as 16 kHz mono WAV files."""
import sys
import tempfile
import wave
from pathlib import Path

sys.path.insert(0,str(Path("scripts").resolve()))
from language import speakers, translate

with tempfile.NamedTemporaryFile(suffix=".wav") as f:
    with wave.open(f.name,"wb") as output:
        output.setparams((1,2,16000,0,"NONE","not compressed"))
        transcript = ""
        for path in [sys.argv[1],sys.argv[2],sys.argv[1]]:
            with wave.open(path) as src:
                transcript += f"[{output.tell()/16000:.3f}s] Synthetic utterance\n"
                output.writeframes(src.readframes(src.getnframes()))
    labels=speakers(transcript,f.name,"models/speaker.onnx")
    print(labels)
    assert [line.split()[1] for line in labels.splitlines()]==["1","2","1"]
text=translate("I need clean water.",Path("models/en_es"))
print(text)
assert "agua" in text
