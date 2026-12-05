#!/usr/bin/env python3
"""Import the exact Recovery project into this private repository."""
from pathlib import Path
import hashlib, sys, zipfile, shutil, tempfile
EXPECTED = "baeb33e9f044edc591d8b78bc87e6c9e121c7ad7fe5ee682663f5d4517670f2e"
LIBS = {
    "bin/libdelirium_room.so": "8cd9214108ec0de3833d098e84ed42cfcab297aaa78f6bc5318f161684f9ec1c",
    "bin/linux/libdelirium_room.so": "446413a026e7df19dc1ef65ef741ba876c6220c782609c346d3b013ff4110bfc",
    "bin/windows/delirium_physics.dll": "b198bdac27fbc29413b8430aecafc75aaaea90569096703476c5830500fae33d",
}
def digest(p):
    with open(p, "rb") as f:
        h = hashlib.sha256()
        for b in iter(lambda: f.read(1024 * 1024), b""):
            h.update(b)
        return h.hexdigest()
if len(sys.argv) != 2:
    raise SystemExit("Usage: python Delirium-Sandbox/import_recovery.py Delirium-Recovery.zip")
archive = Path(sys.argv[1]).resolve()
dest = Path(__file__).resolve().parent
if digest(archive) != EXPECTED:
    raise SystemExit("Unexpected Recovery archive checksum")
with zipfile.ZipFile(archive) as z:
    names = z.namelist()
    if len(names) != 1471 or "project.godot" not in names or z.testzip():
        raise SystemExit("Invalid Recovery archive")
    for n in names:
        p = Path(n)
        if p.is_absolute() or ".." in p.parts or ".git" in p.parts:
            raise SystemExit("Unsafe entry: " + n)
    for n,h in LIBS.items():
        if hashlib.sha256(z.read(n)).hexdigest() != h:
            raise SystemExit("SDK mismatch: " + n)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        stage = Path(tmp)
        z.extractall(stage)
        for p in stage.iterdir():
            target = dest / p.name
            if p.is_dir():
                shutil.copytree(p, target, dirs_exist_ok=True)
            else:
                shutil.copy2(p, target)
print("Verified complete Recovery project extracted to", dest)
print("Next: git add -f Delirium-Sandbox; git commit; git push")
