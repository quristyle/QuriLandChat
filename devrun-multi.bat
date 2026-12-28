@echo off
setlocal
cd /d "%~dp0"

set "MULTI_DIR=%~dp0dev-multi"
set "BIN_DIR=%~dp0target\debug"

if /i "%~1"=="--stop" (
    echo Stopping LandChat multi-test instances...
    taskkill /F /IM landchat.exe >nul 2>&1
    taskkill /F /IM landchat-imgdec.exe >nul 2>&1
    echo Done.
    exit /b 0
)

where cargo >nul 2>&1
if errorlevel 1 (
    echo [ERROR] cargo not found in PATH. Please install Rust or open a shell with Rust configured.
    pause
    exit /b 1
)

if /i "%~1"=="--fresh" (
    echo Cleaning previous multi-test folders...
    taskkill /F /IM landchat.exe >nul 2>&1
    taskkill /F /IM landchat-imgdec.exe >nul 2>&1
    if exist "%MULTI_DIR%" rmdir /s /q "%MULTI_DIR%"
)

if /i not "%~1"=="--no-build" (
    echo Building landchat and landchat-imgdec...
    cargo build -p landchat -p landchat-imgdec
    if errorlevel 1 (
        echo.
        echo [ERROR] Build failed with error code %errorlevel%.
        pause
        exit /b %errorlevel%
    )
)

if not exist "%BIN_DIR%\landchat.exe" (
    echo [ERROR] "%BIN_DIR%\landchat.exe" not found. Run without --no-build first.
    pause
    exit /b 1
)

set "NO_AUTOSTART=1"

for %%U in (userA userB userC) do (
    if not exist "%MULTI_DIR%\%%U" mkdir "%MULTI_DIR%\%%U"
    copy /Y "%BIN_DIR%\landchat.exe" "%MULTI_DIR%\%%U\landchat.exe" >nul
    if exist "%BIN_DIR%\landchat-imgdec.exe" (
        copy /Y "%BIN_DIR%\landchat-imgdec.exe" "%MULTI_DIR%\%%U\landchat-imgdec.exe" >nul
    )
)

if /i "%~1"=="--setup-only" (
    echo Setup complete in "%MULTI_DIR%".
    exit /b 0
)

echo Launching 3 LandChat instances (userA, userB, userC)...
start "LandChat - userA" /D "%MULTI_DIR%\userA" "%MULTI_DIR%\userA\landchat.exe"
timeout /t 1 /nobreak >nul
start "LandChat - userB" /D "%MULTI_DIR%\userB" "%MULTI_DIR%\userB\landchat.exe"
timeout /t 1 /nobreak >nul
start "LandChat - userC" /D "%MULTI_DIR%\userC" "%MULTI_DIR%\userC\landchat.exe"

echo.
echo All 3 instances launched from:
echo   - %MULTI_DIR%\userA
echo   - %MULTI_DIR%\userB
echo   - %MULTI_DIR%\userC
echo.
echo Options:
echo   devrun-multi.bat            Build and launch 3 users (keeps existing data)
echo   devrun-multi.bat --fresh    Reset all 3 user folders and launch fresh
echo   devrun-multi.bat --no-build Launch without rebuilding
echo   devrun-multi.bat --stop     Stop all running test instances
