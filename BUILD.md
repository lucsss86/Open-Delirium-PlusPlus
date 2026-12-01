# Delirium No-Game Sandbox — modified source

This is a source snapshot of the supplied No-Game fork, not compiled executables. It retains the original Homer model, joint rig, behavior code and stand-in physics parameters. The original GTA IV PC animation dictionaries and source skeleton supplied by the user are embedded for local retargeting, without requiring a GTA installation when playing. The source player mesh is not used for rendering. Use only with your authorized personal resources; do not publicly publish the imported game assets.

## Windows

- If you already have the compiled `dist/Delirium.exe`, double-click `Play.bat`.
- To compile locally, install a current Rust stable toolchain and Microsoft C++ Build Tools (Desktop development with C++ and Windows SDK), then run `Build Windows.bat`. The program is placed in `dist` with the existing network files. The first compilation downloads/builds the original Rust dependencies and may be large.
- The original `Play Delirium (no game).bat` now redirects to `Play.bat`.
- If graphics features cause problems, launch `Play.bat --safe`.

## Android (experimental, ARM64)

Use a Vulkan-capable Android device. To compile locally, install Rust, JDK 17, Android SDK platform/build-tools 35 and NDK, and set `ANDROID_HOME` and `ANDROID_NDK_HOME`. Run `Build Android.bat`. It uses cargo-apk for an ARM64 debug-signed APK in `dist`. The native Android rendering and input integration have not been compiled or tested here. Python cannot compile the original Rust/Bevy engine by itself.

## Without installing local compilers

An optional GitHub Actions workflow in `.github/workflows/build.yml` defines both native builds. Put the source in a private repository only if you are authorized to store these game assets there, enable Actions, select Build Delirium Sandbox, then Run workflow. If compilation succeeds, download the Windows and Android artifacts from the run. This workflow is untested. It does not require Rust or an Android SDK installed on your PC. Keep the supplied game resources private. Never publish them in a public repository.

## Controls

Windows: WASD moves detached camera; hold RMB and move mouse to look; Q/E moves vertically; Shift increases speed; C or Tab switches camera mode. Use the spawn menu to place Homer and props; use Grab or Shoot to interact with the nearest visible Homer, not only the currently controlled one. Existing simulation limit remains 200 Homers. Android: one finger to look in Camera mode, two fingers pan/pinch, switch Grab or Shoot and tap a Homer, use toolbar to spawn and open object menu. Full panels remain available.

## Original animation imports

24 clips from the supplied GTA IV resources are bundled: fast front/back recovery, idle/walk/run/sprint, swim idle/walk/run/sprint, fire/reload for seven weapon dictionaries. The import path uses the existing dictionary decoder with little-endian PC resources and retargets source skeleton animation to the existing Homer rig. The original stand-in clips remain as fallback. The supplied archive did not contain all original melee action tables, so the stand-in punch remains. No numeric physics tuning was replaced. Set `DELIRIUM_STANDIN_ANIMS=1` in the desktop environment to use only the original No-Game stand-in clips. 

Run `python tools/check_imported_animations.py` to validate original archive headers, selected clip names, frame counts and durations. `Animation-Check.txt` contains the passing asset check. This does not validate the Rust decoder or the retargeted motion in the actual engine.

## Build status

Source changes only; no Rust compiler, Android SDK or native runtime was available here. Neither Windows nor Android has been compiled, launched or performance-tested. Native Android support and imported animation playback remain experimental pending build/test. No APK or EXE is included.
