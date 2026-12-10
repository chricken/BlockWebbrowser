@echo off
REM Startet den Block Webbrowser (setzt die GNU-Toolchain in den PATH).
set "PATH=C:\msys64\ucrt64\bin;%PATH%"
cd /d "%~dp0"
cargo run -p app %*
if errorlevel 1 (
    echo.
    echo Fehler beim Start - Details siehe oben.
    pause
)
