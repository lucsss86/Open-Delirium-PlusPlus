@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul || (echo Rust is missing. See BUILD.md. & pause & exit /b 1)
if not defined ANDROID_HOME if defined ANDROID_SDK_ROOT set "ANDROID_HOME=%ANDROID_SDK_ROOT%"
if not defined ANDROID_HOME (echo Set ANDROID_HOME to your Android SDK folder. See BUILD.md. & pause & exit /b 1)
if not defined ANDROID_NDK_HOME if defined ANDROID_NDK_ROOT set "ANDROID_NDK_HOME=%ANDROID_NDK_ROOT%"
if not defined ANDROID_NDK_HOME (echo Set ANDROID_NDK_HOME to your installed NDK folder. See BUILD.md. & pause & exit /b 1)
rustup target add aarch64-linux-android || goto fail
where cargo-apk >nul 2>nul || cargo install cargo-apk --locked
if errorlevel 1 goto fail
set CARGO_PROFILE_DEV_DEBUG=0
set CARGO_PROFILE_DEV_OPT_LEVEL=2
cargo apk build -p delirium-room --lib
if errorlevel 1 goto fail
if not exist dist mkdir dist
for /r target\debug\apk %%f in (*.apk) do copy /y "%%f" dist\Delirium.apk >nul
if not exist dist\Delirium.apk goto fail
echo Built dist\Delirium.apk
pause
exit /b 0
:fail
echo Build failed. Read the compiler output above.
pause
exit /b 1
