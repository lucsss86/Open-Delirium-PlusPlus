# OpenPhoria hybrid 0.93 source overlay

The full private Android Godot test project is delivered separately because it
contains the supplied GTA IV resources. No game binary, animation or extracted
parameter table is committed here. This folder is also a standalone test project.

Run `godot --headless --path godot/openphoria093 --script tests/test_openphoria.gd`
from the repository root. These tests execute the real GDScript network, scanner
and dispatch logic against an instrumented runtime double, without the Android
SDK library. They do not test native Android physics.

For integration, copy `scripts/openphoria_network.gd` and
`scripts/delirium_awareness.gd` into the matching hybrid project, then apply the
files under `overlay/` at that project's root and rebuild its Android bridge.
Those integration files require the hybrid's existing host scripts and libraries;
this source-only test folder is not the complete sandbox.

Read README-093.md and RECONSTRUCTION-093.md for the implemented changes and
remaining reconstruction work. 0.93 is the hybrid host version; its retained
SDK is not claimed to have been migrated to the official upstream v0.9.3.
