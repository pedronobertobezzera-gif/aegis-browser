@echo off
title Instalador - Aegis Browser
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Instalar-Aegis.ps1"
if %ERRORLEVEL% NEQ 0 (
    echo.
    echo Ocorreu um erro durante a instalacao.
    pause
)
