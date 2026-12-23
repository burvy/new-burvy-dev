@echo off
rem Run on the server box. Unpacks sent projects, then pulls, builds and runs the site.
cd /d "%~dp0.."

rem Oldest first, so the newest one wins if a project was sent twice.
if not exist builds\projects mkdir builds\projects
for /f "delims=" %%f in ('dir /b /od "%USERPROFILE%\Downloads\burvy-dev-*.zip" 2^>nul') do (
    tar -xf "%USERPROFILE%\Downloads\%%f" -C builds\projects && del "%USERPROFILE%\Downloads\%%f" && echo Unpacked %%f
)

tasklist /fi "imagename eq new-burvy-dev.exe" | findstr "new-burvy-dev" >nul && (
    echo The server is already running. For new pages or code, close its window and run this again.
    pause
    exit /b
)

rem The brackets make Windows read each part in one go, because git pull can change this file.
(
    title burvy-dev
    git pull && cargo build --release || echo UPDATE FAILED, starting the last version that worked.
    goto serve
)

:serve
(
    target\release\new-burvy-dev.exe
    ping -n 6 127.0.0.1 >nul
    goto serve
)
