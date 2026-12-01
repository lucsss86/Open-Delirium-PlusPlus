@echo off
setlocal
cd /d "%~dp0"
if exist dist\Delirium.exe (
  cd dist
  Delirium.exe --no-game %*
  if errorlevel 1 pause
  exit /b
)
if exist target\release\delirium-room.exe (
  target\release\delirium-room.exe --no-game %*
  if errorlevel 1 pause
  exit /b
)
call "Build Windows.bat"
if errorlevel 1 exit /b 1
cd dist
Delirium.exe --no-game %*
if errorlevel 1 pause
