"""Take the picture or video just downloaded from Gemini or ChatGPT and put it in assets/raw.

    python tooling/grab.py mark            remember what is in Downloads now
    python tooling/grab.py take <name>...  wait for new files and copy them, oldest first, as assets/raw/<name>.<ext>

Only files that appear between `mark` and `take` are looked at, so nothing else in Downloads is touched.
Files are copied, never moved or deleted. It also works while the browser is still asking where to save:
the finished download then sits there as a .tmp file.
"""

import json
import os
import shutil
import sys
import tempfile
import time
from pathlib import Path

DOWN = Path.home() / "Downloads"
RAW = Path(__file__).resolve().parent.parent / "assets" / "raw"
MARK = Path(tempfile.gettempdir()) / "kelp-grab.json"


def listing():
    return {p.name: p.stat().st_mtime for p in DOWN.iterdir() if p.is_file()}


def kind(p):
    with open(p, "rb") as f:
        head = f.read(12)
    if head.startswith(b"\x89PNG"):
        return ".png"
    if head[4:8] == b"ftyp":
        return ".mp4"
    if head.startswith(b"\xff\xd8\xff"):
        return ".jpg"
    if head[:4] == b"RIFF" and head[8:12] == b"WEBP":
        return ".webp"
    return None


def take_all(names, wait=60):
    """Several downloads, started one after the other in the order of `names`."""
    before = json.loads(MARK.read_text())
    end = time.time() + wait
    while time.time() < end:
        new = [DOWN / n for n, t in listing().items() if before.get(n) != t and not n.endswith(".crdownload")]
        good = sorted((p for p in new if p.stat().st_size > 20_000 and kind(p)), key=os.path.getctime)
        if len(good) >= len(names):
            time.sleep(1.5)
            for p, n in zip(good, names):
                shutil.copyfile(p, RAW / (n + kind(p)))
                print(f"{p.name} -> {n}{kind(p)}")
            MARK.write_text(json.dumps(listing()))
            return 0
        time.sleep(0.5)
    print("only", len(good), "new files arrived")
    return 1


def take(name, wait=40):
    before = json.loads(MARK.read_text())
    end = time.time() + wait
    while time.time() < end:
        new = [DOWN / n for n, t in listing().items() if before.get(n) != t and not n.endswith(".crdownload")]
        for p in sorted(new, key=os.path.getmtime, reverse=True):
            try:
                size = p.stat().st_size
                time.sleep(0.7)
                ext = kind(p)
                if not ext or size < 20_000 or p.stat().st_size != size:
                    continue
            except OSError:
                continue
            RAW.mkdir(parents=True, exist_ok=True)
            out = RAW / (name + ext)
            shutil.copyfile(p, out)
            MARK.write_text(json.dumps(listing()))
            print(f"{p.name} -> {out} ({size // 1024} KB)")
            return 0
        time.sleep(0.5)
    print("nothing new arrived")
    return 1


if sys.argv[1:] == ["mark"]:
    MARK.write_text(json.dumps(listing()))
elif len(sys.argv) == 3 and sys.argv[1] == "take":
    sys.exit(take(sys.argv[2]))
elif len(sys.argv) > 3 and sys.argv[1] == "take":
    sys.exit(take_all(sys.argv[2:]))
else:
    sys.exit(__doc__)
