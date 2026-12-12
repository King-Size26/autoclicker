@echo off
setlocal
cd /d "%~dp0"

if exist "AutoClicker.exe" (
    start "" "AutoClicker.exe"
    exit /b 0
)

if exist "target\release\autoclicker.exe" (
    start "" "target\release\autoclicker.exe"
    exit /b 0
)

echo Ilk derleme yapiliyor, bu islem birkac dakika surebilir...
call :findcargo
if errorlevel 1 exit /b 1

cargo build --release
if errorlevel 1 (
    echo.
    echo Derleme basarisiz oldu.
    echo Rust ve MinGW kurulu mu? https://rustup.rs
    pause
    exit /b 1
)

copy /y "target\release\autoclicker.exe" "AutoClicker.exe" >nul
start "" "AutoClicker.exe"
exit /b 0

:findcargo
where cargo >nul 2>nul && exit /b 0
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>nul && exit /b 0
echo Cargo bulunamadi.
exit /b 1
