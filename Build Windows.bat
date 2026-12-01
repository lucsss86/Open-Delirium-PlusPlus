@echo off
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul || (echo Rust stable and Microsoft C++ build tools are required. See BUILD.md. & pause & exit /b 1)
echo Building Windows 64-bit Delirium Sandbox...
cargo build --release -p delirium-room --bin delirium-room
if errorlevel 1 goto fail
if not exist dist mkdir dist
copy /y target\release\delirium-room.exe dist\Delirium.exe >nul
copy /y getup.net dist\getup.net >nul
copy /y walk.net dist\walk.net >nul
echo Built dist\Delirium.exe
pause
exit /b 0
:fail
echo Build failed. Read the compiler output above.
pause
exit /b 1
