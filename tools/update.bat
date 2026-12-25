@echo off
rem Run on the server box. Unpacks sent projects, starts their servers, then pulls, builds and
rem runs the site.
cd /d "%~dp0.."

rem Oldest first, so the newest one wins if a project was sent twice.
if not exist builds\projects mkdir builds\projects
for /f "delims=" %%f in ('dir /b /od "%USERPROFILE%\Downloads\burvy-dev-*.zip" 2^>nul') do (
    tar -xf "%USERPROFILE%\Downloads\%%f" -C builds\projects && del "%USERPROFILE%\Downloads\%%f" && echo Unpacked %%f
)

rem Windows can't replace a program while it runs, so that server's window has to be closed first.
if not exist servers mkdir servers
for /f "delims=" %%f in ('dir /b /od "%USERPROFILE%\Downloads\burvy-server-*.zip" 2^>nul') do (
    tar -xf "%USERPROFILE%\Downloads\%%f" -C servers && del "%USERPROFILE%\Downloads\%%f" && echo Unpacked %%f || echo COULD NOT UNPACK %%f. Close that server's window and run this again.
)

rem Each multiplayer server gets its own window and restarts if it crashes.
for %%f in (servers\*-server.exe) do (
    tasklist /fi "imagename eq %%~nxf" | findstr /i "%%~nxf" >nul || start "%%~nf" cmd /c "for /l %%i in (0,0,1) do (%%f & ping -n 6 127.0.0.1 >nul)"
)

rem The tunnel brings visitors from Cloudflare to this box. Without it, burvy.dev is down.
tasklist /fi "imagename eq new-burvy-dev.exe" | findstr "new-burvy-dev" >nul && (
tasklist /fi "imagename eq cloudflared.exe" | findstr "cloudflared" >nul || start "tunnel" cmd /c "for /l %%i in (0,0,1) do (cloudflared tunnel run & ping -n 6 127.0.0.1 >nul)"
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
