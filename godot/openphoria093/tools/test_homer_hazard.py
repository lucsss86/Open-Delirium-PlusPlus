#!/usr/bin/env python3
"""Execute the current Godot hazard/network regression tests; no device emulation."""
from pathlib import Path
import re, shutil, subprocess, sys
root=Path(__file__).resolve().parents[1]
godot=shutil.which("godot") or shutil.which("godot4")
if not godot: raise SystemExit("Godot is required; no translated/mirrored policy substitute is used")
r=subprocess.run([godot,"--headless","--path",str(root),"--script","tests/test_openphoria.gd"],text=True,capture_output=True)
print(r.stdout,end=""); print(r.stderr,end="",file=sys.stderr)
match=re.search(r"OPENPHORIA_CHECKS=(\d+) FAILURES=0",r.stdout)
if r.returncode or not match or "SCRIPT ERROR" in r.stderr: raise SystemExit(1)
print("Godot logic/perception/dispatch checks passed. Native Android physics remains untested.")
