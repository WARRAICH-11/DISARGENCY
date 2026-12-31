"""Linux host check of both mobile audio paths using synthetic speech."""
import ctypes
import json
from pathlib import Path
import subprocess
import tempfile
import wave

lib = ctypes.CDLL("target/debug/libdisargency.so")
lib.field_call.argtypes = [ctypes.c_char_p]
lib.field_call.restype = ctypes.c_void_p
lib.field_free.argtypes = [ctypes.c_void_p]
lib.field_free.restype = None

def call(op, **kwargs):
    request = dict(root=str(root), models="models", op=op, **kwargs)
    result = lib.field_call(json.dumps(request).encode())
    try:
        reply = json.loads(ctypes.string_at(result))
        assert "error" not in reply, reply
        return reply["data"]
    finally:
        lib.field_free(result)

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    for name in ["en-es-it-pt.tzf", "silero_vad.onnx", "tinylid.bin"]:
        (root/name).symlink_to(Path("models",name).resolve())
    audio = root/"capture.wav"
    subprocess.run(["ffmpeg","-loglevel","error","-f","lavfi","-i",
        "flite=text='I need clean drinking water and a safe place to sleep tonight. Please meet me near the old school.':voice=slt",
        "-ar","16000",str(audio)],check=True)
    with wave.open(str(audio)) as stream:
        (root/"capture.pcm").write_bytes(stream.readframes(stream.getnframes()))
    for op in ("speech","wav"):
        text = call(op)
        print(op,text)
        assert "en estimate" in text and "school" in text.lower()
    auth = {"pass":"synthetic example"}
    ref = call("save",note=dict(reviewed=True,concern="water",turns=text),**auth)
    assert call("list",**auth)[0]["id"] == ref
