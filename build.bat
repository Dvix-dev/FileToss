@echo off
cd /d "%~dp0"
cargo build --release || exit /b 1
if not exist dist mkdir dist
copy /Y target\release\filetoss.exe dist\FileToss.exe >nul || exit /b 1
echo.
echo Built dist\FileToss.exe
pause
