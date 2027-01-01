"""Fetch public FLEURS validation recordings for the offline regression suite."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import subprocess
import sys

REVISION = "70bb2e84b976b7e960aa89f1c648e09c59f894dd"
CONFIGS = ("ur_pk", "en_us", "ar_eg")


def fetch(url):
    return subprocess.check_output(["curl", "-fsSL", "--retry", "3", "--max-time", "90", url])


def prepare(folder):
    folder.mkdir(exist_ok=True, parents=True)
    work = []
    for config in CONFIGS:
        url = ("https://datasets-server.huggingface.co/rows?dataset=google%2Ffleurs"
               f"&config={config}&split=validation&offset=3&length=40")
        rows = json.loads(fetch(url))["rows"]
        if len(rows) != 40:
            raise ValueError("Incomplete validation set")
        references = []
        for index, item in enumerate(rows):
            row = item["row"]
            src = row["audio"][0]["src"]
            if f"/{REVISION}/--/{config}/validation/{index+3}/" not in src:
                raise ValueError("Dataset revision or sample order changed")
            work.append((src, folder / f"{config[:2]}-{index}.wav"))
            references.append({"id": row["id"], "reference": row["raw_transcription"]})
        (folder / f"{config}.refs").write_text(json.dumps(references), encoding="utf-8")

    def convert(item):
        src, dest = item
        subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", "-", "-ar", "16000",
                        "-ac", "1", "-c:a", "pcm_s16le", str(dest)], input=fetch(src), check=True)
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(convert, work))


if __name__ == "__main__":
    prepare(Path(sys.argv[1]))
