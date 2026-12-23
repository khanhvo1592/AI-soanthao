@echo off
chcp 65001 >nul
title Soan thao van ban
cd /d "%~dp0"
if exist "target\release\SoanThaoVanBan.exe" (
  start "" "target\release\SoanThaoVanBan.exe"
  exit /b 0
)
if exist "target\debug\SoanThaoVanBan.exe" (
  start "" "target\debug\SoanThaoVanBan.exe"
  exit /b 0
)
echo Dang dung ung dung...
cargo build -p soan-thao-van-ban
if exist "target\debug\SoanThaoVanBan.exe" (
  start "" "target\debug\SoanThaoVanBan.exe"
  exit /b 0
)
echo Khong tim thay SoanThaoVanBan.exe. Chay: cargo build -p soan-thao-van-ban
pause
