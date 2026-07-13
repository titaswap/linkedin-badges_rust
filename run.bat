@echo off
setlocal enabledelayedexpansion

echo ===================================================
echo   LinkedIn Scraper Auto-Runner ^& Installer
echo ===================================================

:: Step 1: Check if cargo is already in the system PATH by running cargo --version
cargo --version >nul 2>&1
if %ERRORLEVEL% equ 0 (
    echo [OK] Rust/Cargo detected in PATH.
    goto run_project
)

:: Step 2: Check if Cargo exists in the default installation directory
set "CARGO_PATH=%USERPROFILE%\.cargo\bin\cargo.exe"
if exist "%CARGO_PATH%" (
    echo [OK] Rust/Cargo detected at %CARGO_PATH%.
    set "CARGO_CMD=%CARGO_PATH%"
    goto run_project_custom
)

:: Step 3: If not found, download and install Rust
echo [INFO] Rust/Cargo not found on this system.
echo [INFO] Preparing to download and install Rust (GNU Toolchain)...
echo [INFO] Downloading rustup-init.exe...

powershell -Command "Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile '%TEMP%\rustup-init.exe'"

if not exist "%TEMP%\rustup-init.exe" (
    echo [ERROR] Failed to download Rust installer. Please check your internet connection.
    pause
    exit /b 1
)

echo [INFO] Installing Rust. This might take a few minutes...
:: Install silently using GNU toolchain so that Visual Studio build tools are not required.
"%TEMP%\rustup-init.exe" -y --default-host x86_64-pc-windows-gnu --default-toolchain stable

del "%TEMP%\rustup-init.exe"

:: Double-check if the installation was successful
if exist "%CARGO_PATH%" (
    echo [OK] Rust installed successfully!
    set "CARGO_CMD=%CARGO_PATH%"
    goto run_project_custom
) else (
    echo [ERROR] Rust installation failed. Please install Rust manually from https://rustup.rs
    pause
    exit /b 1
)

:run_project
set "CARGO_CMD=cargo"

:run_project_custom
echo [INFO] Starting scraper...
"%CARGO_CMD%" run --release
pause
