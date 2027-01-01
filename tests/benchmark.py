"""Offline auto-language benchmark of a built shared library, including failures."""
import ctypes
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
from score import score
from fleurs_data import CONFIGS


def benchmark(library, recordings, start, end, mode):
    lib = ctypes.CDLL(str(library.resolve()))
    lib.field_call.argtypes = [ctypes.c_char_p]
    lib.field_call.restype = ctypes.c_void_p
    lib.field_free.argtypes = [ctypes.c_void_p]
    lib.field_free.restype = None
    with tempfile.TemporaryDirectory() as d:
        for cfg in CONFIGS:
            lang = cfg[:2]
            refs = json.loads((recordings / f"{cfg}.refs").read_text())
            stats = dict(language=lang, mode=mode, start=start, end=end, correct=0, errors=0, words=0)
            for i in range(start, end):
                shutil.copyfile(recordings / f"{lang}-{i}.wav", Path(d, "capture.wav"))
                data = dict(op="wav", root=d, models=str(Path("models").resolve()),
                            language=lang if mode == "manual" else "")
                ptr = lib.field_call(json.dumps(data).encode())
                try:
                    result = json.loads(ctypes.string_at(ptr))
                finally:
                    lib.field_free(ptr)
                text = result.get("data", "")
                errors, count = score(refs[i]["reference"], text)
                detected = re.search(r"• (\S+) ", text)
                stats["correct"] += int(bool(detected and detected[1] == lang))
                stats["errors"] += errors
                stats["words"] += count
            stats["wer"] = round(100 * stats["errors"] / stats["words"], 2)
            print(json.dumps(stats), flush=True)


if __name__ == "__main__":
    benchmark(Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
