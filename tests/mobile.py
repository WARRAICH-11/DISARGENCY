"""Host integration test of the exact C calls shared by the mobile clients.

Supply the pinned pack archives and 16 kHz mono WAVs with speech in ur, en, ar
order. No recordings or transcriptions are uploaded or logged here.
"""
import ctypes
import json
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory
import wave

lib = ctypes.CDLL(str(Path("target/release/libdisargency.so").resolve()))
lib.field_call.argtypes = [ctypes.c_char_p]
lib.field_call.restype = ctypes.c_void_p
lib.field_free.argtypes = [ctypes.c_void_p]
lib.field_free.restype = None

def invoke(op, error=False, **extra):
    data = dict(root=str(root), op=op, **extra)
    raw = lib.field_call(json.dumps(data,ensure_ascii=False).encode())
    try:
        reply = json.loads(ctypes.string_at(raw))
        assert ("error" in reply) == error, reply.get("error")
        return reply.get("data")
    finally:
        lib.field_free(raw)


if len(sys.argv)!=6:
    sys.exit("Usage: python tests/mobile.py translate-en_es-1_0.argosmodel ar.tzf.gz UR.wav EN.wav AR.wav")
with TemporaryDirectory() as workspace:
    root = Path(workspace)
    invoke("unknown", error=True, **{"pass":"test-only local passphrase"})
    assert not (root/"field.sqlite").exists()
    (root/"capture.pcm").write_bytes(b"x")
    invoke("speech", error=True)
    for pack in ("hi-mr-ur.tzf", "en-es-it-pt.tzf", "silero_vad.onnx", "tinylid.bin"):
        (root/pack).symlink_to(Path("models",pack).resolve())
    lang_file=root/"language.tmp"
    lang_file.write_bytes(b"bad model")
    invoke("pack",error=True,language="ar")
    invoke("install",error=True)
    shutil.copyfile(sys.argv[2],lang_file)
    invoke("pack",language="ar")
    shutil.copyfile(sys.argv[1],lang_file)
    invoke("install")
    assert "agua" in invoke("translate",text="I need water.")
    for lang,path in zip(("ur","en","ar"),sys.argv[3:]):
        shutil.copyfile(path,root/"capture.wav")
        with wave.open(path) as source:
            (root/"capture.pcm").write_bytes(source.readframes(source.getnframes()))
        for mode,choice in [("wav",""),("speech",lang)]:
            output=invoke(mode, language=choice,group=True)
            assert f"• {lang} " in output and "Voice " in output
            if lang!="en":
                assert any("\u0600" <= c <= "\u06ff" for c in output)
        print(f"{lang}: auto WAV and forced PCM passed")
    creds={"pass":"synthetic local password","secret":"independent transfer phrase"}
    data={"turns":"مجھے پانی چاہیے۔\nI need water.\nأحتاج إلى الماء.","concern":"Water","reviewed":True}
    invoke("save",note=data,**creds)
    invoke("export",error=True,**{"pass":creds["pass"],"secret":creds["pass"]})
    assert not (root/"handoff.bundle").exists()
    invoke("export",**creds)
    assert invoke("import",**creds)==0
    assert invoke("list",**creds)[0]["note"]["turns"]==data["turns"]
    invoke("sync",error=True,url="https://example.invalid/notebook",**creds)
    invoke("sync",error=True,confirmed=True,url="http://example.invalid/notebook",token="device",**creds)
    print("Pack integrity, translation, Unicode storage, deduplication and sync preconditions passed.")
