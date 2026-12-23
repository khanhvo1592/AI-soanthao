# Đóng gói ứng dụng "Soạn thảo văn bản" (Rust + Tauri 2) thành bộ cài Windows.
# Chạy:  powershell -ExecutionPolicy Bypass -File dong-goi\build.ps1
$ErrorActionPreference = "Stop"
$DG  = $PSScriptRoot
$GOC = Resolve-Path "$DG\.."
$VER = "2.0.0"
Set-Location $GOC

cargo build --release -p soan-thao-van-ban -p vanban-cli
if ($LASTEXITCODE -ne 0) { throw "cargo build lỗi" }

$DIST = "$DG\dist\SoanThaoVanBan"
Remove-Item $DIST -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $DIST | Out-Null
Copy-Item "$GOC\target\release\SoanThaoVanBan.exe" "$DIST\SoanThaoVanBan.exe"
Copy-Item "$GOC\target\release\soanthao.exe" "$DIST\soanthao.exe"
Copy-Item "$GOC\dong-goi\app.ico" "$DIST\app.ico"
$TN = "$DIST\tai-nguyen"
New-Item -ItemType Directory -Force -Path "$TN\vi-du","$TN\references","$TN\du-lieu-mau" | Out-Null
Copy-Item "$GOC\.claude\skills\soan-van-ban-so\vi-du\*" "$TN\vi-du" -Recurse
Copy-Item "$GOC\.claude\skills\soan-van-ban-so\references\*" "$TN\references" -Recurse
Copy-Item "$GOC\.claude\skills\soan-van-ban-so\du-lieu-mau\*" "$TN\du-lieu-mau" -Recurse

$ISCC = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $ISCC)) { $ISCC = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
if (Test-Path $ISCC) {
  & $ISCC "/DAppVer=$VER" "$DG\SoanThaoVanBan.iss"
  if ($LASTEXITCODE -ne 0) { throw "Inno Setup lỗi" }
  Get-ChildItem "$DG\Output" | Select-Object Name, @{n="MB";e={[math]::Round($_.Length/1MB,1)}}
} else {
  Write-Host "Chưa có Inno Setup — đã dựng thư mục $DIST"
}
