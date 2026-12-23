@echo off
rem Run on the server box. Unpacks every game that send.bat sent, oldest first so the newest wins.
cd /d "%~dp0.."
if not exist builds\projects mkdir builds\projects

for /f "delims=" %%f in ('dir /b /od "%USERPROFILE%\Downloads\burvy-dev-*.zip" 2^>nul') do (
    tar -xf "%USERPROFILE%\Downloads\%%f" -C builds\projects && del "%USERPROFILE%\Downloads\%%f" && echo Unpacked %%f
)
exit /b 0
