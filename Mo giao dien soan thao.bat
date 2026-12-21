@echo off
chcp 65001 >nul
title Giao dien soan thao van ban - So VHTTDL
cd /d "%~dp0"
python ".claude\skills\soan-van-ban-so\scripts\giao_dien\server.py" "%~dp0van-ban"
pause
