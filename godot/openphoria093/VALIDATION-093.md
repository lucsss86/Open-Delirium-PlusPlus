# Validation — hybrid 0.93

- Godot 4.7.2: 3,539 checks passed, including the actual network, object scanner
  and dispatch methods against an instrumented runtime double.
- Full private project: 42 GDScripts loaded and instantiated at the Script level;
  no script parse/compile errors. Constructors/gameplay were not executed by
  this load check. Android native extension unavailable on the Linux test host.
- Matching source-only project also executed successfully in GitHub Actions:
  https://github.com/lucsss86/deliorium-sandbox/actions/runs/47310323795
- ARM64 Android bridge rebuilt with NDK r27c; all 97 required nm_ exports resolve
  in the preserved SDK. Native SDK and supplied game/profile file hashes match
  the restored baseline.
- Capstone 5.0.7 and pefile inspected the exact supplied GTA IV 1.0.4.0 PE,
  SHA-256 9b97e454eb445e6467a70c1867c532e4de328d1dc35b2261ff35f669eb409873.
  One bounded NMBrace immediate-reference candidate was found. This is an
  analysis lead, not a reconstructed hazard function or parity evidence.

Not tested: actual Android native physics, visual reactions, performance,
Windows/Linux native play, or original-game numerical parity. No new APK is
included; the deliverable is the complete private Godot testing project with
its rebuilt ARM64 bridge. See README-093.md for export instructions.
