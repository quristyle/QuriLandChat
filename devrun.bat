@echo off
setlocal
cd /d "%~dp0"

where cargo >nul 2>&1
if errorlevel 1 (
    echo [ERROR] cargo not found in PATH. Please install Rust or open a shell with Rust configured.
    pause
    exit /b 1
)

tasklist /FI "IMAGENAME eq landchat.exe" 2>nul | find /I "landchat.exe" >nul
if not errorlevel 1 (
    echo Stopping running LandChat instances...
    taskkill /F /IM landchat.exe >nul 2>&1
    taskkill /F /IM landchat-imgdec.exe >nul 2>&1
    ping -n 2 127.0.0.1 >nul
)

echo Starting LandChat in development mode...
if "%~1"=="" (
    cargo run -p landchat
) else (
    cargo run -p landchat -- %*
)
if errorlevel 1 (
    echo.
    echo [ERROR] Application exited with error code %errorlevel%.
    pause
    exit /b %errorlevel%
)
