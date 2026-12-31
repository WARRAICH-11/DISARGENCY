"""Optional local desktop tools. Input and output use pipes, never case files."""
import re
import sys
import wave
from pathlib import Path


def translate(text, directory):
    import ctranslate2
    import sentencepiece

    tokenizer = sentencepiece.SentencePieceProcessor(model_file=str(directory / "sentencepiece.model"))
    translator = ctranslate2.Translator(str(directory / "model"), device="cpu", inter_threads=1, intra_threads=2)
    result = []
    for line in text.splitlines():
        line = re.sub(r"^\\[.*?\\] *", "", line)
        if line.strip():
            pieces = tokenizer.encode(line, out_type=str)
            if len(pieces) > 180:
                raise ValueError("Split long passages first")
            output = translator.translate_batch([pieces], beam_size=4, max_decoding_length=320)
            result.append(tokenizer.decode(output[0].hypotheses[0]))
    return "\n[EN → ES • verify translation]\n" + "\n".join(result)


def speakers(text, audio, model):
    import numpy as np
    import sherpa_onnx

    config = sherpa_onnx.SpeakerEmbeddingExtractorConfig(model=str(model), num_threads=2)
    extractor = sherpa_onnx.SpeakerEmbeddingExtractor(config)
    with wave.open(audio) as wav:
        if (wav.getnchannels(), wav.getframerate(), wav.getsampwidth()) != (1, 16000, 2):
            raise ValueError("Unsupported WAV")
        samples = np.frombuffer(wav.readframes(1920000), dtype="<i2").astype("float32") / 32768
    lines = text.splitlines()
    starts = [int(float(re.match(r"^\[([0-9.]+)s", line)[1]) * 16000) for line in lines]
    starts.append(len(samples))
    centers = []
    result = []
    for i, line in enumerate(lines):
        part = samples[starts[i]:starts[i+1]]
        label = "?"
        if len(part) >= 16000:
            stream = extractor.create_stream()
            stream.accept_waveform(16000, part)
            stream.input_finished()
            if extractor.is_ready(stream):
                vector = np.asarray(extractor.compute(stream))
                vector /= max(1e-8, np.linalg.norm(vector))
                scores = [np.dot(vector, c) for c in centers]
                if scores and max(scores) >= 0.48:
                    label = str(int(np.argmax(scores)) + 1)
                elif len(centers) < 6:
                    centers.append(vector)
                    label = str(len(centers))
        result.append(f"Voice {label} (estimate)  {line}")
    return "\n".join(result)


if __name__ == "__main__":
    content = sys.stdin.read()
    if sys.argv[1] == "translate":
        print(translate(content, Path("models/en_es")))
    elif sys.argv[1] == "speakers":
        print(speakers(content, sys.argv[2], "models/speaker.onnx"))
