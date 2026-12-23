@echo off
rem Run on the PC. Sends built projects to the server box: tools\send adventure life
cd /d "%~dp0.."

:next
if "%~1"=="" exit /b 0
tar -a -cf "%TEMP%\burvy-dev-%~1.zip" -C builds\projects "%~1" || exit /b 1
tailscale file cp "%TEMP%\burvy-dev-%~1.zip" burvy-tv-screen: || exit /b 1
del "%TEMP%\burvy-dev-%~1.zip"

rem Multiplayer projects also have a server.
if exist "servers\%~1-server.exe" (
    tar -a -cf "%TEMP%\burvy-server-%~1.zip" -C servers "%~1-server.exe" || exit /b 1
    tailscale file cp "%TEMP%\burvy-server-%~1.zip" burvy-tv-screen: || exit /b 1
    del "%TEMP%\burvy-server-%~1.zip"
)
echo Sent %~1.
shift
goto next
