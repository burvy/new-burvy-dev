@echo off
rem Run on the server box. Gets the newest site, builds it, unpacks sent games and starts the server.
cd /d "%~dp0.."

tasklist /fi "imagename eq new-burvy-dev.exe" | findstr "new-burvy-dev" >nul && (
    echo The server is still running. Close its window first, then run this again.
    pause
    exit /b 1
)

rem The brackets make Windows read all of this first, because git pull can change this file.
(
    git pull && cargo build --release || echo UPDATE FAILED, starting the last version that worked.
    call tools\receive.bat
    tools\serve.bat
)
