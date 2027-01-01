"""Compare the offline resources shipped to Android, Linux and Windows.

Run after a clean installation of the Windows build. Pass the release directory
and the Windows installation directory (can be mounted or inside Wine).
"""
from hashlib import sha256
from pathlib import Path
import sys
import tarfile
import zipfile


def digest(stream):
    total = sha256()
    while block := stream.read(1024 * 1024):
        total.update(block)
    return total.hexdigest()


def check(source, expected, label):
    with source:
        if digest(source) != expected:
            raise ValueError(f"Unexpected content in {label}")


if len(sys.argv) != 3:
    sys.exit("Usage: python3 tests/release.py RELEASE_DIR WINDOWS_INSTALL_DIR")

folder, windows = map(Path, sys.argv[1:])
repo = Path(__file__).resolve().parents[1]
manifest = (repo / "SHA256SUMS").read_bytes()
if (folder / "SHA256SUMS").read_bytes() != manifest:
    sys.exit("Release checksums differ from the repository")
for line in manifest.decode().splitlines():
    checksum, name = line.split()
    check((folder / name).open("rb"), checksum, name)

resources = ("tinylid.bin", "silero_vad.onnx", "hi-mr-ur.tzf", "en-es-it-pt.tzf",
             "ar.tzf", "fr-de.tzf")
with (zipfile.ZipFile(folder / "DISARGENCY-Android-arm64.apk") as apk,
      tarfile.open(folder / "DISARGENCY-Linux-x86_64.tar.gz") as linux):
    for name in resources:
        with (repo / "models" / name).open("rb") as model:
            expected = digest(model)
        check(apk.open(f"assets/{name}"), expected, f"Android {name}")
        check(linux.extractfile(f"DISARGENCY/models/{name}"), expected, f"Linux {name}")
        check((windows / "models" / name).open("rb"), expected, f"Windows {name}")
        print(f"{name} matches on all three platforms")
    check(apk.open("assets/phrases.tsv"), sha256((repo / "assets/phrases.tsv").read_bytes()).hexdigest(),
          "Android phrasebook")
    for name in ("GUIDE.md", "LICENSE"):
        expected = sha256((repo / name).read_bytes()).hexdigest()
        check(linux.extractfile(f"DISARGENCY/{name}"), expected, f"Linux {name}")
        check((windows / name).open("rb"), expected, f"Windows {name}")
print("Release files, guides and speech resources verified.")

# The simulator is distributed separately because it cannot be installed on phones.
sim = folder / "DISARGENCY-iOS-Simulator.zip"
if sim.exists():
    import plistlib
    checksum = sim.name + ".sha256"
    if (folder / checksum).read_bytes() != (repo / checksum).read_bytes():
        raise ValueError("Unexpected simulator checksum manifest")
    check(sim.open("rb"), (repo / checksum).read_text().split()[0], sim.name)
    with zipfile.ZipFile(sim) as archive:
        prefix = "Disargency.app/"
        plist = plistlib.loads(archive.read(prefix + "Info.plist"))
        if plist["CFBundleIdentifier"] != "org.disargency.field" or plist["DTPlatformName"] != "iphonesimulator":
            raise ValueError("Wrong Apple application or platform")
        for name in resources:
            with (repo / "models" / name).open("rb") as model:
                check(archive.open(prefix + name), digest(model), f"iOS {name}")
    print("iOS Simulator identity, checksum and speech resources verified.")
