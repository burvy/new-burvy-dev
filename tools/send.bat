@echo off
rem Run on the PC. Sends built projects to the server box: tools\send adventure life
cd /d "%~dp0.."

:next
if "%~1"=="" exit /b 0
tar -a -cf "%TEMP%\burvy-dev-%~1.zip" -C builds\projects "%~1" || exit /b 1
tailscale file cp "%TEMP%\burvy-dev-%~1.zip" burvy-tv-screen: || exit /b 1
del "%TEMP%\burvy-dev-%~1.zip"
echo Sent %~1.
shift
goto next
