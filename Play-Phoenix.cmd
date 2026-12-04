@echo off
rem Starts the game on Phoenix: drop your game folder on this file, or see scripts\play-phoenix.ps1. ASCII only.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\play-phoenix.ps1" %*
if errorlevel 1 pause
