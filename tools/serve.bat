@echo off
title burvy-dev
cd /d "%~dp0.."

:loop
target\release\new-burvy-dev.exe
ping -n 6 127.0.0.1 >nul
goto loop
