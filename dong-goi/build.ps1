# Đóng gói ứng dụng "Soạn thảo văn bản" thành bộ cài Windows.
#   1) Vẽ biểu tượng   2) PyInstaller (thư mục dist\SoanThaoVanBan)   3) Inno Setup -> Output\SoanThaoVanBan-Setup-<ver>.exe
# Chạy:  powershell -ExecutionPolicy Bypass -File dong-goi\build.ps1
$ErrorActionPreference = "Stop"
$DG    = $PSScriptRoot
$SKILL = Resolve-Path "$DG\..\.claude\skills\soan-van-ban-so"
$SC    = "$SKILL\scripts"
$VER   = (Select-String -Path "$SC\giao_dien\server.py" -Pattern 'PHIEN_BAN = "([^"]+)"').Matches[0].Groups[1].Value
Set-Location $DG

python tao_icon.py "$SC\giao_dien\app.ico"
Copy-Item "$SC\giao_dien\app.ico" "$DG\app.ico" -Force

python -m PyInstaller --noconfirm --clean --windowed --name SoanThaoVanBan --icon "$DG\app.ico" `
  --distpath "$DG\dist" --workpath "$DG\build" --specpath "$DG\build" `
  --paths "$SC" --paths "$SC\giao_dien" `
  --add-data "$SC\giao_dien\index.html;giao_dien" --add-data "$SC\giao_dien\app.ico;giao_dien" `
  --add-data "$SKILL\vi-du;vi-du" --add-data "$SKILL\references;references" --add-data "$SKILL\du-lieu-mau;du-lieu-mau" `
  --collect-data docx `
  --hidden-import server --hidden-import ai --hidden-import cau_hinh --hidden-import tao_van_ban `
  --hidden-import kiem_tra --hidden-import hoc_mau --hidden-import pymupdf `
  --hidden-import win32com.client --hidden-import win32com.shell --hidden-import pythoncom `
  --exclude-module tkinter --exclude-module matplotlib --exclude-module numpy --exclude-module pandas `
  "$DG\app.py"
if ($LASTEXITCODE -ne 0) { throw "PyInstaller lỗi" }
Remove-Item "$DG\dist\SoanThaoVanBan\_internal\pymupdf\mupdf-devel" -Recurse -Force -ErrorAction SilentlyContinue  # thư viện phát triển, không cần khi chạy

$ISCC = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $ISCC)) { $ISCC = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
& $ISCC "/DAppVer=$VER" "$DG\SoanThaoVanBan.iss"
if ($LASTEXITCODE -ne 0) { throw "Inno Setup lỗi" }
Get-ChildItem "$DG\Output" | Select-Object Name, @{n="MB";e={[math]::Round($_.Length/1MB,1)}}
