@echo off
rem Builds The Green Thumb and puts TheGreenThumb.exe beside this file.
setlocal
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul
if errorlevel 1 goto norust
echo Building The Green Thumb. The first time is slow: it downloads and compiles the engine.
echo.
cargo build --release -p sill
if errorlevel 1 goto failed
copy /y "target\release\sill.exe" "TheGreenThumb.exe" >nul
if errorlevel 1 goto nocopy
echo.
echo Done. Starting TheGreenThumb.exe
start "" "TheGreenThumb.exe"
pause
exit /b 0

:norust
echo Rust is not installed yet. Get it from https://rustup.rs
echo Say yes to the Visual Studio C++ tools if it offers them, then run this file again.
pause
exit /b 1

:nocopy
echo.
echo It was built, but TheGreenThumb.exe could not be replaced. Close the game and run this again.
pause
exit /b 1

:failed
echo.
echo The build stopped. Writing the errors to build-errors.txt ...
cargo build --release -p sill > build-errors.txt 2>&1
echo Send build-errors.txt to Claude to have them fixed.
pause
exit /b 1
