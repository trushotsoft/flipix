@echo off
setlocal
cd /d "%~dp0src-tauri"
where cargo >nul 2>&1
if errorlevel 1 (
  echo [error] Rust toolchain not found. Install from https://rustup.rs
  pause
  exit /b 1
)
cargo build --release -j 2
if errorlevel 1 (
  echo [error] build failed
  pause
  exit /b 1
)
if not exist "%~dp0build" mkdir "%~dp0build"
copy /Y "%~dp0src-tauri\target\release\Flipix.exe" "%~dp0build\Flipix.exe" >nul
if errorlevel 1 (
  echo [error] copy failed
  pause
  exit /b 1
)
echo Built: %~dp0build\Flipix.exe
pause
endlocal
