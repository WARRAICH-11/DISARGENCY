"""Fail before publishing if any client or download points to a different release."""
import re
from pathlib import Path
from xml.etree import ElementTree

root = Path(__file__).resolve().parents[1]


def read(p):
    return (root / p).read_text(encoding="utf-8")


version = re.search(r'(?m)^version="([^"]+)"', read("Cargo.toml"))[1]
build = re.search(r"versionCode (\d+)", read("android/build.gradle"))[1]
for file, needles in {
        "Cargo.lock": [f'name = "disargency"\nversion = "{version}"'],
        "android/build.gradle": [f"versionName '{version}'"],
        "scripts/package-android.sh": [f'android:versionName="{version}"', f'android:versionCode="{build}"'],
        "ios/project.yml": [f"MARKETING_VERSION: {version}", f"CURRENT_PROJECT_VERSION: {build}"],
        "windows/field.nsi": [f'VIProductVersion "{version}.0"', f'"DisplayVersion" "{version}"']
}.items():
    for needle in needles:
        if needle not in read(file):
            raise ValueError(f"{file} is missing {needle}")
base = "https://github.com/WARRAICH-11/DISARGENCY"
readme = read("README.md")
for line in read("SHA256SUMS").splitlines():
    key, filename = line.split()
    assert re.fullmatch("[0-9a-f]{64}", key)
    assert f'{base}/releases/download/v{version}/{filename}' in readme, filename
assert f"{base}/archive/refs/tags/v{version}.zip" in readme
for path in re.findall(r'(?:src|href)="([^"]+)"', readme):
    if not path.startswith("https://"):
        assert (root / path).is_file(), path
        if path.endswith(".svg"):
            ElementTree.parse(root / path)
print(f"All client versions, local images and download buttons match {version}.")
