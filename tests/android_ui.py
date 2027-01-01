"""Fresh Android emulator only. Enter and reopen fictional data via the UI."""
import re
import sys
import subprocess
import time
from xml.etree import ElementTree


def shell(*args):
    return subprocess.check_output(["adb", "shell", *map(str,args)], text=True)


def nodes():
    shell("uiautomator", "dump", "/sdcard/field.xml")
    return list(ElementTree.fromstring(shell("cat","/sdcard/field.xml")).iter("node"))


def press(item):
    a,b,c,d=map(int,re.findall(r"\d+",item.get("bounds")))
    shell("input","tap",(a+c)//2,(b+d)//2)
    time.sleep(.5)


def tap(text):
    for attempt in range(7):
        screen=nodes()
        # A freshly resized emulator can report a stalled Pixel Launcher.
        # Only clear that specific system dialog. Fail on app crashes or hangs.
        if any(x.get("text")=="Pixel Launcher isn't responding" for x in screen):
            press(next(x for x in screen if x.get("text")=="Wait"))
            time.sleep(3)
            continue
        for item in screen:
            if text in item.get("text","") or text in item.get("hint",""):
                press(item)
                return
        shell("input","swipe",900,2000,900,1100,300)
    raise AssertionError((text,[x.get("text") for x in screen]))


def launch():
    shell("am","start","-W","-n","org.disargency/.Intake")
    time.sleep(2)
    tap("Notebook passphrase")
    shell("input","text","Synthetic-device-test")
    shell("input","keyevent",4)
    time.sleep(.5)


launch()
if "--check-upgrade" in sys.argv:
    tap("Open notebook")
    time.sleep(4)
    tap("SyntheticWater")
    print("Android 1.0 read a notebook saved by the 0.3 APK.")
    sys.exit(0)
for current, choice in [("Auto-detect language", "Urdu"), ("Urdu", "Arabic"), ("Arabic", "English")]:
    tap(current)
    tap(choice)
assert any(x.get("text") == "English" for x in nodes())
tap("Reported symptoms")
shell("input","text","SyntheticWater")
shell("input","keyevent",4)
time.sleep(.5)
tap("Details verified")
tap("Save locally")
time.sleep(4)
shell("am","force-stop","org.disargency")
launch()
tap("Open notebook")
time.sleep(4)
tap("SyntheticWater")
print("Android persisted and reopened a synthetic note.")
