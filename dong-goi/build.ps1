# Đóng gói ứng dụng "Soạn thảo văn bản" (Rust + Tauri 2) thành bộ cài Windows.
# Chạy:  powershell -ExecutionPolicy Bypass -File dong-goi\build.ps1
$ErrorActionPreference = "Stop"
$DG  = $PSScriptRoot
$GOC = Resolve-Path "$DG\.."
$VER = "2.0.0"
Set-Location $GOC

# Không để đường dẫn máy dựng (có tên đăng nhập Windows) lọt vào file .exe
$CARGO = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$SYSROOT = (rustc --print sysroot)
$co = @(
  "--remap-path-prefix=$env:USERPROFILE=~",
  "--remap-path-prefix=$SYSROOT=rust",
  "--remap-path-prefix=$CARGO=cargo",
  "--remap-path-prefix=$GOC=soanthao",
  "-Clink-arg=/PDBALTPATH:%_PDB%"
)
$cuCo = $env:CARGO_ENCODED_RUSTFLAGS
$env:CARGO_ENCODED_RUSTFLAGS = $co -join [char]0x1f
try { cargo build --release -p soan-thao-van-ban -p vanban-cli } finally { $env:CARGO_ENCODED_RUSTFLAGS = $cuCo }
if ($LASTEXITCODE -ne 0) { throw "cargo build lỗi" }

# Tauri luôn nhúng đường dẫn thư mục mã nguồn, không đổi được bằng cờ biên dịch:
# đừng dựng bản phát hành từ thư mục nằm trong C:\Users\<tên> (bước dưới sẽ chặn).
foreach ($ten in "SoanThaoVanBan.exe", "soanthao.exe") {
  $byte = [IO.File]::ReadAllBytes("$GOC\target\release\$ten")
  foreach ($ma in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) {
    $chu = $ma.GetString($byte)
    foreach ($duong in $env:USERPROFILE, $env:USERPROFILE.Replace("\", "/")) {
      if ($chu.IndexOf($duong, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$ten còn chứa đường dẫn máy dựng: $duong" }
    }
  }
}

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
