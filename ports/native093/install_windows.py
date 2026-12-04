#!/usr/bin/env python3
"""Add a Windows x86-64 GDExtension to an already migrated Godot hybrid.
Build the SDK for x86_64-pc-windows-gnullvm, then pass its DLL/import library.
The compiler must be LLVM-MinGW's x86_64-w64-mingw32-clang (real Windows ABI).
"""
from pathlib import Path
import argparse,shutil,subprocess
ap=argparse.ArgumentParser();ap.add_argument('project');ap.add_argument('--sdk',required=True);ap.add_argument('--import-library',required=True);ap.add_argument('--cc',required=True);a=ap.parse_args()
p=Path(a.project).resolve();target=p/'bin/windows';target.mkdir(exist_ok=True)
shutil.copy2(a.sdk,target/'delirium_physics.dll')
loader=Path(__file__).parent/'godot/windows_loader.c'
subprocess.run([a.cc,'-O2','-shared','-Wall','-Wextra','-Werror','-Wl,--export-all-symbols','-o',str(target/'delirium_studio.dll'),str(p/'bridge/bridge.c'),str(loader),a.import_library],check=True)
d=p/'bin/delirium_studio.gdextension';s=d.read_text()
if 'windows.x86_64' not in s:
    s=s.replace('[libraries]','[libraries]\nwindows.x86_64 = "res://bin/windows/delirium_studio.dll"').replace('[dependencies]','[dependencies]\nwindows.x86_64 = {"res://bin/windows/delirium_physics.dll": ""}')
d.write_text(s)
